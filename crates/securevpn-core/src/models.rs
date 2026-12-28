//! Shared domain models matching `windows-app-tauri/src/types/index.ts` JSON schema 1:1.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::openvpn::OpenVpnConfig;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum VpnProtocol {
    OpenConnect,
    OpenVpn,
    Ikev2,
    Vless,
    Vmess,
    Trojan,
    Shadowsocks,
    Hysteria2,
    Tuic,
    AnyTls,
    WireGuard,
}

impl VpnProtocol {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::OpenConnect => "openconnect",
            Self::OpenVpn => "openvpn",
            Self::Ikev2 => "ikev2",
            Self::Vless => "vless",
            Self::Vmess => "vmess",
            Self::Trojan => "trojan",
            Self::Shadowsocks => "shadowsocks",
            Self::Hysteria2 => "hysteria2",
            Self::Tuic => "tuic",
            Self::AnyTls => "anytls",
            Self::WireGuard => "wireguard",
        }
    }

    pub fn is_singbox(&self) -> bool {
        matches!(
            self,
            Self::Vless
                | Self::Vmess
                | Self::Trojan
                | Self::Shadowsocks
                | Self::Hysteria2
                | Self::Tuic
                | Self::AnyTls
                | Self::WireGuard
        )
    }

    pub fn supports_xray(&self) -> bool {
        matches!(
            self,
            Self::Vless | Self::Vmess | Self::Trojan | Self::Shadowsocks | Self::WireGuard
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SingboxProfile {
    #[serde(default)]
    pub uuid: String,
    #[serde(default)]
    pub address: String,
    #[serde(default)]
    pub port: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub encryption: Option<String>,
    #[serde(default = "default_tcp")]
    pub transport: String,
    #[serde(default = "default_none")]
    pub security: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tun_stack: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ech: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sni: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fingerprint: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alpn: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow_insecure: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub service_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extra: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hysteria_obfs: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hysteria_obfs_password: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hysteria_obfs_min_packet_size: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hysteria_obfs_max_packet_size: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hysteria_mport: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hysteria_pin_sha256: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tuic_password: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub congestion_control: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub udp_relay_mode: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zero_rtt_handshake: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heartbeat: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub idle_session_check_interval: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub idle_session_timeout: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_idle_session: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wg_private_key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wg_public_key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wg_preshared_key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wg_address: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wg_mtu: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wg_reserved: Option<Vec<u8>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wg_keepalive: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub public_key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub short_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spider_x: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flow: Option<String>,
}

fn default_tcp() -> String {
    "tcp".into()
}
fn default_none() -> String {
    "none".into()
}
fn default_password_auth() -> String {
    "password".into()
}
fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VpnProfile {
    pub id: String,
    pub name: String,
    pub server_address: String,
    pub protocol: VpnProtocol,
    pub port: u16,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub password: String,
    #[serde(default = "default_password_auth")]
    pub auth_type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subscription_id: Option<String>,
    #[serde(default = "default_true")]
    pub skip_certificate_verification: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub open_connect_group: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub open_connect_group_label: Option<String>,
    #[serde(default)]
    pub disable_dtls: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mtu: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dtls_ciphers: Option<String>,
    #[serde(default = "default_true")]
    pub prefer_wintun: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ikev2_auth_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ikev2_remote_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub openvpn_config: Option<OpenVpnConfig>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub singbox_config: Option<SingboxProfile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub xhttp_mode_override: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    #[serde(default)]
    pub is_default: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_connected: Option<u64>,
    #[serde(default)]
    pub created_at: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ping: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ping_mode: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub real_delay: Option<i64>,
}

impl VpnProfile {
    pub fn new(name: String, protocol: VpnProtocol, server_address: String, port: u16) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name,
            server_address,
            protocol,
            port,
            username: String::new(),
            password: String::new(),
            auth_type: "password".into(),
            subscription_id: None,
            skip_certificate_verification: true,
            open_connect_group: None,
            open_connect_group_label: None,
            disable_dtls: false,
            mtu: None,
            dtls_ciphers: None,
            prefer_wintun: true,
            ikev2_auth_type: None,
            ikev2_remote_id: None,
            openvpn_config: None,
            singbox_config: None,
            xhttp_mode_override: None,
            country_code: None,
            is_default: false,
            last_connected: None,
            created_at: chrono::Utc::now().timestamp_millis() as u64,
            ping: None,
            ping_mode: None,
            real_delay: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VpnSubscription {
    pub id: String,
    pub name: String,
    pub url: String,
    #[serde(default)]
    pub upload: u64,
    #[serde(default)]
    pub download: u64,
    #[serde(default)]
    pub total: u64,
    #[serde(default)]
    pub expire: u64,
    #[serde(default)]
    pub last_updated: u64,
    #[serde(default)]
    pub created_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    #[serde(default)]
    pub start_on_boot: bool,
    #[serde(default)]
    pub auto_connect: bool,
    #[serde(default)]
    pub auto_failover: bool,
    #[serde(default)]
    pub tls_fragment: bool,
    #[serde(default = "default_frag_packets")]
    pub tls_fragment_packets: String,
    #[serde(default = "default_frag_len")]
    pub tls_fragment_length: String,
    #[serde(default = "default_frag_interval")]
    pub tls_fragment_interval: String,
    #[serde(default = "default_frag_fallback")]
    pub tls_fragment_fallback_delay: String,
    #[serde(default)]
    pub tls_record_fragment: bool,
    #[serde(default)]
    pub chain_proxy_profile_id: String,
    #[serde(default)]
    pub minimize_to_tray_only: bool,
    #[serde(default = "default_true")]
    pub tcp_no_delay: bool,
    #[serde(default = "default_mtu")]
    pub mtu_size: u32,
    #[serde(default = "default_tun_stack")]
    pub tun_stack: String,
    #[serde(default = "default_true")]
    pub bypass_private_ips: bool,
    #[serde(default = "default_true")]
    pub bypass_iran_routes: bool,
    #[serde(default)]
    pub block_ads: bool,
    #[serde(default)]
    pub block_malware: bool,
    #[serde(default)]
    pub kill_switch: bool,
    #[serde(default)]
    pub allow_lan: bool,
    #[serde(default = "default_lan_port")]
    pub lan_proxy_port: u16,
    #[serde(default = "default_split_off")]
    pub split_tunnel_mode: String,
    #[serde(default)]
    pub split_tunnel_apps: Vec<String>,
    #[serde(default)]
    pub bypass_domains: Vec<String>,
    #[serde(default)]
    pub bypass_ips: Vec<String>,
    #[serde(default = "default_dns_url")]
    pub tunnel_dns_url: String,
    #[serde(default)]
    pub tunnel_dns_fake_ip: bool,
    #[serde(default)]
    pub prefer_ipv6: bool,
    #[serde(default)]
    pub open_connect_server_dns: bool,
    #[serde(default = "default_true")]
    pub force_xhttp_stream_up: bool,
    #[serde(default = "default_core_auto")]
    pub vpn_core: String,
    #[serde(default = "default_mode_vpn")]
    pub connection_mode: String,
    #[serde(default)]
    pub selected_profile_id: Option<String>,
}

fn default_frag_packets() -> String { "tlshello".into() }
fn default_frag_len() -> String { "10-50".into() }
fn default_frag_interval() -> String { "10-20".into() }
fn default_frag_fallback() -> String { "500ms".into() }
fn default_mtu() -> u32 { 1400 }
fn default_tun_stack() -> String { "system".into() }
fn default_lan_port() -> u16 { 10808 }
fn default_split_off() -> String { "off".into() }
fn default_dns_url() -> String { "https://8.8.8.8/dns-query".into() }
fn default_core_auto() -> String { "auto".into() }
fn default_mode_vpn() -> String { "vpn".into() }

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            start_on_boot: false,
            auto_connect: false,
            auto_failover: false,
            tls_fragment: false,
            tls_fragment_packets: default_frag_packets(),
            tls_fragment_length: default_frag_len(),
            tls_fragment_interval: default_frag_interval(),
            tls_fragment_fallback_delay: default_frag_fallback(),
            tls_record_fragment: false,
            chain_proxy_profile_id: String::new(),
            minimize_to_tray_only: false,
            tcp_no_delay: true,
            mtu_size: default_mtu(),
            tun_stack: default_tun_stack(),
            bypass_private_ips: true,
            bypass_iran_routes: true,
            block_ads: false,
            block_malware: false,
            kill_switch: false,
            allow_lan: false,
            lan_proxy_port: default_lan_port(),
            split_tunnel_mode: default_split_off(),
            split_tunnel_apps: Vec::new(),
            bypass_domains: Vec::new(),
            bypass_ips: Vec::new(),
            tunnel_dns_url: default_dns_url(),
            tunnel_dns_fake_ip: false,
            prefer_ipv6: false,
            open_connect_server_dns: false,
            force_xhttp_stream_up: true,
            vpn_core: default_core_auto(),
            connection_mode: default_mode_vpn(),
            selected_profile_id: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct VpnStats {
    pub upload_speed: u64,
    pub download_speed: u64,
    pub total_uploaded: u64,
    pub total_downloaded: u64,
    pub connected_time: u64,
    pub private_ip: String,
    pub public_ip: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_name: Option<String>,
    pub mtu: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transport_protocol: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_core: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_mode: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VpnState {
    pub status: String,
    pub profile: Option<Value>,
    pub stats: VpnStats,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_message: Option<String>,
}

impl Default for VpnState {
    fn default() -> Self {
        Self {
            status: "disconnected".into(),
            profile: None,
            stats: VpnStats {
                mtu: 1400,
                ..Default::default()
            },
            error_message: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VpnLog {
    pub level: String,
    pub message: String,
    pub timestamp: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct DailyUsageBucket {
    pub date: String,
    pub rx: u64,
    pub tx: u64,
    pub duration_sec: u64,
    pub sessions: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct UsageHistory {
    pub days: Vec<DailyUsageBucket>,
    pub total_rx: u64,
    pub total_tx: u64,
    pub total_duration_sec: u64,
    pub total_sessions: u64,
}
