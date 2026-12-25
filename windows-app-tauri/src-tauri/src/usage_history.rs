use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct DailyUsage {
    pub rx: u64,
    pub tx: u64,
    pub sessions: u64,
    #[serde(rename = "durationSec", default)]
    pub duration_sec: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UsageStore {
    pub days: BTreeMap<String, DailyUsage>,
}

fn default_history_path() -> PathBuf {
    if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
        let dir = PathBuf::from(local_app_data).join("SecureVPN");
        let _ = std::fs::create_dir_all(&dir);
        return dir.join("usage-history.json");
    }
    std::env::temp_dir().join("securevpn-usage-history.json")
}

fn today_key() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

pub fn load_store_from(path: &Path) -> UsageStore {
    match std::fs::read_to_string(path) {
        Ok(raw) => serde_json::from_str::<UsageStore>(&raw).unwrap_or_default(),
        Err(_) => UsageStore::default(),
    }
}

pub fn save_store_to(path: &Path, store: &UsageStore) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let tmp = path.with_extension("json.tmp");
    let data = serde_json::to_string_pretty(store).map_err(|e| e.to_string())?;
    std::fs::write(&tmp, data).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, path).map_err(|e| e.to_string())
}

pub fn record_session_start_at(path: &Path, day: &str) {
    let mut store = load_store_from(path);
    let entry = store.days.entry(day.to_string()).or_default();
    entry.sessions = entry.sessions.saturating_add(1);
    let _ = save_store_to(path, &store);
}

pub fn record_traffic_delta_at(path: &Path, day: &str, rx_delta: u64, tx_delta: u64, duration_delta_sec: u64) {
    if rx_delta == 0 && tx_delta == 0 && duration_delta_sec == 0 {
        return;
    }
    let mut store = load_store_from(path);
    let entry = store.days.entry(day.to_string()).or_default();
    entry.rx = entry.rx.saturating_add(rx_delta);
    entry.tx = entry.tx.saturating_add(tx_delta);
    entry.duration_sec = entry.duration_sec.saturating_add(duration_delta_sec);
    // Keep up to 365 days of history
    while store.days.len() > 365 {
        if let Some(oldest) = store.days.keys().next().cloned() {
            store.days.remove(&oldest);
        } else {
            break;
        }
    }
    let _ = save_store_to(path, &store);
}

pub fn record_session_start() {
    record_session_start_at(&default_history_path(), &today_key());
}

pub fn record_traffic_delta(rx_delta: u64, tx_delta: u64, duration_delta_sec: u64) {
    record_traffic_delta_at(&default_history_path(), &today_key(), rx_delta, tx_delta, duration_delta_sec);
}

pub fn build_report(store: &UsageStore, today: chrono::NaiveDate) -> Value {
    let today_str = today.format("%Y-%m-%d").to_string();
    let mut today_rx = 0u64;
    let mut today_tx = 0u64;
    let mut week_rx = 0u64;
    let mut week_tx = 0u64;
    let mut month_rx = 0u64;
    let mut month_tx = 0u64;
    let mut all_rx = 0u64;
    let mut all_tx = 0u64;
    let mut all_sessions = 0u64;
    let mut all_duration_sec = 0u64;

    let mut days_arr: Vec<Value> = Vec::new();
    for (date_str, usage) in &store.days {
        all_rx = all_rx.saturating_add(usage.rx);
        all_tx = all_tx.saturating_add(usage.tx);
        all_sessions = all_sessions.saturating_add(usage.sessions);
        all_duration_sec = all_duration_sec.saturating_add(usage.duration_sec);
        if date_str == &today_str {
            today_rx = usage.rx;
            today_tx = usage.tx;
        }
        if let Ok(d) = chrono::NaiveDate::parse_from_str(date_str, "%Y-%m-%d") {
            let diff = (today - d).num_days();
            if (0..7).contains(&diff) {
                week_rx = week_rx.saturating_add(usage.rx);
                week_tx = week_tx.saturating_add(usage.tx);
            }
            if (0..30).contains(&diff) {
                month_rx = month_rx.saturating_add(usage.rx);
                month_tx = month_tx.saturating_add(usage.tx);
            }
        }
        days_arr.push(json!({
            "date": date_str,
            "rx": usage.rx,
            "tx": usage.tx,
            "sessions": usage.sessions,
            "durationSec": usage.duration_sec
        }));
    }

    json!({
        "days": days_arr,
        "totals": {
            "todayRx": today_rx,
            "todayTx": today_tx,
            "weekRx": week_rx,
            "weekTx": week_tx,
            "monthRx": month_rx,
            "monthTx": month_tx,
            "allRx": all_rx,
            "allTx": all_tx,
            "allSessions": all_sessions,
            "allDurationSec": all_duration_sec
        }
    })
}

#[tauri::command]
pub async fn usage_get_history() -> Result<Value, String> {
    tokio::task::spawn_blocking(|| {
        let store = load_store_from(&default_history_path());
        let today = chrono::Local::now().date_naive();
        Ok(build_report(&store, today))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn usage_clear_history() -> Result<(), String> {
    tokio::task::spawn_blocking(|| {
        let path = default_history_path();
        save_store_to(&path, &UsageStore::default())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usage_history_persists_daily_deltas_and_aggregates_windows() {
        let path = std::env::temp_dir().join(format!("securevpn-usage-test-{}.json", std::process::id()));
        let _ = std::fs::remove_file(&path);
        record_session_start_at(&path, "2026-12-20");
        record_traffic_delta_at(&path, "2026-12-20", 1_000, 500, 60);
        record_session_start_at(&path, "2026-12-25");
        record_traffic_delta_at(&path, "2026-12-25", 4_000, 1_000, 120);
        record_traffic_delta_at(&path, "2026-12-01", 9_000, 2_000, 300);

        let store = load_store_from(&path);
        let today = chrono::NaiveDate::from_ymd_opt(2026, 12, 25).unwrap();
        let report = build_report(&store, today);
        assert_eq!(report["totals"]["todayRx"], 4_000);
        assert_eq!(report["totals"]["todayTx"], 1_000);
        assert_eq!(report["totals"]["weekRx"], 5_000);
        assert_eq!(report["totals"]["monthRx"], 14_000);
        assert_eq!(report["totals"]["allSessions"], 2);
        let _ = std::fs::remove_file(&path);
    }
}
