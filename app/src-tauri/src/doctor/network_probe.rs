use crate::doctor::models::{EndpointProbeResult, NetworkProbeResult, ProxyConfigSnapshot};
use rayon::prelude::*;
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// Strictly allowlisted benign AI & developer hosts probed via lightweight `HEAD /`.
pub const PROBE_ALLOWLIST_HOSTS: &[&str] = &[
    "api.anthropic.com",
    "generativelanguage.googleapis.com",
    "api.openai.com",
    "registry.npmjs.org",
    "github.com",
];

/// Immediately strips any `user:pass@` credentials from proxy URLs before storing in memory.
pub fn strip_proxy_credentials(raw: &str) -> String {
    let trimmed = raw.trim();
    if let Some(scheme_pos) = trimmed.find("://") {
        let prefix = &trimmed[..scheme_pos + 3];
        let rest = &trimmed[scheme_pos + 3..];
        if let Some(at_pos) = rest.find('@') {
            return format!("{}<REDACTED>@{}", prefix, &rest[at_pos + 1..]);
        }
    } else if let Some(at_pos) = trimmed.find('@') {
        return format!("<REDACTED>@{}", &trimmed[at_pos + 1..]);
    }
    trimmed.to_string()
}

fn read_allowlisted_env(keys: &[&str]) -> Option<String> {
    for k in keys {
        if let Ok(v) = std::env::var(k) {
            let trimmed = v.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
    }
    None
}

pub fn is_loopback_missing_in_no_proxy(
    has_any_proxy: bool,
    no_proxy: Option<&str>,
) -> bool {
    if !has_any_proxy {
        return false;
    }
    let Some(np) = no_proxy else {
        return true;
    };
    let low = np.to_ascii_lowercase();
    let has_localhost = low.split(',').any(|p| p.trim() == "localhost");
    let has_127 = low.split(',').any(|p| p.trim() == "127.0.0.1");
    !(has_localhost && has_127)
}

pub fn is_known_public_ca_issuer(issuer: &str) -> bool {
    let low = issuer.to_ascii_lowercase();
    const PUBLIC_CA_HINTS: &[&str] = &[
        "google trust services",
        "gts ",
        "we1",
        "we2",
        "wr1",
        "wr2",
        "wr3",
        "digicert",
        "cloudflare",
        "sectigo",
        "let's encrypt",
        "isrg",
        "globalsign",
        "amazon",
        "microsoft",
        "baltimore",
        "entrust",
        "verisign",
        "starfield",
        "geotrust",
        "comodo",
        "usertrust",
        "rapidssl",
        "godaddy",
        "e5",
        "e6",
        "r10",
        "r11",
    ];
    PUBLIC_CA_HINTS.iter().any(|h| low.contains(h))
}

fn is_corporate_ca_name(name: &str) -> bool {
    let low = name.to_ascii_lowercase();
    if is_known_public_ca_issuer(&low) {
        return false;
    }
    const CORP_HINTS: &[&str] = &[
        "zscaler",
        "bluecoat",
        "symantec proxy",
        "palo alto",
        "netskope",
        "forcepoint",
        "fortinet",
        "fortigate",
        "sophos",
        "ahnlab",
        "checkpoint",
        "mcafee",
        "trellix",
        "proxy",
        "firewall",
        "dlp",
        "ssl inspection",
        "internal",
        "enterprise",
        "corp",
        "intranet",
        "company",
    ];
    CORP_HINTS.iter().any(|h| low.contains(h))
}

#[cfg(windows)]
fn read_wide_ptr(ptr: *const u16) -> Option<String> {
    if ptr.is_null() {
        return None;
    }
    unsafe {
        let mut len = 0usize;
        while len < 4096 && *ptr.add(len) != 0 {
            len += 1;
        }
        if len == 0 {
            return None;
        }
        let s = String::from_utf16_lossy(std::slice::from_raw_parts(ptr, len));
        let trimmed = s.trim().to_string();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed)
        }
    }
}

#[cfg(windows)]
fn read_wininet_proxy_via_winhttp() -> (bool, Option<String>, bool, Option<String>, Option<String>) {
    use std::ffi::c_void;
    use windows_sys::Win32::Foundation::FreeLibrary;
    use windows_sys::Win32::System::LibraryLoader::{
        GetModuleHandleW, GetProcAddress, LoadLibraryW,
    };

    #[repr(C)]
    struct WinHttpCurrentUserIeProxyConfig {
        f_auto_detect: i32,
        lpsz_auto_config_url: *mut u16,
        lpsz_proxy: *mut u16,
        lpsz_proxy_bypass: *mut u16,
    }

    type FnGetIeProxy =
        unsafe extern "system" fn(*mut WinHttpCurrentUserIeProxyConfig) -> i32;
    type FnGlobalFree = unsafe extern "system" fn(*mut c_void) -> *mut c_void;

    let dll_w: Vec<u16> = "winhttp.dll\0".encode_utf16().collect();
    let k32_w: Vec<u16> = "kernel32.dll\0".encode_utf16().collect();

    unsafe {
        let hmod = LoadLibraryW(dll_w.as_ptr());
        if hmod.is_null() {
            return (false, None, false, None, None);
        }
        let k32 = GetModuleHandleW(k32_w.as_ptr());
        let p_free = if k32.is_null() {
            None
        } else {
            GetProcAddress(k32, b"GlobalFree\0".as_ptr())
        };
        let p_fn = GetProcAddress(hmod, b"WinHttpGetIEProxyConfigForCurrentUser\0".as_ptr());
        let Some(p_fn) = p_fn else {
            FreeLibrary(hmod);
            return (false, None, false, None, None);
        };
        let get_ie: FnGetIeProxy = std::mem::transmute(p_fn);
        let global_free: Option<FnGlobalFree> = p_free.map(|f| std::mem::transmute(f));

        let mut cfg = WinHttpCurrentUserIeProxyConfig {
            f_auto_detect: 0,
            lpsz_auto_config_url: std::ptr::null_mut(),
            lpsz_proxy: std::ptr::null_mut(),
            lpsz_proxy_bypass: std::ptr::null_mut(),
        };

        let ok = get_ie(&mut cfg);
        let result = if ok != 0 {
            let pac = read_wide_ptr(cfg.lpsz_auto_config_url).map(|s| strip_proxy_credentials(&s));
            let proxy = read_wide_ptr(cfg.lpsz_proxy).map(|s| strip_proxy_credentials(&s));
            let bypass = read_wide_ptr(cfg.lpsz_proxy_bypass);
            let enabled = proxy.is_some();
            (enabled, proxy, cfg.f_auto_detect != 0, pac, bypass)
        } else {
            (false, None, false, None, None)
        };

        if let Some(free_fn) = global_free {
            if !cfg.lpsz_auto_config_url.is_null() {
                free_fn(cfg.lpsz_auto_config_url as *mut c_void);
            }
            if !cfg.lpsz_proxy.is_null() {
                free_fn(cfg.lpsz_proxy as *mut c_void);
            }
            if !cfg.lpsz_proxy_bypass.is_null() {
                free_fn(cfg.lpsz_proxy_bypass as *mut c_void);
            }
        }
        FreeLibrary(hmod);
        result
    }
}

#[cfg(not(windows))]
fn read_wininet_proxy_via_winhttp() -> (bool, Option<String>, bool, Option<String>, Option<String>) {
    (false, None, false, None, None)
}

#[cfg(windows)]
#[repr(C)]
struct CertContext {
    dw_cert_encoding_type: u32,
    pb_cert_encoded: *const u8,
    cb_cert_encoded: u32,
    p_cert_info: *const std::ffi::c_void,
    h_cert_store: *mut std::ffi::c_void,
}

fn encode_base64_pem(der: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut b64 = String::with_capacity(((der.len() + 2) / 3) * 4 + 64);
    for chunk in der.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        b64.push(TABLE[((n >> 18) & 63) as usize] as char);
        b64.push(TABLE[((n >> 12) & 63) as usize] as char);
        if chunk.len() > 1 {
            b64.push(TABLE[((n >> 6) & 63) as usize] as char);
        } else {
            b64.push('=');
        }
        if chunk.len() > 2 {
            b64.push(TABLE[(n & 63) as usize] as char);
        } else {
            b64.push('=');
        }
    }
    let mut pem = String::from("-----BEGIN CERTIFICATE-----\n");
    for line in b64.as_bytes().chunks(64) {
        pem.push_str(std::str::from_utf8(line).unwrap_or(""));
        pem.push('\n');
    }
    pem.push_str("-----END CERTIFICATE-----\n");
    pem
}

/// Reads public X.509 certificates from Windows `ROOT` store (NEVER touches private keys).
/// Returns `(detected_corp_ca_names, combined_pem_bundle)`.
#[cfg(windows)]
pub fn inspect_and_export_corp_root_cas() -> (Vec<String>, String) {
    use std::ffi::c_void;
    use windows_sys::Win32::Foundation::FreeLibrary;
    use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

    const CERT_NAME_SIMPLE_DISPLAY_TYPE: u32 = 4;

    type FnOpenStore = unsafe extern "system" fn(usize, *const u16) -> *mut c_void;
    type FnEnumCerts =
        unsafe extern "system" fn(*mut c_void, *const CertContext) -> *const CertContext;
    type FnGetName =
        unsafe extern "system" fn(*const CertContext, u32, u32, *mut c_void, *mut u16, u32) -> u32;
    type FnCloseStore = unsafe extern "system" fn(*mut c_void, u32) -> i32;

    let dll_w: Vec<u16> = "crypt32.dll\0".encode_utf16().collect();
    let store_w: Vec<u16> = "ROOT\0".encode_utf16().collect();
    let mut corp_names = Vec::new();
    let mut pem_bundle = String::new();

    unsafe {
        let hmod = LoadLibraryW(dll_w.as_ptr());
        if hmod.is_null() {
            return (corp_names, pem_bundle);
        }
        let (Some(p_open), Some(p_enum), Some(p_name), Some(p_close)) = (
            GetProcAddress(hmod, b"CertOpenSystemStoreW\0".as_ptr()),
            GetProcAddress(hmod, b"CertEnumCertificatesInStore\0".as_ptr()),
            GetProcAddress(hmod, b"CertGetNameStringW\0".as_ptr()),
            GetProcAddress(hmod, b"CertCloseStore\0".as_ptr()),
        ) else {
            FreeLibrary(hmod);
            return (corp_names, pem_bundle);
        };

        let open_store: FnOpenStore = std::mem::transmute(p_open);
        let enum_certs: FnEnumCerts = std::mem::transmute(p_enum);
        let get_name: FnGetName = std::mem::transmute(p_name);
        let close_store: FnCloseStore = std::mem::transmute(p_close);

        let hstore = open_store(0, store_w.as_ptr());
        if hstore.is_null() {
            FreeLibrary(hmod);
            return (corp_names, pem_bundle);
        }

        let mut prev: *const CertContext = std::ptr::null();
        let mut buf = [0u16; 256];
        loop {
            let cur = enum_certs(hstore, prev);
            if cur.is_null() {
                break;
            }
            let n = get_name(
                cur,
                CERT_NAME_SIMPLE_DISPLAY_TYPE,
                0,
                std::ptr::null_mut(),
                buf.as_mut_ptr(),
                buf.len() as u32,
            );
            if n > 1 {
                let subj = String::from_utf16_lossy(&buf[..(n as usize - 1)]);
                if is_corporate_ca_name(&subj) {
                    if !corp_names.contains(&subj) {
                        corp_names.push(subj.clone());
                    }
                    let ctx = &*cur;
                    if !ctx.pb_cert_encoded.is_null() && ctx.cb_cert_encoded > 0 && ctx.cb_cert_encoded < 65536 {
                        let der = std::slice::from_raw_parts(
                            ctx.pb_cert_encoded,
                            ctx.cb_cert_encoded as usize,
                        );
                        pem_bundle.push_str(&format!("# {}\n", subj));
                        pem_bundle.push_str(&encode_base64_pem(der));
                    }
                }
            }
            prev = cur;
        }

        close_store(hstore, 0);
        FreeLibrary(hmod);
    }

    (corp_names, pem_bundle)
}

#[cfg(not(windows))]
pub fn inspect_and_export_corp_root_cas() -> (Vec<String>, String) {
    (Vec::new(), String::new())
}

pub fn inspect_proxy_and_env() -> NetworkProbeResult {
    let env_http = read_allowlisted_env(&["HTTP_PROXY", "http_proxy"])
        .map(|v| strip_proxy_credentials(&v));
    let env_https = read_allowlisted_env(&["HTTPS_PROXY", "https_proxy"])
        .map(|v| strip_proxy_credentials(&v));
    let env_all = read_allowlisted_env(&["ALL_PROXY", "all_proxy"])
        .map(|v| strip_proxy_credentials(&v));
    let env_no = read_allowlisted_env(&["NO_PROXY", "no_proxy"]);

    let (win_enabled, win_server, win_wpad, win_pac, win_override) =
        read_wininet_proxy_via_winhttp();
    let (corp_root_cas, _) = inspect_and_export_corp_root_cas();

    let has_any_proxy = env_http.is_some()
        || env_https.is_some()
        || env_all.is_some()
        || win_enabled
        || win_pac.is_some();

    let proxy = ProxyConfigSnapshot {
        env_http_proxy: env_http,
        env_https_proxy: env_https,
        env_all_proxy: env_all,
        missing_loopback_in_no_proxy: is_loopback_missing_in_no_proxy(
            has_any_proxy,
            env_no.as_deref(),
        ),
        env_no_proxy: env_no,
        wininet_proxy_enabled: win_enabled,
        wininet_proxy_server: win_server,
        wininet_auto_detect_wpad: win_wpad,
        wininet_pac_url: win_pac,
        wininet_proxy_override: win_override,
        corp_root_cas,
    };

    NetworkProbeResult {
        proxy,
        endpoints: Vec::new(),
        node_options: read_allowlisted_env(&["NODE_OPTIONS"]),
        node_extra_ca_certs: read_allowlisted_env(&["NODE_EXTRA_CA_CERTS"]),
        ssl_cert_file: read_allowlisted_env(&["SSL_CERT_FILE"]),
        uv_threadpool_size: read_allowlisted_env(&["UV_THREADPOOL_SIZE"]),
    }
}

#[cfg(windows)]
fn winhttp_probe_https(host: &str) -> (Option<f64>, Option<f64>, Option<u32>, Option<String>, Option<String>) {
    use std::ffi::c_void;
    use windows_sys::Win32::Foundation::FreeLibrary;
    use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

    const WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY: u32 = 4;
    const WINHTTP_ACCESS_TYPE_DEFAULT_PROXY: u32 = 0;
    const WINHTTP_FLAG_SECURE: u32 = 0x0080_0000;
    const WINHTTP_QUERY_STATUS_CODE: u32 = 19;
    const WINHTTP_QUERY_FLAG_NUMBER: u32 = 0x2000_0000;
    const WINHTTP_OPTION_SERVER_CERT_CONTEXT: u32 = 78;
    const CERT_NAME_SIMPLE_DISPLAY_TYPE: u32 = 4;
    const CERT_NAME_ISSUER_FLAG: u32 = 1;

    type FnOpen = unsafe extern "system" fn(*const u16, u32, *const u16, *const u16, u32) -> *mut c_void;
    type FnSetTimeouts = unsafe extern "system" fn(*mut c_void, i32, i32, i32, i32) -> i32;
    type FnConnect = unsafe extern "system" fn(*mut c_void, *const u16, u16, u32) -> *mut c_void;
    type FnOpenReq = unsafe extern "system" fn(
        *mut c_void,
        *const u16,
        *const u16,
        *const u16,
        *const u16,
        *const *const u16,
        u32,
    ) -> *mut c_void;
    type FnSendReq =
        unsafe extern "system" fn(*mut c_void, *const u16, u32, *mut c_void, u32, u32, usize) -> i32;
    type FnRecvResp = unsafe extern "system" fn(*mut c_void, *mut c_void) -> i32;
    type FnQueryHeaders = unsafe extern "system" fn(
        *mut c_void,
        u32,
        *const u16,
        *mut c_void,
        *mut u32,
        *mut u32,
    ) -> i32;
    type FnQueryOption = unsafe extern "system" fn(*mut c_void, u32, *mut c_void, *mut u32) -> i32;
    type FnClose = unsafe extern "system" fn(*mut c_void) -> i32;
    type FnGetName =
        unsafe extern "system" fn(*const CertContext, u32, u32, *mut c_void, *mut u16, u32) -> u32;
    type FnFreeCert = unsafe extern "system" fn(*const CertContext) -> i32;

    struct HandleGuard {
        h: *mut c_void,
        close: FnClose,
    }
    impl Drop for HandleGuard {
        fn drop(&mut self) {
            if !self.h.is_null() {
                unsafe {
                    (self.close)(self.h);
                }
            }
        }
    }

    let winhttp_w: Vec<u16> = "winhttp.dll\0".encode_utf16().collect();
    let crypt32_w: Vec<u16> = "crypt32.dll\0".encode_utf16().collect();

    unsafe {
        let hmod = LoadLibraryW(winhttp_w.as_ptr());
        if hmod.is_null() {
            return (None, None, None, None, Some("winhttp.dll 로드 실패".to_string()));
        }
        let hcrypt = LoadLibraryW(crypt32_w.as_ptr());

        let (
            Some(p_open),
            Some(p_timeout),
            Some(p_conn),
            Some(p_req),
            Some(p_send),
            Some(p_recv),
            Some(p_hdr),
            Some(p_opt),
            Some(p_close),
        ) = (
            GetProcAddress(hmod, b"WinHttpOpen\0".as_ptr()),
            GetProcAddress(hmod, b"WinHttpSetTimeouts\0".as_ptr()),
            GetProcAddress(hmod, b"WinHttpConnect\0".as_ptr()),
            GetProcAddress(hmod, b"WinHttpOpenRequest\0".as_ptr()),
            GetProcAddress(hmod, b"WinHttpSendRequest\0".as_ptr()),
            GetProcAddress(hmod, b"WinHttpReceiveResponse\0".as_ptr()),
            GetProcAddress(hmod, b"WinHttpQueryHeaders\0".as_ptr()),
            GetProcAddress(hmod, b"WinHttpQueryOption\0".as_ptr()),
            GetProcAddress(hmod, b"WinHttpCloseHandle\0".as_ptr()),
        )
        else {
            if !hcrypt.is_null() {
                FreeLibrary(hcrypt);
            }
            FreeLibrary(hmod);
            return (None, None, None, None, Some("WinHTTP 심볼 조회 실패".to_string()));
        };

        let wh_open: FnOpen = std::mem::transmute(p_open);
        let wh_timeout: FnSetTimeouts = std::mem::transmute(p_timeout);
        let wh_conn: FnConnect = std::mem::transmute(p_conn);
        let wh_req: FnOpenReq = std::mem::transmute(p_req);
        let wh_send: FnSendReq = std::mem::transmute(p_send);
        let wh_recv: FnRecvResp = std::mem::transmute(p_recv);
        let wh_hdr: FnQueryHeaders = std::mem::transmute(p_hdr);
        let wh_opt: FnQueryOption = std::mem::transmute(p_opt);
        let wh_close: FnClose = std::mem::transmute(p_close);

        let ua_w: Vec<u16> = "DevWorkstationSuite-Probe/1.0\0".encode_utf16().collect();
        let mut h_sess = wh_open(
            ua_w.as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            std::ptr::null(),
            std::ptr::null(),
            0,
        );
        if h_sess.is_null() {
            h_sess = wh_open(
                ua_w.as_ptr(),
                WINHTTP_ACCESS_TYPE_DEFAULT_PROXY,
                std::ptr::null(),
                std::ptr::null(),
                0,
            );
        }
        if h_sess.is_null() {
            if !hcrypt.is_null() {
                FreeLibrary(hcrypt);
            }
            FreeLibrary(hmod);
            return (None, None, None, None, Some("WinHTTP 세션 생성 실패".to_string()));
        }
        let _sess_guard = HandleGuard { h: h_sess, close: wh_close };
        wh_timeout(h_sess, 4500, 4500, 4500, 4500);

        let host_w: Vec<u16> = host.encode_utf16().chain(std::iter::once(0)).collect();
        let h_conn = wh_conn(h_sess, host_w.as_ptr(), 443, 0);
        if h_conn.is_null() {
            if !hcrypt.is_null() {
                FreeLibrary(hcrypt);
            }
            FreeLibrary(hmod);
            return (None, None, None, None, Some("WinHTTP 연결 핸들 실패".to_string()));
        }
        let _conn_guard = HandleGuard { h: h_conn, close: wh_close };

        let verb_w: Vec<u16> = "HEAD\0".encode_utf16().collect();
        let path_w: Vec<u16> = "/\0".encode_utf16().collect();

        // Request #1 (Cold DNS + TCP + TLS + Proxy + TTFB)
        let t1 = Instant::now();
        let h_req1 = wh_req(
            h_conn,
            verb_w.as_ptr(),
            path_w.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        );
        if h_req1.is_null() {
            if !hcrypt.is_null() {
                FreeLibrary(hcrypt);
            }
            FreeLibrary(hmod);
            return (None, None, None, None, Some("요청 생성 실패".to_string()));
        }
        let _req1_guard = HandleGuard { h: h_req1, close: wh_close };

        let sent1 = wh_send(h_req1, std::ptr::null(), 0, std::ptr::null_mut(), 0, 0, 0);
        if sent1 == 0 || wh_recv(h_req1, std::ptr::null_mut()) == 0 {
            let err_code = windows_sys::Win32::Foundation::GetLastError();
            drop(_req1_guard);
            drop(_conn_guard);
            drop(_sess_guard);
            if !hcrypt.is_null() {
                FreeLibrary(hcrypt);
            }
            FreeLibrary(hmod);
            return (
                None,
                None,
                None,
                None,
                Some(format!("HTTPS 연결/인증서 오류 (WinHTTP code {})", err_code)),
            );
        }
        let first_ms = (t1.elapsed().as_secs_f64() * 1000.0 * 10.0).round() / 10.0;

        let mut status_code: u32 = 0;
        let mut status_len = std::mem::size_of::<u32>() as u32;
        let http_status = if wh_hdr(
            h_req1,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            std::ptr::null(),
            &mut status_code as *mut u32 as *mut c_void,
            &mut status_len,
            std::ptr::null_mut(),
        ) != 0
        {
            Some(status_code)
        } else {
            None
        };

        // Inspect Server TLS Certificate Issuer (detects SSL MITM inspection)
        let mut tls_issuer: Option<String> = None;
        if !hcrypt.is_null() {
            if let (Some(p_name), Some(p_free)) = (
                GetProcAddress(hcrypt, b"CertGetNameStringW\0".as_ptr()),
                GetProcAddress(hcrypt, b"CertFreeCertificateContext\0".as_ptr()),
            ) {
                let get_name: FnGetName = std::mem::transmute(p_name);
                let free_cert: FnFreeCert = std::mem::transmute(p_free);
                let mut cert_ptr: *const CertContext = std::ptr::null();
                let mut cert_len = std::mem::size_of::<*const CertContext>() as u32;
                if wh_opt(
                    h_req1,
                    WINHTTP_OPTION_SERVER_CERT_CONTEXT,
                    &mut cert_ptr as *mut *const CertContext as *mut c_void,
                    &mut cert_len,
                ) != 0
                    && !cert_ptr.is_null()
                {
                    let mut buf = [0u16; 256];
                    let n = get_name(
                        cert_ptr,
                        CERT_NAME_SIMPLE_DISPLAY_TYPE,
                        CERT_NAME_ISSUER_FLAG,
                        std::ptr::null_mut(),
                        buf.as_mut_ptr(),
                        buf.len() as u32,
                    );
                    if n > 1 {
                        tls_issuer = Some(String::from_utf16_lossy(&buf[..(n as usize - 1)]));
                    }
                    free_cert(cert_ptr);
                }
            }
        }
        drop(_req1_guard);

        // Request #2 on same WinHttpConnect (checks HTTP Keep-Alive / TLS reuse)
        let mut second_ms: Option<f64> = None;
        let t2 = Instant::now();
        let h_req2 = wh_req(
            h_conn,
            verb_w.as_ptr(),
            path_w.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        );
        if !h_req2.is_null() {
            let _req2_guard = HandleGuard { h: h_req2, close: wh_close };
            if wh_send(h_req2, std::ptr::null(), 0, std::ptr::null_mut(), 0, 0, 0) != 0
                && wh_recv(h_req2, std::ptr::null_mut()) != 0
            {
                second_ms = Some((t2.elapsed().as_secs_f64() * 1000.0 * 10.0).round() / 10.0);
            }
        }

        drop(_conn_guard);
        drop(_sess_guard);
        if !hcrypt.is_null() {
            FreeLibrary(hcrypt);
        }
        FreeLibrary(hmod);
        (Some(first_ms), second_ms, http_status, tls_issuer, None)
    }
}

#[cfg(not(windows))]
fn winhttp_probe_https(_host: &str) -> (Option<f64>, Option<f64>, Option<u32>, Option<String>, Option<String>) {
    (None, None, None, None, Some("Windows 전용 프로브".to_string()))
}

fn probe_single_host(host: &str) -> EndpointProbeResult {
    // DNS + IPv4 vs IPv6 direct TCP probe (2.2s timeout)
    let dns_started = Instant::now();
    let addrs: Vec<SocketAddr> = (host, 443)
        .to_socket_addrs()
        .map(|it| it.collect())
        .unwrap_or_default();
    let dns_total_ms = (dns_started.elapsed().as_secs_f64() * 1000.0 * 10.0).round() / 10.0;

    let v4_addr = addrs.iter().find(|a| a.is_ipv4()).copied();
    let v6_addr = addrs.iter().find(|a| a.is_ipv6()).copied();

    let dns_ipv4_ms = v4_addr.map(|_| dns_total_ms);
    let tcp_v4_ms = v4_addr.and_then(|addr| {
        let t = Instant::now();
        TcpStream::connect_timeout(&addr, Duration::from_millis(2200))
            .ok()
            .map(|_| (t.elapsed().as_secs_f64() * 1000.0 * 10.0).round() / 10.0)
    });

    let mut ipv6_trap_detected = false;
    let dns_ipv6_ms = if let Some(addr6) = v6_addr {
        let t = Instant::now();
        match TcpStream::connect_timeout(&addr6, Duration::from_millis(2200)) {
            Ok(_) => {
                let ms = (t.elapsed().as_secs_f64() * 1000.0 * 10.0).round() / 10.0;
                if let Some(v4) = tcp_v4_ms {
                    if ms > (v4 * 3.0).max(400.0) {
                        ipv6_trap_detected = true;
                    }
                }
                Some(ms)
            }
            Err(_) => {
                if tcp_v4_ms.is_some() {
                    ipv6_trap_detected = true;
                }
                None
            }
        }
    } else {
        None
    };

    let (first_request_ms, second_request_ms, http_status, tls_issuer, error) =
        winhttp_probe_https(host);

    let keep_alive_reused = match (first_request_ms, second_request_ms) {
        (Some(f), Some(s)) if f > 0.0 => Some(s < f * 0.72),
        _ => None,
    };

    let ssl_mitm_detected = tls_issuer
        .as_deref()
        .map(|iss| !is_known_public_ca_issuer(iss))
        .unwrap_or(false);

    EndpointProbeResult {
        host: host.to_string(),
        dns_ipv4_ms,
        dns_ipv6_ms,
        ipv6_trap_detected,
        tcp_connect_ms: tcp_v4_ms,
        first_request_ms,
        second_request_ms,
        keep_alive_reused,
        http_status,
        tls_issuer,
        ssl_mitm_detected,
        error,
    }
}

pub fn run_network_probe(cancel: &AtomicBool) -> NetworkProbeResult {
    let mut base = inspect_proxy_and_env();
    if cancel.load(Ordering::Relaxed) {
        return base;
    }

    let endpoints: Vec<EndpointProbeResult> = PROBE_ALLOWLIST_HOSTS
        .par_iter()
        .map(|host| {
            if cancel.load(Ordering::Relaxed) {
                EndpointProbeResult {
                    host: host.to_string(),
                    dns_ipv4_ms: None,
                    dns_ipv6_ms: None,
                    ipv6_trap_detected: false,
                    tcp_connect_ms: None,
                    first_request_ms: None,
                    second_request_ms: None,
                    keep_alive_reused: None,
                    http_status: None,
                    tls_issuer: None,
                    ssl_mitm_detected: false,
                    error: Some("취소됨".to_string()),
                }
            } else {
                probe_single_host(host)
            }
        })
        .collect();

    base.endpoints = endpoints;
    base
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_proxy_credentials_before_memory_storage() {
        assert_eq!(
            strip_proxy_credentials("http://alice:SuperSecret99@proxy.corp.local:8080"),
            "http://<REDACTED>@proxy.corp.local:8080"
        );
        assert_eq!(
            strip_proxy_credentials("http://proxy.corp.local:8080"),
            "http://proxy.corp.local:8080"
        );
    }

    #[test]
    fn detects_missing_loopback_in_no_proxy() {
        assert!(is_loopback_missing_in_no_proxy(true, None));
        assert!(is_loopback_missing_in_no_proxy(true, Some("*.corp.local")));
        assert!(!is_loopback_missing_in_no_proxy(
            true,
            Some("localhost,127.0.0.1,.corp.local")
        ));
        assert!(!is_loopback_missing_in_no_proxy(false, None));
    }

    #[test]
    fn distinguishes_public_ca_from_corporate_mitm_ca() {
        assert!(is_known_public_ca_issuer("Google Trust Services"));
        assert!(is_known_public_ca_issuer("WE1"));
        assert!(is_known_public_ca_issuer("DigiCert Global G2 TLS RSA SHA256 2020 CA1"));
        assert!(!is_known_public_ca_issuer("Zscaler Root CA"));
        assert!(!is_known_public_ca_issuer("Samsung Internal Proxy CA"));
    }
}
