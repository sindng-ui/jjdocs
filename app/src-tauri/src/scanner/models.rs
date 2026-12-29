use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum SafetyTier {
    Safe,
    Review,
    Relocate,
    Protected,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum CleanMode {
    Quarantine,
    RecycleBin,
    Permanent,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DriveInfo {
    pub drive: String,
    pub total_bytes: u64,
    pub free_bytes: u64,
    pub used_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PagefileEntry {
    pub drive: String,
    pub path: String,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemHardwareProfile {
    pub cpu_name: String,
    pub gpu_names: Vec<String>,
    pub total_ram_bytes: u64,
    pub drives: Vec<DriveInfo>,
    pub pagefiles: Vec<PagefileEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemStatus {
    pub is_elevated: bool,
    pub user_profile_dir: String,
    pub quarantine_root: String,
    pub default_workspace_roots: Vec<String>,
    pub hardware: SystemHardwareProfile,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceProject {
    pub name: String,
    pub path: String,
    pub stacks: Vec<String>,
    pub python_home: Option<String>,
    pub last_modified: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PcContext {
    pub is_elevated: bool,
    pub hardware: SystemHardwareProfile,
    pub workspace_roots: Vec<String>,
    pub projects: Vec<WorkspaceProject>,
    pub active_python_homes: Vec<String>,
    pub installed_python_versions: Vec<String>,
    pub active_rust_toolchain: Option<String>,
    pub uses_w64devkit: bool,
    pub uses_android_gradle: bool,
    pub uses_dotnet_nuget: bool,
    pub uses_electron: bool,
    pub uses_node: bool,
    pub env_vars: HashMap<String, String>,
    pub running_processes: Vec<String>,
    pub amd_service_refs: Vec<String>,
    pub protected_paths: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanItem {
    pub id: String,
    pub path: String,
    pub title: String,
    pub category: String,
    pub tier: SafetyTier,
    pub size_bytes: u64,
    pub file_count: u64,
    pub last_modified: String,
    pub days_since_modified: i64,
    pub purpose: String,
    pub used_by: Vec<String>,
    pub impact_if_deleted: String,
    pub recommended_action: String,
    pub requires_admin: bool,
    pub access_denied_partial: bool,
    pub can_delete: bool,
    pub can_quarantine: bool,
    pub relocate_env_key: Option<String>,
    pub snapshot_delta_bytes: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DirNode {
    pub path: String,
    pub name: String,
    pub size_bytes: u64,
    pub file_count: u64,
    pub depth: u32,
    pub last_modified: String,
    pub access_denied: bool,
    pub delta_bytes: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanProgress {
    pub stage: String,
    pub current_path: String,
    pub scanned_files: u64,
    pub scanned_bytes: u64,
    pub percent: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SnapshotDiffItem {
    pub path: String,
    pub previous_bytes: u64,
    pub current_bytes: u64,
    pub delta_bytes: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SnapshotDiff {
    pub previous_timestamp: Option<String>,
    pub c_free_delta_bytes: i64,
    pub grown_folders: Vec<SnapshotDiffItem>,
    pub shrunk_folders: Vec<SnapshotDiffItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanResult {
    pub scanned_at: String,
    pub duration_ms: u64,
    pub is_elevated: bool,
    pub access_denied_count: u64,
    pub access_denied_samples: Vec<String>,
    pub context: PcContext,
    pub items: Vec<CleanItem>,
    pub large_dirs: Vec<DirNode>,
    pub snapshot_diff: SnapshotDiff,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LockedFileInfo {
    pub process_name: String,
    pub pid: u32,
    pub target_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DryRunTarget {
    pub path: String,
    pub size_bytes: u64,
    pub file_count: u64,
    pub allowed: bool,
    pub block_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DryRunReport {
    pub mode: CleanMode,
    pub total_bytes: u64,
    pub total_files: u64,
    pub targets: Vec<DryRunTarget>,
    pub locked_processes: Vec<LockedFileInfo>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanExecutionItemResult {
    pub path: String,
    pub success: bool,
    pub freed_bytes: u64,
    pub skipped_files: u64,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanExecutionReport {
    pub mode: CleanMode,
    pub total_freed_bytes: u64,
    pub succeeded: usize,
    pub failed: usize,
    pub results: Vec<CleanExecutionItemResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuarantineEntry {
    pub id: String,
    pub original_path: String,
    pub quarantine_path: String,
    pub size_bytes: u64,
    pub file_count: u64,
    pub created_at: String,
    pub expires_at: String,
    pub reason: String,
    pub days_remaining: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RelocateTarget {
    pub env_key: String,
    pub title: String,
    pub description: String,
    pub current_value: Option<String>,
    pub proposed_path: String,
    pub current_c_path: String,
    pub current_c_bytes: u64,
    pub is_relocated: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuditEntry {
    pub timestamp: String,
    pub action: String,
    pub path: String,
    pub detail: String,
    pub bytes: u64,
    pub success: bool,
}
