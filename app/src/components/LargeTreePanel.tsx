import React, { useMemo, useRef } from 'react';
import { useVirtualizer } from '@tanstack/react-virtual';
import { ExternalLink, Folder, ShieldAlert } from 'lucide-react';
import type { DirNode } from '../types/disk';
import { formatBytes, formatSignedBytes } from '../utils/format';
import { tauriApi } from '../utils/tauriApi';

interface LargeTreePanelProps {
  dirs: DirNode[];
}

export const LargeTreePanel: React.FC<LargeTreePanelProps> = React.memo(
  ({ dirs }) => {
    const parentRef = useRef<HTMLDivElement | null>(null);
    const maxBytes = useMemo(
      () => dirs.reduce((m, d) => Math.max(m, d.sizeBytes), 0),
      [dirs]
    );

    const virtualizer = useVirtualizer({
      count: dirs.length,
      getScrollElement: () => parentRef.current,
      estimateSize: () => 56,
      overscan: 10,
    });

    if (dirs.length === 0) {
      return (
        <div className="flex h-full items-center justify-center rounded-lg border border-borderline bg-surface p-8 text-xs text-slate-400">
          50 MB 이상 대용량 폴더가 아직 스캔되지 않았습니다.
        </div>
      );
    }

    return (
      <div
        ref={parentRef}
        className="h-full overflow-y-auto rounded-lg border border-borderline bg-surface"
      >
        <div
          style={{
            height: `${virtualizer.getTotalSize()}px`,
            width: '100%',
            position: 'relative',
          }}
        >
          {virtualizer.getVirtualItems().map((vRow) => {
            const node = dirs[vRow.index];
            const pct =
              maxBytes > 0 ? Math.max(2, Math.round((node.sizeBytes / maxBytes) * 100)) : 0;
            return (
              <div
                key={node.path}
                style={{
                  position: 'absolute',
                  top: 0,
                  left: 0,
                  width: '100%',
                  height: `${vRow.size}px`,
                  transform: `translateY(${vRow.start}px)`,
                }}
                className="flex items-center gap-3 border-b border-borderline px-4 hover:bg-canvas"
              >
                <Folder className="h-4 w-4 shrink-0 text-amber-400" />
                <div className="min-w-0 flex-1">
                  <div className="flex items-center gap-2">
                    <span className="truncate text-xs font-bold text-slate-100">
                      {node.name}
                    </span>
                    {node.accessDenied && (
                      <span className="inline-flex items-center gap-0.5 rounded border border-amber-700 bg-amber-950 px-1.5 py-0.5 text-[10px] text-amber-300">
                        <ShieldAlert className="h-3 w-3" />
                        ACL 제한
                      </span>
                    )}
                    {node.deltaBytes !== null && node.deltaBytes !== 0 && (
                      <span
                        className={`font-mono text-[10px] font-bold ${
                          node.deltaBytes > 0 ? 'text-amber-300' : 'text-emerald-300'
                        }`}
                      >
                        {formatSignedBytes(node.deltaBytes)}
                      </span>
                    )}
                  </div>
                  <div className="truncate font-mono text-[11px] text-slate-400">
                    {node.path}
                  </div>
                </div>

                <div className="w-32 shrink-0 text-right">
                  <div className="font-mono text-xs font-bold text-slate-100">
                    {formatBytes(node.sizeBytes)}
                  </div>
                  <div className="mt-1 h-1.5 w-full overflow-hidden rounded bg-canvas">
                    <div className="h-full bg-sky-500" style={{ width: `${pct}%` }} />
                  </div>
                </div>

                <button
                  type="button"
                  onClick={() => void tauriApi.openInExplorer(node.path)}
                  title="탐색기에서 열기"
                  className="rounded border border-borderline bg-elevated p-1.5 text-slate-300 hover:border-slate-500 hover:text-white"
                >
                  <ExternalLink className="h-3.5 w-3.5" />
                </button>
              </div>
            );
          })}
        </div>
      </div>
    );
  }
);
