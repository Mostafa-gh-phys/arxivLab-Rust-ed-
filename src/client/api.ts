import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type {
  AppConfig,
  AppInfoDto,
  ArxivBrowseSection,
  ArxivFeedScope,
  ArxivPaper,
  ArxivSearchParams,
  ArxivSearchResult,
  AuthorResolution,
  CustomCloudConfig,
  DnsProbeResult,
  InspireJobsParams,
  InspireJobsResult,
  InspireLiteratureParams,
  InspireLiteratureResult,
  McpActivityEntry,
  PdfHighlight,
  SavedPaper,
  ZoteroCollection,
  ZoteroConfig,
} from '../shared/types';

export function isTauriRuntime(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

async function apiJson<T>(url: string, init?: RequestInit): Promise<T> {
  const res = await fetch(url, {
    headers: {
      'Content-Type': 'application/json',
      ...(init?.headers || {}),
    },
    ...init,
  });
  const text = await res.text();
  let parsed: unknown = null;
  try {
    parsed = text ? JSON.parse(text) : null;
  } catch {
    // Non-JSON response
  }
  if (!res.ok) {
    const msg =
      (parsed && typeof parsed === 'object' && 'error' in parsed
        ? String((parsed as { error: unknown }).error)
        : '') ||
      text ||
      `HTTP ${res.status}`;
    throw new Error(msg);
  }
  return parsed as T;
}

export async function getAppInfo(): Promise<AppInfoDto> {
  if (isTauriRuntime()) {
    return invoke<AppInfoDto>('get_app_info');
  }
  return apiJson<AppInfoDto>('/api/app-info');
}

export async function searchArxivPapers(params: ArxivSearchParams): Promise<ArxivSearchResult> {
  if (isTauriRuntime()) {
    return invoke<ArxivSearchResult>('cmd_search_arxiv', { params });
  }
  return apiJson<ArxivSearchResult>('/api/arxiv/search', {
    method: 'POST',
    body: JSON.stringify(params),
  });
}

export async function browseArxivMailing(opts: {
  category: string;
  mode: ArxivFeedScope;
  section: ArxivBrowseSection;
  filterText: string;
  maxResults: number;
}): Promise<ArxivSearchResult> {
  if (isTauriRuntime()) {
    return invoke<ArxivSearchResult>('cmd_browse_arxiv_mailing', opts);
  }
  const q = new URLSearchParams({
    category: opts.category,
    mode: opts.mode,
    section: opts.section,
    filterText: opts.filterText,
    maxResults: String(opts.maxResults),
  });
  return apiJson<ArxivSearchResult>(`/api/arxiv/browse?${q.toString()}`);
}

export async function fetchPaperById(rawId: string): Promise<ArxivPaper> {
  if (isTauriRuntime()) {
    return invoke<ArxivPaper>('cmd_fetch_paper_by_id', { rawId });
  }
  return apiJson<ArxivPaper>(`/api/arxiv/paper?id=${encodeURIComponent(rawId)}`);
}

export async function fetchReadableContent(
  paper: ArxivPaper
): Promise<{ source: string; text: string }> {
  if (isTauriRuntime()) {
    return invoke<{ source: string; text: string }>('cmd_fetch_readable_content', { paper });
  }
  return apiJson<{ source: string; text: string }>('/api/arxiv/fulltext', {
    method: 'POST',
    body: JSON.stringify({ paper }),
  });
}

export async function fetchPaperPdfBytes(
  paper: Pick<ArxivPaper, 'id' | 'pdfUrl'>,
  forceReload = false
): Promise<Uint8Array> {
  if (isTauriRuntime()) {
    const raw = await invoke<ArrayBuffer | number[] | Uint8Array>('cmd_fetch_paper_pdf_bytes', {
      paperId: paper.id,
      forceReload,
    });
    if (raw instanceof Uint8Array) return raw;
    if (raw instanceof ArrayBuffer) return new Uint8Array(raw);
    return new Uint8Array(raw);
  }
  const params = new URLSearchParams({
    id: paper.id,
    view: '1',
  });
  if (paper.pdfUrl) params.set('pdfUrl', paper.pdfUrl);
  if (forceReload) params.set('reload', String(Date.now()));
  const res = await fetch(`/api/arxiv/pdf?${params.toString()}`);
  if (!res.ok) {
    const errText = await res.text().catch(() => '');
    throw new Error(errText || `PDF stream returned HTTP ${res.status}`);
  }
  return new Uint8Array(await res.arrayBuffer());
}

export async function savePaperPdfToDisk(paperId: string, title?: string): Promise<string> {
  if (isTauriRuntime()) {
    return invoke<string>('cmd_save_pdf_to_disk', { paperId, title: title ?? null });
  }
  throw new Error('Browser downloads use object URL trigger');
}

export async function saveTextFileToDisk(
  suggestedName: string,
  content: string
): Promise<string> {
  if (isTauriRuntime()) {
    return invoke<string>('cmd_save_text_file', { suggestedName, content });
  }
  const blob = new Blob([content], { type: 'text/plain;charset=utf-8' });
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = suggestedName;
  document.body.appendChild(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(url), 1200);
  return `Downloaded ${suggestedName}`;
}

export async function searchInspireLiterature(
  params: InspireLiteratureParams
): Promise<InspireLiteratureResult> {
  if (isTauriRuntime()) {
    return invoke<InspireLiteratureResult>('cmd_search_inspire_literature', { params });
  }
  return apiJson<InspireLiteratureResult>('/api/inspire/literature', {
    method: 'POST',
    body: JSON.stringify(params),
  });
}

export async function searchInspireJobs(
  params: InspireJobsParams
): Promise<InspireJobsResult> {
  if (isTauriRuntime()) {
    return invoke<InspireJobsResult>('cmd_search_inspire_jobs', { params });
  }
  return apiJson<InspireJobsResult>('/api/inspire/jobs', {
    method: 'POST',
    body: JSON.stringify(params),
  });
}

export async function resolveAuthorProfiles(
  name: string,
  inspireRecid?: string
): Promise<AuthorResolution> {
  if (isTauriRuntime()) {
    return invoke<AuthorResolution>('cmd_resolve_author_profiles', {
      name,
      inspireRecid: inspireRecid ?? null,
    });
  }
  const q = new URLSearchParams({ name });
  if (inspireRecid) q.set('inspireRecid', inspireRecid);
  return apiJson<AuthorResolution>(`/api/inspire/author?${q.toString()}`);
}

export async function getLibrary(): Promise<SavedPaper[]> {
  if (isTauriRuntime()) {
    return invoke<SavedPaper[]>('cmd_get_library');
  }
  const res = await apiJson<{ papers: SavedPaper[] }>('/api/library');
  return res.papers;
}

export async function upsertSavedPaper(payload: {
  paper: ArxivPaper;
  tags?: string[];
  notes?: string;
  highlights?: PdfHighlight[];
}): Promise<SavedPaper[]> {
  if (isTauriRuntime()) {
    return invoke<SavedPaper[]>('cmd_upsert_saved_paper', { payload });
  }
  const res = await apiJson<{ papers: SavedPaper[] }>('/api/library/paper', {
    method: 'POST',
    body: JSON.stringify(payload),
  });
  return res.papers;
}

export async function updatePaperAnnotations(payload: {
  id: string;
  tags?: string[];
  notes?: string;
  highlights?: PdfHighlight[];
}): Promise<SavedPaper[]> {
  if (isTauriRuntime()) {
    return invoke<SavedPaper[]>('cmd_update_paper_annotations', { payload });
  }
  const res = await apiJson<{ papers: SavedPaper[] }>('/api/library/annotations', {
    method: 'PATCH',
    body: JSON.stringify(payload),
  });
  return res.papers;
}

export async function deleteSavedPaper(id: string): Promise<SavedPaper[]> {
  if (isTauriRuntime()) {
    return invoke<SavedPaper[]>('cmd_delete_saved_paper', { id });
  }
  const res = await apiJson<{ papers: SavedPaper[] }>(
    `/api/library/paper?id=${encodeURIComponent(id)}`,
    { method: 'DELETE' }
  );
  return res.papers;
}

export async function mergeLibraryPapers(papers: SavedPaper[]): Promise<{
  ok: boolean;
  message: string;
  addedCount?: number;
  papers?: SavedPaper[];
}> {
  if (isTauriRuntime()) {
    return invoke('cmd_merge_library_papers', { papers });
  }
  return apiJson('/api/library/merge', {
    method: 'POST',
    body: JSON.stringify({ papers }),
  });
}

export async function getConfig(): Promise<AppConfig> {
  if (isTauriRuntime()) {
    return invoke<AppConfig>('cmd_get_config');
  }
  return apiJson<AppConfig>('/api/config');
}

export async function saveConfig(config: AppConfig): Promise<AppConfig> {
  if (isTauriRuntime()) {
    return invoke<AppConfig>('cmd_save_config', { config });
  }
  return apiJson<AppConfig>('/api/config', {
    method: 'PUT',
    body: JSON.stringify(config),
  });
}

export interface ZoteroVerifyResult {
  ok: boolean;
  message: string;
  collections: ZoteroCollection[];
}

export interface ZoteroSyncResult {
  ok: boolean;
  message: string;
  syncedIds: string[];
  failed: Array<{ id: string; error: string }>;
}

export async function verifyZoteroConnection(
  config?: ZoteroConfig
): Promise<ZoteroVerifyResult> {
  if (isTauriRuntime()) {
    return invoke<ZoteroVerifyResult>('cmd_verify_zotero', { config: config ?? null });
  }
  return apiJson<ZoteroVerifyResult>('/api/zotero/verify', {
    method: 'POST',
    body: JSON.stringify({ config }),
  });
}

export async function pushPapersToZotero(papers: SavedPaper[]): Promise<ZoteroSyncResult> {
  if (isTauriRuntime()) {
    return invoke<ZoteroSyncResult>('cmd_push_to_zotero', { papers });
  }
  return apiJson<ZoteroSyncResult>('/api/zotero/push', {
    method: 'POST',
    body: JSON.stringify({ papers }),
  });
}

export interface CloudActionResult {
  ok: boolean;
  message: string;
  syncedAt?: string;
  addedCount?: number;
  papers?: SavedPaper[];
}

export async function testCustomCloud(cloudCfg: CustomCloudConfig): Promise<CloudActionResult> {
  if (isTauriRuntime()) {
    return invoke<CloudActionResult>('cmd_test_custom_cloud', { cloudCfg });
  }
  return apiJson<CloudActionResult>('/api/cloud/custom/test', {
    method: 'POST',
    body: JSON.stringify(cloudCfg),
  });
}

export async function pushCustomCloud(): Promise<CloudActionResult> {
  if (isTauriRuntime()) {
    return invoke<CloudActionResult>('cmd_push_custom_cloud');
  }
  return apiJson<CloudActionResult>('/api/cloud/custom/push', { method: 'POST' });
}

export async function pullCustomCloud(): Promise<CloudActionResult> {
  if (isTauriRuntime()) {
    return invoke<CloudActionResult>('cmd_pull_custom_cloud');
  }
  return apiJson<CloudActionResult>('/api/cloud/custom/pull', { method: 'POST' });
}

export async function googleDriveSignIn(
  clientId: string,
  clientSecret: string
): Promise<AppConfig> {
  if (isTauriRuntime()) {
    return invoke<AppConfig>('cmd_google_drive_sign_in', { clientId, clientSecret });
  }
  return apiJson<AppConfig>('/api/cloud/gdrive/signin', {
    method: 'POST',
    body: JSON.stringify({ clientId, clientSecret }),
  });
}

export async function googleDrivePush(): Promise<CloudActionResult> {
  if (isTauriRuntime()) {
    return invoke<CloudActionResult>('cmd_google_drive_push');
  }
  return apiJson<CloudActionResult>('/api/cloud/gdrive/push', { method: 'POST' });
}

export async function googleDrivePull(): Promise<CloudActionResult> {
  if (isTauriRuntime()) {
    return invoke<CloudActionResult>('cmd_google_drive_pull');
  }
  return apiJson<CloudActionResult>('/api/cloud/gdrive/pull', { method: 'POST' });
}

export async function runMcpSandbox(req: unknown): Promise<unknown> {
  if (isTauriRuntime()) {
    return invoke('cmd_mcp_sandbox', { req });
  }
  return apiJson('/api/mcp/sandbox', {
    method: 'POST',
    body: JSON.stringify(req),
  });
}

export async function getMcpActivity(): Promise<McpActivityEntry[]> {
  if (isTauriRuntime()) {
    return invoke<McpActivityEntry[]>('cmd_get_mcp_activity');
  }
  const res = await apiJson<{ entries: McpActivityEntry[] }>('/api/mcp/activity');
  return res.entries;
}

export async function probeDnsTargets(): Promise<{
  servers: string[];
  results: DnsProbeResult[];
}> {
  if (isTauriRuntime()) {
    return invoke('cmd_probe_dns');
  }
  return apiJson('/api/network/dns-probe', { method: 'POST' });
}

export async function openExternalUrl(url: string): Promise<void> {
  if (!url) return;
  if (isTauriRuntime()) {
    await invoke('cmd_open_external_url', { url });
    return;
  }
  // Safe non-blocking anchor click works cleanly without window.open popup blocking
  const a = document.createElement('a');
  a.href = url;
  a.target = '_blank';
  a.rel = 'noopener noreferrer';
  document.body.appendChild(a);
  a.click();
  a.remove();
}

export async function openSeparatePdfWindow(paper: ArxivPaper): Promise<'window' | 'page'> {
  if (isTauriRuntime()) {
    await invoke('cmd_open_pdf_window', {
      paperId: paper.id,
      paperJson: JSON.stringify(paper),
    });
    return 'window';
  }
  // In browser/iframe mode, navigate via History pushState to the dedicated standalone PDF Reader page
  try {
    sessionStorage.setItem(`axl_pdf_paper_${paper.id}`, JSON.stringify(paper));
  } catch {
    // Ignore storage quota errors
  }
  const url = new URL(window.location.href);
  url.searchParams.set('pdfPage', '1');
  url.searchParams.set('paperId', paper.id);
  window.history.pushState({ pdfPage: true, paperId: paper.id }, '', url.toString());
  window.dispatchEvent(new PopStateEvent('popstate'));
  return 'page';
}

export function exitSeparatePdfPage(): void {
  const url = new URL(window.location.href);
  url.searchParams.delete('pdfPage');
  url.searchParams.delete('paperId');
  url.searchParams.delete('paper');
  window.history.pushState({}, '', url.toString());
  window.dispatchEvent(new PopStateEvent('popstate'));
}

export function subscribeLibraryUpdates(onUpdate: () => void): () => void {
  if (isTauriRuntime()) {
    let unlisten: (() => void) | null = null;
    void listen('library-updated', () => {
      onUpdate();
    }).then((fn) => {
      unlisten = fn;
    });
    return () => {
      unlisten?.();
    };
  }
  const onStorage = (e: StorageEvent) => {
    if (e.key === 'axl_library_sync_ping') onUpdate();
  };
  window.addEventListener('storage', onStorage);
  return () => window.removeEventListener('storage', onStorage);
}
