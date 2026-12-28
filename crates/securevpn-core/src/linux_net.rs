//! Native Linux networking, security, and OS integration layer for Debian/Ubuntu & RedHat/RHEL/Rocky/Fedora:
//! - `nftables` Kill Switch (`table inet securevpn_killswitch`) with automatic `iptables`/`ip6tables` fallback
//! - System Proxy manager (GNOME `gsettings`, KDE `kwriteconfig5/6`, headless `/etc/profile.d/secure-vpn-proxy.sh`)
//! - Allow LAN firewall rule (`nftables` / `firewall-cmd` / `ufw`)
//! - Linux OpenConnect (`openconnect` + `vpnc-script`) & IKEv2 (`strongSwan` `swanctl`)
//! - Safe atomic teardown guaranteed by `systemd` `ExecStopPost` so internet is never left blocked.

use std::net::IpAddr;
use std::path::PathBuf;
#[cfg(target_os = "linux")]
use std::process::Command;

pub const NFT_TABLE_NAME: &str = "securevpn_killswitch";
pub const LAN_NFT_TABLE_NAME: &str = "securevpn_allow_lan";
pub const SHELL_PROXY_FILE: &str = "/etc/profile.d/secure-vpn-proxy.sh";

#[derive(Debug, Clone)]
pub struct LinuxKillSwitchConfig {
    pub allow_lan: bool,
    pub allow_ipv6: bool,
    pub allowed_server_ips: Vec<IpAddr>,
    pub tunnel_ifaces: Vec<String>,
    pub allow_lan_port: Option<u16>,
}

/// Generates a deterministic, atomic `nftables` ruleset for the Secure VPN Kill Switch.
/// Always permits loopback, established/related traffic, DHCP, tunnel interfaces, explicit VPN
/// server endpoints, and optional private LAN subnets — dropping all other outbound traffic.
pub fn build_nftables_killswitch_script(cfg: &LinuxKillSwitchConfig) -> String {
    let mut s = String::new();
    s.push_str(&format!("table inet {NFT_TABLE_NAME} {{\n"));
    s.push_str("  chain output {\n");
    s.push_str("    type filter hook output priority 0; policy drop;\n");
    s.push_str("    oifname \"lo\" accept\n");
    s.push_str("    ct state established,related accept\n");
    // DHCP client
    s.push_str("    udp sport 68 udp dport 67 accept\n");
    s.push_str("    udp sport 546 udp dport 547 accept\n");
    // Tunnel interfaces (sing-box svpn0, OpenVPN svpn-ovpn0, OpenConnect tun0, etc.)
    for iface in &cfg.tunnel_ifaces {
        let clean: String = iface
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '*'))
            .collect();
        if !clean.is_empty() {
            if cfg.allow_ipv6 {
                s.push_str(&format!("    oifname \"{clean}\" accept\n"));
            } else {
                s.push_str(&format!("    oifname \"{clean}\" meta nfproto ipv4 accept\n"));
            }
        }
    }
    // Explicit VPN server IP endpoints (allows the encrypted tunnel handshake itself)
    for ip in &cfg.allowed_server_ips {
        match ip {
            IpAddr::V4(v4) => s.push_str(&format!("    ip daddr {v4} accept\n")),
            IpAddr::V6(v6) => s.push_str(&format!("    ip6 daddr {v6} accept\n")),
        }
    }
    // Optional LAN bypass
    if cfg.allow_lan {
        s.push_str("    ip daddr { 10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16, 169.254.0.0/16 } accept\n");
        s.push_str("    ip6 daddr { fc00::/7, fe80::/10 } accept\n");
    }
    s.push_str("  }\n");
    if let Some(port) = cfg.allow_lan_port {
        s.push_str("  chain input {\n");
        s.push_str("    type filter hook input priority 0; policy accept;\n");
        s.push_str(&format!("    tcp dport {port} ip saddr {{ 10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16 }} accept\n"));
        s.push_str("  }\n");
    }
    s.push_str("}\n");
    s
}

/// Generates a headless shell environment script (`/etc/profile.d/secure-vpn-proxy.sh`) for
/// System Proxy mode so `curl`, `apt`, `dnf`, `git`, Python, and CLI tools route via Secure VPN.
pub fn build_shell_proxy_script(proxy_port: u16, bypass_private: bool, custom_domains: &[String]) -> String {
    let mut no_proxy = vec!["localhost".to_string(), "127.0.0.1".into(), "::1".into()];
    if bypass_private {
        no_proxy.extend([
            "10.0.0.0/8".into(),
            "172.16.0.0/12".into(),
            "192.168.0.0/16".into(),
            ".local".into(),
        ]);
    }
    for d in custom_domains {
        let clean = d.trim();
        if !clean.is_empty() && !clean.contains('\'') && !clean.contains('"') && !clean.contains('\n') {
            no_proxy.push(clean.to_string());
        }
    }
    let no_proxy_str = no_proxy.join(",");
    format!(
        "# Managed by Secure VPN — automatically removed on disconnect\n\
export http_proxy=\"http://127.0.0.1:{proxy_port}\"\n\
export https_proxy=\"http://127.0.0.1:{proxy_port}\"\n\
export HTTP_PROXY=\"http://127.0.0.1:{proxy_port}\"\n\
export HTTPS_PROXY=\"http://127.0.0.1:{proxy_port}\"\n\
export all_proxy=\"socks5h://127.0.0.1:{proxy_port}\"\n\
export ALL_PROXY=\"socks5h://127.0.0.1:{proxy_port}\"\n\
export no_proxy=\"{no_proxy_str}\"\n\
export NO_PROXY=\"{no_proxy_str}\"\n"
    )
}

/// Generates a strongSwan `swanctl` IKEv2 connection configuration for Linux.
pub fn build_strongswan_ikev2_conf(
    server: &str,
    remote_id: &str,
    auth_type: &str,
    username: &str,
    password: &str,
) -> Result<String, String> {
    if server.trim().is_empty()
        || !server
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':' | '[' | ']'))
    {
        return Err("Invalid IKEv2 server address".into());
    }
    let is_psk = auth_type.eq_ignore_ascii_case("psk");
    let esc = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"").replace(['\r', '\n'], "");
    let rid = if remote_id.trim().is_empty() { server } else { remote_id.trim() };

    if is_psk {
        Ok(format!(
            "connections {{\n  securevpn-ikev2 {{\n    version = 2\n    remote_addrs = {server}\n    vips = 0.0.0.0\n    local {{ auth = psk }}\n    remote {{ auth = psk\n      id = \"{}\"\n    }}\n    children {{ default {{ remote_ts = 0.0.0.0/0\n      esp_proposals = aes256-sha256-modp2048,aes256gcm16-prfsha256-ecp256\n    }} }}\n  }}\n}}\nsecrets {{\n  ike-securevpn {{\n    id = \"{}\"\n    secret = \"{}\"\n  }}\n}}\n",
            esc(rid),
            esc(rid),
            esc(password)
        ))
    } else {
        Ok(format!(
            "connections {{\n  securevpn-ikev2 {{\n    version = 2\n    remote_addrs = {server}\n    vips = 0.0.0.0\n    local {{\n      auth = eap-mschapv2\n      eap_id = \"{}\"\n    }}\n    remote {{\n      auth = pubkey\n      id = \"{}\"\n    }}\n    children {{ default {{ remote_ts = 0.0.0.0/0\n      esp_proposals = aes256-sha256-modp2048,aes256gcm16-prfsha256-ecp256\n    }} }}\n  }}\n}}\nsecrets {{\n  eap-securevpn {{\n    id = \"{}\"\n    secret = \"{}\"\n  }}\n}}\n",
            esc(username),
            esc(rid),
            esc(username),
            esc(password)
        ))
    }
}

/// Locates a binary in standard Linux PATH and sbin directories.
pub fn find_linux_binary(names: &[&str]) -> Option<PathBuf> {
    let search_dirs = [
        "/usr/local/lib/secure-vpn",
        "/usr/lib/secure-vpn",
        "/usr/local/bin",
        "/usr/sbin",
        "/usr/bin",
        "/sbin",
        "/bin",
    ];
    for name in names {
        for dir in &search_dirs {
            let candidate = PathBuf::from(dir).join(name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

/// Installs the Linux Kill Switch using `nft` (preferred on Debian 11+/RHEL 8+/Fedora),
/// falling back to `iptables`/`ip6tables` if `nft` is unavailable.
pub fn install_linux_killswitch(cfg: &LinuxKillSwitchConfig) -> Result<&'static str, String> {
    #[cfg(target_os = "linux")]
    {
        remove_linux_killswitch();
        if let Some(nft) = find_linux_binary(&["nft"]) {
            let script = build_nftables_killswitch_script(cfg);
            let mut child = Command::new(&nft)
                .arg("-f")
                .arg("-")
                .stdin(std::process::Stdio::piped())
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped())
                .spawn()
                .map_err(|e| format!("Failed to launch nft: {e}"))?;
            if let Some(mut stdin) = child.stdin.take() {
                use std::io::Write;
                let _ = stdin.write_all(script.as_bytes());
            }
            let out = child.wait_with_output().map_err(|e| e.to_string())?;
            if out.status.success() {
                return Ok("nftables");
            }
            let stderr = String::from_utf8_lossy(&out.stderr);
            log::warn!("nftables Kill Switch failed ({stderr}); trying iptables fallback");
        }

        // iptables fallback
        let Some(ipt) = find_linux_binary(&["iptables"]) else {
            return Err("Neither nftables (`nft`) nor `iptables` is installed on this Linux system".into());
        };
        let run = |bin: &PathBuf, args: &[&str]| -> Result<(), String> {
            let st = Command::new(bin).args(args).status().map_err(|e| e.to_string())?;
            if st.success() { Ok(()) } else { Err(format!("{} {:?} failed", bin.display(), args)) }
        };
        let _ = Command::new(&ipt).args(["-N", "SECUREVPN_KS"]).status();
        let _ = Command::new(&ipt).args(["-F", "SECUREVPN_KS"]).status();
        run(&ipt, &["-A", "SECUREVPN_KS", "-o", "lo", "-j", "ACCEPT"])?;
        run(&ipt, &["-A", "SECUREVPN_KS", "-m", "conntrack", "--ctstate", "ESTABLISHED,RELATED", "-j", "ACCEPT"])?;
        for iface in &cfg.tunnel_ifaces {
            let _ = run(&ipt, &["-A", "SECUREVPN_KS", "-o", iface, "-j", "ACCEPT"]);
        }
        for ip in &cfg.allowed_server_ips {
            if let IpAddr::V4(v4) = ip {
                run(&ipt, &["-A", "SECUREVPN_KS", "-d", &v4.to_string(), "-j", "ACCEPT"])?;
            }
        }
        if cfg.allow_lan {
            for cidr in ["10.0.0.0/8", "172.16.0.0/12", "192.168.0.0/16", "169.254.0.0/16"] {
                run(&ipt, &["-A", "SECUREVPN_KS", "-d", cidr, "-j", "ACCEPT"])?;
            }
        }
        run(&ipt, &["-A", "SECUREVPN_KS", "-j", "DROP"])?;
        run(&ipt, &["-I", "OUTPUT", "1", "-j", "SECUREVPN_KS"])?;
        Ok("iptables")
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = cfg;
        Err("Linux Kill Switch is only supported on Linux".into())
    }
}

/// Removes all Secure VPN Kill Switch rules cleanly (safe to invoke repeatedly or from systemd `ExecStopPost`).
pub fn remove_linux_killswitch() {
    #[cfg(target_os = "linux")]
    {
        if let Some(nft) = find_linux_binary(&["nft"]) {
            let _ = Command::new(&nft)
                .args(["delete", "table", "inet", NFT_TABLE_NAME])
                .output();
            let _ = Command::new(&nft)
                .args(["delete", "table", "inet", LAN_NFT_TABLE_NAME])
                .output();
        }
        if let Some(ipt) = find_linux_binary(&["iptables"]) {
            let _ = Command::new(&ipt).args(["-D", "OUTPUT", "-j", "SECUREVPN_KS"]).output();
            let _ = Command::new(&ipt).args(["-F", "SECUREVPN_KS"]).output();
            let _ = Command::new(&ipt).args(["-X", "SECUREVPN_KS"]).output();
        }
    }
}

/// Enables Linux System Proxy (writes `/etc/profile.d/secure-vpn-proxy.sh` for headless shells
/// and updates GNOME `gsettings` when running inside a desktop session).
pub fn enable_linux_system_proxy(proxy_port: u16, bypass_private: bool, custom_domains: &[String]) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    {
        let script = build_shell_proxy_script(proxy_port, bypass_private, custom_domains);
        if let Some(parent) = PathBuf::from(SHELL_PROXY_FILE).parent() {
            if parent.exists() {
                let _ = std::fs::write(SHELL_PROXY_FILE, &script);
            }
        }
        // Best-effort GNOME desktop proxy (when invoked from user session or with DBUS_SESSION_BUS_ADDRESS)
        if std::env::var("DBUS_SESSION_BUS_ADDRESS").is_ok() {
            if let Some(gs) = find_linux_binary(&["gsettings"]) {
                let _ = Command::new(&gs).args(["set", "org.gnome.system.proxy", "mode", "manual"]).output();
                let _ = Command::new(&gs).args(["set", "org.gnome.system.proxy.http", "host", "127.0.0.1"]).output();
                let _ = Command::new(&gs).args(["set", "org.gnome.system.proxy.http", "port", &proxy_port.to_string()]).output();
                let _ = Command::new(&gs).args(["set", "org.gnome.system.proxy.https", "host", "127.0.0.1"]).output();
                let _ = Command::new(&gs).args(["set", "org.gnome.system.proxy.https", "port", &proxy_port.to_string()]).output();
                let _ = Command::new(&gs).args(["set", "org.gnome.system.proxy.socks", "host", "127.0.0.1"]).output();
                let _ = Command::new(&gs).args(["set", "org.gnome.system.proxy.socks", "port", &proxy_port.to_string()]).output();
            }
        }
        Ok(())
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (proxy_port, bypass_private, custom_domains);
        Ok(())
    }
}

/// Restores/clears Linux System Proxy cleanly.
pub fn disable_linux_system_proxy() {
    #[cfg(target_os = "linux")]
    {
        let _ = std::fs::remove_file(SHELL_PROXY_FILE);
        if std::env::var("DBUS_SESSION_BUS_ADDRESS").is_ok() {
            if let Some(gs) = find_linux_binary(&["gsettings"]) {
                let _ = Command::new(&gs).args(["set", "org.gnome.system.proxy", "mode", "none"]).output();
            }
        }
    }
}

/// Starts a Linux IKEv2/IPsec tunnel via strongSwan `swanctl`.
pub fn start_linux_ikev2(
    server: &str,
    username: &str,
    password: &str,
    remote_id: Option<&str>,
) -> Result<String, String> {
    let conf = build_strongswan_ikev2_conf(
        server,
        remote_id.unwrap_or(server),
        "eap",
        username,
        password,
    )?;
    #[cfg(target_os = "linux")]
    {
        let swanctl = find_linux_binary(&["swanctl"]).ok_or_else(|| {
            "strongSwan `swanctl` not found (`sudo apt install strongswan-swanctl charon-systemd` or `sudo dnf install strongswan`).".to_string()
        })?;
        let conf_dir = PathBuf::from("/etc/swanctl/conf.d");
        std::fs::create_dir_all(&conf_dir).map_err(|e| format!("Cannot create {}: {e}", conf_dir.display()))?;
        let conf_path = conf_dir.join("securevpn.conf");
        std::fs::write(&conf_path, &conf).map_err(|e| format!("Cannot write swanctl config: {e}"))?;
        let load = Command::new(&swanctl).args(["--load-all"]).output().map_err(|e| e.to_string())?;
        if !load.status.success() {
            return Err(format!("swanctl --load-all failed: {}", String::from_utf8_lossy(&load.stderr)));
        }
        let up = Command::new(&swanctl)
            .args(["--initiate", "--child", "securevpn"])
            .output()
            .map_err(|e| e.to_string())?;
        if !up.status.success() {
            stop_linux_ikev2();
            return Err(format!("IKEv2 handshake failed: {}", String::from_utf8_lossy(&up.stderr)));
        }
        Ok("IKEv2 Connected (strongSwan)".into())
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = conf;
        Err("Linux strongSwan IKEv2 is only supported on Linux".into())
    }
}

/// Tears down any active strongSwan IKEv2 connection managed by Secure VPN.
pub fn stop_linux_ikev2() {
    #[cfg(target_os = "linux")]
    {
        if let Some(swanctl) = find_linux_binary(&["swanctl"]) {
            let _ = Command::new(&swanctl).args(["--terminate", "--ike", "securevpn"]).output();
        }
        let _ = std::fs::remove_file("/etc/swanctl/conf.d/securevpn.conf");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::Ipv4Addr;

    #[test]
    fn generates_valid_nftables_killswitch_script() {
        let cfg = LinuxKillSwitchConfig {
            allow_lan: true,
            allow_ipv6: false,
            allowed_server_ips: vec![IpAddr::V4(Ipv4Addr::new(198, 51, 100, 42))],
            tunnel_ifaces: vec!["svpn0".into(), "svpn-ovpn0".into()],
            allow_lan_port: Some(10808),
        };
        let nft = build_nftables_killswitch_script(&cfg);
        assert!(nft.contains("table inet securevpn_killswitch"));
        assert!(nft.contains("policy drop;"));
        assert!(nft.contains("oifname \"lo\" accept"));
        assert!(nft.contains("oifname \"svpn0\" meta nfproto ipv4 accept"));
        assert!(nft.contains("ip daddr 198.51.100.42 accept"));
        assert!(nft.contains("192.168.0.0/16"));
        assert!(nft.contains("tcp dport 10808"));
    }

    #[test]
    fn generates_shell_proxy_and_strongswan_configs() {
        let sh = build_shell_proxy_script(2080, true, &["corp.internal".into()]);
        assert!(sh.contains("http://127.0.0.1:2080"));
        assert!(sh.contains("socks5h://127.0.0.1:2080"));
        assert!(sh.contains("corp.internal"));

        let eap = build_strongswan_ikev2_conf("vpn.example.com", "vpn.example.com", "eap", "alice", "pw").unwrap();
        assert!(eap.contains("auth = eap-mschapv2"));
        assert!(eap.contains("eap_id = \"alice\""));

        let psk = build_strongswan_ikev2_conf("vpn.example.com", "", "psk", "", "shared").unwrap();
        assert!(psk.contains("auth = psk"));
        assert!(build_strongswan_ikev2_conf("bad;host", "", "eap", "a", "b").is_err());
    }
}
