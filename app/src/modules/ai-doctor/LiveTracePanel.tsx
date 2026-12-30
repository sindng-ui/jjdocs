import React, { useRef } from 'react';
import { useVirtualizer } from '@tanstack/react-virtual';
import { Activity, Play, Square, Trash2 } from 'lucide-react';
import type { AggregatedCulprit, LiveTraceSummary } from '../../utils/doctorLogic';
import { formatBytes } from '../../utils/format';

interface LiveTracePanelProps {
  isTracing: boolean;
  securityOnly: boolean;
  summary: LiveTraceSummary;
  onStart: () => void;
  onStop: () => void;
  onClear: () => void;
  onToggleSecurityOnly: () => void;
}

const CulpritRow: React.FC<{ item: AggregatedCulprit; rank: number }> =
  React.memo(({ item, rank }) => {
    const isSec = item.securityCategory !== null;
    return (
      <div className="flex h-full items-center justify-between gap-3 border-b border-borderline px-3 text-xs">
        <div className="flex min-w-0 flex-1 items-center gap-2.5">
          <span className="w-6 shrink-0 font-mono text-[11px] text-slate-500">
            #{rank}
          </span>
          <div className="min-w-0 flex-1">
            <div className="flex items-center gap-2">
              <span className="truncate font-mono font-semibold text-slate-100">
                {item.name}
              </span>
              <span className="font-mono text-[10px] text-slate-500">
                PID {item.pid}
              </span>
              {isSec && (
                <span className="rounded border border-rose-700 bg-rose-950 px-1.5 py-0.5 text-[10px] font-bold text-rose-200">
                  {item.securityCategory} · {item.vendor}
                </span>
              )}
            </div>
            <div className="text-[10px] text-slate-400">
              스파이크 감지 {item.sampleHits}회 · 메모리{' '}
              {formatBytes(item.latestWorkingSetBytes)}
            </div>
          </div>
        </div>
        <div className="flex shrink-0 items-center gap-4 font-mono text-[11px]">
          <div className="text-right">
            <div className="text-amber-300">
              누적 CPU {item.totalCpuDeltaMs}ms
            </div>
            <div className="text-[10px] text-slate-500">
              피크 {item.peakCpuPercent.toFixed(1)}%
            </div>
          </div>
          <div className="text-right">
            <div className="text-sky-300">
              I/O {item.totalIoOps.toLocaleString()} ops
            </div>
            <div className="text-[10px] text-slate-500">
              {formatBytes(item.totalIoBytes)}
            </div>
          </div>
        </div>
      </div>
    );
  });

export const LiveTracePanel: React.FC<LiveTracePanelProps> = React.memo(
  ({
    isTracing,
    securityOnly,
    summary,
    onStart,
    onStop,
    onClear,
    onToggleSecurityOnly,
  }) => {
    const parentRef = useRef<HTMLDivElement | null>(null);

    const rowVirtualizer = useVirtualizer({
      count: summary.culprits.length,
      getScrollElement: () => parentRef.current,
      estimateSize: () => 54,
      overscan: 8,
    });

    return (
      <div className="flex h-full min-h-0 flex-col gap-3">
        <div className="rounded-lg border border-borderline bg-surface p-4">
          <div className="flex flex-wrap items-center justify-between gap-3">
            <div>
              <h3 className="inline-flex items-center gap-1.5 text-sm font-bold text-slate-100">
                <Activity className="h-4 w-4 text-sky-400" />
                실시간 AI 작업 중 범인 추적기 (Live Watch Mode)
              </h3>
              <p className="mt-1 text-xs text-slate-400">
                [실시간 감시 시작]을 켜둔 채 터미널에서 평소처럼 claude / gemini /
                codex 작업을 실행하면, 멈칫하는 순간 CPU·I/O를 독점한 보안/시스템
                프로세스를 500ms 단위로 자동 박제합니다.
              </p>
            </div>

            <div className="flex flex-wrap items-center gap-2">
              <button
                type="button"
                role="checkbox"
                aria-checked={securityOnly}
                onClick={onToggleSecurityOnly}
                className={`rounded border px-2.5 py-1.5 text-xs font-semibold ${
                  securityOnly
                    ? 'border-rose-600 bg-rose-950 text-rose-200'
                    : 'border-borderline bg-elevated text-slate-300'
                }`}
              >
                {securityOnly ? '✓ 보안 프로세스만 표시' : '전체 프로세스 표시'}
              </button>

              <button
                type="button"
                onClick={onClear}
                className="inline-flex items-center gap-1 rounded border border-borderline bg-elevated px-2.5 py-1.5 text-xs text-slate-300 hover:border-slate-500"
              >
                <Trash2 className="h-3.5 w-3.5" />
                초기화
              </button>

              {isTracing ? (
                <button
                  type="button"
                  onClick={onStop}
                  className="inline-flex items-center gap-1.5 rounded-md border border-rose-700 bg-rose-950 px-3.5 py-1.5 text-xs font-bold text-rose-200 hover:bg-rose-900"
                >
                  <Square className="h-3.5 w-3.5" />
                  감시 중지
                </button>
              ) : (
                <button
                  type="button"
                  onClick={onStart}
                  className="inline-flex items-center gap-1.5 rounded-md bg-sky-500 px-3.5 py-1.5 text-xs font-bold text-slate-950 hover:bg-sky-400"
                >
                  <Play className="h-3.5 w-3.5" />
                  실시간 감시 시작
                </button>
              )}
            </div>
          </div>

          <div className="mt-3 grid grid-cols-2 gap-2 text-xs sm:grid-cols-4">
            <div className="rounded border border-borderline bg-elevated p-2.5">
              <div className="text-[11px] text-slate-400">수집 샘플 수</div>
              <div className="mt-0.5 font-mono text-base font-bold text-slate-100">
                {summary.sampleCount}회
              </div>
            </div>
            <div className="rounded border border-borderline bg-elevated p-2.5">
              <div className="text-[11px] text-slate-400">보안 프로세스 평균 CPU</div>
              <div className="mt-0.5 font-mono text-base font-bold text-amber-300">
                {summary.avgSecurityCpuPercent.toFixed(1)}%
              </div>
            </div>
            <div className="rounded border border-borderline bg-elevated p-2.5">
              <div className="text-[11px] text-slate-400">보안 프로세스 피크 CPU</div>
              <div className="mt-0.5 font-mono text-base font-bold text-rose-300">
                {summary.peakSecurityCpuPercent.toFixed(1)}%
              </div>
            </div>
            <div className="rounded border border-borderline bg-elevated p-2.5">
              <div className="text-[11px] text-slate-400">보안 프로세스 누적 I/O</div>
              <div className="mt-0.5 font-mono text-base font-bold text-sky-300">
                {summary.totalSecurityIoOps.toLocaleString()} ops
              </div>
            </div>
          </div>
        </div>

        <div className="flex min-h-0 flex-1 flex-col rounded-lg border border-borderline bg-surface p-4">
          <div className="mb-2 flex items-center justify-between text-xs">
            <span className="font-bold text-slate-200">
              누적 부하 범인 랭킹 (Web Worker 집계 · {summary.culprits.length}개 프로세스)
            </span>
            {isTracing && (
              <span className="rounded border border-sky-700 bg-sky-950 px-2 py-0.5 font-mono text-[10px] text-sky-300">
                LIVE 500ms 수집 중...
              </span>
            )}
          </div>

          <div
            ref={parentRef}
            className="min-h-0 flex-1 overflow-y-auto rounded border border-borderline bg-canvas"
          >
            {summary.culprits.length === 0 ? (
              <div className="flex h-full items-center justify-center p-6 text-xs text-slate-500">
                {isTracing
                  ? '프로세스 CPU/I·O 델타를 수집하고 있습니다...'
                  : '[실시간 감시 시작]을 누른 뒤 AI CLI를 실행해보세요.'}
              </div>
            ) : (
              <div
                style={{
                  height: `${rowVirtualizer.getTotalSize()}px`,
                  position: 'relative',
                }}
              >
                {rowVirtualizer.getVirtualItems().map((vRow) => {
                  const item = summary.culprits[vRow.index];
                  return (
                    <div
                      key={`${item.pid}-${item.name}`}
                      style={{
                        position: 'absolute',
                        top: 0,
                        left: 0,
                        width: '100%',
                        height: `${vRow.size}px`,
                        transform: `translateY(${vRow.start}px)`,
                      }}
                    >
                      <CulpritRow item={item} rank={vRow.index + 1} />
                    </div>
                  );
                })}
              </div>
            )}
          </div>
        </div>
      </div>
    );
  }
);
