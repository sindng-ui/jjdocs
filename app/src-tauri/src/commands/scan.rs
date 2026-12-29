use crate::analyzer::{classifier, context};
use crate::cleaner::relocate;
use crate::scanner::models::{PcContext, ScanProgress, ScanResult};
use crate::scanner::walker;
use crate::win::elevation;
use chrono::Utc;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use tauri::{AppHandle, Emitter, State};

pub struct ScanState {
    pub cancel_flag: Arc<AtomicBool>,
    pub last_context: Mutex<Option<PcContext>>,
    pub last_result: Mutex<Option<ScanResult>>,
}

impl Default for ScanState {
    fn default() -> Self {
        Self {
            cancel_flag: Arc::new(AtomicBool::new(false)),
            last_context: Mutex::new(None),
            last_result: Mutex::new(None),
        }
    }
}

fn emit_progress(app: &AppHandle, stage: &str, path: &str, files: u64, bytes: u64, percent: u8) {
    let _ = app.emit(
        "scan-progress",
        ScanProgress {
            stage: stage.to_string(),
            current_path: path.to_string(),
            scanned_files: files,
            scanned_bytes: bytes,
            percent,
        },
    );
}

#[tauri::command]
pub async fn start_scan(
    app: AppHandle,
    state: State<'_, ScanState>,
    workspace_roots: Vec<String>,
) -> Result<ScanResult, String> {
    state.cancel_flag.store(false, Ordering::SeqCst);
    let cancel = Arc::clone(&state.cancel_flag);
    let app_clone = app.clone();

    let result = tokio::task::spawn_blocking(move || -> Result<ScanResult, String> {
        let started = Instant::now();

        emit_progress(
            &app_clone,
            "내 PC 환경 및 gitbase 의존성 역추적 중...",
            r"K:\Antigravity_Projects\gitbase",
            0,
            0,
            10,
        );
        let ctx = context::discover_pc_context(&workspace_roots);
        if cancel.load(Ordering::Relaxed) {
            return Err("스캔이 취소되었습니다.".to_string());
        }

        emit_progress(
            &app_clone,
            "C:\\Users, AppData, ProgramData 병렬 디스크 스캔 중...",
            r"C:\Users",
            0,
            0,
            35,
        );
        let profile = context::user_profile_dir();
        let scan_roots = vec![
            (profile.clone(), 1u32),
            (profile.join("AppData").join("Local"), 2u32),
            (profile.join("AppData").join("Roaming"), 2u32),
            (PathBuf::from(r"C:\ProgramData"), 1u32),
        ];
        let (mut large_dirs, mut denied_count, mut denied_samples) =
            walker::collect_large_directories(&scan_roots, 50 * 1024 * 1024, &cancel);

        if cancel.load(Ordering::Relaxed) {
            return Err("스캔이 취소되었습니다.".to_string());
        }

        let total_files: u64 = large_dirs.iter().map(|d| d.file_count).sum();
        let total_bytes: u64 = large_dirs.iter().map(|d| d.size_bytes).sum();

        emit_progress(
            &app_clone,
            "4단계 안전 등급 분류 및 근거 리포트 생성 중...",
            r"C:\",
            total_files,
            total_bytes,
            72,
        );

        let c_free = ctx
            .hardware
            .drives
            .iter()
            .find(|d| d.drive.eq_ignore_ascii_case("C:"))
            .map(|d| d.free_bytes)
            .unwrap_or(0);

        let snap_diff =
            relocate::compute_and_save_snapshot_diff(&relocate::snapshots_dir(), c_free, &large_dirs);

        // Attach per-folder snapshot delta onto large_dirs
        for node in &mut large_dirs {
            if let Some(g) = snap_diff
                .grown_folders
                .iter()
                .find(|x| x.path.eq_ignore_ascii_case(&node.path))
            {
                node.delta_bytes = Some(g.delta_bytes);
            } else if let Some(s) = snap_diff
                .shrunk_folders
                .iter()
                .find(|x| x.path.eq_ignore_ascii_case(&node.path))
            {
                node.delta_bytes = Some(s.delta_bytes);
            }
        }

        let mut items = classifier::classify_all(&ctx, &large_dirs, &cancel);

        // Include any ACL denied items from rules (e.g. C:\AMD under non-admin mode)
        for item in &mut items {
            if item.access_denied_partial {
                denied_count += 1;
                if denied_samples.len() < 15 && !denied_samples.contains(&item.path) {
                    denied_samples.push(item.path.clone());
                }
            }
            if let Some(g) = snap_diff
                .grown_folders
                .iter()
                .find(|x| x.path.eq_ignore_ascii_case(&item.path))
            {
                item.snapshot_delta_bytes = Some(g.delta_bytes);
            } else if let Some(s) = snap_diff
                .shrunk_folders
                .iter()
                .find(|x| x.path.eq_ignore_ascii_case(&item.path))
            {
                item.snapshot_delta_bytes = Some(s.delta_bytes);
            }
        }

        emit_progress(
            &app_clone,
            "분석 완료!",
            r"C:\",
            total_files,
            total_bytes,
            100,
        );

        Ok(ScanResult {
            scanned_at: Utc::now().to_rfc3339(),
            duration_ms: started.elapsed().as_millis() as u64,
            is_elevated: elevation::is_elevated(),
            access_denied_count: denied_count,
            access_denied_samples: denied_samples,
            context: ctx,
            items,
            large_dirs,
            snapshot_diff: snap_diff,
        })
    })
    .await
    .map_err(|e| format!("스캔 워커 오류: {}", e))??;

    if let Ok(mut guard) = state.last_context.lock() {
        *guard = Some(result.context.clone());
    }
    if let Ok(mut guard) = state.last_result.lock() {
        *guard = Some(result.clone());
    }

    Ok(result)
}

#[tauri::command]
pub fn cancel_scan(state: State<'_, ScanState>) {
    state.cancel_flag.store(true, Ordering::SeqCst);
}
