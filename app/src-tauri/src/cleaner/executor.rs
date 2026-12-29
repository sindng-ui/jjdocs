use crate::cleaner::guard::validate_action_target;
use crate::cleaner::quarantine::{
    append_audit_log, default_quarantine_root, move_to_quarantine_in_root, remove_best_effort,
};
use crate::scanner::models::{
    CleanExecutionItemResult, CleanExecutionReport, CleanMode, DryRunReport, DryRunTarget,
    PcContext,
};
use crate::scanner::walker::measure_path;
use crate::win::lock_check;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

/// Sends a file or folder to the Windows Recycle Bin via `SHFileOperationW`.
#[cfg(windows)]
pub fn move_to_recycle_bin(path: &Path) -> Result<(), String> {
    use windows_sys::Win32::UI::Shell::{
        SHFileOperationW, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT, FO_DELETE,
        SHFILEOPSTRUCTW,
    };

    // SHFileOperationW requires a double-null-terminated UTF-16 string.
    let mut wide: Vec<u16> = path
        .to_string_lossy()
        .encode_utf16()
        .collect();
    wide.push(0);
    wide.push(0);

    let mut op = SHFILEOPSTRUCTW {
        hwnd: std::ptr::null_mut(),
        wFunc: FO_DELETE,
        pFrom: wide.as_ptr(),
        pTo: std::ptr::null(),
        fFlags: (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_NOERRORUI | FOF_SILENT) as u16,
        fAnyOperationsAborted: 0,
        hNameMappings: std::ptr::null_mut(),
        lpszProgressTitle: std::ptr::null(),
    };

    let code = unsafe { SHFileOperationW(&mut op) };
    if code != 0 || op.fAnyOperationsAborted != 0 {
        return Err(format!(
            "휴지통 이동 실패 (code={}, aborted={})",
            code, op.fAnyOperationsAborted
        ));
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn move_to_recycle_bin(_path: &Path) -> Result<(), String> {
    Err("Recycle Bin is only supported on Windows".into())
}

/// Runs 3-layer pre-clean check: guardrail policy, disk size/count, and Restart Manager lock check.
pub fn dry_run_clean(paths: &[String], mode: CleanMode, ctx: &PcContext) -> DryRunReport {
    let cancel = AtomicBool::new(false);
    let mut targets = Vec::new();
    let mut valid_paths = Vec::new();
    let mut total_bytes = 0u64;
    let mut total_files = 0u64;
    let mut warnings = Vec::new();

    for raw in paths {
        let p = PathBuf::from(raw);
        match validate_action_target(&p, ctx) {
            Ok(()) => {
                let st = measure_path(&p, &cancel);
                total_bytes = total_bytes.saturating_add(st.size_bytes);
                total_files = total_files.saturating_add(st.file_count);
                if st.access_denied > 0 && !ctx.is_elevated {
                    warnings.push(format!(
                        "'{}' 내부 일부({}건)가 관리자 권한이 없어 건너뛰어질 수 있습니다.",
                        raw, st.access_denied
                    ));
                }
                targets.push(DryRunTarget {
                    path: raw.clone(),
                    size_bytes: st.size_bytes,
                    file_count: st.file_count,
                    allowed: true,
                    block_reason: None,
                });
                valid_paths.push(p);
            }
            Err(reason) => {
                warnings.push(reason.clone());
                targets.push(DryRunTarget {
                    path: raw.clone(),
                    size_bytes: 0,
                    file_count: 0,
                    allowed: false,
                    block_reason: Some(reason),
                });
            }
        }
    }

    let locked_processes = lock_check::find_locking_processes(&valid_paths);
    if !locked_processes.is_empty() {
        let names: Vec<String> = locked_processes
            .iter()
            .map(|l| format!("{} (PID {})", l.process_name, l.pid))
            .collect();
        warnings.push(format!(
            "현재 파일을 사용 중인 프로세스 감지: {}. 앱을 종료 후 실행하면 더 깔끔하게 정리됩니다.",
            names.join(", ")
        ));
    }

    if mode == CleanMode::RecycleBin && total_bytes > 4 * 1024 * 1024 * 1024 {
        warnings.push(
            "4 GB 초과 대용량은 C: 휴지통에 들어가면 C: 여유 공간이 즉시 늘지 않을 수 있습니다. [K: 7일 임시 격리함]을 추천합니다!"
                .to_string(),
        );
    }

    DryRunReport {
        mode,
        total_bytes,
        total_files,
        targets,
        locked_processes,
        warnings,
    }
}

pub fn execute_clean(
    paths: &[String],
    mode: CleanMode,
    ctx: &PcContext,
) -> CleanExecutionReport {
    let cancel = AtomicBool::new(false);
    let q_root = default_quarantine_root();
    let mut results = Vec::new();
    let mut total_freed_bytes = 0u64;
    let mut succeeded = 0usize;
    let mut failed = 0usize;

    for raw in paths {
        let p = PathBuf::from(raw);
        if let Err(reason) = validate_action_target(&p, ctx) {
            append_audit_log("BLOCKED", raw, &reason, 0, false);
            failed += 1;
            results.push(CleanExecutionItemResult {
                path: raw.clone(),
                success: false,
                freed_bytes: 0,
                skipped_files: 0,
                message: reason,
            });
            continue;
        }

        let before = measure_path(&p, &cancel);
        match mode {
            CleanMode::Quarantine => match move_to_quarantine_in_root(&p, &q_root, "SafeCleanC 정리") {
                Ok((entry, skipped)) => {
                    succeeded += 1;
                    total_freed_bytes = total_freed_bytes.saturating_add(entry.size_bytes);
                    results.push(CleanExecutionItemResult {
                        path: raw.clone(),
                        success: true,
                        freed_bytes: entry.size_bytes,
                        skipped_files: skipped,
                        message: format!("K: 격리함 이동 완료 (7일 보관, 건너뜀 {}개)", skipped),
                    });
                }
                Err(e) => {
                    append_audit_log("QUARANTINE_FAIL", raw, &e, 0, false);
                    failed += 1;
                    results.push(CleanExecutionItemResult {
                        path: raw.clone(),
                        success: false,
                        freed_bytes: 0,
                        skipped_files: 0,
                        message: e,
                    });
                }
            },
            CleanMode::RecycleBin => match move_to_recycle_bin(&p) {
                Ok(()) => {
                    succeeded += 1;
                    total_freed_bytes = total_freed_bytes.saturating_add(before.size_bytes);
                    append_audit_log("RECYCLE_BIN", raw, "Moved to Windows Recycle Bin", before.size_bytes, true);
                    results.push(CleanExecutionItemResult {
                        path: raw.clone(),
                        success: true,
                        freed_bytes: before.size_bytes,
                        skipped_files: 0,
                        message: "Windows 휴지통으로 이동 완료".to_string(),
                    });
                }
                Err(e) => {
                    append_audit_log("RECYCLE_FAIL", raw, &e, 0, false);
                    failed += 1;
                    results.push(CleanExecutionItemResult {
                        path: raw.clone(),
                        success: false,
                        freed_bytes: 0,
                        skipped_files: 0,
                        message: e,
                    });
                }
            },
            CleanMode::Permanent => {
                let skipped = remove_best_effort(&p);
                let after = if p.exists() {
                    measure_path(&p, &cancel).size_bytes
                } else {
                    0
                };
                let freed = before.size_bytes.saturating_sub(after);
                succeeded += 1;
                total_freed_bytes = total_freed_bytes.saturating_add(freed);
                append_audit_log(
                    "PERMANENT_DELETE",
                    raw,
                    &format!("Deleted directly (skipped: {})", skipped),
                    freed,
                    true,
                );
                results.push(CleanExecutionItemResult {
                    path: raw.clone(),
                    success: true,
                    freed_bytes: freed,
                    skipped_files: skipped,
                    message: if skipped == 0 {
                        "영구 삭제 완료".to_string()
                    } else {
                        format!("정리 완료 (사용 중인 파일 {}개 안전하게 건너뜀)", skipped)
                    },
                });
            }
        }
    }

    CleanExecutionReport {
        mode,
        total_freed_bytes,
        succeeded,
        failed,
        results,
    }
}
