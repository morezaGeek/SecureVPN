use serde_json::Value;
#[cfg(windows)]
use std::os::windows::process::CommandExt;
#[cfg(windows)]
use std::process::Command;

pub const IKEV2_CONNECTION_NAME: &str = "SecureVPN-IKEv2";
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ikev2Config {
    pub server_address: String,
    pub username: String,
    pub password: String,
    pub auth_type: String,
    pub remote_id: String,
    pub split_tunneling: bool,
}

impl Ikev2Config {
    pub fn from_profile(profile: &Value) -> Result<Self, String> {
        let server_address = profile
            .get("serverAddress")
            .and_then(Value::as_str)
            .map(str::trim)
            .unwrap_or("")
            .to_string();
        if server_address.is_empty()
            || !server_address
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':' | '[' | ']'))
        {
            return Err("Invalid IKEv2 server address".into());
        }

        let auth_type = profile
            .get("ikev2AuthType")
            .and_then(Value::as_str)
            .map(|s| s.trim().to_ascii_lowercase())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "eap".into());

        if auth_type == "psk" {
            return Err(
                "Windows native RAS IKEv2 requires EAP-MSCHAPv2 (Username & Password). Pre-Shared Key (PSK) is supported on Android 11+."
                    .into(),
            );
        }

        let username = profile
            .get("username")
            .and_then(Value::as_str)
            .map(str::trim)
            .unwrap_or("")
            .to_string();
        let password = profile
            .get("password")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();

        if username.is_empty() || password.is_empty() {
            return Err("IKEv2 requires both Username and Password (EAP-MSCHAPv2)".into());
        }
        if username.chars().any(|c| c.is_control()) || password.chars().any(|c| c.is_control()) {
            return Err("IKEv2 credentials must not contain control characters".into());
        }

        let remote_id = profile
            .get("ikev2RemoteId")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(&server_address)
            .to_string();

        let split_tunneling = profile
            .get("bypassPrivateIps")
            .and_then(Value::as_bool)
            .unwrap_or(false);

        Ok(Self {
            server_address,
            username,
            password,
            auth_type,
            remote_id,
            split_tunneling,
        })
    }
}

fn ps_single_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

pub fn build_provision_script(cfg: &Ikev2Config) -> String {
    let name_q = ps_single_quote(IKEV2_CONNECTION_NAME);
    let server_q = ps_single_quote(&cfg.server_address);
    let split_flag = if cfg.split_tunneling { " -SplitTunneling" } else { "" };
    format!(
        "$ErrorActionPreference = 'Stop'; \
Remove-VpnConnection -Name {name_q} -Force -ErrorAction SilentlyContinue; \
Add-VpnConnection -Name {name_q} -ServerAddress {server_q} -TunnelType Ikev2 -EncryptionLevel Required -AuthenticationMethod Eap{split_flag} -Force; \
Set-VpnConnectionIPsecConfiguration -ConnectionName {name_q} -AuthenticationTransformConstants SHA256128 -CipherTransformConstants AES256 -EncryptionMethod AES256 -IntegrityCheckMethod SHA256 -DHGroup Group14 -PfsGroup PFS2048 -Force"
    )
}

#[cfg(windows)]
pub async fn connect_ikev2(cfg: &Ikev2Config) -> Result<String, String> {
    let script = build_provision_script(cfg);
    let prov = tokio::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", &script])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .await
        .map_err(|e| format!("Failed to provision Windows IKEv2 connection: {}", e))?;

    if !prov.status.success() {
        let stderr = String::from_utf8_lossy(&prov.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&prov.stdout).trim().to_string();
        return Err(format!(
            "IKEv2 setup failed: {}",
            if !stderr.is_empty() { stderr } else { stdout }
        ));
    }

    let dial = tokio::process::Command::new("rasdial.exe")
        .args([IKEV2_CONNECTION_NAME, &cfg.username, &cfg.password])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .await
        .map_err(|e| format!("Failed to invoke Windows rasdial for IKEv2: {}", e))?;

    if !dial.status.success() {
        disconnect_ikev2_sync();
        let stderr = String::from_utf8_lossy(&dial.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&dial.stdout).trim().to_string();
        let detail = if !stderr.is_empty() { stderr } else { stdout };
        return Err(format!("IKEv2 authentication/connection failed: {}", detail));
    }

    Ok(query_ikev2_private_ip().await.unwrap_or_else(|| "IKEv2 Connected".into()))
}

#[cfg(not(windows))]
pub async fn connect_ikev2(cfg: &Ikev2Config) -> Result<String, String> {
    let server = cfg.server_address.clone();
    let user = cfg.username.clone();
    let pass = cfg.password.clone();
    let remote_id = cfg.remote_id.clone();
    tokio::task::spawn_blocking(move || {
        securevpn_core::linux_net::start_linux_ikev2(&server, &user, &pass, Some(&remote_id))
    })
    .await
    .map_err(|e| format!("Linux IKEv2 task failed: {e}"))?
}

#[cfg(windows)]
pub async fn query_ikev2_private_ip() -> Option<String> {
    let name_q = ps_single_quote(IKEV2_CONNECTION_NAME);
    let cmd = format!(
        "(Get-NetIPAddress -InterfaceAlias {name_q} -AddressFamily IPv4 -ErrorAction SilentlyContinue | Select-Object -First 1 -ExpandProperty IPAddress)"
    );
    let out = tokio::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", &cmd])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .await
        .ok()?;
    let ip = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if ip.is_empty() { None } else { Some(ip) }
}

#[cfg(not(windows))]
pub async fn query_ikev2_private_ip() -> Option<String> {
    None
}

#[cfg(windows)]
pub async fn query_ikev2_stats() -> Option<(bool, u64, u64)> {
    let name_q = ps_single_quote(IKEV2_CONNECTION_NAME);
    let cmd = format!(
        "$c = Get-VpnConnection -Name {name_q} -ErrorAction SilentlyContinue; \
if (-not $c -or $c.ConnectionStatus -ne 'Connected') {{ 'OFF' }} else {{ \
$s = Get-NetAdapterStatistics -Name {name_q} -ErrorAction SilentlyContinue; \
if ($s) {{ \"ON|$($s.ReceivedBytes)|$($s.SentBytes)\" }} else {{ 'ON|0|0' }} }}"
    );
    let out = tokio::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", &cmd])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .await
        .ok()?;
    let line = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if line == "OFF" || line.is_empty() {
        return Some((false, 0, 0));
    }
    let parts: Vec<&str> = line.split('|').collect();
    if parts.first() == Some(&"ON") {
        let rx = parts.get(1).and_then(|s| s.parse::<u64>().ok()).unwrap_or(0);
        let tx = parts.get(2).and_then(|s| s.parse::<u64>().ok()).unwrap_or(0);
        return Some((true, rx, tx));
    }
    None
}

#[cfg(not(windows))]
pub async fn query_ikev2_stats() -> Option<(bool, u64, u64)> {
    Some((true, 0, 0))
}

#[cfg(windows)]
pub fn disconnect_ikev2_sync() {
    let _ = Command::new("rasdial.exe")
        .args([IKEV2_CONNECTION_NAME, "/DISCONNECT"])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    let name_q = ps_single_quote(IKEV2_CONNECTION_NAME);
    let cleanup = format!("Remove-VpnConnection -Name {name_q} -Force -ErrorAction SilentlyContinue");
    let _ = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", &cleanup])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
}

#[cfg(not(windows))]
pub fn disconnect_ikev2_sync() {
    securevpn_core::linux_net::stop_linux_ikev2();
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn validates_ikev2_profile_and_builds_safe_modern_ipsec_script() {
        let valid = json!({
            "protocol": "ikev2",
            "serverAddress": "vpn.example.com",
            "username": "alice",
            "password": "s'ecret",
            "ikev2AuthType": "eap",
            "bypassPrivateIps": true
        });
        let cfg = Ikev2Config::from_profile(&valid).unwrap();
        assert_eq!(cfg.server_address, "vpn.example.com");
        assert!(cfg.split_tunneling);
        let script = build_provision_script(&cfg);
        assert!(script.contains("-TunnelType Ikev2"));
        assert!(script.contains("-AuthenticationMethod Eap"));
        assert!(script.contains("-SplitTunneling"));
        assert!(script.contains("AES256"));
        assert!(script.contains("DHGroup Group14"));

        // Injection in serverAddress must be rejected
        let bad_host = json!({
            "serverAddress": "vpn.example.com; calc.exe",
            "username": "a",
            "password": "b"
        });
        assert!(Ikev2Config::from_profile(&bad_host).is_err());

        // PSK on Windows reports clear platform message
        let psk = json!({
            "serverAddress": "vpn.example.com",
            "username": "a",
            "password": "b",
            "ikev2AuthType": "psk"
        });
        assert!(Ikev2Config::from_profile(&psk).unwrap_err().contains("Android 11+"));
    }
}
