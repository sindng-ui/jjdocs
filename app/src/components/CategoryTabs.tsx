import React, { useMemo } from 'react';
import {
  Archive,
  CheckSquare,
  FolderTree,
  Search,
  ShieldCheck,
  Trash2,
} from 'lucide-react';
import { useCleanerStore } from '../store/useCleanerStore';
import type { ActiveTab, CleanItem, SortMode } from '../types/disk';
import { formatBytes } from '../utils/format';

interface CategoryTabsProps {
  visibleItems: CleanItem[];
}

export const CategoryTabs: React.FC<CategoryTabsProps> = React.memo(
  ({ visibleItems }) => {
    const activeTab = useCleanerStore((s) => s.activeTab);
    const setActiveTab = useCleanerStore((s) => s.setActiveTab);
    const sortBy = useCleanerStore((s) => s.sortBy);
    const setSortBy = useCleanerStore((s) => s.setSortBy);
    const searchQuery = useCleanerStore((s) => s.searchQuery);
    const setSearchQuery = useCleanerStore((s) => s.setSearchQuery);
    const scanResult = useCleanerStore((s) => s.scanResult);
    const selectedIds = useCleanerStore((s) => s.selectedIds);
    const selectAllByItems = useCleanerStore((s) => s.selectAllByItems);
    const clearSelection = useCleanerStore((s) => s.clearSelection);
    const setConfirmOpen = useCleanerStore((s) => s.setConfirmOpen);
    const quarantineList = useCleanerStore((s) => s.quarantineList);

    const counts = useMemo(() => {
      const items = scanResult?.items ?? [];
      return {
        safe: items.filter((i) => i.tier === 'safe'),
        review: items.filter((i) => i.tier === 'review'),
        relocate: items.filter((i) => i.tier === 'relocate'),
        protected: items.filter((i) => i.tier === 'protected'),
      };
    }, [scanResult]);

    const selectedCount = Object.keys(selectedIds).length;
    const sumBytes = (list: CleanItem[]) =>
      list.reduce((acc, i) => acc + i.sizeBytes, 0);

    const tabs: { id: ActiveTab; label: string; meta: string; accent: string }[] = [
      {
        id: 'safe',
        label: '🟢 완전 안전',
        meta: `${counts.safe.length} (${formatBytes(sumBytes(counts.safe))})`,
        accent: 'border-emerald-500 text-emerald-300 bg-emerald-950',
      },
      {
        id: 'review',
        label: '🟡 확인 필요',
        meta: `${counts.review.length} (${formatBytes(sumBytes(counts.review))})`,
        accent: 'border-amber-500 text-amber-300 bg-amber-950',
      },
      {
        id: 'relocate',
        label: '🔵 K: 이전·설정',
        meta: `${counts.relocate.length} (${formatBytes(sumBytes(counts.relocate))})`,
        accent: 'border-sky-500 text-sky-300 bg-sky-950',
      },
      {
        id: 'protected',
        label: '🔴 절대 보호',
        meta: `${counts.protected.length}`,
        accent: 'border-rose-500 text-rose-300 bg-rose-950',
      },
      {
        id: 'tree',
        label: '대용량 트리',
        meta: `${scanResult?.largeDirs.length ?? 0}`,
        accent: 'border-slate-400 text-slate-100 bg-elevated',
      },
      {
        id: 'quarantine',
        label: 'K: 격리함',
        meta: `${quarantineList.length}`,
        accent: 'border-indigo-400 text-indigo-200 bg-indigo-950',
      },
    ];

    const selectableVisible = useMemo(
      () => visibleItems.filter((i) => i.canQuarantine || i.canDelete),
      [visibleItems]
    );

    return (
      <div className="flex flex-col gap-2.5 rounded-lg border border-borderline bg-surface p-3">
        <div className="flex flex-wrap items-center gap-1.5">
          {tabs.map((t) => {
            const active = activeTab === t.id;
            return (
              <button
                key={t.id}
                type="button"
                onClick={() => setActiveTab(t.id)}
                className={`inline-flex items-center gap-1.5 rounded-md border px-3 py-1.5 text-xs font-semibold transition-colors ${
                  active
                    ? t.accent
                    : 'border-borderline bg-canvas text-slate-400 hover:border-slate-600 hover:text-slate-200'
                }`}
              >
                {t.id === 'tree' && <FolderTree className="h-3.5 w-3.5" />}
                {t.id === 'quarantine' && <Archive className="h-3.5 w-3.5" />}
                <span>{t.label}</span>
                <span className="font-mono text-[11px] opacity-85">{t.meta}</span>
              </button>
            );
          })}
        </div>

        <div className="flex flex-wrap items-center justify-between gap-2">
          <div className="flex flex-1 flex-wrap items-center gap-2">
            <div className="relative min-w-[220px] flex-1 max-w-sm">
              <Search className="pointer-events-none absolute left-2.5 top-2 h-3.5 w-3.5 text-slate-500" />
              <input
                type="text"
                value={searchQuery}
                onChange={(e) => setSearchQuery(e.target.value)}
                placeholder="폴더명, 경로, 용도, 프로젝트 검색..."
                className="w-full rounded-md border border-borderline bg-canvas py-1.5 pl-8 pr-3 text-xs text-slate-100 placeholder:text-slate-500 focus:border-sky-500 focus:outline-none"
              />
            </div>

            {activeTab !== 'tree' && activeTab !== 'quarantine' && (
              <select
                value={sortBy}
                onChange={(e) => setSortBy(e.target.value as SortMode)}
                className="rounded-md border border-borderline bg-canvas px-2.5 py-1.5 text-xs text-slate-200 focus:border-sky-500 focus:outline-none"
              >
                <option value="size_desc">정렬: 큰 용량순</option>
                <option value="safety_asc">정렬: 안전한순</option>
                <option value="oldest_first">정렬: 오래 미사용순</option>
              </select>
            )}

            {selectableVisible.length > 0 &&
              activeTab !== 'tree' &&
              activeTab !== 'quarantine' && (
                <button
                  type="button"
                  onClick={() => selectAllByItems(selectableVisible, true)}
                  className="inline-flex items-center gap-1 rounded-md border border-borderline bg-elevated px-2.5 py-1.5 text-xs text-slate-200 hover:border-emerald-600"
                >
                  <CheckSquare className="h-3.5 w-3.5 text-emerald-400" />
                  현재 탭 전체 선택 ({selectableVisible.length})
                </button>
              )}

            {selectedCount > 0 && (
              <button
                type="button"
                onClick={clearSelection}
                className="text-xs text-slate-400 underline hover:text-slate-200"
              >
                선택 해제
              </button>
            )}
          </div>

          <button
            type="button"
            disabled={selectedCount === 0}
            onClick={() => setConfirmOpen(true)}
            className={`inline-flex items-center gap-1.5 rounded-md border px-4 py-1.5 text-xs font-bold ${
              selectedCount > 0
                ? 'border-emerald-500 bg-emerald-600 text-slate-950 hover:bg-emerald-500'
                : 'cursor-not-allowed border-borderline bg-canvas text-slate-600'
            }`}
          >
            {selectedCount > 0 ? (
              <ShieldCheck className="h-3.5 w-3.5" />
            ) : (
              <Trash2 className="h-3.5 w-3.5" />
            )}
            선택 항목 안전 정리 ({selectedCount}개)
          </button>
        </div>
      </div>
    );
  }
);
