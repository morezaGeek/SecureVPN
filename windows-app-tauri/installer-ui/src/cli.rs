//! CLI argument parsing & NSIS command-line builder for Secure VPN Setup.

use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallMode {
    Fresh,
    Update,
    Clean,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreviewMode {
    Fresh,
    Update,
    Clean,
    Reinstall,
    Downgrade,
    Installing,
    Done,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliMode {
    /// Silent or passive invocation (`/S` or `/P`), forwarded verbatim to the embedded NSIS payload
    /// without initializing WebView2 or showing any window.
    SilentPassthrough(String),
    /// Developer UI preview mode for visual verification (never touches the system).
    Preview(PreviewMode),
    /// Normal interactive custom frameless Setup UI.
    Interactive,
}

pub fn parse_cli_mode(raw_args: &str) -> CliMode {
    let trimmed = raw_args.trim();
    if trimmed.is_empty() {
        return CliMode::Interactive;
    }

    let mut is_silent_or_passive = false;
    let mut preview: Option<PreviewMode> = None;

    for token in trimmed.split_whitespace() {
        let lower = token.to_ascii_lowercase();
        if lower == "/s" || lower == "/p" {
            is_silent_or_passive = true;
        } else if lower == "--preview-fresh" {
            preview = Some(PreviewMode::Fresh);
        } else if lower == "--preview-update" {
            preview = Some(PreviewMode::Update);
        } else if lower == "--preview-clean" {
            preview = Some(PreviewMode::Clean);
        } else if lower == "--preview-reinstall" {
            preview = Some(PreviewMode::Reinstall);
        } else if lower == "--preview-downgrade" {
            preview = Some(PreviewMode::Downgrade);
        } else if lower == "--preview-installing" {
            preview = Some(PreviewMode::Installing);
        } else if lower == "--preview-done" {
            preview = Some(PreviewMode::Done);
        }
    }

    if let Some(p) = preview {
        return CliMode::Preview(p);
    }
    if is_silent_or_passive {
        return CliMode::SilentPassthrough(trimmed.to_string());
    }
    CliMode::Interactive
}

/// Builds the raw NSIS silent command-line string.
///
/// NSIS requires `/D=<path>` to be the **very last** parameter and **unquoted**, even when
/// `<path>` contains spaces (e.g. `C:\Program Files\Secure VPN`).
pub fn build_nsis_silent_args(
    install_dir: &str,
    mode: InstallMode,
    desktop_shortcut: bool,
) -> String {
    let mut parts: Vec<&str> = vec!["/S"];
    match mode {
        InstallMode::Fresh => {}
        InstallMode::Update => parts.push("/UPDATE"),
        InstallMode::Clean => parts.push("/CLEAN"),
    }
    if desktop_shortcut {
        parts.push("/DESKTOP");
    } else {
        parts.push("/NODESKTOP");
    }
    let clean_dir = install_dir
        .trim()
        .trim_matches('"')
        .trim_end_matches(['\\', '/']);

    if clean_dir.is_empty() {
        parts.join(" ")
    } else {
        format!("{} /D={}", parts.join(" "), clean_dir)
    }
}

/// Appends `\Secure VPN` when the user picks a parent directory (like `D:\Apps`), matching standard
/// Windows installer expectations and preventing loose files in root folders.
pub fn normalize_browse_folder(picked: &Path) -> PathBuf {
    let already_named = picked
        .file_name()
        .and_then(|n| n.to_str())
        .map(|s| s.eq_ignore_ascii_case("Secure VPN"))
        .unwrap_or(false);
    if already_named {
        picked.to_path_buf()
    } else {
        picked.join("Secure VPN")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_silent_and_passive_flags() {
        assert_eq!(
            parse_cli_mode("/S /UPDATE /R"),
            CliMode::SilentPassthrough("/S /UPDATE /R".into())
        );
        assert_eq!(
            parse_cli_mode("/s /D=C:\\Program Files\\Secure VPN"),
            CliMode::SilentPassthrough("/s /D=C:\\Program Files\\Secure VPN".into())
        );
        assert_eq!(
            parse_cli_mode("/P /UPDATE"),
            CliMode::SilentPassthrough("/P /UPDATE".into())
        );
    }

    #[test]
    fn interactive_for_normal_and_legacy_update_launch() {
        assert_eq!(parse_cli_mode(""), CliMode::Interactive);
        assert_eq!(parse_cli_mode("/UPDATE"), CliMode::Interactive);
        assert_eq!(parse_cli_mode("--preview-update"), CliMode::Preview(PreviewMode::Update));
    }

    #[test]
    fn builds_unquoted_nsis_args_with_dir_last() {
        assert_eq!(
            build_nsis_silent_args(r"C:\Program Files\Secure VPN\", InstallMode::Fresh, true),
            r"/S /DESKTOP /D=C:\Program Files\Secure VPN"
        );
        assert_eq!(
            build_nsis_silent_args(r"C:\Program Files\Secure VPN", InstallMode::Update, false),
            r"/S /UPDATE /NODESKTOP /D=C:\Program Files\Secure VPN"
        );
        assert_eq!(
            build_nsis_silent_args(r"D:\Apps\Secure VPN", InstallMode::Clean, true),
            r"/S /CLEAN /DESKTOP /D=D:\Apps\Secure VPN"
        );
    }

    #[test]
    fn normalizes_browsed_folder_name() {
        assert_eq!(
            normalize_browse_folder(Path::new(r"D:\Apps")),
            PathBuf::from(r"D:\Apps\Secure VPN")
        );
        assert_eq!(
            normalize_browse_folder(Path::new(r"D:\Apps\Secure VPN")),
            PathBuf::from(r"D:\Apps\Secure VPN")
        );
        assert_eq!(
            normalize_browse_folder(Path::new(r"D:\Apps\secure vpn")),
            PathBuf::from(r"D:\Apps\secure vpn")
        );
    }
}
