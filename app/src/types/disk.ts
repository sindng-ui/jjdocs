export type SafetyTier = 'safe' | 'review' | 'relocate' | 'protected';
export type CleanMode = 'quarantine' | 'recycleBin' | 'permanent';
export type SortMode = 'size_desc' | 'safety_asc' | 'oldest_first';
export type ActiveTab =
  | 'safe'
  | 'review'
  | 'relocate'
  | 'protected'
  | 'tree'
  | 'quarantine';

export interface DriveInfo {
  drive: string;
  totalBytes: number;
  freeBytes: number;
  usedBytes: number;
}

export interface PagefileEntry {
  drive: string;
  path: string;
  sizeBytes: number;
}

export interface SystemHardwareProfile {
  cpuName: string;
  gpuNames: string[];
  totalRamBytes: number;
  drives: DriveInfo[];
  pagefiles: PagefileEntry[];
}

export interface SystemStatus {
  isElevated: boolean;
  userProfileDir: string;
  quarantineRoot: string;
  defaultWorkspaceRoots: string[];
  hardware: SystemHardwareProfile;
}

export interface WorkspaceProject {
  name: string;
  path: string;
  stacks: string[];
  pythonHome: string | null;
  lastModified: string;
}

export interface PcContext {
  isElevated: boolean;
  hardware: SystemHardwareProfile;
  workspaceRoots: string[];
  projects: WorkspaceProject[];
  activePythonHomes: string[];
  installedPythonVersions: string[];
  activeRustToolchain: string | null;
  usesW64devkit: boolean;
  usesAndroidGradle: boolean;
  usesDotnetNuget: boolean;
  usesElectron: boolean;
  usesNode: boolean;
  envVars: Record<string, string>;
  runningProcesses: string[];
  amdServiceRefs: string[];
  protectedPaths: string[];
}

export interface CleanItem {
  id: string;
  path: string;
  title: string;
  category: string;
  tier: SafetyTier;
  sizeBytes: number;
  fileCount: number;
  lastModified: string;
  daysSinceModified: number;
  purpose: string;
  usedBy: string[];
  impactIfDeleted: string;
  recommendedAction: string;
  requiresAdmin: boolean;
  accessDeniedPartial: boolean;
  canDelete: boolean;
  canQuarantine: boolean;
  relocateEnvKey: string | null;
  snapshotDeltaBytes: number | null;
}

export interface DirNode {
  path: string;
  name: string;
  sizeBytes: number;
  fileCount: number;
  depth: number;
  lastModified: string;
  accessDenied: boolean;
  deltaBytes: number | null;
}

export interface ScanProgress {
  stage: string;
  currentPath: string;
  scannedFiles: number;
  scannedBytes: number;
  percent: number;
}

export interface SnapshotDiffItem {
  path: string;
  previousBytes: number;
  currentBytes: number;
  deltaBytes: number;
}

export interface SnapshotDiff {
  previousTimestamp: string | null;
  cFreeDeltaBytes: number;
  grownFolders: SnapshotDiffItem[];
  shrunkFolders: SnapshotDiffItem[];
}

export interface ScanResult {
  scannedAt: string;
  durationMs: number;
  isElevated: boolean;
  accessDeniedCount: number;
  accessDeniedSamples: string[];
  context: PcContext;
  items: CleanItem[];
  largeDirs: DirNode[];
  snapshotDiff: SnapshotDiff;
}

export interface LockedFileInfo {
  processName: string;
  pid: number;
  targetPath: string;
}

export interface DryRunTarget {
  path: string;
  sizeBytes: number;
  fileCount: number;
  allowed: boolean;
  blockReason: string | null;
}

export interface DryRunReport {
  mode: CleanMode;
  totalBytes: number;
  totalFiles: number;
  targets: DryRunTarget[];
  lockedProcesses: LockedFileInfo[];
  warnings: string[];
}

export interface CleanExecutionItemResult {
  path: string;
  success: boolean;
  freedBytes: number;
  skippedFiles: number;
  message: string;
}

export interface CleanExecutionReport {
  mode: CleanMode;
  totalFreedBytes: number;
  succeeded: number;
  failed: number;
  results: CleanExecutionItemResult[];
}

export interface QuarantineEntry {
  id: string;
  originalPath: string;
  quarantinePath: string;
  sizeBytes: number;
  fileCount: number;
  createdAt: string;
  expiresAt: string;
  reason: string;
  daysRemaining: number;
}

export interface RelocateTarget {
  envKey: string;
  title: string;
  description: string;
  currentValue: string | null;
  proposedPath: string;
  currentCPath: string;
  currentCBytes: number;
  isRelocated: boolean;
}

export interface AuditEntry {
  timestamp: string;
  action: string;
  path: string;
  detail: string;
  bytes: number;
  success: boolean;
}
