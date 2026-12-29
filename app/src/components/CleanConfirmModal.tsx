import React, { useEffect, useMemo, useState } from 'react';
import {
  AlertTriangle,
  Archive,
  CheckCircle2,
  Loader2,
  ShieldCheck,
  Trash2,
  X,
} from 'lucide-react';
import { useCleanerStore } from '../store/useCleanerStore';
import type { CleanMode, DryRunReport } from '../types/disk';
import { formatBytes } from '../utils/format';
import { tauriApi } from '../utils/tauriApi';

interface CleanConfirmModalProps {
  onCompleted: () => void;
}

export const CleanConfirmModal: React.FC<CleanConfirmModalProps> = ({
  onCompleted,
}) => {
  const isOpen = useCleanerStore((s) => s.isConfirmOpen);
  const setConfirmOpen = useCleanerStore((s) => s.setConfirmOpen);
  const scanResult = useCleanerStore((s) => s.scanResult);
  const selectedIds = useCleanerStore((s) => s.selectedIds);
  const clearSelection = useCleanerStore((s) => s.clearSelection);
  const setLastCleanReport = useCleanerStore((s) => s.setLastCleanReport);

  const [mode, setMode] = useState<CleanMode>('quarantine');
  const [dryRun, setDryRun] = useState<DryRunReport | null>(null);
  const [loadingDryRun, setLoadingDryRun] = useState(false);
  const [executing, setExecuting] = useState(false);
  const [permanentChecked, setPermanentChecked] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const selectedItems = useMemo(() => {
    if (!scanResult) return [];
    return scanResult.items.filter((i) => selectedIds[i.id]);
  }, [scanResult, selectedIds]);

  const selectedPaths = useMemo(
    () => selectedItems.map((i) => i.path),
    [selectedItems]
  );

  useEffect(() => {
    if (!isOpen || selectedPaths.length === 0) return;
    let active = true;
    setLoadingDryRun(true);
    setError(null);
    setPermanentChecked(false);
    tauriApi
      .dryRunClean(selectedPaths, mode)
      .then((rep) => {
        if (active) setDryRun(rep);
      })
      .catch((e) => {
        if (active) setError(String(e));
      })
      .finally(() => {
        if (active) setLoadingDryRun(false);
      });
    return () => {
      active = false;
    };
  }, [isOpen, selectedPaths, mode]);

  if (!isOpen) return null;

  const allowedPaths =
    dryRun?.targets.filter((t) => t.allowed).map((t) => t.path) ?? [];
  const canExecute =
    !loadingDryRun &&
    !executing &&
    allowedPaths.length > 0 &&
    (mode !== 'permanent' || permanentChecked);

  const handleExecute = async () => {
    setExecuting(true);
    setError(null);
    try {
      const report = await tauriApi.executeClean(allowedPaths, mode);
      setLastCleanReport(report);
      clearSelection();
      setConfirmOpen(false);
      onCompleted();
    } catch (e) {
      setError(String(e));
    } finally {
      setExecuting(false);
    }
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/80 p-4">
      <div className="flex max-h-[88vh] w-full max-w-2xl flex-col rounded-xl border border-borderline bg-surface">
        <div className="flex items-center justify-between border-b border-borderline px-5 py-3.5">
          <div className="flex items-center gap-2">
            <ShieldCheck className="h-5 w-5 text-emerald-400" />
            <h2 className="text-sm font-bold text-slate-100">
              3중 안전 확인 — 정리 전 드라이런 검증
            </h2>
          </div>
          <button
            type="button"
            disabled={executing}
            onClick={() => setConfirmOpen(false)}
            className="rounded p-1 text-slate-400 hover:bg-elevated hover:text-white"
          >
            <X className="h-4 w-4" />
          </button>
        </div>

        <div className="flex-1 space-y-4 overflow-y-auto p-5 text-xs">
          {/* Mode selector */}
          <div className="grid grid-cols-1 gap-2 sm:grid-cols-3">
            <button
              type="button"
              onClick={() => setMode('quarantine')}
              className={`rounded-lg border p-3 text-left ${
                mode === 'quarantine'
                  ? 'border-emerald-500 bg-emerald-950 text-emerald-100'
                  : 'border-borderline bg-canvas text-slate-300 hover:border-slate-500'
              }`}
            >
              <div className="flex items-center gap-1.5 font-bold">
                <Archive className="h-4 w-4 text-emerald-400" />
                K: 7일 임시 격리 (추천)
              </div>
              <p className="mt-1 text-[11px] opacity-85">
                C: 용량은 즉시 확보! K:에 7일 보관 후 1초 원복 가능.
              </p>
            </button>

            <button
              type="button"
              onClick={() => setMode('recycleBin')}
              className={`rounded-lg border p-3 text-left ${
                mode === 'recycleBin'
                  ? 'border-sky-500 bg-sky-950 text-sky-100'
                  : 'border-borderline bg-canvas text-slate-300 hover:border-slate-500'
              }`}
            >
              <div className="flex items-center gap-1.5 font-bold">
                <Trash2 className="h-4 w-4 text-sky-400" />
                Windows 휴지통
              </div>
              <p className="mt-1 text-[11px] opacity-85">
                휴지통으로 이동 (소용량 적합, 대용량은 C: 휴지통 점유 주의).
              </p>
            </button>

            <button
              type="button"
              onClick={() => setMode('permanent')}
              className={`rounded-lg border p-3 text-left ${
                mode === 'permanent'
                  ? 'border-rose-500 bg-rose-950 text-rose-100'
                  : 'border-borderline bg-canvas text-slate-300 hover:border-slate-500'
              }`}
            >
              <div className="flex items-center gap-1.5 font-bold">
                <AlertTriangle className="h-4 w-4 text-rose-400" />
                영구 삭제 (복구 불가)
              </div>
              <p className="mt-1 text-[11px] opacity-85">
                확실한 캐시 전용. 2단계 확인 체크 필요.
              </p>
            </button>
          </div>

          {loadingDryRun && (
            <div className="flex items-center gap-2 rounded border border-borderline bg-canvas p-4 text-slate-300">
              <Loader2 className="h-4 w-4 animate-spin text-sky-400" />
              백엔드 보호 가드레일 및 Windows 파일 잠금 프로세스(Restart Manager) 검사 중...
            </div>
          )}

          {error && (
            <div className="rounded border border-rose-700 bg-rose-950 p-3 text-rose-200">
              {error}
            </div>
          )}

          {dryRun && !loadingDryRun && (
            <>
              <div className="flex items-center justify-between rounded-lg border border-borderline bg-canvas p-3">
                <div>
                  <span className="text-slate-400">정리 가능 대상: </span>
                  <strong className="text-slate-100">{allowedPaths.length}개 항목</strong>
                  <span className="ml-2 text-slate-400">
                    ({dryRun.totalFiles.toLocaleString()}개 파일)
                  </span>
                </div>
                <div className="font-mono text-sm font-bold text-emerald-300">
                  예상 확보: +{formatBytes(dryRun.totalBytes)}
                </div>
              </div>

              {dryRun.warnings.length > 0 && (
                <div className="space-y-1 rounded-lg border border-amber-700 bg-amber-950 p-3 text-amber-100">
                  <div className="font-bold text-amber-300">사전 안전 경고</div>
                  {dryRun.warnings.map((w, idx) => (
                    <div key={idx} className="leading-relaxed">
                      • {w}
                    </div>
                  ))}
                </div>
              )}

              <div className="max-h-48 overflow-y-auto rounded-lg border border-borderline bg-canvas">
                {dryRun.targets.map((t) => (
                  <div
                    key={t.path}
                    className="flex items-center justify-between gap-2 border-b border-borderline px-3 py-2 last:border-b-0"
                  >
                    <div className="min-w-0 flex-1">
                      <div className="truncate font-mono text-[11px] text-slate-200">
                        {t.path}
                      </div>
                      {!t.allowed && t.blockReason && (
                        <div className="text-[11px] text-rose-300">
                          차단됨: {t.blockReason}
                        </div>
                      )}
                    </div>
                    <div className="shrink-0 font-mono text-[11px] font-bold">
                      {t.allowed ? (
                        <span className="text-emerald-300">
                          {formatBytes(t.sizeBytes)}
                        </span>
                      ) : (
                        <span className="text-rose-400">차단</span>
                      )}
                    </div>
                  </div>
                ))}
              </div>

              {mode === 'permanent' && (
                <label className="flex cursor-pointer items-center gap-2 rounded border border-rose-700 bg-rose-950 p-3 text-rose-100">
                  <input
                    type="checkbox"
                    checked={permanentChecked}
                    onChange={(e) => setPermanentChecked(e.target.checked)}
                    className="h-4 w-4 accent-rose-500"
                  />
                  <span>
                    선택한 <strong>{allowedPaths.length}개 항목</strong>을 복구 불가능하게 영구 삭제함에 동의합니다.
                  </span>
                </label>
              )}
            </>
          )}
        </div>

        <div className="flex items-center justify-end gap-2 border-t border-borderline px-5 py-3">
          <button
            type="button"
            disabled={executing}
            onClick={() => setConfirmOpen(false)}
            className="rounded-md border border-borderline bg-elevated px-4 py-1.5 text-xs font-semibold text-slate-200 hover:border-slate-500"
          >
            취소
          </button>
          <button
            type="button"
            disabled={!canExecute}
            onClick={() => void handleExecute()}
            className={`inline-flex items-center gap-1.5 rounded-md border px-4 py-1.5 text-xs font-bold ${
              canExecute
                ? mode === 'permanent'
                  ? 'border-rose-500 bg-rose-600 text-white hover:bg-rose-500'
                  : 'border-emerald-500 bg-emerald-600 text-slate-950 hover:bg-emerald-500'
                : 'cursor-not-allowed border-borderline bg-canvas text-slate-500'
            }`}
          >
            {executing ? (
              <>
                <Loader2 className="h-3.5 w-3.5 animate-spin" />
                안전 정리 진행 중...
              </>
            ) : (
              <>
                <CheckCircle2 className="h-3.5 w-3.5" />
                {mode === 'quarantine'
                  ? 'K: 임시 격리함으로 이동'
                  : mode === 'recycleBin'
                  ? 'Windows 휴지통으로 이동'
                  : '영구 삭제 실행'}
              </>
            )}
          </button>
        </div>
      </div>
    </div>
  );
};
