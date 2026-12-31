mod system_proxy;
mod latency;
mod update_transfer;
mod autostart;
mod commands;
mod core_process;
mod core_updater;
mod hotspot;
mod hotspot_diag;
mod rules_updater;
pub mod iran_ips;
mod openconnect;
mod openvpn;
mod ipv6;
mod kill_switch;
mod ikev2;
mod usage_history;
mod singbox;
mod state;
mod updater;
mod webview_recovery;
mod xray;

use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use tauri::menu::{IsMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Emitter, Manager};
use tokio::sync::Mutex;

use crate::commands::*;
use crate::state::VpnState;

fn show_main_window<R: tauri::Runtime>(app: &tauri::AppHandle<R>) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.set_skip_taskbar(false);
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app_state = AppState {
        vpn_state: Arc::new(Mutex::new(VpnState::default())),
        active_pid: Arc::new(Mutex::new(None)),
        active_pids: Arc::new(Mutex::new(Vec::new())),
        tracked_pids: Arc::new(std::sync::Mutex::new(Vec::new())),
        ipv6_block: Mutex::new(None),
        kill_switch: Mutex::new(None),
        ikev2_active: Arc::new(AtomicBool::new(false)),
        lan_fw_active: Arc::new(AtomicBool::new(false)),
        openconnect_active: Arc::new(AtomicBool::new(false)),
        openconnect_server_ip: Arc::new(std::sync::Mutex::new(None)),
        openvpn_handle: Mutex::new(None),
        smart_failover_enabled: Arc::new(AtomicBool::new(false)),
        failover_probing: Arc::new(AtomicBool::new(false)),
        is_running: Arc::new(AtomicBool::new(false)),
        session: Arc::new(std::sync::atomic::AtomicU64::new(0)),
        original_ip: Arc::new(Mutex::new(None)),
        minimize_to_tray_only: Arc::new(AtomicBool::new(false)),
    };

    tauri::Builder::default()
        // Detect a relaunch before setup can alter proxy settings or start another VPN.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_main_window(app);
        }))
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_process::init())
        .manage(app_state)
        .manage(updater::UpdateState::default())
        .manage(core_updater::CoreUpdateState::default())
        .manage(rules_updater::RulesUpdateState::default())
        .manage(hotspot::HotspotManager::default())
        .manage(hotspot_diag::HotspotDiagnostics::default())
        .manage(commands::PingTestState::default())
        .manage(webview_recovery::WebViewRecoveryState::default())
        .setup(|app| {
            // Attach Windows WebView2 ProcessFailed self-healing handler to main window
            if let Some(main_win) = app.get_webview_window("main") {
                webview_recovery::attach_webview_crash_recovery(app.handle(), &main_win);
            }
            // Restore original Windows proxy settings on startup (clean recovery after crash/power loss)
            crate::system_proxy::restore_system_proxy();
            // Terminate any orphaned Secure VPN sing-box/xray left behind by an installer kill or crash
            // (prevents BoltDB cache-file lock timeouts on first connect) and clean legacy install-dir cache.db.
            crate::core_process::cleanup_orphaned_core_processes(&[]);
            crate::core_process::cleanup_legacy_install_dir_cache_db();

            // Pre-fetch direct Original IP in parallel right at startup before the user connects.
            {
                let state = app.state::<AppState>();
                let orig_ip = state.original_ip.clone();
                let is_running = state.is_running.clone();
                tauri::async_runtime::spawn(async move {
                    commands::prefetch_original_ip(orig_ip, is_running).await;
                });
            }

            // Build Initial Tray Menu
            let start_item = MenuItem::with_id(app, "start_vpn", "Start VPN", true, None::<&str>)?;
            let stop_item = MenuItem::with_id(app, "stop_vpn", "Stop VPN", false, None::<&str>)?;
            let sep1 = PredefinedMenuItem::separator(app)?;
            let empty_profile = MenuItem::with_id(app, "no_profiles", "No profiles configured", false, None::<&str>)?;
            let empty_profile_refs: Vec<&dyn IsMenuItem<tauri::Wry>> = vec![&empty_profile];
            let connect_submenu = Submenu::with_items(app, "Connect", true, &empty_profile_refs)?;
            let sep2 = PredefinedMenuItem::separator(app)?;
            let show_item = MenuItem::with_id(app, "show", "Show Secure VPN", true, None::<&str>)?;
            let reload_item = MenuItem::with_id(app, "reload_window", "Reload Window", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;

            let tray_menu = Menu::with_items(
                app,
                &[
                    &start_item,
                    &stop_item,
                    &sep1,
                    &connect_submenu,
                    &sep2,
                    &show_item,
                    &reload_item,
                    &quit_item,
                ],
            )?;

            let tray_icon = tauri::image::Image::from_bytes(include_bytes!("../icons/tray-light.png"))
                .or_else(|_| tauri::image::Image::from_bytes(include_bytes!("../icons/32x32.png")))
                .ok();

            let mut tray_builder = TrayIconBuilder::with_id("main-tray")
                .menu(&tray_menu)
                .show_menu_on_left_click(false);

            if let Some(ic) = tray_icon {
                tray_builder = tray_builder.icon(ic);
            } else if let Some(def_ic) = app.default_window_icon() {
                tray_builder = tray_builder.icon(def_ic.clone());
            }

            let _tray = tray_builder
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => {
                        show_main_window(app);
                    }
                    "reload_window" => {
                        webview_recovery::recreate_main_window(app.clone(), true);
                    }
                    "quit" => {
                        commands::shutdown_cleanup_sync(app);
                        app.exit(0);
                    }
                    "start_vpn" => {
                        let _ = app.emit("tray:connect", ());
                    }
                    "stop_vpn" => {
                        let _ = app.emit("tray:disconnect", ());
                    }
                    id if id.starts_with("profile:") => {
                        let profile_id = id.trim_start_matches("profile:").to_string();
                        let _ = app.emit("tray:selectProfile", profile_id);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    match event {
                        TrayIconEvent::Click {
                            button: MouseButton::Left,
                            button_state: MouseButtonState::Up,
                            ..
                        } | TrayIconEvent::DoubleClick {
                            button: MouseButton::Left,
                            ..
                        } => {
                            let app = tray.app_handle();
                            show_main_window(app);
                        }
                        _ => {}
                    }
                })
                .build(app)?;

            println!("Secure VPN Tauri Engine started successfully!");
            Ok(())
        })
        .on_window_event(|window, event| match event {
            tauri::WindowEvent::CloseRequested { .. } | tauri::WindowEvent::Destroyed => {
                let recreating = window
                    .app_handle()
                    .try_state::<webview_recovery::WebViewRecoveryState>()
                    .map(|s| s.is_recreating())
                    .unwrap_or(false);
                if !recreating {
                    commands::shutdown_cleanup_sync(window.app_handle());
                }
            }
            tauri::WindowEvent::Resized(_) => {
                if let Some(state) = window.app_handle().try_state::<AppState>() {
                    if state.minimize_to_tray_only.load(std::sync::atomic::Ordering::SeqCst)
                        && window.is_minimized().unwrap_or(false)
                    {
                        let _ = window.set_skip_taskbar(true);
                        let _ = window.hide();
                    }
                }
            }
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            app_minimize,
            app_set_minimize_to_tray_only,
            app_maximize,
            app_close,
            autostart::app_get_autostart,
            autostart::app_set_autostart,
            vpn_get_state,
            vpn_get_core_versions,
            vpn_connect,
            vpn_disconnect,
            vpn_set_smart_failover,
            vpn_probe_failover_candidates,
            vpn_is_elevated,
            openconnect_fetch_groups,
            singbox_test_latency,
            singbox_test_server_ping,
            tcp_ping,
            http_ping,
            singbox_test_profile_real_delay,
            singbox_batch_real_delay,
            cancel_ping_tests,
            subscription_fetch,
            tray_update_menu,
            open_external_url,
            fetch_original_ip,
            list_running_apps,
            get_local_lan_ips,
            usage_history::usage_get_history,
            usage_history::usage_clear_history,
            updater::app_check_update,
            updater::app_install_update,
            core_updater::core_check_updates,
            core_updater::core_install_update,
            rules_updater::rules_get_status,
            rules_updater::rules_check_updates,
            rules_updater::rules_install_update,
            hotspot::hotspot_get_status,
            hotspot::hotspot_list_adapters,
            hotspot::hotspot_check_prerequisites,
            hotspot::hotspot_start,
            hotspot::hotspot_stop,
            hotspot_diag::hotspot_get_diagnostics_status,
            hotspot_diag::hotspot_set_diagnostics_enabled,
            hotspot_diag::hotspot_export_diagnostics_log,
            hotspot_diag::hotspot_open_diagnostics_folder,
        ])
        .build(tauri::generate_context!())
        .expect("error while running tauri application")
        .run(|app_handle, event| {
            match event {
                tauri::RunEvent::ExitRequested { api, code, .. } => {
                    let recreating = app_handle
                        .try_state::<webview_recovery::WebViewRecoveryState>()
                        .map(|s| s.is_recreating())
                        .unwrap_or(false);
                    if code.is_none() && recreating {
                        api.prevent_exit();
                        return;
                    }
                    commands::shutdown_cleanup_sync(app_handle);
                }
                tauri::RunEvent::Exit => {
                    commands::shutdown_cleanup_sync(app_handle);
                }
                _ => {}
            }
        });
}
