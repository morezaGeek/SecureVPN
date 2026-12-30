# Secure VPN

Secure VPN is a high-performance, multi-protocol VPN client for **Windows**, **Linux** (Debian/Ubuntu & RedHat/RHEL/Rocky/Alma/Fedora — both **Headless CLI/TUI** and **Desktop GUI**), and **Android / Android TV**. Powered by dual **`sing-box-lx`** + **`Xray-core`** engines alongside native **OpenVPN 2.7**, **OpenConnect (Cisco AnyConnect)**, and **IKEv2/IPsec**.

---

## 📸 Screenshots

<p align="center">
  <img src="assets/screen_win.png" width="800" alt="SecureVPN Windows Main Screen">
</p>
<p align="center">
  <img src="assets/screen.png" width="350" alt="SecureVPN Android Main Screen">
  <img src="assets/screen_v110.png" width="350" alt="SecureVPN Android Profiles Screen">
</p>

---

## 🚀 Key Features

- **11 Protocols Supported:**
  - **VLESS** (Reality, XHTTP, WebSocket, gRPC, HTTPUpgrade, Vision), **VMess**, **Trojan**, **Shadowsocks**
  - **Hysteria2** (Port Hopping, Salamander/Gecko Obfs), **TUIC v5**, **AnyTLS**, **WireGuard**
  - **OpenVPN 2.7** (`.ovpn` inline certs/keys, `openvpn://` links, directive sanitizer, Management Interface v3)
  - **OpenConnect / Cisco AnyConnect** (with Auth Group selector)
  - **IKEv2 / IPsec** (Windows native RAS & Linux strongSwan)
- **Dual Core Engine & Independent Updates:**
  - Bundled latest **`sing-box-lx`** and **`Xray-core`** (automatic Xray routing for XHTTP/SplitHTTP) with in-app SHA-256 verified updates for the app, cores, and Iran GEO rule-sets.
- **Precision Routing & Privacy:**
  - 3-layer **Iran Split Tunneling** (government, banking, payment, bourse, insurance domains + Iran CDN/IP rule-sets, while keeping foreign-hosted `.ir` domains on VPN).
  - **AdBlock, Tracker, Malware & Cryptominer Blocking** at DNS and routing layers.
  - **Dynamic Kill Switch** (Windows WFP kernel filter & Linux `nftables`/`iptables` with `systemd ExecStopPost` safety cleanup).
  - **VPN (TUN) & System Proxy Modes**, **Allow LAN**, **Per-App Split Tunneling**, **Proxy Chaining / WARP Relay**, **TLS Fragment**, **Smart Auto-Failover**, and **Windows Wi-Fi VPN Hotspot**.
- **Cross-Platform Encrypted Backups (`.svpn`):**
  - AES-256-GCM + PBKDF2-SHA256 encrypted backups compatible across Windows, Linux, and Android.

---

## 🐧 Linux Installation

Secure VPN provides native **`.deb`** (Debian 12+, Ubuntu 22.04/24.04+) and **`.rpm`** (RHEL 9, Rocky Linux 9, AlmaLinux 9, Fedora 40/41+) packages for both **`amd64` (`x86_64`)** and **`arm64` (`aarch64`)**:

- **`secure-vpn-cli` (Headless / VPS / Server Edition):** Static `musl` binaries with **zero GUI dependencies** (no GTK/WebKit/X11). Includes `secure-vpnd` (`systemd` service), scriptable `secure-vpn` CLI, interactive terminal dashboard (`ratatui` TUI), bundled `sing-box-lx`, `Xray-core`, and 18 Iran GEO `.srs` rule-sets.
- **`secure-vpn-desktop` (Desktop GUI Edition):** Full graphical desktop app (Tauri v2 + System Tray) built on top of `secure-vpn-cli`.

### 1. Quick One-Line Install (Recommended)

Automatically detects Debian vs RedHat, CPU architecture (`amd64`/`arm64`), and Desktop vs Headless environment, and verifies `SHA256SUMS.txt` before installing:

```bash
# Auto-detect (installs Desktop GUI if a graphical session is present, otherwise Headless CLI/TUI)
curl -fsSL https://raw.githubusercontent.com/morezaGeek/SecureVPN/main/scripts/install-linux.sh | sudo bash
```

Force a specific edition:

```bash
# Headless Server / VPS only (CLI + TUI + systemd daemon, zero GUI libraries)
curl -fsSL https://raw.githubusercontent.com/morezaGeek/SecureVPN/main/scripts/install-linux.sh | sudo bash -s -- --headless

# Desktop GUI + CLI + systemd daemon
curl -fsSL https://raw.githubusercontent.com/morezaGeek/SecureVPN/main/scripts/install-linux.sh | sudo bash -s -- --desktop
```

### 2. Manual Package Installation

Download the matching package for your distro and architecture from [Releases](https://github.com/morezaGeek/SecureVPN/releases/latest):

#### Debian / Ubuntu (`.deb`)
```bash
# Headless (replace amd64 with arm64 on ARM servers / Raspberry Pi)
sudo apt update
sudo apt install ./secure-vpn-cli_2.1.0_amd64.deb

# Optional: add Desktop GUI
sudo apt install ./secure-vpn-desktop_2.1.0_amd64.deb

# Optional protocol helpers (OpenVPN, OpenConnect, IKEv2, Kill Switch)
sudo apt install openvpn openconnect strongswan-swanctl nftables
```

#### RedHat / RHEL / Rocky / AlmaLinux / Fedora (`.rpm`)
```bash
# Headless (replace x86_64 with aarch64 on ARM servers)
sudo dnf install ./secure-vpn-cli-2.1.0-1.x86_64.rpm

# Optional: add Desktop GUI
sudo dnf install ./secure-vpn-desktop-2.1.0-1.x86_64.rpm

# Optional protocol helpers (on RHEL/Rocky/Alma, enable epel-release for openvpn/openconnect)
sudo dnf install openvpn openconnect strongswan nftables
```

### 3. Linux Quick Start (CLI, Interactive TUI & Self-Update)

```bash
# Launch interactive terminal UI (TUI dashboard)
secure-vpn

# Import a subscription URL
secure-vpn sub add "https://example.com/sub/..." --name "MySub"

# Or import a single share URI (vless://, hy2://, wg://, openvpn://, ...) or .ovpn file
secure-vpn import /path/to/profile.ovpn

# List profiles and connect / disconnect
secure-vpn profile list
secure-vpn connect
secure-vpn status
secure-vpn disconnect

# Configure routing & security options
secure-vpn config set bypass-iran true
secure-vpn config set block-ads true
secure-vpn config set kill-switch true

# Use System Proxy mode in your current shell
secure-vpn config set mode proxy
secure-vpn connect
eval $(secure-vpn proxy env)

# Encrypted .svpn backup (compatible with Windows & Android)
secure-vpn backup export ~/securevpn-backup.svpn --password "YourStrongPassword"
secure-vpn backup import ~/securevpn-backup.svpn --password "YourStrongPassword"

# In-app updates (SHA-256 verified .deb / .rpm, cores, and Iran GEO rules)
sudo secure-vpn update check
sudo secure-vpn update install
sudo secure-vpn core update
sudo secure-vpn rules update

# Manage the systemd background daemon
sudo systemctl status secure-vpn
```

---

## 🪟 Windows & 📱 Android Installation

- **Windows 10/11 (x64):** Download and run `SecureVPN-vX.Y.Z-Setup.exe` from [Releases](https://github.com/morezaGeek/SecureVPN/releases/latest). In-app updates install silently automatically.
- **Android & Android TV:** Download the latest APK from [SecureVPN-Android Releases](https://github.com/morezaGeek/SecureVPN-Android/releases/latest).

---

## 🛠 Tech Stack

- **Windows & Linux Desktop:** Tauri v2, Rust, React, TypeScript, Vite.
- **Linux Headless CLI / TUI / Daemon:** Pure Rust (`tokio`, `clap`, `ratatui`, `crossterm`), static `musl` binaries, `systemd`, `nftables`.
- **Android & Android TV:** Kotlin, Jetpack Compose, `libbox` + `Xray-core`.
- **Core Engines:** `sing-box-lx` (`1.14+`), `Xray-core` (`26+`), `OpenVPN` (`2.7+`), `OpenConnect`, `IKEv2`.
