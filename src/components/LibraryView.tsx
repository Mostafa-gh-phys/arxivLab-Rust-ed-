import { useMemo, useState } from 'react';
import {
  AppWindow,
  Download,
  Library,
  Maximize2,
  Search,
  Trash2,
} from 'lucide-react';
import { openSeparatePdfWindow, saveTextFileToDisk } from '../client/api';
import { paperToBibtex } from '../shared/citations';
import type { ArxivPaper, PdfHighlight, SavedPaper } from '../shared/types';
import { AuthorLinkList } from './AuthorLinkList';
import { PaperReaderPanel } from './PaperReaderPanel';

interface LibraryViewProps {
  library: SavedPaper[];
  onSavePaper: (
    paper: ArxivPaper,
    opts?: { tags?: string[]; notes?: string; highlights?: PdfHighlight[] }
  ) => Promise<void>;
  onUpdateAnnotations: (
    id: string,
    patch: { tags?: string[]; notes?: string; highlights?: PdfHighlight[] }
  ) => Promise<void>;
  onDeletePaper: (id: string) => Promise<void>;
  onPushZotero: (paper: ArxivPaper) => Promise<void>;
  onOpenPdfStudio: (paper: ArxivPaper) => void;
  onSearchAuthorInArxiv: (name: string) => void;
  onSearchAuthorInInspire: (name: string, recid?: string) => void;
}

export function LibraryView({
  library,
  onSavePaper,
  onUpdateAnnotations,
  onDeletePaper,
  onPushZotero,
  onOpenPdfStudio,
  onSearchAuthorInArxiv,
  onSearchAuthorInInspire,
}: LibraryViewProps) {
  const [filterText, setFilterText] = useState('');
  const [selectedTag, setSelectedTag] = useState('');
  const [selectedId, setSelectedId] = useState<string | null>(library[0]?.id || null);
  const [exportMsg, setExportMsg] = useState<string | null>(null);

  const allTags = useMemo(() => {
    const set = new Set<string>();
    for (const p of library) {
      for (const t of p.tags || []) set.add(t);
    }
    return Array.from(set).sort();
  }, [library]);

  const filtered = useMemo(() => {
    const q = filterText.trim().toLowerCase();
    return library.filter((p) => {
      if (selectedTag && !(p.tags || []).includes(selectedTag)) return false;
      if (!q) return true;
      const hay = `${p.id} ${p.title} ${p.authors.join(' ')} ${p.notes} ${(p.tags || []).join(' ')}`.toLowerCase();
      return hay.includes(q);
    });
  }, [library, filterText, selectedTag]);

  const selectedPaper =
    filtered.find((p) => p.id === selectedId) || filtered[0] || null;

  const handleExportBibtex = async () => {
    const content = filtered.map((p) => paperToBibtex(p)).join('\n\n');
    const msg = await saveTextFileToDisk('arxivlab-library.bib', content);
    setExportMsg(msg);
  };

  const handleExportJson = async () => {
    const msg = await saveTextFileToDisk(
      'arxivlab-library.json',
      JSON.stringify(filtered, null, 2)
    );
    setExportMsg(msg);
  };

  return (
    <div className="space-y-4">
      <div className="rounded-xl border border-slate-200 bg-white p-4">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="flex items-center gap-2.5">
            <Library className="h-5 w-5 text-blue-600" aria-hidden="true" />
            <div>
              <h1 className="text-base font-semibold tracking-tight text-slate-900">
                Local Research Library
              </h1>
              <p className="text-xs text-slate-500 tabular-nums">
                {library.length} saved paper(s) with persistent PDF highlights, notes, and citation exports.
              </p>
            </div>
          </div>

          <div className="flex flex-wrap items-center gap-2">
            <button
              type="button"
              disabled={filtered.length === 0}
              onClick={() => void handleExportBibtex()}
              className="inline-flex items-center gap-1.5 rounded-lg border border-slate-200 bg-white px-3 py-1.5 text-xs font-semibold text-slate-700 hover:bg-slate-50 disabled:opacity-40"
            >
              <Download className="h-3.5 w-3.5" aria-hidden="true" />
              <span>Export BibTeX</span>
            </button>
            <button
              type="button"
              disabled={filtered.length === 0}
              onClick={() => void handleExportJson()}
              className="inline-flex items-center gap-1.5 rounded-lg border border-slate-200 bg-white px-3 py-1.5 text-xs font-semibold text-slate-700 hover:bg-slate-50 disabled:opacity-40"
            >
              <Download className="h-3.5 w-3.5" aria-hidden="true" />
              <span>Export JSON</span>
            </button>
          </div>
        </div>

        <div className="mt-3 flex flex-wrap items-center gap-2">
          <div className="relative min-w-[220px] flex-1">
            <Search
              className="pointer-events-none absolute top-1/2 left-3 h-4 w-4 -translate-y-1/2 text-slate-400"
              aria-hidden="true"
            />
            <input
              type="text"
              value={filterText}
              onChange={(e) => setFilterText(e.target.value)}
              placeholder="Filter saved titles, authors, notes, or tags..."
              className="w-full rounded-lg border border-slate-200 bg-white py-2 pr-3 pl-9 text-xs text-slate-900 focus:border-blue-600 focus:outline-none"
            />
          </div>

          {allTags.length > 0 && (
            <select
              aria-label="Filter by tag"
              value={selectedTag}
              onChange={(e) => setSelectedTag(e.target.value)}
              className="rounded-lg border border-slate-200 bg-slate-50 px-2.5 py-2 text-xs font-medium text-slate-700"
            >
              <option value="">All Tags ({allTags.length})</option>
              {allTags.map((t) => (
                <option key={t} value={t}>
                  #{t}
                </option>
              ))}
            </select>
          )}
        </div>

        {exportMsg && (
          <p className="mt-2 font-mono text-[11px] text-emerald-700">{exportMsg}</p>
        )}
      </div>

      <div className="grid grid-cols-1 gap-5 lg:grid-cols-12 lg:items-start">
        <div className="divide-y divide-slate-200 rounded-xl border border-slate-200 bg-white overflow-hidden lg:col-span-7">
          {filtered.length === 0 ? (
            <div className="py-16 text-center text-xs text-slate-500">
              No saved papers match your current filter.
            </div>
          ) : (
            filtered.map((paper) => {
              const isSelected = selectedPaper?.id === paper.id;
              const hlCount = paper.highlights?.length || 0;
              return (
                <article
                  key={paper.id}
                  className={`p-4 transition-colors ${
                    isSelected ? 'bg-blue-50/45' : 'hover:bg-slate-50/70'
                  }`}
                >
                  <div className="flex flex-wrap items-center justify-between gap-2">
                    <div className="flex flex-wrap items-center gap-1.5 text-[11px] font-medium text-slate-500 tabular-nums">
                      <span className="font-mono font-semibold text-blue-700">
                        {paper.id}
                      </span>
                      <span>·</span>
                      <span>{paper.primaryCategory}</span>
                      <span>·</span>
                      <span>{hlCount} highlight(s)</span>
                      {paper.tags.length > 0 && (
                        <>
                          <span>·</span>
                          <span className="text-slate-700">
                            {paper.tags.map((t) => `#${t}`).join(' ')}
                          </span>
                        </>
                      )}
                    </div>

                    <div className="flex items-center gap-1">
                      <button
                        type="button"
                        onClick={() => onOpenPdfStudio(paper)}
                        className="inline-flex items-center gap-1 rounded-md border border-blue-200 bg-blue-50 px-2 py-1 text-[11px] font-semibold text-blue-800 hover:bg-blue-100"
                      >
                        <Maximize2 className="h-3 w-3" aria-hidden="true" />
                        <span>PDF Studio</span>
                      </button>
                      <button
                        type="button"
                        onClick={() => void openSeparatePdfWindow(paper)}
                        title="Open PDF in Separate Page"
                        className="rounded-md border border-slate-200 bg-white p-1 text-slate-600 hover:bg-slate-100 hover:text-blue-700"
                      >
                        <AppWindow className="h-3.5 w-3.5" aria-hidden="true" />
                      </button>
                      <button
                        type="button"
                        onClick={() => void onDeletePaper(paper.id)}
                        aria-label={`Remove ${paper.title}`}
                        className="rounded-md border border-slate-200 bg-white p-1 text-slate-400 hover:border-rose-200 hover:bg-rose-50 hover:text-rose-700"
                      >
                        <Trash2 className="h-3.5 w-3.5" aria-hidden="true" />
                      </button>
                    </div>
                  </div>

                  <button
                    type="button"
                    onClick={() => setSelectedId(paper.id)}
                    className="mt-1.5 block text-left font-serif text-[15px] font-semibold leading-snug text-slate-900 hover:text-blue-700"
                  >
                    {paper.title}
                  </button>

                  <AuthorLinkList
                    authors={paper.authors}
                    authorDetails={paper.authorDetails}
                    maxVisible={5}
                    preferSource={paper.source || 'arxiv'}
                    onSearchAuthorInArxiv={onSearchAuthorInArxiv}
                    onSearchAuthorInInspire={onSearchAuthorInInspire}
                    className="mt-1.5"
                  />
                </article>
              );
            })
          )}
        </div>

        <div className="lg:sticky lg:top-20 lg:col-span-5">
          {selectedPaper ? (
            <PaperReaderPanel
              paper={selectedPaper}
              savedEntry={selectedPaper}
              onSavePaper={onSavePaper}
              onUpdateAnnotations={onUpdateAnnotations}
              onPushZotero={onPushZotero}
              onOpenPdfStudio={() => onOpenPdfStudio(selectedPaper)}
              onSearchAuthorInArxiv={onSearchAuthorInArxiv}
              onSearchAuthorInInspire={onSearchAuthorInInspire}
            />
          ) : (
            <div className="rounded-xl border border-dashed border-slate-200 bg-white p-8 text-center text-xs text-slate-500">
              Select a paper from your library to view highlights, notes, or open PDF Studio.
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
