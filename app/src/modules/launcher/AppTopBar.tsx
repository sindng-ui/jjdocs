import React from 'react';
import {
  Activity,
  HardDrive,
  Home,
  Lock,
  ShieldAlert,
  ShieldCheck,
} from 'lucide-react';
import { getActiveTools, isActiveToolId } from '../../registry/toolRegistry';
import { useNavStore } from '../../store/useNavStore';
import { useCleanerStore } from '../../store/useCleanerStore';

export const AppTopBar: React.FC = React.memo(() => {
  const activeView = useNavStore((s) => s.activeView);
  const setActiveView = useNavStore((s) => s.setActiveView);
  const systemStatus = useCleanerStore((s) => s.systemStatus);
  const activeTools = getActiveTools();
  const isElevated = systemStatus?.isElevated ?? false;

  return (
    <nav
      aria-label="Global module switcher"
      className="flex flex-wrap items-center justify-between gap-2 border-b border-borderline bg-canvas px-4 py-2"
    >
      <div className="flex flex-wrap items-center gap-1.5">
        <button
          type="button"
          onClick={() => setActiveView('launcher')}
          className={`inline-flex items-center gap-1.5 rounded-md border px-2.5 py-1 text-xs font-semibold transition-colors ${
            activeView === 'launcher'
              ? 'border-sky-600 bg-sky-950 text-sky-200'
              : 'border-borderline bg-surface text-slate-300 hover:border-slate-500 hover:text-slate-100'
          }`}
        >
          <Home className="h-3.5 w-3.5" />
          런처 홈
        </button>

        <span className="mx-1 text-slate-600">/</span>

        {activeTools.map((tool) => {
          const isCurrent = activeView === tool.id;
          const Icon = tool.id === 'cleaner' ? HardDrive : Activity;
          const activeClass =
            tool.accent === 'emerald'
              ? 'border-emerald-600 bg-emerald-950 text-emerald-200'
              : 'border-sky-600 bg-sky-950 text-sky-200';
          return (
            <button
              key={tool.id}
              type="button"
              onClick={() => {
                if (isActiveToolId(tool.id)) {
                  setActiveView(tool.id);
                }
              }}
              className={`inline-flex items-center gap-1.5 rounded-md border px-2.5 py-1 text-xs font-semibold transition-colors ${
                isCurrent
                  ? activeClass
                  : 'border-borderline bg-surface text-slate-300 hover:border-slate-500 hover:text-slate-100'
              }`}
            >
              <Icon className="h-3.5 w-3.5" />
              {tool.shortTitle}
            </button>
          );
        })}
      </div>

      <div className="flex items-center gap-2 text-[11px]">
        <span className="inline-flex items-center gap-1 rounded border border-emerald-800 bg-emerald-950 px-2 py-0.5 font-medium text-emerald-300">
          <Lock className="h-3 w-3" />
          사내 보안 규정 준수 (Zero-Bypass)
        </span>
        {isElevated ? (
          <span className="inline-flex items-center gap-1 rounded border border-emerald-700 bg-emerald-950 px-2 py-0.5 font-semibold text-emerald-300">
            <ShieldCheck className="h-3 w-3" />
            관리자 권한
          </span>
        ) : (
          <span className="inline-flex items-center gap-1 rounded border border-amber-700 bg-amber-950 px-2 py-0.5 font-semibold text-amber-300">
            <ShieldAlert className="h-3 w-3" />
            표준 권한
          </span>
        )}
      </div>
    </nav>
  );
});
