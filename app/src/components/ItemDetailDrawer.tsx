import React from 'react';
import {
  AlertCircle,
  ExternalLink,
  Info,
  Lock,
  ShieldCheck,
  Wrench,
} from 'lucide-react';
import type { CleanItem } from '../types/disk';
import { formatBytes, TIER_META } from '../utils/format';
import { tauriApi } from '../utils/tauriApi';
import { useCleanerStore } from '../store/useCleanerStore';

interface ItemDetailDrawerProps {
  item: CleanItem | null;
}

export const ItemDetailDrawer: React.FC<ItemDetailDrawerProps> = React.memo(
  ({ item }) => {
    const setRelocateOpen = useCleanerStore((s) => s.setRelocateOpen);

    if (!item) {
      return (
        <aside className="flex h-full flex-col items-center justify-center rounded-lg border border-borderline bg-surface p-6 text-center text-xs text-slate-400">
          <Info className="mb-2 h-6 w-6 text-slate-500" />
          왼쪽 목록에서 항목을 클릭하면
          <br />
          <strong>내 PC 용도 · 참조 프로젝트 · 삭제 시 영향</strong>을 자세히 보여드립니다.
        </aside>
      );
    }

    const meta = TIER_META[item.tier];

    return (
      <aside className="flex h-full flex-col gap-3 overflow-y-auto rounded-lg border border-borderline bg-surface p-4 text-xs">
        <div>
          <div className="flex flex-wrap items-center gap-2">
            <span
              className={`rounded border px-2 py-0.5 text-[11px] font-bold ${meta.badgeClass}`}
            >
              {meta.label}
            </span>
            <span className="rounded border border-borderline bg-canvas px-2 py-0.5 text-[11px] text-slate-300">
              {item.category}
            </span>
          </div>
          <h2 className="mt-2 text-sm font-bold text-slate-100">{item.title}</h2>
          <p className="mt-1 break-all rounded border border-borderline bg-canvas p-2 font-mono text-[11px] text-slate-300">
            {item.path}
          </p>
        </div>

        <div className="grid grid-cols-3 gap-2 rounded border border-borderline bg-canvas p-2.5 text-center">
          <div>
            <div className="text-[10px] text-slate-400">점유 용량</div>
            <div className="mt-0.5 font-mono text-xs font-bold text-slate-100">
              {formatBytes(item.sizeBytes)}
            </div>
          </div>
          <div>
            <div className="text-[10px] text-slate-400">파일 수</div>
            <div className="mt-0.5 font-mono text-xs font-bold text-slate-100">
              {item.fileCount.toLocaleString()}
            </div>
          </div>
          <div>
            <div className="text-[10px] text-slate-400">최근 수정</div>
            <div className="mt-0.5 font-mono text-xs font-bold text-slate-100">
              {item.lastModified}
            </div>
          </div>
        </div>

        <div className="space-y-2.5">
          <div className="rounded border border-borderline bg-elevated p-3">
            <div className="mb-1 flex items-center gap-1.5 font-bold text-sky-300">
              <Info className="h-3.5 w-3.5" />
              내 PC에서 무슨 용도인가요?
            </div>
            <p className="leading-relaxed text-slate-200">{item.purpose}</p>
          </div>

          <div className="rounded border border-borderline bg-elevated p-3">
            <div className="mb-1.5 font-bold text-slate-200">
              감지된 참조 프로젝트 / 앱
            </div>
            <div className="flex flex-wrap gap-1.5">
              {item.usedBy.length > 0 ? (
                item.usedBy.map((u) => (
                  <span
                    key={u}
                    className="rounded border border-borderline bg-canvas px-2 py-0.5 text-[11px] text-slate-200"
                  >
                    {u}
                  </span>
                ))
              ) : (
                <span className="text-slate-400">직접 참조 없음</span>
              )}
            </div>
          </div>

          <div className="rounded border border-borderline bg-elevated p-3">
            <div className="mb-1 flex items-center gap-1.5 font-bold text-amber-300">
              <AlertCircle className="h-3.5 w-3.5" />
              지우면 어떤 일이 생기나요?
            </div>
            <p className="leading-relaxed text-slate-200">{item.impactIfDeleted}</p>
          </div>

          <div className="rounded border border-emerald-800 bg-emerald-950 p-3">
            <div className="mb-1 flex items-center gap-1.5 font-bold text-emerald-300">
              <ShieldCheck className="h-3.5 w-3.5" />
              SafeCleanC 권장 조치
            </div>
            <p className="leading-relaxed text-emerald-100">
              {item.recommendedAction}
            </p>
          </div>
        </div>

        <div className="mt-auto flex flex-wrap gap-2 pt-2">
          <button
            type="button"
            onClick={() => void tauriApi.openInExplorer(item.path)}
            className="inline-flex flex-1 items-center justify-center gap-1.5 rounded-md border border-borderline bg-elevated px-3 py-2 text-xs font-semibold text-slate-100 hover:border-slate-500"
          >
            <ExternalLink className="h-3.5 w-3.5" />
            탐색기에서 열기
          </button>

          {(item.relocateEnvKey || item.tier === 'relocate') && (
            <button
              type="button"
              onClick={() => setRelocateOpen(true)}
              className="inline-flex flex-1 items-center justify-center gap-1.5 rounded-md border border-sky-600 bg-sky-950 px-3 py-2 text-xs font-semibold text-sky-200 hover:bg-sky-900"
            >
              <Wrench className="h-3.5 w-3.5" />
              K: 이전·설정 열기
            </button>
          )}
        </div>

        {!item.canDelete && !item.canQuarantine && (
          <div className="flex items-center gap-1.5 rounded border border-rose-800 bg-rose-950 px-3 py-2 text-[11px] text-rose-200">
            <Lock className="h-3.5 w-3.5 shrink-0" />
            백엔드 하드코딩 가드레일로 직접 삭제가 영구 차단된 항목입니다.
          </div>
        )}
      </aside>
    );
  }
);
