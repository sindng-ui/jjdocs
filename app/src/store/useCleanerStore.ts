import { create } from 'zustand';
import type {
  ActiveTab,
  AuditEntry,
  CleanExecutionReport,
  CleanItem,
  QuarantineEntry,
  RelocateTarget,
  ScanProgress,
  ScanResult,
  SortMode,
  SystemStatus,
} from '../types/disk';

interface CleanerState {
  systemStatus: SystemStatus | null;
  workspaceRoots: string[];
  targetFreeGb: number;
  isScanning: boolean;
  scanProgress: ScanProgress | null;
  scanResult: ScanResult | null;
  scanError: string | null;
  activeTab: ActiveTab;
  sortBy: SortMode;
  searchQuery: string;
  selectedIds: Record<string, boolean>;
  focusedItemId: string | null;
  quarantineList: QuarantineEntry[];
  relocateTargets: RelocateTarget[];
  auditLogs: AuditEntry[];
  lastCleanReport: CleanExecutionReport | null;
  isConfirmOpen: boolean;
  isRelocateOpen: boolean;

  setSystemStatus: (status: SystemStatus) => void;
  setWorkspaceRoots: (roots: string[]) => void;
  setTargetFreeGb: (gb: number) => void;
  setScanning: (val: boolean) => void;
  setScanProgress: (progress: ScanProgress | null) => void;
  setScanResult: (result: ScanResult) => void;
  setScanError: (err: string | null) => void;
  setActiveTab: (tab: ActiveTab) => void;
  setSortBy: (sort: SortMode) => void;
  setSearchQuery: (q: string) => void;
  toggleSelect: (id: string) => void;
  selectAllByItems: (items: CleanItem[], checked: boolean) => void;
  clearSelection: () => void;
  setFocusedItemId: (id: string | null) => void;
  setQuarantineList: (list: QuarantineEntry[]) => void;
  setRelocateTargets: (targets: RelocateTarget[]) => void;
  setAuditLogs: (logs: AuditEntry[]) => void;
  setLastCleanReport: (report: CleanExecutionReport | null) => void;
  setConfirmOpen: (open: boolean) => void;
  setRelocateOpen: (open: boolean) => void;
}

export const useCleanerStore = create<CleanerState>((set) => ({
  systemStatus: null,
  workspaceRoots: [],
  targetFreeGb: 40,
  isScanning: false,
  scanProgress: null,
  scanResult: null,
  scanError: null,
  activeTab: 'safe',
  sortBy: 'size_desc',
  searchQuery: '',
  selectedIds: {},
  focusedItemId: null,
  quarantineList: [],
  relocateTargets: [],
  auditLogs: [],
  lastCleanReport: null,
  isConfirmOpen: false,
  isRelocateOpen: false,

  setSystemStatus: (status) =>
    set((s) => ({
      systemStatus: status,
      workspaceRoots:
        s.workspaceRoots.length > 0
          ? s.workspaceRoots
          : status.defaultWorkspaceRoots,
    })),
  setWorkspaceRoots: (roots) => set({ workspaceRoots: roots }),
  setTargetFreeGb: (gb) => set({ targetFreeGb: gb }),
  setScanning: (val) => set({ isScanning: val }),
  setScanProgress: (progress) => set({ scanProgress: progress }),
  setScanResult: (result) =>
    set({
      scanResult: result,
      scanError: null,
      selectedIds: {},
      focusedItemId: result.items[0]?.id ?? null,
    }),
  setScanError: (err) => set({ scanError: err }),
  setActiveTab: (tab) => set({ activeTab: tab }),
  setSortBy: (sort) => set({ sortBy: sort }),
  setSearchQuery: (q) => set({ searchQuery: q }),
  toggleSelect: (id) =>
    set((s) => {
      const next = { ...s.selectedIds };
      if (next[id]) delete next[id];
      else next[id] = true;
      return { selectedIds: next };
    }),
  selectAllByItems: (items, checked) =>
    set((s) => {
      const next = { ...s.selectedIds };
      for (const item of items) {
        if (!item.canQuarantine && !item.canDelete) continue;
        if (checked) next[item.id] = true;
        else delete next[item.id];
      }
      return { selectedIds: next };
    }),
  clearSelection: () => set({ selectedIds: {} }),
  setFocusedItemId: (id) => set({ focusedItemId: id }),
  setQuarantineList: (list) => set({ quarantineList: list }),
  setRelocateTargets: (targets) => set({ relocateTargets: targets }),
  setAuditLogs: (logs) => set({ auditLogs: logs }),
  setLastCleanReport: (report) => set({ lastCleanReport: report }),
  setConfirmOpen: (open) => set({ isConfirmOpen: open }),
  setRelocateOpen: (open) => set({ isRelocateOpen: open }),
}));
