import React, { useState } from 'react';
import { ChevronDown, ChevronRight, Cpu, Lock, Shield } from 'lucide-react';
import { useCleanerStore } from '../store/useCleanerStore';
import { formatBytes } from '../utils/format';

export const PcContextPanel: React.FC = React.memo(() => {
  const scanResult = useCleanerStore((s) => s.scanResult);
  const [expanded, setExpanded] = useState(false);

  if (!scanResult) return null;
  const { context } = scanResult;

  return (
    <section className="rounded-lg border border-borderline bg-surface">
      <button
        type="button"
        onClick={() => setExpanded((v) => !v)}
        className="flex w-full items-center justify-between px-4 py-2.5 text-left hover:bg-elevated"
      >
        <div className="flex flex-wrap items-center gap-2 text-xs">
          {expanded ? (
            <ChevronDown className="h-4 w-4 text-slate-400" />
          ) : (
            <ChevronRight className="h-4 w-4 text-slate-400" />
          )}
          <Cpu className="h-4 w-4 text-sky-400" />
          <span className="font-bold text-slate-100">
            내 PC 자동 역추적 프로파일
          </span>
          <span className="rounded border border-borderline bg-elevated px-2 py-0.5 text-slate-300">
            프로젝트 {context.projects.length}개 감지
          </span>
          <span className="inline-flex items-center gap-1 rounded border border-rose-800 bg-rose-950 px-2 py-0.5 font-semibold text-rose-300">
            <Lock className="h-3 w-3" />
            자동 보호 경로 {context.protectedPaths.length}개 잠금
          </span>
          <span className="text-slate-400">
            ({(scanResult.durationMs / 1000).toFixed(1)}초 스캔 완료)
          </span>
        </div>
        <span className="text-[11px] text-slate-400">
          {expanded ? '접기' : '상세 보기'}
        </span>
      </button>

      {expanded && (
        <div className="grid grid-cols-1 gap-3 border-t border-borderline p-4 text-xs md:grid-cols-3">
          <div className="rounded border border-borderline bg-canvas p-3">
            <div className="mb-1.5 font-bold text-slate-200">하드웨어 &amp; 가상메모리</div>
            <div className="space-y-1 text-slate-300">
              <div>CPU: {context.hardware.cpuName}</div>
              <div>GPU: {context.hardware.gpuNames.join(', ') || '미감지'}</div>
              <div>RAM: {formatBytes(context.hardware.totalRamBytes)}</div>
              <div className="pt-1 text-sky-300">
                Pagefile:{' '}
                {context.hardware.pagefiles
                  .map((p) => `${p.drive} ${formatBytes(p.sizeBytes)}`)
                  .join(' / ') || '없음'}
              </div>
            </div>
          </div>

          <div className="rounded border border-borderline bg-canvas p-3">
            <div className="mb-1.5 font-bold text-rose-300 flex items-center gap-1">
              <Shield className="h-3.5 w-3.5" />
              삭제 원천 차단된 활성 의존성
            </div>
            <ul className="space-y-1 font-mono text-[11px] text-slate-300">
              {context.protectedPaths.map((p) => (
                <li key={p} className="truncate" title={p}>
                  🔒 {p}
                </li>
              ))}
              {context.protectedPaths.length === 0 && (
                <li className="text-slate-500">감지된 동적 보호 경로 없음</li>
              )}
            </ul>
          </div>

          <div className="rounded border border-borderline bg-canvas p-3">
            <div className="mb-1.5 font-bold text-emerald-300">
              이미 설정된 캐시 환경변수
            </div>
            <div className="max-h-28 space-y-1 overflow-y-auto font-mono text-[11px] text-slate-300">
              {Object.entries(context.envVars).map(([k, v]) => (
                <div key={k} className="truncate" title={`${k}=${v}`}>
                  <span className="text-sky-400">{k}</span>={v}
                </div>
              ))}
            </div>
          </div>
        </div>
      )}
    </section>
  );
});
