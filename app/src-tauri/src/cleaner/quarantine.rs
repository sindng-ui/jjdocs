use crate::scanner::models::{AuditEntry, QuarantineEntry};
use crate::scanner::walker::is_reparse_point;
use crate::win::hardware;
use chrono::{DateTime, Duration, Utc};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use uuid::Uuid;

pub fn app_data_root() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let dir = base.join("SafeCleanC");
    let _ = fs::create_dir_all(&dir);
    dir
}

/// Chooses `K:\_SafeCleanC_Quarantine` when K: exists, else the largest free non-C fixed drive.
pub fn default_quarantine_root() -> PathBuf {
    if Path::new(r"K:\").exists() {
        return PathBuf::from(r"K:\_SafeCleanC_Quarantine");
    }
    let best = hardware::get_all_fixed_drives()
        .into_iter()
        .filter(|d| !d.drive.eq_ignore_ascii_case("C:"))
        .max_by_key(|d| d.free_bytes);
    if let Some(d) = best {
        return PathBuf::from(format!("{}\\_SafeCleanC_Quarantine", d.drive));
    }
    app_data_root().join("quarantine")
}

pub fn append_audit_log(action: &str, path: &str, detail: &str, bytes: u64, success: bool) {
    let entry = AuditEntry {
        timestamp: Utc::now().to_rfc3339(),
        action: action.to_string(),
        path: path.to_string(),
        detail: detail.to_string(),
        bytes,
        success,
    };
    let log_path = app_data_root().join("audit.jsonl");
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(log_path) {
        if let Ok(line) = serde_json::to_string(&entry) {
            let _ = writeln!(file, "{}", line);
        }
    }
}

pub fn read_audit_log(limit: usize) -> Vec<AuditEntry> {
    let log_path = app_data_root().join("audit.jsonl");
    let Ok(content) = fs::read_to_string(log_path) else {
        return Vec::new();
    };
    let mut entries: Vec<AuditEntry> = content
        .lines()
        .filter_map(|l| serde_json::from_str::<AuditEntry>(l).ok())
        .collect();
    entries.reverse();
    entries.truncate(limit);
    entries
}

#[derive(Default)]
struct CopyStats {
    bytes: u64,
    files: u64,
    skipped: u64,
}

fn copy_recursive_safe(src: &Path, dst: &Path) -> Result<CopyStats, String> {
    let meta = fs::symlink_metadata(src)
        .map_err(|e| format!("Failed to read source metadata {}: {}", src.display(), e))?;
    if is_reparse_point(&meta) {
        return Ok(CopyStats::default());
    }
    if meta.is_file() {
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create parent dir {}: {}", parent.display(), e))?;
        }
        fs::copy(src, dst)
            .map_err(|e| format!("Failed to copy file {}: {}", src.display(), e))?;
        return Ok(CopyStats {
            bytes: meta.len(),
            files: 1,
            skipped: 0,
        });
    }

    fs::create_dir_all(dst)
        .map_err(|e| format!("Failed to create target dir {}: {}", dst.display(), e))?;

    let mut stats = CopyStats::default();
    let rd = fs::read_dir(src)
        .map_err(|e| format!("Failed to read dir {}: {}", src.display(), e))?;
    for entry in rd.flatten() {
        let child_src = entry.path();
        let child_dst = dst.join(entry.file_name());
        let Ok(m) = fs::symlink_metadata(&child_src) else {
            stats.skipped += 1;
            continue;
        };
        if is_reparse_point(&m) {
            continue;
        }
        if m.is_file() {
            match fs::copy(&child_src, &child_dst) {
                Ok(n) => {
                    stats.bytes = stats.bytes.saturating_add(n);
                    stats.files += 1;
                }
                Err(_) => {
                    stats.skipped += 1;
                }
            }
        } else if m.is_dir() {
            if let Ok(sub) = copy_recursive_safe(&child_src, &child_dst) {
                stats.bytes = stats.bytes.saturating_add(sub.bytes);
                stats.files += sub.files;
                stats.skipped += sub.skipped;
            } else {
                stats.skipped += 1;
            }
        }
    }
    Ok(stats)
}

/// Removes files/directories best-effort, returning number of locked/skipped files.
pub fn remove_best_effort(path: &Path) -> u64 {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return 0;
    };
    if is_reparse_point(&meta) {
        return 0;
    }
    if meta.is_file() {
        return if fs::remove_file(path).is_ok() { 0 } else { 1 };
    }
    let mut skipped = 0u64;
    if let Ok(rd) = fs::read_dir(path) {
        for entry in rd.flatten() {
            skipped += remove_best_effort(&entry.path());
        }
    }
    if skipped == 0 {
        let _ = fs::remove_dir(path);
    }
    skipped
}

/// Moves a file or directory from C:\ to the Quarantine root (default `K:\_SafeCleanC_Quarantine`).
/// Safety guarantee: NEVER removes the original unless the copy verification succeeds first.
pub fn move_to_quarantine_in_root(
    original: &Path,
    quarantine_root: &Path,
    reason: &str,
) -> Result<(QuarantineEntry, u64), String> {
    fs::create_dir_all(quarantine_root)
        .map_err(|e| format!("격리 폴더 생성 실패 ({}): {}", quarantine_root.display(), e))?;

    let id = Uuid::new_v4().to_string();
    let slot_dir = quarantine_root.join(&id);
    let leaf_name = original
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "item".to_string());
    let payload_path = slot_dir.join("payload").join(&leaf_name);

    let copy_stats = match copy_recursive_safe(original, &payload_path) {
        Ok(st) => st,
        Err(e) => {
            let _ = fs::remove_dir_all(&slot_dir);
            return Err(format!("격리 복사 실패 (원본 무손상 유지): {}", e));
        }
    };

    if copy_stats.files == 0 && copy_stats.skipped > 0 {
        let _ = fs::remove_dir_all(&slot_dir);
        return Err("모든 파일이 잠겨 있어 격리할 수 없습니다 (원본 무손상 유지).".to_string());
    }

    let now = Utc::now();
    let expires = now + Duration::days(7);
    let entry = QuarantineEntry {
        id: id.clone(),
        original_path: original.to_string_lossy().to_string(),
        quarantine_path: payload_path.to_string_lossy().to_string(),
        size_bytes: copy_stats.bytes,
        file_count: copy_stats.files,
        created_at: now.to_rfc3339(),
        expires_at: expires.to_rfc3339(),
        reason: reason.to_string(),
        days_remaining: 7,
    };

    let manifest_path = slot_dir.join("manifest.json");
    let json = serde_json::to_string_pretty(&entry)
        .map_err(|e| format!("매니페스트 직렬화 실패: {}", e))?;
    if let Err(e) = fs::write(&manifest_path, json) {
        let _ = fs::remove_dir_all(&slot_dir);
        return Err(format!("매니페스트 저장 실패 (원본 무손상 유지): {}", e));
    }

    // Copy + manifest succeeded -> now safely remove original on C:\
    let remove_skipped = remove_best_effort(original);
    let total_skipped = copy_stats.skipped.max(remove_skipped);

    append_audit_log(
        "QUARANTINE",
        &entry.original_path,
        &format!("Moved to {} (skipped: {})", entry.quarantine_path, total_skipped),
        entry.size_bytes,
        true,
    );

    Ok((entry, total_skipped))
}

pub fn list_quarantine_in_root(quarantine_root: &Path) -> Vec<QuarantineEntry> {
    let Ok(rd) = fs::read_dir(quarantine_root) else {
        return Vec::new();
    };
    let now = Utc::now();
    let mut list = Vec::new();
    for entry in rd.flatten() {
        let manifest = entry.path().join("manifest.json");
        if let Ok(txt) = fs::read_to_string(&manifest) {
            if let Ok(mut q) = serde_json::from_str::<QuarantineEntry>(&txt) {
                if let Ok(exp) = DateTime::parse_from_rfc3339(&q.expires_at) {
                    q.days_remaining = (exp.with_timezone(&Utc) - now).num_days().max(0);
                }
                list.push(q);
            }
        }
    }
    list.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    list
}

pub fn restore_from_quarantine_in_root(
    id: &str,
    quarantine_root: &Path,
) -> Result<QuarantineEntry, String> {
    let slot_dir = quarantine_root.join(id);
    let manifest_path = slot_dir.join("manifest.json");
    let txt = fs::read_to_string(&manifest_path)
        .map_err(|_| format!("격리 항목을 찾을 수 없습니다: {}", id))?;
    let entry: QuarantineEntry =
        serde_json::from_str(&txt).map_err(|e| format!("매니페스트 손상: {}", e))?;

    let src = PathBuf::from(&entry.quarantine_path);
    let dst = PathBuf::from(&entry.original_path);
    copy_recursive_safe(&src, &dst)
        .map_err(|e| format!("원복 복사 실패 (격리본 유지됨): {}", e))?;

    let _ = fs::remove_dir_all(&slot_dir);
    append_audit_log(
        "RESTORE",
        &entry.original_path,
        &format!("Restored from quarantine id={}", id),
        entry.size_bytes,
        true,
    );
    Ok(entry)
}

pub fn purge_quarantine_in_root(
    id: &str,
    quarantine_root: &Path,
) -> Result<QuarantineEntry, String> {
    let slot_dir = quarantine_root.join(id);
    let manifest_path = slot_dir.join("manifest.json");
    let txt = fs::read_to_string(&manifest_path)
        .map_err(|_| format!("격리 항목을 찾을 수 없습니다: {}", id))?;
    let entry: QuarantineEntry =
        serde_json::from_str(&txt).map_err(|e| format!("매니페스트 손상: {}", e))?;

    fs::remove_dir_all(&slot_dir).map_err(|e| format!("격리 항목 삭제 실패: {}", e))?;
    append_audit_log(
        "PURGE_QUARANTINE",
        &entry.original_path,
        &format!("Permanently purged quarantine id={}", id),
        entry.size_bytes,
        true,
    );
    Ok(entry)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quarantine_restore_and_purge_roundtrip() {
        let sandbox =
            std::env::temp_dir().join(format!("safecleanc_qtest_{}", Uuid::new_v4()));
        let orig_dir = sandbox.join("fake_cache");
        let q_root = sandbox.join("quarantine_root");
        fs::create_dir_all(orig_dir.join("sub")).unwrap();
        fs::write(orig_dir.join("a.bin"), b"hello-safecleanc-12345").unwrap();
        fs::write(orig_dir.join("sub").join("b.txt"), b"nested-payload").unwrap();

        // 1. Quarantine move
        let (entry, skipped) =
            move_to_quarantine_in_root(&orig_dir, &q_root, "unit test").unwrap();
        assert_eq!(skipped, 0);
        assert_eq!(entry.file_count, 2);
        assert!(!orig_dir.exists(), "original should be removed after verified copy");
        assert!(Path::new(&entry.quarantine_path).exists());

        let listed = list_quarantine_in_root(&q_root);
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].id, entry.id);

        // 2. Restore 1-click
        restore_from_quarantine_in_root(&entry.id, &q_root).unwrap();
        assert!(orig_dir.exists(), "original should be restored");
        assert_eq!(
            fs::read(orig_dir.join("a.bin")).unwrap(),
            b"hello-safecleanc-12345"
        );
        assert_eq!(
            fs::read(orig_dir.join("sub").join("b.txt")).unwrap(),
            b"nested-payload"
        );
        assert!(list_quarantine_in_root(&q_root).is_empty());

        // 3. Quarantine again and permanently purge
        let (entry2, _) = move_to_quarantine_in_root(&orig_dir, &q_root, "purge test").unwrap();
        purge_quarantine_in_root(&entry2.id, &q_root).unwrap();
        assert!(!orig_dir.exists());
        assert!(list_quarantine_in_root(&q_root).is_empty());

        let _ = fs::remove_dir_all(&sandbox);
    }
}
