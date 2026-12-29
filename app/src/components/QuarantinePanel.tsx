import React, { useState } from 'react';
import { Archive, History, Loader2, RotateCcw, Trash2 } from 'lucide-react';
import { useCleanerStore } from '../store/useCleanerStore';
import { formatBytes } from '../utils/format';
import { tauriApi } from '../utils/tauriApi';

interface QuarantinePanelProps {
  onRefresh: () => void;
}

export const QuarantinePanel: React.FC<QuarantinePanelProps> = React.memo(
  ({ onRefresh }) => {
    const quarantineList = useCleanerStore((s) => s.quarantineList);
    const auditLogs = useCleanerStore((s) => s.auditLogs);
    const [busyId, setBusyId] = useState<string | null>(null);
    const [notice, setNotice] = useState<string | null>(null);

    const handleRestore = async (id: string) => {
      setBusyId(id);
      setNotice(null);
      try {
        const entry = await tauriApi.restoreQuarantine(id);
        setNotice(`✅ 원복 완료: ${entry.originalPath}`);
        onRefresh();
      } catch (e) {
        setNotice(`❌ 원복 실패: ${String(e)}`);
      } finally {
        setBusyId(null);
      }
    };

    const handlePurge = async (id: string) => {
      setBusyId(id);
      setNotice(null);
      try {
        const entry = await tauriApi.purgeQuarantine(id);
        setNotice(`🗑️ 영구 비우기 완료: ${entry.originalPath} (${formatBytes(entry.sizeBytes)})`);
        onRefresh();
      } catch (e) {
        setNotice(`❌ 비우기 실패: ${String(e)}`);
      } finally {
        setBusyId(null);
      }
    };

    return (
      <div className="grid h-full grid-cols-1 gap-3 lg:grid-cols-3">
        <div className="flex flex-col rounded-lg border border-borderline bg-surface lg:col-span-2">
          <div className="flex items-center justify-between border-b border-borderline px-4 py-3">
            <div className="flex items-center gap-2">
              <Archive className="h-4 w-4 text-indigo-400" />
              <span className="text-xs font-bold text-slate-100">
                K: 7일 안전 임시 격리함 ({quarantineList.length}건)
              </span>
            </div>
            <span className="text-[11px] text-slate-400">
              C: 용량은 즉시 확보됨 · 이상 시 1초 원복 가능
            </span>
          </div>

          {notice && (
            <div className="border-b border-borderline bg-elevated px-4 py-2 text-xs text-emerald-200">
              {notice}
            </div>
          )}

          <div className="flex-1 overflow-y-auto">
            {quarantineList.length === 0 ? (
              <div className="flex h-full items-center justify-center p-8 text-xs text-slate-400">
                격리된 항목이 없습니다. 정리 시 [K: 7일 임시 격리]를 선택하면 이곳에 안전 보관됩니다.
              </div>
            ) : (
              quarantineList.map((q) => (
                <div
                  key={q.id}
                  className="flex flex-wrap items-center justify-between gap-3 border-b border-borderline px-4 py-3 text-xs hover:bg-canvas"
                >
                  <div className="min-w-0 flex-1">
                    <div className="truncate font-mono font-bold text-slate-100">
                      {q.originalPath}
                    </div>
                    <div className="mt-1 flex flex-wrap gap-2 text-[11px] text-slate-400">
                      <span>{formatBytes(q.sizeBytes)}</span>
                      <span>· {q.fileCount.toLocaleString()}개 파일</span>
                      <span className="text-indigo-300">
                        · 보관 잔여 {q.daysRemaining}일
                      </span>
                    </div>
                  </div>
                  <div className="flex items-center gap-2">
                    <button
                      type="button"
                      disabled={busyId === q.id}
                      onClick={() => void handleRestore(q.id)}
                      className="inline-flex items-center gap-1 rounded border border-emerald-600 bg-emerald-950 px-2.5 py-1.5 text-[11px] font-bold text-emerald-200 hover:bg-emerald-900"
                    >
                      {busyId === q.id ? (
                        <Loader2 className="h-3.5 w-3.5 animate-spin" />
                      ) : (
                        <RotateCcw className="h-3.5 w-3.5" />
                      )}
                      1초 원복
                    </button>
                    <button
                      type="button"
                      disabled={busyId === q.id}
                      onClick={() => void handlePurge(q.id)}
                      className="inline-flex items-center gap-1 rounded border border-rose-700 bg-rose-950 px-2.5 py-1.5 text-[11px] font-bold text-rose-200 hover:bg-rose-900"
                    >
                      <Trash2 className="h-3.5 w-3.5" />
                      영구 비우기
                    </button>
                  </div>
                </div>
              ))
            )}
          </div>
        </div>

        {/* Audit log column */}
        <div className="flex flex-col rounded-lg border border-borderline bg-surface">
          <div className="flex items-center gap-2 border-b border-borderline px-4 py-3">
            <History className="h-4 w-4 text-sky-400" />
            <span className="text-xs font-bold text-slate-100">
              안전 감사 로그 ({auditLogs.length})
            </span>
          </div>
          <div className="flex-1 overflow-y-auto p-3 space-y-2 text-[11px]">
            {auditLogs.length === 0 ? (
              <div className="text-slate-500">아직 기록된 작업 이력이 없습니다.</div>
            ) : (
              auditLogs.map((log, i) => (
                <div
                  key={`${log.timestamp}-${i}`}
                  className="rounded border border-borderline bg-canvas p-2"
                >
                  <div className="flex items-center justify-between">
                    <span
                      className={`font-mono font-bold ${
                        log.success ? 'text-emerald-300' : 'text-rose-300'
                      }`}
                    >
                      {log.action}
                    </span>
                    <span className="font-mono text-[10px] text-slate-500">
                      {log.timestamp.slice(0, 19).replace('T', ' ')}
                    </span>
                  </div>
                  <div className="mt-0.5 truncate font-mono text-slate-300">
                    {log.path}
                  </div>
                  <div className="mt-0.5 text-slate-400">{log.detail}</div>
                </div>
              ))
            )}
          </div>
        </div>
      </div>
    );
  }
);
