use crate::scanner::models::LockedFileInfo;
use std::path::{Path, PathBuf};

/// Samples files inside the target path so Restart Manager checks complete quickly.
fn collect_sample_files(target: &Path, limit: usize) -> Vec<PathBuf> {
    let mut files = Vec::new();
    if target.is_file() {
        files.push(target.to_path_buf());
        return files;
    }
    let mut stack = vec![target.to_path_buf()];
    while let Some(dir) = stack.pop() {
        if files.len() >= limit {
            break;
        }
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            if files.len() >= limit {
                break;
            }
            let p = entry.path();
            if p.is_file() {
                files.push(p);
            } else if p.is_dir() && stack.len() < 32 {
                stack.push(p);
            }
        }
    }
    files
}

/// Uses dynamic `rstrtmgr.dll` loading via `LoadLibraryW` so `x86_64-pc-windows-gnu`
/// links cleanly even if MinGW lacks `librstrtmgr.a`.
#[cfg(windows)]
pub fn find_locking_processes(targets: &[PathBuf]) -> Vec<LockedFileInfo> {
    use std::ffi::c_void;
    use std::mem::zeroed;
    use windows_sys::Win32::Foundation::FreeLibrary;
    use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct RmUniqueProcess {
        dw_process_id: u32,
        process_start_time_low: u32,
        process_start_time_high: u32,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct RmProcessInfo {
        process: RmUniqueProcess,
        str_app_name: [u16; 256],
        str_service_short_name: [u16; 64],
        application_type: u32,
        app_status: u32,
        ts_session_id: u32,
        b_restartable: i32,
    }

    type FnRmStartSession = unsafe extern "system" fn(*mut u32, u32, *mut u16) -> u32;
    type FnRmRegisterResources = unsafe extern "system" fn(
        u32,
        u32,
        *const *const u16,
        u32,
        *const c_void,
        u32,
        *const *const u16,
    ) -> u32;
    type FnRmGetList =
        unsafe extern "system" fn(u32, *mut u32, *mut u32, *mut RmProcessInfo, *mut u32) -> u32;
    type FnRmEndSession = unsafe extern "system" fn(u32) -> u32;

    let mut sample_paths = Vec::new();
    for t in targets {
        sample_paths.extend(collect_sample_files(t, 24));
        if sample_paths.len() >= 64 {
            sample_paths.truncate(64);
            break;
        }
    }
    if sample_paths.is_empty() {
        return Vec::new();
    }

    let dll_name: Vec<u16> = "rstrtmgr.dll\0".encode_utf16().collect();
    unsafe {
        let hmod = LoadLibraryW(dll_name.as_ptr());
        if hmod.is_null() {
            return Vec::new();
        }

        let p_start = GetProcAddress(hmod, b"RmStartSession\0".as_ptr());
        let p_reg = GetProcAddress(hmod, b"RmRegisterResources\0".as_ptr());
        let p_list = GetProcAddress(hmod, b"RmGetList\0".as_ptr());
        let p_end = GetProcAddress(hmod, b"RmEndSession\0".as_ptr());

        let (Some(p_start), Some(p_reg), Some(p_list), Some(p_end)) =
            (p_start, p_reg, p_list, p_end)
        else {
            FreeLibrary(hmod);
            return Vec::new();
        };

        let rm_start: FnRmStartSession = std::mem::transmute(p_start);
        let rm_reg: FnRmRegisterResources = std::mem::transmute(p_reg);
        let rm_list: FnRmGetList = std::mem::transmute(p_list);
        let rm_end: FnRmEndSession = std::mem::transmute(p_end);

        let mut session: u32 = 0;
        let mut session_key = [0u16; 64];
        if rm_start(&mut session, 0, session_key.as_mut_ptr()) != 0 {
            FreeLibrary(hmod);
            return Vec::new();
        }

        let wide_paths: Vec<Vec<u16>> = sample_paths
            .iter()
            .map(|p| {
                p.to_string_lossy()
                    .encode_utf16()
                    .chain(std::iter::once(0))
                    .collect()
            })
            .collect();
        let ptrs: Vec<*const u16> = wide_paths.iter().map(|w| w.as_ptr()).collect();

        let mut results = Vec::new();
        if rm_reg(
            session,
            ptrs.len() as u32,
            ptrs.as_ptr(),
            0,
            std::ptr::null(),
            0,
            std::ptr::null(),
        ) == 0
        {
            let mut needed: u32 = 0;
            let mut count: u32 = 0;
            let mut reason: u32 = 0;
            let err = rm_list(
                session,
                &mut needed,
                &mut count,
                std::ptr::null_mut(),
                &mut reason,
            );
            // ERROR_MORE_DATA == 234
            if err == 234 && needed > 0 {
                let mut infos: Vec<RmProcessInfo> = vec![zeroed(); needed as usize];
                count = needed;
                if rm_list(
                    session,
                    &mut needed,
                    &mut count,
                    infos.as_mut_ptr(),
                    &mut reason,
                ) == 0
                {
                    for info in infos.into_iter().take(count as usize) {
                        let len = info
                            .str_app_name
                            .iter()
                            .position(|&c| c == 0)
                            .unwrap_or(info.str_app_name.len());
                        let name = String::from_utf16_lossy(&info.str_app_name[..len]);
                        if !name.is_empty()
                            && !results
                                .iter()
                                .any(|r: &LockedFileInfo| r.pid == info.process.dw_process_id)
                        {
                            results.push(LockedFileInfo {
                                process_name: name,
                                pid: info.process.dw_process_id,
                                target_path: targets
                                    .first()
                                    .map(|p| p.to_string_lossy().to_string())
                                    .unwrap_or_default(),
                            });
                        }
                    }
                }
            }
        }

        rm_end(session);
        FreeLibrary(hmod);
        results
    }
}

#[cfg(not(windows))]
pub fn find_locking_processes(_targets: &[PathBuf]) -> Vec<LockedFileInfo> {
    Vec::new()
}
