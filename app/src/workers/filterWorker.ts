import type { CleanItem, DirNode, SafetyTier, SortMode } from '../types/disk';
import { filterAndSortItems, filterLargeDirs } from '../utils/filterLogic';

export interface FilterWorkerRequest {
  requestId: number;
  items: CleanItem[];
  largeDirs: DirNode[];
  tier: SafetyTier | 'all';
  query: string;
  sortBy: SortMode;
}

export interface FilterWorkerResponse {
  requestId: number;
  filteredItems: CleanItem[];
  filteredDirs: DirNode[];
}

self.onmessage = (event: MessageEvent<FilterWorkerRequest>) => {
  const { requestId, items, largeDirs, tier, query, sortBy } = event.data;
  const filteredItems = filterAndSortItems(items, tier, query, sortBy);
  const filteredDirs = filterLargeDirs(largeDirs, query);

  const response: FilterWorkerResponse = {
    requestId,
    filteredItems,
    filteredDirs,
  };
  self.postMessage(response);
};
