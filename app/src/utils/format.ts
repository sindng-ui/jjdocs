import type { SafetyTier } from '../types/disk';

const KB = 1024;
const MB = 1024 * 1024;
const GB = 1024 * 1024 * 1024;

export function formatBytes(bytes: number): string {
  const abs = Math.abs(bytes);
  const sign = bytes < 0 ? '-' : '';
  if (abs >= GB) return `${sign}${(abs / GB).toFixed(2)} GB`;
  if (abs >= MB) return `${sign}${(abs / MB).toFixed(1)} MB`;
  if (abs >= KB) return `${sign}${(abs / KB).toFixed(0)} KB`;
  return `${sign}${abs} B`;
}

export function formatSignedBytes(delta: number): string {
  if (delta > 0) return `+${formatBytes(delta)}`;
  if (delta < 0) return formatBytes(delta);
  return '0 B';
}

export function formatGbNumber(bytes: number): string {
  return (bytes / GB).toFixed(1);
}

export interface TierMeta {
  label: string;
  shortLabel: string;
  badgeClass: string;
  barClass: string;
  rank: number;
}

export const TIER_META: Record<SafetyTier, TierMeta> = {
  safe: {
    label: '완전 안전',
    shortLabel: '안전',
    badgeClass: 'bg-emerald-950 text-emerald-300 border-emerald-700',
    barClass: 'bg-emerald-500',
    rank: 0,
  },
  relocate: {
    label: 'K: 이전·설정',
    shortLabel: '이전/설정',
    badgeClass: 'bg-sky-950 text-sky-300 border-sky-700',
    barClass: 'bg-sky-500',
    rank: 1,
  },
  review: {
    label: '확인 필요',
    shortLabel: '확인',
    badgeClass: 'bg-amber-950 text-amber-300 border-amber-700',
    barClass: 'bg-amber-500',
    rank: 2,
  },
  protected: {
    label: '절대 보호',
    shortLabel: '보호됨',
    badgeClass: 'bg-rose-950 text-rose-300 border-rose-700',
    barClass: 'bg-rose-500',
    rank: 3,
  },
};
