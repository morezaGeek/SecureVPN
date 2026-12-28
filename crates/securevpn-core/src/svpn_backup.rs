//! Cross-platform encrypted `.svpn` backup codec (`svpn-v1`).
//! Cryptography: PBKDF2-HMAC-SHA256 (600,000 iterations) + AES-256-GCM (12-byte IV, 16-byte salt).
//! 100% interoperable with Windows (`svpnBackup.ts`) and Android (`SvpnBackupCodec.kt`).

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use base64::{engine::general_purpose, Engine as _};
use hmac::Hmac;
use pbkdf2::pbkdf2;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::Sha256;

use crate::link_parser::generate_share_link;
use crate::models::{VpnProfile, VpnSubscription};

pub const SVPN_FORMAT: &str = "svpn-v1";
pub const SVPN_PBKDF2_ITERATIONS: u32 = 600_000;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SvpnEnvelope {
    pub format: String,
    pub kdf: String,
    pub iterations: u32,
    pub cipher: String,
    pub salt: String,
    pub iv: String,
    pub ciphertext: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SvpnSubEntry {
    pub name: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SvpnBackupPayload {
    pub version: u32,
    pub exported_at: u64,
    pub platform: String,
    #[serde(default)]
    pub share_links: Vec<String>,
    #[serde(default)]
    pub subscriptions: Vec<SvpnSubEntry>,
    #[serde(default)]
    pub profiles: Option<Vec<VpnProfile>>,
}

pub fn encrypt_svpn_backup(
    profiles: &[VpnProfile],
    subscriptions: &[VpnSubscription],
    password: &str,
    platform: &str,
    iterations: u32,
) -> Result<String, String> {
    if password.len() < 4 {
        return Err("Backup password must be at least 4 characters.".into());
    }

    let share_links: Vec<String> = profiles.iter().filter_map(generate_share_link).collect();
    let payload = SvpnBackupPayload {
        version: 1,
        exported_at: chrono::Utc::now().timestamp_millis() as u64,
        platform: platform.to_string(),
        share_links,
        subscriptions: subscriptions
            .iter()
            .map(|s| SvpnSubEntry {
                name: s.name.clone(),
                url: s.url.clone(),
            })
            .collect(),
        profiles: Some(profiles.to_vec()),
    };

    let plaintext = serde_json::to_vec(&payload).map_err(|e| e.to_string())?;
    let mut salt = [0u8; 16];
    let mut iv = [0u8; 12];
    rand::thread_rng().fill_bytes(&mut salt);
    rand::thread_rng().fill_bytes(&mut iv);

    let mut key = [0u8; 32];
    pbkdf2::<Hmac<Sha256>>(password.as_bytes(), &salt, iterations, &mut key)
        .map_err(|e| format!("PBKDF2 key derivation failed: {e}"))?;

    let cipher = Aes256Gcm::new_from_slice(&key).map_err(|e| e.to_string())?;
    let ciphertext = cipher
        .encrypt(Nonce::from_slice(&iv), plaintext.as_ref())
        .map_err(|e| format!("AES-256-GCM encryption failed: {e}"))?;

    let envelope = SvpnEnvelope {
        format: SVPN_FORMAT.into(),
        kdf: "PBKDF2-SHA256".into(),
        iterations,
        cipher: "AES-256-GCM".into(),
        salt: general_purpose::STANDARD.encode(salt),
        iv: general_purpose::STANDARD.encode(iv),
        ciphertext: general_purpose::STANDARD.encode(ciphertext),
    };

    serde_json::to_string_pretty(&envelope).map_err(|e| e.to_string())
}

pub fn decrypt_svpn_backup(raw_json: &str, password: &str) -> Result<SvpnBackupPayload, String> {
    let env: SvpnEnvelope = serde_json::from_str(raw_json)
        .map_err(|_| "Not a valid encrypted .svpn backup file.".to_string())?;
    if env.format != SVPN_FORMAT || env.cipher != "AES-256-GCM" {
        return Err("Unsupported .svpn backup format.".into());
    }
    if env.iterations < 1_000 || env.iterations > 2_000_000 {
        return Err("Invalid PBKDF2 iteration count.".into());
    }

    let salt = general_purpose::STANDARD
        .decode(env.salt.trim())
        .map_err(|_| "Corrupted salt in .svpn backup.".to_string())?;
    let iv = general_purpose::STANDARD
        .decode(env.iv.trim())
        .map_err(|_| "Corrupted IV in .svpn backup.".to_string())?;
    let ciphertext = general_purpose::STANDARD
        .decode(env.ciphertext.trim())
        .map_err(|_| "Corrupted ciphertext in .svpn backup.".to_string())?;
    if iv.len() != 12 {
        return Err("Invalid AES-GCM IV length.".into());
    }

    let mut key = [0u8; 32];
    pbkdf2::<Hmac<Sha256>>(password.as_bytes(), &salt, env.iterations, &mut key)
        .map_err(|e| format!("Key derivation failed: {e}"))?;

    let cipher = Aes256Gcm::new_from_slice(&key).map_err(|e| e.to_string())?;
    let plaintext = cipher
        .decrypt(Nonce::from_slice(&iv), ciphertext.as_ref())
        .map_err(|_| "Wrong password or corrupted .svpn backup.".to_string())?;

    serde_json::from_slice(&plaintext)
        .map_err(|e| format!("Invalid decrypted .svpn payload: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::VpnProtocol;
    use crate::openvpn::OpenVpnConfig;

    #[test]
    fn roundtrip_svpn_backup_preserves_openvpn_and_subscriptions() {
        let mut p = VpnProfile::new("Work OVPN".into(), VpnProtocol::OpenVpn, "vpn.corp.test".into(), 1194);
        p.username = "alice".into();
        p.password = "s3cr3t".into();
        p.openvpn_config = Some(OpenVpnConfig {
            ovpn_content: "client\ndev tun\nremote vpn.corp.test 1194\n".into(),
            key_passphrase: None,
            remote_host: Some("vpn.corp.test".into()),
            remote_port: Some(1194),
            proto: Some("udp".into()),
            data_ciphers: None,
            requires_auth: true,
            route_nopull: false,
        });
        let subs = vec![VpnSubscription {
            id: "s1".into(),
            name: "Main Sub".into(),
            url: "https://example.invalid/sub".into(),
            upload: 0,
            download: 0,
            total: 0,
            expire: 0,
            last_updated: 0,
            created_at: 0,
        }];

        let encrypted = encrypt_svpn_backup(&[p], &subs, "test-pass-123", "linux", 10_000).unwrap();
        assert!(decrypt_svpn_backup(&encrypted, "wrong-pass").is_err());

        let decoded = decrypt_svpn_backup(&encrypted, "test-pass-123").unwrap();
        assert_eq!(decoded.platform, "linux");
        assert_eq!(decoded.subscriptions.len(), 1);
        let restored = decoded.profiles.unwrap();
        assert_eq!(restored.len(), 1);
        assert_eq!(restored[0].protocol, VpnProtocol::OpenVpn);
        assert_eq!(restored[0].username, "alice");
    }
}
