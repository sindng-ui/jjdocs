use crate::analyzer::context::user_profile_dir;
use crate::scanner::models::{CleanItem, PcContext, SafetyTier};
use crate::scanner::walker::{format_system_time, measure_path};
use rayon::prelude::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

fn make_id(prefix: &str, path: &Path) -> String {
    let clean: String = path
        .to_string_lossy()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' })
        .collect();
    format!("{}_{}", prefix, clean)
}

fn projects_with_stack(ctx: &PcContext, stack: &str) -> Vec<String> {
    ctx.projects
        .iter()
        .filter(|p| p.stacks.iter().any(|s| s == stack))
        .map(|p| p.name.clone())
        .take(8)
        .collect()
}

fn has_running_process(ctx: &PcContext, needle: &str) -> bool {
    let low = needle.to_ascii_lowercase();
    ctx.running_processes
        .iter()
        .any(|p| p.to_ascii_lowercase().contains(&low))
}

struct RuleSpec {
    id_prefix: &'static str,
    path: PathBuf,
    title: String,
    category: String,
    tier: SafetyTier,
    purpose: String,
    used_by: Vec<String>,
    impact_if_deleted: String,
    recommended_action: String,
    requires_admin: bool,
    can_delete: bool,
    can_quarantine: bool,
    relocate_env_key: Option<String>,
    min_bytes: u64,
}

fn eval_rule(spec: RuleSpec, cancel: &AtomicBool) -> Option<CleanItem> {
    if cancel.load(Ordering::Relaxed) || !spec.path.exists() {
        return None;
    }
    let st = measure_path(&spec.path, cancel);
    if st.size_bytes < spec.min_bytes && st.access_denied == 0 {
        return None;
    }
    let (last_modified, days_since_modified) = format_system_time(st.latest_modified);
    Some(CleanItem {
        id: make_id(spec.id_prefix, &spec.path),
        path: spec.path.to_string_lossy().to_string(),
        title: spec.title,
        category: spec.category,
        tier: spec.tier,
        size_bytes: st.size_bytes,
        file_count: st.file_count,
        last_modified,
        days_since_modified,
        purpose: spec.purpose,
        used_by: spec.used_by,
        impact_if_deleted: spec.impact_if_deleted,
        recommended_action: spec.recommended_action,
        requires_admin: spec.requires_admin || st.access_denied > 0,
        access_denied_partial: st.access_denied > 0,
        can_delete: spec.can_delete,
        can_quarantine: spec.can_quarantine,
        relocate_env_key: spec.relocate_env_key,
        snapshot_delta_bytes: None,
    })
}

pub fn evaluate_builtin_rules(ctx: &PcContext, cancel: &AtomicBool) -> Vec<CleanItem> {
    let profile = user_profile_dir();
    let local = profile.join("AppData").join("Local");
    let roaming = profile.join("AppData").join("Roaming");
    let mut items = Vec::new();

    // 1. C:\pagefile.sys vs K:\pagefile.sys diagnostic
    if let Some(c_pf) = ctx.hardware.pagefiles.iter().find(|p| p.drive.eq_ignore_ascii_case("C:")) {
        let other_pf = ctx
            .hardware
            .pagefiles
            .iter()
            .find(|p| !p.drive.eq_ignore_ascii_case("C:") && p.size_bytes >= 8 * 1024 * 1024 * 1024);
        if c_pf.size_bytes >= 2 * 1024 * 1024 * 1024 {
            let other_desc = other_pf
                .map(|o| format!("이미 {} 드라이브에 {:.1} GB 가상메모리가 잡혀 있습니다.", o.drive, o.size_bytes as f64 / 1073741824.0))
                .unwrap_or_else(|| "다른 여유 드라이브(K:)로 가상메모리를 분산할 수 있습니다.".to_string());
            items.push(CleanItem {
                id: "sys_pagefile_c".to_string(),
                path: c_pf.path.clone(),
                title: "Windows 가상메모리 (C:\\pagefile.sys)".to_string(),
                category: "시스템 설정".to_string(),
                tier: SafetyTier::Relocate,
                size_bytes: c_pf.size_bytes,
                file_count: 1,
                last_modified: "시스템 활성".to_string(),
                days_since_modified: 0,
                purpose: format!(
                    "RAM({:.0} GB) 보조용 페이징 파일입니다. {}",
                    ctx.hardware.total_ram_bytes as f64 / 1073741824.0,
                    other_desc
                ),
                used_by: vec!["Windows OS".to_string()],
                impact_if_deleted: "파일 직접 삭제는 불가하며, Windows 가상메모리 설정에서 C:를 1024 MB로 줄이면 안전하게 영구 확보됩니다.".to_string(),
                recommended_action: "가상메모리 설정에서 C:를 1024 MB 고정으로 축소 (+14GB+ 영구 확보)".to_string(),
                requires_admin: true,
                access_denied_partial: false,
                can_delete: false,
                can_quarantine: false,
                relocate_env_key: None,
                snapshot_delta_bytes: None,
            });
        }
    }

    // 2. C:\AMD installer extraction cache (cross-checked against GPU & Windows services)
    let has_nvidia = ctx.hardware.gpu_names.iter().any(|g| g.to_ascii_lowercase().contains("nvidia"));
    let has_amd_gpu = ctx.hardware.gpu_names.iter().any(|g| {
        let l = g.to_ascii_lowercase();
        l.contains("radeon") || (l.contains("amd") && !l.contains("ryzen"))
    });
    let amd_safe = ctx.amd_service_refs.is_empty() && (!has_amd_gpu || has_nvidia);
    if let Some(mut item) = eval_rule(
        RuleSpec {
            id_prefix: "amd",
            path: PathBuf::from(r"C:\AMD"),
            title: "AMD 드라이버/칩셋 임시 설치 압축 해제 폴더 (C:\\AMD)".to_string(),
            category: "드라이버 설치 캐시".to_string(),
            tier: if amd_safe { SafetyTier::Safe } else { SafetyTier::Review },
            purpose: format!(
                "과거 AMD 그래픽/Ryzen 칩셋 드라이버 설치 시 압축을 풀고 남은 임시 설치 폴더입니다. 현재 GPU: {}, C:\\AMD 서비스 참조: {}건.",
                ctx.hardware.gpu_names.join(", "),
                ctx.amd_service_refs.len()
            ),
            used_by: if ctx.amd_service_refs.is_empty() {
                vec!["참조 없음 (실제 드라이버는 DriverStore에 설치됨)".to_string()]
            } else {
                ctx.amd_service_refs.clone()
            },
            impact_if_deleted: "실제 동작 중인 Ryzen 칩셋 드라이버에 영향이 전혀 없습니다. (단, 내부 일부 폴더가 관리자 ACL로 보호되어 관리자 모드 실행 시 전체 용량이 보입니다.)".to_string(),
            recommended_action: "관리자 권한으로 완전 정리 (또는 K: 격리)".to_string(),
            requires_admin: true,
            can_delete: amd_safe,
            can_quarantine: true,
            relocate_env_key: None,
            min_bytes: 1024 * 1024,
        },
        cancel,
    ) {
        if !ctx.is_elevated && item.access_denied_partial {
            item.recommended_action = "⚠️ 일부 폴더가 관리자 ACL로 가려짐 → 상단 [관리자 권한 재실행] 후 정리하세요!".to_string();
        }
        items.push(item);
    }

    // 3. Static high-impact rules
    let static_rules: Vec<RuleSpec> = vec![
        RuleSpec {
            id_prefix: "nvidia_dxcache",
            path: local.join("NVIDIA").join("DXCache"),
            title: "NVIDIA DirectX 셰이더 캐시 (DXCache)".to_string(),
            category: "GPU 캐시".to_string(),
            tier: SafetyTier::Safe,
            purpose: "NVIDIA GPU(RTX 4070 Ti)가 게임·3D 앱 실행 시 컴파일해 둔 셰이더 캐시입니다.".to_string(),
            used_by: vec!["NVIDIA 드라이버 / 게임".to_string()],
            impact_if_deleted: "100% 안전합니다. 실행하는 게임만 첫 로딩 시 수백 MB 수준으로 자동 재생성됩니다. (NVIDIA 제어판에서 상한 5 GB 설정 추천)".to_string(),
            recommended_action: "안전 삭제 후 NVIDIA 제어판 셰이더 캐시 5GB 제한".to_string(),
            requires_admin: false,
            can_delete: true,
            can_quarantine: true,
            relocate_env_key: None,
            min_bytes: 50 * 1024 * 1024,
        },
        RuleSpec {
            id_prefix: "uv_cache",
            path: local.join("uv").join("cache"),
            title: "Python uv 패키지 다운로드 캐시".to_string(),
            category: "개발 캐시".to_string(),
            tier: SafetyTier::Safe,
            purpose: "ComfyUI·ai-toolkit(LoRA) 등 Python 가상환경 설치 시 내려받은 wheel/PyTorch 캐시입니다.".to_string(),
            used_by: projects_with_stack(ctx, "Python"),
            impact_if_deleted: "이미 설치된 venv에는 전혀 영향이 없으며, 새 패키지 설치 시에만 다시 내려받습니다.".to_string(),
            recommended_action: "정리 후 UV_CACHE_DIR 환경변수를 K:로 영구 이전".to_string(),
            requires_admin: false,
            can_delete: true,
            can_quarantine: true,
            relocate_env_key: Some("UV_CACHE_DIR".to_string()),
            min_bytes: 50 * 1024 * 1024,
        },
        RuleSpec {
            id_prefix: "npm_cache",
            path: local.join("npm-cache"),
            title: "Node.js npm 다운로드 캐시 (npm-cache)".to_string(),
            category: "개발 캐시".to_string(),
            tier: SafetyTier::Safe,
            purpose: "gitbase의 Node/React/Tauri 프로젝트 `npm install` 시 저장된 패키지 압축 캐시입니다.".to_string(),
            used_by: projects_with_stack(ctx, "Node"),
            impact_if_deleted: "설치된 프로젝트의 node_modules에는 전혀 영향이 없습니다.".to_string(),
            recommended_action: "정리 후 NPM_CONFIG_CACHE 환경변수를 K:로 영구 이전".to_string(),
            requires_admin: false,
            can_delete: true,
            can_quarantine: true,
            relocate_env_key: Some("NPM_CONFIG_CACHE".to_string()),
            min_bytes: 50 * 1024 * 1024,
        },
        RuleSpec {
            id_prefix: "ubisoft_patch",
            path: PathBuf::from(r"C:\ProgramData\Ubisoft\Ubisoft Game Launcher\patch"),
            title: "Ubisoft 게임 패치 다운로드 잔재".to_string(),
            category: "게임 캐시".to_string(),
            tier: SafetyTier::Safe,
            purpose: "Ubisoft Connect가 게임 업데이트를 내려받고 설치한 뒤 남은 패치 파일입니다.".to_string(),
            used_by: vec![if has_running_process(ctx, "upc") { "Ubisoft Connect (실행 중 - 종료 권장)".into() } else { "Ubisoft Connect (미실행)".into() }],
            impact_if_deleted: "진행 중인 게임 업데이트가 없다면 안전하게 삭제할 수 있습니다.".to_string(),
            recommended_action: "Ubisoft 런처 종료 상태에서 안전 정리".to_string(),
            requires_admin: true,
            can_delete: true,
            can_quarantine: true,
            relocate_env_key: None,
            min_bytes: 50 * 1024 * 1024,
        },
        RuleSpec {
            id_prefix: "electron_cache",
            path: local.join("electron"),
            title: "Electron 바이너리 빌드 캐시".to_string(),
            category: "개발 캐시".to_string(),
            tier: SafetyTier::Safe,
            purpose: "Electron 앱 빌드 시 내려받은 사전 빌드 바이너리 캐시입니다.".to_string(),
            used_by: projects_with_stack(ctx, "Electron"),
            impact_if_deleted: "기존 빌드 앱에 영향 없으며, 다시 빌드할 때만 재다운로드됩니다.".to_string(),
            recommended_action: "정리 후 ELECTRON_CACHE를 K:로 영구 이전".to_string(),
            requires_admin: false,
            can_delete: true,
            can_quarantine: true,
            relocate_env_key: Some("ELECTRON_CACHE".to_string()),
            min_bytes: 30 * 1024 * 1024,
        },
        RuleSpec {
            id_prefix: "electron_builder_cache",
            path: local.join("electron-builder"),
            title: "electron-builder 패키징 캐시".to_string(),
            category: "개발 캐시".to_string(),
            tier: SafetyTier::Safe,
            purpose: "Electron 설치파일(NSIS/winCodeSign) 패키징용 캐시입니다.".to_string(),
            used_by: projects_with_stack(ctx, "Electron"),
            impact_if_deleted: "패키징을 다시 실행할 때만 자동 재다운로드됩니다.".to_string(),
            recommended_action: "정리 후 ELECTRON_BUILDER_CACHE를 K:로 영구 이전".to_string(),
            requires_admin: false,
            can_delete: true,
            can_quarantine: true,
            relocate_env_key: Some("ELECTRON_BUILDER_CACHE".to_string()),
            min_bytes: 30 * 1024 * 1024,
        },
        RuleSpec {
            id_prefix: "nuget_cache",
            path: profile.join(".nuget").join("packages"),
            title: ".NET NuGet 패키지 캐시 (.nuget)".to_string(),
            category: "개발 캐시".to_string(),
            tier: if ctx.uses_dotnet_nuget { SafetyTier::Review } else { SafetyTier::Safe },
            purpose: if ctx.uses_dotnet_nuget {
                "워크스페이스 내 .NET 프로젝트에서 사용 중인 NuGet 패키지 캐시입니다.".to_string()
            } else {
                "과거 .NET 빌드용 NuGet 캐시입니다. 현재 gitbase 내 .csproj 프로젝트가 0개로 확인되었습니다.".to_string()
            },
            used_by: if ctx.uses_dotnet_nuget { projects_with_stack(ctx, ".NET") } else { vec!["gitbase 내 .NET 프로젝트 0개".to_string()] },
            impact_if_deleted: "미사용 캐시이며, 추후 .NET 빌드 시 자동 복원됩니다.".to_string(),
            recommended_action: "안전 삭제".to_string(),
            requires_admin: false,
            can_delete: true,
            can_quarantine: true,
            relocate_env_key: None,
            min_bytes: 30 * 1024 * 1024,
        },
        RuleSpec {
            id_prefix: "dep_bincache",
            path: local.join("Dependencies").join("BinaryCache"),
            title: "Dependencies BinaryCache".to_string(),
            category: "앱 캐시".to_string(),
            tier: SafetyTier::Safe,
            purpose: "DLL 의존성 분석 도구(Dependencies)의 바이너리 심볼 캐시입니다.".to_string(),
            used_by: vec!["Dependencies 도구 캐시".to_string()],
            impact_if_deleted: "필요 시 자동 재생성되며 앱 동작에 영향 없습니다.".to_string(),
            recommended_action: "안전 삭제".to_string(),
            requires_admin: false,
            can_delete: true,
            can_quarantine: true,
            relocate_env_key: None,
            min_bytes: 30 * 1024 * 1024,
        },
        RuleSpec {
            id_prefix: "downloaded_inst",
            path: local.join("Downloaded Installations"),
            title: "과거 설치 프로그램 압축 해제 캐시 (Downloaded Installations)".to_string(),
            category: "설치 잔재".to_string(),
            tier: SafetyTier::Safe,
            purpose: "InstallShield 기반 프로그램 설치 시 풀려 있던 구버전 설치 패키지입니다.".to_string(),
            used_by: vec!["설치 완료 후 미사용".to_string()],
            impact_if_deleted: "이미 설치된 프로그램 실행에 영향 없습니다.".to_string(),
            recommended_action: "안전 정리".to_string(),
            requires_admin: false,
            can_delete: true,
            can_quarantine: true,
            relocate_env_key: None,
            min_bytes: 20 * 1024 * 1024,
        },
        RuleSpec {
            id_prefix: "user_temp",
            path: local.join("Temp"),
            title: "사용자 임시 파일 폴더 (AppData\\Local\\Temp)".to_string(),
            category: "임시 파일".to_string(),
            tier: SafetyTier::Safe,
            purpose: "Windows 및 앱이 작업 중 생성한 임시 파일입니다.".to_string(),
            used_by: vec!["임시 캐시 (사용 중인 파일은 자동 건너뜀)".to_string()],
            impact_if_deleted: "현재 열려 있는 파일은 안전하게 건너뛰고 미사용 임시 파일만 정리합니다.".to_string(),
            recommended_action: "안전 정리".to_string(),
            requires_admin: false,
            can_delete: true,
            can_quarantine: true,
            relocate_env_key: None,
            min_bytes: 30 * 1024 * 1024,
        },
        RuleSpec {
            id_prefix: "win_swdist",
            path: PathBuf::from(r"C:\Windows\SoftwareDistribution\Download"),
            title: "Windows 업데이트 다운로드 캐시".to_string(),
            category: "시스템 캐시".to_string(),
            tier: SafetyTier::Safe,
            purpose: "설치 완료된 Windows 업데이트 임시 다운로드 파일입니다.".to_string(),
            used_by: vec!["Windows Update".to_string()],
            impact_if_deleted: "진행 중인 업데이트가 없으면 안전하게 삭제 가능하며 필요 시 다시 내려받습니다.".to_string(),
            recommended_action: "관리자 권한으로 안전 정리".to_string(),
            requires_admin: true,
            can_delete: true,
            can_quarantine: false,
            relocate_env_key: None,
            min_bytes: 50 * 1024 * 1024,
        },
        RuleSpec {
            id_prefix: "gradle_home",
            path: profile.join(".gradle"),
            title: "Gradle 빌드 캐시 & 래퍼 (.gradle)".to_string(),
            category: "개발 캐시".to_string(),
            tier: if ctx.uses_android_gradle { SafetyTier::Relocate } else { SafetyTier::Review },
            purpose: "Android/Gradle 빌드용 캐시 및 다중 버전 래퍼 배포본입니다.".to_string(),
            used_by: projects_with_stack(ctx, "Android/Gradle"),
            impact_if_deleted: "Android 프로젝트 빌드 시 재다운로드되므로, 단순 삭제보다 GRADLE_USER_HOME을 K:로 영구 이전하는 것이 가장 좋습니다.".to_string(),
            recommended_action: "GRADLE_USER_HOME을 K:\\_dev_caches\\gradle_home으로 이전 후 정리".to_string(),
            requires_admin: false,
            can_delete: true,
            can_quarantine: true,
            relocate_env_key: Some("GRADLE_USER_HOME".to_string()),
            min_bytes: 100 * 1024 * 1024,
        },
        RuleSpec {
            id_prefix: "google_drivefs",
            path: local.join("Google").join("DriveFS"),
            title: "Google Drive 데스크톱 오프라인 캐시 (DriveFS)".to_string(),
            category: "클라우드 캐시".to_string(),
            tier: SafetyTier::Review,
            purpose: format!(
                "Google Drive 데스크톱 앱의 로컬 파일 캐시입니다. (현재 프로세스 상태: {})",
                if has_running_process(ctx, "googledrivefs") { "실행 중" } else { "미실행" }
            ),
            used_by: vec!["Google Drive for Desktop".to_string()],
            impact_if_deleted: "클라우드 원본 파일은 안전하지만, 동기화 대기 중인 로컬 변경분이 없는지 확인 후 K: 격리함으로 이동하세요.".to_string(),
            recommended_action: "미사용 확인 후 K: 7일 격리함으로 안전 이동".to_string(),
            requires_admin: false,
            can_delete: true,
            can_quarantine: true,
            relocate_env_key: None,
            min_bytes: 100 * 1024 * 1024,
        },
        RuleSpec {
            id_prefix: "cargo_registry",
            path: profile.join(".cargo").join("registry"),
            title: "Rust Cargo 크레이트 소스/다운로드 캐시 (.cargo\\registry)".to_string(),
            category: "개발 캐시".to_string(),
            tier: SafetyTier::Review,
            purpose: "Tauri/Rust 빌드 시 crates.io에서 내려받은 소스 및 .crate 압축 캐시입니다.".to_string(),
            used_by: projects_with_stack(ctx, "Rust/Tauri"),
            impact_if_deleted: "안전하게 정리 가능하며, 다음 `cargo build` 시 필요한 크레이트만 다시 내려받습니다.".to_string(),
            recommended_action: "선택 정리 (w64devkit 컴파일러는 절대 보호됨)".to_string(),
            requires_admin: false,
            can_delete: true,
            can_quarantine: true,
            relocate_env_key: None,
            min_bytes: 100 * 1024 * 1024,
        },
        RuleSpec {
            id_prefix: "gemini_ide_old",
            path: profile.join(".gemini").join("antigravity-ide"),
            title: "구 Antigravity IDE 대화·브레인 기록 (.gemini\\antigravity-ide)".to_string(),
            category: "IDE 기록".to_string(),
            tier: SafetyTier::Review,
            purpose: "이전 Antigravity IDE 세션의 대화 및 아티팩트 기록입니다.".to_string(),
            used_by: vec!["Antigravity IDE 과거 세션".to_string()],
            impact_if_deleted: "과거 IDE 대화 히스토리가 사라지므로, 필요 시 K: 격리함으로 먼저 백업·이동하는 것을 권장합니다.".to_string(),
            recommended_action: "K: 격리함 이동 후 필요 없을 때 비우기".to_string(),
            requires_admin: false,
            can_delete: true,
            can_quarantine: true,
            relocate_env_key: None,
            min_bytes: 200 * 1024 * 1024,
        },
    ];

    // Fast-path WinSxS DISM advisory (avoids walking 100k+ OS hardlinks during every scan)
    if Path::new(r"C:\Windows\WinSxS").is_dir() {
        items.push(CleanItem {
            id: "win_winsxs_dism".to_string(),
            path: r"C:\Windows\WinSxS".to_string(),
            title: "Windows 구성 요소 저장소 (WinSxS — DISM 공식 정리 대상)".to_string(),
            category: "시스템 설정".to_string(),
            tier: SafetyTier::Relocate,
            size_bytes: 2 * 1024 * 1024 * 1024, // Estimated reclaimable component store (+1~3 GB)
            file_count: 0,
            last_modified: "시스템 활성".to_string(),
            days_since_modified: 0,
            purpose: "Windows 업데이트 컴포넌트가 누적되는 핵심 시스템 저장소입니다 (스캔 성능 보호를 위해 10만+ OS 하드링크 재귀 탐색을 생략하고 DISM 전용 항목으로 표시합니다).".to_string(),
            used_by: vec!["Windows OS (직접 삭제 절대 금지!)".to_string()],
            impact_if_deleted: "직접 삭제는 시스템 손상을 유발하므로 백엔드에서 원천 차단되어 있습니다. [K: 이전·시스템 도우미]의 공식 DISM 정리로 구버전만 안전하게 축소(+1~3GB)하세요.".to_string(),
            recommended_action: "관리자 모드에서 DISM /StartComponentCleanup 실행".to_string(),
            requires_admin: true,
            access_denied_partial: false,
            can_delete: false,
            can_quarantine: false,
            relocate_env_key: None,
            snapshot_delta_bytes: None,
        });
    }

    // Evaluate all static rules in parallel across CPU cores via rayon
    let static_results: Vec<CleanItem> = static_rules
        .into_par_iter()
        .filter_map(|spec| eval_rule(spec, cancel))
        .collect();
    items.extend(static_results);

    // 4. Dynamic AppData\Local\*-updater caches
    if let Ok(rd) = fs::read_dir(&local) {
        for entry in rd.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.to_ascii_lowercase().ends_with("-updater") && entry.path().is_dir() {
                if let Some(item) = eval_rule(
                    RuleSpec {
                        id_prefix: "updater",
                        path: entry.path(),
                        title: format!("앱 자동 업데이트 구 설치파일 캐시 ({})", name),
                        category: "업데이터 잔재".to_string(),
                        tier: SafetyTier::Safe,
                        purpose: format!("{} 앱이 자동 업데이트 시 내려받은 설치 프로그램(.exe) 캐시입니다.", name),
                        used_by: vec!["업데이트 완료 후 미사용".to_string()],
                        impact_if_deleted: "설치된 앱과 설정은 전혀 건드리지 않으며 100% 안전하게 삭제 가능합니다.".to_string(),
                        recommended_action: "안전 삭제".to_string(),
                        requires_admin: false,
                        can_delete: true,
                        can_quarantine: true,
                        relocate_env_key: None,
                        min_bytes: 10 * 1024 * 1024,
                    },
                    cancel,
                ) {
                    items.push(item);
                }
            }
        }
    }

    // 5. Dynamic Chrome Cache & Code Cache (strictly cache subfolders, NEVER profile root)
    let chrome_ud = local.join("Google").join("Chrome").join("User Data");
    if chrome_ud.is_dir() {
        if let Ok(rd) = fs::read_dir(&chrome_ud) {
            for entry in rd.flatten() {
                let pname = entry.file_name().to_string_lossy().to_string();
                if pname == "Default" || pname.starts_with("Profile ") {
                    for sub in ["Cache", "Code Cache"] {
                        let sub_path = entry.path().join(sub);
                        if let Some(item) = eval_rule(
                            RuleSpec {
                                id_prefix: "chrome_cache",
                                path: sub_path,
                                title: format!("Chrome {} ({})", sub, pname),
                                category: "브라우저 캐시".to_string(),
                                tier: SafetyTier::Safe,
                                purpose: "Chrome 웹페이지 임시 리소스/JS 바이트코드 캐시입니다.".to_string(),
                                used_by: vec!["Google Chrome (북마크·로그인·확장 미접촉)".to_string()],
                                impact_if_deleted: "로그인·북마크·확장 프로그램은 100% 유지되며 웹페이지 캐시만 비워집니다.".to_string(),
                                recommended_action: "Chrome 종료 후 안전 삭제".to_string(),
                                requires_admin: false,
                                can_delete: true,
                                can_quarantine: true,
                                relocate_env_key: None,
                                min_bytes: 50 * 1024 * 1024,
                            },
                            cancel,
                        ) {
                            items.push(item);
                        }
                    }
                }
            }
        }
    }

    // 6. Dynamic AppData\Roaming\Python\Python3XX orphan detection
    let roaming_py = roaming.join("Python");
    if roaming_py.is_dir() {
        if let Ok(rd) = fs::read_dir(&roaming_py) {
            for entry in rd.flatten() {
                let p = entry.path();
                if !p.is_dir() {
                    continue;
                }
                let name = entry.file_name().to_string_lossy().to_string();
                let is_installed = ctx
                    .installed_python_versions
                    .iter()
                    .any(|v| v.eq_ignore_ascii_case(&name));
                let is_referenced = ctx
                    .active_python_homes
                    .iter()
                    .any(|h| h.to_ascii_lowercase().contains(&name.to_ascii_lowercase()));

                if !is_installed && !is_referenced {
                    if let Some(item) = eval_rule(
                        RuleSpec {
                            id_prefix: "roaming_py_orphan",
                            path: p,
                            title: format!("미설치 Python 유저 패키지 잔재 (Roaming\\Python\\{})", name),
                            category: "고아 패키지 추정".to_string(),
                            tier: SafetyTier::Review,
                            purpose: format!(
                                "현재 PC에 설치된 Python({:?}) 및 gitbase venv 참조 목록에서 {} 본체가 발견되지 않았습니다. 과거 SD/LoRA 설치 잔재로 추정됩니다.",
                                ctx.installed_python_versions, name
                            ),
                            used_by: vec!["gitbase / LoRA venv 참조 0건".to_string()],
                            impact_if_deleted: "혹시 외부 임베디드 Python이 참조할 수 있으므로, 바로 영구 삭제하지 말고 [K: 7일 임시 격리함]으로 이동 후 며칠 테스트하는 것을 강력 추천합니다.".to_string(),
                            recommended_action: "K: 7일 임시 격리함으로 안전 이동".to_string(),
                            requires_admin: false,
                            can_delete: true,
                            can_quarantine: true,
                            relocate_env_key: None,
                            min_bytes: 100 * 1024 * 1024,
                        },
                        cancel,
                    ) {
                        items.push(item);
                    }
                }
            }
        }
    }

    // 7. Dynamic Roblox partial cleanables (Downloads, rbx-storage, old Versions)
    let roblox_dir = local.join("Roblox");
    if roblox_dir.is_dir() {
        for (sub, title, desc) in [
            ("Downloads", "Roblox 구 다운로드 캐시 (Downloads)", "Roblox 업데이트/에셋 구 다운로드 캐시입니다."),
            ("rbx-storage", "Roblox 에셋 캐시 (rbx-storage)", "Roblox 게임 실행 시 누적된 텍스처/에셋 로컬 캐시입니다."),
        ] {
            if let Some(item) = eval_rule(
                RuleSpec {
                    id_prefix: "roblox_cache",
                    path: roblox_dir.join(sub),
                    title: title.to_string(),
                    category: "게임 캐시".to_string(),
                    tier: SafetyTier::Review,
                    purpose: desc.to_string(),
                    used_by: vec!["Roblox".to_string()],
                    impact_if_deleted: "계정/세이브는 서버에 있으며 게임 재실행 시 필요한 에셋만 다시 내려받습니다.".to_string(),
                    recommended_action: "K: 격리 또는 선택 정리".to_string(),
                    requires_admin: false,
                    can_delete: true,
                    can_quarantine: true,
                    relocate_env_key: None,
                    min_bytes: 100 * 1024 * 1024,
                },
                cancel,
            ) {
                items.push(item);
            }
        }
        let versions = roblox_dir.join("Versions");
        if let Ok(rd) = fs::read_dir(&versions) {
            let mut ver_entries: Vec<(PathBuf, std::time::SystemTime)> = rd
                .flatten()
                .filter(|e| e.path().is_dir())
                .filter_map(|e| {
                    let mod_t = fs::metadata(e.path()).ok()?.modified().ok()?;
                    Some((e.path(), mod_t))
                })
                .collect();
            ver_entries.sort_by(|a, b| b.1.cmp(&a.1));
            // Keep latest 2 versions untouched; flag older versions (> 60 days)
            for (old_path, mod_t) in ver_entries.into_iter().skip(2) {
                let (_, days) = format_system_time(Some(mod_t));
                if days >= 60 {
                    let vname = old_path.file_name().unwrap_or_default().to_string_lossy().to_string();
                    if let Some(item) = eval_rule(
                        RuleSpec {
                            id_prefix: "roblox_oldver",
                            path: old_path,
                            title: format!("Roblox 구버전 클라이언트 ({})", vname),
                            category: "게임 구버전".to_string(),
                            tier: SafetyTier::Review,
                            purpose: format!("{}일 이상 지난 구버전 Roblox 폴더입니다. 최신 버전이 별도로 존재합니다.", days),
                            used_by: vec!["Roblox 구버전 (미사용 추정)".to_string()],
                            impact_if_deleted: "최신 Roblox 실행에는 영향 없으며, 불안하면 K: 격리함으로 이동하세요.".to_string(),
                            recommended_action: "K: 격리 또는 정리".to_string(),
                            requires_admin: false,
                            can_delete: true,
                            can_quarantine: true,
                            relocate_env_key: None,
                            min_bytes: 100 * 1024 * 1024,
                        },
                        cancel,
                    ) {
                        items.push(item);
                    }
                }
            }
        }
    }

    // 8. Rust toolchains (Active = Protected, Inactive = Review)
    let toolchains_dir = profile.join(".rustup").join("toolchains");
    if let Ok(rd) = fs::read_dir(&toolchains_dir) {
        for entry in rd.flatten() {
            let p = entry.path();
            if !p.is_dir() {
                continue;
            }
            let tc_name = entry.file_name().to_string_lossy().to_string();
            let is_active = ctx
                .active_rust_toolchain
                .as_deref()
                .map(|a| a.eq_ignore_ascii_case(&tc_name))
                .unwrap_or(false);
            let rust_projects = projects_with_stack(ctx, "Rust/Tauri");
            if is_active {
                if let Some(item) = eval_rule(
                    RuleSpec {
                        id_prefix: "rust_active",
                        path: p,
                        title: format!("활성 Rust 툴체인 ({}) — 절대 보호", tc_name),
                        category: "필수 개발 도구".to_string(),
                        tier: SafetyTier::Protected,
                        purpose: "현재 PC 기본 활성 Rust/Tauri 2 컴파일러 툴체인입니다.".to_string(),
                        used_by: rust_projects,
                        impact_if_deleted: "삭제 시 Tauri/Rust 프로젝트 빌드가 즉시 중단되므로 앱에서 삭제를 원천 차단합니다.".to_string(),
                        recommended_action: "절대 보호 (삭제 불가)".to_string(),
                        requires_admin: false,
                        can_delete: false,
                        can_quarantine: false,
                        relocate_env_key: None,
                        min_bytes: 10 * 1024 * 1024,
                    },
                    cancel,
                ) {
                    items.push(item);
                }
            } else {
                if let Some(item) = eval_rule(
                    RuleSpec {
                        id_prefix: "rust_inactive",
                        path: p,
                        title: format!("비활성 Rust 툴체인 ({})", tc_name),
                        category: "미사용 툴체인".to_string(),
                        tier: SafetyTier::Review,
                        purpose: format!(
                            "현재 활성 툴체인({:?})과 다른 비활성 툴체인입니다.",
                            ctx.active_rust_toolchain
                        ),
                        used_by: vec!["현재 기본 툴체인 아님".to_string()],
                        impact_if_deleted: "MSVC 타겟 빌드를 안 쓰신다면 `rustup toolchain uninstall` 또는 K: 격리로 정리 가능합니다.".to_string(),
                        recommended_action: "K: 격리 또는 `rustup toolchain uninstall` 권장".to_string(),
                        requires_admin: false,
                        can_delete: true,
                        can_quarantine: true,
                        relocate_env_key: None,
                        min_bytes: 100 * 1024 * 1024,
                    },
                    cancel,
                ) {
                    items.push(item);
                }
            }
        }
    }

    // 9. Explicit Protected Items (so 형님 clearly sees WHY they are guarded!)
    if ctx.uses_w64devkit {
        if let Some(item) = eval_rule(
            RuleSpec {
                id_prefix: "prot_w64devkit",
                path: profile.join(".cargo").join("w64devkit"),
                title: "Rust GNU 링커/컴파일러 (w64devkit) — 절대 보호".to_string(),
                category: "필수 개발 도구".to_string(),
                tier: SafetyTier::Protected,
                purpose: "Tauri 2 `x86_64-pc-windows-gnu` 빌드에 사용되는 gcc/ar/windres 링커입니다.".to_string(),
                used_by: projects_with_stack(ctx, "Rust/Tauri"),
                impact_if_deleted: "삭제 시 Tauri 앱 링크가 완전히 불가능해지므로 삭제가 차단됩니다.".to_string(),
                recommended_action: "절대 보호 (삭제 불가)".to_string(),
                requires_admin: false,
                can_delete: false,
                can_quarantine: false,
                relocate_env_key: None,
                min_bytes: 10 * 1024 * 1024,
            },
            cancel,
        ) {
            items.push(item);
        }
    }

    for py_home in &ctx.active_python_homes {
        let p = PathBuf::from(py_home);
        let used_projects: Vec<String> = ctx
            .projects
            .iter()
            .filter(|pr| {
                pr.python_home
                    .as_deref()
                    .map(|h| h.eq_ignore_ascii_case(py_home))
                    .unwrap_or(false)
            })
            .map(|pr| pr.name.clone())
            .collect();
        if let Some(item) = eval_rule(
            RuleSpec {
                id_prefix: "prot_python",
                path: p,
                title: format!(
                    "활성 Python 인터프리터 ({}) — 절대 보호",
                    Path::new(py_home)
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                ),
                category: "필수 개발/AI 도구".to_string(),
                tier: SafetyTier::Protected,
                purpose: "워크스페이스 프로젝트의 `venv/pyvenv.cfg`가 직접 참조하는 Python 본체입니다.".to_string(),
                used_by: used_projects,
                impact_if_deleted: "삭제 시 ai-toolkit(LoRA 학습) 등 Python 가상환경이 즉시 파손되므로 삭제를 원천 차단합니다.".to_string(),
                recommended_action: "절대 보호 (삭제 불가)".to_string(),
                requires_admin: false,
                can_delete: false,
                can_quarantine: false,
                relocate_env_key: None,
                min_bytes: 1024 * 1024,
            },
            cancel,
        ) {
            items.push(item);
        }
    }

    if ctx.uses_android_gradle {
        if let Some(item) = eval_rule(
            RuleSpec {
                id_prefix: "prot_android_sdk",
                path: local.join("Android").join("Sdk"),
                title: "Android SDK — 절대 보호 (필요 시 ANDROID_HOME 이전)".to_string(),
                category: "필수 개발 도구".to_string(),
                tier: SafetyTier::Protected,
                purpose: "gitbase 내 Android/Gradle 프로젝트 빌드에 필수적인 Android SDK입니다.".to_string(),
                used_by: projects_with_stack(ctx, "Android/Gradle"),
                impact_if_deleted: "삭제 시 Android 빌드가 중단됩니다. 추후 용량이 더 필요하면 SDK Manager에서 K:로 이동하세요.".to_string(),
                recommended_action: "절대 보호 (삭제 불가)".to_string(),
                requires_admin: false,
                can_delete: false,
                can_quarantine: false,
                relocate_env_key: None,
                min_bytes: 50 * 1024 * 1024,
            },
            cancel,
        ) {
            items.push(item);
        }
    }

    items
}
