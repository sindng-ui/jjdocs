import { create } from 'zustand';
import type {
  AiCliInfo,
  BaselineMetricDiff,
  DoctorProgress,
  DoctorReport,
  DoctorSubTab,
  LiveTraceSample,
  RemediationItem,
  RemediationLogEntry,
  SanitizeOptions,
  SanitizedPromptPreview,
} from '../types/doctor';

const MAX_LIVE_SAMPLES = 240;

export const DEFAULT_SANITIZE_OPTIONS: SanitizeOptions = {
  redactUsername: true,
  redactHostname: true,
  redactPrivateIps: true,
  redactProxyHosts: true,
  redactWorkspaceNames: true,
};

interface AiDoctorState {
  workspaceDir: string;
  isDiagnosing: boolean;
  progress: DoctorProgress | null;
  report: DoctorReport | null;
  error: string | null;
  activeSubTab: DoctorSubTab;

  isLiveTracing: boolean;
  liveSamples: LiveTraceSample[];

  detectedClis: AiCliInfo[];
  selectedCliId: string;
  customCliCommand: string;
  customQuestion: string;
  sanitizeOptions: SanitizeOptions;
  promptPreview: SanitizedPromptPreview | null;
  advisorStreaming: boolean;
  advisorOutput: string;
  advisorElapsedMs: number | null;
  advisorError: string | null;

  remediations: RemediationItem[];
  remediationLogs: RemediationLogEntry[];
  itTicketMarkdown: string | null;
  customBaselineLabel: string | null;
  customBaselineDiffs: BaselineMetricDiff[] | null;

  setWorkspaceDir: (dir: string) => void;
  setDiagnosing: (val: boolean) => void;
  setProgress: (p: DoctorProgress | null) => void;
  setReport: (r: DoctorReport) => void;
  setError: (err: string | null) => void;
  setActiveSubTab: (tab: DoctorSubTab) => void;

  setLiveTracing: (val: boolean) => void;
  pushLiveSample: (sample: LiveTraceSample) => void;
  clearLiveSamples: () => void;

  setDetectedClis: (clis: AiCliInfo[]) => void;
  setSelectedCliId: (id: string) => void;
  setCustomCliCommand: (cmd: string) => void;
  setCustomQuestion: (q: string) => void;
  toggleSanitizeOption: (key: keyof SanitizeOptions) => void;
  setPromptPreview: (preview: SanitizedPromptPreview | null) => void;
  setAdvisorStreaming: (val: boolean) => void;
  appendAdvisorOutput: (text: string, elapsedMs?: number) => void;
  resetAdvisorOutput: () => void;
  setAdvisorError: (err: string | null) => void;

  setRemediations: (items: RemediationItem[]) => void;
  setRemediationLogs: (logs: RemediationLogEntry[]) => void;
  setItTicketMarkdown: (md: string | null) => void;
  setCustomBaselineDiffs: (label: string | null, diffs: BaselineMetricDiff[] | null) => void;
}

export const useAiDoctorStore = create<AiDoctorState>((set) => ({
  workspaceDir: '',
  isDiagnosing: false,
  progress: null,
  report: null,
  error: null,
  activeSubTab: 'overview',

  isLiveTracing: false,
  liveSamples: [],

  detectedClis: [],
  selectedCliId: 'claude',
  customCliCommand: '',
  customQuestion: '',
  sanitizeOptions: DEFAULT_SANITIZE_OPTIONS,
  promptPreview: null,
  advisorStreaming: false,
  advisorOutput: '',
  advisorElapsedMs: null,
  advisorError: null,

  remediations: [],
  remediationLogs: [],
  itTicketMarkdown: null,
  customBaselineLabel: null,
  customBaselineDiffs: null,

  setWorkspaceDir: (dir) => set({ workspaceDir: dir }),
  setDiagnosing: (val) => set({ isDiagnosing: val }),
  setProgress: (p) => set({ progress: p }),
  setReport: (r) =>
    set((s) => {
      const firstAvail = r.aiClis.find((c) => c.available)?.id ?? s.selectedCliId;
      return {
        report: r,
        error: null,
        detectedClis: r.aiClis,
        selectedCliId:
          r.aiClis.some((c) => c.id === s.selectedCliId && c.available)
            ? s.selectedCliId
            : firstAvail,
      };
    }),
  setError: (err) => set({ error: err }),
  setActiveSubTab: (tab) => set({ activeSubTab: tab }),

  setLiveTracing: (val) => set({ isLiveTracing: val }),
  pushLiveSample: (sample) =>
    set((s) => {
      const next = [...s.liveSamples, sample];
      if (next.length > MAX_LIVE_SAMPLES) {
        next.splice(0, next.length - MAX_LIVE_SAMPLES);
      }
      return { liveSamples: next };
    }),
  clearLiveSamples: () => set({ liveSamples: [] }),

  setDetectedClis: (clis) =>
    set((s) => {
      const firstAvail = clis.find((c) => c.available)?.id ?? s.selectedCliId;
      return {
        detectedClis: clis,
        selectedCliId:
          clis.some((c) => c.id === s.selectedCliId && c.available)
            ? s.selectedCliId
            : firstAvail,
      };
    }),
  setSelectedCliId: (id) => set({ selectedCliId: id }),
  setCustomCliCommand: (cmd) => set({ customCliCommand: cmd }),
  setCustomQuestion: (q) => set({ customQuestion: q }),
  toggleSanitizeOption: (key) =>
    set((s) => ({
      sanitizeOptions: {
        ...s.sanitizeOptions,
        [key]: !s.sanitizeOptions[key],
      },
    })),
  setPromptPreview: (preview) => set({ promptPreview: preview }),
  setAdvisorStreaming: (val) => set({ advisorStreaming: val }),
  appendAdvisorOutput: (text, elapsedMs) =>
    set((s) => ({
      advisorOutput: s.advisorOutput + text,
      advisorElapsedMs: elapsedMs ?? s.advisorElapsedMs,
    })),
  resetAdvisorOutput: () =>
    set({ advisorOutput: '', advisorElapsedMs: null, advisorError: null }),
  setAdvisorError: (err) => set({ advisorError: err }),

  setRemediations: (items) => set({ remediations: items }),
  setRemediationLogs: (logs) => set({ remediationLogs: logs }),
  setItTicketMarkdown: (md) => set({ itTicketMarkdown: md }),
  setCustomBaselineDiffs: (label, diffs) =>
    set({ customBaselineLabel: label, customBaselineDiffs: diffs }),
}));
