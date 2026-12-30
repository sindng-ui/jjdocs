use crate::scanner::models::{DriveInfo, PagefileEntry, SystemHardwareProfile};

#[cfg(windows)]
fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(windows)]
pub fn get_drive_info(root: &str) -> Option<DriveInfo> {
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;

    let normalized = if root.ends_with('\\') {
        root.to_string()
    } else {
        format!("{}\\", root)
    };
    let wide = to_wide_null(&normalized);
    let mut free_avail: u64 = 0;
    let mut total_bytes: u64 = 0;
    let mut total_free: u64 = 0;

    let ok = unsafe {
        GetDiskFreeSpaceExW(
            wide.as_ptr(),
            &mut free_avail,
            &mut total_bytes,
            &mut total_free,
        )
    };
    if ok == 0 || total_bytes == 0 {
        return None;
    }

    let letter = normalized.chars().next()?.to_ascii_uppercase().to_string();
    Some(DriveInfo {
        drive: format!("{}:", letter),
        total_bytes,
        free_bytes: total_free,
        used_bytes: total_bytes.saturating_sub(total_free),
    })
}

#[cfg(not(windows))]
pub fn get_drive_info(_root: &str) -> Option<DriveInfo> {
    None
}

#[cfg(windows)]
pub fn get_all_fixed_drives() -> Vec<DriveInfo> {
    use windows_sys::Win32::Storage::FileSystem::{GetDriveTypeW, GetLogicalDrives};
    const DRIVE_FIXED: u32 = 3;

    let mask = unsafe { GetLogicalDrives() };
    let mut drives = Vec::new();
    for i in 0..26u32 {
        if (mask & (1 << i)) != 0 {
            let letter = (b'A' + i as u8) as char;
            let root = format!("{}:\\", letter);
            let wide = to_wide_null(&root);
            let dtype = unsafe { GetDriveTypeW(wide.as_ptr()) };
            if dtype == DRIVE_FIXED {
                if let Some(info) = get_drive_info(&root) {
                    drives.push(info);
                }
            }
        }
    }
    drives
}

#[cfg(not(windows))]
pub fn get_all_fixed_drives() -> Vec<DriveInfo> {
    Vec::new()
}

#[cfg(windows)]
pub fn get_total_ram_bytes() -> u64 {
    use std::mem::{size_of, zeroed};
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

    unsafe {
        let mut status: MEMORYSTATUSEX = zeroed();
        status.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
        if GlobalMemoryStatusEx(&mut status) != 0 {
            status.ullTotalPhys
        } else {
            0
        }
    }
}

#[cfg(not(windows))]
pub fn get_total_ram_bytes() -> u64 {
    0
}

#[cfg(windows)]
pub fn get_available_ram_bytes() -> u64 {
    use std::mem::{size_of, zeroed};
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

    unsafe {
        let mut status: MEMORYSTATUSEX = zeroed();
        status.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
        if GlobalMemoryStatusEx(&mut status) != 0 {
            status.ullAvailPhys
        } else {
            0
        }
    }
}

#[cfg(not(windows))]
pub fn get_available_ram_bytes() -> u64 {
    0
}

#[cfg(windows)]
fn read_reg_string(root: windows_sys::Win32::System::Registry::HKEY, subkey: &str, value: &str) -> Option<String> {
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, KEY_READ, REG_EXPAND_SZ, REG_SZ,
    };

    let sub_w = to_wide_null(subkey);
    let val_w = to_wide_null(value);
    let mut hkey: HKEY = std::ptr::null_mut();

    unsafe {
        if RegOpenKeyExW(root, sub_w.as_ptr(), 0, KEY_READ, &mut hkey) != 0 {
            return None;
        }
        let mut reg_type: u32 = 0;
        let mut byte_len: u32 = 0;
        let status = RegQueryValueExW(
            hkey,
            val_w.as_ptr(),
            std::ptr::null_mut(),
            &mut reg_type,
            std::ptr::null_mut(),
            &mut byte_len,
        );
        if status != 0 || byte_len == 0 || (reg_type != REG_SZ && reg_type != REG_EXPAND_SZ) {
            RegCloseKey(hkey);
            return None;
        }
        let mut buf: Vec<u16> = vec![0u16; (byte_len as usize / 2) + 1];
        let status2 = RegQueryValueExW(
            hkey,
            val_w.as_ptr(),
            std::ptr::null_mut(),
            &mut reg_type,
            buf.as_mut_ptr() as *mut u8,
            &mut byte_len,
        );
        RegCloseKey(hkey);
        if status2 != 0 {
            return None;
        }
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        Some(String::from_utf16_lossy(&buf[..len]).trim().to_string())
    }
}

#[cfg(windows)]
pub fn get_cpu_name() -> String {
    use windows_sys::Win32::System::Registry::HKEY_LOCAL_MACHINE;
    read_reg_string(
        HKEY_LOCAL_MACHINE,
        r"HARDWARE\DESCRIPTION\System\CentralProcessor\0",
        "ProcessorNameString",
    )
    .unwrap_or_else(|| "Unknown CPU".to_string())
}

#[cfg(not(windows))]
pub fn get_cpu_name() -> String {
    "Unknown CPU".to_string()
}

#[cfg(windows)]
pub fn get_gpu_names() -> Vec<String> {
    use windows_sys::Win32::System::Registry::HKEY_LOCAL_MACHINE;
    let mut gpus = Vec::new();
    for i in 0..10 {
        let key = format!(
            r"SYSTEM\CurrentControlSet\Control\Class\{{4d36e968-e325-11ce-bfc1-08002be10318}}\{:04}",
            i
        );
        if let Some(desc) = read_reg_string(HKEY_LOCAL_MACHINE, &key, "DriverDesc") {
            if !desc.is_empty() && !gpus.contains(&desc) {
                gpus.push(desc);
            }
        }
    }
    gpus
}

#[cfg(not(windows))]
pub fn get_gpu_names() -> Vec<String> {
    Vec::new()
}

/// Reads exact `pagefile.sys` sizes across fixed drives using `FindFirstFileW`
/// so locked system files are measured without triggering ERROR_SHARING_VIOLATION.
#[cfg(windows)]
pub fn get_pagefile_entries() -> Vec<PagefileEntry> {
    use std::mem::zeroed;
    use windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE;
    use windows_sys::Win32::Storage::FileSystem::{FindClose, FindFirstFileW, WIN32_FIND_DATAW};

    let drives = get_all_fixed_drives();
    let mut entries = Vec::new();
    for d in drives {
        let path = format!("{}\\pagefile.sys", d.drive);
        let wide = to_wide_null(&path);
        unsafe {
            let mut data: WIN32_FIND_DATAW = zeroed();
            let handle = FindFirstFileW(wide.as_ptr(), &mut data);
            if handle != INVALID_HANDLE_VALUE {
                FindClose(handle);
                let size = ((data.nFileSizeHigh as u64) << 32) | (data.nFileSizeLow as u64);
                if size > 0 {
                    entries.push(PagefileEntry {
                        drive: d.drive,
                        path,
                        size_bytes: size,
                    });
                }
            }
        }
    }
    entries
}

#[cfg(not(windows))]
pub fn get_pagefile_entries() -> Vec<PagefileEntry> {
    Vec::new()
}

#[cfg(windows)]
pub fn get_running_processes() -> Vec<String> {
    use std::mem::{size_of, zeroed};
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    };

    let mut names = Vec::new();
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE_VALUE {
            return names;
        }
        let mut entry: PROCESSENTRY32W = zeroed();
        entry.dwSize = size_of::<PROCESSENTRY32W>() as u32;
        if Process32FirstW(snap, &mut entry) != 0 {
            loop {
                let len = entry
                    .szExeFile
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(entry.szExeFile.len());
                let name = String::from_utf16_lossy(&entry.szExeFile[..len]);
                if !name.is_empty() {
                    names.push(name);
                }
                if Process32NextW(snap, &mut entry) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snap);
    }
    names.sort();
    names.dedup();
    names
}

#[cfg(not(windows))]
pub fn get_running_processes() -> Vec<String> {
    Vec::new()
}

#[cfg(windows)]
pub fn find_services_referencing(needle: &str) -> Vec<String> {
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegEnumKeyExW, RegOpenKeyExW, HKEY, HKEY_LOCAL_MACHINE, KEY_READ,
    };

    let needle_low = needle.to_ascii_lowercase();
    let sub_w = to_wide_null(r"SYSTEM\CurrentControlSet\Services");
    let mut hkey: HKEY = std::ptr::null_mut();
    let mut matched = Vec::new();

    unsafe {
        if RegOpenKeyExW(HKEY_LOCAL_MACHINE, sub_w.as_ptr(), 0, KEY_READ, &mut hkey) != 0 {
            return matched;
        }
        let mut idx: u32 = 0;
        let mut name_buf = [0u16; 256];
        loop {
            let mut name_len: u32 = name_buf.len() as u32;
            let status = RegEnumKeyExW(
                hkey,
                idx,
                name_buf.as_mut_ptr(),
                &mut name_len,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            );
            if status != 0 {
                break;
            }
            idx += 1;
            let svc_name = String::from_utf16_lossy(&name_buf[..name_len as usize]);
            let svc_key = format!(r"SYSTEM\CurrentControlSet\Services\{}", svc_name);
            if let Some(img) = read_reg_string(HKEY_LOCAL_MACHINE, &svc_key, "ImagePath") {
                if img.to_ascii_lowercase().contains(&needle_low) {
                    matched.push(svc_name);
                }
            }
        }
        RegCloseKey(hkey);
    }
    matched
}

#[cfg(not(windows))]
pub fn find_services_referencing(_needle: &str) -> Vec<String> {
    Vec::new()
}

#[cfg(windows)]
pub fn read_hkcu_env_var(name: &str) -> Option<String> {
    use windows_sys::Win32::System::Registry::HKEY_CURRENT_USER;
    read_reg_string(HKEY_CURRENT_USER, "Environment", name)
}

#[cfg(not(windows))]
pub fn read_hkcu_env_var(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

#[cfg(windows)]
pub fn set_hkcu_env_var(name: &str, value: &str) -> Result<(), String> {
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER, KEY_SET_VALUE, REG_SZ,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SendMessageTimeoutW, HWND_BROADCAST, SMTO_ABORTIFHUNG, WM_SETTINGCHANGE,
    };

    let sub_w = to_wide_null("Environment");
    let name_w = to_wide_null(name);
    let val_w = to_wide_null(value);
    let mut hkey: HKEY = std::ptr::null_mut();

    unsafe {
        let open = RegOpenKeyExW(
            HKEY_CURRENT_USER,
            sub_w.as_ptr(),
            0,
            KEY_SET_VALUE,
            &mut hkey,
        );
        if open != 0 {
            return Err(format!("Failed to open HKCU\\Environment (code: {})", open));
        }
        let byte_len = (val_w.len() * 2) as u32;
        let set = RegSetValueExW(
            hkey,
            name_w.as_ptr(),
            0,
            REG_SZ,
            val_w.as_ptr() as *const u8,
            byte_len,
        );
        RegCloseKey(hkey);
        if set != 0 {
            return Err(format!("Failed to write env var {} (code: {})", name, set));
        }

        let env_w = to_wide_null("Environment");
        let mut _result: usize = 0;
        SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_SETTINGCHANGE,
            0,
            env_w.as_ptr() as isize,
            SMTO_ABORTIFHUNG,
            3000,
            &mut _result,
        );
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn set_hkcu_env_var(_name: &str, _value: &str) -> Result<(), String> {
    Err("Environment variable relocation is only supported on Windows".into())
}

#[cfg(windows)]
pub fn delete_hkcu_env_var(name: &str) -> Result<(), String> {
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegDeleteValueW, RegOpenKeyExW, HKEY, HKEY_CURRENT_USER, KEY_SET_VALUE,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SendMessageTimeoutW, HWND_BROADCAST, SMTO_ABORTIFHUNG, WM_SETTINGCHANGE,
    };

    let sub_w = to_wide_null("Environment");
    let name_w = to_wide_null(name);
    let mut hkey: HKEY = std::ptr::null_mut();

    unsafe {
        let open = RegOpenKeyExW(
            HKEY_CURRENT_USER,
            sub_w.as_ptr(),
            0,
            KEY_SET_VALUE,
            &mut hkey,
        );
        if open != 0 {
            return Err(format!("Failed to open HKCU\\Environment (code: {})", open));
        }
        let del = RegDeleteValueW(hkey, name_w.as_ptr());
        RegCloseKey(hkey);
        // ERROR_FILE_NOT_FOUND == 2 (already absent -> safe success)
        if del != 0 && del != 2 {
            return Err(format!("Failed to delete env var {} (code: {})", name, del));
        }

        let env_w = to_wide_null("Environment");
        let mut _result: usize = 0;
        SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_SETTINGCHANGE,
            0,
            env_w.as_ptr() as isize,
            SMTO_ABORTIFHUNG,
            3000,
            &mut _result,
        );
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn delete_hkcu_env_var(_name: &str) -> Result<(), String> {
    Err("Environment variable modification is only supported on Windows".into())
}

pub fn get_system_hardware_profile() -> SystemHardwareProfile {
    SystemHardwareProfile {
        cpu_name: get_cpu_name(),
        gpu_names: get_gpu_names(),
        total_ram_bytes: get_total_ram_bytes(),
        drives: get_all_fixed_drives(),
        pagefiles: get_pagefile_entries(),
    }
}
