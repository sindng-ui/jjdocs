import React, { useMemo } from 'react';
import {
  AlertTriangle,
  HardDrive,
  ShieldAlert,
  TrendingDown,
  TrendingUp,
} from 'lucide-react';
import { useCleanerStore } from '../store/useCleanerStore';
import { formatBytes, formatGbNumber, formatSignedBytes } from '../utils/format';
import { tauriApi } from '../utils/tauriApi';

export const DriveGaugeCard: React.FC = React.memo(() => {
  const systemStatus = useCleanerStore((s) => s.systemStatus);
  const scanResult = useCleanerStore((s) => s.scanResult);
  const selectedIds = useCleanerStore((s) => s.selectedIds);
  const targetFreeGb = useCleanerStore((s) => s.targetFreeGb);
  const setTargetFreeGb = useCleanerStore((s) => s.setTargetFreeGb);

  const drives = scanResult?.context.hardware.drives ?? systemStatus?.hardware.drives ?? [];
  const cDrive = drives.find((d) => d.drive.toUpperCase() === 'C:');
  const kDrive = drives.find((d) => d.drive.toUpperCase() === 'K:');

  const selectedBytes = useMemo(() => {
    if (!scanResult) return 0;
    let sum = 0;
    for (const item of scanResult.items) {
      if (selectedIds[item.id]) sum += item.sizeBytes;
    }
    return sum;
  }, [scanResult, selectedIds]);

  const targetBytes = targetFreeGb * 1024 * 1024 * 1024;
  const cFree = cDrive?.freeBytes ?? 0;
  const cTotal = cDrive?.totalBytes ?? 1;
  const projectedFree = cFree + selectedBytes;
  const isGoalMet = cFree >= targetBytes;
  const isProjectedMet = projectedFree >= targetBytes;

  const usedPct = Math.min(100, Math.round(((cTotal - cFree) / cTotal) * 100));
  const projectedPct = Math.min(
    100,
    Math.round(((cTotal - Math.min(cTotal, projectedFree)) / cTotal) * 100)
  );

  const diff = scanResult?.snapshotDiff;
  const accessDenied = scanResult?.accessDeniedCount ?? 0;
  const isElevated = scanResult?.isElevated ?? systemStatus?.isElevated ?? false;

  return (
    <section className="grid grid-cols-1 gap-3 lg:grid-cols-3">
      {/* C: Drive Goal Gauge */}
      <div className="rounded-lg border border-borderline bg-surface p-4 lg:col-span-2">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div className="flex items-center gap-2">
            <HardDrive className="h-4 w-4 text-emerald-400" />
            <span className="text-sm font-bold text-slate-100">
              C: 드라이브 여유 공간 목표 가드
            </span>
            <span
              className={`rounded border px-2 py-0.5 text-[11px] font-bold ${
                isGoalMet
                  ? 'border-emerald-700 bg-emerald-950 text-emerald-300'
                  : isProjectedMet
                  ? 'border-sky-700 bg-sky-950 text-sky-300'
                  : 'border-rose-700 bg-rose-950 text-rose-300'
              }`}
            >
              {isGoalMet
                ? `목표 ${targetFreeGb}GB 달성!`
                : isProjectedMet
                ? `선택 정리 시 ${formatGbNumber(projectedFree)}GB 달성 예상`
                : `목표까지 ${formatBytes(Math.max(0, targetBytes - projectedFree))} 추가 필요`}
            </span>
          </div>

          <div className="flex items-center gap-2 text-xs text-slate-300">
            <span>목표 여유:</span>
            <input
              type="range"
              min={20}
              max={80}
              step={5}
              value={targetFreeGb}
              onChange={(e) => setTargetFreeGb(Number(e.target.value))}
              className="h-1.5 w-24 accent-emerald-500"
            />
            <span className="w-11 text-right font-mono font-bold text-emerald-300">
              {targetFreeGb} GB
            </span>
          </div>
        </div>

        <div className="mt-3 flex items-baseline justify-between text-xs">
          <div>
            <span className="text-slate-400">현재 여유 </span>
            <span className="font-mono text-base font-bold text-slate-100">
              {formatBytes(cFree)}
            </span>
            <span className="text-slate-500"> / {formatBytes(cTotal)}</span>
          </div>
          {selectedBytes > 0 && (
            <div className="text-emerald-300">
              선택 확보 <span className="font-mono font-bold">+{formatBytes(selectedBytes)}</span>{' '}
              → 예상 여유{' '}
              <span className="font-mono font-bold">{formatBytes(projectedFree)}</span>
            </div>
          )}
        </div>

        <div className="mt-2 h-3 w-full overflow-hidden rounded bg-canvas border border-borderline">
          <div className="flex h-full w-full">
            <div
              className="h-full bg-slate-500"
              style={{ width: `${projectedPct}%` }}
            />
            {selectedBytes > 0 && (
              <div
                className="h-full bg-emerald-500"
                style={{ width: `${Math.max(0, usedPct - projectedPct)}%` }}
              />
            )}
          </div>
        </div>

        {!isElevated && accessDenied > 0 && (
          <div className="mt-3 flex flex-wrap items-center justify-between gap-2 rounded border border-amber-700 bg-amber-950 px-3 py-2 text-xs text-amber-200">
            <div className="flex items-center gap-2">
              <AlertTriangle className="h-4 w-4 shrink-0 text-amber-400" />
              <span>
                표준 권한으로 <strong>{accessDenied}개</strong> 하위 경로가 ACL 제한으로 가려졌습니다
                (예: <code>C:\AMD</code> 내부 3.06GB). 관리자 모드로 재스캔하면 전체 용량이 보입니다!
              </span>
            </div>
            <button
              type="button"
              onClick={() => void tauriApi.relaunchAdmin()}
              className="inline-flex items-center gap-1 rounded border border-amber-500 bg-amber-800 px-2.5 py-1 text-[11px] font-bold text-amber-100 hover:bg-amber-700"
            >
              <ShieldAlert className="h-3 w-3" />
              관리자 재실행
            </button>
          </div>
        )}
      </div>

      {/* K: Quarantine Reserve & Snapshot Diff Card */}
      <div className="flex flex-col justify-between rounded-lg border border-borderline bg-surface p-4">
        <div>
          <div className="flex items-center justify-between">
            <span className="text-xs font-semibold text-slate-300">
              K: 격리함 &amp; 이전 대상 드라이브
            </span>
            <span className="font-mono text-xs font-bold text-sky-300">
              {kDrive ? `${formatBytes(kDrive.freeBytes)} 여유` : '미감지'}
            </span>
          </div>
          <p className="mt-1 truncate font-mono text-[11px] text-slate-400">
            {systemStatus?.quarantineRoot ?? 'K:\\_SafeCleanC_Quarantine'}
          </p>
        </div>

        <div className="mt-3 border-t border-borderline pt-2.5">
          <div className="flex items-center justify-between text-xs">
            <span className="font-semibold text-slate-300">스냅샷 용량 변화 (Diff)</span>
            {diff?.previousTimestamp ? (
              <span
                className={`inline-flex items-center gap-1 font-mono text-[11px] font-bold ${
                  diff.cFreeDeltaBytes >= 0 ? 'text-emerald-300' : 'text-rose-300'
                }`}
              >
                {diff.cFreeDeltaBytes >= 0 ? (
                  <TrendingUp className="h-3.5 w-3.5" />
                ) : (
                  <TrendingDown className="h-3.5 w-3.5" />
                )}
                C: 여유 {formatSignedBytes(diff.cFreeDeltaBytes)}
              </span>
            ) : (
              <span className="text-[11px] text-slate-500">기준 스냅샷 기록 대기</span>
            )}
          </div>
          {diff && diff.grownFolders.length > 0 ? (
            <p className="mt-1 truncate text-[11px] text-amber-300">
              최대 증가: {diff.grownFolders[0].path.split('\\').slice(-2).join('\\')} (
              {formatSignedBytes(diff.grownFolders[0].deltaBytes)})
            </p>
          ) : (
            <p className="mt-1 text-[11px] text-slate-400">
              다음 스캔부터 증가/감소 범인 폴더를 자동 비교합니다.
            </p>
          )}
        </div>
      </div>
    </section>
  );
});
