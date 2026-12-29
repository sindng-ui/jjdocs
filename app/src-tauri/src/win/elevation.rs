use std::path::PathBuf;

#[cfg(windows)]
pub fn is_elevated() -> bool {
    use std::mem::{size_of, zeroed};
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::Security::{
        GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY,
    };
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

    unsafe {
        let mut token: HANDLE = std::ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return false;
        }
        let mut elevation: TOKEN_ELEVATION = zeroed();
        let mut ret_len: u32 = 0;
        let ok = GetTokenInformation(
            token,
            TokenElevation,
            &mut elevation as *mut _ as *mut _,
            size_of::<TOKEN_ELEVATION>() as u32,
            &mut ret_len,
        );
        CloseHandle(token);
        ok != 0 && elevation.TokenIsElevated != 0
    }
}

#[cfg(not(windows))]
pub fn is_elevated() -> bool {
    false
}

/// Configures isolated WebView2 user data folders for standard vs elevated runs
/// so running as Administrator never collides with a standard user lock.
pub fn configure_webview_data_dir() {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let folder = if is_elevated() {
        base.join("SafeCleanC").join("webview_elevated")
    } else {
        base.join("SafeCleanC").join("webview")
    };
    let _ = std::fs::create_dir_all(&folder);
    std::env::set_var("WEBVIEW2_USER_DATA_FOLDER", &folder);
}

#[cfg(windows)]
pub fn relaunch_as_admin() -> Result<(), String> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let exe_path =
        std::env::current_exe().map_err(|e| format!("Failed to locate executable: {}", e))?;

    let to_wide = |s: &OsStr| -> Vec<u16> {
        s.encode_wide().chain(std::iter::once(0)).collect()
    };

    let verb = to_wide(OsStr::new("runas"));
    let file = to_wide(exe_path.as_os_str());
    let params = to_wide(OsStr::new("--elevated"));

    let result = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            file.as_ptr(),
            params.as_ptr(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };

    // ShellExecuteW returns an HINSTANCE > 32 on success.
    if (result as isize) <= 32 {
        return Err(format!(
            "UAC elevation canceled or failed (code: {})",
            result as isize
        ));
    }

    Ok(())
}

#[cfg(not(windows))]
pub fn relaunch_as_admin() -> Result<(), String> {
    Err("UAC elevation is only supported on Windows".into())
}
