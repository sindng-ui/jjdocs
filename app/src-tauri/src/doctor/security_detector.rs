use crate::doctor::models::{MinifilterInfo, ProcessStat, SecurityAgentInfo};
use std::collections::HashSet;

#[derive(Debug, Clone, Copy)]
pub struct SecuritySignature {
    pub pattern: &'static str,
    pub product_name: &'static str,
    pub vendor: &'static str,
    pub category: &'static str,
    pub impact_hint: &'static str,
}

const SIGNATURES: &[SecuritySignature] = &[
    // AV / EDR
    SecuritySignature {
        pattern: "msmpeng",
        product_name: "Microsoft Defender Antivirus",
        vendor: "Microsoft",
        category: "AV/EDR",
        impact_hint: "파일 생성·프로세스 기동 시 실시간 스캔 부하 유발 가능",
    },
    SecuritySignature {
        pattern: "mpdefendercore",
        product_name: "Microsoft Defender Core",
        vendor: "Microsoft",
        category: "AV/EDR",
        impact_hint: "Defender 실시간 파일시스템 검사 엔진",
    },
    SecuritySignature {
        pattern: "v3svc",
        product_name: "AhnLab V3 Endpoint",
        vendor: "AhnLab",
        category: "AV/EDR",
        impact_hint: "대량 소형 파일(node_modules/.git) 읽기·쓰기 시 실시간 감시 지연",
    },
    SecuritySignature {
        pattern: "asdsvc",
        product_name: "AhnLab Smart Defense",
        vendor: "AhnLab",
        category: "AV/EDR",
        impact_hint: "실행 파일·스크립트 기동 시 평판 조회 및 스캔 지연",
    },
    SecuritySignature {
        pattern: "ahnlab",
        product_name: "AhnLab Security Suite",
        vendor: "AhnLab",
        category: "AV/EDR",
        impact_hint: "AhnLab EPP/V3 실시간 감시 에이전트",
    },
    SecuritySignature {
        pattern: "csfalcon",
        product_name: "CrowdStrike Falcon EDR",
        vendor: "CrowdStrike",
        category: "AV/EDR",
        impact_hint: "자식 프로세스 다량 생성 시 커널 콜백 및 행위 분석 오버헤드",
    },
    SecuritySignature {
        pattern: "sentinelagent",
        product_name: "SentinelOne EDR",
        vendor: "SentinelOne",
        category: "AV/EDR",
        impact_hint: "프로세스 트리 및 파일 I/O 실시간 행위 모니터링",
    },
    SecuritySignature {
        pattern: "sepmaster",
        product_name: "Symantec Endpoint Protection",
        vendor: "Broadcom/Symantec",
        category: "AV/EDR",
        impact_hint: "파일 열기 및 스크립트 실행 시 실시간 검사 부하",
    },
    SecuritySignature {
        pattern: "ccsvchst",
        product_name: "Symantec Endpoint Service",
        vendor: "Broadcom/Symantec",
        category: "AV/EDR",
        impact_hint: "Symantec 실시간 보호 서비스",
    },
    SecuritySignature {
        pattern: "mfemms",
        product_name: "Trellix / McAfee Endpoint",
        vendor: "Trellix",
        category: "AV/EDR",
        impact_hint: "Trellix 실시간 접근 검사 및 정책 에이전트",
    },
    SecuritySignature {
        pattern: "mcshield",
        product_name: "McAfee On-Access Scanner",
        vendor: "Trellix",
        category: "AV/EDR",
        impact_hint: "파일 접근 시 실시간 검사 오버헤드",
    },
    SecuritySignature {
        pattern: "cyserver",
        product_name: "Palo Alto Cortex XDR",
        vendor: "Palo Alto",
        category: "AV/EDR",
        impact_hint: "프로세스/스크립트 실행 검사 및 텔레메트리 부하",
    },
    SecuritySignature {
        pattern: "repmgr",
        product_name: "Carbon Black EDR",
        vendor: "VMware/Broadcom",
        category: "AV/EDR",
        impact_hint: "프로세스 생성 및 파일 해시 검사 지연",
    },
    SecuritySignature {
        pattern: "avp.exe",
        product_name: "Kaspersky Endpoint Security",
        vendor: "Kaspersky",
        category: "AV/EDR",
        impact_hint: "실시간 파일·네트워크 검사 오버헤드",
    },
    // DRM (Document Security)
    SecuritySignature {
        pattern: "f_drm",
        product_name: "Fasoo Enterprise DRM",
        vendor: "Fasoo",
        category: "DRM",
        impact_hint: "문서·소스 확장자 파일 열기/쓰기 시 암복호화 헤더 후킹 지연",
    },
    SecuritySignature {
        pattern: "fasoo",
        product_name: "Fasoo DRM Agent",
        vendor: "Fasoo",
        category: "DRM",
        impact_hint: "문서보안 커널 필터 후킹으로 소형 텍스트 파일 I/O 급감 가능",
    },
    SecuritySignature {
        pattern: "f_nps",
        product_name: "Fasoo Policy Service",
        vendor: "Fasoo",
        category: "DRM",
        impact_hint: "DRM 정책 확인 및 파일 접근 제어 오버헤드",
    },
    SecuritySignature {
        pattern: "markany",
        product_name: "MarkAny DocumentSafer",
        vendor: "MarkAny",
        category: "DRM",
        impact_hint: "문서·텍스트 파일 I/O 암복호화 후킹 지연",
    },
    SecuritySignature {
        pattern: "docusafer",
        product_name: "MarkAny DocumentSafer",
        vendor: "MarkAny",
        category: "DRM",
        impact_hint: "문서보안 파일 후킹 오버헤드",
    },
    SecuritySignature {
        pattern: "documentsafer",
        product_name: "MarkAny DocumentSafer",
        vendor: "MarkAny",
        category: "DRM",
        impact_hint: "문서보안 파일 후킹 오버헤드",
    },
    SecuritySignature {
        pattern: "softcamp",
        product_name: "Softcamp DocumentSecurity",
        vendor: "Softcamp",
        category: "DRM",
        impact_hint: "소스/텍스트 파일 열기·저장 시 DRM 필터 지연",
    },
    SecuritySignature {
        pattern: "teruten",
        product_name: "Teruten Security Agent",
        vendor: "Teruten",
        category: "DRM",
        impact_hint: "화면/문서 보안 에이전트 오버헤드",
    },
    // DLP
    SecuritySignature {
        pattern: "somansa",
        product_name: "Somansa Privacy-i / DLP",
        vendor: "Somansa",
        category: "DLP",
        impact_hint: "파일 생성·네트워크 전송 시 콘텐츠 패턴 매칭(DLP) 지연",
    },
    SecuritySignature {
        pattern: "privacy-i",
        product_name: "Somansa Privacy-i",
        vendor: "Somansa",
        category: "DLP",
        impact_hint: "민감정보 스캔으로 디스크 I/O 부하 증가",
    },
    SecuritySignature {
        pattern: "waterwall",
        product_name: "Waterwall DLP",
        vendor: "Waterwall",
        category: "DLP",
        impact_hint: "매체·파일 유출방지 필터링 오버헤드",
    },
    SecuritySignature {
        pattern: "wwclient",
        product_name: "Waterwall DLP Client",
        vendor: "Waterwall",
        category: "DLP",
        impact_hint: "매체·파일 유출방지 모니터링 지연",
    },
    SecuritySignature {
        pattern: "dlpclient",
        product_name: "Enterprise DLP Client",
        vendor: "Enterprise DLP",
        category: "DLP",
        impact_hint: "콘텐츠 유출 검사로 파일·HTTP 전송 지연",
    },
    SecuritySignature {
        pattern: "forcepoint",
        product_name: "Forcepoint DLP/Endpoint",
        vendor: "Forcepoint",
        category: "DLP",
        impact_hint: "파일·네트워크 콘텐츠 검사 오버헤드",
    },
    // Proxy / SASE / VPN
    SecuritySignature {
        pattern: "zsatunnel",
        product_name: "Zscaler Client Connector",
        vendor: "Zscaler",
        category: "Proxy/SASE",
        impact_hint: "SSL 복호화 프록시 터널링·SSE 스트리밍 버퍼링 지연 가능",
    },
    SecuritySignature {
        pattern: "zsaservice",
        product_name: "Zscaler Service",
        vendor: "Zscaler",
        category: "Proxy/SASE",
        impact_hint: "사내 SASE 프록시 트래픽 라우팅 에이전트",
    },
    SecuritySignature {
        pattern: "stagentsvc",
        product_name: "Netskope Client",
        vendor: "Netskope",
        category: "Proxy/SASE",
        impact_hint: "클라우드 보안 프록시 및 SSL 검사 오버헤드",
    },
    SecuritySignature {
        pattern: "pangps",
        product_name: "Palo Alto GlobalProtect",
        vendor: "Palo Alto",
        category: "Proxy/SASE",
        impact_hint: "VPN 터널링 및 사내 DNS/MTU 지연 가능",
    },
    SecuritySignature {
        pattern: "warp-svc",
        product_name: "Cloudflare WARP",
        vendor: "Cloudflare",
        category: "Proxy/SASE",
        impact_hint: "Zero Trust 터널 및 SSL 검사 에이전트",
    },
    // NAC / Portal Security
    SecuritySignature {
        pattern: "gnagent",
        product_name: "Genians NAC Agent",
        vendor: "Genians",
        category: "Security/NAC",
        impact_hint: "네트워크 접근 제어 및 자산 점검 에이전트",
    },
    SecuritySignature {
        pattern: "nossvc",
        product_name: "nProtect Online Security",
        vendor: "INCA Internet",
        category: "Security/NAC",
        impact_hint: "포털/금융 보안 상주 프로세스 (키보드/네트워크 후킹)",
    },
    SecuritySignature {
        pattern: "touchen",
        product_name: "TouchEn Security",
        vendor: "RaonSecure",
        category: "Security/NAC",
        impact_hint: "사내/금융 포털 보안 상주 모듈",
    },
    SecuritySignature {
        pattern: "magicline",
        product_name: "MagicLine Security",
        vendor: "DreamSecurity",
        category: "Security/NAC",
        impact_hint: "인증서 보안 상주 에이전트",
    },
    SecuritySignature {
        pattern: "wizvera",
        product_name: "Wizvera Veraport/Delfino",
        vendor: "Wizvera",
        category: "Security/NAC",
        impact_hint: "웹 보안 상주 에이전트",
    },
];

pub fn match_security_process(process_name: &str) -> Option<&'static SecuritySignature> {
    let low = process_name.to_ascii_lowercase();
    SIGNATURES.iter().find(|sig| low.contains(sig.pattern))
}

pub fn detect_security_agents(procs: &[ProcessStat]) -> Vec<SecurityAgentInfo> {
    let mut found = Vec::new();
    let mut seen_pids = HashSet::new();
    for p in procs {
        if !seen_pids.insert(p.pid) {
            continue;
        }
        if let Some(sig) = match_security_process(&p.name) {
            found.push(SecurityAgentInfo {
                pid: p.pid,
                process_name: p.name.clone(),
                product_name: sig.product_name.to_string(),
                vendor: sig.vendor.to_string(),
                category: sig.category.to_string(),
                impact_hint: sig.impact_hint.to_string(),
                working_set_bytes: p.working_set_bytes,
            });
        }
    }
    found.sort_by(|a, b| {
        a.category
            .cmp(&b.category)
            .then_with(|| b.working_set_bytes.cmp(&a.working_set_bytes))
    });
    found
}

pub fn classify_minifilter_altitude(altitude_raw: &str) -> &'static str {
    let trimmed = altitude_raw.trim();
    let major = trimmed
        .split('.')
        .next()
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(0);
    match major {
        140_000..=149_999 => "Encryption / DRM",
        260_000..=289_999 => "Anti-Virus / Content Screener",
        320_000..=329_999 => "Anti-Virus / EDR",
        360_000..=389_999 => "Activity Monitor / DLP",
        180_000..=189_999 => "CF / Cloud Sync",
        _ => "FS Filter",
    }
}

fn infer_vendor_from_filter_name(name: &str) -> String {
    let low = name.to_ascii_lowercase();
    if let Some(sig) = match_security_process(&low) {
        return sig.vendor.to_string();
    }
    if low.contains("wdfilter") || low.contains("cldflt") || low.contains("bindflt") || low.contains("wcifs") {
        return "Microsoft".to_string();
    }
    if low.contains("v3") || low.contains("ahn") || low.contains("amon") {
        return "AhnLab".to_string();
    }
    if low.contains("fsd") || low.contains("f_drm") || low.contains("fasoo") {
        return "Fasoo".to_string();
    }
    if low.contains("ma") && low.contains("drm") {
        return "MarkAny".to_string();
    }
    if low.contains("sc_") || low.contains("softcamp") {
        return "Softcamp".to_string();
    }
    if low.contains("csagent") || low.contains("falcon") {
        return "CrowdStrike".to_string();
    }
    "Third-Party / OS".to_string()
}

#[cfg(windows)]
fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(windows)]
fn read_hklm_string(subkey: &str, value_name: &str) -> Option<String> {
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_LOCAL_MACHINE, KEY_READ,
        REG_EXPAND_SZ, REG_SZ,
    };

    let sub_w = to_wide_null(subkey);
    let val_w = to_wide_null(value_name);
    let mut hkey: HKEY = std::ptr::null_mut();
    unsafe {
        if RegOpenKeyExW(HKEY_LOCAL_MACHINE, sub_w.as_ptr(), 0, KEY_READ, &mut hkey) != 0 {
            return None;
        }
        let mut reg_type: u32 = 0;
        let mut byte_len: u32 = 0;
        let st = RegQueryValueExW(
            hkey,
            val_w.as_ptr(),
            std::ptr::null_mut(),
            &mut reg_type,
            std::ptr::null_mut(),
            &mut byte_len,
        );
        if st != 0 || byte_len == 0 || (reg_type != REG_SZ && reg_type != REG_EXPAND_SZ) {
            RegCloseKey(hkey);
            return None;
        }
        let mut buf = vec![0u16; (byte_len as usize / 2) + 1];
        let st2 = RegQueryValueExW(
            hkey,
            val_w.as_ptr(),
            std::ptr::null_mut(),
            &mut reg_type,
            buf.as_mut_ptr() as *mut u8,
            &mut byte_len,
        );
        RegCloseKey(hkey);
        if st2 != 0 {
            return None;
        }
        let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        let s = String::from_utf16_lossy(&buf[..end]).trim().to_string();
        if s.is_empty() {
            None
        } else {
            Some(s)
        }
    }
}

#[cfg(windows)]
fn enum_hklm_subkeys(subkey: &str) -> Vec<String> {
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegEnumKeyExW, RegOpenKeyExW, HKEY, HKEY_LOCAL_MACHINE, KEY_READ,
    };

    let sub_w = to_wide_null(subkey);
    let mut hkey: HKEY = std::ptr::null_mut();
    let mut out = Vec::new();
    unsafe {
        if RegOpenKeyExW(HKEY_LOCAL_MACHINE, sub_w.as_ptr(), 0, KEY_READ, &mut hkey) != 0 {
            return out;
        }
        let mut idx = 0u32;
        let mut buf = [0u16; 256];
        loop {
            let mut len = buf.len() as u32;
            let st = RegEnumKeyExW(
                hkey,
                idx,
                buf.as_mut_ptr(),
                &mut len,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            );
            if st != 0 {
                break;
            }
            idx += 1;
            out.push(String::from_utf16_lossy(&buf[..len as usize]));
        }
        RegCloseKey(hkey);
    }
    out
}

#[cfg(windows)]
fn parse_fltmc_output(stdout: &str) -> Vec<MinifilterInfo> {
    let mut out = Vec::new();
    for line in stdout.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("Filter") || trimmed.starts_with("---") {
            continue;
        }
        let parts: Vec<&str> = trimmed.split_whitespace().collect();
        // Typical format: FilterName  NumInstances  Altitude  Frame
        if parts.len() >= 3 {
            let name = parts[0];
            let alt = parts[2];
            if alt.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false) {
                out.push(MinifilterInfo {
                    service_name: name.to_string(),
                    display_name: name.to_string(),
                    altitude: alt.to_string(),
                    category: classify_minifilter_altitude(alt).to_string(),
                    vendor_hint: infer_vendor_from_filter_name(name),
                    source: "fltmc".to_string(),
                });
            }
        }
    }
    out
}

/// Read-only FS Minifilter inspection from HKLM\SYSTEM\CurrentControlSet\Services (works for standard users)
/// augmented with live `fltmc filters` when elevated.
#[cfg(windows)]
pub fn detect_minifilters(is_elevated: bool) -> Vec<MinifilterInfo> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let mut map: std::collections::HashMap<String, MinifilterInfo> =
        std::collections::HashMap::new();

    for svc in enum_hklm_subkeys(r"SYSTEM\CurrentControlSet\Services") {
        let inst_root = format!(r"SYSTEM\CurrentControlSet\Services\{}\Instances", svc);
        let instances = enum_hklm_subkeys(&inst_root);
        if instances.is_empty() {
            continue;
        }
        let mut altitude_found: Option<String> = None;
        for inst in instances {
            let inst_key = format!(r"{}\{}", inst_root, inst);
            if let Some(alt) = read_hklm_string(&inst_key, "Altitude") {
                altitude_found = Some(alt);
                break;
            }
        }
        if let Some(alt) = altitude_found {
            let svc_key = format!(r"SYSTEM\CurrentControlSet\Services\{}", svc);
            let display = read_hklm_string(&svc_key, "DisplayName").unwrap_or_else(|| svc.clone());
            let category = classify_minifilter_altitude(&alt).to_string();
            let vendor_hint = infer_vendor_from_filter_name(&svc);
            map.insert(
                svc.to_ascii_lowercase(),
                MinifilterInfo {
                    service_name: svc,
                    display_name: display,
                    altitude: alt,
                    category,
                    vendor_hint,
                    source: "registry".to_string(),
                },
            );
        }
    }

    if is_elevated {
        if let Ok(output) = std::process::Command::new("fltmc.exe")
            .arg("filters")
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        {
            if output.status.success() {
                let text = String::from_utf8_lossy(&output.stdout);
                for item in parse_fltmc_output(&text) {
                    let key = item.service_name.to_ascii_lowercase();
                    map.entry(key)
                        .and_modify(|existing| {
                            existing.source = "fltmc+registry".to_string();
                            existing.altitude = item.altitude.clone();
                        })
                        .or_insert(item);
                }
            }
        }
    }

    let mut list: Vec<MinifilterInfo> = map.into_values().collect();
    list.sort_by(|a, b| {
        let a_sec = a.category != "FS Filter";
        let b_sec = b.category != "FS Filter";
        b_sec
            .cmp(&a_sec)
            .then_with(|| a.altitude.cmp(&b.altitude))
            .then_with(|| a.service_name.cmp(&b.service_name))
    });
    list
}

#[cfg(not(windows))]
pub fn detect_minifilters(_is_elevated: bool) -> Vec<MinifilterInfo> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_known_korean_and_global_security_agents() {
        assert_eq!(
            match_security_process("f_drm_svc.exe").map(|s| s.category),
            Some("DRM")
        );
        assert_eq!(
            match_security_process("V3Svc.exe").map(|s| s.vendor),
            Some("AhnLab")
        );
        assert_eq!(
            match_security_process("ZSATunnel.exe").map(|s| s.category),
            Some("Proxy/SASE")
        );
        assert_eq!(
            match_security_process("SomansaDLP.exe").map(|s| s.category),
            Some("DLP")
        );
        assert!(match_security_process("notepad.exe").is_none());
    }

    #[test]
    fn classifies_microsoft_minifilter_altitudes() {
        assert_eq!(classify_minifilter_altitude("141000"), "Encryption / DRM");
        assert_eq!(classify_minifilter_altitude("328010"), "Anti-Virus / EDR");
        assert_eq!(
            classify_minifilter_altitude("365100"),
            "Activity Monitor / DLP"
        );
        assert_eq!(classify_minifilter_altitude("180451"), "CF / Cloud Sync");
    }
}
