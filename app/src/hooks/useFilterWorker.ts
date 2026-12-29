import { useEffect, useRef, useState } from 'react';
import type { CleanItem, DirNode, SafetyTier, SortMode } from '../types/disk';
import type {
  FilterWorkerRequest,
  FilterWorkerResponse,
} from '../workers/filterWorker';
import { filterAndSortItems, filterLargeDirs } from '../utils/filterLogic';

export function useFilterWorker(
  items: CleanItem[],
  largeDirs: DirNode[],
  tier: SafetyTier | 'all',
  query: string,
  sortBy: SortMode
) {
  const workerRef = useRef<Worker | null>(null);
  const reqIdRef = useRef(0);
  const [filteredItems, setFilteredItems] = useState<CleanItem[]>([]);
  const [filteredDirs, setFilteredDirs] = useState<DirNode[]>([]);

  useEffect(() => {
    if (typeof Worker === 'undefined') return;
    const w = new Worker(new URL('../workers/filterWorker.ts', import.meta.url), {
      type: 'module',
    });
    w.onmessage = (event: MessageEvent<FilterWorkerResponse>) => {
      if (event.data.requestId === reqIdRef.current) {
        setFilteredItems(event.data.filteredItems);
        setFilteredDirs(event.data.filteredDirs);
      }
    };
    workerRef.current = w;
    return () => {
      w.terminate();
      workerRef.current = null;
    };
  }, []);

  useEffect(() => {
    reqIdRef.current += 1;
    const requestId = reqIdRef.current;
    if (workerRef.current) {
      const payload: FilterWorkerRequest = {
        requestId,
        items,
        largeDirs,
        tier,
        query,
        sortBy,
      };
      workerRef.current.postMessage(payload);
    } else {
      setFilteredItems(filterAndSortItems(items, tier, query, sortBy));
      setFilteredDirs(filterLargeDirs(largeDirs, query));
    }
  }, [items, largeDirs, tier, query, sortBy]);

  return { filteredItems, filteredDirs };
}
