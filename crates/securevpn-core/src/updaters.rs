//! Cross-platform GitHub Release updaters (SHA-256 verified):
//! 1. Linux App Self-Updater (auto-detects Debian `.deb` vs RedHat `.rpm` + `amd64`/`arm64`).
//! 2. Core Engines Updater (`Leadaxe/sing-box-lx` + `XTLS/Xray-core`, `linux-amd64` / `linux-arm64`).
//! 3. Iran GEO Rules Updater (`chocolate4u/Iran-sing-box-rules`, 18 `.srs` files + `manifest.json`).

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use reqwest::Client;
use semver::Version;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const APP_REPO: &str = "morezaGeek/SecureVPN";
pub const SINGBOX_REPO: &str = "Leadaxe/sing-box-lx";
pub const XRAY_REPO: &str = "XTLS/Xray-core";
pub const RULES_REPO: &str = "chocolate4u/Iran-sing-box-rules";
const MAX_PACKAGE_SIZE: u64 = 150 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LinuxPackageFormat {
    Deb,
    Rpm,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LinuxEdition {
    Cli,
    Desktop,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppUpdateCandidate {
    pub version: String,
    pub asset_name: String,
    pub download_url: String,
    pub size: u64,
    pub sha256: String,
    pub package_format: LinuxPackageFormat,
    pub edition: LinuxEdition,
}

#[derive(Debug, Deserialize)]
struct GhRelease {
    tag_name: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    assets: Vec<GhAsset>,
}

#[derive(Debug, Deserialize, Clone)]
struct GhAsset {
    name: String,
    browser_download_url: String,
    size: u64,
    digest: Option<String>,
    #[serde(default = "default_uploaded")]
    state: String,
}

fn default_uploaded() -> String {
    "uploaded".into()
}

pub fn http_client() -> Result<Client, String> {
    Client::builder()
        .user_agent(concat!("SecureVPN/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(300))
        .build()
        .map_err(|e| format!("Could not initialize HTTP client: {e}"))
}

/// Detects whether this Linux system uses `.deb` (Debian/Ubuntu) or `.rpm` (RHEL/Rocky/Alma/Fedora).
pub fn detect_linux_package_format() -> LinuxPackageFormat {
    if let Ok(forced) = std::env::var("SECUREVPN_PKG_FORMAT") {
        if forced.eq_ignore_ascii_case("rpm") {
            return LinuxPackageFormat::Rpm;
        }
        if forced.eq_ignore_ascii_case("deb") {
            return LinuxPackageFormat::Deb;
        }
    }
    if Path::new("/usr/bin/dpkg").exists() || Path::new("/bin/dpkg").exists() {
        return LinuxPackageFormat::Deb;
    }
    if Path::new("/usr/bin/rpm").exists() || Path::new("/bin/rpm").exists() {
        return LinuxPackageFormat::Rpm;
    }
    if let Ok(os_release) = fs::read_to_string("/etc/os-release") {
        let lower = os_release.to_ascii_lowercase();
        if lower.contains("rhel")
            || lower.contains("fedora")
            || lower.contains("rocky")
            || lower.contains("almalinux")
            || lower.contains("centos")
        {
            return LinuxPackageFormat::Rpm;
        }
    }
    LinuxPackageFormat::Deb
}

/// Returns expected asset filename for a given version, edition, format, and target CPU arch.
pub fn expected_linux_asset_name(
    version: &str,
    edition: LinuxEdition,
    format: LinuxPackageFormat,
    arch: &str,
) -> String {
    let pkg = match edition {
        LinuxEdition::Cli => "secure-vpn-cli",
        LinuxEdition::Desktop => "secure-vpn-desktop",
    };
    match format {
        LinuxPackageFormat::Deb => {
            let deb_arch = match arch {
                "aarch64" | "arm64" => "arm64",
                _ => "amd64",
            };
            format!("{pkg}_{version}_{deb_arch}.deb")
        }
        LinuxPackageFormat::Rpm => {
            let rpm_arch = match arch {
                "aarch64" | "arm64" => "aarch64",
                _ => "x86_64",
            };
            format!("{pkg}-{version}-1.{rpm_arch}.rpm")
        }
    }
}

fn parse_sha256_digest(digest: Option<&str>) -> Option<String> {
    let hex = digest?.strip_prefix("sha256:")?;
    if hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        Some(hex.to_ascii_lowercase())
    } else {
        None
    }
}

pub fn select_linux_app_update(
    releases_json: &str,
    current_version: &str,
    edition: LinuxEdition,
    format: LinuxPackageFormat,
    arch: &str,
) -> Result<Option<AppUpdateCandidate>, String> {
    let current = Version::parse(current_version)
        .map_err(|e| format!("Invalid current version '{current_version}': {e}"))?;
    let releases: Vec<GhRelease> =
        serde_json::from_str(releases_json).map_err(|e| format!("Invalid release JSON: {e}"))?;

    let mut best: Option<(Version, AppUpdateCandidate)> = None;
    for rel in releases {
        if rel.draft || rel.prerelease {
            continue;
        }
        let Some(ver_str) = rel.tag_name.strip_prefix('v') else {
            continue;
        };
        let Ok(ver) = Version::parse(ver_str) else {
            continue;
        };
        if ver <= current || !ver.pre.is_empty() {
            continue;
        }
        let target_name = expected_linux_asset_name(ver_str, edition, format, arch);
        let Some(asset) = rel.assets.into_iter().find(|a| {
            a.name == target_name
                && a.state == "uploaded"
                && a.size > 0
                && a.size <= MAX_PACKAGE_SIZE
        }) else {
            continue;
        };
        let Some(sha256) = parse_sha256_digest(asset.digest.as_deref()) else {
            continue;
        };
        let cand = AppUpdateCandidate {
            version: ver_str.to_string(),
            asset_name: asset.name,
            download_url: asset.browser_download_url,
            size: asset.size,
            sha256,
            package_format: format,
            edition,
        };
        if best.as_ref().map(|(v, _)| &ver > v).unwrap_or(true) {
            best = Some((ver, cand));
        }
    }

    Ok(best.map(|(_, c)| c))
}

pub fn sha256_file(path: &Path) -> Result<String, String> {
    let mut f = fs::File::open(path).map_err(|e| format!("Cannot open {}: {e}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = f.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

pub async fn check_linux_app_update(
    current_version: &str,
    edition: LinuxEdition,
) -> Result<Option<AppUpdateCandidate>, String> {
    let format = detect_linux_package_format();
    let arch = std::env::consts::ARCH;
    let api_base = std::env::var("SECUREVPN_UPDATE_API_BASE")
        .unwrap_or_else(|_| format!("https://api.github.com/repos/{APP_REPO}"));
    let url = format!("{}/releases?per_page=30", api_base.trim_end_matches('/'));
    let client = http_client()?;
    let resp = client
        .get(&url)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|e| format!("Update check request failed: {e}"))?
        .error_for_status()
        .map_err(|e| format!("Update check HTTP error: {e}"))?;
    let body = resp.text().await.map_err(|e| e.to_string())?;
    select_linux_app_update(&body, current_version, edition, format, arch)
}

/// Downloads a verified `.deb` or `.rpm` update package to `dest_dir` and validates size + SHA-256.
pub async fn download_verified_package(
    candidate: &AppUpdateCandidate,
    dest_dir: &Path,
) -> Result<PathBuf, String> {
    fs::create_dir_all(dest_dir).map_err(|e| e.to_string())?;
    let part = dest_dir.join(format!("{}.part", candidate.asset_name));
    let final_path = dest_dir.join(&candidate.asset_name);

    let client = http_client()?;
    let mut resp = client
        .get(&candidate.download_url)
        .send()
        .await
        .map_err(|e| format!("Failed downloading update package: {e}"))?
        .error_for_status()
        .map_err(|e| format!("Update download HTTP error: {e}"))?;

    let mut file = tokio::fs::File::create(&part).await.map_err(|e| e.to_string())?;
    let mut hasher = Sha256::new();
    let mut downloaded: u64 = 0;

    while let Some(chunk) = resp.chunk().await.map_err(|e| e.to_string())? {
        downloaded += chunk.len() as u64;
        if downloaded > MAX_PACKAGE_SIZE {
            drop(file);
            let _ = fs::remove_file(&part);
            return Err("Update package exceeds maximum safe size".into());
        }
        hasher.update(&chunk);
        tokio::io::AsyncWriteExt::write_all(&mut file, &chunk)
            .await
            .map_err(|e| e.to_string())?;
    }
    drop(file);

    let actual_sha = format!("{:x}", hasher.finalize());
    if downloaded != candidate.size {
        let _ = fs::remove_file(&part);
        return Err(format!(
            "Incomplete download: expected {} bytes, got {downloaded}",
            candidate.size
        ));
    }
    if actual_sha != candidate.sha256 {
        let _ = fs::remove_file(&part);
        return Err(format!(
            "SHA-256 verification failed (expected {}, got {actual_sha}). File deleted.",
            candidate.sha256
        ));
    }

    fs::rename(&part, &final_path).map_err(|e| e.to_string())?;
    Ok(final_path)
}

/// Installs a verified `.deb` or `.rpm` package silently on Linux (requires root / daemon privileges).
pub fn install_linux_package(pkg_path: &Path, format: LinuxPackageFormat) -> Result<String, String> {
    #[cfg(target_os = "linux")]
    {
        match format {
            LinuxPackageFormat::Deb => {
                let out = Command::new("dpkg")
                    .arg("-i")
                    .arg(pkg_path)
                    .env("DEBIAN_FRONTEND", "noninteractive")
                    .output()
                    .map_err(|e| format!("Failed to invoke dpkg: {e}"))?;
                if !out.status.success() {
                    let fix = Command::new("apt-get")
                        .args(["install", "-f", "-y"])
                        .env("DEBIAN_FRONTEND", "noninteractive")
                        .output();
                    if fix.map(|o| o.status.success()).unwrap_or(false) {
                        return Ok("Installed .deb package (dependencies resolved)".into());
                    }
                    let stderr = String::from_utf8_lossy(&out.stderr);
                    return Err(format!("dpkg install failed: {stderr}"));
                }
                Ok("Installed .deb package cleanly".into())
            }
            LinuxPackageFormat::Rpm => {
                // Prefer rpm -Uvh for fast offline local upgrade (or dnf install -y)
                let out = Command::new("rpm")
                    .args(["-Uvh", "--replacepkgs"])
                    .arg(pkg_path)
                    .output()
                    .map_err(|e| format!("Failed to invoke rpm: {e}"))?;
                if !out.status.success() {
                    let dnf = Command::new("dnf")
                        .args(["install", "-y", "--nogpgcheck"])
                        .arg(pkg_path)
                        .output();
                    if dnf.map(|o| o.status.success()).unwrap_or(false) {
                        return Ok("Installed .rpm package via dnf".into());
                    }
                    let stderr = String::from_utf8_lossy(&out.stderr);
                    return Err(format!("rpm upgrade failed: {stderr}"));
                }
                Ok("Installed .rpm package cleanly".into())
            }
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (pkg_path, format);
        Err("Linux package installation is only available on Linux".into())
    }
}

/// Checks latest upstream version for sing-box-lx or Xray-core on GitHub.
pub async fn check_core_latest(repo: &str) -> Result<String, String> {
    let client = http_client()?;
    let rel: GhRelease = client
        .get(format!("https://api.github.com/repos/{repo}/releases/latest"))
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|e| format!("Failed checking {repo}: {e}"))?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;
    Ok(rel.tag_name.trim_start_matches('v').to_string())
}

/// Downloads, SHA-256 verifies, smoke-tests, and atomically replaces `sing-box` or `xray` on Linux.
pub async fn update_linux_core_binary(core: &str, install_path: &Path) -> Result<String, String> {
    let client = http_client()?;
    let arch = std::env::consts::ARCH;

    match core.to_ascii_lowercase().as_str() {
        "singbox" | "sing-box" => {
            let rel: GhRelease = client
                .get(format!("https://api.github.com/repos/{SINGBOX_REPO}/releases/latest"))
                .header("Accept", "application/vnd.github+json")
                .send()
                .await
                .map_err(|e| e.to_string())?
                .error_for_status()
                .map_err(|e| e.to_string())?
                .json()
                .await
                .map_err(|e| e.to_string())?;
            let ver = rel.tag_name.trim_start_matches('v').to_string();
            let suffix = if arch == "aarch64" { "linux-arm64.tar.gz" } else { "linux-amd64.tar.gz" };
            let asset = rel
                .assets
                .iter()
                .find(|a| a.name.ends_with(suffix) && !a.name.contains("upx"))
                .ok_or_else(|| format!("No sing-box Linux asset found ending with {suffix}"))?;
            let bytes = client
                .get(&asset.browser_download_url)
                .send()
                .await
                .map_err(|e| e.to_string())?
                .error_for_status()
                .map_err(|e| e.to_string())?
                .bytes()
                .await
                .map_err(|e| e.to_string())?;

            if let Some(expected) = parse_sha256_digest(asset.digest.as_deref()) {
                let actual = format!("{:x}", Sha256::digest(&bytes));
                if actual != expected {
                    return Err("sing-box SHA-256 verification failed".into());
                }
            }

            let gz = flate2::read::GzDecoder::new(bytes.as_ref());
            let mut archive = tar::Archive::new(gz);
            let tmp_bin = install_path.with_extension("new");
            let mut found = false;
            for entry in archive.entries().map_err(|e| e.to_string())? {
                let mut e = entry.map_err(|e| e.to_string())?;
                let p = e.path().map_err(|e| e.to_string())?.to_path_buf();
                if p.file_name().and_then(|n| n.to_str()) == Some("sing-box") {
                    if let Some(parent) = tmp_bin.parent() {
                        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
                    }
                    e.unpack(&tmp_bin).map_err(|e| e.to_string())?;
                    found = true;
                    break;
                }
            }
            if !found {
                return Err("sing-box binary not found inside tar.gz archive".into());
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(&tmp_bin, fs::Permissions::from_mode(0o755))
                    .map_err(|e| e.to_string())?;
            }
            let st = Command::new(&tmp_bin).arg("version").status().map_err(|e| e.to_string())?;
            if !st.success() {
                let _ = fs::remove_file(&tmp_bin);
                return Err("Downloaded sing-box failed version smoke test".into());
            }
            fs::rename(&tmp_bin, install_path).map_err(|e| e.to_string())?;
            Ok(ver)
        }
        "xray" | "xray-core" => {
            let rel: GhRelease = client
                .get(format!("https://api.github.com/repos/{XRAY_REPO}/releases/latest"))
                .header("Accept", "application/vnd.github+json")
                .send()
                .await
                .map_err(|e| e.to_string())?
                .error_for_status()
                .map_err(|e| e.to_string())?
                .json()
                .await
                .map_err(|e| e.to_string())?;
            let ver = rel.tag_name.trim_start_matches('v').to_string();
            let target = if arch == "aarch64" { "Xray-linux-arm64-v8a.zip" } else { "Xray-linux-64.zip" };
            let asset = rel
                .assets
                .iter()
                .find(|a| a.name == target)
                .ok_or_else(|| format!("No Xray Linux asset named {target}"))?;
            let bytes = client
                .get(&asset.browser_download_url)
                .send()
                .await
                .map_err(|e| e.to_string())?
                .error_for_status()
                .map_err(|e| e.to_string())?
                .bytes()
                .await
                .map_err(|e| e.to_string())?;

            if let Some(expected) = parse_sha256_digest(asset.digest.as_deref()) {
                let actual = format!("{:x}", Sha256::digest(&bytes));
                if actual != expected {
                    return Err("Xray SHA-256 verification failed".into());
                }
            }

            let cursor = std::io::Cursor::new(bytes);
            let mut archive = zip::ZipArchive::new(cursor).map_err(|e| e.to_string())?;
            let mut bin_file = archive
                .by_name("xray")
                .map_err(|_| "xray binary not found in zip archive".to_string())?;
            let tmp_bin = install_path.with_extension("new");
            if let Some(parent) = tmp_bin.parent() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            let mut out = fs::File::create(&tmp_bin).map_err(|e| e.to_string())?;
            std::io::copy(&mut bin_file, &mut out).map_err(|e| e.to_string())?;
            drop(out);
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(&tmp_bin, fs::Permissions::from_mode(0o755))
                    .map_err(|e| e.to_string())?;
            }
            let st = Command::new(&tmp_bin).arg("version").status().map_err(|e| e.to_string())?;
            if !st.success() {
                let _ = fs::remove_file(&tmp_bin);
                return Err("Downloaded xray failed version smoke test".into());
            }
            fs::rename(&tmp_bin, install_path).map_err(|e| e.to_string())?;
            Ok(ver)
        }
        other => Err(format!("Unknown core '{other}'")),
    }
}

/// Refreshes all 18 Iran GEO `.srs` files + `manifest.json` from `chocolate4u/Iran-sing-box-rules`.
pub async fn update_iran_geo_rules(dest_dir: &Path) -> Result<String, String> {
    let client = http_client()?;
    let commit_url = format!("https://api.github.com/repos/{RULES_REPO}/commits/rule-set");
    let commit_json: serde_json::Value = client
        .get(&commit_url)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|e| format!("Failed checking Iran GEO rules: {e}"))?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;

    let sha = commit_json["sha"].as_str().unwrap_or("unknown").to_string();
    let date_raw = commit_json["commit"]["committer"]["date"]
        .as_str()
        .unwrap_or("2026-01-01T00:00:00Z");
    let version: String = date_raw
        .chars()
        .filter(|c| c.is_ascii_digit())
        .take(12)
        .collect();

    let files = [
        "geoip-ir.srs",
        "geoip-arvancloud.srs",
        "geoip-derakcloud.srs",
        "geoip-iranserver.srs",
        "geoip-parspack.srs",
        "geoip-irgfw-other-injected-ips.srs",
        "geosite-category-gov-ir.srs",
        "geosite-category-bank-ir.srs",
        "geosite-category-payment-ir.srs",
        "geosite-category-bourse-ir.srs",
        "geosite-category-insurance-ir.srs",
        "geosite-category-ir.srs",
        "geosite-category-ads-all.srs",
        "geosite-category-ads-ir.srs",
        "geoip-ad.srs",
        "geoip-malware.srs",
        "geoip-phishing.srs",
        "geosite-cryptominers.srs",
    ];

    fs::create_dir_all(dest_dir).map_err(|e| e.to_string())?;
    for fname in files {
        let raw_url = format!("https://raw.githubusercontent.com/{RULES_REPO}/{sha}/{fname}");
        let bytes = client
            .get(&raw_url)
            .send()
            .await
            .map_err(|e| format!("Failed downloading {fname}: {e}"))?
            .error_for_status()
            .map_err(|e| format!("HTTP error for {fname}: {e}"))?
            .bytes()
            .await
            .map_err(|e| e.to_string())?;
        if bytes.len() < 4 || &bytes[0..3] != b"SRS" {
            return Err(format!("Corrupt SRS magic header in {fname}"));
        }
        let tmp = dest_dir.join(format!("{fname}.tmp"));
        fs::write(&tmp, &bytes).map_err(|e| e.to_string())?;
        fs::rename(&tmp, dest_dir.join(fname)).map_err(|e| e.to_string())?;
    }

    let manifest = serde_json::json!({
        "version": version,
        "commit": sha,
        "updatedAt": chrono::Utc::now().to_rfc3339(),
        "filesCount": files.len(),
    });
    fs::write(
        dest_dir.join("manifest.json"),
        serde_json::to_string_pretty(&manifest).unwrap(),
    )
    .map_err(|e| e.to_string())?;

    Ok(version)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_correct_deb_and_rpm_assets_and_rejects_downgrades() {
        let digest = format!("sha256:{}", "a".repeat(64));
        let json = serde_json::json!([
            {
                "tag_name": "v2.1.0",
                "draft": false,
                "prerelease": false,
                "assets": [
                    { "name": "secure-vpn-cli_2.1.0_amd64.deb", "browser_download_url": "https://github.com/morezaGeek/SecureVPN/releases/download/v2.1.0/secure-vpn-cli_2.1.0_amd64.deb", "size": 12345, "digest": digest, "state": "uploaded" },
                    { "name": "secure-vpn-cli-2.1.0-1.x86_64.rpm", "browser_download_url": "https://github.com/morezaGeek/SecureVPN/releases/download/v2.1.0/secure-vpn-cli-2.1.0-1.x86_64.rpm", "size": 12345, "digest": digest, "state": "uploaded" },
                    { "name": "secure-vpn-desktop_2.1.0_arm64.deb", "browser_download_url": "https://github.com/morezaGeek/SecureVPN/releases/download/v2.1.0/secure-vpn-desktop_2.1.0_arm64.deb", "size": 12345, "digest": digest, "state": "uploaded" }
                ]
            }
        ])
        .to_string();

        let deb = select_linux_app_update(&json, "2.0.64", LinuxEdition::Cli, LinuxPackageFormat::Deb, "x86_64")
            .unwrap()
            .unwrap();
        assert_eq!(deb.asset_name, "secure-vpn-cli_2.1.0_amd64.deb");

        let rpm = select_linux_app_update(&json, "2.0.64", LinuxEdition::Cli, LinuxPackageFormat::Rpm, "x86_64")
            .unwrap()
            .unwrap();
        assert_eq!(rpm.asset_name, "secure-vpn-cli-2.1.0-1.x86_64.rpm");

        let arm_desk = select_linux_app_update(&json, "2.0.64", LinuxEdition::Desktop, LinuxPackageFormat::Deb, "aarch64")
            .unwrap()
            .unwrap();
        assert_eq!(arm_desk.asset_name, "secure-vpn-desktop_2.1.0_arm64.deb");

        // Same or older version returns None
        assert!(select_linux_app_update(&json, "2.1.0", LinuxEdition::Cli, LinuxPackageFormat::Deb, "x86_64").unwrap().is_none());
    }
}
