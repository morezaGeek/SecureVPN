//! `secure-vpn` — Unified Headless Linux CLI & Interactive Terminal UI (`ratatui`).
//! Talks to `secure-vpnd` over `/run/secure-vpn/daemon.sock` when available, and seamlessly
//! operates locally in minimal containers / root environments without systemd.

use std::io::IsTerminal;
use std::path::PathBuf;

use clap::{Parser, Subcommand};
use secure_vpn_cli::engine::VpnController;
use secure_vpn_cli::tui::{run_tui, TuiBackend};
use securevpn_core::changelog::CHANGELOG;
use securevpn_core::linux_net::{
    build_shell_proxy_script, install_linux_killswitch, remove_linux_killswitch,
    LinuxKillSwitchConfig,
};
use securevpn_core::models::{AppSettings, VpnProfile, VpnState};
use securevpn_core::rpc::DEFAULT_SOCKET_PATH;
use securevpn_core::singbox_config::APP_PROXY_PORT;
use securevpn_core::store::StateStore;
use securevpn_core::updaters::LinuxEdition;
use serde_json::{json, Value};

#[derive(Parser, Debug)]
#[command(
    name = "secure-vpn",
    version,
    about = "Secure VPN for Linux (Debian & RedHat) — Headless CLI & Interactive TUI"
)]
struct Cli {
    /// Output machine-readable JSON
    #[arg(long, global = true)]
    json: bool,
    /// Override daemon Unix socket path
    #[arg(long, global = true, default_value = DEFAULT_SOCKET_PATH)]
    socket: PathBuf,
    /// Override data directory
    #[arg(long, global = true)]
    data_dir: Option<PathBuf>,
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Launch interactive terminal dashboard (default when run in a TTY)
    Tui,
    /// Show live connection status
    Status,
    /// Connect to a profile (by name, ID, or 1-based index)
    Connect {
        profile: Option<String>,
        #[arg(long)]
        mode: Option<String>,
        #[arg(long)]
        core: Option<String>,
        /// Keep running in foreground (useful in Docker/headless without systemd)
        #[arg(long)]
        foreground: bool,
    },
    /// Disconnect active VPN tunnel and clear Kill Switch / proxy
    Disconnect,
    /// Manage subscriptions
    Sub {
        #[command(subcommand)]
        action: SubAction,
    },
    /// Import a share URI, .ovpn file, WireGuard .conf, or Base64 list
    Import {
        source: String,
        #[arg(long)]
        name: Option<String>,
    },
    /// Manage VPN profiles
    Profile {
        #[command(subcommand)]
        action: ProfileAction,
    },
    /// View or modify settings
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },
    /// Manage Linux nftables/iptables Kill Switch directly
    Killswitch {
        #[command(subcommand)]
        action: KillswitchAction,
    },
    /// Print shell export lines for System Proxy mode (`eval $(secure-vpn proxy env)`)
    Proxy {
        #[command(subcommand)]
        action: ProxyAction,
    },
    /// Encrypted .svpn backup export/import (compatible with Windows & Android)
    Backup {
        #[command(subcommand)]
        action: BackupAction,
    },
    /// Show or clear traffic usage history
    Usage {
        #[arg(long)]
        clear: bool,
    },
    /// Show recent VPN logs
    Logs {
        #[arg(long, default_value_t = 50)]
        tail: usize,
    },
    /// Check or update bundled sing-box / Xray core binaries
    Core {
        #[command(subcommand)]
        action: CoreAction,
    },
    /// Check or update Iran GEO .srs routing rule-sets
    Rules {
        #[command(subcommand)]
        action: RulesAction,
    },
    /// Check or install Secure VPN self-update (.deb / .rpm with SHA-256 verification)
    Update {
        #[command(subcommand)]
        action: UpdateAction,
    },
    /// Print release changelog
    Changelog,
    /// Print version info
    Version,
}

#[derive(Subcommand, Debug)]
enum SubAction {
    Add {
        url: String,
        #[arg(long)]
        name: Option<String>,
    },
    List,
    Refresh,
    Remove {
        id: String,
    },
}

#[derive(Subcommand, Debug)]
enum ProfileAction {
    List,
    Select { target: String },
    Delete { target: String },
    /// Validate generated sing-box/Xray/OpenVPN config for a profile without starting TUN
    Validate { target: Option<String> },
}

#[derive(Subcommand, Debug)]
enum ConfigAction {
    Show,
    Set { key: String, value: String },
}

#[derive(Subcommand, Debug)]
enum KillswitchAction {
    On {
        #[arg(long)]
        allow_server: Vec<String>,
    },
    Off,
}

#[derive(Subcommand, Debug)]
enum ProxyAction {
    Env,
}

#[derive(Subcommand, Debug)]
enum BackupAction {
    Export {
        out: PathBuf,
        #[arg(long)]
        password: String,
    },
    Import {
        file: PathBuf,
        #[arg(long)]
        password: String,
    },
}

#[derive(Subcommand, Debug)]
enum CoreAction {
    Check,
    Update {
        #[arg(default_value = "all")]
        core: String,
    },
}

#[derive(Subcommand, Debug)]
enum RulesAction {
    Update,
}

#[derive(Subcommand, Debug)]
enum UpdateAction {
    Check {
        #[arg(long, default_value = "cli")]
        edition: String,
    },
    Install {
        #[arg(long, default_value = "cli")]
        edition: String,
    },
}

#[cfg(unix)]
async fn try_daemon_rpc(socket: &PathBuf, method: &str, params: Value) -> Option<Result<Value, String>> {
    use securevpn_core::rpc::{RpcRequest, RpcResponse};
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
    use tokio::net::UnixStream;

    if !socket.exists() {
        return None;
    }
    let stream = UnixStream::connect(socket).await.ok()?;
    let (r, mut w) = stream.into_split();
    let req = RpcRequest {
        id: 1,
        method: method.to_string(),
        params,
    };
    let line = serde_json::to_string(&req).ok()? + "\n";
    w.write_all(line.as_bytes()).await.ok()?;
    w.flush().await.ok()?;

    let mut reader = BufReader::new(r);
    let mut resp_line = String::new();
    reader.read_line(&mut resp_line).await.ok()?;
    let resp: RpcResponse = serde_json::from_str(resp_line.trim()).ok()?;
    if resp.ok {
        Some(Ok(resp.result.unwrap_or(Value::Null)))
    } else {
        Some(Err(resp.error.unwrap_or_else(|| "Daemon error".into())))
    }
}

#[cfg(not(unix))]
async fn try_daemon_rpc(_socket: &PathBuf, _method: &str, _params: Value) -> Option<Result<Value, String>> {
    None
}

struct CliTuiAdapter {
    socket: PathBuf,
    store: StateStore,
    rt: tokio::runtime::Handle,
}

impl TuiBackend for CliTuiAdapter {
    fn fetch_status(&self) -> VpnState {
        self.rt
            .block_on(try_daemon_rpc(&self.socket, "status", json!({})))
            .and_then(|r| r.ok())
            .and_then(|v| serde_json::from_value(v).ok())
            .unwrap_or_default()
    }

    fn fetch_profiles(&self) -> Vec<VpnProfile> {
        self.rt
            .block_on(try_daemon_rpc(&self.socket, "profiles.list", json!({})))
            .and_then(|r| r.ok())
            .and_then(|v| serde_json::from_value(v).ok())
            .unwrap_or_else(|| self.store.load_profiles())
    }

    fn fetch_settings(&self) -> AppSettings {
        self.rt
            .block_on(try_daemon_rpc(&self.socket, "settings.get", json!({})))
            .and_then(|r| r.ok())
            .and_then(|v| serde_json::from_value(v).ok())
            .unwrap_or_else(|| self.store.load_settings())
    }

    fn fetch_logs(&self) -> Vec<String> {
        self.rt
            .block_on(try_daemon_rpc(&self.socket, "logs.get", json!({})))
            .and_then(|r| r.ok())
            .and_then(|v| v.as_array().cloned())
            .map(|arr| {
                arr.into_iter()
                    .filter_map(|e| {
                        Some(format!(
                            "[{}] {}",
                            e.get("level")?.as_str()?.to_uppercase(),
                            e.get("message")?.as_str()?
                        ))
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    fn toggle_connect(&self, profile_id: Option<&str>) -> Result<String, String> {
        let st = self.fetch_status();
        if st.status == "connected" || st.status == "connecting" {
            match self.rt.block_on(try_daemon_rpc(&self.socket, "disconnect", json!({}))) {
                Some(Ok(_)) => Ok("Disconnected".into()),
                Some(Err(e)) => Err(e),
                None => Err("secure-vpnd daemon is not running (`sudo systemctl start secure-vpn`)".into()),
            }
        } else {
            match self.rt.block_on(try_daemon_rpc(
                &self.socket,
                "connect",
                json!({ "profile": profile_id }),
            )) {
                Some(Ok(_)) => Ok("Connected".into()),
                Some(Err(e)) => Err(e),
                None => Err("secure-vpnd daemon is not running (`sudo systemctl start secure-vpn`)".into()),
            }
        }
    }

    fn toggle_setting(&self, key: &str, value: bool) -> Result<(), String> {
        let v_str = if value { "true" } else { "false" };
        if let Some(res) = self.rt.block_on(try_daemon_rpc(
            &self.socket,
            "settings.set",
            json!({ "key": key, "value": v_str }),
        )) {
            res.map(|_| ())
        } else {
            let mut s = self.store.load_settings();
            apply_local_setting(&mut s, key, v_str)?;
            self.store.save_settings(&s)
        }
    }
}

fn apply_local_setting(s: &mut AppSettings, key: &str, val: &str) -> Result<(), String> {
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
    Ok(())
}

fn print_result(as_json: bool, value: &Value, human: &str) {
    if as_json {
        println!("{}", serde_json::to_string_pretty(value).unwrap());
    } else {
        println!("{human}");
    }
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    if let Err(err) = run_cli(&cli).await {
        if cli.json {
            eprintln!("{}", json!({ "error": err }));
        } else {
            eprintln!("Error: {err}");
        }
        std::process::exit(1);
    }
}

async fn run_cli(cli: &Cli) -> Result<(), String> {
    let data_dir = cli
        .data_dir
        .clone()
        .unwrap_or_else(StateStore::default_linux_data_dir);
    let store = StateStore::new(data_dir);
    let ctrl = VpnController::new(store.clone());

    let cmd = match cli.command.as_ref() {
        Some(c) => c,
        None => {
            if std::io::stdout().is_terminal() {
                let adapter = CliTuiAdapter {
                    socket: cli.socket.clone(),
                    store: store.clone(),
                    rt: tokio::runtime::Handle::current(),
                };
                return tokio::task::spawn_blocking(move || run_tui(&adapter))
                    .await
                    .map_err(|e| format!("TUI task failed: {e}"))?;
            } else {
                let state: VpnState = try_daemon_rpc(&cli.socket, "status", json!({}))
                    .await
                    .and_then(|r| r.ok())
                    .and_then(|v| serde_json::from_value(v).ok())
                    .unwrap_or_default();
                let v = serde_json::to_value(&state).unwrap();
                print_result(cli.json, &v, &format!("Status: {}", state.status));
                return Ok(());
            }
        }
    };

    match cmd {
        Commands::Tui => {
            let adapter = CliTuiAdapter {
                socket: cli.socket.clone(),
                store: store.clone(),
                rt: tokio::runtime::Handle::current(),
            };
            tokio::task::spawn_blocking(move || run_tui(&adapter))
                .await
                .map_err(|e| format!("TUI task failed: {e}"))?
        }
        Commands::Version => {
            let v = json!({
                "name": "Secure VPN",
                "version": env!("CARGO_PKG_VERSION"),
                "arch": std::env::consts::ARCH,
                "os": std::env::consts::OS,
            });
            print_result(
                cli.json,
                &v,
                &format!("Secure VPN v{} ({}/{})", env!("CARGO_PKG_VERSION"), std::env::consts::OS, std::env::consts::ARCH),
            );
            Ok(())
        }
        Commands::Changelog => {
            if cli.json {
                println!("{}", serde_json::to_string_pretty(CHANGELOG).unwrap());
            } else {
                for entry in CHANGELOG {
                    println!("v{} ({}) — {}", entry.version, entry.date, entry.title);
                    for (tag, text) in entry.items {
                        println!("  [{tag}] {text}");
                    }
                    println!();
                }
            }
            Ok(())
        }
        Commands::Status => {
            let state: VpnState = try_daemon_rpc(&cli.socket, "status", json!({}))
                .await
                .and_then(|r| r.ok())
                .and_then(|v| serde_json::from_value(v).ok())
                .unwrap_or_default();
            let v = serde_json::to_value(&state).unwrap();
            print_result(
                cli.json,
                &v,
                &format!(
                    "Status: {} | Core: {} | Tunnel IP: {} | Down: {} B | Up: {} B",
                    state.status,
                    state.stats.active_core.as_deref().unwrap_or("-"),
                    if state.stats.private_ip.is_empty() { "-" } else { &state.stats.private_ip },
                    state.stats.total_downloaded,
                    state.stats.total_uploaded
                ),
            );
            Ok(())
        }
        Commands::Connect {
            profile,
            mode,
            core,
            foreground,
        } => {
            if !foreground {
                if let Some(res) = try_daemon_rpc(
                    &cli.socket,
                    "connect",
                    json!({ "profile": profile, "mode": mode, "core": core }),
                )
                .await
                {
                    let val = res?;
                    print_result(cli.json, &val, "Connected via secure-vpnd.");
                    return Ok(());
                }
            }
            // Direct execution (e.g. headless container without systemd or --foreground)
            let state = ctrl
                .connect(profile.as_deref(), mode.as_deref(), core.as_deref())
                .await?;
            let val = serde_json::to_value(&state).unwrap();
            print_result(
                cli.json,
                &val,
                &format!(
                    "Connected (direct mode): core={} ip={}",
                    state.stats.active_core.as_deref().unwrap_or("-"),
                    state.stats.private_ip
                ),
            );
            if *foreground {
                let _ = tokio::signal::ctrl_c().await;
                ctrl.disconnect().await;
            }
            Ok(())
        }
        Commands::Disconnect => {
            if let Some(res) = try_daemon_rpc(&cli.socket, "disconnect", json!({})).await {
                let val = res?;
                print_result(cli.json, &val, "Disconnected.");
            } else {
                ctrl.disconnect().await;
                print_result(cli.json, &json!({ "disconnected": true }), "Disconnected.");
            }
            Ok(())
        }
        Commands::Sub { action } => match action {
            SubAction::Add { url, name } => {
                let val = match try_daemon_rpc(
                    &cli.socket,
                    "subs.add",
                    json!({ "url": url, "name": name }),
                )
                .await
                {
                    Some(r) => r?,
                    None => ctrl.fetch_and_add_subscription(&url, name.as_deref()).await?,
                };
                print_result(
                    cli.json,
                    &val,
                    &format!(
                        "Subscription '{}' synced ({} profiles).",
                        val["name"].as_str().unwrap_or(""),
                        val["count"].as_u64().unwrap_or(0)
                    ),
                );
                Ok(())
            }
            SubAction::List => {
                let subs = store.load_subscriptions();
                let val = serde_json::to_value(&subs).unwrap();
                let mut human = String::new();
                for s in &subs {
                    human.push_str(&format!("{}  {}  ({})\n", s.id, s.name, s.url));
                }
                if human.is_empty() {
                    human.push_str("No subscriptions configured.");
                }
                print_result(cli.json, &val, human.trim_end());
                Ok(())
            }
            SubAction::Refresh => {
                let subs = store.load_subscriptions();
                let mut results = Vec::new();
                for s in subs {
                    results.push(ctrl.fetch_and_add_subscription(&s.url, Some(&s.name)).await?);
                }
                let val = json!({ "refreshed": results });
                print_result(cli.json, &val, &format!("Refreshed {} subscription(s).", results.len()));
                Ok(())
            }
            SubAction::Remove { id } => {
                let mut subs = store.load_subscriptions();
                subs.retain(|s| s.id != *id && !s.name.eq_ignore_ascii_case(id));
                store.save_subscriptions(&subs)?;
                let mut profs = store.load_profiles();
                profs.retain(|p| p.subscription_id.as_deref() != Some(id.as_str()));
                store.save_profiles(&profs)?;
                print_result(cli.json, &json!({ "removed": id }), "Subscription removed.");
                Ok(())
            }
        },
        Commands::Import { source, name } => {
            let path = PathBuf::from(source);
            let (content, fallback) = if path.is_file() {
                let c = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
                let stem = path.file_stem().and_then(|s| s.to_str()).map(String::from);
                (c, name.clone().or(stem))
            } else {
                (source.clone(), name.clone())
            };
            let count = ctrl.import_text(&content, fallback.as_deref())?;
            print_result(
                cli.json,
                &json!({ "imported": count }),
                &format!("Imported {count} profile(s) successfully."),
            );
            Ok(())
        }
        Commands::Profile { action } => match action {
            ProfileAction::List => {
                let profiles = store.load_profiles();
                let val = serde_json::to_value(&profiles).unwrap();
                let mut human = String::new();
                for (i, p) in profiles.iter().enumerate() {
                    human.push_str(&format!(
                        "{:>2}. [{}] {}  ({}:{})  id={}\n",
                        i + 1,
                        p.protocol.as_str().to_uppercase(),
                        p.name,
                        p.server_address,
                        p.port,
                        p.id
                    ));
                }
                if human.is_empty() {
                    human.push_str("No profiles configured.");
                }
                print_result(cli.json, &val, human.trim_end());
                Ok(())
            }
            ProfileAction::Select { target } => {
                let p = ctrl.resolve_profile(Some(&target))?;
                let mut s = store.load_settings();
                s.selected_profile_id = Some(p.id.clone());
                store.save_settings(&s)?;
                print_result(
                    cli.json,
                    &json!({ "selected": p.id, "name": p.name }),
                    &format!("Selected profile '{}'.", p.name),
                );
                Ok(())
            }
            ProfileAction::Delete { target } => {
                let p = ctrl.resolve_profile(Some(&target))?;
                let mut list = store.load_profiles();
                list.retain(|item| item.id != p.id);
                store.save_profiles(&list)?;
                print_result(cli.json, &json!({ "deleted": p.id }), &format!("Deleted '{}'.", p.name));
                Ok(())
            }
            ProfileAction::Validate { target } => {
                let p = ctrl.resolve_profile(target.as_deref())?;
                let settings = store.load_settings();
                if p.protocol == securevpn_core::models::VpnProtocol::OpenVpn {
                    let ovpn = p.openvpn_config.as_ref().ok_or("Missing openvpnConfig")?;
                    let (_, summary) = securevpn_core::openvpn::sanitize_ovpn_config(
                        &ovpn.ovpn_content,
                        "svpn-ovpn0",
                        false,
                        settings.bypass_private_ips,
                    )?;
                    let v = serde_json::to_value(&summary).unwrap();
                    print_result(cli.json, &v, &format!("OpenVPN config valid: {}:{} ({})", summary.remote_host, summary.remote_port, summary.proto));
                } else {
                    let rules = ctrl.resolve_rules_dir();
                    let cfg = securevpn_core::singbox_config::build_full_singbox_config(
                        &p,
                        &p.server_address,
                        &settings,
                        rules.as_deref(),
                        PathBuf::from("/tmp").as_path(),
                        None,
                        None,
                        true,
                    )?;
                    let tmp = std::env::temp_dir().join("securevpn-validate.json");
                    std::fs::write(&tmp, serde_json::to_string_pretty(&cfg).unwrap()).map_err(|e| e.to_string())?;
                    if let Some(sb) = ctrl.resolve_core_bin("sing-box") {
                        let out = std::process::Command::new(&sb)
                            .args(["check", "-c"])
                            .arg(&tmp)
                            .output()
                            .map_err(|e| e.to_string())?;
                        let _ = std::fs::remove_file(&tmp);
                        if !out.status.success() {
                            return Err(format!("sing-box check failed: {}", String::from_utf8_lossy(&out.stderr)));
                        }
                    }
                    print_result(cli.json, &json!({ "valid": true, "profile": p.name }), &format!("Profile '{}' validated cleanly with sing-box.", p.name));
                }
                Ok(())
            }
        },
        Commands::Config { action } => match action {
            ConfigAction::Show => {
                let s = store.load_settings();
                let v = serde_json::to_value(&s).unwrap();
                println!("{}", serde_json::to_string_pretty(&v).unwrap());
                Ok(())
            }
            ConfigAction::Set { key, value } => {
                let mut s = store.load_settings();
                apply_local_setting(&mut s, &key, &value)?;
                store.save_settings(&s)?;
                print_result(cli.json, &json!({ "key": key, "value": value }), &format!("Set {key} = {value}"));
                Ok(())
            }
        },
        Commands::Killswitch { action } => match action {
            KillswitchAction::On { allow_server } => {
                let s = store.load_settings();
                let ips = allow_server
                    .iter()
                    .filter_map(|ip| ip.parse::<std::net::IpAddr>().ok())
                    .collect();
                let cfg = LinuxKillSwitchConfig {
                    allow_lan: s.bypass_private_ips,
                    allow_ipv6: s.prefer_ipv6,
                    allowed_server_ips: ips,
                    tunnel_ifaces: vec!["svpn0".into(), "svpn-ovpn0".into(), "tun+".into()],
                    allow_lan_port: None,
                };
                let backend = install_linux_killswitch(&cfg)?;
                print_result(cli.json, &json!({ "active": true, "backend": backend }), &format!("Kill Switch enabled via {backend}."));
                Ok(())
            }
            KillswitchAction::Off => {
                remove_linux_killswitch();
                print_result(cli.json, &json!({ "active": false }), "Kill Switch disabled and cleaned up.");
                Ok(())
            }
        },
        Commands::Proxy { action } => match action {
            ProxyAction::Env => {
                let s = store.load_settings();
                print!("{}", build_shell_proxy_script(APP_PROXY_PORT, s.bypass_private_ips, &s.bypass_domains));
                Ok(())
            }
        },
        Commands::Backup { action } => match action {
            BackupAction::Export { out, password } => {
                let n = ctrl.export_backup(&out, &password)?;
                print_result(cli.json, &json!({ "exported": n, "path": out }), &format!("Exported {n} profile(s) to {}.", out.display()));
                Ok(())
            }
            BackupAction::Import { file, password } => {
                let n = ctrl.import_backup(&file, &password)?;
                print_result(cli.json, &json!({ "imported": n }), &format!("Restored {n} profile(s) from encrypted .svpn backup."));
                Ok(())
            }
        },
        Commands::Usage { clear } => {
            if *clear {
                store.clear_usage()?;
                print_result(cli.json, &json!({ "cleared": true }), "Usage history cleared.");
            } else {
                let u = store.load_usage();
                let v = serde_json::to_value(&u).unwrap();
                print_result(
                    cli.json,
                    &v,
                    &format!("Total RX: {} B | Total TX: {} B | Sessions: {} | Duration: {}s", u.total_rx, u.total_tx, u.total_sessions, u.total_duration_sec),
                );
            }
            Ok(())
        }
        Commands::Logs { tail } => {
            let logs = try_daemon_rpc(&cli.socket, "logs.get", json!({}))
                .await
                .and_then(|r| r.ok())
                .unwrap_or_else(|| json!([]));
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&logs).unwrap());
            } else if let Some(arr) = logs.as_array() {
                for item in arr.iter().rev().take(*tail).rev() {
                    println!(
                        "[{}] {}",
                        item["level"].as_str().unwrap_or("info").to_uppercase(),
                        item["message"].as_str().unwrap_or("")
                    );
                }
            }
            Ok(())
        }
        Commands::Core { action } => match action {
            CoreAction::Check => {
                let v = ctrl.check_cores().await?;
                print_result(cli.json, &v, &serde_json::to_string_pretty(&v).unwrap());
                Ok(())
            }
            CoreAction::Update { core } => {
                let targets: Vec<&str> = if core == "all" { vec!["singbox", "xray"] } else { vec![core.as_str()] };
                let mut res = Vec::new();
                for t in targets {
                    res.push(ctrl.update_core(t).await?);
                }
                let v = json!({ "updated": res });
                print_result(cli.json, &v, &serde_json::to_string_pretty(&v).unwrap());
                Ok(())
            }
        },
        Commands::Rules { action } => match action {
            RulesAction::Update => {
                let v = ctrl.update_rules().await?;
                print_result(cli.json, &v, &format!("Iran GEO rules updated to {}.", v["version"].as_str().unwrap_or("")));
                Ok(())
            }
        },
        Commands::Update { action } => match action {
            UpdateAction::Check { edition } => {
                let ed = if edition.eq_ignore_ascii_case("desktop") { LinuxEdition::Desktop } else { LinuxEdition::Cli };
                let v = ctrl.check_updates(ed).await?;
                if cli.json {
                    println!("{}", serde_json::to_string_pretty(&v).unwrap());
                } else if let Some(avail) = v["available"].as_object() {
                    println!(
                        "Update available: v{} ({}, {} bytes)",
                        avail["version"].as_str().unwrap_or(""),
                        avail["assetName"].as_str().unwrap_or(""),
                        avail["size"].as_u64().unwrap_or(0)
                    );
                } else {
                    println!("Secure VPN v{} is up to date.", env!("CARGO_PKG_VERSION"));
                }
                Ok(())
            }
            UpdateAction::Install { edition } => {
                let ed = if edition.eq_ignore_ascii_case("desktop") { LinuxEdition::Desktop } else { LinuxEdition::Cli };
                let v = ctrl.install_app_update(ed).await?;
                print_result(cli.json, &v, &format!("Updated to v{}: {}", v["version"].as_str().unwrap_or(""), v["message"].as_str().unwrap_or("")));
                Ok(())
            }
        },
    }
}
