// @vitest-environment jsdom
import { act } from 'react';
import { createRoot } from 'react-dom/client';
import { describe, expect, it, vi } from 'vitest';
import { ItemRow } from './ItemVirtualList';
import type { CleanItem } from '../types/disk';

const sampleItem: CleanItem = {
  id: 'nvidia_dxcache',
  path: 'C:\\Users\\simja\\AppData\\Local\\NVIDIA\\DXCache',
  title: 'NVIDIA DirectX 셰이더 캐시 (DXCache)',
  category: 'GPU 캐시',
  tier: 'safe',
  sizeBytes: 12 * 1024 * 1024 * 1024,
  fileCount: 556,
  lastModified: '2026-12-29',
  daysSinceModified: 1,
  purpose: 'GPU shader cache',
  usedBy: ['NVIDIA'],
  impactIfDeleted: 'Safe to clean',
  recommendedAction: 'Clean',
  requiresAdmin: false,
  accessDeniedPartial: false,
  canDelete: true,
  canQuarantine: true,
  relocateEnvKey: null,
  snapshotDeltaBytes: null,
};

describe('ItemRow checkbox interaction', () => {
  it('invokes onToggle exactly once per single click without double-toggling or firing onFocus', () => {
    (globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
    const container = document.createElement('div');
    document.body.appendChild(container);
    const root = createRoot(container);

    const onToggle = vi.fn();
    const onFocus = vi.fn();

    act(() => {
      root.render(
        <ItemRow
          item={sampleItem}
          maxBytes={sampleItem.sizeBytes}
          checked={false}
          focused={false}
          onToggle={onToggle}
          onFocus={onFocus}
        />
      );
    });

    const checkbox = container.querySelector('[role="checkbox"]') as HTMLButtonElement | null;
    expect(checkbox).not.toBeNull();
    expect(checkbox?.getAttribute('aria-checked')).toBe('false');

    act(() => {
      checkbox!.click();
    });

    expect(onToggle).toHaveBeenCalledTimes(1);
    expect(onToggle).toHaveBeenCalledWith('nvidia_dxcache');
    expect(onFocus).toHaveBeenCalledTimes(0);

    act(() => {
      root.unmount();
    });
    container.remove();
  });
});
