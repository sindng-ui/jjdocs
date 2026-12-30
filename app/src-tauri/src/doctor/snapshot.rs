use crate::doctor::models::{BaselineMetricDiff, DoctorReport, DoctorSnapshot};
use chrono::Utc;
use std::collections::HashMap;

pub const SNAPSHOT_SCHEMA_VERSION: u32 = 1;
pub const MAX_SNAPSHOT_JSON_BYTES: usize = 2 * 1024 * 1024; // 2 MB strict cap

/// Clean Home PC reference baseline (typical NVMe + no corporate DRM/MITM proxy).
pub fn default_home_baseline() -> DoctorSnapshot {
    let mut metrics = HashMap::new();
    metrics.insert("temp_bin_ms".to_string(), 25.0);
    metrics.insert("temp_code_ms".to_string(), 28.0);
    metrics.insert("workspace_code_ms".to_string(), 30.0);
    metrics.insert("cmd_spawn_ms".to_string(), 35.0);
    metrics.insert("git_spawn_ms".to_string(), 55.0);
    metrics.insert("node_spawn_ms".to_string(), 60.0);
    metrics.insert("pwsh_noprofile_ms".to_string(), 180.0);
    metrics.insert("api_first_ms".to_string(), 220.0);
    metrics.insert("api_second_ms".to_string(), 70.0);

    DoctorSnapshot {
        schema_version: SNAPSHOT_SCHEMA_VERSION,
        label: "표준 집 PC 기준선 (내장 레퍼런스)".to_string(),
        captured_at: "reference".to_string(),
        is_home_baseline: true,
        comfort_score: 95,
        metrics,
    }
}

fn find_spawn_ms(report: &DoctorReport, needle: &str) -> Option<f64> {
    report
        .spawn_bench
        .metrics
        .iter()
        .find(|m| m.available && m.label.contains(needle))
        .map(|m| m.avg_ms)
}

fn avg_endpoint_ms(report: &DoctorReport, second: bool) -> Option<f64> {
    let vals: Vec<f64> = report
        .network
        .endpoints
        .iter()
        .filter_map(|e| if second { e.second_request_ms } else { e.first_request_ms })
        .collect();
    if vals.is_empty() {
        None
    } else {
        let sum: f64 = vals.iter().sum();
        Some(((sum / vals.len() as f64) * 10.0).round() / 10.0)
    }
}

/// Converts a DoctorReport into a zero-PII numeric snapshot suitable for Home vs Office comparison.
pub fn report_to_snapshot(
    report: &DoctorReport,
    label: &str,
    is_home_baseline: bool,
) -> DoctorSnapshot {
    let mut metrics = HashMap::new();
    metrics.insert("temp_bin_ms".to_string(), report.io_bench.temp_bin_ms);
    metrics.insert("temp_code_ms".to_string(), report.io_bench.temp_code_ms);
    if let Some(wc) = report.io_bench.workspace_code_ms {
        metrics.insert("workspace_code_ms".to_string(), wc);
    }
    if let Some(v) = find_spawn_ms(report, "CMD") {
        metrics.insert("cmd_spawn_ms".to_string(), v);
    }
    if let Some(v) = find_spawn_ms(report, "Git") {
        metrics.insert("git_spawn_ms".to_string(), v);
    }
    if let Some(v) = find_spawn_ms(report, "Node") {
        metrics.insert("node_spawn_ms".to_string(), v);
    }
    if let Some(v) = find_spawn_ms(report, "-NoProfile") {
        metrics.insert("pwsh_noprofile_ms".to_string(), v);
    }
    if let Some(v) = avg_endpoint_ms(report, false) {
        metrics.insert("api_first_ms".to_string(), v);
    }
    if let Some(v) = avg_endpoint_ms(report, true) {
        metrics.insert("api_second_ms".to_string(), v);
    }

    DoctorSnapshot {
        schema_version: SNAPSHOT_SCHEMA_VERSION,
        label: label.trim().chars().take(64).collect(),
        captured_at: Utc::now().to_rfc3339(),
        is_home_baseline,
        comfort_score: report.comfort_score,
        metrics,
    }
}

pub fn compare_snapshots(
    current: &DoctorSnapshot,
    baseline: &DoctorSnapshot,
) -> Vec<BaselineMetricDiff> {
    let specs = [
        ("temp_bin_ms", "TEMP .bin 소형파일 I/O (120건)", "ms"),
        ("temp_code_ms", "TEMP .ts 소스파일 I/O (120건)", "ms"),
        ("workspace_code_ms", "작업폴더 .ts 소스 I/O (120건)", "ms"),
        ("cmd_spawn_ms", "CMD 프로세스 생성", "ms"),
        ("git_spawn_ms", "Git CLI 기동", "ms"),
        ("node_spawn_ms", "Node.js 런타임 기동", "ms"),
        ("pwsh_noprofile_ms", "PowerShell (-NoProfile) 기동", "ms"),
        ("api_first_ms", "AI API 1차 응답 (Cold TLS)", "ms"),
        ("api_second_ms", "AI API 2차 응답 (Keep-Alive)", "ms"),
    ];

    let mut diffs = Vec::new();
    for (key, label, unit) in specs {
        let (Some(&cur), Some(&base)) = (current.metrics.get(key), baseline.metrics.get(key))
        else {
            continue;
        };
        if base <= 0.0 {
            continue;
        }
        let ratio = ((cur / base) * 100.0).round() / 100.0;
        let status = if ratio >= 1.8 {
            "slower"
        } else if ratio <= 0.85 {
            "faster"
        } else {
            "ok"
        };
        diffs.push(BaselineMetricDiff {
            metric_key: key.to_string(),
            label: label.to_string(),
            current_value: cur,
            baseline_value: base,
            unit: unit.to_string(),
            ratio,
            status: status.to_string(),
        });
    }
    diffs
}

pub fn parse_snapshot_json(raw: &str) -> Result<DoctorSnapshot, String> {
    if raw.len() > MAX_SNAPSHOT_JSON_BYTES {
        return Err("스냅샷 JSON 크기가 2MB 상한을 초과했습니다.".to_string());
    }
    let snap: DoctorSnapshot =
        serde_json::from_str(raw).map_err(|e| format!("스냅샷 JSON 형식 오류: {}", e))?;
    if snap.schema_version != SNAPSHOT_SCHEMA_VERSION {
        return Err(format!(
            "지원하지 않는 스냅샷 버전입니다: {}",
            snap.schema_version
        ));
    }
    Ok(snap)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_oversized_or_invalid_version_snapshot() {
        let huge = "a".repeat(MAX_SNAPSHOT_JSON_BYTES + 10);
        assert!(parse_snapshot_json(&huge).is_err());

        let bad_ver = r#"{"schemaVersion":99,"label":"x","capturedAt":"now","isHomeBaseline":true,"comfortScore":90,"metrics":{}}"#;
        assert!(parse_snapshot_json(bad_ver).is_err());
    }

    #[test]
    fn computes_home_vs_office_slowdown_ratios() {
        let home = default_home_baseline();
        let mut office_metrics = home.metrics.clone();
        office_metrics.insert("workspace_code_ms".to_string(), 300.0); // 10x slower
        office_metrics.insert("git_spawn_ms".to_string(), 275.0); // 5x slower
        let office = DoctorSnapshot {
            schema_version: 1,
            label: "회사 PC".to_string(),
            captured_at: "2026-12-30".to_string(),
            is_home_baseline: false,
            comfort_score: 40,
            metrics: office_metrics,
        };
        let diffs = compare_snapshots(&office, &home);
        let ws = diffs.iter().find(|d| d.metric_key == "workspace_code_ms").unwrap();
        assert_eq!(ws.ratio, 10.0);
        assert_eq!(ws.status, "slower");
    }
}
