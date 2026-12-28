//! Windows core-process lifecycle management:
//! 1. Assigns every spawned `sing-box.exe`, `xray.exe`, and `openconnect.exe` to a Windows
//!    Job Object configured with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`, so the OS kernel
//!    automatically terminates child cores if `secure-vpn.exe` is ever killed by an installer,
//!    Task Manager, or crash.
//! 2. Cleans up orphaned Secure VPN `sing-box.exe` / `xray.exe` processes left behind by older
//!    app versions or abnormal shutdowns, without touching unrelated third-party binaries
//!    (such as v2rayN or Clash).
//! 3. Provides clean `ShellExecuteW` + foreground focus helpers for launching the NSIS updater.

use std::sync::{Mutex, OnceLock};

static BATCH_TEST_PIDS: OnceLock<Mutex<Vec<u32>>> = OnceLock::new();

fn batch_pids() -> &'static Mutex<Vec<u32>> {
    BATCH_TEST_PIDS.get_or_init(|| Mutex::new(Vec::new()))
}

pub struct BatchTestPidGuard {
    pid: u32,
}

impl BatchTestPidGuard {
    pub fn register(pid: u32) -> Self {
        if pid > 0 {
            if let Ok(mut list) = batch_pids().lock() {
                if !list.contains(&pid) {
                    list.push(pid);
                }
            }
            assign_pid_to_core_job(pid);
        }
        Self { pid }
    }
}

impl Drop for BatchTestPidGuard {
    fn drop(&mut self) {
        if self.pid > 0 {
            if let Ok(mut list) = batch_pids().lock() {
                list.retain(|&p| p != self.pid);
            }
        }
    }
}

pub fn snapshot_batch_test_pids() -> Vec<u32> {
    batch_pids().lock().map(|l| l.clone()).unwrap_or_default()
}

pub fn is_securevpn_core_path(image_path: &str, exe_dir_hint: Option<&str>) -> bool {
    let norm = image_path.trim().replace('\\', "/").to_ascii_lowercase();
    if !(norm.ends_with("/sing-box.exe") || norm.ends_with("/xray.exe") || norm.ends_with("/openvpn.exe")) {
        return false;
    }
    if let Some(dir) = exe_dir_hint {
        let dir_norm = dir.trim().replace('\\', "/").to_ascii_lowercase();
        if !dir_norm.is_empty() && norm.starts_with(&dir_norm) {
            return true;
        }
    }
    norm.contains("/secure vpn/")
        || norm.contains("/com.securevpn.windows/")
        || norm.contains("/securevpn/")
        || norm.contains("/windows-app-tauri/resources/")
}

#[cfg(windows)]
mod win {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;
    use std::ptr::{null, null_mut};
    use std::sync::OnceLock;

    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    };
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
        SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    };
    use windows_sys::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, TerminateProcess, WaitForSingleObject,
        PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SET_QUOTA, PROCESS_TERMINATE,
    };
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        AllowSetForegroundWindow, FindWindowW, SetForegroundWindow, ShowWindow, ASFW_ANY,
        SW_HIDE, SW_RESTORE, SW_SHOWNORMAL,
    };

    struct JobHandle(HANDLE);
    unsafe impl Send for JobHandle {}
    unsafe impl Sync for JobHandle {}

    static CORE_JOB: OnceLock<Option<JobHandle>> = OnceLock::new();

    fn core_job_handle() -> Option<HANDLE> {
        CORE_JOB
            .get_or_init(|| unsafe {
                let job = CreateJobObjectW(null(), null());
                if job.is_null() || job == INVALID_HANDLE_VALUE {
                    return None;
                }
                let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
                info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
                let ok = SetInformationJobObject(
                    job,
                    JobObjectExtendedLimitInformation,
                    (&raw const info).cast(),
                    std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                );
                if ok == 0 {
                    CloseHandle(job);
                    return None;
                }
                Some(JobHandle(job))
            })
            .as_ref()
            .map(|h| h.0)
    }

    pub fn assign_pid_to_core_job(pid: u32) {
        if pid == 0 {
            return;
        }
        let Some(job) = core_job_handle() else {
            return;
        };
        unsafe {
            let proc_handle = OpenProcess(PROCESS_SET_QUOTA | PROCESS_TERMINATE, 0, pid);
            if !proc_handle.is_null() {
                let _ = AssignProcessToJobObject(job, proc_handle);
                CloseHandle(proc_handle);
            }
        }
    }

    fn utf16_null(s: &OsStr) -> Vec<u16> {
        s.encode_wide().chain(std::iter::once(0)).collect()
    }

    fn exe_name_from_wide(buf: &[u16]) -> String {
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        String::from_utf16_lossy(&buf[..len])
    }

    pub fn cleanup_orphaned_core_processes(exclude_pids: &[u32]) -> usize {
        let exe_dir_hint = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_string_lossy().into_owned()));

        let mut killed = 0usize;
        unsafe {
            let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
            if snapshot.is_null() || snapshot == INVALID_HANDLE_VALUE {
                return 0;
            }
            let mut entry: PROCESSENTRY32W = std::mem::zeroed();
            entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;

            if Process32FirstW(snapshot, &mut entry) != 0 {
                loop {
                    let pid = entry.th32ProcessID;
                    if pid > 0 && !exclude_pids.contains(&pid) {
                        let name = exe_name_from_wide(&entry.szExeFile).to_ascii_lowercase();
                        if name == "sing-box.exe" || name == "xray.exe" || name == "openvpn.exe" {
                            let handle = OpenProcess(
                                PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_TERMINATE,
                                0,
                                pid,
                            );
                            if !handle.is_null() {
                                let mut path_buf = vec![0u16; 1024];
                                let mut size = path_buf.len() as u32;
                                let queried = QueryFullProcessImageNameW(
                                    handle,
                                    0,
                                    path_buf.as_mut_ptr(),
                                    &mut size,
                                );
                                if queried != 0 {
                                    let image_path =
                                        String::from_utf16_lossy(&path_buf[..size as usize]);
                                    if super::is_securevpn_core_path(
                                        &image_path,
                                        exe_dir_hint.as_deref(),
                                    ) {
                                        if TerminateProcess(handle, 1) != 0 {
                                            // Wait until Windows kernel closes file handles (e.g. cache.db)
                                            // and releases WinTun/ports before returning.
                                            let _ = WaitForSingleObject(handle, 3000);
                                            killed += 1;
                                        }
                                    }
                                }
                                CloseHandle(handle);
                            }
                        }
                    }
                    if Process32NextW(snapshot, &mut entry) == 0 {
                        break;
                    }
                }
            }
            CloseHandle(snapshot);
        }
        killed
    }

    /// Removes legacy `cache.db` left in the install directory by versions <= 2.0.57.
    pub fn cleanup_legacy_install_dir_cache_db() {
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                let legacy = dir.join("cache.db");
                if legacy.exists() {
                    let _ = std::fs::remove_file(&legacy);
                }
            }
        }
    }

    pub fn bring_setup_window_to_front() -> bool {
        let title = utf16_null(OsStr::new("Secure VPN Setup"));
        unsafe {
            let hwnd = FindWindowW(null(), title.as_ptr());
            if hwnd.is_null() {
                return false;
            }
            let _ = ShowWindow(hwnd, SW_RESTORE);
            let _ = SetForegroundWindow(hwnd);
            true
        }
    }

    pub fn launch_windows_installer(installer: &Path, args: &str, silent: bool) -> Result<(), String> {
        let verb = utf16_null(OsStr::new("open"));
        let file = utf16_null(installer.as_os_str());
        let params = utf16_null(OsStr::new(args));
        let dir_wide = installer.parent().map(|p| utf16_null(p.as_os_str()));
        let dir_ptr = dir_wide.as_ref().map_or(null(), |v| v.as_ptr());

        unsafe {
            if !silent {
                let _ = AllowSetForegroundWindow(ASFW_ANY);
            }
            let result = ShellExecuteW(
                null_mut(),
                verb.as_ptr(),
                file.as_ptr(),
                params.as_ptr(),
                dir_ptr,
                if silent { SW_HIDE } else { SW_SHOWNORMAL },
            ) as isize;
            if result <= 32 {
                return Err(match result {
                    5 | 1223 => "Installer launch was cancelled or blocked by Windows (UAC).".into(),
                    _ => format!("Could not start the installer (ShellExecute code {result})"),
                });
            }
        }
        Ok(())
    }
}

#[cfg(not(windows))]
mod win {
    use std::path::Path;

    pub fn assign_pid_to_core_job(_pid: u32) {}
    pub fn cleanup_orphaned_core_processes(_exclude_pids: &[u32]) -> usize { 0 }
    pub fn cleanup_legacy_install_dir_cache_db() {}
    pub fn bring_setup_window_to_front() -> bool { false }
    pub fn launch_windows_installer(installer: &Path, args: &str, _silent: bool) -> Result<(), String> {
        std::process::Command::new(installer)
            .args(args.split_whitespace())
            .spawn()
            .map(|_| ())
            .map_err(|e| format!("Could not start the installer: {e}"))
    }
}

pub use win::{
    assign_pid_to_core_job, bring_setup_window_to_front, cleanup_legacy_install_dir_cache_db,
    cleanup_orphaned_core_processes, launch_windows_installer,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifies_only_securevpn_core_paths() {
        assert!(is_securevpn_core_path(
            r"C:\Program Files\Secure VPN\_up_\resources\singbox\sing-box.exe",
            None
        ));
        assert!(is_securevpn_core_path(
            r"C:\Users\Alice\AppData\Local\com.securevpn.windows\cores\singbox\sing-box.exe",
            None
        ));
        assert!(is_securevpn_core_path(
            r"C:\Users\Alice\AppData\Local\com.securevpn.windows\cores\xray\xray.exe",
            None
        ));
        assert!(is_securevpn_core_path(
            r"D:\CustomDir\resources\singbox\sing-box.exe",
            Some(r"D:\CustomDir")
        ));
        assert!(!is_securevpn_core_path(
            r"C:\Tools\v2rayN\bin\sing_box\sing-box.exe",
            Some(r"C:\Program Files\Secure VPN")
        ));
        assert!(!is_securevpn_core_path(
            r"D:\ClashVerge\xray.exe",
            Some(r"C:\Program Files\Secure VPN")
        ));
        assert!(!is_securevpn_core_path(
            r"C:\Program Files\Secure VPN\secure-vpn.exe",
            Some(r"C:\Program Files\Secure VPN")
        ));
    }
}
