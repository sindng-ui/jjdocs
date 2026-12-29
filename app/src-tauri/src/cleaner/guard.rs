use crate::scanner::models::PcContext;
use crate::scanner::walker::is_reparse_point;
use std::fs;
use std::path::Path;

pub fn normalize_win_path(path: &Path) -> String {
    let raw = path.to_string_lossy().replace('/', "\\");
    raw.trim_end_matches('\\').to_ascii_lowercase()
}

fn is_same_or_child(path: &str, base: &str) -> bool {
    path == base || path.starts_with(&format!("{}\\", base))
}

fn is_same_or_parent(path: &str, protected: &str) -> bool {
    path == protected || protected.starts_with(&format!("{}\\", path))
}

/// Hardcoded backend safety guardrail. Even if a UI bug submits a critical OS or user
/// data path, the Rust backend strictly refuses to touch it.
pub fn is_hardcoded_protected(path: &Path) -> bool {
    let p = normalize_win_path(path);
    if p.is_empty() || p.starts_with("\\\\") {
        return true;
    }
    // Block drive roots like "c:" or "k:"
    if p.len() <= 2 && p.ends_with(':') {
        return true;
    }

    // Explicitly allowed Windows cache subpaths
    let allowed_win_subpaths = [
        "c:\\windows\\temp",
        "c:\\windows\\softwaredistribution\\download",
    ];
    if allowed_win_subpaths.iter().any(|a| is_same_or_child(&p, a)) {
        return false;
    }

    // Critical OS & installed program roots
    let blocked_trees = [
        "c:\\windows",
        "c:\\program files",
        "c:\\program files (x86)",
        "c:\\$recycle.bin",
        "c:\\system volume information",
        "c:\\boot",
        "c:\\recovery",
    ];
    if blocked_trees.iter().any(|b| is_same_or_child(&p, b)) {
        return true;
    }

    // Exact critical top-level containers
    let blocked_exact = [
        "c:\\users",
        "c:\\programdata",
        "c:\\programdata\\microsoft",
    ];
    if blocked_exact.iter().any(|b| p == *b) {
        return true;
    }

    // Protect user profile root and personal folders (Documents, Desktop, etc.)
    if p.starts_with("c:\\users\\") {
        let rest = &p["c:\\users\\".len()..];
        let parts: Vec<&str> = rest.split('\\').collect();
        if parts.len() == 1 {
            // C:\Users\<username>
            return true;
        }
        let first_sub = parts[1];
        let personal_roots = [
            "documents",
            "desktop",
            "pictures",
            "music",
            "videos",
            "downloads",
            "favorites",
            "contacts",
            "saved games",
            "onedrive",
        ];
        if personal_roots.contains(&first_sub) {
            return true;
        }
        // Protect AppData container roots
        if parts.len() == 2 && first_sub == "appdata" {
            return true;
        }
        if parts.len() == 3 && first_sub == "appdata" {
            return true; // Local, Roaming, LocalLow roots
        }
        if parts.len() == 4 && first_sub == "appdata" && parts[2] == "local" && parts[3] == "programs" {
            return true;
        }
        // Protect Chrome User Data root and Profile roots — ONLY allow Cache / Code Cache subfolders
        if p.contains("\\google\\chrome\\user data") {
            let is_cache = p.ends_with("\\cache")
                || p.ends_with("\\code cache")
                || p.ends_with("\\gpucache")
                || p.contains("\\cache\\")
                || p.contains("\\code cache\\");
            if !is_cache {
                return true;
            }
        }
    }

    false
}

/// Validates path against hardcoded OS rules and dynamically discovered PC dependencies.
pub fn validate_path_policy(path: &Path, ctx: &PcContext) -> Result<(), String> {
    if is_hardcoded_protected(path) {
        return Err(format!(
            "절대 보호 경로 차단: '{}'은(는) OS 또는 핵심 사용자 데이터 영역입니다.",
            path.display()
        ));
    }

    let norm = normalize_win_path(path);
    for prot in &ctx.protected_paths {
        let pnorm = normalize_win_path(Path::new(prot));
        if pnorm.is_empty() {
            continue;
        }
        if is_same_or_child(&norm, &pnorm) || is_same_or_parent(&norm, &pnorm) {
            return Err(format!(
                "활성 프로젝트 의존성 보호 차단: '{}'은(는) 내 PC 프로젝트에서 사용 중인 '{}'와 연결되어 있습니다.",
                path.display(),
                prot
            ));
        }
    }

    Ok(())
}

/// Full runtime validation including existence and junction/symlink blocking.
pub fn validate_action_target(path: &Path, ctx: &PcContext) -> Result<(), String> {
    validate_path_policy(path, ctx)?;

    let meta = fs::symlink_metadata(path)
        .map_err(|e| format!("대상을 확인할 수 없습니다 ({}): {}", path.display(), e))?;
    if is_reparse_point(&meta) {
        return Err(format!(
            "안전 차단: '{}'은(는) 심볼릭 링크/정션(Reparse Point)이므로 삭제할 수 없습니다.",
            path.display()
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scanner::models::SystemHardwareProfile;
    use std::collections::HashMap;

    fn mock_context() -> PcContext {
        PcContext {
            is_elevated: false,
            hardware: SystemHardwareProfile {
                cpu_name: "AMD Ryzen 5 7500F".into(),
                gpu_names: vec!["NVIDIA GeForce RTX 4070 Ti".into()],
                total_ram_bytes: 32 * 1024 * 1024 * 1024,
                drives: vec![],
                pagefiles: vec![],
            },
            workspace_roots: vec![],
            projects: vec![],
            active_python_homes: vec![r"C:\Users\simja\AppData\Local\Programs\Python\Python311".into()],
            installed_python_versions: vec!["Python311".into(), "Python313".into()],
            active_rust_toolchain: Some("stable-x86_64-pc-windows-gnu".into()),
            uses_w64devkit: true,
            uses_android_gradle: true,
            uses_dotnet_nuget: false,
            uses_electron: true,
            uses_node: true,
            env_vars: HashMap::new(),
            running_processes: vec![],
            amd_service_refs: vec![],
            protected_paths: vec![
                r"C:\Users\simja\AppData\Local\Programs\Python\Python311".into(),
                r"C:\Users\simja\.cargo\w64devkit".into(),
                r"C:\Users\simja\.rustup\toolchains\stable-x86_64-pc-windows-gnu".into(),
                r"C:\Users\simja\AppData\Local\Android\Sdk".into(),
            ],
        }
    }

    #[test]
    fn blocks_critical_os_and_protected_paths() {
        let ctx = mock_context();
        let must_block = [
            r"C:\",
            r"C:\Windows",
            r"C:\Windows\System32",
            r"C:\Windows\Installer",
            r"C:\Windows\WinSxS",
            r"C:\Program Files",
            r"C:\Users\simja",
            r"C:\Users\simja\Documents",
            r"C:\Users\simja\AppData\Local\Programs\Python\Python311",
            r"C:\Users\simja\AppData\Local\Programs\Python",
            r"C:\Users\simja\.cargo\w64devkit",
            r"C:\Users\simja\.cargo",
            r"C:\Users\simja\AppData\Local\Google\Chrome\User Data\Profile 1",
        ];
        for p in must_block {
            assert!(
                validate_path_policy(Path::new(p), &ctx).is_err(),
                "Expected path to be BLOCKED: {}",
                p
            );
        }
    }

    #[test]
    fn allows_known_safe_caches() {
        let ctx = mock_context();
        let must_allow = [
            r"C:\AMD",
            r"C:\Windows\Temp",
            r"C:\Windows\SoftwareDistribution\Download",
            r"C:\Users\simja\AppData\Local\NVIDIA\DXCache",
            r"C:\Users\simja\AppData\Local\uv\cache",
            r"C:\Users\simja\AppData\Local\npm-cache",
            r"C:\Users\simja\AppData\Local\Google\Chrome\User Data\Profile 1\Cache",
            r"C:\Users\simja\AppData\Local\Google\Chrome\User Data\Profile 1\Code Cache",
            r"C:\Users\simja\.cargo\registry",
            r"C:\Users\simja\AppData\Roaming\Python\Python310",
        ];
        for p in must_allow {
            assert!(
                validate_path_policy(Path::new(p), &ctx).is_ok(),
                "Expected path to be ALLOWED: {}",
                p
            );
        }
    }
}
