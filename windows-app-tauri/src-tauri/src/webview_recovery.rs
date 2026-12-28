//! Windows WebView2 crash detection and seamless self-healing recovery.
//!
//! Third-party GPU overlay injectors (such as RivaTuner Statistics Server / `RTSSHooks64.dll`,
//! MSI Afterburner, Discord Overlay, or GPU driver TDR resets) can occasionally trigger an
//! access violation inside `msedgewebview2.exe`, firing `BROWSER_PROCESS_EXITED` and leaving
//! the native Tauri window stuck on a blank screen while the VPN backend keeps running.
//!
//! This module listens to `ICoreWebView2::add_ProcessFailed` and automatically recovers:
//! - On renderer crashes: reloads the page cleanly.
//! - On browser-process exits: destroys and recreates the `"main"` WebviewWindow without
//!   exiting the app or dropping active VPN / Hotspot tunnels.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tauri::Manager;

const MAX_AUTO_RECOVERIES_PER_WINDOW: u32 = 4;
const RECOVERY_WINDOW_SECS: u64 = 60;

#[derive(Default)]
pub struct WebViewRecoveryState {
    recreating: AtomicBool,
    burst_count: AtomicU32,
    burst_window_start_sec: AtomicU64,
}

impl WebViewRecoveryState {
    pub fn is_recreating(&self) -> bool {
        self.recreating.load(Ordering::SeqCst)
    }

    pub fn try_begin_recovery(&self, manual: bool, now_sec: u64) -> bool {
        if self
            .recreating
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            return false;
        }
        if manual {
            self.burst_count.store(0, Ordering::SeqCst);
            self.burst_window_start_sec.store(now_sec, Ordering::SeqCst);
            return true;
        }
        let start = self.burst_window_start_sec.load(Ordering::SeqCst);
        if start == 0 || now_sec.saturating_sub(start) >= RECOVERY_WINDOW_SECS {
            self.burst_window_start_sec.store(now_sec, Ordering::SeqCst);
            self.burst_count.store(1, Ordering::SeqCst);
            return true;
        }
        let count = self.burst_count.fetch_add(1, Ordering::SeqCst) + 1;
        if count > MAX_AUTO_RECOVERIES_PER_WINDOW {
            self.recreating.store(false, Ordering::SeqCst);
            return false;
        }
        true
    }

    pub fn finish_recovery(&self) {
        self.recreating.store(false, Ordering::SeqCst);
    }
}

fn now_epoch_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[cfg(windows)]
pub fn attach_webview_crash_recovery(app: &tauri::AppHandle, window: &tauri::WebviewWindow) {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED,
        COREWEBVIEW2_PROCESS_FAILED_KIND_FRAME_RENDER_PROCESS_EXITED,
        COREWEBVIEW2_PROCESS_FAILED_KIND_GPU_PROCESS_EXITED,
        COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED,
        COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_UNRESPONSIVE,
    };
    use webview2_com::ProcessFailedEventHandler;

    let app_handle = app.clone();
    let _ = window.with_webview(move |platform_webview| {
        let controller = platform_webview.controller();
        unsafe {
            let Ok(core) = controller.CoreWebView2() else {
                return;
            };
            let handler = ProcessFailedEventHandler::create(Box::new(move |sender, args| {
                let mut kind = COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED;
                if let Some(a) = args {
                    let _ = a.ProcessFailedKind(&mut kind);
                }

                if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_GPU_PROCESS_EXITED {
                    eprintln!("[WebViewRecovery] GPU subprocess exited; Chromium will auto-restart it.");
                    return Ok(());
                }

                if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED
                    || kind == COREWEBVIEW2_PROCESS_FAILED_KIND_FRAME_RENDER_PROCESS_EXITED
                    || kind == COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_UNRESPONSIVE
                {
                    eprintln!("[WebViewRecovery] Renderer failed (kind={}); reloading WebView2...", kind.0);
                    if let Some(wv) = sender {
                        if wv.Reload().is_ok() {
                            return Ok(());
                        }
                    }
                    recreate_main_window(app_handle.clone(), false);
                    return Ok(());
                }

                if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED {
                    eprintln!("[WebViewRecovery] WebView2 browser process exited unexpectedly; recreating main window...");
                    recreate_main_window(app_handle.clone(), false);
                }
                Ok(())
            }));

            let mut token = 0i64;
            let _ = core.add_ProcessFailed(&handler, &mut token);
        }
    });
}

#[cfg(not(windows))]
pub fn attach_webview_crash_recovery(_app: &tauri::AppHandle, _window: &tauri::WebviewWindow) {}

/// Destroys a crashed or blank `"main"` WebviewWindow and recreates it cleanly without
/// terminating the app or interrupting active VPN / Hotspot tunnels.
pub fn recreate_main_window(app: tauri::AppHandle, manual: bool) {
    let Some(state) = app.try_state::<WebViewRecoveryState>() else {
        return;
    };
    if !state.try_begin_recovery(manual, now_epoch_secs()) {
        eprintln!("[WebViewRecovery] Recovery skipped (already in progress or rate-limited).");
        return;
    }

    tauri::async_runtime::spawn(async move {
        if let Some(old) = app.get_webview_window("main") {
            let _ = old.hide();
            let _ = old.destroy();
        }

        // Allow Windows & any injected overlay hook (e.g. RTSSHooks64) to release the
        // dead WebView2 process handles before spawning a fresh WebView2 instance.
        tokio::time::sleep(Duration::from_millis(450)).await;

        let build_res = if let Some(cfg) = app.config().app.windows.first() {
            tauri::WebviewWindowBuilder::from_config(&app, cfg)
                .and_then(|builder| builder.build())
        } else {
            tauri::WebviewWindowBuilder::new(
                &app,
                "main",
                tauri::WebviewUrl::App("index.html".into()),
            )
            .title("Secure VPN")
            .inner_size(1000.0, 720.0)
            .min_inner_size(800.0, 600.0)
            .decorations(false)
            .shadow(true)
            .build()
        };

        match build_res {
            Ok(win) => {
                attach_webview_crash_recovery(&app, &win);
                let _ = win.set_skip_taskbar(false);
                let _ = win.show();
                let _ = win.unminimize();
                let _ = win.set_focus();
                eprintln!("[WebViewRecovery] Main window recovered successfully.");
            }
            Err(err) => {
                eprintln!("[WebViewRecovery] Failed to recreate main window: {err}");
            }
        }

        tokio::time::sleep(Duration::from_millis(150)).await;
        if let Some(state) = app.try_state::<WebViewRecoveryState>() {
            state.finish_recovery();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rate_limits_auto_recoveries_and_resets_after_cooldown() {
        let s = WebViewRecoveryState::default();
        for i in 0..MAX_AUTO_RECOVERIES_PER_WINDOW {
            assert!(s.try_begin_recovery(false, 1000 + i as u64));
            // Duplicate concurrent trigger is blocked while recreating
            assert!(!s.try_begin_recovery(false, 1000 + i as u64));
            s.finish_recovery();
        }
        // Exceeding burst limit inside 60s window blocks further auto loops
        assert!(!s.try_begin_recovery(false, 1010));
        assert!(!s.is_recreating());

        // Manual tray recovery always works and resets burst window
        assert!(s.try_begin_recovery(true, 1015));
        s.finish_recovery();

        // Cooldown expiry resets auto recovery budget cleanly
        assert!(s.try_begin_recovery(false, 1015 + RECOVERY_WINDOW_SECS));
        s.finish_recovery();
    }
}
