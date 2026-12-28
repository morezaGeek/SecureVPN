//! JSON-RPC 2.0 protocol types for communication over `/run/secure-vpn/daemon.sock`
//! between `secure-vpnd` (privileged systemd daemon), `secure-vpn` CLI/TUI, and
//! `secure-vpn-desktop` (non-root Tauri GUI).

use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const DEFAULT_SOCKET_PATH: &str = "/run/secure-vpn/daemon.sock";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RpcRequest {
    pub id: u64,
    pub method: String,
    #[serde(default)]
    pub params: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RpcResponse {
    pub id: u64,
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl RpcResponse {
    pub fn ok(id: u64, result: Value) -> Self {
        Self {
            id,
            ok: true,
            result: Some(result),
            error: None,
        }
    }

    pub fn err(id: u64, msg: impl Into<String>) -> Self {
        Self {
            id,
            ok: false,
            result: None,
            error: Some(msg.into()),
        }
    }
}
