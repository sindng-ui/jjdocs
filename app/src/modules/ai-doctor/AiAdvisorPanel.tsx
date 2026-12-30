import React, { useCallback, useEffect, useState } from 'react';
import {
  Bot,
  Check,
  Copy,
  Eye,
  EyeOff,
  Loader2,
  Lock,
  Send,
  Square,
} from 'lucide-react';
import { useAiDoctorStore } from '../../store/useAiDoctorStore';
import { doctorApi } from '../../utils/doctorApi';
import type { SanitizeOptions } from '../../types/doctor';

const PII_TOGGLE_ITEMS: ReadonlyArray<{
  key: keyof SanitizeOptions;
  label: string;
}> = [
  { key: 'redactUsername', label: 'Windows 사용자명 마스킹' },
  { key: 'redactHostname', label: 'PC명 · 사내 도메인 마스킹' },
  { key: 'redactPrivateIps', label: '사설 IP (10.x / 192.168.x) 마스킹' },
  { key: 'redactProxyHosts', label: '사내 프록시 호스트명 마스킹' },
  { key: 'redactWorkspaceNames', label: '작업 폴더명 마스킹' },
];

export const AiAdvisorPanel: React.FC = React.memo(() => {
  const report = useAiDoctorStore((s) => s.report);
  const detectedClis = useAiDoctorStore((s) => s.detectedClis);
  const selectedCliId = useAiDoctorStore((s) => s.selectedCliId);
  const customCliCommand = useAiDoctorStore((s) => s.customCliCommand);
  const customQuestion = useAiDoctorStore((s) => s.customQuestion);
  const sanitizeOptions = useAiDoctorStore((s) => s.sanitizeOptions);
  const promptPreview = useAiDoctorStore((s) => s.promptPreview);
  const advisorStreaming = useAiDoctorStore((s) => s.advisorStreaming);
  const advisorOutput = useAiDoctorStore((s) => s.advisorOutput);
  const advisorElapsedMs = useAiDoctorStore((s) => s.advisorElapsedMs);
  const advisorError = useAiDoctorStore((s) => s.advisorError);

  const setSelectedCliId = useAiDoctorStore((s) => s.setSelectedCliId);
  const setCustomCliCommand = useAiDoctorStore((s) => s.setCustomCliCommand);
  const setCustomQuestion = useAiDoctorStore((s) => s.setCustomQuestion);
  const toggleSanitizeOption = useAiDoctorStore((s) => s.toggleSanitizeOption);
  const setPromptPreview = useAiDoctorStore((s) => s.setPromptPreview);
  const setAdvisorStreaming = useAiDoctorStore((s) => s.setAdvisorStreaming);
  const resetAdvisorOutput = useAiDoctorStore((s) => s.resetAdvisorOutput);
  const setAdvisorError = useAiDoctorStore((s) => s.setAdvisorError);

  const [showPreview, setShowPreview] = useState(false);
  const [copiedPrompt, setCopiedPrompt] = useState(false);

  const refreshPreview = useCallback(async () => {
    if (!report) return;
    try {
      const preview = await doctorApi.previewSanitizedPrompt(
        sanitizeOptions,
        customQuestion.trim() || null
      );
      setPromptPreview(preview);
    } catch {
      // ignore outside Tauri runtime
    }
  }, [report, sanitizeOptions, customQuestion, setPromptPreview]);

  useEffect(() => {
    void refreshPreview();
  }, [refreshPreview]);

  const handleAskAdvisor = async () => {
    if (!report) return;
    resetAdvisorOutput();
    setAdvisorStreaming(true);
    try {
      await doctorApi.askAiCliAdvisor(
        selectedCliId,
        selectedCliId === 'custom' ? customCliCommand : null,
        sanitizeOptions,
        customQuestion.trim() || null
      );
    } catch (err) {
      setAdvisorError(String(err));
    } finally {
      setAdvisorStreaming(false);
    }
  };

  const handleCancelAdvisor = () => {
    void doctorApi.cancelAiCliAdvisor();
  };

  const handleCopyPrompt = async () => {
    if (!promptPreview) return;
    try {
      await navigator.clipboard.writeText(promptPreview.promptMarkdown);
      setCopiedPrompt(true);
      setTimeout(() => setCopiedPrompt(false), 2000);
    } catch {
      // clipboard unavailable
    }
  };

  return (
    <div className="rounded-lg border border-borderline bg-surface p-4 text-xs">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div>
          <h3 className="inline-flex items-center gap-1.5 text-sm font-bold text-slate-100">
            <Bot className="h-4 w-4 text-sky-400" />
            AI CLI 연결 맞춤형 병목 해결기 (stdin 전용 · 민감정보 자동 마스킹)
          </h3>
          <p className="mt-0.5 text-[11px] text-slate-400">
            실측 진단 결과를 민감정보 마스킹 후 선택한 AI CLI의 표준입력(stdin)으로 안전 전달해 실시간 해결책을 받습니다.
          </p>
        </div>
        <span className="inline-flex items-center gap-1 rounded border border-emerald-700 bg-emerald-950 px-2 py-0.5 text-[10px] font-semibold text-emerald-300">
          <Lock className="h-3 w-3" />
          API키·토큰·프록시비밀번호 강제 마스킹 (해제 불가)
        </span>
      </div>

      {/* CLI Selector */}
      <div className="mt-3 grid grid-cols-1 gap-2 sm:grid-cols-2 lg:grid-cols-4">
        {detectedClis.map((cli) => {
          const selected = selectedCliId === cli.id;
          return (
            <button
              key={cli.id}
              type="button"
              onClick={() => setSelectedCliId(cli.id)}
              className={`rounded-lg border p-2.5 text-left transition-colors ${
                selected
                  ? 'border-sky-500 bg-sky-950 text-sky-100'
                  : 'border-borderline bg-elevated text-slate-300 hover:border-slate-500'
              }`}
            >
              <div className="flex items-center justify-between gap-1">
                <span className="font-bold">{cli.name}</span>
                <span
                  className={`rounded px-1.5 py-0.5 font-mono text-[10px] ${
                    cli.available
                      ? 'bg-emerald-950 text-emerald-300'
                      : 'bg-canvas text-slate-500'
                  }`}
                >
                  {cli.available ? '감지됨' : '미설치'}
                </span>
              </div>
              <div className="mt-1 truncate font-mono text-[10px] text-slate-400">
                {cli.version ?? cli.resolvedPath ?? 'PATH에서 찾을 수 없음'}
              </div>
            </button>
          );
        })}

        <button
          type="button"
          onClick={() => setSelectedCliId('custom')}
          className={`rounded-lg border p-2.5 text-left transition-colors ${
            selectedCliId === 'custom'
              ? 'border-sky-500 bg-sky-950 text-sky-100'
              : 'border-borderline bg-elevated text-slate-300 hover:border-slate-500'
          }`}
        >
          <div className="flex items-center justify-between">
            <span className="font-bold">사내/커스텀 CLI</span>
            <span className="rounded bg-canvas px-1.5 py-0.5 font-mono text-[10px] text-slate-400">
              CUSTOM
            </span>
          </div>
          <div className="mt-1 text-[10px] text-slate-400">
            사내 LLM CLI / Ollama 등 (셸 메타문자 차단)
          </div>
        </button>
      </div>

      {selectedCliId === 'custom' && (
        <div className="mt-2">
          <input
            type="text"
            value={customCliCommand}
            onChange={(e) => setCustomCliCommand(e.target.value)}
            placeholder="예: ollama run llama3.1 (인젝션 방지: &, |, ; 등 셸 기호 차단)"
            className="w-full rounded border border-borderline bg-canvas px-3 py-1.5 font-mono text-xs text-slate-100 focus:border-sky-500 focus:outline-none"
          />
        </div>
      )}

      {/* Privacy Sanitizer Toggles (Single-handler checkbox invariant!) */}
      <div className="mt-3 rounded-lg border border-borderline bg-elevated p-3">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <span className="font-semibold text-slate-200">
            사내 민감정보 마스킹 옵션 (전송 전 자동 치환)
          </span>
          <button
            type="button"
            onClick={() => setShowPreview((v) => !v)}
            className="inline-flex items-center gap-1 text-[11px] font-semibold text-sky-300 hover:underline"
          >
            {showPreview ? (
              <>
                <EyeOff className="h-3.5 w-3.5" />
                전송 프롬프트 미리보기 닫기
              </>
            ) : (
              <>
                <Eye className="h-3.5 w-3.5" />
                전송 프롬프트 미리보기 ({promptPreview?.redactionCount ?? 0}건 마스킹)
              </>
            )}
          </button>
        </div>

        <div className="mt-2 flex flex-wrap gap-2">
          {PII_TOGGLE_ITEMS.map((item) => {
            const checked = sanitizeOptions[item.key];
            return (
              <button
                key={item.key}
                type="button"
                role="checkbox"
                aria-checked={checked}
                onClick={(e) => {
                  e.stopPropagation();
                  toggleSanitizeOption(item.key);
                }}
                className={`inline-flex items-center gap-1.5 rounded border px-2 py-1 text-[11px] font-medium transition-colors ${
                  checked
                    ? 'border-emerald-700 bg-emerald-950 text-emerald-200'
                    : 'border-borderline bg-canvas text-slate-400'
                }`}
              >
                <span
                  className={`flex h-3.5 w-3.5 items-center justify-center rounded-sm border ${
                    checked
                      ? 'border-emerald-500 bg-emerald-500 text-slate-950'
                      : 'border-slate-600 bg-surface'
                  }`}
                >
                  {checked && <Check className="h-2.5 w-2.5 stroke-[3]" />}
                </span>
                {item.label}
              </button>
            );
          })}
        </div>

        {showPreview && promptPreview && (
          <div className="mt-2.5 space-y-1.5">
            {promptPreview.redactionSummary.length > 0 && (
              <div className="flex flex-wrap gap-1.5 text-[10px]">
                {promptPreview.redactionSummary.map((line) => (
                  <span
                    key={line}
                    className="rounded border border-emerald-800 bg-emerald-950 px-2 py-0.5 text-emerald-300"
                  >
                    {line}
                  </span>
                ))}
              </div>
            )}
            <pre className="max-h-48 overflow-auto whitespace-pre-wrap rounded border border-borderline bg-canvas p-2.5 font-mono text-[11px] text-slate-300">
              {promptPreview.promptMarkdown}
            </pre>
          </div>
        )}
      </div>

      {/* Custom Question + Action Buttons */}
      <div className="mt-3 flex flex-col gap-2 sm:flex-row">
        <input
          type="text"
          value={customQuestion}
          onChange={(e) => setCustomQuestion(e.target.value)}
          placeholder="추가 질문 (선택): 예) 파수 DRM 환경에서 git status와 claude 응답 속도를 가장 빨리 개선할 방법은?"
          className="flex-1 rounded border border-borderline bg-canvas px-3 py-2 text-xs text-slate-100 focus:border-sky-500 focus:outline-none"
        />

        <button
          type="button"
          disabled={!promptPreview}
          onClick={() => void handleCopyPrompt()}
          className="inline-flex items-center justify-center gap-1.5 rounded-md border border-borderline bg-elevated px-3 py-2 text-xs font-semibold text-slate-200 hover:border-slate-500 disabled:opacity-50"
        >
          <Copy className="h-3.5 w-3.5" />
          {copiedPrompt ? '복사됨!' : '웹 AI용 프롬프트 복사'}
        </button>

        {advisorStreaming ? (
          <button
            type="button"
            onClick={handleCancelAdvisor}
            className="inline-flex items-center justify-center gap-1.5 rounded-md border border-rose-700 bg-rose-950 px-4 py-2 text-xs font-bold text-rose-200 hover:bg-rose-900"
          >
            <Square className="h-3.5 w-3.5" />
            분석 중지
          </button>
        ) : (
          <button
            type="button"
            disabled={!report}
            onClick={() => void handleAskAdvisor()}
            className="inline-flex items-center justify-center gap-1.5 rounded-md bg-sky-500 px-4 py-2 text-xs font-bold text-slate-950 hover:bg-sky-400 disabled:opacity-50"
          >
            <Send className="h-3.5 w-3.5" />
            AI CLI로 해결 방안 도출
          </button>
        )}
      </div>

      {advisorError && (
        <div className="mt-2.5 rounded border border-rose-700 bg-rose-950 px-3 py-2 text-rose-200">
          {advisorError}
        </div>
      )}

      {(advisorStreaming || advisorOutput) && (
        <div className="mt-3 rounded-lg border border-borderline bg-canvas p-3">
          <div className="mb-1.5 flex items-center justify-between text-[11px] text-slate-400">
            <span className="inline-flex items-center gap-1.5 font-semibold text-sky-300">
              {advisorStreaming && <Loader2 className="h-3.5 w-3.5 animate-spin" />}
              AI CLI 처방전 실시간 출력 (안전 텍스트 렌더링)
            </span>
            {advisorElapsedMs !== null && (
              <span className="font-mono">
                응답 경과 {(advisorElapsedMs / 1000).toFixed(1)}s
              </span>
            )}
          </div>
          <pre className="max-h-72 overflow-auto whitespace-pre-wrap font-mono text-xs leading-relaxed text-slate-100">
            {advisorOutput || 'AI CLI 응답 대기 중...'}
          </pre>
        </div>
      )}
    </div>
  );
});
