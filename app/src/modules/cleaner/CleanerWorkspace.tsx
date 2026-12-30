import React, { useCallback, useEffect, useMemo } from 'react';
import { CheckCircle2, Loader2 } from 'lucide-react';
import { HeaderBar } from '../../components/HeaderBar';
import { DriveGaugeCard } from '../../components/DriveGaugeCard';
import { PcContextPanel } from '../../components/PcContextPanel';
import { CategoryTabs } from '../../components/CategoryTabs';
import { ItemVirtualList } from '../../components/ItemVirtualList';
import { ItemDetailDrawer } from '../../components/ItemDetailDrawer';
import { LargeTreePanel } from '../../components/LargeTreePanel';
import { CleanConfirmModal } from '../../components/CleanConfirmModal';
import { QuarantinePanel } from '../../components/QuarantinePanel';
import { RelocateWizardModal } from '../../components/RelocateWizardModal';
import { useCleanerStore } from '../../store/useCleanerStore';
import { useFilterWorker } from '../../hooks/useFilterWorker';
import { tauriApi } from '../../utils/tauriApi';
import { formatBytes } from '../../utils/format';

export const CleanerWorkspace: React.FC = React.memo(() => {
  const isScanning = useCleanerStore((s) => s.isScanning);
  const scanProgress = useCleanerStore((s) => s.scanProgress);
  const scanResult = useCleanerStore((s) => s.scanResult);
  const scanError = useCleanerStore((s) => s.scanError);
  const activeTab = useCleanerStore((s) => s.activeTab);
  const sortBy = useCleanerStore((s) => s.sortBy);
  const searchQuery = useCleanerStore((s) => s.searchQuery);
  const focusedItemId = useCleanerStore((s) => s.focusedItemId);
  const workspaceRoots = useCleanerStore((s) => s.workspaceRoots);
  const lastCleanReport = useCleanerStore((s) => s.lastCleanReport);

  const setSystemStatus = useCleanerStore((s) => s.setSystemStatus);
  const setScanning = useCleanerStore((s) => s.setScanning);
  const setScanProgress = useCleanerStore((s) => s.setScanProgress);
  const setScanResult = useCleanerStore((s) => s.setScanResult);
  const setScanError = useCleanerStore((s) => s.setScanError);
  const setQuarantineList = useCleanerStore((s) => s.setQuarantineList);
  const setAuditLogs = useCleanerStore((s) => s.setAuditLogs);
  const setLastCleanReport = useCleanerStore((s) => s.setLastCleanReport);

  const refreshSystemAndQuarantine = useCallback(async () => {
    try {
      const [status, qList, logs] = await Promise.all([
        tauriApi.getSystemStatus(),
        tauriApi.listQuarantine(),
        tauriApi.getAuditLog(80),
      ]);
      setSystemStatus(status);
      setQuarantineList(qList);
      setAuditLogs(logs);
    } catch {
      // Allow browser preview without Tauri runtime
    }
  }, [setSystemStatus, setQuarantineList, setAuditLogs]);

  useEffect(() => {
    void refreshSystemAndQuarantine();
    let unlisten: (() => void) | undefined;
    tauriApi
      .onScanProgress((p) => setScanProgress(p))
      .then((fn) => {
        unlisten = fn;
      })
      .catch(() => {});
    return () => {
      if (unlisten) unlisten();
    };
  }, [refreshSystemAndQuarantine, setScanProgress]);

  const handleStartScan = useCallback(async () => {
    setScanning(true);
    setScanError(null);
    setScanProgress({
      stage: '스캔 준비 중...',
      currentPath: 'C:\\',
      scannedFiles: 0,
      scannedBytes: 0,
      percent: 5,
    });
    try {
      const result = await tauriApi.startScan(workspaceRoots);
      setScanResult(result);
      await refreshSystemAndQuarantine();
    } catch (err) {
      setScanError(String(err));
    } finally {
      setScanning(false);
    }
  }, [
    workspaceRoots,
    setScanning,
    setScanError,
    setScanProgress,
    setScanResult,
    refreshSystemAndQuarantine,
  ]);

  const handleCancelScan = useCallback(() => {
    void tauriApi.cancelScan();
  }, []);

  const tierFilter =
    activeTab === 'safe' ||
    activeTab === 'review' ||
    activeTab === 'relocate' ||
    activeTab === 'protected'
      ? activeTab
      : 'all';

  const { filteredItems, filteredDirs } = useFilterWorker(
    scanResult?.items ?? [],
    scanResult?.largeDirs ?? [],
    tierFilter,
    searchQuery,
    sortBy
  );

  const focusedItem = useMemo(() => {
    if (!scanResult || !focusedItemId) return null;
    return scanResult.items.find((i) => i.id === focusedItemId) ?? null;
  }, [scanResult, focusedItemId]);

  return (
    <div className="flex min-h-0 flex-1 flex-col bg-canvas text-slate-100">
      <HeaderBar
        onStartScan={() => void handleStartScan()}
        onCancelScan={handleCancelScan}
      />

      <main className="flex min-h-0 flex-1 flex-col gap-3 p-4">
        <DriveGaugeCard />

        {isScanning && scanProgress && (
          <div className="rounded-lg border border-sky-700 bg-sky-950 px-4 py-2.5 text-xs">
            <div className="flex items-center justify-between">
              <div className="flex items-center gap-2 font-semibold text-sky-200">
                <Loader2 className="h-4 w-4 animate-spin text-sky-400" />
                <span>{scanProgress.stage}</span>
              </div>
              <span className="font-mono font-bold text-sky-300">
                {scanProgress.percent}%
              </span>
            </div>
            <div className="mt-1.5 h-1.5 w-full overflow-hidden rounded bg-canvas">
              <div
                className="h-full bg-sky-400 transition-all duration-150"
                style={{ width: `${scanProgress.percent}%` }}
              />
            </div>
          </div>
        )}

        {scanError && (
          <div className="rounded-lg border border-rose-700 bg-rose-950 px-4 py-2.5 text-xs text-rose-200">
            스캔 오류: {scanError}
          </div>
        )}

        {lastCleanReport && (
          <div className="flex items-center justify-between rounded-lg border border-emerald-700 bg-emerald-950 px-4 py-2.5 text-xs text-emerald-100">
            <div className="flex items-center gap-2">
              <CheckCircle2 className="h-4 w-4 text-emerald-400" />
              <span>
                정리 완료! 성공 <strong>{lastCleanReport.succeeded}건</strong> / 실패{' '}
                {lastCleanReport.failed}건 · 확보 용량{' '}
                <strong className="font-mono">
                  +{formatBytes(lastCleanReport.totalFreedBytes)}
                </strong>
              </span>
            </div>
            <button
              type="button"
              onClick={() => setLastCleanReport(null)}
              className="text-emerald-300 underline"
            >
              닫기
            </button>
          </div>
        )}

        <PcContextPanel />

        <CategoryTabs visibleItems={filteredItems} />

        <div className="min-h-0 flex-1">
          {activeTab === 'quarantine' ? (
            <QuarantinePanel
              onRefresh={() => void refreshSystemAndQuarantine()}
            />
          ) : activeTab === 'tree' ? (
            <LargeTreePanel dirs={filteredDirs} />
          ) : (
            <div className="grid h-full min-h-0 grid-cols-1 gap-3 lg:grid-cols-12">
              <div className="min-h-0 lg:col-span-8">
                <ItemVirtualList items={filteredItems} />
              </div>
              <div className="min-h-0 lg:col-span-4">
                <ItemDetailDrawer item={focusedItem} />
              </div>
            </div>
          )}
        </div>
      </main>

      <CleanConfirmModal
        onCompleted={() => {
          void refreshSystemAndQuarantine();
          void handleStartScan();
        }}
      />
      <RelocateWizardModal />
    </div>
  );
});
