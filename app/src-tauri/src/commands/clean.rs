use crate::analyzer::context;
use crate::cleaner::{executor, quarantine};
use crate::commands::scan::ScanState;
use crate::scanner::models::{
    AuditEntry, CleanExecutionReport, CleanMode, DryRunReport, PcContext, QuarantineEntry,
};
use tauri::State;

fn get_or_build_context(state: &State<'_, ScanState>) -> PcContext {
    if let Ok(guard) = state.last_context.lock() {
        if let Some(ref ctx) = *guard {
            return ctx.clone();
        }
    }
    context::discover_pc_context(&[])
}

#[tauri::command]
pub async fn dry_run_clean(
    state: State<'_, ScanState>,
    paths: Vec<String>,
    mode: CleanMode,
) -> Result<DryRunReport, String> {
    let ctx = get_or_build_context(&state);
    tokio::task::spawn_blocking(move || executor::dry_run_clean(&paths, mode, &ctx))
        .await
        .map_err(|e| format!("드라이런 오류: {}", e))
}

#[tauri::command]
pub async fn execute_clean(
    state: State<'_, ScanState>,
    paths: Vec<String>,
    mode: CleanMode,
) -> Result<CleanExecutionReport, String> {
    let ctx = get_or_build_context(&state);
    tokio::task::spawn_blocking(move || executor::execute_clean(&paths, mode, &ctx))
        .await
        .map_err(|e| format!("정리 실행 오류: {}", e))
}

#[tauri::command]
pub fn list_quarantine() -> Vec<QuarantineEntry> {
    quarantine::list_quarantine_in_root(&quarantine::default_quarantine_root())
}

#[tauri::command]
pub async fn restore_quarantine(id: String) -> Result<QuarantineEntry, String> {
    tokio::task::spawn_blocking(move || {
        quarantine::restore_from_quarantine_in_root(&id, &quarantine::default_quarantine_root())
    })
    .await
    .map_err(|e| format!("원복 워커 오류: {}", e))?
}

#[tauri::command]
pub async fn purge_quarantine(id: String) -> Result<QuarantineEntry, String> {
    tokio::task::spawn_blocking(move || {
        quarantine::purge_quarantine_in_root(&id, &quarantine::default_quarantine_root())
    })
    .await
    .map_err(|e| format!("격리 삭제 워커 오류: {}", e))?
}

#[tauri::command]
pub fn get_audit_log(limit: Option<usize>) -> Vec<AuditEntry> {
    quarantine::read_audit_log(limit.unwrap_or(100))
}
