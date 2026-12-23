import { useCallback, useEffect, useState, type FormEvent } from 'react';
import {
  AppWindow,
  Bookmark,
  BookmarkCheck,
  Calendar,
  ChevronLeft,
  ChevronRight,
  Loader2,
  Maximize2,
  RefreshCw,
  Search,
  SlidersHorizontal,
} from 'lucide-react';
import {
  browseArxivMailing,
  openSeparatePdfWindow,
  resolveAuthorProfiles,
  searchArxivPapers,
} from '../client/api';
import { ARXIV_CATEGORIES } from '../shared/constants';
import type {
  ArxivBrowseSection,
  ArxivFeedScope,
  ArxivPaper,
  ArxivSearchField,
  ArxivSearchResult,
  ArxivSortBy,
  ArxivSortOrder,
  AuthorResolution,
  PdfHighlight,
  SavedPaper,
} from '../shared/types';
import { AuthorLinkList } from './AuthorLinkList';
import { AuthorProfileBanner } from './AuthorProfileBanner';
import { PaperReaderPanel } from './PaperReaderPanel';

interface SearchWorkspaceProps {
  libraryMap: Map<string, SavedPaper>;
  externalAuthorSearch?: { name: string; nonce: number } | null;
  onSavePaper: (
    paper: ArxivPaper,
    opts?: { tags?: string[]; notes?: string; highlights?: PdfHighlight[] }
  ) => Promise<void>;
  onUpdateAnnotations: (
    id: string,
    patch: { tags?: string[]; notes?: string; highlights?: PdfHighlight[] }
  ) => Promise<void>;
  onPushZotero: (paper: ArxivPaper) => Promise<void>;
  onOpenPdfStudio: (paper: ArxivPaper) => void;
  onSearchAuthorInInspire: (authorName: string, inspireRecid?: string) => void;
}

export function SearchWorkspace({
  libraryMap,
  externalAuthorSearch,
  onSavePaper,
  onUpdateAnnotations,
  onPushZotero,
  onOpenPdfStudio,
  onSearchAuthorInInspire,
}: SearchWorkspaceProps) {
  const [scope, setScope] = useState<ArxivFeedScope>('search');
  const [browseSection, setBrowseSection] = useState<ArxivBrowseSection>('all');
  const [query, setQuery] = useState('');
  const [field, setField] = useState<ArxivSearchField>('all');
  const [category, setCategory] = useState('hep-th');
  const [dateFrom, setDateFrom] = useState('');
  const [dateTo, setDateTo] = useState('');
  const [sortBy, setSortBy] = useState<ArxivSortBy>('submittedDate');
  const [sortOrder, setSortOrder] = useState<ArxivSortOrder>('descending');
  const [start, setStart] = useState(0);
  const [maxResults, setMaxResults] = useState(15);
  const [showFilters, setShowFilters] = useState(false);

  const [result, setResult] = useState<ArxivSearchResult | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [selectedPaper, setSelectedPaper] = useState<ArxivPaper | null>(null);

  const [authorBanner, setAuthorBanner] = useState<{
    name: string;
    loading: boolean;
    resolution: AuthorResolution | null;
  } | null>(null);

  const executeFetch = useCallback(
    async (opts?: {
      nextScope?: ArxivFeedScope;
      nextQuery?: string;
      nextField?: ArxivSearchField;
      nextCategory?: string;
      nextStart?: number;
      nextSection?: ArxivBrowseSection;
    }) => {
      const s = opts?.nextScope ?? scope;
      const q = opts?.nextQuery ?? query;
      const f = opts?.nextField ?? field;
      const cat = opts?.nextCategory ?? category;
      const st = opts?.nextStart ?? start;
      const sec = opts?.nextSection ?? browseSection;

      setLoading(true);
      setError(null);
      try {
        let data: ArxivSearchResult;
        if (s === 'search') {
          data = await searchArxivPapers({
            query: q,
            field: f,
            categories: cat ? [cat] : [],
            dateFrom,
            dateTo,
            sortBy,
            sortOrder,
            start: st,
            maxResults,
          });
        } else {
          data = await browseArxivMailing({
            category: cat || 'hep-th',
            mode: s,
            section: sec,
            filterText: q,
            maxResults: Math.max(maxResults, 25),
          });
        }
        setResult(data);
        if (data.papers.length > 0) {
          setSelectedPaper((prev) =>
            prev && data.papers.some((p) => p.id === prev.id) ? prev : data.papers[0]
          );
        }
      } catch (err: unknown) {
        setError((err as Error).message || 'Failed to query arXiv.');
      } finally {
        setLoading(false);
      }
    },
    [scope, query, field, category, start, browseSection, dateFrom, dateTo, sortBy, sortOrder, maxResults]
  );

  useEffect(() => {
    void executeFetch();
    // Initial feed load on mount
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const triggerAuthorSearch = useCallback(
    async (authorName: string) => {
      setScope('search');
      setField('au');
      setQuery(authorName);
      setCategory('');
      setStart(0);
      setAuthorBanner({ name: authorName, loading: true, resolution: null });
      void executeFetch({
        nextScope: 'search',
        nextQuery: authorName,
        nextField: 'au',
        nextCategory: '',
        nextStart: 0,
      });
      try {
        const res = await resolveAuthorProfiles(authorName);
        setAuthorBanner({ name: authorName, loading: false, resolution: res });
      } catch {
        setAuthorBanner((prev) => (prev ? { ...prev, loading: false } : null));
      }
    },
    [executeFetch]
  );

  useEffect(() => {
    if (externalAuthorSearch?.name) {
      void triggerAuthorSearch(externalAuthorSearch.name);
    }
  }, [externalAuthorSearch, triggerAuthorSearch]);

  const handleSubmit = (e: FormEvent) => {
    e.preventDefault();
    setStart(0);
    if (field !== 'au') setAuthorBanner(null);
    void executeFetch({ nextStart: 0 });
  };

  const switchScope = (next: ArxivFeedScope) => {
    setScope(next);
    setStart(0);
    if (next !== 'search' && !category) setCategory('hep-th');
    void executeFetch({
      nextScope: next,
      nextCategory: next !== 'search' && !category ? 'hep-th' : category,
      nextStart: 0,
    });
  };

  return (
    <div className="space-y-4">
      {/* Unified Search & Mailing List Toolbar */}
      <div className="rounded-xl border border-slate-200 bg-white p-4">
        <div className="flex flex-wrap items-center justify-between gap-3 border-b border-slate-100 pb-3">
          <div>
            <h1 className="text-base font-semibold tracking-tight text-slate-900">
              arXiv Preprints &amp; Mailing Lists
            </h1>
            <p className="text-xs text-slate-500">
              Query the Atom API or inspect live daily announcements with automatic abstract enrichment.
            </p>
          </div>

          <div
            role="group"
            aria-label="arXiv feed scope"
            className="inline-flex rounded-lg border border-slate-200 bg-slate-100 p-0.5"
          >
            {(
              [
                { id: 'search', label: 'Search' },
                { id: 'new', label: "Today's /new" },
                { id: 'recent', label: 'Recent 5d' },
                { id: 'current', label: 'Current Month' },
              ] as const
            ).map((item) => (
              <button
                key={item.id}
                type="button"
                onClick={() => switchScope(item.id)}
                className={`rounded-md px-3 py-1.5 text-xs font-semibold transition-colors ${
                  scope === item.id
                    ? 'bg-white text-slate-900 shadow-xs'
                    : 'text-slate-600 hover:text-slate-900'
                }`}
              >
                {item.label}
              </button>
            ))}
          </div>
        </div>

        <form onSubmit={handleSubmit} className="mt-3 space-y-3">
          <div className="flex flex-wrap items-center gap-2">
            {scope === 'search' && (
              <select
                aria-label="Search field"
                value={field}
                onChange={(e) => setField(e.target.value as ArxivSearchField)}
                className="rounded-lg border border-slate-200 bg-slate-50 px-2.5 py-2 text-xs font-medium text-slate-800 focus:border-blue-600 focus:outline-none"
              >
                <option value="all">All Fields</option>
                <option value="ti">Title</option>
                <option value="au">Author</option>
                <option value="abs">Abstract</option>
                <option value="id">arXiv ID</option>
              </select>
            )}

            <div className="relative min-w-[220px] flex-1">
              <Search
                className="pointer-events-none absolute top-1/2 left-3 h-4 w-4 -translate-y-1/2 text-slate-400"
                aria-hidden="true"
              />
              <input
                type="text"
                value={query}
                onChange={(e) => setQuery(e.target.value)}
                placeholder={
                  scope === 'search'
                    ? 'Keywords, author name, title phrase, or arXiv ID...'
                    : 'Filter mailing list titles, authors, or IDs...'
                }
                className="w-full rounded-lg border border-slate-200 bg-white py-2 pr-3 pl-9 text-xs text-slate-900 focus:border-blue-600 focus:outline-none"
              />
            </div>

            <select
              aria-label="arXiv category"
              value={category}
              onChange={(e) => {
                const nextCat = e.target.value;
                setCategory(nextCat);
                setStart(0);
                void executeFetch({ nextCategory: nextCat, nextStart: 0 });
              }}
              className="rounded-lg border border-slate-200 bg-white px-2.5 py-2 text-xs font-medium text-slate-800 focus:border-blue-600 focus:outline-none"
            >
              {scope === 'search' && <option value="">All Categories</option>}
              {ARXIV_CATEGORIES.map((c) => (
                <option key={c.code} value={c.code}>
                  {c.code} — {c.label}
                </option>
              ))}
            </select>

            {scope !== 'search' && (
              <select
                aria-label="Listing section"
                value={browseSection}
                onChange={(e) => {
                  const sec = e.target.value as ArxivBrowseSection;
                  setBrowseSection(sec);
                  void executeFetch({ nextSection: sec });
                }}
                className="rounded-lg border border-slate-200 bg-white px-2.5 py-2 text-xs font-medium text-slate-800 focus:border-blue-600 focus:outline-none"
              >
                <option value="all">All Sections</option>
                <option value="new">New Submissions</option>
                <option value="cross">Cross-lists</option>
                <option value="replacement">Replacements</option>
              </select>
            )}

            <button
              type="button"
              onClick={() => setShowFilters((v) => !v)}
              className={`inline-flex items-center gap-1.5 rounded-lg border px-3 py-2 text-xs font-medium ${
                showFilters
                  ? 'border-blue-300 bg-blue-50 text-blue-800'
                  : 'border-slate-200 bg-white text-slate-700 hover:bg-slate-50'
              }`}
            >
              <SlidersHorizontal className="h-3.5 w-3.5" aria-hidden="true" />
              <span>Filters</span>
            </button>

            <button
              type="submit"
              disabled={loading}
              className="inline-flex items-center gap-1.5 rounded-lg bg-slate-900 px-4 py-2 text-xs font-semibold text-white hover:bg-slate-800 disabled:opacity-50"
            >
              {loading ? (
                <Loader2 className="h-3.5 w-3.5 animate-spin" aria-hidden="true" />
              ) : (
                <RefreshCw className="h-3.5 w-3.5" aria-hidden="true" />
              )}
              <span>{scope === 'search' ? 'Search' : 'Fetch Feed'}</span>
            </button>
          </div>

          {showFilters && (
            <div className="grid grid-cols-2 gap-3 rounded-lg border border-slate-200 bg-slate-50/70 p-3 sm:grid-cols-5">
              <div>
                <label className="flex items-center gap-1 text-[11px] font-medium text-slate-600">
                  <Calendar className="h-3 w-3" aria-hidden="true" />
                  <span>From Date</span>
                </label>
                <input
                  type="date"
                  value={dateFrom}
                  onChange={(e) => setDateFrom(e.target.value)}
                  className="mt-1 w-full rounded-md border border-slate-200 bg-white px-2 py-1 text-xs"
                />
              </div>
              <div>
                <label className="flex items-center gap-1 text-[11px] font-medium text-slate-600">
                  <Calendar className="h-3 w-3" aria-hidden="true" />
                  <span>To Date</span>
                </label>
                <input
                  type="date"
                  value={dateTo}
                  onChange={(e) => setDateTo(e.target.value)}
                  className="mt-1 w-full rounded-md border border-slate-200 bg-white px-2 py-1 text-xs"
                />
              </div>
              <div>
                <label className="block text-[11px] font-medium text-slate-600">Sort By</label>
                <select
                  value={sortBy}
                  onChange={(e) => setSortBy(e.target.value as ArxivSortBy)}
                  className="mt-1 w-full rounded-md border border-slate-200 bg-white px-2 py-1 text-xs"
                >
                  <option value="submittedDate">Submitted Date</option>
                  <option value="lastUpdatedDate">Last Updated</option>
                  <option value="relevance">Relevance</option>
                </select>
              </div>
              <div>
                <label className="block text-[11px] font-medium text-slate-600">Order</label>
                <select
                  value={sortOrder}
                  onChange={(e) => setSortOrder(e.target.value as ArxivSortOrder)}
                  className="mt-1 w-full rounded-md border border-slate-200 bg-white px-2 py-1 text-xs"
                >
                  <option value="descending">Newest First</option>
                  <option value="ascending">Oldest First</option>
                </select>
              </div>
              <div>
                <label className="block text-[11px] font-medium text-slate-600">Per Page</label>
                <select
                  value={maxResults}
                  onChange={(e) => setMaxResults(Number(e.target.value))}
                  className="mt-1 w-full rounded-md border border-slate-200 bg-white px-2 py-1 text-xs"
                >
                  <option value={15}>15</option>
                  <option value={30}>30</option>
                  <option value={50}>50</option>
                  <option value={100}>100</option>
                </select>
              </div>
            </div>
          )}
        </form>
      </div>

      {authorBanner && (
        <AuthorProfileBanner
          authorName={authorBanner.name}
          resolution={authorBanner.resolution}
          loading={authorBanner.loading}
          onDismiss={() => setAuthorBanner(null)}
        />
      )}

      {error && (
        <div className="rounded-xl border border-rose-200 bg-rose-50 px-4 py-3 text-xs font-medium text-rose-800">
          {error}
        </div>
      )}

      {/* Results Split Pane */}
      <div className="grid grid-cols-1 gap-5 lg:grid-cols-12 lg:items-start">
        <div className="space-y-3 lg:col-span-7">
          <div className="flex flex-wrap items-center justify-between gap-2 px-1 text-xs text-slate-500">
            <span className="tabular-nums">
              {loading
                ? 'Fetching live preprints...'
                : result
                  ? `${result.papers.length} shown of ${result.totalResults.toLocaleString()} result(s)`
                  : 'Ready'}
              {result?.browseMeta?.mailingLabel ? ` · ${result.browseMeta.mailingLabel}` : ''}
            </span>

            {scope === 'search' && result && result.totalResults > maxResults && (
              <div className="flex items-center gap-1.5 tabular-nums">
                <button
                  type="button"
                  disabled={start === 0 || loading}
                  onClick={() => {
                    const prev = Math.max(0, start - maxResults);
                    setStart(prev);
                    void executeFetch({ nextStart: prev });
                  }}
                  className="inline-flex items-center gap-1 rounded-md border border-slate-200 bg-white px-2 py-1 text-xs font-medium text-slate-700 hover:bg-slate-50 disabled:opacity-40"
                >
                  <ChevronLeft className="h-3.5 w-3.5" aria-hidden="true" />
                  <span>Prev</span>
                </button>
                <span className="font-mono text-[11px] text-slate-600">
                  Page {Math.floor(start / maxResults) + 1}
                </span>
                <button
                  type="button"
                  disabled={start + maxResults >= result.totalResults || loading}
                  onClick={() => {
                    const next = start + maxResults;
                    setStart(next);
                    void executeFetch({ nextStart: next });
                  }}
                  className="inline-flex items-center gap-1 rounded-md border border-slate-200 bg-white px-2 py-1 text-xs font-medium text-slate-700 hover:bg-slate-50 disabled:opacity-40"
                >
                  <span>Next</span>
                  <ChevronRight className="h-3.5 w-3.5" aria-hidden="true" />
                </button>
              </div>
            )}
          </div>

          <div className="divide-y divide-slate-200 rounded-xl border border-slate-200 bg-white overflow-hidden">
            {loading && !result?.papers.length ? (
              <div className="flex items-center justify-center gap-2 py-16 text-xs text-slate-500">
                <Loader2 className="h-5 w-5 animate-spin text-blue-600" aria-hidden="true" />
                <span>Querying arXiv...</span>
              </div>
            ) : !result?.papers.length ? (
              <div className="py-14 text-center text-xs text-slate-500">
                No papers matched this query. Try broadening your category or keywords.
              </div>
            ) : (
              result.papers.map((paper) => {
                const isSelected = selectedPaper?.id === paper.id;
                const isSaved = libraryMap.has(paper.id);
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
                        <span>{paper.published.slice(0, 10)}</span>
                        {paper.listingSection && (
                          <>
                            <span>·</span>
                            <span className="uppercase tracking-wide text-slate-600">
                              {paper.listingSection}
                            </span>
                          </>
                        )}
                      </div>

                      <div className="flex items-center gap-1">
                        <button
                          type="button"
                          onClick={() => setSelectedPaper(paper)}
                          className="rounded-md border border-slate-200 bg-white px-2 py-1 text-[11px] font-semibold text-slate-700 hover:bg-slate-100"
                        >
                          Inspect
                        </button>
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
                          onClick={() => void onSavePaper(paper)}
                          aria-label={isSaved ? 'Saved in library' : 'Save to library'}
                          className={`rounded-md border p-1 ${
                            isSaved
                              ? 'border-emerald-200 bg-emerald-50 text-emerald-700'
                              : 'border-slate-200 bg-white text-slate-500 hover:bg-slate-100 hover:text-slate-900'
                          }`}
                        >
                          {isSaved ? (
                            <BookmarkCheck className="h-3.5 w-3.5" aria-hidden="true" />
                          ) : (
                            <Bookmark className="h-3.5 w-3.5" aria-hidden="true" />
                          )}
                        </button>
                      </div>
                    </div>

                    <button
                      type="button"
                      onClick={() => setSelectedPaper(paper)}
                      className="mt-1.5 block text-left font-serif text-[15px] font-semibold leading-snug text-slate-900 hover:text-blue-700"
                    >
                      {paper.title}
                    </button>

                    <AuthorLinkList
                      authors={paper.authors}
                      maxVisible={5}
                      onSearchAuthorInArxiv={(name) => void triggerAuthorSearch(name)}
                      onSearchAuthorInInspire={onSearchAuthorInInspire}
                      className="mt-1.5"
                    />

                    {paper.abstract && (
                      <p className="mt-2 line-clamp-2 text-xs leading-relaxed text-slate-600">
                        {paper.abstract}
                      </p>
                    )}
                  </article>
                );
              })
            )}
          </div>
        </div>

        <div className="lg:sticky lg:top-20 lg:col-span-5">
          {selectedPaper ? (
            <PaperReaderPanel
              paper={selectedPaper}
              savedEntry={libraryMap.get(selectedPaper.id)}
              onSavePaper={onSavePaper}
              onUpdateAnnotations={onUpdateAnnotations}
              onPushZotero={onPushZotero}
              onOpenPdfStudio={() => onOpenPdfStudio(selectedPaper)}
              onSearchAuthorInArxiv={(name) => void triggerAuthorSearch(name)}
              onSearchAuthorInInspire={onSearchAuthorInInspire}
            />
          ) : (
            <div className="rounded-xl border border-dashed border-slate-200 bg-white p-8 text-center text-xs text-slate-500">
              Select a paper on the left to inspect metadata, full text, citations, or interactive PDF pages.
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
