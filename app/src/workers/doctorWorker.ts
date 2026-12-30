import type { LiveTraceSample, MinifilterInfo } from '../types/doctor';
import {
  aggregateLiveTraceSamples,
  filterMinifilters,
  type LiveTraceSummary,
} from '../utils/doctorLogic';

export interface DoctorWorkerRequest {
  requestId: number;
  minifilters: MinifilterInfo[];
  filterQuery: string;
  filterSecurityOnly: boolean;
  liveSamples: LiveTraceSample[];
  liveSecurityOnly: boolean;
}

export interface DoctorWorkerResponse {
  requestId: number;
  filteredMinifilters: MinifilterInfo[];
  liveSummary: LiveTraceSummary;
}

self.onmessage = (e: MessageEvent<DoctorWorkerRequest>) => {
  const {
    requestId,
    minifilters,
    filterQuery,
    filterSecurityOnly,
    liveSamples,
    liveSecurityOnly,
  } = e.data;

  const filteredMinifilters = filterMinifilters(
    minifilters,
    filterQuery,
    filterSecurityOnly
  );
  const liveSummary = aggregateLiveTraceSamples(liveSamples, liveSecurityOnly);

  const response: DoctorWorkerResponse = {
    requestId,
    filteredMinifilters,
    liveSummary,
  };
  self.postMessage(response);
};
