//! Cross-platform OpenVPN engine:
//! 1. `.ovpn` profile parser (remote, port, proto, inline certs/keys, auth requirements).
//! 2. Security-hardened directive sanitizer (blocks untrusted shell/script/plugin execution).
//! 3. OpenVPN Management Interface v3 async client (state streaming, password/passphrase
//!    injection over loopback TCP, `bytecount` traffic telemetry, graceful `SIGTERM` teardown).

use std::net::TcpListener as StdTcpListener;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use rand::Rng;
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio::process::Command;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Dangerous OpenVPN directives that could run arbitrary OS commands or load native DLLs/SOs
/// when running elevated as Administrator/root. Always stripped before execution.
const BLOCKED_DIRECTIVES: &[&str] = &[
    "up",
    "down",
    "tls-verify",
    "ipchange",
    "client-connect",
    "client-disconnect",
    "learn-address",
    "auth-user-pass-verify",
    "route-up",
    "route-pre-down",
    "plugin",
    "script-security",
    "management",
    "management-hold",
    "management-query-passwords",
    "management-client",
    "management-forget-disconnect",
    "management-signal",
    "daemon",
    "writepid",
    "status",
    "log",
    "log-append",
    "setenv",
    "setenv-safe",
    "askpass",
    "windows-driver",
    "dev-node",
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct OpenVpnConfig {
    /// Raw `.ovpn` configuration content (with inline `<ca>`, `<cert>`, `<key>`, `<tls-auth>`, etc.)
    pub ovpn_content: String,
    /// Optional private key passphrase (only needed if `<key>` is encrypted)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key_passphrase: Option<String>,
    /// Override remote host if edited manually
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remote_host: Option<String>,
    /// Override remote port if edited manually
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remote_port: Option<u16>,
    /// Transport protocol (`"udp"` or `"tcp"`)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proto: Option<String>,
    /// Optional cipher override (e.g. `AES-256-GCM:AES-128-GCM:CHACHA20-POLY1305`)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data_ciphers: Option<String>,
    /// True if the `.ovpn` specifies `auth-user-pass`
    #[serde(default)]
    pub requires_auth: bool,
    /// Optional bypass private LAN / custom DNS behavior
    #[serde(default)]
    pub route_nopull: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ParsedOvpnSummary {
    pub name: String,
    pub remote_host: String,
    pub remote_port: u16,
    pub proto: String,
    pub dev_type: String,
    pub requires_auth: bool,
    pub has_inline_ca: bool,
    pub has_inline_cert: bool,
    pub has_inline_key: bool,
    pub has_tls_auth_or_crypt: bool,
    pub key_encrypted: bool,
    pub stripped_directives: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct OpenVpnLaunchOptions {
    pub ovpn_content: String,
    pub username: String,
    pub password: String,
    pub key_passphrase: String,
    pub bypass_private_ips: bool,
    pub adapter_name: String,
    pub work_dir: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpenVpnEvent {
    Log { level: String, message: String },
    State { state: String, detail: String, local_ip: Option<String>, remote_ip: Option<String> },
    ByteCount { bytes_in: u64, bytes_out: u64 },
    AuthFailed(String),
    Exited(i32),
}

/// Checks if raw text looks like an OpenVPN `.ovpn` configuration file.
pub fn looks_like_ovpn(content: &str) -> bool {
    let mut has_remote = false;
    let mut has_ovpn_marker = false;
    for raw in content.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        let lower = line.to_ascii_lowercase();
        if lower.starts_with("remote ") {
            has_remote = true;
        }
        if lower == "client"
            || lower.starts_with("dev tun")
            || lower.starts_with("dev tap")
            || lower.starts_with("proto udp")
            || lower.starts_with("proto tcp")
            || lower.starts_with("<ca>")
            || lower.starts_with("<tls-crypt")
            || lower.starts_with("<tls-auth>")
            || lower.starts_with("tls-client")
        {
            has_ovpn_marker = true;
        }
    }
    has_remote && has_ovpn_marker
}

/// Parses an `.ovpn` file and extracts host, port, transport, inline certificate metadata,
/// and any unsafe directives that will be stripped before execution.
pub fn parse_ovpn_content(raw: &str, fallback_name: Option<&str>) -> Result<ParsedOvpnSummary, String> {
    let content = raw.trim_start_matches('\u{feff}').trim();
    if content.is_empty() {
        return Err("OpenVPN configuration is empty".into());
    }

    let mut remote_host = String::new();
    let mut remote_port: u16 = 1194;
    let mut proto = "udp".to_string();
    let mut dev_type = "tun".to_string();
    let mut requires_auth = false;
    let mut has_inline_ca = false;
    let mut has_inline_cert = false;
    let mut has_inline_key = false;
    let mut has_tls_auth_or_crypt = false;
    let mut key_encrypted = false;
    let mut stripped_directives = Vec::new();
    let mut in_block: Option<String> = None;

    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }

        if let Some(ref tag) = in_block {
            if line.eq_ignore_ascii_case(&format!("</{tag}>")) {
                in_block = None;
            } else if tag == "key"
                && (line.contains("ENCRYPTED") || line.contains("Proc-Type: 4,ENCRYPTED"))
            {
                key_encrypted = true;
            }
            continue;
        }

        if line.starts_with('#') || line.starts_with(';') {
            continue;
        }

        if line.starts_with('<') && line.ends_with('>') && !line.starts_with("</") {
            let tag = line[1..line.len() - 1].trim().to_ascii_lowercase();
            match tag.as_str() {
                "ca" => has_inline_ca = true,
                "cert" => has_inline_cert = true,
                "key" => has_inline_key = true,
                "tls-auth" | "tls-crypt" | "tls-crypt-v2" => has_tls_auth_or_crypt = true,
                _ => {}
            }
            in_block = Some(tag);
            continue;
        }

        let tokens: Vec<&str> = line.split_whitespace().collect();
        if tokens.is_empty() {
            continue;
        }
        let directive = tokens[0].to_ascii_lowercase();

        if BLOCKED_DIRECTIVES.contains(&directive.as_str()) {
            if !stripped_directives.contains(&directive) {
                stripped_directives.push(directive.clone());
            }
            continue;
        }

        match directive.as_str() {
            "remote" if tokens.len() >= 2 && remote_host.is_empty() => {
                remote_host = tokens[1].trim_matches('"').to_string();
                if let Some(port_tok) = tokens.get(2) {
                    if let Ok(p) = port_tok.parse::<u16>() {
                        remote_port = p;
                    }
                }
                if let Some(proto_tok) = tokens.get(3) {
                    proto = normalize_proto(proto_tok);
                }
            }
            "port" | "rport" if tokens.len() >= 2 => {
                if let Ok(p) = tokens[1].parse::<u16>() {
                    remote_port = p;
                }
            }
            "proto" if tokens.len() >= 2 => {
                proto = normalize_proto(tokens[1]);
            }
            "dev" if tokens.len() >= 2 => {
                let d = tokens[1].to_ascii_lowercase();
                if d.starts_with("tap") {
                    dev_type = "tap".into();
                } else {
                    dev_type = "tun".into();
                }
            }
            "auth-user-pass" => {
                requires_auth = true;
            }
            _ => {}
        }
    }

    if remote_host.is_empty() {
        return Err("OpenVPN config is missing a `remote <host> [port]` directive".into());
    }

    let name = fallback_name
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(String::from)
        .unwrap_or_else(|| format!("OpenVPN-{}", remote_host));

    Ok(ParsedOvpnSummary {
        name,
        remote_host,
        remote_port,
        proto,
        dev_type,
        requires_auth,
        has_inline_ca,
        has_inline_cert,
        has_inline_key,
        has_tls_auth_or_crypt,
        key_encrypted,
        stripped_directives,
    })
}

fn normalize_proto(raw: &str) -> String {
    let lower = raw.trim().to_ascii_lowercase();
    if lower.starts_with("tcp") {
        "tcp".into()
    } else {
        "udp".into()
    }
}

/// Sanitizes an `.ovpn` configuration by removing unsafe command-execution/plugin/management
/// directives while preserving inline certificate blocks and injecting safe managed directives.
pub fn sanitize_ovpn_config(
    raw: &str,
    adapter_name: &str,
    is_windows: bool,
    bypass_private_ips: bool,
) -> Result<(String, ParsedOvpnSummary), String> {
    let summary = parse_ovpn_content(raw, None)?;
    let content = raw.trim_start_matches('\u{feff}');

    let mut out = String::with_capacity(content.len() + 512);
    out.push_str("# Sanitized by Secure VPN\n");

    let mut in_block: Option<String> = None;
    let mut has_block_outside_dns = false;

    for raw_line in content.lines() {
        let trimmed = raw_line.trim();
        if let Some(ref tag) = in_block {
            out.push_str(raw_line);
            out.push('\n');
            if trimmed.eq_ignore_ascii_case(&format!("</{tag}>")) {
                in_block = None;
            }
            continue;
        }

        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with(';') {
            continue;
        }

        if trimmed.starts_with('<') && trimmed.ends_with('>') && !trimmed.starts_with("</") {
            let tag = trimmed[1..trimmed.len() - 1].trim().to_ascii_lowercase();
            // Reject inline external auth-user-pass file blocks or unknown dangerous blocks
            if tag == "auth-user-pass" {
                continue;
            }
            in_block = Some(tag);
            out.push_str(raw_line);
            out.push('\n');
            continue;
        }

        let tokens: Vec<&str> = trimmed.split_whitespace().collect();
        if tokens.is_empty() {
            continue;
        }
        let directive = tokens[0].to_ascii_lowercase();

        if BLOCKED_DIRECTIVES.contains(&directive.as_str()) {
            continue;
        }

        // Convert `auth-user-pass <path>` to bare `auth-user-pass` so management interface supplies
        // credentials cleanly without reading arbitrary host paths.
        if directive == "auth-user-pass" {
            out.push_str("auth-user-pass\n");
            continue;
        }

        if directive == "block-outside-dns" {
            has_block_outside_dns = true;
        }

        out.push_str(trimmed);
        out.push('\n');
    }

    // Always enforce safe non-script execution mode
    out.push_str("script-security 1\n");
    out.push_str("auth-nocache\n");

    if is_windows {
        if summary.dev_type == "tun" {
            out.push_str("windows-driver wintun\n");
            if !adapter_name.trim().is_empty() {
                out.push_str(&format!("dev-node \"{}\"\n", adapter_name.trim()));
            }
        }
        if !has_block_outside_dns {
            out.push_str("block-outside-dns\n");
        }
    } else if summary.dev_type == "tun" && !adapter_name.trim().is_empty() {
        out.push_str(&format!("dev {}\n", adapter_name.trim()));
        out.push_str("dev-type tun\n");
    }

    if bypass_private_ips {
        out.push_str("route 10.0.0.0 255.0.0.0 net_gateway\n");
        out.push_str("route 172.16.0.0 255.240.0.0 net_gateway\n");
        out.push_str("route 192.168.0.0 255.255.0.0 net_gateway\n");
    }

    Ok((out, summary))
}

/// Escapes a credential value for OpenVPN Management Interface quoted strings.
pub fn escape_mgmt_arg(val: &str) -> String {
    let mut out = String::with_capacity(val.len() + 2);
    out.push('"');
    for ch in val.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\r' | '\n' => {}
            _ => out.push(ch),
        }
    }
    out.push('"');
    out
}

/// Parses an OpenVPN Management `>STATE:` notification line.
/// Format: `>STATE:timestamp,STATE_NAME,description,local_ip,remote_ip,...`
pub fn parse_state_line(line: &str) -> Option<OpenVpnEvent> {
    let rest = line.strip_prefix(">STATE:")?;
    let parts: Vec<&str> = rest.split(',').collect();
    if parts.len() < 2 {
        return None;
    }
    let state = parts[1].trim().to_string();
    let detail = parts.get(2).map(|s| s.trim().to_string()).unwrap_or_default();
    let local_ip = parts
        .get(3)
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(String::from);
    let remote_ip = parts
        .get(4)
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(String::from);
    Some(OpenVpnEvent::State {
        state,
        detail,
        local_ip,
        remote_ip,
    })
}

/// Parses an OpenVPN Management `>BYTECOUNT:in,out` notification line.
pub fn parse_bytecount_line(line: &str) -> Option<(u64, u64)> {
    let rest = line.strip_prefix(">BYTECOUNT:")?;
    let (in_str, out_str) = rest.split_once(',')?;
    let bytes_in = in_str.trim().parse::<u64>().ok()?;
    let bytes_out = out_str.trim().parse::<u64>().ok()?;
    Some((bytes_in, bytes_out))
}

fn allocate_ephemeral_port() -> Result<u16, String> {
    let listener = StdTcpListener::bind("127.0.0.1:0")
        .map_err(|e| format!("Could not allocate loopback management port: {e}"))?;
    let port = listener
        .local_addr()
        .map_err(|e| format!("Could not inspect loopback port: {e}"))?
        .port();
    drop(listener);
    Ok(port)
}

fn generate_mgmt_password() -> String {
    let mut rng = rand::thread_rng();
    const CHARS: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz23456789";
    (0..24)
        .map(|_| CHARS[rng.gen_range(0..CHARS.len())] as char)
        .collect()
}

fn write_restricted_file(path: &Path, content: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Could not create OpenVPN work dir: {e}"))?;
    }
    std::fs::write(path, content)
        .map_err(|e| format!("Could not write OpenVPN file {}: {e}", path.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

/// Drives a live OpenVPN Management Interface v3 TCP session.
/// Exposed as `pub` so unit tests can verify the complete state machine against a local mock TCP server.
pub async fn run_management_session<F>(
    port: u16,
    mgmt_password: &str,
    username: &str,
    password: &str,
    key_passphrase: &str,
    stop_signal: Arc<AtomicBool>,
    mut on_event: F,
) -> Result<(), String>
where
    F: FnMut(OpenVpnEvent) + Send,
{
    let addr = format!("127.0.0.1:{port}");
    let mut stream = None;
    for _ in 0..40 {
        if stop_signal.load(Ordering::SeqCst) {
            return Ok(());
        }
        match TcpStream::connect(&addr).await {
            Ok(s) => {
                stream = Some(s);
                break;
            }
            Err(_) => tokio::time::sleep(Duration::from_millis(125)).await,
        }
    }
    let stream = stream.ok_or_else(|| "Timed out connecting to OpenVPN management socket".to_string())?;

    let (read_half, mut write_half) = stream.into_split();
    let mut reader = BufReader::new(read_half);

    // Send management password right away (OpenVPN waits for ENTER PASSWORD: without newline)
    write_half
        .write_all(format!("{mgmt_password}\r\n").as_bytes())
        .await
        .map_err(|e| format!("Management auth write failed: {e}"))?;
    write_half.flush().await.map_err(|e| e.to_string())?;

    // Subscribe to state, bytecount, and release hold
    for cmd in ["state on", "bytecount 1", "hold off", "hold release"] {
        write_half
            .write_all(format!("{cmd}\r\n").as_bytes())
            .await
            .map_err(|e| format!("Management init command '{cmd}' failed: {e}"))?;
    }
    write_half.flush().await.map_err(|e| e.to_string())?;

    let mut line = String::new();
    let mut sent_sigterm = false;

    loop {
        if stop_signal.load(Ordering::SeqCst) && !sent_sigterm {
            sent_sigterm = true;
            let _ = write_half.write_all(b"signal SIGTERM\r\n").await;
            let _ = write_half.flush().await;
        }

        line.clear();
        let read_res = tokio::time::timeout(Duration::from_millis(400), reader.read_line(&mut line)).await;
        match read_res {
            Err(_) => {
                // Poll timeout -> loop back to check stop_signal
                continue;
            }
            Ok(Ok(0)) => {
                // Management socket closed (OpenVPN exited)
                break;
            }
            Ok(Err(_)) => break,
            Ok(Ok(_)) => {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }

                if let Some(ev) = parse_state_line(trimmed) {
                    on_event(ev);
                } else if let Some((bytes_in, bytes_out)) = parse_bytecount_line(trimmed) {
                    on_event(OpenVpnEvent::ByteCount { bytes_in, bytes_out });
                } else if trimmed.starts_with(">HOLD:") {
                    let _ = write_half.write_all(b"hold release\r\n").await;
                    let _ = write_half.flush().await;
                } else if trimmed.starts_with(">PASSWORD:Need 'Auth'") {
                    let cmd_u = format!("username \"Auth\" {}\r\n", escape_mgmt_arg(username));
                    let cmd_p = format!("password \"Auth\" {}\r\n", escape_mgmt_arg(password));
                    let _ = write_half.write_all(cmd_u.as_bytes()).await;
                    let _ = write_half.write_all(cmd_p.as_bytes()).await;
                    let _ = write_half.flush().await;
                } else if trimmed.starts_with(">PASSWORD:Need 'Private Key'") {
                    let cmd_p = format!(
                        "password \"Private Key\" {}\r\n",
                        escape_mgmt_arg(key_passphrase)
                    );
                    let _ = write_half.write_all(cmd_p.as_bytes()).await;
                    let _ = write_half.flush().await;
                } else if trimmed.starts_with(">PASSWORD:Verification Failed") {
                    on_event(OpenVpnEvent::AuthFailed(
                        "OpenVPN authentication failed (invalid username, password, or key passphrase)".into(),
                    ));
                } else if trimmed.starts_with(">FATAL:") {
                    on_event(OpenVpnEvent::Log {
                        level: "error".into(),
                        message: trimmed.trim_start_matches(">FATAL:").trim().to_string(),
                    });
                }
            }
        }
    }

    Ok(())
}

/// Handle returned by [`spawn_openvpn`] so callers can request graceful `SIGTERM` disconnect
/// and clean up temporary sanitized config/password files.
pub struct OpenVpnSessionHandle {
    pub pid: u32,
    pub stop_flag: Arc<AtomicBool>,
    pub config_path: PathBuf,
    pub pass_path: PathBuf,
}

impl OpenVpnSessionHandle {
    pub fn request_stop(&self) {
        self.stop_flag.store(true, Ordering::SeqCst);
    }

    pub fn cleanup_files(&self) {
        let _ = std::fs::remove_file(&self.config_path);
        let _ = std::fs::remove_file(&self.pass_path);
    }
}

/// Spawns `openvpn` with a sanitized `.ovpn` config and loopback Management Interface v3 controller.
pub async fn spawn_openvpn<F>(
    openvpn_bin: &Path,
    opts: OpenVpnLaunchOptions,
    on_event: F,
) -> Result<(OpenVpnSessionHandle, ParsedOvpnSummary), String>
where
    F: Fn(OpenVpnEvent) + Send + Sync + 'static,
{
    let is_windows = cfg!(windows);
    let (sanitized, summary) = sanitize_ovpn_config(
        &opts.ovpn_content,
        &opts.adapter_name,
        is_windows,
        opts.bypass_private_ips,
    )?;

    let mgmt_port = allocate_ephemeral_port()?;
    let mgmt_pass = generate_mgmt_password();
    let nonce: u32 = rand::thread_rng().gen();

    let config_path = opts.work_dir.join(format!("securevpn-ovpn-{nonce}.ovpn"));
    let pass_path = opts.work_dir.join(format!("securevpn-ovpn-{nonce}.pass"));

    write_restricted_file(&config_path, &sanitized)?;
    write_restricted_file(&pass_path, &format!("{mgmt_pass}\n"))?;

    let mut cmd = Command::new(openvpn_bin);
    cmd.arg("--config")
        .arg(&config_path)
        .arg("--management")
        .arg("127.0.0.1")
        .arg(mgmt_port.to_string())
        .arg(&pass_path)
        .arg("--management-hold")
        .arg("--management-query-passwords")
        .arg("--verb")
        .arg("3")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    if let Some(bin_dir) = openvpn_bin.parent() {
        cmd.current_dir(bin_dir);
    }

    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            let _ = std::fs::remove_file(&config_path);
            let _ = std::fs::remove_file(&pass_path);
            return Err(format!("Failed to start OpenVPN ({}): {e}", openvpn_bin.display()));
        }
    };

    let pid = child.id().unwrap_or(0);
    let stop_flag = Arc::new(AtomicBool::new(false));
    let on_event = Arc::new(on_event);

    // Stream stdout logs
    if let Some(stdout) = child.stdout.take() {
        let cb = on_event.clone();
        tokio::spawn(async move {
            let mut lines = BufReader::new(stdout).lines();
            while let Ok(Some(l)) = lines.next_line().await {
                let t = l.trim();
                if t.is_empty() {
                    continue;
                }
                let level = if t.contains("AUTH_FAILED") || t.contains("ERROR") || t.contains("FATAL") {
                    "error"
                } else if t.contains("WARNING") {
                    "warning"
                } else if t.contains("Initialization Sequence Completed") {
                    "success"
                } else {
                    "info"
                };
                cb(OpenVpnEvent::Log {
                    level: level.into(),
                    message: format!("[OpenVPN] {t}"),
                });
            }
        });
    }

    // Stream stderr logs
    if let Some(stderr) = child.stderr.take() {
        let cb = on_event.clone();
        tokio::spawn(async move {
            let mut lines = BufReader::new(stderr).lines();
            while let Ok(Some(l)) = lines.next_line().await {
                let t = l.trim();
                if !t.is_empty() {
                    cb(OpenVpnEvent::Log {
                        level: "warning".into(),
                        message: format!("[OpenVPN] {t}"),
                    });
                }
            }
        });
    }

    // Drive management socket in background
    {
        let cb = on_event.clone();
        let stop = stop_flag.clone();
        let user = opts.username.clone();
        let pass = opts.password.clone();
        let kp = opts.key_passphrase.clone();
        tokio::spawn(async move {
            if let Err(err) = run_management_session(mgmt_port, &mgmt_pass, &user, &pass, &kp, stop, move |ev| {
                cb(ev);
            })
            .await
            {
                log::warn!("OpenVPN management session ended: {err}");
            }
        });
    }

    // Wait for process exit and clean up temp files
    {
        let cb = on_event.clone();
        let cfg_p = config_path.clone();
        let pw_p = pass_path.clone();
        tokio::spawn(async move {
            let code = match child.wait().await {
                Ok(status) => status.code().unwrap_or(1),
                Err(_) => 1,
            };
            let _ = std::fs::remove_file(&cfg_p);
            let _ = std::fs::remove_file(&pw_p);
            cb(OpenVpnEvent::Exited(code));
        });
    }

    let handle = OpenVpnSessionHandle {
        pid,
        stop_flag,
        config_path,
        pass_path,
    };

    Ok((handle, summary))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::net::TcpListener;

    const SAMPLE_OVPN: &str = r#"
client
dev tun
proto udp
remote vpn.example.org 1194
resolv-retry infinite
nobind
persist-key
persist-tun
auth-user-pass /etc/should-be-stripped.txt
script-security 3
up /bin/evil.sh
down /bin/evil2.sh
plugin /tmp/pwn.so
management 0.0.0.0 9999
cipher AES-256-GCM
<ca>
-----BEGIN CERTIFICATE-----
MIIBFAKECA
-----END CERTIFICATE-----
</ca>
<tls-crypt>
-----BEGIN OpenVPN Static key V1-----
001122334455
-----END OpenVPN Static key V1-----
</tls-crypt>
"#;

    #[test]
    fn parses_ovpn_and_strips_dangerous_directives() {
        assert!(looks_like_ovpn(SAMPLE_OVPN));
        let (sanitized, summary) =
            sanitize_ovpn_config(SAMPLE_OVPN, "SecureVPN-OVPN", true, true).unwrap();

        assert_eq!(summary.remote_host, "vpn.example.org");
        assert_eq!(summary.remote_port, 1194);
        assert_eq!(summary.proto, "udp");
        assert_eq!(summary.dev_type, "tun");
        assert!(summary.requires_auth);
        assert!(summary.has_inline_ca);
        assert!(summary.has_tls_auth_or_crypt);
        assert!(summary.stripped_directives.contains(&"up".to_string()));
        assert!(summary.stripped_directives.contains(&"plugin".to_string()));
        assert!(summary.stripped_directives.contains(&"script-security".to_string()));

        // Dangerous directives must NEVER appear in sanitized config
        assert!(!sanitized.contains("/bin/evil.sh"));
        assert!(!sanitized.contains("/tmp/pwn.so"));
        assert!(!sanitized.contains("management 0.0.0.0"));
        assert!(!sanitized.contains("/etc/should-be-stripped.txt"));
        assert!(sanitized.contains("auth-user-pass\n"));
        assert!(sanitized.contains("script-security 1\n"));
        assert!(sanitized.contains("windows-driver wintun\n"));
        assert!(sanitized.contains("dev-node \"SecureVPN-OVPN\"\n"));
        assert!(sanitized.contains("block-outside-dns\n"));
        assert!(sanitized.contains("MIIBFAKECA"));
        assert!(sanitized.contains("001122334455"));
    }

    #[test]
    fn parses_state_and_bytecount_notifications() {
        let ev = parse_state_line(">STATE:1700000000,CONNECTED,SUCCESS,10.8.0.6,203.0.113.10,1194,,").unwrap();
        assert_eq!(
            ev,
            OpenVpnEvent::State {
                state: "CONNECTED".into(),
                detail: "SUCCESS".into(),
                local_ip: Some("10.8.0.6".into()),
                remote_ip: Some("203.0.113.10".into()),
            }
        );
        assert_eq!(parse_bytecount_line(">BYTECOUNT:123456,654321"), Some((123456, 654321)));
    }

    #[tokio::test]
    async fn management_session_handles_auth_state_bytecount_and_sigterm() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let stop_flag = Arc::new(AtomicBool::new(false));
        let stop_clone = stop_flag.clone();

        let server = tokio::spawn(async move {
            let (socket, _) = listener.accept().await.unwrap();
            let (r, mut w) = socket.into_split();
            let mut reader = BufReader::new(r);
            let mut line = String::new();

            // Expect management password
            reader.read_line(&mut line).await.unwrap();
            assert_eq!(line.trim(), "mgmt-secret-123");
            w.write_all(b"SUCCESS: password is correct\r\n>INFO:OpenVPN Management Interface Version 3\r\n")
                .await
                .unwrap();

            // Read init commands
            let mut init_cmds = Vec::new();
            for _ in 0..4 {
                line.clear();
                reader.read_line(&mut line).await.unwrap();
                init_cmds.push(line.trim().to_string());
            }
            assert!(init_cmds.contains(&"state on".to_string()));
            assert!(init_cmds.contains(&"bytecount 1".to_string()));
            assert!(init_cmds.contains(&"hold release".to_string()));

            // Prompt for Auth credentials
            w.write_all(b">PASSWORD:Need 'Auth' username/password\r\n").await.unwrap();
            line.clear();
            reader.read_line(&mut line).await.unwrap();
            assert_eq!(line.trim(), r#"username "Auth" "alice""#);
            line.clear();
            reader.read_line(&mut line).await.unwrap();
            assert_eq!(line.trim(), r#"password "Auth" "p\"ass\\word""#);

            // Emit state progression & bytecount
            w.write_all(b">STATE:1700000001,ASSIGN_IP,,10.8.0.2,\r\n").await.unwrap();
            w.write_all(b">STATE:1700000002,CONNECTED,SUCCESS,10.8.0.2,198.51.100.7\r\n").await.unwrap();
            w.write_all(b">BYTECOUNT:4096,2048\r\n").await.unwrap();
            w.flush().await.unwrap();

            // Wait for graceful SIGTERM
            line.clear();
            reader.read_line(&mut line).await.unwrap();
            assert_eq!(line.trim(), "signal SIGTERM");
        });

        let events = Arc::new(std::sync::Mutex::new(Vec::new()));
        let events_cb = events.clone();
        run_management_session(
            port,
            "mgmt-secret-123",
            "alice",
            r#"p"ass\word"#,
            "",
            stop_clone,
            move |ev| {
                let is_bc = matches!(ev, OpenVpnEvent::ByteCount { .. });
                events_cb.lock().unwrap().push(ev);
                if is_bc {
                    stop_flag.store(true, Ordering::SeqCst);
                }
            },
        )
        .await
        .unwrap();

        server.await.unwrap();
        let captured = events.lock().unwrap();
        assert!(captured.iter().any(|e| matches!(
            e,
            OpenVpnEvent::State { state, local_ip: Some(ip), .. } if state == "CONNECTED" && ip == "10.8.0.2"
        )));
        assert!(captured.iter().any(|e| matches!(
            e,
            OpenVpnEvent::ByteCount { bytes_in: 4096, bytes_out: 2048 }
        )));
    }
}
