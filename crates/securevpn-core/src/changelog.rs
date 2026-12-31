//! Embedded cross-platform release changelog shared by CLI, TUI, and Linux Desktop.

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct ChangelogEntry {
    pub version: &'static str,
    pub date: &'static str,
    pub title: &'static str,
    pub items: &'static [(&'static str, &'static str)],
}

pub const CHANGELOG: &[ChangelogEntry] = &[
    ChangelogEntry {
        version: "2.1.2",
        date: "2026-12-31",
        title: "Hotspot Diagnostic Logger & One-Click Windows WLAN / icssvc Report Export",
        items: &[
            ("NEW", "Added opt-in Hotspot Diagnostic Logging toggle (tracks Wi-Fi BSSID/channel roaming, SoftAP/icssvc state, NCSI level, ARP, routing, and client events with automatic password redaction)."),
            ("NEW", "Added one-click Export Hotspot Log (.txt) capturing live session timeline plus Windows WLAN-AutoConfig (802.11 reason codes), NCSI, NetworkProfile, and System Wi-Fi/icssvc Event Logs."),
        ],
    },
    ChangelogEntry {
        version: "2.1.1",
        date: "2026-12-31",
        title: "Wi-Fi Hotspot Laptop Stability Fix (No 5-Min Drops / No Multi-Client Hang) + Fresh Cores & GEO",
        items: &[
            ("FIXED", "Eliminated ~5-minute Windows Wi-Fi Hotspot drops on laptops (icssvc PeerlessTimeoutEnabled/PublicConnectionTimeout override + keep-awake guard)."),
            ("FIXED", "Eliminated instant hotspot re-disconnects (debounced InTransition Wi-Fi scans + automatic icssvc service reset & recovery)."),
            ("FIXED", "Eliminated app freezes with 4-8 connected hotspot clients (bounded WinRT timeouts, non-blocking shutdown, single-flight client refresh, O(1) Clash /traffic streaming)."),
            ("CORES", "Updated sing-box-lx to 1.14.12-lx.65 and all 18 Iran GEO .srs rule-sets to 202612301220."),
        ],
    },
    ChangelogEntry {
        version: "2.1.0",
        date: "2026-12-29",
        title: "OpenVPN Support + Full Linux Edition (Debian .deb & RedHat .rpm, Headless & Desktop)",
        items: &[
            ("NEW", "Full OpenVPN 2.7 support (Windows bundled Wintun runtime + Linux native OpenVPN): import .ovpn files or openvpn:// URIs, security directive sanitizer, Management Interface v3 live stats & auth, Kill Switch & Hotspot compatibility."),
            ("NEW", "Full Linux Edition for Debian/Ubuntu (.deb) and RedHat/RHEL/Rocky/Alma/Fedora (.rpm) on both amd64/x86_64 and arm64/aarch64."),
            ("NEW", "Headless Linux package (secure-vpn-cli): zero GUI dependencies, systemd daemon (secure-vpnd), scriptable CLI, and interactive ratatui TUI dashboard with full feature parity."),
            ("NEW", "Desktop Linux package (secure-vpn-desktop): Tauri v2 GUI running cleanly as regular user communicating with secure-vpnd over Unix socket."),
            ("NEW", "Linux self-updates directly from CLI, TUI, and Desktop GUI (SHA-256 verified .deb/.rpm automatic upgrade + daemon restart) alongside independent sing-box, Xray, and Iran GEO updaters."),
            ("NEW", "Linux nftables Kill Switch (with iptables fallback & systemd ExecStopPost safety cleanup), resolvectl/resolv.conf DNS protection, GNOME/KDE/shell System Proxy, and Allow LAN / Wi-Fi Gateway sharing."),
        ],
    },
    ChangelogEntry {
        version: "2.0.64",
        date: "2026-12-29",
        title: "Self-Healing WebView2 Crash Recovery & RTSS Overlay White-Screen Fix",
        items: &[
            ("FIXED", "Resolved Windows post-install white screen caused by RTSSHooks64.dll / GPU overlays crashing msedgewebview2.exe."),
            ("NEW", "Added native ICoreWebView2::add_ProcessFailed self-healing window recovery without dropping active VPN or Hotspot connections."),
        ],
    },
    ChangelogEntry {
        version: "2.0.63",
        date: "2026-12-29",
        title: "Custom Frameless Installer, Silent In-App Updates, Tray-Only Minimize & Changelog",
        items: &[
            ("NEW", "Custom frameless dark Windows installer with automatic existing-install detection, Update vs. Clean Install cards, and live progress."),
            ("NEW", "Silent in-app automatic updates (/S /UPDATE /R) with SHA-256 verification and automatic elevated relaunch."),
            ("NEW", "Minimize in System Tray only option and in-app Changelog tab."),
            ("CORES", "Updated sing-box-lx to 1.14.11-lx.62, Xray-core 26.12.22, and 18 Iran GEO .srs rules to 202612271128."),
        ],
    },
    ChangelogEntry {
        version: "2.0.62",
        date: "2026-12-27",
        title: "Universal Wi-Fi VPN Hotspot (LAN & Wi-Fi Repeater) + Default Iran Bypass",
        items: &[
            ("NEW", "Dedicated Wi-Fi VPN Hotspot supporting both LAN->Wi-Fi and Wi-Fi->Wi-Fi Repeater with offline QR code and Zero-Leak auto-shutoff."),
            ("IMPROVED", "Bypass Iranian Websites & Local LAN enabled by default on fresh installs."),
        ],
    },
];
