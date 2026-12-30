import React, { useCallback, useEffect, useState } from 'react';
import {
  Activity,
  Bot,
  FolderOpen,
  Gauge,
  Globe,
  Loader2,
  Play,
  Shield,
  Square,
} from 'lucide-react';
import { useAiDoctorStore } from '../../store/useAiDoctorStore';
import { useDoctorWorker } from '../../hooks/useDoctorWorker';
import { doctorApi } from '../../utils/doctorApi';
import type { DoctorSubTab } from '../../types/doctor';
import { DoctorOverviewPanel } from './DoctorOverviewPanel';
import { SecurityIoPanel } from './SecurityIoPanel';
import { NetworkProxyPanel } from './NetworkProxyPanel';
import { LiveTracePanel } from './LiveTracePanel';
import { AiAdvisorPanel } from './AiAdvisorPanel';
import { RemediationPanel } from './RemediationPanel';

const SUB_TABS: ReadonlyArray<{
  id: DoctorSubTab;
  label: string;
  icon: React.ComponentType<{ className?: string }>;
}> = [
  { id: 'overview', label: '종합 진단 & 비교', icon: Gauge },
  { id: 'security-io', label: '보안 · DRM · 프로세스', icon: Shield },
  { id: 'network', label: '프록시 · TLS · 네트워크', icon: Globe },
  { id: 'live-trace', label: '실시간 AI 감시', icon: Activity },
  { id: 'advisor', label: 'AI CLI 해결 & 자가 가속', icon: Bot },
];

export const AiDoctorWorkspace: React.FC = React.memo(() => {
  const workspaceDir = useAiDoctorStore((s) => s.workspaceDir);
  const isDiagnosing = useAiDoctorStore((s) => s.isDiagnosing);
  const progress = useAiDoctorStore((s) => s.progress);
  const report = useAiDoctorStore((s) => s.report);
  const error = useAiDoctorStore((s) => s.error);
  const activeSubTab = useAiDoctorStore((s) => s.activeSubTab);
  const isLiveTracing = useAiDoctorStore((s) => s.isLiveTracing);
  const liveSamples = useAiDoctorStore((s) => s.liveSamples);

  const setWorkspaceDir = useAiDoctorStore((s) => s.setWorkspaceDir);
  const setDiagnosing = useAiDoctorStore((s) => s.setDiagnosing);
  const setProgress = useAiDoctorStore((s) => s.setProgress);
  const setReport = useAiDoctorStore((s) => s.setReport);
  const setError = useAiDoctorStore((s) => s.setError);
  const setActiveSubTab = useAiDoctorStore((s) => s.setActiveSubTab);
  const setLiveTracing = useAiDoctorStore((s) => s.setLiveTracing);
  const pushLiveSample = useAiDoctorStore((s) => s.pushLiveSample);
  const clearLiveSamples = useAiDoctorStore((s) => s.clearLiveSamples);
  const setDetectedClis = useAiDoctorStore((s) => s.setDetectedClis);
  const appendAdvisorOutput = useAiDoctorStore((s) => s.appendAdvisorOutput);
  const setAdvisorStreaming = useAiDoctorStore((s) => s.setAdvisorStreaming);
  const setAdvisorError = useAiDoctorStore((s) => s.setAdvisorError);
  const setRemediations = useAiDoctorStore((s) => s.setRemediations);
  const setRemediationLogs = useAiDoctorStore((s) => s.setRemediationLogs);

  const [filterQuery, setFilterQuery] = useState('');
  const [filterSecurityOnly, setFilterSecurityOnly] = useState(false);
  const [liveSecurityOnly, setLiveSecurityOnly] = useState(false);

  const refreshRemediations = useCallback(async () => {
    try {
      const [items, logs] = await Promise.all([
        doctorApi.listRemediations(),
        doctorApi.getRemediationLog(40),
      ]);
      setRemediations(items);
      setRemediationLogs(logs);
    } catch {
      // ignore outside Tauri runtime
    }
  }, [setRemediations, setRemediationLogs]);

  useEffect(() => {
    doctorApi
      .detectAiClis()
      .then((clis) => setDetectedClis(clis))
      .catch(() => {});

    let unProg: (() => void) | undefined;
    let unLive: (() => void) | undefined;
    let unAdv: (() => void) | undefined;

    doctorApi
      .onDoctorProgress((p) => setProgress(p))
      .then((fn) => {
        unProg = fn;
      })
      .catch(() => {});

    doctorApi
      .onLiveSample((s) => pushLiveSample(s))
      .then((fn) => {
        unLive = fn;
      })
      .catch(() => {});

    doctorApi
      .onAdvisorChunk((c) => {
        if (c.stream === 'done') {
          setAdvisorStreaming(false);
        } else if (c.stream === 'error') {
          setAdvisorError(c.text);
          setAdvisorStreaming(false);
        } else {
          appendAdvisorOutput(c.text, c.elapsedMs);
        }
      })
      .then((fn) => {
        unAdv = fn;
      })
      .catch(() => {});

    return () => {
      if (unProg) unProg();
      if (unLive) unLive();
      if (unAdv) unAdv();
    };
  }, [
    setDetectedClis,
    setProgress,
    pushLiveSample,
    appendAdvisorOutput,
    setAdvisorStreaming,
    setAdvisorError,
  ]);

  const handleStartDiagnosis = useCallback(async () => {
    setDiagnosing(true);
    setError(null);
    setProgress({
      stage: 'AI Speed Doctor 정밀 진단 초기화 중...',
      detail: '보안 에이전트 · I/O · 프로세스 · 프록시/TLS 순차 측정',
      percent: 5,
    });
    try {
      const res = await doctorApi.runDiagnosis(workspaceDir.trim() || null);
      setReport(res);
      await refreshRemediations();
    } catch (err) {
      setError(String(err));
    } finally {
      setDiagnosing(false);
    }
  }, [
    workspaceDir,
    setDiagnosing,
    setError,
    setProgress,
    setReport,
    refreshRemediations,
  ]);

  const handleCancelDiagnosis = useCallback(() => {
    void doctorApi.cancelDiagnosis();
  }, []);

  const handleStartLiveTrace = useCallback(async () => {
    try {
      await doctorApi.startLiveTrace();
      setLiveTracing(true);
    } catch (err) {
      setError(String(err));
    }
  }, [setLiveTracing, setError]);

  const handleStopLiveTrace = useCallback(async () => {
    try {
      await doctorApi.stopLiveTrace();
    } finally {
      setLiveTracing(false);
    }
  }, [setLiveTracing]);

  const { filteredMinifilters, liveSummary } = useDoctorWorker(
    report?.minifilters ?? [],
    filterQuery,
    filterSecurityOnly,
    liveSamples,
    liveSecurityOnly
  );

  return (
    <div className="flex min-h-0 flex-1 flex-col bg-canvas text-slate-100">
      {/* Header Control Bar */}
      <header className="border-b border-borderline bg-surface px-4 py-3">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="flex items-center gap-3">
            <div className="flex h-9 w-9 items-center justify-center rounded-lg border border-sky-700 bg-sky-950 text-sky-400">
              <Activity className="h-5 w-5" />
            </div>
            <div>
              <h1 className="text-base font-bold tracking-tight text-slate-100">
                AI Speed Doctor
              </h1>
              <p className="text-xs text-slate-400">
                사내망 프록시·DRM·DLP·백신 병목 실측 &amp; AI CLI 연동 해결기 (표준 권한 지원)
              </p>
            </div>
          </div>

          <div className="flex flex-wrap items-center gap-2">
            <div className="flex items-center gap-1.5 rounded-md border border-borderline bg-canvas px-2.5 py-1.5">
              <FolderOpen className="h-3.5 w-3.5 text-sky-400" />
              <input
                type="text"
                value={workspaceDir}
                onChange={(e) => setWorkspaceDir(e.target.value)}
                placeholder="작업 폴더 경로 (예: D:\dev\repo)"
                className="w-60 bg-transparent font-mono text-xs text-slate-100 focus:outline-none"
              />
            </div>

            {isDiagnosing ? (
              <button
                type="button"
                onClick={handleCancelDiagnosis}
                className="inline-flex items-center gap-1.5 rounded-md border border-rose-700 bg-rose-950 px-4 py-1.5 text-xs font-bold text-rose-200 hover:bg-rose-900"
              >
                <Square className="h-3.5 w-3.5" />
                진단 중지
              </button>
            ) : (
              <button
                type="button"
                onClick={() => void handleStartDiagnosis()}
                className="inline-flex items-center gap-1.5 rounded-md bg-sky-500 px-4 py-1.5 text-xs font-bold text-slate-950 hover:bg-sky-400"
              >
                <Play className="h-3.5 w-3.5" />
                전체 정밀 진단 시작
              </button>
            )}
          </div>
        </div>
      </header>

      <main className="flex min-h-0 flex-1 flex-col gap-3 p-4">
        {isDiagnosing && progress && (
          <div className="rounded-lg border border-sky-700 bg-sky-950 px-4 py-2.5 text-xs">
            <div className="flex items-center justify-between">
              <div className="flex items-center gap-2 font-semibold text-sky-200">
                <Loader2 className="h-4 w-4 animate-spin text-sky-400" />
                <span>{progress.stage}</span>
                <span className="font-normal text-sky-300/80">
                  — {progress.detail}
                </span>
              </div>
              <span className="font-mono font-bold text-sky-300">
                {progress.percent}%
              </span>
            </div>
            <div className="mt-1.5 h-1.5 w-full overflow-hidden rounded bg-canvas">
              <div
                className="h-full bg-sky-400 transition-all duration-150"
                style={{ width: `${progress.percent}%` }}
              />
            </div>
          </div>
        )}

        {error && (
          <div className="rounded-lg border border-rose-700 bg-rose-950 px-4 py-2.5 text-xs text-rose-200">
            진단 오류: {error}
          </div>
        )}

        {/* Sub-Tabs */}
        <div className="flex flex-wrap items-center gap-1.5 border-b border-borderline pb-2">
          {SUB_TABS.map((t) => {
            const Icon = t.icon;
            const active = activeSubTab === t.id;
            return (
              <button
                key={t.id}
                type="button"
                onClick={() => setActiveSubTab(t.id)}
                className={`inline-flex items-center gap-1.5 rounded-md border px-3 py-1.5 text-xs font-semibold transition-colors ${
                  active
                    ? 'border-sky-600 bg-sky-950 text-sky-200'
                    : 'border-borderline bg-surface text-slate-300 hover:border-slate-500'
                }`}
              >
                <Icon className="h-3.5 w-3.5" />
                {t.label}
              </button>
            );
          })}
        </div>

        {/* Content Body */}
        <div className="flex min-h-0 flex-1 flex-col">
          {activeSubTab === 'live-trace' ? (
            <LiveTracePanel
              isTracing={isLiveTracing}
              securityOnly={liveSecurityOnly}
              summary={liveSummary}
              onStart={() => void handleStartLiveTrace()}
              onStop={() => void handleStopLiveTrace()}
              onClear={clearLiveSamples}
              onToggleSecurityOnly={() => setLiveSecurityOnly((v) => !v)}
            />
          ) : !report ? (
            <div className="flex flex-1 flex-col items-center justify-center gap-3 rounded-xl border border-dashed border-borderline bg-surface p-8 text-center">
              <Activity className="h-10 w-10 text-sky-400" />
              <div className="text-base font-bold text-slate-100">
                사내 PC AI CLI 병목 정밀 진단을 시작해보세요
              </div>
              <p className="max-w-xl text-xs leading-relaxed text-slate-400">
                상단 [전체 정밀 진단 시작]을 누르면 ① 보안·DRM·DLP·Minifilter 분석,
                ② `.bin` vs `.ts` DRM 후킹 실측, ③ `cmd`/`powershell`/`git`/`node` 기동 지연,
                ④ 프록시·IPv6·SSL MITM·Keep-Alive 워터폴을 표준 권한으로 안전하게 측정합니다.
                실시간 범인 추적은 [실시간 AI 감시] 탭에서 바로 시작할 수 있습니다.
              </p>
              <button
                type="button"
                disabled={isDiagnosing}
                onClick={() => void handleStartDiagnosis()}
                className="mt-1 inline-flex items-center gap-2 rounded-lg bg-sky-500 px-5 py-2.5 text-xs font-bold text-slate-950 hover:bg-sky-400"
              >
                <Play className="h-4 w-4" />
                지금 정밀 진단 시작
              </button>
            </div>
          ) : activeSubTab === 'overview' ? (
            <DoctorOverviewPanel
              report={report}
              onJumpToAdvisor={() => setActiveSubTab('advisor')}
            />
          ) : activeSubTab === 'security-io' ? (
            <SecurityIoPanel
              report={report}
              filteredMinifilters={filteredMinifilters}
              filterQuery={filterQuery}
              filterSecurityOnly={filterSecurityOnly}
              onFilterQueryChange={setFilterQuery}
              onToggleSecurityOnly={() => setFilterSecurityOnly((v) => !v)}
            />
          ) : activeSubTab === 'network' ? (
            <NetworkProxyPanel report={report} />
          ) : (
            <div className="flex flex-col gap-3 overflow-y-auto pr-1">
              <AiAdvisorPanel />
              <RemediationPanel
                onRefreshRemediations={() => void refreshRemediations()}
              />
            </div>
          )}
        </div>
      </main>
    </div>
  );
});
