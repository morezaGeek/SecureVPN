//! Core headless VPN runtime controller: manages sing-box, Xray, OpenVPN, OpenConnect,
//! strongSwan IKEv2, Linux nftables Kill Switch, System Proxy, subscriptions, backups,
//! ping tests, core/GEO updates, and `.deb`/`.rpm` self-updates.

use std::collections::{HashMap, VecDeque};
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use securevpn_core::link_parser::{parse_import_payload, parse_subscription_response};
use securevpn_core::linux_net::{
    build_strongswan_ikev2_conf, disable_linux_system_proxy, enable_linux_system_proxy,
    find_linux_binary, install_linux_killswitch, remove_linux_killswitch, LinuxKillSwitchConfig,
};
use securevpn_core::models::{
    AppSettings, UsageHistory, VpnLog, VpnProfile, VpnProtocol, VpnState, VpnStats, VpnSubscription,
};
use securevpn_core::openvpn::{
    spawn_openvpn, OpenVpnEvent, OpenVpnLaunchOptions, OpenVpnSessionHandle,
};
use securevpn_core::singbox_config::{
    build_full_singbox_config, build_xray_bridge_config, resolve_active_core, resolve_host_ipv4,
    ActiveCore, APP_PROXY_PORT, CLASH_API_PORT, LINUX_TUN_IFACE,
};
use securevpn_core::store::StateStore;
use securevpn_core::svpn_backup::{decrypt_svpn_backup, encrypt_svpn_backup, SVPN_PBKDF2_ITERATIONS};
use securevpn_core::updaters::{
    check_core_latest, check_linux_app_update, download_verified_package, install_linux_package,
    update_iran_geo_rules, update_linux_core_binary, LinuxEdition, SINGBOX_REPO, XRAY_REPO,
};
use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;
use tokio::sync::Mutex;

const MAX_LOGS: usize = 500;

pub struct VpnController {
    pub store: StateStore,
    pub state: Arc<Mutex<VpnState>>,
    pub logs: Arc<Mutex<VecDeque<VpnLog>>>,
    pub active_pids: Arc<Mutex<Vec<u32>>>,
    pub openvpn_handle: Arc<Mutex<Option<OpenVpnSessionHandle>>>,
    pub is_running: Arc<AtomicBool>,
    pub session: Arc<AtomicU64>,
}

impl VpnController {
    pub fn new(store: StateStore) -> Self {
        Self {
            store,
            state: Arc::new(Mutex::new(VpnState::default())),
            logs: Arc::new(Mutex::new(VecDeque::with_capacity(MAX_LOGS))),
            active_pids: Arc::new(Mutex::new(Vec::new())),
            openvpn_handle: Arc::new(Mutex::new(None)),
            is_running: Arc::new(AtomicBool::new(false)),
            session: Arc::new(AtomicU64::new(0)),
        }
    }

    pub async fn push_log(&self, level: &str, message: impl Into<String>) {
        let entry = VpnLog {
            level: level.to_string(),
            message: message.into(),
            timestamp: chrono::Utc::now().timestamp_millis() as u64,
        };
        let mut guard = self.logs.lock().await;
        if guard.len() >= MAX_LOGS {
            guard.pop_front();
        }
        guard.push_back(entry);
    }

    pub fn resolve_core_bin(&self, name: &str) -> Option<PathBuf> {
        // 1. User-updated core inside data dir
        let user_bin = self.store.root().join("cores").join(name);
        if user_bin.is_file() {
            return Some(user_bin);
        }
        // 2. Installed Linux package locations
        find_linux_binary(&[name])
    }

    pub fn resolve_rules_dir(&self) -> Option<PathBuf> {
        let user_rules = self.store.root().join("rules");
        if user_rules.join("geoip-ir.srs").is_file() {
            return Some(user_rules);
        }
        let sys_rules = PathBuf::from("/usr/share/secure-vpn/rules");
        if sys_rules.join("geoip-ir.srs").is_file() {
            return Some(sys_rules);
        }
        None
    }

    pub fn resolve_profile(&self, query: Option<&str>) -> Result<VpnProfile, String> {
        let profiles = self.store.load_profiles();
        if profiles.is_empty() {
            return Err("No profiles configured. Add a subscription or import a profile first.".into());
        }
        let settings = self.store.load_settings();
        if let Some(q) = query.map(str::trim).filter(|s| !s.is_empty()) {
            if let Some(exact) = profiles
                .iter()
                .find(|p| p.id == q || p.name.eq_ignore_ascii_case(q))
            {
                return Ok(exact.clone());
            }
            if let Some(idx) = q.parse::<usize>().ok().and_then(|n| n.checked_sub(1)) {
                if let Some(p) = profiles.get(idx) {
                    return Ok(p.clone());
                }
            }
            let lower = q.to_ascii_lowercase();
            if let Some(partial) = profiles
                .iter()
                .find(|p| p.name.to_ascii_lowercase().contains(&lower))
            {
                return Ok(partial.clone());
            }
            return Err(format!("Profile '{q}' not found"));
        }

        if let Some(ref sel_id) = settings.selected_profile_id {
            if let Some(p) = profiles.iter().find(|p| &p.id == sel_id) {
                return Ok(p.clone());
            }
        }
        Ok(profiles[0].clone())
    }

    pub async fn connect(
        &self,
        profile_query: Option<&str>,
        mode_override: Option<&str>,
        core_override: Option<&str>,
    ) -> Result<VpnState, String> {
        let profile = self.resolve_profile(profile_query)?;
        self.connect_profile(profile, mode_override, core_override).await
    }

    pub async fn connect_profile(
        &self,
        profile: VpnProfile,
        mode_override: Option<&str>,
        core_override: Option<&str>,
    ) -> Result<VpnState, String> {
        self.disconnect().await;

        let session = self.session.fetch_add(1, Ordering::SeqCst) + 1;
        let mut settings = self.store.load_settings();
        if let Some(m) = mode_override {
            settings.connection_mode = m.to_string();
        }
        if let Some(c) = core_override {
            settings.vpn_core = c.to_string();
        }
        settings.selected_profile_id = Some(profile.id.clone());
        let _ = self.store.save_settings(&settings);

        {
            let mut st = self.state.lock().await;
            st.status = "connecting".into();
            st.profile = serde_json::to_value(&profile).ok();
            st.stats = VpnStats {
                mtu: settings.mtu_size,
                ..Default::default()
            };
            st.error_message = None;
        }
        self.is_running.store(true, Ordering::SeqCst);
        self.push_log(
            "info",
            format!(
                "Connecting to '{}' ({}:{}, {})...",
                profile.name,
                profile.server_address,
                profile.port,
                profile.protocol.as_str()
            ),
        )
        .await;

        let res: Result<(String, String), String> = match profile.protocol {
            VpnProtocol::OpenVpn => self.connect_openvpn(&profile, &settings, session).await,
            VpnProtocol::OpenConnect => self.connect_openconnect(&profile, &settings).await,
            VpnProtocol::Ikev2 => self.connect_ikev2(&profile, &settings).await,
            _ => self.connect_singbox_or_xray(&profile, &settings, session).await,
        };

        match res {
            Ok((active_core, private_ip)) => {
                let snap = {
                    let mut st = self.state.lock().await;
                    st.status = "connected".into();
                    st.stats.active_core = Some(active_core);
                    st.stats.private_ip = private_ip;
                    st.stats.connection_mode = Some(settings.connection_mode.clone());
                    st.clone()
                };
                self.store.record_usage_delta(0, 0, 0, true);
                self.push_log("success", format!("Connected to '{}'", profile.name))
                    .await;
                Ok(snap)
            }
            Err(err) => {
                self.disconnect().await;
                let mut st = self.state.lock().await;
                st.status = "error".into();
                st.error_message = Some(err.clone());
                self.push_log("error", format!("Connection failed: {err}"))
                    .await;
                Err(err)
            }
        }
    }

    async fn connect_openvpn(
        &self,
        profile: &VpnProfile,
        settings: &AppSettings,
        session: u64,
    ) -> Result<(String, String), String> {
        let ovpn_bin = find_linux_binary(&["openvpn"]).ok_or_else(|| {
            "OpenVPN binary not installed (`sudo apt install openvpn` or `sudo dnf install openvpn`).".to_string()
        })?;
        let ovpn_cfg = profile
            .openvpn_config
            .as_ref()
            .ok_or_else(|| "OpenVPN profile missing .ovpn content".to_string())?;

        let opts = OpenVpnLaunchOptions {
            ovpn_content: ovpn_cfg.ovpn_content.clone(),
            username: profile.username.clone(),
            password: profile.password.clone(),
            key_passphrase: ovpn_cfg.key_passphrase.clone().unwrap_or_default(),
            bypass_private_ips: settings.bypass_private_ips,
            adapter_name: "svpn-ovpn0".into(),
            work_dir: PathBuf::from("/tmp/securevpn-openvpn"),
        };

        let (ready_tx, ready_rx) = tokio::sync::oneshot::channel::<Result<Option<String>, String>>();
        let ready_slot = Arc::new(std::sync::Mutex::new(Some(ready_tx)));
        let last_bc = Arc::new(std::sync::Mutex::new((0u64, 0u64, Instant::now())));

        let state_arc = self.state.clone();
        let logs_arc = self.logs.clone();
        let is_running = self.is_running.clone();
        let sess_arc = self.session.clone();
        let store_clone = self.store.clone();

        let (handle, summary) = spawn_openvpn(&ovpn_bin, opts, move |ev| {
            if sess_arc.load(Ordering::SeqCst) != session {
                return;
            }
            match ev {
                OpenVpnEvent::Log { level, message } => {
                    let logs = logs_arc.clone();
                    tokio::spawn(async move {
                        let mut g = logs.lock().await;
                        if g.len() >= MAX_LOGS { g.pop_front(); }
                        g.push_back(VpnLog {
                            level,
                            message,
                            timestamp: chrono::Utc::now().timestamp_millis() as u64,
                        });
                    });
                }
                OpenVpnEvent::State { state, local_ip, .. } => {
                    if state == "CONNECTED" {
                        if let Some(tx) = ready_slot.lock().ok().and_then(|mut g| g.take()) {
                            let _ = tx.send(Ok(local_ip.clone()));
                        }
                    }
                }
                OpenVpnEvent::ByteCount { bytes_in, bytes_out } => {
                    let (ds, us, di, do_) = {
                        let mut g = last_bc.lock().unwrap_or_else(|e| e.into_inner());
                        let dt = g.2.elapsed().as_secs_f64().max(0.2);
                        let di = bytes_in.saturating_sub(g.0);
                        let do_ = bytes_out.saturating_sub(g.1);
                        let ds = (di as f64 / dt) as u64;
                        let us = (do_ as f64 / dt) as u64;
                        *g = (bytes_in, bytes_out, Instant::now());
                        (ds, us, di, do_)
                    };
                    if di > 0 || do_ > 0 {
                        let st_store = store_clone.clone();
                        tokio::task::spawn_blocking(move || st_store.record_usage_delta(di, do_, 1, false));
                    }
                    let st_arc = state_arc.clone();
                    tokio::spawn(async move {
                        let mut st = st_arc.lock().await;
                        st.stats.total_downloaded = bytes_in;
                        st.stats.total_uploaded = bytes_out;
                        st.stats.download_speed = ds;
                        st.stats.upload_speed = us;
                    });
                }
                OpenVpnEvent::AuthFailed(msg) => {
                    if let Some(tx) = ready_slot.lock().ok().and_then(|mut g| g.take()) {
                        let _ = tx.send(Err(msg));
                    }
                }
                OpenVpnEvent::Exited(code) => {
                    if let Some(tx) = ready_slot.lock().ok().and_then(|mut g| g.take()) {
                        let _ = tx.send(Err(format!("OpenVPN exited (code {code})")));
                    }
                    if is_running.load(Ordering::SeqCst) && sess_arc.load(Ordering::SeqCst) == session {
                        is_running.store(false, Ordering::SeqCst);
                        let st_arc = state_arc.clone();
                        tokio::spawn(async move {
                            let mut st = st_arc.lock().await;
                            st.status = "disconnected".into();
                        });
                    }
                }
            }
        })
        .await?;

        self.active_pids.lock().await.push(handle.pid);
        *self.openvpn_handle.lock().await = Some(handle);

        let local_ip = match tokio::time::timeout(Duration::from_secs(25), ready_rx).await {
            Ok(Ok(Ok(ip))) => ip.unwrap_or_else(|| "svpn-ovpn0".into()),
            Ok(Ok(Err(e))) => return Err(e),
            Ok(Err(_)) => return Err("OpenVPN exited unexpectedly during handshake".into()),
            Err(_) => return Err("OpenVPN timed out after 25s".into()),
        };

        if settings.kill_switch {
            let mut ips = Vec::new();
            let resolved = resolve_host_ipv4(&summary.remote_host).await;
            if let Ok(ip) = resolved.parse::<IpAddr>() {
                ips.push(ip);
            }
            let ks_cfg = LinuxKillSwitchConfig {
                allow_lan: settings.bypass_private_ips,
                allow_ipv6: settings.prefer_ipv6,
                allowed_server_ips: ips,
                tunnel_ifaces: vec!["svpn-ovpn0".into(), "tun+".into()],
                allow_lan_port: None,
            };
            let backend = install_linux_killswitch(&ks_cfg)?;
            self.push_log("info", format!("Kill Switch active via {backend} (OpenVPN)")).await;
        }

        Ok((format!("OpenVPN ({})", summary.proto.to_uppercase()), local_ip))
    }

    async fn connect_openconnect(
        &self,
        profile: &VpnProfile,
        settings: &AppSettings,
    ) -> Result<(String, String), String> {
        let bin = find_linux_binary(&["openconnect"]).ok_or_else(|| {
            "openconnect is not installed (`sudo apt install openconnect` or `sudo dnf install openconnect`).".to_string()
        })?;
        let mut cmd = Command::new(&bin);
        cmd.arg("--protocol=anyconnect")
            .arg(format!("{}:{}", profile.server_address, profile.port))
            .arg("--interface=svpn-oc0")
            .arg("--passwd-on-stdin");
        if !profile.username.is_empty() {
            cmd.arg(format!("--user={}", profile.username));
        }
        if let Some(ref g) = profile.open_connect_group_label.as_ref().or(profile.open_connect_group.as_ref()) {
            if !g.trim().is_empty() {
                cmd.arg(format!("--authgroup={}", g.trim()));
            }
        }
        if profile.disable_dtls {
            cmd.arg("--no-dtls");
        }
        cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut child = cmd.spawn().map_err(|e| format!("Failed spawning openconnect: {e}"))?;
        if let Some(mut stdin) = child.stdin.take() {
            use tokio::io::AsyncWriteExt;
            let _ = stdin.write_all(format!("{}\n", profile.password).as_bytes()).await;
        }
        let pid = child.id().unwrap_or(0);
        self.active_pids.lock().await.push(pid);

        if settings.kill_switch {
            let mut ips = Vec::new();
            let resolved = resolve_host_ipv4(&profile.server_address).await;
            if let Ok(ip) = resolved.parse::<IpAddr>() {
                ips.push(ip);
            }
            let ks_cfg = LinuxKillSwitchConfig {
                allow_lan: settings.bypass_private_ips,
                allow_ipv6: settings.prefer_ipv6,
                allowed_server_ips: ips,
                tunnel_ifaces: vec!["svpn-oc0".into(), "tun+".into()],
                allow_lan_port: None,
            };
            let _ = install_linux_killswitch(&ks_cfg)?;
        }

        tokio::spawn(async move {
            let _ = child.wait().await;
        });
        Ok(("OpenConnect (Linux)".into(), "svpn-oc0".into()))
    }

    async fn connect_ikev2(
        &self,
        profile: &VpnProfile,
        _settings: &AppSettings,
    ) -> Result<(String, String), String> {
        let swanctl = find_linux_binary(&["swanctl"]).ok_or_else(|| {
            "strongSwan `swanctl` is not installed (`sudo apt install strongswan-swanctl` or `sudo dnf install strongswan`).".to_string()
        })?;
        let conf = build_strongswan_ikev2_conf(
            &profile.server_address,
            profile.ikev2_remote_id.as_deref().unwrap_or(&profile.server_address),
            profile.ikev2_auth_type.as_deref().unwrap_or("eap"),
            &profile.username,
            &profile.password,
        )?;
        let conf_path = PathBuf::from("/etc/swanctl/conf.d/securevpn-ikev2.conf");
        std::fs::write(&conf_path, conf).map_err(|e| format!("Could not write swanctl config: {e}"))?;
        let load = Command::new(&swanctl).args(["--load-all"]).status().await.map_err(|e| e.to_string())?;
        if !load.success() {
            return Err("swanctl --load-all failed (ensure strongswan-starter / charon is running)".into());
        }
        let init = Command::new(&swanctl)
            .args(["--initiate", "--child", "default"])
            .status()
            .await
            .map_err(|e| e.to_string())?;
        if !init.success() {
            return Err("strongSwan IKEv2 initiation failed".into());
        }
        Ok(("strongSwan IKEv2".into(), "IKEv2".into()))
    }

    async fn connect_singbox_or_xray(
        &self,
        profile: &VpnProfile,
        settings: &AppSettings,
        session: u64,
    ) -> Result<(String, String), String> {
        let sb_bin = self
            .resolve_core_bin("sing-box")
            .ok_or_else(|| "sing-box binary not found in /usr/lib/secure-vpn/ or PATH".to_string())?;
        let resolved_ip = resolve_host_ipv4(&profile.server_address).await;
        let rules_dir = self.resolve_rules_dir();
        let cache_dir = self.store.root().join("cache");
        let _ = std::fs::create_dir_all(&cache_dir);

        let chain_entry = if !settings.chain_proxy_profile_id.is_empty()
            && settings.chain_proxy_profile_id != profile.id
        {
            let all = self.store.load_profiles();
            if let Some(entry) = all.into_iter().find(|p| p.id == settings.chain_proxy_profile_id) {
                let entry_ip = resolve_host_ipv4(&entry.server_address).await;
                Some((entry, entry_ip))
            } else {
                None
            }
        } else {
            None
        };

        let active_core = if chain_entry.is_some() {
            ActiveCore::Singbox
        } else {
            resolve_active_core(profile, settings)
        };

        let mut xray_port: Option<u16> = None;
        if active_core == ActiveCore::Xray {
            let xray_bin = self
                .resolve_core_bin("xray")
                .ok_or_else(|| "xray binary not found in /usr/lib/secure-vpn/ or PATH".to_string())?;
            let xport = 20810u16;
            let xcfg = build_xray_bridge_config(profile, &resolved_ip, xport)?;
            let xcfg_path = PathBuf::from("/tmp/securevpn-xray.json");
            std::fs::write(&xcfg_path, serde_json::to_string_pretty(&xcfg).unwrap())
                .map_err(|e| e.to_string())?;
            let mut xchild = Command::new(&xray_bin)
                .args(["run", "-c"])
                .arg(&xcfg_path)
                .stdout(Stdio::null())
                .stderr(Stdio::piped())
                .spawn()
                .map_err(|e| format!("Failed starting xray: {e}"))?;
            if let Some(pid) = xchild.id() {
                self.active_pids.lock().await.push(pid);
            }
            tokio::spawn(async move { let _ = xchild.wait().await; });
            tokio::time::sleep(Duration::from_millis(350)).await;
            xray_port = Some(xport);
        }

        let sb_cfg = build_full_singbox_config(
            profile,
            &resolved_ip,
            settings,
            rules_dir.as_deref(),
            &cache_dir,
            xray_port,
            chain_entry.as_ref().map(|(p, ip)| (p, ip.as_str())),
            true,
        )?;
        let sb_cfg_path = PathBuf::from("/tmp/securevpn-singbox.json");
        std::fs::write(&sb_cfg_path, serde_json::to_string_pretty(&sb_cfg).unwrap())
            .map_err(|e| e.to_string())?;

        // Validate config before spawning
        let chk = Command::new(&sb_bin)
            .args(["check", "-c"])
            .arg(&sb_cfg_path)
            .output()
            .await
            .map_err(|e| format!("Failed validating sing-box config: {e}"))?;
        if !chk.status.success() {
            let err = String::from_utf8_lossy(&chk.stderr).trim().to_string();
            return Err(format!("sing-box config validation failed: {err}"));
        }

        let mut sb_child = Command::new(&sb_bin)
            .args(["run", "-c"])
            .arg(&sb_cfg_path)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("Failed starting sing-box: {e}"))?;

        let pid = sb_child.id().unwrap_or(0);
        self.active_pids.lock().await.push(pid);

        if let Some(stderr) = sb_child.stderr.take() {
            let logs = self.logs.clone();
            tokio::spawn(async move {
                let mut lines = BufReader::new(stderr).lines();
                while let Ok(Some(l)) = lines.next_line().await {
                    let t = l.trim();
                    if !t.is_empty() {
                        let mut g = logs.lock().await;
                        if g.len() >= MAX_LOGS { g.pop_front(); }
                        g.push_back(VpnLog {
                            level: if t.contains("FATAL") || t.contains("ERROR") { "error".into() } else { "info".into() },
                            message: t.to_string(),
                            timestamp: chrono::Utc::now().timestamp_millis() as u64,
                        });
                    }
                }
            });
        }

        tokio::time::sleep(Duration::from_millis(600)).await;
        if let Ok(Some(status)) = sb_child.try_wait() {
            return Err(format!("sing-box exited immediately with status {status}"));
        }

        let is_proxy_mode = settings.connection_mode.eq_ignore_ascii_case("proxy");
        if is_proxy_mode {
            enable_linux_system_proxy(APP_PROXY_PORT, settings.bypass_private_ips, &settings.bypass_domains)?;
        } else if settings.kill_switch {
            let mut ips = Vec::new();
            if let Ok(ip) = resolved_ip.parse::<IpAddr>() {
                ips.push(ip);
            }
            if let Some((_, ref eip)) = chain_entry {
                if let Ok(ip) = eip.parse::<IpAddr>() {
                    ips.push(ip);
                }
            }
            let ks_cfg = LinuxKillSwitchConfig {
                allow_lan: settings.bypass_private_ips || settings.allow_lan,
                allow_ipv6: settings.prefer_ipv6,
                allowed_server_ips: ips,
                tunnel_ifaces: vec![LINUX_TUN_IFACE.into()],
                allow_lan_port: if settings.allow_lan { Some(settings.lan_proxy_port) } else { None },
            };
            let backend = install_linux_killswitch(&ks_cfg)?;
            self.push_log("info", format!("Kill Switch active via {backend}")).await;
        }

        // Background exit watcher + Clash API stats poller
        let state_watch = self.state.clone();
        let is_running_watch = self.is_running.clone();
        let sess_watch = self.session.clone();
        tokio::spawn(async move {
            let _ = sb_child.wait().await;
            if is_running_watch.load(Ordering::SeqCst) && sess_watch.load(Ordering::SeqCst) == session {
                is_running_watch.store(false, Ordering::SeqCst);
                let mut st = state_watch.lock().await;
                st.status = "disconnected".into();
            }
        });

        let state_poll = self.state.clone();
        let is_running_poll = self.is_running.clone();
        let sess_poll = self.session.clone();
        let store_poll = self.store.clone();
        tokio::spawn(async move {
            let started = Instant::now();
            let client = reqwest::Client::builder().timeout(Duration::from_millis(800)).build().ok();
            let mut last_rx = 0u64;
            let mut last_tx = 0u64;
            while is_running_poll.load(Ordering::SeqCst) && sess_poll.load(Ordering::SeqCst) == session {
                tokio::time::sleep(Duration::from_secs(1)).await;
                if let Some(ref c) = client {
                    if let Ok(resp) = c.get(format!("http://127.0.0.1:{CLASH_API_PORT}/connections")).send().await {
                        if let Ok(v) = resp.json::<Value>().await {
                            let dl = v["downloadTotal"].as_u64().unwrap_or(0);
                            let ul = v["uploadTotal"].as_u64().unwrap_or(0);
                            let drx = dl.saturating_sub(last_rx);
                            let dtx = ul.saturating_sub(last_tx);
                            last_rx = dl;
                            last_tx = ul;
                            if drx > 0 || dtx > 0 {
                                let sc = store_poll.clone();
                                tokio::task::spawn_blocking(move || sc.record_usage_delta(drx, dtx, 1, false));
                            }
                            let mut st = state_poll.lock().await;
                            st.stats.total_downloaded = dl;
                            st.stats.total_uploaded = ul;
                            st.stats.download_speed = drx;
                            st.stats.upload_speed = dtx;
                            st.stats.connected_time = started.elapsed().as_millis() as u64;
                        }
                    }
                }
            }
        });

        let label = match (active_core, is_proxy_mode) {
            (ActiveCore::Xray, true) => "Xray + sing-box (Proxy)".into(),
            (ActiveCore::Xray, false) => "Xray + sing-box TUN".into(),
            (ActiveCore::Singbox, true) => "sing-box (Proxy)".into(),
            (ActiveCore::Singbox, false) => "sing-box TUN".into(),
        };
        let priv_ip = if is_proxy_mode {
            format!("127.0.0.1:{APP_PROXY_PORT}")
        } else {
            "172.19.0.1".into()
        };
        Ok((label, priv_ip))
    }

    pub async fn disconnect(&self) {
        self.session.fetch_add(1, Ordering::SeqCst);
        self.is_running.store(false, Ordering::SeqCst);

        if let Some(h) = self.openvpn_handle.lock().await.take() {
            h.request_stop();
            tokio::time::sleep(Duration::from_millis(250)).await;
            h.cleanup_files();
        }

        let pids: Vec<u32> = self.active_pids.lock().await.drain(..).collect();
        kill_pids_os(&pids);

        remove_linux_killswitch();
        disable_linux_system_proxy();

        let mut st = self.state.lock().await;
        st.status = "disconnected".into();
        st.profile = None;
        st.stats = VpnStats::default();
        st.error_message = None;
    }

    pub async fn fetch_and_add_subscription(&self, url: &str, name_override: Option<&str>) -> Result<Value, String> {
        let client = reqwest::Client::builder()
            .user_agent("v2rayN/7.0")
            .timeout(Duration::from_secs(20))
            .build()
            .map_err(|e| e.to_string())?;
        let resp = client.get(url).send().await.map_err(|e| format!("Failed fetching subscription: {e}"))?;
        let mut headers = HashMap::new();
        for (k, v) in resp.headers() {
            if let Ok(vs) = v.to_str() {
                headers.insert(k.as_str().to_ascii_lowercase(), vs.to_string());
            }
        }
        let body = resp.text().await.map_err(|e| e.to_string())?;
        let parsed = parse_subscription_response(url, &body, &headers);
        if parsed.profiles.is_empty() {
            return Err("No valid VPN profiles found in subscription response".into());
        }

        let mut subs = self.store.load_subscriptions();
        let now = chrono::Utc::now().timestamp_millis() as u64;
        let sub_id = subs
            .iter()
            .find(|s| s.url == url)
            .map(|s| s.id.clone())
            .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
        let sub_name = name_override
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(String::from)
            .unwrap_or(parsed.name);

        let new_sub = VpnSubscription {
            id: sub_id.clone(),
            name: sub_name.clone(),
            url: url.to_string(),
            upload: parsed.upload,
            download: parsed.download,
            total: parsed.total,
            expire: parsed.expire,
            last_updated: now,
            created_at: now,
        };
        subs.retain(|s| s.id != sub_id);
        subs.push(new_sub);
        self.store.save_subscriptions(&subs)?;

        let mut profiles = self.store.load_profiles();
        profiles.retain(|p| p.subscription_id.as_deref() != Some(sub_id.as_str()));
        let count = parsed.profiles.len();
        for mut p in parsed.profiles {
            p.subscription_id = Some(sub_id.clone());
            profiles.push(p);
        }
        self.store.save_profiles(&profiles)?;

        Ok(json!({ "id": sub_id, "name": sub_name, "count": count }))
    }

    pub fn import_text(&self, raw: &str, fallback_name: Option<&str>) -> Result<usize, String> {
        let parsed = parse_import_payload(raw, fallback_name);
        if parsed.is_empty() {
            return Err("No supported VPN profile found in input".into());
        }
        let mut profiles = self.store.load_profiles();
        let count = parsed.len();
        profiles.extend(parsed);
        self.store.save_profiles(&profiles)?;
        Ok(count)
    }

    pub fn export_backup(&self, out_path: &Path, password: &str) -> Result<usize, String> {
        let profiles = self.store.load_profiles();
        let subs = self.store.load_subscriptions();
        let enc = encrypt_svpn_backup(&profiles, &subs, password, "linux", SVPN_PBKDF2_ITERATIONS)?;
        std::fs::write(out_path, enc).map_err(|e| format!("Failed writing backup: {e}"))?;
        Ok(profiles.len())
    }

    pub fn import_backup(&self, in_path: &Path, password: &str) -> Result<usize, String> {
        let raw = std::fs::read_to_string(in_path).map_err(|e| format!("Failed reading backup: {e}"))?;
        let payload = decrypt_svpn_backup(&raw, password)?;
        let mut existing = self.store.load_profiles();
        let mut added = 0usize;
        if let Some(profs) = payload.profiles {
            added = profs.len();
            existing.extend(profs);
            self.store.save_profiles(&existing)?;
        }
        Ok(added)
    }

    pub async fn check_updates(&self, edition: LinuxEdition) -> Result<Value, String> {
        let cur = env!("CARGO_PKG_VERSION");
        let app_cand = check_linux_app_update(cur, edition).await?;
        Ok(json!({
            "currentVersion": cur,
            "available": app_cand,
        }))
    }

    pub async fn install_app_update(&self, edition: LinuxEdition) -> Result<Value, String> {
        let cur = env!("CARGO_PKG_VERSION");
        let cand = check_linux_app_update(cur, edition)
            .await?
            .ok_or_else(|| "Secure VPN is already up to date.".to_string())?;
        let pkg_path = download_verified_package(&cand, Path::new("/tmp/securevpn-updates")).await?;
        self.disconnect().await;
        let msg = install_linux_package(&pkg_path, cand.package_format)?;
        let _ = std::fs::remove_file(&pkg_path);
        Ok(json!({
            "version": cand.version,
            "package": cand.asset_name,
            "message": msg,
        }))
    }

    pub async fn check_cores(&self) -> Result<Value, String> {
        let sb_latest = check_core_latest(SINGBOX_REPO).await.ok();
        let xr_latest = check_core_latest(XRAY_REPO).await.ok();
        Ok(json!({
            "singbox": { "path": self.resolve_core_bin("sing-box"), "latest": sb_latest },
            "xray": { "path": self.resolve_core_bin("xray"), "latest": xr_latest },
        }))
    }

    pub async fn update_core(&self, core: &str) -> Result<Value, String> {
        let dest_dir = self.store.root().join("cores");
        let target = match core {
            "singbox" | "sing-box" => dest_dir.join("sing-box"),
            "xray" | "xray-core" => dest_dir.join("xray"),
            other => return Err(format!("Unknown core '{other}'")),
        };
        self.disconnect().await;
        let ver = update_linux_core_binary(core, &target).await?;
        Ok(json!({ "core": core, "version": ver, "path": target }))
    }

    pub async fn update_rules(&self) -> Result<Value, String> {
        let dest = self.store.root().join("rules");
        let ver = update_iran_geo_rules(&dest).await?;
        Ok(json!({ "version": ver, "dir": dest }))
    }

    pub fn usage_history(&self) -> UsageHistory {
        self.store.load_usage()
    }
}

fn kill_pids_os(pids: &[u32]) {
    #[cfg(unix)]
    {
        for &pid in pids {
            if pid > 0 {
                unsafe {
                    libc::kill(pid as libc::pid_t, libc::SIGTERM);
                }
            }
        }
        std::thread::sleep(Duration::from_millis(150));
        for &pid in pids {
            if pid > 0 {
                unsafe {
                    libc::kill(pid as libc::pid_t, libc::SIGKILL);
                }
            }
        }
    }
    #[cfg(windows)]
    {
        let _ = pids;
    }
}
