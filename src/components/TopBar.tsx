import {
  Atom,
  Bookmark,
  Bot,
  Cloud,
  FilePlus2,
  Library,
  Search,
  Settings,
} from 'lucide-react';
import type { WorkspaceTab } from '../shared/types';
import { AppLogo } from './AppLogo';

interface TopBarProps {
  activeTab: WorkspaceTab;
  savedCount: number;
  version: string;
  onTabChange: (tab: WorkspaceTab) => void;
  onOpenAddById: () => void;
}

const NAV_ITEMS: Array<{
  id: WorkspaceTab;
  label: string;
  icon: typeof Search;
}> = [
  { id: 'search', label: 'arXiv', icon: Search },
  { id: 'inspire', label: 'INSPIRE-HEP', icon: Atom },
  { id: 'library', label: 'Library', icon: Library },
  { id: 'zotero', label: 'Zotero', icon: Bookmark },
  { id: 'cloud', label: 'Cloud Sync', icon: Cloud },
  { id: 'mcp', label: 'MCP Agent', icon: Bot },
  { id: 'settings', label: 'Settings', icon: Settings },
];

export function TopBar({
  activeTab,
  savedCount,
  version,
  onTabChange,
  onOpenAddById,
}: TopBarProps) {
  return (
    <header className="sticky top-0 z-30 border-b border-slate-200 bg-white/95 backdrop-blur-xs">
      <div className="mx-auto flex h-14 max-w-[1480px] items-center justify-between gap-3 px-4 sm:px-6">
        <div className="flex items-center gap-6 min-w-0">
          <button
            type="button"
            onClick={() => onTabChange('search')}
            className="flex items-center gap-2.5 text-left focus:outline-none"
          >
            <AppLogo className="h-7 w-7 shrink-0" />
            <div className="flex items-baseline gap-2">
              <span className="text-[15px] font-bold tracking-tight text-slate-900">
                arXivLab
              </span>
              <span className="hidden font-mono text-[11px] font-medium text-slate-400 tabular-nums sm:inline">
                v{version}
              </span>
            </div>
          </button>

          <nav aria-label="Primary workspace" className="hidden items-center gap-1 lg:flex">
            {NAV_ITEMS.map((item) => {
              const Icon = item.icon;
              const isActive = activeTab === item.id;
              return (
                <button
                  key={item.id}
                  type="button"
                  onClick={() => onTabChange(item.id)}
                  className={`inline-flex items-center gap-1.5 rounded-lg px-2.5 py-1.5 text-[13px] font-medium transition-colors ${
                    isActive
                      ? 'bg-slate-900 text-white'
                      : 'text-slate-600 hover:bg-slate-100 hover:text-slate-900'
                  }`}
                >
                  <Icon className="h-3.5 w-3.5 shrink-0" aria-hidden="true" />
                  <span>{item.label}</span>
                  {item.id === 'library' && (
                    <span
                      className={`ml-0.5 rounded px-1.5 py-0.2 font-mono text-[11px] tabular-nums ${
                        isActive ? 'bg-white/15 text-white' : 'bg-slate-100 text-slate-600'
                      }`}
                    >
                      {savedCount}
                    </span>
                  )}
                </button>
              );
            })}
          </nav>
        </div>

        <div className="flex items-center gap-2">
          <button
            type="button"
            onClick={onOpenAddById}
            className="inline-flex items-center gap-1.5 rounded-lg border border-slate-200 bg-white px-3 py-1.5 text-xs font-semibold text-slate-800 transition-colors hover:border-slate-300 hover:bg-slate-50"
          >
            <FilePlus2 className="h-3.5 w-3.5 text-blue-600" aria-hidden="true" />
            <span>Open ID</span>
          </button>
        </div>
      </div>

      {/* Responsive secondary nav for tablet/mobile */}
      <div className="flex items-center gap-1 overflow-x-auto border-t border-slate-100 px-3 py-1.5 lg:hidden">
        {NAV_ITEMS.map((item) => {
          const Icon = item.icon;
          const isActive = activeTab === item.id;
          return (
            <button
              key={item.id}
              type="button"
              onClick={() => onTabChange(item.id)}
              className={`inline-flex shrink-0 items-center gap-1.5 rounded-md px-2.5 py-1 text-xs font-medium ${
                isActive
                  ? 'bg-slate-900 text-white'
                  : 'text-slate-600 hover:bg-slate-100'
              }`}
            >
              <Icon className="h-3.5 w-3.5" aria-hidden="true" />
              <span>{item.label}</span>
              {item.id === 'library' && (
                <span className="font-mono text-[10px] tabular-nums opacity-80">
                  {savedCount}
                </span>
              )}
            </button>
          );
        })}
      </div>
    </header>
  );
}
