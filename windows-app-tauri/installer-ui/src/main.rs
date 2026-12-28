#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod cli;
mod payload;
mod system;

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use serde::Deserialize;
use tao::dpi::{LogicalPosition, LogicalSize};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::platform::windows::{WindowBuilderExtWindows, WindowExtWindows};
use tao::window::WindowBuilder;
use wry::{WebContext, WebViewBuilder};

use crate::cli::{build_nsis_silent_args, normalize_browse_folder, parse_cli_mode, CliMode, InstallMode, PreviewMode};
use crate::payload::extract_embedded_payload;
use crate::system::{
    apply_window_polish, cleanup_temp_file_retry, default_install_dir, detect_existing_install,
    extract_raw_cmdline_args, focus_existing_setup_window, is_webview2_installed,
    launch_installed_app, run_nsis_raw, InstallStateInfo, WINDOW_TITLE,
};

const APP_VERSION: &str = env!("SECUREVPN_VERSION");
const ICON_DATA_URI: &str = include_str!(concat!(env!("OUT_DIR"), "/icon_data_uri.txt"));
const HTML_TEMPLATE: &str = include_str!("../ui/index.html");

const WINDOW_WIDTH: f64 = 680.0;
const WINDOW_HEIGHT: f64 = 548.0;

#[derive(Debug)]
enum UserEvent {
    Ipc(String),
    Progress { percent: u8, stage: String },
    Complete { install_dir: String, mode_label: String },
    Failed(String),
    RevealFallback,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "cmd", rename_all = "camelCase")]
enum IpcCommand {
    Ready,
    Drag,
    Minimize,
    Close,
    Browse {
        #[serde(rename = "currentDir")]
        current_dir: String,
    },
    Install {
        #[serde(rename = "installDir")]
        install_dir: String,
        mode: String,
        #[serde(rename = "desktopShortcut")]
        desktop_shortcut: bool,
    },
    Launch {
        #[serde(rename = "installDir")]
        install_dir: String,
    },
}

fn temp_payload_path() -> PathBuf {
    std::env::temp_dir().join(format!("SecureVPN-Setup-Payload-{}.exe", std::process::id()))
}

fn run_payload_passthrough(raw_args: &str, hidden: bool) -> i32 {
    let exe = match std::env::current_exe() {
        Ok(p) => p,
        Err(_) => return 1,
    };
    let payload_path = temp_payload_path();
    if extract_embedded_payload(&exe, &payload_path).is_err() {
        return 2;
    }
    let code = run_nsis_raw(&payload_path, raw_args, hidden).unwrap_or(1);
    cleanup_temp_file_retry(&payload_path);
    code
}

fn build_initial_state(preview: Option<PreviewMode>) -> InstallStateInfo {
    match preview {
        None => detect_existing_install(APP_VERSION),
        Some(PreviewMode::Fresh) => InstallStateInfo {
            target_version: APP_VERSION.to_string(),
            installed_version: None,
            relation: "fresh".into(),
            install_dir: default_install_dir(),
            default_desktop_shortcut: true,
            preview_screen: Some("fresh".into()),
        },
        Some(PreviewMode::Update) => InstallStateInfo {
            target_version: APP_VERSION.to_string(),
            installed_version: Some("2.0.62".into()),
            relation: "upgrade".into(),
            install_dir: default_install_dir(),
            default_desktop_shortcut: true,
            preview_screen: Some("maintenance".into()),
        },
        Some(PreviewMode::Clean) => InstallStateInfo {
            target_version: APP_VERSION.to_string(),
            installed_version: Some("2.0.62".into()),
            relation: "upgrade".into(),
            install_dir: default_install_dir(),
            default_desktop_shortcut: true,
            preview_screen: Some("clean".into()),
        },
        Some(PreviewMode::Reinstall) => InstallStateInfo {
            target_version: APP_VERSION.to_string(),
            installed_version: Some(APP_VERSION.to_string()),
            relation: "same".into(),
            install_dir: default_install_dir(),
            default_desktop_shortcut: true,
            preview_screen: Some("maintenance".into()),
        },
        Some(PreviewMode::Downgrade) => InstallStateInfo {
            target_version: APP_VERSION.to_string(),
            installed_version: Some("2.1.0".into()),
            relation: "downgrade".into(),
            install_dir: default_install_dir(),
            default_desktop_shortcut: true,
            preview_screen: Some("downgrade".into()),
        },
        Some(PreviewMode::Installing) => InstallStateInfo {
            target_version: APP_VERSION.to_string(),
            installed_version: Some("2.0.62".into()),
            relation: "upgrade".into(),
            install_dir: default_install_dir(),
            default_desktop_shortcut: true,
            preview_screen: Some("installing".into()),
        },
        Some(PreviewMode::Done) => InstallStateInfo {
            target_version: APP_VERSION.to_string(),
            installed_version: Some("2.0.62".into()),
            relation: "upgrade".into(),
            install_dir: default_install_dir(),
            default_desktop_shortcut: true,
            preview_screen: Some("done".into()),
        },
    }
}

fn spawn_install_worker(
    proxy: EventLoopProxy<UserEvent>,
    install_dir: String,
    mode: InstallMode,
    desktop_shortcut: bool,
    is_preview: bool,
) {
    thread::spawn(move || {
        let mode_label = match mode {
            InstallMode::Fresh => "Fresh installation",
            InstallMode::Update => "Settings preserved",
            InstallMode::Clean => "Clean installation",
        }
        .to_string();

        if is_preview {
            let stages = [
                (20u8, "Extracting installation package…"),
                (45, "Stopping active Secure VPN services…"),
                (75, &format!("Installing Secure VPN v{APP_VERSION}…")),
                (94, "Creating shortcuts and registering application…"),
            ];
            for (pct, label) in stages {
                let _ = proxy.send_event(UserEvent::Progress {
                    percent: pct,
                    stage: label.to_string(),
                });
                thread::sleep(Duration::from_millis(450));
            }
            let _ = proxy.send_event(UserEvent::Complete {
                install_dir,
                mode_label,
            });
            return;
        }

        let _ = proxy.send_event(UserEvent::Progress {
            percent: 14,
            stage: "Extracting installation package…".into(),
        });

        let exe = match std::env::current_exe() {
            Ok(p) => p,
            Err(e) => {
                let _ = proxy.send_event(UserEvent::Failed(format!(
                    "Could not resolve installer path: {e}"
                )));
                return;
            }
        };

        let payload_path = temp_payload_path();
        if let Err(err) = extract_embedded_payload(&exe, &payload_path) {
            let _ = proxy.send_event(UserEvent::Failed(err));
            return;
        }

        let _ = proxy.send_event(UserEvent::Progress {
            percent: 30,
            stage: "Stopping active Secure VPN services…".into(),
        });

        let done_flag = Arc::new(AtomicBool::new(false));
        let done_ticker = done_flag.clone();
        let proxy_ticker = proxy.clone();
        thread::spawn(move || {
            let steps: &[(u8, &str, u64)] = &[
                (42, "Replacing application binaries…", 700),
                (58, "Installing sing-box & Xray engines…", 900),
                (74, "Updating Iran GEO routing rule-sets…", 1100),
                (85, "Registering shortcuts & uninstall entry…", 1200),
                (92, "Finalizing Secure VPN installation…", 1400),
            ];
            for &(pct, stage, delay) in steps {
                thread::sleep(Duration::from_millis(delay));
                if done_ticker.load(Ordering::SeqCst) {
                    return;
                }
                let _ = proxy_ticker.send_event(UserEvent::Progress {
                    percent: pct,
                    stage: stage.to_string(),
                });
            }
        });

        let nsis_args = build_nsis_silent_args(&install_dir, mode, desktop_shortcut);
        let run_result = run_nsis_raw(&payload_path, &nsis_args, true);
        done_flag.store(true, Ordering::SeqCst);
        cleanup_temp_file_retry(&payload_path);

        match run_result {
            Ok(0) => {
                let _ = proxy.send_event(UserEvent::Progress {
                    percent: 100,
                    stage: "Installation complete!".into(),
                });
                thread::sleep(Duration::from_millis(220));
                let _ = proxy.send_event(UserEvent::Complete {
                    install_dir,
                    mode_label,
                });
            }
            Ok(code) => {
                let _ = proxy.send_event(UserEvent::Failed(format!(
                    "The installer exited with code {code}. Please ensure Secure VPN is closed and you have Administrator permissions."
                )));
            }
            Err(err) => {
                let _ = proxy.send_event(UserEvent::Failed(err));
            }
        }
    });
}

fn main() {
    let raw_args = extract_raw_cmdline_args();
    let cli_mode = parse_cli_mode(&raw_args);

    // 1. Silent / Passive fast-path (e.g. `/S /UPDATE /R` from in-app silent updater):
    //    Never creates a window or initializes WebView2.
    if let CliMode::SilentPassthrough(args) = cli_mode {
        let code = run_payload_passthrough(&args, true);
        std::process::exit(code);
    }

    let preview_mode = match cli_mode {
        CliMode::Preview(p) => Some(p),
        _ => None,
    };

    // 2. Prevent duplicate Setup windows in normal interactive launches.
    if preview_mode.is_none() && focus_existing_setup_window() {
        return;
    }

    // 3. Fallback seamlessly to the embedded dark NSIS installer if WebView2 Runtime is missing.
    if preview_mode.is_none() && !is_webview2_installed() {
        let code = run_payload_passthrough(&raw_args, false);
        std::process::exit(code);
    }

    let initial_state = build_initial_state(preview_mode);
    let initial_json = serde_json::to_string(&initial_state).unwrap_or_else(|_| "{}".into());
    let rendered_html = HTML_TEMPLATE
        .replace("{{VERSION}}", APP_VERSION)
        .replace("{{ICON_DATA_URI}}", ICON_DATA_URI)
        .replace("{{INITIAL_STATE_JSON}}", &initial_json);

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let window = WindowBuilder::new()
        .with_title(WINDOW_TITLE)
        .with_inner_size(LogicalSize::new(WINDOW_WIDTH, WINDOW_HEIGHT))
        .with_resizable(false)
        .with_decorations(false)
        .with_visible(false)
        .with_undecorated_shadow(true)
        .build(&event_loop)
        .expect("failed to build setup window");

    // Center window on primary monitor cleanly before showing
    if let Some(monitor) = window
        .current_monitor()
        .or_else(|| window.primary_monitor())
    {
        let scale = monitor.scale_factor();
        let m_pos = monitor.position();
        let m_size = monitor.size();
        let win_w = (WINDOW_WIDTH * scale) as i32;
        let win_h = (WINDOW_HEIGHT * scale) as i32;
        let x = m_pos.x + (m_size.width as i32 - win_w) / 2;
        let y = m_pos.y + (m_size.height as i32 - win_h) / 2;
        window.set_outer_position(LogicalPosition::new(x as f64 / scale, y as f64 / scale));
    }

    apply_window_polish(window.hwnd());

    // Keep WebView2 user-data directory inside %TEMP% so running Setup from Downloads
    // never clutters the user's folder with `*.WebView2`.
    let wv_data_dir = std::env::temp_dir().join("SecureVPN-Setup-WebView2");
    let _ = std::fs::create_dir_all(&wv_data_dir);
    let mut web_context = WebContext::new(Some(wv_data_dir));

    let ipc_proxy = proxy.clone();
    let webview_res = WebViewBuilder::new_with_web_context(&mut web_context)
        .with_background_color((10, 14, 23, 255))
        .with_devtools(false)
        .with_html(rendered_html)
        .with_ipc_handler(move |req| {
            let _ = ipc_proxy.send_event(UserEvent::Ipc(req.body().to_string()));
        })
        .build(&window);

    let webview = match webview_res {
        Ok(wv) => wv,
        Err(_) => {
            drop(window);
            let code = run_payload_passthrough(&raw_args, false);
            std::process::exit(code);
        }
    };

    // Safety fallback: reveal window after 400ms even if ready IPC is delayed
    let reveal_proxy = proxy.clone();
    thread::spawn(move || {
        thread::sleep(Duration::from_millis(400));
        let _ = reveal_proxy.send_event(UserEvent::RevealFallback);
    });

    let mut revealed = false;
    let mut installing = false;
    let is_preview = preview_mode.is_some();
    let mut webview_slot = Some(webview);
    let mut window_slot = Some(window);

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                if !installing {
                    *control_flow = ControlFlow::Exit;
                }
            }
            Event::UserEvent(UserEvent::RevealFallback) => {
                if !revealed {
                    revealed = true;
                    if let Some(w) = window_slot.as_ref() {
                        w.set_visible(true);
                        w.set_focus();
                    }
                }
            }
            Event::UserEvent(UserEvent::Ipc(raw)) => {
                if let Ok(cmd) = serde_json::from_str::<IpcCommand>(&raw) {
                    match cmd {
                        IpcCommand::Ready => {
                            if !revealed {
                                revealed = true;
                                if let Some(w) = window_slot.as_ref() {
                                    w.set_visible(true);
                                    w.set_focus();
                                }
                            }
                        }
                        IpcCommand::Drag => {
                            if let Some(w) = window_slot.as_ref() {
                                let _ = w.drag_window();
                            }
                        }
                        IpcCommand::Minimize => {
                            if let Some(w) = window_slot.as_ref() {
                                w.set_minimized(true);
                            }
                        }
                        IpcCommand::Close => {
                            if !installing {
                                *control_flow = ControlFlow::Exit;
                            }
                        }
                        IpcCommand::Browse { current_dir } => {
                            let mut dlg = rfd::FileDialog::new()
                                .set_title("Choose Secure VPN install folder");
                            if let Some(w) = window_slot.as_ref() {
                                dlg = dlg.set_parent(w);
                            }
                            let cur = PathBuf::from(&current_dir);
                            if cur.exists() {
                                dlg = dlg.set_directory(&cur);
                            } else if let Some(parent) = cur.parent() {
                                if parent.exists() {
                                    dlg = dlg.set_directory(parent);
                                }
                            }
                            if let Some(picked) = dlg.pick_folder() {
                                let normalized = normalize_browse_folder(&picked);
                                let json_dir =
                                    serde_json::to_string(&normalized.to_string_lossy().as_ref())
                                        .unwrap_or_else(|_| "\"\"".into());
                                if let Some(wv) = webview_slot.as_ref() {
                                    let _ = wv.evaluate_script(&format!(
                                        "window.__onFolderPicked({json_dir});"
                                    ));
                                }
                            }
                        }
                        IpcCommand::Install {
                            install_dir,
                            mode,
                            desktop_shortcut,
                        } => {
                            if installing {
                                return;
                            }
                            installing = true;
                            let parsed_mode = match mode.as_str() {
                                "clean" => InstallMode::Clean,
                                "update" => InstallMode::Update,
                                _ => InstallMode::Fresh,
                            };
                            spawn_install_worker(
                                proxy.clone(),
                                install_dir,
                                parsed_mode,
                                desktop_shortcut,
                                is_preview,
                            );
                        }
                        IpcCommand::Launch { install_dir } => {
                            // Tear down Setup's own WebView2 cleanly BEFORE launching Secure VPN
                            // so GPU overlay hooks (e.g. RTSS/MSI Afterburner) never race between
                            // two overlapping msedgewebview2.exe instances.
                            if let Some(w) = window_slot.as_ref() {
                                w.set_visible(false);
                            }
                            webview_slot.take();
                            window_slot.take();
                            if !is_preview {
                                thread::sleep(Duration::from_millis(250));
                                let _ = launch_installed_app(&install_dir);
                            }
                            *control_flow = ControlFlow::Exit;
                        }
                    }
                }
            }
            Event::UserEvent(UserEvent::Progress { percent, stage }) => {
                let stage_json = serde_json::to_string(&stage).unwrap_or_else(|_| "\"\"".into());
                if let Some(wv) = webview_slot.as_ref() {
                    let _ = wv.evaluate_script(&format!(
                        "window.__onInstallProgress({percent}, {stage_json});"
                    ));
                }
            }
            Event::UserEvent(UserEvent::Complete {
                install_dir,
                mode_label,
            }) => {
                installing = false;
                let dir_json =
                    serde_json::to_string(&install_dir).unwrap_or_else(|_| "\"\"".into());
                let mode_json =
                    serde_json::to_string(&mode_label).unwrap_or_else(|_| "\"\"".into());
                if let Some(wv) = webview_slot.as_ref() {
                    let _ = wv.evaluate_script(&format!(
                        "window.__onInstallComplete({dir_json}, {mode_json});"
                    ));
                }
            }
            Event::UserEvent(UserEvent::Failed(message)) => {
                installing = false;
                let err_json = serde_json::to_string(&message).unwrap_or_else(|_| "\"\"".into());
                if let Some(wv) = webview_slot.as_ref() {
                    let _ = wv.evaluate_script(&format!("window.__onInstallError({err_json});"));
                }
            }
            _ => {}
        }
    });
}
