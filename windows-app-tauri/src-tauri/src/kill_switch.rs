use std::net::{IpAddr, Ipv4Addr};
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct KillSwitchConfig {
    pub allow_lan: bool,
    pub allow_ikev2: bool,
    pub allowed_local_ipv4s: Vec<Ipv4Addr>,
    pub allowed_server_ips: Vec<IpAddr>,
    pub allowed_app_paths: Vec<PathBuf>,
}

#[cfg(windows)]
mod platform {
    use super::{private_ipv4_subnets, KillSwitchConfig};
    use std::ffi::OsStr;
    use std::net::{IpAddr, Ipv4Addr};
    use std::os::windows::ffi::OsStrExt;
    use std::path::PathBuf;
    use std::ptr::{null, null_mut};

    use windows_sys::core::{w, GUID};
    use windows_sys::Win32::Foundation::HANDLE;
    use windows_sys::Win32::NetworkManagement::WindowsFilteringPlatform::*;
    use windows_sys::Win32::System::Rpc::RPC_C_AUTHN_WINNT;

    // Dedicated sublayer GUID for SecureVPN dynamic Kill Switch filters.
    const KILLSWITCH_SUBLAYER_GUID: GUID = GUID::from_u128(0x7c8a53d2_41f9_4b8e_9c12_9b559b5a62fd);

    pub struct WfpKillSwitch(HANDLE);

    unsafe impl Send for WfpKillSwitch {}

impl WfpKillSwitch {
    /// Installs a kernel-enforced dynamic WFP Kill Switch (`FWPM_SESSION_FLAG_DYNAMIC`).
    /// Because the session is dynamic, Windows automatically removes every filter if the
    /// application terminates unexpectedly, guaranteeing the user's internet can never be bricked.
    pub fn install(cfg: &KillSwitchConfig) -> Result<Self, String> {
        let session = FWPM_SESSION0 {
            flags: FWPM_SESSION_FLAG_DYNAMIC,
            ..Default::default()
        };
        let mut handle = null_mut();
        check(unsafe { FwpmEngineOpen0(null(), RPC_C_AUTHN_WINNT, null(), &session, &mut handle) })?;

        let ks = Self(handle);

        // Register a dedicated sublayer inside this dynamic session
        let mut sublayer = FWPM_SUBLAYER0 {
            subLayerKey: KILLSWITCH_SUBLAYER_GUID,
            weight: 0x7FFF,
            ..Default::default()
        };
        sublayer.displayData.name = w!("SecureVPN Kill Switch Sublayer").cast_mut();
        sublayer.displayData.description = w!("Dynamic VPN Kill Switch filters").cast_mut();
        check(unsafe { FwpmSubLayerAdd0(ks.0, &sublayer, null_mut()) })?;

        // 1. Permit loopback on IPv4 & IPv6
        ks.add_loopback_permit(FWPM_LAYER_ALE_AUTH_CONNECT_V4)?;
        ks.add_loopback_permit(FWPM_LAYER_ALE_AUTH_CONNECT_V6)?;

        // 2. Permit DHCP (UDP 67/68) on IPv4
        ks.add_remote_port_permit(FWPM_LAYER_ALE_AUTH_CONNECT_V4, 67)?;
        ks.add_remote_port_permit(FWPM_LAYER_ALE_AUTH_CONNECT_V4, 68)?;

        // 2b. Permit IKEv2 handshake / NAT-T ports (UDP 500 & 4500) when using native IKEv2
        if cfg.allow_ikev2 {
            ks.add_remote_port_permit(FWPM_LAYER_ALE_AUTH_CONNECT_V4, 500)?;
            ks.add_remote_port_permit(FWPM_LAYER_ALE_AUTH_CONNECT_V4, 4500)?;
        }

        // 3. Permit TUN adapter source subnet (172.19.0.0/30), Windows Mobile Hotspot ICS subnet (192.168.137.0/24),
        // and any dynamic VPN adapter local IPs (e.g. IKEv2). Both are private non-internet local subnets.
        ks.add_local_ipv4_subnet_permit(Ipv4Addr::new(172, 19, 0, 0), 0xFFFF_FFFC)?;
        ks.add_local_ipv4_subnet_permit(Ipv4Addr::new(192, 168, 137, 0), 0xFFFF_FF00)?;
        ks.add_remote_ipv4_subnet_permit(Ipv4Addr::new(192, 168, 137, 0), 0xFFFF_FF00)?;
        for local_ip in &cfg.allowed_local_ipv4s {
            ks.add_local_ipv4_subnet_permit(*local_ip, 0xFFFF_FFFF)?;
        }

        // 4. Permit local LAN subnets when Bypass LAN or Allow LAN is enabled
        if cfg.allow_lan {
            for (net, mask) in private_ipv4_subnets() {
                ks.add_remote_ipv4_subnet_permit(net, mask)?;
            }
        }

        // 5. Permit explicit VPN server IPs (e.g. direct handshake to remote server)
        for ip in &cfg.allowed_server_ips {
            if let IpAddr::V4(v4) = *ip {
                ks.add_remote_ipv4_subnet_permit(v4, 0xFFFF_FFFF)?;
            }
        }

        // 6. Permit VPN core executables (sing-box.exe, xray.exe, openconnect.exe)
        for path in &cfg.allowed_app_paths {
            if path.is_file() {
                let _ = ks.add_app_permit(FWPM_LAYER_ALE_AUTH_CONNECT_V4, path);
                let _ = ks.add_app_permit(FWPM_LAYER_ALE_AUTH_CONNECT_V6, path);
            }
        }

        // 7. Catch-all BLOCK on V4 & V6 at lower weight inside the SecureVPN sublayer
        ks.add_block_all(FWPM_LAYER_ALE_AUTH_CONNECT_V4)?;
        ks.add_block_all(FWPM_LAYER_ALE_AUTH_CONNECT_V6)?;

        Ok(ks)
    }

    fn add_loopback_permit(&self, layer: GUID) -> Result<(), String> {
        let mut cond = FWPM_FILTER_CONDITION0 {
            fieldKey: FWPM_CONDITION_FLAGS,
            matchType: FWP_MATCH_FLAGS_ALL_SET,
            conditionValue: FWP_CONDITION_VALUE0 {
                r#type: FWP_UINT32,
                Anonymous: FWP_CONDITION_VALUE0_0 { uint32: FWP_CONDITION_FLAG_IS_LOOPBACK },
            },
        };
        let mut weight: u64 = 10;
        let mut filter = FWPM_FILTER0 {
            layerKey: layer,
            subLayerKey: KILLSWITCH_SUBLAYER_GUID,
            weight: FWP_VALUE0 {
                r#type: FWP_UINT64,
                Anonymous: FWP_VALUE0_0 { uint64: &mut weight },
            },
            numFilterConditions: 1,
            filterCondition: &mut cond,
            ..Default::default()
        };
        filter.displayData.name = w!("SecureVPN KS Permit Loopback").cast_mut();
        filter.action.r#type = FWP_ACTION_PERMIT;
        check(unsafe { FwpmFilterAdd0(self.0, &filter, null_mut(), null_mut()) })
    }

    fn add_remote_port_permit(&self, layer: GUID, port: u16) -> Result<(), String> {
        let mut cond = FWPM_FILTER_CONDITION0 {
            fieldKey: FWPM_CONDITION_IP_REMOTE_PORT,
            matchType: FWP_MATCH_EQUAL,
            conditionValue: FWP_CONDITION_VALUE0 {
                r#type: FWP_UINT16,
                Anonymous: FWP_CONDITION_VALUE0_0 { uint16: port },
            },
        };
        let mut weight: u64 = 10;
        let mut filter = FWPM_FILTER0 {
            layerKey: layer,
            subLayerKey: KILLSWITCH_SUBLAYER_GUID,
            weight: FWP_VALUE0 {
                r#type: FWP_UINT64,
                Anonymous: FWP_VALUE0_0 { uint64: &mut weight },
            },
            numFilterConditions: 1,
            filterCondition: &mut cond,
            ..Default::default()
        };
        filter.displayData.name = w!("SecureVPN KS Permit DHCP").cast_mut();
        filter.action.r#type = FWP_ACTION_PERMIT;
        check(unsafe { FwpmFilterAdd0(self.0, &filter, null_mut(), null_mut()) })
    }

    fn add_local_ipv4_subnet_permit(&self, net: Ipv4Addr, mask: u32) -> Result<(), String> {
        let mut addr_mask = FWP_V4_ADDR_AND_MASK {
            addr: u32::from(net),
            mask,
        };
        let mut cond = FWPM_FILTER_CONDITION0 {
            fieldKey: FWPM_CONDITION_IP_LOCAL_ADDRESS,
            matchType: FWP_MATCH_EQUAL,
            conditionValue: FWP_CONDITION_VALUE0 {
                r#type: FWP_V4_ADDR_MASK,
                Anonymous: FWP_CONDITION_VALUE0_0 { v4AddrMask: &mut addr_mask },
            },
        };
        let mut weight: u64 = 10;
        let mut filter = FWPM_FILTER0 {
            layerKey: FWPM_LAYER_ALE_AUTH_CONNECT_V4,
            subLayerKey: KILLSWITCH_SUBLAYER_GUID,
            weight: FWP_VALUE0 {
                r#type: FWP_UINT64,
                Anonymous: FWP_VALUE0_0 { uint64: &mut weight },
            },
            numFilterConditions: 1,
            filterCondition: &mut cond,
            ..Default::default()
        };
        filter.displayData.name = w!("SecureVPN KS Permit TUN").cast_mut();
        filter.action.r#type = FWP_ACTION_PERMIT;
        check(unsafe { FwpmFilterAdd0(self.0, &filter, null_mut(), null_mut()) })
    }

    fn add_remote_ipv4_subnet_permit(&self, net: Ipv4Addr, mask: u32) -> Result<(), String> {
        let mut addr_mask = FWP_V4_ADDR_AND_MASK {
            addr: u32::from(net),
            mask,
        };
        let mut cond = FWPM_FILTER_CONDITION0 {
            fieldKey: FWPM_CONDITION_IP_REMOTE_ADDRESS,
            matchType: FWP_MATCH_EQUAL,
            conditionValue: FWP_CONDITION_VALUE0 {
                r#type: FWP_V4_ADDR_MASK,
                Anonymous: FWP_CONDITION_VALUE0_0 { v4AddrMask: &mut addr_mask },
            },
        };
        let mut weight: u64 = 10;
        let mut filter = FWPM_FILTER0 {
            layerKey: FWPM_LAYER_ALE_AUTH_CONNECT_V4,
            subLayerKey: KILLSWITCH_SUBLAYER_GUID,
            weight: FWP_VALUE0 {
                r#type: FWP_UINT64,
                Anonymous: FWP_VALUE0_0 { uint64: &mut weight },
            },
            numFilterConditions: 1,
            filterCondition: &mut cond,
            ..Default::default()
        };
        filter.displayData.name = w!("SecureVPN KS Permit Remote").cast_mut();
        filter.action.r#type = FWP_ACTION_PERMIT;
        check(unsafe { FwpmFilterAdd0(self.0, &filter, null_mut(), null_mut()) })
    }

    fn add_app_permit(&self, layer: GUID, path: &PathBuf) -> Result<(), String> {
        let wide: Vec<u16> = OsStr::new(path.as_os_str())
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let mut app_id: *mut FWP_BYTE_BLOB = null_mut();
        check(unsafe { FwpmGetAppIdFromFileName0(wide.as_ptr(), &mut app_id) })?;
        if app_id.is_null() {
            return Err("FwpmGetAppIdFromFileName0 returned null".into());
        }
        let mut cond = FWPM_FILTER_CONDITION0 {
            fieldKey: FWPM_CONDITION_ALE_APP_ID,
            matchType: FWP_MATCH_EQUAL,
            conditionValue: FWP_CONDITION_VALUE0 {
                r#type: FWP_BYTE_BLOB_TYPE,
                Anonymous: FWP_CONDITION_VALUE0_0 { byteBlob: app_id },
            },
        };
        let mut weight: u64 = 12;
        let mut filter = FWPM_FILTER0 {
            layerKey: layer,
            subLayerKey: KILLSWITCH_SUBLAYER_GUID,
            weight: FWP_VALUE0 {
                r#type: FWP_UINT64,
                Anonymous: FWP_VALUE0_0 { uint64: &mut weight },
            },
            numFilterConditions: 1,
            filterCondition: &mut cond,
            ..Default::default()
        };
        filter.displayData.name = w!("SecureVPN KS Permit VPN Core").cast_mut();
        filter.action.r#type = FWP_ACTION_PERMIT;
        let res = check(unsafe { FwpmFilterAdd0(self.0, &filter, null_mut(), null_mut()) });
        unsafe { FwpmFreeMemory0(&mut app_id as *mut _ as *mut *mut core::ffi::c_void) };
        res
    }

    fn add_block_all(&self, layer: GUID) -> Result<(), String> {
        let mut weight: u64 = 1;
        let mut filter = FWPM_FILTER0 {
            layerKey: layer,
            subLayerKey: KILLSWITCH_SUBLAYER_GUID,
            weight: FWP_VALUE0 {
                r#type: FWP_UINT64,
                Anonymous: FWP_VALUE0_0 { uint64: &mut weight },
            },
            numFilterConditions: 0,
            filterCondition: null_mut(),
            ..Default::default()
        };
        filter.displayData.name = w!("SecureVPN KS Block Non-VPN").cast_mut();
        filter.action.r#type = FWP_ACTION_BLOCK;
        check(unsafe { FwpmFilterAdd0(self.0, &filter, null_mut(), null_mut()) })
    }
}

impl Drop for WfpKillSwitch {
    fn drop(&mut self) {
        let status = unsafe { FwpmEngineClose0(self.0) };
        if status != 0 {
            log::warn!("Could not close SecureVPN Kill Switch WFP session (0x{status:08x})");
        }
    }
}

fn check(status: u32) -> Result<(), String> {
    if status == 0 {
        Ok(())
    } else {
        Err(format!("Windows Filtering Platform Kill Switch error 0x{status:08x}"))
    }
}
} // mod platform (windows)

#[cfg(not(windows))]
mod platform {
    use super::KillSwitchConfig;

    pub struct WfpKillSwitch;

    impl WfpKillSwitch {
        pub fn install(cfg: &KillSwitchConfig) -> Result<Self, String> {
            let linux_cfg = securevpn_core::linux_net::LinuxKillSwitchConfig {
                allow_lan: cfg.allow_lan,
                allow_ipv6: false,
                allowed_server_ips: cfg.allowed_server_ips.clone(),
                tunnel_ifaces: vec!["svpn0".into(), "svpn-ovpn0".into(), "tun+".into()],
                allow_lan_port: None,
            };
            let _ = securevpn_core::linux_net::install_linux_killswitch(&linux_cfg)?;
            Ok(Self)
        }
    }

    impl Drop for WfpKillSwitch {
        fn drop(&mut self) {
            securevpn_core::linux_net::remove_linux_killswitch();
        }
    }
}

pub use platform::WfpKillSwitch;

pub fn private_ipv4_subnets() -> Vec<(Ipv4Addr, u32)> {
    vec![
        (Ipv4Addr::new(10, 0, 0, 0), 0xFF00_0000),      // 10.0.0.0/8
        (Ipv4Addr::new(172, 16, 0, 0), 0xFFF0_0000),    // 172.16.0.0/12
        (Ipv4Addr::new(192, 168, 0, 0), 0xFFFF_0000),   // 192.168.0.0/16
        (Ipv4Addr::new(169, 254, 0, 0), 0xFFFF_0000),   // 169.254.0.0/16
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn private_subnets_cover_rfc1918_and_link_local() {
        let subs = private_ipv4_subnets();
        assert_eq!(subs.len(), 4);
        assert_eq!(subs[0], (Ipv4Addr::new(10, 0, 0, 0), 0xFF00_0000));
        assert_eq!(subs[1], (Ipv4Addr::new(172, 16, 0, 0), 0xFFF0_0000));
        assert_eq!(subs[2], (Ipv4Addr::new(192, 168, 0, 0), 0xFFFF_0000));
        assert_eq!(subs[3], (Ipv4Addr::new(169, 254, 0, 0), 0xFFFF_0000));
    }
}
