import { useEffect, useRef, useState } from 'react';
import type { LiveTraceSample, MinifilterInfo } from '../types/doctor';
import {
  aggregateLiveTraceSamples,
  filterMinifilters,
  type LiveTraceSummary,
} from '../utils/doctorLogic';
import type {
  DoctorWorkerRequest,
  DoctorWorkerResponse,
} from '../workers/doctorWorker';

const EMPTY_SUMMARY: LiveTraceSummary = {
  sampleCount: 0,
  avgSecurityCpuPercent: 0,
  peakSecurityCpuPercent: 0,
  totalSecurityIoOps: 0,
  culprits: [],
};

export function useDoctorWorker(
  minifilters: MinifilterInfo[],
  filterQuery: string,
  filterSecurityOnly: boolean,
  liveSamples: LiveTraceSample[],
  liveSecurityOnly: boolean
) {
  const workerRef = useRef<Worker | null>(null);
  const reqIdRef = useRef(0);
  const [filteredMinifilters, setFilteredMinifilters] = useState<MinifilterInfo[]>(
    () => filterMinifilters(minifilters, filterQuery, filterSecurityOnly)
  );
  const [liveSummary, setLiveSummary] = useState<LiveTraceSummary>(EMPTY_SUMMARY);

  useEffect(() => {
    if (typeof Worker === 'undefined') {
      return;
    }
    const worker = new Worker(
      new URL('../workers/doctorWorker.ts', import.meta.url),
      { type: 'module' }
    );
    workerRef.current = worker;

    worker.onmessage = (e: MessageEvent<DoctorWorkerResponse>) => {
      if (e.data.requestId === reqIdRef.current) {
        setFilteredMinifilters(e.data.filteredMinifilters);
        setLiveSummary(e.data.liveSummary);
      }
    };

    return () => {
      worker.terminate();
      workerRef.current = null;
    };
  }, []);

  useEffect(() => {
    const nextId = ++reqIdRef.current;
    if (workerRef.current) {
      const payload: DoctorWorkerRequest = {
        requestId: nextId,
        minifilters,
        filterQuery,
        filterSecurityOnly,
        liveSamples,
        liveSecurityOnly,
      };
      workerRef.current.postMessage(payload);
    } else {
      setFilteredMinifilters(
        filterMinifilters(minifilters, filterQuery, filterSecurityOnly)
      );
      setLiveSummary(aggregateLiveTraceSamples(liveSamples, liveSecurityOnly));
    }
  }, [
    minifilters,
    filterQuery,
    filterSecurityOnly,
    liveSamples,
    liveSecurityOnly,
  ]);

  return { filteredMinifilters, liveSummary };
}
