import React, { useMemo, useRef, useState } from 'react';
import {
  AlertTriangle,
  ArrowRight,
  Download,
  Gauge,
  HardDrive,
  Info,
  ShieldAlert,
  Upload,
} from 'lucide-react';
import type { DoctorReport } from '../../types/doctor';
import { useAiDoctorStore } from '../../store/useAiDoctorStore';
import { useNavStore } from '../../store/useNavStore';
import { doctorApi } from '../../utils/doctorApi';
import { summarizeBaselineDiffs } from '../../utils/doctorLogic';
import { formatBytes } from '../../utils/format';

interface DoctorOverviewPanelProps {
  report: DoctorReport;
  onJumpToAdvisor: () => void;
}

export const DoctorOverviewPanel: React.FC<DoctorOverviewPanelProps> = React.memo(
  ({ report, onJumpToAdvisor }) => {
    const openCleaner = useNavStore((s) => s.openCleaner);
    const customBaselineLabel = useAiDoctorStore((s) => s.customBaselineLabel);
    const customBaselineDiffs = useAiDoctorStore((s) => s.customBaselineDiffs);
    const setCustomBaselineDiffs = useAiDoctorStore(
      (s) => s.setCustomBaselineDiffs
    );
    const fileInputRef = useRef<HTMLInputElement | null>(null);
    const [snapStatus, setSnapStatus] = useState<string | null>(null);

    const activeDiffs = customBaselineDiffs ?? report.baselineComparison;
    const activeLabel =
      customBaselineLabel ?? '표준 집 PC 기준선 (내장 레퍼런스)';

    const diffSummary = useMemo(
      () => summarizeBaselineDiffs(activeDiffs),
      [activeDiffs]
    );

    const scoreColor =
      report.comfortScore >= 80
        ? 'text-emerald-300 border-emerald-700 bg-emerald-950'
        : report.comfortScore >= 60
        ? 'text-sky-300 border-sky-700 bg-sky-950'
        : report.comfortScore >= 40
        ? 'text-amber-300 border-amber-700 bg-amber-950'
        : 'text-rose-300 border-rose-700 bg-rose-950';

    const handleExportSnapshot = async (isHome: boolean) => {
      setSnapStatus(null);
      try {
        const label = isHome ? '집 PC 기준선' : '회사 PC 측정 스냅샷';
        const json = await doctorApi.exportSnapshot(label, isHome);
        const blob = new Blob([json], { type: 'application/json' });
        const url = URL.createObjectURL(blob);
        const a = document.createElement('a');
        a.href = url;
        a.download = isHome
          ? 'home_baseline_snapshot.json'
          : 'office_doctor_snapshot.json';
        a.click();
        URL.revokeObjectURL(url);
        setSnapStatus(`${label} JSON 내보내기 완료 (민감정보 0건)`);
      } catch (err) {
        setSnapStatus(`내보내기 실패: ${String(err)}`);
      }
    };

    const handleImportBaseline = async (
      e: React.ChangeEvent<HTMLInputElement>
    ) => {
      const file = e.target.files?.[0];
      e.target.value = '';
      if (!file) return;
      if (file.size > 2 * 1024 * 1024) {
        setSnapStatus('오류: 스냅샷 파일은 2MB 이하만 불러올 수 있습니다.');
        return;
      }
      try {
        const text = await file.text();
        const [label, diffs] = await doctorApi.compareWithBaselineJson(text);
        setCustomBaselineDiffs(label, diffs);
        setSnapStatus(`"${label}" 기준선과 1:1 비교를 적용했습니다.`);
      } catch (err) {
        setSnapStatus(`불러오기 실패: ${String(err)}`);
      }
    };

    return (
      <div className="flex flex-col gap-3 overflow-y-auto pr-1">
        {/* Top Summary Row */}
        <div className="grid grid-cols-1 gap-3 lg:grid-cols-12">
          <div className="rounded-lg border border-borderline bg-surface p-4 lg:col-span-4">
            <div className="flex items-center justify-between">
              <span className="inline-flex items-center gap-1.5 text-xs font-semibold text-slate-300">
                <Gauge className="h-4 w-4 text-sky-400" />
                AI 개발 쾌적도 점수
              </span>
              <span className="font-mono text-[11px] text-slate-400">
                소요 {(report.durationMs / 1000).toFixed(1)}s
              </span>
            </div>
            <div className="mt-3 flex items-baseline gap-3">
              <span className="font-mono text-4xl font-black text-slate-100">
                {report.comfortScore}
              </span>
              <span className="text-sm text-slate-400">/ 100</span>
              <span
                className={`rounded border px-2 py-0.5 text-xs font-bold ${scoreColor}`}
              >
                {report.summaryGrade}
              </span>
            </div>
            <div className="mt-3 grid grid-cols-3 gap-2 text-center text-[11px]">
              <div className="rounded border border-borderline bg-elevated p-2">
                <div className="text-slate-400">보안 에이전트</div>
                <div className="mt-0.5 font-mono text-sm font-bold text-slate-100">
                  {report.securityAgents.length}종
                </div>
              </div>
              <div className="rounded border border-borderline bg-elevated p-2">
                <div className="text-slate-400">DRM 배수</div>
                <div className="mt-0.5 font-mono text-sm font-bold text-amber-300">
                  {report.ioBench.drmExtensionRatio.toFixed(1)}x
                </div>
              </div>
              <div className="rounded border border-borderline bg-elevated p-2">
                <div className="text-slate-400">탐지 AI CLI</div>
                <div className="mt-0.5 font-mono text-sm font-bold text-sky-300">
                  {report.aiClis.filter((c) => c.available).length}종
                </div>
              </div>
            </div>
          </div>

          <div className="rounded-lg border border-borderline bg-surface p-4 lg:col-span-8">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <div>
                <h3 className="text-xs font-bold text-slate-200">
                  집 PC vs 현재 PC 속도 비교 ({activeLabel})
                </h3>
                <p className="text-[11px] text-slate-400">
                  {diffSummary.worstMetric
                    ? `최대 지연 항목: ${diffSummary.worstMetric.label} (${diffSummary.worstMetric.ratio.toFixed(1)}배)`
                    : '비교 항목 집계 완료'}
                </p>
              </div>
              <div className="flex flex-wrap items-center gap-1.5">
                <button
                  type="button"
                  onClick={() => void handleExportSnapshot(true)}
                  className="inline-flex items-center gap-1 rounded border border-borderline bg-elevated px-2.5 py-1 text-[11px] font-medium text-slate-200 hover:border-slate-500"
                >
                  <Download className="h-3 w-3 text-emerald-400" />
                  집 기준선 내보내기
                </button>
                <button
                  type="button"
                  onClick={() => fileInputRef.current?.click()}
                  className="inline-flex items-center gap-1 rounded border border-sky-700 bg-sky-950 px-2.5 py-1 text-[11px] font-semibold text-sky-200 hover:bg-sky-900"
                >
                  <Upload className="h-3 w-3" />
                  집 기준선 불러오기
                </button>
                <input
                  ref={fileInputRef}
                  type="file"
                  accept=".json,application/json"
                  onChange={(e) => void handleImportBaseline(e)}
                  className="hidden"
                />
              </div>
            </div>

            {snapStatus && (
              <div className="mt-2 rounded border border-sky-800 bg-sky-950 px-2.5 py-1 text-[11px] text-sky-200">
                {snapStatus}
              </div>
            )}

            <div className="mt-3 grid grid-cols-1 gap-2 sm:grid-cols-2 lg:grid-cols-3">
              {activeDiffs.map((d) => {
                const badge =
                  d.status === 'slower'
                    ? 'border-rose-700 bg-rose-950 text-rose-300'
                    : d.status === 'faster'
                    ? 'border-emerald-700 bg-emerald-950 text-emerald-300'
                    : 'border-borderline bg-canvas text-slate-300';
                return (
                  <div
                    key={d.metricKey}
                    className="rounded border border-borderline bg-elevated p-2.5 text-xs"
                  >
                    <div className="truncate text-[11px] text-slate-400">
                      {d.label}
                    </div>
                    <div className="mt-1 flex items-baseline justify-between gap-2">
                      <span className="font-mono font-bold text-slate-100">
                        {d.currentValue.toFixed(0)}
                        {d.unit}
                      </span>
                      <span
                        className={`rounded border px-1.5 py-0.5 font-mono text-[10px] font-bold ${badge}`}
                      >
                        {d.ratio.toFixed(1)}x
                      </span>
                    </div>
                    <div className="mt-0.5 font-mono text-[10px] text-slate-500">
                      기준 {d.baselineValue.toFixed(0)}
                      {d.unit}
                    </div>
                  </div>
                );
              })}
            </div>
          </div>
        </div>

        {/* Cross-module Synergy Banner with SafeCleanC */}
        {(report.systemPressure.cDriveLow ||
          report.systemPressure.ramUsagePercent >= 85) && (
          <div className="flex flex-wrap items-center justify-between gap-3 rounded-lg border border-amber-700 bg-amber-950 px-4 py-3 text-xs text-amber-100">
            <div className="flex items-center gap-2.5">
              <HardDrive className="h-5 w-5 shrink-0 text-amber-300" />
              <div>
                <div className="font-bold text-amber-200">
                  C: 여유 공간 부족({formatBytes(report.systemPressure.cDriveFreeBytes)}) 또는 RAM 압박({report.systemPressure.ramUsagePercent}%) 감지
                </div>
                <div className="text-[11px] text-amber-200/80">
                  SSD 여유 공간 부족과 pagefile 스와핑은 AI CLI 파일 검색·빌드 속도를 추가로 떨어뜨립니다.
                </div>
              </div>
            </div>
            <button
              type="button"
              onClick={openCleaner}
              className="inline-flex items-center gap-1.5 rounded-md bg-emerald-600 px-3 py-1.5 text-xs font-bold text-slate-950 hover:bg-emerald-500"
            >
              SafeCleanC (C: 용량 확보)로 이동
              <ArrowRight className="h-3.5 w-3.5" />
            </button>
          </div>
        )}

        {/* Prioritized Findings */}
        <div className="rounded-lg border border-borderline bg-surface p-4">
          <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
            <h3 className="text-sm font-bold text-slate-100">
              탐지된 병목 원인 ({report.findings.length}건)
            </h3>
            <button
              type="button"
              onClick={onJumpToAdvisor}
              className="inline-flex items-center gap-1.5 rounded-md border border-sky-600 bg-sky-950 px-3 py-1 text-xs font-semibold text-sky-200 hover:bg-sky-900"
            >
              AI CLI 해결 &amp; 자가 가속 탭으로 이동
              <ArrowRight className="h-3.5 w-3.5" />
            </button>
          </div>

          <div className="space-y-2">
            {report.findings.map((f) => {
              const sevStyle =
                f.severity === 'critical'
                  ? 'border-rose-700 bg-rose-950/60'
                  : f.severity === 'high'
                  ? 'border-amber-700 bg-amber-950/50'
                  : f.severity === 'medium'
                  ? 'border-sky-800 bg-elevated'
                  : 'border-borderline bg-elevated';
              const Icon =
                f.severity === 'critical'
                  ? ShieldAlert
                  : f.severity === 'high' || f.severity === 'medium'
                  ? AlertTriangle
                  : Info;

              return (
                <div
                  key={f.id}
                  className={`rounded-lg border p-3 text-xs ${sevStyle}`}
                >
                  <div className="flex flex-wrap items-center justify-between gap-2">
                    <div className="flex items-center gap-2 font-bold text-slate-100">
                      <Icon className="h-4 w-4 shrink-0 text-amber-300" />
                      <span>{f.title}</span>
                    </div>
                    <span className="rounded border border-borderline bg-canvas px-2 py-0.5 font-mono text-[10px] text-slate-300">
                      {f.category}
                    </span>
                  </div>
                  <p className="mt-1.5 font-mono text-[11px] text-slate-300">
                    근거: {f.evidence}
                  </p>
                  <p className="mt-1 text-slate-200">권장: {f.recommendation}</p>
                </div>
              );
            })}
          </div>
        </div>
      </div>
    );
  }
);
