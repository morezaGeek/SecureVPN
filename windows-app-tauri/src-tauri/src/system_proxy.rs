//! Windows System Proxy management (v2rayN-style) with automatic snapshot backup & restore.
//!
//! When System Proxy mode is enabled, the user's original Windows WinINet per-connection
//! proxy configuration (flags, proxy server, bypass list, PAC auto-config URL) is saved
//! both in memory and on disk (`%LOCALAPPDATA%\SecureVPN\system-proxy-backup.json`).
//! On disconnect, app exit (X button / Alt+F4 / Tray Quit), core crash, mode switch to VPN,
//! or crash recovery on next startup, the exact original configuration is restored.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use serde::{Deserialize, Serialize};

pub const APP_PROXY_PORT: u16 = 2080;
pub const APP_PROXY_ADDR: &str = "127.0.0.1:2080";

const PROXY_TYPE_DIRECT: u32 = 0x01;
const PROXY_TYPE_PROXY: u32 = 0x02;

const MAX_BYPASS_LIST_CHARS: usize = 2048;

const DEFAULT_LOCAL_BYPASS_ENTRIES: &[&str] = &[
    "localhost",
    "127.*",
    "[::1]",
];

const PRIVATE_LAN_BYPASS_ENTRIES: &[&str] = &[
    "10.*",
    "172.16.*",
    "172.17.*",
    "172.18.*",
    "172.19.*",
    "172.20.*",
    "172.21.*",
    "172.22.*",
    "172.23.*",
    "172.24.*",
    "172.25.*",
    "172.26.*",
    "172.27.*",
    "172.28.*",
    "172.29.*",
    "172.30.*",
    "172.31.*",
    "192.168.*",
    "169.254.*",
    "<local>",
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SavedProxySnapshot {
    pub flags: u32,
    pub proxy_server: String,
    pub proxy_bypass: String,
    pub autoconfig_url: String,
    pub applied_proxy: String,
}

static PROXY_SNAPSHOT: Mutex<Option<SavedProxySnapshot>> = Mutex::new(None);

fn owns_proxy(proxy: &str) -> bool {
    let trimmed = proxy.trim();
    if trimmed.is_empty() {
        return false;
    }
    if trimmed.eq_ignore_ascii_case(APP_PROXY_ADDR) {
        return true;
    }
    // Also recognize scheme-qualified Windows proxy strings if all endpoints point to ours
    // (e.g. "http=127.0.0.1:2080;https=127.0.0.1:2080").
    let entries: Vec<&str> = trimmed
        .split(';')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    !entries.is_empty()
        && entries.iter().all(|entry| {
            entry
                .split_once('=')
                .map(|(_, addr)| addr.trim().eq_ignore_ascii_case(APP_PROXY_ADDR))
                .unwrap_or_else(|| entry.eq_ignore_ascii_case(APP_PROXY_ADDR))
        })
}

fn backup_file_path() -> PathBuf {
    if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
        if !local_app_data.trim().is_empty() {
            return PathBuf::from(local_app_data)
                .join("SecureVPN")
                .join("system-proxy-backup.json");
        }
    }
    std::env::temp_dir().join("SecureVPN-system-proxy-backup.json")
}

fn save_snapshot_to_path(path: &Path, snapshot: &SavedProxySnapshot) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("Cannot create backup dir: {e}"))?;
    }
    let data = serde_json::to_string_pretty(snapshot)
        .map_err(|e| format!("Cannot serialize proxy snapshot: {e}"))?;
    std::fs::write(path, data).map_err(|e| format!("Cannot write proxy backup: {e}"))
}

fn load_snapshot_from_path(path: &Path) -> Option<SavedProxySnapshot> {
    let raw = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&raw).ok()
}

fn sanitize_snapshot_for_restore(mut snapshot: SavedProxySnapshot) -> SavedProxySnapshot {
    // Never restore our own loopback proxy address if a corrupted/stale backup captured it.
    if owns_proxy(&snapshot.proxy_server) {
        snapshot.flags = (snapshot.flags & !PROXY_TYPE_PROXY) | PROXY_TYPE_DIRECT;
        snapshot.proxy_server.clear();
        snapshot.proxy_bypass.clear();
    }
    snapshot
}

/// Builds a Windows WinINet `ProxyOverride` bypass string matching v2rayN conventions.
/// Note: sing-box itself also enforces the full 3-layer Iran split tunneling and CIDR bypass rules.
pub fn build_proxy_bypass_list(
    bypass_private_ips: bool,
    custom_domains: &[String],
    custom_ips: &[String],
) -> String {
    let mut entries: Vec<String> = Vec::new();
    let mut push_unique = |item: String| {
        let trimmed = item.trim();
        if trimmed.is_empty() {
            return;
        }
        if !entries.iter().any(|existing| existing.eq_ignore_ascii_case(trimmed)) {
            entries.push(trimmed.to_string());
        }
    };

    for item in DEFAULT_LOCAL_BYPASS_ENTRIES {
        push_unique((*item).to_string());
    }
    if bypass_private_ips {
        for item in PRIVATE_LAN_BYPASS_ENTRIES {
            push_unique((*item).to_string());
        }
    }

    for domain in custom_domains {
        let clean = domain
            .trim()
            .trim_start_matches("http://")
            .trim_start_matches("https://")
            .split('/')
            .next()
            .unwrap_or("")
            .split(':')
            .next()
            .unwrap_or("")
            .trim_start_matches('*')
            .trim_start_matches('.')
            .trim()
            .to_ascii_lowercase();
        if clean.is_empty() || clean.contains(';') || clean.contains(' ') {
            continue;
        }
        push_unique(clean.clone());
        push_unique(format!("*.{clean}"));
    }

    for ip in custom_ips {
        let trimmed = ip.trim();
        // WinINet ProxyOverride does not accept CIDR notation (e.g. /16); sing-box handles CIDRs.
        if trimmed.is_empty() || trimmed.contains('/') || trimmed.contains(';') || trimmed.contains(' ') {
            continue;
        }
        push_unique(trimmed.to_string());
    }

    let mut result = String::new();
    for entry in entries {
        let needed = if result.is_empty() { entry.len() } else { entry.len() + 1 };
        if result.len() + needed > MAX_BYPASS_LIST_CHARS {
            break;
        }
        if !result.is_empty() {
            result.push(';');
        }
        result.push_str(&entry);
    }
    result
}

#[cfg(windows)]
mod wininet {
    use std::ffi::c_void;
    use std::os::windows::process::CommandExt;

    pub const INTERNET_OPTION_PER_CONNECTION_OPTION: u32 = 75;
    pub const INTERNET_OPTION_PROXY_SETTINGS_CHANGED: u32 = 95;
    pub const INTERNET_OPTION_SETTINGS_CHANGED: u32 = 39;
    pub const INTERNET_OPTION_REFRESH: u32 = 37;

    pub const INTERNET_PER_CONN_FLAGS: u32 = 1;
    pub const INTERNET_PER_CONN_PROXY_SERVER: u32 = 2;
    pub const INTERNET_PER_CONN_PROXY_BYPASS: u32 = 3;
    pub const INTERNET_PER_CONN_AUTOCONFIG_URL: u32 = 4;

    #[repr(C)]
    #[derive(Copy, Clone)]
    union OptionValue {
        flags: u32,
        string: *mut u16,
        file_time: [u32; 2],
    }

    #[repr(C)]
    #[derive(Copy, Clone)]
    struct OptionEntry {
        kind: u32,
        value: OptionValue,
    }

    #[repr(C)]
    struct OptionList {
        size: u32,
        connection: *mut u16,
        count: u32,
        error: u32,
        options: *mut OptionEntry,
    }

    #[link(name = "wininet")]
    extern "system" {
        fn InternetQueryOptionW(
            handle: *mut c_void,
            option: u32,
            buffer: *mut c_void,
            length: *mut u32,
        ) -> i32;
        fn InternetSetOptionW(
            handle: *mut c_void,
            option: u32,
            buffer: *mut c_void,
            length: u32,
        ) -> i32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GlobalFree(memory: *mut c_void) -> *mut c_void;
    }

    pub struct CurrentWininetProxy {
        pub flags: u32,
        pub proxy_server: String,
        pub proxy_bypass: String,
        pub autoconfig_url: String,
    }

    unsafe fn take_wide_string(ptr: *mut u16) -> String {
        if ptr.is_null() {
            return String::new();
        }
        let mut count = 0;
        while *ptr.add(count) != 0 {
            count += 1;
        }
        let value = String::from_utf16_lossy(std::slice::from_raw_parts(ptr, count));
        GlobalFree(ptr as *mut c_void);
        value
    }

    fn to_wide_null(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    pub fn query_current() -> Result<CurrentWininetProxy, String> {
        unsafe {
            let mut options = [
                OptionEntry { kind: INTERNET_PER_CONN_FLAGS, value: OptionValue { flags: 0 } },
                OptionEntry { kind: INTERNET_PER_CONN_PROXY_SERVER, value: OptionValue { string: std::ptr::null_mut() } },
                OptionEntry { kind: INTERNET_PER_CONN_PROXY_BYPASS, value: OptionValue { string: std::ptr::null_mut() } },
                OptionEntry { kind: INTERNET_PER_CONN_AUTOCONFIG_URL, value: OptionValue { string: std::ptr::null_mut() } },
            ];
            let mut list = OptionList {
                size: std::mem::size_of::<OptionList>() as u32,
                connection: std::ptr::null_mut(),
                count: options.len() as u32,
                error: 0,
                options: options.as_mut_ptr(),
            };
            let mut length = list.size;
            if InternetQueryOptionW(
                std::ptr::null_mut(),
                INTERNET_OPTION_PER_CONNECTION_OPTION,
                &mut list as *mut _ as *mut c_void,
                &mut length,
            ) == 0
            {
                return Err(format!(
                    "Could not query Windows proxy settings: {}",
                    std::io::Error::last_os_error()
                ));
            }
            let flags = options[0].value.flags;
            let proxy_server = take_wide_string(options[1].value.string);
            let proxy_bypass = take_wide_string(options[2].value.string);
            let autoconfig_url = take_wide_string(options[3].value.string);
            Ok(CurrentWininetProxy {
                flags,
                proxy_server,
                proxy_bypass,
                autoconfig_url,
            })
        }
    }

    pub fn apply(
        flags: u32,
        proxy_server: &str,
        proxy_bypass: &str,
        autoconfig_url: Option<&str>,
    ) -> Result<(), String> {
        unsafe {
            let mut server_w = if proxy_server.is_empty() { None } else { Some(to_wide_null(proxy_server)) };
            let mut bypass_w = if proxy_bypass.is_empty() { None } else { Some(to_wide_null(proxy_bypass)) };
            let mut pac_w = autoconfig_url.and_then(|s| if s.is_empty() { None } else { Some(to_wide_null(s)) });

            let mut options = Vec::with_capacity(4);
            options.push(OptionEntry {
                kind: INTERNET_PER_CONN_FLAGS,
                value: OptionValue { flags },
            });
            options.push(OptionEntry {
                kind: INTERNET_PER_CONN_PROXY_SERVER,
                value: OptionValue {
                    string: server_w.as_mut().map_or(std::ptr::null_mut(), |v| v.as_mut_ptr()),
                },
            });
            options.push(OptionEntry {
                kind: INTERNET_PER_CONN_PROXY_BYPASS,
                value: OptionValue {
                    string: bypass_w.as_mut().map_or(std::ptr::null_mut(), |v| v.as_mut_ptr()),
                },
            });
            if autoconfig_url.is_some() {
                options.push(OptionEntry {
                    kind: INTERNET_PER_CONN_AUTOCONFIG_URL,
                    value: OptionValue {
                        string: pac_w.as_mut().map_or(std::ptr::null_mut(), |v| v.as_mut_ptr()),
                    },
                });
            }

            let mut list = OptionList {
                size: std::mem::size_of::<OptionList>() as u32,
                connection: std::ptr::null_mut(),
                count: options.len() as u32,
                error: 0,
                options: options.as_mut_ptr(),
            };
            if InternetSetOptionW(
                std::ptr::null_mut(),
                INTERNET_OPTION_PER_CONNECTION_OPTION,
                &mut list as *mut _ as *mut c_void,
                list.size,
            ) == 0
            {
                return Err(format!(
                    "Could not apply Windows proxy settings: {}",
                    std::io::Error::last_os_error()
                ));
            }
            for option in [
                INTERNET_OPTION_PROXY_SETTINGS_CHANGED,
                INTERNET_OPTION_SETTINGS_CHANGED,
                INTERNET_OPTION_REFRESH,
            ] {
                InternetSetOptionW(std::ptr::null_mut(), option, std::ptr::null_mut(), 0);
            }
            Ok(())
        }
    }

    pub fn registry_proxy_server_matches(checker: impl Fn(&str) -> bool) -> bool {
        std::process::Command::new("reg")
            .args([
                "query",
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings",
                "/v",
                "ProxyServer",
            ])
            .creation_flags(0x08000000)
            .output()
            .ok()
            .filter(|output| output.status.success())
            .map(|output| {
                String::from_utf8_lossy(&output.stdout).lines().any(|line| {
                    line.split_once("REG_SZ")
                        .map(|(_, value)| checker(value))
                        .unwrap_or(false)
                })
            })
            .unwrap_or(false)
    }

    pub fn delete_stale_registry_proxy_values() {
        for name in ["ProxyServer", "ProxyOverride"] {
            let _ = std::process::Command::new("reg")
                .args([
                    "delete",
                    r"HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings",
                    "/v",
                    name,
                    "/f",
                ])
                .creation_flags(0x08000000)
                .output();
        }
    }
}

/// Enables Windows System Proxy pointing to `127.0.0.1:2080`, backing up the user's
/// original Windows proxy configuration first (only once per active proxy session).
pub fn enable_app_system_proxy(bypass_list: &str) -> Result<(), String> {
    #[cfg(windows)]
    {
        let mut guard = PROXY_SNAPSHOT.lock().unwrap_or_else(|e| e.into_inner());
        let backup_path = backup_file_path();

        // Capture the user's original settings only if we don't already hold a backup snapshot.
        if guard.is_none() {
            if let Some(existing) = load_snapshot_from_path(&backup_path) {
                *guard = Some(sanitize_snapshot_for_restore(existing));
            } else {
                let current = wininet::query_current()?;
                let snapshot = sanitize_snapshot_for_restore(SavedProxySnapshot {
                    flags: current.flags,
                    proxy_server: current.proxy_server,
                    proxy_bypass: current.proxy_bypass,
                    autoconfig_url: current.autoconfig_url,
                    applied_proxy: APP_PROXY_ADDR.to_string(),
                });
                let _ = save_snapshot_to_path(&backup_path, &snapshot);
                *guard = Some(snapshot);
            }
        }

        wininet::apply(PROXY_TYPE_DIRECT | PROXY_TYPE_PROXY, APP_PROXY_ADDR, bypass_list, None)?;
        println!("[SystemProxy] Enabled Windows System Proxy -> {}", APP_PROXY_ADDR);
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = bypass_list;
        securevpn_core::linux_net::enable_linux_system_proxy(APP_PROXY_PORT, true, &[])
    }
}

/// Restores the user's original Windows System Proxy settings captured before Secure VPN
/// enabled System Proxy mode, or safely clears any leftover `127.0.0.1:2080` app proxy.
pub fn restore_system_proxy() {
    #[cfg(windows)]
    {
        let mut guard = PROXY_SNAPSHOT.lock().unwrap_or_else(|e| e.into_inner());
        let backup_path = backup_file_path();
        let saved = guard
            .take()
            .or_else(|| load_snapshot_from_path(&backup_path))
            .map(sanitize_snapshot_for_restore);

        let current = match wininet::query_current() {
            Ok(c) => c,
            Err(err) => {
                eprintln!("[SystemProxy] {err}");
                let _ = std::fs::remove_file(&backup_path);
                return;
            }
        };

        let legacy_owned = current.proxy_server.is_empty()
            && wininet::registry_proxy_server_matches(owns_proxy);
        let currently_ours = owns_proxy(&current.proxy_server) || legacy_owned;

        if let Some(original) = saved {
            if currently_ours {
                let restoring_manual = (original.flags & PROXY_TYPE_PROXY) != 0
                    && !original.proxy_server.is_empty();
                if !restoring_manual && wininet::registry_proxy_server_matches(owns_proxy) {
                    // Clean stale loopback endpoint before refreshing WinINet cache.
                    wininet::delete_stale_registry_proxy_values();
                }
                if let Err(err) = wininet::apply(
                    original.flags,
                    &original.proxy_server,
                    &original.proxy_bypass,
                    Some(&original.autoconfig_url),
                ) {
                    eprintln!("[SystemProxy] Failed to restore original proxy: {err}");
                } else {
                    println!(
                        "[SystemProxy] Restored original Windows proxy settings (flags={}, server='{}')",
                        original.flags, original.proxy_server
                    );
                }
            } else {
                println!(
                    "[SystemProxy] Skipped restore; Windows proxy was changed externally ('{}')",
                    current.proxy_server
                );
            }
            let _ = std::fs::remove_file(&backup_path);
            return;
        }

        // No backup snapshot: fall back to clearing only if our own loopback endpoint is left behind.
        if !currently_ours {
            return;
        }

        wininet::delete_stale_registry_proxy_values();
        let restored_flags = (current.flags & !PROXY_TYPE_PROXY) | PROXY_TYPE_DIRECT;
        if let Err(err) = wininet::apply(restored_flags, "", "", None) {
            eprintln!("[SystemProxy] Could not clear leftover app proxy: {err}");
        } else {
            println!("[SystemProxy] Cleared leftover app proxy ({})", APP_PROXY_ADDR);
        }
    }
    #[cfg(not(windows))]
    {
        securevpn_core::linux_net::disable_linux_system_proxy();
    }
}

/// Backward-compatible alias used across lifecycle hooks; restores original Windows proxy state.
pub fn clear_app_system_proxy() {
    restore_system_proxy();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleanup_does_not_claim_other_proxy_endpoints() {
        assert!(owns_proxy("127.0.0.1:2080"));
        assert!(owns_proxy("http=127.0.0.1:2080;https=127.0.0.1:2080"));
        for proxy in [
            "",
            "127.0.0.1:7890",
            "proxy.example.com:2080",
            "127.0.0.1:20800",
            "http=127.0.0.1:2080;https=127.0.0.1:7890",
        ] {
            assert!(!owns_proxy(proxy), "should not claim {proxy}");
        }
    }

    #[test]
    fn snapshot_persistence_roundtrip_and_sanitization() {
        let dir = std::env::temp_dir().join(format!("securevpn-proxy-snap-{}", std::process::id()));
        let path = dir.join("backup.json");
        let original = SavedProxySnapshot {
            flags: 0x05,
            proxy_server: "corp-proxy.internal:8080".into(),
            proxy_bypass: "localhost;*.corp.local;<local>".into(),
            autoconfig_url: "http://wpad.corp.local/wpad.dat".into(),
            applied_proxy: APP_PROXY_ADDR.into(),
        };
        save_snapshot_to_path(&path, &original).unwrap();
        let loaded = load_snapshot_from_path(&path).unwrap();
        assert_eq!(loaded, original);

        // A stale snapshot pointing to our own proxy must sanitize back to direct, never loopback.
        let corrupt = SavedProxySnapshot {
            flags: PROXY_TYPE_DIRECT | PROXY_TYPE_PROXY,
            proxy_server: APP_PROXY_ADDR.into(),
            proxy_bypass: "localhost;<local>".into(),
            autoconfig_url: String::new(),
            applied_proxy: APP_PROXY_ADDR.into(),
        };
        let sanitized = sanitize_snapshot_for_restore(corrupt);
        assert_eq!(sanitized.flags, PROXY_TYPE_DIRECT);
        assert!(sanitized.proxy_server.is_empty());
        assert!(sanitized.proxy_bypass.is_empty());

        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_dir(&dir);
    }

    #[test]
    fn bypass_list_includes_local_lan_and_custom_entries_without_cidrs() {
        let list = build_proxy_bypass_list(
            true,
            &["https://soft98.ir/path".into(), "*.mycompany.local".into()],
            &["10.50.0.0/16".into(), "1.1.1.1".into()],
        );
        assert!(list.contains("localhost"));
        assert!(list.contains("127.*"));
        assert!(list.contains("192.168.*"));
        assert!(list.contains("<local>"));
        assert!(list.contains("soft98.ir"));
        assert!(list.contains("*.soft98.ir"));
        assert!(list.contains("mycompany.local"));
        assert!(list.contains("1.1.1.1"));
        assert!(!list.contains("10.50.0.0/16"), "WinINet ProxyOverride must skip CIDR strings");
    }
}
