use crate::cleaner::guard::is_hardcoded_protected;
use crate::doctor::cli_bridge::sanitize_text;
use crate::doctor::models::{
    AiCliInfo, BottleneckFinding, DoctorReport, GitRepoHealth, IoBenchResult, MinifilterInfo,
    NetworkProbeResult, RemediationItem, RemediationLogEntry, RemediationResult, SanitizeOptions,
    SecurityAgentInfo, SpawnBenchResult, SystemPressureSummary,
};
use crate::doctor::network_probe::inspect_and_export_corp_root_cas;
use crate::win::hardware;
use chrono::Utc;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn app_local_data_dir() -> PathBuf {
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        return PathBuf::from(local).join("SafeCleanC");
    }
    std::env::temp_dir().join("SafeCleanC")
}

pub fn remediation_log_path() -> PathBuf {
    app_local_data_dir().join("doctor_remediation_log.jsonl")
}

pub fn corp_ca_pem_path() -> PathBuf {
    app_local_data_dir().join("certs").join("corp-root-ca.pem")
}

fn append_remediation_log(entry: &RemediationLogEntry) {
    let path = remediation_log_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(line) = serde_json::to_string(entry) {
        if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&path) {
            let _ = writeln!(f, "{}", line);
        }
    }
}

pub fn read_remediation_log(limit: usize) -> Vec<RemediationLogEntry> {
    let path = remediation_log_path();
    let Ok(content) = fs::read_to_string(&path) else {
        return Vec::new();
    };
    let mut entries: Vec<RemediationLogEntry> = content
        .lines()
        .filter_map(|l| serde_json::from_str::<RemediationLogEntry>(l).ok())
        .collect();
    entries.reverse();
    entries.truncate(limit);
    entries
}

pub fn analyze_bottlenecks(
    system: &SystemPressureSummary,
    security_agents: &[SecurityAgentInfo],
    minifilters: &[MinifilterInfo],
    io: &IoBenchResult,
    spawn: &SpawnBenchResult,
    network: &NetworkProbeResult,
    ai_clis: &[AiCliInfo],
    git: Option<&GitRepoHealth>,
) -> (u8, String, Vec<BottleneckFinding>) {
    let mut penalty: i32 = 0;
    let mut findings = Vec::new();

    // 1. DRM extension hooking ratio (.ts vs .bin)
    if io.drm_extension_ratio >= 2.2 {
        let sev = if io.drm_extension_ratio >= 4.0 { "critical" } else { "high" };
        penalty += if sev == "critical" { 24 } else { 15 };
        findings.push(BottleneckFinding {
            id: "drm-extension-hook".to_string(),
            severity: sev.to_string(),
            category: "DRM / 파일 I/O".to_string(),
            title: format!(
                "소스 확장자(.ts) 파일 I/O가 .bin 대비 {:.1}배 느림 (DRM/AV 후킹 의심)",
                io.drm_extension_ratio
            ),
            evidence: format!(
                "TEMP .bin {:.1}ms / .ts {:.1}ms{}",
                io.temp_bin_ms,
                io.temp_code_ms,
                match (io.workspace_bin_ms, io.workspace_code_ms) {
                    (Some(wb), Some(wc)) => format!(" · 작업폴더 .bin {:.1}ms / .ts {:.1}ms", wb, wc),
                    _ => String::new(),
                }
            ),
            slowdown_factor: Some(io.drm_extension_ratio),
            recommendation:
                ".claudeignore/.geminiignore로 불필요한 탐색 차단 + 사내 IT팀에 개발 작업폴더·캐시 경로 실시간 감시 예외 신청"
                    .to_string(),
            related_remediation_id: Some("generate_ai_ignore_files".to_string()),
        });
    }

    // 2. Cloud sync / network workspace
    if io.workspace_is_cloud_sync || io.workspace_is_network {
        penalty += 18;
        findings.push(BottleneckFinding {
            id: "workspace-cloud-network".to_string(),
            severity: "high".to_string(),
            category: "작업 폴더 위치".to_string(),
            title: "작업 폴더가 클라우드 동기화(OneDrive) 또는 네트워크 경로에 위치함".to_string(),
            evidence: io.workspace_dir.clone().unwrap_or_default(),
            slowdown_factor: io.workspace_vs_temp_ratio,
            recommendation:
                "로컬 비동기화 경로(예: D:\\dev 또는 C:\\dev)로 작업 리포지토리를 이전하면 파일 잠금 및 동기화 지연을 즉시 해소할 수 있습니다."
                    .to_string(),
            related_remediation_id: None,
        });
    }

    // 3. Process spawn tax (EDR/AMSI callbacks)
    let worst_spawn = spawn
        .metrics
        .iter()
        .filter(|m| m.available)
        .max_by(|a, b| {
            a.slowdown_ratio
                .partial_cmp(&b.slowdown_ratio)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
    if let Some(ws) = worst_spawn {
        if ws.slowdown_ratio >= 2.5 {
            let sev = if ws.slowdown_ratio >= 5.0 { "critical" } else { "high" };
            penalty += if sev == "critical" { 20 } else { 12 };
            findings.push(BottleneckFinding {
                id: "process-spawn-tax".to_string(),
                severity: sev.to_string(),
                category: "프로세스 생성 (EDR/AMSI)".to_string(),
                title: format!(
                    "{} 기동이 기준 대비 {:.1}배 느림 ({:.0}ms)",
                    ws.label, ws.slowdown_ratio, ws.avg_ms
                ),
                evidence: format!(
                    "평균 {:.1}ms (최소 {:.1}ms / 최대 {:.1}ms, 기준 {:.0}ms)",
                    ws.avg_ms, ws.min_ms, ws.max_ms, ws.baseline_ms
                ),
                slowdown_factor: Some(ws.slowdown_ratio),
                recommendation:
                    "AI CLI가 매 턴 수십 번 호출하는 git/node/shell 기동이 지연됩니다. Git fsmonitor 활성화 및 IT팀 개발 도구 경로 예외 신청을 권장합니다."
                        .to_string(),
                related_remediation_id: Some("optimize_git_repo".to_string()),
            });
        }
    }

    // 4. PowerShell $PROFILE bloat
    if let Some(ov) = spawn.powershell_profile_overhead_ms {
        if ov >= 250.0 {
            penalty += 8;
            findings.push(BottleneckFinding {
                id: "ps-profile-overhead".to_string(),
                severity: "medium".to_string(),
                category: "셸 설정".to_string(),
                title: format!("PowerShell 사용자 프로필($PROFILE) 로딩이 +{:.0}ms 추가 지연 유발", ov),
                evidence: format!("PowerShell (-NoProfile 대비 +{:.1}ms 추가)", ov),
                slowdown_factor: None,
                recommendation:
                    "AI CLI 터미널 호출 시 비대화형 프로필 스킵(-NoProfile) 또는 무거운 모듈 지연 로딩(Lazy Load)을 적용하세요."
                        .to_string(),
                related_remediation_id: None,
            });
        }
    }

    // 5. NO_PROXY missing localhost / 127.0.0.1
    if network.proxy.missing_loopback_in_no_proxy {
        penalty += 15;
        findings.push(BottleneckFinding {
            id: "no-proxy-loopback".to_string(),
            severity: "high".to_string(),
            category: "프록시 설정".to_string(),
            title: "프록시 활성화 상태에서 NO_PROXY에 localhost/127.0.0.1 누락".to_string(),
            evidence: format!(
                "현재 NO_PROXY={:?}",
                network.proxy.env_no_proxy
            ),
            slowdown_factor: None,
            recommendation:
                "로컬 MCP 서버 및 OAuth 콜백이 사내 프록시로 빠져 10~30초 타임아웃을 유발합니다. 원클릭 자가 가속으로 즉시 보정 가능합니다."
                    .to_string(),
            related_remediation_id: Some("fix_no_proxy".to_string()),
        });
    }

    // 6. IPv6 corporate firewall blackhole trap
    let ipv6_hosts: Vec<&str> = network
        .endpoints
        .iter()
        .filter(|e| e.ipv6_trap_detected)
        .map(|e| e.host.as_str())
        .collect();
    if !ipv6_hosts.is_empty() {
        penalty += 14;
        findings.push(BottleneckFinding {
            id: "ipv6-blackhole".to_string(),
            severity: "high".to_string(),
            category: "네트워크 / DNS".to_string(),
            title: format!("IPv6 연결 지연/차단 함정 감지 ({}개 호스트)", ipv6_hosts.len()),
            evidence: format!("감지 호스트: {}", ipv6_hosts.join(", ")),
            slowdown_factor: None,
            recommendation:
                "NODE_OPTIONS=--dns-result-order=ipv4first 적용으로 Node 기반 AI CLI의 IPv6 타임아웃 대기를 즉시 제거할 수 있습니다."
                    .to_string(),
            related_remediation_id: Some("fix_node_ipv4_first".to_string()),
        });
    }

    // 7. SSL MITM Inspection & missing NODE_EXTRA_CA_CERTS
    let mitm_hosts: Vec<String> = network
        .endpoints
        .iter()
        .filter(|e| e.ssl_mitm_detected)
        .map(|e| format!("{} ({})", e.host, e.tls_issuer.as_deref().unwrap_or("Corp CA")))
        .collect();
    if !mitm_hosts.is_empty() || !network.proxy.corp_root_cas.is_empty() {
        let missing_ca_env = network.node_extra_ca_certs.is_none();
        penalty += if missing_ca_env { 14 } else { 6 };
        findings.push(BottleneckFinding {
            id: "ssl-mitm-inspection".to_string(),
            severity: if missing_ca_env { "high" } else { "medium" }.to_string(),
            category: "프록시 / SSL MITM".to_string(),
            title: if !mitm_hosts.is_empty() {
                "사내 SSL 복호화 프록시(MITM) 감지".to_string()
            } else {
                format!(
                    "Windows 신뢰 저장소에 사내 Root CA {}건 감지",
                    network.proxy.corp_root_cas.len()
                )
            },
            evidence: if !mitm_hosts.is_empty() {
                mitm_hosts.join(", ")
            } else {
                network.proxy.corp_root_cas.join(", ")
            },
            slowdown_factor: None,
            recommendation: if missing_ca_env {
                "NODE_EXTRA_CA_CERTS / SSL_CERT_FILE에 사내 공개 Root CA(.pem)를 연결해 TLS 재시도·인증서 오류를 제거하고, IT팀에 AI API SSE 스트리밍 버퍼링 해제를 요청하세요."
                    .to_string()
            } else {
                "사내 CA 환경변수는 연결되어 있으나 SSL 검사 프록시로 인한 스트리밍 버퍼링 지연이 발생할 수 있습니다."
                    .to_string()
            },
            related_remediation_id: Some("export_corp_ca_bundle".to_string()),
        });
    }

    // 8. Keep-Alive broken
    let broken_ka: Vec<&str> = network
        .endpoints
        .iter()
        .filter(|e| e.keep_alive_reused == Some(false) && e.second_request_ms.unwrap_or(0.0) > 250.0)
        .map(|e| e.host.as_str())
        .collect();
    if !broken_ka.is_empty() {
        penalty += 10;
        findings.push(BottleneckFinding {
            id: "keep-alive-broken".to_string(),
            severity: "medium".to_string(),
            category: "프록시 / 연결 재사용".to_string(),
            title: format!("HTTP Keep-Alive 재사용 저하 감지 ({}개 호스트)", broken_ka.len()),
            evidence: format!("2차 요청도 1차와 유사하게 지연: {}", broken_ka.join(", ")),
            slowdown_factor: None,
            recommendation:
                "사내 프록시가 매 요청마다 TLS 핸드셰이크를 재수행하거나 연결을 조기 종료할 수 있습니다. IT 예외 티켓에 반영하세요."
                    .to_string(),
            related_remediation_id: None,
        });
    }

    // 9. Git & AI ignore optimization missing
    if let Some(g) = git {
        if g.is_git_repo && (g.fscache != Some(true) || g.fsmonitor != Some(true)) {
            penalty += 7;
            findings.push(BottleneckFinding {
                id: "git-unoptimized".to_string(),
                severity: "medium".to_string(),
                category: "Git / 워크스페이스".to_string(),
                title: "작업 리포지토리 Git Windows 고속화 설정 미적용".to_string(),
                evidence: format!(
                    "fscache={:?}, preloadIndex={:?}, untrackedCache={:?}, fsmonitor={:?}",
                    g.fscache, g.preload_index, g.untracked_cache, g.fsmonitor
                ),
                slowdown_factor: None,
                recommendation:
                    "core.fscache/preloadIndex/untrackedCache/fsmonitor를 켜면 백신·DRM 환경에서 git status가 수 배 빨라집니다."
                        .to_string(),
                related_remediation_id: Some("optimize_git_repo".to_string()),
            });
        }
        if !g.heavy_dirs_present.is_empty() && (!g.has_claude_ignore || !g.has_gemini_ignore) {
            penalty += 6;
            findings.push(BottleneckFinding {
                id: "missing-ai-ignore".to_string(),
                severity: "medium".to_string(),
                category: "AI CLI 탐색 최적화".to_string(),
                title: format!(
                    "대용량 폴더({}) 존재하나 AI CLI ignore 파일 미구성",
                    g.heavy_dirs_present.join(", ")
                ),
                evidence: format!(
                    ".claudeignore={}, .geminiignore={}, .codexignore={}",
                    g.has_claude_ignore, g.has_gemini_ignore, g.has_codex_ignore
                ),
                slowdown_factor: None,
                recommendation:
                    ".claudeignore/.geminiignore/.codexignore를 생성해 대용량 빌드/의존성 폴더의 불필요한 백신 스캔 폭탄을 차단하세요."
                        .to_string(),
                related_remediation_id: Some("generate_ai_ignore_files".to_string()),
            });
        }
    }

    // 10. System pressure (synergy with SafeCleanC!)
    if system.c_drive_low || system.ram_usage_percent >= 85.0 {
        penalty += 10;
        findings.push(BottleneckFinding {
            id: "system-resource-pressure".to_string(),
            severity: "medium".to_string(),
            category: "디스크 / 메모리 압박".to_string(),
            title: format!(
                "시스템 자원 압박 (C: 여유 {:.1}GB · RAM {:.0}%)",
                system.c_drive_free_bytes as f64 / 1_073_741_824.0,
                system.ram_usage_percent
            ),
            evidence: format!(
                "pagefile 총 {:.1}GB — SSD 쓰기 증폭 또는 페이징 스와핑 가능",
                system.pagefile_total_bytes as f64 / 1_073_741_824.0
            ),
            slowdown_factor: None,
            recommendation:
                "SafeCleanC(C: 드라이브 클리너) 모듈로 이동해 C: 여유 공간을 40GB+로 확보하세요."
                    .to_string(),
            related_remediation_id: None,
        });
    }

    // Informational summary of active security stack
    let sec_filter_count = minifilters.iter().filter(|m| m.category != "FS Filter").count();
    if !security_agents.is_empty() || sec_filter_count > 0 {
        findings.push(BottleneckFinding {
            id: "security-stack-info".to_string(),
            severity: "info".to_string(),
            category: "보안 스택 현황".to_string(),
            title: format!(
                "보안 에이전트 {}개 · 파일시스템 보안 Minifilter {}개 상주 중",
                security_agents.len(),
                sec_filter_count
            ),
            evidence: security_agents
                .iter()
                .take(4)
                .map(|a| format!("{}({})", a.product_name, a.category))
                .collect::<Vec<_>>()
                .join(", "),
            slowdown_factor: None,
            recommendation:
                "보안 에이전트 임의 중지는 금지됩니다. 아래 자가 가속 프리셋과 IT 예외 신청서로 합법적으로 마찰을 최소화하세요."
                    .to_string(),
            related_remediation_id: None,
        });
    }

    if ai_clis.iter().any(|c| c.available && c.is_cmd_shim) {
        findings.push(BottleneckFinding {
            id: "npm-cmd-shim".to_string(),
            severity: "info".to_string(),
            category: "AI CLI 런타임".to_string(),
            title: "일부 AI CLI가 npm .cmd 래퍼로 설치됨".to_string(),
            evidence: ai_clis
                .iter()
                .filter(|c| c.available && c.is_cmd_shim)
                .map(|c| c.name.clone())
                .collect::<Vec<_>>()
                .join(", "),
            slowdown_factor: None,
            recommendation:
                "npx 매 실행 호출은 피하고 글로벌 설치 또는 네이티브 바이너리 사용을 권장합니다."
                    .to_string(),
            related_remediation_id: None,
        });
    }

    let score = (100 - penalty).clamp(5, 100) as u8;
    let grade = match score {
        80..=100 => "쾌적",
        60..=79 => "보통",
        40..=59 => "느림 (개선 권장)",
        _ => "심각한 병목",
    }
    .to_string();

    (score, grade, findings)
}

pub fn list_remediations(report: &DoctorReport) -> Vec<RemediationItem> {
    let cur_no_proxy = hardware::read_hkcu_env_var("NO_PROXY");
    let no_proxy_ok = cur_no_proxy
        .as_deref()
        .map(|v| {
            let low = v.to_ascii_lowercase();
            low.contains("localhost") && low.contains("127.0.0.1")
        })
        .unwrap_or(false);

    let cur_node_opts = hardware::read_hkcu_env_var("NODE_OPTIONS");
    let ipv4_ok = cur_node_opts
        .as_deref()
        .map(|v| v.contains("--dns-result-order=ipv4first"))
        .unwrap_or(false);

    let cur_ca = hardware::read_hkcu_env_var("NODE_EXTRA_CA_CERTS");
    let ca_pem = corp_ca_pem_path();
    let has_corp_ca = !report.network.proxy.corp_root_cas.is_empty()
        || report.network.endpoints.iter().any(|e| e.ssl_mitm_detected);

    let git_ok = report
        .git_health
        .as_ref()
        .map(|g| {
            g.fscache == Some(true)
                && g.preload_index == Some(true)
                && g.untracked_cache == Some(true)
                && g.fsmonitor == Some(true)
        })
        .unwrap_or(false);

    let ignore_ok = report
        .git_health
        .as_ref()
        .map(|g| g.has_claude_ignore && g.has_gemini_ignore && g.has_codex_ignore)
        .unwrap_or(false);

    let ws_label = report
        .io_bench
        .workspace_dir
        .clone()
        .unwrap_or_else(|| "(작업 폴더 미지정)".to_string());

    let mut items = vec![
        RemediationItem {
            id: "fix_no_proxy".to_string(),
            title: "NO_PROXY 루프백(localhost,127.0.0.1,::1) 보정".to_string(),
            description: "로컬 MCP 서버 및 OAuth 콜백이 사내 프록시로 빠져 타임아웃되는 현상을 차단합니다.".to_string(),
            category: "프록시 최적화".to_string(),
            target_preview: "HKCU\\Environment\\NO_PROXY".to_string(),
            already_applied: no_proxy_ok,
            safe_auto_apply: true,
            rollback_supported: true,
            detail_before: cur_no_proxy.clone(),
            detail_after: merge_csv_tokens(cur_no_proxy.as_deref(), &["localhost", "127.0.0.1", "::1"]),
        },
        RemediationItem {
            id: "fix_node_ipv4_first".to_string(),
            title: "Node.js IPv4 우선 DNS 설정 (IPv6 블랙홀 차단)".to_string(),
            description: "사내 방화벽이 IPv6를 차단할 때 Node 기반 AI CLI가 5~15초 대기하는 현상을 제거합니다.".to_string(),
            category: "네트워크 최적화".to_string(),
            target_preview: "HKCU\\Environment\\NODE_OPTIONS".to_string(),
            already_applied: ipv4_ok,
            safe_auto_apply: true,
            rollback_supported: true,
            detail_before: cur_node_opts.clone(),
            detail_after: merge_space_flag(cur_node_opts.as_deref(), "--dns-result-order=ipv4first"),
        },
    ];

    if has_corp_ca {
        items.push(RemediationItem {
            id: "export_corp_ca_bundle".to_string(),
            title: "Windows 사내 공개 Root CA(.pem) 추출 및 Node/Python 연결".to_string(),
            description: "Windows 신뢰 저장소의 공개 X.509 사내 Root CA만 안전하게 .pem으로 내보내 NODE_EXTRA_CA_CERTS / SSL_CERT_FILE에 연결합니다.".to_string(),
            category: "SSL 인증서".to_string(),
            target_preview: ca_pem.to_string_lossy().to_string(),
            already_applied: cur_ca.is_some() && ca_pem.is_file(),
            safe_auto_apply: true,
            rollback_supported: true,
            detail_before: cur_ca,
            detail_after: ca_pem.to_string_lossy().to_string(),
        });
    }

    items.push(RemediationItem {
        id: "optimize_git_repo".to_string(),
        title: "작업 리포지토리 Git Windows 고속화 프리셋 적용".to_string(),
        description: "core.fscache, preloadIndex, untrackedCache, fsmonitor를 활성화해 백신·DRM 하에서 git status 속도를 대폭 개선합니다.".to_string(),
        category: "Git / I·O".to_string(),
        target_preview: ws_label.clone(),
        already_applied: git_ok,
        safe_auto_apply: report.git_health.as_ref().map(|g| g.is_git_repo).unwrap_or(false),
        rollback_supported: false,
        detail_before: None,
        detail_after: "core.fscache=true, preloadIndex=true, untrackedCache=true, fsmonitor=true".to_string(),
    });

    items.push(RemediationItem {
        id: "generate_ai_ignore_files".to_string(),
        title: ".claudeignore / .geminiignore / .codexignore 자동 생성".to_string(),
        description: "node_modules, target, dist, .venv 등 대용량 폴더 탐색을 차단해 백신·DRM 스캔 폭탄을 예방합니다 (기존 파일은 .bak 백업 후 안전 병합).".to_string(),
        category: "AI CLI 탐색".to_string(),
        target_preview: ws_label,
        already_applied: ignore_ok,
        safe_auto_apply: report.io_bench.workspace_dir.is_some(),
        rollback_supported: false,
        detail_before: None,
        detail_after: "node_modules/, target/, dist/, build/, .venv/, *.lock, *.min.js".to_string(),
    });

    items
}

fn merge_csv_tokens(existing: Option<&str>, required: &[&str]) -> String {
    let mut parts: Vec<String> = existing
        .unwrap_or("")
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    for req in required {
        if !parts.iter().any(|p| p.eq_ignore_ascii_case(req)) {
            parts.push((*req).to_string());
        }
    }
    parts.join(",")
}

fn merge_space_flag(existing: Option<&str>, flag: &str) -> String {
    let cur = existing.unwrap_or("").trim();
    if cur.is_empty() {
        flag.to_string()
    } else if cur.contains(flag) {
        cur.to_string()
    } else {
        format!("{} {}", cur, flag)
    }
}

pub fn apply_remediation(
    action_id: &str,
    workspace_dir: Option<&Path>,
) -> Result<RemediationResult, String> {
    match action_id {
        "fix_no_proxy" => {
            let prev = hardware::read_hkcu_env_var("NO_PROXY");
            let next = merge_csv_tokens(prev.as_deref(), &["localhost", "127.0.0.1", "::1"]);
            hardware::set_hkcu_env_var("NO_PROXY", &next)?;
            append_remediation_log(&RemediationLogEntry {
                timestamp: Utc::now().to_rfc3339(),
                id: action_id.to_string(),
                action: "HKCU:NO_PROXY".to_string(),
                previous_value: prev.clone(),
                new_value: Some(next.clone()),
                rolled_back: false,
            });
            Ok(RemediationResult {
                id: action_id.to_string(),
                success: true,
                message: "NO_PROXY에 로컬 루프백 주소를 추가했습니다. 새 터미널부터 즉시 반영됩니다."
                    .to_string(),
                previous_value: prev,
                new_value: Some(next),
            })
        }
        "fix_node_ipv4_first" => {
            let prev = hardware::read_hkcu_env_var("NODE_OPTIONS");
            let next = merge_space_flag(prev.as_deref(), "--dns-result-order=ipv4first");
            hardware::set_hkcu_env_var("NODE_OPTIONS", &next)?;
            append_remediation_log(&RemediationLogEntry {
                timestamp: Utc::now().to_rfc3339(),
                id: action_id.to_string(),
                action: "HKCU:NODE_OPTIONS".to_string(),
                previous_value: prev.clone(),
                new_value: Some(next.clone()),
                rolled_back: false,
            });
            Ok(RemediationResult {
                id: action_id.to_string(),
                success: true,
                message: "NODE_OPTIONS에 --dns-result-order=ipv4first를 적용했습니다. 새 터미널부터 반영됩니다."
                    .to_string(),
                previous_value: prev,
                new_value: Some(next),
            })
        }
        "export_corp_ca_bundle" => {
            let (names, pem) = inspect_and_export_corp_root_cas();
            if pem.trim().is_empty() {
                return Err("Windows ROOT 저장소에서 사내 프록시 공개 CA를 찾지 못했습니다.".to_string());
            }
            let pem_path = corp_ca_pem_path();
            if let Some(parent) = pem_path.parent() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("인증서 폴더 생성 실패: {}", e))?;
            }
            fs::write(&pem_path, pem.as_bytes())
                .map_err(|e| format!("CA 번들 저장 실패: {}", e))?;
            let path_str = pem_path.to_string_lossy().to_string();
            let prev = hardware::read_hkcu_env_var("NODE_EXTRA_CA_CERTS");
            hardware::set_hkcu_env_var("NODE_EXTRA_CA_CERTS", &path_str)?;
            let _ = hardware::set_hkcu_env_var("SSL_CERT_FILE", &path_str);
            append_remediation_log(&RemediationLogEntry {
                timestamp: Utc::now().to_rfc3339(),
                id: action_id.to_string(),
                action: "HKCU:NODE_EXTRA_CA_CERTS".to_string(),
                previous_value: prev.clone(),
                new_value: Some(path_str.clone()),
                rolled_back: false,
            });
            Ok(RemediationResult {
                id: action_id.to_string(),
                success: true,
                message: format!(
                    "공개 사내 Root CA {}건({})을 .pem으로 추출하고 NODE_EXTRA_CA_CERTS / SSL_CERT_FILE에 연결했습니다.",
                    names.len(),
                    names.join(", ")
                ),
                previous_value: prev,
                new_value: Some(path_str),
            })
        }
        "optimize_git_repo" => {
            let ws = workspace_dir.ok_or_else(|| "작업 폴더를 먼저 지정해주세요.".to_string())?;
            if !ws.join(".git").exists() {
                return Err("지정된 폴더가 Git 리포지토리가 아닙니다.".to_string());
            }
            let pairs = [
                ("core.fscache", "true"),
                ("core.preloadIndex", "true"),
                ("core.untrackedCache", "true"),
                ("core.fsmonitor", "true"),
            ];
            for (k, v) in pairs {
                let mut cmd = Command::new("git");
                cmd.args(["config", "--local", k, v])
                    .current_dir(ws)
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::piped());
                #[cfg(windows)]
                {
                    cmd.creation_flags(CREATE_NO_WINDOW);
                }
                let out = cmd.output().map_err(|e| format!("git config 실패: {}", e))?;
                if !out.status.success() {
                    return Err(format!(
                        "git config {} 적용 실패: {}",
                        k,
                        String::from_utf8_lossy(&out.stderr)
                    ));
                }
            }
            append_remediation_log(&RemediationLogEntry {
                timestamp: Utc::now().to_rfc3339(),
                id: action_id.to_string(),
                action: format!("GIT_CONFIG:{}", ws.display()),
                previous_value: None,
                new_value: Some("fscache+preloadIndex+untrackedCache+fsmonitor=true".to_string()),
                rolled_back: false,
            });
            Ok(RemediationResult {
                id: action_id.to_string(),
                success: true,
                message: "작업 리포지토리에 Git Windows 고속화 4종 설정을 적용했습니다.".to_string(),
                previous_value: None,
                new_value: Some("fscache+preloadIndex+untrackedCache+fsmonitor=true".to_string()),
            })
        }
        "generate_ai_ignore_files" => {
            let ws = workspace_dir.ok_or_else(|| "작업 폴더를 먼저 지정해주세요.".to_string())?;
            if !ws.exists() || !ws.is_dir() || is_hardcoded_protected(ws) {
                return Err("안전 정책상 허용되지 않는 작업 폴더 경로입니다.".to_string());
            }
            let required_patterns = [
                "node_modules/",
                "target/",
                "dist/",
                "build/",
                ".venv/",
                "__pycache__/",
                ".next/",
                "*.lock",
                "*.min.js",
                "*.map",
            ];
            let targets = [".claudeignore", ".geminiignore", ".codexignore"];
            let mut updated = Vec::new();
            for fname in targets {
                let p = ws.join(fname);
                let existing = if p.is_file() {
                    let content = fs::read_to_string(&p).unwrap_or_default();
                    let bak = ws.join(format!("{}.bak", fname));
                    if !bak.exists() {
                        let _ = fs::write(&bak, &content);
                    }
                    content
                } else {
                    String::new()
                };
                let mut next = existing.clone();
                if !next.is_empty() && !next.ends_with('\n') {
                    next.push('\n');
                }
                let mut added = 0usize;
                for pat in required_patterns {
                    if !existing.lines().any(|l| l.trim() == pat) {
                        if added == 0 && !existing.contains("# DevWorkstation Suite AI Speed Ignore") {
                            next.push_str("# DevWorkstation Suite AI Speed Ignore\n");
                        }
                        next.push_str(pat);
                        next.push('\n');
                        added += 1;
                    }
                }
                if added > 0 || !p.is_file() {
                    fs::write(&p, next.as_bytes())
                        .map_err(|e| format!("{} 저장 실패: {}", fname, e))?;
                    updated.push(fname.to_string());
                }
            }
            Ok(RemediationResult {
                id: action_id.to_string(),
                success: true,
                message: format!(
                    "AI CLI ignore 파일 반영 완료: {}",
                    if updated.is_empty() {
                        "이미 모든 패턴이 적용되어 있습니다.".to_string()
                    } else {
                        updated.join(", ")
                    }
                ),
                previous_value: None,
                new_value: Some(updated.join(", ")),
            })
        }
        other => Err(format!("알 수 없는 자가 가속 ID: {}", other)),
    }
}

pub fn rollback_remediation(entry_timestamp: &str) -> Result<RemediationResult, String> {
    let logs = read_remediation_log(200);
    let entry = logs
        .into_iter()
        .find(|e| e.timestamp == entry_timestamp)
        .ok_or_else(|| "해당 적용 이력을 찾을 수 없습니다.".to_string())?;

    let env_key = entry
        .action
        .strip_prefix("HKCU:")
        .ok_or_else(|| "해당 항목은 자동 HKCU 롤백 대상이 아닙니다.".to_string())?;

    match &entry.previous_value {
        Some(prev) => hardware::set_hkcu_env_var(env_key, prev)?,
        None => hardware::delete_hkcu_env_var(env_key)?,
    }

    append_remediation_log(&RemediationLogEntry {
        timestamp: Utc::now().to_rfc3339(),
        id: entry.id.clone(),
        action: format!("ROLLBACK:{}", entry.action),
        previous_value: entry.new_value.clone(),
        new_value: entry.previous_value.clone(),
        rolled_back: true,
    });

    Ok(RemediationResult {
        id: entry.id,
        success: true,
        message: format!("HKCU\\Environment\\{} 값을 이전 상태로 복원했습니다.", env_key),
        previous_value: entry.new_value,
        new_value: entry.previous_value,
    })
}

pub fn generate_it_exclusion_ticket(report: &DoctorReport, opts: &SanitizeOptions) -> String {
    let mut md = String::with_capacity(2400);
    md.push_str("# [IT/보안팀 요청] SW 개발 생산성 확보를 위한 최소 범위 보안 예외 신청서\n\n");
    md.push_str("## 1. 요청 배경 및 실측 요약\n");
    md.push_str(&format!(
        "- 측정 일시: {}\n- 현재 개발환경 AI CLI 쾌적도 점수: **{}/100 ({})**\n",
        report.generated_at, report.comfort_score, report.summary_grade
    ));
    md.push_str("- 본 요청은 보안 프로그램 중지/해제가 아닌, **로컬 개발 빌드·캐시 폴더 및 허용된 AI API 도메인에 한정된 최소 범위 예외**를 신청하는 건입니다.\n\n");

    md.push_str("## 2. 객관적 병목 실측 근거\n");
    md.push_str(&format!(
        "- **소형 소스 파일 I/O (DRM/AV 확장자 후킹 영향)**: `.bin` {:.1}ms vs `.ts` {:.1}ms (**{:.2}x 지연**)\n",
        report.io_bench.temp_bin_ms, report.io_bench.temp_code_ms, report.io_bench.drm_extension_ratio
    ));
    if let (Some(wb), Some(wc)) = (report.io_bench.workspace_bin_ms, report.io_bench.workspace_code_ms) {
        md.push_str(&format!(
            "- **작업 폴더 I/O**: `.bin` {:.1}ms vs `.ts` {:.1}ms\n",
            wb, wc
        ));
    }
    for m in report.spawn_bench.metrics.iter().filter(|m| m.available && m.slowdown_ratio >= 2.0) {
        md.push_str(&format!(
            "- **프로세스 생성 지연 ({})**: 평균 {:.1}ms (표준 기준 {:.0}ms 대비 **{:.2}x**)\n",
            m.label, m.avg_ms, m.baseline_ms, m.slowdown_ratio
        ));
    }
    if !report.io_bench.culprit_spikes.is_empty() {
        let top_sec: Vec<String> = report
            .io_bench
            .culprit_spikes
            .iter()
            .filter(|p| p.security_category.is_some())
            .take(3)
            .map(|p| format!("{} (CPU {}ms / IO {} ops)", p.name, p.cpu_delta_ms, p.io_ops_delta))
            .collect();
        if !top_sec.is_empty() {
            md.push_str(&format!(
                "- **I/O 벤치마크 중 스파이크 보안 프로세스**: {}\n",
                top_sec.join(", ")
            ));
        }
    }
    let mitm_count = report.network.endpoints.iter().filter(|e| e.ssl_mitm_detected).count();
    if mitm_count > 0 {
        md.push_str(&format!(
            "- **네트워크/프록시**: AI API 엔드포인트 {}곳에서 SSL 복호화 검사(MITM) 및 스트리밍 지연 확인\n",
            mitm_count
        ));
    }

    md.push_str("\n## 3. 최소 범위 예외 요청 항목\n");
    md.push_str("1. **실시간 파일 감시(AV/EDR) 개발 캐시·빌드 산출물 경로 예외**:\n");
    if let Some(ws) = &report.io_bench.workspace_dir {
        md.push_str(&format!("   - 작업 리포지토리 내 빌드/의존성 폴더: `{}\\node_modules`, `{}\\target`, `{}\\dist`\n", ws, ws, ws));
    }
    md.push_str("   - 개발 패키지 캐시: `%LOCALAPPDATA%\\npm-cache`, `%USERPROFILE%\\.cargo`, `%LOCALAPPDATA%\\uv\\cache`\n");
    md.push_str("2. **프록시 / SWG 스트리밍 버퍼링 해제 (사내 승인 AI API 대상)**:\n");
    md.push_str("   - `api.anthropic.com`, `generativelanguage.googleapis.com`, `api.openai.com` 에 대해 `text/event-stream`(SSE) 응답 버퍼링 비활성화 및 HTTP Keep-Alive 유지\n");

    md.push_str("\n## 4. 보안 준수 확약\n");
    md.push_str("- 외부 유출 방지 정책(DLP) 및 사내 인증/감사 로깅은 그대로 유지하며, 개발자 임의로 보안 에이전트를 조작하지 않습니다.\n");

    let (sanitized, _, _) = sanitize_text(
        &md,
        opts,
        &[],
        report.io_bench.workspace_dir.as_deref(),
    );
    sanitized
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_no_proxy_and_node_options_idempotently() {
        assert_eq!(
            merge_csv_tokens(Some(".corp.local,localhost"), &["localhost", "127.0.0.1", "::1"]),
            ".corp.local,localhost,127.0.0.1,::1"
        );
        assert_eq!(
            merge_space_flag(Some("--max-old-space-size=4096"), "--dns-result-order=ipv4first"),
            "--max-old-space-size=4096 --dns-result-order=ipv4first"
        );
        assert_eq!(
            merge_space_flag(Some("--dns-result-order=ipv4first"), "--dns-result-order=ipv4first"),
            "--dns-result-order=ipv4first"
        );
    }
}
