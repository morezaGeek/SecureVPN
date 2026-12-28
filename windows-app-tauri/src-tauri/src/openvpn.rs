//! Tauri OpenVPN bridge powered by `securevpn_core::openvpn`.
//! Spawns official OpenVPN (bundled Wintun runtime on Windows or OS OpenVPN on Linux),
//! drives the loopback Management Interface v3 for credentials, connection state,
//! live bytecount bandwidth stats, and graceful SIGTERM teardown.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use securevpn_core::openvpn::{
    spawn_openvpn, OpenVpnEvent, OpenVpnLaunchOptions, OpenVpnSessionHandle, ParsedOvpnSummary,
};
use serde_json::Value;
use tauri::{AppHandle, Emitter};
use tokio::sync::Mutex;

use crate::state::{VpnLog, VpnState};

#[cfg(windows)]
pub const OPENVPN_ADAPTER_NAME: &str = "SecureVPN-OVPN";
#[cfg(not(windows))]
pub const OPENVPN_ADAPTER_NAME: &str = "svpn-ovpn0";

pub fn resolve_openvpn_binary(app: &AppHandle) -> Result<PathBuf, String> {
    #[cfg(windows)]
    {
        if let Ok(p) = crate::commands::resolve_binary(app, "openvpn/openvpn.exe") {
            return Ok(p);
        }
        let system_candidates = [
            PathBuf::from(r"C:\Program Files\OpenVPN\bin\openvpn.exe"),
            PathBuf::from(r"C:\Program Files (x86)\OpenVPN\bin\openvpn.exe"),
        ];
        for c in system_candidates {
            if c.is_file() {
                return Ok(c);
            }
        }
        Err("OpenVPN binary (`openvpn.exe`) not found in bundled resources or C:\\Program Files\\OpenVPN\\bin\\.".into())
    }
    #[cfg(not(windows))]
    {
        let _ = app;
        securevpn_core::linux_net::find_linux_binary(&["openvpn"]).ok_or_else(|| {
            "OpenVPN is not installed. Install it via `sudo apt install openvpn` (Debian/Ubuntu) or `sudo dnf install openvpn` (RHEL/Fedora).".into()
        })
    }
}

pub async fn detect_openvpn_version(bin: &Path) -> Option<String> {
    let mut cmd = tokio::process::Command::new(bin);
    cmd.arg("--version");
    #[cfg(windows)]
    {
        cmd.creation_flags(0x0800_0000);
    }
    let out = tokio::time::timeout(Duration::from_secs(3), cmd.output())
        .await
        .ok()?
        .ok()?;
    let text = format!(
        "{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("OpenVPN ") {
            let ver = rest.split_whitespace().next()?.trim();
            if !ver.is_empty() {
                return Some(ver.to_string());
            }
        }
    }
    None
}

pub async fn start_openvpn_tunnel(
    app: AppHandle,
    bin_path: PathBuf,
    profile: &Value,
    is_running: Arc<AtomicBool>,
    vpn_state_arc: Arc<Mutex<VpnState>>,
    session_id: Arc<AtomicU64>,
    session: u64,
) -> Result<(OpenVpnSessionHandle, ParsedOvpnSummary, Option<String>), String> {
    let ovpn_cfg = profile.get("openvpnConfig");
    let ovpn_content = ovpn_cfg
        .and_then(|c| c.get("ovpnContent"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "OpenVPN profile is missing `.ovpn` configuration content".to_string())?
        .to_string();

    let username = profile
        .get("username")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let password = profile
        .get("password")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let key_passphrase = ovpn_cfg
        .and_then(|c| c.get("keyPassphrase"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let bypass_private_ips = profile
        .get("bypassPrivateIps")
        .and_then(Value::as_bool)
        .unwrap_or(true);

    let work_dir = std::env::temp_dir().join("SecureVPN-openvpn");
    let opts = OpenVpnLaunchOptions {
        ovpn_content,
        username,
        password,
        key_passphrase,
        bypass_private_ips,
        adapter_name: OPENVPN_ADAPTER_NAME.to_string(),
        work_dir,
    };

    let (ready_tx, ready_rx) = tokio::sync::oneshot::channel::<Result<Option<String>, String>>();
    let ready_tx_slot = Arc::new(std::sync::Mutex::new(Some(ready_tx)));
    let last_bytes = Arc::new(std::sync::Mutex::new((0u64, 0u64, Instant::now())));

    let app_cb = app.clone();
    let vpn_state_cb = vpn_state_arc.clone();
    let is_running_cb = is_running.clone();
    let session_cb = session_id.clone();

    let (handle, summary) = spawn_openvpn(&bin_path, opts, move |ev| {
        if session_cb.load(Ordering::SeqCst) != session {
            return;
        }
        match ev {
            OpenVpnEvent::Log { level, message } => {
                let _ = app_cb.emit(
                    "vpn:log",
                    VpnLog {
                        level,
                        message,
                        timestamp: chrono::Utc::now().timestamp_millis() as u64,
                    },
                );
            }
            OpenVpnEvent::State {
                state,
                detail,
                local_ip,
                remote_ip: _,
            } => {
                if state == "CONNECTED" {
                    if let Some(tx) = ready_tx_slot.lock().ok().and_then(|mut g| g.take()) {
                        let _ = tx.send(Ok(local_ip.clone()));
                    }
                    let app_s = app_cb.clone();
                    let st_arc = vpn_state_cb.clone();
                    let lip = local_ip.clone();
                    tokio::spawn(async move {
                        let mut s = st_arc.lock().await;
                        if let Some(ip) = lip {
                            s.stats.private_ip = ip;
                        }
                        let _ = app_s.emit("vpn:stateChanged", s.clone());
                    });
                } else {
                    let _ = app_cb.emit(
                        "vpn:log",
                        VpnLog {
                            level: "info".into(),
                            message: if detail.is_empty() {
                                format!("[OpenVPN] State: {state}")
                            } else {
                                format!("[OpenVPN] State: {state} ({detail})")
                            },
                            timestamp: chrono::Utc::now().timestamp_millis() as u64,
                        },
                    );
                }
            }
            OpenVpnEvent::ByteCount {
                bytes_in,
                bytes_out,
            } => {
                let (dl_speed, ul_speed, d_in, d_out) = {
                    let mut guard = last_bytes.lock().unwrap_or_else(|e| e.into_inner());
                    let dt = guard.2.elapsed().as_secs_f64().max(0.2);
                    let di = bytes_in.saturating_sub(guard.0);
                    let do_ = bytes_out.saturating_sub(guard.1);
                    let ds = (di as f64 / dt) as u64;
                    let us = (do_ as f64 / dt) as u64;
                    *guard = (bytes_in, bytes_out, Instant::now());
                    (ds, us, di, do_)
                };
                if d_in > 0 || d_out > 0 {
                    tokio::task::spawn_blocking(move || {
                        crate::usage_history::record_traffic_delta(d_in, d_out, 1);
                    });
                }
                let app_s = app_cb.clone();
                let st_arc = vpn_state_cb.clone();
                let sess_chk = session_cb.clone();
                tokio::spawn(async move {
                    if sess_chk.load(Ordering::SeqCst) != session {
                        return;
                    }
                    let mut s = st_arc.lock().await;
                    if s.status == "connected" {
                        s.stats.total_downloaded = bytes_in;
                        s.stats.total_uploaded = bytes_out;
                        s.stats.download_speed = dl_speed;
                        s.stats.upload_speed = ul_speed;
                        let _ = app_s.emit("vpn:stateChanged", s.clone());
                    }
                });
            }
            OpenVpnEvent::AuthFailed(msg) => {
                if let Some(tx) = ready_tx_slot.lock().ok().and_then(|mut g| g.take()) {
                    let _ = tx.send(Err(msg.clone()));
                }
                let _ = app_cb.emit(
                    "vpn:log",
                    VpnLog {
                        level: "error".into(),
                        message: msg,
                        timestamp: chrono::Utc::now().timestamp_millis() as u64,
                    },
                );
            }
            OpenVpnEvent::Exited(code) => {
                if let Some(tx) = ready_tx_slot.lock().ok().and_then(|mut g| g.take()) {
                    let _ = tx.send(Err(format!("OpenVPN exited before connecting (code {code})")));
                }
                if is_running_cb.load(Ordering::SeqCst)
                    && session_cb.load(Ordering::SeqCst) == session
                {
                    is_running_cb.store(false, Ordering::SeqCst);
                    let app_s = app_cb.clone();
                    let st_arc = vpn_state_cb.clone();
                    tokio::spawn(async move {
                        let snap = {
                            let mut s = st_arc.lock().await;
                            s.status = "disconnected".into();
                            s.clone()
                        };
                        let _ = app_s.emit("vpn:stateChanged", snap);
                    });
                }
            }
        }
    })
    .await?;

    if !summary.stripped_directives.is_empty() {
        let _ = app.emit(
            "vpn:log",
            VpnLog {
                level: "warning".into(),
                message: format!(
                    "[OpenVPN] Stripped restricted directives for security: {}",
                    summary.stripped_directives.join(", ")
                ),
                timestamp: chrono::Utc::now().timestamp_millis() as u64,
            },
        );
    }

    // Wait up to 25 seconds for OpenVPN CONNECTED state (or early auth/exit failure)
    match tokio::time::timeout(Duration::from_secs(25), ready_rx).await {
        Ok(Ok(Ok(local_ip))) => Ok((handle, summary, local_ip)),
        Ok(Ok(Err(err))) => {
            handle.request_stop();
            handle.cleanup_files();
            Err(err)
        }
        Ok(Err(_)) => {
            handle.request_stop();
            handle.cleanup_files();
            Err("OpenVPN process terminated unexpectedly during handshake".into())
        }
        Err(_) => {
            handle.request_stop();
            handle.cleanup_files();
            Err("OpenVPN connection timed out after 25 seconds".into())
        }
    }
}
