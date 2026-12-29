use crate::analyzer::rules::evaluate_builtin_rules;
use crate::cleaner::guard::is_hardcoded_protected;
use crate::scanner::models::{CleanItem, DirNode, PcContext, SafetyTier};
use std::path::Path;
use std::sync::atomic::AtomicBool;

fn norm(p: &str) -> String {
    p.trim_end_matches('\\').to_ascii_lowercase()
}

fn is_covered_by_existing(candidate: &str, existing_paths: &[String]) -> bool {
    let c = norm(candidate);
    existing_paths.iter().any(|e| {
        e == &c
            || e.starts_with(&format!("{}\\", c))
            || c.starts_with(&format!("{}\\", e))
    })
}

/// Combines built-in context-aware rules with auto-discovered large folders (>= 300 MB)
/// so no major space hog on C:\ is missed, then sorts by tier priority & size descending.
pub fn classify_all(
    ctx: &PcContext,
    large_dirs: &[DirNode],
    cancel: &AtomicBool,
) -> Vec<CleanItem> {
    let mut items = evaluate_builtin_rules(ctx, cancel);
    let existing_paths: Vec<String> = items.iter().map(|i| norm(&i.path)).collect();
    let protected_norms: Vec<String> = ctx.protected_paths.iter().map(|p| norm(p)).collect();

    const UNKNOWN_LARGE_THRESHOLD: u64 = 300 * 1024 * 1024; // 300 MB

    for node in large_dirs {
        if node.size_bytes < UNKNOWN_LARGE_THRESHOLD {
            continue;
        }
        let n = norm(&node.path);
        if is_covered_by_existing(&n, &existing_paths) {
            continue;
        }
        // Skip container roots (AppData, Programs, Microsoft, Packages, Windows, etc.)
        if n.ends_with("\\appdata")
            || n.ends_with("\\appdata\\local")
            || n.ends_with("\\appdata\\roaming")
            || n.ends_with("\\appdata\\local\\programs")
            || n.ends_with("\\appdata\\local\\packages")
            || n.ends_with("\\appdata\\local\\microsoft")
            || n.ends_with("\\programdata\\microsoft")
            || is_hardcoded_protected(Path::new(&node.path))
        {
            continue;
        }
        let touches_protected = protected_norms
            .iter()
            .any(|p| p == &n || p.starts_with(&format!("{}\\", n)) || n.starts_with(&format!("{}\\", p)));
        if touches_protected {
            continue;
        }

        items.push(CleanItem {
            id: format!("large_{}", n.replace(['\\', ':', ' ', '.'], "_")),
            path: node.path.clone(),
            title: format!("대용량 폴더 자동 감지 ({})", node.name),
            category: "대용량 확인 대상".to_string(),
            tier: SafetyTier::Review,
            size_bytes: node.size_bytes,
            file_count: node.file_count,
            last_modified: node.last_modified.clone(),
            days_since_modified: 0,
            purpose: "자동 규칙에 등록되지 않은 300 MB 이상 대용량 폴더입니다. 탐색기에서 내부를 확인해 주세요.".to_string(),
            used_by: vec!["사용자 확인 필요".to_string()],
            impact_if_deleted: "앱 설정이나 데이터가 포함될 수 있으므로 반드시 내용 확인 후 K: 격리함으로 안전 이동하세요.".to_string(),
            recommended_action: "탐색기 확인 후 필요 시 K: 7일 격리함 이동".to_string(),
            requires_admin: node.access_denied,
            access_denied_partial: node.access_denied,
            can_delete: true,
            can_quarantine: true,
            relocate_env_key: None,
            snapshot_delta_bytes: node.delta_bytes,
        });
    }

    items.sort_by(|a, b| {
        let rank = |t: &SafetyTier| match t {
            SafetyTier::Safe => 0,
            SafetyTier::Relocate => 1,
            SafetyTier::Review => 2,
            SafetyTier::Protected => 3,
        };
        rank(&a.tier)
            .cmp(&rank(&b.tier))
            .then_with(|| b.size_bytes.cmp(&a.size_bytes))
    });

    items
}
