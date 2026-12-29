import { beforeEach, describe, expect, it } from 'vitest';
import { useCleanerStore } from './useCleanerStore';

describe('useCleanerStore selection', () => {
  beforeEach(() => {
    useCleanerStore.getState().clearSelection();
  });

  it('toggles individual items on and off independently', () => {
    const store = useCleanerStore.getState();
    store.toggleSelect('item-a');
    expect(useCleanerStore.getState().selectedIds['item-a']).toBe(true);

    store.toggleSelect('item-b');
    expect(useCleanerStore.getState().selectedIds).toEqual({
      'item-a': true,
      'item-b': true,
    });

    store.toggleSelect('item-a');
    expect(useCleanerStore.getState().selectedIds).toEqual({
      'item-b': true,
    });
  });
});
