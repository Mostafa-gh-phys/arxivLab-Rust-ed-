import { useCallback, useEffect, useState, type FormEvent } from 'react';
import {
  AppWindow,
  Atom,
  BookOpen,
  Bookmark,
  BookmarkCheck,
  Briefcase,
  Building2,
  Calendar,
  ExternalLink,
  Loader2,
  Mail,
  MapPin,
  Maximize2,
  Search,
} from 'lucide-react';
import {
  openExternalUrl,
  openSeparatePdfWindow,
  resolveAuthorProfiles,
  searchInspireJobs,
  searchInspireLiterature,
} from '../client/api';
import {
  INSPIRE_DOC_TYPES,
  INSPIRE_JOB_CATEGORIES,
  INSPIRE_JOB_RANKS,
  INSPIRE_JOB_REGIONS,
  INSPIRE_SUBJECTS,
} from '../shared/constants';
import type {
  ArxivPaper,
  AuthorResolution,
  InspireJob,
  InspireJobsResult,
  InspireJobStatus,
  InspireLiteratureResult,
  InspireSearchField,
  InspireSortBy,
  PdfHighlight,
  SavedPaper,
} from '../shared/types';
import { AuthorLinkList } from './AuthorLinkList';
import { AuthorProfileBanner } from './AuthorProfileBanner';
import { PaperReaderPanel } from './PaperReaderPanel';

interface InspireWorkspaceProps {
  libraryMap: Map<string, SavedPaper>;
  externalAuthorSearch?: { name: string; inspireRecid?: string; nonce: number } | null;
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
  onSearchAuthorInArxiv: (authorName: string) => void;
}

export function InspireWorkspace({
  libraryMap,
  externalAuthorSearch,
  onSavePaper,
  onUpdateAnnotations,
  onPushZotero,
  onOpenPdfStudio,
  onSearchAuthorInArxiv,
}: InspireWorkspaceProps) {
  const [subTab, setSubTab] = useState<'literature' | 'jobs'>('literature');

  // Literature state
  const [litQuery, setLitQuery] = useState('');
  const [litField, setLitField] = useState<InspireSearchField>('all');
  const [docType, setDocType] = useState('');
  const [subject, setSubject] = useState('');
  const [yearFrom, setYearFrom] = useState('');
  const [yearTo, setYearTo] = useState('');
  const [minCitations, setMinCitations] = useState(0);
  const [sortBy, setSortBy] = useState<InspireSortBy>('mostrecent');
  const [litResult, setLitResult] = useState<InspireLiteratureResult | null>(null);
  const [litLoading, setLitLoading] = useState(false);
  const [litError, setLitError] = useState<string | null>(null);
  const [selectedPaper, setSelectedPaper] = useState<ArxivPaper | null>(null);
  const [authorBanner, setAuthorBanner] = useState<{
    name: string;
    loading: boolean;
    resolution: AuthorResolution | null;
  } | null>(null);

  // Jobs state
  const [jobQuery, setJobQuery] = useState('');
  const [jobStatus, setJobStatus] = useState<InspireJobStatus>('open');
  const [jobRank, setJobRank] = useState('');
  const [jobRegion, setJobRegion] = useState('');
  const [jobCategory, setJobCategory] = useState('');
  const [jobsResult, setJobsResult] = useState<InspireJobsResult | null>(null);
  const [jobsLoading, setJobsLoading] = useState(false);
  const [jobsError, setJobsError] = useState<string | null>(null);
  const [selectedJob, setSelectedJob] = useState<InspireJob | null>(null);

  const runLitSearch = useCallback(
    async (overrides?: { query?: string; field?: InspireSearchField }) => {
      setLitLoading(true);
      setLitError(null);
      try {
        const res = await searchInspireLiterature({
          query: overrides?.query ?? litQuery,
          field: overrides?.field ?? litField,
          documentType: docType,
          subject,
          yearFrom,
          yearTo,
          minCitations,
          sortBy,
          size: 20,
        });
        setLitResult(res);
        if (res.papers.length > 0) {
          setSelectedPaper((prev) =>
            prev && res.papers.some((p) => p.id === prev.id) ? prev : res.papers[0]
          );
        }
      } catch (err: unknown) {
        setLitError((err as Error).message || 'INSPIRE-HEP Literature query failed.');
      } finally {
        setLitLoading(false);
      }
    },
    [litQuery, litField, docType, subject, yearFrom, yearTo, minCitations, sortBy]
  );

  const runJobsSearch = useCallback(
    async (overrides?: {
      status?: InspireJobStatus;
      rank?: string;
      region?: string;
      category?: string;
    }) => {
      setJobsLoading(true);
      setJobsError(null);
      try {
        const res = await searchInspireJobs({
          query: jobQuery,
          status: overrides?.status ?? jobStatus,
          rank: overrides?.rank ?? jobRank,
          region: overrides?.region ?? jobRegion,
          category: overrides?.category ?? jobCategory,
          size: 25,
        });
        setJobsResult(res);
        if (res.jobs.length > 0) {
          setSelectedJob((prev) =>
            prev && res.jobs.some((j) => j.id === prev.id) ? prev : res.jobs[0]
          );
        } else {
          setSelectedJob(null);
        }
      } catch (err: unknown) {
        setJobsError((err as Error).message || 'INSPIRE-HEP Jobs query failed.');
      } finally {
        setJobsLoading(false);
      }
    },
    [jobQuery, jobStatus, jobRank, jobRegion, jobCategory]
  );

  useEffect(() => {
    void runLitSearch();
    void runJobsSearch();
    // Initial load for both INSPIRE Literature and Jobs
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const triggerAuthorSearch = useCallback(
    async (name: string, inspireRecid?: string) => {
      setSubTab('literature');
      setLitField('author');
      const queryVal = inspireRecid ? `authors.recid:${inspireRecid}` : name;
      setLitQuery(queryVal);
      setAuthorBanner({ name, loading: true, resolution: null });
      void runLitSearch({ query: queryVal, field: 'author' });
      try {
        const res = await resolveAuthorProfiles(name, inspireRecid);
        setAuthorBanner({ name, loading: false, resolution: res });
      } catch {
        setAuthorBanner((prev) => (prev ? { ...prev, loading: false } : null));
      }
    },
    [runLitSearch]
  );

  useEffect(() => {
    if (externalAuthorSearch?.name) {
      void triggerAuthorSearch(externalAuthorSearch.name, externalAuthorSearch.inspireRecid);
    }
  }, [externalAuthorSearch, triggerAuthorSearch]);

  const handleLitSubmit = (e: FormEvent) => {
    e.preventDefault();
    if (litField !== 'author') setAuthorBanner(null);
    void runLitSearch();
  };

  const handleJobsSubmit = (e: FormEvent) => {
    e.preventDefault();
    void runJobsSearch();
  };

  return (
    <div className="space-y-4">
      {/* INSPIRE Header & Switcher */}
      <div className="rounded-xl border border-slate-200 bg-white p-4">
        <div className="flex flex-wrap items-center justify-between gap-3 border-b border-slate-100 pb-3">
          <div className="flex items-center gap-2.5">
            <Atom className="h-5 w-5 text-blue-600" aria-hidden="true" />
            <div>
              <h1 className="text-base font-semibold tracking-tight text-slate-900">
                INSPIRE-HEP Research &amp; Physics Jobs
              </h1>
              <p className="text-xs text-slate-500">
                Citation-ranked high-energy physics literature, author disambiguation, and academic job openings.
              </p>
            </div>
          </div>

          <div
            role="group"
            aria-label="INSPIRE-HEP section"
            className="inline-flex rounded-lg border border-slate-200 bg-slate-100 p-0.5"
          >
            <button
              type="button"
              onClick={() => setSubTab('literature')}
              className={`inline-flex items-center gap-1.5 rounded-md px-3 py-1.5 text-xs font-semibold transition-colors ${
                subTab === 'literature'
                  ? 'bg-white text-slate-900 shadow-xs'
                  : 'text-slate-600 hover:text-slate-900'
              }`}
            >
              <BookOpen className="h-3.5 w-3.5" aria-hidden="true" />
              <span>Literature</span>
            </button>
            <button
              type="button"
              onClick={() => setSubTab('jobs')}
              className={`inline-flex items-center gap-1.5 rounded-md px-3 py-1.5 text-xs font-semibold transition-colors tabular-nums ${
                subTab === 'jobs'
                  ? 'bg-white text-slate-900 shadow-xs'
                  : 'text-slate-600 hover:text-slate-900'
              }`}
            >
              <Briefcase className="h-3.5 w-3.5" aria-hidden="true" />
              <span>Jobs Board</span>
              {jobsResult && (
                <span className="rounded bg-slate-200/80 px-1.5 font-mono text-[10px] text-slate-700">
                  {jobsResult.totalResults}
                </span>
              )}
            </button>
          </div>
        </div>

        {subTab === 'literature' ? (
          <form onSubmit={handleLitSubmit} className="mt-3 space-y-2.5">
            <div className="flex flex-wrap items-center gap-2">
              <select
                value={litField}
                onChange={(e) => setLitField(e.target.value as InspireSearchField)}
                className="rounded-lg border border-slate-200 bg-slate-50 px-2.5 py-2 text-xs font-medium text-slate-800"
              >
                <option value="all">All / SPIRES Query</option>
                <option value="title">Title</option>
                <option value="author">Author</option>
                <option value="abstract">Abstract</option>
                <option value="eprint">arXiv Eprint</option>
                <option value="collaboration">Collaboration</option>
              </select>

              <div className="relative min-w-[220px] flex-1">
                <Search
                  className="pointer-events-none absolute top-1/2 left-3 h-4 w-4 -translate-y-1/2 text-slate-400"
                  aria-hidden="true"
                />
                <input
                  type="text"
                  value={litQuery}
                  onChange={(e) => setLitQuery(e.target.value)}
                  placeholder="e.g. Maldacena, a Witten, AdS/CFT, 2401.12345..."
                  className="w-full rounded-lg border border-slate-200 bg-white py-2 pr-3 pl-9 text-xs text-slate-900 focus:border-blue-600 focus:outline-none"
                />
              </div>

              <button
                type="submit"
                disabled={litLoading}
                className="inline-flex items-center gap-1.5 rounded-lg bg-slate-900 px-4 py-2 text-xs font-semibold text-white hover:bg-slate-800 disabled:opacity-50"
              >
                {litLoading && <Loader2 className="h-3.5 w-3.5 animate-spin" aria-hidden="true" />}
                <span>Search Literature</span>
              </button>
            </div>

            <div className="grid grid-cols-2 gap-2 sm:grid-cols-6">
              <select
                value={docType}
                onChange={(e) => setDocType(e.target.value)}
                className="rounded-lg border border-slate-200 bg-slate-50 px-2 py-1.5 text-xs"
              >
                {INSPIRE_DOC_TYPES.map((d) => (
                  <option key={d.value} value={d.value}>
                    {d.label}
                  </option>
                ))}
              </select>
              <select
                value={subject}
                onChange={(e) => setSubject(e.target.value)}
                className="rounded-lg border border-slate-200 bg-slate-50 px-2 py-1.5 text-xs"
              >
                {INSPIRE_SUBJECTS.map((s) => (
                  <option key={s.value} value={s.value}>
                    {s.label}
                  </option>
                ))}
              </select>
              <input
                type="text"
                value={yearFrom}
                onChange={(e) => setYearFrom(e.target.value)}
                placeholder="Year from"
                className="rounded-lg border border-slate-200 bg-white px-2.5 py-1.5 text-xs"
              />
              <input
                type="text"
                value={yearTo}
                onChange={(e) => setYearTo(e.target.value)}
                placeholder="Year to"
                className="rounded-lg border border-slate-200 bg-white px-2.5 py-1.5 text-xs"
              />
              <input
                type="number"
                min={0}
                value={minCitations || ''}
                onChange={(e) => setMinCitations(Number(e.target.value) || 0)}
                placeholder="Min citations"
                className="rounded-lg border border-slate-200 bg-white px-2.5 py-1.5 text-xs tabular-nums"
              />
              <select
                value={sortBy}
                onChange={(e) => setSortBy(e.target.value as InspireSortBy)}
                className="rounded-lg border border-slate-200 bg-slate-50 px-2 py-1.5 text-xs"
              >
                <option value="mostrecent">Most Recent</option>
                <option value="mostcited">Most Cited</option>
                <option value="bestmatch">Best Match</option>
              </select>
            </div>
          </form>
        ) : (
          <form onSubmit={handleJobsSubmit} className="mt-3 space-y-2.5">
            <div className="flex flex-wrap items-center gap-2">
              <div className="relative min-w-[220px] flex-1">
                <Search
                  className="pointer-events-none absolute top-1/2 left-3 h-4 w-4 -translate-y-1/2 text-slate-400"
                  aria-hidden="true"
                />
                <input
                  type="text"
                  value={jobQuery}
                  onChange={(e) => setJobQuery(e.target.value)}
                  placeholder="Keywords, institution (e.g. CERN, IAS, DESY, lattice, cosmology)..."
                  className="w-full rounded-lg border border-slate-200 bg-white py-2 pr-3 pl-9 text-xs text-slate-900 focus:border-blue-600 focus:outline-none"
                />
              </div>

              <button
                type="submit"
                disabled={jobsLoading}
                className="inline-flex items-center gap-1.5 rounded-lg bg-slate-900 px-4 py-2 text-xs font-semibold text-white hover:bg-slate-800 disabled:opacity-50"
              >
                {jobsLoading && <Loader2 className="h-3.5 w-3.5 animate-spin" aria-hidden="true" />}
                <span>Search Jobs</span>
              </button>
            </div>

            <div className="grid grid-cols-2 gap-2 sm:grid-cols-4">
              <select
                aria-label="Job status"
                value={jobStatus}
                onChange={(e) => {
                  const st = e.target.value as InspireJobStatus;
                  setJobStatus(st);
                  void runJobsSearch({ status: st });
                }}
                className="rounded-lg border border-slate-200 bg-slate-50 px-2.5 py-1.5 text-xs font-medium"
              >
                <option value="open">Open Positions</option>
                <option value="closed">Closed</option>
                <option value="pending">Pending</option>
                <option value="all">All Statuses</option>
              </select>

              <select
                aria-label="Academic rank"
                value={jobRank}
                onChange={(e) => {
                  const val = e.target.value;
                  setJobRank(val);
                  void runJobsSearch({ rank: val });
                }}
                className="rounded-lg border border-slate-200 bg-slate-50 px-2.5 py-1.5 text-xs font-medium"
              >
                {INSPIRE_JOB_RANKS.map((r) => (
                  <option key={r.value} value={r.value}>
                    {r.label}
                  </option>
                ))}
              </select>

              <select
                aria-label="Geographic region"
                value={jobRegion}
                onChange={(e) => {
                  const val = e.target.value;
                  setJobRegion(val);
                  void runJobsSearch({ region: val });
                }}
                className="rounded-lg border border-slate-200 bg-slate-50 px-2.5 py-1.5 text-xs font-medium"
              >
                {INSPIRE_JOB_REGIONS.map((r) => (
                  <option key={r.value} value={r.value}>
                    {r.label}
                  </option>
                ))}
              </select>

              <select
                aria-label="Physics area"
                value={jobCategory}
                onChange={(e) => {
                  const val = e.target.value;
                  setJobCategory(val);
                  void runJobsSearch({ category: val });
                }}
                className="rounded-lg border border-slate-200 bg-slate-50 px-2.5 py-1.5 text-xs font-medium"
              >
                {INSPIRE_JOB_CATEGORIES.map((c) => (
                  <option key={c.value} value={c.value}>
                    {c.label}
                  </option>
                ))}
              </select>
            </div>
          </form>
        )}
      </div>

      {subTab === 'literature' && authorBanner && (
        <AuthorProfileBanner
          authorName={authorBanner.name}
          resolution={authorBanner.resolution}
          loading={authorBanner.loading}
          onDismiss={() => setAuthorBanner(null)}
        />
      )}

      {subTab === 'literature' ? (
        <>
          {litError && (
            <div className="rounded-xl border border-rose-200 bg-rose-50 px-4 py-3 text-xs font-medium text-rose-800">
              {litError}
            </div>
          )}

          <div className="grid grid-cols-1 gap-5 lg:grid-cols-12 lg:items-start">
            <div className="space-y-3 lg:col-span-7">
              <div className="px-1 text-xs text-slate-500 tabular-nums">
                {litLoading
                  ? 'Querying INSPIRE-HEP Literature...'
                  : litResult
                    ? `${litResult.papers.length} shown of ${litResult.totalResults.toLocaleString()} INSPIRE record(s)`
                    : 'Ready'}
              </div>

              <div className="divide-y divide-slate-200 rounded-xl border border-slate-200 bg-white overflow-hidden">
                {litLoading && !litResult?.papers.length ? (
                  <div className="flex items-center justify-center gap-2 py-16 text-xs text-slate-500">
                    <Loader2 className="h-5 w-5 animate-spin text-blue-600" />
                    <span>Loading INSPIRE-HEP records...</span>
                  </div>
                ) : !litResult?.papers.length ? (
                  <div className="py-14 text-center text-xs text-slate-500">
                    No INSPIRE-HEP literature records found.
                  </div>
                ) : (
                  litResult.papers.map((paper) => {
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
                            {paper.citationCount !== undefined && (
                              <>
                                <span>·</span>
                                <span className="font-mono font-semibold text-slate-700">
                                  {paper.citationCount} citations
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
                              onClick={() => void onSavePaper(paper)}
                              className={`rounded-md border p-1 ${
                                isSaved
                                  ? 'border-emerald-200 bg-emerald-50 text-emerald-700'
                                  : 'border-slate-200 bg-white text-slate-500 hover:bg-slate-100'
                              }`}
                            >
                              {isSaved ? (
                                <BookmarkCheck className="h-3.5 w-3.5" />
                              ) : (
                                <Bookmark className="h-3.5 w-3.5" />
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
                          authorDetails={paper.authorDetails}
                          maxVisible={5}
                          preferSource="inspirehep"
                          onSearchAuthorInArxiv={onSearchAuthorInArxiv}
                          onSearchAuthorInInspire={(name, recid) =>
                            void triggerAuthorSearch(name, recid)
                          }
                          className="mt-1.5"
                        />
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
                  onSearchAuthorInArxiv={onSearchAuthorInArxiv}
                  onSearchAuthorInInspire={(name, recid) =>
                    void triggerAuthorSearch(name, recid)
                  }
                />
              ) : (
                <div className="rounded-xl border border-dashed border-slate-200 bg-white p-8 text-center text-xs text-slate-500">
                  Select an INSPIRE record to inspect metadata, BibTeX, or PDF.
                </div>
              )}
            </div>
          </div>
        </>
      ) : (
        <>
          {jobsError && (
            <div className="rounded-xl border border-rose-200 bg-rose-50 px-4 py-3 text-xs font-medium text-rose-800">
              {jobsError}
            </div>
          )}

          <div className="grid grid-cols-1 gap-5 lg:grid-cols-12 lg:items-start">
            <div className="space-y-3 lg:col-span-7">
              <div className="px-1 text-xs text-slate-500 tabular-nums">
                {jobsLoading
                  ? 'Loading INSPIRE-HEP Jobs...'
                  : jobsResult
                    ? `${jobsResult.jobs.length} shown of ${jobsResult.totalResults.toLocaleString()} position(s)`
                    : 'Ready'}
              </div>

              <div className="divide-y divide-slate-200 rounded-xl border border-slate-200 bg-white overflow-hidden">
                {jobsLoading && !jobsResult?.jobs.length ? (
                  <div className="flex items-center justify-center gap-2 py-16 text-xs text-slate-500">
                    <Loader2 className="h-5 w-5 animate-spin text-blue-600" />
                    <span>Loading academic positions...</span>
                  </div>
                ) : !jobsResult?.jobs.length ? (
                  <div className="py-14 text-center text-xs text-slate-500">
                    No INSPIRE-HEP jobs matched your filters. Try clearing rank, region, or status.
                  </div>
                ) : (
                  jobsResult.jobs.map((job) => {
                    const isSelected = selectedJob?.id === job.id;
                    return (
                      <article
                        key={job.id}
                        className={`p-4 transition-colors ${
                          isSelected ? 'bg-blue-50/45' : 'hover:bg-slate-50/70'
                        }`}
                      >
                        <div className="flex flex-wrap items-center justify-between gap-2 text-[11px] text-slate-500 tabular-nums">
                          <div className="flex flex-wrap items-center gap-1.5">
                            <span className="font-mono font-semibold text-blue-700">
                              #{job.id}
                            </span>
                            <span>·</span>
                            <span
                              className={`font-semibold uppercase ${
                                job.status === 'open' ? 'text-emerald-700' : 'text-slate-500'
                              }`}
                            >
                              {job.status}
                            </span>
                            {job.ranks.length > 0 && (
                              <>
                                <span>·</span>
                                <span>{job.ranks.join(', ')}</span>
                              </>
                            )}
                            {job.deadlineDate && (
                              <>
                                <span>·</span>
                                <span>Deadline {job.deadlineDate}</span>
                              </>
                            )}
                          </div>
                        </div>

                        <button
                          type="button"
                          onClick={() => setSelectedJob(job)}
                          className="mt-1.5 block text-left text-[15px] font-semibold text-slate-900 hover:text-blue-700"
                        >
                          {job.position}
                        </button>

                        <div className="mt-1 flex flex-wrap items-center gap-x-3 gap-y-1 text-xs text-slate-600">
                          {job.institutions.length > 0 && (
                            <span className="inline-flex items-center gap-1 font-medium text-slate-800">
                              <Building2 className="h-3.5 w-3.5 text-slate-400" aria-hidden="true" />
                              <span>{job.institutions.join(', ')}</span>
                            </span>
                          )}
                          {job.regions.length > 0 && (
                            <span className="inline-flex items-center gap-1">
                              <MapPin className="h-3.5 w-3.5 text-slate-400" aria-hidden="true" />
                              <span>{job.regions.join(', ')}</span>
                            </span>
                          )}
                        </div>

                        {job.categories.length > 0 && (
                          <p className="mt-1.5 font-mono text-[11px] text-slate-500">
                            {job.categories.join(' · ')}
                          </p>
                        )}
                      </article>
                    );
                  })
                )}
              </div>
            </div>

            <div className="lg:sticky lg:top-20 lg:col-span-5">
              {selectedJob ? (
                <section className="rounded-xl border border-slate-200 bg-white p-5">
                  <div className="flex flex-wrap items-center gap-2 text-[11px] font-medium text-slate-500 tabular-nums">
                    <span className="font-mono font-semibold text-blue-700">
                      INSPIRE Job #{selectedJob.id}
                    </span>
                    <span>·</span>
                    <span
                      className={`font-semibold uppercase ${
                        selectedJob.status === 'open' ? 'text-emerald-700' : 'text-slate-600'
                      }`}
                    >
                      {selectedJob.status}
                    </span>
                    {selectedJob.deadlineDate && (
                      <>
                        <span>·</span>
                        <span className="inline-flex items-center gap-1">
                          <Calendar className="h-3 w-3" aria-hidden="true" />
                          <span>Deadline {selectedJob.deadlineDate}</span>
                        </span>
                      </>
                    )}
                  </div>

                  <h2 className="mt-2 font-serif text-lg font-semibold leading-snug text-slate-900">
                    {selectedJob.position}
                  </h2>

                  {selectedJob.institutions.length > 0 && (
                    <p className="mt-1 text-sm font-medium text-slate-700">
                      {selectedJob.institutions.join(' · ')}
                    </p>
                  )}

                  <div className="mt-3 flex flex-wrap gap-2 text-xs text-slate-600">
                    {selectedJob.ranks.length > 0 && (
                      <span>Rank: {selectedJob.ranks.join(', ')}</span>
                    )}
                    {selectedJob.regions.length > 0 && (
                      <span>· Region: {selectedJob.regions.join(', ')}</span>
                    )}
                    {selectedJob.categories.length > 0 && (
                      <span className="font-mono">
                        · {selectedJob.categories.join(', ')}
                      </span>
                    )}
                  </div>

                  <div className="mt-4 flex flex-wrap gap-2 border-y border-slate-100 py-3">
                    <button
                      type="button"
                      onClick={() => void openExternalUrl(selectedJob.inspireUrl)}
                      className="inline-flex items-center gap-1.5 rounded-lg bg-slate-900 px-3 py-1.5 text-xs font-semibold text-white hover:bg-slate-800"
                    >
                      <ExternalLink className="h-3.5 w-3.5" aria-hidden="true" />
                      <span>Open on INSPIRE</span>
                    </button>
                    {selectedJob.urls.map((u, i) => (
                      <button
                        key={i}
                        type="button"
                        onClick={() => void openExternalUrl(u)}
                        className="inline-flex items-center gap-1 rounded-lg border border-slate-200 bg-white px-2.5 py-1.5 text-xs font-medium text-slate-700 hover:bg-slate-50"
                      >
                        <ExternalLink className="h-3 w-3 text-blue-600" aria-hidden="true" />
                        <span>Application Link {selectedJob.urls.length > 1 ? i + 1 : ''}</span>
                      </button>
                    ))}
                  </div>

                  {selectedJob.contacts.length > 0 && (
                    <div className="mt-3 space-y-1">
                      <h3 className="text-[11px] font-semibold tracking-wide text-slate-500 uppercase">
                        Contacts
                      </h3>
                      {selectedJob.contacts.map((c, idx) => (
                        <div key={idx} className="flex items-center gap-2 text-xs text-slate-700">
                          <Mail className="h-3.5 w-3.5 text-slate-400" aria-hidden="true" />
                          <span>{c.name || 'Search Committee'}</span>
                          {c.email && (
                            <span className="font-mono text-blue-700">{c.email}</span>
                          )}
                        </div>
                      ))}
                    </div>
                  )}

                  <div className="mt-4">
                    <h3 className="text-[11px] font-semibold tracking-wide text-slate-500 uppercase">
                      Position Description
                    </h3>
                    <div className="mt-1.5 max-h-[380px] overflow-y-auto whitespace-pre-wrap rounded-lg border border-slate-200 bg-slate-50/70 p-3.5 font-serif text-xs leading-relaxed text-slate-800">
                      {selectedJob.descriptionText || 'No description body provided on INSPIRE.'}
                    </div>
                  </div>
                </section>
              ) : (
                <div className="rounded-xl border border-dashed border-slate-200 bg-white p-8 text-center text-xs text-slate-500">
                  Select any job posting on the left to read full requirements, contacts, and application links.
                </div>
              )}
            </div>
          </div>
        </>
      )}
    </div>
  );
}
