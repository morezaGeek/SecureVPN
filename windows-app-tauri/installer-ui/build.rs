use std::env;
use std::fs;
use std::path::PathBuf;

fn encode_base64(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(((input.len() + 2) / 3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((triple >> 18) & 0x3F) as usize] as char);
        out.push(TABLE[((triple >> 12) & 0x3F) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((triple >> 6) & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(triple & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

fn read_app_version() -> String {
    let pkg_path = PathBuf::from("../package.json");
    println!("cargo:rerun-if-changed=../package.json");
    if let Ok(content) = fs::read_to_string(&pkg_path) {
        for line in content.lines() {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("\"version\"") {
                if let Some(colon) = rest.find(':') {
                    let val = rest[colon + 1..]
                        .trim()
                        .trim_end_matches(',')
                        .trim()
                        .trim_matches('"');
                    if !val.is_empty() {
                        return val.to_string();
                    }
                }
            }
        }
    }
    env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "2.0.63".to_string())
}

fn parse_version_u64(ver: &str) -> u64 {
    let parts: Vec<u64> = ver
        .split('.')
        .map(|s| s.parse::<u64>().unwrap_or(0))
        .collect();
    let major = parts.first().copied().unwrap_or(0);
    let minor = parts.get(1).copied().unwrap_or(0);
    let patch = parts.get(2).copied().unwrap_or(0);
    (major << 48) | (minor << 32) | (patch << 16)
}

fn main() {
    let version = read_app_version();
    println!("cargo:rustc-env=SECUREVPN_VERSION={version}");

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR missing"));
    let icon_png_path = PathBuf::from("../src-tauri/icons/128x128@2x.png");
    println!("cargo:rerun-if-changed=../src-tauri/icons/128x128@2x.png");
    let png_bytes = fs::read(&icon_png_path).expect("failed to read 128x128@2x.png");
    let data_uri = format!("data:image/png;base64,{}", encode_base64(&png_bytes));
    fs::write(out_dir.join("icon_data_uri.txt"), data_uri)
        .expect("failed to write icon_data_uri.txt");

    println!("cargo:rerun-if-changed=ui/index.html");
    println!("cargo:rerun-if-changed=../src-tauri/icons/icon.ico");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let is_release = env::var("PROFILE").as_deref() == Ok("release");
        // Use requireAdministrator in release binaries (shipped Setup EXE), and asInvoker in
        // debug/test builds so `cargo test` runs seamlessly without UAC prompts.
        let execution_level = if is_release {
            "requireAdministrator"
        } else {
            "asInvoker"
        };
        let manifest = format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <assemblyIdentity version="{version}.0" processorArchitecture="amd64" name="SecureVPN.Setup" type="win32"/>
  <description>Secure VPN Installer</description>
  <dependency>
    <dependentAssembly>
      <assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0" processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/>
    </dependentAssembly>
  </dependency>
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="{execution_level}" uiAccess="false"/>
      </requestedPrivileges>
    </security>
  </trustInfo>
  <application xmlns="urn:schemas-microsoft-com:asm.v3">
    <windowsSettings>
      <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2, PerMonitor</dpiAwareness>
    </windowsSettings>
  </application>
</assembly>"#
        );

        let ver_u64 = parse_version_u64(&version);
        let mut res = tauri_winres::WindowsResource::new();
        res.set_icon("../src-tauri/icons/icon.ico")
            .set_manifest(&manifest)
            .set("ProductName", "Secure VPN Setup")
            .set("FileDescription", "Secure VPN Installer")
            .set("CompanyName", "Secure VPN")
            .set("InternalName", "SecureVPN-Setup.exe")
            .set("OriginalFilename", &format!("SecureVPN-v{version}-Setup.exe"))
            .set("ProductVersion", &version)
            .set("FileVersion", &version)
            .set_version_info(tauri_winres::VersionInfo::PRODUCTVERSION, ver_u64)
            .set_version_info(tauri_winres::VersionInfo::FILEVERSION, ver_u64);
        res.compile().expect("failed to compile Windows resources");
    }
}
