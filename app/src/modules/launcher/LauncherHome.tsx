import React, { useMemo } from 'react';
import {
  Activity,
  ArrowRight,
  CheckCircle2,
  HardDrive,
  Layers,
  Lock,
  PlusCircle,
  ShieldCheck,
} from 'lucide-react';
import { TOOL_REGISTRY, isActiveToolId } from '../../registry/toolRegistry';
import { useNavStore } from '../../store/useNavStore';
import { useCleanerStore } from '../../store/useCleanerStore';
import { useAiDoctorStore } from '../../store/useAiDoctorStore';
import { formatBytes } from '../../utils/format';

export const LauncherHome: React.FC = React.memo(() => {
  const setActiveView = useNavStore((s) => s.setActiveView);
  const systemStatus = useCleanerStore((s) => s.systemStatus);
  const doctorReport = useAiDoctorStore((s) => s.report);
  const detectedClis = useAiDoctorStore((s) => s.detectedClis);

  const cDrive = useMemo(() => {
    return (
      systemStatus?.hardware.drives.find((d) => d.drive.toUpperCase() === 'C:') ??
      null
    );
  }, [systemStatus]);

  const availableCliCount = useMemo(
    () => detectedClis.filter((c) => c.available).length,
    [detectedClis]
  );

  return (
    <main className="flex min-h-0 flex-1 flex-col overflow-y-auto bg-canvas p-6">
      <div className="mx-auto flex w-full max-w-6xl flex-col gap-6">
        <section className="rounded-xl border border-borderline bg-surface p-6">
          <div className="flex flex-wrap items-start justify-between gap-4">
            <div className="space-y-2">
              <div className="inline-flex items-center gap-2 rounded-md border border-sky-800 bg-sky-950 px-2.5 py-1 text-xs font-semibold text-sky-300">
                <Layers className="h-3.5 w-3.5" />
                DevWorkstation Suite
              </div>
              <h1 className="text-2xl font-bold tracking-tight text-slate-100">
                개발 워크스테이션 통합 도구 런처
              </h1>
              <p className="max-w-2xl text-sm text-slate-400">
                C: 드라이브 초안전 용량 확보와 사내 업무 PC의 AI CLI 속도 병목
                진단·해결을 한 곳에서 실행합니다. 모듈 전환 시 이전 작업 상태가
                그대로 보존됩니다.
              </p>
            </div>

            <div className="rounded-lg border border-emerald-800 bg-emerald-950 px-4 py-3 text-xs text-emerald-200">
              <div className="flex items-center gap-1.5 font-semibold text-emerald-300">
                <Lock className="h-4 w-4" />
                기업 보안 무결성 보증
              </div>
              <ul className="mt-1.5 space-y-1 text-[11px] text-emerald-200/90">
                <li>• 보안 에이전트·백신·DRM·프록시 강제 종료/우회 없음</li>
                <li>• 원격 텔레메트리 0건 · 로컬 네이티브 실행 전용</li>
                <li>• AI CLI 전달 전 API키·계정·사설IP 자동 마스킹</li>
              </ul>
            </div>
          </div>
        </section>

        <section className="grid grid-cols-1 gap-4 lg:grid-cols-3">
          {TOOL_REGISTRY.map((tool) => {
            const isActive = tool.status === 'active';
            const isCleaner = tool.id === 'cleaner';
            const isDoctor = tool.id === 'ai-doctor';

            const borderStyle =
              tool.accent === 'emerald'
                ? 'border-emerald-800 hover:border-emerald-500'
                : tool.accent === 'sky'
                ? 'border-sky-800 hover:border-sky-500'
                : 'border-dashed border-borderline';

            const iconBoxStyle =
              tool.accent === 'emerald'
                ? 'border-emerald-700 bg-emerald-950 text-emerald-400'
                : tool.accent === 'sky'
                ? 'border-sky-700 bg-sky-950 text-sky-400'
                : 'border-borderline bg-elevated text-slate-400';

            const badgeStyle =
              tool.accent === 'emerald'
                ? 'border-emerald-800 bg-emerald-950 text-emerald-300'
                : tool.accent === 'sky'
                ? 'border-sky-800 bg-sky-950 text-sky-300'
                : 'border-borderline bg-elevated text-slate-400';

            const buttonStyle =
              tool.accent === 'emerald'
                ? 'bg-emerald-600 text-slate-950 hover:bg-emerald-500'
                : 'bg-sky-500 text-slate-950 hover:bg-sky-400';

            return (
              <div
                key={tool.id}
                className={`flex flex-col justify-between rounded-xl border bg-surface p-5 transition-colors ${borderStyle}`}
              >
                <div className="space-y-4">
                  <div className="flex items-start justify-between gap-2">
                    <div
                      className={`flex h-11 w-11 items-center justify-center rounded-lg border ${iconBoxStyle}`}
                    >
                      {isCleaner ? (
                        <HardDrive className="h-5 w-5" />
                      ) : isDoctor ? (
                        <Activity className="h-5 w-5" />
                      ) : (
                        <PlusCircle className="h-5 w-5" />
                      )}
                    </div>
                    <span
                      className={`rounded border px-2 py-0.5 font-mono text-[10px] font-semibold ${badgeStyle}`}
                    >
                      {tool.badge}
                    </span>
                  </div>

                  <div>
                    <h2 className="text-lg font-bold text-slate-100">
                      {tool.title}
                    </h2>
                    <p className="mt-1 text-xs font-medium text-slate-400">
                      {tool.subtitle}
                    </p>
                    <p className="mt-2.5 text-xs leading-relaxed text-slate-300">
                      {tool.description}
                    </p>
                  </div>

                  {isCleaner && cDrive && (
                    <div className="rounded-lg border border-borderline bg-elevated px-3 py-2 text-xs">
                      <div className="flex items-center justify-between">
                        <span className="text-slate-400">현재 C: 여유 공간</span>
                        <span
                          className={`font-mono font-bold ${
                            cDrive.freeBytes < 40 * 1024 * 1024 * 1024
                              ? 'text-amber-300'
                              : 'text-emerald-300'
                          }`}
                        >
                          {formatBytes(cDrive.freeBytes)} /{' '}
                          {formatBytes(cDrive.totalBytes)}
                        </span>
                      </div>
                    </div>
                  )}

                  {isDoctor && (
                    <div className="rounded-lg border border-borderline bg-elevated px-3 py-2 text-xs">
                      <div className="flex items-center justify-between">
                        <span className="text-slate-400">진단 상태</span>
                        {doctorReport ? (
                          <span className="font-mono font-bold text-sky-300">
                            쾌적도 {doctorReport.comfortScore}/100 (
                            {doctorReport.summaryGrade})
                          </span>
                        ) : (
                          <span className="font-mono text-slate-300">
                            감지된 AI CLI {availableCliCount}종 · 대기 중
                          </span>
                        )}
                      </div>
                    </div>
                  )}

                  <ul className="space-y-1.5 text-xs text-slate-300">
                    {tool.highlights.map((h) => (
                      <li key={h} className="flex items-start gap-2">
                        <CheckCircle2 className="mt-0.5 h-3.5 w-3.5 shrink-0 text-slate-500" />
                        <span>{h}</span>
                      </li>
                    ))}
                  </ul>
                </div>

                <div className="mt-5 pt-3 border-t border-borderline">
                  {isActive ? (
                    <button
                      type="button"
                      onClick={() => {
                        if (isActiveToolId(tool.id)) {
                          setActiveView(tool.id);
                        }
                      }}
                      className={`inline-flex w-full items-center justify-center gap-2 rounded-lg px-4 py-2.5 text-xs font-bold transition-colors ${buttonStyle}`}
                    >
                      <span>{tool.shortTitle} 열기</span>
                      <ArrowRight className="h-4 w-4" />
                    </button>
                  ) : (
                    <div className="flex w-full items-center justify-center gap-1.5 rounded-lg border border-borderline bg-elevated px-4 py-2.5 text-xs font-medium text-slate-400">
                      <ShieldCheck className="h-3.5 w-3.5" />
                      확장 진입점 예약됨 (toolRegistry.ts)
                    </div>
                  )}
                </div>
              </div>
            );
          })}
        </section>
      </div>
    </main>
  );
});
