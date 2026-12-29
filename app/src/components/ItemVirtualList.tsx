import React, { useMemo, useRef } from 'react';
import { useVirtualizer } from '@tanstack/react-virtual';
import { Check, Lock, ShieldAlert } from 'lucide-react';
import type { CleanItem } from '../types/disk';
import { useCleanerStore } from '../store/useCleanerStore';
import { formatBytes, formatSignedBytes, TIER_META } from '../utils/format';

interface ItemRowProps {
  item: CleanItem;
  maxBytes: number;
  checked: boolean;
  focused: boolean;
  onToggle: (id: string) => void;
  onFocus: (id: string) => void;
}

export const ItemRow: React.FC<ItemRowProps> = React.memo(
  ({ item, maxBytes, checked, focused, onToggle, onFocus }) => {
    const meta = TIER_META[item.tier];
    const selectable = item.canQuarantine || item.canDelete;
    const pct = maxBytes > 0 ? Math.max(2, Math.round((item.sizeBytes / maxBytes) * 100)) : 0;

    return (
      <div
        onClick={() => onFocus(item.id)}
        className={`flex h-full cursor-pointer items-center gap-3 border-b border-borderline px-3 py-2 transition-colors ${
          focused ? 'bg-elevated' : 'bg-surface hover:bg-canvas'
        }`}
      >
        <div className="flex h-6 w-6 shrink-0 items-center justify-center">
          {selectable ? (
            <button
              type="button"
              role="checkbox"
              aria-checked={checked}
              aria-label={`${item.title} 선택`}
              onClick={(e) => {
                e.stopPropagation();
                onToggle(item.id);
              }}
              className={`flex h-4 w-4 cursor-pointer items-center justify-center rounded border transition-colors ${
                checked
                  ? 'border-emerald-400 bg-emerald-500 text-slate-950'
                  : 'border-slate-500 bg-canvas text-transparent hover:border-emerald-400'
              }`}
            >
              <Check className="h-3 w-3 stroke-[3]" />
            </button>
          ) : (
            <Lock className="h-4 w-4 text-rose-400" />
          )}
        </div>

        <div className="min-w-0 flex-1">
          <div className="flex flex-wrap items-center gap-1.5">
            <span
              className={`rounded border px-1.5 py-0.5 text-[10px] font-bold ${meta.badgeClass}`}
            >
              {meta.shortLabel}
            </span>
            <span className="truncate text-xs font-bold text-slate-100">
              {item.title}
            </span>
            {item.accessDeniedPartial && (
              <span className="inline-flex items-center gap-0.5 rounded border border-amber-700 bg-amber-950 px-1.5 py-0.5 text-[10px] text-amber-300">
                <ShieldAlert className="h-3 w-3" />
                ACL 일부 가려짐
              </span>
            )}
            {item.relocateEnvKey && (
              <span className="rounded border border-sky-800 bg-sky-950 px-1.5 py-0.5 font-mono text-[10px] text-sky-300">
                {item.relocateEnvKey}
              </span>
            )}
          </div>
          <div className="mt-0.5 truncate font-mono text-[11px] text-slate-400">
            {item.path}
          </div>
          <div className="mt-1 flex items-center gap-2 text-[11px] text-slate-400">
            <span className="truncate">{item.recommendedAction}</span>
            {item.snapshotDeltaBytes !== null && item.snapshotDeltaBytes !== 0 && (
              <span
                className={`shrink-0 font-mono text-[10px] font-bold ${
                  item.snapshotDeltaBytes > 0 ? 'text-amber-300' : 'text-emerald-300'
                }`}
              >
                ({formatSignedBytes(item.snapshotDeltaBytes)})
              </span>
            )}
          </div>
        </div>

        <div className="w-28 shrink-0 text-right">
          <div className="font-mono text-xs font-bold text-slate-100">
            {formatBytes(item.sizeBytes)}
          </div>
          <div className="mt-1 h-1.5 w-full overflow-hidden rounded bg-canvas">
            <div className={`h-full ${meta.barClass}`} style={{ width: `${pct}%` }} />
          </div>
          <div className="mt-0.5 text-[10px] text-slate-500">
            {item.lastModified} · {item.fileCount.toLocaleString()}개
          </div>
        </div>
      </div>
    );
  }
);

interface ItemVirtualListProps {
  items: CleanItem[];
}

export const ItemVirtualList: React.FC<ItemVirtualListProps> = React.memo(
  ({ items }) => {
    const parentRef = useRef<HTMLDivElement | null>(null);
    const selectedIds = useCleanerStore((s) => s.selectedIds);
    const focusedItemId = useCleanerStore((s) => s.focusedItemId);
    const toggleSelect = useCleanerStore((s) => s.toggleSelect);
    const setFocusedItemId = useCleanerStore((s) => s.setFocusedItemId);

    const maxBytes = useMemo(
      () => items.reduce((m, i) => Math.max(m, i.sizeBytes), 0),
      [items]
    );

    const virtualizer = useVirtualizer({
      count: items.length,
      getScrollElement: () => parentRef.current,
      estimateSize: () => 84,
      overscan: 8,
    });

    if (items.length === 0) {
      return (
        <div className="flex h-full items-center justify-center rounded-lg border border-borderline bg-surface p-8 text-xs text-slate-400">
          표시할 항목이 없습니다. 상단 [전체 안전 스캔 시작]을 누르거나 검색어를 확인해 주세요.
        </div>
      );
    }

    return (
      <div
        ref={parentRef}
        className="h-full overflow-y-auto rounded-lg border border-borderline bg-surface"
      >
        <div
          style={{
            height: `${virtualizer.getTotalSize()}px`,
            width: '100%',
            position: 'relative',
          }}
        >
          {virtualizer.getVirtualItems().map((vRow) => {
            const item = items[vRow.index];
            return (
              <div
                key={item.id}
                style={{
                  position: 'absolute',
                  top: 0,
                  left: 0,
                  width: '100%',
                  height: `${vRow.size}px`,
                  transform: `translateY(${vRow.start}px)`,
                }}
              >
                <ItemRow
                  item={item}
                  maxBytes={maxBytes}
                  checked={!!selectedIds[item.id]}
                  focused={focusedItemId === item.id}
                  onToggle={toggleSelect}
                  onFocus={setFocusedItemId}
                />
              </div>
            );
          })}
        </div>
      </div>
    );
  }
);
