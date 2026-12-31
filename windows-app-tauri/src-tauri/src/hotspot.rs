use std::collections::HashSet;
use std::ffi::CStr;
use std::net::Ipv4Addr;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, State};

use crate::state::VpnLog;

/// Candidate VPN tunnel adapter friendly names managed by Secure VPN, in priority order.
pub const VPN_UPLINK_ADAPTERS: &[&str] = &["SecureVPN-SB", "SecureVPN-OVPN", "SecureVPN", "SecureVPN-IKEv2"];

const START_TIMEOUT: Duration = Duration::from_secs(28);
const STOP_TIMEOUT: Duration = Duration::from_secs(6);
const EXIT_STOP_TIMEOUT: Duration = Duration::from_millis(2500);
const STATUS_POLL: Duration = Duration::from_secs(3);
const CLIENT_DETAIL_REFRESH_INTERVAL: Duration = Duration::from_secs(15);
const CLIENT_FETCH_TIMEOUT: Duration = Duration::from_millis(2500);
const UPLINK_WAIT_TIMEOUT: Duration = Duration::from_secs(6);
const TRANSITION_WAIT_TIMEOUT: Duration = Duration::from_secs(8);
const WINRT_START_OP_TIMEOUT: Duration = Duration::from_secs(12);
const WINRT_STOP_OP_TIMEOUT: Duration = Duration::from_secs(5);
const WINRT_CONFIG_OP_TIMEOUT: Duration = Duration::from_secs(5);
const MAX_UPLINK_MISS_TICKS: u32 = 2;
const MAX_IN_TRANSITION_TICKS: u32 = 6;
const MAX_OFF_TICKS_BEFORE_RECOVER: u32 = 2;
const MAX_RPC_ERROR_TICKS: u32 = 3;
const AUTO_RECOVER_COOLDOWN: Duration = Duration::from_secs(60);

/// Platform-independent health tracker for the hotspot monitor loop.
/// Prevents false disconnects on brief `InTransition` / `Unknown` Wi-Fi channel scans
/// or single-tick adapter glitches, and coordinates bounded automatic recovery.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum PollObservation {
    On,
    InTransition,
    Off,
    RpcError,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum PollAction {
    Healthy,
    WaitTransient,
    AttemptRecovery,
    StopFailed(&'static str),
    StopUplinkLost,
}

#[derive(Debug, Default)]
pub(crate) struct HotspotHealthTracker {
    pub(crate) uplink_miss_ticks: u32,
    pub(crate) in_transition_ticks: u32,
    pub(crate) off_ticks: u32,
    pub(crate) rpc_error_ticks: u32,
    pub(crate) last_recovery_at: Option<Instant>,
    pub(crate) recovery_attempts: u32,
}

impl HotspotHealthTracker {
    pub(crate) fn evaluate(&mut self, uplink_up: bool, obs: PollObservation, now: Instant) -> PollAction {
        if !uplink_up {
            self.uplink_miss_ticks = self.uplink_miss_ticks.saturating_add(1);
            if self.uplink_miss_ticks >= MAX_UPLINK_MISS_TICKS {
                return PollAction::StopUplinkLost;
            }
            return PollAction::WaitTransient;
        }
        self.uplink_miss_ticks = 0;

        match obs {
            PollObservation::On => {
                self.in_transition_ticks = 0;
                self.off_ticks = 0;
                self.rpc_error_ticks = 0;
                PollAction::Healthy
            }
            PollObservation::InTransition => {
                self.off_ticks = 0;
                self.rpc_error_ticks = 0;
                self.in_transition_ticks = self.in_transition_ticks.saturating_add(1);
                if self.in_transition_ticks < MAX_IN_TRANSITION_TICKS {
                    PollAction::WaitTransient
                } else {
                    self.request_recovery_or_fail(now, "Windows Mobile Hotspot stayed stuck in transition.")
                }
            }
            PollObservation::Off => {
                self.in_transition_ticks = 0;
                self.rpc_error_ticks = 0;
                self.off_ticks = self.off_ticks.saturating_add(1);
                if self.off_ticks < MAX_OFF_TICKS_BEFORE_RECOVER {
                    PollAction::WaitTransient
                } else {
                    self.request_recovery_or_fail(now, "Windows turned off the Mobile Hotspot.")
                }
            }
            PollObservation::RpcError => {
                self.rpc_error_ticks = self.rpc_error_ticks.saturating_add(1);
                if self.rpc_error_ticks <= MAX_RPC_ERROR_TICKS {
                    PollAction::WaitTransient
                } else {
                    self.request_recovery_or_fail(now, "Windows Mobile Hotspot service (icssvc) stopped responding.")
                }
            }
        }
    }

    fn request_recovery_or_fail(&mut self, now: Instant, fail_msg: &'static str) -> PollAction {
        let cooldown_ok = self
            .last_recovery_at
            .is_none_or(|prev| now.saturating_duration_since(prev) >= AUTO_RECOVER_COOLDOWN);
        if cooldown_ok && self.recovery_attempts < 3 {
            self.last_recovery_at = Some(now);
            self.recovery_attempts += 1;
            self.in_transition_ticks = 0;
            self.off_ticks = 0;
            self.rpc_error_ticks = 0;
            PollAction::AttemptRecovery
        } else {
            PollAction::StopFailed(fail_msg)
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum HotspotLifecycleState {
    Stopped,
    Starting,
    Running,
    Stopping,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HotspotStartConfig {
    pub ssid: String,
    pub password: String,
    /// `"auto"`, `"2.4"`, or `"5"`.
    #[serde(default = "default_band")]
    pub band: String,
    /// Optional Wi-Fi adapter GUID (`{xxxxxxxx-...}` or `xxxxxxxx-...`). Empty means Windows Auto.
    #[serde(default, rename = "adapterId")]
    pub adapter_id: Option<String>,
}

fn default_band() -> String {
    "auto".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HotspotAdapter {
    pub id: String,
    pub name: String,
    pub description: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HotspotClient {
    pub mac: String,
    pub hosts: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HotspotStatus {
    pub state: HotspotLifecycleState,
    pub ssid: String,
    pub band: String,
    /// `"lan-to-wifi"`, `"wifi-repeater"`, `"wifi-idle"`, or `"no-wifi"`.
    #[serde(rename = "sharingMode")]
    pub sharing_mode: String,
    #[serde(rename = "internetAdapter")]
    pub internet_adapter: Option<String>,
    #[serde(rename = "uplinkAdapter")]
    pub uplink_adapter: Option<String>,
    #[serde(rename = "apAdapter")]
    pub ap_adapter: Option<String>,
    pub gateway: Option<String>,
    pub clients: u32,
    #[serde(rename = "maxClients")]
    pub max_clients: u32,
    pub devices: Vec<HotspotClient>,
    pub message: Option<String>,
    #[serde(rename = "updatedAt")]
    pub updated_at: u64,
}

impl Default for HotspotStatus {
    fn default() -> Self {
        Self {
            state: HotspotLifecycleState::Stopped,
            ssid: String::new(),
            band: "auto".to_string(),
            sharing_mode: "wifi-idle".to_string(),
            internet_adapter: None,
            uplink_adapter: None,
            ap_adapter: None,
            gateway: None,
            clients: 0,
            max_clients: 8,
            devices: Vec::new(),
            message: None,
            updated_at: now_ms(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HotspotPrerequisites {
    pub supported: bool,
    #[serde(rename = "hasWifiAdapter")]
    pub has_wifi_adapter: bool,
    #[serde(rename = "wifiAdapters")]
    pub wifi_adapters: Vec<HotspotAdapter>,
    /// `"lan-to-wifi"` (Ethernet + Wi-Fi), `"wifi-repeater"` (Wi-Fi only, no LAN cable), `"wifi-idle"`, or `"no-wifi"`.
    #[serde(rename = "sharingMode")]
    pub sharing_mode: String,
    #[serde(rename = "internetAdapter")]
    pub internet_adapter: Option<String>,
    #[serde(rename = "uplinkAdapter")]
    pub uplink_adapter: Option<String>,
    #[serde(rename = "uplinkReady")]
    pub uplink_ready: bool,
    #[serde(rename = "tetheringCapability")]
    pub tethering_capability: String,
    #[serde(rename = "externalHotspotActive")]
    pub external_hotspot_active: bool,
    #[serde(rename = "serviceAvailable")]
    pub service_available: bool,
    pub note: Option<String>,
}

fn now_ms() -> u64 {
    chrono::Utc::now().timestamp_millis() as u64
}

pub fn validate_start_config(config: &HotspotStartConfig) -> Result<(), String> {
    let ssid = config.ssid.trim();
    if ssid.is_empty() {
        return Err("Hotspot Wi-Fi name (SSID) cannot be empty.".into());
    }
    if ssid.len() > 32 {
        return Err("Hotspot Wi-Fi name (SSID) must be 32 bytes or fewer.".into());
    }
    if config.password.len() < 8 || config.password.len() > 63 {
        return Err("Hotspot password must be between 8 and 63 characters (WPA2/WPA3 requirement).".into());
    }
    let band = config.band.trim().to_ascii_lowercase();
    if !matches!(band.as_str(), "auto" | "2.4" | "5") {
        return Err(format!("Unsupported Wi-Fi band '{}'. Use auto, 2.4, or 5.", config.band));
    }
    Ok(())
}

/// Shared Tauri-managed controller for the VPN Wi-Fi Hotspot worker.
pub struct HotspotManager {
    inner: Mutex<HotspotInner>,
}

struct HotspotInner {
    worker: Option<Worker>,
    status: HotspotStatus,
    last_config: Option<HotspotStartConfig>,
    /// True when the hotspot was actively running before an internal reconnect / server switch
    /// so the app can re-bind it once the fresh VPN TUN adapter comes back up.
    was_active_before_reconnect: bool,
}

impl Default for HotspotManager {
    fn default() -> Self {
        Self {
            inner: Mutex::new(HotspotInner {
                worker: None,
                status: HotspotStatus::default(),
                last_config: None,
                was_active_before_reconnect: false,
            }),
        }
    }
}

impl HotspotManager {
    pub fn current_status(&self) -> HotspotStatus {
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if guard.worker.as_ref().is_some_and(Worker::is_finished) {
            if let Some(worker) = guard.worker.take() {
                worker.join();
            }
            if guard.status.state == HotspotLifecycleState::Running
                || guard.status.state == HotspotLifecycleState::Starting
            {
                guard.status.state = HotspotLifecycleState::Stopped;
                guard.status.clients = 0;
                guard.status.devices.clear();
                guard.status.updated_at = now_ms();
            }
        }
        guard.status.clone()
    }

    pub fn is_active(&self) -> bool {
        let st = self.current_status();
        matches!(st.state, HotspotLifecycleState::Running | HotspotLifecycleState::Starting)
    }

    pub fn mark_reconnect_intent(&self) -> Option<HotspotStartConfig> {
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if guard.worker.is_some()
            && matches!(guard.status.state, HotspotLifecycleState::Running | HotspotLifecycleState::Starting)
        {
            guard.was_active_before_reconnect = true;
            return guard.last_config.clone();
        }
        None
    }

    pub fn take_reconnect_config(&self) -> Option<HotspotStartConfig> {
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if guard.was_active_before_reconnect {
            guard.was_active_before_reconnect = false;
            return guard.last_config.clone();
        }
        None
    }

    pub fn clear_reconnect_intent(&self) {
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        guard.was_active_before_reconnect = false;
    }

    pub fn start(&self, app: &AppHandle, config: HotspotStartConfig) -> Result<HotspotStatus, String> {
        validate_start_config(&config)?;

        // Stop any existing worker cleanly before starting a fresh session.
        let _ = self.stop_internal(app, false, None, STOP_TIMEOUT);

        let sanitized = HotspotStartConfig {
            ssid: config.ssid.trim().to_string(),
            password: config.password.clone(),
            band: config.band.trim().to_ascii_lowercase(),
            adapter_id: config
                .adapter_id
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(String::from),
        };

        {
            let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            guard.last_config = Some(sanitized.clone());
            guard.was_active_before_reconnect = false;
            guard.status = HotspotStatus {
                state: HotspotLifecycleState::Starting,
                ssid: sanitized.ssid.clone(),
                band: sanitized.band.clone(),
                message: Some("Starting Wi-Fi VPN Hotspot...".into()),
                updated_at: now_ms(),
                ..HotspotStatus::default()
            };
            let _ = app.emit("hotspot:statusChanged", guard.status.clone());
        }

        let app_for_pub = app.clone();
        let manager_handle = app.clone();
        let publisher: Publisher = Arc::new(move |next_status: HotspotStatus| {
            if let Some(mgr) = manager_handle.try_state::<HotspotManager>() {
                let mut g = mgr.inner.lock().unwrap_or_else(|e| e.into_inner());
                g.status = next_status.clone();
            }
            let _ = app_for_pub.emit("hotspot:statusChanged", next_status);
        });

        let app_for_log = app.clone();
        if let Some(diag) = app.try_state::<crate::hotspot_diag::HotspotDiagnostics>() {
            diag.register_secret(&sanitized.password);
            if diag.is_enabled() {
                diag.log_event(
                    "START",
                    format!(
                        "Hotspot start requested: ssid='{}' band='{}' adapter={:?}",
                        sanitized.ssid, sanitized.band, sanitized.adapter_id
                    ),
                );
            }
        }
        let logger: Logger = Arc::new(move |level: &str, msg: String| {
            if let Some(diag) = app_for_log.try_state::<crate::hotspot_diag::HotspotDiagnostics>() {
                if diag.is_enabled() {
                    diag.log_event(&level.to_ascii_uppercase(), &msg);
                }
            }
            let _ = app_for_log.emit(
                "vpn:log",
                VpnLog {
                    level: level.to_string(),
                    message: format!("[Hotspot] {msg}"),
                    timestamp: now_ms(),
                },
            );
        });

        match platform::start_worker(app.clone(), sanitized.clone(), publisher, logger) {
            Ok((worker, status)) => {
                let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
                guard.worker = Some(worker);
                guard.status = status.clone();
                let _ = app.emit("hotspot:statusChanged", status.clone());
                let _ = app.emit(
                    "vpn:log",
                    VpnLog {
                        level: "info".into(),
                        message: format!(
                            "[Hotspot] Active: SSID '{}' ({}) sharing VPN uplink '{}' (Gateway: {})",
                            status.ssid,
                            band_display(&status.band),
                            status.uplink_adapter.as_deref().unwrap_or("VPN"),
                            status.gateway.as_deref().unwrap_or("192.168.137.1"),
                        ),
                        timestamp: now_ms(),
                    },
                );
                if let Some(diag) = app.try_state::<crate::hotspot_diag::HotspotDiagnostics>() {
                    if diag.is_enabled() {
                        diag.log_event(
                            "START_OK",
                            format!(
                                "Hotspot active: ssid='{}' mode='{}' internet={:?} uplink={:?} ap={:?} gw={:?} maxClients={}",
                                status.ssid,
                                status.sharing_mode,
                                status.internet_adapter,
                                status.uplink_adapter,
                                status.ap_adapter,
                                status.gateway,
                                status.max_clients
                            ),
                        );
                        let app_snap = app.clone();
                        std::thread::spawn(move || {
                            if let Some(d) = app_snap.try_state::<crate::hotspot_diag::HotspotDiagnostics>() {
                                d.record_env_snapshot("HOTSPOT_STARTED");
                            }
                        });
                    }
                }
                Ok(status)
            }
            Err(err) => {
                if let Some(diag) = app.try_state::<crate::hotspot_diag::HotspotDiagnostics>() {
                    if diag.is_enabled() {
                        diag.log_event("START_FAIL", format!("Hotspot start failed: {err}"));
                        let app_snap = app.clone();
                        std::thread::spawn(move || {
                            if let Some(d) = app_snap.try_state::<crate::hotspot_diag::HotspotDiagnostics>() {
                                d.record_env_snapshot("HOTSPOT_START_FAILED");
                                d.record_windows_events("HOTSPOT_START_FAILED", 5);
                            }
                        });
                    }
                }
                let failed = HotspotStatus {
                    state: HotspotLifecycleState::Failed,
                    ssid: sanitized.ssid,
                    band: sanitized.band,
                    message: Some(err.clone()),
                    updated_at: now_ms(),
                    ..HotspotStatus::default()
                };
                {
                    let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
                    guard.worker = None;
                    guard.status = failed.clone();
                }
                let _ = app.emit("hotspot:statusChanged", failed);
                let _ = app.emit(
                    "vpn:log",
                    VpnLog {
                        level: "warning".into(),
                        message: format!("[Hotspot] Start failed: {err}"),
                        timestamp: now_ms(),
                    },
                );
                Err(err)
            }
        }
    }

    pub fn stop_sync(&self, app: &AppHandle, reason: Option<&str>) -> Result<HotspotStatus, String> {
        self.stop_internal(app, true, reason, STOP_TIMEOUT)
    }

    /// Bounded stop used on window close / process exit so an unresponsive Windows `icssvc`
    /// can NEVER freeze the UI thread or hang app shutdown.
    pub fn stop_sync_for_exit(&self, app: &AppHandle, reason: Option<&str>) -> Result<HotspotStatus, String> {
        self.stop_internal(app, false, reason, EXIT_STOP_TIMEOUT)
    }

    fn stop_internal(
        &self,
        app: &AppHandle,
        emit_event: bool,
        reason: Option<&str>,
        timeout: Duration,
    ) -> Result<HotspotStatus, String> {
        let (worker, prev_ssid, prev_band) = {
            let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            let w = guard.worker.take();
            let ssid = guard.status.ssid.clone();
            let band = guard.status.band.clone();
            if w.is_some() && emit_event {
                guard.status.state = HotspotLifecycleState::Stopping;
                guard.status.updated_at = now_ms();
                let _ = app.emit("hotspot:statusChanged", guard.status.clone());
            }
            (w, ssid, band)
        };

        let stop_res = if let Some(w) = worker {
            w.stop(timeout)
        } else {
            Ok(())
        };

        let stopped = HotspotStatus {
            state: HotspotLifecycleState::Stopped,
            ssid: prev_ssid,
            band: prev_band,
            message: reason.map(String::from),
            updated_at: now_ms(),
            ..HotspotStatus::default()
        };

        {
            let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            guard.status = stopped.clone();
        }

        if emit_event {
            let _ = app.emit("hotspot:statusChanged", stopped.clone());
            if let Some(msg) = reason {
                let _ = app.emit(
                    "vpn:log",
                    VpnLog {
                        level: "info".into(),
                        message: format!("[Hotspot] Stopped: {msg}"),
                        timestamp: now_ms(),
                    },
                );
            }
        }

        match stop_res {
            Ok(()) => Ok(stopped),
            Err(err) => Err(err),
        }
    }
}

fn band_display(band: &str) -> &'static str {
    match band {
        "2.4" => "2.4 GHz",
        "5" => "5 GHz",
        _ => "Auto",
    }
}

type Publisher = Arc<dyn Fn(HotspotStatus) + Send + Sync>;
type Logger = Arc<dyn Fn(&str, String) + Send + Sync>;

enum WorkerCommand {
    Stop(Sender<Result<(), String>>),
}

struct Worker {
    commands: Sender<WorkerCommand>,
    join: Option<JoinHandle<()>>,
}

impl Worker {
    fn is_finished(&self) -> bool {
        self.join.as_ref().is_none_or(JoinHandle::is_finished)
    }

    fn join(mut self) {
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }

    fn stop(mut self, timeout: Duration) -> Result<(), String> {
        let (reply_tx, reply_rx) = mpsc::channel();
        let delivered = self.commands.send(WorkerCommand::Stop(reply_tx)).is_ok();
        if !delivered {
            if let Some(join) = self.join.take() {
                if join.is_finished() {
                    let _ = join.join();
                }
            }
            return Ok(());
        }
        match reply_rx.recv_timeout(timeout) {
            Ok(r) => {
                // Worker finished cleanup cleanly; safe to join without hanging.
                if let Some(join) = self.join.take() {
                    let _ = join.join();
                }
                r
            }
            Err(RecvTimeoutError::Timeout) => {
                // NEVER call blocking join() after a timeout — detach so an unresponsive
                // Windows icssvc RPC can never freeze the UI, Disconnect, or app close.
                let _ = self.join.take();
                Err("Hotspot stop timed out (Windows icssvc unresponsive)".into())
            }
            Err(RecvTimeoutError::Disconnected) => {
                if let Some(join) = self.join.take() {
                    if join.is_finished() {
                        let _ = join.join();
                    }
                }
                Ok(())
            }
        }
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        let (reply_tx, _) = mpsc::channel();
        let _ = self.commands.send(WorkerCommand::Stop(reply_tx));
    }
}

// ---------------------------------------------------------------------------
// Tauri commands
// ---------------------------------------------------------------------------

#[tauri::command]
pub async fn hotspot_get_status(manager: State<'_, HotspotManager>) -> Result<HotspotStatus, String> {
    Ok(manager.current_status())
}

#[tauri::command]
pub async fn hotspot_list_adapters() -> Result<Vec<HotspotAdapter>, String> {
    tokio::task::spawn_blocking(platform::list_wifi_adapters)
        .await
        .map_err(|e| format!("Failed to enumerate Wi-Fi adapters: {e}"))?
}

#[tauri::command]
pub async fn hotspot_check_prerequisites() -> Result<HotspotPrerequisites, String> {
    tokio::task::spawn_blocking(platform::check_prerequisites)
        .await
        .map_err(|e| format!("Failed to check hotspot prerequisites: {e}"))
}

#[tauri::command]
pub async fn hotspot_start(
    app: AppHandle,
    manager: State<'_, HotspotManager>,
    config: HotspotStartConfig,
) -> Result<HotspotStatus, String> {
    // Run WinRT start on a blocking thread so the Tauri IPC thread never stalls.
    let app_clone = app.clone();
    let res = tokio::task::spawn_blocking(move || {
        let mgr = app_clone.state::<HotspotManager>();
        mgr.start(&app_clone, config)
    })
    .await
    .map_err(|e| format!("Hotspot start task failed: {e}"))?;
    let _ = manager;
    res
}

#[tauri::command]
pub async fn hotspot_stop(
    app: AppHandle,
    manager: State<'_, HotspotManager>,
) -> Result<HotspotStatus, String> {
    manager.clear_reconnect_intent();
    let app_clone = app.clone();
    tokio::task::spawn_blocking(move || {
        let mgr = app_clone.state::<HotspotManager>();
        mgr.stop_sync(&app_clone, Some("Stopped by user"))
    })
    .await
    .map_err(|e| format!("Hotspot stop task failed: {e}"))?
}

// ---------------------------------------------------------------------------
// Windows WinRT implementation
// ---------------------------------------------------------------------------

#[cfg(target_os = "windows")]
mod platform {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering as AtomicOrdering};
    use windows::core::{GUID, HSTRING};
    use windows_future::{AsyncStatus, IAsyncAction, IAsyncOperation};
    use windows::Networking::Connectivity::{ConnectionProfile, NetworkAdapter, NetworkInformation};
    use windows::Networking::NetworkOperators::{
        NetworkOperatorTetheringAccessPointConfiguration, NetworkOperatorTetheringManager,
        TetheringCapability, TetheringOperationStatus, TetheringOperationalState, TetheringWiFiBand,
    };
    use windows::Win32::System::WinRT::{RoInitialize, RoUninitialize, RO_INIT_MULTITHREADED};
    use windows_sys::Win32::Foundation::{ERROR_BUFFER_OVERFLOW, NO_ERROR};
    use windows_sys::Win32::NetworkManagement::IpHelper::{
        GetAdaptersAddresses, GAA_FLAG_SKIP_ANYCAST, GAA_FLAG_SKIP_DNS_SERVER,
        GAA_FLAG_SKIP_MULTICAST, IP_ADAPTER_ADDRESSES_LH,
    };
    use windows_sys::Win32::Networking::WinSock::{AF_INET, AF_UNSPEC, SOCKADDR_IN};
    use windows_sys::Win32::System::Power::{
        SetThreadExecutionState, ES_CONTINUOUS, ES_SYSTEM_REQUIRED,
    };

    const IF_TYPE_ETHERNET_CSMACD: u32 = 6;
    const IF_TYPE_IEEE80211: u32 = 71;
    const IF_OPER_STATUS_UP: i32 = 1;
    const IF_OPER_STATUS_NOT_PRESENT: i32 = 6;
    const ICS_SUBNET_PREFIX: [u8; 3] = [192, 168, 137];
    const ICSSVC_REG_KEY: &str = r"HKLM\SYSTEM\CurrentControlSet\Services\icssvc\Settings";

    fn hidden_cmd(program: &str) -> std::process::Command {
        use std::os::windows::process::CommandExt;
        let mut cmd = std::process::Command::new(program);
        cmd.creation_flags(0x08000000);
        cmd
    }

    /// Polls a WinRT `IAsyncOperation<T>` up to `timeout`, cancelling it on expiry so a wedged
    /// Windows `icssvc` RPC call can NEVER hang the hotspot worker or app forever.
    fn await_winrt_op<T>(op: &IAsyncOperation<T>, timeout: Duration, label: &str) -> Result<T, String>
    where
        T: windows::core::RuntimeType,
    {
        let deadline = Instant::now() + timeout;
        loop {
            match op.Status() {
                Ok(AsyncStatus::Completed) => {
                    return op
                        .GetResults()
                        .map_err(|e| format!("{label} failed: {e}"));
                }
                Ok(AsyncStatus::Error) => {
                    return op
                        .GetResults()
                        .map_err(|e| format!("{label} failed: {e}"));
                }
                Ok(AsyncStatus::Canceled) => {
                    return Err(format!("{label} was cancelled by Windows."));
                }
                Ok(AsyncStatus::Started) => {
                    if Instant::now() >= deadline {
                        let _ = op.Cancel();
                        return Err(format!("{label} timed out after {}s (Windows icssvc busy).", timeout.as_secs()));
                    }
                    std::thread::sleep(Duration::from_millis(40));
                }
                Err(e) => return Err(format!("{label} status error: {e}")),
                Ok(_) => {
                    if Instant::now() >= deadline {
                        let _ = op.Cancel();
                        return Err(format!("{label} timed out."));
                    }
                    std::thread::sleep(Duration::from_millis(40));
                }
            }
        }
    }

    /// Polls a WinRT `IAsyncAction` up to `timeout`, cancelling on expiry.
    fn await_winrt_action(op: &IAsyncAction, timeout: Duration, label: &str) -> Result<(), String> {
        let deadline = Instant::now() + timeout;
        loop {
            match op.Status() {
                Ok(AsyncStatus::Completed) => {
                    return op
                        .GetResults()
                        .map_err(|e| format!("{label} failed: {e}"));
                }
                Ok(AsyncStatus::Error) => {
                    return op
                        .GetResults()
                        .map_err(|e| format!("{label} failed: {e}"));
                }
                Ok(AsyncStatus::Canceled) => {
                    return Err(format!("{label} was cancelled by Windows."));
                }
                Ok(AsyncStatus::Started) => {
                    if Instant::now() >= deadline {
                        let _ = op.Cancel();
                        return Err(format!("{label} timed out after {}s.", timeout.as_secs()));
                    }
                    std::thread::sleep(Duration::from_millis(40));
                }
                Err(e) => return Err(format!("{label} status error: {e}")),
                Ok(_) => {
                    if Instant::now() >= deadline {
                        let _ = op.Cancel();
                        return Err(format!("{label} timed out."));
                    }
                    std::thread::sleep(Duration::from_millis(40));
                }
            }
        }
    }

    fn query_reg_dword(key: &str, value_name: &str) -> Option<u32> {
        let out = hidden_cmd("reg")
            .args(["query", key, "/v", value_name])
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        let text = String::from_utf8_lossy(&out.stdout);
        for line in text.lines() {
            if let Some((_, rest)) = line.split_once("REG_DWORD") {
                let tok = rest.trim();
                if let Some(hex) = tok.strip_prefix("0x").or_else(|| tok.strip_prefix("0X")) {
                    if let Ok(v) = u32::from_str_radix(hex, 16) {
                        return Some(v);
                    }
                } else if let Ok(v) = tok.parse::<u32>() {
                    return Some(v);
                }
            }
        }
        None
    }

    fn set_reg_dword(key: &str, value_name: &str, val: u32) {
        let _ = hidden_cmd("reg")
            .args([
                "add",
                key,
                "/v",
                value_name,
                "/t",
                "REG_DWORD",
                "/d",
                &val.to_string(),
                "/f",
            ])
            .output();
    }

    fn delete_reg_value(key: &str, value_name: &str) {
        let _ = hidden_cmd("reg")
            .args(["delete", key, "/v", value_name, "/f"])
            .output();
    }

    /// Disables Windows `icssvc` built-in 5-minute idle (`PeerlessTimeoutEnabled`) and
    /// virtual-TUN NCSI (`PublicConnectionTimeout`) auto-disconnect timers while the hotspot
    /// is active, restoring the original registry values cleanly on stop/drop.
    struct IcssvcTimeoutGuard {
        orig_peerless: Option<u32>,
        orig_public: Option<u32>,
        restored: bool,
    }

    impl IcssvcTimeoutGuard {
        fn acquire() -> Self {
            let orig_peerless = query_reg_dword(ICSSVC_REG_KEY, "PeerlessTimeoutEnabled");
            let orig_public = query_reg_dword(ICSSVC_REG_KEY, "PublicConnectionTimeout");
            // 0 = disable 5-minute idle timeout; 1440 = 24 hours NCSI public connection timeout
            set_reg_dword(ICSSVC_REG_KEY, "PeerlessTimeoutEnabled", 0);
            set_reg_dword(ICSSVC_REG_KEY, "PublicConnectionTimeout", 1440);
            Self {
                orig_peerless,
                orig_public,
                restored: false,
            }
        }

        fn restore(&mut self) {
            if self.restored {
                return;
            }
            self.restored = true;
            match self.orig_peerless {
                Some(v) => set_reg_dword(ICSSVC_REG_KEY, "PeerlessTimeoutEnabled", v),
                None => delete_reg_value(ICSSVC_REG_KEY, "PeerlessTimeoutEnabled"),
            }
            match self.orig_public {
                Some(v) => set_reg_dword(ICSSVC_REG_KEY, "PublicConnectionTimeout", v),
                None => delete_reg_value(ICSSVC_REG_KEY, "PublicConnectionTimeout"),
            }
        }
    }

    impl Drop for IcssvcTimeoutGuard {
        fn drop(&mut self) {
            self.restore();
        }
    }

    /// Prevents laptop Modern Standby / Sleep from dropping the Wi-Fi SoftAP while sharing VPN
    /// (display may still sleep normally to save battery).
    struct SystemAwakeGuard(bool);

    impl SystemAwakeGuard {
        fn acquire() -> Self {
            let ok = unsafe { SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED) != 0 };
            Self(ok)
        }

        fn release(&mut self) {
            if self.0 {
                self.0 = false;
                unsafe {
                    SetThreadExecutionState(ES_CONTINUOUS);
                }
            }
        }
    }

    impl Drop for SystemAwakeGuard {
        fn drop(&mut self) {
            self.release();
        }
    }

    /// Cleanly cycles the Windows Mobile Hotspot service (`icssvc`) within bounded time
    /// to clear wedged ICS NAT / SoftAP / RPC locks after an unexpected disconnect.
    fn reset_icssvc_service_bounded(logger: &Logger) {
        logger(
            "info",
            "Resetting Windows Mobile Hotspot service (icssvc) to clear stuck Wi-Fi state...".into(),
        );
        let _ = hidden_cmd("sc").args(["stop", "icssvc"]).output();
        let stop_deadline = Instant::now() + Duration::from_secs(4);
        while Instant::now() < stop_deadline {
            if let Ok(out) = hidden_cmd("sc").args(["query", "icssvc"]).output() {
                let s = String::from_utf8_lossy(&out.stdout).to_ascii_uppercase();
                if s.contains("STOPPED") {
                    break;
                }
            }
            std::thread::sleep(Duration::from_millis(250));
        }

        let _ = hidden_cmd("sc").args(["start", "icssvc"]).output();
        let start_deadline = Instant::now() + Duration::from_secs(4);
        while Instant::now() < start_deadline {
            if let Ok(out) = hidden_cmd("sc").args(["query", "icssvc"]).output() {
                let s = String::from_utf8_lossy(&out.stdout).to_ascii_uppercase();
                if s.contains("RUNNING") {
                    break;
                }
            }
            std::thread::sleep(Duration::from_millis(250));
        }
        std::thread::sleep(Duration::from_millis(500));
    }

    /// Fetches connected client MACs/hostnames on a single-flight helper thread with a strict
    /// 2.5s timeout so a busy `icssvc` RPC server (under 4-8 clients) can NEVER stall our worker.
    fn fetch_clients_bounded(
        uplink_name: &str,
        in_flight: &Arc<AtomicBool>,
    ) -> Option<(u32, Vec<HotspotClient>)> {
        if in_flight
            .compare_exchange(false, true, AtomicOrdering::SeqCst, AtomicOrdering::SeqCst)
            .is_err()
        {
            return None;
        }
        let uplink = uplink_name.to_string();
        let flag = Arc::clone(in_flight);
        let (tx, rx) = mpsc::channel();
        let spawn_ok = std::thread::Builder::new()
            .name("secure-vpn-hs-clients".into())
            .spawn(move || {
                let _apt = WinRtApartment::enter();
                let res = (|| -> Option<(u32, Vec<HotspotClient>)> {
                    let adapter = enumerate_adapters()
                        .into_iter()
                        .find(|a| a.friendly_name.eq_ignore_ascii_case(&uplink))?;
                    let profile = find_connection_profile(&adapter).ok()?;
                    let mgr = NetworkOperatorTetheringManager::CreateFromConnectionProfile(&profile).ok()?;
                    let count = mgr.ClientCount().unwrap_or(0);
                    let mut list = Vec::new();
                    if count > 0 {
                        if let Ok(clients) = mgr.GetTetheringClients() {
                            for client in clients {
                                let mac = client
                                    .MacAddress()
                                    .map(|m| m.to_string())
                                    .unwrap_or_default();
                                let mut hosts = Vec::new();
                                if let Ok(names) = client.HostNames() {
                                    for host in names {
                                        if let Ok(display) = host.DisplayName() {
                                            let s = display.to_string();
                                            if !s.is_empty() && !hosts.contains(&s) {
                                                hosts.push(s);
                                            }
                                        }
                                    }
                                }
                                list.push(HotspotClient { mac, hosts });
                            }
                        }
                    }
                    Some((count, list))
                })();
                flag.store(false, AtomicOrdering::SeqCst);
                let _ = tx.send(res);
            })
            .is_ok();

        if !spawn_ok {
            in_flight.store(false, AtomicOrdering::SeqCst);
            return None;
        }

        rx.recv_timeout(CLIENT_FETCH_TIMEOUT).ok().flatten()
    }

    struct WinRtApartment(bool);
    impl WinRtApartment {
        fn enter() -> Self {
            let ok = unsafe { RoInitialize(RO_INIT_MULTITHREADED).is_ok() };
            Self(ok)
        }
    }
    impl Drop for WinRtApartment {
        fn drop(&mut self) {
            if self.0 {
                unsafe { RoUninitialize() };
            }
        }
    }

    #[derive(Debug, Clone)]
    pub(crate) struct AdapterInfo {
        pub(crate) if_index: u32,
        pub(crate) guid: GUID,
        pub(crate) guid_str: String,
        pub(crate) friendly_name: String,
        pub(crate) description: String,
        pub(crate) if_type: u32,
        pub(crate) oper_status: i32,
        pub(crate) ipv4s: Vec<Ipv4Addr>,
    }

    fn wide_ptr_to_string(ptr: *const u16) -> String {
        if ptr.is_null() {
            return String::new();
        }
        unsafe {
            let mut len = 0usize;
            while *ptr.add(len) != 0 {
                len += 1;
            }
            String::from_utf16_lossy(std::slice::from_raw_parts(ptr, len))
        }
    }

    pub(crate) fn parse_guid(raw: &str) -> Result<GUID, String> {
        let cleaned = raw.trim().trim_matches(|c| c == '{' || c == '}');
        let parts: Vec<&str> = cleaned.split('-').collect();
        if parts.len() != 5 {
            return Err(format!("Invalid adapter GUID: '{raw}'"));
        }
        let d1 = u32::from_str_radix(parts[0], 16).map_err(|_| format!("Invalid GUID: '{raw}'"))?;
        let d2 = u16::from_str_radix(parts[1], 16).map_err(|_| format!("Invalid GUID: '{raw}'"))?;
        let d3 = u16::from_str_radix(parts[2], 16).map_err(|_| format!("Invalid GUID: '{raw}'"))?;
        let d4_hi = u16::from_str_radix(parts[3], 16).map_err(|_| format!("Invalid GUID: '{raw}'"))?;
        let d4_lo = u64::from_str_radix(parts[4], 16).map_err(|_| format!("Invalid GUID: '{raw}'"))?;
        if parts[4].len() != 12 {
            return Err(format!("Invalid GUID: '{raw}'"));
        }
        let mut d4 = [0u8; 8];
        d4[0] = (d4_hi >> 8) as u8;
        d4[1] = (d4_hi & 0xFF) as u8;
        d4[2] = ((d4_lo >> 40) & 0xFF) as u8;
        d4[3] = ((d4_lo >> 32) & 0xFF) as u8;
        d4[4] = ((d4_lo >> 24) & 0xFF) as u8;
        d4[5] = ((d4_lo >> 16) & 0xFF) as u8;
        d4[6] = ((d4_lo >> 8) & 0xFF) as u8;
        d4[7] = (d4_lo & 0xFF) as u8;
        Ok(GUID::from_values(d1, d2, d3, d4))
    }

    pub(crate) fn format_guid(g: &GUID) -> String {
        format!(
            "{:08x}-{:04x}-{:04x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
            g.data1,
            g.data2,
            g.data3,
            g.data4[0],
            g.data4[1],
            g.data4[2],
            g.data4[3],
            g.data4[4],
            g.data4[5],
            g.data4[6],
            g.data4[7],
        )
    }

    fn enumerate_adapters() -> Vec<AdapterInfo> {
        let flags = GAA_FLAG_SKIP_ANYCAST | GAA_FLAG_SKIP_MULTICAST | GAA_FLAG_SKIP_DNS_SERVER;
        let mut size: u32 = 16 * 1024;
        let mut buf: Vec<u8> = vec![0u8; size as usize];

        for _ in 0..4 {
            let ret = unsafe {
                GetAdaptersAddresses(
                    AF_UNSPEC as u32,
                    flags,
                    std::ptr::null_mut(),
                    buf.as_mut_ptr() as *mut IP_ADAPTER_ADDRESSES_LH,
                    &mut size,
                )
            };
            if ret == ERROR_BUFFER_OVERFLOW {
                buf.resize(size as usize, 0);
                continue;
            }
            if ret != NO_ERROR {
                return Vec::new();
            }
            break;
        }

        let mut out = Vec::new();
        let mut cur = buf.as_ptr() as *const IP_ADAPTER_ADDRESSES_LH;
        while !cur.is_null() {
            let row = unsafe { &*cur };
            let adapter_name = if row.AdapterName.is_null() {
                String::new()
            } else {
                unsafe { CStr::from_ptr(row.AdapterName as *const i8) }
                    .to_string_lossy()
                    .into_owned()
            };
            if let Ok(guid) = parse_guid(&adapter_name) {
                let friendly_name = wide_ptr_to_string(row.FriendlyName);
                let description = wide_ptr_to_string(row.Description);
                let mut ipv4s = Vec::new();
                let mut uni = row.FirstUnicastAddress;
                while !uni.is_null() {
                    let u = unsafe { &*uni };
                    let sa = u.Address.lpSockaddr;
                    if !sa.is_null() && unsafe { (*sa).sa_family } == AF_INET {
                        let sin = unsafe { &*(sa as *const SOCKADDR_IN) };
                        let addr_u32 = u32::from_be(unsafe { sin.sin_addr.S_un.S_addr });
                        ipv4s.push(Ipv4Addr::from(addr_u32));
                    }
                    uni = u.Next;
                }
                let if_index = unsafe { row.Anonymous1.Anonymous.IfIndex };
                out.push(AdapterInfo {
                    if_index,
                    guid_str: format_guid(&guid),
                    guid,
                    friendly_name,
                    description,
                    if_type: row.IfType,
                    oper_status: row.OperStatus,
                    ipv4s,
                });
            }
            cur = row.Next;
        }
        out
    }

    fn is_ics_softap_adapter(a: &AdapterInfo) -> bool {
        let lower_desc = a.description.to_ascii_lowercase();
        if lower_desc.contains("wi-fi direct") || lower_desc.contains("hosted network") {
            return true;
        }
        a.ipv4s
            .iter()
            .any(|ip| ip.octets()[0..3] == ICS_SUBNET_PREFIX)
    }

    pub fn list_wifi_adapters() -> Result<Vec<HotspotAdapter>, String> {
        // Pure Win32 GetAdaptersAddresses enumeration — intentionally avoids Windows.Devices.WiFi
        // (WiFiAdapter::FindAllAdaptersAsync), which triggers Windows 11 24H2 Location prompts.
        let all = enumerate_adapters();
        let mut results = Vec::new();
        let mut seen = HashSet::new();

        for info in &all {
            if info.if_type != IF_TYPE_IEEE80211 {
                continue;
            }
            if info.oper_status == IF_OPER_STATUS_NOT_PRESENT || is_ics_softap_adapter(info) {
                continue;
            }
            if seen.insert(info.guid_str.clone()) {
                results.push(HotspotAdapter {
                    id: info.guid_str.clone(),
                    name: info.friendly_name.clone(),
                    description: info.description.clone(),
                    status: oper_status_label(info.oper_status).into(),
                });
            }
        }

        Ok(results)
    }

    fn oper_status_label(status: i32) -> &'static str {
        match status {
            1 => "Connected",
            2 => "Ready (Not connected to router)",
            6 => "Not Present",
            _ => "Unavailable",
        }
    }

    fn find_active_vpn_uplink() -> Option<AdapterInfo> {
        let all = enumerate_adapters();
        for &candidate in VPN_UPLINK_ADAPTERS {
            if let Some(found) = all.iter().find(|a| {
                a.friendly_name.eq_ignore_ascii_case(candidate) && a.oper_status == IF_OPER_STATUS_UP
            }) {
                return Some(found.clone());
            }
        }
        // Fallback: if an adapter matches by name even while still coming up
        for &candidate in VPN_UPLINK_ADAPTERS {
            if let Some(found) = all
                .iter()
                .find(|a| a.friendly_name.eq_ignore_ascii_case(candidate))
            {
                return Some(found.clone());
            }
        }
        None
    }

    fn find_connection_profile(uplink: &AdapterInfo) -> Result<ConnectionProfile, String> {
        let profiles = NetworkInformation::GetConnectionProfiles()
            .map_err(|e| format!("Could not query Windows connection profiles: {e}"))?;

        for profile in &profiles {
            if let Ok(na) = profile.NetworkAdapter() {
                if let Ok(gid) = na.NetworkAdapterId() {
                    if gid == uplink.guid {
                        return Ok(profile);
                    }
                }
            }
        }

        for profile in &profiles {
            if let Ok(name) = profile.ProfileName() {
                if name.to_string().eq_ignore_ascii_case(&uplink.friendly_name) {
                    return Ok(profile);
                }
            }
        }

        Err(format!(
            "Windows has not registered a network profile for '{}' yet. Make sure Secure VPN is connected in VPN (TUN) mode.",
            uplink.friendly_name
        ))
    }

    fn resolve_target_wifi_adapter(target_guid: GUID) -> Result<NetworkAdapter, String> {
        // Resolve via NetworkInformation::GetConnectionProfiles() without touching
        // Windows.Devices.WiFi (which requires Location permission on Windows 11 24H2).
        if let Ok(profiles) = NetworkInformation::GetConnectionProfiles() {
            for profile in profiles {
                if let Ok(na) = profile.NetworkAdapter() {
                    if let Ok(gid) = na.NetworkAdapterId() {
                        if gid == target_guid {
                            return Ok(na);
                        }
                    }
                }
            }
        }
        Err("Selected Wi-Fi adapter has no saved Windows network profile yet. Switch Wi-Fi Adapter to 'Auto (Recommended)'.".into())
    }

    fn capability_label(cap: TetheringCapability) -> (&'static str, Option<&'static str>) {
        if cap == TetheringCapability::Enabled {
            ("Enabled", None)
        } else if cap == TetheringCapability::DisabledByGroupPolicy {
            (
                "DisabledByGroupPolicy",
                Some("Windows Mobile Hotspot is blocked by Group Policy on this PC."),
            )
        } else if cap == TetheringCapability::DisabledByHardwareLimitation {
            (
                "DisabledByHardwareLimitation",
                Some("No Wi-Fi adapter supporting Mobile Hotspot was found, or Wi-Fi is disabled in hardware/BIOS."),
            )
        } else if cap == TetheringCapability::DisabledByOperator {
            (
                "DisabledByOperator",
                Some("Mobile Hotspot is restricted by the network operator policy."),
            )
        } else if cap == TetheringCapability::DisabledBySku {
            (
                "DisabledBySku",
                Some("This Windows edition does not support Mobile Hotspot tethering."),
            )
        } else if cap == TetheringCapability::DisabledByRequiredAppNotInstalled {
            (
                "DisabledByRequiredAppNotInstalled",
                Some("A required Windows tethering component is missing."),
            )
        } else if cap == TetheringCapability::DisabledDueToUnknownCause {
            (
                "DisabledDueToUnknownCause",
                Some("Windows reported tethering disabled (check that Wi-Fi is turned ON and the 'icssvc' service is not disabled)."),
            )
        } else if cap == TetheringCapability::DisabledBySystemCapability {
            (
                "DisabledBySystemCapability",
                Some("Windows denied tethering system capability. Ensure Wi-Fi is turned ON."),
            )
        } else {
            ("Unknown", Some("Windows tethering capability is unavailable."))
        }
    }

    fn check_icssvc_not_disabled() -> bool {
        let mut cmd = std::process::Command::new("sc");
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
        match cmd.args(["qc", "icssvc"]).output() {
            Ok(out) => {
                let text = String::from_utf8_lossy(&out.stdout).to_ascii_uppercase();
                !text.contains("DISABLED")
            }
            Err(_) => true,
        }
    }

    fn has_routable_ipv4(a: &AdapterInfo) -> bool {
        a.ipv4s
            .iter()
            .any(|ip| !ip.is_loopback() && !ip.is_link_local() && !ip.is_unspecified())
    }

    fn is_virtual_non_physical_ethernet(a: &AdapterInfo) -> bool {
        let combined = format!("{} {}", a.friendly_name, a.description).to_ascii_lowercase();
        combined.contains("virtual")
            || combined.contains("hyper-v")
            || combined.contains("vmware")
            || combined.contains("virtualbox")
            || combined.contains("wintun")
            || combined.contains("sing-tun")
            || combined.contains("openvpn")
            || combined.contains("wireguard")
            || combined.contains("anyconnect")
            || combined.contains("tap-")
            || combined.contains("vpn")
            || combined.contains("loopback")
    }

    /// Detects whether this PC is sharing LAN internet over Wi-Fi (`lan-to-wifi`) or
    /// operating as a Wi-Fi-only VPN Repeater (`wifi-repeater`, concurrent STA + SoftAP on one Wi-Fi card).
    /// Returns `(sharing_mode, internet_adapter_name, wifi_sta_if_index)`.
    pub(crate) fn detect_sharing_mode(all: &[AdapterInfo], has_wifi: bool) -> (String, Option<String>, Option<u32>) {
        if !has_wifi {
            return ("no-wifi".to_string(), None, None);
        }

        if let Some(eth) = all.iter().find(|a| {
            a.if_type == IF_TYPE_ETHERNET_CSMACD
                && a.oper_status == IF_OPER_STATUS_UP
                && !is_virtual_non_physical_ethernet(a)
                && has_routable_ipv4(a)
        }) {
            return ("lan-to-wifi".to_string(), Some(eth.friendly_name.clone()), None);
        }

        if let Some(wifi_sta) = all.iter().find(|a| {
            a.if_type == IF_TYPE_IEEE80211
                && a.oper_status == IF_OPER_STATUS_UP
                && !is_ics_softap_adapter(a)
                && has_routable_ipv4(a)
        }) {
            return (
                "wifi-repeater".to_string(),
                Some(wifi_sta.friendly_name.clone()),
                Some(wifi_sta.if_index),
            );
        }

        ("wifi-idle".to_string(), None, None)
    }

    /// In Wi-Fi-only Repeater mode (STA + SoftAP on the same Wi-Fi card), ensuring IPv4 forwarding
    /// stays disabled on the physical Wi-Fi STA interface prevents the known Windows WLAN/TUN
    /// outbound self-loop while leaving SoftAP (`Wi-Fi 2`) and `SecureVPN-SB` forwarding intact.
    fn ensure_wifi_sta_forwarding_disabled(if_index: u32) {
        let mut cmd = std::process::Command::new("netsh");
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
        let _ = cmd
            .args([
                "interface",
                "ipv4",
                "set",
                "interface",
                &if_index.to_string(),
                "forwarding=disabled",
            ])
            .output();
    }

    pub fn check_prerequisites() -> HotspotPrerequisites {
        // Pure Win32 diagnostics (GetAdaptersAddresses + sc qc icssvc) so simply opening
        // the Hotspot screen never touches WinRT Wi-Fi/Connectivity APIs or triggers Windows 11 Location prompts.
        let all = enumerate_adapters();
        let wifi_adapters = list_wifi_adapters().unwrap_or_default();
        let has_wifi_adapter = !wifi_adapters.is_empty();
        let service_available = check_icssvc_not_disabled();
        let (sharing_mode, internet_adapter, _) = detect_sharing_mode(&all, has_wifi_adapter);

        // Detect an already-running external Windows Mobile Hotspot via active 192.168.137.x SoftAP adapter.
        let external_hotspot_active = all.iter().any(|a| {
            a.oper_status == IF_OPER_STATUS_UP
                && a.ipv4s.iter().any(|ip| ip.octets()[0..3] == ICS_SUBNET_PREFIX)
        });

        let uplink = find_active_vpn_uplink();
        let mut uplink_adapter = None;
        let mut uplink_ready = false;
        let mut tethering_capability = "NotConnected".to_string();
        let mut note: Option<String> = None;

        if !has_wifi_adapter {
            note = Some("No Wi-Fi adapter detected on this PC. A built-in Wi-Fi card or USB Wi-Fi dongle is required to broadcast a hotspot.".into());
        } else if !service_available {
            note = Some("Windows Mobile Hotspot Service (icssvc) is disabled. Set it to Manual in services.msc.".into());
        } else if let Some(ref up) = uplink {
            uplink_adapter = Some(up.friendly_name.clone());
            if up.oper_status == IF_OPER_STATUS_UP {
                uplink_ready = true;
                tethering_capability = "Enabled".to_string();
            } else {
                tethering_capability = "Connecting".to_string();
                note = Some(format!("VPN adapter '{}' is still initializing.", up.friendly_name));
            }
        } else {
            note = Some("Connect Secure VPN in VPN (TUN) mode first to share an unfiltered Wi-Fi hotspot.".into());
        }

        HotspotPrerequisites {
            supported: true,
            has_wifi_adapter,
            wifi_adapters,
            sharing_mode,
            internet_adapter,
            uplink_adapter,
            uplink_ready,
            tethering_capability,
            external_hotspot_active,
            service_available,
            note,
        }
    }

    pub(crate) fn start_worker(
        app: AppHandle,
        config: HotspotStartConfig,
        publisher: Publisher,
        logger: Logger,
    ) -> Result<(Worker, HotspotStatus), String> {
        let (cmd_tx, cmd_rx) = mpsc::channel();
        let (started_tx, started_rx) = mpsc::channel();
        let pub_clone = Arc::clone(&publisher);
        let log_clone = Arc::clone(&logger);

        let join = std::thread::Builder::new()
            .name("secure-vpn-hotspot".into())
            .spawn(move || {
                let _apt = WinRtApartment::enter();
                match Session::start(&config, &log_clone) {
                    Ok(mut session) => {
                        let initial = session.status();
                        if started_tx.send(Ok(initial)).is_err() {
                            let _ = session.cleanup();
                        } else {
                            session.run(&app, &cmd_rx, &pub_clone, &log_clone);
                        }
                    }
                    Err(err) => {
                        let _ = started_tx.send(Err(err));
                    }
                }
            })
            .map_err(|e| format!("Failed to spawn hotspot worker thread: {e}"))?;

        match started_rx.recv_timeout(START_TIMEOUT) {
            Ok(Ok(status)) => Ok((
                Worker {
                    commands: cmd_tx,
                    join: Some(join),
                },
                status,
            )),
            Ok(Err(err)) => {
                let _ = join.join();
                Err(err)
            }
            Err(_) => {
                let (reply_tx, _) = mpsc::channel();
                let _ = cmd_tx.send(WorkerCommand::Stop(reply_tx));
                Err("Starting Wi-Fi VPN Hotspot timed out. Ensure Wi-Fi is turned ON and retry.".into())
            }
        }
    }

    struct Session {
        manager: NetworkOperatorTetheringManager,
        original: NetworkOperatorTetheringAccessPointConfiguration,
        restore_no_connections_timeout: bool,
        timeout_guard: IcssvcTimeoutGuard,
        awake_guard: SystemAwakeGuard,
        config: HotspotStartConfig,
        uplink_name: String,
        sharing_mode: String,
        internet_adapter: Option<String>,
        wifi_sta_if_index: Option<u32>,
        configured_band: String,
        ap_baseline: HashSet<GUID>,
        ap_adapter: Option<String>,
        gateway: Option<String>,
        clients: u32,
        max_clients: u32,
        devices: Vec<HotspotClient>,
        client_fetch_in_flight: Arc<AtomicBool>,
        last_client_detail_fetch: Instant,
        cleanup_done: bool,
    }

    fn clone_ap_config(
        src: &NetworkOperatorTetheringAccessPointConfiguration,
    ) -> Result<NetworkOperatorTetheringAccessPointConfiguration, String> {
        let copy = NetworkOperatorTetheringAccessPointConfiguration::new()
            .map_err(|e| format!("Failed to allocate AP configuration backup: {e}"))?;
        if let Ok(ssid) = src.Ssid() {
            if !ssid.is_empty() {
                let _ = copy.SetSsid(&ssid);
            }
        }
        if let Ok(pass) = src.Passphrase() {
            if pass.len() >= 8 {
                let _ = copy.SetPassphrase(&pass);
            }
        }
        if let Ok(band) = src.Band() {
            let _ = copy.SetBand(band);
        }
        Ok(copy)
    }

    fn ipv4_adapter_baseline() -> HashSet<GUID> {
        enumerate_adapters()
            .into_iter()
            .filter(|a| !a.ipv4s.is_empty())
            .map(|a| a.guid)
            .collect()
    }

    fn wait_for_vpn_uplink_and_profile() -> Result<(AdapterInfo, ConnectionProfile), String> {
        let deadline = Instant::now() + UPLINK_WAIT_TIMEOUT;
        let mut last_err = "Connect Secure VPN in VPN (TUN) mode before starting Wi-Fi Hotspot.".to_string();

        loop {
            if let Some(uplink) = find_active_vpn_uplink() {
                match find_connection_profile(&uplink) {
                    Ok(profile) => return Ok((uplink, profile)),
                    Err(e) => last_err = e,
                }
            }
            if Instant::now() >= deadline {
                return Err(last_err);
            }
            std::thread::sleep(Duration::from_millis(300));
        }
    }

    fn stop_tethering_and_wait(manager: &NetworkOperatorTetheringManager) -> Result<(), String> {
        let state = manager
            .TetheringOperationalState()
            .map_err(|e| format!("Failed to read Windows hotspot state: {e}"))?;
        if state == TetheringOperationalState::Off {
            return Ok(());
        }
        if let Ok(op) = manager.StopTetheringAsync() {
            let _ = await_winrt_op(&op, WINRT_STOP_OP_TIMEOUT, "Stop Mobile Hotspot");
        }
        let deadline = Instant::now() + TRANSITION_WAIT_TIMEOUT;
        loop {
            match manager.TetheringOperationalState() {
                Ok(TetheringOperationalState::Off) => return Ok(()),
                Ok(_) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(250)),
                Ok(other) => {
                    return Err(format!("Windows hotspot did not turn off in time (state: {other:?})"));
                }
                Err(e) => return Err(format!("Failed while waiting for hotspot stop: {e}")),
            }
        }
    }

    fn create_tethering_manager(
        uplink: &AdapterInfo,
        profile: &ConnectionProfile,
        adapter_id: Option<&str>,
    ) -> Result<NetworkOperatorTetheringManager, String> {
        let target_adapter = match adapter_id {
            Some(id) if !id.is_empty() => {
                let guid = parse_guid(id)?;
                Some(resolve_target_wifi_adapter(guid)?)
            }
            _ => None,
        };
        match target_adapter {
            Some(adapter) => NetworkOperatorTetheringManager::CreateFromConnectionProfileWithTargetAdapter(
                profile,
                &adapter,
            )
            .map_err(|e| format!("Windows rejected the selected Wi-Fi adapter for hotspot: {e}")),
            None => NetworkOperatorTetheringManager::CreateFromConnectionProfile(profile)
                .map_err(|e| format!("Failed to initialize Windows Mobile Hotspot on '{}': {e}", uplink.friendly_name)),
        }
    }

    impl Session {
        fn start(config: &HotspotStartConfig, logger: &Logger) -> Result<Self, String> {
            if !check_icssvc_not_disabled() {
                return Err("Windows Mobile Hotspot Service (icssvc) is disabled. Enable it in Windows Services (services.msc) and retry.".into());
            }

            // Override Windows icssvc 5-minute Peerless & NCSI PublicConnection timeouts BEFORE
            // starting tethering, and keep laptop system/Wi-Fi awake while sharing VPN.
            let timeout_guard = IcssvcTimeoutGuard::acquire();
            let awake_guard = SystemAwakeGuard::acquire();

            let (uplink, profile) = wait_for_vpn_uplink_and_profile()?;
            let capability = NetworkOperatorTetheringManager::GetTetheringCapabilityFromConnectionProfile(&profile)
                .map_err(|e| format!("Failed to query Windows tethering capability: {e}"))?;
            if capability != TetheringCapability::Enabled {
                let (label, msg) = capability_label(capability);
                return Err(msg
                    .map(String::from)
                    .unwrap_or_else(|| format!("Windows tethering is unavailable ({label}).")));
            }

            let manager = create_tethering_manager(&uplink, &profile, config.adapter_id.as_deref())?;

            // If Windows already had an active or stuck Mobile Hotspot, stop it cleanly first so
            // ICS re-binds directly to our VPN TUN profile (resetting icssvc if stop fails).
            let current_state = manager
                .TetheringOperationalState()
                .map_err(|e| format!("Failed to check Windows hotspot state: {e}"))?;
            let manager = if current_state != TetheringOperationalState::Off {
                logger(
                    "info",
                    "Detected an existing Windows Mobile Hotspot; restarting it on the VPN tunnel uplink...".into(),
                );
                if stop_tethering_and_wait(&manager).is_err() {
                    reset_icssvc_service_bounded(logger);
                    let (u2, p2) = wait_for_vpn_uplink_and_profile()?;
                    create_tethering_manager(&u2, &p2, config.adapter_id.as_deref())?
                } else {
                    std::thread::sleep(Duration::from_millis(650));
                    manager
                }
            } else {
                manager
            };

            let original_raw = manager
                .GetCurrentAccessPointConfiguration()
                .map_err(|e| format!("Failed to read existing Windows hotspot config: {e}"))?;
            let original = clone_ap_config(&original_raw)?;

            let restore_no_connections_timeout =
                NetworkOperatorTetheringManager::IsNoConnectionsTimeoutEnabled().unwrap_or(false);
            let _ = NetworkOperatorTetheringManager::DisableNoConnectionsTimeout();

            let all_now = enumerate_adapters();
            let has_wifi = !list_wifi_adapters().unwrap_or_default().is_empty();
            let (sharing_mode, internet_adapter, wifi_sta_if_index) = detect_sharing_mode(&all_now, has_wifi);

            let max_clients = manager.MaxClientCount().unwrap_or(8);

            let mut session = Self {
                manager,
                original,
                restore_no_connections_timeout,
                timeout_guard,
                awake_guard,
                config: config.clone(),
                uplink_name: uplink.friendly_name,
                sharing_mode,
                internet_adapter,
                wifi_sta_if_index,
                configured_band: "auto".to_string(),
                ap_baseline: ipv4_adapter_baseline(),
                ap_adapter: None,
                gateway: None,
                clients: 0,
                max_clients,
                devices: Vec::new(),
                client_fetch_in_flight: Arc::new(AtomicBool::new(false)),
                last_client_detail_fetch: Instant::now() - CLIENT_DETAIL_REFRESH_INTERVAL,
                cleanup_done: false,
            };

            match session.start_inner(logger) {
                Ok(()) => Ok(session),
                Err(err) => {
                    let _ = session.cleanup();
                    Err(err)
                }
            }
        }

        fn reacquire_manager(&mut self) -> Result<(), String> {
            let (uplink, profile) = wait_for_vpn_uplink_and_profile()?;
            self.uplink_name = uplink.friendly_name.clone();
            self.manager = create_tethering_manager(&uplink, &profile, self.config.adapter_id.as_deref())?;
            let _ = NetworkOperatorTetheringManager::DisableNoConnectionsTimeout();
            Ok(())
        }

        fn apply_auto_ap_config(&mut self) -> Result<(), String> {
            let ap = NetworkOperatorTetheringAccessPointConfiguration::new()
                .map_err(|e| format!("Failed to create AP configuration: {e}"))?;
            ap.SetSsid(&HSTRING::from(self.config.ssid.as_str()))
                .map_err(|e| format!("Invalid hotspot SSID: {e}"))?;
            ap.SetPassphrase(&HSTRING::from(self.config.password.as_str()))
                .map_err(|e| format!("Invalid hotspot password: {e}"))?;
            // Always use Auto band: avoids Intel LAR 5 GHz regulatory rejections on Ethernet PCs
            // and automatically matches the active Wi-Fi router's channel in Wi-Fi-only Repeater mode.
            let _ = ap.SetBand(TetheringWiFiBand::Auto);
            self.configured_band = "auto".to_string();

            let op = self
                .manager
                .ConfigureAccessPointAsync(&ap)
                .map_err(|e| format!("Failed to apply hotspot SSID/password: {e}"))?;
            await_winrt_action(&op, WINRT_CONFIG_OP_TIMEOUT, "Configure Hotspot AP")?;
            Ok(())
        }

        fn start_inner(&mut self, logger: &Logger) -> Result<(), String> {
            self.apply_auto_ap_config()?;

            if self.sharing_mode == "wifi-repeater" {
                logger(
                    "info",
                    format!(
                        "Wi-Fi-only mode detected (internet via '{}'): starting concurrent Wi-Fi VPN Repeater...",
                        self.internet_adapter.as_deref().unwrap_or("Wi-Fi")
                    ),
                );
            }

            let first_attempt = self.invoke_start_tethering().and_then(|st| {
                if st == TetheringOperationStatus::Success {
                    self.await_ready()
                } else {
                    Err(friendly_start_error(st, &self.sharing_mode))
                }
            });

            if let Err(first_err) = first_attempt {
                // If Windows icssvc was stuck from an earlier drop (causing instant re-disconnect)
                // or the Wi-Fi radio was mid-transition, cleanly recycle icssvc and retry ONCE.
                logger(
                    "warning",
                    format!("Initial hotspot start failed ({first_err}); recycling icssvc and retrying cleanly..."),
                );
                reset_icssvc_service_bounded(logger);
                self.reacquire_manager()?;
                self.apply_auto_ap_config()?;
                let status = self.invoke_start_tethering()?;
                if status != TetheringOperationStatus::Success {
                    return Err(friendly_start_error(status, &self.sharing_mode));
                }
                self.await_ready()?;
            }

            if self.sharing_mode == "wifi-repeater" {
                if let Some(sta_idx) = self.wifi_sta_if_index {
                    ensure_wifi_sta_forwarding_disabled(sta_idx);
                    logger(
                        "info",
                        format!("Wi-Fi Repeater anti-loopback guard applied on STA interface #{sta_idx}."),
                    );
                }
            }
            self.refresh_clients(true);
            Ok(())
        }

        fn invoke_start_tethering(&self) -> Result<TetheringOperationStatus, String> {
            let op = self
                .manager
                .StartTetheringAsync()
                .map_err(|e| format!("Windows rejected Mobile Hotspot start request: {e}"))?;
            let result = await_winrt_op(&op, WINRT_START_OP_TIMEOUT, "Start Mobile Hotspot")?;
            result
                .Status()
                .map_err(|e| format!("Could not read hotspot start status: {e}"))
        }

        fn await_ready(&mut self) -> Result<(), String> {
            let deadline = Instant::now() + TRANSITION_WAIT_TIMEOUT;
            loop {
                let op = self
                    .manager
                    .TetheringOperationalState()
                    .map_err(|e| format!("Failed to verify hotspot state: {e}"))?;
                if op == TetheringOperationalState::On {
                    self.detect_ap_adapter_and_gateway();
                    if self.gateway.is_some() || Instant::now() >= deadline {
                        if self.gateway.is_none() {
                            self.gateway = Some("192.168.137.1".to_string());
                        }
                        return Ok(());
                    }
                } else if Instant::now() >= deadline {
                    return Err(format!("Hotspot did not reach On state (state: {op:?})."));
                }
                std::thread::sleep(Duration::from_millis(300));
            }
        }

        fn detect_ap_adapter_and_gateway(&mut self) {
            let all = enumerate_adapters();
            // 1. Prefer any newly-appeared 192.168.137.x adapter (not in baseline)
            let picked = all
                .iter()
                .find(|a| {
                    a.oper_status == IF_OPER_STATUS_UP
                        && !self.ap_baseline.contains(&a.guid)
                        && a.ipv4s.iter().any(|ip| ip.octets()[0..3] == ICS_SUBNET_PREFIX)
                })
                // 2. Or any active 192.168.137.x adapter
                .or_else(|| {
                    all.iter().find(|a| {
                        a.oper_status == IF_OPER_STATUS_UP
                            && a.ipv4s.iter().any(|ip| ip.octets()[0..3] == ICS_SUBNET_PREFIX)
                    })
                });

            if let Some(ap) = picked {
                self.ap_adapter = Some(ap.friendly_name.clone());
                if let Some(ip) = ap
                    .ipv4s
                    .iter()
                    .find(|ip| ip.octets()[0..3] == ICS_SUBNET_PREFIX)
                {
                    self.gateway = Some(ip.to_string());
                }
            }
        }

        fn refresh_clients(&mut self, force_details: bool) {
            let quick_count = self.manager.ClientCount().unwrap_or(self.clients);
            let count_changed = quick_count != self.clients;
            let interval_due = self.last_client_detail_fetch.elapsed() >= CLIENT_DETAIL_REFRESH_INTERVAL;

            if quick_count == 0 {
                self.clients = 0;
                self.devices.clear();
                self.last_client_detail_fetch = Instant::now();
                return;
            }

            self.clients = quick_count;
            // Avoid hammering icssvc RPC every poll with GetTetheringClients()/HostNames()
            // when multiple devices are connected — only fetch details on count change or every 15s,
            // bounded by a strict 2.5s timeout so a busy icssvc can NEVER stall the worker or app!
            if force_details || count_changed || interval_due {
                if let Some((cnt, list)) =
                    fetch_clients_bounded(&self.uplink_name, &self.client_fetch_in_flight)
                {
                    self.clients = cnt;
                    self.devices = list;
                    self.last_client_detail_fetch = Instant::now();
                }
            }
        }

        fn status(&self) -> HotspotStatus {
            HotspotStatus {
                state: HotspotLifecycleState::Running,
                ssid: self.config.ssid.clone(),
                band: self.configured_band.clone(),
                sharing_mode: self.sharing_mode.clone(),
                internet_adapter: self.internet_adapter.clone(),
                uplink_adapter: Some(self.uplink_name.clone()),
                ap_adapter: self.ap_adapter.clone(),
                gateway: self.gateway.clone(),
                clients: self.clients,
                max_clients: self.max_clients,
                devices: self.devices.clone(),
                message: None,
                updated_at: now_ms(),
            }
        }

        fn uplink_still_up(&self) -> bool {
            enumerate_adapters().into_iter().any(|a| {
                a.friendly_name.eq_ignore_ascii_case(&self.uplink_name)
                    && a.oper_status == IF_OPER_STATUS_UP
            })
        }

        fn query_uplink_ncsi_level(&self) -> String {
            let Some(up) = enumerate_adapters()
                .into_iter()
                .find(|a| a.friendly_name.eq_ignore_ascii_case(&self.uplink_name))
            else {
                return "AdapterMissing".into();
            };
            match find_connection_profile(&up) {
                Ok(prof) => match prof.GetNetworkConnectivityLevel() {
                    Ok(lvl) => format!("{lvl:?}"),
                    Err(e) => format!("Err({e})"),
                },
                Err(_) => "ProfileMissing".into(),
            }
        }

        fn run(
            &mut self,
            app: &AppHandle,
            commands: &Receiver<WorkerCommand>,
            publisher: &Publisher,
            logger: &Logger,
        ) {
            let mut last_clients = self.clients;
            let mut last_devices = self.devices.clone();
            let mut last_gateway = self.gateway.clone();
            let mut health = HotspotHealthTracker::default();
            let mut last_raw_state = String::from("On");
            let mut last_ncsi_level = String::new();
            let mut last_wlan_watch = Instant::now() - Duration::from_secs(15);
            let mut last_heartbeat = Instant::now();
            let started_at = Instant::now();

            loop {
                match commands.recv_timeout(STATUS_POLL) {
                    Ok(WorkerCommand::Stop(reply)) => {
                        if let Some(d) = app.try_state::<crate::hotspot_diag::HotspotDiagnostics>() {
                            if d.is_enabled() {
                                d.log_event(
                                    "STOP",
                                    format!(
                                        "Hotspot stop command received after {}s (clients={})",
                                        started_at.elapsed().as_secs(),
                                        self.clients
                                    ),
                                );
                            }
                        }
                        let res = self.cleanup();
                        let _ = reply.send(res);
                        return;
                    }
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => {
                        let _ = self.cleanup();
                        return;
                    }
                }

                let diag_on = app
                    .try_state::<crate::hotspot_diag::HotspotDiagnostics>()
                    .is_some_and(|d| d.is_enabled());

                let uplink_up = self.uplink_still_up();
                let (obs, raw_state_desc) = if !uplink_up {
                    (PollObservation::Off, "UplinkDown".to_string())
                } else {
                    match self.manager.TetheringOperationalState() {
                        Ok(TetheringOperationalState::On) => (PollObservation::On, "On".to_string()),
                        Ok(TetheringOperationalState::Off) => (PollObservation::Off, "Off".to_string()),
                        Ok(other) => (PollObservation::InTransition, format!("{other:?}")),
                        Err(e) => (PollObservation::RpcError, format!("WinRtErr({e})")),
                    }
                };

                if diag_on {
                    if let Some(d) = app.try_state::<crate::hotspot_diag::HotspotDiagnostics>() {
                        if raw_state_desc != last_raw_state {
                            d.log_event(
                                "STATE",
                                format!(
                                    "TetheringOperationalState changed: {} -> {} (uptime={}s uplink_up={} clients={})",
                                    last_raw_state,
                                    raw_state_desc,
                                    started_at.elapsed().as_secs(),
                                    uplink_up,
                                    self.clients
                                ),
                            );
                            last_raw_state = raw_state_desc.clone();
                        }
                        let ncsi = self.query_uplink_ncsi_level();
                        if ncsi != last_ncsi_level {
                            d.log_event(
                                "NCSI",
                                format!(
                                    "Uplink '{}' connectivity level: {} -> {}",
                                    self.uplink_name,
                                    if last_ncsi_level.is_empty() { "<init>" } else { &last_ncsi_level },
                                    ncsi
                                ),
                            );
                            last_ncsi_level = ncsi;
                        }
                        if last_wlan_watch.elapsed() >= Duration::from_secs(15) {
                            d.poll_wlan_sta("WLAN_WATCH", false);
                            last_wlan_watch = Instant::now();
                        }
                        if last_heartbeat.elapsed() >= Duration::from_secs(60) {
                            d.log_event(
                                "HEARTBEAT",
                                format!(
                                    "uptime={}s state={} uplink_up={} ncsi={} clients={} gw={:?} ap={:?}",
                                    started_at.elapsed().as_secs(),
                                    raw_state_desc,
                                    uplink_up,
                                    last_ncsi_level,
                                    self.clients,
                                    self.gateway,
                                    self.ap_adapter
                                ),
                            );
                            last_heartbeat = Instant::now();
                        }
                    }
                }

                match health.evaluate(uplink_up, obs, Instant::now()) {
                    PollAction::Healthy => {
                        if self.ap_adapter.is_none() || self.gateway.is_none() {
                            self.detect_ap_adapter_and_gateway();
                        }
                        self.refresh_clients(false);
                        if self.clients != last_clients
                            || self.devices != last_devices
                            || self.gateway != last_gateway
                        {
                            if diag_on {
                                if let Some(d) = app.try_state::<crate::hotspot_diag::HotspotDiagnostics>() {
                                    let dev_summary: Vec<String> = self
                                        .devices
                                        .iter()
                                        .map(|c| {
                                            if c.hosts.is_empty() {
                                                c.mac.clone()
                                            } else {
                                                format!("{}({})", c.hosts[0], c.mac)
                                            }
                                        })
                                        .collect();
                                    d.log_event(
                                        "CLIENTS",
                                        format!(
                                            "Clients {} -> {} (uptime={}s) devices=[{}]",
                                            last_clients,
                                            self.clients,
                                            started_at.elapsed().as_secs(),
                                            dev_summary.join(", ")
                                        ),
                                    );
                                    if self.clients != last_clients {
                                        d.poll_wlan_sta("CLIENT_CHANGE", false);
                                        d.record_hotspot_arp("CLIENT_CHANGE");
                                    }
                                }
                            }
                            last_clients = self.clients;
                            last_devices = self.devices.clone();
                            last_gateway = self.gateway.clone();
                            publisher(self.status());
                        }
                    }
                    PollAction::WaitTransient => {
                        if diag_on {
                            if let Some(d) = app.try_state::<crate::hotspot_diag::HotspotDiagnostics>() {
                                d.log_event(
                                    "TRANSIENT",
                                    format!(
                                        "Waiting transient state={} uplink_up={} (in_trans={}/{} off={}/{} rpc_err={}/{} up_miss={}/{})",
                                        raw_state_desc,
                                        uplink_up,
                                        health.in_transition_ticks,
                                        MAX_IN_TRANSITION_TICKS,
                                        health.off_ticks,
                                        MAX_OFF_TICKS_BEFORE_RECOVER,
                                        health.rpc_error_ticks,
                                        MAX_RPC_ERROR_TICKS,
                                        health.uplink_miss_ticks,
                                        MAX_UPLINK_MISS_TICKS
                                    ),
                                );
                            }
                        }
                    }
                    PollAction::AttemptRecovery => {
                        if diag_on {
                            if let Some(d) = app.try_state::<crate::hotspot_diag::HotspotDiagnostics>() {
                                d.log_event(
                                    "DROP_RECOVERY",
                                    format!(
                                        "Triggering hotspot auto-recovery #{} after {}s (raw_state={})",
                                        health.recovery_attempts,
                                        started_at.elapsed().as_secs(),
                                        raw_state_desc
                                    ),
                                );
                                d.poll_wlan_sta("DROP_RECOVERY", true);
                                d.record_hotspot_arp("DROP_RECOVERY");
                                d.record_windows_events("DROP_RECOVERY", 5);
                            }
                        }
                        logger(
                            "warning",
                            format!(
                                "Windows hotspot dropped unexpectedly while VPN '{}' is still active — auto-recovering cleanly...",
                                self.uplink_name
                            ),
                        );
                        reset_icssvc_service_bounded(logger);
                        let recovered = self
                            .reacquire_manager()
                            .and_then(|()| self.apply_auto_ap_config())
                            .and_then(|()| self.invoke_start_tethering())
                            .and_then(|st| {
                                if st == TetheringOperationStatus::Success {
                                    self.await_ready()
                                } else {
                                    Err(friendly_start_error(st, &self.sharing_mode))
                                }
                            });
                        match recovered {
                            Ok(()) => {
                                if self.sharing_mode == "wifi-repeater" {
                                    if let Some(sta_idx) = self.wifi_sta_if_index {
                                        ensure_wifi_sta_forwarding_disabled(sta_idx);
                                    }
                                }
                                self.refresh_clients(true);
                                last_clients = self.clients;
                                last_devices = self.devices.clone();
                                last_gateway = self.gateway.clone();
                                last_raw_state = "On".into();
                                logger("info", "Wi-Fi VPN Hotspot auto-recovered successfully.".into());
                                publisher(self.status());
                            }
                            Err(err) => {
                                if diag_on {
                                    if let Some(d) = app.try_state::<crate::hotspot_diag::HotspotDiagnostics>() {
                                        d.log_event("RECOVERY_FAIL", format!("Auto-recovery failed: {err}"));
                                        d.record_windows_events("RECOVERY_FAIL", 5);
                                    }
                                }
                                logger("warning", format!("Hotspot auto-recovery failed: {err}"));
                                let _ = self.cleanup();
                                publisher(HotspotStatus {
                                    state: HotspotLifecycleState::Failed,
                                    ssid: self.config.ssid.clone(),
                                    band: self.configured_band.clone(),
                                    message: Some(format!("Hotspot disconnected by Windows ({err}).")),
                                    updated_at: now_ms(),
                                    ..HotspotStatus::default()
                                });
                                return;
                            }
                        }
                    }
                    PollAction::StopUplinkLost => {
                        if diag_on {
                            if let Some(d) = app.try_state::<crate::hotspot_diag::HotspotDiagnostics>() {
                                d.log_event("UPLINK_LOST", format!("VPN tunnel '{}' missing for sustained ticks.", self.uplink_name));
                                d.poll_wlan_sta("UPLINK_LOST", true);
                                d.record_windows_events("UPLINK_LOST", 5);
                            }
                        }
                        logger(
                            "warning",
                            format!(
                                "VPN tunnel '{}' disconnected — stopping Wi-Fi Hotspot immediately to prevent unfiltered traffic leak.",
                                self.uplink_name
                            ),
                        );
                        let _ = self.cleanup();
                        publisher(HotspotStatus {
                            state: HotspotLifecycleState::Stopped,
                            ssid: self.config.ssid.clone(),
                            band: self.configured_band.clone(),
                            message: Some("VPN tunnel closed — hotspot stopped automatically to prevent leaks.".into()),
                            updated_at: now_ms(),
                            ..HotspotStatus::default()
                        });
                        return;
                    }
                    PollAction::StopFailed(reason) => {
                        if diag_on {
                            if let Some(d) = app.try_state::<crate::hotspot_diag::HotspotDiagnostics>() {
                                d.log_event("STOP_FAILED", format!("Stopping after repeated failure: {reason} (raw={raw_state_desc})"));
                                d.poll_wlan_sta("STOP_FAILED", true);
                                d.record_hotspot_arp("STOP_FAILED");
                                d.record_windows_events("STOP_FAILED", 5);
                            }
                        }
                        logger("warning", reason.to_string());
                        let _ = self.cleanup();
                        publisher(HotspotStatus {
                            state: HotspotLifecycleState::Stopped,
                            ssid: self.config.ssid.clone(),
                            band: self.configured_band.clone(),
                            message: Some(reason.to_string()),
                            updated_at: now_ms(),
                            ..HotspotStatus::default()
                        });
                        return;
                    }
                }
            }
        }

        fn cleanup(&mut self) -> Result<(), String> {
            if self.cleanup_done {
                return Ok(());
            }
            self.cleanup_done = true;

            let mut errs = Vec::new();
            if let Err(e) = stop_tethering_and_wait(&self.manager) {
                errs.push(e);
            }
            // Restore the user's previous Windows Mobile Hotspot SSID/password/band with strict timeout.
            if let Ok(op) = self.manager.ConfigureAccessPointAsync(&self.original) {
                let _ = await_winrt_action(&op, WINRT_CONFIG_OP_TIMEOUT, "Restore Hotspot AP");
            }
            if self.restore_no_connections_timeout {
                let _ = NetworkOperatorTetheringManager::EnableNoConnectionsTimeout();
            }
            self.timeout_guard.restore();
            self.awake_guard.release();
            if errs.is_empty() {
                Ok(())
            } else {
                Err(errs.join("; "))
            }
        }
    }

    fn friendly_start_error(status: TetheringOperationStatus, sharing_mode: &str) -> String {
        if status == TetheringOperationStatus::WiFiDeviceOff {
            "Wi-Fi radio is turned OFF. Turn Wi-Fi ON in Windows Quick Settings and retry.".into()
        } else if status == TetheringOperationStatus::EntitlementCheckTimeout
            || status == TetheringOperationStatus::EntitlementCheckFailure
        {
            "Windows Mobile Hotspot entitlement check failed.".into()
        } else if status == TetheringOperationStatus::OperationInProgress {
            "Windows Mobile Hotspot is busy transitioning. Wait 2 seconds and try again.".into()
        } else if status == TetheringOperationStatus::BluetoothDeviceOff {
            "Bluetooth device is off.".into()
        } else if status == TetheringOperationStatus::NetworkLimitedConnectivity {
            "VPN tunnel has limited connectivity; wait a moment after connecting VPN and retry.".into()
        } else if status == TetheringOperationStatus::BandInterference
            || status == TetheringOperationStatus::RadioRestriction
        {
            if sharing_mode == "wifi-repeater" {
                "This Wi-Fi adapter/driver rejected concurrent Wi-Fi + Hotspot mode on the same radio. Try using an Ethernet cable or a secondary USB Wi-Fi adapter.".into()
            } else {
                "Wi-Fi adapter rejected hotspot broadcast due to radio restriction. Retry or restart the Wi-Fi adapter.".into()
            }
        } else {
            format!("Windows could not start Mobile Hotspot ({status:?}). Make sure Wi-Fi is turned ON.")
        }
    }
}

#[cfg(not(target_os = "windows"))]
mod platform {
    use super::*;

    pub fn list_wifi_adapters() -> Result<Vec<HotspotAdapter>, String> {
        Ok(Vec::new())
    }

    pub fn check_prerequisites() -> HotspotPrerequisites {
        HotspotPrerequisites {
            supported: false,
            has_wifi_adapter: false,
            wifi_adapters: Vec::new(),
            sharing_mode: "no-wifi".into(),
            internet_adapter: None,
            uplink_adapter: None,
            uplink_ready: false,
            tethering_capability: "Unsupported".into(),
            external_hotspot_active: false,
            service_available: false,
            note: Some("Wi-Fi VPN Hotspot is only available on Windows 10/11.".into()),
        }
    }

    pub(crate) fn start_worker(
        _app: AppHandle,
        _config: HotspotStartConfig,
        _publisher: Publisher,
        _logger: Logger,
    ) -> Result<(Worker, HotspotStatus), String> {
        Err("Wi-Fi VPN Hotspot is only supported on Windows 10/11.".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_hotspot_ssid_and_password_constraints() {
        let ok = HotspotStartConfig {
            ssid: "SecureVPN-WiFi".into(),
            password: "password123".into(),
            band: "auto".into(),
            adapter_id: None,
        };
        assert!(validate_start_config(&ok).is_ok());

        let empty_ssid = HotspotStartConfig { ssid: "   ".into(), ..ok.clone() };
        assert!(validate_start_config(&empty_ssid).is_err());

        let long_ssid = HotspotStartConfig { ssid: "a".repeat(33), ..ok.clone() };
        assert!(validate_start_config(&long_ssid).is_err());

        let short_pass = HotspotStartConfig { password: "1234567".into(), ..ok.clone() };
        assert!(validate_start_config(&short_pass).is_err());

        let long_pass = HotspotStartConfig { password: "p".repeat(64), ..ok.clone() };
        assert!(validate_start_config(&long_pass).is_err());

        let bad_band = HotspotStartConfig { band: "6ghz".into(), ..ok };
        assert!(validate_start_config(&bad_band).is_err());
    }

    #[test]
    fn health_tracker_tolerates_transient_transitions_and_recovers_cleanly() {
        let mut tracker = HotspotHealthTracker::default();
        let t0 = Instant::now();

        // Brief InTransition ticks (Wi-Fi channel scan / client join) must NOT kill hotspot
        for _ in 0..(MAX_IN_TRANSITION_TICKS - 1) {
            assert_eq!(
                tracker.evaluate(true, PollObservation::InTransition, t0),
                PollAction::WaitTransient
            );
        }
        // Returning to On resets counters completely
        assert_eq!(tracker.evaluate(true, PollObservation::On, t0), PollAction::Healthy);
        assert_eq!(tracker.in_transition_ticks, 0);

        // Single uplink miss is debounced; sustained loss stops immediately for zero-leak
        assert_eq!(
            tracker.evaluate(false, PollObservation::Off, t0),
            PollAction::WaitTransient
        );
        assert_eq!(
            tracker.evaluate(false, PollObservation::Off, t0),
            PollAction::StopUplinkLost
        );

        // Unexpected Off while VPN uplink is still healthy triggers bounded auto-recovery
        let mut rec = HotspotHealthTracker::default();
        assert_eq!(rec.evaluate(true, PollObservation::Off, t0), PollAction::WaitTransient);
        assert_eq!(rec.evaluate(true, PollObservation::Off, t0), PollAction::AttemptRecovery);
        // Immediate second failure inside cooldown stops instead of spinning forever
        assert_eq!(rec.evaluate(true, PollObservation::Off, t0), PollAction::WaitTransient);
        assert!(matches!(
            rec.evaluate(true, PollObservation::Off, t0),
            PollAction::StopFailed(_)
        ));
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn parses_and_formats_windows_adapter_guid_roundtrip() {
        let raw = "{69E1151E-0F30-87F2-9A60-D1C2FA949F9C}";
        let parsed = platform::parse_guid(raw).expect("valid GUID");
        assert_eq!(platform::format_guid(&parsed), "69e1151e-0f30-87f2-9a60-d1c2fa949f9c");
        assert!(platform::parse_guid("not-a-guid").is_err());
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn detects_lan_to_wifi_vs_wifi_repeater_modes() {
        let eth_guid = platform::parse_guid("{11111111-1111-1111-1111-111111111111}").unwrap();
        let wifi_guid = platform::parse_guid("{22222222-2222-2222-2222-222222222222}").unwrap();
        let softap_guid = platform::parse_guid("{33333333-3333-3333-3333-333333333333}").unwrap();

        let eth_up = platform::AdapterInfo {
            if_index: 13,
            guid: eth_guid,
            guid_str: platform::format_guid(&eth_guid),
            friendly_name: "Ethernet".into(),
            description: "Realtek PCIe 5GbE".into(),
            if_type: 6,
            oper_status: 1,
            ipv4s: vec![Ipv4Addr::new(192, 168, 31, 6)],
        };
        let wifi_up = platform::AdapterInfo {
            if_index: 20,
            guid: wifi_guid,
            guid_str: platform::format_guid(&wifi_guid),
            friendly_name: "Wi-Fi".into(),
            description: "Intel Wi-Fi 7 BE200".into(),
            if_type: 71,
            oper_status: 1,
            ipv4s: vec![Ipv4Addr::new(192, 168, 31, 44)],
        };
        let softap_up = platform::AdapterInfo {
            if_index: 14,
            guid: softap_guid,
            guid_str: platform::format_guid(&softap_guid),
            friendly_name: "Wi-Fi 2".into(),
            description: "Microsoft Wi-Fi Direct Virtual Adapter".into(),
            if_type: 71,
            oper_status: 1,
            ipv4s: vec![Ipv4Addr::new(192, 168, 137, 1)],
        };

        let (mode_lan, adapter_lan, sta_lan) = platform::detect_sharing_mode(&[eth_up, wifi_up.clone(), softap_up.clone()], true);
        assert_eq!(mode_lan, "lan-to-wifi");
        assert_eq!(adapter_lan.as_deref(), Some("Ethernet"));
        assert_eq!(sta_lan, None);

        let (mode_rep, adapter_rep, sta_rep) = platform::detect_sharing_mode(&[wifi_up, softap_up], true);
        assert_eq!(mode_rep, "wifi-repeater");
        assert_eq!(adapter_rep.as_deref(), Some("Wi-Fi"));
        assert_eq!(sta_rep, Some(20));

        let (mode_none, _, _) = platform::detect_sharing_mode(&[], false);
        assert_eq!(mode_none, "no-wifi");
    }
}
