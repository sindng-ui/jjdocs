pub mod cli_bridge;
pub mod io_bench;
pub mod models;
pub mod network_probe;
pub mod process_profiler;
pub mod remediation;
pub mod security_detector;
pub mod snapshot;

use crate::doctor::models::{DoctorProgress, DoctorReport, SystemPressureSummary};
use crate::win::{elevation, hardware};
use chrono::Utc;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

pub fn collect_system_pressure() -> SystemPressureSummary {
    let drives = hardware::get_all_fixed_drives();
    let (c_free, c_total) = drives
        .iter()
        .find(|d| d.drive.eq_ignore_ascii_case("C:"))
        .map(|d| (d.free_bytes, d.total_bytes))
        .unwrap_or((0, 0));
    let total_ram = hardware::get_total_ram_bytes();
    let avail_ram = hardware::get_available_ram_bytes();
    let ram_pct = if total_ram > 0 {
        (((total_ram.saturating_sub(avail_ram)) as f64 / total_ram as f64) * 1000.0).round() / 10.0
    } else {
        0.0
    };
    let pagefile_total: u64 = hardware::get_pagefile_entries()
        .iter()
        .map(|p| p.size_bytes)
        .sum();
    let c_drive_low = c_total > 0 && (c_free < 25 * 1024 * 1024 * 1024 || (c_free as f64 / c_total as f64) < 0.12);

    SystemPressureSummary {
        c_drive_free_bytes: c_free,
        c_drive_total_bytes: c_total,
        c_drive_low,
        total_ram_bytes: total_ram,
        avail_ram_bytes: avail_ram,
        ram_usage_percent: ram_pct,
        pagefile_total_bytes: pagefile_total,
    }
}

pub fn run_full_diagnosis<F>(
    workspace_dir: Option<&Path>,
    cancel: &AtomicBool,
    mut on_progress: F,
) -> Result<DoctorReport, String>
where
    F: FnMut(DoctorProgress),
{
    let started = Instant::now();
    let is_elevated = elevation::is_elevated();

    on_progress(DoctorProgress {
        stage: "보안 에이전트 및 커널 Minifilter 분석 중...".to_string(),
        detail: "NtQuerySystemInformation + HKLM Services 읽기 전용 조회".to_string(),
        percent: 12,
    });
    let procs = process_profiler::snapshot_processes();
    let security_agents = security_detector::detect_security_agents(&procs);
    let minifilters = security_detector::detect_minifilters(is_elevated);
    let system_pressure = collect_system_pressure();
    if cancel.load(Ordering::Relaxed) {
        return Err("진단이 취소되었습니다.".to_string());
    }

    on_progress(DoctorProgress {
        stage: "파일 I/O & DRM 확장자 후킹(.bin vs .ts) 실측 중...".to_string(),
        detail: "임시 폴더 및 작업 폴더 소형 파일 120건 차등 벤치마크".to_string(),
        percent: 32,
    });
    let io_bench = io_bench::run_io_benchmark(workspace_dir, cancel);
    if cancel.load(Ordering::Relaxed) {
        return Err("진단이 취소되었습니다.".to_string());
    }

    on_progress(DoctorProgress {
        stage: "프로세스 생성 지연(EDR/AMSI/PowerShell 프로필) 실측 중...".to_string(),
        detail: "cmd / powershell / git / node 기동 지연 및 스파이크 추적".to_string(),
        percent: 55,
    });
    let spawn_bench = io_bench::run_spawn_benchmark(cancel);
    if cancel.load(Ordering::Relaxed) {
        return Err("진단이 취소되었습니다.".to_string());
    }

    on_progress(DoctorProgress {
        stage: "프록시·DNS(IPv6)·TLS(SSL MITM)·Keep-Alive 워터폴 프로브 중...".to_string(),
        detail: "AI API 5종 엔드포인트 WinHTTP & CryptoAPI 검증".to_string(),
        percent: 76,
    });
    let network = network_probe::run_network_probe(cancel);
    if cancel.load(Ordering::Relaxed) {
        return Err("진단이 취소되었습니다.".to_string());
    }

    on_progress(DoctorProgress {
        stage: "설치된 AI CLI & Git 워크스페이스 환경 점검 중...".to_string(),
        detail: "claude / gemini / codex 및 Git 고속화 설정 확인".to_string(),
        percent: 90,
    });
    let ai_clis = cli_bridge::detect_ai_clis();
    let git_health = cli_bridge::inspect_git_repo_health(workspace_dir);

    let (comfort_score, summary_grade, findings) = remediation::analyze_bottlenecks(
        &system_pressure,
        &security_agents,
        &minifilters,
        &io_bench,
        &spawn_bench,
        &network,
        &ai_clis,
        git_health.as_ref(),
    );

    let mut report = DoctorReport {
        generated_at: Utc::now().to_rfc3339(),
        duration_ms: started.elapsed().as_millis() as u64,
        is_elevated,
        comfort_score,
        summary_grade,
        system_pressure,
        security_agents,
        minifilters,
        io_bench,
        spawn_bench,
        network,
        ai_clis,
        git_health,
        findings,
        baseline_comparison: Vec::new(),
    };

    let current_snap = snapshot::report_to_snapshot(&report, "현재 PC", false);
    let home_ref = snapshot::default_home_baseline();
    report.baseline_comparison = snapshot::compare_snapshots(&current_snap, &home_ref);

    on_progress(DoctorProgress {
        stage: "AI Speed Doctor 정밀 진단 완료!".to_string(),
        detail: format!("쾌적도 {}/100 ({})", report.comfort_score, report.summary_grade),
        percent: 100,
    });

    Ok(report)
}
