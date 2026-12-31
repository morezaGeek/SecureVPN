//! Detailed Wi-Fi VPN Hotspot diagnostic logger & Windows Event Log collector.
//! Disabled by default (zero overhead). When enabled by the user from the Hotspot screen,
//! records timestamped Wi-Fi STA (BSSID/channel/band/signal), SoftAP, icssvc, NCSI, ARP,
//! routing, WinRT HRESULTs, and Windows WLAN-AutoConfig/NCSI/System Event Logs into a
//! shareable `.txt` file with automatic password/secret redaction.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;

use chrono::Local;
use serde::{Deserialize, Serialize};
use tauri::State;

const MAX_RETAINED_DIAG_FILES: usize = 5;
const MAX_DIAG_FILE_BYTES: u64 = 4 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HotspotDiagStatus {
    pub enabled: bool,
    pub log_path: Option<String>,
    pub logs_dir: String,
    pub entry_count: u64,
    pub started_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HotspotDiagExportResult {
    pub path: String,
    pub bytes: u64,
    pub entry_count: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct WlanStaSummary {
    pub name: String,
    pub state: String,
    pub ssid: String,
    pub bssid: String,
    pub radio_type: String,
    pub band: String,
    pub channel: String,
    pub signal: String,
    pub rx_rate: String,
    pub tx_rate: String,
    pub auth: String,
    pub cipher: String,
}

impl WlanStaSummary {
    pub fn compact_line(&self) -> String {
        format!(
            "iface='{}' state='{}' ssid='{}' bssid='{}' band='{}' ch='{}' radio='{}' signal='{}' rx='{}' tx='{}' auth='{}' cipher='{}'",
            self.name,
            self.state,
            self.ssid,
            self.bssid,
            self.band,
            self.channel,
            self.radio_type,
            self.signal,
            self.rx_rate,
            self.tx_rate,
            self.auth,
            self.cipher
        )
    }
}

struct DiagInner {
    active_file: Option<PathBuf>,
    started_at: Option<String>,
    secrets: Vec<String>,
    last_wlan_sig: Option<(String, String, String, String, String)>,
}

pub struct HotspotDiagnostics {
    enabled: AtomicBool,
    entry_count: AtomicU64,
    inner: Mutex<DiagInner>,
}

impl Default for HotspotDiagnostics {
    fn default() -> Self {
        Self {
            enabled: AtomicBool::new(false),
            entry_count: AtomicU64::new(0),
            inner: Mutex::new(DiagInner {
                active_file: None,
                started_at: None,
                secrets: Vec::new(),
                last_wlan_sig: None,
            }),
        }
    }
}

pub fn diag_logs_dir() -> PathBuf {
    #[cfg(windows)]
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    #[cfg(not(windows))]
    let base = std::env::var_os("HOME")
        .map(PathBuf::from)
        .map(|h| h.join(".local/share"))
        .unwrap_or_else(std::env::temp_dir);

    let dir = base.join("SecureVPN").join("logs");
    let _ = fs::create_dir_all(&dir);
    dir
}

/// Redacts known sensitive strings (such as the user's Wi-Fi hotspot password)
/// before any text is written to disk or exported.
pub fn redact_secrets(text: &str, secrets: &[String]) -> String {
    let mut out = text.to_string();
    for secret in secrets {
        let s = secret.trim();
        if s.len() >= 4 {
            out = out.replace(s, "[REDACTED]");
        }
    }
    // Also strip any hex PrivateConnectionSettings registry blob just in case
    if out.contains("PrivateConnectionSettings") {
        let filtered: Vec<String> = out
            .lines()
            .map(|line| {
                if line.contains("PrivateConnectionSettings") {
                    "    PrivateConnectionSettings    [REDACTED_BINARY]".to_string()
                } else {
                    line.to_string()
                }
            })
            .collect();
        out = filtered.join("\n");
    }
    out
}

/// Parses `netsh wlan show interfaces` output into structured per-interface summaries.
pub fn parse_wlan_interfaces_output(raw: &str) -> Vec<WlanStaSummary> {
    let mut results = Vec::new();
    let mut current: Option<WlanStaSummary> = None;

    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Some((k_raw, v_raw)) = trimmed.split_once(':') else {
            continue;
        };
        let key = k_raw.trim().to_ascii_lowercase();
        let val = v_raw.trim().to_string();

        if key == "name" {
            if let Some(prev) = current.take() {
                results.push(prev);
            }
            let mut next = WlanStaSummary::default();
            next.name = val;
            current = Some(next);
            continue;
        }

        let Some(ref mut cur) = current else { continue };
        if key == "state" {
            cur.state = val;
        } else if key == "ssid" {
            cur.ssid = val;
        } else if key == "ap bssid" || key == "bssid" {
            cur.bssid = val;
        } else if key == "radio type" {
            cur.radio_type = val;
        } else if key == "band" {
            cur.band = val;
        } else if key == "channel" {
            cur.channel = val;
        } else if key == "signal" {
            cur.signal = val;
        } else if key.starts_with("receive rate") {
            cur.rx_rate = val;
        } else if key.starts_with("transmit rate") {
            cur.tx_rate = val;
        } else if key == "authentication" {
            cur.auth = val;
        } else if key == "cipher" {
            cur.cipher = val;
        }
    }

    if let Some(last) = current {
        results.push(last);
    }
    results
}

/// Filters `arp -a` output down to the Windows ICS SoftAP subnet (`192.168.137.*`)
/// so we can immediately see whether joining clients received DHCP/ARP entries.
pub fn filter_hotspot_arp_lines(raw: &str) -> Vec<String> {
    raw.lines()
        .map(str::trim)
        .filter(|l| l.contains("192.168.137."))
        .map(String::from)
        .collect()
}

fn rotate_old_diag_files(dir: &Path) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    let mut files: Vec<(std::time::SystemTime, PathBuf)> = entries
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            let name = p.file_name()?.to_str()?;
            if name.starts_with("hotspot-diag-") && name.ends_with(".log") {
                let modified = e.metadata().ok()?.modified().ok()?;
                Some((modified, p))
            } else {
                None
            }
        })
        .collect();
    files.sort_by(|a, b| b.0.cmp(&a.0));
    for (_, old) in files.into_iter().skip(MAX_RETAINED_DIAG_FILES) {
        let _ = fs::remove_file(old);
    }
}

impl HotspotDiagnostics {
    pub fn is_enabled(&self) -> bool {
        self.enabled.load(Ordering::SeqCst)
    }

    pub fn register_secret(&self, secret: &str) {
        let s = secret.trim();
        if s.len() < 4 {
            return;
        }
        let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if !g.secrets.iter().any(|x| x == s) {
            g.secrets.push(s.to_string());
        }
    }

    pub fn status(&self) -> HotspotDiagStatus {
        let g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        HotspotDiagStatus {
            enabled: self.enabled.load(Ordering::SeqCst),
            log_path: g.active_file.as_ref().map(|p| p.to_string_lossy().into_owned()),
            logs_dir: diag_logs_dir().to_string_lossy().into_owned(),
            entry_count: self.entry_count.load(Ordering::Relaxed),
            started_at: g.started_at.clone(),
        }
    }

    pub fn set_enabled(&self, enabled: bool) -> HotspotDiagStatus {
        let prev = self.enabled.swap(enabled, Ordering::SeqCst);
        if enabled && !prev {
            let dir = diag_logs_dir();
            rotate_old_diag_files(&dir);
            let now = Local::now();
            let filename = format!("hotspot-diag-{}.log", now.format("%Y%m%d-%H%M%S"));
            let path = dir.join(filename);
            {
                let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
                g.active_file = Some(path.clone());
                g.started_at = Some(now.format("%Y-%m-%d %H:%M:%S").to_string());
                g.last_wlan_sig = None;
            }
            self.entry_count.store(0, Ordering::Relaxed);
            self.write_raw_block(&format!(
                "=====================================================================\n\
                 Secure VPN v{} — Hotspot Diagnostic Session Log\n\
                 Started: {} (OS: {}/{})\n\
                 NOTE: Hotspot passwords and secrets are automatically redacted.\n\
                 =====================================================================\n",
                env!("CARGO_PKG_VERSION"),
                now.format("%Y-%m-%d %H:%M:%S %z"),
                std::env::consts::OS,
                std::env::consts::ARCH
            ));
            self.record_env_snapshot("DIAGNOSTICS_ENABLED");
        } else if !enabled && prev {
            self.log_event("DIAG", "Hotspot diagnostic logging disabled by user.");
        }
        self.status()
    }

    /// Appends a single timestamped diagnostic line when enabled.
    pub fn log_event(&self, category: &str, message: impl AsRef<str>) {
        if !self.is_enabled() {
            return;
        }
        let ts = Local::now().format("%Y-%m-%d %H:%M:%S%.3f");
        let line = format!("[{ts}] [{category}] {}\n", message.as_ref());
        self.write_raw_block(&line);
        self.entry_count.fetch_add(1, Ordering::Relaxed);
    }

    fn write_raw_block(&self, block: &str) {
        let (path_opt, secrets) = {
            let g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            (g.active_file.clone(), g.secrets.clone())
        };
        let Some(path) = path_opt else { return };
        if let Ok(meta) = fs::metadata(&path) {
            if meta.len() >= MAX_DIAG_FILE_BYTES {
                return;
            }
        }
        let sanitized = redact_secrets(block, &secrets);
        if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&path) {
            let _ = file.write_all(sanitized.as_bytes());
        }
    }

    /// Captures a live Wi-Fi STA snapshot (`netsh wlan show interfaces`) and logs it whenever
    /// SSID, BSSID, channel, band, or state changes (or unconditionally when `force == true`).
    pub fn poll_wlan_sta(&self, tag: &str, force: bool) {
        if !self.is_enabled() {
            return;
        }
        let summaries = platform::query_wlan_sta();
        if summaries.is_empty() {
            if force {
                self.log_event(tag, "WLAN STA: no interfaces reported by netsh wlan show interfaces");
            }
            return;
        }
        for s in &summaries {
            let sig = (
                s.state.clone(),
                s.ssid.clone(),
                s.bssid.clone(),
                s.channel.clone(),
                s.band.clone(),
            );
            let changed = {
                let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
                let diff = g.last_wlan_sig.as_ref() != Some(&sig);
                if diff {
                    g.last_wlan_sig = Some(sig);
                }
                diff
            };
            if force || changed {
                let prefix = if changed && !force { "WLAN STA CHANGED" } else { "WLAN STA" };
                self.log_event(tag, format!("{prefix}: {}", s.compact_line()));
            }
        }
    }

    /// Logs current `192.168.137.*` ARP table entries (reveals whether joining clients got DHCP/ARP).
    pub fn record_hotspot_arp(&self, tag: &str) {
        if !self.is_enabled() {
            return;
        }
        let entries = platform::query_hotspot_arp();
        if entries.is_empty() {
            self.log_event(tag, "SoftAP ARP (192.168.137.*): <none>");
        } else {
            self.log_event(tag, format!("SoftAP ARP (192.168.137.*): {}", entries.join(" | ")));
        }
    }

    /// Captures a full environment snapshot into the active diagnostic log file.
    pub fn record_env_snapshot(&self, reason: &str) {
        if !self.is_enabled() {
            return;
        }
        let snap = platform::collect_environment_snapshot(reason);
        self.write_raw_block(&snap);
        self.entry_count.fetch_add(1, Ordering::Relaxed);
    }

    /// Captures recent Windows WLAN-AutoConfig, NCSI, NetworkProfile & System Wi-Fi/icssvc
    /// Event Logs into the active diagnostic file (called on drops/recoveries).
    pub fn record_windows_events(&self, reason: &str, minutes: u32) {
        if !self.is_enabled() {
            return;
        }
        let block = platform::collect_windows_event_logs(reason, minutes);
        self.write_raw_block(&block);
        self.entry_count.fetch_add(1, Ordering::Relaxed);
    }

    /// Builds a complete, shareable diagnostic report (existing session timeline + fresh
    /// environment snapshot + last 20 minutes of Windows WLAN/NCSI/System Event Logs),
    /// redacts all secrets, and writes it to `dest_path`.
    pub fn export_report(&self, dest_path: &Path) -> Result<HotspotDiagExportResult, String> {
        let (existing_path, secrets) = {
            let g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            (g.active_file.clone(), g.secrets.clone())
        };

        let mut report = String::with_capacity(64 * 1024);
        report.push_str(&format!(
            "=====================================================================\n\
             Secure VPN v{} — Exported Hotspot Diagnostic Report\n\
             Exported: {} (OS: {}/{})\n\
             Diagnostics toggle active: {}\n\
             =====================================================================\n\n",
            env!("CARGO_PKG_VERSION"),
            Local::now().format("%Y-%m-%d %H:%M:%S %z"),
            std::env::consts::OS,
            std::env::consts::ARCH,
            self.is_enabled()
        ));

        if let Some(ref p) = existing_path {
            if let Ok(existing) = fs::read_to_string(p) {
                report.push_str(">>> SECTION 1: LIVE SESSION TIMELINE <<<\n");
                report.push_str(&existing);
                report.push_str("\n\n");
            }
        } else {
            report.push_str(
                ">>> SECTION 1: LIVE SESSION TIMELINE <<<\n\
                 (Live logging was OFF during the session — collecting live OS snapshot and last 20 minutes of Windows WLAN/NCSI/icssvc Event Logs below.)\n\n",
            );
        }

        report.push_str(">>> SECTION 2: CURRENT NETWORK, WI-FI DRIVER, POWER & ICSSVC SNAPSHOT <<<\n");
        report.push_str(&platform::collect_environment_snapshot("EXPORT"));
        report.push('\n');

        report.push_str(">>> SECTION 3: WINDOWS EVENT LOGS (LAST 20 MINUTES: WLAN-AutoConfig, NCSI, NetworkProfile, System Wi-Fi/icssvc/DHCP) <<<\n");
        report.push_str(&platform::collect_windows_event_logs("EXPORT", 20));
        report.push('\n');

        let clean = redact_secrets(&report, &secrets);
        if let Some(parent) = dest_path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        fs::write(dest_path, clean.as_bytes())
            .map_err(|e| format!("Failed writing diagnostic report to {}: {e}", dest_path.display()))?;

        Ok(HotspotDiagExportResult {
            path: dest_path.to_string_lossy().into_owned(),
            bytes: clean.len() as u64,
            entry_count: self.entry_count.load(Ordering::Relaxed),
        })
    }
}

#[cfg(target_os = "windows")]
mod platform {
    use super::*;
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    const CREATE_NO_WINDOW: u32 = 0x08000000;

    fn run_cmd_bounded(program: &str, args: &[&str], timeout: Duration) -> String {
        let mut child = match Command::new(program)
            .args(args)
            .creation_flags(CREATE_NO_WINDOW)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
        {
            Ok(c) => c,
            Err(e) => return format!("<failed to spawn {program}: {e}>"),
        };

        let deadline = Instant::now() + timeout;
        loop {
            match child.try_wait() {
                Ok(Some(_)) => break,
                Ok(None) if Instant::now() < deadline => {
                    std::thread::sleep(Duration::from_millis(50));
                }
                _ => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return format!("<{program} timed out after {}s>", timeout.as_secs());
                }
            }
        }

        match child.wait_with_output() {
            Ok(out) => {
                let stdout = String::from_utf8_lossy(&out.stdout);
                let stderr = String::from_utf8_lossy(&out.stderr);
                if stdout.trim().is_empty() && !stderr.trim().is_empty() {
                    stderr.trim().to_string()
                } else {
                    stdout.trim().to_string()
                }
            }
            Err(e) => format!("<failed reading {program} output: {e}>"),
        }
    }

    pub fn query_wlan_sta() -> Vec<WlanStaSummary> {
        let raw = run_cmd_bounded("netsh", &["wlan", "show", "interfaces"], Duration::from_secs(3));
        parse_wlan_interfaces_output(&raw)
    }

    pub fn query_hotspot_arp() -> Vec<String> {
        let raw = run_cmd_bounded("arp", &["-a"], Duration::from_secs(3));
        filter_hotspot_arp_lines(&raw)
    }

    pub fn collect_environment_snapshot(reason: &str) -> String {
        let ts = Local::now().format("%Y-%m-%d %H:%M:%S%.3f");
        let mut s = String::with_capacity(16 * 1024);
        s.push_str(&format!("\n--- ENVIRONMENT SNAPSHOT ({reason}) @ {ts} ---\n"));

        let os_ver = run_cmd_bounded("cmd", &["/C", "ver"], Duration::from_secs(2));
        let power_scheme = run_cmd_bounded("powercfg", &["/getactivescheme"], Duration::from_secs(3));
        let power_status = run_cmd_bounded(
            "powershell.exe",
            &[
                "-NoProfile",
                "-NonInteractive",
                "-WindowStyle",
                "Hidden",
                "-Command",
                "$b=Get-CimInstance Win32_Battery -ErrorAction SilentlyContinue | Select-Object -First 1; if($b){\"BatteryStatus=$($b.BatteryStatus) Charge=$($b.EstimatedChargeRemaining)%\"}else{\"AC/Desktop\"}",
            ],
            Duration::from_secs(4),
        );
        s.push_str(&format!("OS: {os_ver}\nPower: {power_status} | {power_scheme}\n"));

        let wlan_if = run_cmd_bounded("netsh", &["wlan", "show", "interfaces"], Duration::from_secs(4));
        s.push_str("\n[netsh wlan show interfaces]\n");
        s.push_str(&wlan_if);
        s.push('\n');

        let wlan_drv = run_cmd_bounded("netsh", &["wlan", "show", "drivers"], Duration::from_secs(4));
        s.push_str("\n[netsh wlan show drivers]\n");
        s.push_str(&wlan_drv);
        s.push('\n');

        let ipv4_ifs = run_cmd_bounded(
            "netsh",
            &["interface", "ipv4", "show", "interfaces"],
            Duration::from_secs(4),
        );
        s.push_str("\n[netsh interface ipv4 show interfaces]\n");
        s.push_str(&ipv4_ifs);
        s.push('\n');

        let ipconfig = run_cmd_bounded("ipconfig", &["/all"], Duration::from_secs(4));
        s.push_str("\n[ipconfig /all (summary)]\n");
        for line in ipconfig.lines() {
            let trimmed = line.trim();
            if !line.starts_with(' ')
                || trimmed.starts_with("Description")
                || trimmed.starts_with("Physical Address")
                || trimmed.starts_with("DHCP Enabled")
                || trimmed.starts_with("Autoconfiguration")
                || trimmed.starts_with("IPv4 Address")
                || trimmed.starts_with("Subnet Mask")
                || trimmed.starts_with("Default Gateway")
                || trimmed.starts_with("DHCP Server")
                || trimmed.starts_with("DNS Servers")
                || trimmed.starts_with("Media State")
            {
                s.push_str(line);
                s.push('\n');
            }
        }

        let services = run_cmd_bounded(
            "powershell.exe",
            &[
                "-NoProfile",
                "-NonInteractive",
                "-WindowStyle",
                "Hidden",
                "-Command",
                "Get-Service icssvc,SharedAccess,WlanSvc,NlaSvc -ErrorAction SilentlyContinue | ForEach-Object { \"$($_.Name): Status=$($_.Status) StartType=$($_.StartType)\" }",
            ],
            Duration::from_secs(4),
        );
        s.push_str("\n[Windows Hotspot/WLAN Services]\n");
        s.push_str(&services);
        s.push('\n');

        let reg_icssvc = run_cmd_bounded(
            "reg",
            &["query", r"HKLM\SYSTEM\CurrentControlSet\Services\icssvc\Settings"],
            Duration::from_secs(3),
        );
        s.push_str("\n[icssvc Registry Settings (passwords redacted)]\n");
        for line in reg_icssvc.lines() {
            if line.contains("PrivateConnectionSettings") {
                s.push_str("    PrivateConnectionSettings    [REDACTED_BINARY]\n");
            } else {
                s.push_str(line);
                s.push('\n');
            }
        }

        let arp_lines = query_hotspot_arp();
        s.push_str("\n[Hotspot SoftAP ARP Table (192.168.137.*)]\n");
        if arp_lines.is_empty() {
            s.push_str("<none>\n");
        } else {
            for l in arp_lines {
                s.push_str(&l);
                s.push('\n');
            }
        }

        let routes = run_cmd_bounded("route", &["print", "-4"], Duration::from_secs(4));
        s.push_str("\n[IPv4 Routes (default + VPN + SoftAP)]\n");
        for line in routes.lines() {
            let t = line.trim();
            if t.starts_with("0.0.0.0")
                || t.starts_with("128.0.0.0")
                || t.contains("192.168.137.")
                || t.contains("172.19.")
                || t.starts_with("Network Destination")
                || t.starts_with("Active Routes")
            {
                s.push_str(line);
                s.push('\n');
            }
        }
        s.push_str("--- END SNAPSHOT ---\n");
        s
    }

    pub fn collect_windows_event_logs(reason: &str, minutes: u32) -> String {
        let ts = Local::now().format("%Y-%m-%d %H:%M:%S%.3f");
        let ps_script = format!(
            r#"$since = (Get-Date).AddMinutes(-{minutes});
function Dump-Log($logName, $max, $providerRegex) {{
  Write-Output "=== EventLog: $logName (since $($since.ToString('HH:mm:ss'))) ===";
  try {{
    $evts = Get-WinEvent -FilterHashtable @{{ LogName=$logName; StartTime=$since }} -MaxEvents $max -ErrorAction Stop;
    if ($providerRegex) {{ $evts = $evts | Where-Object {{ $_.ProviderName -match $providerRegex }} }}
    if (-not $evts) {{ Write-Output "<no matching events>"; return }}
    foreach ($e in ($evts | Sort-Object TimeCreated)) {{
      $msg = ($e.Message -replace '\r?\n', ' | ').Trim();
      if ($msg.Length -gt 520) {{ $msg = $msg.Substring(0, 520) + '...' }}
      Write-Output ("[$($e.TimeCreated.ToString('yyyy-MM-dd HH:mm:ss.fff'))] ID=$($e.Id) Level=$($e.LevelDisplayName) Provider=$($e.ProviderName) :: $msg");
    }}
  }} catch {{
    Write-Output "<unavailable or empty: $($_.Exception.Message)>";
  }}
}}
Dump-Log 'Microsoft-Windows-WLAN-AutoConfig/Operational' 70 $null;
Dump-Log 'Microsoft-Windows-NCSI/Operational' 30 $null;
Dump-Log 'Microsoft-Windows-NetworkProfile/Operational' 25 $null;
Dump-Log 'System' 200 'icssvc|SharedAccess|Wlan|Netwtw|rtw|mtk|Qca|NDIS|Tcpip|Power|Service Control Manager|Dhcp|BTHUSB|wdi';"#
        );

        let body = run_cmd_bounded(
            "powershell.exe",
            &[
                "-NoProfile",
                "-NonInteractive",
                "-WindowStyle",
                "Hidden",
                "-Command",
                &ps_script,
            ],
            Duration::from_secs(14),
        );
        format!("\n--- WINDOWS EVENT LOGS ({reason}, last {minutes}m) @ {ts} ---\n{body}\n--- END EVENT LOGS ---\n")
    }

    pub fn open_folder(dir: &Path) -> Result<(), String> {
        Command::new("explorer.exe")
            .arg(dir)
            .spawn()
            .map_err(|e| format!("Failed opening logs folder: {e}"))?;
        Ok(())
    }
}

#[cfg(not(target_os = "windows"))]
mod platform {
    use super::*;

    pub fn query_wlan_sta() -> Vec<WlanStaSummary> {
        Vec::new()
    }

    pub fn query_hotspot_arp() -> Vec<String> {
        Vec::new()
    }

    pub fn collect_environment_snapshot(reason: &str) -> String {
        format!("--- ENVIRONMENT SNAPSHOT ({reason}) [Non-Windows platform] ---\n")
    }

    pub fn collect_windows_event_logs(reason: &str, _minutes: u32) -> String {
        format!("--- WINDOWS EVENT LOGS ({reason}) [Windows only] ---\n")
    }

    pub fn open_folder(dir: &Path) -> Result<(), String> {
        let _ = std::process::Command::new("xdg-open").arg(dir).spawn();
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Tauri Commands
// ---------------------------------------------------------------------------

#[tauri::command]
pub async fn hotspot_get_diagnostics_status(
    diag: State<'_, HotspotDiagnostics>,
) -> Result<HotspotDiagStatus, String> {
    Ok(diag.status())
}

#[tauri::command]
pub async fn hotspot_set_diagnostics_enabled(
    app: tauri::AppHandle,
    enabled: bool,
) -> Result<HotspotDiagStatus, String> {
    tokio::task::spawn_blocking(move || {
        use tauri::Manager;
        let diag = app.state::<HotspotDiagnostics>();
        diag.set_enabled(enabled)
    })
    .await
    .map_err(|e| format!("Failed toggling hotspot diagnostics: {e}"))
}

#[tauri::command]
pub async fn hotspot_export_diagnostics_log(
    app: tauri::AppHandle,
    dest_path: String,
) -> Result<HotspotDiagExportResult, String> {
    let trimmed = dest_path.trim().to_string();
    if trimmed.is_empty() {
        return Err("Export path cannot be empty.".into());
    }
    tokio::task::spawn_blocking(move || {
        use tauri::Manager;
        let diag = app.state::<HotspotDiagnostics>();
        diag.export_report(Path::new(&trimmed))
    })
    .await
    .map_err(|e| format!("Failed exporting hotspot diagnostic log: {e}"))?
}

#[tauri::command]
pub async fn hotspot_open_diagnostics_folder() -> Result<(), String> {
    let dir = diag_logs_dir();
    platform::open_folder(&dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_hotspot_password_and_registry_binary_blob() {
        let raw = "SSID=OfficeHotspot Pass=MyS3cretPass!99\n    PrivateConnectionSettings    REG_BINARY    0100AABB\n    PeerlessTimeoutEnabled    REG_DWORD    0x0";
        let out = redact_secrets(raw, &["MyS3cretPass!99".into()]);
        assert!(!out.contains("MyS3cretPass!99"));
        assert!(out.contains("Pass=[REDACTED]"));
        assert!(!out.contains("0100AABB"));
        assert!(out.contains("[REDACTED_BINARY]"));
        assert!(out.contains("PeerlessTimeoutEnabled"));
    }

    #[test]
    fn parses_netsh_wlan_interfaces_output_accurately() {
        let sample = "\
There is 1 interface on the system:

    Name                   : Wi-Fi
    Description            : Intel(R) Wi-Fi 6E AX211 160MHz
    State                  : connected
    SSID                   : Corp-WiFi-5G
    AP BSSID               : aa:bb:cc:dd:ee:ff
    Band                   : 5 GHz
    Radio type             : 802.11ax
    Authentication         : WPA2-Enterprise
    Cipher                 : CCMP
    Channel                : 149
    Receive rate (Mbps)    : 866.7
    Transmit rate (Mbps)   : 780
    Signal                 : 84%
";
        let parsed = parse_wlan_interfaces_output(sample);
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].name, "Wi-Fi");
        assert_eq!(parsed[0].ssid, "Corp-WiFi-5G");
        assert_eq!(parsed[0].bssid, "aa:bb:cc:dd:ee:ff");
        assert_eq!(parsed[0].band, "5 GHz");
        assert_eq!(parsed[0].channel, "149");
        assert_eq!(parsed[0].auth, "WPA2-Enterprise");
        assert_eq!(parsed[0].signal, "84%");
    }

    #[test]
    fn filters_hotspot_arp_entries_only() {
        let arp = "\
Interface: 192.168.137.1 --- 0x12
  Internet Address      Physical Address      Type
  192.168.137.42        aa-bb-cc-11-22-33     dynamic
  192.168.1.1           11-22-33-44-55-66     dynamic
  192.168.137.255       ff-ff-ff-ff-ff-ff     static
";
        let lines = filter_hotspot_arp_lines(arp);
        assert_eq!(lines.len(), 3);
        assert!(lines.iter().all(|l| l.contains("192.168.137.")));
    }
}
