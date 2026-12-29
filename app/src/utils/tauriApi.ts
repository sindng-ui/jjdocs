import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type {
  AuditEntry,
  CleanExecutionReport,
  CleanMode,
  DryRunReport,
  QuarantineEntry,
  RelocateTarget,
  ScanProgress,
  ScanResult,
  SystemStatus,
} from '../types/disk';

export const tauriApi = {
  getSystemStatus: () => invoke<SystemStatus>('get_system_status'),
  relaunchAdmin: () => invoke<void>('relaunch_admin'),
  startScan: (workspaceRoots: string[]) =>
    invoke<ScanResult>('start_scan', { workspaceRoots }),
  cancelScan: () => invoke<void>('cancel_scan'),
  dryRunClean: (paths: string[], mode: CleanMode) =>
    invoke<DryRunReport>('dry_run_clean', { paths, mode }),
  executeClean: (paths: string[], mode: CleanMode) =>
    invoke<CleanExecutionReport>('execute_clean', { paths, mode }),
  listQuarantine: () => invoke<QuarantineEntry[]>('list_quarantine'),
  restoreQuarantine: (id: string) =>
    invoke<QuarantineEntry>('restore_quarantine', { id }),
  purgeQuarantine: (id: string) =>
    invoke<QuarantineEntry>('purge_quarantine', { id }),
  getAuditLog: (limit = 100) => invoke<AuditEntry[]>('get_audit_log', { limit }),
  listRelocateTargets: () => invoke<RelocateTarget[]>('list_relocate_targets'),
  applyRelocation: (envKey: string, targetDir: string) =>
    invoke<string>('apply_relocation', { envKey, targetDir }),
  runDismCleanup: () => invoke<string>('run_dism_cleanup'),
  openInExplorer: (path: string) => invoke<void>('open_in_explorer', { path }),
  openVirtualMemorySettings: () => invoke<void>('open_virtual_memory_settings'),
  onScanProgress: (cb: (p: ScanProgress) => void): Promise<UnlistenFn> =>
    listen<ScanProgress>('scan-progress', (e) => cb(e.payload)),
  onDismLog: (cb: (line: string) => void): Promise<UnlistenFn> =>
    listen<string>('dism-log', (e) => cb(e.payload)),
};
