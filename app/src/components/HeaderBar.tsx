import React, { useState } from 'react';
import {
  FolderCog,
  Play,
  ShieldAlert,
  ShieldCheck,
  SlidersHorizontal,
  Square,
  Wrench,
} from 'lucide-react';
import { useCleanerStore } from '../store/useCleanerStore';
import { tauriApi } from '../utils/tauriApi';

interface HeaderBarProps {
  onStartScan: () => void;
  onCancelScan: () => void;
}

export const HeaderBar: React.FC<HeaderBarProps> = React.memo(
  ({ onStartScan, onCancelScan }) => {
    const systemStatus = useCleanerStore((s) => s.systemStatus);
    const isScanning = useCleanerStore((s) => s.isScanning);
    const workspaceRoots = useCleanerStore((s) => s.workspaceRoots);
    const setWorkspaceRoots = useCleanerStore((s) => s.setWorkspaceRoots);
    const setRelocateOpen = useCleanerStore((s) => s.setRelocateOpen);

    const [showRoots, setShowRoots] = useState(false);
    const [rootsDraft, setRootsDraft] = useState('');
    const [adminErr, setAdminErr] = useState<string | null>(null);

    const isElevated = systemStatus?.isElevated ?? false;

    const handleElevate = async () => {
      setAdminErr(null);
      try {
        await tauriApi.relaunchAdmin();
      } catch (err) {
        setAdminErr(String(err));
      }
    };

    const openRootsEditor = () => {
      setRootsDraft(workspaceRoots.join('\n'));
      setShowRoots((v) => !v);
    };

    const saveRoots = () => {
      const parsed = rootsDraft
        .split('\n')
        .map((s) => s.trim())
        .filter(Boolean);
      setWorkspaceRoots(parsed);
      setShowRoots(false);
    };

    return (
      <header className="relative border-b border-borderline bg-surface px-4 py-3">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="flex items-center gap-3">
            <div className="flex h-9 w-9 items-center justify-center rounded-lg border border-emerald-700 bg-emerald-950 text-emerald-400">
              <ShieldCheck className="h-5 w-5" />
            </div>
            <div>
              <div className="flex items-center gap-2">
                <h1 className="text-base font-bold tracking-tight text-slate-100">
                  SafeCleanC
                </h1>
                <span className="rounded border border-borderline bg-elevated px-1.5 py-0.5 text-[11px] text-slate-400">
                  C: 40GB+ 초안전 클리너
                </span>
                {isElevated ? (
                  <span className="inline-flex items-center gap-1 rounded border border-emerald-700 bg-emerald-950 px-2 py-0.5 text-[11px] font-semibold text-emerald-300">
                    <ShieldCheck className="h-3.5 w-3.5" />
                    관리자 모드 (전체 권한)
                  </span>
                ) : (
                  <span className="inline-flex items-center gap-1 rounded border border-amber-700 bg-amber-950 px-2 py-0.5 text-[11px] font-semibold text-amber-300">
                    <ShieldAlert className="h-3.5 w-3.5" />
                    표준 모드
                  </span>
                )}
              </div>
              <p className="text-xs text-slate-400">
                gitbase·LoRA 의존성 자동 역추적 · K: 7일 임시 격리함 &amp; 1초 원복 지원
              </p>
            </div>
          </div>

          <div className="flex flex-wrap items-center gap-2">
            {!isElevated && (
              <button
                type="button"
                onClick={handleElevate}
                className="inline-flex items-center gap-1.5 rounded-md border border-amber-600 bg-amber-950 px-3 py-1.5 text-xs font-semibold text-amber-200 hover:bg-amber-900"
              >
                <ShieldAlert className="h-3.5 w-3.5" />
                관리자 권한으로 재실행 (UAC)
              </button>
            )}

            <button
              type="button"
              onClick={openRootsEditor}
              className="inline-flex items-center gap-1.5 rounded-md border border-borderline bg-elevated px-3 py-1.5 text-xs font-medium text-slate-200 hover:border-slate-500"
            >
              <FolderCog className="h-3.5 w-3.5 text-sky-400" />
              작업 폴더 ({workspaceRoots.length})
            </button>

            <button
              type="button"
              onClick={() => setRelocateOpen(true)}
              className="inline-flex items-center gap-1.5 rounded-md border border-sky-700 bg-sky-950 px-3 py-1.5 text-xs font-semibold text-sky-200 hover:bg-sky-900"
            >
              <Wrench className="h-3.5 w-3.5" />
              K: 이전·시스템 도우미
            </button>

            {isScanning ? (
              <button
                type="button"
                onClick={onCancelScan}
                className="inline-flex items-center gap-1.5 rounded-md border border-rose-700 bg-rose-950 px-4 py-1.5 text-xs font-semibold text-rose-200 hover:bg-rose-900"
              >
                <Square className="h-3.5 w-3.5" />
                스캔 중지
              </button>
            ) : (
              <button
                type="button"
                onClick={onStartScan}
                className="inline-flex items-center gap-1.5 rounded-md border border-emerald-600 bg-emerald-600 px-4 py-1.5 text-xs font-bold text-slate-950 hover:bg-emerald-500"
              >
                <Play className="h-3.5 w-3.5" />
                전체 안전 스캔 시작
              </button>
            )}
          </div>
        </div>

        {adminErr && (
          <div className="mt-2 rounded border border-rose-800 bg-rose-950 px-3 py-1.5 text-xs text-rose-200">
            UAC 권한 승격 실패: {adminErr}
          </div>
        )}

        {showRoots && (
          <div className="mt-3 rounded-lg border border-borderline bg-elevated p-3">
            <div className="mb-1.5 flex items-center justify-between">
              <span className="inline-flex items-center gap-1.5 text-xs font-semibold text-slate-200">
                <SlidersHorizontal className="h-3.5 w-3.5 text-sky-400" />
                의존성 자동 보호용 작업 루트 폴더 (한 줄에 하나씩)
              </span>
              <button
                type="button"
                onClick={() => setShowRoots(false)}
                className="text-xs text-slate-400 hover:text-slate-200"
              >
                닫기
              </button>
            </div>
            <textarea
              value={rootsDraft}
              onChange={(e) => setRootsDraft(e.target.value)}
              rows={3}
              className="w-full rounded border border-borderline bg-canvas p-2 font-mono text-xs text-slate-100 focus:border-sky-500 focus:outline-none"
            />
            <div className="mt-2 flex justify-end gap-2">
              <button
                type="button"
                onClick={saveRoots}
                className="rounded bg-sky-600 px-3 py-1 text-xs font-semibold text-white hover:bg-sky-500"
              >
                저장
              </button>
            </div>
          </div>
        )}
      </header>
    );
  }
);
