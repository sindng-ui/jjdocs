import { describe, expect, it } from 'vitest';
import { formatBytes, formatSignedBytes } from './format';
import { filterAndSortItems } from './filterLogic';
import type { CleanItem } from '../types/disk';

const makeItem = (overrides: Partial<CleanItem>): CleanItem => ({
  id: 'id-1',
  path: 'C:\\AMD',
  title: 'AMD Installer Cache',
  category: '드라이버 캐시',
  tier: 'safe',
  sizeBytes: 1024 * 1024 * 1024,
  fileCount: 100,
  lastModified: '2024-08-11',
  daysSinceModified: 500,
  purpose: 'test',
  usedBy: [],
  impactIfDeleted: 'none',
  recommendedAction: 'delete',
  requiresAdmin: true,
  accessDeniedPartial: false,
  canDelete: true,
  canQuarantine: true,
  relocateEnvKey: null,
  snapshotDeltaBytes: null,
  ...overrides,
});

describe('format utilities', () => {
  it('formats bytes cleanly across units', () => {
    expect(formatBytes(512)).toBe('512 B');
    expect(formatBytes(2048)).toBe('2 KB');
    expect(formatBytes(5 * 1024 * 1024)).toBe('5.0 MB');
    expect(formatBytes(3.4 * 1024 * 1024 * 1024)).toBe('3.40 GB');
    expect(formatSignedBytes(1024 * 1024)).toBe('+1.0 MB');
    expect(formatSignedBytes(-1024 * 1024)).toBe('-1.0 MB');
  });
});

describe('filterAndSortItems', () => {
  const sample: CleanItem[] = [
    makeItem({ id: 'a', path: 'C:\\Users\\simja\\AppData\\Roaming\\Python\\Python310', tier: 'review', sizeBytes: 5_000, daysSinceModified: 10, title: 'Python310' }),
    makeItem({ id: 'b', path: 'C:\\Users\\simja\\AppData\\Local\\NVIDIA\\DXCache', tier: 'safe', sizeBytes: 12_000, daysSinceModified: 2, title: 'DXCache' }),
    makeItem({ id: 'c', path: 'C:\\AMD', tier: 'safe', sizeBytes: 3_000, daysSinceModified: 800, title: 'AMD Cache' }),
  ];

  it('filters by tier and query', () => {
    const res = filterAndSortItems(sample, 'safe', 'amd', 'size_desc');
    expect(res.map((r) => r.id)).toEqual(['c']);
  });

  it('sorts by size_desc, safety_asc, and oldest_first', () => {
    expect(filterAndSortItems(sample, 'all', '', 'size_desc').map((r) => r.id)).toEqual([
      'b',
      'a',
      'c',
    ]);
    expect(filterAndSortItems(sample, 'all', '', 'safety_asc').map((r) => r.id)).toEqual([
      'b',
      'c',
      'a',
    ]);
    expect(filterAndSortItems(sample, 'all', '', 'oldest_first').map((r) => r.id)).toEqual([
      'c',
      'a',
      'b',
    ]);
  });
});
