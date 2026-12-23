import { Atom, ExternalLink, GraduationCap, Loader2, Search, X } from 'lucide-react';
import { openExternalUrl } from '../client/api';
import type { AuthorResolution } from '../shared/types';

interface AuthorProfileBannerProps {
  authorName: string;
  resolution: AuthorResolution | null;
  loading: boolean;
  onDismiss: () => void;
  onOpenPaperId?: (id: string) => void;
}

export function AuthorProfileBanner({
  authorName,
  resolution,
  loading,
  onDismiss,
  onOpenPaperId,
}: AuthorProfileBannerProps) {
  return (
    <div className="mb-4 rounded-xl border border-slate-200 bg-white p-3.5">
      <div className="flex flex-wrap items-start justify-between gap-2">
        <div>
          <div className="flex items-center gap-2">
            <span className="text-[11px] font-semibold tracking-wide text-blue-700 uppercase">
              Author Profile Resolution
            </span>
            {loading && <Loader2 className="h-3.5 w-3.5 animate-spin text-blue-600" />}
          </div>
          <h3 className="mt-0.5 text-sm font-semibold text-slate-900">{authorName}</h3>
          {resolution?.inspireAffiliation && (
            <p className="text-xs text-slate-600">{resolution.inspireAffiliation}</p>
          )}
        </div>
        <button
          type="button"
          onClick={onDismiss}
          aria-label="Close author banner"
          className="rounded-md p-1 text-slate-400 hover:bg-slate-100 hover:text-slate-700"
        >
          <X className="h-4 w-4" aria-hidden="true" />
        </button>
      </div>

      {resolution && (
        <div className="mt-2.5 space-y-2 border-t border-slate-100 pt-2.5">
          <div className="flex flex-wrap items-center gap-2 text-xs">
            <span className="font-mono text-slate-600 tabular-nums">
              {resolution.arxivPaperCount} arXiv record(s)
            </span>
            {resolution.inspireOrcid && (
              <span className="font-mono text-slate-500">ORCID: {resolution.inspireOrcid}</span>
            )}
            {resolution.inspireCategories?.length ? (
              <span className="text-slate-500">
                Areas: {resolution.inspireCategories.join(' · ')}
              </span>
            ) : null}
          </div>

          <div className="flex flex-wrap items-center gap-2">
            <button
              type="button"
              onClick={() => void openExternalUrl(resolution.arxivUrl)}
              className="inline-flex items-center gap-1 rounded-md border border-slate-200 bg-slate-50 px-2.5 py-1 text-xs font-medium text-slate-700 hover:bg-slate-100"
            >
              <Search className="h-3 w-3 text-blue-600" aria-hidden="true" />
              <span>arXiv Author Search</span>
              <ExternalLink className="h-3 w-3 text-slate-400" aria-hidden="true" />
            </button>
            {resolution.inspireUrl && (
              <button
                type="button"
                onClick={() => void openExternalUrl(resolution.inspireUrl!)}
                className="inline-flex items-center gap-1 rounded-md border border-blue-200 bg-blue-50 px-2.5 py-1 text-xs font-medium text-blue-800 hover:bg-blue-100"
              >
                <Atom className="h-3 w-3" aria-hidden="true" />
                <span>INSPIRE Author #{resolution.inspireRecid}</span>
                <ExternalLink className="h-3 w-3" aria-hidden="true" />
              </button>
            )}
            <button
              type="button"
              onClick={() => void openExternalUrl(resolution.googleScholarUrl)}
              className="inline-flex items-center gap-1 rounded-md border border-slate-200 bg-slate-50 px-2.5 py-1 text-xs font-medium text-slate-700 hover:bg-slate-100"
            >
              <GraduationCap className="h-3 w-3 text-slate-600" aria-hidden="true" />
              <span>Google Scholar</span>
              <ExternalLink className="h-3 w-3 text-slate-400" aria-hidden="true" />
            </button>
          </div>

          {resolution.arxivSamplePapers.length > 0 && onOpenPaperId && (
            <div className="flex flex-wrap items-center gap-1.5 pt-1">
              <span className="text-[11px] text-slate-400">Recent:</span>
              {resolution.arxivSamplePapers.map((sp) => (
                <button
                  key={sp.id}
                  type="button"
                  onClick={() => onOpenPaperId(sp.id)}
                  className="max-w-[260px] truncate rounded border border-slate-200 bg-white px-2 py-0.5 text-[11px] text-slate-700 hover:border-blue-300 hover:text-blue-700"
                  title={sp.title}
                >
                  <span className="font-mono text-[10px] text-blue-600">{sp.id}</span> {sp.title}
                </button>
              ))}
            </div>
          )}
        </div>
      )}
    </div>
  );
}
