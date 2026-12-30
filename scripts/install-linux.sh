#!/usr/bin/env bash
# Secure VPN Universal Linux Installer (Debian/Ubuntu .deb & RedHat/RHEL/Rocky/Alma/Fedora .rpm)
# Auto-detects distro, CPU architecture (amd64/arm64), and Desktop GUI vs Headless environment.
# Usage:
#   curl -fsSL https://raw.githubusercontent.com/morezaGeek/SecureVPN/main/scripts/install-linux.sh | sudo bash
#   curl -fsSL https://raw.githubusercontent.com/morezaGeek/SecureVPN/main/scripts/install-linux.sh | sudo bash -s -- --headless
#   curl -fsSL https://raw.githubusercontent.com/morezaGeek/SecureVPN/main/scripts/install-linux.sh | sudo bash -s -- --desktop

set -euo pipefail

REPO="morezaGeek/SecureVPN"
MODE="auto"
VERSION="${SECUREVPN_VERSION:-latest}"

for arg in "$@"; do
    case "$arg" in
        --headless|--cli) MODE="cli" ;;
        --desktop|--gui)  MODE="desktop" ;;
        --version=*)      VERSION="${arg#*=}" ;;
        -h|--help)
            echo "Secure VPN Linux Installer"
            echo "  --headless   Install CLI + TUI + systemd daemon only (zero GUI dependencies)"
            echo "  --desktop    Install both headless daemon/CLI and Desktop GUI"
            echo "  --version=X  Install a specific release tag (e.g. v2.1.0)"
            exit 0
            ;;
    esac
done

if [ "$(id -u)" -ne 0 ]; then
    echo "Please run with sudo: curl -fsSL ... | sudo bash" >&2
    exit 1
fi

# Detect distro package format
PKG_FMT=""
if command -v dpkg >/dev/null 2>&1 && command -v apt-get >/dev/null 2>&1; then
    PKG_FMT="deb"
elif command -v rpm >/dev/null 2>&1 && (command -v dnf >/dev/null 2>&1 || command -v yum >/dev/null 2>&1); then
    PKG_FMT="rpm"
else
    echo "Unsupported Linux distribution (expected Debian/Ubuntu apt or RedHat/Fedora dnf/rpm)." >&2
    exit 1
fi

# Detect architecture
RAW_ARCH="$(uname -m)"
case "$RAW_ARCH" in
    x86_64|amd64)
        DEB_ARCH="amd64"
        RPM_ARCH="x86_64"
        ;;
    aarch64|arm64)
        DEB_ARCH="arm64"
        RPM_ARCH="aarch64"
        ;;
    *)
        echo "Unsupported CPU architecture: $RAW_ARCH (supported: x86_64/amd64, aarch64/arm64)" >&2
        exit 1
        ;;
esac

# Detect GUI vs Headless when MODE=auto
if [ "$MODE" = "auto" ]; then
    if [ -n "${DISPLAY:-}" ] || [ -n "${WAYLAND_DISPLAY:-}" ] || [ -d /usr/share/xsessions ] || [ -d /usr/share/wayland-sessions ]; then
        MODE="desktop"
    else
        MODE="cli"
    fi
fi

# Resolve latest release version tag containing Linux packages (gracefully skips Windows-only hotfixes)
if [ "$VERSION" = "latest" ]; then
    TAG="$(curl -fsSL -H 'Accept: application/vnd.github+json' "https://api.github.com/repos/${REPO}/releases?per_page=20" \
        | awk '
            /"tag_name":/ { gsub(/.*"tag_name": *"/, ""); gsub(/".*/, ""); tag=$0 }
            /"name": *"secure-vpn-cli_/ { if (tag != "") { print tag; exit } }
        ')"
    if [ -z "$TAG" ]; then
        TAG="$(curl -fsSL -H 'Accept: application/vnd.github+json' "https://api.github.com/repos/${REPO}/releases/latest" \
            | grep -m1 '"tag_name"' | sed -E 's/.*"tag_name": *"([^"]+)".*/\1/')"
    fi
else
    TAG="$VERSION"
fi
VER="${TAG#v}"

echo "=== Installing Secure VPN v${VER} (${PKG_FMT}, ${RAW_ARCH}, mode=${MODE}) ==="

TMP_DIR="$(mktemp -d /tmp/securevpn-install.XXXXXX)"
trap 'rm -rf "$TMP_DIR"' EXIT

SUMS_URL="https://github.com/${REPO}/releases/download/${TAG}/SHA256SUMS.txt"
curl -fsSL "$SUMS_URL" -o "$TMP_DIR/SHA256SUMS.txt"

download_and_verify() {
    local asset="$1"
    local url="https://github.com/${REPO}/releases/download/${TAG}/${asset}"
    echo "Downloading ${asset}..."
    curl -fsSL "$url" -o "$TMP_DIR/$asset"
    if grep -q "  ${asset}$" "$TMP_DIR/SHA256SUMS.txt"; then
        (cd "$TMP_DIR" && grep "  ${asset}$" SHA256SUMS.txt | sha256sum -c -)
    else
        echo "ERROR: SHA-256 entry missing for ${asset} in SHA256SUMS.txt" >&2
        exit 1
    fi
}

if [ "$PKG_FMT" = "deb" ]; then
    CLI_PKG="secure-vpn-cli_${VER}_${DEB_ARCH}.deb"
    download_and_verify "$CLI_PKG"
    apt-get update -qq
    DEBIAN_FRONTEND=noninteractive apt-get install -y "$TMP_DIR/$CLI_PKG"
    if [ "$MODE" = "desktop" ]; then
        DESK_PKG="secure-vpn-desktop_${VER}_${DEB_ARCH}.deb"
        download_and_verify "$DESK_PKG"
        DEBIAN_FRONTEND=noninteractive apt-get install -y "$TMP_DIR/$DESK_PKG"
    fi
else
    CLI_PKG="secure-vpn-cli-${VER}-1.${RPM_ARCH}.rpm"
    download_and_verify "$CLI_PKG"
    PKG_MGR="$(command -v dnf || command -v yum)"
    "$PKG_MGR" install -y --nogpgcheck "$TMP_DIR/$CLI_PKG"
    if [ "$MODE" = "desktop" ]; then
        DESK_PKG="secure-vpn-desktop-${VER}-1.${RPM_ARCH}.rpm"
        download_and_verify "$DESK_PKG"
        "$PKG_MGR" install -y --nogpgcheck "$TMP_DIR/$DESK_PKG"
    fi
fi

echo ""
echo "Secure VPN v${VER} installed successfully!"
echo "  • Headless interactive TUI : secure-vpn"
echo "  • CLI quick start          : secure-vpn sub add <URL> && secure-vpn connect"
echo "  • OpenVPN import           : secure-vpn import /path/to/profile.ovpn && secure-vpn connect"
echo "  • Check updates anytime    : sudo secure-vpn update check && sudo secure-vpn update install"
if [ "$MODE" = "desktop" ]; then
    echo "  • Desktop GUI              : launch 'Secure VPN' from your Applications menu"
fi
