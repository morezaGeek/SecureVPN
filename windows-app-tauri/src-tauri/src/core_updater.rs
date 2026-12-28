//! Independent core updates for sing-box (Leadaxe/sing-box-lx) and Xray-core (XTLS/Xray-core).
//! Downloads official release ZIPs over HTTPS with strict host redirect validation, verifies
//! SHA-256 checksums, extracts and smoke-tests the binary (`<core> version`), and atomically
//! replaces the installed core executable in-place.

use std::cmp::Ordering;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering as AtomicOrdering};
use std::time::Duration;

use reqwest::{redirect::Policy, Client};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Emitter, Manager, State};
use tokio::io::AsyncReadExt;

use crate::commands::{self, AppState, PingTestState};
use crate::updater::UpdateState;
use crate::xray::detect_core_version;

const SINGBOX_REPO: &str = "Leadaxe/sing-box-lx";
const XRAY_REPO: &str = "XTLS/Xray-core";
const MAX_ARCHIVE_SIZE: u64 = 150 * 1024 * 1024;
const MAX_EXTRACTED_EXE_SIZE: u64 = 200 * 1024 * 1024;
const MAX_CHECKSUM_FILE_SIZE: usize = 256 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoreKind {
    Singbox,
    Xray,
}

impl CoreKind {
    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "singbox" | "sing-box" => Ok(Self::Singbox),
            "xray" | "xray-core" => Ok(Self::Xray),
            other => Err(format!("Unsupported core: {other}")),
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Singbox => "singbox",
            Self::Xray => "xray",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Singbox => "sing-box",
            Self::Xray => "Xray-core",
        }
    }

    pub fn repo(self) -> &'static str {
        match self {
            Self::Singbox => SINGBOX_REPO,
            Self::Xray => XRAY_REPO,
        }
    }

    pub fn rel_binary_path(self) -> &'static str {
        match self {
            Self::Singbox => "singbox/sing-box.exe",
            Self::Xray => "xray/xray.exe",
        }
    }

    pub fn exe_filename(self) -> &'static str {
        match self {
            Self::Singbox => "sing-box.exe",
            Self::Xray => "xray.exe",
        }
    }
}

#[derive(Default)]
pub struct CoreUpdateState {
    busy: AtomicBool,
}

struct BusyGuard<'a>(&'a AtomicBool);
impl Drop for BusyGuard<'_> {
    fn drop(&mut self) {
        self.0.store(false, AtomicOrdering::SeqCst);
    }
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CoreStatusInfo {
    pub core: String,
    pub current_version: Option<String>,
    pub latest_version: Option<String>,
    pub update_available: bool,
    pub asset_size: Option<u64>,
    pub error: Option<String>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CoreUpdatesReport {
    pub singbox: CoreStatusInfo,
    pub xray: CoreStatusInfo,
    pub checked_at: u64,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CoreInstallResult {
    pub core: String,
    pub version: String,
    pub disconnected_vpn: bool,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct CoreProgress {
    core: &'static str,
    downloaded: u64,
    total: u64,
    phase: &'static str,
}

#[derive(Deserialize, Clone)]
struct Release {
    tag_name: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    assets: Vec<Asset>,
}

#[derive(Deserialize, Clone)]
struct Asset {
    name: String,
    browser_download_url: String,
    size: u64,
    digest: Option<String>,
    state: String,
}

#[derive(Clone)]
struct SelectedCoreRelease {
    version: String,
    archive: Asset,
    checksum_asset: Option<Asset>,
}

fn client() -> Result<Client, String> {
    Client::builder()
        .user_agent(concat!("SecureVPN/", env!("CARGO_PKG_VERSION")))
        .http1_only()
        .tcp_nodelay(true)
        .pool_max_idle_per_host(4)
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(900))
        .redirect(Policy::custom(|attempt| {
            let url = attempt.url();
            let allowed = matches!(
                url.host_str(),
                Some(
                    "github.com"
                        | "api.github.com"
                        | "release-assets.githubusercontent.com"
                        | "objects.githubusercontent.com"
                )
            );
            if attempt.previous().len() >= 5 || url.scheme() != "https" || !allowed {
                attempt.error("Unexpected core download redirect")
            } else {
                attempt.follow()
            }
        }))
        .build()
        .map_err(|e| e.to_string())
}

fn strip_v_prefix(raw: &str) -> &str {
    let trimmed = raw.trim();
    trimmed
        .strip_prefix('v')
        .or_else(|| trimmed.strip_prefix('V'))
        .unwrap_or(trimmed)
}

fn is_disallowed_prerelease_tag(version_no_v: &str) -> bool {
    let lower = version_no_v.to_ascii_lowercase();
    lower.contains("alpha") || lower.contains("beta") || lower.contains("-rc") || lower.contains(".rc")
}

#[derive(Debug, PartialEq, Eq)]
enum Ident {
    Num(u64),
    Text(String),
}

impl Ord for Ident {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Ident::Num(a), Ident::Num(b)) => a.cmp(b),
            (Ident::Num(_), Ident::Text(_)) => Ordering::Less,
            (Ident::Text(_), Ident::Num(_)) => Ordering::Greater,
            (Ident::Text(a), Ident::Text(b)) => a.cmp(b),
        }
    }
}

impl PartialOrd for Ident {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn parse_numeric_base(base: &str) -> Option<Vec<u64>> {
    let parts: Vec<&str> = base.split('.').collect();
    if parts.is_empty() {
        return None;
    }
    let mut nums = Vec::with_capacity(parts.len());
    for p in parts {
        if p.is_empty() || !p.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        nums.push(p.parse::<u64>().ok()?);
    }
    Some(nums)
}

fn parse_suffix_idents(suffix: &str) -> Vec<Ident> {
    suffix
        .split(['.', '-'])
        .filter(|s| !s.is_empty())
        .map(|part| {
            if part.bytes().all(|b| b.is_ascii_digit()) {
                part.parse::<u64>()
                    .map(Ident::Num)
                    .unwrap_or_else(|_| Ident::Text(part.to_ascii_lowercase()))
            } else {
                Ident::Text(part.to_ascii_lowercase())
            }
        })
        .collect()
}

/// Compares core version strings across both SemVer+suffix (`1.14.9-lx.55` vs `1.14.10-lx.59`)
/// and CalVer (`26.02.06` vs `26.11.9` vs `26.11.10`).
pub(crate) fn compare_core_versions(a: &str, b: &str) -> Option<Ordering> {
    let clean_a = strip_v_prefix(a).split('+').next()?.trim();
    let clean_b = strip_v_prefix(b).split('+').next()?.trim();

    let (base_a, suf_a) = match clean_a.split_once('-') {
        Some((base, suf)) => (base, Some(suf)),
        None => (clean_a, None),
    };
    let (base_b, suf_b) = match clean_b.split_once('-') {
        Some((base, suf)) => (base, Some(suf)),
        None => (clean_b, None),
    };

    let nums_a = parse_numeric_base(base_a)?;
    let nums_b = parse_numeric_base(base_b)?;

    let max_len = nums_a.len().max(nums_b.len());
    for i in 0..max_len {
        let va = *nums_a.get(i).unwrap_or(&0);
        let vb = *nums_b.get(i).unwrap_or(&0);
        match va.cmp(&vb) {
            Ordering::Equal => continue,
            non_eq => return Some(non_eq),
        }
    }

    match (suf_a, suf_b) {
        (None, None) => Some(Ordering::Equal),
        // e.g. 1.14.9-lx.55 vs 1.14.9-lx.59
        (Some(sa), Some(sb)) => Some(parse_suffix_idents(sa).cmp(&parse_suffix_idents(sb))),
        // A build without prerelease suffix sorts newer than a prerelease of the same base,
        // except `-lx.N` patch builds which are post-release forks of upstream sing-box.
        (Some(sa), None) => {
            if sa.to_ascii_lowercase().starts_with("lx.") {
                Some(Ordering::Greater)
            } else {
                Some(Ordering::Less)
            }
        }
        (None, Some(sb)) => {
            if sb.to_ascii_lowercase().starts_with("lx.") {
                Some(Ordering::Less)
            } else {
                Some(Ordering::Greater)
            }
        }
    }
}

pub(crate) fn is_newer_version(current: Option<&str>, candidate: &str) -> bool {
    match current.map(str::trim).filter(|s| !s.is_empty()) {
        None => true,
        Some(curr) => matches!(
            compare_core_versions(curr, candidate),
            Some(Ordering::Less)
        ),
    }
}

fn select_latest_release(kind: CoreKind, releases: Vec<Release>) -> Option<SelectedCoreRelease> {
    let repo = kind.repo();
    releases
        .into_iter()
        .filter_map(|release| {
            if release.draft || release.prerelease {
                return None;
            }
            let raw_tag = release.tag_name.trim();
            let ver = strip_v_prefix(raw_tag);
            if ver.is_empty() || is_disallowed_prerelease_tag(ver) {
                return None;
            }
            // Ensure version parses cleanly
            compare_core_versions(ver, ver)?;

            let expected_archive_name = match kind {
                CoreKind::Singbox => format!("sing-box-{ver}-windows-amd64.zip"),
                CoreKind::Xray => "Xray-windows-64.zip".to_string(),
            };
            let expected_archive_url =
                format!("https://github.com/{repo}/releases/download/{raw_tag}/{expected_archive_name}");

            let archive = release.assets.iter().find(|a| {
                a.name == expected_archive_name
                    && a.browser_download_url == expected_archive_url
                    && a.state == "uploaded"
                    && a.size > 0
                    && a.size <= MAX_ARCHIVE_SIZE
            })?.clone();

            let checksum_name = match kind {
                CoreKind::Singbox => "SHA256SUMS",
                CoreKind::Xray => "Xray-windows-64.zip.dgst",
            };
            let expected_checksum_url =
                format!("https://github.com/{repo}/releases/download/{raw_tag}/{checksum_name}");
            let checksum_asset = release
                .assets
                .into_iter()
                .find(|a| {
                    a.name == checksum_name
                        && a.browser_download_url == expected_checksum_url
                        && a.state == "uploaded"
                        && a.size > 0
                        && a.size <= MAX_CHECKSUM_FILE_SIZE as u64
                });

            Some(SelectedCoreRelease {
                version: ver.to_string(),
                archive,
                checksum_asset,
            })
        })
        .max_by(|a, b| {
            compare_core_versions(&a.version, &b.version).unwrap_or(Ordering::Equal)
        })
}

async fn fetch_releases(client: &Client, repo: &str) -> Result<Vec<Release>, String> {
    let mut response = client
        .get(format!("https://api.github.com/repos/{repo}/releases?per_page=20"))
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .timeout(Duration::from_secs(20))
        .send()
        .await
        .map_err(|e| format!("Could not reach GitHub ({repo}): {e}"))?
        .error_for_status()
        .map_err(|e| format!("GitHub release check failed ({repo}): {e}"))?;

    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|e| e.to_string())? {
        if body.len() + chunk.len() > 4 * 1024 * 1024 {
            return Err("GitHub release response is too large".into());
        }
        body.extend_from_slice(&chunk);
    }
    serde_json::from_slice(&body).map_err(|e| format!("Invalid GitHub release data ({repo}): {e}"))
}

fn parse_github_digest(digest: Option<&str>) -> Option<String> {
    digest
        .and_then(|d| d.strip_prefix("sha256:"))
        .filter(|h| h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit()))
        .map(|h| h.to_ascii_lowercase())
}

pub(crate) fn parse_sha256_from_checksum_file(
    kind: CoreKind,
    asset_name: &str,
    content: &str,
) -> Option<String> {
    match kind {
        CoreKind::Singbox => {
            // Format: "<64-hex>  sing-box-1.14.10-lx.59-windows-amd64.zip"
            for line in content.lines() {
                let mut parts = line.split_whitespace();
                let hash = parts.next()?;
                let name = parts.next()?.trim_start_matches('*');
                if name == asset_name
                    && hash.len() == 64
                    && hash.bytes().all(|b| b.is_ascii_hexdigit())
                {
                    return Some(hash.to_ascii_lowercase());
                }
            }
            None
        }
        CoreKind::Xray => {
            // Format: "SHA2-256= <64-hex>" (or "SHA256= <64-hex>")
            for line in content.lines() {
                let trimmed = line.trim();
                let value = trimmed
                    .strip_prefix("SHA2-256=")
                    .or_else(|| trimmed.strip_prefix("SHA256="))
                    .map(str::trim);
                if let Some(hash) = value {
                    if hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()) {
                        return Some(hash.to_ascii_lowercase());
                    }
                }
            }
            None
        }
    }
}

async fn resolve_expected_sha256(
    client: &Client,
    kind: CoreKind,
    selected: &SelectedCoreRelease,
) -> Result<String, String> {
    if let Some(hash) = parse_github_digest(selected.archive.digest.as_deref()) {
        return Ok(hash);
    }

    let checksum_asset = selected.checksum_asset.as_ref().ok_or_else(|| {
        format!(
            "No SHA-256 digest available for {} {}",
            kind.display_name(),
            selected.version
        )
    })?;

    let mut response = client
        .get(&checksum_asset.browser_download_url)
        .timeout(Duration::from_secs(20))
        .send()
        .await
        .map_err(|e| format!("Failed to fetch checksum file: {e}"))?
        .error_for_status()
        .map_err(|e| format!("Checksum file request failed: {e}"))?;

    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|e| e.to_string())? {
        if bytes.len() + chunk.len() > MAX_CHECKSUM_FILE_SIZE {
            return Err("Checksum file is unexpectedly large".into());
        }
        bytes.extend_from_slice(&chunk);
    }
    let text = String::from_utf8_lossy(&bytes);
    parse_sha256_from_checksum_file(kind, &selected.archive.name, &text).ok_or_else(|| {
        format!(
            "Could not find SHA-256 entry for {} in {}",
            selected.archive.name, checksum_asset.name
        )
    })
}

async fn hash_file_sha256(path: &Path) -> Result<(u64, String), String> {
    let mut file = tokio::fs::File::open(path)
        .await
        .map_err(|e| format!("Failed to open downloaded archive: {e}"))?;
    let mut buf = vec![0u8; 256 * 1024];
    let mut hasher = Sha256::new();
    let mut total = 0u64;
    loop {
        let n = file.read(&mut buf).await.map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        total += n as u64;
    }
    Ok((total, format!("{:x}", hasher.finalize())))
}

/// Extracts ONLY the target core executable (`sing-box.exe` or `xray.exe`) from a verified ZIP
/// into `dest_path`, enforcing size bounds and preventing any path traversal.
pub(crate) fn extract_core_executable(
    zip_path: &Path,
    expected_exe_name: &str,
    dest_path: &Path,
) -> Result<u64, String> {
    let file = std::fs::File::open(zip_path)
        .map_err(|e| format!("Cannot open core archive: {e}"))?;
    let mut archive =
        zip::ZipArchive::new(file).map_err(|e| format!("Invalid core ZIP archive: {e}"))?;

    let target_lower = expected_exe_name.to_ascii_lowercase();
    let mut found_index: Option<usize> = None;

    for i in 0..archive.len() {
        let entry = archive
            .by_index(i)
            .map_err(|e| format!("Failed reading ZIP entry: {e}"))?;
        if entry.is_dir() {
            continue;
        }
        let name_only = Path::new(entry.name())
            .file_name()
            .and_then(|n| n.to_str())
            .map(|n| n.to_ascii_lowercase());
        if name_only.as_deref() == Some(target_lower.as_str()) {
            if entry.size() == 0 || entry.size() > MAX_EXTRACTED_EXE_SIZE {
                return Err(format!(
                    "Extracted {} size ({} bytes) is out of safe bounds",
                    expected_exe_name,
                    entry.size()
                ));
            }
            found_index = Some(i);
            break;
        }
    }

    let idx = found_index.ok_or_else(|| {
        format!("Archive does not contain expected binary '{expected_exe_name}'")
    })?;

    let mut entry = archive
        .by_index(idx)
        .map_err(|e| format!("Failed extracting {expected_exe_name}: {e}"))?;

    let mut out_file = std::fs::File::create(dest_path)
        .map_err(|e| format!("Cannot create staged core file {:?}: {e}", dest_path))?;

    let mut limited = (&mut entry).take(MAX_EXTRACTED_EXE_SIZE + 1);
    let copied = std::io::copy(&mut limited, &mut out_file)
        .map_err(|e| format!("Failed writing extracted binary: {e}"))?;
    if copied == 0 || copied > MAX_EXTRACTED_EXE_SIZE {
        let _ = std::fs::remove_file(dest_path);
        return Err("Extracted binary size exceeded safety limit".into());
    }
    out_file
        .sync_all()
        .map_err(|e| format!("Failed flushing extracted binary: {e}"))?;
    Ok(copied)
}

/// Atomically swaps `staged_new` into `target_exe`, retrying briefly if Windows is still releasing
/// the image lock from a just-terminated process, and restoring the old binary if the swap fails.
pub(crate) async fn swap_binary_file(target_exe: &Path, staged_new: &Path) -> Result<(), String> {
    let stem = target_exe
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("core");
    let backup_old = target_exe.with_file_name(format!("{stem}.old.exe"));
    if backup_old.exists() {
        let _ = tokio::fs::remove_file(&backup_old).await;
    }

    let target_exists = tokio::fs::try_exists(target_exe)
        .await
        .map_err(|e| e.to_string())?;

    if target_exists {
        let mut moved = false;
        let mut last_err = String::new();
        for attempt in 0..12 {
            match tokio::fs::rename(target_exe, &backup_old).await {
                Ok(()) => {
                    moved = true;
                    break;
                }
                Err(e) => {
                    last_err = e.to_string();
                    if attempt < 11 {
                        tokio::time::sleep(Duration::from_millis(200)).await;
                    }
                }
            }
        }
        if !moved {
            let _ = tokio::fs::remove_file(staged_new).await;
            return Err(format!(
                "Could not replace {} because the file is locked ({last_err}). Please disconnect VPN and retry.",
                target_exe.file_name().and_then(|s| s.to_str()).unwrap_or("core")
            ));
        }
    }

    if let Err(e) = tokio::fs::rename(staged_new, target_exe).await {
        // Restore original binary immediately so the app is never left broken.
        if backup_old.exists() {
            let _ = tokio::fs::rename(&backup_old, target_exe).await;
        }
        let _ = tokio::fs::remove_file(staged_new).await;
        return Err(format!("Failed to activate updated core binary: {e}"));
    }

    if backup_old.exists() {
        let _ = tokio::fs::remove_file(&backup_old).await;
    }
    Ok(())
}

async fn check_single_core(app: &AppHandle, client: &Client, kind: CoreKind) -> CoreStatusInfo {
    let current = match commands::resolve_binary(app, kind.rel_binary_path()) {
        Ok(path) => detect_core_version(&path).await,
        Err(_) => None,
    };

    #[cfg(target_os = "linux")]
    {
        let _ = client;
        return match securevpn_core::updaters::check_core_latest(kind.repo()).await {
            Ok(latest) => {
                let update_available = is_newer_version(current.as_deref(), &latest);
                CoreStatusInfo {
                    core: kind.id().to_string(),
                    current_version: current,
                    latest_version: Some(latest),
                    update_available,
                    asset_size: None,
                    error: None,
                }
            }
            Err(err) => CoreStatusInfo {
                core: kind.id().to_string(),
                current_version: current,
                latest_version: None,
                update_available: false,
                asset_size: None,
                error: Some(err),
            },
        };
    }

    #[cfg(not(target_os = "linux"))]
    match fetch_releases(client, kind.repo()).await {
        Ok(releases) => match select_latest_release(kind, releases) {
            Some(selected) => {
                let update_available = is_newer_version(current.as_deref(), &selected.version);
                CoreStatusInfo {
                    core: kind.id().to_string(),
                    current_version: current,
                    latest_version: Some(selected.version),
                    update_available,
                    asset_size: Some(selected.archive.size),
                    error: None,
                }
            }
            None => CoreStatusInfo {
                core: kind.id().to_string(),
                current_version: current,
                latest_version: None,
                update_available: false,
                asset_size: None,
                error: Some(format!("No Windows amd64 release found in {}", kind.repo())),
            },
        },
        Err(err) => CoreStatusInfo {
            core: kind.id().to_string(),
            current_version: current,
            latest_version: None,
            update_available: false,
            asset_size: None,
            error: Some(err),
        },
    }
}

#[tauri::command]
pub async fn core_check_updates(app: AppHandle) -> Result<CoreUpdatesReport, String> {
    let client = client()?;
    let (singbox, xray) = tokio::join!(
        check_single_core(&app, &client, CoreKind::Singbox),
        check_single_core(&app, &client, CoreKind::Xray)
    );

    if singbox.error.is_some() && xray.error.is_some() {
        return Err(singbox
            .error
            .unwrap_or_else(|| "Could not reach GitHub for core updates".into()));
    }

    Ok(CoreUpdatesReport {
        singbox,
        xray,
        checked_at: chrono::Utc::now().timestamp_millis() as u64,
    })
}

fn resolve_install_target(app: &AppHandle, kind: CoreKind) -> Result<PathBuf, String> {
    if let Ok(existing) = commands::resolve_binary(app, kind.rel_binary_path()) {
        return Ok(existing);
    }
    let exe_dir = std::env::current_exe()
        .map_err(|e| format!("Cannot locate executable directory: {e}"))?
        .parent()
        .ok_or("Executable has no parent directory")?
        .to_path_buf();
    let fallback = exe_dir.join("resources").join(kind.rel_binary_path());
    if let Some(parent) = fallback.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Cannot create core directory {:?}: {e}", parent))?;
    }
    Ok(fallback)
}

#[tauri::command]
pub async fn core_install_update(
    app: AppHandle,
    core: String,
    core_update: State<'_, CoreUpdateState>,
    app_update: State<'_, UpdateState>,
    vpn: State<'_, AppState>,
    pings: State<'_, PingTestState>,
) -> Result<CoreInstallResult, String> {
    let kind = CoreKind::parse(&core)?;

    if app_update.installing.load(AtomicOrdering::SeqCst) {
        return Err("An application update is already installing".into());
    }
    if core_update
        .busy
        .compare_exchange(false, true, AtomicOrdering::SeqCst, AtomicOrdering::SeqCst)
        .is_err()
    {
        return Err("Another core update is already in progress".into());
    }
    let _guard = BusyGuard(&core_update.busy);

    #[cfg(target_os = "linux")]
    {
        let _ = &pings;
        let vpn_was_active = vpn.is_running.load(AtomicOrdering::SeqCst);
        let install_path = if unsafe { libc::geteuid() } == 0 {
            PathBuf::from("/usr/lib/secure-vpn").join(if kind == CoreKind::Singbox { "sing-box" } else { "xray" })
        } else {
            let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/tmp"));
            home.join(".local/share/secure-vpn/cores").join(if kind == CoreKind::Singbox { "sing-box" } else { "xray" })
        };
        let _ = app.emit(
            "core:updateProgress",
            CoreProgress { core: kind.id(), downloaded: 0, total: 100, phase: "downloading" },
        );
        if vpn_was_active {
            let _ = commands::vpn_disconnect(app.clone(), vpn).await;
        }
        let ver = securevpn_core::updaters::update_linux_core_binary(kind.id(), &install_path).await?;
        let _ = app.emit(
            "core:updateProgress",
            CoreProgress { core: kind.id(), downloaded: 100, total: 100, phase: "installing" },
        );
        return Ok(CoreInstallResult {
            core: kind.id().to_string(),
            version: ver,
            disconnected_vpn: vpn_was_active,
        });
    }

    #[cfg(not(target_os = "linux"))]
    {
    let target_exe = resolve_install_target(&app, kind)?;
    let target_dir = target_exe
        .parent()
        .ok_or("Invalid core binary target directory")?
        .to_path_buf();
    let current_ver = if target_exe.exists() {
        detect_core_version(&target_exe).await
    } else {
        None
    };

    let client = client()?;
    let releases = fetch_releases(&client, kind.repo()).await?;
    let selected = select_latest_release(kind, releases)
        .ok_or_else(|| format!("No downloadable {} release found on GitHub", kind.display_name()))?;

    if !is_newer_version(current_ver.as_deref(), &selected.version) {
        return Ok(CoreInstallResult {
            core: kind.id().to_string(),
            version: current_ver.unwrap_or(selected.version),
            disconnected_vpn: false,
        });
    }

    let expected_sha = resolve_expected_sha256(&client, kind, &selected).await?;

    let temp_dir = std::env::temp_dir().join("SecureVPN-core-updates");
    tokio::fs::create_dir_all(&temp_dir)
        .await
        .map_err(|e| format!("Cannot create temp directory: {e}"))?;

    let archive_part = temp_dir.join(format!("{}-{}.zip.part", kind.id(), selected.version));
    let exe_stem = Path::new(kind.exe_filename())
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(kind.id());
    let staged_exe = target_dir.join(format!("{exe_stem}.new.exe"));

    // Clean up any stale partial files from interrupted runs
    let _ = tokio::fs::remove_file(&archive_part).await;
    let _ = tokio::fs::remove_file(&staged_exe).await;

    let download_result: Result<String, String> = async {
        // 1. Download archive while VPN stays connected (important when GitHub requires VPN!)
        let total_size = selected.archive.size;
        let last_pct = AtomicU64::new(101);
        let app_for_progress = app.clone();
        let core_id = kind.id();
        let _ = app.emit(
            "core:updateProgress",
            CoreProgress {
                core: core_id,
                downloaded: 0,
                total: total_size,
                phase: "downloading",
            },
        );

        let _method = crate::update_transfer::download(
            &client,
            &selected.archive.browser_download_url,
            total_size,
            &archive_part,
            total_size >= 8 * 1024 * 1024,
            |downloaded| {
                let pct = if total_size > 0 {
                    downloaded.saturating_mul(100) / total_size
                } else {
                    0
                };
                if pct != last_pct.load(AtomicOrdering::Relaxed) {
                    last_pct.store(pct, AtomicOrdering::Relaxed);
                    let _ = app_for_progress.emit(
                        "core:updateProgress",
                        CoreProgress {
                            core: core_id,
                            downloaded,
                            total: total_size,
                            phase: "downloading",
                        },
                    );
                }
            },
        )
        .await?;

        // 2. Verify size + SHA-256
        let _ = app.emit(
            "core:updateProgress",
            CoreProgress {
                core: core_id,
                downloaded: total_size,
                total: total_size,
                phase: "verifying",
            },
        );
        let (actual_size, actual_sha) = hash_file_sha256(&archive_part).await?;
        if actual_size != total_size {
            return Err("Core archive download is incomplete. Please retry.".into());
        }
        if actual_sha != expected_sha {
            return Err("Core archive SHA-256 mismatch. The file will not be installed.".into());
        }

        // 3. Extract ONLY the executable into <target_dir>/<bin>.exe.new
        let _ = app.emit(
            "core:updateProgress",
            CoreProgress {
                core: core_id,
                downloaded: total_size,
                total: total_size,
                phase: "extracting",
            },
        );
        let archive_clone = archive_part.clone();
        let staged_clone = staged_exe.clone();
        let exe_name = kind.exe_filename();
        tokio::task::spawn_blocking(move || {
            extract_core_executable(&archive_clone, exe_name, &staged_clone)
        })
        .await
        .map_err(|e| format!("Extraction worker failed: {e}"))??;

        // 4. Smoke-test the extracted binary (`version`) before stopping VPN or touching target
        let detected = detect_core_version(&staged_exe).await.ok_or_else(|| {
            format!(
                "Downloaded {} binary failed version check and will not be installed.",
                kind.display_name()
            )
        })?;
        Ok(detected)
    }
    .await;

    // Always delete downloaded ZIP archive now that we've either extracted or failed
    let _ = tokio::fs::remove_file(&archive_part).await;

    let verified_version = match download_result {
        Ok(v) => v,
        Err(err) => {
            let _ = tokio::fs::remove_file(&staged_exe).await;
            return Err(err);
        }
    };

    // 5. Stop active pings and disconnect VPN if running so Windows releases the .exe lock
    let _ = app.emit(
        "core:updateProgress",
        CoreProgress {
            core: kind.id(),
            downloaded: selected.archive.size,
            total: selected.archive.size,
            phase: "installing",
        },
    );

    commands::stop_ping_tests(&pings).await;

    // Explicitly stop Wi-Fi VPN Hotspot before tearing down the VPN tunnel for a core binary swap
    // so Windows icssvc releases the Wi-Fi driver cleanly.
    {
        let app_for_hs = app.clone();
        let _ = tokio::task::spawn_blocking(move || {
            if let Some(hs) = app_for_hs.try_state::<crate::hotspot::HotspotManager>() {
                hs.clear_reconnect_intent();
                if hs.is_active() {
                    let _ = hs.stop_sync(&app_for_hs, Some("Stopping hotspot before core update"));
                }
            }
        })
        .await;
    }

    let vpn_was_active = {
        let status = vpn.vpn_state.lock().await.status.clone();
        vpn.is_running.load(AtomicOrdering::SeqCst)
            || status == "connected"
            || status == "connecting"
    };

    if vpn_was_active {
        if let Err(err) = commands::vpn_disconnect(app.clone(), vpn).await {
            let _ = tokio::fs::remove_file(&staged_exe).await;
            return Err(format!("Could not disconnect VPN before installing core: {err}"));
        }
    }

    // 6. Atomically swap the new executable into place
    swap_binary_file(&target_exe, &staged_exe).await?;

    Ok(CoreInstallResult {
        core: kind.id().to_string(),
        version: verified_version,
        disconnected_vpn: vpn_was_active,
    })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn compares_singbox_lx_and_xray_calver_versions_accurately() {
        assert_eq!(
            compare_core_versions("1.14.9-lx.55", "1.14.10-lx.59"),
            Some(Ordering::Less)
        );
        assert_eq!(
            compare_core_versions("1.14.9-lx.55", "1.14.9-lx.56"),
            Some(Ordering::Less)
        );
        assert_eq!(
            compare_core_versions("1.14.9-lx.55", "1.14.9-lx.100"),
            Some(Ordering::Less)
        );
        assert_eq!(
            compare_core_versions("1.14.10-lx.59", "1.14.10-lx.59"),
            Some(Ordering::Equal)
        );
        assert_eq!(
            compare_core_versions("1.14.10-lx.59", "1.14.9-lx.55"),
            Some(Ordering::Greater)
        );

        assert_eq!(
            compare_core_versions("26.11.9", "26.11.10"),
            Some(Ordering::Less)
        );
        assert_eq!(
            compare_core_versions("26.02.06", "26.11.9"),
            Some(Ordering::Less)
        );
        assert_eq!(
            compare_core_versions("v26.11.9", "26.11.9"),
            Some(Ordering::Equal)
        );
        assert!(is_newer_version(Some("1.14.9-lx.55"), "1.14.10-lx.59"));
        assert!(!is_newer_version(Some("1.14.10-lx.59"), "1.14.10-lx.59"));
        assert!(!is_newer_version(Some("1.14.10-lx.59"), "1.14.9-lx.55"));
        assert!(is_newer_version(None, "26.11.9"));
    }

    #[test]
    fn parses_official_checksum_files_for_both_cores() {
        let sb_sums = "\
640f57399341d5d3af3e45fffb2f4d9dc94de8a7a6d86f535eb2855881a3f36e  libbox-1.14.10-lx.59.aar
e7c34a48c6c342b3d6b137f67a8e53a34d10dc781e3174c1047c18d38616edd5  sing-box-1.14.10-lx.59-windows-amd64.zip
";
        assert_eq!(
            parse_sha256_from_checksum_file(
                CoreKind::Singbox,
                "sing-box-1.14.10-lx.59-windows-amd64.zip",
                sb_sums
            ),
            Some("e7c34a48c6c342b3d6b137f67a8e53a34d10dc781e3174c1047c18d38616edd5".into())
        );

        let xray_dgst = "\
MD5= 5d41d34f0423b90455631380275105bb
SHA1= 699430f472dc59127abcb6695fb69ecf1b6a1f2c
SHA2-256= 1262522266337b824f07beb8e1375786b437683b3890105469088f8e17e0a69d
";
        assert_eq!(
            parse_sha256_from_checksum_file(CoreKind::Xray, "Xray-windows-64.zip", xray_dgst),
            Some("1262522266337b824f07beb8e1375786b437683b3890105469088f8e17e0a69d".into())
        );
    }

    #[test]
    fn selects_only_valid_non_prerelease_windows_assets() {
        let make_sb = |tag: &str, prerelease: bool, external: bool| {
            let ver = strip_v_prefix(tag);
            let name = format!("sing-box-{ver}-windows-amd64.zip");
            let url = if external {
                format!("https://evil.example/{name}")
            } else {
                format!("https://github.com/{SINGBOX_REPO}/releases/download/{tag}/{name}")
            };
            Release {
                tag_name: tag.into(),
                draft: false,
                prerelease,
                assets: vec![Asset {
                    name,
                    browser_download_url: url,
                    size: 30_000_000,
                    digest: Some(format!("sha256:{}", "a".repeat(64))),
                    state: "uploaded".into(),
                }],
            }
        };

        let chosen = select_latest_release(
            CoreKind::Singbox,
            vec![
                make_sb("v1.14.9-lx.55", false, false),
                make_sb("v1.14.10-lx.59", false, false),
                make_sb("v1.15.0-beta.1", true, false),
                make_sb("v1.15.0-rc.1", false, false),
                make_sb("v1.16.0-lx.1", false, true),
            ],
        )
        .unwrap();
        assert_eq!(chosen.version, "1.14.10-lx.59");
    }

    #[test]
    fn extracts_only_expected_exe_from_nested_zip_and_swaps_atomically() {
        let dir = std::env::temp_dir().join(format!(
            "securevpn-core-updater-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let zip_path = dir.join("sing-box.zip");
        {
            let file = std::fs::File::create(&zip_path).unwrap();
            let mut writer = zip::ZipWriter::new(file);
            let opts = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated);
            writer
                .start_file("sing-box-1.14.10-lx.59-windows-amd64/README.md", opts)
                .unwrap();
            writer.write_all(b"readme").unwrap();
            writer
                .start_file("sing-box-1.14.10-lx.59-windows-amd64/sing-box.exe", opts)
                .unwrap();
            writer.write_all(b"NEW-BINARY-PAYLOAD").unwrap();
            writer.finish().unwrap();
        }

        let target = dir.join("sing-box.exe");
        let staged = dir.join("sing-box.new.exe");
        std::fs::write(&target, b"OLD-BINARY").unwrap();

        let extracted = extract_core_executable(&zip_path, "sing-box.exe", &staged).unwrap();
        assert_eq!(extracted, b"NEW-BINARY-PAYLOAD".len() as u64);

        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(swap_binary_file(&target, &staged)).unwrap();

        assert_eq!(std::fs::read(&target).unwrap(), b"NEW-BINARY-PAYLOAD");
        assert!(!staged.exists());
        assert!(!dir.join("sing-box.old.exe").exists());

        let _ = std::fs::remove_dir_all(&dir);
    }
}
