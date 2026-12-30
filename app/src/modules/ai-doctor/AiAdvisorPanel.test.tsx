// @vitest-environment jsdom
import React from 'react';
import { createRoot } from 'react-dom/client';
import { act } from 'react';
import { describe, expect, it, vi } from 'vitest';
import { AiAdvisorPanel } from './AiAdvisorPanel';
import {
  DEFAULT_SANITIZE_OPTIONS,
  useAiDoctorStore,
} from '../../store/useAiDoctorStore';

vi.mock('../../utils/doctorApi', () => ({
  doctorApi: {
    previewSanitizedPrompt: vi.fn().mockResolvedValue({
      promptMarkdown: '# Masked Report',
      redactionCount: 3,
      redactionSummary: ['Windows 사용자명 1건 마스킹'],
      estimatedChars: 15,
    }),
    askAiCliAdvisor: vi.fn().mockResolvedValue('ok'),
    cancelAiCliAdvisor: vi.fn().mockResolvedValue(undefined),
  },
}));

describe('AiAdvisorPanel security & single-handler checkbox regression', () => {
  it('defaults all PII redaction checkboxes to ON and toggles cleanly on single click', async () => {
    (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT =
      true;
    useAiDoctorStore.setState({
      report: null,
      detectedClis: [],
      sanitizeOptions: { ...DEFAULT_SANITIZE_OPTIONS },
    });

    const container = document.createElement('div');
    document.body.appendChild(container);
    const root = createRoot(container);

    await act(async () => {
      root.render(React.createElement(AiAdvisorPanel));
    });

    const checkboxes = container.querySelectorAll('button[role="checkbox"]');
    expect(checkboxes.length).toBe(5);
    checkboxes.forEach((cb) => {
      expect(cb.getAttribute('aria-checked')).toBe('true');
    });

    // Single click must toggle cleanly from true -> false (no double-toggle bug)
    await act(async () => {
      (checkboxes[0] as HTMLButtonElement).click();
    });
    expect(checkboxes[0].getAttribute('aria-checked')).toBe('false');
    expect(useAiDoctorStore.getState().sanitizeOptions.redactUsername).toBe(false);

    // Second click must toggle back false -> true
    await act(async () => {
      (checkboxes[0] as HTMLButtonElement).click();
    });
    expect(checkboxes[0].getAttribute('aria-checked')).toBe('true');

    await act(async () => {
      root.unmount();
    });
    container.remove();
  });
});
