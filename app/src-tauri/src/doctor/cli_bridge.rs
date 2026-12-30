use crate::doctor::models::{
    AiAdvisorChunk, AiCliInfo, DoctorReport, GitRepoHealth, SanitizeOptions,
    SanitizedPromptPreview,
};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

const FORBIDDEN_SHELL_CHARS: &[char] = &['&', '|', ';', '<', '>', '`', '$', '%', '!', '\r', '\n'];

/// Strictly validates executable/command strings against shell metacharacter injection.
pub fn validate_no_shell_metachars(input: &str) -> Result<(), String> {
    if input.trim().is_empty() {
        return Err("명령어가 비어 있습니다.".to_string());
    }
    for ch in FORBIDDEN_SHELL_CHARS {
        if input.contains(*ch) {
            return Err(format!(
                "보안 정책 위반: 셸 메타문자 '{}'가 포함된 명령어는 실행할 수 없습니다.",
                ch
            ));
        }
    }
    Ok(())
}

fn candidate_search_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(path_var) = std::env::var("PATH") {
        for p in std::env::split_paths(&path_var) {
            if p.exists() {
                dirs.push(p);
            }
        }
    }
    if let Ok(appdata) = std::env::var("APPDATA") {
        let npm_dir = PathBuf::from(&appdata).join("npm");
        if npm_dir.exists() && !dirs.contains(&npm_dir) {
            dirs.push(npm_dir);
        }
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        let progs = PathBuf::from(&local).join("Programs");
        if progs.exists() && !dirs.contains(&progs) {
            dirs.push(progs);
        }
    }
    if let Ok(profile) = std::env::var("USERPROFILE") {
        let local_bin = PathBuf::from(&profile).join(".local").join("bin");
        if local_bin.exists() && !dirs.contains(&local_bin) {
            dirs.push(local_bin);
        }
    }
    dirs
}

pub fn resolve_executable_in_path(name: &str) -> Option<PathBuf> {
    let p = Path::new(name);
    if p.is_absolute() && p.is_file() {
        return Some(p.to_path_buf());
    }
    let exts = [".exe", ".cmd", ".bat", ""];
    for dir in candidate_search_dirs() {
        for ext in &exts {
            let cand = dir.join(format!("{}{}", name, ext));
            if cand.is_file() {
                return Some(cand);
            }
        }
    }
    None
}

fn probe_cli_version(resolved: &Path, is_cmd_shim: bool) -> Option<String> {
    let mut cmd = if is_cmd_shim {
        let mut c = Command::new("cmd.exe");
        c.args(["/D", "/Q", "/C"])
            .arg(resolved)
            .arg("--version");
        c
    } else {
        let mut c = Command::new(resolved);
        c.arg("--version");
        c
    };
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let out = cmd.output().ok()?;
    let combined = if !out.stdout.is_empty() {
        String::from_utf8_lossy(&out.stdout).to_string()
    } else {
        String::from_utf8_lossy(&out.stderr).to_string()
    };
    let line = combined.lines().next()?.trim().to_string();
    if line.is_empty() {
        None
    } else {
        Some(line.chars().take(80).collect())
    }
}

pub fn detect_ai_clis() -> Vec<AiCliInfo> {
    let specs = [
        ("claude", "Claude Code CLI", "claude"),
        ("gemini", "Gemini CLI", "gemini"),
        ("codex", "OpenAI Codex CLI", "codex"),
    ];
    let has_rg = resolve_executable_in_path("rg").is_some();

    specs
        .iter()
        .map(|(id, name, bin)| {
            let resolved = resolve_executable_in_path(bin);
            let is_cmd_shim = resolved
                .as_ref()
                .and_then(|p| p.extension())
                .map(|e| {
                    let s = e.to_string_lossy().to_ascii_lowercase();
                    s == "cmd" || s == "bat"
                })
                .unwrap_or(false);
            let mut issues = Vec::new();
            let version = resolved
                .as_ref()
                .and_then(|p| probe_cli_version(p, is_cmd_shim));
            if is_cmd_shim {
                issues.push(
                    "npm .cmd 래퍼로 실행됨 (호출마다 cmd.exe + node.exe 2중 기동 오버헤드 발생)"
                        .to_string(),
                );
            }
            if !has_rg {
                issues.push(
                    "ripgrep(rg) 미감지 — 코드 검색 시 fallback 탐색으로 파일 I/O 부하 증가 가능"
                        .to_string(),
                );
            }
            AiCliInfo {
                id: id.to_string(),
                name: name.to_string(),
                command: bin.to_string(),
                resolved_path: resolved.as_ref().map(|p| p.to_string_lossy().to_string()),
                is_cmd_shim,
                version,
                available: resolved.is_some(),
                issues,
            }
        })
        .collect()
}

fn read_git_bool(repo: &Path, key: &str) -> Option<bool> {
    let mut cmd = Command::new("git");
    cmd.args(["config", "--get", key])
        .current_dir(repo)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let out = cmd.output().ok()?;
    if !out.status.success() {
        return None;
    }
    let val = String::from_utf8_lossy(&out.stdout).trim().to_ascii_lowercase();
    match val.as_str() {
        "true" | "1" | "yes" => Some(true),
        "false" | "0" | "no" => Some(false),
        _ => None,
    }
}

pub fn inspect_git_repo_health(workspace_dir: Option<&Path>) -> Option<GitRepoHealth> {
    let ws = workspace_dir?;
    if !ws.exists() || !ws.is_dir() {
        return None;
    }
    let is_git_repo = ws.join(".git").exists();
    let heavy_candidates = ["node_modules", "target", "dist", "build", ".venv", ".next"];
    let mut heavy_dirs_present = Vec::new();
    for dir in heavy_candidates {
        if ws.join(dir).is_dir() {
            heavy_dirs_present.push(dir.to_string());
        }
    }

    Some(GitRepoHealth {
        repo_path: ws.to_string_lossy().to_string(),
        is_git_repo,
        fscache: if is_git_repo { read_git_bool(ws, "core.fscache") } else { None },
        preload_index: if is_git_repo { read_git_bool(ws, "core.preloadIndex") } else { None },
        untracked_cache: if is_git_repo { read_git_bool(ws, "core.untrackedCache") } else { None },
        fsmonitor: if is_git_repo { read_git_bool(ws, "core.fsmonitor") } else { None },
        has_claude_ignore: ws.join(".claudeignore").is_file(),
        has_gemini_ignore: ws.join(".geminiignore").is_file(),
        has_codex_ignore: ws.join(".codexignore").is_file(),
        heavy_dirs_present,
    })
}

fn replace_case_insensitive(text: &str, needle: &str, replacement: &str) -> (String, usize) {
    if needle.len() < 2 {
        return (text.to_string(), 0);
    }
    let low_text = text.to_ascii_lowercase();
    let low_needle = needle.to_ascii_lowercase();
    let mut out = String::with_capacity(text.len());
    let mut count = 0usize;
    let mut cursor = 0usize;

    while let Some(rel) = low_text[cursor..].find(&low_needle) {
        let abs = cursor + rel;
        out.push_str(&text[cursor..abs]);
        out.push_str(replacement);
        cursor = abs + needle.len();
        count += 1;
    }
    out.push_str(&text[cursor..]);
    (out, count)
}

fn scrub_token_prefix(text: &str, prefix: &str, min_tail: usize, label: &str) -> (String, usize) {
    let mut out = String::with_capacity(text.len());
    let bytes = text.as_bytes();
    let mut i = 0usize;
    let mut count = 0usize;

    while i < text.len() {
        if text[i..].starts_with(prefix) {
            let mut j = i + prefix.len();
            while j < bytes.len()
                && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'_' || bytes[j] == b'-')
            {
                j += 1;
            }
            if j - (i + prefix.len()) >= min_tail {
                out.push_str(label);
                count += 1;
                i = j;
                continue;
            }
        }
        if let Some(ch) = text[i..].chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    (out, count)
}

fn scrub_bearer_tokens(text: &str) -> (String, usize) {
    let mut out = String::with_capacity(text.len());
    let mut count = 0usize;
    let mut cursor = 0usize;
    let low = text.to_ascii_lowercase();

    while let Some(rel) = low[cursor..].find("bearer ") {
        let abs = cursor + rel;
        out.push_str(&text[cursor..abs]);
        out.push_str("Bearer <REDACTED_TOKEN>");
        let mut j = abs + 7;
        let bytes = text.as_bytes();
        while j < bytes.len() && !bytes[j].is_ascii_whitespace() && bytes[j] != b'"' && bytes[j] != b'\'' {
            j += 1;
        }
        cursor = j;
        count += 1;
    }
    out.push_str(&text[cursor..]);
    (out, count)
}

fn scrub_url_credentials(text: &str) -> (String, usize) {
    let mut out = String::with_capacity(text.len());
    let mut count = 0usize;
    let mut cursor = 0usize;

    while let Some(rel) = text[cursor..].find("://") {
        let scheme_end = cursor + rel + 3;
        out.push_str(&text[cursor..scheme_end]);
        let rest = &text[scheme_end..];
        let token_end = rest
            .find(|c: char| c.is_whitespace() || c == '"' || c == '\'' || c == ')')
            .unwrap_or(rest.len());
        let segment = &rest[..token_end];
        if let Some(at_pos) = segment.find('@') {
            if segment[..at_pos].contains(':') {
                out.push_str("<REDACTED>@");
                out.push_str(&segment[at_pos + 1..]);
                count += 1;
            } else {
                out.push_str(segment);
            }
        } else {
            out.push_str(segment);
        }
        cursor = scheme_end + token_end;
    }
    out.push_str(&text[cursor..]);
    (out, count)
}

fn is_private_ipv4(seg: &str) -> bool {
    let parts: Vec<u8> = seg.split('.').filter_map(|p| p.parse::<u8>().ok()).collect();
    if parts.len() != 4 {
        return false;
    }
    parts[0] == 10
        || (parts[0] == 172 && (16..=31).contains(&parts[1]))
        || (parts[0] == 192 && parts[1] == 168)
}

fn redact_private_ips(text: &str) -> (String, usize) {
    let mut out = String::with_capacity(text.len());
    let mut count = 0usize;
    let bytes = text.as_bytes();
    let mut i = 0usize;

    while i < bytes.len() {
        if bytes[i].is_ascii_digit() {
            let mut j = i;
            while j < bytes.len() && (bytes[j].is_ascii_digit() || bytes[j] == b'.') {
                j += 1;
            }
            let cand = &text[i..j];
            if is_private_ipv4(cand) {
                out.push_str("<INTERNAL_IP>");
                count += 1;
                i = j;
                continue;
            }
        }
        if let Some(ch) = text[i..].chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    (out, count)
}

/// Layer 1 (mandatory, cannot be disabled) strips secrets/API keys/tokens/proxy passwords.
/// Layer 2 (default-ON, user-configurable) redacts corporate PII (username/host/domain/private IP/proxy/workspace).
pub fn sanitize_text(
    input: &str,
    opts: &SanitizeOptions,
    proxy_hosts: &[String],
    workspace_dir: Option<&str>,
) -> (String, usize, Vec<String>) {
    let mut text = input.to_string();
    let mut total = 0usize;
    let mut summary = Vec::new();

    // Layer 1: Mandatory secret scrubbing
    let secret_prefixes = [
        ("sk-", 12, "<REDACTED_API_KEY>"),
        ("AIza", 20, "<REDACTED_API_KEY>"),
        ("ghp_", 20, "<REDACTED_TOKEN>"),
        ("gho_", 20, "<REDACTED_TOKEN>"),
        ("ghu_", 20, "<REDACTED_TOKEN>"),
        ("xoxb-", 12, "<REDACTED_TOKEN>"),
        ("xoxp-", 12, "<REDACTED_TOKEN>"),
        ("AKIA", 16, "<REDACTED_AWS_KEY>"),
    ];
    let mut secret_hits = 0usize;
    for (prefix, min_tail, label) in secret_prefixes {
        let (next, c) = scrub_token_prefix(&text, prefix, min_tail, label);
        text = next;
        secret_hits += c;
    }
    let (next, c_bearer) = scrub_bearer_tokens(&text);
    text = next;
    secret_hits += c_bearer;
    let (next, c_url) = scrub_url_credentials(&text);
    text = next;
    secret_hits += c_url;
    if secret_hits > 0 {
        total += secret_hits;
        summary.push(format!("비밀키/토큰/프록시계정 {}건 강제 마스킹", secret_hits));
    }

    // Layer 2: Corporate PII redaction
    if opts.redact_username {
        if let Ok(user) = std::env::var("USERNAME") {
            let (next, c) = replace_case_insensitive(&text, &user, "<USER>");
            text = next;
            if c > 0 {
                total += c;
                summary.push(format!("Windows 사용자명 {}건 마스킹", c));
            }
        }
    }
    if opts.redact_hostname {
        let mut host_hits = 0usize;
        if let Ok(comp) = std::env::var("COMPUTERNAME") {
            let (next, c) = replace_case_insensitive(&text, &comp, "<PC_HOST>");
            text = next;
            host_hits += c;
        }
        if let Ok(dom) = std::env::var("USERDOMAIN") {
            let (next, c) = replace_case_insensitive(&text, &dom, "<CORP_DOMAIN>");
            text = next;
            host_hits += c;
        }
        if host_hits > 0 {
            total += host_hits;
            summary.push(format!("PC 호스트명/사내 도메인 {}건 마스킹", host_hits));
        }
    }
    if opts.redact_private_ips {
        let (next, c) = redact_private_ips(&text);
        text = next;
        if c > 0 {
            total += c;
            summary.push(format!("사설 IP {}건 마스킹", c));
        }
    }
    if opts.redact_proxy_hosts {
        let mut proxy_hits = 0usize;
        for host in proxy_hosts {
            let clean = host.trim();
            if clean.len() >= 4 {
                let (next, c) = replace_case_insensitive(&text, clean, "<CORP_PROXY>");
                text = next;
                proxy_hits += c;
            }
        }
        if proxy_hits > 0 {
            total += proxy_hits;
            summary.push(format!("사내 프록시 호스트 {}건 마스킹", proxy_hits));
        }
    }
    if opts.redact_workspace_names {
        if let Some(ws) = workspace_dir {
            if let Some(leaf) = Path::new(ws).file_name().and_then(|s| s.to_str()) {
                let (next, c) = replace_case_insensitive(&text, leaf, "<WORKSPACE>");
                text = next;
                if c > 0 {
                    total += c;
                    summary.push(format!("작업 폴더명 {}건 마스킹", c));
                }
            }
        }
    }

    (text, total, summary)
}

fn extract_proxy_hosts(report: &DoctorReport) -> Vec<String> {
    let mut hosts = Vec::new();
    let raw_urls = [
        report.network.proxy.env_http_proxy.as_deref(),
        report.network.proxy.env_https_proxy.as_deref(),
        report.network.proxy.env_all_proxy.as_deref(),
        report.network.proxy.wininet_proxy_server.as_deref(),
        report.network.proxy.wininet_pac_url.as_deref(),
    ];
    for raw in raw_urls.into_iter().flatten() {
        let without_scheme = raw.split("://").nth(1).unwrap_or(raw);
        let without_auth = without_scheme.split('@').last().unwrap_or(without_scheme);
        let host_port = without_auth.split('/').next().unwrap_or(without_auth);
        let host = host_port.split(':').next().unwrap_or(host_port).trim();
        if host.len() >= 4 && !hosts.contains(&host.to_string()) {
            hosts.push(host.to_string());
        }
    }
    hosts
}

pub fn build_ai_advisor_prompt(
    report: &DoctorReport,
    opts: &SanitizeOptions,
    custom_question: Option<&str>,
) -> SanitizedPromptPreview {
    let mut md = String::with_capacity(3500);
    md.push_str("# 사내 업무 PC AI CLI 속도 병목 진단 리포트\n\n");
    md.push_str("너는 Windows 사내망(프록시·DRM·DLP·백신·EDR) 개발환경 성능 최적화 전문가다.\n");
    md.push_str("아래 실측 데이터를 바탕으로 **보안 규정을 절대 위반/우회하지 않으면서** AI CLI(claude/gemini/codex) 체감 속도를 극대화할 실질적 해결책을 우선순위별로 제안해줘.\n\n");
    md.push_str(&format!(
        "- 쾌적도 점수: **{}/100 ({})** | 관리자 권한: {}\n",
        report.comfort_score,
        report.summary_grade,
        if report.is_elevated { "예" } else { "아니오(표준 권한)" }
    ));
    md.push_str(&format!(
        "- 시스템 압박: C: 여유 {:.1}GB / {:.1}GB | RAM 사용률 {:.1}%\n",
        report.system_pressure.c_drive_free_bytes as f64 / 1_073_741_824.0,
        report.system_pressure.c_drive_total_bytes as f64 / 1_073_741_824.0,
        report.system_pressure.ram_usage_percent
    ));

    md.push_str("\n## 1. 탐지된 보안/백신/DRM/DLP/프록시 에이전트\n");
    if report.security_agents.is_empty() {
        md.push_str("- 알려진 보안 에이전트 프로세스 미감지\n");
    } else {
        for a in report.security_agents.iter().take(12) {
            md.push_str(&format!(
                "- [{}] {} ({}, {})\n",
                a.category, a.product_name, a.vendor, a.process_name
            ));
        }
    }

    md.push_str(&format!(
        "\n## 2. 파일 I/O & DRM 확장자 후킹 실측\n- TEMP: `.bin` {:.1}ms vs `.ts` {:.1}ms\n",
        report.io_bench.temp_bin_ms, report.io_bench.temp_code_ms
    ));
    if let (Some(wb), Some(wc)) = (
        report.io_bench.workspace_bin_ms,
        report.io_bench.workspace_code_ms,
    ) {
        md.push_str(&format!(
            "- 작업폴더({}): `.bin` {:.1}ms vs `.ts` {:.1}ms (클라우드동기화: {}, 네트워크경로: {})\n",
            report.io_bench.workspace_dir.as_deref().unwrap_or("-"),
            wb,
            wc,
            report.io_bench.workspace_is_cloud_sync,
            report.io_bench.workspace_is_network
        ));
    }
    md.push_str(&format!(
        "- DRM 확장자 지연 배수(`.ts/.bin`): **{:.2}x**\n",
        report.io_bench.drm_extension_ratio
    ));

    md.push_str("\n## 3. 프로세스 생성 지연 (Spawn Tax)\n");
    for m in &report.spawn_bench.metrics {
        if m.available {
            md.push_str(&format!(
                "- {}: 평균 {:.1}ms (기준 {:.0}ms 대비 {:.2}x)\n",
                m.label, m.avg_ms, m.baseline_ms, m.slowdown_ratio
            ));
        }
    }
    if let Some(ov) = report.spawn_bench.powershell_profile_overhead_ms {
        md.push_str(&format!("- PowerShell `$PROFILE` 추가 지연: +{:.1}ms\n", ov));
    }

    md.push_str("\n## 4. 프록시·DNS(IPv6)·TLS(SSL MITM)·Keep-Alive 실측\n");
    md.push_str(&format!(
        "- ENV Proxy: HTTP={:?}, HTTPS={:?}, NO_PROXY={:?} (루프백 누락: {})\n",
        report.network.proxy.env_http_proxy,
        report.network.proxy.env_https_proxy,
        report.network.proxy.env_no_proxy,
        report.network.proxy.missing_loopback_in_no_proxy
    ));
    md.push_str(&format!(
        "- WinINET: ProxyEnabled={}, WPAD={}, PAC={:?}, 사내 Root CA {}건\n",
        report.network.proxy.wininet_proxy_enabled,
        report.network.proxy.wininet_auto_detect_wpad,
        report.network.proxy.wininet_pac_url,
        report.network.proxy.corp_root_cas.len()
    ));
    for ep in &report.network.endpoints {
        md.push_str(&format!(
            "- {}: 1차 {:?}ms / 2차 {:?}ms / KeepAlive={:?} / IPv6함정={} / SSL_MITM={} (발급자: {:?})\n",
            ep.host,
            ep.first_request_ms,
            ep.second_request_ms,
            ep.keep_alive_reused,
            ep.ipv6_trap_detected,
            ep.ssl_mitm_detected,
            ep.tls_issuer
        ));
    }

    md.push_str("\n## 5. 핵심 병목 요약\n");
    for f in report.findings.iter().take(8) {
        md.push_str(&format!(
            "- [{}] {}: {} (권장: {})\n",
            f.severity.to_uppercase(),
            f.title,
            f.evidence,
            f.recommendation
        ));
    }

    if let Some(q) = custom_question {
        let trimmed = q.trim();
        if !trimmed.is_empty() {
            md.push_str("\n## 6. 사용자 추가 질문\n");
            md.push_str(trimmed);
            md.push('\n');
        }
    }

    md.push_str("\n## 답변 형식 요청\n");
    md.push_str("1. 가장 치명적인 병목 Top 3와 원인 해석\n");
    md.push_str("2. 관리자 권한 없이 개발자가 지금 당장 적용할 수 있는 안전한 설정/명령어\n");
    md.push_str("3. 사내 보안/IT팀에 요청해야 할 최소 범위 예외 항목\n");

    let proxy_hosts = extract_proxy_hosts(report);
    let (sanitized, count, summary) = sanitize_text(
        &md,
        opts,
        &proxy_hosts,
        report.io_bench.workspace_dir.as_deref(),
    );
    let estimated_chars = sanitized.chars().count();

    SanitizedPromptPreview {
        prompt_markdown: sanitized,
        redaction_count: count,
        redaction_summary: summary,
        estimated_chars,
    }
}

fn emit_chunk(app: &AppHandle, stream: &str, text: String, started: Instant) {
    let _ = app.emit(
        "ai-advisor-chunk",
        AiAdvisorChunk {
            stream: stream.to_string(),
            text,
            elapsed_ms: started.elapsed().as_millis() as u64,
        },
    );
}

/// Invokes selected AI CLI safely by piping sanitized prompt ONLY via `stdin` (never argv!).
pub async fn ask_ai_cli_streaming(
    app: AppHandle,
    cli_id: String,
    custom_command: Option<String>,
    sanitized_prompt: String,
    cancel: Arc<AtomicBool>,
) -> Result<String, String> {
    let started = Instant::now();

    let (exe_path, is_cmd_shim, static_args): (PathBuf, bool, Vec<String>) = match cli_id.as_str() {
        "claude" => {
            let p = resolve_executable_in_path("claude")
                .ok_or_else(|| "claude CLI를 찾을 수 없습니다.".to_string())?;
            let shim = p.extension().map(|e| e.eq_ignore_ascii_case("cmd") || e.eq_ignore_ascii_case("bat")).unwrap_or(false);
            (p, shim, vec!["-p".to_string()])
        }
        "gemini" => {
            let p = resolve_executable_in_path("gemini")
                .ok_or_else(|| "gemini CLI를 찾을 수 없습니다.".to_string())?;
            let shim = p.extension().map(|e| e.eq_ignore_ascii_case("cmd") || e.eq_ignore_ascii_case("bat")).unwrap_or(false);
            (p, shim, vec!["-p".to_string(), "아래 진단 리포트를 분석해줘.".to_string()])
        }
        "codex" => {
            let p = resolve_executable_in_path("codex")
                .ok_or_else(|| "codex CLI를 찾을 수 없습니다.".to_string())?;
            let shim = p.extension().map(|e| e.eq_ignore_ascii_case("cmd") || e.eq_ignore_ascii_case("bat")).unwrap_or(false);
            (p, shim, vec!["exec".to_string(), "-".to_string()])
        }
        "custom" => {
            let raw = custom_command
                .as_deref()
                .ok_or_else(|| "커스텀 CLI 명령어를 입력해주세요.".to_string())?;
            validate_no_shell_metachars(raw)?;
            let parts: Vec<String> = raw.split_whitespace().map(|s| s.to_string()).collect();
            let bin = parts
                .first()
                .ok_or_else(|| "커스텀 CLI 실행 파일이 비어 있습니다.".to_string())?;
            let p = resolve_executable_in_path(bin)
                .ok_or_else(|| format!("커스텀 CLI 실행 파일을 찾을 수 없습니다: {}", bin))?;
            let shim = p.extension().map(|e| e.eq_ignore_ascii_case("cmd") || e.eq_ignore_ascii_case("bat")).unwrap_or(false);
            (p, shim, parts[1..].to_vec())
        }
        other => return Err(format!("지원하지 않는 AI CLI ID: {}", other)),
    };

    validate_no_shell_metachars(&exe_path.to_string_lossy())?;
    for arg in &static_args {
        validate_no_shell_metachars(arg)?;
    }

    emit_chunk(
        &app,
        "status",
        format!(
            "[연결 중] {} (stdin 파이핑 · 명령줄 노출 차단)\n",
            exe_path.file_name().unwrap_or_default().to_string_lossy()
        ),
        started,
    );

    let mut cmd = if is_cmd_shim {
        let mut c = tokio::process::Command::new("cmd.exe");
        c.args(["/D", "/Q", "/C"]).arg(&exe_path).args(&static_args);
        c
    } else {
        let mut c = tokio::process::Command::new(&exe_path);
        c.args(&static_args);
        c
    };

    cmd.stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("AI CLI 실행 실패: {}", e))?;

    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(sanitized_prompt.as_bytes()).await;
        let _ = stdin.shutdown().await;
    }

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();

    let app_out = app.clone();
    let cancel_out = Arc::clone(&cancel);
    let out_task = tokio::spawn(async move {
        let mut collected = String::new();
        if let Some(out) = stdout {
            let mut reader = BufReader::new(out).lines();
            while let Ok(Some(line)) = reader.next_line().await {
                if cancel_out.load(Ordering::Relaxed) {
                    break;
                }
                collected.push_str(&line);
                collected.push('\n');
                emit_chunk(&app_out, "stdout", format!("{}\n", line), started);
            }
        }
        collected
    });

    let app_err = app.clone();
    let cancel_err = Arc::clone(&cancel);
    let err_task = tokio::spawn(async move {
        let mut collected = String::new();
        if let Some(err) = stderr {
            let mut reader = BufReader::new(err).lines();
            while let Ok(Some(line)) = reader.next_line().await {
                if cancel_err.load(Ordering::Relaxed) {
                    break;
                }
                collected.push_str(&line);
                collected.push('\n');
                emit_chunk(&app_err, "stderr", format!("{}\n", line), started);
            }
        }
        collected
    });

    let deadline = Instant::now() + Duration::from_secs(120);
    loop {
        if cancel.load(Ordering::Relaxed) {
            let _ = child.kill().await;
            emit_chunk(&app, "error", "사용자가 AI CLI 분석을 취소했습니다.\n".to_string(), started);
            return Err("AI CLI 분석이 취소되었습니다.".to_string());
        }
        if Instant::now() >= deadline {
            let _ = child.kill().await;
            emit_chunk(&app, "error", "AI CLI 응답 시간 초과 (120초).\n".to_string(), started);
            return Err("AI CLI 응답 시간 초과 (120초)".to_string());
        }
        if let Ok(Some(_)) = child.try_wait() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(120)).await;
    }

    let out_text = out_task.await.unwrap_or_default();
    let err_text = err_task.await.unwrap_or_default();

    emit_chunk(&app, "done", String::new(), started);
    if out_text.trim().is_empty() && !err_text.trim().is_empty() {
        return Err(format!("AI CLI 오류 출력:\n{}", err_text.trim()));
    }
    Ok(out_text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_shell_metacharacters_in_commands() {
        assert!(validate_no_shell_metachars("claude -p").is_ok());
        assert!(validate_no_shell_metachars("claude & calc.exe").is_err());
        assert!(validate_no_shell_metachars("gemini | whoami").is_err());
        assert!(validate_no_shell_metachars("codex; rm -rf /").is_err());
        assert!(validate_no_shell_metachars("cli %COMSPEC%").is_err());
        assert!(validate_no_shell_metachars("cli $(id)").is_err());
    }

    #[test]
    fn mandatory_secret_scrubber_runs_even_when_pii_options_disabled() {
        let off = SanitizeOptions {
            redact_username: false,
            redact_hostname: false,
            redact_private_ips: false,
            redact_proxy_hosts: false,
            redact_workspace_names: false,
        };
        let raw = "key=sk-ant-api03-1234567890abcdef token=ghp_1234567890123456789012345 proxy=http://bob:Pass123!@proxy.corp:8080 auth=Bearer eyJhbGciOiJIUzI1NiJ9";
        let (clean, count, _) = sanitize_text(raw, &off, &[], None);
        assert!(count >= 4);
        assert!(!clean.contains("sk-ant-api03"));
        assert!(!clean.contains("ghp_1234567890"));
        assert!(!clean.contains("Pass123!"));
        assert!(!clean.contains("eyJhbGciOiJIUzI1NiJ9"));
    }

    #[test]
    fn redacts_private_ips_and_proxy_hosts_when_enabled() {
        let opts = SanitizeOptions::default();
        let raw = "Proxy http://swg.internal.corp:8080 from 10.24.55.12 and 192.168.1.99";
        let (clean, count, _) =
            sanitize_text(raw, &opts, &["swg.internal.corp".to_string()], None);
        assert!(count >= 3);
        assert!(!clean.contains("10.24.55.12"));
        assert!(!clean.contains("192.168.1.99"));
        assert!(!clean.contains("swg.internal.corp"));
        assert!(clean.contains("<INTERNAL_IP>"));
        assert!(clean.contains("<CORP_PROXY>"));
    }
}
