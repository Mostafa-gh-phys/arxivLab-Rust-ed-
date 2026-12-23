export interface AuthorDetail {
  name: string;
  inspireRecid?: string;
  affiliation?: string;
}

export interface ArxivPaper {
  id: string;
  versionedId: string;
  title: string;
  authors: string[];
  abstract: string;
  primaryCategory: string;
  categories: string[];
  published: string;
  updated: string;
  pdfUrl: string;
  absUrl: string;
  htmlUrl: string;
  doi?: string;
  journalRef?: string;
  comment?: string;
  listingSection?: string;
  source?: string;
  inspireId?: string;
  inspireUrl?: string;
  documentTypes?: string[];
  citationCount?: number;
  texkey?: string;
  authorDetails?: AuthorDetail[];
}

export type PdfHighlightColor = 'amber' | 'emerald' | 'sky' | 'rose';

export interface PdfHighlightRect {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface PdfHighlight {
  id: string;
  page: number;
  color: PdfHighlightColor;
  kind: 'text' | 'area';
  rects: PdfHighlightRect[];
  quote: string;
  note: string;
  createdAt: string;
}

export interface SavedPaper extends ArxivPaper {
  savedAt: string;
  tags: string[];
  notes: string;
  highlights?: PdfHighlight[];
  zoteroItemKey?: string;
  zoteroSyncedAt?: string;
  fullTextCached?: boolean;
  fullTextExcerpt?: string;
  pdfCached?: boolean;
  pdfSizeBytes?: number;
}

export type ArxivFeedScope = 'search' | 'new' | 'recent' | 'current';
export type ArxivBrowseSection = 'all' | 'new' | 'cross' | 'replacement';
export type ArxivSearchField = 'all' | 'ti' | 'au' | 'abs' | 'id';
export type ArxivSortBy = 'submittedDate' | 'lastUpdatedDate' | 'relevance';
export type ArxivSortOrder = 'descending' | 'ascending';

export interface ArxivSearchParams {
  query: string;
  field: ArxivSearchField;
  categories: string[];
  dateFrom: string;
  dateTo: string;
  sortBy: ArxivSortBy;
  sortOrder: ArxivSortOrder;
  start: number;
  maxResults: number;
}

export interface ArxivBrowseMeta {
  mode: string;
  category: string;
  mailingLabel?: string;
}

export interface ArxivSearchResult {
  papers: ArxivPaper[];
  totalResults: number;
  startIndex: number;
  itemsPerPage: number;
  queryUrl: string;
  fetchedAt: string;
  browseMeta?: ArxivBrowseMeta;
}

export type InspireSearchField =
  | 'all'
  | 'title'
  | 'author'
  | 'abstract'
  | 'eprint'
  | 'collaboration';
export type InspireSortBy = 'mostrecent' | 'mostcited' | 'bestmatch';

export interface InspireLiteratureParams {
  query: string;
  field: InspireSearchField;
  documentType: string;
  subject: string;
  yearFrom: string;
  yearTo: string;
  minCitations: number;
  sortBy: InspireSortBy;
  size: number;
}

export interface InspireLiteratureResult {
  papers: ArxivPaper[];
  totalResults: number;
  queryUrl: string;
  fetchedAt: string;
}

export type InspireJobStatus = 'open' | 'closed' | 'pending' | 'all';

export interface InspireJobsParams {
  query: string;
  status: InspireJobStatus;
  rank: string;
  region: string;
  category: string;
  size: number;
}

export interface InspireJobContact {
  name?: string;
  email?: string;
}

export interface InspireJob {
  id: string;
  position: string;
  institutions: string[];
  ranks: string[];
  regions: string[];
  status: string;
  deadlineDate?: string;
  categories: string[];
  descriptionText: string;
  urls: string[];
  contacts: InspireJobContact[];
  inspireUrl: string;
  updated?: string;
}

export interface InspireJobsResult {
  jobs: InspireJob[];
  totalResults: number;
  queryUrl: string;
  fetchedAt: string;
}

export interface AuthorSamplePaper {
  id: string;
  title: string;
  published: string;
}

export interface AuthorResolution {
  name: string;
  arxivUrl: string;
  arxivPaperCount: number;
  arxivSamplePapers: AuthorSamplePaper[];
  inspireUrl?: string;
  inspireRecid?: string;
  inspireAffiliation?: string;
  inspireOrcid?: string;
  inspireCategories?: string[];
  googleScholarUrl: string;
  hasDirectPage: boolean;
}

export interface ZoteroCollection {
  key: string;
  name: string;
  numItems?: number;
}

export interface ZoteroConfig {
  mode: 'web_api' | 'local_desktop';
  userId: string;
  apiKey: string;
  defaultCollectionKey: string;
  localEndpoint: string;
  autoSyncOnSave: boolean;
}

export interface McpConfig {
  transportMode: 'local_stdio' | 'online_http';
  permissionMode: 'read_save' | 'read_only';
  port: number;
  requireBearerToken: boolean;
  bearerToken: string;
  allowZoteroPushFromAgent: boolean;
  cacheFullTextOnAgentRead: boolean;
}

export interface McpActivityEntry {
  id: string;
  timestamp: string;
  transport: string;
  method: string;
  toolName?: string;
  status: string;
  summary: string;
  durationMs: number;
}

export interface CustomCloudConfig {
  provider: 'webdav' | 'custom_http';
  endpointUrl: string;
  remotePath: string;
  username: string;
  passwordOrToken: string;
  includeCachedPdfs: boolean;
  lastSyncedAt?: string;
}

export interface GoogleDriveConfig {
  clientId: string;
  clientSecret: string;
  accessToken: string;
  refreshToken: string;
  userEmail?: string;
  lastSyncedAt?: string;
}

export type DnsPreset = 'system' | 'cloudflare' | 'google' | 'quad9' | 'opendns' | 'custom';

export interface NetworkConfig {
  dnsPreset: DnsPreset;
  customDnsServers: string[];
  useCustomDnsForArxiv: boolean;
  useCustomDnsForZotero: boolean;
}

export interface AppConfig {
  zotero: ZoteroConfig;
  mcp: McpConfig;
  cloud: CustomCloudConfig;
  googleDrive: GoogleDriveConfig;
  network: NetworkConfig;
}

export interface AppInfoDto {
  version: string;
  dataDir: string;
  pdfsDir: string;
  cachedPdfCount: number;
  cachedPdfBytes: number;
  executablePath: string;
}

export interface DnsProbeResult {
  host: string;
  addresses: string[];
  latencyMs: number;
  ok: boolean;
  error?: string;
}

export type WorkspaceTab =
  | 'search'
  | 'inspire'
  | 'library'
  | 'zotero'
  | 'cloud'
  | 'mcp'
  | 'settings';
