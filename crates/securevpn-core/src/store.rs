//! Atomic persistent JSON store for profiles, subscriptions, settings, and usage history.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{de::DeserializeOwned, Serialize};

use crate::models::{AppSettings, DailyUsageBucket, UsageHistory, VpnProfile, VpnSubscription};

#[derive(Debug, Clone)]
pub struct StateStore {
    root: PathBuf,
}

impl StateStore {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    pub fn default_linux_data_dir() -> PathBuf {
        if let Ok(env_dir) = std::env::var("SECUREVPN_DATA_DIR") {
            if !env_dir.trim().is_empty() {
                return PathBuf::from(env_dir);
            }
        }
        #[cfg(unix)]
        {
            if unsafe { libc::geteuid() } == 0 {
                return PathBuf::from("/var/lib/secure-vpn");
            }
        }
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home).join(".config").join("secure-vpn");
        }
        PathBuf::from("/var/lib/secure-vpn")
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    fn ensure_dir(&self) -> Result<(), String> {
        fs::create_dir_all(&self.root)
            .map_err(|e| format!("Could not create data dir {}: {e}", self.root.display()))
    }

    fn read_json<T: DeserializeOwned + Default>(&self, filename: &str) -> T {
        let path = self.root.join(filename);
        let Ok(raw) = fs::read_to_string(&path) else {
            return T::default();
        };
        serde_json::from_str(&raw).unwrap_or_default()
    }

    fn write_json<T: Serialize>(&self, filename: &str, value: &T) -> Result<(), String> {
        self.ensure_dir()?;
        let path = self.root.join(filename);
        let tmp = self.root.join(format!("{filename}.tmp"));
        let data = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
        fs::write(&tmp, data).map_err(|e| format!("Failed writing {}: {e}", tmp.display()))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&tmp, fs::Permissions::from_mode(0o640));
        }
        fs::rename(&tmp, &path).map_err(|e| format!("Failed saving {}: {e}", path.display()))
    }

    pub fn load_profiles(&self) -> Vec<VpnProfile> {
        self.read_json("profiles.json")
    }

    pub fn save_profiles(&self, profiles: &[VpnProfile]) -> Result<(), String> {
        self.write_json("profiles.json", &profiles)
    }

    pub fn load_subscriptions(&self) -> Vec<VpnSubscription> {
        self.read_json("subscriptions.json")
    }

    pub fn save_subscriptions(&self, subs: &[VpnSubscription]) -> Result<(), String> {
        self.write_json("subscriptions.json", &subs)
    }

    pub fn load_settings(&self) -> AppSettings {
        self.read_json("settings.json")
    }

    pub fn save_settings(&self, settings: &AppSettings) -> Result<(), String> {
        self.write_json("settings.json", settings)
    }

    pub fn load_usage(&self) -> UsageHistory {
        self.read_json("usage-history.json")
    }

    pub fn save_usage(&self, usage: &UsageHistory) -> Result<(), String> {
        self.write_json("usage-history.json", usage)
    }

    pub fn record_usage_delta(&self, rx: u64, tx: u64, duration_sec: u64, new_session: bool) {
        let mut hist = self.load_usage();
        let today = chrono::Local::now().format("%Y-%m-%d").to_string();
        if let Some(bucket) = hist.days.iter_mut().find(|b| b.date == today) {
            bucket.rx = bucket.rx.saturating_add(rx);
            bucket.tx = bucket.tx.saturating_add(tx);
            bucket.duration_sec = bucket.duration_sec.saturating_add(duration_sec);
            if new_session {
                bucket.sessions = bucket.sessions.saturating_add(1);
            }
        } else {
            hist.days.push(DailyUsageBucket {
                date: today,
                rx,
                tx,
                duration_sec,
                sessions: if new_session { 1 } else { 0 },
            });
            if hist.days.len() > 90 {
                let drop_n = hist.days.len() - 90;
                hist.days.drain(0..drop_n);
            }
        }
        hist.total_rx = hist.total_rx.saturating_add(rx);
        hist.total_tx = hist.total_tx.saturating_add(tx);
        hist.total_duration_sec = hist.total_duration_sec.saturating_add(duration_sec);
        if new_session {
            hist.total_sessions = hist.total_sessions.saturating_add(1);
        }
        let _ = self.save_usage(&hist);
    }

    pub fn clear_usage(&self) -> Result<(), String> {
        self.save_usage(&UsageHistory::default())
    }
}
