//! PE overlay payload reader & SHA-256 verifier.
//!
//! Layout at end of the packed `SecureVPN-vX.Y.Z-Setup.exe`:
//! `[stub PE bytes][NSIS payload bytes][32-byte SHA-256][u64 LE payload_len][8-byte MAGIC "SVPNSET1"]`

use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;

use sha2::{Digest, Sha256};

pub const MAGIC: &[u8; 8] = b"SVPNSET1";
pub const FOOTER_LEN: u64 = 32 + 8 + 8; // 48 bytes

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PayloadFooter {
    pub payload_offset: u64,
    pub payload_len: u64,
    pub sha256: [u8; 32],
}

pub fn read_footer(exe_path: &Path) -> Result<PayloadFooter, String> {
    let mut file = File::open(exe_path).map_err(|e| format!("Could not open installer binary: {e}"))?;
    let total_len = file
        .metadata()
        .map_err(|e| format!("Could not read installer metadata: {e}"))?
        .len();
    if total_len <= FOOTER_LEN {
        return Err("Installer package is incomplete (missing setup payload).".into());
    }

    file.seek(SeekFrom::End(-(FOOTER_LEN as i64)))
        .map_err(|e| format!("Could not seek installer footer: {e}"))?;
    let mut footer = [0u8; FOOTER_LEN as usize];
    file.read_exact(&mut footer)
        .map_err(|e| format!("Could not read installer footer: {e}"))?;

    if &footer[40..48] != MAGIC {
        return Err("Installer package payload signature not found.".into());
    }

    let mut sha256 = [0u8; 32];
    sha256.copy_from_slice(&footer[0..32]);
    let mut len_bytes = [0u8; 8];
    len_bytes.copy_from_slice(&footer[32..40]);
    let payload_len = u64::from_le_bytes(len_bytes);

    if payload_len == 0 || payload_len > total_len - FOOTER_LEN {
        return Err("Installer package payload length is invalid.".into());
    }
    let payload_offset = total_len - FOOTER_LEN - payload_len;
    Ok(PayloadFooter {
        payload_offset,
        payload_len,
        sha256,
    })
}

pub fn extract_embedded_payload(exe_path: &Path, out_path: &Path) -> Result<u64, String> {
    let footer = read_footer(exe_path)?;
    let mut src = File::open(exe_path).map_err(|e| format!("Could not open installer binary: {e}"))?;
    src.seek(SeekFrom::Start(footer.payload_offset))
        .map_err(|e| format!("Could not seek to setup payload: {e}"))?;

    let mut dst = File::create(out_path)
        .map_err(|e| format!("Could not create temporary setup file: {e}"))?;

    let mut hasher = Sha256::new();
    let mut remaining = footer.payload_len;
    let mut buf = [0u8; 64 * 1024];

    while remaining > 0 {
        let to_read = (remaining as usize).min(buf.len());
        let n = src
            .read(&mut buf[..to_read])
            .map_err(|e| format!("Could not read embedded setup payload: {e}"))?;
        if n == 0 {
            let _ = dst.flush();
            drop(dst);
            let _ = fs::remove_file(out_path);
            return Err("Unexpected end of installer package.".into());
        }
        hasher.update(&buf[..n]);
        if let Err(e) = dst.write_all(&buf[..n]) {
            drop(dst);
            let _ = fs::remove_file(out_path);
            return Err(format!("Could not write temporary setup file: {e}"));
        }
        remaining -= n as u64;
    }

    dst.flush()
        .map_err(|e| format!("Could not flush temporary setup file: {e}"))?;
    drop(dst);

    let actual: [u8; 32] = hasher.finalize().into();
    if actual != footer.sha256 {
        let _ = fs::remove_file(out_path);
        return Err("Installer payload integrity check failed (SHA-256 mismatch).".into());
    }

    Ok(footer.payload_len)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pack_fixture(dir: &Path, stub: &[u8], payload: &[u8]) -> std::path::PathBuf {
        let path = dir.join("packed.exe");
        let mut f = File::create(&path).unwrap();
        f.write_all(stub).unwrap();
        f.write_all(payload).unwrap();
        let digest: [u8; 32] = Sha256::digest(payload).into();
        f.write_all(&digest).unwrap();
        f.write_all(&(payload.len() as u64).to_le_bytes()).unwrap();
        f.write_all(MAGIC).unwrap();
        f.flush().unwrap();
        path
    }

    #[test]
    fn roundtrip_extract_and_verify() {
        let tmp = std::env::temp_dir().join(format!("svpn_payload_ok_{}", std::process::id()));
        let _ = fs::create_dir_all(&tmp);
        let packed = pack_fixture(&tmp, b"MZ-STUB-HEADER", b"NSIS-PAYLOAD-DATA-1234567890");
        let out = tmp.join("out.exe");

        let size = extract_embedded_payload(&packed, &out).expect("extract should succeed");
        assert_eq!(size, 28);
        assert_eq!(fs::read(&out).unwrap(), b"NSIS-PAYLOAD-DATA-1234567890");
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn tampered_payload_fails_and_cleans_up() {
        let tmp = std::env::temp_dir().join(format!("svpn_payload_bad_{}", std::process::id()));
        let _ = fs::create_dir_all(&tmp);
        let packed = pack_fixture(&tmp, b"MZ-STUB", b"ORIGINAL-BYTES");
        let mut raw = fs::read(&packed).unwrap();
        // Flip one byte inside the payload
        raw[7] ^= 0xFF;
        fs::write(&packed, raw).unwrap();

        let out = tmp.join("out_bad.exe");
        let err = extract_embedded_payload(&packed, &out).unwrap_err();
        assert!(err.contains("SHA-256"));
        assert!(!out.exists());
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn missing_magic_fails_cleanly() {
        let tmp = std::env::temp_dir().join(format!("svpn_payload_none_{}", std::process::id()));
        let _ = fs::create_dir_all(&tmp);
        let plain = tmp.join("plain.exe");
        fs::write(&plain, vec![0u8; 128]).unwrap();
        assert!(read_footer(&plain).is_err());
        let _ = fs::remove_dir_all(&tmp);
    }
}
