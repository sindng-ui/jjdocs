use crate::analyzer::context::user_profile_dir;
use crate::cleaner::quarantine::{app_data_root, append_audit_log};
use crate::scanner::models::{DirNode, PcContext, RelocateTarget, SnapshotDiff, SnapshotDiffItem};
use crate::scanner::walker::measure_path;
use crate::win::{elevation, hardware};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use tauri::{AppHandle, Emitter};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;

const ALLOWED_ENV_KEYS: &[&str] = &[
    "UV_CACHE_DIR",
    "NPM_CONFIG_CACHE",
    "GRADLE_USER_HOME",
    "ELECTRON_CACHE",
    "ELECTRON_BUILDER_CACHE",
];

pub fn list_relocate_targets(ctx: &PcContext) -> Vec<RelocateTarget> {
    let profile = user_profile_dir();
    let local = profile.join("AppData").join("Local");
    let cancel = AtomicBool::new(false);

    let specs = [
        (
            "UV_CACHE_DIR",
            "Python uv 캐시 영구 이전",
            "ComfyUI·ai-toolkit(LoRA) 패키지 캐시가 C: 대신 K:에 쌓이도록 설정합니다.",
            r"K:\_dev_caches\uv_cache",
            local.join("uv").join("cache"),
        ),
        (
            "NPM_CONFIG_CACHE",
            "Node.js npm 캐시 영구 이전",
            "npm install 다운로드 캐시가 C: 대신 K:에 저장되도록 설정합니다.",
            r"K:\_dev_caches\npm-cache",
            local.join("npm-cache"),
        ),
        (
            "GRADLE_USER_HOME",
            "Android Gradle 캐시·래퍼 영구 이전",
            ".gradle의 수 GB 캐시와 래퍼 배포본을 K: 드라이브로 영구 이전합니다.",
            r"K:\_dev_caches\gradle_home",
            profile.join(".gradle"),
        ),
        (
            "ELECTRON_CACHE",
            "Electron 바이너리 캐시 영구 이전",
            "Electron 빌드 시 내려받는 바이너리를 K:로 이전합니다.",
            r"K:\_dev_caches\electron_cache",
            local.join("electron"),
        ),
        (
            "ELECTRON_BUILDER_CACHE",
            "electron-builder 캐시 영구 이전",
            "Electron 패키징 캐시(NSIS/winCodeSign)를 K:로 이전합니다.",
            r"K:\_dev_caches\electron_builder_cache",
            local.join("electron-builder"),
        ),
    ];

    specs
        .into_iter()
        .map(|(key, title, desc, proposed, c_path)| {
            let current_val = ctx.env_vars.get(key).cloned();
            let is_relocated = current_val
                .as_deref()
                .map(|v| !v.to_ascii_lowercase().starts_with("c:\\"))
                .unwrap_or(false);
            let c_bytes = if c_path.exists() {
                measure_path(&c_path, &cancel).size_bytes
            } else {
                0
            };
            RelocateTarget {
                env_key: key.to_string(),
                title: title.to_string(),
                description: desc.to_string(),
                current_value: current_val,
                proposed_path: proposed.to_string(),
                current_c_path: c_path.to_string_lossy().to_string(),
                current_c_bytes: c_bytes,
                is_relocated,
            }
        })
        .collect()
}

pub fn apply_env_relocation(env_key: &str, target_dir: &str) -> Result<String, String> {
    if !ALLOWED_ENV_KEYS.contains(&env_key) {
        return Err(format!("허용되지 않은 환경변수 키입니다: {}", env_key));
    }
    let trimmed = target_dir.trim();
    if trimmed.is_empty() || trimmed.to_ascii_lowercase().starts_with("c:\\") {
        return Err("이전 대상 경로는 C: 외의 드라이브(예: K:\\_dev_caches\\...)여야 합니다.".to_string());
    }

    fs::create_dir_all(trimmed)
        .map_err(|e| format!("대상 폴더 생성 실패 ({}): {}", trimmed, e))?;
    hardware::set_hkcu_env_var(env_key, trimmed)?;

    append_audit_log(
        "RELOCATE_ENV",
        trimmed,
        &format!("Set HKCU\\Environment\\{} = {}", env_key, trimmed),
        0,
        true,
    );
    Ok(format!(
        "{} = {} 설정 완료! 새 터미널/앱부터 K: 드라이브에 저장됩니다.",
        env_key, trimmed
    ))
}

pub async fn run_dism_cleanup(app: AppHandle) -> Result<String, String> {
    if !elevation::is_elevated() {
        return Err("DISM WinSxS 정리는 관리자 권한이 필요합니다. 상단 [관리자 권한 재실행]을 먼저 눌러주세요.".to_string());
    }

    let _ = app.emit("dism-log", "DISM /Online /Cleanup-Image /StartComponentCleanup 시작...");
    let mut child = Command::new("DISM.exe")
        .args(["/Online", "/Cleanup-Image", "/StartComponentCleanup"])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("DISM 실행 실패: {}", e))?;

    if let Some(stdout) = child.stdout.take() {
        let mut lines = BufReader::new(stdout).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            let trimmed = line.trim();
            if !trimmed.is_empty() {
                let _ = app.emit("dism-log", trimmed.to_string());
            }
        }
    }

    let status = child
        .wait()
        .await
        .map_err(|e| format!("DISM 대기 중 오류: {}", e))?;

    if status.success() {
        append_audit_log("DISM_CLEANUP", r"C:\Windows\WinSxS", "StartComponentCleanup OK", 0, true);
        let _ = app.emit("dism-log", "✅ DISM 공식 컴포넌트 정리가 완료되었습니다!");
        Ok("DISM WinSxS 정리가 성공적으로 완료되었습니다.".to_string())
    } else {
        append_audit_log(
            "DISM_CLEANUP",
            r"C:\Windows\WinSxS",
            &format!("Exit code {:?}", status.code()),
            0,
            false,
        );
        Err(format!("DISM 종료 코드: {:?}", status.code()))
    }
}

pub fn open_in_explorer(path: &str) -> Result<(), String> {
    let p = Path::new(path);
    let arg = if p.is_file() {
        format!("/select,{}", path)
    } else if p.exists() {
        path.to_string()
    } else if let Some(parent) = p.parent() {
        parent.to_string_lossy().to_string()
    } else {
        return Err("열 수 있는 경로가 아닙니다.".to_string());
    };

    std::process::Command::new("explorer.exe")
        .arg(arg)
        .spawn()
        .map_err(|e| format!("탐색기 실행 실패: {}", e))?;
    Ok(())
}

pub fn open_virtual_memory_settings() -> Result<(), String> {
    std::process::Command::new("SystemPropertiesPerformance.exe")
        .spawn()
        .map_err(|e| format!("가상 메모리 설정 창 열기 실패: {}", e))?;
    Ok(())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct DiskSnapshot {
    timestamp: String,
    c_free_bytes: u64,
    folder_sizes: HashMap<String, u64>,
}

pub fn snapshots_dir() -> PathBuf {
    let d = app_data_root().join("snapshots");
    let _ = fs::create_dir_all(&d);
    d
}

pub fn compute_and_save_snapshot_diff(
    dir: &Path,
    c_free_bytes: u64,
    large_dirs: &[DirNode],
) -> SnapshotDiff {
    let _ = fs::create_dir_all(dir);
    let latest_path = dir.join("latest_snapshot.json");
    let prev: Option<DiskSnapshot> = fs::read_to_string(&latest_path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok());

    let mut current_map: HashMap<String, u64> = HashMap::new();
    for node in large_dirs {
        current_map.insert(node.path.to_ascii_lowercase(), node.size_bytes);
    }

    let diff = if let Some(prev_snap) = prev {
        let mut grown = Vec::new();
        let mut shrunk = Vec::new();
        const MIN_DELTA: i64 = 50 * 1024 * 1024; // 50 MB threshold

        for node in large_dirs {
            let key = node.path.to_ascii_lowercase();
            let prev_sz = prev_snap.folder_sizes.get(&key).copied().unwrap_or(0);
            let delta = (node.size_bytes as i64) - (prev_sz as i64);
            if delta >= MIN_DELTA {
                grown.push(SnapshotDiffItem {
                    path: node.path.clone(),
                    previous_bytes: prev_sz,
                    current_bytes: node.size_bytes,
                    delta_bytes: delta,
                });
            } else if delta <= -MIN_DELTA {
                shrunk.push(SnapshotDiffItem {
                    path: node.path.clone(),
                    previous_bytes: prev_sz,
                    current_bytes: node.size_bytes,
                    delta_bytes: delta,
                });
            }
        }
        grown.sort_by(|a, b| b.delta_bytes.cmp(&a.delta_bytes));
        shrunk.sort_by(|a, b| a.delta_bytes.cmp(&b.delta_bytes));
        grown.truncate(15);
        shrunk.truncate(15);

        SnapshotDiff {
            previous_timestamp: Some(prev_snap.timestamp),
            c_free_delta_bytes: (c_free_bytes as i64) - (prev_snap.c_free_bytes as i64),
            grown_folders: grown,
            shrunk_folders: shrunk,
        }
    } else {
        SnapshotDiff {
            previous_timestamp: None,
            c_free_delta_bytes: 0,
            grown_folders: Vec::new(),
            shrunk_folders: Vec::new(),
        }
    };

    let next_snap = DiskSnapshot {
        timestamp: Utc::now().to_rfc3339(),
        c_free_bytes,
        folder_sizes: current_map,
    };
    if let Ok(json) = serde_json::to_string(&next_snap) {
        let _ = fs::write(&latest_path, json);
    }

    diff
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_snapshot_growth_and_shrink_diff() {
        let tmp = std::env::temp_dir().join(format!("safecleanc_snap_{}", uuid::Uuid::new_v4()));
        let first = vec![
            DirNode {
                path: r"C:\Users\simja\AppData\Local\NVIDIA".into(),
                name: "NVIDIA".into(),
                size_bytes: 1_000_000_000,
                file_count: 100,
                depth: 2,
                last_modified: "2026-12-29".into(),
                access_denied: false,
                delta_bytes: None,
            },
            DirNode {
                path: r"C:\AMD".into(),
                name: "AMD".into(),
                size_bytes: 3_400_000_000,
                file_count: 500,
                depth: 1,
                last_modified: "2024-08-11".into(),
                access_denied: false,
                delta_bytes: None,
            },
        ];
        let d1 = compute_and_save_snapshot_diff(&tmp, 15_000_000_000, &first);
        assert!(d1.previous_timestamp.is_none());

        let second = vec![
            DirNode {
                path: r"C:\Users\simja\AppData\Local\NVIDIA".into(),
                name: "NVIDIA".into(),
                size_bytes: 2_200_000_000,
                file_count: 150,
                depth: 2,
                last_modified: "2026-12-29".into(),
                access_denied: false,
                delta_bytes: None,
            },
            DirNode {
                path: r"C:\AMD".into(),
                name: "AMD".into(),
                size_bytes: 100_000_000,
                file_count: 10,
                depth: 1,
                last_modified: "2026-12-29".into(),
                access_denied: false,
                delta_bytes: None,
            },
        ];
        let d2 = compute_and_save_snapshot_diff(&tmp, 18_000_000_000, &second);
        assert!(d2.previous_timestamp.is_some());
        assert_eq!(d2.c_free_delta_bytes, 3_000_000_000);
        assert_eq!(d2.grown_folders.len(), 1);
        assert_eq!(d2.grown_folders[0].delta_bytes, 1_200_000_000);
        assert_eq!(d2.shrunk_folders.len(), 1);
        assert_eq!(d2.shrunk_folders[0].delta_bytes, -3_300_000_000);

        let _ = fs::remove_dir_all(&tmp);
    }
}
