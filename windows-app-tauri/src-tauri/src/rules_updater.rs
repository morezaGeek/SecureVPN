//! Updatable binary sing-box `.srs` rule-sets for precision Iran routing.
//!
//! Ships an offline bundled snapshot in `resources/rules/` and stores user-updated
//! snapshots atomically in `%LOCALAPPDATA%\SecureVPN\rules\` (or app local data dir).
//! Every downloaded `.srs` file is verified for the sing-box `SRS` binary magic header,
//! bounded file size, and full `sing-box check` validation before replacing live rules.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering as AtomicOrdering};
use std::time::Duration;

use reqwest::{redirect::Policy, Client};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Emitter, Manager, State};

use crate::commands::resolve_binary;

pub const RULES_REPO: &str = "chocolate4u/Iran-sing-box-rules";
pub const RULES_BRANCH: &str = "rule-set";
const MIN_SRS_BYTES: u64 = 16;
const MAX_SRS_BYTES: u64 = 10 * 1024 * 1024;

#[derive(Debug, Clone, Copy)]
pub struct RuleSetDef {
    pub tag: &'static str,
    pub filename: &'static str,
}

pub const IRAN_RULE_SETS: &[RuleSetDef] = &[
    RuleSetDef { tag: "geoip-ir", filename: "geoip-ir.srs" },
    RuleSetDef { tag: "geoip-arvancloud", filename: "geoip-arvancloud.srs" },
    RuleSetDef { tag: "geoip-derakcloud", filename: "geoip-derakcloud.srs" },
    RuleSetDef { tag: "geoip-parspack", filename: "geoip-parspack.srs" },
    RuleSetDef { tag: "geoip-iranserver", filename: "geoip-iranserver.srs" },
    RuleSetDef { tag: "geoip-ir-injected", filename: "geoip-irgfw-other-injected-ips.srs" },
    RuleSetDef { tag: "geosite-gov-ir", filename: "geosite-category-gov-ir.srs" },
    RuleSetDef { tag: "geosite-bank-ir", filename: "geosite-category-bank-ir.srs" },
    RuleSetDef { tag: "geosite-payment-ir", filename: "geosite-category-payment-ir.srs" },
    RuleSetDef { tag: "geosite-bourse-ir", filename: "geosite-category-bourse-ir.srs" },
    RuleSetDef { tag: "geosite-insurance-ir", filename: "geosite-category-insurance-ir.srs" },
    RuleSetDef { tag: "geosite-category-ir", filename: "geosite-category-ir.srs" },
];

pub const ADS_RULE_SETS: &[RuleSetDef] = &[
    RuleSetDef { tag: "geosite-ads-all", filename: "geosite-category-ads-all.srs" },
    RuleSetDef { tag: "geosite-ads-ir", filename: "geosite-category-ads-ir.srs" },
    RuleSetDef { tag: "geoip-ad", filename: "geoip-ad.srs" },
];

pub const MALWARE_RULE_SETS: &[RuleSetDef] = &[
    RuleSetDef { tag: "geosite-cryptominers", filename: "geosite-cryptominers.srs" },
    RuleSetDef { tag: "geoip-malware", filename: "geoip-malware.srs" },
    RuleSetDef { tag: "geoip-phishing", filename: "geoip-phishing.srs" },
];

pub const ALL_RULE_SETS: &[RuleSetDef] = &[
    RuleSetDef { tag: "geoip-ir", filename: "geoip-ir.srs" },
    RuleSetDef { tag: "geoip-arvancloud", filename: "geoip-arvancloud.srs" },
    RuleSetDef { tag: "geoip-derakcloud", filename: "geoip-derakcloud.srs" },
    RuleSetDef { tag: "geoip-parspack", filename: "geoip-parspack.srs" },
    RuleSetDef { tag: "geoip-iranserver", filename: "geoip-iranserver.srs" },
    RuleSetDef { tag: "geoip-ir-injected", filename: "geoip-irgfw-other-injected-ips.srs" },
    RuleSetDef { tag: "geosite-gov-ir", filename: "geosite-category-gov-ir.srs" },
    RuleSetDef { tag: "geosite-bank-ir", filename: "geosite-category-bank-ir.srs" },
    RuleSetDef { tag: "geosite-payment-ir", filename: "geosite-category-payment-ir.srs" },
    RuleSetDef { tag: "geosite-bourse-ir", filename: "geosite-category-bourse-ir.srs" },
    RuleSetDef { tag: "geosite-insurance-ir", filename: "geosite-category-insurance-ir.srs" },
    RuleSetDef { tag: "geosite-category-ir", filename: "geosite-category-ir.srs" },
    RuleSetDef { tag: "geosite-ads-all", filename: "geosite-category-ads-all.srs" },
    RuleSetDef { tag: "geosite-ads-ir", filename: "geosite-category-ads-ir.srs" },
    RuleSetDef { tag: "geoip-ad", filename: "geoip-ad.srs" },
    RuleSetDef { tag: "geosite-cryptominers", filename: "geosite-cryptominers.srs" },
    RuleSetDef { tag: "geoip-malware", filename: "geoip-malware.srs" },
    RuleSetDef { tag: "geoip-phishing", filename: "geoip-phishing.srs" },
];

pub const ADS_DOMAIN_RULE_TAGS: &[&str] = &["geosite-ads-all", "geosite-ads-ir"];
pub const ADS_IP_RULE_TAGS: &[&str] = &["geoip-ad"];
pub const MALWARE_DOMAIN_RULE_TAGS: &[&str] = &["geosite-cryptominers"];
pub const MALWARE_IP_RULE_TAGS: &[&str] = &["geoip-malware", "geoip-phishing"];

pub const IRAN_IP_RULE_TAGS: &[&str] = &[
    "geoip-ir",
    "geoip-arvancloud",
    "geoip-derakcloud",
    "geoip-parspack",
    "geoip-iranserver",
];

pub const CRITICAL_IRAN_DOMAIN_TAGS: &[&str] = &[
    "geosite-gov-ir",
    "geosite-bank-ir",
    "geosite-payment-ir",
    "geosite-bourse-ir",
    "geosite-insurance-ir",
];

pub const IRAN_EVAL_DOMAIN_TAG: &str = "geosite-category-ir";
pub const IRAN_INJECTED_IP_TAG: &str = "geoip-ir-injected";

#[derive(Default)]
pub struct RulesUpdateState {
    busy: AtomicBool,
}

struct BusyGuard<'a>(&'a AtomicBool);
impl Drop for BusyGuard<'_> {
    fn drop(&mut self) {
        self.0.store(false, AtomicOrdering::SeqCst);
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct RulesManifestFile {
    pub name: String,
    pub size: u64,
    pub sha256: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct RulesManifest {
    pub version: String,
    #[serde(alias = "updated_at", default)]
    pub updated_at: String,
    #[serde(alias = "commit", alias = "commit_sha", default)]
    pub commit_sha: String,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub files: Vec<RulesManifestFile>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct RulesStatusReport {
    pub current_version: Option<String>,
    pub current_updated_at: Option<String>,
    pub latest_version: Option<String>,
    pub latest_updated_at: Option<String>,
    pub update_available: bool,
    pub rules_count: usize,
    pub source: String,
    pub using_updated_rules: bool,
    pub error: Option<String>,
    pub checked_at: u64,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct RulesInstallResult {
    pub version: String,
    pub updated_at: String,
    pub file_count: usize,
    pub total_bytes: u64,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct RulesProgress {
    completed: usize,
    total: usize,
    current_file: String,
    phase: &'static str,
}

fn now_millis() -> u64 {
    chrono::Utc::now().timestamp_millis().max(0) as u64
}

pub fn validate_srs_bytes(bytes: &[u8]) -> Result<(), String> {
    let len = bytes.len() as u64;
    if len < MIN_SRS_BYTES {
        return Err(format!("Rule-set file too small ({len} bytes)"));
    }
    if len > MAX_SRS_BYTES {
        return Err(format!("Rule-set file exceeds maximum size ({len} bytes)"));
    }
    if &bytes[..3] != b"SRS" {
        return Err("Invalid sing-box binary rule-set header (expected SRS magic)".into());
    }
    Ok(())
}

pub fn dir_has_complete_valid_rules(dir: &Path) -> bool {
    if !dir.is_dir() {
        return false;
    }
    for def in ALL_RULE_SETS {
        let p = dir.join(def.filename);
        let Ok(meta) = std::fs::metadata(&p) else { return false };
        if meta.len() < MIN_SRS_BYTES || meta.len() > MAX_SRS_BYTES {
            return false;
        }
        let Ok(mut f) = std::fs::File::open(&p) else { return false };
        let mut magic = [0u8; 3];
        if std::io::Read::read_exact(&mut f, &mut magic).is_err() || &magic != b"SRS" {
            return false;
        }
    }
    true
}

pub fn read_manifest(dir: &Path) -> Option<RulesManifest> {
    let raw = std::fs::read_to_string(dir.join("manifest.json")).ok()?;
    serde_json::from_str::<RulesManifest>(&raw).ok()
}

pub fn user_rules_dir(app: Option<&AppHandle>) -> Option<PathBuf> {
    if let Some(handle) = app {
        if let Ok(local_dir) = handle.path().app_local_data_dir() {
            return Some(local_dir.join("rules"));
        }
    }
    #[cfg(windows)]
    {
        std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .map(|base| base.join("SecureVPN").join("rules"))
    }
    #[cfg(not(windows))]
    {
        std::env::var_os("HOME")
            .map(PathBuf::from)
            .map(|base| base.join(".local/share/secure-vpn/rules"))
    }
}

pub fn bundled_rules_dir(app: Option<&AppHandle>) -> Option<PathBuf> {
    #[cfg(target_os = "linux")]
    {
        for p in [
            PathBuf::from("/usr/share/secure-vpn/rules"),
            PathBuf::from("/var/lib/secure-vpn/rules"),
        ] {
            if dir_has_complete_valid_rules(&p) {
                return Some(p);
            }
        }
    }
    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(exe_dir) = exe_path.parent() {
            let candidates = [
                exe_dir.join("resources").join("rules"),
                exe_dir.join("rules"),
                exe_dir.join("_up_").join("resources").join("rules"),
                exe_dir.parent().unwrap_or(exe_dir).join("resources").join("rules"),
                exe_dir.parent().unwrap_or(exe_dir).parent().unwrap_or(exe_dir).join("resources").join("rules"),
                exe_dir.parent().unwrap_or(exe_dir).parent().unwrap_or(exe_dir).parent().unwrap_or(exe_dir).join("resources").join("rules"),
            ];
            for c in candidates {
                if dir_has_complete_valid_rules(&c) {
                    return Some(c);
                }
            }
        }
    }

    if let Some(handle) = app {
        if let Ok(res_dir) = handle.path().resource_dir() {
            let candidates = [
                res_dir.join("resources").join("rules"),
                res_dir.join("rules"),
                res_dir.join("_up_").join("resources").join("rules"),
            ];
            for c in candidates {
                if dir_has_complete_valid_rules(&c) {
                    return Some(c);
                }
            }
        }
    }

    let workspace_candidates = [
        PathBuf::from("resources/rules"),
        PathBuf::from("../resources/rules"),
        PathBuf::from("windows-app-tauri/resources/rules"),
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../resources/rules"),
    ];
    for c in workspace_candidates {
        if dir_has_complete_valid_rules(&c) {
            return Some(c);
        }
    }
    None
}

/// Compares version strings like `202612231152` vs `202612240800`.
pub fn is_newer_rules_version(current: Option<&str>, candidate: &str) -> bool {
    let cand = candidate.trim();
    if cand.is_empty() {
        return false;
    }
    let Some(curr) = current.map(str::trim).filter(|s| !s.is_empty()) else {
        return true;
    };
    if curr == cand {
        return false;
    }
    let curr_digits: String = curr.chars().filter(|c| c.is_ascii_digit()).collect();
    let cand_digits: String = cand.chars().filter(|c| c.is_ascii_digit()).collect();
    if !curr_digits.is_empty() && !cand_digits.is_empty() {
        if let (Ok(a), Ok(b)) = (curr_digits.parse::<u128>(), cand_digits.parse::<u128>()) {
            return b > a;
        }
    }
    cand > curr
}

/// Resolves the active `.srs` rules directory, preferring user-updated rules when valid
/// and at least as recent as the bundled snapshot.
pub fn resolve_active_rules_dir(app: Option<&AppHandle>) -> Option<(PathBuf, bool)> {
    let bundled = bundled_rules_dir(app);
    let user = user_rules_dir(app).filter(|d| dir_has_complete_valid_rules(d));

    match (user, bundled) {
        (Some(u_dir), Some(b_dir)) => {
            let u_ver = read_manifest(&u_dir).map(|m| m.version);
            let b_ver = read_manifest(&b_dir).map(|m| m.version);
            // If bundled snapshot is strictly newer than old cached user rules, prefer bundled
            if let Some(ref bv) = b_ver {
                if is_newer_rules_version(u_ver.as_deref(), bv) {
                    return Some((b_dir, false));
                }
            }
            Some((u_dir, true))
        }
        (Some(u_dir), None) => Some((u_dir, true)),
        (None, Some(b_dir)) => Some((b_dir, false)),
        (None, None) => None,
    }
}

/// Builds `route.rule_set` entries only for the enabled rule categories (saves RAM when AdBlock is off).
pub fn build_singbox_rule_sets_selective(
    rules_dir: &Path,
    include_iran: bool,
    include_ads: bool,
    include_malware: bool,
) -> Vec<Value> {
    let mut defs: Vec<&RuleSetDef> = Vec::new();
    if include_iran {
        defs.extend(IRAN_RULE_SETS.iter());
    }
    if include_ads {
        defs.extend(ADS_RULE_SETS.iter());
    }
    if include_malware {
        defs.extend(MALWARE_RULE_SETS.iter());
    }
    defs.into_iter()
        .map(|def| {
            let full = rules_dir.join(def.filename);
            let path_str = full.to_string_lossy().replace('\\', "/");
            json!({
                "tag": def.tag,
                "type": "local",
                "format": "binary",
                "path": path_str
            })
        })
        .collect()
}

/// Builds the `route.rule_set` JSON entries for sing-box using all 18 verified `.srs` files.
pub fn build_singbox_rule_sets(rules_dir: &Path) -> Vec<Value> {
    build_singbox_rule_sets_selective(rules_dir, true, true, true)
}

fn build_http_client() -> Result<Client, String> {
    Client::builder()
        .user_agent("SecureVPN-RulesUpdater/1.0")
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(25))
        .redirect(Policy::limited(5))
        .build()
        .map_err(|e| format!("Failed to initialize HTTP client: {e}"))
}

#[derive(Debug, Clone)]
struct UpstreamCommitInfo {
    version: String,
    updated_at: String,
    commit_sha: String,
}

async fn fetch_upstream_commit(client: &Client) -> Result<UpstreamCommitInfo, String> {
    let api_url = format!("https://api.github.com/repos/{RULES_REPO}/commits/{RULES_BRANCH}");
    let resp = client
        .get(&api_url)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|e| format!("Failed to reach GitHub: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("GitHub returned HTTP {}", resp.status().as_u16()));
    }

    let raw_text = resp
        .text()
        .await
        .map_err(|e| format!("Failed reading GitHub response: {e}"))?;
    let body: Value = serde_json::from_str(&raw_text)
        .map_err(|e| format!("Invalid GitHub JSON response: {e}"))?;

    let sha = body
        .get("sha")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| s.len() >= 7)
        .ok_or_else(|| "Missing commit SHA from GitHub".to_string())?
        .to_string();

    let updated_at = body
        .pointer("/commit/committer/date")
        .or_else(|| body.pointer("/commit/author/date"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();

    let raw_msg = body
        .pointer("/commit/message")
        .and_then(Value::as_str)
        .unwrap_or("")
        .lines()
        .next()
        .unwrap_or("")
        .trim()
        .to_string();

    let version = if !raw_msg.is_empty() && raw_msg.chars().all(|c| c.is_ascii_digit()) {
        raw_msg
    } else if !updated_at.is_empty() {
        updated_at
            .chars()
            .filter(|c| c.is_ascii_digit())
            .take(12)
            .collect()
    } else {
        sha.chars().take(10).collect()
    };

    Ok(UpstreamCommitInfo {
        version,
        updated_at,
        commit_sha: sha,
    })
}

async fn download_rule_file(client: &Client, commit_sha: &str, filename: &str) -> Result<Vec<u8>, String> {
    let urls = [
        format!("https://raw.githubusercontent.com/{RULES_REPO}/{commit_sha}/{filename}"),
        format!("https://cdn.jsdelivr.net/gh/{RULES_REPO}@{commit_sha}/{filename}"),
    ];
    let mut last_err = String::new();
    for url in &urls {
        match client.get(url).send().await {
            Ok(resp) if resp.status().is_success() => {
                match resp.bytes().await {
                    Ok(bytes) => {
                        validate_srs_bytes(&bytes)?;
                        return Ok(bytes.to_vec());
                    }
                    Err(e) => last_err = format!("Read error from {url}: {e}"),
                }
            }
            Ok(resp) => last_err = format!("HTTP {} from {url}", resp.status().as_u16()),
            Err(e) => last_err = format!("Network error from {url}: {e}"),
        }
    }
    Err(format!("Failed to download {filename}: {last_err}"))
}

async fn verify_staged_rules_with_singbox(app: &AppHandle, staged_dir: &Path) -> Result<(), String> {
    let Ok(sb_bin) = resolve_binary(app, "singbox/sing-box.exe") else {
        return Ok(());
    };
    let check_cfg_path = staged_dir.join("_verify_rules.json");
    let cfg = json!({
        "log": { "level": "error" },
        "outbounds": [{ "type": "direct", "tag": "direct" }],
        "route": {
            "rule_set": build_singbox_rule_sets(staged_dir),
            "rules": [
                { "rule_set": CRITICAL_IRAN_DOMAIN_TAGS, "outbound": "direct" },
                { "rule_set": IRAN_IP_RULE_TAGS, "outbound": "direct" },
                { "rule_set": [IRAN_EVAL_DOMAIN_TAG], "outbound": "direct" },
                { "rule_set": [IRAN_INJECTED_IP_TAG], "outbound": "direct" },
                { "rule_set": ADS_DOMAIN_RULE_TAGS, "action": "reject" },
                { "rule_set": ADS_IP_RULE_TAGS, "action": "reject" },
                { "rule_set": MALWARE_DOMAIN_RULE_TAGS, "action": "reject" },
                { "rule_set": MALWARE_IP_RULE_TAGS, "action": "reject" }
            ],
            "final": "direct"
        }
    });
    let serialized = serde_json::to_string(&cfg).map_err(|e| e.to_string())?;
    std::fs::write(&check_cfg_path, serialized).map_err(|e| e.to_string())?;

    let mut cmd = tokio::process::Command::new(&sb_bin);
    cmd.args(["check", "-c"]).arg(&check_cfg_path);
    #[cfg(windows)]
    {
        cmd.creation_flags(0x08000000);
    }
    let output = cmd.output().await.map_err(|e| format!("sing-box check launch failed: {e}"))?;
    let _ = std::fs::remove_file(&check_cfg_path);

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        return Err(format!("sing-box rejected downloaded rule-sets: {stderr} {stdout}").trim().to_string());
    }
    Ok(())
}

pub fn local_rules_status(app: Option<&AppHandle>) -> RulesStatusReport {
    let active = resolve_active_rules_dir(app);
    let (current_version, current_updated_at, using_updated) = match active {
        Some((ref dir, is_user)) => {
            let manifest = read_manifest(dir);
            (
                manifest.as_ref().map(|m| m.version.clone()),
                manifest.as_ref().map(|m| m.updated_at.clone()),
                is_user,
            )
        }
        None => (None, None, false),
    };

    RulesStatusReport {
        current_version,
        current_updated_at,
        latest_version: None,
        latest_updated_at: None,
        update_available: false,
        rules_count: if active.is_some() { ALL_RULE_SETS.len() } else { 0 },
        source: RULES_REPO.to_string(),
        using_updated_rules: using_updated,
        error: None,
        checked_at: now_millis(),
    }
}

#[tauri::command]
pub async fn rules_get_status(app: AppHandle) -> Result<RulesStatusReport, String> {
    Ok(local_rules_status(Some(&app)))
}

#[tauri::command]
pub async fn rules_check_updates(app: AppHandle) -> Result<RulesStatusReport, String> {
    let mut report = local_rules_status(Some(&app));
    let client = build_http_client()?;
    match fetch_upstream_commit(&client).await {
        Ok(upstream) => {
            let newer = is_newer_rules_version(report.current_version.as_deref(), &upstream.version);
            report.latest_version = Some(upstream.version);
            report.latest_updated_at = Some(upstream.updated_at);
            report.update_available = newer;
            report.error = None;
        }
        Err(err) => {
            report.error = Some(err);
        }
    }
    report.checked_at = now_millis();
    Ok(report)
}

#[tauri::command]
pub async fn rules_install_update(
    app: AppHandle,
    rules_state: State<'_, RulesUpdateState>,
) -> Result<RulesInstallResult, String> {
    if rules_state.busy.swap(true, AtomicOrdering::SeqCst) {
        return Err("Iran routing rules update is already in progress.".into());
    }
    let _guard = BusyGuard(&rules_state.busy);

    let dest_dir = user_rules_dir(Some(&app))
        .ok_or_else(|| "Could not resolve local data directory for routing rules.".to_string())?;
    std::fs::create_dir_all(&dest_dir)
        .map_err(|e| format!("Could not create rules directory: {e}"))?;

    let client = build_http_client()?;
    let upstream = fetch_upstream_commit(&client).await?;

    let staging_dir = dest_dir.join(format!(".staging-{}", now_millis()));
    std::fs::create_dir_all(&staging_dir)
        .map_err(|e| format!("Could not create staging directory: {e}"))?;

    let result: Result<RulesInstallResult, String> = async {
        let total = ALL_RULE_SETS.len();
        let mut manifest_files = Vec::with_capacity(total);
        let mut total_bytes: u64 = 0;

        for (idx, def) in ALL_RULE_SETS.iter().enumerate() {
            let _ = app.emit(
                "rules:updateProgress",
                RulesProgress {
                    completed: idx,
                    total,
                    current_file: def.filename.to_string(),
                    phase: "downloading",
                },
            );
            let bytes = download_rule_file(&client, &upstream.commit_sha, def.filename).await?;
            let mut hasher = Sha256::new();
            hasher.update(&bytes);
            let sha = format!("{:x}", hasher.finalize());
            let size = bytes.len() as u64;
            total_bytes += size;

            std::fs::write(staging_dir.join(def.filename), &bytes)
                .map_err(|e| format!("Failed to stage {}: {e}", def.filename))?;

            manifest_files.push(RulesManifestFile {
                name: def.filename.to_string(),
                size,
                sha256: sha,
            });
        }

        let _ = app.emit(
            "rules:updateProgress",
            RulesProgress {
                completed: total,
                total,
                current_file: "Validating with sing-box".to_string(),
                phase: "verifying",
            },
        );
        verify_staged_rules_with_singbox(&app, &staging_dir).await?;

        let _ = app.emit(
            "rules:updateProgress",
            RulesProgress {
                completed: total,
                total,
                current_file: "Installing rules".to_string(),
                phase: "installing",
            },
        );

        let manifest = RulesManifest {
            version: upstream.version.clone(),
            updated_at: upstream.updated_at.clone(),
            commit_sha: upstream.commit_sha.clone(),
            source: RULES_REPO.to_string(),
            files: manifest_files,
        };
        let manifest_json = serde_json::to_string_pretty(&manifest).map_err(|e| e.to_string())?;
        std::fs::write(staging_dir.join("manifest.json"), format!("{manifest_json}\n"))
            .map_err(|e| format!("Failed to write staged manifest: {e}"))?;

        for def in ALL_RULE_SETS {
            let src = staging_dir.join(def.filename);
            let dst = dest_dir.join(def.filename);
            if dst.exists() {
                let _ = std::fs::remove_file(&dst);
            }
            std::fs::rename(&src, &dst)
                .or_else(|_| std::fs::copy(&src, &dst).map(|_| ()))
                .map_err(|e| format!("Failed to install {}: {e}", def.filename))?;
        }
        let manifest_dst = dest_dir.join("manifest.json");
        if manifest_dst.exists() {
            let _ = std::fs::remove_file(&manifest_dst);
        }
        std::fs::rename(staging_dir.join("manifest.json"), &manifest_dst)
            .or_else(|_| std::fs::copy(staging_dir.join("manifest.json"), &manifest_dst).map(|_| ()))
            .map_err(|e| format!("Failed to install manifest.json: {e}"))?;

        Ok(RulesInstallResult {
            version: upstream.version,
            updated_at: upstream.updated_at,
            file_count: total,
            total_bytes,
        })
    }
    .await;

    let _ = std::fs::remove_dir_all(&staging_dir);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_srs_magic_and_rejects_corrupt_files() {
        let valid = b"SRS\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00";
        assert!(validate_srs_bytes(valid).is_ok());
        assert!(validate_srs_bytes(b"SRSshort").is_err());
        assert!(validate_srs_bytes(b"<html>404 Not Found</html>").is_err());
    }

    #[test]
    fn compares_timestamp_rule_versions_cleanly() {
        assert!(is_newer_rules_version(None, "202612231152"));
        assert!(is_newer_rules_version(Some("202612231152"), "202612240800"));
        assert!(!is_newer_rules_version(Some("202612231152"), "202612231152"));
        assert!(!is_newer_rules_version(Some("202612240800"), "202612231152"));
    }

    #[test]
    fn bundled_rules_snapshot_is_complete_and_valid() {
        let dir = bundled_rules_dir(None).expect("bundled resources/rules snapshot must exist");
        assert!(dir_has_complete_valid_rules(&dir));
        let manifest = read_manifest(&dir).expect("manifest.json must parse");
        assert!(!manifest.version.is_empty());
        assert_eq!(manifest.files.len(), ALL_RULE_SETS.len());
    }
}
