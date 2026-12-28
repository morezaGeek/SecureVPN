//! Multi-format VPN link & subscription parser (Rust parity with `linkParser.ts`).
//! Supports:
//! - Share URIs: vless://, vmess://, trojan://, ss://, hysteria2://, hy2://, tuic://,
//!   anytls://, wireguard://, wg://, ikev2://, openconnect://, openvpn://
//! - Raw `.ovpn` OpenVPN configs
//! - WireGuard `.conf` INI files
//! - Base64-encoded subscription payloads & `subscription-userinfo` / `profile-title` headers.

use std::collections::HashMap;

use base64::{engine::general_purpose, Engine as _};
use serde_json::Value;
use url::Url;

use crate::models::{SingboxProfile, VpnProfile, VpnProtocol};
use crate::openvpn::{looks_like_ovpn, parse_ovpn_content, OpenVpnConfig};

#[derive(Debug, Clone)]
pub struct ParsedSubscription {
    pub name: String,
    pub profiles: Vec<VpnProfile>,
    pub upload: u64,
    pub download: u64,
    pub total: u64,
    pub expire: u64,
}

fn decode_base64_flex(input: &str) -> Option<Vec<u8>> {
    let cleaned: String = input
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| match c {
            '-' => '+',
            '_' => '/',
            other => other,
        })
        .collect();
    if cleaned.is_empty() {
        return None;
    }
    let rem = cleaned.len() % 4;
    let padded = if rem == 0 {
        cleaned
    } else {
        format!("{}{}", cleaned, "=".repeat(4 - rem))
    };
    general_purpose::STANDARD.decode(&padded).ok()
}

fn decode_base64_utf8(input: &str) -> Option<String> {
    let bytes = decode_base64_flex(input)?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

fn pct_decode(s: &str) -> String {
    let mut out = Vec::with_capacity(s.len());
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(hex_str) = std::str::from_utf8(&b[i + 1..i + 3]) {
                if let Ok(byte) = u8::from_str_radix(hex_str, 16) {
                    out.push(byte);
                    i += 3;
                    continue;
                }
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn query_map(url: &Url) -> HashMap<String, String> {
    url.query_pairs()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

fn parse_bool(val: Option<&String>) -> bool {
    matches!(
        val.map(|s| s.trim().to_ascii_lowercase()).as_deref(),
        Some("1" | "true" | "yes")
    )
}

fn parse_alpn(val: Option<&String>) -> Option<Vec<String>> {
    let items: Vec<String> = val?
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    if items.is_empty() { None } else { Some(items) }
}

fn fragment_name(url: &Url, fallback: String) -> String {
    url.fragment()
        .map(pct_decode)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or(fallback)
}

pub fn parse_share_link(raw: &str) -> Option<VpnProfile> {
    let link = raw.trim();
    let lower = link.to_ascii_lowercase();

    if lower.starts_with("vless://") {
        parse_vless(link)
    } else if lower.starts_with("vmess://") {
        parse_vmess(link)
    } else if lower.starts_with("trojan://") {
        parse_trojan(link)
    } else if lower.starts_with("ss://") {
        parse_shadowsocks(link)
    } else if lower.starts_with("hysteria2://") || lower.starts_with("hy2://") {
        parse_hysteria2(link)
    } else if lower.starts_with("tuic://") {
        parse_tuic(link)
    } else if lower.starts_with("anytls://") {
        parse_anytls(link)
    } else if lower.starts_with("wireguard://") || lower.starts_with("wg://") {
        parse_wireguard_uri(link)
    } else if lower.starts_with("ikev2://") {
        parse_ikev2_uri(link)
    } else if lower.starts_with("openconnect://") {
        parse_openconnect_uri(link)
    } else if lower.starts_with("openvpn://") {
        parse_openvpn_uri(link)
    } else {
        None
    }
}

fn parse_vless(link: &str) -> Option<VpnProfile> {
    let url = Url::parse(&format!("http://{}", &link[8..])).ok()?;
    let address = url.host_str()?.trim_matches(|c| c == '[' || c == ']').to_string();
    let port = url.port().unwrap_or(443);
    let uuid = pct_decode(url.username());
    let name = fragment_name(&url, format!("VLESS-{address}"));
    let q = query_map(&url);

    let raw_type = q.get("type").map(|s| s.as_str()).unwrap_or("tcp");
    let transport = if raw_type == "splithttp" { "xhttp" } else { raw_type }.to_string();
    let security = q.get("security").cloned().unwrap_or_else(|| "none".into());
    let extra = q.get("extra").and_then(|s| serde_json::from_str::<Value>(s).ok());
    let mode = q
        .get("mode")
        .or_else(|| q.get("xhttpMode"))
        .cloned()
        .or_else(|| {
            extra
                .as_ref()
                .and_then(|e| e.get("mode").and_then(Value::as_str).map(String::from))
        });

    let cfg = SingboxProfile {
        uuid,
        address: address.clone(),
        port,
        encryption: Some(q.get("encryption").cloned().unwrap_or_else(|| "none".into())),
        transport,
        security,
        ech: q.get("ech").cloned(),
        sni: q.get("sni").cloned(),
        fingerprint: Some(q.get("fp").cloned().unwrap_or_else(|| "chrome".into())),
        alpn: parse_alpn(q.get("alpn")),
        allow_insecure: Some(parse_bool(q.get("allowInsecure").or_else(|| q.get("insecure")))),
        path: q.get("path").map(|s| pct_decode(s)),
        host: q.get("host").cloned(),
        service_name: q.get("serviceName").cloned(),
        mode,
        extra,
        public_key: q.get("pbk").cloned(),
        short_id: q.get("sid").cloned(),
        spider_x: q.get("spx").map(|s| pct_decode(s)),
        flow: q.get("flow").cloned(),
        ..Default::default()
    };

    let mut p = VpnProfile::new(name, VpnProtocol::Vless, address, port);
    p.singbox_config = Some(cfg);
    Some(p)
}

fn parse_vmess(link: &str) -> Option<VpnProfile> {
    let raw = decode_base64_utf8(&link[8..])?;
    let v: Value = serde_json::from_str(&raw).ok()?;
    let address = v.get("add").and_then(Value::as_str)?.to_string();
    let port = v
        .get("port")
        .and_then(|p| p.as_u64().or_else(|| p.as_str().and_then(|s| s.parse().ok())))
        .unwrap_or(443) as u16;
    let uuid = v.get("id").and_then(Value::as_str).unwrap_or("").to_string();
    let name = v
        .get("ps")
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .map(String::from)
        .unwrap_or_else(|| format!("VMess-{address}"));

    let transport = v.get("net").and_then(Value::as_str).unwrap_or("tcp").to_string();
    let tls_val = v.get("tls").and_then(Value::as_str).unwrap_or("");
    let security = if tls_val.eq_ignore_ascii_case("tls") { "tls" } else { "none" }.to_string();

    let cfg = SingboxProfile {
        uuid,
        address: address.clone(),
        port,
        encryption: Some(v.get("scy").and_then(Value::as_str).unwrap_or("auto").to_string()),
        transport,
        security,
        sni: v.get("sni").and_then(Value::as_str).filter(|s| !s.is_empty()).map(String::from),
        fingerprint: v.get("fp").and_then(Value::as_str).filter(|s| !s.is_empty()).map(String::from),
        path: v.get("path").and_then(Value::as_str).filter(|s| !s.is_empty()).map(String::from),
        host: v.get("host").and_then(Value::as_str).filter(|s| !s.is_empty()).map(String::from),
        alpn: v.get("alpn").and_then(Value::as_str).map(|s| s.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect()),
        ..Default::default()
    };

    let mut p = VpnProfile::new(name, VpnProtocol::Vmess, address, port);
    p.singbox_config = Some(cfg);
    Some(p)
}

fn parse_trojan(link: &str) -> Option<VpnProfile> {
    let url = Url::parse(&format!("http://{}", &link[9..])).ok()?;
    let address = url.host_str()?.trim_matches(|c| c == '[' || c == ']').to_string();
    let port = url.port().unwrap_or(443);
    let password = pct_decode(url.username());
    let name = fragment_name(&url, format!("Trojan-{address}"));
    let q = query_map(&url);

    let cfg = SingboxProfile {
        uuid: password,
        address: address.clone(),
        port,
        transport: q.get("type").cloned().unwrap_or_else(|| "tcp".into()),
        security: q.get("security").cloned().unwrap_or_else(|| "tls".into()),
        sni: q.get("sni").cloned().or_else(|| Some(address.clone())),
        fingerprint: Some(q.get("fp").cloned().unwrap_or_else(|| "chrome".into())),
        alpn: parse_alpn(q.get("alpn")),
        allow_insecure: Some(parse_bool(q.get("allowInsecure").or_else(|| q.get("insecure")))),
        path: q.get("path").map(|s| pct_decode(s)),
        host: q.get("host").cloned(),
        service_name: q.get("serviceName").cloned(),
        ..Default::default()
    };

    let mut p = VpnProfile::new(name, VpnProtocol::Trojan, address, port);
    p.singbox_config = Some(cfg);
    Some(p)
}

fn parse_shadowsocks(link: &str) -> Option<VpnProfile> {
    let body = &link[5..];
    let (main_part, frag) = match body.split_once('#') {
        Some((m, f)) => (m, Some(pct_decode(f))),
        None => (body, None),
    };
    let main_no_q = main_part.split('?').next().unwrap_or(main_part);

    let (method, password, address, port) = if let Some((user_info, host_port)) = main_no_q.split_once('@') {
        let decoded_user = if user_info.contains(':') {
            pct_decode(user_info)
        } else {
            decode_base64_utf8(user_info)?
        };
        let (m, pw) = decoded_user.split_once(':')?;
        let url = Url::parse(&format!("http://{host_port}")).ok()?;
        let addr = url.host_str()?.trim_matches(|c| c == '[' || c == ']').to_string();
        let pt = url.port().unwrap_or(8388);
        (m.to_string(), pw.to_string(), addr, pt)
    } else {
        let decoded = decode_base64_utf8(main_no_q)?;
        let (mp, hp) = decoded.split_once('@')?;
        let (m, pw) = mp.split_once(':')?;
        let url = Url::parse(&format!("http://{hp}")).ok()?;
        let addr = url.host_str()?.trim_matches(|c| c == '[' || c == ']').to_string();
        let pt = url.port().unwrap_or(8388);
        (m.to_string(), pw.to_string(), addr, pt)
    };

    let name = frag.filter(|s| !s.trim().is_empty()).unwrap_or_else(|| format!("SS-{address}"));
    let cfg = SingboxProfile {
        uuid: password,
        address: address.clone(),
        port,
        method: Some(method),
        transport: "tcp".into(),
        security: "none".into(),
        ..Default::default()
    };

    let mut p = VpnProfile::new(name, VpnProtocol::Shadowsocks, address, port);
    p.singbox_config = Some(cfg);
    Some(p)
}

fn parse_hysteria2(link: &str) -> Option<VpnProfile> {
    let rest = link
        .strip_prefix("hysteria2://")
        .or_else(|| link.strip_prefix("hy2://"))
        .or_else(|| link.split_once("://").map(|(_, r)| r))?;
    let url = Url::parse(&format!("http://{rest}")).ok()?;
    let address = url.host_str()?.trim_matches(|c| c == '[' || c == ']').to_string();
    let port = url.port().unwrap_or(443);
    let auth = match url.password() {
        Some(pw) => format!("{}:{}", pct_decode(url.username()), pct_decode(pw)),
        None => pct_decode(url.username()),
    };
    let name = fragment_name(&url, format!("Hysteria2-{address}"));
    let q = query_map(&url);

    let cfg = SingboxProfile {
        uuid: auth,
        address: address.clone(),
        port,
        transport: "tcp".into(),
        security: "tls".into(),
        ech: q.get("ech").cloned(),
        sni: q.get("sni").cloned().or_else(|| Some(address.clone())),
        alpn: parse_alpn(q.get("alpn")),
        allow_insecure: Some(parse_bool(q.get("insecure").or_else(|| q.get("allowInsecure")))),
        hysteria_obfs: q.get("obfs").cloned(),
        hysteria_obfs_password: q.get("obfs-password").cloned(),
        hysteria_obfs_min_packet_size: q.get("minPacketSize").and_then(|s| s.parse().ok()),
        hysteria_obfs_max_packet_size: q.get("maxPacketSize").and_then(|s| s.parse().ok()),
        hysteria_mport: q.get("mport").cloned(),
        hysteria_pin_sha256: q.get("pinSHA256").cloned(),
        ..Default::default()
    };

    let mut p = VpnProfile::new(name, VpnProtocol::Hysteria2, address, port);
    p.singbox_config = Some(cfg);
    Some(p)
}

fn parse_tuic(link: &str) -> Option<VpnProfile> {
    let url = Url::parse(&format!("http://{}", &link[7..])).ok()?;
    let address = url.host_str()?.trim_matches(|c| c == '[' || c == ']').to_string();
    let port = url.port().unwrap_or(443);
    let uuid = pct_decode(url.username());
    let tuic_password = url.password().map(pct_decode).unwrap_or_default();
    let name = fragment_name(&url, format!("TUIC-{address}"));
    let q = query_map(&url);

    let cfg = SingboxProfile {
        uuid,
        tuic_password: Some(tuic_password),
        address: address.clone(),
        port,
        transport: "tcp".into(),
        security: "tls".into(),
        sni: q.get("sni").cloned().or_else(|| Some(address.clone())),
        alpn: parse_alpn(q.get("alpn")).or_else(|| Some(vec!["h3".into()])),
        allow_insecure: Some(parse_bool(q.get("allow_insecure").or_else(|| q.get("insecure")))),
        congestion_control: Some(q.get("congestion_control").cloned().unwrap_or_else(|| "bbr".into())),
        udp_relay_mode: Some(q.get("udp_relay_mode").cloned().unwrap_or_else(|| "native".into())),
        zero_rtt_handshake: Some(parse_bool(q.get("zero_rtt_handshake"))),
        heartbeat: q.get("heartbeat").cloned(),
        ..Default::default()
    };

    let mut p = VpnProfile::new(name, VpnProtocol::Tuic, address, port);
    p.singbox_config = Some(cfg);
    Some(p)
}

fn parse_anytls(link: &str) -> Option<VpnProfile> {
    let url = Url::parse(&format!("http://{}", &link[9..])).ok()?;
    let address = url.host_str()?.trim_matches(|c| c == '[' || c == ']').to_string();
    let port = url.port().unwrap_or(443);
    let password = pct_decode(url.username());
    let name = fragment_name(&url, format!("AnyTLS-{address}"));
    let q = query_map(&url);

    let cfg = SingboxProfile {
        uuid: password,
        address: address.clone(),
        port,
        transport: "tcp".into(),
        security: "tls".into(),
        sni: q.get("sni").cloned().or_else(|| Some(address.clone())),
        fingerprint: Some(q.get("fp").cloned().unwrap_or_else(|| "chrome".into())),
        alpn: parse_alpn(q.get("alpn")),
        allow_insecure: Some(parse_bool(q.get("insecure").or_else(|| q.get("allowInsecure")))),
        idle_session_check_interval: q.get("idle_session_check_interval").cloned(),
        idle_session_timeout: q.get("idle_session_timeout").cloned(),
        min_idle_session: q.get("min_idle_session").and_then(|s| s.parse().ok()),
        ..Default::default()
    };

    let mut p = VpnProfile::new(name, VpnProtocol::AnyTls, address, port);
    p.singbox_config = Some(cfg);
    Some(p)
}

fn parse_wireguard_uri(link: &str) -> Option<VpnProfile> {
    let rest = link.split_once("://")?.1;
    let url = Url::parse(&format!("http://{rest}")).ok()?;
    let address = url.host_str()?.trim_matches(|c| c == '[' || c == ']').to_string();
    let port = url.port().unwrap_or(51820);
    let priv_key = pct_decode(url.username());
    let q = query_map(&url);
    let pub_key = q.get("publickey").or_else(|| q.get("publicKey"))?.clone();
    let name = fragment_name(&url, format!("WireGuard-{address}"));

    let addrs: Vec<String> = q
        .get("address")
        .map(|s| {
            s.split(',')
                .map(|a| {
                    let t = a.trim();
                    if t.contains('/') {
                        t.to_string()
                    } else if t.contains(':') {
                        format!("{t}/128")
                    } else {
                        format!("{t}/32")
                    }
                })
                .filter(|a| !a.is_empty())
                .collect()
        })
        .filter(|v: &Vec<String>| !v.is_empty())
        .unwrap_or_else(|| vec!["10.0.0.2/32".into()]);

    let reserved = q.get("reserved").and_then(|s| {
        let nums: Vec<u8> = s.split(',').filter_map(|n| n.trim().parse().ok()).collect();
        if nums.len() == 3 {
            Some(nums)
        } else {
            decode_base64_flex(s).filter(|b| b.len() == 3)
        }
    });

    let cfg = SingboxProfile {
        address: address.clone(),
        port,
        wg_private_key: Some(priv_key),
        wg_public_key: Some(pub_key),
        wg_preshared_key: q.get("presharedkey").cloned(),
        wg_address: Some(addrs),
        wg_mtu: q.get("mtu").and_then(|s| s.parse().ok()).or(Some(1408)),
        wg_reserved: reserved,
        wg_keepalive: q.get("keepalive").and_then(|s| s.parse().ok()),
        ..Default::default()
    };

    let mut p = VpnProfile::new(name, VpnProtocol::WireGuard, address, port);
    p.singbox_config = Some(cfg);
    Some(p)
}

fn parse_ikev2_uri(link: &str) -> Option<VpnProfile> {
    let url = Url::parse(&format!("http://{}", &link[8..])).ok()?;
    let address = url.host_str()?.trim_matches(|c| c == '[' || c == ']').to_string();
    let port = url.port().unwrap_or(500);
    let name = fragment_name(&url, format!("IKEv2-{address}"));
    let q = query_map(&url);
    let auth = q
        .get("auth")
        .or_else(|| q.get("authType"))
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_else(|| "eap".into());

    let mut p = VpnProfile::new(name, VpnProtocol::Ikev2, address, port);
    p.ikev2_auth_type = Some(if auth == "psk" { "psk".into() } else { "eap".into() });
    p.ikev2_remote_id = q.get("remoteId").or_else(|| q.get("remote_id")).cloned();
    if auth == "psk" {
        p.password = url.password().map(pct_decode).unwrap_or_else(|| pct_decode(url.username()));
    } else {
        p.username = pct_decode(url.username());
        p.password = url.password().map(pct_decode).unwrap_or_default();
    }
    Some(p)
}

fn parse_openconnect_uri(link: &str) -> Option<VpnProfile> {
    let url = Url::parse(&format!("http://{}", &link[14..])).ok()?;
    let address = url.host_str()?.trim_matches(|c| c == '[' || c == ']').to_string();
    let port = url.port().unwrap_or(443);
    let name = fragment_name(&url, format!("OpenConnect-{address}"));
    let q = query_map(&url);

    let mut p = VpnProfile::new(name, VpnProtocol::OpenConnect, address, port);
    p.username = pct_decode(url.username());
    p.password = url.password().map(pct_decode).unwrap_or_default();
    p.skip_certificate_verification = q.get("insecure").map(|v| v != "0").unwrap_or(true);
    p.disable_dtls = q.get("dtls").map(|v| v == "0").unwrap_or(false);
    p.mtu = q.get("mtu").and_then(|s| s.parse().ok());
    Some(p)
}

/// Parses `openvpn://[user:pass@]host[:port]?ovpn=<base64-ovpn>#Name`
fn parse_openvpn_uri(link: &str) -> Option<VpnProfile> {
    let url = Url::parse(&format!("http://{}", &link[10..])).ok()?;
    let q = query_map(&url);
    let ovpn_b64 = q.get("ovpn").or_else(|| q.get("config"))?;
    let ovpn_content = decode_base64_utf8(ovpn_b64)?;
    let fallback_name = fragment_name(&url, String::new());
    let summary = parse_ovpn_content(
        &ovpn_content,
        if fallback_name.is_empty() { None } else { Some(&fallback_name) },
    )
    .ok()?;
    let mut p = VpnProfile::new(
        summary.name,
        VpnProtocol::OpenVpn,
        summary.remote_host.clone(),
        summary.remote_port,
    );
    p.username = pct_decode(url.username());
    p.password = url.password().map(pct_decode).unwrap_or_default();
    p.openvpn_config = Some(OpenVpnConfig {
        ovpn_content,
        key_passphrase: q.get("passphrase").map(|s| pct_decode(s)),
        remote_host: Some(summary.remote_host),
        remote_port: Some(summary.remote_port),
        proto: Some(summary.proto),
        data_ciphers: None,
        requires_auth: summary.requires_auth,
        route_nopull: false,
    });
    Some(p)
}

pub fn parse_wireguard_conf(raw: &str, fallback_name: Option<&str>) -> Option<VpnProfile> {
    let mut section = "";
    let mut priv_key = String::new();
    let mut pub_key = String::new();
    let mut psk: Option<String> = None;
    let mut addrs: Vec<String> = Vec::new();
    let mut mtu: Option<u32> = None;
    let mut endpoint = String::new();
    let mut keepalive: Option<u32> = None;

    for line in raw.lines() {
        let trimmed = line.split('#').next().unwrap_or("").trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            section = &trimmed[1..trimmed.len() - 1];
            continue;
        }
        let Some((k, v)) = trimmed.split_once('=') else { continue };
        let key = k.trim().to_ascii_lowercase();
        let val = v.trim();
        if section.eq_ignore_ascii_case("Interface") {
            match key.as_str() {
                "privatekey" => priv_key = val.to_string(),
                "address" => {
                    for a in val.split(',') {
                        let t = a.trim();
                        if !t.is_empty() {
                            addrs.push(t.to_string());
                        }
                    }
                }
                "mtu" => mtu = val.parse().ok(),
                _ => {}
            }
        } else if section.eq_ignore_ascii_case("Peer") {
            match key.as_str() {
                "publickey" => pub_key = val.to_string(),
                "presharedkey" => psk = Some(val.to_string()),
                "endpoint" => endpoint = val.to_string(),
                "persistentkeepalive" => keepalive = val.parse().ok(),
                _ => {}
            }
        }
    }

    if priv_key.is_empty() || pub_key.is_empty() || endpoint.is_empty() {
        return None;
    }
    let url = Url::parse(&format!("http://{endpoint}")).ok()?;
    let address = url.host_str()?.trim_matches(|c| c == '[' || c == ']').to_string();
    let port = url.port().unwrap_or(51820);
    let name = fallback_name
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(String::from)
        .unwrap_or_else(|| format!("WireGuard-{address}"));

    let cfg = SingboxProfile {
        address: address.clone(),
        port,
        wg_private_key: Some(priv_key),
        wg_public_key: Some(pub_key),
        wg_preshared_key: psk,
        wg_address: Some(if addrs.is_empty() { vec!["10.0.0.2/32".into()] } else { addrs }),
        wg_mtu: mtu.or(Some(1408)),
        wg_keepalive: keepalive,
        ..Default::default()
    };

    let mut p = VpnProfile::new(name, VpnProtocol::WireGuard, address, port);
    p.singbox_config = Some(cfg);
    Some(p)
}

/// Parses any supported payload: raw `.ovpn`, WireGuard `.conf`, plain URI list, or Base64 subscription.
pub fn parse_import_payload(content: &str, fallback_name: Option<&str>) -> Vec<VpnProfile> {
    let trimmed = content.trim_start_matches('\u{feff}').trim();
    if trimmed.is_empty() {
        return Vec::new();
    }

    // 1. Raw OpenVPN .ovpn file
    if looks_like_ovpn(trimmed) {
        if let Ok(summary) = parse_ovpn_content(trimmed, fallback_name) {
            let mut p = VpnProfile::new(
                summary.name,
                VpnProtocol::OpenVpn,
                summary.remote_host.clone(),
                summary.remote_port,
            );
            p.openvpn_config = Some(OpenVpnConfig {
                ovpn_content: trimmed.to_string(),
                key_passphrase: None,
                remote_host: Some(summary.remote_host),
                remote_port: Some(summary.remote_port),
                proto: Some(summary.proto),
                data_ciphers: None,
                requires_auth: summary.requires_auth,
                route_nopull: false,
            });
            return vec![p];
        }
    }

    // 2. WireGuard .conf INI
    if trimmed.contains("[Interface]") && trimmed.contains("[Peer]") {
        if let Some(p) = parse_wireguard_conf(trimmed, fallback_name) {
            return vec![p];
        }
    }

    // 3. Plain URI lines
    let direct: Vec<VpnProfile> = trimmed
        .lines()
        .filter_map(parse_share_link)
        .collect();
    if !direct.is_empty() {
        return direct;
    }

    // 4. Base64-decoded payload (standard subscription format)
    if let Some(decoded) = decode_base64_utf8(trimmed) {
        let decoded_trimmed = decoded.trim();
        if looks_like_ovpn(decoded_trimmed) {
            return parse_import_payload(decoded_trimmed, fallback_name);
        }
        return decoded_trimmed
            .lines()
            .filter_map(parse_share_link)
            .collect();
    }

    Vec::new()
}

pub fn parse_subscription_response(
    url: &str,
    body: &str,
    headers: &HashMap<String, String>,
) -> ParsedSubscription {
    let profiles = parse_import_payload(body, None);

    let mut name = Url::parse(url)
        .ok()
        .and_then(|u| u.host_str().map(String::from))
        .unwrap_or_else(|| "Subscription".into());

    if let Some(title) = headers.get("profile-title") {
        if let Some(b64) = title.strip_prefix("base64:") {
            if let Some(dec) = decode_base64_utf8(b64) {
                if !dec.trim().is_empty() {
                    name = dec.trim().to_string();
                }
            }
        } else if !title.trim().is_empty() {
            name = title.trim().to_string();
        }
    }

    let (mut upload, mut download, mut total, mut expire) = (0u64, 0u64, 0u64, 0u64);
    if let Some(info) = headers.get("subscription-userinfo") {
        for part in info.split(';') {
            if let Some((k, v)) = part.trim().split_once('=') {
                if let Ok(num) = v.trim().parse::<u64>() {
                    match k.trim().to_ascii_lowercase().as_str() {
                        "upload" => upload = num,
                        "download" => download = num,
                        "total" => total = num,
                        "expire" => expire = num,
                        _ => {}
                    }
                }
            }
        }
    }

    ParsedSubscription {
        name,
        profiles,
        upload,
        download,
        total,
        expire,
    }
}

pub fn generate_share_link(profile: &VpnProfile) -> Option<String> {
    let host = if profile.server_address.contains(':') && !profile.server_address.starts_with('[') {
        format!("[{}]", profile.server_address)
    } else {
        profile.server_address.clone()
    };
    let name_enc = url::form_urlencoded::byte_serialize(profile.name.as_bytes()).collect::<String>();

    match profile.protocol {
        VpnProtocol::OpenVpn => {
            let cfg = profile.openvpn_config.as_ref()?;
            let b64 = general_purpose::URL_SAFE_NO_PAD.encode(cfg.ovpn_content.as_bytes());
            Some(format!("openvpn://{}:{}/?ovpn={b64}#{name_enc}", host, profile.port))
        }
        VpnProtocol::Vless => {
            let c = profile.singbox_config.as_ref()?;
            let mut q = vec![
                format!("type={}", c.transport),
                format!("security={}", c.security),
            ];
            if let Some(ref sni) = c.sni { q.push(format!("sni={sni}")); }
            if let Some(ref pbk) = c.public_key { q.push(format!("pbk={pbk}")); }
            if let Some(ref sid) = c.short_id { q.push(format!("sid={sid}")); }
            if let Some(ref path) = c.path { q.push(format!("path={path}")); }
            if let Some(ref flow) = c.flow { q.push(format!("flow={flow}")); }
            Some(format!("vless://{}@{}:{}?{}#{name_enc}", c.uuid, host, profile.port, q.join("&")))
        }
        VpnProtocol::Hysteria2 => {
            let c = profile.singbox_config.as_ref()?;
            let mut q = Vec::new();
            if let Some(ref sni) = c.sni { q.push(format!("sni={sni}")); }
            if c.allow_insecure == Some(true) { q.push("insecure=1".into()); }
            Some(format!("hysteria2://{}@{}:{}?{}#{name_enc}", c.uuid, host, profile.port, q.join("&")))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_vless_hysteria2_base64_sub_and_ovpn() {
        let sub_plain = concat!(
            "vless://11111111-2222-3333-4444-555555555555@de.example.com:443?type=ws&security=tls&sni=de.example.com&path=%2Fws#DE-Test\n",
            "hysteria2://secret@nl.example.com:443?sni=nl.example.com&insecure=1#NL-HY2\n",
            "tuic://11111111-2222-3333-4444-555555555555:pw@fr.example.com:443?sni=fr.example.com#FR-TUIC\n",
            "anytls://pw123@uk.example.com:443?sni=uk.example.com#UK-AnyTLS\n"
        );
        let b64 = general_purpose::STANDARD.encode(sub_plain.as_bytes());
        let mut headers = HashMap::new();
        headers.insert(
            "subscription-userinfo".into(),
            "upload=100; download=200; total=1000; expire=1900000000".into(),
        );
        let sub = parse_subscription_response("https://sub.example.com/u", &b64, &headers);
        assert_eq!(sub.profiles.len(), 4);
        assert_eq!(sub.profiles[0].protocol, VpnProtocol::Vless);
        assert_eq!(sub.profiles[0].name, "DE-Test");
        assert_eq!(sub.profiles[1].protocol, VpnProtocol::Hysteria2);
        assert_eq!(sub.profiles[2].protocol, VpnProtocol::Tuic);
        assert_eq!(sub.profiles[3].protocol, VpnProtocol::AnyTls);
        assert_eq!(sub.upload, 100);
        assert_eq!(sub.download, 200);

        let ovpn = "client\ndev tun\nproto tcp\nremote ovpn.example.com 443\nauth-user-pass\n";
        let ovpn_profiles = parse_import_payload(ovpn, Some("Office OVPN"));
        assert_eq!(ovpn_profiles.len(), 1);
        assert_eq!(ovpn_profiles[0].protocol, VpnProtocol::OpenVpn);
        assert_eq!(ovpn_profiles[0].name, "Office OVPN");
        assert_eq!(ovpn_profiles[0].port, 443);
        assert!(ovpn_profiles[0].openvpn_config.as_ref().unwrap().requires_auth);
    }
}
