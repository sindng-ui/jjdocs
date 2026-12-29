use crate::scanner::models::DirNode;
use chrono::{DateTime, Utc};
use rayon::prelude::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::SystemTime;

#[derive(Debug, Clone, Default)]
pub struct DirStats {
    pub size_bytes: u64,
    pub file_count: u64,
    pub access_denied: u64,
    pub latest_modified: Option<SystemTime>,
    pub denied_samples: Vec<String>,
}

#[cfg(windows)]
pub fn is_reparse_point(meta: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
    (meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0
}

#[cfg(not(windows))]
pub fn is_reparse_point(meta: &fs::Metadata) -> bool {
    meta.file_type().is_symlink()
}

pub fn format_system_time(st: Option<SystemTime>) -> (String, i64) {
    match st {
        Some(t) => {
            let dt: DateTime<Utc> = t.into();
            let now = Utc::now();
            let days = (now - dt).num_days().max(0);
            (dt.format("%Y-%m-%d").to_string(), days)
        }
        None => ("알 수 없음".to_string(), 0),
    }
}

/// Computes exact size, file count, latest modification timestamp, and ACL denied count
/// for a file or directory using rayon parallelism while skipping reparse points.
pub fn measure_path(path: &Path, cancel: &AtomicBool) -> DirStats {
    let mut stats = DirStats::default();
    if cancel.load(Ordering::Relaxed) {
        return stats;
    }

    let meta = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(e) => {
            if e.kind() == std::io::ErrorKind::PermissionDenied {
                stats.access_denied += 1;
                stats
                    .denied_samples
                    .push(path.to_string_lossy().to_string());
            }
            return stats;
        }
    };

    if is_reparse_point(&meta) {
        return stats;
    }

    stats.latest_modified = meta.modified().ok();
    if meta.is_file() {
        stats.size_bytes = meta.len();
        stats.file_count = 1;
        return stats;
    }

    let entries = match fs::read_dir(path) {
        Ok(rd) => rd,
        Err(e) => {
            if e.kind() == std::io::ErrorKind::PermissionDenied {
                stats.access_denied += 1;
                stats
                    .denied_samples
                    .push(path.to_string_lossy().to_string());
            }
            return stats;
        }
    };

    let mut subdirs: Vec<PathBuf> = Vec::new();
    for entry in entries {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        let Ok(entry) = entry else {
            stats.access_denied += 1;
            continue;
        };
        let p = entry.path();
        let Ok(m) = fs::symlink_metadata(&p) else {
            stats.access_denied += 1;
            continue;
        };
        if is_reparse_point(&m) {
            continue;
        }
        if let Ok(mod_t) = m.modified() {
            stats.latest_modified = match stats.latest_modified {
                Some(prev) if prev >= mod_t => Some(prev),
                _ => Some(mod_t),
            };
        }
        if m.is_file() {
            stats.size_bytes = stats.size_bytes.saturating_add(m.len());
            stats.file_count += 1;
        } else if m.is_dir() {
            subdirs.push(p);
        }
    }

    let total_bytes = AtomicU64::new(stats.size_bytes);
    let total_files = AtomicU64::new(stats.file_count);
    let total_denied = AtomicU64::new(stats.access_denied);
    let denied_list: Mutex<Vec<String>> = Mutex::new(stats.denied_samples);
    let latest_lock: Mutex<Option<SystemTime>> = Mutex::new(stats.latest_modified);

    subdirs.par_iter().for_each(|sub| {
        if cancel.load(Ordering::Relaxed) {
            return;
        }
        let child = measure_iterative(sub, cancel);
        total_bytes.fetch_add(child.size_bytes, Ordering::Relaxed);
        total_files.fetch_add(child.file_count, Ordering::Relaxed);
        total_denied.fetch_add(child.access_denied, Ordering::Relaxed);
        if !child.denied_samples.is_empty() {
            if let Ok(mut guard) = denied_list.lock() {
                for s in child.denied_samples {
                    if guard.len() < 12 {
                        guard.push(s);
                    }
                }
            }
        }
        if let Some(t) = child.latest_modified {
            if let Ok(mut guard) = latest_lock.lock() {
                if guard.map(|prev| t > prev).unwrap_or(true) {
                    *guard = Some(t);
                }
            }
        }
    });

    DirStats {
        size_bytes: total_bytes.load(Ordering::Relaxed),
        file_count: total_files.load(Ordering::Relaxed),
        access_denied: total_denied.load(Ordering::Relaxed),
        latest_modified: latest_lock.into_inner().ok().flatten(),
        denied_samples: denied_list.into_inner().unwrap_or_default(),
    }
}

fn measure_iterative(root: &Path, cancel: &AtomicBool) -> DirStats {
    let mut stats = DirStats::default();
    let mut stack = vec![root.to_path_buf()];

    while let Some(dir) = stack.pop() {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        let rd = match fs::read_dir(&dir) {
            Ok(r) => r,
            Err(e) => {
                if e.kind() == std::io::ErrorKind::PermissionDenied {
                    stats.access_denied += 1;
                    if stats.denied_samples.len() < 6 {
                        stats
                            .denied_samples
                            .push(dir.to_string_lossy().to_string());
                    }
                }
                continue;
            }
        };

        for entry in rd {
            let Ok(entry) = entry else {
                stats.access_denied += 1;
                continue;
            };
            let p = entry.path();
            let Ok(m) = fs::symlink_metadata(&p) else {
                stats.access_denied += 1;
                continue;
            };
            if is_reparse_point(&m) {
                continue;
            }
            if let Ok(mod_t) = m.modified() {
                stats.latest_modified = match stats.latest_modified {
                    Some(prev) if prev >= mod_t => Some(prev),
                    _ => Some(mod_t),
                };
            }
            if m.is_file() {
                stats.size_bytes = stats.size_bytes.saturating_add(m.len());
                stats.file_count += 1;
            } else if m.is_dir() {
                stack.push(p);
            }
        }
    }
    stats
}

/// Scans immediate children of key C:\ roots in parallel and returns large directories (>= min_bytes).
pub fn collect_large_directories(
    roots: &[(PathBuf, u32)],
    min_bytes: u64,
    cancel: &AtomicBool,
) -> (Vec<DirNode>, u64, Vec<String>) {
    let mut candidate_dirs: Vec<(PathBuf, u32)> = Vec::new();
    for (root, depth) in roots {
        if !root.exists() {
            continue;
        }
        if let Ok(rd) = fs::read_dir(root) {
            for entry in rd.flatten() {
                let p = entry.path();
                if let Ok(m) = fs::symlink_metadata(&p) {
                    if !is_reparse_point(&m) && m.is_dir() {
                        candidate_dirs.push((p, *depth));
                    }
                }
            }
        }
    }

    let denied_total = AtomicU64::new(0);
    let denied_samples: Mutex<Vec<String>> = Mutex::new(Vec::new());

    let mut nodes: Vec<DirNode> = candidate_dirs
        .par_iter()
        .filter_map(|(path, depth)| {
            if cancel.load(Ordering::Relaxed) {
                return None;
            }
            let st = measure_path(path, cancel);
            if st.access_denied > 0 {
                denied_total.fetch_add(st.access_denied, Ordering::Relaxed);
                if let Ok(mut g) = denied_samples.lock() {
                    for s in st.denied_samples {
                        if g.len() < 15 && !g.contains(&s) {
                            g.push(s);
                        }
                    }
                }
            }
            if st.size_bytes < min_bytes && st.access_denied == 0 {
                return None;
            }
            let (last_mod, _) = format_system_time(st.latest_modified);
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| path.to_string_lossy().to_string());
            Some(DirNode {
                path: path.to_string_lossy().to_string(),
                name,
                size_bytes: st.size_bytes,
                file_count: st.file_count,
                depth: *depth,
                last_modified: last_mod,
                access_denied: st.access_denied > 0,
                delta_bytes: None,
            })
        })
        .collect();

    nodes.sort_by(|a, b| b.size_bytes.cmp(&a.size_bytes));
    (
        nodes,
        denied_total.load(Ordering::Relaxed),
        denied_samples.into_inner().unwrap_or_default(),
    )
}
