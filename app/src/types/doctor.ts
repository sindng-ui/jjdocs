export type DoctorSubTab =
  | 'overview'
  | 'security-io'
  | 'network'
  | 'live-trace'
  | 'advisor';

export type BottleneckSeverity = 'critical' | 'high' | 'medium' | 'info';

export interface DoctorProgress {
  stage: string;
  detail: string;
  percent: number;
}

export interface ProcessStat {
  pid: number;
  name: string;
  cpuMs: number;
  readOps: number;
  writeOps: number;
  otherOps: number;
  readBytes: number;
  writeBytes: number;
  workingSetBytes: number;
}

export interface ProcessDelta {
  pid: number;
  name: string;
  cpuDeltaMs: number;
  cpuPercent: number;
  ioOpsDelta: number;
  ioBytesDelta: number;
  workingSetBytes: number;
  securityCategory: string | null;
  vendor: string | null;
}

export interface SecurityAgentInfo {
  pid: number;
  processName: string;
  productName: string;
  vendor: string;
  category: string;
  impactHint: string;
  workingSetBytes: number;
}

export interface MinifilterInfo {
  serviceName: string;
  displayName: string;
  altitude: string;
  category: string;
  vendorHint: string;
  source: string;
}

export interface IoBenchResult {
  tempDir: string;
  workspaceDir: string | null;
  workspaceIsCloudSync: boolean;
  workspaceIsNetwork: boolean;
  tempBinMs: number;
  tempCodeMs: number;
  workspaceBinMs: number | null;
  workspaceCodeMs: number | null;
  drmExtensionRatio: number;
  workspaceVsTempRatio: number | null;
  culpritSpikes: ProcessDelta[];
}

export interface SpawnCommandMetric {
  label: string;
  command: string;
  available: boolean;
  runs: number;
  avgMs: number;
  minMs: number;
  maxMs: number;
  baselineMs: number;
  slowdownRatio: number;
  note: string;
}

export interface SpawnBenchResult {
  metrics: SpawnCommandMetric[];
  powershellProfileOverheadMs: number | null;
  culpritSpikes: ProcessDelta[];
}

export interface ProxyConfigSnapshot {
  envHttpProxy: string | null;
  envHttpsProxy: string | null;
  envAllProxy: string | null;
  envNoProxy: string | null;
  missingLoopbackInNoProxy: boolean;
  wininetProxyEnabled: boolean;
  wininetProxyServer: string | null;
  wininetAutoDetectWpad: boolean;
  wininetPacUrl: string | null;
  wininetProxyOverride: string | null;
  corpRootCas: string[];
}

export interface EndpointProbeResult {
  host: string;
  dnsIpv4Ms: number | null;
  dnsIpv6Ms: number | null;
  ipv6TrapDetected: boolean;
  tcpConnectMs: number | null;
  firstRequestMs: number | null;
  secondRequestMs: number | null;
  keepAliveReused: boolean | null;
  httpStatus: number | null;
  tlsIssuer: string | null;
  sslMitmDetected: boolean;
  error: string | null;
}

export interface NetworkProbeResult {
  proxy: ProxyConfigSnapshot;
  endpoints: EndpointProbeResult[];
  nodeOptions: string | null;
  nodeExtraCaCerts: string | null;
  sslCertFile: string | null;
  uvThreadpoolSize: string | null;
}

export interface AiCliInfo {
  id: string;
  name: string;
  command: string;
  resolvedPath: string | null;
  isCmdShim: boolean;
  version: string | null;
  available: boolean;
  issues: string[];
}

export interface GitRepoHealth {
  repoPath: string;
  isGitRepo: boolean;
  fscache: boolean | null;
  preloadIndex: boolean | null;
  untrackedCache: boolean | null;
  fsmonitor: boolean | null;
  hasClaudeIgnore: boolean;
  hasGeminiIgnore: boolean;
  hasCodexIgnore: boolean;
  heavyDirsPresent: string[];
}

export interface BottleneckFinding {
  id: string;
  severity: BottleneckSeverity;
  category: string;
  title: string;
  evidence: string;
  slowdownFactor: number | null;
  recommendation: string;
  relatedRemediationId: string | null;
}

export interface SystemPressureSummary {
  cDriveFreeBytes: number;
  cDriveTotalBytes: number;
  cDriveLow: boolean;
  totalRamBytes: number;
  availRamBytes: number;
  ramUsagePercent: number;
  pagefileTotalBytes: number;
}

export interface BaselineMetricDiff {
  metricKey: string;
  label: string;
  currentValue: number;
  baselineValue: number;
  unit: string;
  ratio: number;
  status: 'ok' | 'slower' | 'faster';
}

export interface DoctorReport {
  generatedAt: string;
  durationMs: number;
  isElevated: boolean;
  comfortScore: number;
  summaryGrade: string;
  systemPressure: SystemPressureSummary;
  securityAgents: SecurityAgentInfo[];
  minifilters: MinifilterInfo[];
  ioBench: IoBenchResult;
  spawnBench: SpawnBenchResult;
  network: NetworkProbeResult;
  aiClis: AiCliInfo[];
  gitHealth: GitRepoHealth | null;
  findings: BottleneckFinding[];
  baselineComparison: BaselineMetricDiff[];
}

export interface LiveTraceSample {
  timestamp: string;
  elapsedSec: number;
  topProcesses: ProcessDelta[];
  securityCpuPercent: number;
  totalSecurityIoOps: number;
}

export interface RemediationItem {
  id: string;
  title: string;
  description: string;
  category: string;
  targetPreview: string;
  alreadyApplied: boolean;
  safeAutoApply: boolean;
  rollbackSupported: boolean;
  detailBefore: string | null;
  detailAfter: string;
}

export interface RemediationResult {
  id: string;
  success: boolean;
  message: string;
  previousValue: string | null;
  newValue: string | null;
}

export interface RemediationLogEntry {
  timestamp: string;
  id: string;
  action: string;
  previousValue: string | null;
  newValue: string | null;
  rolledBack: boolean;
}

export interface SanitizeOptions {
  redactUsername: boolean;
  redactHostname: boolean;
  redactPrivateIps: boolean;
  redactProxyHosts: boolean;
  redactWorkspaceNames: boolean;
}

export interface SanitizedPromptPreview {
  promptMarkdown: string;
  redactionCount: number;
  redactionSummary: string[];
  estimatedChars: number;
}

export interface AiAdvisorChunk {
  stream: 'stdout' | 'stderr' | 'status' | 'done' | 'error';
  text: string;
  elapsedMs: number;
}

export interface DoctorSnapshot {
  schemaVersion: number;
  label: string;
  capturedAt: string;
  isHomeBaseline: boolean;
  comfortScore: number;
  metrics: Record<string, number>;
}
