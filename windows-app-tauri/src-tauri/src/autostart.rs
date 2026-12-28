//! Elevated Windows sign-in auto-start via Windows Task Scheduler (`\SecureVPN-AutoStart`).
//!
//! Because `secure-vpn.exe` embeds `requestedExecutionLevel level="requireAdministrator"` in its
//! application manifest (required for WinTun adapter creation, IPv6/WFP firewall rules, etc.),
//! Windows UAC silently blocks `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` entries at
//! logon. Registering a per-user `LogonTrigger` task with `RunLevel=HighestAvailable` is the
//! sanctioned Windows mechanism to start an elevated desktop app automatically at sign-in with
//! no UAC block and full laptop-battery/unlimited-runtime compatibility.

use std::path::Path;
use serde_json::{json, Value};

pub const TASK_NAME: &str = "SecureVPN-AutoStart";
const LEGACY_RUN_VALUE: &str = "Secure VPN";

fn hidden_command(program: &str) -> std::process::Command {
    let mut cmd = std::process::Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    cmd
}

pub fn xml_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

/// Extracts the Windows SID (`S-1-...`) from `whoami.exe /user /fo csv /nh` output.
/// Locale-independent because CSV values contain the raw SID regardless of OS display language.
pub fn parse_whoami_user_sid(csv_output: &str) -> Option<String> {
    for line in csv_output.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        // Format: "DOMAIN\User","S-1-5-21-..."
        let parts: Vec<&str> = trimmed.split(',').collect();
        if let Some(last) = parts.last() {
            let sid = last.trim().trim_matches('"').trim();
            if sid.starts_with("S-1-") && sid.len() >= 8 {
                return Some(sid.to_string());
            }
        }
    }
    None
}

/// Builds a canonical Windows Task Scheduler v1.2 XML definition for elevated sign-in launch.
pub fn build_logon_task_xml(user_id: &str, exe_path: &Path) -> String {
    let exe_str = xml_escape(&exe_path.to_string_lossy());
    let work_dir = exe_path
        .parent()
        .map(|p| xml_escape(&p.to_string_lossy()))
        .unwrap_or_default();
    let uid = xml_escape(user_id);

    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-16\"?>\r\n\
<Task version=\"1.2\" xmlns=\"http://schemas.microsoft.com/windows/2004/02/mit/task\">\r\n\
  <RegistrationInfo>\r\n\
    <Description>Launch Secure VPN automatically when signing in to Windows</Description>\r\n\
  </RegistrationInfo>\r\n\
  <Triggers>\r\n\
    <LogonTrigger>\r\n\
      <Enabled>true</Enabled>\r\n\
      <UserId>{uid}</UserId>\r\n\
      <Delay>PT3S</Delay>\r\n\
    </LogonTrigger>\r\n\
  </Triggers>\r\n\
  <Principals>\r\n\
    <Principal id=\"Author\">\r\n\
      <UserId>{uid}</UserId>\r\n\
      <LogonType>InteractiveToken</LogonType>\r\n\
      <RunLevel>HighestAvailable</RunLevel>\r\n\
    </Principal>\r\n\
  </Principals>\r\n\
  <Settings>\r\n\
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>\r\n\
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>\r\n\
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>\r\n\
    <AllowHardTerminate>false</AllowHardTerminate>\r\n\
    <StartWhenAvailable>true</StartWhenAvailable>\r\n\
    <RunOnlyIfNetworkAvailable>false</RunOnlyIfNetworkAvailable>\r\n\
    <AllowStartOnDemand>true</AllowStartOnDemand>\r\n\
    <Enabled>true</Enabled>\r\n\
    <Hidden>false</Hidden>\r\n\
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>\r\n\
    <Priority>7</Priority>\r\n\
  </Settings>\r\n\
  <Actions Context=\"Author\">\r\n\
    <Exec>\r\n\
      <Command>{exe_str}</Command>\r\n\
      <Arguments>--autostart</Arguments>\r\n\
      <WorkingDirectory>{work_dir}</WorkingDirectory>\r\n\
    </Exec>\r\n\
  </Actions>\r\n\
</Task>\r\n"
    )
}

pub fn encode_utf16le_with_bom(text: &str) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(2 + text.len() * 2);
    bytes.extend_from_slice(&[0xFF, 0xFE]);
    for unit in text.encode_utf16() {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    bytes
}

pub fn launched_via_autostart() -> bool {
    std::env::args().any(|a| a.eq_ignore_ascii_case("--autostart"))
}

fn current_user_identifier() -> Result<String, String> {
    let out = hidden_command("whoami")
        .args(["/user", "/fo", "csv", "/nh"])
        .output()
        .map_err(|e| format!("Failed to query current Windows user SID: {e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    if let Some(sid) = parse_whoami_user_sid(&stdout) {
        return Ok(sid);
    }
    // Fallback to DOMAIN\USER if whoami CSV parsing ever fails
    let user = std::env::var("USERNAME").map_err(|_| "Cannot determine current Windows user".to_string())?;
    let domain = std::env::var("USERDOMAIN").unwrap_or_default();
    if domain.is_empty() {
        Ok(user)
    } else {
        Ok(format!("{domain}\\{user}"))
    }
}

fn remove_legacy_run_key() {
    let _ = hidden_command("reg")
        .args([
            "delete",
            r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
            "/v",
            LEGACY_RUN_VALUE,
            "/f",
        ])
        .output();
}

pub fn is_autostart_enabled_sync() -> bool {
    #[cfg(windows)]
    {
        hidden_command("schtasks")
            .args(["/Query", "/TN", TASK_NAME])
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }
    #[cfg(not(windows))]
    {
        if let Ok(home) = std::env::var("HOME") {
            return std::path::PathBuf::from(home)
                .join(".config/autostart/secure-vpn.desktop")
                .is_file();
        }
        false
    }
}

pub fn set_autostart_sync(enabled: bool) -> Result<bool, String> {
    #[cfg(not(windows))]
    {
        let home = std::env::var("HOME").map_err(|_| "HOME not set".to_string())?;
        let dir = std::path::PathBuf::from(home).join(".config/autostart");
        let desktop_file = dir.join("secure-vpn.desktop");
        if !enabled {
            let _ = std::fs::remove_file(&desktop_file);
            return Ok(false);
        }
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let exe = std::env::current_exe().unwrap_or_else(|_| std::path::PathBuf::from("secure-vpn-desktop"));
        let entry = format!(
            "[Desktop Entry]\nType=Application\nName=Secure VPN\nExec=\"{}\" --autostart\nX-GNOME-Autostart-enabled=true\n",
            exe.display()
        );
        std::fs::write(&desktop_file, entry).map_err(|e| e.to_string())?;
        return Ok(true);
    }
    #[cfg(windows)]
    {
    // Always remove any legacy HKCU Run entry (blocked by UAC for requireAdministrator apps)
    remove_legacy_run_key();

    if !enabled {
        let out = hidden_command("schtasks")
            .args(["/Delete", "/TN", TASK_NAME, "/F"])
            .output()
            .map_err(|e| format!("Failed to remove Windows startup task: {e}"))?;
        if !out.status.success() && is_autostart_enabled_sync() {
            let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
            return Err(if stderr.is_empty() {
                "Could not remove Windows startup task (Administrator rights required)".into()
            } else {
                stderr
            });
        }
        return Ok(false);
    }

    let exe_path = std::env::current_exe()
        .map_err(|e| format!("Could not resolve Secure VPN executable path: {e}"))?;
    let user_id = current_user_identifier()?;
    let xml = build_logon_task_xml(&user_id, &exe_path);
    let xml_bytes = encode_utf16le_with_bom(&xml);

    let tmp_xml = std::env::temp_dir().join(format!("securevpn-autostart-{}.xml", std::process::id()));
    std::fs::write(&tmp_xml, xml_bytes)
        .map_err(|e| format!("Failed to write startup task XML: {e}"))?;

    let out = hidden_command("schtasks")
        .args(["/Create", "/TN", TASK_NAME, "/XML"])
        .arg(&tmp_xml)
        .arg("/F")
        .output();
    let _ = std::fs::remove_file(&tmp_xml);

    let out = out.map_err(|e| format!("Failed to invoke Windows Task Scheduler: {e}"))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
        let detail = if !stderr.is_empty() { stderr } else { stdout };
        return Err(if detail.is_empty() {
            "Could not register Windows startup task (run Secure VPN as Administrator)".into()
        } else {
            format!("Could not register Windows startup task: {detail}")
        });
    }

    if !is_autostart_enabled_sync() {
        return Err("Windows Task Scheduler did not confirm the startup task".into());
    }
    Ok(true)
    }
}

#[tauri::command]
pub async fn app_get_autostart() -> Result<Value, String> {
    let enabled = tokio::task::spawn_blocking(is_autostart_enabled_sync)
        .await
        .map_err(|e| e.to_string())?;
    Ok(json!({
        "enabled": enabled,
        "launchedAtBoot": launched_via_autostart()
    }))
}

#[tauri::command]
pub async fn app_set_autostart(enabled: bool) -> Result<Value, String> {
    let active = tokio::task::spawn_blocking(move || set_autostart_sync(enabled))
        .await
        .map_err(|e| e.to_string())??;
    Ok(json!({
        "enabled": active,
        "method": "task_scheduler"
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn parses_whoami_csv_sid_across_formats() {
        assert_eq!(
            parse_whoami_user_sid("\"desktop-7m3ou8o\\mohammadreza\",\"S-1-5-21-1551779250-1021296460-177958274-1001\"\r\n"),
            Some("S-1-5-21-1551779250-1021296460-177958274-1001".to_string())
        );
        assert_eq!(
            parse_whoami_user_sid("\"MicrosoftAccount\\user@example.com\",\"S-1-5-21-111-222-333-1002\""),
            Some("S-1-5-21-111-222-333-1002".to_string())
        );
        assert_eq!(parse_whoami_user_sid("invalid"), None);
    }

    #[cfg(windows)]
    #[test]
    fn builds_valid_xml_with_highest_run_level_no_battery_limits_and_xml_escaping() {
        let exe = PathBuf::from(r"C:\Program Files\Secure VPN & Co\secure-vpn.exe");
        let xml = build_logon_task_xml("S-1-5-21-12345-67890-1001", &exe);
        assert!(xml.contains("<LogonTrigger>"));
        assert!(xml.contains("<UserId>S-1-5-21-12345-67890-1001</UserId>"));
        assert!(xml.contains("<RunLevel>HighestAvailable</RunLevel>"));
        assert!(xml.contains("<LogonType>InteractiveToken</LogonType>"));
        assert!(xml.contains("<DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>"));
        assert!(xml.contains("<StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>"));
        assert!(xml.contains("<ExecutionTimeLimit>PT0S</ExecutionTimeLimit>"));
        assert!(xml.contains("<Command>C:\\Program Files\\Secure VPN &amp; Co\\secure-vpn.exe</Command>"));
        assert!(xml.contains("<WorkingDirectory>C:\\Program Files\\Secure VPN &amp; Co</WorkingDirectory>"));
        assert!(xml.contains("<Arguments>--autostart</Arguments>"));
    }

    #[test]
    fn encodes_utf16le_with_bom_for_schtasks() {
        let encoded = encode_utf16le_with_bom("<?xml");
        assert_eq!(&encoded[..2], &[0xFF, 0xFE]);
        assert_eq!(&encoded[2..6], &[b'<', 0, b'?', 0]);
    }
}
