import { describe, expect, it } from 'vitest';
import {
  aggregateLiveTraceSamples,
  filterMinifilters,
  summarizeBaselineDiffs,
} from './doctorLogic';
import type {
  BaselineMetricDiff,
  LiveTraceSample,
  MinifilterInfo,
} from '../types/doctor';

describe('doctorLogic pure calculations', () => {
  it('filters minifilters by query and security-only mode', () => {
    const list: MinifilterInfo[] = [
      {
        serviceName: 'WdFilter',
        displayName: 'Defender Mini-Filter',
        altitude: '328010',
        category: 'Anti-Virus / EDR',
        vendorHint: 'Microsoft',
        source: 'registry',
      },
      {
        serviceName: 'FileInfo',
        displayName: 'FileInfo Core',
        altitude: '45000',
        category: 'FS Filter',
        vendorHint: 'Third-Party / OS',
        source: 'registry',
      },
    ];
    expect(filterMinifilters(list, '', true)).toHaveLength(1);
    expect(filterMinifilters(list, '328010', false)[0].serviceName).toBe(
      'WdFilter'
    );
  });

  it('aggregates live trace samples and ranks security culprits accurately', () => {
    const samples: LiveTraceSample[] = [
      {
        timestamp: '2026-12-30T00:00:01Z',
        elapsedSec: 1,
        securityCpuPercent: 22.5,
        totalSecurityIoOps: 400,
        topProcesses: [
          {
            pid: 100,
            name: 'V3Svc.exe',
            cpuDeltaMs: 120,
            cpuPercent: 22.5,
            ioOpsDelta: 400,
            ioBytesDelta: 102400,
            workingSetBytes: 50000000,
            securityCategory: 'AV/EDR',
            vendor: 'AhnLab',
          },
          {
            pid: 200,
            name: 'node.exe',
            cpuDeltaMs: 40,
            cpuPercent: 5.0,
            ioOpsDelta: 30,
            ioBytesDelta: 4096,
            workingSetBytes: 80000000,
            securityCategory: null,
            vendor: null,
          },
        ],
      },
      {
        timestamp: '2026-12-30T00:00:02Z',
        elapsedSec: 2,
        securityCpuPercent: 30.0,
        totalSecurityIoOps: 600,
        topProcesses: [
          {
            pid: 100,
            name: 'V3Svc.exe',
            cpuDeltaMs: 180,
            cpuPercent: 30.0,
            ioOpsDelta: 600,
            ioBytesDelta: 204800,
            workingSetBytes: 52000000,
            securityCategory: 'AV/EDR',
            vendor: 'AhnLab',
          },
        ],
      },
    ];

    const summary = aggregateLiveTraceSamples(samples, false);
    expect(summary.sampleCount).toBe(2);
    expect(summary.peakSecurityCpuPercent).toBe(30.0);
    expect(summary.totalSecurityIoOps).toBe(1000);
    expect(summary.culprits[0].name).toBe('V3Svc.exe');
    expect(summary.culprits[0].totalCpuDeltaMs).toBe(300);

    const secOnly = aggregateLiveTraceSamples(samples, true);
    expect(secOnly.culprits).toHaveLength(1);
  });

  it('summarizes baseline diffs and picks worst slowdown metric', () => {
    const diffs: BaselineMetricDiff[] = [
      {
        metricKey: 'cmd_spawn_ms',
        label: 'CMD',
        currentValue: 140,
        baselineValue: 35,
        unit: 'ms',
        ratio: 4.0,
        status: 'slower',
      },
      {
        metricKey: 'workspace_code_ms',
        label: 'WS Code',
        currentValue: 360,
        baselineValue: 30,
        unit: 'ms',
        ratio: 12.0,
        status: 'slower',
      },
    ];
    const sum = summarizeBaselineDiffs(diffs);
    expect(sum.slowerCount).toBe(2);
    expect(sum.worstMetric?.metricKey).toBe('workspace_code_ms');
  });
});
