//! `secure-vpnd` — Privileged Linux background daemon managed by systemd.
//! Listens on `/run/secure-vpn/daemon.sock` (JSON-RPC 2.0 over Unix socket) and serves
//! `secure-vpn` CLI, `secure-vpn tui`, and `secure-vpn-desktop` Tauri GUI.

use std::path::PathBuf;
use std::sync::Arc;

use clap::Parser;
use secure_vpn_cli::engine::VpnController;
use securevpn_core::linux_net::{disable_linux_system_proxy, remove_linux_killswitch};
use securevpn_core::rpc::DEFAULT_SOCKET_PATH;
#[cfg(unix)]
use securevpn_core::rpc::{RpcRequest, RpcResponse};
use securevpn_core::store::StateStore;
#[cfg(unix)]
use securevpn_core::updaters::LinuxEdition;
#[cfg(unix)]
use serde_json::{json, Value};

#[derive(Parser, Debug)]
#[command(name = "secure-vpnd", version, about = "Secure VPN Linux Background Daemon")]
struct Args {
    /// Unix domain socket path
    #[arg(long, default_value = DEFAULT_SOCKET_PATH)]
    socket: PathBuf,
    /// Data directory for profiles, subscriptions, settings, and usage
    #[arg(long)]
    data_dir: Option<PathBuf>,
    /// Remove Kill Switch firewall tables and shell proxy files, then exit (used by systemd ExecStopPost)
    #[arg(long)]
    cleanup_only: bool,
}

#[tokio::main]
async fn main() {
    let args = Args::parse();

    if args.cleanup_only {
        remove_linux_killswitch();
        disable_linux_system_proxy();
        return;
    }

    let data_dir = args
        .data_dir
        .unwrap_or_else(StateStore::default_linux_data_dir);
    let ctrl = Arc::new(VpnController::new(StateStore::new(data_dir)));

    // Auto-connect on daemon boot if enabled
    let settings = ctrl.store.load_settings();
    if settings.auto_connect {
        let ctrl_auto = ctrl.clone();
        tokio::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_secs(2)).await;
            let _ = ctrl_auto.connect(None, None, None).await;
        });
    }

    #[cfg(unix)]
    {
        if let Err(err) = serve_unix_socket(ctrl.clone(), &args.socket).await {
            eprintln!("secure-vpnd error: {err}");
            ctrl.disconnect().await;
            std::process::exit(1);
        }
    }

    #[cfg(not(unix))]
    {
        let _ = ctrl;
        eprintln!("secure-vpnd is a Linux/Unix daemon (use Secure VPN Desktop on Windows).");
    }
}

#[cfg(unix)]
async fn serve_unix_socket(ctrl: Arc<VpnController>, socket_path: &PathBuf) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
    use tokio::net::UnixListener;

    if let Some(parent) = socket_path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("Failed creating socket dir: {e}"))?;
    }
    if socket_path.exists() {
        let _ = std::fs::remove_file(socket_path);
    }

    let listener = UnixListener::bind(socket_path)
        .map_err(|e| format!("Failed binding {}: {e}", socket_path.display()))?;
    let _ = std::fs::set_permissions(socket_path, std::fs::Permissions::from_mode(0o660));
    eprintln!("secure-vpnd v{} listening on {}", env!("CARGO_PKG_VERSION"), socket_path.display());

    let mut sigterm =
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .map_err(|e| e.to_string())?;
    let mut sigint =
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::interrupt())
            .map_err(|e| e.to_string())?;

    loop {
        tokio::select! {
            _ = sigterm.recv() => {
                eprintln!("secure-vpnd received SIGTERM — disconnecting cleanly...");
                ctrl.disconnect().await;
                let _ = std::fs::remove_file(socket_path);
                return Ok(());
            }
            _ = sigint.recv() => {
                eprintln!("secure-vpnd received SIGINT — disconnecting cleanly...");
                ctrl.disconnect().await;
                let _ = std::fs::remove_file(socket_path);
                return Ok(());
            }
            accept_res = listener.accept() => {
                let Ok((stream, _)) = accept_res else { continue };
                let ctrl_conn = ctrl.clone();
                tokio::spawn(async move {
                    let (r, mut w) = stream.into_split();
                    let mut reader = BufReader::new(r);
                    let mut line = String::new();
                    while reader.read_line(&mut line).await.unwrap_or(0) > 0 {
                        let resp = match serde_json::from_str::<RpcRequest>(line.trim()) {
                            Ok(req) => handle_rpc(&ctrl_conn, req).await,
                            Err(e) => RpcResponse::err(0, format!("Invalid JSON-RPC request: {e}")),
                        };
                        let payload = serde_json::to_string(&resp).unwrap_or_default() + "\n";
                        if w.write_all(payload.as_bytes()).await.is_err() {
                            break;
                        }
                        line.clear();
                    }
                });
            }
        }
    }
}

#[cfg(unix)]
async fn handle_rpc(ctrl: &VpnController, req: RpcRequest) -> RpcResponse {
    let id = req.id;
    let p = req.params;
    let res: Result<Value, String> = match req.method.as_str() {
        "status" => Ok(serde_json::to_value(ctrl.state.lock().await.clone()).unwrap_or(Value::Null)),
        "connect" => {
            if let Some(prof_val) = p.get("profileObject").filter(|v| v.is_object()) {
                match serde_json::from_value(prof_val.clone()) {
                    Ok(profile) => ctrl
                        .connect_profile(
                            profile,
                            p.get("mode").and_then(Value::as_str),
                            p.get("core").and_then(Value::as_str),
                        )
                        .await
                        .map(|s| serde_json::to_value(s).unwrap()),
                    Err(e) => Err(format!("Invalid profile object: {e}")),
                }
            } else {
                ctrl.connect(
                    p.get("profile").and_then(Value::as_str),
                    p.get("mode").and_then(Value::as_str),
                    p.get("core").and_then(Value::as_str),
                )
                .await
                .map(|s| serde_json::to_value(s).unwrap())
            }
        }
        "disconnect" => {
            ctrl.disconnect().await;
            Ok(json!({ "disconnected": true }))
        }
        "profiles.list" => Ok(serde_json::to_value(ctrl.store.load_profiles()).unwrap()),
        "profiles.delete" => {
            let target = p.get("id").and_then(Value::as_str).unwrap_or("");
            let mut list = ctrl.store.load_profiles();
            let before = list.len();
            list.retain(|item| item.id != target && !item.name.eq_ignore_ascii_case(target));
            ctrl.store.save_profiles(&list).map(|_| json!({ "removed": before - list.len() }))
        }
        "profiles.import" => {
            let content = p.get("content").and_then(Value::as_str).unwrap_or("");
            let name = p.get("name").and_then(Value::as_str);
            ctrl.import_text(content, name).map(|n| json!({ "imported": n }))
        }
        "subs.list" => Ok(serde_json::to_value(ctrl.store.load_subscriptions()).unwrap()),
        "subs.add" => {
            let url = p.get("url").and_then(Value::as_str).unwrap_or("");
            let name = p.get("name").and_then(Value::as_str);
            ctrl.fetch_and_add_subscription(url, name).await
        }
        "subs.refresh" => {
            let subs = ctrl.store.load_subscriptions();
            let mut updated = Vec::new();
            for s in subs {
                if let Ok(r) = ctrl.fetch_and_add_subscription(&s.url, Some(&s.name)).await {
                    updated.push(r);
                }
            }
            Ok(json!({ "refreshed": updated }))
        }
        "settings.get" => Ok(serde_json::to_value(ctrl.store.load_settings()).unwrap()),
        "settings.set" => {
            let mut s = ctrl.store.load_settings();
            if let Ok(merged) = apply_setting_patch(&mut s, &p) {
                ctrl.store.save_settings(&s).map(|_| merged)
            } else {
                Err("Invalid setting patch".into())
            }
        }
        "logs.get" => {
            let list: Vec<_> = ctrl.logs.lock().await.iter().cloned().collect();
            Ok(serde_json::to_value(list).unwrap())
        }
        "usage.get" => Ok(serde_json::to_value(ctrl.usage_history()).unwrap()),
        "usage.clear" => ctrl.store.clear_usage().map(|_| json!({ "cleared": true })),
        "core.check" => ctrl.check_cores().await,
        "core.update" => {
            let c = p.get("core").and_then(Value::as_str).unwrap_or("singbox");
            ctrl.update_core(c).await
        }
        "rules.update" => ctrl.update_rules().await,
        "update.check" => {
            let ed = if p.get("edition").and_then(Value::as_str) == Some("desktop") {
                LinuxEdition::Desktop
            } else {
                LinuxEdition::Cli
            };
            ctrl.check_updates(ed).await
        }
        "update.install" => {
            let ed = if p.get("edition").and_then(Value::as_str) == Some("desktop") {
                LinuxEdition::Desktop
            } else {
                LinuxEdition::Cli
            };
            ctrl.install_app_update(ed).await
        }
        other => Err(format!("Unknown RPC method '{other}'")),
    };

    match res {
        Ok(val) => RpcResponse::ok(id, val),
        Err(err) => RpcResponse::err(id, err),
    }
}

#[cfg(unix)]
fn apply_setting_patch(s: &mut securevpn_core::models::AppSettings, p: &Value) -> Result<Value, String> {
    let key = p.get("key").and_then(Value::as_str).ok_or("Missing key")?;
    let val = p.get("value").and_then(Value::as_str).ok_or("Missing value")?;
    let b = matches!(val.to_ascii_lowercase().as_str(), "1" | "true" | "on" | "yes");
    match key {
        "bypass-iran" => s.bypass_iran_routes = b,
        "bypass-private" => s.bypass_private_ips = b,
        "kill-switch" => s.kill_switch = b,
        "block-ads" => s.block_ads = b,
        "block-malware" => s.block_malware = b,
        "tls-fragment" => s.tls_fragment = b,
        "allow-lan" => s.allow_lan = b,
        "auto-connect" => s.auto_connect = b,
        "auto-failover" => s.auto_failover = b,
        "prefer-ipv6" => s.prefer_ipv6 = b,
        "mode" | "connection-mode" => s.connection_mode = val.to_string(),
        "core" | "vpn-core" => s.vpn_core = val.to_string(),
        "tun-stack" => s.tun_stack = val.to_string(),
        "lan-port" => s.lan_proxy_port = val.parse().map_err(|_| "Invalid port")?,
        "mtu" => s.mtu_size = val.parse().map_err(|_| "Invalid MTU")?,
        "split-tunnel-mode" => s.split_tunnel_mode = val.to_string(),
        "split-tunnel-apps" => {
            s.split_tunnel_apps = val.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect();
        }
        _ => return Err(format!("Unknown setting key '{key}'")),
    }
    Ok(serde_json::to_value(s).unwrap())
}
