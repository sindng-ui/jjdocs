use safecleanc_lib::analyzer::{context, rules};
use safecleanc_lib::cleaner::guard::validate_path_policy;
use safecleanc_lib::scanner::models::SafetyTier;
use std::path::Path;
use std::sync::atomic::AtomicBool;

/// Read-only live diagnostic smoke test against this PC.
/// NEVER modifies, deletes, or moves any file or registry key.
#[test]
#[ignore]
fn live_readonly_pc_diagnostic_smoke() {
    let ctx = context::discover_pc_context(&[]);
    println!("CPU: {}", ctx.hardware.cpu_name);
    println!("GPUs: {:?}", ctx.hardware.gpu_names);
    println!("RAM GB: {:.1}", ctx.hardware.total_ram_bytes as f64 / 1073741824.0);
    println!("Pagefiles: {:?}", ctx.hardware.pagefiles);
    println!("Projects detected: {}", ctx.projects.len());
    println!("Active Python homes: {:?}", ctx.active_python_homes);
    println!("Active Rust toolchain: {:?}", ctx.active_rust_toolchain);
    println!("Protected paths: {:?}", ctx.protected_paths);

    // 1. Verify critical dependencies on this PC are strictly protected
    assert!(
        ctx.protected_paths
            .iter()
            .any(|p| p.to_ascii_lowercase().contains("python311")),
        "ai-toolkit Python311 MUST be auto-detected as protected!"
    );
    assert!(
        ctx.protected_paths
            .iter()
            .any(|p| p.to_ascii_lowercase().contains("w64devkit")),
        "w64devkit MUST be auto-detected as protected!"
    );
    assert!(
        ctx.protected_paths
            .iter()
            .any(|p| p.to_ascii_lowercase().contains("windows-gnu")),
        "Active rustup gnu toolchain MUST be auto-detected as protected!"
    );

    // 2. Verify backend guardrail strictly blocks those paths
    assert!(validate_path_policy(
        Path::new(r"C:\Users\simja\AppData\Local\Programs\Python\Python311"),
        &ctx
    )
    .is_err());
    assert!(validate_path_policy(Path::new(r"C:\Users\simja\.cargo\w64devkit"), &ctx).is_err());
    assert!(validate_path_policy(Path::new(r"C:\Windows\System32"), &ctx).is_err());

    // 3. Verify rules classify key targets accurately (read-only)
    let cancel = AtomicBool::new(false);
    let items = rules::evaluate_builtin_rules(&ctx, &cancel);
    println!("Built-in rule items found: {}", items.len());
    for item in &items {
        println!(
            "  [{:?}] {:>7.2} GB | {} ({})",
            item.tier,
            item.size_bytes as f64 / 1073741824.0,
            item.title,
            item.path
        );
    }

    if Path::new(r"C:\AMD").exists() {
        let amd = items
            .iter()
            .find(|i| i.path.eq_ignore_ascii_case(r"C:\AMD"))
            .expect("C:\\AMD should be detected when present");
        assert_eq!(amd.tier, SafetyTier::Safe);
    }

    assert!(
        items.iter().filter(|i| i.tier == SafetyTier::Safe).count() >= 5,
        "Should detect multiple Safe cleanup items"
    );

    let dxcache = items
        .iter()
        .find(|i| i.path.to_ascii_lowercase().ends_with(r"\nvidia\dxcache"))
        .expect("NVIDIA DXCache should be detected");
    assert_eq!(dxcache.tier, SafetyTier::Safe);

    let pagefile = items
        .iter()
        .find(|i| i.path.eq_ignore_ascii_case(r"C:\pagefile.sys"))
        .expect("C:\\pagefile.sys should be detected");
    assert_eq!(pagefile.tier, SafetyTier::Relocate);
    assert!(!pagefile.can_delete);
}
