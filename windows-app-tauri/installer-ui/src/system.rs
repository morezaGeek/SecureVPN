//! Windows registry detection, WebView2 availability check, DWM window polish,
//! raw-arg NSIS invocation, and elevated app launch helpers.

use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::ptr::{null, null_mut};
use std::thread;
use std::time::Duration;

use semver::Version;
use serde::Serialize;
use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
use windows_sys::Win32::System::Environment::GetCommandLineW;
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, FindWindowW, SetForegroundWindow, ShowWindow, ASFW_ANY, SW_RESTORE,
    SW_SHOWNORMAL,
};
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_64KEY};
use winreg::RegKey;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const UNINST_SUBKEY: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Secure VPN";
const MANU_SUBKEY: &str = r"SOFTWARE\securevpn\Secure VPN";
const WEBVIEW2_GUID: &str = "{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}";

pub const WINDOW_TITLE: &str = "Secure VPN Setup";
pub const MAIN_BINARY_FALLBACK: &str = "secure-vpn.exe";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallStateInfo {
    pub target_version: String,
    pub installed_version: Option<String>,
    /// One of: "fresh", "upgrade", "same", "downgrade"
    pub relation: String,
    pub install_dir: String,
    pub default_desktop_shortcut: bool,
    pub preview_screen: Option<String>,
}

pub fn default_install_dir() -> String {
    let base = std::env::var("ProgramFiles").unwrap_or_else(|_| r"C:\Program Files".to_string());
    PathBuf::from(base)
        .join("Secure VPN")
        .to_string_lossy()
        .into_owned()
}

fn clean_reg_path(raw: &str) -> Option<String> {
    let cleaned = raw.trim().trim_matches('"').trim_end_matches(['\\', '/']);
    if cleaned.is_empty() {
        None
    } else {
        Some(cleaned.to_string())
    }
}

pub fn detect_existing_install(target_version: &str) -> InstallStateInfo {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let mut installed_version: Option<String> = None;
    let mut install_dir: Option<String> = None;

    if let Ok(key) = hklm.open_subkey_with_flags(UNINST_SUBKEY, KEY_READ | KEY_WOW64_64KEY) {
        if let Ok(v) = key.get_value::<String, _>("DisplayVersion") {
            let trimmed = v.trim();
            if !trimmed.is_empty() {
                installed_version = Some(trimmed.to_string());
            }
        }
        if let Ok(loc) = key.get_value::<String, _>("InstallLocation") {
            install_dir = clean_reg_path(&loc);
        }
    }

    if install_dir.is_none() {
        if let Ok(key) = hklm.open_subkey_with_flags(MANU_SUBKEY, KEY_READ | KEY_WOW64_64KEY) {
            if let Ok(loc) = key.get_value::<String, _>("") {
                install_dir = clean_reg_path(&loc);
            }
        }
    }

    let relation = match installed_version.as_deref() {
        None => "fresh",
        Some(prev) => match (Version::parse(target_version), Version::parse(prev)) {
            (Ok(target), Ok(existing)) => {
                if target > existing {
                    "upgrade"
                } else if target == existing {
                    "same"
                } else {
                    "downgrade"
                }
            }
            _ => "upgrade",
        },
    };

    InstallStateInfo {
        target_version: target_version.to_string(),
        installed_version,
        relation: relation.to_string(),
        install_dir: install_dir.unwrap_or_else(default_install_dir),
        default_desktop_shortcut: true,
        preview_screen: None,
    }
}

pub fn is_webview2_installed() -> bool {
    let paths = [
        (
            HKEY_LOCAL_MACHINE,
            format!(r"SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{WEBVIEW2_GUID}"),
        ),
        (
            HKEY_LOCAL_MACHINE,
            format!(r"SOFTWARE\Microsoft\EdgeUpdate\Clients\{WEBVIEW2_GUID}"),
        ),
        (
            HKEY_CURRENT_USER,
            format!(r"Software\Microsoft\EdgeUpdate\Clients\{WEBVIEW2_GUID}"),
        ),
    ];

    for (hive, subkey) in paths {
        let root = RegKey::predef(hive);
        if let Ok(key) = root.open_subkey_with_flags(&subkey, KEY_READ) {
            if let Ok(pv) = key.get_value::<String, _>("pv") {
                let pv = pv.trim();
                if !pv.is_empty() && pv != "0.0.0.0" {
                    return true;
                }
            }
        }
    }
    false
}

/// Extracts everything after argv[0] from Windows' raw command line, preserving exact quoting and
/// unquoted `/D=C:\Program Files\Secure VPN` paths for NSIS passthrough.
pub fn extract_raw_cmdline_args() -> String {
    unsafe {
        let ptr = GetCommandLineW();
        if ptr.is_null() {
            return String::new();
        }
        let mut len = 0usize;
        while *ptr.add(len) != 0 {
            len += 1;
        }
        let slice = std::slice::from_raw_parts(ptr, len);
        let full = String::from_utf16_lossy(slice);
        strip_argv0(&full).to_string()
    }
}

pub fn strip_argv0(cmdline: &str) -> &str {
    let s = cmdline.trim_start();
    if let Some(after_quote) = s.strip_prefix('"') {
        if let Some(end_quote) = after_quote.find('"') {
            return after_quote[end_quote + 1..].trim_start();
        }
        return "";
    }
    match s.find(char::is_whitespace) {
        Some(idx) => s[idx..].trim_start(),
        None => "",
    }
}

pub fn run_nsis_raw(payload_exe: &Path, raw_args: &str, hidden: bool) -> Result<i32, String> {
    let mut cmd = Command::new(payload_exe);
    if !raw_args.trim().is_empty() {
        cmd.raw_arg(raw_args);
    }
    if hidden {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let status = cmd
        .status()
        .map_err(|e| format!("Failed to start installer engine: {e}"))?;
    Ok(status.code().unwrap_or(1))
}

pub fn cleanup_temp_file_retry(path: &Path) {
    for _ in 0..8 {
        if !path.exists() || std::fs::remove_file(path).is_ok() {
            return;
        }
        thread::sleep(Duration::from_millis(200));
    }
}

fn utf16_null(s: &OsStr) -> Vec<u16> {
    s.encode_wide().chain(std::iter::once(0)).collect()
}

pub fn focus_existing_setup_window() -> bool {
    let title = utf16_null(OsStr::new(WINDOW_TITLE));
    unsafe {
        let hwnd = FindWindowW(null(), title.as_ptr());
        if hwnd.is_null() {
            return false;
        }
        let _ = ShowWindow(hwnd, SW_RESTORE);
        let _ = SetForegroundWindow(hwnd);
        true
    }
}

pub fn apply_window_polish(hwnd: isize) {
    unsafe {
        let hwnd_ptr = hwnd as *mut std::ffi::c_void;
        // DWMWA_USE_IMMERSIVE_DARK_MODE = 20
        let dark: u32 = 1;
        let _ = DwmSetWindowAttribute(
            hwnd_ptr,
            20,
            (&raw const dark).cast(),
            std::mem::size_of::<u32>() as u32,
        );
        // DWMWA_WINDOW_CORNER_PREFERENCE = 33 -> DWMWCP_ROUND = 2 (Windows 11 rounded corners)
        let round: u32 = 2;
        let _ = DwmSetWindowAttribute(
            hwnd_ptr,
            33,
            (&raw const round).cast(),
            std::mem::size_of::<u32>() as u32,
        );
        // DWMWA_BORDER_COLOR = 34 -> #1E293B (COLORREF 0x003B291E)
        let border_color: u32 = 0x003B_291E;
        let _ = DwmSetWindowAttribute(
            hwnd_ptr,
            34,
            (&raw const border_color).cast(),
            std::mem::size_of::<u32>() as u32,
        );
    }
}

pub fn resolve_main_binary_path(install_dir: &str) -> PathBuf {
    let dir = PathBuf::from(install_dir.trim().trim_matches('"'));
    let default_exe = dir.join(MAIN_BINARY_FALLBACK);
    if default_exe.exists() {
        return default_exe;
    }
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    if let Ok(key) = hklm.open_subkey_with_flags(UNINST_SUBKEY, KEY_READ | KEY_WOW64_64KEY) {
        if let Ok(name) = key.get_value::<String, _>("MainBinaryName") {
            let candidate = dir.join(name.trim());
            if candidate.exists() {
                return candidate;
            }
        }
    }
    default_exe
}

pub fn launch_installed_app(install_dir: &str) -> Result<(), String> {
    let exe_path = resolve_main_binary_path(install_dir);
    if !exe_path.exists() {
        return Err(format!(
            "Could not find installed executable at {}",
            exe_path.display()
        ));
    }

    let verb = utf16_null(OsStr::new("open"));
    let file = utf16_null(exe_path.as_os_str());
    let dir_wide = exe_path.parent().map(|p| utf16_null(p.as_os_str()));
    let dir_ptr = dir_wide.as_ref().map_or(null(), |v| v.as_ptr());

    unsafe {
        let _ = AllowSetForegroundWindow(ASFW_ANY);
        let res = ShellExecuteW(
            null_mut(),
            verb.as_ptr(),
            file.as_ptr(),
            null(),
            dir_ptr,
            SW_SHOWNORMAL,
        ) as isize;
        if res <= 32 {
            return Err(format!("Could not launch Secure VPN (error code {res})."));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_quoted_and_unquoted_argv0() {
        assert_eq!(
            strip_argv0(r#""C:\Users\Test User\SecureVPN-v2.0.63-Setup.exe" /S /UPDATE /R"#),
            "/S /UPDATE /R"
        );
        assert_eq!(
            strip_argv0(r#"Setup.exe /S /D=C:\Program Files\Secure VPN"#),
            r"/S /D=C:\Program Files\Secure VPN"
        );
        assert_eq!(strip_argv0(r#""C:\Setup.exe""#), "");
    }

    #[test]
    fn cleans_quoted_registry_paths() {
        assert_eq!(
            clean_reg_path(r#""C:\Program Files\Secure VPN\""#),
            Some(r"C:\Program Files\Secure VPN".to_string())
        );
        assert_eq!(clean_reg_path("   "), None);
    }
}
