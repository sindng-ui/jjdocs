import type {
  BaselineMetricDiff,
  LiveTraceSample,
  MinifilterInfo,
} from '../types/doctor';

export interface AggregatedCulprit {
  pid: number;
  name: string;
  securityCategory: string | null;
  vendor: string | null;
  sampleHits: number;
  totalCpuDeltaMs: number;
  peakCpuPercent: number;
  totalIoOps: number;
  totalIoBytes: number;
  latestWorkingSetBytes: number;
}

export interface LiveTraceSummary {
  sampleCount: number;
  avgSecurityCpuPercent: number;
  peakSecurityCpuPercent: number;
  totalSecurityIoOps: number;
  culprits: AggregatedCulprit[];
}

export function filterMinifilters(
  filters: MinifilterInfo[],
  query: string,
  securityOnly: boolean
): MinifilterInfo[] {
  const q = query.trim().toLowerCase();
  return filters.filter((f) => {
    if (securityOnly && f.category === 'FS Filter') return false;
    if (!q) return true;
    return (
      f.serviceName.toLowerCase().includes(q) ||
      f.displayName.toLowerCase().includes(q) ||
      f.category.toLowerCase().includes(q) ||
      f.vendorHint.toLowerCase().includes(q) ||
      f.altitude.toLowerCase().includes(q)
    );
  });
}

export function aggregateLiveTraceSamples(
  samples: LiveTraceSample[],
  securityOnly: boolean
): LiveTraceSummary {
  if (samples.length === 0) {
    return {
      sampleCount: 0,
      avgSecurityCpuPercent: 0,
      peakSecurityCpuPercent: 0,
      totalSecurityIoOps: 0,
      culprits: [],
    };
  }

  let sumSecCpu = 0;
  let peakSecCpu = 0;
  let totalSecIo = 0;
  const map = new Map<string, AggregatedCulprit>();

  for (const s of samples) {
    sumSecCpu += s.securityCpuPercent;
    if (s.securityCpuPercent > peakSecCpu) peakSecCpu = s.securityCpuPercent;
    totalSecIo += s.totalSecurityIoOps;

    for (const p of s.topProcesses) {
      if (securityOnly && !p.securityCategory) continue;
      const key = `${p.name.toLowerCase()}#${p.pid}`;
      const existing = map.get(key);
      if (existing) {
        existing.sampleHits += 1;
        existing.totalCpuDeltaMs += p.cpuDeltaMs;
        if (p.cpuPercent > existing.peakCpuPercent) {
          existing.peakCpuPercent = p.cpuPercent;
        }
        existing.totalIoOps += p.ioOpsDelta;
        existing.totalIoBytes += p.ioBytesDelta;
        existing.latestWorkingSetBytes = p.workingSetBytes;
      } else {
        map.set(key, {
          pid: p.pid,
          name: p.name,
          securityCategory: p.securityCategory,
          vendor: p.vendor,
          sampleHits: 1,
          totalCpuDeltaMs: p.cpuDeltaMs,
          peakCpuPercent: p.cpuPercent,
          totalIoOps: p.ioOpsDelta,
          totalIoBytes: p.ioBytesDelta,
          latestWorkingSetBytes: p.workingSetBytes,
        });
      }
    }
  }

  const culprits = Array.from(map.values()).sort((a, b) => {
    const scoreA =
      a.totalCpuDeltaMs * 10 +
      a.totalIoOps * 0.25 +
      (a.securityCategory ? 200 : 0);
    const scoreB =
      b.totalCpuDeltaMs * 10 +
      b.totalIoOps * 0.25 +
      (b.securityCategory ? 200 : 0);
    return scoreB - scoreA;
  });

  return {
    sampleCount: samples.length,
    avgSecurityCpuPercent: Math.round((sumSecCpu / samples.length) * 10) / 10,
    peakSecurityCpuPercent: Math.round(peakSecCpu * 10) / 10,
    totalSecurityIoOps: totalSecIo,
    culprits,
  };
}

export function summarizeBaselineDiffs(diffs: BaselineMetricDiff[]): {
  slowerCount: number;
  worstMetric: BaselineMetricDiff | null;
} {
  const slower = diffs.filter((d) => d.status === 'slower');
  let worst: BaselineMetricDiff | null = null;
  for (const d of diffs) {
    if (!worst || d.ratio > worst.ratio) {
      worst = d;
    }
  }
  return {
    slowerCount: slower.length,
    worstMetric: worst,
  };
}
