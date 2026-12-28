//! Cross-platform `sing-box` 1.14+ and `Xray-core` 26+ configuration builders.
//! Supports all proxy/tunnel protocols, 3-layer Precision Iran Split Routing (18 `.srs` files),
//! AdBlock, Malware blocking, TLS Fragment anti-DPI, Multi-Hop Relay Chaining, Allow LAN,
//! Per-App Split Tunneling, System Proxy mode, and Linux/Windows TUN mode.

use std::net::IpAddr;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use crate::models::{AppSettings, SingboxProfile, VpnProfile, VpnProtocol};

pub const APP_PROXY_PORT: u16 = 2080;
pub const CLASH_API_PORT: u16 = 9090;
pub const LINUX_TUN_IFACE: &str = "svpn0";

pub const IRAN_DIRECT_SRS_FILES: &[(&str, &str)] = &[
    ("geoip-ir", "geoip-ir.srs"),
    ("geoip-arvancloud", "geoip-arvancloud.srs"),
    ("geoip-derakcloud", "geoip-derakcloud.srs"),
    ("geoip-iranserver", "geoip-iranserver.srs"),
    ("geoip-parspack", "geoip-parspack.srs"),
    ("geosite-category-gov-ir", "geosite-category-gov-ir.srs"),
    ("geosite-category-bank-ir", "geosite-category-bank-ir.srs"),
    ("geosite-category-payment-ir", "geosite-category-payment-ir.srs"),
    ("geosite-category-bourse-ir", "geosite-category-bourse-ir.srs"),
    ("geosite-category-insurance-ir", "geosite-category-insurance-ir.srs"),
    ("geosite-category-ir", "geosite-category-ir.srs"),
];

pub const ADBLOCK_SRS_FILES: &[(&str, &str)] = &[
    ("geosite-category-ads-all", "geosite-category-ads-all.srs"),
    ("geosite-category-ads-ir", "geosite-category-ads-ir.srs"),
    ("geoip-ad", "geoip-ad.srs"),
];

pub const MALWARE_SRS_FILES: &[(&str, &str)] = &[
    ("geoip-malware", "geoip-malware.srs"),
    ("geoip-phishing", "geoip-phishing.srs"),
    ("geosite-cryptominers", "geosite-cryptominers.srs"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveCore {
    Singbox,
    Xray,
}

/// Decides whether `sing-box` alone or `Xray + sing-box` should run for this profile.
pub fn resolve_active_core(profile: &VpnProfile, settings: &AppSettings) -> ActiveCore {
    if !profile.protocol.supports_xray() {
        return ActiveCore::Singbox;
    }
    let is_xhttp = profile
        .singbox_config
        .as_ref()
        .map(|c| c.transport.eq_ignore_ascii_case("xhttp"))
        .unwrap_or(false);
    match settings.vpn_core.to_ascii_lowercase().as_str() {
        "xray" => ActiveCore::Xray,
        "singbox" => {
            if is_xhttp {
                ActiveCore::Xray
            } else {
                ActiveCore::Singbox
            }
        }
        _ => {
            if is_xhttp {
                ActiveCore::Xray
            } else {
                ActiveCore::Singbox
            }
        }
    }
}

pub async fn resolve_host_ipv4(host: &str) -> String {
    if host.parse::<IpAddr>().is_ok() {
        return host.to_string();
    }
    let addr = format!("{host}:443");
    if let Ok(Ok(addrs)) =
        tokio::time::timeout(std::time::Duration::from_secs(3), tokio::net::lookup_host(&addr)).await
    {
        for a in addrs {
            if a.is_ipv4() {
                return a.ip().to_string();
            }
        }
    }
    host.to_string()
}

fn build_tls_object(cfg: &SingboxProfile, server_host: &str, settings: &AppSettings) -> Option<Value> {
    if cfg.security.eq_ignore_ascii_case("none") && cfg.sni.is_none() {
        return None;
    }
    let sni = cfg
        .sni
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(server_host);
    let mut tls = json!({
        "enabled": true,
        "server_name": sni,
        "insecure": cfg.allow_insecure.unwrap_or(false),
    });
    if let Some(ref fp) = cfg.fingerprint {
        if !fp.trim().is_empty() {
            tls["utls"] = json!({ "enabled": true, "fingerprint": fp });
        }
    }
    if let Some(ref alpn) = cfg.alpn {
        if !alpn.is_empty() {
            tls["alpn"] = json!(alpn);
        }
    }
    if cfg.security.eq_ignore_ascii_case("reality") {
        let mut reality = json!({ "enabled": true });
        if let Some(ref pbk) = cfg.public_key {
            reality["public_key"] = json!(pbk);
        }
        if let Some(ref sid) = cfg.short_id {
            reality["short_id"] = json!(sid);
        }
        tls["reality"] = reality;
    }
    if settings.tls_fragment {
        tls["fragment"] = json!(true);
        if !settings.tls_fragment_fallback_delay.trim().is_empty() {
            tls["fragment_fallback_delay"] = json!(settings.tls_fragment_fallback_delay);
        }
    }
    if settings.tls_record_fragment {
        tls["record_fragment"] = json!(true);
    }
    Some(tls)
}

fn build_transport_object(cfg: &SingboxProfile) -> Option<Value> {
    match cfg.transport.to_ascii_lowercase().as_str() {
        "ws" => {
            let mut ws = json!({
                "type": "ws",
                "path": cfg.path.as_deref().unwrap_or("/"),
            });
            if let Some(ref host) = cfg.host {
                if !host.trim().is_empty() {
                    ws["headers"] = json!({ "Host": host });
                }
            }
            Some(ws)
        }
        "grpc" => Some(json!({
            "type": "grpc",
            "service_name": cfg.service_name.as_deref().or(cfg.path.as_deref()).unwrap_or(""),
        })),
        "httpupgrade" => {
            let mut hu = json!({
                "type": "httpupgrade",
                "path": cfg.path.as_deref().unwrap_or("/"),
            });
            if let Some(ref host) = cfg.host {
                if !host.trim().is_empty() {
                    hu["host"] = json!(host);
                }
            }
            Some(hu)
        }
        _ => None,
    }
}

pub fn build_singbox_outbound(
    profile: &VpnProfile,
    tag: &str,
    resolved_ip: &str,
    settings: &AppSettings,
    detour: Option<&str>,
) -> Result<Value, String> {
    let cfg = profile
        .singbox_config
        .as_ref()
        .ok_or_else(|| format!("Profile '{}' is missing protocol config", profile.name))?;

    let server = if !resolved_ip.is_empty() {
        resolved_ip
    } else if !profile.server_address.is_empty() {
        profile.server_address.as_str()
    } else {
        cfg.address.as_str()
    };
    let port = if profile.port > 0 { profile.port } else { cfg.port };

    let mut ob = match profile.protocol {
        VpnProtocol::Vless => {
            let mut v = json!({
                "type": "vless",
                "tag": tag,
                "server": server,
                "server_port": port,
                "uuid": cfg.uuid,
            });
            if let Some(ref flow) = cfg.flow {
                if !flow.trim().is_empty() {
                    v["flow"] = json!(flow);
                }
            }
            if let Some(tls) = build_tls_object(cfg, &profile.server_address, settings) {
                v["tls"] = tls;
            }
            if let Some(tr) = build_transport_object(cfg) {
                v["transport"] = tr;
            }
            v
        }
        VpnProtocol::Vmess => {
            let mut v = json!({
                "type": "vmess",
                "tag": tag,
                "server": server,
                "server_port": port,
                "uuid": cfg.uuid,
                "security": cfg.encryption.as_deref().unwrap_or("auto"),
                "alter_id": 0,
            });
            if let Some(tls) = build_tls_object(cfg, &profile.server_address, settings) {
                v["tls"] = tls;
            }
            if let Some(tr) = build_transport_object(cfg) {
                v["transport"] = tr;
            }
            v
        }
        VpnProtocol::Trojan => {
            let mut v = json!({
                "type": "trojan",
                "tag": tag,
                "server": server,
                "server_port": port,
                "password": cfg.uuid,
            });
            if let Some(tls) = build_tls_object(cfg, &profile.server_address, settings) {
                v["tls"] = tls;
            }
            if let Some(tr) = build_transport_object(cfg) {
                v["transport"] = tr;
            }
            v
        }
        VpnProtocol::Shadowsocks => json!({
            "type": "shadowsocks",
            "tag": tag,
            "server": server,
            "server_port": port,
            "method": cfg.method.as_deref().unwrap_or("aes-256-gcm"),
            "password": cfg.uuid,
        }),
        VpnProtocol::Hysteria2 => {
            let mut v = json!({
                "type": "hysteria2",
                "tag": tag,
                "server": server,
                "server_port": port,
                "password": cfg.uuid,
                "tls": {
                    "enabled": true,
                    "server_name": cfg.sni.as_deref().unwrap_or(&profile.server_address),
                    "insecure": cfg.allow_insecure.unwrap_or(false),
                }
            });
            if let Some(ref obfs) = cfg.hysteria_obfs {
                if !obfs.is_empty() {
                    v["obfs"] = json!({
                        "type": obfs,
                        "password": cfg.hysteria_obfs_password.as_deref().unwrap_or("")
                    });
                }
            }
            v
        }
        VpnProtocol::Tuic => json!({
            "type": "tuic",
            "tag": tag,
            "server": server,
            "server_port": port,
            "uuid": cfg.uuid,
            "password": cfg.tuic_password.as_deref().unwrap_or(""),
            "congestion_control": cfg.congestion_control.as_deref().unwrap_or("bbr"),
            "udp_relay_mode": cfg.udp_relay_mode.as_deref().unwrap_or("native"),
            "zero_rtt_handshake": cfg.zero_rtt_handshake.unwrap_or(false),
            "tls": {
                "enabled": true,
                "server_name": cfg.sni.as_deref().unwrap_or(&profile.server_address),
                "alpn": cfg.alpn.clone().unwrap_or_else(|| vec!["h3".into()]),
                "insecure": cfg.allow_insecure.unwrap_or(false),
            }
        }),
        VpnProtocol::AnyTls => json!({
            "type": "anytls",
            "tag": tag,
            "server": server,
            "server_port": port,
            "password": cfg.uuid,
            "tls": {
                "enabled": true,
                "server_name": cfg.sni.as_deref().unwrap_or(&profile.server_address),
                "insecure": cfg.allow_insecure.unwrap_or(false),
                "utls": { "enabled": true, "fingerprint": cfg.fingerprint.as_deref().unwrap_or("chrome") }
            }
        }),
        VpnProtocol::WireGuard => {
            let mut v = json!({
                "type": "wireguard",
                "tag": tag,
                "server": server,
                "server_port": port,
                "local_address": cfg.wg_address.clone().unwrap_or_else(|| vec!["10.0.0.2/32".into()]),
                "private_key": cfg.wg_private_key.as_deref().unwrap_or(""),
                "peer_public_key": cfg.wg_public_key.as_deref().unwrap_or(""),
                "mtu": cfg.wg_mtu.unwrap_or(1408),
            });
            if let Some(ref psk) = cfg.wg_preshared_key {
                if !psk.is_empty() {
                    v["pre_shared_key"] = json!(psk);
                }
            }
            if let Some(ref res) = cfg.wg_reserved {
                if res.len() == 3 {
                    v["reserved"] = json!(res);
                }
            }
            v
        }
        _ => return Err(format!("Protocol '{}' does not use sing-box outbound", profile.protocol.as_str())),
    };

    if let Some(d) = detour {
        ob["detour"] = json!(d);
    }
    Ok(ob)
}

/// Generates a full `sing-box` 1.14 configuration JSON for Linux/Windows TUN or System Proxy mode.
pub fn build_full_singbox_config(
    profile: &VpnProfile,
    resolved_ip: &str,
    settings: &AppSettings,
    rules_dir: Option<&Path>,
    cache_dir: &Path,
    xray_upstream_port: Option<u16>,
    chain_entry: Option<(&VpnProfile, &str)>,
    is_linux: bool,
) -> Result<Value, String> {
    let is_proxy_mode = settings.connection_mode.eq_ignore_ascii_case("proxy");
    let mut inbounds: Vec<Value> = vec![json!({
        "type": "mixed",
        "tag": "mixed-in",
        "listen": "127.0.0.1",
        "listen_port": APP_PROXY_PORT,
    })];

    if settings.allow_lan {
        let lan_port = if settings.lan_proxy_port >= 1024 && settings.lan_proxy_port != APP_PROXY_PORT {
            settings.lan_proxy_port
        } else {
            10808
        };
        inbounds.push(json!({
            "type": "mixed",
            "tag": "lan-mixed-in",
            "listen": "0.0.0.0",
            "listen_port": lan_port,
        }));
    }

    if !is_proxy_mode {
        let stack = match settings.tun_stack.to_ascii_lowercase().as_str() {
            "mixed" => "mixed",
            "gvisor" => "gvisor",
            _ => "system",
        };
        let addrs = if settings.prefer_ipv6 {
            json!(["172.19.0.1/30", "fdfe:dcba:9876::1/126"])
        } else {
            json!(["172.19.0.1/30"])
        };
        let mut tun = json!({
            "type": "tun",
            "tag": "tun-in",
            "interface_name": if is_linux { LINUX_TUN_IFACE } else { "SecureVPN-SB" },
            "address": addrs,
            "mtu": settings.mtu_size.clamp(1280, 1500),
            "auto_route": true,
            "strict_route": is_linux,
            "stack": stack,
            "sniff": true,
        });
        if is_linux {
            tun["route_exclude_address"] = json!(["127.0.0.0/8", "169.254.0.0/16"]);
        }
        inbounds.push(tun);
    }

    // Outbounds
    let mut outbounds: Vec<Value> = Vec::new();
    let mut direct_server_hosts: Vec<String> = vec![profile.server_address.clone()];
    let mut direct_server_ips: Vec<String> = Vec::new();
    if resolved_ip.parse::<IpAddr>().is_ok() {
        direct_server_ips.push(resolved_ip.to_string());
    }

    if let Some(xport) = xray_upstream_port {
        outbounds.push(json!({
            "type": "socks",
            "tag": "proxy",
            "server": "127.0.0.1",
            "server_port": xport,
            "version": "5",
        }));
    } else if let Some((entry_prof, entry_ip)) = chain_entry {
        direct_server_hosts.push(entry_prof.server_address.clone());
        if entry_ip.parse::<IpAddr>().is_ok() {
            direct_server_ips.push(entry_ip.to_string());
        }
        let entry_ob = build_singbox_outbound(entry_prof, "relay-entry", entry_ip, settings, None)?;
        let exit_ob = build_singbox_outbound(profile, "proxy", resolved_ip, settings, Some("relay-entry"))?;
        outbounds.push(exit_ob);
        outbounds.push(entry_ob);
    } else {
        outbounds.push(build_singbox_outbound(profile, "proxy", resolved_ip, settings, None)?);
    }
    outbounds.push(json!({ "type": "direct", "tag": "direct" }));

    // Rule-sets (local binary .srs files)
    let mut rule_sets: Vec<Value> = Vec::new();
    let mut available_tags: Vec<String> = Vec::new();
    if let Some(dir) = rules_dir {
        let mut wanted: Vec<(&str, &str)> = Vec::new();
        if settings.bypass_iran_routes {
            wanted.extend_from_slice(IRAN_DIRECT_SRS_FILES);
        }
        if settings.block_ads {
            wanted.extend_from_slice(ADBLOCK_SRS_FILES);
        }
        if settings.block_malware {
            wanted.extend_from_slice(MALWARE_SRS_FILES);
        }
        for (tag, file) in wanted {
            let p = dir.join(file);
            if p.is_file() {
                rule_sets.push(json!({
                    "type": "local",
                    "tag": tag,
                    "format": "binary",
                    "path": p.to_string_lossy(),
                }));
                available_tags.push(tag.to_string());
            }
        }
    }

    // Route rules
    let mut route_rules: Vec<Value> = vec![
        json!({ "action": "sniff" }),
        json!({ "protocol": "dns", "action": "hijack-dns" }),
    ];

    // Always direct VPN server endpoints to prevent routing loops
    let host_domains: Vec<String> = direct_server_hosts
        .into_iter()
        .filter(|h| !h.is_empty() && h.parse::<IpAddr>().is_err())
        .collect();
    if !host_domains.is_empty() {
        route_rules.push(json!({ "domain": host_domains, "outbound": "direct" }));
    }
    let server_cidrs: Vec<String> = direct_server_ips
        .into_iter()
        .map(|ip| if ip.contains(':') { format!("{ip}/128") } else { format!("{ip}/32") })
        .collect();
    if !server_cidrs.is_empty() {
        route_rules.push(json!({ "ip_cidr": server_cidrs, "outbound": "direct" }));
    }

    // Private LAN bypass
    if settings.bypass_private_ips {
        route_rules.push(json!({ "ip_is_private": true, "outbound": "direct" }));
    }

    // AdBlock & Malware rejection
    let reject_tags: Vec<&str> = available_tags
        .iter()
        .map(String::as_str)
        .filter(|t| t.contains("ads") || *t == "geoip-ad" || t.contains("malware") || t.contains("phishing") || t.contains("cryptominers"))
        .collect();
    if !reject_tags.is_empty() {
        route_rules.push(json!({ "rule_set": reject_tags, "action": "reject" }));
    }

    // Per-app split tunneling (works natively on both Windows & Linux!)
    if settings.split_tunnel_mode == "exclude" && !settings.split_tunnel_apps.is_empty() {
        route_rules.push(json!({
            "process_name": settings.split_tunnel_apps,
            "outbound": "direct",
        }));
    } else if settings.split_tunnel_mode == "include" && !settings.split_tunnel_apps.is_empty() {
        route_rules.push(json!({
            "process_name": settings.split_tunnel_apps,
            "outbound": "proxy",
        }));
    }

    // Precision Iran bypass (gov/bank/payment/bourse/insurance domains + verified Iran IPs/CDNs)
    if settings.bypass_iran_routes {
        let ir_tags: Vec<&str> = available_tags
            .iter()
            .map(String::as_str)
            .filter(|t| {
                matches!(
                    *t,
                    "geoip-ir"
                        | "geoip-arvancloud"
                        | "geoip-derakcloud"
                        | "geoip-iranserver"
                        | "geoip-parspack"
                        | "geosite-category-gov-ir"
                        | "geosite-category-bank-ir"
                        | "geosite-category-payment-ir"
                        | "geosite-category-bourse-ir"
                        | "geosite-category-insurance-ir"
                )
            })
            .collect();
        if !ir_tags.is_empty() {
            route_rules.push(json!({ "rule_set": ir_tags, "outbound": "direct" }));
        }
    }

    // Custom user bypass domains/IPs
    if !settings.bypass_domains.is_empty() {
        route_rules.push(json!({ "domain_suffix": settings.bypass_domains, "outbound": "direct" }));
    }
    if !settings.bypass_ips.is_empty() {
        route_rules.push(json!({ "ip_cidr": settings.bypass_ips, "outbound": "direct" }));
    }

    let final_outbound = if settings.split_tunnel_mode == "include" && !settings.split_tunnel_apps.is_empty() {
        "direct"
    } else {
        "proxy"
    };

    // DNS configuration (sing-box 1.12+/1.14 typed server schema)
    let dns_servers = vec![
        json!({
            "type": "https",
            "tag": "remote-dns",
            "server": "8.8.8.8",
            "server_port": 443,
            "path": "/dns-query",
            "detour": "proxy",
        }),
        json!({
            "type": "udp",
            "tag": "direct-dns",
            "server": "1.1.1.1",
            "server_port": 53,
        }),
    ];

    let mut dns_rules: Vec<Value> = Vec::new();
    if !reject_tags.is_empty() {
        dns_rules.push(json!({ "rule_set": reject_tags, "action": "reject" }));
    }
    if settings.bypass_iran_routes {
        let ir_domain_tags: Vec<&str> = available_tags
            .iter()
            .map(String::as_str)
            .filter(|t| t.starts_with("geosite-category-") && t.ends_with("-ir"))
            .collect();
        if !ir_domain_tags.is_empty() {
            dns_rules.push(json!({ "rule_set": ir_domain_tags, "server": "direct-dns" }));
        }
    }

    let cache_file_path: PathBuf = cache_dir.join("cache.db");

    Ok(json!({
        "log": { "level": "info", "timestamp": true },
        "dns": {
            "servers": dns_servers,
            "rules": dns_rules,
            "final": "remote-dns",
            "strategy": if settings.prefer_ipv6 { "prefer_ipv6" } else { "ipv4_only" },
            "independent_cache": true,
        },
        "inbounds": inbounds,
        "outbounds": outbounds,
        "route": {
            "rules": route_rules,
            "rule_set": rule_sets,
            "final": final_outbound,
            "auto_detect_interface": true,
            "default_domain_resolver": "direct-dns",
        },
        "experimental": {
            "clash_api": {
                "external_controller": format!("127.0.0.1:{CLASH_API_PORT}"),
            },
            "cache_file": {
                "enabled": true,
                "path": cache_file_path.to_string_lossy(),
            }
        }
    }))
}

/// Generates an `Xray-core` 26+ configuration JSON exposing a local SOCKS5 inbound for sing-box bridging.
pub fn build_xray_bridge_config(
    profile: &VpnProfile,
    resolved_ip: &str,
    socks_port: u16,
) -> Result<Value, String> {
    let cfg = profile
        .singbox_config
        .as_ref()
        .ok_or_else(|| format!("Profile '{}' is missing singbox/xray config", profile.name))?;

    let server = if !resolved_ip.is_empty() {
        resolved_ip
    } else {
        profile.server_address.as_str()
    };
    let port = if profile.port > 0 { profile.port } else { cfg.port };

    let mut stream_settings = json!({
        "network": cfg.transport,
        "security": cfg.security,
    });

    if cfg.security.eq_ignore_ascii_case("tls") {
        stream_settings["tlsSettings"] = json!({
            "serverName": cfg.sni.as_deref().unwrap_or(&profile.server_address),
            "allowInsecure": cfg.allow_insecure.unwrap_or(false),
            "fingerprint": cfg.fingerprint.as_deref().unwrap_or("chrome"),
        });
    } else if cfg.security.eq_ignore_ascii_case("reality") {
        stream_settings["realitySettings"] = json!({
            "serverName": cfg.sni.as_deref().unwrap_or(&profile.server_address),
            "fingerprint": cfg.fingerprint.as_deref().unwrap_or("chrome"),
            "publicKey": cfg.public_key.as_deref().unwrap_or(""),
            "shortId": cfg.short_id.as_deref().unwrap_or(""),
            "spiderX": cfg.spider_x.as_deref().unwrap_or("/"),
        });
    }

    match cfg.transport.to_ascii_lowercase().as_str() {
        "xhttp" => {
            let mut xhttp = json!({
                "path": cfg.path.as_deref().unwrap_or("/"),
                "mode": cfg.mode.as_deref().unwrap_or("auto"),
            });
            if let Some(ref host) = cfg.host {
                xhttp["host"] = json!(host);
            }
            if let Some(ref extra) = cfg.extra {
                xhttp["extra"] = extra.clone();
            }
            stream_settings["xhttpSettings"] = xhttp;
        }
        "ws" => {
            stream_settings["wsSettings"] = json!({
                "path": cfg.path.as_deref().unwrap_or("/"),
                "host": cfg.host.as_deref().unwrap_or(""),
            });
        }
        "grpc" => {
            stream_settings["grpcSettings"] = json!({
                "serviceName": cfg.service_name.as_deref().unwrap_or(""),
            });
        }
        _ => {}
    }

    let outbound = match profile.protocol {
        VpnProtocol::Vless => json!({
            "tag": "proxy",
            "protocol": "vless",
            "settings": {
                "vnext": [{
                    "address": server,
                    "port": port,
                    "users": [{
                        "id": cfg.uuid,
                        "encryption": cfg.encryption.as_deref().unwrap_or("none"),
                        "flow": cfg.flow.as_deref().unwrap_or(""),
                    }]
                }]
            },
            "streamSettings": stream_settings,
        }),
        VpnProtocol::Vmess => json!({
            "tag": "proxy",
            "protocol": "vmess",
            "settings": {
                "vnext": [{
                    "address": server,
                    "port": port,
                    "users": [{
                        "id": cfg.uuid,
                        "security": cfg.encryption.as_deref().unwrap_or("auto"),
                    }]
                }]
            },
            "streamSettings": stream_settings,
        }),
        VpnProtocol::Trojan => json!({
            "tag": "proxy",
            "protocol": "trojan",
            "settings": {
                "servers": [{
                    "address": server,
                    "port": port,
                    "password": cfg.uuid,
                }]
            },
            "streamSettings": stream_settings,
        }),
        VpnProtocol::Shadowsocks => json!({
            "tag": "proxy",
            "protocol": "shadowsocks",
            "settings": {
                "servers": [{
                    "address": server,
                    "port": port,
                    "method": cfg.method.as_deref().unwrap_or("aes-256-gcm"),
                    "password": cfg.uuid,
                }]
            },
        }),
        _ => return Err(format!("Xray bridge does not support {}", profile.protocol.as_str())),
    };

    Ok(json!({
        "log": { "loglevel": "warning" },
        "inbounds": [{
            "tag": "socks-in",
            "listen": "127.0.0.1",
            "port": socks_port,
            "protocol": "socks",
            "settings": { "udp": true }
        }],
        "outbounds": [outbound]
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::link_parser::parse_share_link;

    #[test]
    fn builds_valid_linux_tun_and_proxy_singbox_configs() {
        let p = parse_share_link(
            "vless://11111111-2222-3333-4444-555555555555@de.example.com:443?type=ws&security=tls&sni=de.example.com&path=%2Fws#DE",
        )
        .unwrap();
        let mut settings = AppSettings::default();
        settings.allow_lan = true;
        settings.split_tunnel_mode = "exclude".into();
        settings.split_tunnel_apps = vec!["firefox".into()];

        let tun_cfg = build_full_singbox_config(
            &p,
            "203.0.113.5",
            &settings,
            None,
            Path::new("/tmp"),
            None,
            None,
            true,
        )
        .unwrap();
        assert_eq!(tun_cfg["inbounds"].as_array().unwrap().len(), 3);
        assert_eq!(tun_cfg["inbounds"][2]["interface_name"], "svpn0");
        assert_eq!(tun_cfg["inbounds"][2]["strict_route"], true);

        settings.connection_mode = "proxy".into();
        let proxy_cfg = build_full_singbox_config(
            &p,
            "203.0.113.5",
            &settings,
            None,
            Path::new("/tmp"),
            None,
            None,
            true,
        )
        .unwrap();
        assert_eq!(proxy_cfg["inbounds"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn resolves_xray_automatically_for_xhttp() {
        let p = parse_share_link(
            "vless://11111111-2222-3333-4444-555555555555@ge.example.com:443?type=xhttp&security=tls&sni=ge.example.com&path=%2Fx#GE",
        )
        .unwrap();
        let settings = AppSettings::default();
        assert_eq!(resolve_active_core(&p, &settings), ActiveCore::Xray);
        let xcfg = build_xray_bridge_config(&p, "203.0.113.9", 20810).unwrap();
        assert_eq!(xcfg["outbounds"][0]["streamSettings"]["network"], "xhttp");
    }
}
