import { describe, expect, it } from 'vitest';
import {
  TOOL_REGISTRY,
  getActiveTools,
  isActiveToolId,
} from './toolRegistry';

describe('toolRegistry extensibility', () => {
  it('registers cleaner, ai-doctor as active and reserves a coming_soon slot', () => {
    const active = getActiveTools();
    expect(active.map((t) => t.id)).toEqual(['cleaner', 'ai-doctor']);
    expect(TOOL_REGISTRY.some((t) => t.status === 'coming_soon')).toBe(true);
    expect(isActiveToolId('cleaner')).toBe(true);
    expect(isActiveToolId('ai-doctor')).toBe(true);
    expect(isActiveToolId('slot-future')).toBe(false);
  });
});
