import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type {
  AiAdvisorChunk,
  AiCliInfo,
  BaselineMetricDiff,
  DoctorProgress,
  DoctorReport,
  LiveTraceSample,
  RemediationItem,
  RemediationLogEntry,
  RemediationResult,
  SanitizeOptions,
  SanitizedPromptPreview,
} from '../types/doctor';

export const doctorApi = {
  runDiagnosis: (workspaceDir: string | null) =>
    invoke<DoctorReport>('run_doctor_diagnosis', { workspaceDir }),
  cancelDiagnosis: () => invoke<void>('cancel_doctor_diagnosis'),
  startLiveTrace: () => invoke<void>('start_live_trace'),
  stopLiveTrace: () => invoke<void>('stop_live_trace'),
  detectAiClis: () => invoke<AiCliInfo[]>('detect_ai_clis'),
  previewSanitizedPrompt: (
    options: SanitizeOptions,
    customQuestion: string | null
  ) =>
    invoke<SanitizedPromptPreview>('preview_sanitized_prompt', {
      options,
      customQuestion,
    }),
  askAiCliAdvisor: (
    cliId: string,
    customCommand: string | null,
    options: SanitizeOptions,
    customQuestion: string | null
  ) =>
    invoke<string>('ask_ai_cli_advisor', {
      cliId,
      customCommand,
      options,
      customQuestion,
    }),
  cancelAiCliAdvisor: () => invoke<void>('cancel_ai_cli_advisor'),
  listRemediations: () =>
    invoke<RemediationItem[]>('list_doctor_remediations'),
  getRemediationLog: (limit = 40) =>
    invoke<RemediationLogEntry[]>('get_doctor_remediation_log', { limit }),
  applyRemediation: (actionId: string, workspaceDir: string | null) =>
    invoke<RemediationResult>('apply_doctor_remediation', {
      actionId,
      workspaceDir,
    }),
  rollbackRemediation: (entryTimestamp: string) =>
    invoke<RemediationResult>('rollback_doctor_remediation', {
      entryTimestamp,
    }),
  generateItTicket: (options: SanitizeOptions) =>
    invoke<string>('generate_it_ticket', { options }),
  exportSnapshot: (label: string, isHomeBaseline: boolean) =>
    invoke<string>('export_doctor_snapshot', { label, isHomeBaseline }),
  compareWithBaselineJson: (baselineJson: string) =>
    invoke<[string, BaselineMetricDiff[]]>('compare_with_baseline_json', {
      baselineJson,
    }),
  onDoctorProgress: (cb: (p: DoctorProgress) => void): Promise<UnlistenFn> =>
    listen<DoctorProgress>('doctor-progress', (e) => cb(e.payload)),
  onLiveSample: (cb: (s: LiveTraceSample) => void): Promise<UnlistenFn> =>
    listen<LiveTraceSample>('doctor-live-sample', (e) => cb(e.payload)),
  onAdvisorChunk: (cb: (c: AiAdvisorChunk) => void): Promise<UnlistenFn> =>
    listen<AiAdvisorChunk>('ai-advisor-chunk', (e) => cb(e.payload)),
};
