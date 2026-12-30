use crate::cleaner::guard::is_hardcoded_protected;
use crate::doctor::models::{IoBenchResult, SpawnBenchResult, SpawnCommandMetric};
use crate::doctor::process_profiler::{
    compute_process_deltas, logical_cpu_count, snapshot_processes,
};
use crate::scanner::walker::is_reparse_point;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;
use uuid::Uuid;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// RAII temporary benchmark directory that guarantees cleanup on drop (even on cancel/panic).
pub struct TempBenchDir {
    path: PathBuf,
}

impl TempBenchDir {
    pub fn create_under(parent: &Path, prefix: &str) -> Result<Self, String> {
        if !parent.exists() || !parent.is_dir() {
            return Err(format!("Parent directory does not exist: {}", parent.display()));
        }
        if fs::symlink_metadata(parent)
            .map(|m| is_reparse_point(&m))
            .unwrap_or(false)
        {
            return Err("Refused to benchmark inside a reparse point / symlink".to_string());
        }
        let dir = parent.join(format!("{}_{}", prefix, Uuid::new_v4().simple()));
        fs::create_dir(&dir)
            .map_err(|e| format!("Failed to create temp bench dir: {}", e))?;
        Ok(Self { path: dir })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempBenchDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

pub fn detect_cloud_sync_path(path: &Path) -> bool {
    let low = path.to_string_lossy().to_ascii_lowercase();
    low.contains("onedrive")
        || low.contains("sharepoint")
        || low.contains("dropbox")
        || low.contains("google drive")
        || low.contains("icloud")
}

pub fn detect_network_path(path: &Path) -> bool {
    let s = path.to_string_lossy();
    s.starts_with(r"\\")
}

fn bench_small_files(dir: &Path, ext: &str, count: usize, cancel: &AtomicBool) -> f64 {
    let payload = format!(
        "// DevWorkstation Suite benign benchmark payload {}\n",
        "x".repeat(960)
    );
    let payload_bytes = payload.as_bytes();
    let started = Instant::now();

    for i in 0..count {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        let file = dir.join(format!("sample_{:03}.{}", i, ext));
        if fs::write(&file, payload_bytes).is_ok() {
            let _ = fs::read(&file);
            let _ = fs::metadata(&file);
            let _ = fs::remove_file(&file);
        }
    }
    (started.elapsed().as_secs_f64() * 1000.0 * 10.0).round() / 10.0
}

pub fn run_io_benchmark(workspace_dir: Option<&Path>, cancel: &AtomicBool) -> IoBenchResult {
    let temp_root = std::env::temp_dir();
    let cpus = logical_cpu_count();
    let before = snapshot_processes();
    let started = Instant::now();

    let (temp_bin_ms, temp_code_ms) = match TempBenchDir::create_under(&temp_root, "devsuite_bench") {
        Ok(guard) => {
            let bin_ms = bench_small_files(guard.path(), "bin", 120, cancel);
            let code_ms = bench_small_files(guard.path(), "ts", 120, cancel);
            (bin_ms, code_ms)
        }
        Err(_) => (0.0, 0.0),
    };

    let mut workspace_bin_ms = None;
    let mut workspace_code_ms = None;
    let mut workspace_is_cloud_sync = false;
    let mut workspace_is_network = false;
    let mut valid_workspace_str = None;

    if let Some(ws) = workspace_dir {
        if ws.exists() && ws.is_dir() && !is_hardcoded_protected(ws) {
            workspace_is_cloud_sync = detect_cloud_sync_path(ws);
            workspace_is_network = detect_network_path(ws);
            valid_workspace_str = Some(ws.to_string_lossy().to_string());

            if !cancel.load(Ordering::Relaxed) {
                if let Ok(guard) = TempBenchDir::create_under(ws, ".devsuite_bench_tmp") {
                    workspace_bin_ms = Some(bench_small_files(guard.path(), "bin", 120, cancel));
                    workspace_code_ms = Some(bench_small_files(guard.path(), "ts", 120, cancel));
                }
            }
        }
    }

    let elapsed_ms = started.elapsed().as_millis().max(1) as u64;
    let after = snapshot_processes();
    let culprit_spikes = compute_process_deltas(&before, &after, elapsed_ms, cpus, 8);

    // Prefer workspace DRM ratio if available, else temp DRM ratio
    let drm_extension_ratio = if let (Some(wb), Some(wc)) = (workspace_bin_ms, workspace_code_ms) {
        ((wc / wb.max(1.0)) * 100.0).round() / 100.0
    } else {
        ((temp_code_ms / temp_bin_ms.max(1.0)) * 100.0).round() / 100.0
    };

    let workspace_vs_temp_ratio = workspace_code_ms
        .map(|wc| ((wc / temp_code_ms.max(1.0)) * 100.0).round() / 100.0);

    IoBenchResult {
        temp_dir: temp_root.to_string_lossy().to_string(),
        workspace_dir: valid_workspace_str,
        workspace_is_cloud_sync,
        workspace_is_network,
        temp_bin_ms,
        temp_code_ms,
        workspace_bin_ms,
        workspace_code_ms,
        drm_extension_ratio,
        workspace_vs_temp_ratio,
        culprit_spikes,
    }
}

fn time_command_runs(
    label: &str,
    exe: &str,
    args: &[&str],
    baseline_ms: f64,
    runs: u32,
    note: &str,
    cancel: &AtomicBool,
) -> SpawnCommandMetric {
    let mut times = Vec::new();
    for _ in 0..runs {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        let started = Instant::now();
        let mut cmd = Command::new(exe);
        cmd.args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        #[cfg(windows)]
        {
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
        match cmd.status() {
            Ok(_) => {
                times.push(started.elapsed().as_secs_f64() * 1000.0);
            }
            Err(_) => {
                return SpawnCommandMetric {
                    label: label.to_string(),
                    command: format!("{} {}", exe, args.join(" ")),
                    available: false,
                    runs: 0,
                    avg_ms: 0.0,
                    min_ms: 0.0,
                    max_ms: 0.0,
                    baseline_ms,
                    slowdown_ratio: 0.0,
                    note: "실행 파일 미설치 또는 PATH 없음".to_string(),
                };
            }
        }
    }

    if times.is_empty() {
        return SpawnCommandMetric {
            label: label.to_string(),
            command: format!("{} {}", exe, args.join(" ")),
            available: false,
            runs: 0,
            avg_ms: 0.0,
            min_ms: 0.0,
            max_ms: 0.0,
            baseline_ms,
            slowdown_ratio: 0.0,
            note: "취소됨".to_string(),
        };
    }

    let sum: f64 = times.iter().sum();
    let avg = (sum / times.len() as f64 * 10.0).round() / 10.0;
    let min = (times.iter().cloned().fold(f64::INFINITY, f64::min) * 10.0).round() / 10.0;
    let max = (times.iter().cloned().fold(0.0_f64, f64::max) * 10.0).round() / 10.0;
    let ratio = ((avg / baseline_ms.max(1.0)) * 100.0).round() / 100.0;

    SpawnCommandMetric {
        label: label.to_string(),
        command: format!("{} {}", exe, args.join(" ")),
        available: true,
        runs: times.len() as u32,
        avg_ms: avg,
        min_ms: min,
        max_ms: max,
        baseline_ms,
        slowdown_ratio: ratio,
        note: note.to_string(),
    }
}

pub fn run_spawn_benchmark(cancel: &AtomicBool) -> SpawnBenchResult {
    let cpus = logical_cpu_count();
    let before = snapshot_processes();
    let started = Instant::now();

    let metrics = vec![
        time_command_runs(
            "CMD 기본 프로세스 생성",
            "cmd.exe",
            &["/D", "/C", "exit", "0"],
            35.0,
            3,
            "EDR 프로세스 생성 콜백(PsSetCreateProcessNotifyRoutine) 기본 세금 측정",
            cancel,
        ),
        time_command_runs(
            "PowerShell (-NoProfile)",
            "powershell.exe",
            &["-NoProfile", "-NonInteractive", "-Command", "exit 0"],
            180.0,
            3,
            "AMSI 스크립트 검사 및 .NET 런타임 기동 지연 측정",
            cancel,
        ),
        time_command_runs(
            "PowerShell (사용자 프로필 포함)",
            "powershell.exe",
            &["-NonInteractive", "-Command", "exit 0"],
            220.0,
            2,
            "사용자 $PROFILE 로딩 오버헤드 비교용",
            cancel,
        ),
        time_command_runs(
            "Git CLI 기동",
            "git",
            &["--version"],
            55.0,
            3,
            "AI CLI가 매 턴 수십 번 호출하는 git 바이너리 기동 속도",
            cancel,
        ),
        time_command_runs(
            "Node.js 런타임 기동",
            "node",
            &["-v"],
            60.0,
            3,
            "claude/gemini/codex 등 Node 기반 AI CLI 기동 속도",
            cancel,
        ),
    ];

    let no_profile = metrics
        .iter()
        .find(|m| m.label.contains("-NoProfile") && m.available)
        .map(|m| m.avg_ms);
    let with_profile = metrics
        .iter()
        .find(|m| m.label.contains("프로필 포함") && m.available)
        .map(|m| m.avg_ms);
    let powershell_profile_overhead_ms = match (no_profile, with_profile) {
        (Some(np), Some(wp)) if wp > np => Some(((wp - np) * 10.0).round() / 10.0),
        _ => None,
    };

    let elapsed_ms = started.elapsed().as_millis().max(1) as u64;
    let after = snapshot_processes();
    let culprit_spikes = compute_process_deltas(&before, &after, elapsed_ms, cpus, 8);

    SpawnBenchResult {
        metrics,
        powershell_profile_overhead_ms,
        culprit_spikes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn temp_bench_dir_cleans_up_automatically_on_drop() {
        let root = std::env::temp_dir();
        let captured_path: PathBuf;
        {
            let guard = TempBenchDir::create_under(&root, "devsuite_raii_test").unwrap();
            captured_path = guard.path().to_path_buf();
            assert!(captured_path.exists());
            fs::write(captured_path.join("probe.tmp"), b"ok").unwrap();
        }
        assert!(
            !captured_path.exists(),
            "RAII TempBenchDir must remove directory on drop"
        );
    }

    #[test]
    fn detects_cloud_sync_and_network_paths() {
        assert!(detect_cloud_sync_path(Path::new(
            r"C:\Users\alice\OneDrive - Corp\repo"
        )));
        assert!(!detect_cloud_sync_path(Path::new(r"D:\dev\workspace")));
        assert!(detect_network_path(Path::new(r"\\fileserver\share\repo")));
    }
}
