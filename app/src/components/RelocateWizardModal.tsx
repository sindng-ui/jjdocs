import React, { useEffect, useState } from 'react';
import {
  CheckCircle2,
  ExternalLink,
  HardDrive,
  Loader2,
  Terminal,
  Wrench,
  X,
} from 'lucide-react';
import { useCleanerStore } from '../store/useCleanerStore';
import { formatBytes } from '../utils/format';
import { tauriApi } from '../utils/tauriApi';

export const RelocateWizardModal: React.FC = () => {
  const isOpen = useCleanerStore((s) => s.isRelocateOpen);
  const setRelocateOpen = useCleanerStore((s) => s.setRelocateOpen);
  const systemStatus = useCleanerStore((s) => s.systemStatus);
  const relocateTargets = useCleanerStore((s) => s.relocateTargets);
  const setRelocateTargets = useCleanerStore((s) => s.setRelocateTargets);

  const [busyKey, setBusyKey] = useState<string | null>(null);
  const [statusMsg, setStatusMsg] = useState<string | null>(null);
  const [dismRunning, setDismRunning] = useState(false);
  const [dismLogs, setDismLogs] = useState<string[]>([]);

  const loadTargets = async () => {
    try {
      const list = await tauriApi.listRelocateTargets();
      setRelocateTargets(list);
    } catch (e) {
      setStatusMsg(String(e));
    }
  };

  useEffect(() => {
    if (!isOpen) return;
    void loadTargets();
    let unlisten: (() => void) | undefined;
    tauriApi
      .onDismLog((line) => {
        setDismLogs((prev) => [...prev.slice(-80), line]);
      })
      .then((fn) => {
        unlisten = fn;
      });
    return () => {
      if (unlisten) unlisten();
    };
  }, [isOpen]);

  if (!isOpen) return null;

  const handleRelocate = async (envKey: string, proposedPath: string) => {
    setBusyKey(envKey);
    setStatusMsg(null);
    try {
      const msg = await tauriApi.applyRelocation(envKey, proposedPath);
      setStatusMsg(`✅ ${msg}`);
      await loadTargets();
    } catch (e) {
      setStatusMsg(`❌ ${String(e)}`);
    } finally {
      setBusyKey(null);
    }
  };

  const handleRunDism = async () => {
    setDismRunning(true);
    setDismLogs(['DISM WinSxS 공식 정리 요청 중...']);
    try {
      const res = await tauriApi.runDismCleanup();
      setStatusMsg(`✅ ${res}`);
    } catch (e) {
      setStatusMsg(`❌ ${String(e)}`);
    } finally {
      setDismRunning(false);
    }
  };

  const pagefiles = systemStatus?.hardware.pagefiles ?? [];

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/80 p-4">
      <div className="flex max-h-[88vh] w-full max-w-3xl flex-col rounded-xl border border-borderline bg-surface">
        <div className="flex items-center justify-between border-b border-borderline px-5 py-3.5">
          <div className="flex items-center gap-2">
            <Wrench className="h-5 w-5 text-sky-400" />
            <h2 className="text-sm font-bold text-slate-100">
              K: 캐시 영구 이전 마법사 &amp; Windows 시스템 도우미
            </h2>
          </div>
          <button
            type="button"
            onClick={() => setRelocateOpen(false)}
            className="rounded p-1 text-slate-400 hover:bg-elevated hover:text-white"
          >
            <X className="h-4 w-4" />
          </button>
        </div>

        <div className="flex-1 space-y-4 overflow-y-auto p-5 text-xs">
          {statusMsg && (
            <div className="rounded border border-sky-700 bg-sky-950 p-3 text-sky-100">
              {statusMsg}
            </div>
          )}

          {/* Section 1: Env Var Relocation */}
          <div className="rounded-lg border border-borderline bg-canvas p-4">
            <h3 className="font-bold text-slate-100">
              1. 개발 캐시 재증식 원천 차단 (사용자 환경변수 K: 이전)
            </h3>
            <p className="mt-1 text-[11px] text-slate-400">
              환경변수를 K:\_dev_caches 로 영구 등록하면, 앞으로 uv·npm·gradle·electron 작업 시
              C: 드라이브가 다시 차오르지 않습니다.
            </p>
            <div className="mt-3 space-y-2">
              {relocateTargets.map((t) => (
                <div
                  key={t.envKey}
                  className="flex flex-wrap items-center justify-between gap-2 rounded border border-borderline bg-surface p-3"
                >
                  <div className="min-w-0 flex-1">
                    <div className="flex items-center gap-2">
                      <span className="font-mono font-bold text-sky-300">
                        {t.envKey}
                      </span>
                      <span className="font-semibold text-slate-100">{t.title}</span>
                      {t.isRelocated && (
                        <span className="inline-flex items-center gap-1 rounded border border-emerald-700 bg-emerald-950 px-1.5 py-0.5 text-[10px] text-emerald-300">
                          <CheckCircle2 className="h-3 w-3" />
                          K: 이전됨
                        </span>
                      )}
                    </div>
                    <div className="mt-0.5 text-[11px] text-slate-400">
                      {t.description}
                    </div>
                    <div className="mt-1 font-mono text-[11px] text-slate-300">
                      현재 C: 잔존 {formatBytes(t.currentCBytes)} → 목표: {t.proposedPath}
                    </div>
                  </div>
                  <button
                    type="button"
                    disabled={busyKey === t.envKey || t.isRelocated}
                    onClick={() => void handleRelocate(t.envKey, t.proposedPath)}
                    className={`rounded-md border px-3 py-1.5 text-[11px] font-bold ${
                      t.isRelocated
                        ? 'cursor-default border-emerald-800 bg-emerald-950 text-emerald-400'
                        : 'border-sky-600 bg-sky-700 text-white hover:bg-sky-600'
                    }`}
                  >
                    {busyKey === t.envKey ? (
                      <Loader2 className="h-3.5 w-3.5 animate-spin" />
                    ) : t.isRelocated ? (
                      '적용 완료'
                    ) : (
                      'K:로 환경변수 등록'
                    )}
                  </button>
                </div>
              ))}
            </div>
          </div>

          {/* Section 2: Pagefile */}
          <div className="rounded-lg border border-borderline bg-canvas p-4">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <div>
                <h3 className="flex items-center gap-1.5 font-bold text-slate-100">
                  <HardDrive className="h-4 w-4 text-emerald-400" />
                  2. Windows 가상메모리 (`pagefile.sys`) 축소 도우미
                </h3>
                <p className="mt-1 text-[11px] text-slate-300">
                  현재 감지:{' '}
                  {pagefiles
                    .map((p) => `${p.drive}\\pagefile.sys (${formatBytes(p.sizeBytes)})`)
                    .join(' / ') || '없음'}
                </p>
                <p className="mt-0.5 text-[11px] text-slate-400">
                  K:에 이미 대용량 페이징 파일이 있다면, C:를 크래시 덤프용 <strong>1024 MB 고정</strong>으로
                  줄여 <strong>+14 GB 이상</strong>을 영구 확보할 수 있습니다.
                </p>
              </div>
              <button
                type="button"
                onClick={() => void tauriApi.openVirtualMemorySettings()}
                className="inline-flex items-center gap-1.5 rounded-md border border-emerald-600 bg-emerald-950 px-3 py-1.5 text-xs font-bold text-emerald-200 hover:bg-emerald-900"
              >
                <ExternalLink className="h-3.5 w-3.5" />
                가상메모리 설정 열기
              </button>
            </div>
          </div>

          {/* Section 3: DISM WinSxS */}
          <div className="rounded-lg border border-borderline bg-canvas p-4">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <div>
                <h3 className="flex items-center gap-1.5 font-bold text-slate-100">
                  <Terminal className="h-4 w-4 text-amber-400" />
                  3. Windows 공식 WinSxS 컴포넌트 정리 (DISM)
                </h3>
                <p className="mt-1 text-[11px] text-slate-400">
                  구버전 Windows 업데이트 잔재를 공식 명령(<code>DISM /StartComponentCleanup</code>)으로
                  안전하게 축소합니다. (관리자 모드 필수)
                </p>
              </div>
              <button
                type="button"
                disabled={dismRunning || !(systemStatus?.isElevated ?? false)}
                onClick={() => void handleRunDism()}
                className={`inline-flex items-center gap-1.5 rounded-md border px-3 py-1.5 text-xs font-bold ${
                  systemStatus?.isElevated && !dismRunning
                    ? 'border-amber-600 bg-amber-950 text-amber-200 hover:bg-amber-900'
                    : 'cursor-not-allowed border-borderline bg-surface text-slate-500'
                }`}
              >
                {dismRunning ? (
                  <>
                    <Loader2 className="h-3.5 w-3.5 animate-spin" />
                    DISM 실행 중...
                  </>
                ) : systemStatus?.isElevated ? (
                  'DISM WinSxS 정리 실행'
                ) : (
                  '관리자 모드 필요'
                )}
              </button>
            </div>

            {dismLogs.length > 0 && (
              <pre className="mt-3 max-h-36 overflow-y-auto rounded border border-borderline bg-surface p-2.5 font-mono text-[11px] text-slate-300">
                {dismLogs.join('\n')}
              </pre>
            )}
          </div>
        </div>
      </div>
    </div>
  );
};
