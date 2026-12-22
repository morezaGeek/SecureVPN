# Bundled Windows Xray-core

Pinned official client core: **XTLS/Xray-core v26.12.22**, Windows amd64 (`Xray-windows-64.zip`).

- Release/source: https://github.com/XTLS/Xray-core/releases/tag/v26.12.22
- Bundled `xray.exe` SHA256: `ae822a90c80378365c4656b6606b3f226d36aa7cd4c1255c37fb8f031fcab3eb`

Only `xray.exe` and its MPL-2.0 `LICENSE` are bundled; routing, bypass rules, DNS, and Windows TUN (`WinTun`) are handled by `sing-box.exe`, so `geoip.dat` / `geosite.dat` are not required.
