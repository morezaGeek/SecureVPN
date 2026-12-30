use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use serde_json::{json, Value};
use tauri::{AppHandle, Emitter, Manager, State, Window};
use tokio::sync::Mutex;

use crate::ipv6::{prefer_ipv6, Ipv6Block};
use crate::openconnect::{spawn_openconnect, cleanup_openconnect_routes, fetch_openconnect_groups};
use crate::singbox::{build_singbox_batch_test_config, build_singbox_config_with_rules, resolve_hostname_to_ip, run_tcp_ping, spawn_singbox};
use crate::state::{VpnLog, VpnState, VpnStats};
use crate::xray::{ActiveEngine, build_xray_batch_test_config, build_xray_config, detect_core_version, extra_download_host, resolve_engine, spawn_xray};

pub struct AppState {
    pub vpn_state: Arc<Mutex<VpnState>>,
    pub active_pid: Arc<Mutex<Option<u32>>>,
    pub active_pids: Arc<Mutex<Vec<u32>>>,
    pub tracked_pids: Arc<std::sync::Mutex<Vec<u32>>>,
    pub(crate) ipv6_block: Mutex<Option<Ipv6Block>>,
    pub(crate) kill_switch: Mutex<Option<crate::kill_switch::WfpKillSwitch>>,
    pub ikev2_active: Arc<AtomicBool>,
    pub lan_fw_active: Arc<AtomicBool>,
    pub openconnect_active: Arc<AtomicBool>,
    pub openconnect_server_ip: Arc<std::sync::Mutex<Option<String>>>,
    pub openvpn_handle: Mutex<Option<securevpn_core::openvpn::OpenVpnSessionHandle>>,
    pub smart_failover_enabled: Arc<AtomicBool>,
    pub failover_probing: Arc<AtomicBool>,
    pub is_running: Arc<AtomicBool>,
    pub session: Arc<AtomicU64>,
    pub original_ip: Arc<Mutex<Option<String>>>,
    pub minimize_to_tray_only: Arc<AtomicBool>,
}

fn taskkill_pids_sync(pids: &[u32]) {
    let valid: Vec<u32> = pids.iter().copied().filter(|&p| p > 0).collect();
    if valid.is_empty() {
        return;
    }
    #[cfg(windows)]
    {
        let mut cmd = hidden_command("taskkill");
        cmd.args(["/F", "/T"]);
        for pid in valid {
            cmd.arg("/PID").arg(pid.to_string());
        }
        let _ = cmd.output();
    }
    #[cfg(unix)]
    {
        for pid in &valid {
            unsafe { libc::kill(*pid as libc::pid_t, libc::SIGTERM); }
        }
        std::thread::sleep(std::time::Duration::from_millis(120));
        for pid in &valid {
            unsafe { libc::kill(*pid as libc::pid_t, libc::SIGKILL); }
        }
    }
}

const LAN_FIREWALL_RULE_NAME: &str = "SecureVPN Allow LAN Proxy";

fn remove_lan_firewall_rule_sync() {
    #[cfg(windows)]
    {
        let _ = hidden_command("netsh")
            .args([
                "advfirewall",
                "firewall",
                "delete",
                "rule",
                &format!("name={LAN_FIREWALL_RULE_NAME}"),
            ])
            .output();
    }
}

fn add_lan_firewall_rule_sync(port: u16) -> Result<(), String> {
    #[cfg(windows)]
    {
        remove_lan_firewall_rule_sync();
        let out = hidden_command("netsh")
            .args([
                "advfirewall",
                "firewall",
                "add",
                "rule",
                &format!("name={LAN_FIREWALL_RULE_NAME}"),
                "dir=in",
                "action=allow",
                "protocol=TCP",
                &format!("localport={port}"),
                "profile=private",
            ])
            .output()
            .map_err(|e| format!("Failed to add LAN firewall rule: {e}"))?;
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
            return Err(if stderr.is_empty() {
                "Could not add Windows Firewall rule for Allow LAN (Administrator rights may be required)".into()
            } else {
                stderr
            });
        }
    }
    #[cfg(not(windows))]
    {
        let _ = port;
    }
    Ok(())
}

pub async fn kill_active_pids(state: &AppState) {
    let mut all: Vec<u32> = Vec::new();
    {
        let mut pids = state.active_pids.lock().await;
        all.extend(pids.drain(..));
    }
    {
        let mut primary = state.active_pid.lock().await;
        if let Some(pid) = primary.take() {
            if !all.contains(&pid) {
                all.push(pid);
            }
        }
    }
    if let Ok(mut tracked) = state.tracked_pids.lock() {
        for pid in tracked.drain(..) {
            if !all.contains(&pid) {
                all.push(pid);
            }
        }
    }
    if !all.is_empty() {
        let _ = tokio::task::spawn_blocking(move || taskkill_pids_sync(&all)).await;
    }
}

/// Immediately kills any PIDs currently registered in `tracked_pids` without waiting on async locks.
fn kill_tracked_pids_now(state: &AppState) -> Vec<u32> {
    if let Ok(mut tracked) = state.tracked_pids.lock() {
        tracked.drain(..).collect()
    } else {
        Vec::new()
    }
}

/// Synchronous cleanup safe to invoke from window close, tray quit, and process exit handlers.
/// Always stops any active VPN Wi-Fi Hotspot BEFORE tearing down the TUN adapter (zero-leak guarantee),
/// restores the user's original Windows proxy settings, and kills running core processes.
pub fn shutdown_cleanup_sync(app: &AppHandle) {
    if let Some(hs) = app.try_state::<crate::hotspot::HotspotManager>() {
        hs.clear_reconnect_intent();
        if hs.is_active() {
            let _ = hs.stop_sync_for_exit(app, Some("Secure VPN closing"));
        }
    }
    crate::system_proxy::restore_system_proxy();
    if let Some(state) = app.try_state::<AppState>() {
        state.session.fetch_add(1, Ordering::SeqCst);
        state.is_running.store(false, Ordering::SeqCst);
        if let Ok(mut ovpn) = state.openvpn_handle.try_lock() {
            if let Some(h) = ovpn.take() {
                h.request_stop();
                h.cleanup_files();
            }
        }
        let tracked = kill_tracked_pids_now(&state);
        taskkill_pids_sync(&tracked);
        if let Ok(mut block) = state.ipv6_block.try_lock() {
            block.take();
        }
        if let Ok(mut ks) = state.kill_switch.try_lock() {
            ks.take();
        }
        if state.lan_fw_active.swap(false, Ordering::SeqCst) {
            remove_lan_firewall_rule_sync();
        }
        if state.ikev2_active.swap(false, Ordering::SeqCst) {
            crate::ikev2::disconnect_ikev2_sync();
        }
        if state.openconnect_active.swap(false, Ordering::SeqCst) {
            let cached_ip = state.openconnect_server_ip.lock().ok().and_then(|mut g| g.take());
            cleanup_openconnect_routes(cached_ip.as_deref(), Some("SecureVPN"));
            kill_openconnect_processes_sync();
        }
    }
}

pub use crate::system_proxy::clear_app_system_proxy;

fn kill_openconnect_processes_sync() {
    #[cfg(windows)]
    {
        let _ = hidden_command("taskkill").args(["/F", "/IM", "openconnect.exe"]).output();
    }
    #[cfg(unix)]
    {
        let _ = hidden_command("pkill").args(["-x", "openconnect"]).output();
    }
}

fn hidden_command(program: &str) -> std::process::Command {
    let mut command = std::process::Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    command
}

#[tauri::command]
pub async fn app_minimize(window: Window, state: State<'_, AppState>) -> Result<(), String> {
    if state.minimize_to_tray_only.load(Ordering::SeqCst) {
        let _ = window.set_skip_taskbar(true);
        window.hide().map_err(|e| e.to_string())
    } else {
        let _ = window.set_skip_taskbar(false);
        window.minimize().map_err(|e| e.to_string())
    }
}

#[tauri::command]
pub async fn app_set_minimize_to_tray_only(
    window: Window,
    state: State<'_, AppState>,
    enabled: bool,
) -> Result<(), String> {
    state.minimize_to_tray_only.store(enabled, Ordering::SeqCst);
    if !enabled {
        let _ = window.set_skip_taskbar(false);
    }
    Ok(())
}

#[tauri::command]
pub async fn app_maximize(window: Window) -> Result<(), String> {
    if window.is_maximized().unwrap_or(false) {
        window.unmaximize().map_err(|e| e.to_string())
    } else {
        window.maximize().map_err(|e| e.to_string())
    }
}

#[tauri::command]
pub async fn app_close(window: Window, state: State<'_, AppState>) -> Result<(), String> {
    let app_handle = window.app_handle().clone();
    let app_for_hs = app_handle.clone();
    let _ = tokio::task::spawn_blocking(move || {
        if let Some(hs) = app_for_hs.try_state::<crate::hotspot::HotspotManager>() {
            hs.clear_reconnect_intent();
            if hs.is_active() {
                let _ = hs.stop_sync(&app_for_hs, Some("Secure VPN closing"));
            }
        }
    })
    .await;
    clear_app_system_proxy();
    if let Some(h) = state.openvpn_handle.lock().await.take() {
        h.request_stop();
        tokio::time::sleep(std::time::Duration::from_millis(250)).await;
        h.cleanup_files();
    }
    kill_active_pids(&state).await;
    state.is_running.store(false, Ordering::SeqCst);
    state.ipv6_block.lock().await.take();
    state.kill_switch.lock().await.take();
    if state.lan_fw_active.swap(false, Ordering::SeqCst) {
        remove_lan_firewall_rule_sync();
    }
    if state.ikev2_active.swap(false, Ordering::SeqCst) {
        crate::ikev2::disconnect_ikev2_sync();
    }
    window.close().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn vpn_get_core_versions(app: AppHandle) -> Result<Value, String> {
    let sb = match resolve_binary(&app, "singbox/sing-box.exe") {
        Ok(path) => detect_core_version(&path).await,
        Err(_) => None,
    };
    let xr = match resolve_binary(&app, "xray/xray.exe") {
        Ok(path) => detect_core_version(&path).await,
        Err(_) => None,
    };
    let ovpn = match crate::openvpn::resolve_openvpn_binary(&app) {
        Ok(path) => crate::openvpn::detect_openvpn_version(&path).await,
        Err(_) => None,
    };
    Ok(json!({
        "singbox": sb,
        "xray": xr,
        "openvpn": ovpn
    }))
}

pub fn resolve_binary(app: &AppHandle, rel_path: &str) -> Result<PathBuf, String> {
    let mut checked_paths: Vec<PathBuf> = Vec::new();

    // On Linux, transparently map Windows `.exe` names to installed Linux binaries first
    #[cfg(target_os = "linux")]
    {
        let linux_name = PathBuf::from(rel_path)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or(rel_path)
            .to_string();
        if let Some(found) = securevpn_core::linux_net::find_linux_binary(&[linux_name.as_str()]) {
            return Ok(found);
        }
    }

    // 1. Check relative to current executable
    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(exe_dir) = exe_path.parent() {
            let candidates = [
                exe_dir.join("resources").join(rel_path),
                exe_dir.join(rel_path),
                exe_dir.join("_up_").join("resources").join(rel_path),
                exe_dir.parent().unwrap_or(exe_dir).join("resources").join(rel_path),
                exe_dir.parent().unwrap_or(exe_dir).parent().unwrap_or(exe_dir).join("resources").join(rel_path),
                exe_dir.parent().unwrap_or(exe_dir).parent().unwrap_or(exe_dir).parent().unwrap_or(exe_dir).join("resources").join(rel_path),
            ];
            for p in candidates {
                if p.exists() {
                    println!("[BinaryFinder] Found binary at: {:?}", p);
                    return Ok(p);
                }
                checked_paths.push(p);
            }
        }
    }

    // 2. Check Tauri resource directory
    if let Ok(res_dir) = app.path().resource_dir() {
        let candidates = [
            res_dir.join("resources").join(rel_path),
            res_dir.join(rel_path),
            res_dir.join("_up_").join("resources").join(rel_path),
        ];
        for p in candidates {
            if p.exists() {
                println!("[BinaryFinder] Found binary at resource_dir: {:?}", p);
                return Ok(p);
            }
            checked_paths.push(p);
        }
    }

    // 3. Check CWD and workspace paths
    let workspace_candidates = [
        PathBuf::from("resources").join(rel_path),
        PathBuf::from("windows-app-tauri/resources").join(rel_path),
        PathBuf::from("H:/Antigravity Projects/VPN APP/windows-app-tauri/resources").join(rel_path),
        PathBuf::from("H:/Antigravity Projects/VPN APP/windows-app/resources").join(rel_path),
        PathBuf::from("C:/Program Files/Secure VPN/resources").join(rel_path),
    ];
    for p in workspace_candidates {
        if p.exists() {
            println!("[BinaryFinder] Found binary at workspace/installed: {:?}", p);
            return Ok(p);
        }
        checked_paths.push(p);
    }

    let checked_str = checked_paths
        .iter()
        .map(|p| p.display().to_string())
        .collect::<Vec<_>>()
        .join("; ");

    Err(format!("Binary '{}' not found. Checked: {}", rel_path, checked_str))
}

#[tauri::command]
pub async fn vpn_get_state(state: State<'_, AppState>) -> Result<VpnState, String> {
    let s = state.vpn_state.lock().await;
    Ok(s.clone())
}

#[tauri::command]
pub async fn vpn_is_elevated() -> Result<bool, String> {
    #[cfg(windows)]
    {
        let output = hidden_command("net")
            .arg("session")
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();

        match output {
            Ok(status) => Ok(status.success()),
            Err(_) => Ok(false),
        }
    }
    #[cfg(unix)]
    {
        let is_root = unsafe { libc::geteuid() } == 0;
        let has_daemon = std::path::Path::new(securevpn_core::rpc::DEFAULT_SOCKET_PATH).exists();
        Ok(is_root || has_daemon)
    }
}

#[tauri::command]
pub async fn vpn_connect(
    app: AppHandle,
    state: State<'_, AppState>,
    profile: Value,
) -> Result<Value, String> {
    if app.state::<crate::updater::UpdateState>().installing.load(Ordering::SeqCst) {
        return Ok(json!({ "success": false, "error": "Update installation is starting" }));
    }

    // Advance session ID FIRST so any in-flight connect or process monitor aborts immediately.
    let session = state.session.fetch_add(1, Ordering::SeqCst) + 1;
    state.failover_probing.store(false, Ordering::SeqCst);
    let smart_failover_requested = profile.get("smartFailover").and_then(Value::as_bool).unwrap_or(false);
    state.smart_failover_enabled.store(smart_failover_requested, Ordering::SeqCst);

    // Update UI state briefly without holding vpn_state.lock() across any I/O or subprocesses!
    {
        let mut s = state.vpn_state.lock().await;
        s.stats = VpnStats::default();
        s.status = "connecting".into();
        s.profile = Some(profile.clone());
    }

    // If Wi-Fi VPN Hotspot is currently active, stop it cleanly BEFORE tearing down the old TUN
    // adapter (remembering its config so we automatically re-bind it once the new tunnel is up).
    {
        let app_for_hs = app.clone();
        let _ = tokio::task::spawn_blocking(move || {
            if let Some(hs) = app_for_hs.try_state::<crate::hotspot::HotspotManager>() {
                if hs.mark_reconnect_intent().is_some() {
                    let _ = hs.stop_sync(&app_for_hs, Some("Re-binding hotspot to new VPN tunnel"));
                }
            }
        })
        .await;
    }

    // Teardown any existing connection cleanly before starting the new one.
    if let Some(h) = state.openvpn_handle.lock().await.take() {
        h.request_stop();
        tokio::time::sleep(std::time::Duration::from_millis(250)).await;
        h.cleanup_files();
    }
    kill_active_pids(&state).await;
    {
        let exclude = crate::core_process::snapshot_batch_test_pids();
        let _ = tokio::task::spawn_blocking(move || {
            crate::core_process::cleanup_orphaned_core_processes(&exclude);
        })
        .await;
    }
    state.kill_switch.lock().await.take();
    if state.lan_fw_active.swap(false, Ordering::SeqCst) {
        let _ = tokio::task::spawn_blocking(remove_lan_firewall_rule_sync).await;
    }
    if state.ikev2_active.swap(false, Ordering::SeqCst) {
        let _ = tokio::task::spawn_blocking(crate::ikev2::disconnect_ikev2_sync).await;
    }
    if state.openconnect_active.swap(false, Ordering::SeqCst) {
        let cached_ip = state.openconnect_server_ip.lock().ok().and_then(|mut g| g.take());
        let _ = tokio::task::spawn_blocking(move || {
            cleanup_openconnect_routes(cached_ip.as_deref(), Some("SecureVPN"));
            kill_openconnect_processes_sync();
        }).await;
    }

    if state.session.load(Ordering::SeqCst) != session {
        return Ok(json!({ "success": false, "error": "Connection cancelled" }));
    }

    let protocol = profile.get("protocol").and_then(|v| v.as_str()).unwrap_or("vless");
    let is_ikev2 = protocol == "ikev2";
    let is_openvpn = protocol == "openvpn";
    let uses_singbox = crate::singbox::is_singbox_protocol(protocol);
    let requested_mode = profile.get("connectionMode").and_then(|v| v.as_str()).unwrap_or("vpn");
    let is_proxy_mode = uses_singbox && requested_mode == "proxy";
    let kill_switch_requested = profile.get("killSwitch").and_then(Value::as_bool).unwrap_or(false);
    let allow_lan_requested = uses_singbox && profile.get("allowLan").and_then(Value::as_bool).unwrap_or(false);
    let lan_proxy_port: u16 = profile
        .get("lanProxyPort")
        .and_then(Value::as_u64)
        .and_then(|p| u16::try_from(p).ok())
        .filter(|&p| p >= 1024 && p != crate::system_proxy::APP_PROXY_PORT && p != 9090)
        .unwrap_or(10808);

    if !uses_singbox && requested_mode == "proxy" {
        let proto_name = if is_ikev2 {
            "IKEv2"
        } else if is_openvpn {
            "OpenVPN"
        } else {
            "OpenConnect"
        };
        let _ = app.emit("vpn:log", VpnLog {
            level: "info".into(),
            message: format!("{proto_name} requires VPN mode; connecting with VPN adapter"),
            timestamp: chrono::Utc::now().timestamp_millis() as u64,
        });
    }
    if !is_proxy_mode {
        crate::system_proxy::restore_system_proxy();
    }
    state.is_running.store(true, Ordering::SeqCst);

    // Route setup/validation errors through the same state cleanup as spawn errors.
    let spawn_res: Result<(u32, Vec<u32>, String, Option<String>), String> = async {
        {
            let mut block = state.ipv6_block.lock().await;
            // System Proxy mode does not create a TUN adapter or require IPv6 firewall blocking.
            // OpenConnect and native Windows IKEv2 configure IPv4 routing directly.
            if is_proxy_mode || (uses_singbox && prefer_ipv6(&profile)) {
                block.take();
            } else if block.is_none() {
                *block = Some(Ipv6Block::install()?);
            }
        }
        if is_ikev2 {
            let cfg = crate::ikev2::Ikev2Config::from_profile(&profile)?;
            let _ = app.emit("vpn:log", VpnLog {
                level: "info".into(),
                message: format!("Core: Windows Native IKEv2 (EAP-MSCHAPv2, AES-256 / SHA-256 / DH14 -> {})", cfg.server_address),
                timestamp: chrono::Utc::now().timestamp_millis() as u64,
            });
            let assigned_ip = crate::ikev2::connect_ikev2(&cfg).await?;
            state.ikev2_active.store(true, Ordering::SeqCst);

            if kill_switch_requested {
                let mut allowed_ips = Vec::new();
                let resolved = resolve_hostname_to_ip(&cfg.server_address).await;
                if let Ok(ip) = resolved.parse::<std::net::IpAddr>() {
                    allowed_ips.push(ip);
                }
                let mut allowed_locals = Vec::new();
                if let Ok(v4) = assigned_ip.parse::<std::net::Ipv4Addr>() {
                    allowed_locals.push(v4);
                }
                let ks_cfg = crate::kill_switch::KillSwitchConfig {
                    allow_lan: profile.get("bypassPrivateIps").and_then(Value::as_bool).unwrap_or(true),
                    allow_ikev2: true,
                    allowed_local_ipv4s: allowed_locals,
                    allowed_server_ips: allowed_ips,
                    allowed_app_paths: Vec::new(),
                };
                match crate::kill_switch::WfpKillSwitch::install(&ks_cfg) {
                    Ok(ks) => {
                        *state.kill_switch.lock().await = Some(ks);
                        let _ = app.emit("vpn:log", VpnLog {
                            level: "info".into(),
                            message: "Dynamic WFP Kill Switch active (IKEv2 tunnel protected)".into(),
                            timestamp: chrono::Utc::now().timestamp_millis() as u64,
                        });
                    }
                    Err(err) => {
                        state.ikev2_active.store(false, Ordering::SeqCst);
                        crate::ikev2::disconnect_ikev2_sync();
                        return Err(format!("Kill Switch requires Administrator rights: {err}"));
                    }
                }
            }
            Ok((0, Vec::new(), "Windows Native IKEv2".into(), Some(assigned_ip)))
        } else if is_openvpn {
            let ovpn_bin = crate::openvpn::resolve_openvpn_binary(&app)?;
            let ovpn_ver = crate::openvpn::detect_openvpn_version(&ovpn_bin)
                .await
                .unwrap_or_else(|| "2.7".into());
            let _ = app.emit("vpn:log", VpnLog {
                level: "info".into(),
                message: format!("Core: OpenVPN {} (Wintun / Management v3)", ovpn_ver),
                timestamp: chrono::Utc::now().timestamp_millis() as u64,
            });
            let (handle, summary, local_ip) = crate::openvpn::start_openvpn_tunnel(
                app.clone(),
                ovpn_bin.clone(),
                &profile,
                state.is_running.clone(),
                state.vpn_state.clone(),
                state.session.clone(),
                session,
            )
            .await?;
            let ovpn_pid = handle.pid;
            crate::core_process::assign_pid_to_core_job(ovpn_pid);
            *state.openvpn_handle.lock().await = Some(handle);

            if kill_switch_requested {
                let mut allowed_ips = Vec::new();
                let resolved = resolve_hostname_to_ip(&summary.remote_host).await;
                if let Ok(ip) = resolved.parse::<std::net::IpAddr>() {
                    allowed_ips.push(ip);
                }
                let mut allowed_locals = Vec::new();
                if let Some(ref lip) = local_ip {
                    if let Ok(v4) = lip.parse::<std::net::Ipv4Addr>() {
                        allowed_locals.push(v4);
                    }
                }
                let ks_cfg = crate::kill_switch::KillSwitchConfig {
                    allow_lan: profile.get("bypassPrivateIps").and_then(Value::as_bool).unwrap_or(true),
                    allow_ikev2: false,
                    allowed_local_ipv4s: allowed_locals,
                    allowed_server_ips: allowed_ips,
                    allowed_app_paths: vec![ovpn_bin],
                };
                match crate::kill_switch::WfpKillSwitch::install(&ks_cfg) {
                    Ok(ks) => {
                        *state.kill_switch.lock().await = Some(ks);
                        let _ = app.emit("vpn:log", VpnLog {
                            level: "info".into(),
                            message: "Dynamic WFP Kill Switch active (OpenVPN tunnel protected)".into(),
                            timestamp: chrono::Utc::now().timestamp_millis() as u64,
                        });
                    }
                    Err(err) => {
                        if let Some(h) = state.openvpn_handle.lock().await.take() {
                            h.request_stop();
                            h.cleanup_files();
                        }
                        return Err(format!("Kill Switch requires Administrator rights: {err}"));
                    }
                }
            }
            Ok((
                ovpn_pid,
                vec![ovpn_pid],
                format!("OpenVPN {} ({})", ovpn_ver, summary.proto.to_uppercase()),
                local_ip,
            ))
        } else if uses_singbox {
            let failover_requested = profile.get("autoFailover").and_then(Value::as_bool).unwrap_or(false)
                && profile.get("failoverProfiles").and_then(Value::as_array).map(|a| a.len() >= 2).unwrap_or(false);
            let chain_requires_singbox = profile.get("chainEntryProfile").and_then(|c| {
                let c_proto = c.get("protocol").and_then(Value::as_str).unwrap_or("");
                Some(!crate::xray::supports_xray_protocol(c_proto) || protocol == "wireguard")
            }).unwrap_or(false);
            let engine = if failover_requested || chain_requires_singbox {
                ActiveEngine::Singbox
            } else {
                resolve_engine(&profile)
            };
            if smart_failover_requested {
                let _ = app.emit("vpn:log", VpnLog {
                    level: "info".into(),
                    message: "Smart Auto-Failover armed: staying on selected server unless it times out (~10s)".into(),
                    timestamp: chrono::Utc::now().timestamp_millis() as u64,
                });
            }
            if failover_requested {
                let count = profile.get("failoverProfiles").and_then(Value::as_array).map(|a| a.len()).unwrap_or(0);
                let _ = app.emit("vpn:log", VpnLog {
                    level: "info".into(),
                    message: format!("Smart Auto-Failover (urltest) active across {} servers (sing-box)", count),
                    timestamp: chrono::Utc::now().timestamp_millis() as u64,
                });
            }
            if let Some(chain_raw) = profile.get("chainEntryProfile").filter(|v| v.is_object()) {
                let same_id = profile.get("id").and_then(Value::as_str).is_some()
                    && profile.get("id") == chain_raw.get("id");
                if !same_id {
                    let chain_name = chain_raw.get("name").and_then(Value::as_str).unwrap_or("Relay");
                    let target_name = profile.get("name").and_then(Value::as_str).unwrap_or("Server");
                    let _ = app.emit("vpn:log", VpnLog {
                        level: "info".into(),
                        message: format!("Proxy Chaining / Relay active: entry via {} -> {}", chain_name, target_name),
                        timestamp: chrono::Utc::now().timestamp_millis() as u64,
                    });
                }
            }
            let sb_bin = resolve_binary(&app, "singbox/sing-box.exe")?;
            let sb_ver = detect_core_version(&sb_bin).await.unwrap_or_else(|| "sing-box".into());
            let sb_config_path = std::env::temp_dir().join("secure-vpn-singbox.json");
            let active_rules = crate::rules_updater::resolve_active_rules_dir(Some(&app));
            let active_rules_dir = active_rules.as_ref().map(|(p, _)| p.clone());
            let mode_suffix = if is_proxy_mode { "System Proxy" } else { "WinTun" };
            if profile.get("bypassIranRoutes").and_then(Value::as_bool).unwrap_or(false) {
                if let Some((ref dir, is_user)) = active_rules {
                    let ver = crate::rules_updater::read_manifest(dir)
                        .map(|m| m.version)
                        .unwrap_or_else(|| "bundled".into());
                    let _ = app.emit("vpn:log", VpnLog {
                        level: "info".into(),
                        message: format!(
                            "Iran routing rules: {} ({}, gov/bank/payment + IP-verified .ir)",
                            ver,
                            if is_user { "updated" } else { "bundled" }
                        ),
                        timestamp: chrono::Utc::now().timestamp_millis() as u64,
                    });
                }
            }

            let started = match engine {
                ActiveEngine::Xray => {
                    let xray_bin = resolve_binary(&app, "xray/xray.exe")?;
                    let xray_ver = detect_core_version(&xray_bin).await.unwrap_or_else(|| "Xray".into());
                    let xray_port = find_available_port_range(20810, 1)?;
                    let xray_config_path = std::env::temp_dir().join("secure-vpn-xray.json");

                    let (raw_addr, server_ip) = build_xray_config(&profile, &xray_config_path, xray_port).await?;
                    // When chaining, the outer entry hop is what actually connects over the local interface.
                    let outer_hop = profile.get("chainEntryProfile").filter(|v| v.is_object()).unwrap_or(&profile);
                    let extra_dl = if let Some(dl_host) = extra_download_host(outer_hop) {
                        let dl_ip = resolve_hostname_to_ip(&dl_host).await;
                        Some((dl_host, dl_ip))
                    } else {
                        None
                    };
                    build_singbox_config_with_rules(
                        &profile,
                        &sb_config_path,
                        Some((raw_addr, server_ip, xray_port, extra_dl)),
                        active_rules_dir.clone(),
                    )
                    .await?;

                    let _ = app.emit("vpn:log", VpnLog {
                        level: "info".into(),
                        message: format!("Core: Xray-core {} (upstream :{}) + sing-box {} ({})", xray_ver, xray_port, sb_ver, mode_suffix),
                        timestamp: chrono::Utc::now().timestamp_millis() as u64,
                    });

                    let xray_pid = spawn_xray(
                        app.clone(), xray_bin, xray_config_path, xray_port,
                        state.is_running.clone(), state.vpn_state.clone(),
                        state.session.clone(), session,
                    ).await?;
                    crate::core_process::assign_pid_to_core_job(xray_pid);

                    match spawn_singbox(
                        app.clone(), sb_bin.clone(), sb_config_path, state.is_running.clone(),
                        state.vpn_state.clone(), state.session.clone(), session,
                    ).await {
                        Ok(sb_pid) => {
                            crate::core_process::assign_pid_to_core_job(sb_pid);
                            let label = if is_proxy_mode {
                                format!("Xray {} (System Proxy)", xray_ver)
                            } else {
                                format!("Xray {} + sing-box TUN", xray_ver)
                            };
                            Ok((sb_pid, vec![xray_pid, sb_pid], label))
                        }
                        Err(err) => {
                            let _ = hidden_command("taskkill")
                                .args(["/F", "/T", "/PID", &xray_pid.to_string()])
                                .output();
                            Err(err)
                        }
                    }
                }
                ActiveEngine::Singbox => {
                    if matches!(protocol, "hysteria2" | "tuic" | "anytls") && profile.get("vpnCore").and_then(Value::as_str) == Some("xray") {
                        let _ = app.emit("vpn:log", VpnLog {
                            level: "info".into(),
                            message: format!("{} uses sing-box core (Xray fallback)", protocol.to_uppercase()),
                            timestamp: chrono::Utc::now().timestamp_millis() as u64,
                        });
                    }
                    let _ = app.emit("vpn:log", VpnLog {
                        level: "info".into(),
                        message: format!("Core: sing-box {} ({})", sb_ver, mode_suffix),
                        timestamp: chrono::Utc::now().timestamp_millis() as u64,
                    });
                    build_singbox_config_with_rules(&profile, &sb_config_path, None, active_rules_dir.clone()).await?;
                    let sb_pid = spawn_singbox(
                        app.clone(), sb_bin.clone(), sb_config_path, state.is_running.clone(),
                        state.vpn_state.clone(), state.session.clone(), session,
                    ).await?;
                    crate::core_process::assign_pid_to_core_job(sb_pid);
                    let label = if is_proxy_mode {
                        format!("sing-box {} (System Proxy)", sb_ver)
                    } else {
                        format!("sing-box {}", sb_ver)
                    };
                    Ok((sb_pid, vec![sb_pid], label))
                }
            }?;

            if is_proxy_mode {
                let bypass_private_ips = profile
                    .get("bypassPrivateIps")
                    .and_then(Value::as_bool)
                    .or_else(|| profile.get("bypassIranRoutes").and_then(Value::as_bool))
                    .unwrap_or(true);
                let custom_domains: Vec<String> = profile
                    .get("bypassDomains")
                    .and_then(Value::as_array)
                    .map(|arr| arr.iter().filter_map(|v| v.as_str().map(String::from)).collect())
                    .unwrap_or_default();
                let custom_ips: Vec<String> = profile
                    .get("bypassIps")
                    .and_then(Value::as_array)
                    .map(|arr| arr.iter().filter_map(|v| v.as_str().map(String::from)).collect())
                    .unwrap_or_default();
                let bypass_list = crate::system_proxy::build_proxy_bypass_list(
                    bypass_private_ips,
                    &custom_domains,
                    &custom_ips,
                );
                if let Err(err) = crate::system_proxy::enable_app_system_proxy(&bypass_list) {
                    for pid in &started.1 {
                        let _ = hidden_command("taskkill")
                            .args(["/F", "/T", "/PID", &pid.to_string()])
                            .output();
                    }
                    return Err(err);
                }
                    let _ = app.emit("vpn:log", VpnLog {
                        level: "info".into(),
                        message: format!("Windows System Proxy active on {} (original settings backed up)", crate::system_proxy::APP_PROXY_ADDR),
                        timestamp: chrono::Utc::now().timestamp_millis() as u64,
                    });
                }

                if allow_lan_requested {
                    match add_lan_firewall_rule_sync(lan_proxy_port) {
                        Ok(()) => {
                            state.lan_fw_active.store(true, Ordering::SeqCst);
                            let _ = app.emit("vpn:log", VpnLog {
                                level: "info".into(),
                                message: format!("Allow LAN active: HTTP/SOCKS5 proxy listening on 0.0.0.0:{lan_proxy_port} (Private Firewall rule added)"),
                                timestamp: chrono::Utc::now().timestamp_millis() as u64,
                            });
                        }
                        Err(err) => {
                            let _ = app.emit("vpn:log", VpnLog {
                                level: "warning".into(),
                                message: format!("Allow LAN proxy is listening on 0.0.0.0:{lan_proxy_port}, but Windows Firewall rule failed: {err}"),
                                timestamp: chrono::Utc::now().timestamp_millis() as u64,
                            });
                        }
                    }
                }

                if kill_switch_requested && !is_proxy_mode {
                    let mut allowed_ips = Vec::new();
                    let mut host_candidates: Vec<String> = Vec::new();
                    if let Some(h) = profile.get("serverAddress").and_then(Value::as_str) {
                        host_candidates.push(h.to_string());
                    }
                    if let Some(arr) = profile.get("failoverProfiles").and_then(Value::as_array) {
                        for item in arr {
                            if let Some(h) = item.get("serverAddress").and_then(Value::as_str) {
                                host_candidates.push(h.to_string());
                            }
                        }
                    }
                    if let Some(h) = profile.get("chainEntryProfile").and_then(|c| c.get("serverAddress")).and_then(Value::as_str) {
                        host_candidates.push(h.to_string());
                    }
                    for host in host_candidates {
                        let resolved = resolve_hostname_to_ip(&host).await;
                        if let Ok(ip) = resolved.parse::<std::net::IpAddr>() {
                            if !allowed_ips.contains(&ip) {
                                allowed_ips.push(ip);
                            }
                        }
                    }
                    let mut allowed_apps = vec![sb_bin.clone()];
                    if let Ok(xr) = resolve_binary(&app, "xray/xray.exe") {
                        allowed_apps.push(xr);
                    }
                    let ks_cfg = crate::kill_switch::KillSwitchConfig {
                        allow_lan: profile.get("bypassPrivateIps").and_then(Value::as_bool).unwrap_or(true) || allow_lan_requested,
                        allow_ikev2: false,
                        allowed_local_ipv4s: Vec::new(),
                        allowed_server_ips: allowed_ips,
                        allowed_app_paths: allowed_apps,
                    };
                    match crate::kill_switch::WfpKillSwitch::install(&ks_cfg) {
                        Ok(ks) => {
                            *state.kill_switch.lock().await = Some(ks);
                            let _ = app.emit("vpn:log", VpnLog {
                                level: "info".into(),
                                message: "Dynamic WFP Kill Switch active (non-VPN traffic blocked; auto-clears on exit)".into(),
                                timestamp: chrono::Utc::now().timestamp_millis() as u64,
                            });
                        }
                        Err(err) => {
                            for pid in &started.1 {
                                let _ = hidden_command("taskkill")
                                    .args(["/F", "/T", "/PID", &pid.to_string()])
                                    .output();
                            }
                            if state.lan_fw_active.swap(false, Ordering::SeqCst) {
                                remove_lan_firewall_rule_sync();
                            }
                            return Err(format!("Kill Switch requires running Secure VPN as Administrator: {err}"));
                        }
                    }
                }

                Ok((started.0, started.1, started.2, None))
        } else {
            let bin_path = resolve_binary(&app, "openconnect/openconnect.exe")?;
            let addr_str = profile.get("serverAddress").and_then(Value::as_str).unwrap_or("").to_string();
            let resolved_oc_ip = resolve_hostname_to_ip(&addr_str).await;
            if let Ok(mut cached) = state.openconnect_server_ip.lock() {
                *cached = if resolved_oc_ip.parse::<std::net::IpAddr>().is_ok() { Some(resolved_oc_ip) } else { None };
            }
            let oc_pid = spawn_openconnect(
                app.clone(), bin_path, profile.clone(), None, state.is_running.clone(),
                state.vpn_state.clone(), state.session.clone(), session,
            ).await?;
            crate::core_process::assign_pid_to_core_job(oc_pid);
            state.openconnect_active.store(true, Ordering::SeqCst);
            Ok((oc_pid, vec![oc_pid], "OpenConnect".into(), None))
        }
    }.await;

    // If user clicked Disconnect (or started a newer connection) while we were spawning, tear down what we just started!
    if state.session.load(Ordering::SeqCst) != session {
        if let Ok((_, all_pids, _, _)) = spawn_res {
            let _ = tokio::task::spawn_blocking(move || taskkill_pids_sync(&all_pids)).await;
        }
        return Ok(json!({ "success": false, "error": "Connection cancelled" }));
    }

    match spawn_res {
        Ok((pid, all_pids, core_label, custom_private_ip)) => {
            *state.active_pid.lock().await = Some(pid);
            *state.active_pids.lock().await = all_pids.clone();
            if let Ok(mut tracked) = state.tracked_pids.lock() {
                *tracked = all_pids;
            }
            let state_snapshot = {
                let mut s = state.vpn_state.lock().await;
                if state.session.load(Ordering::SeqCst) != session {
                    drop(s);
                    kill_active_pids(&state).await;
                    return Ok(json!({ "success": false, "error": "Connection cancelled" }));
                }
                s.status = "connected".into();
                s.stats.private_ip = if is_proxy_mode {
                    crate::system_proxy::APP_PROXY_ADDR.into()
                } else if let Some(ip) = custom_private_ip {
                    ip
                } else {
                    "172.19.0.1".into()
                };
                s.stats.connected_time = 0;
                s.stats.active_core = Some(core_label);
                s.stats.connection_mode = Some(if is_proxy_mode { "proxy".into() } else { "vpn".into() });
                s.clone()
            };
            let _ = app.emit("vpn:stateChanged", state_snapshot);
            tokio::task::spawn_blocking(crate::usage_history::record_session_start);

            if uses_singbox && !is_proxy_mode {
                crate::system_proxy::restore_system_proxy();
            }

#[cfg(windows)]
fn get_windows_network_bytes() -> Option<(u64, u64)> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x08000000;
    let output = std::process::Command::new("netstat")
        .arg("-e")
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&output.stdout);
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("Bytes") {
            let parts: Vec<&str> = trimmed.split_whitespace().collect();
            if parts.len() >= 3 {
                let rx: u64 = parts[1].parse().unwrap_or(0);
                let tx: u64 = parts[2].parse().unwrap_or(0);
                return Some((rx, tx));
            }
        }
    }
    None
}

#[cfg(not(windows))]
fn get_windows_network_bytes() -> Option<(u64, u64)> {
    None
}

            // Spawn background stats monitor
            let is_running_stats = state.is_running.clone();
            let session_stats = state.session.clone();
            let vpn_state_arc = state.vpn_state.clone();
            let app_stats = app.clone();
            let is_ikev2_stats = is_ikev2;
            let uses_singbox_stats = uses_singbox;
            tokio::spawn(async move {
                let start_time = std::time::Instant::now();
                let mut last_upload: u64 = 0;
                let mut last_download: u64 = 0;
                let mut last_tick = std::time::Instant::now();
                let mut ikev2_init_rx: Option<u64> = None;
                let mut ikev2_init_tx: Option<u64> = None;
                let mut pending_hist_rx: u64 = 0;
                let mut pending_hist_tx: u64 = 0;
                let mut pending_hist_sec: u64 = 0;
                let mut last_hist_flush = std::time::Instant::now();

                // Lightweight O(1) Clash API `/traffic` stream (~25 bytes/sec instead of multi-MB
                // `/connections` JSON arrays that caused CPU/lock stalls when 4+ hotspot devices connected).
                let stream_dl_total = Arc::new(AtomicU64::new(0));
                let stream_ul_total = Arc::new(AtomicU64::new(0));
                let stream_dl_rate = Arc::new(AtomicU64::new(0));
                let stream_ul_rate = Arc::new(AtomicU64::new(0));
                let stream_active = Arc::new(AtomicBool::new(false));
                if uses_singbox_stats {
                    let is_run_t = is_running_stats.clone();
                    let sess_t = session_stats.clone();
                    let dl_tot = stream_dl_total.clone();
                    let ul_tot = stream_ul_total.clone();
                    let dl_r = stream_dl_rate.clone();
                    let ul_r = stream_ul_rate.clone();
                    let s_act = stream_active.clone();
                    tokio::spawn(async move {
                        let Ok(client) = reqwest::Client::builder()
                            .no_proxy()
                            .connect_timeout(std::time::Duration::from_secs(2))
                            .build()
                        else {
                            return;
                        };
                        while is_run_t.load(Ordering::SeqCst) && sess_t.load(Ordering::SeqCst) == session {
                            match client.get("http://127.0.0.1:9090/traffic").send().await {
                                Ok(mut resp) if resp.status().is_success() => {
                                    s_act.store(true, Ordering::SeqCst);
                                    let mut buf = String::new();
                                    while is_run_t.load(Ordering::SeqCst) && sess_t.load(Ordering::SeqCst) == session {
                                        match tokio::time::timeout(
                                            std::time::Duration::from_secs(4),
                                            resp.chunk(),
                                        ).await {
                                            Ok(Ok(Some(chunk))) => {
                                                buf.push_str(&String::from_utf8_lossy(&chunk));
                                                while let Some(pos) = buf.find('\n') {
                                                    let line = buf[..pos].trim().to_string();
                                                    buf.drain(..=pos);
                                                    if line.is_empty() {
                                                        continue;
                                                    }
                                                    if let Ok(val) = serde_json::from_str::<Value>(&line) {
                                                        let up = val.get("up").and_then(Value::as_u64).unwrap_or(0);
                                                        let down = val.get("down").and_then(Value::as_u64).unwrap_or(0);
                                                        ul_r.store(up, Ordering::Relaxed);
                                                        dl_r.store(down, Ordering::Relaxed);
                                                        ul_tot.fetch_add(up, Ordering::Relaxed);
                                                        dl_tot.fetch_add(down, Ordering::Relaxed);
                                                    }
                                                }
                                                if buf.len() > 8192 {
                                                    buf.clear();
                                                }
                                            }
                                            _ => break,
                                        }
                                    }
                                    s_act.store(false, Ordering::SeqCst);
                                }
                                _ => {}
                            }
                            tokio::time::sleep(std::time::Duration::from_secs(1)).await;
                        }
                    });
                }

                let initial_net_bytes = if !uses_singbox_stats && !is_ikev2_stats && !is_proxy_mode {
                    tokio::task::spawn_blocking(get_windows_network_bytes).await.ok().flatten()
                } else {
                    None
                };
                let mut last_net_rx: u64 = initial_net_bytes.map(|(rx, _)| rx).unwrap_or(0);
                let mut last_net_tx: u64 = initial_net_bytes.map(|(_, tx)| tx).unwrap_or(0);

                // Public IP fetch in separate thread with staggered retry intervals
                let app_ip = app_stats.clone();
                let vpn_state_ip = vpn_state_arc.clone();
                let is_running_ip = is_running_stats.clone();
                let session_ip = session_stats.clone();
                tokio::spawn(async move {
                    let intervals = [2500, 3000, 4000, 6000, 10000];
                    let mut current_ip = String::new();

                    for delay_ms in intervals {
                        if !is_running_ip.load(Ordering::SeqCst) || session_ip.load(Ordering::SeqCst) != session {
                            return;
                        }
                        tokio::time::sleep(std::time::Duration::from_millis(delay_ms)).await;
                        if !is_running_ip.load(Ordering::SeqCst) || session_ip.load(Ordering::SeqCst) != session {
                            return;
                        }

                        let ip_info = tokio::task::spawn_blocking(move || {
                            let res = if is_proxy_mode {
                                let proxy_url = format!("http://{}", crate::system_proxy::APP_PROXY_ADDR);
                                match ureq::Proxy::new(&proxy_url) {
                                    Ok(proxy) => ureq::AgentBuilder::new()
                                        .proxy(proxy)
                                        .timeout(std::time::Duration::from_millis(4500))
                                        .build()
                                        .get("http://ip-api.com/json/?fields=status,country,countryCode,query")
                                        .call(),
                                    Err(_) => return None,
                                }
                            } else {
                                ureq::get("http://ip-api.com/json/?fields=status,country,countryCode,query")
                                    .timeout(std::time::Duration::from_millis(3500))
                                    .call()
                            };
                            if let Ok(r) = res {
                                if let Ok(val) = r.into_json::<Value>() {
                                    if val.get("status").and_then(|v| v.as_str()) == Some("success") {
                                        let ip = val.get("query").and_then(|v| v.as_str()).unwrap_or("").to_string();
                                        let country = val.get("country").and_then(|v| v.as_str()).unwrap_or("").to_string();
                                        let code = val.get("countryCode").and_then(|v| v.as_str()).unwrap_or("").to_string();
                                        return Some((ip, country, code));
                                    }
                                }
                            }
                            None
                        }).await.ok().flatten();

                        if let Some((ip, country, code)) = ip_info {
                            if ip != current_ip {
                                current_ip = ip.clone();
                                let mut s = vpn_state_ip.lock().await;
                                if s.status == "connected" && session_ip.load(Ordering::SeqCst) == session {
                                    s.stats.public_ip = ip;
                                    s.stats.country_name = Some(country);
                                    s.stats.country_code = Some(code);
                                    let _ = app_ip.emit("vpn:stateChanged", s.clone());
                                }
                            }
                        }
                    }
                });

                while is_running_stats.load(Ordering::SeqCst) && session_stats.load(Ordering::SeqCst) == session {
                    tokio::time::sleep(std::time::Duration::from_millis(1000)).await;
                    if !is_running_stats.load(Ordering::SeqCst) || session_stats.load(Ordering::SeqCst) != session {
                        break;
                    }

                    let elapsed_ms = start_time.elapsed().as_millis() as u64;
                    let dt = last_tick.elapsed().as_secs_f64().max(0.1);
                    last_tick = std::time::Instant::now();

                    if is_ikev2_stats {
                        if let Some((connected, rx, tx)) = crate::ikev2::query_ikev2_stats().await {
                            let mut s = vpn_state_arc.lock().await;
                            if s.status != "connected" || session_stats.load(Ordering::SeqCst) != session {
                                break;
                            }
                            if !connected {
                                s.status = "disconnected".into();
                                is_running_stats.store(false, Ordering::SeqCst);
                                let _ = app_stats.emit("vpn:stateChanged", s.clone());
                                let _ = app_stats.emit("vpn:log", VpnLog {
                                    level: "warning".into(),
                                    message: "Windows IKEv2 tunnel disconnected".into(),
                                    timestamp: chrono::Utc::now().timestamp_millis() as u64,
                                });
                                break;
                            }
                            let base_rx = *ikev2_init_rx.get_or_insert(rx);
                            let base_tx = *ikev2_init_tx.get_or_insert(tx);
                            let dl = rx.saturating_sub(base_rx);
                            let ul = tx.saturating_sub(base_tx);
                            if last_download > 0 && dl >= last_download {
                                s.stats.download_speed = ((dl - last_download) as f64 / dt) as u64;
                                pending_hist_rx = pending_hist_rx.saturating_add(dl - last_download);
                            } else if last_download == 0 && dl > 0 {
                                pending_hist_rx = pending_hist_rx.saturating_add(dl);
                            }
                            if last_upload > 0 && ul >= last_upload {
                                s.stats.upload_speed = ((ul - last_upload) as f64 / dt) as u64;
                                pending_hist_tx = pending_hist_tx.saturating_add(ul - last_upload);
                            } else if last_upload == 0 && ul > 0 {
                                pending_hist_tx = pending_hist_tx.saturating_add(ul);
                            }
                            pending_hist_sec = pending_hist_sec.saturating_add(1);
                            if last_hist_flush.elapsed().as_secs() >= 15 {
                                let (frx, ftx, fsec) = (pending_hist_rx, pending_hist_tx, pending_hist_sec);
                                pending_hist_rx = 0; pending_hist_tx = 0; pending_hist_sec = 0;
                                last_hist_flush = std::time::Instant::now();
                                tokio::task::spawn_blocking(move || crate::usage_history::record_traffic_delta(frx, ftx, fsec));
                            }
                            s.stats.total_downloaded = dl;
                            s.stats.total_uploaded = ul;
                            s.stats.connected_time = elapsed_ms;
                            last_download = dl;
                            last_upload = ul;
                            let _ = app_stats.emit("vpn:stateChanged", s.clone());
                        }
                        continue;
                    }

                    // Read O(1) atomic totals fed by the Clash `/traffic` stream (zero JSON array
                    // parsing or blocking subprocesses even under 4–8 active hotspot clients).
                    let net_bytes_fallback = if !uses_singbox_stats && !is_proxy_mode {
                        tokio::task::spawn_blocking(get_windows_network_bytes).await.ok().flatten()
                    } else {
                        None
                    };

                    let mut s = vpn_state_arc.lock().await;
                    if s.status != "connected" || session_stats.load(Ordering::SeqCst) != session {
                        break;
                    }

                    s.stats.connected_time = elapsed_ms;

                    if uses_singbox_stats {
                        let dl = stream_dl_total.load(Ordering::Relaxed);
                        let ul = stream_ul_total.load(Ordering::Relaxed);
                        let dl_spd = if stream_active.load(Ordering::Relaxed) {
                            stream_dl_rate.load(Ordering::Relaxed)
                        } else {
                            0
                        };
                        let ul_spd = if stream_active.load(Ordering::Relaxed) {
                            stream_ul_rate.load(Ordering::Relaxed)
                        } else {
                            0
                        };
                        if dl >= last_download {
                            pending_hist_rx = pending_hist_rx.saturating_add(dl - last_download);
                        }
                        if ul >= last_upload {
                            pending_hist_tx = pending_hist_tx.saturating_add(ul - last_upload);
                        }
                        s.stats.download_speed = dl_spd;
                        s.stats.upload_speed = ul_spd;
                        s.stats.total_downloaded = dl;
                        s.stats.total_uploaded = ul;
                        last_download = dl;
                        last_upload = ul;
                    } else if let Some((cur_rx, cur_tx)) = net_bytes_fallback {
                        let init_rx = initial_net_bytes.map(|(rx, _)| rx).unwrap_or(0);
                        let init_tx = initial_net_bytes.map(|(_, tx)| tx).unwrap_or(0);
                        if last_net_rx > 0 && cur_rx >= last_net_rx {
                            s.stats.download_speed = ((cur_rx - last_net_rx) as f64 / dt) as u64;
                            pending_hist_rx = pending_hist_rx.saturating_add(cur_rx - last_net_rx);
                        }
                        if last_net_tx > 0 && cur_tx >= last_net_tx {
                            s.stats.upload_speed = ((cur_tx - last_net_tx) as f64 / dt) as u64;
                            pending_hist_tx = pending_hist_tx.saturating_add(cur_tx - last_net_tx);
                        }
                        s.stats.total_downloaded = cur_rx.saturating_sub(init_rx);
                        s.stats.total_uploaded = cur_tx.saturating_sub(init_tx);
                        last_net_rx = cur_rx;
                        last_net_tx = cur_tx;
                    }
                    pending_hist_sec = pending_hist_sec.saturating_add(1);
                    if last_hist_flush.elapsed().as_secs() >= 15 {
                        let (frx, ftx, fsec) = (pending_hist_rx, pending_hist_tx, pending_hist_sec);
                        pending_hist_rx = 0; pending_hist_tx = 0; pending_hist_sec = 0;
                        last_hist_flush = std::time::Instant::now();
                        tokio::task::spawn_blocking(move || crate::usage_history::record_traffic_delta(frx, ftx, fsec));
                    }

                    let _ = app_stats.emit("vpn:stateChanged", s.clone());
                }
                if pending_hist_rx > 0 || pending_hist_tx > 0 || pending_hist_sec > 0 {
                    let (frx, ftx, fsec) = (pending_hist_rx, pending_hist_tx, pending_hist_sec);
                    tokio::task::spawn_blocking(move || crate::usage_history::record_traffic_delta(frx, ftx, fsec));
                }
            });

            // Spawn Smart Auto-Failover health watchdog (runs in native Rust so tray-minimized
            // windows never throttle it; stays sticky on the selected server while healthy and
            // triggers failover ONLY after 3 consecutive end-to-end timeouts spanning ~10s).
            if uses_singbox {
                let app_wd = app.clone();
                let is_running_wd = state.is_running.clone();
                let session_wd = state.session.clone();
                let sf_enabled = state.smart_failover_enabled.clone();
                let sf_probing = state.failover_probing.clone();
                let active_id = profile.get("id").and_then(Value::as_str).unwrap_or("").to_string();
                let active_name = profile.get("name").and_then(Value::as_str).unwrap_or("Active Server").to_string();
                tokio::spawn(async move {
                    // Initial settle grace period after connecting
                    tokio::time::sleep(std::time::Duration::from_secs(6)).await;
                    let Ok(health_client) = crate::latency::health_client(crate::system_proxy::APP_PROXY_PORT) else {
                        return;
                    };
                    let mut consecutive_failures: u32 = 0;
                    while is_running_wd.load(Ordering::SeqCst) && session_wd.load(Ordering::SeqCst) == session {
                        if !sf_enabled.load(Ordering::SeqCst) || sf_probing.load(Ordering::SeqCst) {
                            consecutive_failures = 0;
                            tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                            continue;
                        }
                        let started = std::time::Instant::now();
                        let res = crate::latency::health_probe(&health_client).await;
                        if !is_running_wd.load(Ordering::SeqCst) || session_wd.load(Ordering::SeqCst) != session {
                            break;
                        }
                        if !sf_enabled.load(Ordering::SeqCst) || sf_probing.load(Ordering::SeqCst) {
                            consecutive_failures = 0;
                            continue;
                        }
                        match res {
                            Ok(_) => {
                                consecutive_failures = 0;
                                tokio::time::sleep(std::time::Duration::from_secs(5)).await;
                            }
                            Err(err) => {
                                consecutive_failures += 1;
                                if consecutive_failures == 2 {
                                    let _ = app_wd.emit("vpn:log", VpnLog {
                                        level: "warning".into(),
                                        message: format!("Smart Failover: \"{active_name}\" not responding (2/3 checks)..."),
                                        timestamp: chrono::Utc::now().timestamp_millis() as u64,
                                    });
                                }
                                if consecutive_failures >= 3 {
                                    consecutive_failures = 0;
                                    let _ = app_wd.emit(
                                        "vpn:failoverTriggered",
                                        json!({
                                            "session": session,
                                            "profileId": active_id,
                                            "profileName": active_name,
                                            "reason": "Timed out (~10s)",
                                            "detail": err
                                        }),
                                    );
                                    // Cooldown before checking again if local internet is down and UI keeps this session
                                    tokio::time::sleep(std::time::Duration::from_secs(25)).await;
                                } else {
                                    let elapsed = started.elapsed();
                                    let wait = std::time::Duration::from_millis(3500)
                                        .saturating_sub(elapsed)
                                        .max(std::time::Duration::from_millis(1500));
                                    tokio::time::sleep(wait).await;
                                }
                            }
                        }
                    }
                });
            }

            // Re-bind or auto-start Wi-Fi VPN Hotspot onto the freshly connected VPN TUN adapter.
            if !is_proxy_mode {
                let hotspot_auto_start = profile
                    .get("hotspotAutoStart")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                let requested_hotspot_cfg: Option<crate::hotspot::HotspotStartConfig> = profile
                    .get("hotspotConfig")
                    .and_then(|v| serde_json::from_value(v.clone()).ok());
                let rebind_cfg = app
                    .try_state::<crate::hotspot::HotspotManager>()
                    .and_then(|hs| hs.take_reconnect_config());
                let target_hotspot_cfg = rebind_cfg.or_else(|| {
                    if hotspot_auto_start {
                        requested_hotspot_cfg
                    } else {
                        None
                    }
                });

                if let Some(hs_cfg) = target_hotspot_cfg {
                    let app_hs = app.clone();
                    let session_hs = state.session.clone();
                    let is_running_hs = state.is_running.clone();
                    tokio::spawn(async move {
                        // Give Windows NCSI a brief moment to register the fresh TUN ConnectionProfile
                        tokio::time::sleep(std::time::Duration::from_millis(1200)).await;
                        if !is_running_hs.load(Ordering::SeqCst)
                            || session_hs.load(Ordering::SeqCst) != session
                        {
                            return;
                        }
                        let app_inner = app_hs.clone();
                        let _ = tokio::task::spawn_blocking(move || {
                            if let Some(hs) = app_inner.try_state::<crate::hotspot::HotspotManager>() {
                                let _ = hs.start(&app_inner, hs_cfg);
                            }
                        })
                        .await;
                    });
                }
            } else if let Some(hs) = app.try_state::<crate::hotspot::HotspotManager>() {
                hs.clear_reconnect_intent();
            }

            Ok(json!({ "success": true }))
        }
        Err(e) => {
            if let Some(hs) = app.try_state::<crate::hotspot::HotspotManager>() {
                hs.clear_reconnect_intent();
            }
            crate::system_proxy::restore_system_proxy();
            state.ipv6_block.lock().await.take();
            state.kill_switch.lock().await.take();
            if state.lan_fw_active.swap(false, Ordering::SeqCst) {
                let _ = tokio::task::spawn_blocking(remove_lan_firewall_rule_sync).await;
            }
            if state.ikev2_active.swap(false, Ordering::SeqCst) {
                let _ = tokio::task::spawn_blocking(crate::ikev2::disconnect_ikev2_sync).await;
            }
            if state.session.load(Ordering::SeqCst) == session {
                let snap = {
                    let mut s = state.vpn_state.lock().await;
                    s.status = "error".into();
                    s.clone()
                };
                state.is_running.store(false, Ordering::SeqCst);
                let _ = app.emit("vpn:stateChanged", snap);
            }
            Ok(json!({ "success": false, "error": e }))
        }
    }
}

#[tauri::command]
pub async fn vpn_disconnect(app: AppHandle, state: State<'_, AppState>) -> Result<Value, String> {
    // 0. Zero-leak guard: stop any active Wi-Fi VPN Hotspot BEFORE killing the VPN tunnel!
    {
        let app_for_hs = app.clone();
        let _ = tokio::task::spawn_blocking(move || {
            if let Some(hs) = app_for_hs.try_state::<crate::hotspot::HotspotManager>() {
                hs.clear_reconnect_intent();
                if hs.is_active() {
                    let _ = hs.stop_sync(&app_for_hs, Some("VPN disconnected"));
                }
            }
        })
        .await;
    }

    // 1. Advance session ID & stop flag FIRST so in-flight connect & exit monitors abort immediately.
    state.session.fetch_add(1, Ordering::SeqCst);
    state.is_running.store(false, Ordering::SeqCst);
    state.failover_probing.store(false, Ordering::SeqCst);
    clear_app_system_proxy();

    // 2. Gracefully stop OpenVPN via Management SIGTERM if active, then kill remaining core processes.
    if let Some(h) = state.openvpn_handle.lock().await.take() {
        h.request_stop();
        tokio::time::sleep(std::time::Duration::from_millis(250)).await;
        h.cleanup_files();
    }
    let immediate_tracked = kill_tracked_pids_now(&state);
    if !immediate_tracked.is_empty() {
        let _ = tokio::task::spawn_blocking(move || taskkill_pids_sync(&immediate_tracked)).await;
    }
    kill_active_pids(&state).await;

    // 3. Release kernel WFP blocks immediately so internet connectivity resumes without delay.
    state.ipv6_block.lock().await.take();
    state.kill_switch.lock().await.take();

    // 4. Clean up optional platform subsystems ONLY if they were actually active (never block sing-box disconnects!).
    let need_lan_fw = state.lan_fw_active.swap(false, Ordering::SeqCst);
    let need_ikev2 = state.ikev2_active.swap(false, Ordering::SeqCst);
    let need_openconnect = state.openconnect_active.swap(false, Ordering::SeqCst);
    let cached_oc_ip = if need_openconnect {
        state.openconnect_server_ip.lock().ok().and_then(|mut g| g.take())
    } else {
        None
    };

    if need_lan_fw || need_ikev2 || need_openconnect {
        let _ = tokio::task::spawn_blocking(move || {
            if need_lan_fw {
                remove_lan_firewall_rule_sync();
            }
            if need_ikev2 {
                crate::ikev2::disconnect_ikev2_sync();
            }
            if need_openconnect {
                cleanup_openconnect_routes(cached_oc_ip.as_deref(), Some("SecureVPN"));
                kill_openconnect_processes_sync();
            }
        })
        .await;
    }

    // 5. Reset state briefly and broadcast disconnected immediately.
    let snap = {
        let mut s = state.vpn_state.lock().await;
        s.status = "disconnected".into();
        s.profile = None;
        s.stats = VpnStats::default();
        s.clone()
    };
    let _ = app.emit("vpn:stateChanged", snap);

    Ok(json!({ "success": true }))
}

#[tauri::command]
pub async fn vpn_set_smart_failover(
    app: AppHandle,
    state: State<'_, AppState>,
    enabled: bool,
) -> Result<(), String> {
    let prev = state.smart_failover_enabled.swap(enabled, Ordering::SeqCst);
    if prev != enabled && state.is_running.load(Ordering::SeqCst) {
        let _ = app.emit("vpn:log", VpnLog {
            level: "info".into(),
            message: if enabled {
                "Smart Auto-Failover enabled: monitoring active server for timeouts (~10s)".into()
            } else {
                "Smart Auto-Failover disabled".into()
            },
            timestamp: chrono::Utc::now().timestamp_millis() as u64,
        });
    }
    Ok(())
}

struct FailoverProbingGuard(Arc<AtomicBool>);
impl Drop for FailoverProbingGuard {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

/// Probes candidate backup profiles to find the fastest genuinely reachable backup server
/// after the active server has timed out. In TUN mode, pauses only the dead core processes
/// (keeping any active WFP Kill Switch & IPv6 block intact so non-VPN apps cannot leak) so
/// temporary probe cores dial over the physical interface instead of the dead WinTun route.
#[tauri::command]
pub async fn vpn_probe_failover_candidates(
    app: AppHandle,
    state: State<'_, AppState>,
    pings: State<'_, PingTestState>,
    candidates: Vec<Value>,
) -> Result<Value, String> {
    let start_session = state.session.load(Ordering::SeqCst);
    if !state.is_running.load(Ordering::SeqCst) {
        return Ok(json!({ "cancelled": true, "pausedTun": false, "bestProfileId": Value::Null, "latency": -1 }));
    }
    let is_proxy_mode = {
        let s = state.vpn_state.lock().await;
        s.stats.connection_mode.as_deref() == Some("proxy")
    };
    let v2_candidates: Vec<Value> = candidates
        .into_iter()
        .filter(|p| crate::singbox::is_singbox_protocol(p["protocol"].as_str().unwrap_or("")))
        .take(12)
        .collect();
    if v2_candidates.is_empty() {
        return Ok(json!({ "cancelled": false, "pausedTun": false, "bestProfileId": Value::Null, "latency": -1, "tested": 0 }));
    }

    state.failover_probing.store(true, Ordering::SeqCst);
    let _probing_guard = FailoverProbingGuard(state.failover_probing.clone());

    let mut paused_tun = false;
    if !is_proxy_mode {
        // Stop any active Wi-Fi VPN Hotspot cleanly BEFORE pausing the dead TUN adapter
        // (remembering reconnect intent so it auto-rebinds once the failover server connects).
        let app_for_hs = app.clone();
        let _ = tokio::task::spawn_blocking(move || {
            if let Some(hs) = app_for_hs.try_state::<crate::hotspot::HotspotManager>() {
                if hs.mark_reconnect_intent().is_some() {
                    let _ = hs.stop_sync(&app_for_hs, Some("Pausing hotspot while Smart Failover checks backup servers"));
                }
            }
        })
        .await;
        // Pause dead sing-box/xray so WinTun's 0.0.0.0/0 route disappears while WFP Kill Switch
        // (which permits sing-box.exe & xray.exe) keeps all other apps protected.
        kill_active_pids(&state).await;
        paused_tun = true;
        tokio::time::sleep(std::time::Duration::from_millis(250)).await;
    }

    if !state.is_running.load(Ordering::SeqCst) || state.session.load(Ordering::SeqCst) != start_session {
        return Ok(json!({ "cancelled": true, "pausedTun": paused_tun, "bestProfileId": Value::Null, "latency": -1 }));
    }

    // Cancel any background manual ping batch so we have exclusive runner slots cleanly
    stop_ping_tests(&pings).await;
    let _gate = pings.gate.lock().await;

    let mut sb_profiles = Vec::new();
    let mut xray_profiles = Vec::new();
    for p in &v2_candidates {
        match resolve_engine(p) {
            ActiveEngine::Xray => xray_profiles.push(p.clone()),
            ActiveEngine::Singbox => sb_profiles.push(p.clone()),
        }
    }

    let mut sb_child = None;
    let mut sb_config = None;
    let mut _sb_pid_guard = None;
    let mut xray_child = None;
    let mut xray_config = None;
    let mut _xray_pid_guard = None;
    let mut port_map: Vec<(String, u16)> = Vec::new();
    let mut next_port_hint: u16 = 12200;

    if !sb_profiles.is_empty() {
        if let Ok(bin_path) = resolve_binary(&app, "singbox/sing-box.exe") {
            let config = TestConfig(std::env::temp_dir().join(format!(
                "sb-failover-{}.json",
                std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos()
            )));
            if let Ok(base) = find_available_port_range(next_port_hint, sb_profiles.len() as u16) {
                next_port_hint = base.saturating_add(sb_profiles.len() as u16 + 10);
                if let Ok(sb_ports) = build_singbox_batch_test_config(&sb_profiles, &config.0, base).await {
                    if let Some(&(_, first_port)) = sb_ports.first() {
                        let mut cmd = tokio::process::Command::new(bin_path);
                        cmd.args(["run", "-c"]).arg(&config.0).kill_on_drop(true)
                            .stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
                        #[cfg(windows)]
                        cmd.creation_flags(0x08000000);
                        if let Ok(mut runner) = cmd.spawn() {
                            let guard = runner.id().map(crate::core_process::BatchTestPidGuard::register);
                            let ready = tokio::time::timeout(std::time::Duration::from_secs(3), async {
                                loop {
                                    if !state.is_running.load(Ordering::SeqCst) || state.session.load(Ordering::SeqCst) != start_session {
                                        return false;
                                    }
                                    if runner.try_wait().ok().flatten().is_some() {
                                        return false;
                                    }
                                    if tokio::net::TcpStream::connect(("127.0.0.1", first_port)).await.is_ok() {
                                        return true;
                                    }
                                    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
                                }
                            }).await.unwrap_or(false);
                            if ready {
                                port_map.extend(sb_ports);
                                sb_child = Some(runner);
                                sb_config = Some(config);
                                _sb_pid_guard = guard;
                            } else {
                                let _ = runner.kill().await;
                            }
                        }
                    }
                }
            }
        }
    }

    if !xray_profiles.is_empty() && state.is_running.load(Ordering::SeqCst) && state.session.load(Ordering::SeqCst) == start_session {
        if let Ok(bin_path) = resolve_binary(&app, "xray/xray.exe") {
            let config = TestConfig(std::env::temp_dir().join(format!(
                "xr-failover-{}.json",
                std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos()
            )));
            if let Ok(base) = find_available_port_range(next_port_hint, xray_profiles.len() as u16) {
                if let Ok(xr_ports) = build_xray_batch_test_config(&xray_profiles, &config.0, base).await {
                    if let Some(&(_, first_port)) = xr_ports.first() {
                        let mut cmd = tokio::process::Command::new(bin_path);
                        cmd.args(["run", "-c"]).arg(&config.0).kill_on_drop(true)
                            .stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
                        #[cfg(windows)]
                        cmd.creation_flags(0x08000000);
                        if let Ok(mut runner) = cmd.spawn() {
                            let guard = runner.id().map(crate::core_process::BatchTestPidGuard::register);
                            let ready = tokio::time::timeout(std::time::Duration::from_secs(3), async {
                                loop {
                                    if !state.is_running.load(Ordering::SeqCst) || state.session.load(Ordering::SeqCst) != start_session {
                                        return false;
                                    }
                                    if runner.try_wait().ok().flatten().is_some() {
                                        return false;
                                    }
                                    if tokio::net::TcpStream::connect(("127.0.0.1", first_port)).await.is_ok() {
                                        return true;
                                    }
                                    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
                                }
                            }).await.unwrap_or(false);
                            if ready {
                                port_map.extend(xr_ports);
                                xray_child = Some(runner);
                                xray_config = Some(config);
                                _xray_pid_guard = guard;
                            } else {
                                let _ = runner.kill().await;
                            }
                        }
                    }
                }
            }
        }
    }

    let tested = port_map.len();
    let sem = Arc::new(tokio::sync::Semaphore::new(6));
    let mut tasks = tokio::task::JoinSet::new();
    for (id, port) in port_map {
        let sem = sem.clone();
        tasks.spawn(async move {
            let _permit = sem.acquire_owned().await;
            let ms = match crate::latency::health_client(port) {
                Ok(client) => crate::latency::health_probe(&client).await.unwrap_or(-1),
                Err(_) => -1,
            };
            (id, ms)
        });
    }

    let mut best: Option<(String, i64)> = None;
    let is_running_check = state.is_running.clone();
    let session_check = state.session.clone();
    loop {
        tokio::select! {
            _ = async {
                while is_running_check.load(Ordering::SeqCst) && session_check.load(Ordering::SeqCst) == start_session {
                    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
                }
            } => {
                tasks.abort_all();
                break;
            }
            res = tasks.join_next() => match res {
                Some(Ok((id, ms))) => {
                    if ms > 0 {
                        if best.as_ref().map(|(_, cur)| ms < *cur).unwrap_or(true) {
                            best = Some((id, ms));
                        }
                    }
                }
                Some(Err(_)) => {}
                None => break,
            }
        }
    }
    while tasks.join_next().await.is_some() {}
    if let Some(mut runner) = sb_child { let _ = runner.kill().await; }
    if let Some(mut runner) = xray_child { let _ = runner.kill().await; }
    drop(sb_config);
    drop(xray_config);

    let cancelled = !state.is_running.load(Ordering::SeqCst) || state.session.load(Ordering::SeqCst) != start_session;
    match best {
        Some((id, ms)) if !cancelled => Ok(json!({
            "cancelled": false,
            "pausedTun": paused_tun,
            "bestProfileId": id,
            "latency": ms,
            "tested": tested
        })),
        _ => Ok(json!({
            "cancelled": cancelled,
            "pausedTun": paused_tun,
            "bestProfileId": Value::Null,
            "latency": -1,
            "tested": tested
        })),
    }
}

#[tauri::command]
pub async fn tcp_ping(host: String, port: u16) -> Result<Value, String> {
    match run_tcp_ping(host, port).await {
        Ok(latency) => Ok(json!({ "success": true, "latency": latency })),
        Err(e) => Ok(json!({ "success": false, "latency": -1, "error": e })),
    }
}

#[tauri::command]
pub async fn http_ping(host: String, port: u16, tls: Option<bool>, sni: Option<String>) -> Result<Value, String> {
    let host_clone = host.clone();
    let res = tokio::task::spawn_blocking(move || {
        let is_tls = tls.unwrap_or(port == 443);
        let scheme = if is_tls { "https" } else { "http" };
        let req_host = sni.as_deref().filter(|s| !s.is_empty()).unwrap_or(&host);
        let url = format!("{}://{}:{}/", scheme, req_host, port);
        let start = std::time::Instant::now();
        
        let res = ureq::head(&url)
            .timeout(std::time::Duration::from_millis(2000))
            .call();

        match res {
            Ok(_) | Err(ureq::Error::Status(_, _)) => {
                let ms = start.elapsed().as_millis() as i64;
                Ok(ms)
            }
            Err(_) => {
                let get_res = ureq::get(&url)
                    .timeout(std::time::Duration::from_millis(1500))
                    .call();

                match get_res {
                    Ok(_) | Err(ureq::Error::Status(_, _)) => {
                        let ms = start.elapsed().as_millis() as i64;
                        Ok(ms)
                    }
                    Err(e) => Err(e.to_string()),
                }
            }
        }
    })
    .await
    .map_err(|e| e.to_string())?;

    match res {
        Ok(ms) => Ok(json!({ "success": true, "latency": ms })),
        Err(_) => {
            // Fallback to TCP ping if HTTP protocol probe was dropped/refused
            match run_tcp_ping(host_clone, port).await {
                Ok(ms) => Ok(json!({ "success": true, "latency": ms })),
                Err(e) => Ok(json!({ "success": false, "latency": -1, "error": e })),
            }
        }
    }
}

pub struct PingTestState {
    gate: Mutex<()>,
    generation: AtomicU64,
    live_gate: Mutex<()>,
    live_client: Mutex<Option<(u32, reqwest::Client)>>,
}

impl Default for PingTestState {
    fn default() -> Self {
        Self { gate: Mutex::new(()), generation: AtomicU64::new(0),
            live_gate: Mutex::new(()), live_client: Mutex::new(None) }
    }
}

#[tauri::command]
pub async fn cancel_ping_tests(pings: State<'_, PingTestState>) -> Result<(), String> {
    stop_ping_tests(&pings).await;
    Ok(())
}

pub(crate) async fn stop_ping_tests(pings: &PingTestState) {
    pings.generation.fetch_add(1, Ordering::SeqCst);
    // Return only after the runner has stopped and removed its private config.
    let _guard = pings.gate.lock().await;
}

#[tauri::command]
pub async fn singbox_test_latency(state: State<'_, AppState>, pings: State<'_, PingTestState>) -> Result<Value, String> {
    // Serialize across reconnects too; the old session releases this lock as
    // soon as its PID/status changes, so a fresh automatic probe can proceed.
    let _guard = pings.live_gate.lock().await;
    let pid = (*state.active_pid.lock().await).ok_or("VPN is disconnected")?;
    let (status, is_ikev2_conn) = {
        let guard = state.vpn_state.lock().await;
        let proto = guard.profile.as_ref().and_then(|p| p.get("protocol")).and_then(Value::as_str) == Some("ikev2");
        (guard.status.clone(), proto)
    };
    if status != "connected" { return Err("VPN is disconnected".into()); }
    let client = if is_ikev2_conn {
        reqwest::Client::builder()
            .no_proxy()
            .timeout(std::time::Duration::from_secs(4))
            .build()
            .map_err(|e| e.to_string())?
    } else {
        let mut cache = pings.live_client.lock().await;
        if cache.as_ref().map(|(cached,_)| *cached) != Some(pid) {
            *cache = Some((pid, crate::latency::proxy_client(2080)?));
        }
        cache.as_ref().unwrap().1.clone()
    };
    let targets = crate::latency::targets(None);
    let result = tokio::select! {
        result = crate::latency::measure(&client, &targets) => result,
        _ = async {
            loop {
                tokio::time::sleep(std::time::Duration::from_millis(50)).await;
                if *state.active_pid.lock().await != Some(pid) || state.vpn_state.lock().await.status != "connected" { break; }
            }
        } => return Err("VPN connection changed".into()),
    };
    if *state.active_pid.lock().await != Some(pid) { return Err("VPN connection changed".into()); }
    match result {
        Ok(ms) => Ok(json!({"success":true,"latency":ms})),
        Err(e) => Ok(json!({"success":false,"latency":-1,"error":e})),
    }
}

#[tauri::command]
pub async fn singbox_test_server_ping(state: State<'_, AppState>) -> Result<Value, String> {
    let profile = state.vpn_state.lock().await.profile.clone().ok_or("No active profile")?;
    let host = profile["serverAddress"].as_str().ok_or("Missing server")?.to_owned();
    let port = profile["port"].as_u64().unwrap_or(443) as u16;
    match run_tcp_ping(host,port).await {
        Ok(ms) => Ok(json!({"success":true,"latency":ms})),
        Err(e) => Ok(json!({"success":false,"latency":-1,"error":e})),
    }
}

fn find_available_port_range(start_port: u16, count: u16) -> Result<u16, String> {
    if count == 0 || count > 500 { return Err("Too many test profiles".into()); }
    'outer: for base in start_port..start_port + 500 {
        for offset in 0..count {
            if std::net::TcpListener::bind(("127.0.0.1", base + offset)).is_err() { continue 'outer; }
        }
        return Ok(base);
    }
    Err("No available test ports".into())
}

struct TestConfig(PathBuf);
impl Drop for TestConfig {
    fn drop(&mut self) { let _ = std::fs::remove_file(&self.0); }
}

#[cfg(test)]
mod ping_tests {
    use super::*;

    #[tokio::test]
    async fn cancellation_waits_for_runner_cleanup_before_allowing_restart() {
        let pings = Arc::new(PingTestState::default());
        let guard = pings.gate.lock().await;
        let generation = pings.generation.load(Ordering::SeqCst);
        let owned = pings.clone();
        let mut cancellation = tokio::spawn(async move { stop_ping_tests(&owned).await; });
        tokio::time::timeout(std::time::Duration::from_millis(200),cancelled(&pings,generation)).await.unwrap();
        assert!(tokio::time::timeout(std::time::Duration::from_millis(20),&mut cancellation).await.is_err());
        assert!(pings.gate.try_lock().is_err());
        drop(guard);
        cancellation.await.unwrap();
        assert!(pings.gate.try_lock().is_ok());
    }

    #[test]
    fn invalid_port_range_never_silently_reuses_a_busy_range() {
        assert!(find_available_port_range(11000,0).is_err());
        assert!(find_available_port_range(11000,501).is_err());
    }
}

async fn cancelled(pings: &PingTestState, generation: u64) {
    while pings.generation.load(Ordering::SeqCst) == generation {
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
}

#[tauri::command]
pub async fn singbox_batch_real_delay(
    app: AppHandle, pings: State<'_, PingTestState>, profiles: Vec<Value>,
    test_url: Option<String>, request_id: Option<String>,
) -> Result<HashMap<String, i64>, String> {
    batch_real_delay(&app, &pings, profiles, test_url, request_id).await
}

async fn batch_real_delay(app: &AppHandle, pings: &PingTestState, profiles: Vec<Value>, test_url: Option<String>, request_id: Option<String>) -> Result<HashMap<String, i64>, String> {
    let _guard = pings.gate.try_lock().map_err(|_| "Another ping test is running")?;
    let generation = pings.generation.load(Ordering::SeqCst);
    let mut results = HashMap::new();
    let v2_profiles: Vec<_> = profiles.iter().filter(|p| crate::singbox::is_singbox_protocol(p["protocol"].as_str().unwrap_or(""))).cloned().collect();
    let mut sb_profiles = Vec::new();
    let mut xray_profiles = Vec::new();
    for p in v2_profiles {
        match resolve_engine(&p) {
            ActiveEngine::Xray => xray_profiles.push(p),
            ActiveEngine::Singbox => sb_profiles.push(p),
        }
    }

    let mut sb_child = None;
    let mut sb_config = None;
    let mut _sb_pid_guard = None;
    let mut xray_child = None;
    let mut xray_config = None;
    let mut _xray_pid_guard = None;
    let mut port_map = Vec::new();
    let mut next_port_hint: u16 = 11000;

    if !sb_profiles.is_empty() {
        let bin_path = resolve_binary(app, "singbox/sing-box.exe")?;
        let config = TestConfig(std::env::temp_dir().join(format!("sb-batch-{}.json",std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos())));
        let base = find_available_port_range(next_port_hint, sb_profiles.len() as u16)?;
        next_port_hint = base.saturating_add(sb_profiles.len() as u16 + 10);
        let sb_ports = build_singbox_batch_test_config(&sb_profiles, &config.0, base).await?;
        let first_port = sb_ports.first().map(|(_,port)| *port).ok_or("No valid sing-box test profiles")?;
        let mut cmd = tokio::process::Command::new(bin_path);
        cmd.args(["run","-c"]).arg(&config.0).kill_on_drop(true)
            .stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
        #[cfg(windows)]
        cmd.creation_flags(0x08000000);
        let mut runner = cmd.spawn().map_err(|e| format!("Failed to start sing-box test runner: {e}"))?;
        let sb_guard = runner.id().map(crate::core_process::BatchTestPidGuard::register);
        let ready = tokio::time::timeout(std::time::Duration::from_secs(3), async {
            loop {
                if pings.generation.load(Ordering::SeqCst) != generation { return Err("Ping test cancelled".to_owned()); }
                if runner.try_wait().map_err(|e| e.to_string())?.is_some() { return Err("sing-box test runner exited before listening".to_owned()); }
                if tokio::net::TcpStream::connect(("127.0.0.1",first_port)).await.is_ok() { return Ok(()); }
                tokio::time::sleep(std::time::Duration::from_millis(50)).await;
            }
        }).await;
        if !matches!(ready, Ok(Ok(()))) {
            let _ = runner.kill().await;
            return Err("sing-box test runner unavailable or cancelled".into());
        }
        port_map.extend(sb_ports);
        sb_child = Some(runner);
        sb_config = Some(config);
        _sb_pid_guard = sb_guard;
    }

    if !xray_profiles.is_empty() {
        let bin_path = resolve_binary(app, "xray/xray.exe")?;
        let config = TestConfig(std::env::temp_dir().join(format!("xr-batch-{}.json",std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos())));
        let base = find_available_port_range(next_port_hint, xray_profiles.len() as u16)?;
        let xr_ports = build_xray_batch_test_config(&xray_profiles, &config.0, base).await?;
        let first_port = xr_ports.first().map(|(_,port)| *port).ok_or("No valid Xray test profiles")?;
        let mut cmd = tokio::process::Command::new(bin_path);
        cmd.args(["run","-c"]).arg(&config.0).kill_on_drop(true)
            .stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
        #[cfg(windows)]
        cmd.creation_flags(0x08000000);
        let mut runner = cmd.spawn().map_err(|e| format!("Failed to start Xray test runner: {e}"))?;
        let xr_guard = runner.id().map(crate::core_process::BatchTestPidGuard::register);
        let ready = tokio::time::timeout(std::time::Duration::from_secs(3), async {
            loop {
                if pings.generation.load(Ordering::SeqCst) != generation { return Err("Ping test cancelled".to_owned()); }
                if runner.try_wait().map_err(|e| e.to_string())?.is_some() { return Err("Xray test runner exited before listening".to_owned()); }
                if tokio::net::TcpStream::connect(("127.0.0.1",first_port)).await.is_ok() { return Ok(()); }
                tokio::time::sleep(std::time::Duration::from_millis(50)).await;
            }
        }).await;
        if !matches!(ready, Ok(Ok(()))) {
            let _ = runner.kill().await;
            if let Some(mut sb) = sb_child { let _ = sb.kill().await; }
            return Err("Xray test runner unavailable or cancelled".into());
        }
        port_map.extend(xr_ports);
        xray_child = Some(runner);
        xray_config = Some(config);
        _xray_pid_guard = xr_guard;
    }

    let urls = crate::latency::targets(test_url.as_deref());
    let sem = Arc::new(tokio::sync::Semaphore::new(4));
    let mut tasks = tokio::task::JoinSet::new();
    for profile in profiles {
        let id = profile["id"].as_str().unwrap_or("").to_owned();
        let port = port_map.iter().find(|(key,_)| key == &id).map(|(_,port)| *port);
        let urls = urls.clone();
        let sem = sem.clone();
        tasks.spawn(async move {
            let _permit = sem.acquire_owned().await;
            let (ms,mode) = if let Some(port) = port {
                let ms = match crate::latency::proxy_client(port) {
                    Ok(client) => crate::latency::measure(&client,&urls).await.unwrap_or(-1),
                    Err(_) => -1,
                };
                (ms,"real")
            } else if matches!(profile["protocol"].as_str(), Some("openconnect" | "ikev2")) {
                (run_tcp_ping(profile["serverAddress"].as_str().unwrap_or("").to_owned(),profile["port"].as_u64().unwrap_or(443) as u16).await.unwrap_or(-1),"tcp")
            } else { (-1,"real") };
            (id,ms,mode)
        });
    }
    loop {
        tokio::select! {
            _ = cancelled(pings,generation) => { tasks.abort_all(); break; }
            result = tasks.join_next() => match result {
                Some(Ok((id,ms,mode))) => {
                    let _ = app.emit("vpn:pingResult",json!({"profileId":id,"latency":ms,"mode":mode,"requestId":request_id}));
                    results.insert(id,ms);
                }
                Some(Err(_)) => {},
                None => break,
            }
        }
    }
    // Reap probes before shutting down owned runners, even on cancellation.
    while tasks.join_next().await.is_some() {}
    if let Some(mut runner) = sb_child { let _ = runner.kill().await; }
    if let Some(mut runner) = xray_child { let _ = runner.kill().await; }
    drop(sb_config);
    drop(xray_config);
    Ok(results)
}

#[tauri::command]
pub async fn singbox_test_profile_real_delay(app: AppHandle, pings: State<'_, PingTestState>, profile: Value, test_url: Option<String>, request_id: Option<String>) -> Result<Value, String> {
    let id = profile["id"].as_str().unwrap_or("").to_owned();
    let results = batch_real_delay(&app,&pings,vec![profile],test_url,request_id).await?;
    let latency = results.get(&id).copied().unwrap_or(-1);
    Ok(json!({"success":latency>0,"latency":latency}))
}

#[tauri::command]
pub async fn subscription_fetch(url: String) -> Result<Value, String> {
    tokio::task::spawn_blocking(move || {
        let resp = ureq::get(&url)
            .set("User-Agent", "v2rayN/6.23")
            .timeout(std::time::Duration::from_secs(10))
            .call()
            .map_err(|e| e.to_string())?;

        let mut headers_map = HashMap::new();
        for name in resp.headers_names() {
            if let Some(val) = resp.header(&name) {
                headers_map.insert(name, val.to_string());
            }
        }

        let text = resp.into_string().map_err(|e| e.to_string())?;
        Ok(json!({
            "success": true,
            "headers": headers_map,
            "content": text
        }))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn tray_update_menu(
    app: AppHandle,
    profiles: Vec<Value>,
    is_connected: bool,
    current_profile_id: Option<String>,
) -> Result<(), String> {
    use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu, IsMenuItem};

    let tray = match app.tray_by_id("main-tray") {
        Some(t) => t,
        None => return Ok(()),
    };

    let start_item = MenuItem::with_id(&app, "start_vpn", "Start VPN", !is_connected, None::<&str>)
        .map_err(|e| e.to_string())?;
    let stop_item = MenuItem::with_id(&app, "stop_vpn", "Stop VPN", is_connected, None::<&str>)
        .map_err(|e| e.to_string())?;

    let sep1 = PredefinedMenuItem::separator(&app).map_err(|e| e.to_string())?;
    let sep2 = PredefinedMenuItem::separator(&app).map_err(|e| e.to_string())?;

    // Build items for the "Connect" submenu
    let mut profile_menu_items = Vec::new();
    if profiles.is_empty() {
        let empty_item = MenuItem::with_id(&app, "no_profiles", "No profiles configured", false, None::<&str>)
            .map_err(|e| e.to_string())?;
        profile_menu_items.push(empty_item);
    } else {
        for p in &profiles {
            let id = p.get("id").and_then(|v| v.as_str()).unwrap_or("");
            let name = p.get("name").and_then(|v| v.as_str()).unwrap_or("Server");
            let proto = p.get("protocol").and_then(|v| v.as_str()).unwrap_or("");
            
            let is_active = current_profile_id.as_deref() == Some(id);
            let prefix = if is_active && is_connected {
                "● "
            } else if is_active {
                "► "
            } else {
                "   "
            };
            let label = if proto.is_empty() {
                format!("{}{}", prefix, name)
            } else {
                format!("{}{}{}", prefix, name, format!(" ({})", proto.to_uppercase()))
            };

            if let Ok(item) = MenuItem::with_id(&app, format!("profile:{}", id), label, true, None::<&str>) {
                profile_menu_items.push(item);
            }
        }
    }

    let profile_refs: Vec<&dyn IsMenuItem<tauri::Wry>> = profile_menu_items.iter().map(|i| i as &dyn IsMenuItem<tauri::Wry>).collect();
    let connect_submenu = Submenu::with_items(&app, "Connect", true, &profile_refs)
        .map_err(|e| e.to_string())?;

    let show_item = MenuItem::with_id(&app, "show", "Show Secure VPN", true, None::<&str>)
        .map_err(|e| e.to_string())?;
    let reload_item = MenuItem::with_id(&app, "reload_window", "Reload Window", true, None::<&str>)
        .map_err(|e| e.to_string())?;
    let quit_item = MenuItem::with_id(&app, "quit", "Quit", true, None::<&str>)
        .map_err(|e| e.to_string())?;

    let menu_items: Vec<&dyn IsMenuItem<tauri::Wry>> = vec![
        &start_item,
        &stop_item,
        &sep1,
        &connect_submenu,
        &sep2,
        &show_item,
        &reload_item,
        &quit_item,
    ];

    let new_menu = Menu::with_items(&app, &menu_items).map_err(|e| e.to_string())?;
    tray.set_menu(Some(new_menu)).map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
pub async fn open_external_url(url: String) -> Result<(), String> {
    #[cfg(windows)]
    {
        let _ = std::process::Command::new("rundll32")
            .args(["url.dll,FileProtocolHandler", &url])
            .spawn();
    }
    #[cfg(not(windows))]
    {
        let _ = std::process::Command::new("xdg-open")
            .arg(&url)
            .spawn();
    }
    Ok(())
}



fn parse_original_ip_response(endpoint: &str, body: &str) -> Option<String> {
    let candidate = if endpoint.contains("ip-api.com") {
        let val = serde_json::from_str::<Value>(body).ok()?;
        val.get("query")?.as_str()?.trim().to_string()
    } else if endpoint.contains("cdn-cgi/trace") {
        body.lines()
            .find_map(|line| line.trim().strip_prefix("ip="))
            .map(|s| s.trim().to_string())?
    } else {
        body.lines().next()?.trim().to_string()
    };

    let ip: std::net::IpAddr = candidate.parse().ok()?;
    if ip.is_loopback() || ip.is_unspecified() {
        return None;
    }
    Some(ip.to_string())
}

async fn probe_direct_public_ip() -> Option<String> {
    let client = reqwest::Client::builder()
        .no_proxy()
        .timeout(std::time::Duration::from_secs(4))
        .user_agent("SecureVPN/2.0")
        .build()
        .ok()?;

    let endpoints = [
        "http://ip-api.com/json/?fields=query",
        "http://checkip.amazonaws.com",
        "https://www.cloudflare.com/cdn-cgi/trace",
        "https://api.ipify.org",
        "https://ipv4.icanhazip.com",
        "https://ipinfo.io/ip",
    ];

    let (tx, mut rx) = tokio::sync::mpsc::channel::<String>(endpoints.len());
    let mut handles = Vec::with_capacity(endpoints.len());

    for ep in endpoints {
        let client = client.clone();
        let tx = tx.clone();
        handles.push(tokio::spawn(async move {
            if let Ok(resp) = client.get(ep).send().await {
                if resp.status().is_success() {
                    if let Ok(text) = resp.text().await {
                        if let Some(ip) = parse_original_ip_response(ep, &text) {
                            let _ = tx.send(ip).await;
                        }
                    }
                }
            }
        }));
    }
    drop(tx);

    let winner = rx.recv().await;
    for handle in handles {
        handle.abort();
    }
    winner
}

pub async fn prefetch_original_ip(
    original_ip: Arc<Mutex<Option<String>>>,
    is_running: Arc<AtomicBool>,
) {
    if is_running.load(Ordering::SeqCst) {
        return;
    }
    if let Some(ip) = probe_direct_public_ip().await {
        if !is_running.load(Ordering::SeqCst) {
            *original_ip.lock().await = Some(ip);
        }
    }
}

#[tauri::command]
pub async fn fetch_original_ip(state: State<'_, AppState>) -> Result<String, String> {
    if state.is_running.load(Ordering::SeqCst) {
        if let Some(cached) = state.original_ip.lock().await.clone() {
            return Ok(cached);
        }
        return Err("VPN is active; cannot probe original IP".to_string());
    }

    if let Some(ip) = probe_direct_public_ip().await {
        if !state.is_running.load(Ordering::SeqCst) {
            *state.original_ip.lock().await = Some(ip.clone());
            return Ok(ip);
        }
    }

    if let Some(cached) = state.original_ip.lock().await.clone() {
        return Ok(cached);
    }

    Err("Failed to fetch IP".to_string())
}

#[cfg(test)]
mod original_ip_tests {
    use super::parse_original_ip_response;

    #[test]
    fn parses_json_trace_and_plain_ip_and_rejects_html_or_loopback() {
        assert_eq!(
            parse_original_ip_response("http://ip-api.com/json/?fields=query", r#"{"query":"5.123.45.67"}"#),
            Some("5.123.45.67".to_string())
        );
        assert_eq!(
            parse_original_ip_response("https://www.cloudflare.com/cdn-cgi/trace", "fl=12f\nip=2.144.88.19\nts=123\n"),
            Some("2.144.88.19".to_string())
        );
        assert_eq!(
            parse_original_ip_response("https://api.ipify.org", "  91.98.12.34 \n"),
            Some("91.98.12.34".to_string())
        );
        assert_eq!(
            parse_original_ip_response("https://api.ipify.org", "<html>Access denied. Contact support: 1.2.3.4</html>"),
            None
        );
        assert_eq!(
            parse_original_ip_response("https://api.ipify.org", "127.0.0.1"),
            None
        );
    }
}

#[tauri::command]
pub async fn list_running_apps() -> Result<Vec<String>, String> {
    tokio::task::spawn_blocking(|| {
        #[cfg(windows)]
        {
            let output = hidden_command("tasklist")
                .args(["/FO", "CSV", "/NH"])
                .output()
                .map_err(|e| format!("Failed to list processes: {e}"))?;
            let text = String::from_utf8_lossy(&output.stdout);
            let ignored = [
                "system", "system idle process", "registry", "memory compression",
                "svchost.exe", "csrss.exe", "smss.exe", "wininit.exe", "services.exe",
                "lsass.exe", "winlogon.exe", "fontdrvhost.exe", "dwm.exe", "conhost.exe",
                "tasklist.exe", "sing-box.exe", "xray.exe", "openconnect.exe", "openvpn.exe", "secure-vpn.exe",
            ];
            let mut apps: Vec<String> = Vec::new();
            for line in text.lines() {
                let trimmed = line.trim();
                if !trimmed.starts_with('"') { continue; }
                if let Some(end_quote) = trimmed[1..].find('"') {
                    let name = trimmed[1..1 + end_quote].trim();
                    let lower = name.to_ascii_lowercase();
                    if lower.ends_with(".exe")
                        && !ignored.contains(&lower.as_str())
                        && !apps.iter().any(|a| a.eq_ignore_ascii_case(name))
                    {
                        apps.push(name.to_string());
                    }
                }
            }
            apps.sort_by_key(|a| a.to_ascii_lowercase());
            Ok(apps)
        }
        #[cfg(not(windows))]
        {
            let ignored = ["systemd", "kthreadd", "sing-box", "xray", "openvpn", "openconnect", "secure-vpn", "secure-vpnd", "secure-vpn-desktop"];
            let mut apps: Vec<String> = Vec::new();
            if let Ok(entries) = std::fs::read_dir("/proc") {
                for entry in entries.flatten() {
                    if !entry.file_name().to_string_lossy().chars().all(|c| c.is_ascii_digit()) {
                        continue;
                    }
                    if let Ok(comm) = std::fs::read_to_string(entry.path().join("comm")) {
                        let name = comm.trim();
                        if !name.is_empty()
                            && !ignored.contains(&name)
                            && !apps.iter().any(|a| a == name)
                        {
                            apps.push(name.to_string());
                        }
                    }
                }
            }
            apps.sort_by_key(|a| a.to_ascii_lowercase());
            Ok(apps)
        }
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn get_local_lan_ips() -> Result<Vec<String>, String> {
    tokio::task::spawn_blocking(|| {
        let mut ips: Vec<String> = Vec::new();
        // Fast primary route probe first
        if let Ok(sock) = std::net::UdpSocket::bind("0.0.0.0:0") {
            if sock.connect("8.8.8.8:80").is_ok() {
                if let Ok(std::net::SocketAddr::V4(addr)) = sock.local_addr() {
                    let ip = *addr.ip();
                    if !ip.is_loopback() && !ip.is_unspecified() && ip.octets()[0..2] != [172, 19] {
                        ips.push(ip.to_string());
                    }
                }
            }
        }
        #[cfg(windows)]
        {
            if let Ok(out) = hidden_command("powershell.exe")
                .args([
                    "-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command",
                    "Get-NetIPAddress -AddressFamily IPv4 -ErrorAction SilentlyContinue | Where-Object { $_.InterfaceAlias -notlike '*Loopback*' -and $_.InterfaceAlias -notlike '*SecureVPN*' -and $_.IPAddress -notlike '169.254.*' -and $_.IPAddress -ne '127.0.0.1' } | Select-Object -ExpandProperty IPAddress"
                ])
                .output()
            {
                for line in String::from_utf8_lossy(&out.stdout).lines() {
                    let trimmed = line.trim();
                    if let Ok(v4) = trimmed.parse::<std::net::Ipv4Addr>() {
                        if !v4.is_loopback() && !v4.is_unspecified() && v4.octets()[0..2] != [172, 19] {
                            let s = v4.to_string();
                            if !ips.contains(&s) {
                                ips.push(s);
                            }
                        }
                    }
                }
            }
        }
        #[cfg(not(windows))]
        {
            if let Ok(out) = hidden_command("hostname").arg("-I").output() {
                for tok in String::from_utf8_lossy(&out.stdout).split_whitespace() {
                    if let Ok(v4) = tok.parse::<std::net::Ipv4Addr>() {
                        if !v4.is_loopback() && !v4.is_unspecified() && v4.octets()[0..2] != [172, 19] {
                            let s = v4.to_string();
                            if !ips.contains(&s) {
                                ips.push(s);
                            }
                        }
                    }
                }
            }
        }
        Ok(ips)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn openconnect_fetch_groups(
    server_address: String,
    port: u16,
    skip_certificate_verification: Option<bool>,
) -> Result<Value, String> {
    let skip_cert = skip_certificate_verification.unwrap_or(true);
    match fetch_openconnect_groups(&server_address, port, skip_cert).await {
        Ok(res) => Ok(json!({
            "success": true,
            "groups": res.groups,
            "promptMessage": res.prompt_message
        })),
        Err(e) => Ok(json!({
            "success": false,
            "groups": [],
            "error": e
        })),
    }
}
