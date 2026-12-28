use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use serde_json::{json, Value};
use tauri::{AppHandle, Emitter, Manager};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;

use crate::ipv6::prefer_ipv6;
use crate::state::{VpnLog, VpnState, VpnStats};

const DEFAULT_TUNNEL_DNS_URL: &str = "https://8.8.8.8/dns-query";
const TUN_IPV6_ADDRESS: &str = "2001:db8:19::1/126";

fn strip_ansi_codes(s: &str) -> String {
    let mut result = String::with_capacity(s.len());
    let mut in_escape = false;
    for c in s.chars() {
        if c == '\x1b' {
            in_escape = true;
        } else if in_escape {
            if c.is_ascii_alphabetic() {
                in_escape = false;
            }
        } else {
            result.push(c);
        }
    }
    result
}

pub fn sanitize_domain(raw: &str) -> String {
    let mut s = raw.trim().to_lowercase();
    if s.starts_with("https://") {
        s = s[8..].to_string();
    } else if s.starts_with("http://") {
        s = s[7..].to_string();
    }
    if let Some(idx) = s.find('/') {
        s = s[..idx].to_string();
    }
    if let Some(idx) = s.find(':') {
        s = s[..idx].to_string();
    }
    while s.starts_with('*') || s.starts_with('.') {
        s = s.trim_start_matches('*').trim_start_matches('.').to_string();
    }
    s.trim().to_string()
}

pub async fn resolve_hostname_to_ip(host: &str) -> String {
    if host.parse::<std::net::IpAddr>().is_ok() {
        return host.to_string();
    }

    let addr_str = format!("{}:443", host);
    if let Ok(Ok(addrs)) = tokio::time::timeout(Duration::from_millis(2500), tokio::net::lookup_host(&addr_str)).await {
        for addr in addrs {
            if addr.is_ipv4() {
                return addr.ip().to_string();
            }
        }
    }

    host.to_string()
}

fn server_cidr(address: &str) -> Option<String> {
    address.parse::<std::net::IpAddr>().ok().map(|ip| {
        format!("{}/{}", ip, if ip.is_ipv4() { 32 } else { 128 })
    })
}

fn server_direct_rules(host: &str, address: &str) -> Vec<Value> {
    let mut rules = vec![json!({ "domain": [host], "outbound": "direct" })];
    if let Some(cidr) = server_cidr(address) {
        rules.push(json!({ "ip_cidr": [cidr], "outbound": "direct" }));
    }
    rules
}

fn unescape_percent_encoding(s: &str) -> String {
    let mut res = String::with_capacity(s.len());
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(val) = u8::from_str_radix(hex, 16) {
                    res.push(val as char);
                    i += 3;
                    continue;
                }
            }
        }
        res.push(bytes[i] as char);
        i += 1;
    }
    res
}

pub fn is_singbox_protocol(protocol: &str) -> bool {
    matches!(
        protocol,
        "vless" | "vmess" | "trojan" | "shadowsocks" | "hysteria2" | "tuic" | "anytls" | "wireguard"
    )
}

fn decode_base64_small(input: &str) -> Option<Vec<u8>> {
    let mut vals: Vec<u8> = Vec::with_capacity(input.len());
    for b in input.trim().bytes() {
        if b == b'=' {
            continue;
        }
        let v = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            _ => return None,
        };
        vals.push(v);
    }
    let mut out = Vec::new();
    let mut i = 0;
    while i + 1 < vals.len() {
        out.push((vals[i] << 2) | (vals[i + 1] >> 4));
        if i + 2 < vals.len() {
            out.push((vals[i + 1] << 4) | (vals[i + 2] >> 2));
        }
        if i + 3 < vals.len() {
            out.push((vals[i + 2] << 6) | vals[i + 3]);
        }
        i += 4;
    }
    Some(out)
}

fn parse_wireguard_reserved(val: Option<&Value>) -> Option<Vec<u8>> {
    let val = val?;
    if let Some(arr) = val.as_array() {
        let bytes: Vec<u8> = arr
            .iter()
            .filter_map(|v| v.as_u64().and_then(|n| u8::try_from(n).ok()))
            .collect();
        if bytes.len() == 3 {
            return Some(bytes);
        }
    } else if let Some(s) = val.as_str() {
        let trimmed = s.trim();
        if trimmed.is_empty() {
            return None;
        }
        let nums: Vec<u8> = trimmed
            .split(',')
            .filter_map(|part| part.trim().parse::<u8>().ok())
            .collect();
        if nums.len() == 3 {
            return Some(nums);
        }
        if let Some(decoded) = decode_base64_small(trimmed) {
            if decoded.len() == 3 {
                return Some(decoded);
            }
        }
    }
    None
}

fn parse_wireguard_addresses(cfg: &Value, prefer_ipv6: bool) -> Vec<String> {
    let mut raw: Vec<String> = Vec::new();
    if let Some(arr) = cfg.get("wgAddress").and_then(Value::as_array) {
        for item in arr {
            if let Some(s) = item.as_str() {
                for piece in s.split(',') {
                    let t = piece.trim();
                    if !t.is_empty() {
                        raw.push(t.to_string());
                    }
                }
            }
        }
    } else if let Some(s) = cfg.get("wgAddress").and_then(Value::as_str) {
        for piece in s.split(',') {
            let t = piece.trim();
            if !t.is_empty() {
                raw.push(t.to_string());
            }
        }
    }
    let normalized: Vec<String> = raw
        .into_iter()
        .filter(|addr| prefer_ipv6 || !addr.contains(':'))
        .map(|addr| {
            if addr.contains('/') {
                addr
            } else if addr.contains(':') {
                format!("{addr}/128")
            } else {
                format!("{addr}/32")
            }
        })
        .collect();
    if normalized.is_empty() {
        vec!["172.16.0.2/32".to_string()]
    } else {
        normalized
    }
}

pub async fn build_wireguard_endpoint(
    profile: &Value,
    tag: &str,
    resolve_server: bool,
    prefer_ipv6: bool,
) -> Result<(String, String, Value), String> {
    let raw_server_address = profile
        .get("serverAddress")
        .and_then(Value::as_str)
        .map(|s| s.trim().trim_matches(['[', ']']))
        .filter(|s| !s.is_empty())
        .unwrap_or("127.0.0.1");
    let port = profile.get("port").and_then(Value::as_u64).unwrap_or(51820);
    let cfg = profile.get("singboxConfig").cloned().unwrap_or_else(|| json!({}));

    let server_ip = if resolve_server {
        resolve_hostname_to_ip(raw_server_address).await
    } else {
        raw_server_address.to_owned()
    };

    let private_key = cfg
        .get("wgPrivateKey")
        .or_else(|| cfg.get("uuid"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "WireGuard profile is missing private key".to_string())?;
    let public_key = cfg
        .get("wgPublicKey")
        .or_else(|| cfg.get("publicKey"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "WireGuard profile is missing peer public key".to_string())?;

    let addresses = parse_wireguard_addresses(&cfg, prefer_ipv6);
    let mtu = cfg
        .get("wgMtu")
        .and_then(Value::as_u64)
        .filter(|&m| (1280..=1500).contains(&m))
        .unwrap_or(1408);

    let mut allowed_ips = vec!["0.0.0.0/0"];
    if prefer_ipv6 {
        allowed_ips.push("::/0");
    }

    let mut peer = json!({
        "address": server_ip,
        "port": port,
        "public_key": public_key,
        "allowed_ips": allowed_ips
    });
    if let Some(psk) = cfg
        .get("wgPresharedKey")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        peer["pre_shared_key"] = json!(psk);
    }
    if let Some(keepalive) = cfg
        .get("wgKeepalive")
        .and_then(Value::as_u64)
        .filter(|&k| k > 0 && k <= 65535)
    {
        peer["persistent_keepalive_interval"] = json!(keepalive);
    }
    if let Some(reserved) = parse_wireguard_reserved(cfg.get("wgReserved")) {
        peer["reserved"] = json!(reserved);
    }

    let endpoint = json!({
        "type": "wireguard",
        "tag": tag,
        "system": false,
        "mtu": mtu,
        "address": addresses,
        "private_key": private_key,
        "peers": [peer]
    });

    Ok((raw_server_address.to_string(), server_ip, endpoint))
}

fn parse_hysteria_mport(raw: &str) -> Vec<String> {
    raw.split(',')
        .filter_map(|part| {
            let p = part.trim();
            if p.is_empty() {
                return None;
            }
            if let Some((a, b)) = p.split_once('-').or_else(|| p.split_once(':')) {
                let start: u16 = a.trim().parse().ok()?;
                let end: u16 = b.trim().parse().ok()?;
                if start > 0 && start <= end {
                    return Some(format!("{start}:{end}"));
                }
                return None;
            }
            let single: u16 = p.parse().ok()?;
            if single > 0 {
                Some(format!("{single}:{single}"))
            } else {
                None
            }
        })
        .collect()
}

pub async fn build_singbox_outbound(profile: &Value) -> Result<(String, String, Value), String> {
    build_singbox_outbound_with_tag(profile, "proxy").await
}

pub async fn build_singbox_outbound_with_tag(profile: &Value, tag: &str) -> Result<(String, String, Value), String> {
    build_outbound(profile, tag, true).await
}

async fn build_outbound(profile: &Value, tag: &str, resolve_server: bool) -> Result<(String, String, Value), String> {
    let protocol = profile.get("protocol").and_then(|v| v.as_str()).unwrap_or("vless");
    let raw_server_address = profile.get("serverAddress")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().trim_matches(['[', ']']))
        .filter(|s| !s.is_empty())
        .unwrap_or("127.0.0.1");
    let port = profile.get("port").and_then(|v| v.as_u64()).unwrap_or(443);
    let singbox_cfg = profile.get("singboxConfig").cloned().unwrap_or(json!({}));

    // Pre-resolve hostname to IPv4 to prevent sing-box circular DNS query loopback
    let server_ip = if resolve_server { resolve_hostname_to_ip(raw_server_address).await } else { raw_server_address.to_owned() };

    let uuid = singbox_cfg.get("uuid").and_then(|v| v.as_str()).unwrap_or("");
    let transport = singbox_cfg.get("transport").and_then(|v| v.as_str()).unwrap_or("tcp");
    let security = singbox_cfg.get("security").and_then(|v| v.as_str()).unwrap_or("none");
    let configured_sni = singbox_cfg.get("sni")
        .and_then(|v| v.as_str())
        .map(|s| s.trim())
        .filter(|s| !s.is_empty());
    let configured_host = singbox_cfg.get("host")
        .and_then(|v| v.as_str())
        .map(|s| s.trim())
        .filter(|s| !s.is_empty());
    let default_domain = configured_sni
        .or(configured_host)
        .unwrap_or(raw_server_address);
    let sni = configured_sni.unwrap_or(default_domain);
    let host = configured_host.unwrap_or(default_domain);
    let fingerprint = singbox_cfg.get("fingerprint").and_then(|v| v.as_str()).unwrap_or("chrome");

    // Build outbound based on protocol
    let mut outbound = match protocol {
        "hysteria2" => {
            let mut o = json!({
                "type": "hysteria2",
                "tag": tag,
                "server": server_ip,
                "password": uuid
            });
            let mport_ranges = singbox_cfg
                .get("hysteriaMport")
                .and_then(Value::as_str)
                .map(parse_hysteria_mport)
                .unwrap_or_default();
            if !mport_ranges.is_empty() {
                o["server_ports"] = json!(mport_ranges);
                o["hop_interval"] = json!("30s");
            } else {
                o["server_port"] = json!(port);
            }
            if let Some(obfs) = singbox_cfg.get("hysteriaObfs").and_then(|v| v.as_str()) {
                if obfs == "salamander" || obfs == "gecko" {
                    let obfs_pw = singbox_cfg.get("hysteriaObfsPassword").and_then(|v| v.as_str()).unwrap_or("");
                    o["obfs"] = json!({
                        "type": obfs,
                        "password": obfs_pw
                    });
                    if obfs == "gecko" {
                        let min = singbox_cfg.get("hysteriaObfsMinPacketSize").and_then(Value::as_u64).unwrap_or(512);
                        let max = singbox_cfg.get("hysteriaObfsMaxPacketSize").and_then(Value::as_u64).unwrap_or(1200);
                        if min == 0 || min > max || max > 65535 { return Err("Invalid Gecko packet size range".into()); }
                        o["obfs"]["min_packet_size"] = json!(min);
                        o["obfs"]["max_packet_size"] = json!(max);
                    }
                }
            }
            o
        }
        "tuic" => {
            let tuic_password = singbox_cfg
                .get("tuicPassword")
                .and_then(Value::as_str)
                .unwrap_or("");
            let congestion = singbox_cfg
                .get("congestionControl")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| matches!(*s, "cubic" | "new_reno" | "bbr"))
                .unwrap_or("bbr");
            let udp_relay = singbox_cfg
                .get("udpRelayMode")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| matches!(*s, "native" | "quic"))
                .unwrap_or("native");
            let mut o = json!({
                "type": "tuic",
                "tag": tag,
                "server": server_ip,
                "server_port": port,
                "uuid": uuid,
                "password": tuic_password,
                "congestion_control": congestion,
                "udp_relay_mode": udp_relay,
                "zero_rtt_handshake": singbox_cfg.get("zeroRttHandshake").and_then(Value::as_bool).unwrap_or(false)
            });
            if let Some(hb) = singbox_cfg
                .get("heartbeat")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                o["heartbeat"] = json!(hb);
            }
            o
        }
        "anytls" => {
            let check_interval = singbox_cfg
                .get("idleSessionCheckInterval")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("30s");
            let idle_timeout = singbox_cfg
                .get("idleSessionTimeout")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("30s");
            let min_idle = singbox_cfg
                .get("minIdleSession")
                .and_then(Value::as_u64)
                .unwrap_or(0);
            json!({
                "type": "anytls",
                "tag": tag,
                "server": server_ip,
                "server_port": port,
                "password": uuid,
                "idle_session_check_interval": check_interval,
                "idle_session_timeout": idle_timeout,
                "min_idle_session": min_idle
            })
        }
        "vless" => {
            let mut o = json!({
                "type": "vless",
                "tag": tag,
                "server": server_ip,
                "server_port": port,
                "uuid": uuid
            });
            if let Some(encryption) = singbox_cfg.get("encryption").and_then(Value::as_str)
                .map(str::trim).filter(|value| !value.is_empty() && *value != "none") {
                o["encryption"] = json!(encryption);
            }
            if transport != "ws" && transport != "httpupgrade" && transport != "xhttp" {
                o["packet_encoding"] = json!("xudp");
            }
            o
        }
        "vmess" => {
            let mut o = json!({
                "type": "vmess",
                "tag": tag,
                "server": server_ip,
                "server_port": port,
                "uuid": uuid,
                "security": singbox_cfg.get("encryption").and_then(|v| v.as_str()).unwrap_or("auto"),
                "alter_id": 0
            });
            if transport != "ws" && transport != "httpupgrade" && transport != "xhttp" {
                o["packet_encoding"] = json!("xudp");
            }
            o
        }
        "trojan" => json!({
            "type": "trojan",
            "tag": tag,
            "server": server_ip,
            "server_port": port,
            "password": uuid
        }),
        "shadowsocks" => json!({
            "type": "shadowsocks",
            "tag": tag,
            "server": server_ip,
            "server_port": port,
            "password": uuid,
            "method": singbox_cfg.get("method").and_then(|v| v.as_str()).unwrap_or("aes-256-gcm")
        }),
        _ => return Err(format!("Unsupported singbox protocol: {}", protocol)),
    };

    // TLS / Reality config (QUIC-based protocols like hysteria2/tuic and anytls always require TLS)
    let effective_security = if matches!(protocol, "hysteria2" | "tuic" | "anytls") && security == "none" {
        "tls"
    } else {
        security
    };
    if effective_security == "tls" || effective_security == "reality" {
        let mut tls_obj = json!({
            "enabled": true,
            "server_name": sni,
        });

        // Hysteria2 and TUIC are QUIC-based and do not support uTLS
        if protocol != "hysteria2" && protocol != "tuic" {
            tls_obj["utls"] = json!({
                "enabled": true,
                "fingerprint": fingerprint
            });
        }

        if effective_security == "tls" {
            if let Some((name, _)) = ech_resolver(&singbox_cfg)? {
                tls_obj["ech"] = json!({ "enabled": true, "query_server_name": name });
            }
            let custom_alpn: Option<Vec<String>> = singbox_cfg.get("alpn")
                .and_then(|v| v.as_array())
                .map(|arr| arr.iter().filter_map(|x| {
                    let s = x.as_str().map(|s| s.trim()).unwrap_or("");
                    if !s.is_empty() { Some(s.to_string()) } else { None }
                }).collect())
                .filter(|v: &Vec<String>| !v.is_empty());

            let alpn = if protocol == "tuic" {
                custom_alpn.unwrap_or_else(|| vec!["h3".to_string()])
            } else if protocol == "hysteria2" || protocol == "anytls" {
                custom_alpn.unwrap_or_default()
            } else if transport == "ws" || transport == "httpupgrade" {
                vec!["http/1.1".to_string()]
            } else if transport == "xhttp" || transport == "grpc" {
                custom_alpn.unwrap_or_else(|| vec!["h2".to_string()])
            } else if let Some(custom) = custom_alpn {
                custom
            } else {
                vec!["h2".to_string(), "http/1.1".to_string()]
            };
            if !alpn.is_empty() {
                tls_obj["alpn"] = json!(alpn);
            }
        }

        if effective_security == "reality" {
            if let Some(pub_key) = singbox_cfg.get("publicKey").and_then(|v| v.as_str()) {
                tls_obj["reality"] = json!({
                    "enabled": true,
                    "public_key": pub_key,
                    "short_id": singbox_cfg.get("shortId").and_then(|v| v.as_str()).unwrap_or("")
                });
            }
        }

        if singbox_cfg.get("insecure").and_then(|v| v.as_bool()).unwrap_or(false)
            || singbox_cfg.get("allowInsecure").and_then(|v| v.as_bool()).unwrap_or(false) {
            tls_obj["insecure"] = json!(true);
        }

        // Phase 3: Anti-Censorship TLS Fragment (sing-box 1.14+; TCP TLS/REALITY protocols only, never QUIC)
        let tls_fragment = profile.get("tlsFragment").and_then(Value::as_bool)
            .or_else(|| singbox_cfg.get("tlsFragment").and_then(Value::as_bool))
            .unwrap_or(false);
        if tls_fragment && protocol != "hysteria2" && protocol != "tuic" {
            tls_obj["fragment"] = json!(true);
            let fallback_delay = profile.get("tlsFragmentFallbackDelay").and_then(Value::as_str)
                .or_else(|| singbox_cfg.get("tlsFragmentFallbackDelay").and_then(Value::as_str))
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("500ms");
            tls_obj["fragment_fallback_delay"] = json!(fallback_delay);
            let record_frag = profile.get("tlsRecordFragment").and_then(Value::as_bool)
                .or_else(|| singbox_cfg.get("tlsRecordFragment").and_then(Value::as_bool))
                .unwrap_or(false);
            if record_frag {
                tls_obj["record_fragment"] = json!(true);
            }
        }

        if let Some(raw_pin) = singbox_cfg
            .get("hysteriaPinSha256")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let stripped = raw_pin
                .strip_prefix("sha256/")
                .or_else(|| raw_pin.strip_prefix("SHA256/"))
                .or_else(|| raw_pin.strip_prefix("sha256:"))
                .or_else(|| raw_pin.strip_prefix("SHA256:"))
                .unwrap_or(raw_pin)
                .trim();
            if decode_base64_small(stripped).is_some_and(|b| b.len() == 32) {
                tls_obj["certificate_public_key_sha256"] = json!([stripped]);
            }
        }

        outbound["tls"] = tls_obj;
    }

    // Transport config
    if transport == "ws" {
        let raw_path = singbox_cfg.get("path")
            .and_then(|v| v.as_str())
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .unwrap_or("/");

        // URLSearchParams has already decoded the share-link parameter once.
        let mut final_path = if raw_path.starts_with('/') { raw_path.to_owned() } else { format!("/{}", raw_path) };

        let mut max_early_data: Option<u32> = None;
        let mut early_data_header_name: Option<String> = None;

        // Parse ed=(\d+)
        if let Ok(re_ed) = regex::Regex::new(r"[?&]ed=(\d+)") {
            if let Some(caps) = re_ed.captures(&final_path) {
                if let Some(m) = caps.get(1) {
                    if let Ok(val) = m.as_str().parse::<u32>() {
                        if val > 0 {
                            max_early_data = Some(val);
                            early_data_header_name = Some("Sec-WebSocket-Protocol".to_string());
                        }
                    }
                }
                let cleaned = re_ed.replace_all(&final_path, "").to_string();
                final_path = cleaned.replace("?&", "?");
                if final_path.ends_with('?') {
                    final_path.pop();
                }
            }
        }

        // Parse eh=([^&]+)
        if let Ok(re_eh) = regex::Regex::new(r"[?&]eh=([^&]+)") {
            if let Some(caps) = re_eh.captures(&final_path) {
                if let Some(m) = caps.get(1) {
                    early_data_header_name = Some(unescape_percent_encoding(m.as_str()));
                }
                let cleaned = re_eh.replace_all(&final_path, "").to_string();
                final_path = cleaned.replace("?&", "?");
                if final_path.ends_with('?') {
                    final_path.pop();
                }
            }
        }

        if final_path.is_empty() {
            final_path = "/".to_string();
        }

        let mut ws_obj = json!({
            "type": "ws",
            "path": final_path,
            "headers": {
                "Host": host
            }
        });

        if let Some(ed) = max_early_data {
            ws_obj["max_early_data"] = json!(ed);
            ws_obj["early_data_header_name"] = json!(early_data_header_name.unwrap_or_else(|| "Sec-WebSocket-Protocol".to_string()));
        }

        outbound["transport"] = ws_obj;
    } else if transport == "httpupgrade" {
        let path = singbox_cfg.get("path")
            .and_then(|v| v.as_str())
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .unwrap_or("/");

        outbound["transport"] = json!({
            "type": "httpupgrade",
            "path": path,
            "host": host
        });
    } else if transport == "xhttp" {
        let extra = singbox_cfg.get("extra").cloned().unwrap_or(json!({}));
        let path = singbox_cfg.get("path")
            .and_then(|v| v.as_str())
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .unwrap_or("/");
        let mode = singbox_cfg.get("mode")
            .and_then(|v| v.as_str())
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .or_else(|| extra.get("mode").and_then(Value::as_str).filter(|s| !s.is_empty()))
            .unwrap_or("auto");

        outbound["transport"] = json!({
            "type": "xhttp",
            "mode": mode,
            "path": path,
            "host": host
        });
        if let Some(padding) = extra.get("xPaddingBytes").or_else(|| extra.get("x_padding_bytes")) {
            let range = padding.as_str().map(str::to_string).unwrap_or_else(|| padding.to_string());
            if !regex::Regex::new(r"^\d+(?:-\d+)?$").unwrap().is_match(&range) {
                return Err("Invalid XHTTP xPaddingBytes range".into());
            }
            outbound["transport"]["x_padding_bytes"] = json!(range);
        }
    } else if transport == "grpc" {
        outbound["transport"] = json!({
            "type": "grpc",
            "service_name": singbox_cfg.get("serviceName").and_then(|v| v.as_str()).unwrap_or("")
        });
    }

    Ok((raw_server_address.to_string(), server_ip, outbound))
}

// Fetch ECH keys on the physical connection. Resolving them through the proxy
// would require the very TLS handshake whose keys we are trying to obtain.
fn ech_resolver(cfg: &Value) -> Result<Option<(String, Value)>, String> {
    let raw = cfg.get("ech").and_then(Value::as_str).unwrap_or("").trim();
    if raw.is_empty() { return Ok(None); }
    let (name, resolver) = raw.split_once('+').unwrap_or((raw, "udp://1.1.1.1"));
    if name.is_empty() || !name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'.' || c == b'-') {
        return Err("Invalid ECH query domain".into());
    }
    let url = reqwest::Url::parse(resolver).map_err(|_| "Invalid ECH DNS resolver")?;
    let host = url.host_str().ok_or("ECH DNS resolver has no host")?;
    // New-style DNS transports already dial directly when detour is omitted.
    let mut server = json!({ "type": url.scheme(), "server": host });
    match url.scheme() {
        "udp" | "tcp" => { server["server_port"] = json!(url.port().unwrap_or(53)); }
        "https" => {
            server["server_port"] = json!(url.port().unwrap_or(443));
            server["path"] = json!(if url.path() == "/" || url.path().is_empty() { "/dns-query" } else { url.path() });
        }
        _ => return Err("ECH DNS supports udp, tcp or https resolvers".into())
    }
    if host.parse::<std::net::IpAddr>().is_err() { server["domain_resolver"] = json!("direct-dns"); }
    Ok(Some((name.to_owned(), server)))
}

fn configure_ech_dns(config: &mut Value, profiles: &[Value]) -> Result<(), String> {
    let mut rules = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for profile in profiles {
        if let Some((name, mut server)) = ech_resolver(&profile["singboxConfig"])? {
            if !seen.insert(name.clone()) { continue; }
            let tag = format!("ech-dns-{}", seen.len());
            server["tag"] = json!(tag);
            config["dns"]["servers"].as_array_mut().unwrap().push(server);
            rules.push(json!({ "domain": [name], "server": tag }));
        }
    }
    if let Some(existing) = config["dns"]["rules"].as_array() { rules.extend(existing.iter().cloned()); }
    config["dns"]["rules"] = json!(rules);
    Ok(())
}

pub async fn build_singbox_batch_test_config(
    profiles: &[Value],
    config_path: &Path,
    base_port: u16,
) -> Result<Vec<(String, u16)>, String> {
    let mut outbounds = Vec::new();
    let mut endpoints = Vec::new();
    let mut inbounds = Vec::new();
    let mut route_rules = Vec::new();
    let mut port_map = Vec::new();

    for (i, p) in profiles.iter().enumerate() {
        let protocol = p.get("protocol").and_then(|v| v.as_str()).unwrap_or("");
        if !is_singbox_protocol(protocol) {
            continue;
        }

        let id = p.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let tag = format!("proxy-{}", i);
        let in_tag = format!("in-{}", i);
        let port = base_port + port_map.len() as u16;

        let build_res = if protocol == "wireguard" {
            build_wireguard_endpoint(p, &tag, false, false).await.map(|(r, ip, ep)| (r, ip, ep, true))
        } else {
            build_outbound(p, &tag, false).await.map(|(r, ip, out)| (r, ip, out, false))
        };

        match build_res {
            Ok((_raw_addr, _server_ip, node, is_endpoint)) => {
                inbounds.push(json!({
                    "type": "mixed",
                    "tag": in_tag,
                    "listen": "127.0.0.1",
                    "listen_port": port
                }));

                route_rules.push(json!({
                    "inbound": [in_tag],
                    "outbound": tag
                }));

                if is_endpoint {
                    endpoints.push(node);
                } else {
                    outbounds.push(node);
                }
                port_map.push((id, port));
            }
            Err(e) => {
                eprintln!("[BatchTestConfig] Failed to build node for profile {}: {}", id, e);
            }
        }
    }

    if outbounds.is_empty() && endpoints.is_empty() {
        return Err("No valid sing-box profiles to test".into());
    }

    outbounds.push(json!({ "type": "direct", "tag": "direct" }));

    let mut full_config = json!({
        "log": {
            "level": "warn",
            "timestamp": true
        },
        "dns": {
            "servers": [
                {
                    "type": "udp",
                    "server": "1.1.1.1",
                    "tag": "direct-dns"
                }
            ],
            "strategy": "ipv4_only"
        },
        "inbounds": inbounds,
        "outbounds": outbounds,
        "route": {
            "auto_detect_interface": true,
            "default_domain_resolver": "direct-dns",
            "rules": route_rules,
            "final": "direct"
        }
    });
    if !endpoints.is_empty() {
        full_config["endpoints"] = json!(endpoints);
    }

    configure_ech_dns(&mut full_config, profiles)?;
    let config_str = serde_json::to_string_pretty(&full_config).map_err(|e| e.to_string())?;
    std::fs::write(config_path, config_str).map_err(|e| e.to_string())?;
    Ok(port_map)
}

#[allow(dead_code)]
pub async fn build_singbox_test_config(profile: &Value, config_path: &Path) -> Result<(), String> {
    let (raw_server_address, server_ip, outbound) = build_singbox_outbound(profile).await?;

    let rules = server_direct_rules(&raw_server_address, &server_ip);
    let mut full_config = json!({
        "log": {
            "level": "error",
            "timestamp": true
        },
        "dns": {
            "servers": [
                {
                    "type": "local",
                    "tag": "direct-dns"
                }
            ],
            "strategy": "ipv4_only"
        },
        "outbounds": [
            outbound,
            { "type": "direct", "tag": "direct" }
        ],
        "route": {
            "default_domain_resolver": "direct-dns",
            "rules": rules,
            "final": "proxy"
        }
    });

    configure_ech_dns(&mut full_config, std::slice::from_ref(profile))?;
    let config_str = serde_json::to_string_pretty(&full_config).map_err(|e| e.to_string())?;
    std::fs::write(config_path, config_str).map_err(|e| e.to_string())?;
    Ok(())
}

fn tunnel_dns_server(endpoint: &str) -> Result<Value, String> {
    let invalid = || "Enter a valid HTTPS DNS-over-HTTPS URL".to_string();
    let url = reqwest::Url::parse(endpoint.trim()).map_err(|_| invalid())?;
    if !endpoint.trim().get(..8).is_some_and(|prefix| prefix.eq_ignore_ascii_case("https://"))
        || url.scheme() != "https" || !url.username().is_empty() || url.password().is_some()
        || url.fragment().is_some() || url.port() == Some(0)
    {
        return Err(invalid());
    }
    let host = url.host_str().ok_or_else(invalid)?;
    let path = match url.path() {
        "" | "/" => "/dns-query",
        path => path,
    };
    let path = match url.query() {
        Some(query) => format!("{path}?{query}"),
        None => path.to_string(),
    };
    let mut server = json!({
        "type": "https",
        "tag": "proxy-dns",
        "server": host.trim_matches(['[', ']']),
        "server_port": url.port().unwrap_or(443),
        "path": path,
        "detour": "proxy"
    });
    if matches!(url.host(), Some(url::Host::Domain(_))) {
        server["domain_resolver"] = json!("direct-dns");
    }
    Ok(server)
}

#[allow(dead_code)]
pub async fn build_singbox_config(profile: &Value, config_path: &Path) -> Result<(), String> {
    build_singbox_config_with_rules(profile, config_path, None, None).await
}

#[allow(dead_code)]
pub async fn build_singbox_config_with_upstream(
    profile: &Value,
    config_path: &Path,
    xray_upstream: Option<(String, String, u16, Option<(String, String)>)>,
) -> Result<(), String> {
    build_singbox_config_with_rules(profile, config_path, xray_upstream, None).await
}

pub async fn build_singbox_config_with_rules(
    profile: &Value,
    config_path: &Path,
    xray_upstream: Option<(String, String, u16, Option<(String, String)>)>,
    explicit_rules_dir: Option<PathBuf>,
) -> Result<(), String> {
    let prefer_ipv6 = prefer_ipv6(profile);
    let dns_strategy = if prefer_ipv6 { "prefer_ipv6" } else { "ipv4_only" };
    let dns_url = profile.get("tunnelDnsUrl").and_then(Value::as_str).unwrap_or(DEFAULT_TUNNEL_DNS_URL);
    let proxy_dns = tunnel_dns_server(dns_url)?;
    let is_proxy_mode = profile.get("connectionMode").and_then(Value::as_str) == Some("proxy");
    let use_fake_ip = !is_proxy_mode && profile.get("tunnelDnsFakeIp").and_then(Value::as_bool).unwrap_or(false);
    let is_xray_bridge = xray_upstream.is_some();
    let protocol = profile.get("protocol").and_then(Value::as_str).unwrap_or("vless");
    let auto_failover = !is_xray_bridge && profile.get("autoFailover").and_then(Value::as_bool).unwrap_or(false);
    let mut outbounds_list: Vec<Value> = Vec::new();
    let mut endpoints_list: Vec<Value> = Vec::new();
    let mut server_targets: Vec<(String, String)> = Vec::new();
    let mut ech_profiles: Vec<Value> = vec![profile.clone()];
    let mut extra_download_target: Option<(String, String)> = None;

    if let Some((raw_addr, ip, socks_port, extra_dl)) = xray_upstream {
        outbounds_list.push(json!({
            "type": "socks",
            "tag": "proxy",
            "server": "127.0.0.1",
            "server_port": socks_port,
            "version": "5"
        }));
        server_targets.push((raw_addr, ip));
        extra_download_target = extra_dl;
    } else {
        let mut failover_built = false;
        let chain_entry_id = profile
            .get("chainEntryProfile")
            .and_then(|c| c.get("id"))
            .and_then(Value::as_str);
        if auto_failover {
            if let Some(candidates) = profile.get("failoverProfiles").and_then(Value::as_array) {
                let mut deduped: Vec<Value> = Vec::new();
                let mut seen_ids: Vec<String> = Vec::new();
                let mut push_candidate = |cand: &Value, is_primary: bool| {
                    let proto = cand.get("protocol").and_then(Value::as_str).unwrap_or("");
                    if !is_singbox_protocol(proto) || deduped.len() >= 16 {
                        return;
                    }
                    // When Relay / Proxy Chaining is active, exclude the entry relay itself from
                    // the urltest exit pool so we never chain a server through itself.
                    if !is_primary {
                        if let (Some(cid), Some(cand_id)) = (chain_entry_id, cand.get("id").and_then(Value::as_str)) {
                            if cid == cand_id {
                                return;
                            }
                        }
                    }
                    let key = cand.get("id").and_then(Value::as_str)
                        .map(|s| s.to_string())
                        .unwrap_or_else(|| format!("{}:{}:{}", proto, cand.get("serverAddress").and_then(Value::as_str).unwrap_or(""), cand.get("port").and_then(Value::as_u64).unwrap_or(443)));
                    if !seen_ids.contains(&key) {
                        seen_ids.push(key);
                        deduped.push(cand.clone());
                    }
                };
                push_candidate(profile, true);
                for cand in candidates {
                    push_candidate(cand, false);
                }
                if deduped.len() >= 2 {
                    let mut node_tags: Vec<String> = Vec::new();
                    let mut tmp_outs: Vec<Value> = Vec::new();
                    let mut tmp_eps: Vec<Value> = Vec::new();
                    let mut tmp_targets: Vec<(String, String)> = Vec::new();
                    let mut tmp_ech: Vec<Value> = Vec::new();
                    for (idx, cand) in deduped.iter().enumerate() {
                        let tag = format!("node-{}", idx);
                        let c_proto = cand.get("protocol").and_then(Value::as_str).unwrap_or("vless");
                        let built = if c_proto == "wireguard" {
                            build_wireguard_endpoint(cand, &tag, true, prefer_ipv6).await
                                .map(|(r, ip, ep)| (r, ip, None, Some(ep)))
                        } else {
                            build_singbox_outbound_with_tag(cand, &tag).await
                                .map(|(r, ip, out)| (r, ip, Some(out), None))
                        };
                        if let Ok((r_addr, r_ip, out_o, ep_o)) = built {
                            if !prefer_ipv6 && r_ip.parse::<std::net::Ipv6Addr>().is_ok() {
                                continue;
                            }
                            if let Some(o) = out_o { tmp_outs.push(o); }
                            if let Some(e) = ep_o { tmp_eps.push(e); }
                            tmp_targets.push((r_addr, r_ip));
                            tmp_ech.push(cand.clone());
                            node_tags.push(tag);
                        }
                    }
                    if node_tags.len() >= 2 {
                        let interval = profile.get("failoverInterval").and_then(Value::as_str)
                            .map(str::trim).filter(|s| !s.is_empty()).unwrap_or("3m");
                        let tolerance = profile.get("failoverTolerance").and_then(Value::as_u64)
                            .filter(|&t| t > 0 && t <= 5000).unwrap_or(50);
                        outbounds_list.extend(tmp_outs);
                        outbounds_list.push(json!({
                            "type": "urltest",
                            "tag": "proxy",
                            "outbounds": node_tags,
                            "url": "https://www.gstatic.com/generate_204",
                            "interval": interval,
                            "tolerance": tolerance,
                            "interrupt_exist_connections": false
                        }));
                        endpoints_list.extend(tmp_eps);
                        server_targets.extend(tmp_targets);
                        ech_profiles = tmp_ech;
                        failover_built = true;
                    }
                }
            }
        }
        if !failover_built {
            if protocol == "wireguard" {
                let (raw_addr, ip, ep) = build_wireguard_endpoint(profile, "proxy", true, prefer_ipv6).await?;
                endpoints_list.push(ep);
                server_targets.push((raw_addr, ip));
            } else {
                let (raw_addr, ip, out) = build_singbox_outbound(profile).await?;
                outbounds_list.push(out);
                server_targets.push((raw_addr, ip));
            }
        }

        // Phase 3: Proxy Chaining / WARP Relay (`detour: "chain-entry"`)
        if let Some(chain_raw) = profile.get("chainEntryProfile").filter(|v| v.is_object()) {
            let chain_proto = chain_raw.get("protocol").and_then(Value::as_str).unwrap_or("");
            let same_id = profile.get("id").and_then(Value::as_str).is_some()
                && profile.get("id") == chain_raw.get("id");
            if is_singbox_protocol(chain_proto) && !same_id {
                let mut chain_profile = chain_raw.clone();
                if let Some(obj) = chain_profile.as_object_mut() {
                    // Apply TLS fragment settings to the outer entry hop leaving the local ISP
                    for key in ["tlsFragment", "tlsFragmentFallbackDelay", "tlsRecordFragment"] {
                        if let Some(val) = profile.get(key) {
                            obj.insert(key.to_string(), val.clone());
                        }
                    }
                }
                let built_chain = if chain_proto == "wireguard" {
                    build_wireguard_endpoint(&chain_profile, "chain-entry", true, prefer_ipv6).await
                        .map(|(r, ip, ep)| (r, ip, None, Some(ep)))
                } else {
                    build_singbox_outbound_with_tag(&chain_profile, "chain-entry").await
                        .map(|(r, ip, out)| (r, ip, Some(out), None))
                }?;
                let (c_raw, c_ip, c_out, c_ep) = built_chain;
                // Attach `detour: "chain-entry"` to all exit outbounds/endpoints (not urltest/direct/block)
                for item in &mut outbounds_list {
                    let t = item.get("type").and_then(Value::as_str).unwrap_or("");
                    if !matches!(t, "urltest" | "selector" | "direct" | "block") {
                        item["detour"] = json!("chain-entry");
                    }
                }
                for ep in &mut endpoints_list {
                    ep["detour"] = json!("chain-entry");
                }
                if let Some(o) = c_out { outbounds_list.push(o); }
                if let Some(e) = c_ep { endpoints_list.push(e); }
                server_targets.push((c_raw, c_ip));
                ech_profiles.push(chain_profile);
            }
        }
    }
    if !prefer_ipv6 {
        for (_, ref ip) in &server_targets {
            if ip.parse::<std::net::Ipv6Addr>().is_ok() {
                return Err("Enable Prefer IPv6 to use this VPN server address".into());
            }
        }
        if proxy_dns["server"].as_str().is_some_and(|host| host.contains(':')) {
            return Err("Enable Prefer IPv6 to use this DNS resolver address".into());
        }
    }
    let singbox_cfg = profile.get("singboxConfig").cloned().unwrap_or(json!({}));

    let bypass_private_ips = profile.get("bypassPrivateIps").and_then(|v| v.as_bool())
        .or_else(|| singbox_cfg.get("bypassPrivateIps").and_then(|v| v.as_bool()))
        .unwrap_or(false);

    let bypass_iran_routes = profile.get("bypassIranRoutes").and_then(|v| v.as_bool())
        .or_else(|| singbox_cfg.get("bypassIranRoutes").and_then(|v| v.as_bool()))
        .unwrap_or(false);

    let block_ads = profile.get("blockAds").and_then(|v| v.as_bool())
        .or_else(|| singbox_cfg.get("blockAds").and_then(|v| v.as_bool()))
        .unwrap_or(false);
    let block_malware = profile.get("blockMalware").and_then(|v| v.as_bool())
        .or_else(|| singbox_cfg.get("blockMalware").and_then(|v| v.as_bool()))
        .unwrap_or(false);

    let allow_lan = profile.get("allowLan").and_then(Value::as_bool)
        .or_else(|| singbox_cfg.get("allowLan").and_then(Value::as_bool))
        .unwrap_or(false);
    let lan_proxy_port: u16 = profile.get("lanProxyPort").and_then(Value::as_u64)
        .or_else(|| singbox_cfg.get("lanProxyPort").and_then(Value::as_u64))
        .and_then(|p| u16::try_from(p).ok())
        .filter(|&p| p >= 1024 && p != crate::system_proxy::APP_PROXY_PORT && p != 9090)
        .unwrap_or(10808);

    let raw_split_mode = profile.get("splitTunnelMode").and_then(Value::as_str)
        .or_else(|| singbox_cfg.get("splitTunnelMode").and_then(Value::as_str))
        .unwrap_or("off")
        .trim()
        .to_ascii_lowercase();
    let mut split_process_names: Vec<String> = Vec::new();
    let mut split_process_paths: Vec<String> = Vec::new();
    if !is_proxy_mode && matches!(raw_split_mode.as_str(), "exclude" | "include") {
        let apps_val = profile.get("splitTunnelApps")
            .or_else(|| singbox_cfg.get("splitTunnelApps"));
        if let Some(arr) = apps_val.and_then(Value::as_array) {
            for item in arr {
                if let Some(s) = item.as_str() {
                    let clean = s.trim();
                    if clean.is_empty() { continue; }
                    if clean.contains('\\') || clean.contains('/') {
                        if !split_process_paths.iter().any(|p| p.eq_ignore_ascii_case(clean)) {
                            split_process_paths.push(clean.to_string());
                        }
                    } else {
                        let exe = if clean.to_ascii_lowercase().ends_with(".exe") {
                            clean.to_string()
                        } else {
                            format!("{clean}.exe")
                        };
                        if !split_process_names.iter().any(|n| n.eq_ignore_ascii_case(&exe)) {
                            split_process_names.push(exe);
                        }
                    }
                }
            }
        }
    }
    let has_split_apps = !split_process_names.is_empty() || !split_process_paths.is_empty();
    let effective_split_mode = if !is_proxy_mode && has_split_apps {
        raw_split_mode.as_str()
    } else {
        "off"
    };

    let mut custom_domains: Vec<String> = Vec::new();
    let mut custom_domain_suffixes: Vec<String> = Vec::new();
    let mut resolved_domain_ips: Vec<String> = Vec::new();

    let domains_val = profile.get("bypassDomains")
        .or_else(|| singbox_cfg.get("bypassDomains"));
    if let Some(arr) = domains_val.and_then(|v| v.as_array()) {
        for d in arr {
            if let Some(s) = d.as_str() {
                let clean = sanitize_domain(s);
                if clean.is_empty() { continue; }

                if !custom_domains.contains(&clean) {
                    custom_domains.push(clean.clone());
                }
                if !custom_domain_suffixes.contains(&clean) {
                    custom_domain_suffixes.push(clean.clone());
                }
                let dot_clean = format!(".{}", clean);
                if !custom_domain_suffixes.contains(&dot_clean) {
                    custom_domain_suffixes.push(dot_clean);
                }

                // Pre-resolve domain (and www) to IPv4 so Windows kernel & Wintun can route it directly
                let targets = [format!("{}:80", clean), format!("www.{}:80", clean)];
                for target in targets {
                    if let Ok(Ok(addrs)) = tokio::time::timeout(
                        std::time::Duration::from_millis(600),
                        tokio::net::lookup_host(&target)
                    ).await {
                        for addr in addrs {
                            if addr.is_ipv4() {
                                let cidr = format!("{}/32", addr.ip());
                                if !resolved_domain_ips.contains(&cidr) {
                                    resolved_domain_ips.push(cidr);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let mut custom_ips: Vec<String> = Vec::new();
    let ips_val = profile.get("bypassIps")
        .or_else(|| singbox_cfg.get("bypassIps"));
    if let Some(arr) = ips_val.and_then(|v| v.as_array()) {
        for ip in arr {
            if let Some(s) = ip.as_str() {
                let trimmed = s.trim();
                if !trimmed.is_empty() {
                    if trimmed.contains('/') {
                        custom_ips.push(trimmed.to_string());
                    } else {
                        custom_ips.push(server_cidr(trimmed).unwrap_or_else(|| format!("{trimmed}/32")));
                    }
                }
            }
        }
    }

    for ip in &resolved_domain_ips {
        if !custom_ips.contains(ip) {
            custom_ips.push(ip.clone());
        }
    }

    let mut server_domains: Vec<String> = Vec::new();
    for (raw, _) in &server_targets {
        if !raw.is_empty() && !server_domains.iter().any(|d| d.eq_ignore_ascii_case(raw)) {
            server_domains.push(raw.clone());
        }
    }
    let mut dns_rules = if server_domains.is_empty() {
        Vec::new()
    } else {
        vec![json!({
            "domain": server_domains,
            "server": "direct-dns"
        })]
    };
    if let Some((ref dl_host, _)) = extra_download_target {
        dns_rules.push(json!({
            "domain": [dl_host],
            "server": "direct-dns"
        }));
    }

    if !custom_domains.is_empty() {
        dns_rules.push(json!({
            "domain": custom_domains,
            "server": "direct-dns"
        }));
    }

    if !custom_domain_suffixes.is_empty() {
        dns_rules.push(json!({
            "domain_suffix": custom_domain_suffixes,
            "server": "direct-dns"
        }));
    }

    let active_rules_dir = if bypass_iran_routes || block_ads || block_malware {
        explicit_rules_dir
            .filter(|d| crate::rules_updater::dir_has_complete_valid_rules(d))
            .or_else(|| crate::rules_updater::resolve_active_rules_dir(None).map(|(p, _)| p))
    } else {
        None
    };

    if active_rules_dir.is_some() {
        if block_ads {
            dns_rules.push(json!({
                "rule_set": crate::rules_updater::ADS_DOMAIN_RULE_TAGS,
                "action": "reject"
            }));
        }
        if block_malware {
            dns_rules.push(json!({
                "rule_set": crate::rules_updater::MALWARE_DOMAIN_RULE_TAGS,
                "action": "reject"
            }));
        }
    }

    if bypass_iran_routes {
        if active_rules_dir.is_some() {
            // Tier 1: Critical Iranian government, banking, payment, bourse & insurance portals
            // always resolve via local direct-dns so domestic authoritative NS / GeoDNS never fail.
            dns_rules.push(json!({
                "rule_set": crate::rules_updater::CRITICAL_IRAN_DOMAIN_TAGS,
                "server": "direct-dns"
            }));
            dns_rules.push(json!({
                "domain_suffix": [".gov.ir", ".shaparak.ir"],
                "server": "direct-dns"
            }));
            // Tier 2: Evaluate other .ir & Iranian-hosted domains against direct-dns, but ONLY
            // accept the answer when it resolves to a verified public Iranian IP or domestic CDN
            // (rejecting foreign-hosted .ir, poisoned 10.10.34.x private IPs, and GFW-injected IPs).
            // Anything rejected falls through cleanly to proxy-dns (DoH over VPN).
            dns_rules.push(json!({
                "rule_set": [crate::rules_updater::IRAN_EVAL_DOMAIN_TAG],
                "action": "evaluate",
                "server": "direct-dns",
                "timeout": "2s"
            }));
            dns_rules.push(json!({
                "type": "logical",
                "mode": "and",
                "rules": [
                    { "rule_set": [crate::rules_updater::IRAN_EVAL_DOMAIN_TAG] },
                    { "match_response": true, "ip_accept_any": true },
                    { "match_response": true, "rule_set": crate::rules_updater::IRAN_IP_RULE_TAGS },
                    { "match_response": true, "ip_is_private": true, "invert": true },
                    { "match_response": true, "rule_set": [crate::rules_updater::IRAN_INJECTED_IP_TAG], "invert": true }
                ],
                "action": "respond"
            }));
        } else {
            // Offline safety fallback if .srs files are absent: only force .gov.ir & .shaparak.ir
            // to direct-dns; all other .ir resolve via proxy-dns and route by IRAN_IP_CIDRS.
            dns_rules.push(json!({
                "domain_suffix": [".gov.ir", ".shaparak.ir"],
                "server": "direct-dns"
            }));
        }
    }

    if use_fake_ip {
        dns_rules.push(json!({ "query_type": "A", "server": "fakeip" }));
    }

    let mut route_exclude_addresses: Vec<Value> = Vec::new();
    if bypass_private_ips {
        route_exclude_addresses.extend([
            json!("10.0.0.0/8"),
            json!("172.16.0.0/12"),
            json!("192.168.0.0/16"),
            json!("127.0.0.0/8"),
            json!("169.254.0.0/16"),
            json!("100.64.0.0/10"),
        ]);
    } else {
        // Always exclude the Windows Mobile Hotspot / ICS private subnet (192.168.137.0/24)
        // from TUN routes so tethered devices never hit a return-path routing loop.
        route_exclude_addresses.push(json!("192.168.137.0/24"));
    }
    for ip in &custom_ips {
        route_exclude_addresses.push(json!(ip));
    }
    for (_, ref ip) in &server_targets {
        if let Some(cidr) = server_cidr(ip) {
            if !route_exclude_addresses.iter().any(|v| v == &cidr) {
                route_exclude_addresses.push(json!(cidr));
            }
        }
    }
    if is_xray_bridge {
        if !route_exclude_addresses.iter().any(|v| v == "127.0.0.0/8" || v == "127.0.0.1/32") {
            route_exclude_addresses.push(json!("127.0.0.1/32"));
        }
        if let Some((_, ref dl_ip)) = extra_download_target {
            if let Some(cidr) = server_cidr(dl_ip) {
                if !route_exclude_addresses.iter().any(|v| v == &cidr) {
                    route_exclude_addresses.push(json!(cidr));
                }
            }
        }
    }

    let mut route_rules = vec![
        json!({
            "action": "sniff",
            "sniffer": ["http", "tls", "quic"]
        }),
    ];
    if !is_proxy_mode {
        route_rules.push(json!({ "port": 53, "action": "hijack-dns" }));
        route_rules.push(json!({ "protocol": "dns", "action": "hijack-dns" }));
    }
    if !prefer_ipv6 {
        route_rules.insert(0, json!({ "ip_version": 6, "action": "reject" }));
    }
    if is_xray_bridge {
        route_rules.push(json!({ "ip_cidr": ["127.0.0.1/32"], "outbound": "direct" }));
        if let Some((ref dl_host, ref dl_ip)) = extra_download_target {
            route_rules.extend(server_direct_rules(dl_host, dl_ip));
        }
    }
    let mut seen_target_rules: Vec<(String, String)> = Vec::new();
    for (ref r_addr, ref r_ip) in &server_targets {
        let key = (r_addr.to_ascii_lowercase(), r_ip.to_ascii_lowercase());
        if !seen_target_rules.contains(&key) {
            seen_target_rules.push(key);
            route_rules.extend(server_direct_rules(r_addr, r_ip));
        }
    }

    if !custom_domains.is_empty() {
        route_rules.push(json!({
            "domain": custom_domains,
            "outbound": "direct"
        }));
    }

    if !custom_domain_suffixes.is_empty() {
        route_rules.push(json!({
            "domain_suffix": custom_domain_suffixes,
            "outbound": "direct"
        }));
    }

    if active_rules_dir.is_some() {
        if block_ads {
            route_rules.push(json!({
                "rule_set": crate::rules_updater::ADS_DOMAIN_RULE_TAGS,
                "action": "reject"
            }));
        }
        if block_malware {
            route_rules.push(json!({
                "rule_set": crate::rules_updater::MALWARE_DOMAIN_RULE_TAGS,
                "action": "reject"
            }));
        }
    }

    if bypass_iran_routes {
        // Tier 1: Critical government, banking, payment, bourse & insurance sites always go direct
        // so multi-domain auth/Shaparak payment flows never suffer from mixed-IP session breaks.
        // Blanket ".ir -> direct" is intentionally NOT used so foreign-hosted .ir domains stay on VPN.
        if active_rules_dir.is_some() {
            route_rules.push(json!({
                "rule_set": crate::rules_updater::CRITICAL_IRAN_DOMAIN_TAGS,
                "outbound": "direct"
            }));
        }
        route_rules.push(json!({
            "domain_suffix": [".gov.ir", ".shaparak.ir"],
            "outbound": "direct"
        }));
    }

    // Resolve real DNS answers locally. FakeIP keeps domain resolution on the VPN server.
    if !use_fake_ip {
        route_rules.push(json!({ "action": "resolve", "strategy": dns_strategy }));
    }

    if !custom_ips.is_empty() {
        route_rules.push(json!({
            "ip_cidr": custom_ips,
            "outbound": "direct"
        }));
    }

    if bypass_private_ips {
        route_rules.push(json!({
            "ip_is_private": true,
            "outbound": "direct"
        }));
    }

    if active_rules_dir.is_some() {
        if block_ads {
            route_rules.push(json!({
                "rule_set": crate::rules_updater::ADS_IP_RULE_TAGS,
                "action": "reject"
            }));
        }
        if block_malware {
            route_rules.push(json!({
                "rule_set": crate::rules_updater::MALWARE_IP_RULE_TAGS,
                "action": "reject"
            }));
        }
    }

    if bypass_iran_routes {
        if active_rules_dir.is_some() {
            route_rules.push(json!({
                "rule_set": crate::rules_updater::IRAN_IP_RULE_TAGS,
                "outbound": "direct"
            }));
        } else {
            route_rules.push(json!({
                "ip_cidr": crate::iran_ips::IRAN_IP_CIDRS,
                "outbound": "direct"
            }));
        }
    }

    route_rules.push(json!({ "clash_mode": "Direct", "outbound": "direct" }));

    // Phase 4: Per-App Split Tunneling (Windows process_name / process_path)
    if effective_split_mode == "exclude" {
        if !split_process_names.is_empty() {
            route_rules.push(json!({
                "process_name": split_process_names,
                "outbound": "direct"
            }));
        }
        if !split_process_paths.is_empty() {
            route_rules.push(json!({
                "process_path": split_process_paths,
                "outbound": "direct"
            }));
        }
    } else if effective_split_mode == "include" {
        // Keep local mixed-in (and lan-in if Allow LAN is on) routed through the VPN so
        // live ping, public IP detection, and LAN sharing continue working in Include-only mode.
        let mut proxy_inbounds = vec!["mixed-in"];
        if allow_lan {
            proxy_inbounds.push("lan-in");
        }
        route_rules.push(json!({
            "inbound": proxy_inbounds,
            "outbound": "proxy"
        }));
        if !split_process_names.is_empty() {
            route_rules.push(json!({
                "process_name": split_process_names,
                "outbound": "proxy"
            }));
        }
        if !split_process_paths.is_empty() {
            route_rules.push(json!({
                "process_path": split_process_paths,
                "outbound": "proxy"
            }));
        }
    }

    let mut tun_addresses = vec!["172.19.0.1/30"];
    if prefer_ipv6 {
        tun_addresses.push(TUN_IPV6_ADDRESS);
    }
    if !is_proxy_mode && effective_split_mode != "include" {
        route_rules.push(json!({ "ip_cidr": ["198.18.0.0/15"], "outbound": "proxy" }));
    }

    let dns_servers = if is_proxy_mode {
        json!([
            proxy_dns,
            {
                "type": "local",
                "tag": "direct-dns"
            }
        ])
    } else {
        json!([
            {
                "type": "fakeip",
                "tag": "fakeip",
                "inet4_range": "198.18.0.0/15"
            },
            proxy_dns,
            {
                "type": "local",
                "tag": "direct-dns"
            }
        ])
    };

    let mixed_inbound = json!({
        "type": "mixed",
        "tag": "mixed-in",
        "listen": "127.0.0.1",
        "listen_port": crate::system_proxy::APP_PROXY_PORT
    });

    let tun_stack = profile
        .get("tunStack")
        .and_then(Value::as_str)
        .or_else(|| singbox_cfg.get("tunStack").and_then(Value::as_str))
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| matches!(s.as_str(), "system" | "mixed" | "gvisor"))
        .unwrap_or_else(|| "system".to_string());
    let tun_mtu: u64 = profile
        .get("mtu")
        .and_then(Value::as_u64)
        .or_else(|| singbox_cfg.get("mtu").and_then(Value::as_u64))
        .filter(|&m| (1280..=1500).contains(&m))
        .unwrap_or(1400);

    let mut inbounds_vec: Vec<Value> = if is_proxy_mode {
        vec![mixed_inbound]
    } else {
        vec![
            json!({
                "type": "tun",
                "tag": "tun-in",
                "interface_name": "SecureVPN-SB",
                "address": tun_addresses,
                "mtu": tun_mtu,
                "auto_route": true,
                "strict_route": false,
                "stack": tun_stack,
                "endpoint_independent_nat": true,
                "route_exclude_address": route_exclude_addresses
            }),
            mixed_inbound
        ]
    };
    if allow_lan {
        inbounds_vec.push(json!({
            "type": "mixed",
            "tag": "lan-in",
            "listen": "0.0.0.0",
            "listen_port": lan_proxy_port
        }));
    }
    let inbounds = Value::Array(inbounds_vec);
    let route_final = if effective_split_mode == "include" { "direct" } else { "proxy" };

    outbounds_list.push(json!({ "type": "direct", "tag": "direct" }));
    outbounds_list.push(json!({ "type": "block", "tag": "block" }));

    let rule_sets = active_rules_dir
        .as_deref()
        .map(|dir| {
            crate::rules_updater::build_singbox_rule_sets_selective(
                dir,
                bypass_iran_routes,
                block_ads,
                block_malware,
            )
        })
        .unwrap_or_default();

    let cache_db_path = singbox_cache_db_path();

    // Build complete config conforming strictly to sing-box 1.12 - 1.14+ specifications
    let mut full_config = json!({
        "log": {
            "level": "error",
            "timestamp": true
        },
        "dns": {
            "servers": dns_servers,
            "rules": dns_rules,
            "final": "proxy-dns",
            "strategy": dns_strategy
        },
        "inbounds": inbounds,
        "outbounds": outbounds_list,
        "route": {
            "auto_detect_interface": true,
            "default_domain_resolver": "direct-dns",
            "rule_set": rule_sets,
            "rules": route_rules,
            "final": route_final
        },
        "experimental": {
            "clash_api": {
                "external_controller": "127.0.0.1:9090"
            },
            "cache_file": {
                "enabled": true,
                "path": cache_db_path.to_string_lossy().replace('\\', "/"),
                "store_fakeip": !is_proxy_mode
            }
        }
    });
    if !endpoints_list.is_empty() {
        full_config["endpoints"] = json!(endpoints_list);
    }

    if !is_xray_bridge {
        configure_ech_dns(&mut full_config, &ech_profiles)?;
    }
    if !prefer_ipv6 {
        full_config["dns"]["rules"].as_array_mut().unwrap().insert(0,
            json!({ "query_type": "AAAA", "action": "predefined", "rcode": "NOERROR" }));
    }
    let config_str = serde_json::to_string_pretty(&full_config).map_err(|e| e.to_string())?;
    std::fs::write(config_path, config_str).map_err(|e| e.to_string())?;
    Ok(())
}

fn singbox_cache_db_path() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let dir = base.join("SecureVPN");
    let _ = std::fs::create_dir_all(&dir);
    dir.join("singbox-cache.db")
}

fn is_noisy_singbox_log(line: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    if lower.contains("fatal") { return false; }
    lower.contains("connection:")
        || lower.contains("raw-read")
        || lower.contains("raw-write")
        || lower.contains("dial tcp")
        || lower.contains("connection download")
        || lower.contains("connection upload")
        || lower.contains("open connection to")
        || lower.contains("inbound dns packet")
        || lower.contains("dns: cached")
        || lower.contains("dns: exchange")
        || lower.contains("http2: response body closed")
        || lower.contains("context canceled")
        || lower.contains("broken pipe")
        || lower.contains("context deadline exceeded")
        || lower.contains("closed network connection")
}

pub async fn spawn_singbox(
    app: AppHandle,
    bin_path: PathBuf,
    config_path: PathBuf,
    is_running: Arc<AtomicBool>,
    vpn_state: Arc<tokio::sync::Mutex<VpnState>>,
    session_id: Arc<AtomicU64>,
    session: u64,
) -> Result<u32, String> {
    let mut check_cmd = Command::new(&bin_path);
    check_cmd.args(["check", "-c"]).arg(&config_path);
    #[cfg(windows)]
    check_cmd.creation_flags(0x08000000);
    let check = check_cmd
        .output().await.map_err(|e| format!("Cannot validate sing-box configuration: {}", e))?;
    if !check.status.success() {
        let error = strip_ansi_codes(&String::from_utf8_lossy(&check.stderr));
        return Err(format!("Invalid VPN configuration: {}", error.trim()));
    }
    let mut run_cmd = Command::new(&bin_path);
    run_cmd
        .arg("run")
        .arg("-c")
        .arg(&config_path)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    run_cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW on Windows
    let mut child = run_cmd
        .spawn()
        .map_err(|e| format!("Failed to spawn sing-box: {}", e))?;

    let pid = child.id().ok_or_else(|| "Failed to get sing-box PID".to_string())?;

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();

    let app_clone = app.clone();
    tokio::spawn(async move {
        if let Some(stdout) = stdout {
            let mut reader = BufReader::new(stdout).lines();
            while let Ok(Some(line)) = reader.next_line().await {
                let clean = strip_ansi_codes(&line);
                if is_noisy_singbox_log(&clean) {
                    continue;
                }
                let _ = app_clone.emit("vpn:log", VpnLog {
                    level: "info".into(),
                    message: clean,
                    timestamp: chrono::Utc::now().timestamp_millis() as u64,
                });
            }
        }
    });

    let app_clone2 = app.clone();
    tokio::spawn(async move {
        if let Some(stderr) = stderr {
            let mut reader = BufReader::new(stderr).lines();
            while let Ok(Some(line)) = reader.next_line().await {
                let clean = strip_ansi_codes(&line);
                if is_noisy_singbox_log(&clean) {
                    continue;
                }
                let _ = app_clone2.emit("vpn:log", VpnLog {
                    level: "warning".into(),
                    message: clean,
                    timestamp: chrono::Utc::now().timestamp_millis() as u64,
                });
            }
        }
    });

    // Wait until sing-box mixed proxy inbound is listening (up to 3s) or catches immediate crash
    let ready = tokio::time::timeout(Duration::from_secs(3), async {
        loop {
            if let Ok(Some(status)) = child.try_wait() {
                return Err(format!("sing-box terminated immediately (exit code: {})", status));
            }
            if tokio::net::TcpStream::connect(("127.0.0.1", crate::system_proxy::APP_PROXY_PORT))
                .await
                .is_ok()
            {
                return Ok(());
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    })
    .await;
    match ready {
        Ok(Ok(())) => {}
        Ok(Err(err)) => {
            is_running.store(false, Ordering::SeqCst);
            return Err(err);
        }
        Err(_) => {
            if let Ok(Some(status)) = child.try_wait() {
                is_running.store(false, Ordering::SeqCst);
                return Err(format!("sing-box terminated immediately (exit code: {})", status));
            }
        }
    }

    // Background monitor task
    let is_running_clone = is_running.clone();
    let app_clone3 = app.clone();
    tokio::spawn(async move {
        let status = child.wait().await;
        if session_id.load(Ordering::SeqCst) != session { return; }
        let app_state = app_clone3.state::<crate::commands::AppState>();
        if app_state.failover_probing.load(Ordering::SeqCst) { return; }
        crate::commands::kill_active_pids(&app_state).await;
        let mut state = vpn_state.lock().await;
        if session_id.load(Ordering::SeqCst) != session { return; }
        app_state.ipv6_block.lock().await.take();
        is_running_clone.store(false, Ordering::SeqCst);
        crate::commands::clear_app_system_proxy();
        *state = VpnState::default();
        let _ = app_clone3.emit("vpn:stateChanged", VpnState {
            status: "disconnected".into(),
            profile: None,
            stats: VpnStats::default(),
        });
        println!("sing-box process exited: {:?}", status);
    });

    Ok(pid)
}

pub async fn run_tcp_ping(host: String, port: u16) -> Result<i64, String> {
    let start = Instant::now();
    match tokio::time::timeout(Duration::from_millis(3000), tokio::net::TcpStream::connect((host.as_str(), port))).await {
        Ok(Ok(_)) => Ok(start.elapsed().as_millis().max(1) as i64),
        Ok(Err(e)) => Err(e.to_string()),
        Err(_) => Err("Timeout".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn windows_tunnel_applies_ipv6_policy_with_real_dns_and_fakeip() {
        let config_path = std::env::temp_dir().join(format!("securevpn-ipv6-test-{}.json", std::process::id()));
        let mut profile = json!({
            "protocol": "vless",
            "serverAddress": "192.0.2.1",
            "singboxConfig": {"uuid": "00000000-0000-4000-8000-000000000001"}
        });
        let bundled_core = Path::new(env!("CARGO_MANIFEST_DIR")).join("../resources/singbox/sing-box.exe");

        for prefer in [false, true] {
            // Omitting the preference exercises saved settings from older versions.
            if prefer {
                profile["preferIpv6"] = json!(true);
            }
            for fake_ip in [false, true] {
                profile["tunnelDnsFakeIp"] = json!(fake_ip);
                build_singbox_config(&profile, &config_path).await.unwrap();
                if bundled_core.is_file() {
                    let check = Command::new(&bundled_core).args(["check", "-c"])
                        .arg(&config_path).output().await.unwrap();
                    assert!(check.status.success(), "{}", String::from_utf8_lossy(&check.stderr));
                }
                let config: Value = serde_json::from_slice(&std::fs::read(&config_path).unwrap()).unwrap();
                let strategy = if prefer { "prefer_ipv6" } else { "ipv4_only" };
                assert_eq!(config["dns"]["strategy"], strategy);
                let addresses = config["inbounds"][0]["address"].as_array().unwrap();
                assert!(addresses.contains(&json!("172.19.0.1/30")));
                assert_eq!(addresses.contains(&json!(TUN_IPV6_ADDRESS)), prefer);
                let rules = config["route"]["rules"].as_array().unwrap();
                assert_eq!(rules[0] == json!({"ip_version": 6, "action": "reject"}), !prefer);
                assert_eq!(
                    rules.iter().find(|rule| rule["action"] == "resolve").map(|rule| &rule["strategy"]),
                    (!fake_ip).then_some(&json!(strategy))
                );
                let dns_rules = config["dns"]["rules"].as_array().unwrap();
                assert_eq!(dns_rules[0]["query_type"] == "AAAA", !prefer);
                assert_eq!(
                    dns_rules.iter().find(|rule| rule["server"] == "fakeip").map(|rule| &rule["query_type"]),
                    fake_ip.then_some(&json!("A"))
                );
            }
        }
        std::fs::remove_file(config_path).unwrap();
    }

    #[tokio::test]
    async fn windows_tunnel_uses_google_doh_until_user_selects_another_resolver() {
        let config_path = std::env::temp_dir().join(format!("securevpn-dns-test-{}.json", std::process::id()));
        let mut profile = json!({"protocol":"vless","serverAddress":"192.0.2.1","port":443,
            "bypassIranRoutes":true,
            "singboxConfig":{"uuid":"00000000-0000-4000-8000-000000000001","transport":"tcp"}});
        build_singbox_config(&profile, &config_path).await.unwrap();
        let contents = std::fs::read_to_string(&config_path).unwrap();
        std::fs::remove_file(&config_path).unwrap();
        let config: Value = serde_json::from_str(&contents).unwrap();
        assert_eq!(config["dns"]["final"], "proxy-dns");
        assert_eq!(config["dns"]["servers"][1], json!({
            "type":"https","tag":"proxy-dns","server":"8.8.8.8",
            "server_port":443,"path":"/dns-query","detour":"proxy"
        }));
        let dns_rules = config["dns"]["rules"].as_array().unwrap();
        assert!(!dns_rules.iter().any(|rule| rule["server"] == "fakeip"));
        let route_rules = config["route"]["rules"].as_array().unwrap();
        let bypass_gov = route_rules.iter().position(|rule| rule["domain_suffix"] == json!([".gov.ir", ".shaparak.ir"])).unwrap();
        let resolve = route_rules.iter().position(|rule| rule["action"] == "resolve").unwrap();
        let bypass_iran_ip = route_rules.iter().position(|rule| {
            rule["rule_set"].as_array().is_some_and(|a| a.contains(&json!("geoip-ir")))
        }).unwrap();
        assert!(bypass_gov < resolve);
        assert!(resolve < bypass_iran_ip);

        profile["tunnelDnsUrl"] = json!("https://resolver.example.com:8443/query?name=default");
        profile["tunnelDnsFakeIp"] = json!(true);
        build_singbox_config(&profile, &config_path).await.unwrap();
        let contents = std::fs::read_to_string(&config_path).unwrap();
        std::fs::remove_file(&config_path).unwrap();
        let config: Value = serde_json::from_str(&contents).unwrap();
        let resolver = &config["dns"]["servers"][1];
        assert_eq!(resolver["server"], "resolver.example.com");
        assert_eq!(resolver["server_port"], 8443);
        assert_eq!(resolver["path"], "/query?name=default");
        assert_eq!(resolver["domain_resolver"], "direct-dns");
        assert!(config["dns"]["rules"].as_array().unwrap().iter().any(|rule| rule["server"] == "fakeip"));

        for invalid in ["https:resolver.example.com", "http://resolver.example.com", "https://user:pwd@resolver.example.com", "https://resolver.example.com:0", "https://resolver.example.com/#"] {
            assert!(tunnel_dns_server(invalid).is_err());
        }
    }

    #[test]
    fn dns_failure_never_creates_hostname_cidr_and_ipv6_uses_host_prefix() {
        assert_eq!(server_cidr("s1.rahanetmci.com"), None);
        assert_eq!(server_cidr("91.107.158.74"), Some("91.107.158.74/32".into()));
        assert_eq!(server_cidr("2001:db8::1"), Some("2001:db8::1/128".into()));
        assert_eq!(server_direct_rules("s1.rahanetmci.com", "s1.rahanetmci.com"),
            vec![json!({ "domain": ["s1.rahanetmci.com"], "outbound": "direct" })]);
        assert_eq!(server_direct_rules("example.com", "2001:db8::1")[1]["ip_cidr"], json!(["2001:db8::1/128"]));
    }

    #[test]
    fn fatal_connection_errors_are_not_hidden_by_noise_filter() {
        assert!(!is_noisy_singbox_log("FATAL initialize router: context deadline exceeded"));
        assert!(is_noisy_singbox_log("connection download: context canceled"));
    }

    #[tokio::test]
    async fn ech_bootstraps_directly_before_proxy_dns_and_gecko_sizes_survive() {
        let mut profile = json!({"protocol":"vless","serverAddress":"192.0.2.1","port":443,
            "singboxConfig":{"uuid":"00000000-0000-4000-8000-000000000001","transport":"xhttp",
                "security":"tls","mode":"packet-up","ech":"cloudflare-ech.com+udp://1.1.1.1"}});
        let (_, _, outbound) = build_singbox_outbound(&profile).await.unwrap();
        assert_eq!(outbound["tls"]["ech"]["query_server_name"], "cloudflare-ech.com");
        let mut config = json!({"dns":{"servers":[],"rules":[{"query_type":["A"],"server":"fakeip"}]}});
        configure_ech_dns(&mut config, &[profile.clone(), profile.clone()]).unwrap();
        assert_eq!(config["dns"]["servers"].as_array().unwrap().len(), 1);
        assert!(config["dns"]["servers"][0].get("detour").is_none());
        assert_eq!(config["dns"]["servers"][0]["server"], "1.1.1.1");
        assert_eq!(config["dns"]["rules"][0]["domain"], json!(["cloudflare-ech.com"]));
        assert_eq!(config["dns"]["rules"][1]["server"], "fakeip");
        assert!(ech_resolver(&json!({"ech":"example.com+file:///tmp/key"})).is_err());
        profile["protocol"] = json!("hysteria2");
        profile["singboxConfig"] = json!({"uuid":"test","security":"tls","hysteriaObfs":"gecko",
            "hysteriaObfsPassword":"test","hysteriaObfsMinPacketSize":600,"hysteriaObfsMaxPacketSize":1300});
        let (_, _, outbound) = build_singbox_outbound(&profile).await.unwrap();
        assert_eq!(outbound["obfs"]["type"], "gecko");
        assert_eq!(outbound["obfs"]["min_packet_size"], 600);
        assert_eq!(outbound["obfs"]["max_packet_size"], 1300);
        profile["singboxConfig"]["hysteriaObfsMinPacketSize"] = json!(1400);
        assert!(build_singbox_outbound(&profile).await.is_err());
    }

    #[tokio::test]
    async fn encrypted_vless_keeps_key_and_ws_only_negotiates_http11() {
        let mut profile = json!({"protocol":"vless","serverAddress":"192.0.2.1","port":2053,
            "singboxConfig":{"uuid":"00000000-0000-4000-8000-000000000001","transport":"ws",
                "security":"tls","sni":"example.com","alpn":["h2","http/1.1","h3"],
                "encryption":"mlkem768x25519plus.native.0rtt.test-key"}});
        let (_, _, outbound) = build_singbox_outbound(&profile).await.unwrap();
        assert_eq!(outbound["encryption"], profile["singboxConfig"]["encryption"]);
        assert_eq!(outbound["tls"]["alpn"], json!(["http/1.1"]));
        for transport in ["httpupgrade", "tcp", "xhttp"] {
            profile["singboxConfig"]["transport"] = json!(transport);
            let (_, _, outbound) = build_singbox_outbound(&profile).await.unwrap();
            assert_eq!(outbound["encryption"], profile["singboxConfig"]["encryption"]);
            if transport == "httpupgrade" { assert_eq!(outbound["tls"]["alpn"], json!(["http/1.1"])); }
            else { assert_eq!(outbound["tls"]["alpn"], profile["singboxConfig"]["alpn"]); }
        }
        profile["singboxConfig"]["encryption"] = json!("none");
        let (_, _, outbound) = build_singbox_outbound(&profile).await.unwrap();
        assert!(outbound.get("encryption").is_none());
        profile["protocol"] = json!("vmess");
        profile["singboxConfig"]["encryption"] = json!("auto");
        let (_, _, outbound) = build_singbox_outbound(&profile).await.unwrap();
        assert_eq!(outbound["security"], "auto");
        assert!(outbound.get("encryption").is_none());
    }

    #[tokio::test]
    async fn xhttp_keeps_subscription_padding_and_explicit_mode_wins() {
        let mut profile = json!({"protocol":"vless","serverAddress":"192.0.2.1","port":443,
            "singboxConfig":{"uuid":"test-user","transport":"xhttp","security":"tls",
                "mode":"packet-up","extra":{"mode":"auto","xPaddingBytes":"100-1000"}}});
        let (_, _, outbound) = build_singbox_outbound(&profile).await.unwrap();
        assert_eq!(outbound["transport"]["mode"], "packet-up");
        assert_eq!(outbound["transport"]["x_padding_bytes"], "100-1000");
        profile["singboxConfig"]["extra"]["xPaddingBytes"] = json!("invalid");
        assert!(build_singbox_outbound(&profile).await.is_err());
    }

    #[tokio::test]
    #[ignore = "Local private fixture export; does not start a VPN or change system proxy"]
    async fn diagnostics_export_profiles() {
        let fixture = std::env::var("SECUREVPN_DIAGNOSTICS_FIXTURE").expect("fixture path");
        let directory = PathBuf::from(std::env::var("SECUREVPN_DIAGNOSTICS_OUTPUT").expect("output directory"));
        let profiles: Vec<Value> = serde_json::from_str(&std::fs::read_to_string(fixture).unwrap()).unwrap();
        std::fs::create_dir_all(&directory).unwrap();
        for (index, profile) in profiles.iter().enumerate() {
            assert_ne!(profile["name"], "Direct-To-Server", "Excluded by user");
            build_singbox_config(profile, &directory.join(format!("full-{}.private.json", index))).await.unwrap();
        }
        let map = build_singbox_batch_test_config(&profiles, &directory.join("batch.private.json"), 23100).await.unwrap();
        std::fs::write(directory.join("port-map.private.json"), serde_json::to_string(&map).unwrap()).unwrap();
        println!("Exported {} full configurations and {} isolated proxy routes", profiles.len(), map.len());
    }

    #[test]
    fn test_unescape_percent_encoding() {
        assert_eq!(unescape_percent_encoding("%2F%3Fed%3D2048"), "/?ed=2048");
        assert_eq!(unescape_percent_encoding("/mypath"), "/mypath");
        assert_eq!(unescape_percent_encoding("/"), "/");
    }

    #[tokio::test]
    async fn test_germany_vless_ws_alpn_and_host() {
        let profile = json!({
            "id": "de-1",
            "protocol": "vless",
            "serverAddress": "104.21.58.52",
            "port": 443,
            "singboxConfig": {
                "uuid": "cced80e7-6419-494c-9032-940e9e372663",
                "transport": "ws",
                "security": "tls",
                "sni": "ovh.rahanetmci.com",
                "host": "", // host is empty in subscription link
                "alpn": ["h2"], // link erroneously specifies h2
                "path": "/?ed=2048"
            }
        });

        let (_, _, outbound) = build_singbox_outbound_with_tag(&profile, "proxy-de").await.unwrap();

        // ALPN must be http/1.1 for WebSocket, never pure h2
        let alpn = outbound["tls"]["alpn"].as_array().unwrap();
        assert_eq!(alpn, &vec![json!("http/1.1")]);

        // Host header must NOT be empty string; it must fall back to sni
        let host = outbound["transport"]["headers"]["Host"].as_str().unwrap();
        assert_eq!(host, "ovh.rahanetmci.com");

        // Path must have ed stripped, and max_early_data set
        let path = outbound["transport"]["path"].as_str().unwrap();
        assert_eq!(path, "/");
        assert_eq!(outbound["transport"]["max_early_data"], json!(2048));
        assert_eq!(outbound["transport"]["early_data_header_name"], json!("Sec-WebSocket-Protocol"));
    }

    #[tokio::test]
    async fn test_georgia_vless_xhttp_alpn_and_host() {
        let profile = json!({
            "id": "georgia-1",
            "protocol": "vless",
            "serverAddress": "tr4.rahanetmci.com",
            "port": 443,
            "singboxConfig": {
                "uuid": "cced80e7-6419-494c-9032-940e9e372663",
                "transport": "xhttp",
                "security": "tls",
                "sni": "tr4.rahanetmci.com",
                "host": "",
                "path": "/",
                "mode": "auto"
            }
        });

        let (_, _, outbound) = build_singbox_outbound_with_tag(&profile, "proxy-georgia").await.unwrap();

        // XHTTP uses h2 ALPN
        let alpn = outbound["tls"]["alpn"].as_array().unwrap();
        assert_eq!(alpn, &vec![json!("h2")]);

        // Host must fall back to sni
        let host = outbound["transport"]["host"].as_str().unwrap();
        assert_eq!(host, "tr4.rahanetmci.com");
        assert_eq!(outbound["transport"]["mode"], "auto");
    }

    #[tokio::test]
    async fn test_ws_without_early_data() {
        let profile = json!({
            "id": "ws-plain",
            "protocol": "vless",
            "serverAddress": "1.2.3.4",
            "port": 443,
            "singboxConfig": {
                "uuid": "uuid",
                "transport": "ws",
                "security": "tls",
                "sni": "example.com",
                "path": "/ws-path"
            }
        });

        let (_, _, outbound) = build_singbox_outbound_with_tag(&profile, "proxy-plain").await.unwrap();

        assert_eq!(outbound["transport"]["path"], "/ws-path");
        assert!(outbound["transport"].get("max_early_data").is_none());
        assert!(outbound["transport"].get("early_data_header_name").is_none());
    }

    #[tokio::test]
    #[ignore]
    async fn test_live_real_delay_germany_and_georgia() {
        let de_profile = json!({
            "id": "live-de",
            "protocol": "vless",
            "serverAddress": "104.21.58.52",
            "port": 443,
            "singboxConfig": {
                "uuid": "cced80e7-6419-494c-9032-940e9e372663",
                "transport": "ws",
                "security": "tls",
                "sni": "ovh.rahanetmci.com",
                "host": "",
                "alpn": ["h2"],
                "path": "/"
            }
        });

        let geo_profile = json!({
            "id": "live-geo",
            "protocol": "vless",
            "serverAddress": "tr4.rahanetmci.com",
            "port": 443,
            "singboxConfig": {
                "uuid": "cced80e7-6419-494c-9032-940e9e372663",
                "transport": "xhttp",
                "security": "tls",
                "sni": "tr4.rahanetmci.com",
                "host": "",
                "path": "/",
                "mode": "auto"
            }
        });

        let az_profile = json!({
            "id": "live-az",
            "protocol": "vless",
            "serverAddress": "tr5.rahanetmci.com",
            "port": 443,
            "singboxConfig": {
                "uuid": "cced80e7-6419-494c-9032-940e9e372663",
                "transport": "xhttp",
                "security": "tls",
                "sni": "tr5.rahanetmci.com",
                "host": "",
                "path": "/",
                "mode": "auto"
            }
        });

        let us_profile = json!({
            "id": "live-us",
            "protocol": "vless",
            "serverAddress": "us4.rahanetmci.com",
            "port": 443,
            "singboxConfig": {
                "uuid": "cced80e7-6419-494c-9032-940e9e372663",
                "transport": "xhttp",
                "security": "tls",
                "sni": "us4.rahanetmci.com",
                "host": "",
                "path": "/",
                "mode": "auto"
            }
        });

        let temp_dir = std::env::temp_dir();
        let cfg_path = temp_dir.join("sb-live-test.json");
        let port_map = build_singbox_batch_test_config(&[de_profile, geo_profile, az_profile, us_profile], &cfg_path, 19888).await.unwrap();
        assert_eq!(port_map.len(), 4);

        let bin_path = std::path::PathBuf::from(r"..\resources\singbox\sing-box.exe");
        if !bin_path.exists() {
            println!("sing-box binary not found at {:?}, skipping live test", bin_path);
            let _ = std::fs::remove_file(&cfg_path);
            return;
        }

        let mut cmd = tokio::process::Command::new(&bin_path);
        cmd.args(["run", "-c", cfg_path.to_str().unwrap()]);
        let mut child = match cmd.spawn() {
            Ok(c) => c,
            Err(e) => {
                println!("Cannot spawn sing-box: {}, skipping live test", e);
                let _ = std::fs::remove_file(&cfg_path);
                return;
            }
        };

        // Wait for port 19888 to be ready
        let mut ready = false;
        for _ in 0..40 {
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
            if std::net::TcpStream::connect(("127.0.0.1", 19888)).is_ok() {
                ready = true;
                break;
            }
        }
        assert!(ready, "sing-box failed to start test listeners");

        let test_url = "https://www.google.com/generate_204";

        for (id, port) in port_map {
            let proxy_url = format!("http://127.0.0.1:{}", port);
            let proxy = reqwest::Proxy::all(&proxy_url).unwrap();
            let client = reqwest::Client::builder()
                .proxy(proxy)
                .timeout(std::time::Duration::from_millis(4000))
                .connect_timeout(std::time::Duration::from_millis(3500))
                .build()
                .unwrap();

            let mut latencies = Vec::new();
            for i in 0..2 {
                let start = std::time::Instant::now();
                match client.get(test_url).send().await {
                    Ok(resp) => {
                        let s = resp.status();
                        let _ = resp.text().await;
                        let elapsed = start.elapsed().as_millis() as i64;
                        println!("Reqwest {} attempt {}: status {}, elapsed {} ms", id, i, s, elapsed);
                        if s.as_u16() == 204 || s.is_success() {
                            latencies.push(elapsed);
                        }
                    }
                    Err(e) => {
                        println!("Reqwest {} attempt {} err: {}", id, i, e);
                        break;
                    }
                }
                tokio::time::sleep(std::time::Duration::from_millis(50)).await;
            }

            let min_ms = latencies.iter().copied().min().unwrap_or(-1);
            println!("Profile {} reqwest min latency: {} ms", id, min_ms);
            assert!(min_ms > 0, "Profile {} failed real delay test", id);
        }

        let _ = child.kill().await;
        let _ = std::fs::remove_file(&cfg_path);
    }

    #[tokio::test]
    async fn dual_core_tun_bridge_config_validates_with_bundled_singbox_and_excludes_loopback_and_server() {
        let config_path = std::env::temp_dir().join(format!("securevpn-dual-bridge-{}.json", std::process::id()));
        let profile = json!({
            "protocol": "vless",
            "serverAddress": "cdn.example.com",
            "port": 443,
            "vpnCore": "xray",
            "bypassPrivateIps": false,
            "singboxConfig": {
                "uuid": "00000000-0000-4000-8000-000000000001",
                "transport": "xhttp",
                "security": "tls"
            }
        });
        build_singbox_config_with_upstream(
            &profile,
            &config_path,
            Some((
                "cdn.example.com".into(),
                "198.51.100.42".into(),
                20810,
                Some(("dl.example.com".into(), "198.51.100.99".into())),
            )),
        )
        .await
        .unwrap();

        let bundled_core = Path::new(env!("CARGO_MANIFEST_DIR")).join("../resources/singbox/sing-box.exe");
        if bundled_core.is_file() {
            let check = Command::new(&bundled_core)
                .args(["check", "-c"])
                .arg(&config_path)
                .output()
                .await
                .unwrap();
            assert!(check.status.success(), "{}", String::from_utf8_lossy(&check.stderr));
        }

        let config: Value = serde_json::from_slice(&std::fs::read(&config_path).unwrap()).unwrap();
        assert_eq!(config["outbounds"][0]["type"], "socks");
        assert_eq!(config["outbounds"][0]["server"], "127.0.0.1");
        assert_eq!(config["outbounds"][0]["server_port"], 20810);
        let excluded = config["inbounds"][0]["route_exclude_address"].as_array().unwrap();
        assert!(excluded.contains(&json!("127.0.0.1/32")));
        assert!(excluded.contains(&json!("198.51.100.42/32")));
        assert!(excluded.contains(&json!("198.51.100.99/32")));
        let _ = std::fs::remove_file(&config_path);
    }

    #[tokio::test]
    async fn precision_iran_routing_avoids_blanket_ir_bypass_and_validates_with_singbox_in_real_and_fakeip_modes() {
        let bundled_core = Path::new(env!("CARGO_MANIFEST_DIR")).join("../resources/singbox/sing-box.exe");
        for fake_ip in [false, true] {
            let config_path = std::env::temp_dir().join(format!(
                "securevpn-iran-precision-{}-{}.json",
                fake_ip,
                std::process::id()
            ));
            let profile = json!({
                "protocol": "vless",
                "serverAddress": "198.51.100.10",
                "port": 443,
                "bypassIranRoutes": true,
                "bypassPrivateIps": true,
                "tunnelDnsFakeIp": fake_ip,
                "singboxConfig": {
                    "uuid": "00000000-0000-4000-8000-000000000001",
                    "transport": "ws",
                    "security": "tls",
                    "sni": "cdn.example.com"
                }
            });
            build_singbox_config(&profile, &config_path).await.unwrap();

            if bundled_core.is_file() {
                let check = Command::new(&bundled_core)
                    .args(["check", "-c"])
                    .arg(&config_path)
                    .output()
                    .await
                    .unwrap();
                assert!(
                    check.status.success(),
                    "sing-box check failed (fake_ip={fake_ip}): {}",
                    String::from_utf8_lossy(&check.stderr)
                );
            }

            let config: Value = serde_json::from_slice(&std::fs::read(&config_path).unwrap()).unwrap();
            let route_rules = config["route"]["rules"].as_array().unwrap();
            // Must NEVER contain blanket ".ir" direct route!
            assert!(
                !route_rules.iter().any(|r| {
                    r.get("outbound").and_then(Value::as_str) == Some("direct")
                        && r.get("domain_suffix")
                            .and_then(Value::as_array)
                            .is_some_and(|arr| arr.iter().any(|s| s == ".ir" || s == "ir"))
                }),
                "Blanket .ir direct route must be removed so foreign-hosted .ir stays on VPN"
            );
            // Must contain Tier 1 critical gov/bank/payment rule_set + .gov.ir/.shaparak.ir direct route
            assert!(route_rules.iter().any(|r| {
                r.get("outbound").and_then(Value::as_str) == Some("direct")
                    && r.get("rule_set")
                        .and_then(Value::as_array)
                        .is_some_and(|arr| arr.contains(&json!("geosite-gov-ir")) && arr.contains(&json!("geosite-payment-ir")))
            }));
            // Must contain IP-based Iran + domestic CDN rule_set direct route
            assert!(route_rules.iter().any(|r| {
                r.get("outbound").and_then(Value::as_str) == Some("direct")
                    && r.get("rule_set")
                        .and_then(Value::as_array)
                        .is_some_and(|arr| arr.contains(&json!("geoip-ir")) && arr.contains(&json!("geoip-arvancloud")))
            }));
            // Must contain sing-box 1.14 evaluate + match_response + respond DNS verification
            let dns_rules = config["dns"]["rules"].as_array().unwrap();
            assert!(dns_rules.iter().any(|r| {
                r.get("action").and_then(Value::as_str) == Some("evaluate")
                    && r.get("server").and_then(Value::as_str) == Some("direct-dns")
            }));
            assert!(dns_rules.iter().any(|r| {
                r.get("action").and_then(Value::as_str) == Some("respond")
                    && r.get("type").and_then(Value::as_str) == Some("logical")
            }));

            let _ = std::fs::remove_file(&config_path);
        }
    }

    #[tokio::test]
    async fn system_proxy_mode_omits_tun_and_validates_with_bundled_singbox() {
        let bundled_core = Path::new(env!("CARGO_MANIFEST_DIR")).join("../resources/singbox/sing-box.exe");
        for use_xray_bridge in [false, true] {
            let config_path = std::env::temp_dir().join(format!(
                "securevpn-sysproxy-test-{}-{}.json",
                std::process::id(),
                use_xray_bridge
            ));
            let profile = json!({
                "protocol": "vless",
                "serverAddress": "192.0.2.1",
                "port": 443,
                "connectionMode": "proxy",
                "bypassIranRoutes": true,
                "bypassPrivateIps": true,
                "tunnelDnsFakeIp": true,
                "singboxConfig": {
                    "uuid": "00000000-0000-4000-8000-000000000001",
                    "transport": "tcp",
                    "security": "tls"
                }
            });
            let upstream = if use_xray_bridge {
                Some(("192.0.2.1".to_string(), "192.0.2.1".to_string(), 20810u16, None))
            } else {
                None
            };
            build_singbox_config_with_upstream(&profile, &config_path, upstream).await.unwrap();
            if bundled_core.is_file() {
                let check = Command::new(&bundled_core)
                    .args(["check", "-c"])
                    .arg(&config_path)
                    .output()
                    .await
                    .unwrap();
                assert!(
                    check.status.success(),
                    "sing-box check failed (proxy mode, xray_bridge={use_xray_bridge}): {}",
                    String::from_utf8_lossy(&check.stderr)
                );
            }
            let config: Value = serde_json::from_slice(&std::fs::read(&config_path).unwrap()).unwrap();
            let inbounds = config["inbounds"].as_array().unwrap();
            assert_eq!(inbounds.len(), 1, "System proxy mode must only create mixed-in (no TUN)");
            assert_eq!(inbounds[0]["type"], "mixed");
            assert_eq!(inbounds[0]["listen_port"], crate::system_proxy::APP_PROXY_PORT);
            assert_eq!(config["experimental"]["cache_file"]["store_fakeip"], false);
            assert!(
                !config["dns"]["servers"].as_array().unwrap().iter().any(|s| s["type"] == "fakeip"),
                "System proxy mode must not configure FakeIP"
            );
            let _ = std::fs::remove_file(&config_path);
        }
    }

    #[tokio::test]
    async fn phase1_protocols_and_adblock_validate_with_bundled_singbox() {
        let bundled_core = Path::new(env!("CARGO_MANIFEST_DIR")).join("../resources/singbox/sing-box.exe");
        let profiles = vec![
            json!({
                "id": "hy2-mport",
                "protocol": "hysteria2",
                "serverAddress": "192.0.2.1",
                "port": 443,
                "blockAds": true,
                "blockMalware": true,
                "singboxConfig": {
                    "uuid": "secret-pass",
                    "sni": "example.com",
                    "hysteriaMport": "2000-3000,4000-4500",
                    "security": "tls"
                }
            }),
            json!({
                "id": "tuic-1",
                "protocol": "tuic",
                "serverAddress": "192.0.2.2",
                "port": 8443,
                "blockAds": true,
                "singboxConfig": {
                    "uuid": "00000000-0000-4000-8000-000000000001",
                    "tuicPassword": "secret",
                    "congestionControl": "bbr",
                    "udpRelayMode": "native",
                    "sni": "tuic.example.com",
                    "alpn": ["h3"],
                    "security": "tls"
                }
            }),
            json!({
                "id": "anytls-1",
                "protocol": "anytls",
                "serverAddress": "192.0.2.3",
                "port": 443,
                "blockMalware": true,
                "singboxConfig": {
                    "uuid": "anytls-secret",
                    "sni": "any.example.com",
                    "fingerprint": "chrome",
                    "security": "tls"
                }
            }),
            json!({
                "id": "wg-1",
                "protocol": "wireguard",
                "serverAddress": "192.0.2.4",
                "port": 51820,
                "bypassIranRoutes": true,
                "blockAds": true,
                "blockMalware": true,
                "singboxConfig": {
                    "wgPrivateKey": "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
                    "wgPublicKey": "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
                    "wgAddress": ["172.16.0.2/32", "fd00::2/128"],
                    "wgReserved": [1, 2, 3],
                    "wgMtu": 1280
                }
            }),
        ];

        for (idx, p) in profiles.iter().enumerate() {
            let config_path = std::env::temp_dir().join(format!("securevpn-p1-proto-{}-{}.json", std::process::id(), idx));
            build_singbox_config(p, &config_path).await.unwrap();
            if bundled_core.is_file() {
                let check = Command::new(&bundled_core).args(["check", "-c"]).arg(&config_path).output().await.unwrap();
                assert!(check.status.success(), "sing-box check failed for {}: {}", p["id"], String::from_utf8_lossy(&check.stderr));
            }
            let cfg: Value = serde_json::from_slice(&std::fs::read(&config_path).unwrap()).unwrap();
            if p["protocol"] == "wireguard" {
                assert_eq!(cfg["endpoints"][0]["type"], "wireguard");
                assert_eq!(cfg["endpoints"][0]["tag"], "proxy");
                assert_eq!(cfg["route"]["rule_set"].as_array().unwrap().len(), 18);
            }
            if p["protocol"] == "tuic" {
                assert_eq!(cfg["route"]["rule_set"].as_array().unwrap().len(), 3);
            }
            let _ = std::fs::remove_file(&config_path);
        }

        let batch_path = std::env::temp_dir().join(format!("securevpn-p1-batch-{}.json", std::process::id()));
        let ports = build_singbox_batch_test_config(&profiles, &batch_path, 15200).await.unwrap();
        assert_eq!(ports.len(), 4);
        if bundled_core.is_file() {
            let check = Command::new(&bundled_core).args(["check", "-c"]).arg(&batch_path).output().await.unwrap();
            assert!(check.status.success(), "sing-box batch check failed: {}", String::from_utf8_lossy(&check.stderr));
        }
        let _ = std::fs::remove_file(&batch_path);
    }

    #[tokio::test]
    async fn phase2_urltest_failover_validates_with_bundled_singbox() {
        let bundled_core = Path::new(env!("CARGO_MANIFEST_DIR")).join("../resources/singbox/sing-box.exe");
        let n1 = json!({
            "id": "node-vless",
            "protocol": "vless",
            "serverAddress": "192.0.2.50",
            "port": 443,
            "singboxConfig": {
                "uuid": "00000000-0000-4000-8000-000000000050",
                "transport": "tcp",
                "security": "tls",
                "sni": "a.example.com"
            }
        });
        let n2 = json!({
            "id": "node-tuic",
            "protocol": "tuic",
            "serverAddress": "192.0.2.51",
            "port": 8443,
            "singboxConfig": {
                "uuid": "00000000-0000-4000-8000-000000000051",
                "tuicPassword": "pw",
                "congestionControl": "bbr",
                "udpRelayMode": "native",
                "sni": "b.example.com"
            }
        });
        let n3 = json!({
            "id": "node-wg",
            "protocol": "wireguard",
            "serverAddress": "192.0.2.52",
            "port": 2408,
            "singboxConfig": {
                "wgPrivateKey": "gA8Q2sL9zT4nV7bC1xE6rM0wK5jH3pF8yD2uN4vB9mQ=",
                "wgPublicKey": "bF3kM9pW2xL7vN4qT8rH1cJ5yD6sA0eG3uZ8wB2nK4Y=",
                "wgAddress": ["172.16.0.2/32"],
                "wgReserved": [1, 2, 3],
                "wgMtu": 1280
            }
        });
        let mut primary = n1.clone();
        primary["autoFailover"] = json!(true);
        primary["failoverProfiles"] = json!([n1, n2, n3]);

        let config_path = std::env::temp_dir().join(format!("securevpn-p2-urltest-{}.json", std::process::id()));
        build_singbox_config(&primary, &config_path).await.unwrap();
        if bundled_core.is_file() {
            let check = Command::new(&bundled_core).args(["check", "-c"]).arg(&config_path).output().await.unwrap();
            assert!(check.status.success(), "sing-box urltest check failed: {}", String::from_utf8_lossy(&check.stderr));
        }
        let cfg: Value = serde_json::from_slice(&std::fs::read(&config_path).unwrap()).unwrap();
        let outs = cfg["outbounds"].as_array().unwrap();
        let urltest = outs.iter().find(|o| o["type"] == "urltest" && o["tag"] == "proxy").unwrap();
        assert_eq!(urltest["outbounds"], json!(["node-0", "node-1", "node-2"]));
        assert_eq!(urltest["interrupt_exist_connections"], false);
        assert_eq!(cfg["endpoints"][0]["tag"], "node-2");
        let excludes = cfg["inbounds"][0]["route_exclude_address"].as_array().unwrap();
        assert!(excludes.contains(&json!("192.0.2.50/32")));
        assert!(excludes.contains(&json!("192.0.2.51/32")));
        assert!(excludes.contains(&json!("192.0.2.52/32")));
        let _ = std::fs::remove_file(&config_path);
    }

    #[tokio::test]
    async fn phase3_tls_fragment_and_proxy_chaining_validate_with_bundled_singbox() {
        let bundled_core = Path::new(env!("CARGO_MANIFEST_DIR")).join("../resources/singbox/sing-box.exe");
        let entry_vless = json!({
            "id": "entry-vless",
            "protocol": "vless",
            "serverAddress": "192.0.2.60",
            "port": 443,
            "singboxConfig": {
                "uuid": "00000000-0000-4000-8000-000000000060",
                "transport": "ws",
                "path": "/ws",
                "security": "tls",
                "sni": "entry.example.com"
            }
        });
        let exit_warp = json!({
            "id": "exit-warp",
            "protocol": "wireguard",
            "serverAddress": "162.159.192.1",
            "port": 2408,
            "tlsFragment": true,
            "tlsFragmentFallbackDelay": "500ms",
            "tlsRecordFragment": true,
            "chainEntryProfile": entry_vless,
            "singboxConfig": {
                "wgPrivateKey": "gA8Q2sL9zT4nV7bC1xE6rM0wK5jH3pF8yD2uN4vB9mQ=",
                "wgPublicKey": "bF3kM9pW2xL7vN4qT8rH1cJ5yD6sA0eG3uZ8wB2nK4Y=",
                "wgAddress": ["172.16.0.2/32"],
                "wgReserved": [5, 6, 7],
                "wgMtu": 1280
            }
        });

        let config_path = std::env::temp_dir().join(format!("securevpn-p3-chain-{}.json", std::process::id()));
        build_singbox_config(&exit_warp, &config_path).await.unwrap();
        if bundled_core.is_file() {
            let check = Command::new(&bundled_core).args(["check", "-c"]).arg(&config_path).output().await.unwrap();
            assert!(check.status.success(), "sing-box phase3 check failed: {}", String::from_utf8_lossy(&check.stderr));
        }
        let cfg: Value = serde_json::from_slice(&std::fs::read(&config_path).unwrap()).unwrap();
        assert_eq!(cfg["endpoints"][0]["tag"], "proxy");
        assert_eq!(cfg["endpoints"][0]["detour"], "chain-entry");
        let entry = cfg["outbounds"].as_array().unwrap().iter().find(|o| o["tag"] == "chain-entry").unwrap();
        assert_eq!(entry["tls"]["fragment"], true);
        assert_eq!(entry["tls"]["fragment_fallback_delay"], "500ms");
        assert_eq!(entry["tls"]["record_fragment"], true);
        let excludes = cfg["inbounds"][0]["route_exclude_address"].as_array().unwrap();
        assert!(excludes.contains(&json!("192.0.2.60/32")));
        let _ = std::fs::remove_file(&config_path);
    }

    #[tokio::test]
    async fn phase4_split_tunnel_and_allow_lan_validate_with_bundled_singbox() {
        let bundled_core = Path::new(env!("CARGO_MANIFEST_DIR")).join("../resources/singbox/sing-box.exe");

        // 1. Exclude mode + Allow LAN
        let exclude_profile = json!({
            "id": "p4-exclude",
            "protocol": "vless",
            "serverAddress": "192.0.2.70",
            "port": 443,
            "allowLan": true,
            "lanProxyPort": 10809,
            "splitTunnelMode": "exclude",
            "splitTunnelApps": ["chrome.exe", "C:\\Games\\valorant.exe"],
            "singboxConfig": {
                "uuid": "00000000-0000-4000-8000-000000000070",
                "transport": "tcp",
                "security": "tls",
                "sni": "p4.example.com"
            }
        });
        let p_excl = std::env::temp_dir().join(format!("securevpn-p4-excl-{}.json", std::process::id()));
        build_singbox_config(&exclude_profile, &p_excl).await.unwrap();
        if bundled_core.is_file() {
            let check = Command::new(&bundled_core).args(["check", "-c"]).arg(&p_excl).output().await.unwrap();
            assert!(check.status.success(), "sing-box p4 exclude check failed: {}", String::from_utf8_lossy(&check.stderr));
        }
        let cfg_e: Value = serde_json::from_slice(&std::fs::read(&p_excl).unwrap()).unwrap();
        assert_eq!(cfg_e["route"]["final"], "proxy");
        let lan_in = cfg_e["inbounds"].as_array().unwrap().iter().find(|i| i["tag"] == "lan-in").unwrap();
        assert_eq!(lan_in["listen"], "0.0.0.0");
        assert_eq!(lan_in["listen_port"], 10809);
        let rules_e = cfg_e["route"]["rules"].as_array().unwrap();
        assert!(rules_e.iter().any(|r| r["process_name"] == json!(["chrome.exe"]) && r["outbound"] == "direct"));
        assert!(rules_e.iter().any(|r| r["process_path"] == json!(["C:\\Games\\valorant.exe"]) && r["outbound"] == "direct"));
        let _ = std::fs::remove_file(&p_excl);

        // 2. Include-only mode + Allow LAN
        let include_profile = json!({
            "id": "p4-include",
            "protocol": "vless",
            "serverAddress": "192.0.2.71",
            "port": 443,
            "allowLan": true,
            "lanProxyPort": 10808,
            "splitTunnelMode": "include",
            "splitTunnelApps": ["telegram", "firefox.exe"],
            "singboxConfig": {
                "uuid": "00000000-0000-4000-8000-000000000071",
                "transport": "tcp",
                "security": "tls",
                "sni": "p4.example.com"
            }
        });
        let p_incl = std::env::temp_dir().join(format!("securevpn-p4-incl-{}.json", std::process::id()));
        build_singbox_config(&include_profile, &p_incl).await.unwrap();
        if bundled_core.is_file() {
            let check = Command::new(&bundled_core).args(["check", "-c"]).arg(&p_incl).output().await.unwrap();
            assert!(check.status.success(), "sing-box p4 include check failed: {}", String::from_utf8_lossy(&check.stderr));
        }
        let cfg_i: Value = serde_json::from_slice(&std::fs::read(&p_incl).unwrap()).unwrap();
        assert_eq!(cfg_i["route"]["final"], "direct");
        let rules_i = cfg_i["route"]["rules"].as_array().unwrap();
        assert!(rules_i.iter().any(|r| r["inbound"] == json!(["mixed-in", "lan-in"]) && r["outbound"] == "proxy"));
        assert!(rules_i.iter().any(|r| r["process_name"] == json!(["telegram.exe", "firefox.exe"]) && r["outbound"] == "proxy"));
        let _ = std::fs::remove_file(&p_incl);
    }

    #[tokio::test]
    async fn cache_file_uses_writable_local_path_and_relay_excludes_entry_from_urltest() {
        let bundled_core = Path::new(env!("CARGO_MANIFEST_DIR")).join("../resources/singbox/sing-box.exe");
        let n1 = json!({
            "id": "exit-de",
            "protocol": "vless",
            "serverAddress": "192.0.2.80",
            "port": 443,
            "singboxConfig": {
                "uuid": "00000000-0000-4000-8000-000000000080",
                "transport": "xhttp",
                "mode": "stream-up",
                "path": "/",
                "security": "tls",
                "sni": "de.example.com"
            }
        });
        let n2 = json!({
            "id": "exit-nl",
            "protocol": "vless",
            "serverAddress": "192.0.2.80",
            "port": 443,
            "singboxConfig": {
                "uuid": "00000000-0000-4000-8000-000000000081",
                "transport": "xhttp",
                "mode": "stream-up",
                "path": "/nl",
                "security": "tls",
                "sni": "nl.example.com"
            }
        });
        let relay_fr = json!({
            "id": "relay-fr",
            "protocol": "vless",
            "serverAddress": "192.0.2.82",
            "port": 443,
            "singboxConfig": {
                "uuid": "00000000-0000-4000-8000-000000000082",
                "transport": "xhttp",
                "mode": "stream-up",
                "path": "/",
                "security": "tls",
                "sni": "fr.example.com"
            }
        });
        let mut primary = n1.clone();
        primary["autoFailover"] = json!(true);
        primary["failoverProfiles"] = json!([n1, n2, relay_fr.clone()]);
        primary["chainEntryProfile"] = relay_fr;

        let config_path = std::env::temp_dir().join(format!("securevpn-relay-urltest-{}.json", std::process::id()));
        build_singbox_config(&primary, &config_path).await.unwrap();
        if bundled_core.is_file() {
            let check = Command::new(&bundled_core).args(["check", "-c"]).arg(&config_path).output().await.unwrap();
            assert!(check.status.success(), "sing-box relay+urltest check failed: {}", String::from_utf8_lossy(&check.stderr));
        }
        let cfg: Value = serde_json::from_slice(&std::fs::read(&config_path).unwrap()).unwrap();
        let cache_path = cfg["experimental"]["cache_file"]["path"].as_str().unwrap();
        assert!(cache_path.ends_with("/SecureVPN/singbox-cache.db"), "unexpected cache_file path: {cache_path}");
        let outs = cfg["outbounds"].as_array().unwrap();
        let urltest = outs.iter().find(|o| o["type"] == "urltest" && o["tag"] == "proxy").unwrap();
        // relay-fr must be excluded from the urltest pool so it does not chain through itself
        assert_eq!(urltest["outbounds"], json!(["node-0", "node-1"]));
        assert_eq!(outs.iter().find(|o| o["tag"] == "node-0").unwrap()["detour"], "chain-entry");
        assert_eq!(outs.iter().find(|o| o["tag"] == "node-1").unwrap()["detour"], "chain-entry");
        assert!(outs.iter().find(|o| o["tag"] == "chain-entry").unwrap().get("detour").is_none());
        // Deduplicated server_domains should only list 192.0.2.80 once
        let dns_domains = cfg["dns"]["rules"][1]["domain"].as_array().unwrap();
        assert_eq!(dns_domains.iter().filter(|d| d.as_str() == Some("192.0.2.80")).count(), 1);
        let _ = std::fs::remove_file(&config_path);
    }
}
