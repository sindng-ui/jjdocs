import type { CleanItem, DirNode, SafetyTier, SortMode } from '../types/disk';
import { TIER_META } from './format';

export function filterAndSortItems(
  items: CleanItem[],
  tier: SafetyTier | 'all',
  query: string,
  sortBy: SortMode
): CleanItem[] {
  const q = query.trim().toLowerCase();

  const filtered = items.filter((item) => {
    if (tier !== 'all' && item.tier !== tier) {
      return false;
    }
    if (!q) return true;
    return (
      item.title.toLowerCase().includes(q) ||
      item.path.toLowerCase().includes(q) ||
      item.category.toLowerCase().includes(q) ||
      item.purpose.toLowerCase().includes(q) ||
      item.usedBy.some((u) => u.toLowerCase().includes(q))
    );
  });

  const sorted = [...filtered];
  sorted.sort((a, b) => {
    if (sortBy === 'size_desc') {
      return b.sizeBytes - a.sizeBytes;
    }
    if (sortBy === 'safety_asc') {
      const rankDiff = TIER_META[a.tier].rank - TIER_META[b.tier].rank;
      return rankDiff !== 0 ? rankDiff : b.sizeBytes - a.sizeBytes;
    }
    // oldest_first
    const ageDiff = b.daysSinceModified - a.daysSinceModified;
    return ageDiff !== 0 ? ageDiff : b.sizeBytes - a.sizeBytes;
  });

  return sorted;
}

export function filterLargeDirs(dirs: DirNode[], query: string): DirNode[] {
  const q = query.trim().toLowerCase();
  if (!q) return dirs;
  return dirs.filter(
    (d) => d.name.toLowerCase().includes(q) || d.path.toLowerCase().includes(q)
  );
}
