import { useEffect, useState } from 'react';
import {
  AppWindow,
  BookOpenText,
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
  Maximize2,
  Quote,
  RotateCw,
  Send,
  Trash2,
  X,
  ZoomIn,
  ZoomOut,
} from 'lucide-react';
import {
  fetchReadableContent,
  openExternalUrl,
  openSeparatePdfWindow,
} from '../client/api';
import { paperToBibtex, paperToRis } from '../shared/citations';
import { triggerPaperPdfDownload } from '../shared/download';
import {
  formatHighlightsMarkdown,
  HIGHLIGHT_PALETTE,
  removeHighlight,
  sortHighlightsByReadingOrder,
  upsertHighlight,
} from '../shared/highlights';
import type {
  ArxivPaper,
  PdfHighlight,
  PdfHighlightColor,
  SavedPaper,
} from '../shared/types';
import { AuthorLinkList } from './AuthorLinkList';
import { PdfCanvasViewer, type PdfViewerToolMode } from './PdfCanvasViewer';

interface PaperReaderPanelProps {
  paper: ArxivPaper | SavedPaper;
  savedEntry?: SavedPaper;
  onClose?: () => void;
  onSavePaper: (
    paper: ArxivPaper,
    opts?: { tags?: string[]; notes?: string; highlights?: PdfHighlight[] }
  ) => Promise<void>;
  onUpdateAnnotations: (
    id: string,
    patch: { tags?: string[]; notes?: string; highlights?: PdfHighlight[] }
  ) => Promise<void>;
  onPushZotero: (paper: ArxivPaper) => Promise<void>;
  onOpenPdfStudio: () => void;
  onSearchAuthorInArxiv?: (authorName: string) => void;
  onSearchAuthorInInspire?: (authorName: string, inspireRecid?: string) => void;
}

export function PaperReaderPanel({
  paper,
  savedEntry,
  onClose,
  onSavePaper,
  onUpdateAnnotations,
  onPushZotero,
  onOpenPdfStudio,
  onSearchAuthorInArxiv,
  onSearchAuthorInInspire,
}: PaperReaderPanelProps) {
  const [tab, setTab] = useState<'overview' | 'fulltext' | 'pdf' | 'cite'>('overview');
  const [fullText, setFullText] = useState<{ source: string; text: string } | null>(null);
  const [loadingText, setLoadingText] = useState(false);

  const [tagsText, setTagsText] = useState('');
  const [notesText, setNotesText] = useState('');
  const [savingNotes, setSavingNotes] = useState(false);
  const [syncingZotero, setSyncingZotero] = useState(false);
  const [downloadingPdf, setDownloadingPdf] = useState(false);
  const [copiedCite, setCopiedCite] = useState<string | null>(null);
  const [statusMsg, setStatusMsg] = useState<string | null>(null);

  // Inline PDF state
  const [pdfTool, setPdfTool] = useState<PdfViewerToolMode>('highlight_text');
  const [pdfColor, setPdfColor] = useState<PdfHighlightColor>('amber');
  const [pdfZoom, setPdfZoom] = useState(1);
  const [pdfPage, setPdfPage] = useState(1);
  const [pdfTotalPages, setPdfTotalPages] = useState(0);
  const [pdfJump, setPdfJump] = useState<{ page: number; nonce: number } | null>(null);
  const [pdfReloadNonce, setPdfReloadNonce] = useState(0);

  const highlights = sortHighlightsByReadingOrder(savedEntry?.highlights || []);

  useEffect(() => {
    setFullText(null);
    setStatusMsg(null);
    setTagsText(savedEntry?.tags.join(', ') || '');
    setNotesText(savedEntry?.notes || '');
  }, [paper.id, savedEntry?.savedAt]);

  useEffect(() => {
    if (tab !== 'fulltext' || fullText || loadingText) return;
    let cancelled = false;
    setLoadingText(true);
    void fetchReadableContent(paper)
      .then((res) => {
        if (!cancelled) setFullText(res);
      })
      .catch((err: unknown) => {
        if (!cancelled) {
          setFullText({
            source: 'error',
            text: (err as Error).message || 'Could not load readable full text.',
          });
        }
      })
      .finally(() => {
        if (!cancelled) setLoadingText(false);
      });
    return () => {
      cancelled = true;
    };
  }, [tab, paper, fullText, loadingText]);

  const handleSaveMeta = async () => {
    setSavingNotes(true);
    setStatusMsg(null);
    const parsedTags = tagsText
      .split(',')
      .map((s) => s.trim())
      .filter(Boolean);
    try {
      if (savedEntry) {
        await onUpdateAnnotations(paper.id, { tags: parsedTags, notes: notesText });
      } else {
        await onSavePaper(paper, { tags: parsedTags, notes: notesText });
      }
      setStatusMsg('Saved annotations to library.');
    } catch (err: unknown) {
      setStatusMsg((err as Error).message);
    } finally {
      setSavingNotes(false);
    }
  };

  const handleInlineAddHighlight = async (item: Omit<PdfHighlight, 'id' | 'createdAt'>) => {
    const newHl: PdfHighlight = {
      ...item,
      id: `hl_${Date.now()}_${Math.random().toString(36).slice(2, 7)}`,
      createdAt: new Date().toISOString(),
    };
    const next = upsertHighlight(highlights, newHl);
    if (savedEntry) {
      await onUpdateAnnotations(paper.id, { highlights: next });
    } else {
      await onSavePaper(paper, { highlights: next });
    }
    setStatusMsg('Highlight saved to library.');
  };

  const handleDeleteHighlight = async (id: string) => {
    const next = removeHighlight(highlights, id);
    if (savedEntry) {
      await onUpdateAnnotations(paper.id, { highlights: next });
    }
  };

  return (
    <section className="flex flex-col rounded-xl border border-slate-200 bg-white overflow-hidden">
      {/* Header */}
      <div className="border-b border-slate-200 bg-slate-50/70 px-4 py-3.5">
        <div className="flex items-start justify-between gap-2">
          <div className="min-w-0">
            <div className="flex flex-wrap items-center gap-x-2 gap-y-0.5 text-[11px] font-medium text-slate-500 tabular-nums">
              <span className="font-mono font-semibold text-blue-700">
                {paper.id.startsWith('inspire:') ? paper.id : `arXiv:${paper.id}`}
              </span>
              <span>·</span>
              <span>{paper.primaryCategory}</span>
              <span>·</span>
              <span>{paper.published.slice(0, 10)}</span>
              {paper.citationCount !== undefined && (
                <>
                  <span>·</span>
                  <span className="font-mono text-slate-700">
                    {paper.citationCount} citations
                  </span>
                </>
              )}
            </div>
            <h2 className="mt-1 font-serif text-[16px] font-semibold leading-snug text-slate-900">
              {paper.title}
            </h2>
          </div>

          {onClose && (
            <button
              type="button"
              onClick={onClose}
              aria-label="Close inspection panel"
              className="shrink-0 rounded-md p-1 text-slate-400 hover:bg-slate-200/70 hover:text-slate-700"
            >
              <X className="h-4 w-4" aria-hidden="true" />
            </button>
          )}
        </div>

        {/* Action Strip */}
        <div className="mt-3 flex flex-wrap items-center gap-1.5">
          <button
            type="button"
            onClick={() => void onSavePaper(paper)}
            className={`inline-flex items-center gap-1.5 rounded-lg px-2.5 py-1.5 text-xs font-semibold transition-colors ${
              savedEntry
                ? 'border border-emerald-200 bg-emerald-50 text-emerald-800'
                : 'bg-slate-900 text-white hover:bg-slate-800'
            }`}
          >
            {savedEntry ? (
              <BookmarkCheck className="h-3.5 w-3.5" aria-hidden="true" />
            ) : (
              <Bookmark className="h-3.5 w-3.5" aria-hidden="true" />
            )}
            <span>{savedEntry ? 'In Library' : 'Save Paper'}</span>
          </button>

          <button
            type="button"
            onClick={onOpenPdfStudio}
            className="inline-flex items-center gap-1.5 rounded-lg border border-blue-200 bg-blue-50 px-2.5 py-1.5 text-xs font-semibold text-blue-800 hover:bg-blue-100"
          >
            <Maximize2 className="h-3.5 w-3.5" aria-hidden="true" />
            <span>PDF Studio</span>
          </button>

          <button
            type="button"
            onClick={() => void openSeparatePdfWindow(paper)}
            className="inline-flex items-center gap-1.5 rounded-lg border border-slate-200 bg-white px-2.5 py-1.5 text-xs font-medium text-slate-700 hover:bg-slate-50"
            title="Open interactive PDF in a separate standalone page or OS window"
          >
            <AppWindow className="h-3.5 w-3.5 text-blue-600" aria-hidden="true" />
            <span>Separate Page</span>
          </button>

          <button
            type="button"
            disabled={downloadingPdf}
            onClick={async () => {
              setDownloadingPdf(true);
              try {
                const res = await triggerPaperPdfDownload(paper);
                setStatusMsg(res.message);
              } catch (err: unknown) {
                setStatusMsg((err as Error).message);
              } finally {
                setDownloadingPdf(false);
              }
            }}
            className="inline-flex items-center gap-1 rounded-lg border border-slate-200 bg-white px-2.5 py-1.5 text-xs font-medium text-slate-700 hover:bg-slate-50 disabled:opacity-50"
          >
            <Download className="h-3.5 w-3.5" aria-hidden="true" />
            <span>{downloadingPdf ? 'Downloading...' : 'PDF'}</span>
          </button>

          <button
            type="button"
            disabled={syncingZotero}
            onClick={async () => {
              setSyncingZotero(true);
              try {
                await onPushZotero(paper);
                setStatusMsg('Synced to Zotero.');
              } catch (err: unknown) {
                setStatusMsg((err as Error).message);
              } finally {
                setSyncingZotero(false);
              }
            }}
            className="inline-flex items-center gap-1 rounded-lg border border-slate-200 bg-white px-2.5 py-1.5 text-xs font-medium text-slate-700 hover:bg-slate-50 disabled:opacity-50"
          >
            <Send className="h-3.5 w-3.5 text-amber-600" aria-hidden="true" />
            <span>{syncingZotero ? 'Syncing...' : 'Zotero'}</span>
          </button>
        </div>

        {statusMsg && (
          <p className="mt-2 font-mono text-[11px] text-emerald-700">{statusMsg}</p>
        )}
      </div>

      {/* Sub-Tabs */}
      <div className="flex border-b border-slate-200 bg-white px-4">
        {(
          [
            { id: 'overview', label: 'Overview', icon: FileText },
            { id: 'fulltext', label: 'Full Text', icon: BookOpenText },
            { id: 'pdf', label: 'PDF Preview', icon: Highlighter },
            { id: 'cite', label: `Cite (${highlights.length})`, icon: Quote },
          ] as const
        ).map((t) => {
          const Icon = t.icon;
          const active = tab === t.id;
          return (
            <button
              key={t.id}
              type="button"
              onClick={() => setTab(t.id)}
              className={`inline-flex items-center gap-1.5 border-b-2 px-3 py-2.5 text-xs font-semibold transition-colors tabular-nums ${
                active
                  ? 'border-blue-600 text-blue-700'
                  : 'border-transparent text-slate-500 hover:text-slate-800'
              }`}
            >
              <Icon className="h-3.5 w-3.5" aria-hidden="true" />
              <span>{t.label}</span>
            </button>
          );
        })}
      </div>

      {/* Body */}
      <div className="p-4">
        {tab === 'overview' && (
          <div className="space-y-4">
            <AuthorLinkList
              authors={paper.authors}
              authorDetails={paper.authorDetails}
              maxVisible={8}
              preferSource={paper.source || 'arxiv'}
              onSearchAuthorInArxiv={onSearchAuthorInArxiv}
              onSearchAuthorInInspire={onSearchAuthorInInspire}
            />

            {(paper.doi || paper.journalRef || paper.comment) && (
              <div className="space-y-1 rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-xs text-slate-600">
                {paper.journalRef && (
                  <div>
                    <span className="font-semibold text-slate-800">Journal: </span>
                    {paper.journalRef}
                  </div>
                )}
                {paper.doi && (
                  <div className="font-mono text-[11px]">
                    <span className="font-sans font-semibold text-slate-800">DOI: </span>
                    {paper.doi}
                  </div>
                )}
                {paper.comment && (
                  <div>
                    <span className="font-semibold text-slate-800">Comment: </span>
                    {paper.comment}
                  </div>
                )}
              </div>
            )}

            <div>
              <h3 className="text-[11px] font-semibold tracking-wide text-slate-500 uppercase">
                Abstract
              </h3>
              <p className="mt-1.5 font-serif text-[13px] leading-relaxed text-slate-800">
                {paper.abstract || 'No abstract returned by source.'}
              </p>
            </div>

            <div className="flex flex-wrap items-center gap-2 border-t border-slate-100 pt-3 text-xs">
              <button
                type="button"
                onClick={() => void openExternalUrl(paper.absUrl)}
                className="inline-flex items-center gap-1 rounded border border-slate-200 px-2.5 py-1 text-slate-700 hover:bg-slate-50"
              >
                <ExternalLink className="h-3 w-3" aria-hidden="true" />
                <span>Source Page</span>
              </button>
              {paper.inspireUrl && (
                <button
                  type="button"
                  onClick={() => void openExternalUrl(paper.inspireUrl!)}
                  className="inline-flex items-center gap-1 rounded border border-blue-200 bg-blue-50 px-2.5 py-1 text-blue-800 hover:bg-blue-100"
                >
                  <ExternalLink className="h-3 w-3" aria-hidden="true" />
                  <span>INSPIRE Record</span>
                </button>
              )}
            </div>

            {/* Library Tags & Notes */}
            <div className="space-y-2.5 border-t border-slate-100 pt-3">
              <div>
                <label className="block text-[11px] font-semibold tracking-wide text-slate-500 uppercase">
                  Library Tags (comma-separated)
                </label>
                <input
                  type="text"
                  value={tagsText}
                  onChange={(e) => setTagsText(e.target.value)}
                  placeholder="e.g. holography, amplitude, review"
                  className="mt-1 w-full rounded-lg border border-slate-200 px-2.5 py-1.5 text-xs text-slate-900 focus:border-blue-600 focus:outline-none"
                />
              </div>
              <div>
                <label className="block text-[11px] font-semibold tracking-wide text-slate-500 uppercase">
                  Research Notes
                </label>
                <textarea
                  rows={3}
                  value={notesText}
                  onChange={(e) => setNotesText(e.target.value)}
                  placeholder="Key equations, assumptions, or follow-up ideas..."
                  className="mt-1 w-full rounded-lg border border-slate-200 px-2.5 py-1.5 text-xs text-slate-900 focus:border-blue-600 focus:outline-none"
                />
              </div>
              <button
                type="button"
                disabled={savingNotes}
                onClick={() => void handleSaveMeta()}
                className="rounded-lg bg-slate-900 px-3 py-1.5 text-xs font-semibold text-white hover:bg-slate-800 disabled:opacity-50"
              >
                {savingNotes ? 'Saving...' : 'Save Notes & Tags'}
              </button>
            </div>
          </div>
        )}

        {tab === 'fulltext' && (
          <div className="space-y-2.5">
            {loadingText ? (
              <div className="flex items-center justify-center gap-2 py-12 text-xs text-slate-500">
                <Loader2 className="h-4 w-4 animate-spin text-blue-600" aria-hidden="true" />
                <span>Extracting readable text from arXiv HTML5 / metadata...</span>
              </div>
            ) : (
              <>
                <div className="flex items-center justify-between text-[11px] text-slate-500">
                  <span>Source: {fullText?.source || 'abstract'}</span>
                  <button
                    type="button"
                    onClick={() => setFullText(null)}
                    className="inline-flex items-center gap-1 text-blue-700 hover:underline"
                  >
                    <RotateCw className="h-3 w-3" aria-hidden="true" />
                    <span>Refresh</span>
                  </button>
                </div>
                <pre className="max-h-[480px] overflow-y-auto whitespace-pre-wrap rounded-lg border border-slate-200 bg-slate-50 p-3.5 font-serif text-xs leading-relaxed text-slate-800">
                  {fullText?.text}
                </pre>
              </>
            )}
          </div>
        )}

        {tab === 'pdf' && (
          <div className="space-y-2">
            <div className="flex flex-wrap items-center justify-between gap-1.5 rounded-lg border border-slate-200 bg-slate-50 px-2.5 py-1.5 text-xs">
              <div className="flex items-center gap-1">
                <button
                  type="button"
                  onClick={() => setPdfTool('select')}
                  className={`rounded px-2 py-1 text-[11px] font-medium ${
                    pdfTool === 'select' ? 'bg-slate-900 text-white' : 'text-slate-600 hover:bg-slate-200'
                  }`}
                >
                  Select
                </button>
                <button
                  type="button"
                  onClick={() => setPdfTool('highlight_text')}
                  className={`rounded px-2 py-1 text-[11px] font-medium ${
                    pdfTool === 'highlight_text'
                      ? 'bg-blue-600 text-white'
                      : 'text-slate-600 hover:bg-slate-200'
                  }`}
                >
                  Highlight
                </button>
                <button
                  type="button"
                  onClick={() => setPdfTool('highlight_area')}
                  className={`rounded px-2 py-1 text-[11px] font-medium ${
                    pdfTool === 'highlight_area'
                      ? 'bg-blue-600 text-white'
                      : 'text-slate-600 hover:bg-slate-200'
                  }`}
                >
                  Box Area
                </button>
                {(['amber', 'emerald', 'sky', 'rose'] as PdfHighlightColor[]).map((c) => (
                  <button
                    key={c}
                    type="button"
                    onClick={() => setPdfColor(c)}
                    className={`ml-0.5 h-3.5 w-3.5 rounded-full border ${HIGHLIGHT_PALETTE[c].swatchClass} ${
                      pdfColor === c ? 'ring-1 ring-slate-900' : 'opacity-65'
                    }`}
                  />
                ))}
              </div>

              <div className="flex items-center gap-1 font-mono text-[11px] tabular-nums">
                <button
                  type="button"
                  onClick={() => {
                    const next = Math.max(1, pdfPage - 1);
                    setPdfJump({ page: next, nonce: Date.now() });
                  }}
                  disabled={pdfPage <= 1}
                  className="rounded p-1 hover:bg-slate-200 disabled:opacity-40"
                >
                  <ChevronLeft className="h-3.5 w-3.5" aria-hidden="true" />
                </button>
                <span>
                  {pdfPage}/{pdfTotalPages || '--'}
                </span>
                <button
                  type="button"
                  onClick={() => {
                    const next = Math.min(pdfTotalPages || pdfPage + 1, pdfPage + 1);
                    setPdfJump({ page: next, nonce: Date.now() });
                  }}
                  className="rounded p-1 hover:bg-slate-200"
                >
                  <ChevronRight className="h-3.5 w-3.5" aria-hidden="true" />
                </button>
                <button
                  type="button"
                  onClick={() => setPdfZoom((z) => Math.max(0.7, z - 0.15))}
                  className="rounded p-1 hover:bg-slate-200"
                >
                  <ZoomOut className="h-3.5 w-3.5" aria-hidden="true" />
                </button>
                <button
                  type="button"
                  onClick={() => setPdfZoom((z) => Math.min(1.8, z + 0.15))}
                  className="rounded p-1 hover:bg-slate-200"
                >
                  <ZoomIn className="h-3.5 w-3.5" aria-hidden="true" />
                </button>
                <button
                  type="button"
                  onClick={() => setPdfReloadNonce((n) => n + 1)}
                  className="rounded p-1 hover:bg-slate-200"
                  title="Reload PDF"
                >
                  <RotateCw className="h-3.5 w-3.5" aria-hidden="true" />
                </button>
              </div>
            </div>

            <div className="h-[460px] overflow-hidden rounded-lg border border-slate-200">
              <PdfCanvasViewer
                paper={paper}
                externalFallbackUrl={paper.pdfUrl}
                highlights={highlights}
                toolMode={pdfTool}
                activeColor={pdfColor}
                zoom={pdfZoom}
                reloadNonce={pdfReloadNonce}
                jumpToPage={pdfJump}
                compact
                onTotalPagesChange={setPdfTotalPages}
                onCurrentPageChange={setPdfPage}
                onAddHighlight={(item) => void handleInlineAddHighlight(item)}
              />
            </div>
          </div>
        )}

        {tab === 'cite' && (
          <div className="space-y-4">
            <div>
              <div className="flex items-center justify-between">
                <span className="text-[11px] font-semibold tracking-wide text-slate-500 uppercase">
                  BibTeX
                </span>
                <button
                  type="button"
                  onClick={async () => {
                    await navigator.clipboard.writeText(paperToBibtex(paper));
                    setCopiedCite('bib');
                    setTimeout(() => setCopiedCite(null), 1500);
                  }}
                  className="inline-flex items-center gap-1 rounded border border-slate-200 px-2 py-0.5 text-[11px] font-medium text-slate-700 hover:bg-slate-50"
                >
                  {copiedCite === 'bib' ? (
                    <Check className="h-3 w-3 text-emerald-700" aria-hidden="true" />
                  ) : (
                    <Copy className="h-3 w-3" aria-hidden="true" />
                  )}
                  <span>{copiedCite === 'bib' ? 'Copied' : 'Copy BibTeX'}</span>
                </button>
              </div>
              <pre className="mt-1.5 max-h-40 overflow-auto rounded-lg border border-slate-200 bg-slate-50 p-2.5 font-mono text-[11px] text-slate-700">
                {paperToBibtex(paper)}
              </pre>
            </div>

            <div>
              <div className="flex items-center justify-between">
                <span className="text-[11px] font-semibold tracking-wide text-slate-500 uppercase">
                  RIS
                </span>
                <button
                  type="button"
                  onClick={async () => {
                    await navigator.clipboard.writeText(paperToRis(paper));
                    setCopiedCite('ris');
                    setTimeout(() => setCopiedCite(null), 1500);
                  }}
                  className="inline-flex items-center gap-1 rounded border border-slate-200 px-2 py-0.5 text-[11px] font-medium text-slate-700 hover:bg-slate-50"
                >
                  {copiedCite === 'ris' ? (
                    <Check className="h-3 w-3 text-emerald-700" aria-hidden="true" />
                  ) : (
                    <Copy className="h-3 w-3" aria-hidden="true" />
                  )}
                  <span>{copiedCite === 'ris' ? 'Copied' : 'Copy RIS'}</span>
                </button>
              </div>
              <pre className="mt-1.5 max-h-36 overflow-auto rounded-lg border border-slate-200 bg-slate-50 p-2.5 font-mono text-[11px] text-slate-700">
                {paperToRis(paper)}
              </pre>
            </div>

            {highlights.length > 0 && (
              <div className="border-t border-slate-100 pt-3">
                <div className="flex items-center justify-between">
                  <span className="text-[11px] font-semibold tracking-wide text-slate-500 uppercase tabular-nums">
                    Saved Highlights ({highlights.length})
                  </span>
                  <button
                    type="button"
                    onClick={async () => {
                      await navigator.clipboard.writeText(
                        formatHighlightsMarkdown(paper, highlights)
                      );
                      setCopiedCite('md');
                      setTimeout(() => setCopiedCite(null), 1500);
                    }}
                    className="inline-flex items-center gap-1 rounded border border-slate-200 px-2 py-0.5 text-[11px] font-medium text-slate-700 hover:bg-slate-50"
                  >
                    {copiedCite === 'md' ? (
                      <Check className="h-3 w-3 text-emerald-700" aria-hidden="true" />
                    ) : (
                      <Copy className="h-3 w-3" aria-hidden="true" />
                    )}
                    <span>{copiedCite === 'md' ? 'Copied' : 'Copy Markdown'}</span>
                  </button>
                </div>
                <ul className="mt-2 space-y-2">
                  {highlights.map((h) => (
                    <li
                      key={h.id}
                      className="flex items-start justify-between gap-2 rounded-lg border border-slate-200 bg-slate-50/70 p-2 text-xs"
                    >
                      <div>
                        <span className="font-mono text-[10px] font-semibold text-slate-500 tabular-nums">
                          Page {h.page}
                        </span>
                        <p className="mt-0.5 font-serif text-slate-800">&ldquo;{h.quote}&rdquo;</p>
                      </div>
                      <button
                        type="button"
                        onClick={() => void handleDeleteHighlight(h.id)}
                        className="shrink-0 rounded p-1 text-slate-400 hover:bg-rose-50 hover:text-rose-700"
                      >
                        <Trash2 className="h-3.5 w-3.5" aria-hidden="true" />
                      </button>
                    </li>
                  ))}
                </ul>
              </div>
            )}
          </div>
        )}
      </div>
    </section>
  );
}
