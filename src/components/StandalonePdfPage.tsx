import { useCallback, useEffect, useState } from 'react';
import {
  ArrowLeft,
  Bookmark,
  BookmarkCheck,
  Check,
  ChevronLeft,
  ChevronRight,
  Copy,
  Download,
  ExternalLink,
  FileText,
  Highlighter,
  Loader2,
  MousePointer,
  PanelRightClose,
  PanelRightOpen,
  RotateCw,
  Send,
  SquareDashedMousePointer,
  Trash2,
  ZoomIn,
  ZoomOut,
} from 'lucide-react';
import {
  exitSeparatePdfPage,
  fetchPaperById,
  getLibrary,
  isTauriRuntime,
  openExternalUrl,
  pushPapersToZotero,
  subscribeLibraryUpdates,
  updatePaperAnnotations,
  upsertSavedPaper,
} from '../client/api';
import { paperToBibtex } from '../shared/citations';
import { triggerPaperPdfDownload } from '../shared/download';
import {
  formatHighlightsMarkdown,
  HIGHLIGHT_PALETTE,
  removeHighlight,
  sortHighlightsByReadingOrder,
  updateHighlight,
  upsertHighlight,
} from '../shared/highlights';
import type {
  ArxivPaper,
  PdfHighlight,
  PdfHighlightColor,
  SavedPaper,
} from '../shared/types';
import { PdfCanvasViewer, type PdfViewerToolMode } from './PdfCanvasViewer';

interface StandalonePdfPageProps {
  paperId: string;
  initialPaperJson?: string | null;
}

export function StandalonePdfPage({ paperId, initialPaperJson }: StandalonePdfPageProps) {
  const [paper, setPaper] = useState<ArxivPaper | SavedPaper | null>(null);
  const [isSaved, setIsSaved] = useState(false);
  const [highlights, setHighlights] = useState<PdfHighlight[]>([]);
  const [loadingPaper, setLoadingPaper] = useState(true);
  const [loadError, setLoadError] = useState<string | null>(null);

  const [sidebarOpen, setSidebarOpen] = useState(true);
  const [sidebarTab, setSidebarTab] = useState<'highlights' | 'info'>('highlights');
  const [toolMode, setToolMode] = useState<PdfViewerToolMode>('highlight_text');
  const [activeColor, setActiveColor] = useState<PdfHighlightColor>('amber');
  const [zoom, setZoom] = useState(1);
  const [currentPage, setCurrentPage] = useState(1);
  const [totalPages, setTotalPages] = useState(0);
  const [jumpToPage, setJumpToPage] = useState<{ page: number; nonce: number } | null>(null);
  const [activeHighlightId, setActiveHighlightId] = useState<string | null>(null);
  const [editingNoteId, setEditingNoteId] = useState<string | null>(null);
  const [draftNote, setDraftNote] = useState('');
  const [reloadNonce, setReloadNonce] = useState(0);
  const [downloading, setDownloading] = useState(false);
  const [saving, setSaving] = useState(false);
  const [syncing, setSyncing] = useState(false);
  const [copiedBib, setCopiedBib] = useState(false);
  const [copiedMd, setCopiedMd] = useState(false);
  const [feedback, setFeedback] = useState<string | null>(null);

  const resolvePaperAndLibrary = useCallback(async () => {
    setLoadingPaper(true);
    setLoadError(null);
    try {
      const lib = await getLibrary();
      const savedMatch = lib.find((p) => p.id === paperId);
      if (savedMatch) {
        setPaper(savedMatch);
        setIsSaved(true);
        setHighlights(sortHighlightsByReadingOrder(savedMatch.highlights || []));
        setLoadingPaper(false);
        return;
      }
      setIsSaved(false);

      if (initialPaperJson) {
        try {
          const parsed = JSON.parse(initialPaperJson) as ArxivPaper;
          if (parsed?.id) {
            setPaper(parsed);
            setLoadingPaper(false);
            return;
          }
        } catch {
          // Continue fallback
        }
      }

      try {
        const cachedRaw = sessionStorage.getItem(`axl_pdf_paper_${paperId}`);
        if (cachedRaw) {
          const parsed = JSON.parse(cachedRaw) as ArxivPaper;
          if (parsed?.id) {
            setPaper(parsed);
            setLoadingPaper(false);
            return;
          }
        }
      } catch {
        // Ignore session storage errors
      }

      const fetched = await fetchPaperById(paperId);
      setPaper(fetched);
    } catch (err: unknown) {
      setLoadError((err as Error).message || `Could not load paper ${paperId}.`);
    } finally {
      setLoadingPaper(false);
    }
  }, [paperId, initialPaperJson]);

  useEffect(() => {
    void resolvePaperAndLibrary();
  }, [resolvePaperAndLibrary]);

  useEffect(() => {
    return subscribeLibraryUpdates(() => {
      void getLibrary().then((lib) => {
        const hit = lib.find((p) => p.id === paperId);
        if (hit) {
          setIsSaved(true);
          setHighlights(sortHighlightsByReadingOrder(hit.highlights || []));
        }
      });
    });
  }, [paperId]);

  const persistHighlights = useCallback(
    async (nextHighlights: PdfHighlight[], toastMessage?: string) => {
      if (!paper) return;
      setSaving(true);
      try {
        if (isSaved) {
          await updatePaperAnnotations({ id: paper.id, highlights: nextHighlights });
        } else {
          await upsertSavedPaper({ paper, highlights: nextHighlights });
          setIsSaved(true);
        }
        setFeedback(
          toastMessage ||
            `Saved ${nextHighlights.length} highlight${nextHighlights.length === 1 ? '' : 's'} to library`
        );
      } catch (err: unknown) {
        setFeedback((err as Error).message || 'Could not save highlights.');
      } finally {
        setSaving(false);
      }
    },
    [paper, isSaved]
  );

  if (loadingPaper) {
    return (
      <div className="flex h-screen flex-col items-center justify-center gap-3 bg-slate-900 text-slate-200">
        <Loader2 className="h-7 w-7 animate-spin text-blue-400" aria-hidden="true" />
        <p className="text-sm font-medium">Opening standalone PDF Reader for {paperId}...</p>
      </div>
    );
  }

  if (loadError || !paper) {
    return (
      <div className="flex h-screen flex-col items-center justify-center gap-3 bg-slate-950 p-6 text-center text-slate-200">
        <p className="text-base font-semibold">Unable to open PDF page</p>
        <p className="max-w-md text-xs text-slate-400">{loadError || 'Paper record missing.'}</p>
        {!isTauriRuntime() && (
          <button
            type="button"
            onClick={exitSeparatePdfPage}
            className="inline-flex items-center gap-1.5 rounded-lg bg-blue-600 px-3.5 py-2 text-xs font-medium text-white hover:bg-blue-500"
          >
            <ArrowLeft className="h-3.5 w-3.5" aria-hidden="true" />
            <span>Back to Workspace</span>
          </button>
        )}
      </div>
    );
  }

  const goToPage = (targetPage: number) => {
    if (totalPages <= 0) return;
    const clamped = Math.max(1, Math.min(totalPages, targetPage));
    setJumpToPage((prev) => ({ page: clamped, nonce: (prev?.nonce || 0) + 1 }));
    setCurrentPage(clamped);
  };

  const handleAddHighlight = async (item: Omit<PdfHighlight, 'id' | 'createdAt'>) => {
    const newHighlight: PdfHighlight = {
      ...item,
      id: `hl_${Date.now()}_${Math.random().toString(36).slice(2, 7)}`,
      createdAt: new Date().toISOString(),
    };
    const next = upsertHighlight(highlights, newHighlight);
    setHighlights(next);
    setActiveHighlightId(newHighlight.id);
    setSidebarOpen(true);
    setSidebarTab('highlights');
    await persistHighlights(next, 'Highlight saved to library');
  };

  const handleDeleteHighlight = async (id: string) => {
    const next = removeHighlight(highlights, id);
    setHighlights(next);
    if (activeHighlightId === id) setActiveHighlightId(null);
    if (editingNoteId === id) setEditingNoteId(null);
    await persistHighlights(next, 'Highlight removed');
  };

  const handleSaveNote = async (id: string) => {
    const next = updateHighlight(highlights, id, { note: draftNote });
    setHighlights(next);
    setEditingNoteId(null);
    await persistHighlights(next, 'Note saved');
  };

  const handleChangeHighlightColor = async (id: string, color: PdfHighlightColor) => {
    const next = updateHighlight(highlights, id, { color });
    setHighlights(next);
    await persistHighlights(next, 'Color updated');
  };

  const handleDownload = async () => {
    setDownloading(true);
    try {
      const res = await triggerPaperPdfDownload(paper);
      setFeedback(res.message);
    } catch (err: unknown) {
      setFeedback((err as Error).message);
    } finally {
      setDownloading(false);
    }
  };

  const handleZoteroPush = async () => {
    setSyncing(true);
    try {
      const saved: SavedPaper = {
        ...paper,
        savedAt: new Date().toISOString(),
        tags: 'tags' in paper ? paper.tags : [],
        notes: 'notes' in paper ? paper.notes : '',
        highlights,
      };
      const res = await pushPapersToZotero([saved]);
      setFeedback(res.message);
    } catch (err: unknown) {
      setFeedback((err as Error).message);
    } finally {
      setSyncing(false);
    }
  };

  return (
    <div className="flex h-screen flex-col bg-slate-950">
      <header className="flex flex-wrap items-center justify-between gap-2 border-b border-slate-800 bg-slate-900 px-3 py-2 text-slate-100 sm:px-4">
        <div className="flex min-w-0 items-center gap-2.5">
          {!isTauriRuntime() && (
            <button
              type="button"
              onClick={exitSeparatePdfPage}
              className="inline-flex shrink-0 items-center gap-1 rounded-lg border border-slate-700 bg-slate-800 px-2.5 py-1.5 text-xs font-medium text-slate-200 hover:bg-slate-700"
            >
              <ArrowLeft className="h-3.5 w-3.5" aria-hidden="true" />
              <span>Workspace</span>
            </button>
          )}
          <span className="inline-flex shrink-0 items-center gap-1.5 rounded-md bg-blue-600/20 px-2 py-1 font-mono text-[11px] font-semibold text-blue-300 tabular-nums">
            <FileText className="h-3.5 w-3.5" aria-hidden="true" />
            <span>{paper.id.startsWith('inspire:') ? paper.id : `arXiv:${paper.id}`}</span>
          </span>
          <h1 className="truncate font-serif text-sm font-semibold text-white">{paper.title}</h1>
        </div>

        <div className="flex flex-wrap items-center gap-1.5">
          <button
            type="button"
            onClick={() => setReloadNonce((n) => n + 1)}
            className="inline-flex items-center gap-1 rounded-lg border border-slate-700 bg-slate-800 px-2.5 py-1.5 text-xs font-medium text-slate-200 hover:bg-slate-700"
            title="Reload PDF"
          >
            <RotateCw className="h-3.5 w-3.5" aria-hidden="true" />
          </button>

          <button
            type="button"
            onClick={() => void handleDownload()}
            disabled={downloading}
            className="inline-flex items-center gap-1.5 rounded-lg border border-slate-700 bg-slate-800 px-2.5 py-1.5 text-xs font-medium text-slate-200 hover:bg-slate-700 disabled:opacity-50"
          >
            {downloading ? (
              <Loader2 className="h-3.5 w-3.5 animate-spin" aria-hidden="true" />
            ) : (
              <Download className="h-3.5 w-3.5" aria-hidden="true" />
            )}
            <span>Download</span>
          </button>

          <button
            type="button"
            onClick={() => void persistHighlights(highlights, 'Saved paper & highlights')}
            disabled={saving}
            className={`inline-flex items-center gap-1.5 rounded-lg px-2.5 py-1.5 text-xs font-medium transition-colors ${
              isSaved
                ? 'border border-emerald-700/60 bg-emerald-900/50 text-emerald-200'
                : 'bg-blue-600 text-white hover:bg-blue-500'
            }`}
          >
            {isSaved ? (
              <BookmarkCheck className="h-3.5 w-3.5" aria-hidden="true" />
            ) : (
              <Bookmark className="h-3.5 w-3.5" aria-hidden="true" />
            )}
            <span>{saving ? 'Saving...' : isSaved ? 'Saved' : 'Save Library'}</span>
          </button>

          <button
            type="button"
            onClick={() => void handleZoteroPush()}
            disabled={syncing}
            className="inline-flex items-center gap-1.5 rounded-lg border border-slate-700 bg-slate-800 px-2.5 py-1.5 text-xs font-medium text-slate-200 hover:bg-slate-700 disabled:opacity-50"
          >
            <Send className="h-3.5 w-3.5 text-amber-400" aria-hidden="true" />
            <span>{syncing ? 'Syncing...' : 'Zotero'}</span>
          </button>

          <button
            type="button"
            onClick={() => void openExternalUrl(paper.pdfUrl)}
            className="hidden items-center gap-1 rounded-lg border border-slate-700 bg-slate-800 px-2.5 py-1.5 text-xs font-medium text-slate-200 hover:bg-slate-700 sm:inline-flex"
          >
            <ExternalLink className="h-3.5 w-3.5" aria-hidden="true" />
            <span>Source</span>
          </button>

          <button
            type="button"
            onClick={() => setSidebarOpen((v) => !v)}
            className="inline-flex items-center gap-1 rounded-lg border border-slate-700 bg-slate-800 px-2.5 py-1.5 text-xs font-medium text-slate-200 hover:bg-slate-700"
          >
            {sidebarOpen ? (
              <PanelRightClose className="h-3.5 w-3.5" aria-hidden="true" />
            ) : (
              <PanelRightOpen className="h-3.5 w-3.5" aria-hidden="true" />
            )}
            <span className="hidden md:inline tabular-nums">Highlights ({highlights.length})</span>
          </button>
        </div>
      </header>

      <div className="flex flex-wrap items-center justify-between gap-2 border-b border-slate-800 bg-slate-900/95 px-3 py-1.5 text-xs text-slate-200 sm:px-4">
        <div className="flex flex-wrap items-center gap-1.5">
          <div
            role="group"
            aria-label="PDF interaction tool"
            className="inline-flex rounded-lg border border-slate-700 bg-slate-950 p-0.5"
          >
            <button
              type="button"
              onClick={() => setToolMode('select')}
              className={`inline-flex items-center gap-1 rounded-md px-2 py-1 text-[11px] font-medium ${
                toolMode === 'select'
                  ? 'bg-slate-700 text-white'
                  : 'text-slate-400 hover:text-slate-200'
              }`}
            >
              <MousePointer className="h-3 w-3" aria-hidden="true" />
              <span>Read / Select</span>
            </button>
            <button
              type="button"
              onClick={() => setToolMode('highlight_text')}
              className={`inline-flex items-center gap-1 rounded-md px-2 py-1 text-[11px] font-medium ${
                toolMode === 'highlight_text'
                  ? 'bg-blue-600 text-white'
                  : 'text-slate-400 hover:text-slate-200'
              }`}
            >
              <Highlighter className="h-3 w-3" aria-hidden="true" />
              <span>Highlight Text</span>
            </button>
            <button
              type="button"
              onClick={() => setToolMode('highlight_area')}
              className={`inline-flex items-center gap-1 rounded-md px-2 py-1 text-[11px] font-medium ${
                toolMode === 'highlight_area'
                  ? 'bg-blue-600 text-white'
                  : 'text-slate-400 hover:text-slate-200'
              }`}
            >
              <SquareDashedMousePointer className="h-3 w-3" aria-hidden="true" />
              <span>Box Equation / Fig</span>
            </button>
          </div>

          <div className="ml-1 flex items-center gap-1.5 rounded-lg border border-slate-700 bg-slate-950 px-2 py-1">
            <span className="text-[11px] text-slate-400">Color:</span>
            {(['amber', 'emerald', 'sky', 'rose'] as PdfHighlightColor[]).map((color) => (
              <button
                key={color}
                type="button"
                onClick={() => setActiveColor(color)}
                aria-label={`Use ${HIGHLIGHT_PALETTE[color].label} highlighter`}
                className={`h-4 w-4 rounded-full border ${
                  HIGHLIGHT_PALETTE[color].swatchClass
                } ${
                  activeColor === color
                    ? 'scale-110 ring-2 ring-white ring-offset-1 ring-offset-slate-900'
                    : 'opacity-70 hover:opacity-100'
                }`}
              />
            ))}
          </div>

          {feedback && (
            <span className="ml-2 font-mono text-[11px] text-emerald-300">{feedback}</span>
          )}
        </div>

        <div className="flex items-center gap-2">
          <div className="flex items-center gap-1 rounded-lg border border-slate-700 bg-slate-950 px-1.5 py-0.5">
            <button
              type="button"
              onClick={() => goToPage(currentPage - 1)}
              disabled={currentPage <= 1}
              className="rounded p-1 text-slate-300 hover:bg-slate-800 disabled:opacity-35"
            >
              <ChevronLeft className="h-3.5 w-3.5" aria-hidden="true" />
            </button>
            <span className="px-1 font-mono text-[11px] text-slate-200 tabular-nums">
              {currentPage} / {totalPages || '--'}
            </span>
            <button
              type="button"
              onClick={() => goToPage(currentPage + 1)}
              disabled={totalPages > 0 && currentPage >= totalPages}
              className="rounded p-1 text-slate-300 hover:bg-slate-800 disabled:opacity-35"
            >
              <ChevronRight className="h-3.5 w-3.5" aria-hidden="true" />
            </button>
          </div>

          <div className="flex items-center gap-1 rounded-lg border border-slate-700 bg-slate-950 px-1.5 py-0.5">
            <button
              type="button"
              onClick={() => setZoom((z) => Math.max(0.6, Number((z - 0.15).toFixed(2))))}
              className="rounded p-1 text-slate-300 hover:bg-slate-800"
            >
              <ZoomOut className="h-3.5 w-3.5" aria-hidden="true" />
            </button>
            <button
              type="button"
              onClick={() => setZoom(1)}
              className="min-w-[44px] px-1 text-center font-mono text-[11px] text-slate-200 tabular-nums"
            >
              {Math.round(zoom * 100)}%
            </button>
            <button
              type="button"
              onClick={() => setZoom((z) => Math.min(2.2, Number((z + 0.15).toFixed(2))))}
              className="rounded p-1 text-slate-300 hover:bg-slate-800"
            >
              <ZoomIn className="h-3.5 w-3.5" aria-hidden="true" />
            </button>
          </div>
        </div>
      </div>

      <div className="flex min-h-0 flex-1 overflow-hidden">
        <div className="min-w-0 flex-1 bg-slate-800">
          <PdfCanvasViewer
            paper={paper}
            externalFallbackUrl={paper.pdfUrl}
            highlights={highlights}
            toolMode={toolMode}
            activeColor={activeColor}
            zoom={zoom}
            reloadNonce={reloadNonce}
            activeHighlightId={activeHighlightId}
            jumpToPage={jumpToPage}
            onTotalPagesChange={setTotalPages}
            onCurrentPageChange={setCurrentPage}
            onAddHighlight={(item) => void handleAddHighlight(item)}
            onSelectHighlight={(h) => {
              setActiveHighlightId(h.id);
              setSidebarOpen(true);
              setSidebarTab('highlights');
            }}
          />
        </div>

        {sidebarOpen && (
          <aside className="flex w-80 shrink-0 flex-col border-l border-slate-200 bg-white sm:w-96">
            <div className="flex border-b border-slate-200 bg-slate-50 px-3 pt-2">
              <button
                type="button"
                onClick={() => setSidebarTab('highlights')}
                className={`border-b-2 px-3 py-2 text-xs font-semibold tabular-nums ${
                  sidebarTab === 'highlights'
                    ? 'border-blue-600 text-blue-700'
                    : 'border-transparent text-slate-500 hover:text-slate-800'
                }`}
              >
                Highlights ({highlights.length})
              </button>
              <button
                type="button"
                onClick={() => setSidebarTab('info')}
                className={`border-b-2 px-3 py-2 text-xs font-semibold ${
                  sidebarTab === 'info'
                    ? 'border-blue-600 text-blue-700'
                    : 'border-transparent text-slate-500 hover:text-slate-800'
                }`}
              >
                Paper Info
              </button>
            </div>

            {sidebarTab === 'highlights' ? (
              <div className="flex min-h-0 flex-1 flex-col">
                <div className="flex items-center justify-between border-b border-slate-100 px-4 py-2.5 text-[11px] text-slate-500">
                  <span>Standalone Reader synced with Library</span>
                  {highlights.length > 0 && (
                    <button
                      type="button"
                      onClick={async () => {
                        await navigator.clipboard.writeText(
                          formatHighlightsMarkdown(paper, highlights)
                        );
                        setCopiedMd(true);
                        setTimeout(() => setCopiedMd(false), 1600);
                      }}
                      className="inline-flex items-center gap-1 rounded border border-slate-200 bg-slate-50 px-2 py-0.5 text-[11px] font-medium text-slate-700 hover:bg-slate-100"
                    >
                      {copiedMd ? (
                        <Check className="h-3 w-3 text-emerald-700" aria-hidden="true" />
                      ) : (
                        <Copy className="h-3 w-3" aria-hidden="true" />
                      )}
                      <span>{copiedMd ? 'Copied' : 'Markdown'}</span>
                    </button>
                  )}
                </div>

                <div className="flex-1 overflow-y-auto p-3.5">
                  {highlights.length === 0 ? (
                    <p className="rounded-lg border border-dashed border-slate-200 bg-slate-50 p-5 text-center text-xs text-slate-500">
                      Highlight text or drag a box around equations/figures to annotate this paper.
                    </p>
                  ) : (
                    <ul className="space-y-3">
                      {highlights.map((h) => {
                        const pal = HIGHLIGHT_PALETTE[h.color] || HIGHLIGHT_PALETTE.amber;
                        const isEditing = editingNoteId === h.id;
                        return (
                          <li
                            key={h.id}
                            className={`rounded-lg border p-3 ${
                              activeHighlightId === h.id
                                ? 'border-blue-400 bg-blue-50/40'
                                : 'border-slate-200 bg-white'
                            }`}
                          >
                            <div className="flex items-center justify-between">
                              <button
                                type="button"
                                onClick={() => {
                                  setActiveHighlightId(h.id);
                                  goToPage(h.page);
                                }}
                                className={`rounded border px-1.5 py-0.5 font-mono text-[10px] font-semibold tabular-nums ${pal.badgeClass}`}
                              >
                                Page {h.page}
                              </button>
                              <div className="flex items-center gap-1">
                                {(['amber', 'emerald', 'sky', 'rose'] as PdfHighlightColor[]).map(
                                  (c) => (
                                    <button
                                      key={c}
                                      type="button"
                                      onClick={() => void handleChangeHighlightColor(h.id, c)}
                                      className={`h-3 w-3 rounded-full border ${
                                        HIGHLIGHT_PALETTE[c].swatchClass
                                      } ${h.color === c ? 'ring-1 ring-slate-800' : 'opacity-50'}`}
                                    />
                                  )
                                )}
                                <button
                                  type="button"
                                  onClick={() => void handleDeleteHighlight(h.id)}
                                  className="ml-1 rounded p-1 text-slate-400 hover:bg-rose-50 hover:text-rose-700"
                                >
                                  <Trash2 className="h-3.5 w-3.5" aria-hidden="true" />
                                </button>
                              </div>
                            </div>
                            <button
                              type="button"
                              onClick={() => goToPage(h.page)}
                              className="mt-2 block w-full text-left font-serif text-xs leading-relaxed text-slate-800"
                            >
                              &ldquo;{h.quote}&rdquo;
                            </button>
                            {isEditing ? (
                              <div className="mt-2 space-y-1.5">
                                <textarea
                                  rows={2}
                                  value={draftNote}
                                  onChange={(e) => setDraftNote(e.target.value)}
                                  className="w-full rounded-md border border-slate-300 px-2 py-1 text-xs"
                                />
                                <div className="flex justify-end gap-1.5">
                                  <button
                                    type="button"
                                    onClick={() => setEditingNoteId(null)}
                                    className="rounded border border-slate-200 px-2 py-0.5 text-[11px]"
                                  >
                                    Cancel
                                  </button>
                                  <button
                                    type="button"
                                    onClick={() => void handleSaveNote(h.id)}
                                    className="rounded bg-blue-600 px-2.5 py-0.5 text-[11px] font-medium text-white"
                                  >
                                    Save
                                  </button>
                                </div>
                              </div>
                            ) : (
                              <div className="mt-2 flex items-start justify-between gap-2 border-t border-slate-100 pt-1.5">
                                <span className="text-[11px] text-slate-600">
                                  {h.note || 'No note'}
                                </span>
                                <button
                                  type="button"
                                  onClick={() => {
                                    setEditingNoteId(h.id);
                                    setDraftNote(h.note || '');
                                  }}
                                  className="shrink-0 text-[11px] font-medium text-blue-700 hover:underline"
                                >
                                  {h.note ? 'Edit' : '+ Note'}
                                </button>
                              </div>
                            )}
                          </li>
                        );
                      })}
                    </ul>
                  )}
                </div>
              </div>
            ) : (
              <div className="flex-1 overflow-y-auto p-5">
                <div className="font-mono text-[11px] font-semibold text-blue-700 tabular-nums">
                  {paper.primaryCategory} · {paper.published.slice(0, 10)}
                </div>
                <h3 className="mt-1.5 font-serif text-base font-semibold text-slate-900">
                  {paper.title}
                </h3>
                <p className="mt-1.5 text-xs text-slate-600">{paper.authors.join(' · ')}</p>
                <p className="mt-3 border-t border-slate-100 pt-3 font-serif text-xs leading-relaxed text-slate-700">
                  {paper.abstract || 'No abstract available.'}
                </p>
                <div className="mt-4 border-t border-slate-100 pt-3">
                  <div className="flex items-center justify-between">
                    <span className="text-[11px] font-semibold uppercase text-slate-500">
                      BibTeX
                    </span>
                    <button
                      type="button"
                      onClick={async () => {
                        await navigator.clipboard.writeText(paperToBibtex(paper));
                        setCopiedBib(true);
                        setTimeout(() => setCopiedBib(false), 1600);
                      }}
                      className="inline-flex items-center gap-1 rounded border border-slate-200 px-2 py-0.5 text-[11px]"
                    >
                      {copiedBib ? <Check className="h-3 w-3 text-emerald-700" /> : <Copy className="h-3 w-3" />}
                      <span>{copiedBib ? 'Copied' : 'Copy'}</span>
                    </button>
                  </div>
                  <pre className="mt-2 max-h-48 overflow-auto rounded-lg border border-slate-200 bg-slate-50 p-2 font-mono text-[10px] text-slate-700">
                    {paperToBibtex(paper)}
                  </pre>
                </div>
              </div>
            )}
          </aside>
        )}
      </div>
    </div>
  );
}
