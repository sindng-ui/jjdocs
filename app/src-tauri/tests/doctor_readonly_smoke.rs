use safecleanc_lib::doctor::{
    cli_bridge, io_bench, models::SanitizeOptions, network_probe, process_profiler,
    security_detector, snapshot,
};
use std::sync::atomic::AtomicBool;

#[test]
fn live_readonly_doctor_smoke_checks_real_windows_env() {
    let procs = process_profiler::snapshot_processes();
    assert!(
        !procs.is_empty(),
        "NtQuerySystemInformation should return live running processes"
    );

    let filters = security_detector::detect_minifilters(false);
    // Standard Windows always has at least WdFilter / FileInfo / CldFlt in Services registry
    assert!(
        !filters.is_empty(),
        "Registry Minifilter scan should detect Windows FS filters under standard permissions"
    );

    let net = network_probe::inspect_proxy_and_env();
    // Ensure proxy credentials never leak if proxy env exists
    for v in [
        net.proxy.env_http_proxy.as_deref(),
        net.proxy.env_https_proxy.as_deref(),
        net.proxy.env_all_proxy.as_deref(),
    ]
    .into_iter()
    .flatten()
    {
        assert!(!v.contains(':').then_some(v.contains('@')).unwrap_or(false) || v.contains("<REDACTED>"));
    }

    // Run lightweight IO bench in TEMP only (RAII cleanup guaranteed)
    let cancel = AtomicBool::new(false);
    let io = io_bench::run_io_benchmark(None, &cancel);
    assert!(io.temp_bin_ms >= 0.0);
    assert!(io.temp_code_ms >= 0.0);
    assert!(io.drm_extension_ratio > 0.0);

    // Verify mandatory secret scrubbing & snapshot roundtrip
    let (clean, count, _) = cli_bridge::sanitize_text(
        "Authorization: Bearer secret_jwt_token_value sk-proj-abcdef1234567890",
        &SanitizeOptions::default(),
        &[],
        None,
    );
    assert!(count >= 2);
    assert!(!clean.contains("secret_jwt_token_value"));
    assert!(!clean.contains("sk-proj-abcdef"));

    let base = snapshot::default_home_baseline();
    let json = serde_json::to_string(&base).unwrap();
    let parsed = snapshot::parse_snapshot_json(&json).unwrap();
    assert_eq!(parsed.schema_version, 1);
}
