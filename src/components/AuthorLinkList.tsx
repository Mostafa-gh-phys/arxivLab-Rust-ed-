import { useState } from 'react';
import { Atom, ChevronDown, ChevronUp, ExternalLink, Search, User } from 'lucide-react';
import { openExternalUrl } from '../client/api';
import type { AuthorDetail } from '../shared/types';

interface AuthorLinkListProps {
  authors: string[];
  authorDetails?: AuthorDetail[];
  maxVisible?: number;
  preferSource?: string;
  onSearchAuthorInArxiv?: (authorName: string) => void;
  onSearchAuthorInInspire?: (authorName: string, inspireRecid?: string) => void;
  className?: string;
}

export function AuthorLinkList({
  authors,
  authorDetails,
  maxVisible = 6,
  preferSource = 'arxiv',
  onSearchAuthorInArxiv,
  onSearchAuthorInInspire,
  className = '',
}: AuthorLinkListProps) {
  const [expanded, setExpanded] = useState(false);
  const [selectedAuthor, setSelectedAuthor] = useState<AuthorDetail | null>(null);

  if (!authors.length) {
    return <span className={`text-xs text-slate-400 ${className}`}>Unknown authors</span>;
  }

  const normalized: AuthorDetail[] = authors.map((name, i) => {
    const match = authorDetails?.[i];
    return match && match.name === name ? match : { name };
  });

  const limit = maxVisible > 0 && !expanded ? maxVisible : normalized.length;
  const visible = normalized.slice(0, limit);
  const hiddenCount = normalized.length - visible.length;

  return (
    <div className={className}>
      <div className="flex flex-wrap items-center gap-x-1.5 gap-y-1 text-xs text-slate-600">
        {visible.map((author, idx) => {
          const isChosen = selectedAuthor?.name === author.name;
          return (
            <span key={`${author.name}-${idx}`} className="inline-flex items-center">
              <button
                type="button"
                onClick={() =>
                  setSelectedAuthor((prev) => (prev?.name === author.name ? null : author))
                }
                title={author.affiliation ? `${author.name} · ${author.affiliation}` : author.name}
                className={`rounded px-1 py-0.5 text-left transition-colors ${
                  isChosen
                    ? 'bg-blue-50 font-semibold text-blue-700'
                    : 'hover:bg-slate-100 hover:text-slate-900'
                }`}
              >
                {author.name}
              </button>
              {idx < visible.length - 1 && <span className="text-slate-300">·</span>}
            </span>
          );
        })}

        {maxVisible > 0 && normalized.length > maxVisible && (
          <button
            type="button"
            onClick={() => setExpanded((e) => !e)}
            className="inline-flex items-center gap-0.5 rounded px-1.5 py-0.5 text-[11px] font-medium text-blue-700 hover:bg-blue-50"
          >
            {expanded ? (
              <>
                <span>Show fewer</span>
                <ChevronUp className="h-3 w-3" aria-hidden="true" />
              </>
            ) : (
              <>
                <span>+{hiddenCount} more</span>
                <ChevronDown className="h-3 w-3" aria-hidden="true" />
              </>
            )}
          </button>
        )}
      </div>

      {selectedAuthor && (
        <div className="mt-2 flex flex-wrap items-center gap-2 rounded-lg border border-slate-200 bg-slate-50 px-2.5 py-1.5 text-[11px]">
          <span className="inline-flex items-center gap-1 font-semibold text-slate-800">
            <User className="h-3 w-3 text-slate-500" aria-hidden="true" />
            <span>{selectedAuthor.name}</span>
          </span>
          {selectedAuthor.affiliation && (
            <span className="text-slate-500">({selectedAuthor.affiliation})</span>
          )}
          {onSearchAuthorInArxiv && (
            <button
              type="button"
              onClick={() => onSearchAuthorInArxiv(selectedAuthor.name)}
              className="inline-flex items-center gap-1 rounded border border-slate-200 bg-white px-2 py-0.5 font-medium text-slate-700 hover:bg-slate-100"
            >
              <Search className="h-3 w-3 text-blue-600" aria-hidden="true" />
              <span>arXiv Papers</span>
            </button>
          )}
          {onSearchAuthorInInspire && (
            <button
              type="button"
              onClick={() =>
                onSearchAuthorInInspire(selectedAuthor.name, selectedAuthor.inspireRecid)
              }
              className={`inline-flex items-center gap-1 rounded border px-2 py-0.5 font-medium ${
                preferSource === 'inspirehep'
                  ? 'border-blue-200 bg-blue-50 text-blue-800 hover:bg-blue-100'
                  : 'border-slate-200 bg-white text-slate-700 hover:bg-slate-100'
              }`}
            >
              <Atom className="h-3 w-3 text-blue-600" aria-hidden="true" />
              <span>INSPIRE-HEP</span>
            </button>
          )}
          {selectedAuthor.inspireRecid && (
            <button
              type="button"
              onClick={() =>
                void openExternalUrl(
                  `https://inspirehep.net/authors/${selectedAuthor.inspireRecid}`
                )
              }
              className="inline-flex items-center gap-1 text-slate-600 hover:text-blue-700"
            >
              <ExternalLink className="h-3 w-3" aria-hidden="true" />
              <span>Author Record</span>
            </button>
          )}
        </div>
      )}
    </div>
  );
}
