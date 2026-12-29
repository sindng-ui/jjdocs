use crate::analyzer::context;
use crate::cleaner::{quarantine, relocate};
use crate::commands::scan::ScanState;
use crate::scanner::models::{RelocateTarget, SnapshotDiff, SystemStatus};
use crate::win::{elevation, hardware};
use tauri::{AppHandle, State};

#[tauri::command]
pub fn get_system_status() -> SystemStatus {
    SystemStatus {
        is_elevated: elevation::is_elevated(),
        user_profile_dir: context::user_profile_dir().to_string_lossy().to_string(),
        quarantine_root: quarantine::default_quarantine_root()
            .to_string_lossy()
            .to_string(),
        default_workspace_roots: context::detect_default_workspace_roots(),
        hardware: hardware::get_system_hardware_profile(),
    }
}

#[tauri::command]
pub fn relaunch_admin(app: AppHandle) -> Result<(), String> {
    elevation::relaunch_as_admin()?;
    app.exit(0);
    Ok(())
}

#[tauri::command]
pub async fn list_relocate_targets(
    state: State<'_, ScanState>,
) -> Result<Vec<RelocateTarget>, String> {
    let ctx = state
        .last_context
        .lock()
        .ok()
        .and_then(|g| g.clone())
        .unwrap_or_else(|| context::discover_pc_context(&[]));
    tokio::task::spawn_blocking(move || relocate::list_relocate_targets(&ctx))
        .await
        .map_err(|e| format!("이전 대상 조회 오류: {}", e))
}

#[tauri::command]
pub fn apply_relocation(env_key: String, target_dir: String) -> Result<String, String> {
    relocate::apply_env_relocation(&env_key, &target_dir)
}

#[tauri::command]
pub async fn run_dism_cleanup(app: AppHandle) -> Result<String, String> {
    relocate::run_dism_cleanup(app).await
}

#[tauri::command]
pub fn open_in_explorer(path: String) -> Result<(), String> {
    relocate::open_in_explorer(&path)
}

#[tauri::command]
pub fn open_virtual_memory_settings() -> Result<(), String> {
    relocate::open_virtual_memory_settings()
}

#[tauri::command]
pub fn get_snapshot_diff(state: State<'_, ScanState>) -> Option<SnapshotDiff> {
    state
        .last_result
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|r| r.snapshot_diff.clone()))
}
