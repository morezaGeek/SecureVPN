//! Cross-platform Secure VPN core library shared across Windows Desktop, Linux Desktop,
//! Linux Headless Daemon (`secure-vpnd`), CLI (`secure-vpn`), and TUI (`secure-vpn tui`).

pub mod changelog;
pub mod link_parser;
pub mod linux_net;
pub mod models;
pub mod openvpn;
pub mod rpc;
pub mod singbox_config;
pub mod store;
pub mod svpn_backup;
pub mod updaters;

pub const CORE_VERSION: &str = env!("CARGO_PKG_VERSION");
