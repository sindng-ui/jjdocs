import React, { useState } from 'react';
import {
  CheckCircle2,
  Copy,
  FileText,
  RotateCcw,
  Sparkles,
  Wrench,
} from 'lucide-react';
import { useAiDoctorStore } from '../../store/useAiDoctorStore';
import { doctorApi } from '../../utils/doctorApi';

interface RemediationPanelProps {
  onRefreshRemediations: () => void;
}

export const RemediationPanel: React.FC<RemediationPanelProps> = React.memo(
  ({ onRefreshRemediations }) => {
    const report = useAiDoctorStore((s) => s.report);
    const workspaceDir = useAiDoctorStore((s) => s.workspaceDir);
    const remediations = useAiDoctorStore((s) => s.remediations);
    const remediationLogs = useAiDoctorStore((s) => s.remediationLogs);
    const sanitizeOptions = useAiDoctorStore((s) => s.sanitizeOptions);
    const itTicketMarkdown = useAiDoctorStore((s) => s.itTicketMarkdown);
    const setItTicketMarkdown = useAiDoctorStore((s) => s.setItTicketMarkdown);

    const [busyId, setBusyId] = useState<string | null>(null);
    const [statusMsg, setStatusMsg] = useState<string | null>(null);
    const [copiedTicket, setCopiedTicket] = useState(false);

    const handleApply = async (id: string) => {
      setBusyId(id);
      setStatusMsg(null);
      try {
        const res = await doctorApi.applyRemediation(
          id,
          workspaceDir.trim() || null
        );
        setStatusMsg(res.message);
        onRefreshRemediations();
      } catch (err) {
        setStatusMsg(`적용 실패: ${String(err)}`);
      } finally {
        setBusyId(null);
      }
    };

    const handleRollback = async (timestamp: string) => {
      setBusyId(timestamp);
      setStatusMsg(null);
      try {
        const res = await doctorApi.rollbackRemediation(timestamp);
        setStatusMsg(res.message);
        onRefreshRemediations();
      } catch (err) {
        setStatusMsg(`원복 실패: ${String(err)}`);
      } finally {
        setBusyId(null);
      }
    };

    const handleGenerateTicket = async () => {
      if (!report) return;
      try {
        const md = await doctorApi.generateItTicket(sanitizeOptions);
        setItTicketMarkdown(md);
      } catch (err) {
        setStatusMsg(`티켓 생성 실패: ${String(err)}`);
      }
    };

    const handleCopyTicket = async () => {
      if (!itTicketMarkdown) return;
      try {
        await navigator.clipboard.writeText(itTicketMarkdown);
        setCopiedTicket(true);
        setTimeout(() => setCopiedTicket(false), 2000);
      } catch {
        // clipboard unavailable
      }
    };

    return (
      <div className="grid grid-cols-1 gap-3 lg:grid-cols-12">
        {/* Safe Self-Acceleration Presets */}
        <div className="rounded-lg border border-borderline bg-surface p-4 text-xs lg:col-span-7">
          <div className="flex items-center justify-between">
            <h3 className="inline-flex items-center gap-1.5 text-sm font-bold text-slate-100">
              <Wrench className="h-4 w-4 text-emerald-400" />
              무해한 개발자 자가 가속 프리셋 (보안 규정 100% 준수 · 원복 지원)
            </h3>
          </div>
          <p className="mt-1 text-[11px] text-slate-400">
            관리자 권한·보안 해제 없이 사용자 범위(HKCU / 작업폴더)만 안전하게 최적화하며 모든 변경은 감사 로그에 기록됩니다.
          </p>

          {statusMsg && (
            <div className="mt-2.5 rounded border border-sky-700 bg-sky-950 px-3 py-2 text-sky-200">
              {statusMsg}
            </div>
          )}

          <div className="mt-3 space-y-2">
            {remediations.map((item) => (
              <div
                key={item.id}
                className="rounded-lg border border-borderline bg-elevated p-3"
              >
                <div className="flex flex-wrap items-start justify-between gap-2">
                  <div className="min-w-0 flex-1">
                    <div className="flex items-center gap-2">
                      <span className="font-bold text-slate-100">
                        {item.title}
                      </span>
                      <span className="rounded border border-borderline bg-canvas px-1.5 py-0.5 text-[10px] text-slate-400">
                        {item.category}
                      </span>
                    </div>
                    <p className="mt-1 text-[11px] text-slate-300">
                      {item.description}
                    </p>
                    <div className="mt-1.5 truncate font-mono text-[10px] text-slate-400">
                      대상: {item.targetPreview} → {item.detailAfter}
                    </div>
                  </div>

                  <div className="shrink-0">
                    {item.alreadyApplied ? (
                      <span className="inline-flex items-center gap-1 rounded border border-emerald-700 bg-emerald-950 px-2.5 py-1 text-[11px] font-bold text-emerald-300">
                        <CheckCircle2 className="h-3.5 w-3.5" />
                        적용됨
                      </span>
                    ) : (
                      <button
                        type="button"
                        disabled={!item.safeAutoApply || busyId !== null}
                        onClick={() => void handleApply(item.id)}
                        className="inline-flex items-center gap-1 rounded-md bg-emerald-600 px-3 py-1.5 text-[11px] font-bold text-slate-950 hover:bg-emerald-500 disabled:opacity-40"
                      >
                        <Sparkles className="h-3 w-3" />
                        {busyId === item.id ? '적용 중...' : '안전 적용'}
                      </button>
                    )}
                  </div>
                </div>
              </div>
            ))}
          </div>

          {remediationLogs.length > 0 && (
            <div className="mt-3 border-t border-borderline pt-3">
              <div className="mb-1.5 text-[11px] font-semibold text-slate-300">
                최근 변경 감사 로그 &amp; 1클릭 원복
              </div>
              <div className="max-h-36 space-y-1.5 overflow-y-auto">
                {remediationLogs.slice(0, 8).map((log) => (
                  <div
                    key={`${log.timestamp}-${log.action}`}
                    className="flex items-center justify-between gap-2 rounded border border-borderline bg-canvas px-2.5 py-1.5 font-mono text-[10px]"
                  >
                    <div className="min-w-0 flex-1 truncate text-slate-300">
                      {log.action} → {log.newValue ?? '(삭제)'}
                    </div>
                    {log.action.startsWith('HKCU:') && !log.rolledBack && (
                      <button
                        type="button"
                        disabled={busyId !== null}
                        onClick={() => void handleRollback(log.timestamp)}
                        className="inline-flex shrink-0 items-center gap-1 rounded border border-amber-700 bg-amber-950 px-2 py-0.5 text-amber-200 hover:bg-amber-900"
                      >
                        <RotateCcw className="h-2.5 w-2.5" />
                        원복
                      </button>
                    )}
                  </div>
                ))}
              </div>
            </div>
          )}
        </div>

        {/* Corporate IT / Security Exclusion Ticket Generator */}
        <div className="flex flex-col rounded-lg border border-borderline bg-surface p-4 text-xs lg:col-span-5">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <h3 className="inline-flex items-center gap-1.5 text-sm font-bold text-slate-100">
              <FileText className="h-4 w-4 text-sky-400" />
              사내 보안/IT팀 예외 신청서 자동 생성
            </h3>
            <div className="flex items-center gap-1.5">
              <button
                type="button"
                disabled={!report}
                onClick={() => void handleGenerateTicket()}
                className="rounded-md bg-sky-500 px-3 py-1.5 text-[11px] font-bold text-slate-950 hover:bg-sky-400 disabled:opacity-40"
              >
                실측 기반 티켓 생성
              </button>
              {itTicketMarkdown && (
                <button
                  type="button"
                  onClick={() => void handleCopyTicket()}
                  className="inline-flex items-center gap-1 rounded border border-borderline bg-elevated px-2.5 py-1.5 text-[11px] font-semibold text-slate-200 hover:border-slate-500"
                >
                  <Copy className="h-3 w-3" />
                  {copiedTicket ? '복사됨' : '복사'}
                </button>
              )}
            </div>
          </div>
          <p className="mt-1 text-[11px] text-slate-400">
            개발자가 직접 해제할 수 없는 백신·DRM·SSL 프록시 영역은 실측 배수와 최소 범위 예외 근거를 담아 IT팀에 공식 요청하세요.
          </p>

          <pre className="mt-3 min-h-[260px] flex-1 overflow-auto whitespace-pre-wrap rounded border border-borderline bg-canvas p-3 font-mono text-[11px] leading-relaxed text-slate-200">
            {itTicketMarkdown ??
              '[실측 기반 티켓 생성] 버튼을 누르면 현재 진단 수치와 최소 권한 예외 항목이 정리된 신청서 초안이 생성됩니다.'}
          </pre>
        </div>
      </div>
    );
  }
);
