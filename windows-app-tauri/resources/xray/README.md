# Bundled Windows Xray-core

Pinned official client core: **XTLS/Xray-core v26.11.9**, Windows amd64 (`Xray-windows-64.zip`).

- Release/source: https://github.com/XTLS/Xray-core/releases/tag/v26.11.9
- Official ZIP SHA256: `1262522266337b824f07beb8e1375786b437683b3890105469088f8e17e0a69d`
- Bundled `xray.exe` SHA256: `1ca7a2cf61ba2c5d20b21a80d405b57933939751081cb289f07bd8ddf7cc3185`

Only `xray.exe` and its MPL-2.0 `LICENSE` are bundled; routing, bypass rules, DNS, and Windows TUN (`WinTun`) are handled by `sing-box.exe`, so `geoip.dat` / `geosite.dat` are not required.
