import React, { useRef, useState } from 'react';
import { useVirtualizer } from '@tanstack/react-virtual';
import { Cpu, FileWarning, Search, Shield, Terminal } from 'lucide-react';
import type { DoctorReport, MinifilterInfo } from '../../types/doctor';
import { formatBytes } from '../../utils/format';

interface SecurityIoPanelProps {
  report: DoctorReport;
  filteredMinifilters: MinifilterInfo[];
  filterQuery: string;
  filterSecurityOnly: boolean;
  onFilterQueryChange: (q: string) => void;
  onToggleSecurityOnly: () => void;
}

const MinifilterRow: React.FC<{ item: MinifilterInfo }> = React.memo(
  ({ item }) => {
    const isSec = item.category !== 'FS Filter';
    return (
      <div className="flex h-full items-center justify-between gap-2 border-b border-borderline px-3 text-xs">
        <div className="min-w-0 flex-1">
          <div className="flex items-center gap-2">
            <span className="truncate font-mono font-semibold text-slate-100">
              {item.serviceName}
            </span>
            <span
              className={`shrink-0 rounded border px-1.5 py-0.5 text-[10px] font-semibold ${
                isSec
                  ? 'border-amber-700 bg-amber-950 text-amber-300'
                  : 'border-borderline bg-elevated text-slate-400'
              }`}
            >
              {item.category}
            </span>
          </div>
          <div className="truncate text-[11px] text-slate-400">
            {item.displayName} · {item.vendorHint}
          </div>
        </div>
        <div className="shrink-0 text-right font-mono text-[11px]">
          <div className="text-sky-300">Alt {item.altitude}</div>
          <div className="text-[10px] text-slate-500">{item.source}</div>
        </div>
      </div>
    );
  }
);

export const SecurityIoPanel: React.FC<SecurityIoPanelProps> = React.memo(
  ({
    report,
    filteredMinifilters,
    filterQuery,
    filterSecurityOnly,
    onFilterQueryChange,
    onToggleSecurityOnly,
  }) => {
    const parentRef = useRef<HTMLDivElement | null>(null);
    const [showAllSpikes, setShowAllSpikes] = useState(false);

    const rowVirtualizer = useVirtualizer({
      count: filteredMinifilters.length,
      getScrollElement: () => parentRef.current,
      estimateSize: () => 52,
      overscan: 8,
    });

    const spikes = showAllSpikes
      ? report.ioBench.culpritSpikes
      : report.ioBench.culpritSpikes.slice(0, 5);

    return (
      <div className="flex flex-col gap-3 overflow-y-auto pr-1">
        {/* DRM Extension Hooking & File IO */}
        <div className="grid grid-cols-1 gap-3 lg:grid-cols-2">
          <div className="rounded-lg border border-borderline bg-surface p-4">
            <div className="flex items-center justify-between">
              <h3 className="inline-flex items-center gap-1.5 text-sm font-bold text-slate-100">
                <FileWarning className="h-4 w-4 text-amber-400" />
                DRM 확장자 후킹 감별 (.bin vs .ts)
              </h3>
              <span
                className={`rounded border px-2 py-0.5 font-mono text-xs font-bold ${
                  report.ioBench.drmExtensionRatio >= 2.2
                    ? 'border-rose-700 bg-rose-950 text-rose-300'
                    : 'border-emerald-700 bg-emerald-950 text-emerald-300'
                }`}
              >
                {report.ioBench.drmExtensionRatio.toFixed(2)}x
              </span>
            </div>
            <p className="mt-1 text-[11px] text-slate-400">
              동일 120건 소형 파일 쓰기·읽기·삭제 시 `.bin` 대비 `.ts`가 크게 느리면 문서보안(DRM) 확장자 후킹 확정 증거입니다.
            </p>

            <div className="mt-3 grid grid-cols-2 gap-2 text-xs">
              <div className="rounded border border-borderline bg-elevated p-2.5">
                <div className="text-[11px] text-slate-400">TEMP (.bin)</div>
                <div className="mt-1 font-mono text-base font-bold text-slate-100">
                  {report.ioBench.tempBinMs.toFixed(1)} ms
                </div>
              </div>
              <div className="rounded border border-borderline bg-elevated p-2.5">
                <div className="text-[11px] text-slate-400">TEMP (.ts 소스)</div>
                <div className="mt-1 font-mono text-base font-bold text-amber-300">
                  {report.ioBench.tempCodeMs.toFixed(1)} ms
                </div>
              </div>
              {report.ioBench.workspaceBinMs !== null &&
                report.ioBench.workspaceCodeMs !== null && (
                  <>
                    <div className="rounded border border-borderline bg-elevated p-2.5">
                      <div className="text-[11px] text-slate-400">
                        작업폴더 (.bin)
                      </div>
                      <div className="mt-1 font-mono text-base font-bold text-slate-100">
                        {report.ioBench.workspaceBinMs.toFixed(1)} ms
                      </div>
                    </div>
                    <div className="rounded border border-borderline bg-elevated p-2.5">
                      <div className="text-[11px] text-slate-400">
                        작업폴더 (.ts 소스)
                      </div>
                      <div className="mt-1 font-mono text-base font-bold text-rose-300">
                        {report.ioBench.workspaceCodeMs.toFixed(1)} ms
                      </div>
                    </div>
                  </>
                )}
            </div>

            {spikes.length > 0 && (
              <div className="mt-3 border-t border-borderline pt-2.5">
                <div className="mb-1.5 flex items-center justify-between text-[11px] text-slate-400">
                  <span>I/O 벤치마크 중 반응한 프로세스 스파이크</span>
                  {report.ioBench.culpritSpikes.length > 5 && (
                    <button
                      type="button"
                      onClick={() => setShowAllSpikes((v) => !v)}
                      className="text-sky-400 hover:underline"
                    >
                      {showAllSpikes ? '접기' : '전체 보기'}
                    </button>
                  )}
                </div>
                <div className="flex flex-wrap gap-1.5">
                  {spikes.map((p) => (
                    <span
                      key={`${p.pid}-${p.name}`}
                      className={`rounded border px-2 py-0.5 font-mono text-[10px] ${
                        p.securityCategory
                          ? 'border-rose-700 bg-rose-950 text-rose-200'
                          : 'border-borderline bg-canvas text-slate-300'
                      }`}
                    >
                      {p.name} ({p.cpuDeltaMs}ms / {p.ioOpsDelta} IO)
                    </span>
                  ))}
                </div>
              </div>
            )}
          </div>

          {/* Process Spawn Tax */}
          <div className="rounded-lg border border-borderline bg-surface p-4">
            <div className="flex items-center justify-between">
              <h3 className="inline-flex items-center gap-1.5 text-sm font-bold text-slate-100">
                <Terminal className="h-4 w-4 text-sky-400" />
                프로세스 생성 지연 (EDR / AMSI / 프로필)
              </h3>
              {report.spawnBench.powershellProfileOverheadMs !== null && (
                <span className="rounded border border-amber-700 bg-amber-950 px-2 py-0.5 font-mono text-[11px] text-amber-300">
                  $PROFILE +{report.spawnBench.powershellProfileOverheadMs.toFixed(0)}ms
                </span>
              )}
            </div>

            <div className="mt-3 space-y-2">
              {report.spawnBench.metrics.map((m) => {
                const barPct = m.available
                  ? Math.min(100, Math.round((m.avgMs / 1200) * 100))
                  : 0;
                const barColor =
                  m.slowdownRatio >= 4
                    ? 'bg-rose-500'
                    : m.slowdownRatio >= 2
                    ? 'bg-amber-400'
                    : 'bg-emerald-500';
                return (
                  <div
                    key={m.label}
                    className="rounded border border-borderline bg-elevated p-2.5 text-xs"
                  >
                    <div className="flex items-center justify-between">
                      <span className="font-semibold text-slate-200">
                        {m.label}
                      </span>
                      {m.available ? (
                        <span className="font-mono font-bold text-slate-100">
                          {m.avgMs.toFixed(0)} ms{' '}
                          <span className="text-[10px] text-slate-400">
                            ({m.slowdownRatio.toFixed(1)}x)
                          </span>
                        </span>
                      ) : (
                        <span className="text-[11px] text-slate-500">
                          {m.note}
                        </span>
                      )}
                    </div>
                    {m.available && (
                      <div className="mt-1.5 h-1.5 w-full overflow-hidden rounded bg-canvas">
                        <div
                          className={`h-full ${barColor}`}
                          style={{ width: `${Math.max(4, barPct)}%` }}
                        />
                      </div>
                    )}
                  </div>
                );
              })}
            </div>
          </div>
        </div>

        {/* Security Agents + Virtualized Minifilters */}
        <div className="grid grid-cols-1 gap-3 lg:grid-cols-2">
          <div className="rounded-lg border border-borderline bg-surface p-4">
            <h3 className="inline-flex items-center gap-1.5 text-sm font-bold text-slate-100">
              <Shield className="h-4 w-4 text-emerald-400" />
              상주 보안·백신·DRM·DLP 에이전트 ({report.securityAgents.length})
            </h3>
            {report.securityAgents.length === 0 ? (
              <p className="mt-3 text-xs text-slate-400">
                시그니처 DB에 매칭되는 사내 보안 프로세스가 감지되지 않았습니다.
              </p>
            ) : (
              <div className="mt-3 max-h-72 space-y-2 overflow-y-auto pr-1">
                {report.securityAgents.map((a) => (
                  <div
                    key={`${a.pid}-${a.processName}`}
                    className="rounded border border-borderline bg-elevated p-2.5 text-xs"
                  >
                    <div className="flex items-center justify-between gap-2">
                      <span className="font-bold text-slate-100">
                        {a.productName}
                      </span>
                      <span className="rounded border border-sky-800 bg-sky-950 px-1.5 py-0.5 text-[10px] font-semibold text-sky-300">
                        {a.category}
                      </span>
                    </div>
                    <div className="mt-0.5 font-mono text-[11px] text-slate-400">
                      {a.processName} (PID {a.pid}) · {a.vendor} · RAM{' '}
                      {formatBytes(a.workingSetBytes)}
                    </div>
                    <div className="mt-1 text-[11px] text-slate-300">
                      {a.impactHint}
                    </div>
                  </div>
                ))}
              </div>
            )}
          </div>

          <div className="flex flex-col rounded-lg border border-borderline bg-surface p-4">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <h3 className="inline-flex items-center gap-1.5 text-sm font-bold text-slate-100">
                <Cpu className="h-4 w-4 text-sky-400" />
                커널 Minifilter 드라이버 ({filteredMinifilters.length}/
                {report.minifilters.length})
              </h3>
              <button
                type="button"
                role="checkbox"
                aria-checked={filterSecurityOnly}
                onClick={onToggleSecurityOnly}
                className={`rounded border px-2 py-0.5 text-[11px] font-semibold ${
                  filterSecurityOnly
                    ? 'border-amber-600 bg-amber-950 text-amber-200'
                    : 'border-borderline bg-elevated text-slate-300'
                }`}
              >
                {filterSecurityOnly ? '✓ 보안 필터만 보기' : '전체 필터 보기'}
              </button>
            </div>

            <div className="relative mt-2">
              <Search className="pointer-events-none absolute left-2.5 top-2 h-3.5 w-3.5 text-slate-500" />
              <input
                type="text"
                value={filterQuery}
                onChange={(e) => onFilterQueryChange(e.target.value)}
                placeholder="드라이버명, Altitude, 벤더 검색..."
                className="w-full rounded border border-borderline bg-canvas py-1.5 pl-8 pr-3 text-xs text-slate-100 focus:border-sky-500 focus:outline-none"
              />
            </div>

            <div
              ref={parentRef}
              className="mt-2 h-64 overflow-y-auto rounded border border-borderline bg-canvas"
            >
              <div
                style={{
                  height: `${rowVirtualizer.getTotalSize()}px`,
                  position: 'relative',
                }}
              >
                {rowVirtualizer.getVirtualItems().map((vRow) => {
                  const item = filteredMinifilters[vRow.index];
                  return (
                    <div
                      key={`${item.serviceName}-${vRow.index}`}
                      style={{
                        position: 'absolute',
                        top: 0,
                        left: 0,
                        width: '100%',
                        height: `${vRow.size}px`,
                        transform: `translateY(${vRow.start}px)`,
                      }}
                    >
                      <MinifilterRow item={item} />
                    </div>
                  );
                })}
              </div>
            </div>
          </div>
        </div>
      </div>
    );
  }
);
