use crate::scanner::models::{PcContext, WorkspaceProject};
use crate::scanner::walker::format_system_time;
use crate::win::{elevation, hardware};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

pub fn user_profile_dir() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Users\Default"))
}

pub fn detect_default_workspace_roots() -> Vec<String> {
    let candidates = [
        r"K:\Antigravity_Projects\gitbase",
        r"K:\Comfy-Desktop",
        r"K:\compy",
    ];
    let mut found = Vec::new();
    for c in candidates {
        if Path::new(c).is_dir() {
            found.push(c.to_string());
        }
    }
    found
}

/// Parses `home = <path>` from a Python `pyvenv.cfg` file.
pub fn parse_pyvenv_home(content: &str) -> Option<String> {
    for line in content.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("home") {
            let rest = rest.trim_start();
            if let Some(val) = rest.strip_prefix('=') {
                let cleaned = val.trim().trim_matches('"').to_string();
                if !cleaned.is_empty() {
                    return Some(cleaned);
                }
            }
        }
    }
    None
}

/// Parses `default_toolchain = "..."` from `%USERPROFILE%\.rustup\settings.toml`.
pub fn parse_rustup_default_toolchain(content: &str) -> Option<String> {
    for line in content.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("default_toolchain") {
            let rest = rest.trim_start();
            if let Some(val) = rest.strip_prefix('=') {
                let cleaned = val.trim().trim_matches('"').trim_matches('\'').to_string();
                if !cleaned.is_empty() {
                    return Some(cleaned);
                }
            }
        }
    }
    None
}

fn find_pyvenv_home(project_dir: &Path) -> Option<String> {
    for sub in ["venv", ".venv", "comfy3\\.venv"] {
        let cfg = project_dir.join(sub).join("pyvenv.cfg");
        if cfg.is_file() {
            if let Ok(text) = fs::read_to_string(&cfg) {
                if let Some(home) = parse_pyvenv_home(&text) {
                    return Some(home);
                }
            }
        }
    }
    None
}

fn inspect_project_dir(dir: &Path) -> Option<WorkspaceProject> {
    let name = dir.file_name()?.to_string_lossy().to_string();
    let mut stacks = Vec::new();

    if dir.join("package.json").is_file() {
        stacks.push("Node".to_string());
        if let Ok(pkg) = fs::read_to_string(dir.join("package.json")) {
            if pkg.contains("\"electron\"") || pkg.contains("electron-builder") {
                stacks.push("Electron".to_string());
            }
        }
    }
    if dir.join("Cargo.toml").is_file()
        || dir.join("src-tauri").join("Cargo.toml").is_file()
        || dir.join("app").join("src-tauri").join("Cargo.toml").is_file()
    {
        stacks.push("Rust/Tauri".to_string());
    }
    let python_home = find_pyvenv_home(dir);
    if python_home.is_some()
        || dir.join("requirements.txt").is_file()
        || dir.join("pyproject.toml").is_file()
    {
        stacks.push("Python".to_string());
    }
    if dir.join("build.gradle").is_file()
        || dir.join("android").is_dir()
        || dir.join("src-tauri").join("gen").join("android").is_dir()
    {
        stacks.push("Android/Gradle".to_string());
    }
    if let Ok(rd) = fs::read_dir(dir) {
        for e in rd.flatten() {
            if e.path()
                .extension()
                .map(|x| x.eq_ignore_ascii_case("csproj"))
                .unwrap_or(false)
            {
                stacks.push(".NET".to_string());
                break;
            }
        }
    }

    if stacks.is_empty() {
        return None;
    }

    let (last_modified, _) = format_system_time(fs::metadata(dir).ok().and_then(|m| m.modified().ok()));
    Some(WorkspaceProject {
        name,
        path: dir.to_string_lossy().to_string(),
        stacks,
        python_home,
        last_modified,
    })
}

fn push_unique_ci(vec: &mut Vec<String>, val: String) {
    let low = val.to_ascii_lowercase();
    if !vec.iter().any(|x| x.to_ascii_lowercase() == low) {
        vec.push(val);
    }
}

pub fn discover_pc_context(workspace_roots: &[String]) -> PcContext {
    let profile_dir = user_profile_dir();
    let roots: Vec<String> = if workspace_roots.is_empty() {
        detect_default_workspace_roots()
    } else {
        workspace_roots.to_vec()
    };

    let mut projects = Vec::new();
    let mut active_python_homes = Vec::new();
    let mut uses_w64devkit = false;
    let mut uses_android_gradle = false;
    let mut uses_dotnet_nuget = false;
    let mut uses_electron = false;
    let mut uses_node = false;

    for root_str in &roots {
        let root_path = Path::new(root_str);
        if !root_path.is_dir() {
            continue;
        }
        // Check root itself as a project (e.g. K:\compy)
        if let Some(proj) = inspect_project_dir(root_path) {
            if let Some(ref py) = proj.python_home {
                push_unique_ci(&mut active_python_homes, py.clone());
            }
            if proj.stacks.iter().any(|s| s == "Android/Gradle") {
                uses_android_gradle = true;
            }
            if proj.stacks.iter().any(|s| s == ".NET") {
                uses_dotnet_nuget = true;
            }
            if proj.stacks.iter().any(|s| s == "Electron") {
                uses_electron = true;
            }
            if proj.stacks.iter().any(|s| s == "Node") {
                uses_node = true;
            }
            projects.push(proj);
        }

        if let Ok(rd) = fs::read_dir(root_path) {
            for entry in rd.flatten() {
                let p = entry.path();
                if !p.is_dir() {
                    continue;
                }
                if let Some(proj) = inspect_project_dir(&p) {
                    if let Some(ref py) = proj.python_home {
                        push_unique_ci(&mut active_python_homes, py.clone());
                    }
                    if proj.stacks.iter().any(|s| s == "Android/Gradle") {
                        uses_android_gradle = true;
                    }
                    if proj.stacks.iter().any(|s| s == ".NET") {
                        uses_dotnet_nuget = true;
                    }
                    if proj.stacks.iter().any(|s| s == "Electron") {
                        uses_electron = true;
                    }
                    if proj.stacks.iter().any(|s| s == "Node") {
                        uses_node = true;
                    }
                    // Check .cargo/config.toml for w64devkit reference
                    for cfg_rel in ["src-tauri\\.cargo\\config.toml", "app\\src-tauri\\.cargo\\config.toml"] {
                        let cfg = p.join(cfg_rel);
                        if let Ok(txt) = fs::read_to_string(&cfg) {
                            if txt.to_ascii_lowercase().contains("w64devkit") {
                                uses_w64devkit = true;
                            }
                        }
                    }
                    projects.push(proj);
                }
            }
        }
    }

    // Detect active rustup default toolchain
    let rustup_settings = profile_dir.join(".rustup").join("settings.toml");
    let active_rust_toolchain = fs::read_to_string(&rustup_settings)
        .ok()
        .and_then(|s| parse_rustup_default_toolchain(&s));

    if active_rust_toolchain
        .as_deref()
        .map(|t| t.contains("gnu"))
        .unwrap_or(false)
        && profile_dir.join(".cargo").join("w64devkit").is_dir()
    {
        uses_w64devkit = true;
    }

    // Detect installed per-user Python versions
    let mut installed_python_versions = Vec::new();
    let py_programs = profile_dir
        .join("AppData")
        .join("Local")
        .join("Programs")
        .join("Python");
    if let Ok(rd) = fs::read_dir(&py_programs) {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with("Python3") && e.path().is_dir() {
                installed_python_versions.push(name);
            }
        }
    }

    // Collect relevant environment variables (HKCU + current process fallback)
    let tracked_envs = [
        "HF_HOME",
        "TORCH_HOME",
        "OLLAMA_MODELS",
        "CUDA_PATH",
        "UV_CACHE_DIR",
        "NPM_CONFIG_CACHE",
        "GRADLE_USER_HOME",
        "ELECTRON_CACHE",
        "ELECTRON_BUILDER_CACHE",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "ANDROID_HOME",
    ];
    let mut env_vars = HashMap::new();
    for key in tracked_envs {
        if let Some(v) = hardware::read_hkcu_env_var(key).or_else(|| std::env::var(key).ok()) {
            if !v.trim().is_empty() {
                env_vars.insert(key.to_string(), v);
            }
        }
    }

    // Build dynamic protected path list
    let mut protected_paths = Vec::new();
    for py_home in &active_python_homes {
        push_unique_ci(&mut protected_paths, py_home.clone());
    }
    if let Some(ref tc) = active_rust_toolchain {
        let tc_path = profile_dir.join(".rustup").join("toolchains").join(tc);
        push_unique_ci(&mut protected_paths, tc_path.to_string_lossy().to_string());
    }
    if uses_w64devkit {
        let devkit = profile_dir.join(".cargo").join("w64devkit");
        push_unique_ci(&mut protected_paths, devkit.to_string_lossy().to_string());
    }
    if uses_android_gradle {
        let sdk = profile_dir
            .join("AppData")
            .join("Local")
            .join("Android")
            .join("Sdk");
        if sdk.is_dir() {
            push_unique_ci(&mut protected_paths, sdk.to_string_lossy().to_string());
        }
    }

    PcContext {
        is_elevated: elevation::is_elevated(),
        hardware: hardware::get_system_hardware_profile(),
        workspace_roots: roots,
        projects,
        active_python_homes,
        installed_python_versions,
        active_rust_toolchain,
        uses_w64devkit,
        uses_android_gradle,
        uses_dotnet_nuget,
        uses_electron,
        uses_node,
        env_vars,
        running_processes: hardware::get_running_processes(),
        amd_service_refs: hardware::find_services_referencing(r"c:\amd"),
        protected_paths,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_pyvenv_cfg_home() {
        let sample = r#"
home = C:\Users\simja\AppData\Local\Programs\Python\Python311
include-system-site-packages = false
version = 3.11.9
"#;
        assert_eq!(
            parse_pyvenv_home(sample).as_deref(),
            Some(r"C:\Users\simja\AppData\Local\Programs\Python\Python311")
        );
    }

    #[test]
    fn parses_rustup_default_toolchain() {
        let sample = "default_toolchain = \"stable-x86_64-pc-windows-gnu\"\nprofile = \"default\"\n";
        assert_eq!(
            parse_rustup_default_toolchain(sample).as_deref(),
            Some("stable-x86_64-pc-windows-gnu")
        );
    }

    #[test]
    fn inspects_synthetic_workspace_project() {
        let tmp = std::env::temp_dir().join(format!("safecleanc_ctx_{}", uuid::Uuid::new_v4()));
        let proj = tmp.join("demo_lora");
        let venv = proj.join("venv");
        fs::create_dir_all(&venv).unwrap();
        fs::write(
            venv.join("pyvenv.cfg"),
            "home = C:\\Users\\test\\Python311\nversion = 3.11.9\n",
        )
        .unwrap();
        fs::write(proj.join("package.json"), r#"{"devDependencies":{"electron":"30.0.0"}}"#).unwrap();

        let inspected = inspect_project_dir(&proj).expect("should detect project");
        assert!(inspected.stacks.contains(&"Python".to_string()));
        assert!(inspected.stacks.contains(&"Node".to_string()));
        assert!(inspected.stacks.contains(&"Electron".to_string()));
        assert_eq!(
            inspected.python_home.as_deref(),
            Some(r"C:\Users\test\Python311")
        );

        let _ = fs::remove_dir_all(&tmp);
    }
}
