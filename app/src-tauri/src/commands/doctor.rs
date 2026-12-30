use crate::doctor::models::{
    AiCliInfo, BaselineMetricDiff, DoctorReport, LiveTraceSample, RemediationItem,
    RemediationLogEntry, RemediationResult, SanitizeOptions, SanitizedPromptPreview,
};
use crate::doctor::{cli_bridge, process_profiler, remediation, snapshot};
use chrono::Utc;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, State};

pub struct DoctorState {
    pub cancel_diag: Arc<AtomicBool>,
    pub live_trace_running: Arc<AtomicBool>,
    pub cancel_advisor: Arc<AtomicBool>,
    pub last_report: Mutex<Option<DoctorReport>>,
}

impl Default for DoctorState {
    fn default() -> Self {
        Self {
            cancel_diag: Arc::new(AtomicBool::new(false)),
            live_trace_running: Arc::new(AtomicBool::new(false)),
            cancel_advisor: Arc::new(AtomicBool::new(false)),
            last_report: Mutex::new(None),
        }
    }
}

#[tauri::command]
pub async fn run_doctor_diagnosis(
    app: AppHandle,
    state: State<'_, DoctorState>,
    workspace_dir: Option<String>,
) -> Result<DoctorReport, String> {
    state.cancel_diag.store(false, Ordering::SeqCst);
    let cancel = Arc::clone(&state.cancel_diag);
    let app_clone = app.clone();
    let ws_path = workspace_dir
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .map(PathBuf::from);

    let report = tokio::task::spawn_blocking(move || {
        crate::doctor::run_full_diagnosis(ws_path.as_deref(), &cancel, |p| {
            let _ = app_clone.emit("doctor-progress", p);
        })
    })
    .await
    .map_err(|e| format!("진단 워커 오류: {}", e))??;

    if let Ok(mut guard) = state.last_report.lock() {
        *guard = Some(report.clone());
    }
    Ok(report)
}

#[tauri::command]
pub fn cancel_doctor_diagnosis(state: State<'_, DoctorState>) {
    state.cancel_diag.store(true, Ordering::SeqCst);
}

#[tauri::command]
pub async fn start_live_trace(
    app: AppHandle,
    state: State<'_, DoctorState>,
) -> Result<(), String> {
    if state
        .live_trace_running
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return Ok(());
    }

    let running = Arc::clone(&state.live_trace_running);
    let app_clone = app.clone();

    tokio::spawn(async move {
        let cpus = process_profiler::logical_cpu_count();
        let started = Instant::now();
        let mut prev = tokio::task::spawn_blocking(process_profiler::snapshot_processes)
            .await
            .unwrap_or_default();
        let mut prev_time = Instant::now();

        // Safety cap: 10 minutes max per continuous live trace session
        while running.load(Ordering::Relaxed) && started.elapsed() < Duration::from_secs(600) {
            tokio::time::sleep(Duration::from_millis(500)).await;
            if !running.load(Ordering::Relaxed) {
                break;
            }
            let cur = tokio::task::spawn_blocking(process_profiler::snapshot_processes)
                .await
                .unwrap_or_default();
            let elapsed_ms = prev_time.elapsed().as_millis().max(1) as u64;
            let deltas = process_profiler::compute_process_deltas(&prev, &cur, elapsed_ms, cpus, 15);
            let sec_cpu: f64 = deltas
                .iter()
                .filter(|d| d.security_category.is_some())
                .map(|d| d.cpu_percent)
                .sum();
            let sec_io: u64 = deltas
                .iter()
                .filter(|d| d.security_category.is_some())
                .map(|d| d.io_ops_delta)
                .sum();

            let sample = LiveTraceSample {
                timestamp: Utc::now().to_rfc3339(),
                elapsed_sec: started.elapsed().as_secs(),
                top_processes: deltas,
                security_cpu_percent: (sec_cpu * 10.0).round() / 10.0,
                total_security_io_ops: sec_io,
            };
            let _ = app_clone.emit("doctor-live-sample", sample);

            prev = cur;
            prev_time = Instant::now();
        }
        running.store(false, Ordering::SeqCst);
    });

    Ok(())
}

#[tauri::command]
pub fn stop_live_trace(state: State<'_, DoctorState>) {
    state.live_trace_running.store(false, Ordering::SeqCst);
}

#[tauri::command]
pub async fn detect_ai_clis() -> Result<Vec<AiCliInfo>, String> {
    tokio::task::spawn_blocking(cli_bridge::detect_ai_clis)
        .await
        .map_err(|e| format!("AI CLI 탐지 오류: {}", e))
}

#[tauri::command]
pub fn preview_sanitized_prompt(
    state: State<'_, DoctorState>,
    options: SanitizeOptions,
    custom_question: Option<String>,
) -> Result<SanitizedPromptPreview, String> {
    let guard = state
        .last_report
        .lock()
        .map_err(|_| "진단 상태 잠금 오류".to_string())?;
    let report = guard
        .as_ref()
        .ok_or_else(|| "먼저 '전체 정밀 진단 시작'을 실행해주세요.".to_string())?;
    Ok(cli_bridge::build_ai_advisor_prompt(
        report,
        &options,
        custom_question.as_deref(),
    ))
}

#[tauri::command]
pub async fn ask_ai_cli_advisor(
    app: AppHandle,
    state: State<'_, DoctorState>,
    cli_id: String,
    custom_command: Option<String>,
    options: SanitizeOptions,
    custom_question: Option<String>,
) -> Result<String, String> {
    let preview = {
        let guard = state
            .last_report
            .lock()
            .map_err(|_| "진단 상태 잠금 오류".to_string())?;
        let report = guard
            .as_ref()
            .ok_or_else(|| "먼저 '전체 정밀 진단 시작'을 실행해주세요.".to_string())?;
        cli_bridge::build_ai_advisor_prompt(report, &options, custom_question.as_deref())
    };

    state.cancel_advisor.store(false, Ordering::SeqCst);
    let cancel = Arc::clone(&state.cancel_advisor);
    cli_bridge::ask_ai_cli_streaming(app, cli_id, custom_command, preview.prompt_markdown, cancel)
        .await
}

#[tauri::command]
pub fn cancel_ai_cli_advisor(state: State<'_, DoctorState>) {
    state.cancel_advisor.store(true, Ordering::SeqCst);
}

#[tauri::command]
pub fn list_doctor_remediations(state: State<'_, DoctorState>) -> Vec<RemediationItem> {
    let Ok(guard) = state.last_report.lock() else {
        return Vec::new();
    };
    let Some(report) = guard.as_ref() else {
        return Vec::new();
    };
    remediation::list_remediations(report)
}

#[tauri::command]
pub fn get_doctor_remediation_log(limit: Option<usize>) -> Vec<RemediationLogEntry> {
    remediation::read_remediation_log(limit.unwrap_or(40))
}

#[tauri::command]
pub fn apply_doctor_remediation(
    state: State<'_, DoctorState>,
    action_id: String,
    workspace_dir: Option<String>,
) -> Result<RemediationResult, String> {
    let ws = workspace_dir
        .filter(|s| !s.trim().is_empty())
        .or_else(|| {
            state
                .last_report
                .lock()
                .ok()
                .and_then(|g| g.as_ref().and_then(|r| r.io_bench.workspace_dir.clone()))
        })
        .map(PathBuf::from);
    remediation::apply_remediation(&action_id, ws.as_deref())
}

#[tauri::command]
pub fn rollback_doctor_remediation(entry_timestamp: String) -> Result<RemediationResult, String> {
    remediation::rollback_remediation(&entry_timestamp)
}

#[tauri::command]
pub fn generate_it_ticket(
    state: State<'_, DoctorState>,
    options: SanitizeOptions,
) -> Result<String, String> {
    let guard = state
        .last_report
        .lock()
        .map_err(|_| "진단 상태 잠금 오류".to_string())?;
    let report = guard
        .as_ref()
        .ok_or_else(|| "먼저 '전체 정밀 진단 시작'을 실행해주세요.".to_string())?;
    Ok(remediation::generate_it_exclusion_ticket(report, &options))
}

#[tauri::command]
pub fn export_doctor_snapshot(
    state: State<'_, DoctorState>,
    label: String,
    is_home_baseline: bool,
) -> Result<String, String> {
    let guard = state
        .last_report
        .lock()
        .map_err(|_| "진단 상태 잠금 오류".to_string())?;
    let report = guard
        .as_ref()
        .ok_or_else(|| "먼저 '전체 정밀 진단 시작'을 실행해주세요.".to_string())?;
    let snap = snapshot::report_to_snapshot(report, &label, is_home_baseline);
    serde_json::to_string_pretty(&snap).map_err(|e| format!("스냅샷 직렬화 오류: {}", e))
}

#[tauri::command]
pub fn compare_with_baseline_json(
    state: State<'_, DoctorState>,
    baseline_json: String,
) -> Result<(String, Vec<BaselineMetricDiff>), String> {
    let baseline = snapshot::parse_snapshot_json(&baseline_json)?;
    let guard = state
        .last_report
        .lock()
        .map_err(|_| "진단 상태 잠금 오류".to_string())?;
    let report = guard
        .as_ref()
        .ok_or_else(|| "먼저 '전체 정밀 진단 시작'을 실행해주세요.".to_string())?;
    let current = snapshot::report_to_snapshot(report, "현재 PC", false);
    Ok((baseline.label.clone(), snapshot::compare_snapshots(&current, &baseline)))
}
