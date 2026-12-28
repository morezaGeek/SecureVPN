#!/usr/bin/env bash
# End-to-End Linux verification script executed inside REAL Debian 12 and Rocky Linux 9 containers.
# Usage: bash scripts/test-linux-container.sh <deb|rpm> <path-to-cli-package>

set -euo pipefail

FMT="${1:?Usage: test-linux-container.sh <deb|rpm> <pkg_path>}"
PKG_PATH="${2:?Missing package path}"

echo "================================================================="
echo " Secure VPN v2.1.0 Linux E2E Suite (${FMT}) on $(cat /etc/os-release | grep PRETTY_NAME | cut -d= -f2)"
echo "================================================================="

# 1. Install package + system test dependencies
if [ "$FMT" = "deb" ]; then
    export DEBIAN_FRONTEND=noninteractive
    apt-get update -qq
    apt-get install -y -qq "$PKG_PATH" openvpn nftables iputils-ping openssl python3 ca-certificates iproute2 procps
else
    dnf install -y -q epel-release || true
    dnf install -y -q --nogpgcheck "$PKG_PATH" openvpn nftables iputils openssl python3 ca-certificates iproute procps-ng rpm-build
fi

echo "--- [1/8] Checking installed files, bundled cores, GEO rules & zero GUI deps ---"
test -x /usr/bin/secure-vpn
test -x /usr/bin/secure-vpnd
test -x /usr/lib/secure-vpn/sing-box
test -x /usr/lib/secure-vpn/xray
test -f /usr/lib/systemd/system/secure-vpn.service
test -f /usr/share/secure-vpn/rules/manifest.json
SRS_COUNT=$(ls -1 /usr/share/secure-vpn/rules/*.srs | wc -l)
echo "Bundled .srs rule files: ${SRS_COUNT}"
test "$SRS_COUNT" -eq 18

LDD_OUT="$(ldd /usr/bin/secure-vpn 2>&1 || true)"
echo "ldd /usr/bin/secure-vpn -> ${LDD_OUT}"
if echo "$LDD_OUT" | grep -Eqi 'gtk|webkit|libX11|wayland'; then
    echo "FAIL: Headless binary unexpectedly links GUI libraries!" >&2
    exit 1
fi

/usr/lib/secure-vpn/sing-box version
/usr/lib/secure-vpn/xray version

echo "--- [2/8] CLI Version, Changelog, Settings & System Proxy Env ---"
VER_OUT="$(secure-vpn version)"
echo "$VER_OUT"
echo "$VER_OUT" | grep -q "2.1.0"
secure-vpn changelog | grep -q "OpenVPN"
secure-vpn config set bypass-iran true
secure-vpn config set block-ads true
secure-vpn config set block-malware true
secure-vpn config set tls-fragment true
secure-vpn config set bypass-private true
secure-vpn proxy env | grep -q "http://127.0.0.1:2080"

echo "--- [3/8] Import VLESS + Validate real sing-box config with 18 Iran GEO rules ---"
secure-vpn import "vless://11111111-2222-3333-4444-555555555555@example.com:443?security=tls&sni=example.com&type=ws&path=/ws#E2E-VLESS"
secure-vpn profile list
secure-vpn profile validate "E2E-VLESS"

echo "--- [4/8] Encrypted .svpn Backup Roundtrip & Wrong-Password Rejection ---"
secure-vpn backup export /tmp/e2e-backup.svpn --password "ContainerPass!99"
if secure-vpn backup import /tmp/e2e-backup.svpn --password "WrongPass" 2>/dev/null; then
    echo "FAIL: Wrong password should have been rejected!" >&2
    exit 1
fi
secure-vpn backup import /tmp/e2e-backup.svpn --password "ContainerPass!99"
rm -f /tmp/e2e-backup.svpn

echo "--- [5/8] LIVE OpenVPN Loopback Tunnel + Auth + Sanitizer + Ping + >BYTECOUNT ---"
OVPN_DIR="/tmp/ovpn-e2e"
rm -rf "$OVPN_DIR" /tmp/PWNED
mkdir -p "$OVPN_DIR"

# Generate ephemeral CA, server cert, and client cert
openssl req -x509 -newkey rsa:2048 -nodes -days 1 -subj "/CN=SVPN-E2E-CA" \
    -keyout "$OVPN_DIR/ca.key" -out "$OVPN_DIR/ca.crt" 2>/dev/null

openssl req -newkey rsa:2048 -nodes -subj "/CN=svpn-server" \
    -keyout "$OVPN_DIR/server.key" -out "$OVPN_DIR/server.csr" 2>/dev/null
cat > "$OVPN_DIR/server.ext" <<'EOF'
basicConstraints=CA:FALSE
keyUsage=digitalSignature,keyEncipherment
extendedKeyUsage=serverAuth
EOF
openssl x509 -req -in "$OVPN_DIR/server.csr" -CA "$OVPN_DIR/ca.crt" -CAkey "$OVPN_DIR/ca.key" \
    -CAcreateserial -out "$OVPN_DIR/server.crt" -days 1 -extfile "$OVPN_DIR/server.ext" 2>/dev/null

openssl req -newkey rsa:2048 -nodes -subj "/CN=svpn-client" \
    -keyout "$OVPN_DIR/client.key" -out "$OVPN_DIR/client.csr" 2>/dev/null
cat > "$OVPN_DIR/client.ext" <<'EOF'
basicConstraints=CA:FALSE
keyUsage=digitalSignature
extendedKeyUsage=clientAuth
EOF
openssl x509 -req -in "$OVPN_DIR/client.csr" -CA "$OVPN_DIR/ca.crt" -CAkey "$OVPN_DIR/ca.key" \
    -CAcreateserial -out "$OVPN_DIR/client.crt" -days 1 -extfile "$OVPN_DIR/client.ext" 2>/dev/null

cat > "$OVPN_DIR/verify-user.sh" <<'EOF'
#!/bin/sh
[ "${username:-}" = "e2etest" ] && [ "${password:-}" = "S3cur3Ovpn!" ] && exit 0
exit 1
EOF
chmod +x "$OVPN_DIR/verify-user.sh"

# Start real OpenVPN server on loopback UDP 11940
openvpn \
    --local 127.0.0.1 --port 11940 --proto udp4 \
    --dev svpn-srv0 --dev-type tun --topology subnet \
    --server 10.88.0.0 255.255.255.0 \
    --ca "$OVPN_DIR/ca.crt" --cert "$OVPN_DIR/server.crt" --key "$OVPN_DIR/server.key" \
    --dh none --data-ciphers AES-256-GCM:CHACHA20-POLY1305 \
    --script-security 3 --auth-user-pass-verify "$OVPN_DIR/verify-user.sh" via-env \
    --verb 3 --log "$OVPN_DIR/server.log" --daemon
sleep 1

# Build client .ovpn with inline certs AND dangerous directives (must be stripped!)
cat > "$OVPN_DIR/client.ovpn" <<EOF
client
dev tun
proto udp4
remote 127.0.0.1 11940
resolv-retry infinite
nobind
persist-key
persist-tun
remote-cert-tls server
data-ciphers AES-256-GCM:CHACHA20-POLY1305
auth-user-pass
script-security 2
up /bin/touch /tmp/PWNED
<ca>
$(cat "$OVPN_DIR/ca.crt")
</ca>
<cert>
$(cat "$OVPN_DIR/client.crt")
</cert>
<key>
$(cat "$OVPN_DIR/client.key")
</key>
EOF

OVPN_B64="$(python3 -c 'import base64, urllib.parse, pathlib; print(urllib.parse.quote(base64.b64encode(pathlib.Path("/tmp/ovpn-e2e/client.ovpn").read_bytes()).decode()))')"
secure-vpn import "openvpn://e2etest:S3cur3Ovpn%21@127.0.0.1:11940/?ovpn=${OVPN_B64}#LoopbackOVPN"
secure-vpn profile validate "LoopbackOVPN"

# Disable bypass-private for the loopback subnet ping check so routes stay clean, start daemon
mkdir -p /run/secure-vpn /var/lib/secure-vpn
/usr/bin/secure-vpnd --socket /run/secure-vpn/daemon.sock --data-dir /var/lib/secure-vpn > /tmp/vpnd.log 2>&1 &
DAEMON_PID=$!
sleep 1

secure-vpn connect "LoopbackOVPN"
STATUS_JSON="$(secure-vpn status --json)"
echo "Connected status: $STATUS_JSON"
echo "$STATUS_JSON" | grep -q '"status": "connected"'
echo "$STATUS_JSON" | grep -q '10\.88\.0\.'

# Verify dangerous `up` script was stripped and NEVER executed!
if [ -e /tmp/PWNED ]; then
    echo "FAIL: OpenVPN sanitizer allowed 'up' directive execution!" >&2
    exit 1
fi

# Send real ICMP traffic across the live OpenVPN tunnel and verify >BYTECOUNT telemetry!
ping -c 3 -W 2 10.88.0.1
sleep 2
STATS_JSON="$(secure-vpn status --json)"
echo "Post-ping stats: $STATS_JSON"
python3 - <<'PY' "$STATS_JSON"
import json, sys
s = json.loads(sys.argv[1])
rx = s.get("stats", {}).get("totalDownloaded", 0)
tx = s.get("stats", {}).get("totalUploaded", 0)
print(f"Verified OpenVPN live bytecount: rx={rx} tx={tx}")
assert rx > 0 and tx > 0, f"Expected live OpenVPN bytecount > 0, got rx={rx} tx={tx}"
PY

secure-vpn disconnect
sleep 1
kill "$DAEMON_PID" 2>/dev/null || true
pkill -f "svpn-srv0" 2>/dev/null || true
if ip link show svpn-ovpn0 >/dev/null 2>&1; then
    echo "FAIL: svpn-ovpn0 interface was not torn down after disconnect!" >&2
    exit 1
fi
echo "OpenVPN loopback E2E PASSED!"

echo "--- [6/8] LIVE nftables Kill Switch Enable & Teardown ---"
secure-vpn killswitch on --allow-server 198.51.100.42
NFT_RULES="$(nft list table inet securevpn_killswitch)"
echo "$NFT_RULES"
echo "$NFT_RULES" | grep -q "policy drop"
echo "$NFT_RULES" | grep -q "198.51.100.42"
secure-vpn killswitch off
if nft list table inet securevpn_killswitch >/dev/null 2>&1; then
    echo "FAIL: Kill Switch nftables table survived teardown!" >&2
    exit 1
fi
# Also verify ExecStopPost --cleanup-only safety command
secure-vpn killswitch on --allow-server 198.51.100.42
/usr/bin/secure-vpnd --cleanup-only
if nft list table inet securevpn_killswitch >/dev/null 2>&1; then
    echo "FAIL: secure-vpnd --cleanup-only did not remove Kill Switch table!" >&2
    exit 1
fi
echo "nftables Kill Switch E2E PASSED!"

echo "--- [7/8] Interactive ratatui TUI PTY Smoke Test ---"
python3 - <<'PY'
import os, pty, select, subprocess, time
master, slave = pty.openpty()
env = os.environ.copy()
env["TERM"] = "xterm-256color"
p = subprocess.Popen(["/usr/bin/secure-vpn", "tui"], stdin=slave, stdout=slave, stderr=slave, env=env, close_fds=True)
os.close(slave)
time.sleep(0.6)
os.write(master, b"\t")
time.sleep(0.2)
os.write(master, b"q")
buf = b""
deadline = time.time() + 5.0
while time.time() < deadline:
    r, _, _ = select.select([master], [], [], 0.2)
    if r:
        try:
            chunk = os.read(master, 4096)
            if not chunk:
                break
            buf += chunk
        except OSError:
            break
    if p.poll() is not None:
        break
rc = p.wait(timeout=5)
os.close(master)
print(f"TUI captured {len(buf)} bytes, exit_code={rc}")
if rc != 0:
    print("TUI raw output:", buf.decode("utf-8", errors="replace"))
assert rc == 0, f"TUI exited non-zero: {rc}"
assert len(buf) > 50, "TUI produced no terminal frames"
PY
echo "TUI PTY smoke test PASSED!"

echo "--- [8/8] LIVE Mock Self-Update (.deb/.rpm) + SHA-256 Tamper Rejection ---"
UPD_DIR="/tmp/svpn-mock-upd"
rm -rf "$UPD_DIR"
mkdir -p "$UPD_DIR"
NEXT_VER="2.1.1"
ARCH_NOW="$(uname -m)"
if [ "$FMT" = "deb" ]; then
    DEB_ARCH="amd64"
    [ "$ARCH_NOW" = "aarch64" ] && DEB_ARCH="arm64"
    ASSET_NAME="secure-vpn-cli_${NEXT_VER}_${DEB_ARCH}.deb"
    dpkg-deb -R "$PKG_PATH" "$UPD_DIR/pkgroot"
    sed -i "s/^Version:.*/Version: ${NEXT_VER}/" "$UPD_DIR/pkgroot/DEBIAN/control"
    dpkg-deb -b "$UPD_DIR/pkgroot" "$UPD_DIR/$ASSET_NAME" >/dev/null
else
    RPM_ARCH="x86_64"
    [ "$ARCH_NOW" = "aarch64" ] && RPM_ARCH="aarch64"
    ASSET_NAME="secure-vpn-cli-${NEXT_VER}-1.${RPM_ARCH}.rpm"
    mkdir -p "$UPD_DIR/rpmbuild/"{BUILD,RPMS,SOURCES,SPECS,SRPMS}
    cat > "$UPD_DIR/rpmbuild/SPECS/secure-vpn-cli.spec" <<EOF
%global debug_package %{nil}
%global _enable_debug_package 0
Name:           secure-vpn-cli
Version:        ${NEXT_VER}
Release:        1
Summary:        Secure VPN CLI Mock Update Test
License:        MIT
BuildArch:      ${RPM_ARCH}

%description
Mock upgrade verification package for Secure VPN self-updater E2E test.

%install
mkdir -p %{buildroot}/usr/bin %{buildroot}/usr/lib/secure-vpn %{buildroot}/usr/share/secure-vpn/rules %{buildroot}/usr/lib/systemd/system
cp -a /usr/bin/secure-vpn %{buildroot}/usr/bin/
cp -a /usr/bin/secure-vpnd %{buildroot}/usr/bin/
cp -a /usr/lib/secure-vpn/* %{buildroot}/usr/lib/secure-vpn/
cp -a /usr/share/secure-vpn/rules/* %{buildroot}/usr/share/secure-vpn/rules/
cp -a /usr/lib/systemd/system/secure-vpn.service %{buildroot}/usr/lib/systemd/system/

%files
/usr/bin/secure-vpn
/usr/bin/secure-vpnd
/usr/lib/secure-vpn
/usr/share/secure-vpn/rules
/usr/lib/systemd/system/secure-vpn.service
EOF
    rpmbuild --define "_topdir $UPD_DIR/rpmbuild" -bb "$UPD_DIR/rpmbuild/SPECS/secure-vpn-cli.spec" >/dev/null
    cp "$UPD_DIR/rpmbuild/RPMS/${RPM_ARCH}/secure-vpn-cli-${NEXT_VER}-1.${RPM_ARCH}.rpm" "$UPD_DIR/$ASSET_NAME"
fi

REAL_SHA="$(sha256sum "$UPD_DIR/$ASSET_NAME" | awk '{print $1}')"
FILE_SIZE="$(stat -c%s "$UPD_DIR/$ASSET_NAME")"
BAD_SHA="0000000000000000000000000000000000000000000000000000000000000000"

# Start mock GitHub Releases HTTP server (mode file switches between tampered & valid SHA)
echo "$BAD_SHA" > "$UPD_DIR/active_sha.txt"
python3 - <<'PY' "$UPD_DIR" "$ASSET_NAME" "$NEXT_VER" "$FILE_SIZE" &
import http.server, json, pathlib, sys
upd_dir, asset_name, ver, size = pathlib.Path(sys.argv[1]), sys.argv[2], sys.argv[3], int(sys.argv[4])

class Handler(http.server.BaseHTTPRequestHandler):
    def log_message(self, *args): pass
    def do_GET(self):
        if self.path.startswith("/releases"):
            sha = (upd_dir / "active_sha.txt").read_text().strip()
            payload = [{
                "tag_name": f"v{ver}",
                "draft": False,
                "prerelease": False,
                "assets": [{
                    "name": asset_name,
                    "browser_download_url": f"http://127.0.0.1:18080/dl/{asset_name}",
                    "size": size,
                    "digest": f"sha256:{sha}",
                    "state": "uploaded"
                }]
            }]
            data = json.dumps(payload).encode()
            self.send_response(200)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(data)))
            self.end_headers()
            self.wfile.write(data)
        elif self.path == f"/dl/{asset_name}":
            data = (upd_dir / asset_name).read_bytes()
            self.send_response(200)
            self.send_header("Content-Length", str(len(data)))
            self.end_headers()
            self.wfile.write(data)
        else:
            self.send_response(404)
            self.end_headers()

http.server.HTTPServer(("127.0.0.1", 18080), Handler).serve_forever()
PY
MOCK_PID=$!
sleep 1

export SECUREVPN_UPDATE_API_BASE="http://127.0.0.1:18080"
# 8a. Must REJECT tampered SHA-256!
if secure-vpn update install 2>/tmp/tamper.err; then
    echo "FAIL: Updater accepted a tampered SHA-256 package!" >&2
    kill "$MOCK_PID" 2>/dev/null || true
    exit 1
fi
grep -qi "SHA-256" /tmp/tamper.err
echo "Tampered SHA-256 correctly rejected!"

# 8b. Now serve valid SHA-256 and verify silent in-place self-upgrade to 2.1.1!
echo "$REAL_SHA" > "$UPD_DIR/active_sha.txt"
secure-vpn update check | grep -q "$NEXT_VER"
secure-vpn update install
kill "$MOCK_PID" 2>/dev/null || true

if [ "$FMT" = "deb" ]; then
    INST_VER="$(dpkg-query -W -f='${Version}' secure-vpn-cli)"
else
    INST_VER="$(rpm -q --qf '%{VERSION}' secure-vpn-cli)"
fi
echo "Installed version after self-update: ${INST_VER}"
echo "$INST_VER" | grep -q "^${NEXT_VER}"

echo "================================================================="
echo " ALL 8 LINUX E2E CHECKS PASSED ON ${FMT^^}!"
echo "================================================================="
