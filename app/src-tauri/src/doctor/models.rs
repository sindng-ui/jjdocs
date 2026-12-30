use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DoctorProgress {
    pub stage: String,
    pub detail: String,
    pub percent: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessStat {
    pub pid: u32,
    pub name: String,
    pub cpu_ms: u64,
    pub read_ops: u64,
    pub write_ops: u64,
    pub other_ops: u64,
    pub read_bytes: u64,
    pub write_bytes: u64,
    pub working_set_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessDelta {
    pub pid: u32,
    pub name: String,
    pub cpu_delta_ms: u64,
    pub cpu_percent: f64,
    pub io_ops_delta: u64,
    pub io_bytes_delta: u64,
    pub working_set_bytes: u64,
    pub security_category: Option<String>,
    pub vendor: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SecurityAgentInfo {
    pub pid: u32,
    pub process_name: String,
    pub product_name: String,
    pub vendor: String,
    pub category: String,
    pub impact_hint: String,
    pub working_set_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MinifilterInfo {
    pub service_name: String,
    pub display_name: String,
    pub altitude: String,
    pub category: String,
    pub vendor_hint: String,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IoBenchResult {
    pub temp_dir: String,
    pub workspace_dir: Option<String>,
    pub workspace_is_cloud_sync: bool,
    pub workspace_is_network: bool,
    pub temp_bin_ms: f64,
    pub temp_code_ms: f64,
    pub workspace_bin_ms: Option<f64>,
    pub workspace_code_ms: Option<f64>,
    pub drm_extension_ratio: f64,
    pub workspace_vs_temp_ratio: Option<f64>,
    pub culprit_spikes: Vec<ProcessDelta>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpawnCommandMetric {
    pub label: String,
    pub command: String,
    pub available: bool,
    pub runs: u32,
    pub avg_ms: f64,
    pub min_ms: f64,
    pub max_ms: f64,
    pub baseline_ms: f64,
    pub slowdown_ratio: f64,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpawnBenchResult {
    pub metrics: Vec<SpawnCommandMetric>,
    pub powershell_profile_overhead_ms: Option<f64>,
    pub culprit_spikes: Vec<ProcessDelta>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProxyConfigSnapshot {
    pub env_http_proxy: Option<String>,
    pub env_https_proxy: Option<String>,
    pub env_all_proxy: Option<String>,
    pub env_no_proxy: Option<String>,
    pub missing_loopback_in_no_proxy: bool,
    pub wininet_proxy_enabled: bool,
    pub wininet_proxy_server: Option<String>,
    pub wininet_auto_detect_wpad: bool,
    pub wininet_pac_url: Option<String>,
    pub wininet_proxy_override: Option<String>,
    pub corp_root_cas: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EndpointProbeResult {
    pub host: String,
    pub dns_ipv4_ms: Option<f64>,
    pub dns_ipv6_ms: Option<f64>,
    pub ipv6_trap_detected: bool,
    pub tcp_connect_ms: Option<f64>,
    pub first_request_ms: Option<f64>,
    pub second_request_ms: Option<f64>,
    pub keep_alive_reused: Option<bool>,
    pub http_status: Option<u32>,
    pub tls_issuer: Option<String>,
    pub ssl_mitm_detected: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkProbeResult {
    pub proxy: ProxyConfigSnapshot,
    pub endpoints: Vec<EndpointProbeResult>,
    pub node_options: Option<String>,
    pub node_extra_ca_certs: Option<String>,
    pub ssl_cert_file: Option<String>,
    pub uv_threadpool_size: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiCliInfo {
    pub id: String,
    pub name: String,
    pub command: String,
    pub resolved_path: Option<String>,
    pub is_cmd_shim: bool,
    pub version: Option<String>,
    pub available: bool,
    pub issues: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GitRepoHealth {
    pub repo_path: String,
    pub is_git_repo: bool,
    pub fscache: Option<bool>,
    pub preload_index: Option<bool>,
    pub untracked_cache: Option<bool>,
    pub fsmonitor: Option<bool>,
    pub has_claude_ignore: bool,
    pub has_gemini_ignore: bool,
    pub has_codex_ignore: bool,
    pub heavy_dirs_present: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BottleneckFinding {
    pub id: String,
    pub severity: String,
    pub category: String,
    pub title: String,
    pub evidence: String,
    pub slowdown_factor: Option<f64>,
    pub recommendation: String,
    pub related_remediation_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemPressureSummary {
    pub c_drive_free_bytes: u64,
    pub c_drive_total_bytes: u64,
    pub c_drive_low: bool,
    pub total_ram_bytes: u64,
    pub avail_ram_bytes: u64,
    pub ram_usage_percent: f64,
    pub pagefile_total_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BaselineMetricDiff {
    pub metric_key: String,
    pub label: String,
    pub current_value: f64,
    pub baseline_value: f64,
    pub unit: String,
    pub ratio: f64,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DoctorReport {
    pub generated_at: String,
    pub duration_ms: u64,
    pub is_elevated: bool,
    pub comfort_score: u8,
    pub summary_grade: String,
    pub system_pressure: SystemPressureSummary,
    pub security_agents: Vec<SecurityAgentInfo>,
    pub minifilters: Vec<MinifilterInfo>,
    pub io_bench: IoBenchResult,
    pub spawn_bench: SpawnBenchResult,
    pub network: NetworkProbeResult,
    pub ai_clis: Vec<AiCliInfo>,
    pub git_health: Option<GitRepoHealth>,
    pub findings: Vec<BottleneckFinding>,
    pub baseline_comparison: Vec<BaselineMetricDiff>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveTraceSample {
    pub timestamp: String,
    pub elapsed_sec: u64,
    pub top_processes: Vec<ProcessDelta>,
    pub security_cpu_percent: f64,
    pub total_security_io_ops: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemediationItem {
    pub id: String,
    pub title: String,
    pub description: String,
    pub category: String,
    pub target_preview: String,
    pub already_applied: bool,
    pub safe_auto_apply: bool,
    pub rollback_supported: bool,
    pub detail_before: Option<String>,
    pub detail_after: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemediationResult {
    pub id: String,
    pub success: bool,
    pub message: String,
    pub previous_value: Option<String>,
    pub new_value: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemediationLogEntry {
    pub timestamp: String,
    pub id: String,
    pub action: String,
    pub previous_value: Option<String>,
    pub new_value: Option<String>,
    pub rolled_back: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SanitizeOptions {
    pub redact_username: bool,
    pub redact_hostname: bool,
    pub redact_private_ips: bool,
    pub redact_proxy_hosts: bool,
    pub redact_workspace_names: bool,
}

impl Default for SanitizeOptions {
    fn default() -> Self {
        Self {
            redact_username: true,
            redact_hostname: true,
            redact_private_ips: true,
            redact_proxy_hosts: true,
            redact_workspace_names: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SanitizedPromptPreview {
    pub prompt_markdown: String,
    pub redaction_count: usize,
    pub redaction_summary: Vec<String>,
    pub estimated_chars: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiAdvisorChunk {
    pub stream: String,
    pub text: String,
    pub elapsed_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DoctorSnapshot {
    pub schema_version: u32,
    pub label: String,
    pub captured_at: String,
    pub is_home_baseline: bool,
    pub comfort_score: u8,
    pub metrics: HashMap<String, f64>,
}
