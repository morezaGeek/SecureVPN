use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;
use serde_json::{json, Value};
use tauri::{AppHandle, Emitter, Manager};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;

use crate::singbox::resolve_hostname_to_ip;
use crate::state::{VpnLog, VpnState, VpnStats};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveEngine {
    Singbox,
    Xray,
}

pub fn supports_xray_protocol(protocol: &str) -> bool {
    matches!(protocol, "vless" | "vmess" | "trojan" | "shadowsocks" | "wireguard")
}

/// Resolves which VPN core should handle a profile given the user's `vpnCore` setting:
/// - `hysteria2` always uses `sing-box` (native QUIC + Salamander/Gecko obfs).
/// - `vpnCore = "singbox"` forces `sing-box`.
/// - `vpnCore = "xray"` uses `Xray-core` for VLESS/VMess/Trojan/Shadowsocks.
/// - `vpnCore = "auto"` (default) uses `Xray-core` for XHTTP profiles (unless ECH is configured,
///   which uses sing-box-lx's resolver syntax), and `sing-box` for everything else.
pub fn resolve_engine(profile: &Value) -> ActiveEngine {
    let protocol = profile.get("protocol").and_then(Value::as_str).unwrap_or("");
    if !supports_xray_protocol(protocol) {
        return ActiveEngine::Singbox;
    }

    let singbox_cfg = profile.get("singboxConfig").unwrap_or(&Value::Null);
    let choice = profile
        .get("vpnCore")
        .and_then(Value::as_str)
        .or_else(|| singbox_cfg.get("vpnCore").and_then(Value::as_str))
        .unwrap_or("auto")
        .trim()
        .to_ascii_lowercase();

    match choice.as_str() {
        "singbox" | "sing-box" => ActiveEngine::Singbox,
        "xray" | "xray-core" => ActiveEngine::Xray,
        _ => {
            let transport = singbox_cfg
                .get("transport")
                .and_then(Value::as_str)
                .unwrap_or("tcp")
                .trim()
                .to_ascii_lowercase();
            let has_ech = singbox_cfg
                .get("ech")
                .and_then(Value::as_str)
                .map(|s| !s.trim().is_empty())
                .unwrap_or(false);
            if transport == "xhttp" && !has_ech {
                ActiveEngine::Xray
            } else {
                ActiveEngine::Singbox
            }
        }
    }
}

/// Returns any extra download host configured inside XHTTP `extra.downloadSettings.address`
/// so sing-box's TUN can also exclude its IP from routing loops.
pub fn extra_download_host(profile: &Value) -> Option<String> {
    profile
        .get("singboxConfig")
        .and_then(|c| c.get("extra"))
        .and_then(|e| e.get("downloadSettings"))
        .and_then(|d| d.get("address"))
        .and_then(Value::as_str)
        .map(|s| s.trim().trim_matches(['[', ']']).to_string())
        .filter(|s| !s.is_empty())
}

fn strip_ws_early_data_query(raw_path: &str) -> String {
    let mut final_path = if raw_path.starts_with('/') {
        raw_path.to_owned()
    } else {
        format!("/{}", raw_path)
    };
    if let Ok(re_ed) = regex::Regex::new(r"[?&]ed=\d+") {
        final_path = re_ed.replace_all(&final_path, "").to_string();
    }
    if let Ok(re_eh) = regex::Regex::new(r"[?&]eh=[^&]+") {
        final_path = re_eh.replace_all(&final_path, "").to_string();
    }
    final_path = final_path.replace("?&", "?");
    if final_path.ends_with('?') {
        final_path.pop();
    }
    if final_path.is_empty() {
        "/".to_string()
    } else {
        final_path
    }
}

pub async fn build_xray_outbound(
    profile: &Value,
    tag: &str,
    resolve_server: bool,
) -> Result<(String, String, Value), String> {
    let protocol = profile.get("protocol").and_then(Value::as_str).unwrap_or("vless");
    if !supports_xray_protocol(protocol) {
        return Err(format!("Unsupported Xray protocol: {}", protocol));
    }

    let raw_server_address = profile
        .get("serverAddress")
        .and_then(Value::as_str)
        .map(|s| s.trim().trim_matches(['[', ']']))
        .filter(|s| !s.is_empty())
        .unwrap_or("127.0.0.1");
    let port = profile.get("port").and_then(Value::as_u64).unwrap_or(443);
    let cfg = profile.get("singboxConfig").cloned().unwrap_or_else(|| json!({}));

    let server_ip = if resolve_server {
        resolve_hostname_to_ip(raw_server_address).await
    } else {
        raw_server_address.to_owned()
    };

    let uuid = cfg.get("uuid").and_then(Value::as_str).unwrap_or("");
    let transport = cfg
        .get("transport")
        .and_then(Value::as_str)
        .unwrap_or("tcp")
        .trim()
        .to_ascii_lowercase();
    let security = cfg
        .get("security")
        .and_then(Value::as_str)
        .unwrap_or("none")
        .trim()
        .to_ascii_lowercase();

    let configured_sni = cfg
        .get("sni")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let configured_host = cfg
        .get("host")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let default_domain = configured_sni.or(configured_host).unwrap_or(raw_server_address);
    let sni = configured_sni.unwrap_or(default_domain);
    let host = configured_host.unwrap_or(default_domain);
    let fingerprint = cfg
        .get("fingerprint")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("chrome");

    let settings = match protocol {
        "vless" => {
            let encryption = cfg
                .get("encryption")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("none");
            let mut vless_settings = json!({
                "address": server_ip,
                "port": port,
                "id": uuid,
                "encryption": encryption
            });
            if transport == "tcp" || transport == "raw" {
                if let Some(flow) = cfg
                    .get("flow")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                {
                    vless_settings["flow"] = json!(flow);
                }
            }
            vless_settings
        }
        "vmess" => {
            let cipher = cfg
                .get("encryption")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("auto");
            json!({
                "address": server_ip,
                "port": port,
                "id": uuid,
                "security": cipher
            })
        }
        "trojan" => json!({
            "address": server_ip,
            "port": port,
            "password": uuid
        }),
        "shadowsocks" => {
            let method = cfg
                .get("method")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("aes-256-gcm");
            json!({
                "address": server_ip,
                "port": port,
                "method": method,
                "password": uuid
            })
        }
        "wireguard" => {
            let secret_key = cfg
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
            let addresses: Vec<String> = match cfg.get("wgAddress") {
                Some(Value::Array(arr)) => arr
                    .iter()
                    .filter_map(|v| v.as_str().map(str::trim).filter(|s| !s.is_empty()).map(String::from))
                    .collect(),
                Some(Value::String(s)) => s
                    .split(',')
                    .map(str::trim)
                    .filter(|p| !p.is_empty())
                    .map(String::from)
                    .collect(),
                _ => vec!["172.16.0.2/32".to_string()],
            };
            let mtu = cfg.get("wgMtu").and_then(Value::as_u64).unwrap_or(1408);
            let mut peer = json!({
                "endpoint": format!("{}:{}", server_ip, port),
                "publicKey": public_key,
                "allowedIPs": ["0.0.0.0/0", "::/0"]
            });
            if let Some(psk) = cfg.get("wgPresharedKey").and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()) {
                peer["preSharedKey"] = json!(psk);
            }
            if let Some(ka) = cfg.get("wgKeepalive").and_then(Value::as_u64).filter(|&k| k > 0) {
                peer["keepAlive"] = json!(ka);
            }
            let mut wg_settings = json!({
                "secretKey": secret_key,
                "address": if addresses.is_empty() { vec!["172.16.0.2/32".to_string()] } else { addresses },
                "peers": [peer],
                "mtu": mtu,
                "noKernelTun": true
            });
            if let Some(reserved) = cfg.get("wgReserved") {
                if let Some(arr) = reserved.as_array() {
                    let bytes: Vec<u8> = arr.iter().filter_map(|v| v.as_u64().and_then(|n| u8::try_from(n).ok())).collect();
                    if bytes.len() == 3 {
                        wg_settings["reserved"] = json!(bytes);
                    }
                }
            }
            return Ok((
                raw_server_address.to_string(),
                server_ip,
                json!({
                    "tag": tag,
                    "protocol": "wireguard",
                    "settings": wg_settings
                }),
            ));
        }
        _ => return Err(format!("Unsupported Xray protocol: {}", protocol)),
    };

    let network = match transport.as_str() {
        "ws" => "ws",
        "httpupgrade" => "httpupgrade",
        "xhttp" | "splithttp" => "xhttp",
        "grpc" => "grpc",
        _ => "raw",
    };

    let mut stream_settings = json!({
        "network": network,
        "security": if security == "tls" || security == "reality" { security.as_str() } else { "none" }
    });

    if security == "tls" {
        let custom_alpn: Option<Vec<String>> = cfg
            .get("alpn")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(|x| x.as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string))
                    .collect()
            })
            .filter(|v: &Vec<String>| !v.is_empty());

        let alpn = if network == "ws" || network == "httpupgrade" {
            vec!["http/1.1".to_string()]
        } else if network == "xhttp" || network == "grpc" {
            custom_alpn.unwrap_or_else(|| vec!["h2".to_string()])
        } else {
            custom_alpn.unwrap_or_else(|| vec!["h2".to_string(), "http/1.1".to_string()])
        };

        let insecure = cfg.get("insecure").and_then(Value::as_bool).unwrap_or(false)
            || cfg.get("allowInsecure").and_then(Value::as_bool).unwrap_or(false);

        let mut tls_obj = json!({
            "serverName": sni,
            "allowInsecure": insecure,
            "fingerprint": fingerprint,
            "alpn": alpn
        });

        if let Some(ech) = cfg.get("ech").and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()) {
            tls_obj["echConfigList"] = json!(ech);
        }

        stream_settings["tlsSettings"] = tls_obj;
    } else if security == "reality" {
        let pub_key = cfg.get("publicKey").and_then(Value::as_str).unwrap_or("");
        let short_id = cfg.get("shortId").and_then(Value::as_str).unwrap_or("");
        let spider_x = cfg
            .get("spiderX")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("/");
        stream_settings["realitySettings"] = json!({
            "serverName": sni,
            "fingerprint": fingerprint,
            "publicKey": pub_key,
            "shortId": short_id,
            "spiderX": spider_x
        });
    }

    match network {
        "ws" => {
            let raw_path = cfg
                .get("path")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("/");
            let clean_path = strip_ws_early_data_query(raw_path);
            stream_settings["wsSettings"] = json!({
                "path": clean_path,
                "host": host
            });
        }
        "httpupgrade" => {
            let path = cfg
                .get("path")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("/");
            stream_settings["httpupgradeSettings"] = json!({
                "path": path,
                "host": host
            });
        }
        "xhttp" => {
            let extra = cfg.get("extra").cloned();
            let path = cfg
                .get("path")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("/");
            let mode = cfg
                .get("mode")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .or_else(|| {
                    extra
                        .as_ref()
                        .and_then(|e| e.get("mode"))
                        .and_then(Value::as_str)
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                })
                .unwrap_or("auto");

            let mut xhttp_obj = json!({
                "host": host,
                "path": path,
                "mode": mode
            });
            if let Some(Value::Object(map)) = extra {
                if !map.is_empty() {
                    xhttp_obj["extra"] = Value::Object(map);
                }
            }
            stream_settings["xhttpSettings"] = xhttp_obj;
        }
        "grpc" => {
            let service_name = cfg
                .get("serviceName")
                .and_then(Value::as_str)
                .unwrap_or("");
            stream_settings["grpcSettings"] = json!({
                "serviceName": service_name
            });
        }
        _ => {}
    }

    // Phase 3: Xray-core 26.12 native TLS fragment via `streamSettings.finalmask.tcp`
    let tls_fragment = profile.get("tlsFragment").and_then(Value::as_bool)
        .or_else(|| cfg.get("tlsFragment").and_then(Value::as_bool))
        .unwrap_or(false);
    if tls_fragment {
        let packets = profile.get("tlsFragmentPackets").and_then(Value::as_str)
            .or_else(|| cfg.get("tlsFragmentPackets").and_then(Value::as_str))
            .map(str::trim).filter(|s| !s.is_empty()).unwrap_or("tlshello");
        let length = profile.get("tlsFragmentLength").and_then(Value::as_str)
            .or_else(|| cfg.get("tlsFragmentLength").and_then(Value::as_str))
            .map(str::trim).filter(|s| !s.is_empty()).unwrap_or("10-50");
        let interval = profile.get("tlsFragmentInterval").and_then(Value::as_str)
            .or_else(|| cfg.get("tlsFragmentInterval").and_then(Value::as_str))
            .map(str::trim).filter(|s| !s.is_empty()).unwrap_or("10-20");
        stream_settings["finalmask"] = json!({
            "tcp": [
                {
                    "type": "fragment",
                    "settings": {
                        "packets": packets,
                        "length": length,
                        "interval": interval
                    }
                }
            ]
        });
    }

    let outbound = json!({
        "tag": tag,
        "protocol": protocol,
        "settings": settings,
        "streamSettings": stream_settings
    });

    Ok((raw_server_address.to_string(), server_ip, outbound))
}

/// Builds an Xray-core JSON config listening on a loopback SOCKS5 (TCP+UDP) port
/// to act as the upstream transport behind sing-box's Windows WinTun interface.
pub async fn build_xray_config(
    profile: &Value,
    config_path: &Path,
    socks_port: u16,
) -> Result<(String, String), String> {
    let (mut raw_server_address, mut server_ip, mut outbound) = build_xray_outbound(profile, "proxy", true).await?;
    let mut outbounds = Vec::new();

    // Phase 3: Optional Proxy Chaining via `streamSettings.sockopt.dialerProxy`
    if let Some(chain_raw) = profile.get("chainEntryProfile").filter(|v| v.is_object()) {
        let chain_proto = chain_raw.get("protocol").and_then(Value::as_str).unwrap_or("");
        let same_id = profile.get("id").and_then(Value::as_str).is_some()
            && profile.get("id") == chain_raw.get("id");
        if supports_xray_protocol(chain_proto) && !same_id && outbound.get("streamSettings").is_some() {
            let mut chain_profile = chain_raw.clone();
            if let Some(obj) = chain_profile.as_object_mut() {
                for key in ["tlsFragment", "tlsFragmentPackets", "tlsFragmentLength", "tlsFragmentInterval"] {
                    if let Some(val) = profile.get(key) {
                        obj.insert(key.to_string(), val.clone());
                    }
                }
            }
            let (c_raw, c_ip, chain_outbound) = build_xray_outbound(&chain_profile, "chain-entry", true).await?;
            // Strip finalmask from inner hop when chaining; outer entry hop handles ISP fragmentation
            if let Some(ss) = outbound.get_mut("streamSettings").and_then(Value::as_object_mut) {
                ss.remove("finalmask");
                let sockopt = ss.entry("sockopt").or_insert_with(|| json!({}));
                sockopt["dialerProxy"] = json!("chain-entry");
                // Also route XHTTP split downloadSettings through chain-entry when present
                if let Some(dl_settings) = ss
                    .get_mut("xhttpSettings")
                    .and_then(|x| x.get_mut("extra"))
                    .and_then(|e| e.get_mut("downloadSettings"))
                    .and_then(Value::as_object_mut)
                {
                    let dl_sockopt = dl_settings.entry("sockopt").or_insert_with(|| json!({}));
                    dl_sockopt["dialerProxy"] = json!("chain-entry");
                }
            }
            outbounds.push(outbound);
            outbounds.push(chain_outbound);
            raw_server_address = c_raw;
            server_ip = c_ip;
        } else {
            outbounds.push(outbound);
        }
    } else {
        outbounds.push(outbound);
    }
    outbounds.push(json!({ "tag": "direct", "protocol": "freedom" }));

    let full_config = json!({
        "log": {
            "loglevel": "warning"
        },
        "inbounds": [
            {
                "tag": "socks-in",
                "listen": "127.0.0.1",
                "port": socks_port,
                "protocol": "socks",
                "settings": {
                    "auth": "noauth",
                    "udp": true,
                    "ip": "127.0.0.1"
                }
            }
        ],
        "outbounds": outbounds,
        "routing": {
            "rules": [
                {
                    "type": "field",
                    "inboundTag": ["socks-in"],
                    "outboundTag": "proxy"
                }
            ]
        }
    });

    let config_str = serde_json::to_string_pretty(&full_config).map_err(|e| e.to_string())?;
    std::fs::write(config_path, config_str).map_err(|e| e.to_string())?;
    Ok((raw_server_address, server_ip))
}

/// Builds a batch Real-Delay test config for Xray-routed profiles with one HTTP proxy inbound per profile.
pub async fn build_xray_batch_test_config(
    profiles: &[Value],
    config_path: &Path,
    base_port: u16,
) -> Result<Vec<(String, u16)>, String> {
    let mut inbounds = Vec::new();
    let mut outbounds = Vec::new();
    let mut rules = Vec::new();
    let mut port_map = Vec::new();

    for (i, p) in profiles.iter().enumerate() {
        let protocol = p.get("protocol").and_then(Value::as_str).unwrap_or("");
        if !supports_xray_protocol(protocol) {
            continue;
        }
        let id = p.get("id").and_then(Value::as_str).unwrap_or("").to_string();
        let out_tag = format!("proxy-{}", i);
        let in_tag = format!("in-{}", i);
        let port = base_port + port_map.len() as u16;

        match build_xray_outbound(p, &out_tag, false).await {
            Ok((_raw, _ip, outbound)) => {
                inbounds.push(json!({
                    "tag": in_tag,
                    "listen": "127.0.0.1",
                    "port": port,
                    "protocol": "http",
                    "settings": {}
                }));
                rules.push(json!({
                    "type": "field",
                    "inboundTag": [in_tag],
                    "outboundTag": out_tag
                }));
                outbounds.push(outbound);
                port_map.push((id, port));
            }
            Err(e) => {
                eprintln!("[XrayBatchTest] Skipping profile {}: {}", id, e);
            }
        }
    }

    if outbounds.is_empty() {
        return Err("No valid Xray profiles to test".into());
    }

    outbounds.push(json!({ "tag": "direct", "protocol": "freedom" }));

    let full_config = json!({
        "log": {
            "loglevel": "error"
        },
        "inbounds": inbounds,
        "outbounds": outbounds,
        "routing": {
            "rules": rules
        }
    });

    let config_str = serde_json::to_string_pretty(&full_config).map_err(|e| e.to_string())?;
    std::fs::write(config_path, config_str).map_err(|e| e.to_string())?;
    Ok(port_map)
}

fn is_noisy_xray_log(line: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    if lower.contains("failed") || lower.contains("error") || lower.contains("panic") {
        return false;
    }
    lower.contains("accepted")
        || lower.contains("reading config")
        || lower.contains("xray ")
        || lower.contains("a unified platform")
}

pub async fn spawn_xray(
    app: AppHandle,
    bin_path: PathBuf,
    config_path: PathBuf,
    socks_port: u16,
    is_running: Arc<AtomicBool>,
    vpn_state: Arc<tokio::sync::Mutex<VpnState>>,
    session_id: Arc<AtomicU64>,
    session: u64,
) -> Result<u32, String> {
    let mut check_cmd = Command::new(&bin_path);
    check_cmd.args(["run", "-test", "-c"]).arg(&config_path);
    #[cfg(windows)]
    check_cmd.creation_flags(0x08000000);
    let check = check_cmd
        .output()
        .await
        .map_err(|e| format!("Cannot validate Xray configuration: {}", e))?;
    if !check.status.success() {
        let stderr = String::from_utf8_lossy(&check.stderr);
        let stdout = String::from_utf8_lossy(&check.stdout);
        let detail = if !stderr.trim().is_empty() {
            stderr.trim().to_string()
        } else {
            stdout.trim().to_string()
        };
        return Err(format!("Invalid Xray configuration: {}", detail));
    }

    let mut run_cmd = Command::new(&bin_path);
    run_cmd
        .args(["run", "-c"])
        .arg(&config_path)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    run_cmd.creation_flags(0x08000000);

    let mut child = run_cmd
        .spawn()
        .map_err(|e| format!("Failed to spawn Xray-core: {}", e))?;

    let pid = child.id().ok_or_else(|| "Failed to get Xray-core PID".to_string())?;
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();

    let app_out = app.clone();
    tokio::spawn(async move {
        if let Some(stdout) = stdout {
            let mut reader = BufReader::new(stdout).lines();
            while let Ok(Some(line)) = reader.next_line().await {
                if is_noisy_xray_log(&line) {
                    continue;
                }
                let _ = app_out.emit(
                    "vpn:log",
                    VpnLog {
                        level: "info".into(),
                        message: format!("[Xray] {}", line),
                        timestamp: chrono::Utc::now().timestamp_millis() as u64,
                    },
                );
            }
        }
    });

    let app_err = app.clone();
    tokio::spawn(async move {
        if let Some(stderr) = stderr {
            let mut reader = BufReader::new(stderr).lines();
            while let Ok(Some(line)) = reader.next_line().await {
                if is_noisy_xray_log(&line) {
                    continue;
                }
                let _ = app_err.emit(
                    "vpn:log",
                    VpnLog {
                        level: "warning".into(),
                        message: format!("[Xray] {}", line),
                        timestamp: chrono::Utc::now().timestamp_millis() as u64,
                    },
                );
            }
        }
    });

    // Wait until Xray's local SOCKS5 inbound is listening (up to 3 seconds)
    let ready = tokio::time::timeout(Duration::from_secs(3), async {
        loop {
            if let Ok(Some(status)) = child.try_wait() {
                return Err(format!("Xray-core terminated immediately (exit code: {})", status));
            }
            if tokio::net::TcpStream::connect(("127.0.0.1", socks_port)).await.is_ok() {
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
            let _ = child.kill().await;
            is_running.store(false, Ordering::SeqCst);
            return Err("Xray-core did not start listening within 3 seconds".into());
        }
    }

    // Background monitor: if Xray crashes unexpectedly, tear down sibling sing-box TUN too
    let is_running_clone = is_running.clone();
    let app_monitor = app.clone();
    tokio::spawn(async move {
        let status = child.wait().await;
        if session_id.load(Ordering::SeqCst) != session {
            return;
        }
        let app_state = app_monitor.state::<crate::commands::AppState>();
        if app_state.failover_probing.load(Ordering::SeqCst) {
            return;
        }
        crate::commands::kill_active_pids(&app_state).await;
        let mut state = vpn_state.lock().await;
        if session_id.load(Ordering::SeqCst) != session {
            return;
        }
        app_state.ipv6_block.lock().await.take();
        is_running_clone.store(false, Ordering::SeqCst);
        crate::commands::clear_app_system_proxy();
        *state = VpnState::default();
        let _ = app_monitor.emit(
            "vpn:stateChanged",
            VpnState {
                status: "disconnected".into(),
                profile: None,
                stats: VpnStats::default(),
            },
        );
        println!("Xray-core process exited: {:?}", status);
    });

    Ok(pid)
}

pub async fn detect_core_version(bin_path: &Path) -> Option<String> {
    let mut cmd = Command::new(bin_path);
    cmd.arg("version");
    #[cfg(windows)]
    cmd.creation_flags(0x08000000);
    let output = tokio::time::timeout(Duration::from_secs(3), cmd.output())
        .await
        .ok()?
        .ok()?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let first_line = stdout.lines().next()?.trim();
    if let Some(rest) = first_line.strip_prefix("sing-box version ") {
        return Some(rest.trim().to_string());
    }
    if let Some(rest) = first_line.strip_prefix("Xray ") {
        return Some(rest.split_whitespace().next().unwrap_or(rest).trim().to_string());
    }
    if !first_line.is_empty() {
        Some(first_line.to_string())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_core_engine_according_to_setting_and_protocol() {
        let xhttp = json!({
            "protocol": "vless",
            "vpnCore": "auto",
            "singboxConfig": { "transport": "xhttp" }
        });
        assert_eq!(resolve_engine(&xhttp), ActiveEngine::Xray);

        let xhttp_ech = json!({
            "protocol": "vless",
            "vpnCore": "auto",
            "singboxConfig": { "transport": "xhttp", "ech": "cloudflare-ech.com+udp://1.1.1.1" }
        });
        assert_eq!(resolve_engine(&xhttp_ech), ActiveEngine::Singbox);

        let xhttp_forced_sb = json!({
            "protocol": "vless",
            "vpnCore": "singbox",
            "singboxConfig": { "transport": "xhttp" }
        });
        assert_eq!(resolve_engine(&xhttp_forced_sb), ActiveEngine::Singbox);

        let ws_auto = json!({
            "protocol": "vless",
            "vpnCore": "auto",
            "singboxConfig": { "transport": "ws" }
        });
        assert_eq!(resolve_engine(&ws_auto), ActiveEngine::Singbox);

        let ws_forced_xray = json!({
            "protocol": "vless",
            "vpnCore": "xray",
            "singboxConfig": { "transport": "ws" }
        });
        assert_eq!(resolve_engine(&ws_forced_xray), ActiveEngine::Xray);

        let hy2_forced_xray = json!({
            "protocol": "hysteria2",
            "vpnCore": "xray",
            "singboxConfig": { "hysteriaObfs": "gecko" }
        });
        assert_eq!(resolve_engine(&hy2_forced_xray), ActiveEngine::Singbox);

        let tuic_forced_xray = json!({
            "protocol": "tuic",
            "vpnCore": "xray",
            "singboxConfig": {}
        });
        assert_eq!(resolve_engine(&tuic_forced_xray), ActiveEngine::Singbox);

        let anytls_forced_xray = json!({
            "protocol": "anytls",
            "vpnCore": "xray",
            "singboxConfig": {}
        });
        assert_eq!(resolve_engine(&anytls_forced_xray), ActiveEngine::Singbox);

        let wg_auto = json!({
            "protocol": "wireguard",
            "vpnCore": "auto",
            "singboxConfig": {}
        });
        assert_eq!(resolve_engine(&wg_auto), ActiveEngine::Singbox);

        let wg_forced_xray = json!({
            "protocol": "wireguard",
            "vpnCore": "xray",
            "singboxConfig": {}
        });
        assert_eq!(resolve_engine(&wg_forced_xray), ActiveEngine::Xray);
    }

    #[tokio::test]
    async fn bundled_xray_accepts_generated_vless_xhttp_reality_ws_vmess_trojan_ss_and_batch_configs() {
        let bundled_xray = Path::new(env!("CARGO_MANIFEST_DIR")).join("../resources/xray/xray.exe");
        let profiles = vec![
            json!({
                "id": "p-xhttp",
                "protocol": "vless",
                "serverAddress": "192.0.2.10",
                "port": 443,
                "singboxConfig": {
                    "uuid": "00000000-0000-4000-8000-000000000001",
                    "transport": "xhttp",
                    "mode": "stream-up",
                    "path": "/xhttp",
                    "host": "cdn.example.com",
                    "sni": "cdn.example.com",
                    "security": "tls",
                    "fingerprint": "chrome",
                    "extra": {
                        "xPaddingBytes": "100-1000",
                        "xmux": { "maxConcurrency": "16-32", "hMaxRequestTimes": "600-900" }
                    }
                }
            }),
            json!({
                "id": "p-reality",
                "protocol": "vless",
                "serverAddress": "192.0.2.11",
                "port": 443,
                "singboxConfig": {
                    "uuid": "00000000-0000-4000-8000-000000000002",
                    "transport": "tcp",
                    "flow": "xtls-rprx-vision",
                    "security": "reality",
                    "sni": "www.microsoft.com",
                    "fingerprint": "chrome",
                    "publicKey": "m7R0f4S2p5L8x1N3v6K9q2W5t8Y1z4C7b0F3h6J9m2A",
                    "shortId": "1a2b3c4d",
                    "spiderX": "/"
                }
            }),
            json!({
                "id": "p-ws",
                "protocol": "vmess",
                "serverAddress": "192.0.2.12",
                "port": 443,
                "singboxConfig": {
                    "uuid": "00000000-0000-4000-8000-000000000003",
                    "encryption": "auto",
                    "transport": "ws",
                    "path": "/ws?ed=2048",
                    "host": "ws.example.com",
                    "sni": "ws.example.com",
                    "security": "tls"
                }
            }),
            json!({
                "id": "p-trojan",
                "protocol": "trojan",
                "serverAddress": "192.0.2.13",
                "port": 443,
                "singboxConfig": {
                    "uuid": "secret-password",
                    "transport": "grpc",
                    "serviceName": "grpc-svc",
                    "sni": "grpc.example.com",
                    "security": "tls"
                }
            }),
            json!({
                "id": "p-ss",
                "protocol": "shadowsocks",
                "serverAddress": "192.0.2.14",
                "port": 8388,
                "singboxConfig": {
                    "uuid": "ss-password",
                    "method": "aes-256-gcm",
                    "transport": "tcp",
                    "security": "none"
                }
            }),
            json!({
                "id": "p-wg",
                "protocol": "wireguard",
                "serverAddress": "192.0.2.15",
                "port": 51820,
                "singboxConfig": {
                    "wgPrivateKey": "gA8Q2sL9zT4nV7bC1xE6rM0wK5jH3pF8yD2uN4vB9mQ=",
                    "wgPublicKey": "bF3kM9pW2xL7vN4qT8rH1cJ5yD6sA0eG3uZ8wB2nK4Y=",
                    "wgAddress": ["172.16.0.2/32", "2606:4700:110:8a36::2/128"],
                    "wgReserved": [12, 34, 56],
                    "wgMtu": 1280,
                    "wgKeepalive": 25
                }
            }),
            json!({
                "id": "p-frag-chain",
                "protocol": "vless",
                "serverAddress": "192.0.2.16",
                "port": 443,
                "tlsFragment": true,
                "tlsFragmentPackets": "tlshello",
                "tlsFragmentLength": "10-50",
                "tlsFragmentInterval": "10-20",
                "chainEntryProfile": {
                    "id": "p-entry",
                    "protocol": "vless",
                    "serverAddress": "192.0.2.17",
                    "port": 443,
                    "singboxConfig": {
                        "uuid": "00000000-0000-4000-8000-000000000017",
                        "transport": "xhttp",
                        "mode": "stream-up",
                        "path": "/entry",
                        "host": "entry.example.com",
                        "sni": "entry.example.com",
                        "security": "tls",
                        "fingerprint": "chrome"
                    }
                },
                "singboxConfig": {
                    "uuid": "00000000-0000-4000-8000-000000000016",
                    "transport": "tcp",
                    "sni": "exit.example.com",
                    "security": "tls",
                    "fingerprint": "chrome"
                }
            }),
        ];

        let single_path = std::env::temp_dir().join(format!("securevpn-xray-single-{}.json", std::process::id()));
        for p in &profiles {
            build_xray_config(p, &single_path, 28100).await.unwrap();
            if bundled_xray.is_file() {
                let check = Command::new(&bundled_xray)
                    .args(["run", "-test", "-c"])
                    .arg(&single_path)
                    .output()
                    .await
                    .unwrap();
                assert!(
                    check.status.success(),
                    "Xray rejected config for {}: {}\n{}",
                    p["id"],
                    String::from_utf8_lossy(&check.stdout),
                    String::from_utf8_lossy(&check.stderr)
                );
            }
        }
        let _ = std::fs::remove_file(&single_path);

        let batch_path = std::env::temp_dir().join(format!("securevpn-xray-batch-{}.json", std::process::id()));
        let map = build_xray_batch_test_config(&profiles, &batch_path, 28200).await.unwrap();
        assert_eq!(map.len(), profiles.len());
        if bundled_xray.is_file() {
            let check = Command::new(&bundled_xray)
                .args(["run", "-test", "-c"])
                .arg(&batch_path)
                .output()
                .await
                .unwrap();
            assert!(
                check.status.success(),
                "Xray rejected batch config: {}\n{}",
                String::from_utf8_lossy(&check.stdout),
                String::from_utf8_lossy(&check.stderr)
            );
        }
        let _ = std::fs::remove_file(&batch_path);
    }
}
