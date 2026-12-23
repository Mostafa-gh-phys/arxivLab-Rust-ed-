import dns from 'node:dns/promises';
import fs from 'node:fs';
import http from 'node:http';
import path from 'node:path';
import express from 'express';
import { createServer as createViteServer } from 'vite';
import {
  buildInspireJobsUrl,
  buildInspireLiteratureUrl,
  formatInspireAuthorName,
} from './src/shared/inspireQuery.ts';
import type {
  AppConfig,
  ArxivBrowseSection,
  ArxivFeedScope,
  ArxivPaper,
  ArxivSearchParams,
  ArxivSearchResult,
  AuthorDetail,
  AuthorResolution,
  CustomCloudConfig,
  DnsProbeResult,
  InspireJob,
  InspireJobsParams,
  InspireJobsResult,
  InspireLiteratureParams,
  InspireLiteratureResult,
  McpActivityEntry,
  PdfHighlight,
  SavedPaper,
} from './src/shared/types.ts';

const PORT = Number(process.env.PORT || 3000);
const DATA_DIR = path.resolve(process.cwd(), '.arxivlab-dev-data');
const PDFS_DIR = path.join(DATA_DIR, 'pdfs');
const LIBRARY_PATH = path.join(DATA_DIR, 'library.json');
const CONFIG_PATH = path.join(DATA_DIR, 'config.json');
const MCP_ACTIVITY_PATH = path.join(DATA_DIR, 'mcp-activity.json');
const ARXIV_USER_AGENT = 'arXivLab-Workstation/2.3 (+https://arxiv.org)';
const INSPIRE_USER_AGENT = 'arXivLab-Workstation/2.3 (https://inspirehep.net)';

fs.mkdirSync(PDFS_DIR, { recursive: true });

function defaultConfig(): AppConfig {
  return {
    zotero: {
      mode: 'web_api',
      userId: '',
      apiKey: '',
      defaultCollectionKey: '',
      localEndpoint: 'http://127.0.0.1:23119',
      autoSyncOnSave: false,
    },
    mcp: {
      transportMode: 'local_stdio',
      permissionMode: 'read_save',
      port: 3847,
      requireBearerToken: false,
      bearerToken: 'axl_dev_local_token',
      allowZoteroPushFromAgent: true,
      cacheFullTextOnAgentRead: true,
    },
    cloud: {
      provider: 'webdav',
      endpointUrl: '',
      remotePath: '/arXivLab',
      username: '',
      passwordOrToken: '',
      includeCachedPdfs: false,
    },
    googleDrive: {
      clientId: '',
      clientSecret: '',
      accessToken: '',
      refreshToken: '',
    },
    network: {
      dnsPreset: 'system',
      customDnsServers: [],
      useCustomDnsForArxiv: true,
      useCustomDnsForZotero: true,
    },
  };
}

function seedPapers(): SavedPaper[] {
  const now = new Date().toISOString();
  return [
    {
      id: '2401.00001',
      versionedId: '2401.00001v1',
      title: 'Attention Is All You Need — Foundational Reference',
      authors: ['Ashish Vaswani', 'Noam Shazeer', 'Niki Parmar'],
      abstract:
        'Sample starter entry in your local arXivLab library. Search live arXiv or INSPIRE-HEP papers, open interactive PDF pages, and save highlights directly here.',
      primaryCategory: 'cs.CL',
      categories: ['cs.CL', 'cs.LG'],
      published: '2017-06-12T17:57:34Z',
      updated: '2023-08-02T00:41:18Z',
      pdfUrl: 'https://arxiv.org/pdf/1706.03762',
      absUrl: 'https://arxiv.org/abs/1706.03762',
      htmlUrl: 'https://arxiv.org/html/1706.03762v7',
      savedAt: now,
      tags: ['starter', 'transformers'],
      notes: '',
      highlights: [],
    },
  ];
}

function readJson<T>(filePath: string, fallback: () => T): T {
  try {
    if (fs.existsSync(filePath)) {
      return JSON.parse(fs.readFileSync(filePath, 'utf-8')) as T;
    }
  } catch {
    // Fall back on parse failure
  }
  const initial = fallback();
  fs.writeFileSync(filePath, JSON.stringify(initial, null, 2), 'utf-8');
  return initial;
}

function writeJson(filePath: string, data: unknown): void {
  fs.writeFileSync(filePath, JSON.stringify(data, null, 2), 'utf-8');
}

function getLibrary(): SavedPaper[] {
  return readJson<SavedPaper[]>(LIBRARY_PATH, seedPapers);
}

function saveLibrary(papers: SavedPaper[]): SavedPaper[] {
  writeJson(LIBRARY_PATH, papers);
  return papers;
}

function getConfig(): AppConfig {
  const loaded = readJson<Partial<AppConfig>>(CONFIG_PATH, defaultConfig);
  const def = defaultConfig();
  return {
    zotero: { ...def.zotero, ...(loaded.zotero || {}) },
    mcp: { ...def.mcp, ...(loaded.mcp || {}) },
    cloud: { ...def.cloud, ...(loaded.cloud || {}) },
    googleDrive: { ...def.googleDrive, ...(loaded.googleDrive || {}) },
    network: { ...def.network, ...(loaded.network || {}) },
  };
}

function getMcpActivity(): McpActivityEntry[] {
  return readJson<McpActivityEntry[]>(MCP_ACTIVITY_PATH, () => []);
}

function appendMcpActivity(entry: Omit<McpActivityEntry, 'id' | 'timestamp'>): void {
  const list = getMcpActivity();
  list.unshift({
    ...entry,
    id: `mcp_${Date.now()}_${Math.random().toString(36).slice(2, 6)}`,
    timestamp: new Date().toISOString(),
  });
  writeJson(MCP_ACTIVITY_PATH, list.slice(0, 60));
}

function decodeXmlEntities(s: string): string {
  return s
    .replace(/&lt;/g, '<')
    .replace(/&gt;/g, '>')
    .replace(/&quot;/g, '"')
    .replace(/&#39;|&apos;/g, "'")
    .replace(/&amp;/g, '&');
}

function stripTags(html: string): string {
  return decodeXmlEntities(html.replace(/<[^>]+>/g, ' '))
    .replace(/\s+/g, ' ')
    .trim();
}

export function normalizeArxivId(raw: string): string {
  let s = raw.trim();
  s = s.replace(/^https?:\/\/(export\.)?arxiv\.org\/(abs|pdf|html)\//i, '');
  s = s.replace(/^arXiv:/i, '');
  s = s.replace(/\.pdf$/i, '');
  const idx = s.indexOf('?');
  if (idx !== -1) s = s.slice(0, idx);
  return s.trim();
}

function parseArxivAtom(xml: string, queryUrl: string): ArxivSearchResult {
  const totalMatch = xml.match(/<opensearch:totalResults[^>]*>(\d+)<\/opensearch:totalResults>/);
  const startMatch = xml.match(/<opensearch:startIndex[^>]*>(\d+)<\/opensearch:startIndex>/);
  const perPageMatch = xml.match(/<opensearch:itemsPerPage[^>]*>(\d+)<\/opensearch:itemsPerPage>/);

  const entries = [...xml.matchAll(/<entry>([\s\S]*?)<\/entry>/g)];
  const papers: ArxivPaper[] = [];

  for (const m of entries) {
    const block = m[1];
    const getTag = (tag: string) => {
      const tm = block.match(new RegExp(`<${tag}[^>]*>([\\s\\S]*?)<\\/${tag}>`));
      return tm ? decodeXmlEntities(tm[1]).replace(/\s+/g, ' ').trim() : '';
    };
    const rawId = getTag('id');
    const cleanVer = rawId.replace(/^https?:\/\/arxiv\.org\/abs\//i, '').trim();
    const baseId = cleanVer.replace(/v\d+$/i, '');
    if (!baseId) continue;

    const authors = [...block.matchAll(/<author>\s*<name>([\s\S]*?)<\/name>/g)].map((a) =>
      decodeXmlEntities(a[1]).replace(/\s+/g, ' ').trim()
    );
    const categories = [...block.matchAll(/<category[^>]*term="([^"]+)"/g)].map((c) => c[1]);
    const primaryMatch = block.match(/<arxiv:primary_category[^>]*term="([^"]+)"/);
    const primaryCategory = primaryMatch?.[1] || categories[0] || 'arXiv';

    const doi = getTag('arxiv:doi') || undefined;
    const journalRef = getTag('arxiv:journal_ref') || undefined;
    const comment = getTag('arxiv:comment') || undefined;

    papers.push({
      id: baseId,
      versionedId: cleanVer || `${baseId}v1`,
      title: getTag('title') || 'Untitled arXiv Preprint',
      authors,
      abstract: getTag('summary'),
      primaryCategory,
      categories: categories.length ? categories : [primaryCategory],
      published: getTag('published'),
      updated: getTag('updated'),
      pdfUrl: `https://arxiv.org/pdf/${baseId}`,
      absUrl: `https://arxiv.org/abs/${baseId}`,
      htmlUrl: `https://arxiv.org/html/${cleanVer || `${baseId}v1`}`,
      doi,
      journalRef,
      comment,
      source: 'arxiv',
    });
  }

  return {
    papers,
    totalResults: Number(totalMatch?.[1] ?? papers.length),
    startIndex: Number(startMatch?.[1] ?? 0),
    itemsPerPage: Number(perPageMatch?.[1] ?? papers.length),
    queryUrl,
    fetchedAt: new Date().toISOString(),
  };
}

function buildArxivSearchQueryUrl(params: Partial<ArxivSearchParams>): string {
  const parts: string[] = [];
  const q = (params.query || '').trim();
  const field = params.field || 'all';
  if (q) {
    if (field === 'id') {
      parts.push(`id:${normalizeArxivId(q)}`);
    } else if (/^(ti|au|abs|cat|all|id):/i.test(q) || /\s+(AND|OR|ANDNOT)\s+/.test(q)) {
      parts.push(q);
    } else {
      const cleaned = q.replace(/"/g, '').trim();
      const clause = cleaned.includes(' ') ? `"${cleaned}"` : cleaned;
      parts.push(`${field}:${clause}`);
    }
  }
  const cats = (params.categories || []).map((c) => c.trim()).filter(Boolean);
  if (cats.length === 1) parts.push(`cat:${cats[0]}`);
  else if (cats.length > 1) parts.push(`(${cats.map((c) => `cat:${c}`).join(' OR ')})`);

  const from = (params.dateFrom || '').trim().replace(/-/g, '');
  const to = (params.dateTo || '').trim().replace(/-/g, '');
  if (/^\d{8}$/.test(from) || /^\d{8}$/.test(to)) {
    const f = /^\d{8}$/.test(from) ? `${from}0000` : '199101010000';
    const t = /^\d{8}$/.test(to) ? `${to}2359` : '209912312359';
    parts.push(`submittedDate:[${f} TO ${t}]`);
  }

  const finalQ = parts.length ? parts.join(' AND ') : 'cat:hep-th';
  const u = new URL('https://export.arxiv.org/api/query');
  u.searchParams.set('search_query', finalQ);
  u.searchParams.set('start', String(Math.max(0, Number(params.start) || 0)));
  u.searchParams.set(
    'max_results',
    String(Math.min(100, Math.max(1, Number(params.maxResults) || 15)))
  );
  u.searchParams.set('sortBy', params.sortBy || 'submittedDate');
  u.searchParams.set('sortOrder', params.sortOrder || 'descending');
  return u.toString();
}

async function runArxivSearch(params: Partial<ArxivSearchParams>): Promise<ArxivSearchResult> {
  const queryUrl = buildArxivSearchQueryUrl(params);
  const res = await fetch(queryUrl, { headers: { 'User-Agent': ARXIV_USER_AGENT } });
  if (!res.ok) throw new Error(`arXiv API returned HTTP ${res.status}`);
  const xml = await res.text();
  return parseArxivAtom(xml, queryUrl);
}

async function browseArxivMailingList(opts: {
  category: string;
  mode: ArxivFeedScope;
  section: ArxivBrowseSection;
  filterText: string;
  maxResults: number;
}): Promise<ArxivSearchResult> {
  const cat = opts.category || 'hep-th';
  const slug = opts.mode === 'new' || opts.mode === 'recent' || opts.mode === 'current' ? opts.mode : 'new';
  const maxShow = Math.min(200, Math.max(1, opts.maxResults || 50));
  const listUrl = `https://arxiv.org/list/${encodeURIComponent(cat)}/${slug}?show=${maxShow}`;
  const res = await fetch(listUrl, { headers: { 'User-Agent': ARXIV_USER_AGENT } });
  if (!res.ok) throw new Error(`arXiv mailing list returned HTTP ${res.status}`);
  const html = await res.text();

  const labelMatch = html.match(/<h2[^>]*>([\s\S]*?)<\/h2>/i);
  const mailingLabel = labelMatch ? stripTags(labelMatch[1]) : undefined;

  const sectionMarkers = [
    { name: 'new', idx: html.search(/New submissions/i) },
    { name: 'cross', idx: html.search(/Cross-?lists?/i) },
    { name: 'replacement', idx: html.search(/Replacements?/i) },
  ]
    .filter((s) => s.idx >= 0)
    .sort((a, b) => a.idx - b.idx);

  const sectionAt = (pos: number) => {
    let found = 'new';
    for (const s of sectionMarkers) {
      if (s.idx <= pos) found = s.name;
    }
    return found;
  };

  const dtMatches = [...html.matchAll(/<dt[^>]*>([\s\S]*?)<\/dt>\s*<dd[^>]*>([\s\S]*?)<\/dd>/gi)];
  const parsed: ArxivPaper[] = [];
  const filter = opts.filterText.trim().toLowerCase();

  for (const m of dtMatches) {
    const pos = m.index ?? 0;
    const sec = sectionAt(pos);
    if (opts.section !== 'all' && sec !== opts.section) continue;

    const dt = m[1];
    const dd = m[2];
    const idMatch = dt.match(/href="\/abs\/([^"?#]+)"/i);
    if (!idMatch) continue;
    const baseId = normalizeArxivId(idMatch[1]);
    if (!baseId) continue;

    const titleMatch = dd.match(/<div class=['"]list-title[^'"]*['"][^>]*>([\s\S]*?)<\/div>/i);
    const title = titleMatch
      ? stripTags(titleMatch[1]).replace(/^Title:\s*/i, '').trim()
      : 'Untitled Preprint';

    const authorsBlock = dd.match(/<div class=['"]list-authors['"][^>]*>([\s\S]*?)<\/div>/i);
    const authors = authorsBlock
      ? [...authorsBlock[1].matchAll(/<a[^>]*>([\s\S]*?)<\/a>/gi)].map((a) => stripTags(a[1]))
      : [];

    const subjectsMatch = dd.match(/<div class=['"]list-subjects['"][^>]*>([\s\S]*?)<\/div>/i);
    const catCodes = subjectsMatch
      ? [...subjectsMatch[1].matchAll(/\(([^)]+)\)/g)].map((c) => c[1].trim())
      : [cat];

    const absMatch = dd.match(/<p class=['"]mathjax['"][^>]*>([\s\S]*?)<\/p>/i);
    const abstract = absMatch ? stripTags(absMatch[1]) : '';

    if (filter) {
      const hay = `${baseId} ${title} ${authors.join(' ')} ${abstract} ${catCodes.join(' ')}`.toLowerCase();
      if (!hay.includes(filter)) continue;
    }

    parsed.push({
      id: baseId,
      versionedId: `${baseId}v1`,
      title,
      authors,
      abstract,
      primaryCategory: catCodes[0] || cat,
      categories: catCodes.length ? catCodes : [cat],
      published: new Date().toISOString(),
      updated: new Date().toISOString(),
      pdfUrl: `https://arxiv.org/pdf/${baseId}`,
      absUrl: `https://arxiv.org/abs/${baseId}`,
      htmlUrl: `https://arxiv.org/html/${baseId}v1`,
      listingSection: sec,
      source: 'arxiv',
    });
  }

  // Enrich visible entries via Atom id_list so abstracts/dates/DOIs are complete
  const toEnrich = parsed.slice(0, 40).map((p) => p.id);
  if (toEnrich.length > 0) {
    try {
      const u = new URL('https://export.arxiv.org/api/query');
      u.searchParams.set('id_list', toEnrich.join(','));
      u.searchParams.set('max_results', String(toEnrich.length));
      const atomRes = await fetch(u.toString(), { headers: { 'User-Agent': ARXIV_USER_AGENT } });
      if (atomRes.ok) {
        const atomXml = await atomRes.text();
        const atomParsed = parseArxivAtom(atomXml, u.toString());
        const map = new Map(atomParsed.papers.map((p) => [p.id, p]));
        for (let i = 0; i < parsed.length; i++) {
          const hit = map.get(parsed[i].id);
          if (hit) {
            parsed[i] = {
              ...hit,
              listingSection: parsed[i].listingSection,
            };
          }
        }
      }
    } catch {
      // Non-fatal fallback to parsed HTML metadata
    }
  }

  const sliced = parsed.slice(0, maxShow);
  return {
    papers: sliced,
    totalResults: parsed.length,
    startIndex: 0,
    itemsPerPage: sliced.length,
    queryUrl: listUrl,
    fetchedAt: new Date().toISOString(),
    browseMeta: { mode: slug, category: cat, mailingLabel },
  };
}

async function fetchPaperByIdLive(rawId: string): Promise<ArxivPaper> {
  const id = normalizeArxivId(rawId);
  if (!id) throw new Error('Invalid arXiv ID.');
  const u = new URL('https://export.arxiv.org/api/query');
  u.searchParams.set('id_list', id);
  const res = await fetch(u.toString(), { headers: { 'User-Agent': ARXIV_USER_AGENT } });
  if (!res.ok) throw new Error(`arXiv API returned HTTP ${res.status}`);
  const parsed = parseArxivAtom(await res.text(), u.toString());
  const paper = parsed.papers[0];
  if (!paper) throw new Error(`No arXiv paper found for ID "${id}".`);

  // Enrich with INSPIRE metadata if available
  try {
    const clean = paper.id.replace(/v\d+$/i, '');
    const iu = new URL('https://inspirehep.net/api/literature');
    iu.searchParams.set('q', `eprint ${clean}`);
    iu.searchParams.set('size', '1');
    iu.searchParams.set('fields', 'document_type,citation_count,texkeys');
    const ir = await fetch(iu.toString(), {
      headers: { 'User-Agent': INSPIRE_USER_AGENT, Accept: 'application/json' },
      signal: AbortSignal.timeout(4500),
    });
    if (ir.ok) {
      const json = (await ir.json()) as {
        hits?: { hits?: Array<{ id?: string | number; metadata?: Record<string, unknown> }> };
      };
      const hit = json.hits?.hits?.[0];
      const meta = hit?.metadata;
      if (hit?.id && meta) {
        paper.inspireId = String(hit.id);
        paper.inspireUrl = `https://inspirehep.net/literature/${hit.id}`;
        if (Array.isArray(meta.document_type) && meta.document_type.length) {
          paper.documentTypes = meta.document_type.map(String);
        }
        if (typeof meta.citation_count === 'number') {
          paper.citationCount = meta.citation_count;
        }
        if (Array.isArray(meta.texkeys) && meta.texkeys[0]) {
          paper.texkey = String(meta.texkeys[0]);
        }
      }
    }
  } catch {
    // Non-fatal INSPIRE enrichment failure
  }
  return paper;
}

function parseInspireLiteratureJson(
  payload: Record<string, unknown>,
  queryUrl: string
): InspireLiteratureResult {
  const hitsObj = (payload.hits || {}) as {
    total?: number | { value?: number };
    hits?: Array<{ id?: string | number; created?: string; updated?: string; metadata?: Record<string, unknown> }>;
  };
  const totalResults =
    typeof hitsObj.total === 'number' ? hitsObj.total : Number(hitsObj.total?.value ?? 0);

  const papers: ArxivPaper[] = [];
  for (const hit of hitsObj.hits || []) {
    const inspireId = hit.id !== undefined ? String(hit.id) : '';
    const meta = hit.metadata;
    if (!inspireId || !meta) continue;

    const titles = meta.titles as Array<{ title?: string }> | undefined;
    const title = titles?.[0]?.title?.trim() || 'Untitled INSPIRE Record';

    const rawAuthors = (meta.authors as Array<Record<string, unknown>> | undefined) || [];
    const authorDetails: AuthorDetail[] = [];
    for (const a of rawAuthors) {
      const name = formatInspireAuthorName(String(a.full_name || ''));
      if (!name) continue;
      const refUrl = (a.record as { $ref?: string } | undefined)?.$ref;
      const recid =
        a.recid !== undefined
          ? String(a.recid)
          : refUrl
            ? refUrl.split('/').pop()
            : undefined;
      const affs = a.affiliations as Array<{ value?: string }> | undefined;
      authorDetails.push({
        name,
        inspireRecid: recid,
        affiliation: affs?.[0]?.value,
      });
    }

    const eprints = meta.arxiv_eprints as Array<{ value?: string; categories?: string[] }> | undefined;
    const firstEprint = eprints?.[0];
    const arxivId = firstEprint?.value?.trim() || undefined;

    const cats = new Set<string>();
    for (const c of (meta.primary_arxiv_category as string[] | undefined) || []) cats.add(c);
    for (const c of firstEprint?.categories || []) cats.add(c);
    for (const c of (meta.inspire_categories as Array<{ term?: string }> | undefined) || []) {
      if (c.term) cats.add(c.term);
    }
    const categories = cats.size ? Array.from(cats) : ['HEP'];

    const abstracts = meta.abstracts as Array<{ value?: string }> | undefined;
    const abstract = (abstracts?.[0]?.value || '').replace(/\s+/g, ' ').trim();

    const docTypes = ((meta.document_type as string[] | undefined) || [])
      .map((s) => String(s).trim())
      .filter(Boolean);

    const dois = meta.dois as Array<{ value?: string }> | undefined;
    const doi = dois?.[0]?.value?.trim();

    const pubInfo = (meta.publication_info as Array<Record<string, unknown>> | undefined)?.[0];
    let journalRef: string | undefined;
    if (pubInfo?.journal_title) {
      const parts = [String(pubInfo.journal_title)];
      if (pubInfo.journal_volume) parts.push(String(pubInfo.journal_volume));
      if (pubInfo.year) parts.push(`(${pubInfo.year})`);
      if (pubInfo.page_start) parts.push(String(pubInfo.page_start));
      journalRef = parts.join(' ');
    }

    const docs = meta.documents as Array<{ url?: string }> | undefined;
    const directDocUrl = docs?.find((d) => d.url)?.url;
    const published =
      String(meta.earliest_date || meta.preprint_date || hit.created || new Date().toISOString());
    const updated = String(hit.updated || published);
    const inspireUrl = `https://inspirehep.net/literature/${inspireId}`;

    const texkeys = meta.texkeys as string[] | undefined;

    papers.push({
      id: arxivId || `inspire:${inspireId}`,
      versionedId: arxivId ? `${arxivId}v1` : `inspire:${inspireId}`,
      title,
      authors: authorDetails.map((a) => a.name),
      abstract,
      primaryCategory: categories[0],
      categories,
      published,
      updated,
      pdfUrl: arxivId ? `https://arxiv.org/pdf/${arxivId}` : directDocUrl || inspireUrl,
      absUrl: arxivId ? `https://arxiv.org/abs/${arxivId}` : inspireUrl,
      htmlUrl: arxivId ? `https://arxiv.org/html/${arxivId}v1` : inspireUrl,
      doi,
      journalRef,
      source: 'inspirehep',
      inspireId,
      inspireUrl,
      documentTypes: docTypes.length ? docTypes : undefined,
      citationCount: typeof meta.citation_count === 'number' ? meta.citation_count : undefined,
      texkey: texkeys?.[0],
      authorDetails: authorDetails.length ? authorDetails : undefined,
    });
  }

  return {
    papers,
    totalResults,
    queryUrl,
    fetchedAt: new Date().toISOString(),
  };
}

function stripHtmlParagraphs(html: string): string {
  const withBreaks = html
    .replace(/<br\s*\/?>/gi, '\n')
    .replace(/<\/(p|div|li)>/gi, '\n\n');
  const plain = decodeXmlEntities(withBreaks.replace(/<[^>]+>/g, ''));
  return plain
    .split(/\n/)
    .map((l) => l.replace(/\s+/g, ' ').trim())
    .filter(Boolean)
    .join('\n\n');
}

function parseInspireJobsJson(
  payload: Record<string, unknown>,
  queryUrl: string
): InspireJobsResult {
  const hitsObj = (payload.hits || {}) as {
    total?: number | { value?: number };
    hits?: Array<{ id?: string | number; updated?: string; metadata?: Record<string, unknown> }>;
  };
  const totalResults =
    typeof hitsObj.total === 'number' ? hitsObj.total : Number(hitsObj.total?.value ?? 0);

  const jobs: InspireJob[] = [];
  for (const hit of hitsObj.hits || []) {
    const id = hit.id !== undefined ? String(hit.id) : '';
    const meta = hit.metadata;
    if (!id || !meta) continue;

    const institutions = ((meta.institutions as Array<{ value?: string }>) || [])
      .map((i) => i.value || '')
      .filter(Boolean);
    const ranks = ((meta.ranks as string[]) || []).filter(Boolean);
    const regions = ((meta.regions as string[]) || []).filter(Boolean);
    const categories = ((meta.arxiv_categories as string[]) || []).filter(Boolean);
    const urls = ((meta.urls as Array<{ value?: string }>) || [])
      .map((u) => u.value || '')
      .filter(Boolean);
    const contacts = ((meta.contact_details as Array<{ name?: string; email?: string }>) || []).map(
      (c) => ({ name: c.name, email: c.email })
    );

    jobs.push({
      id,
      position: String(meta.position || 'Research Position').trim(),
      institutions,
      ranks,
      regions,
      status: String(meta.status || 'open'),
      deadlineDate: meta.deadline_date ? String(meta.deadline_date) : undefined,
      categories,
      descriptionText: stripHtmlParagraphs(String(meta.description || '')),
      urls,
      contacts,
      inspireUrl: `https://inspirehep.net/jobs/${id}`,
      updated: hit.updated ? String(hit.updated) : undefined,
    });
  }

  return {
    jobs,
    totalResults,
    queryUrl,
    fetchedAt: new Date().toISOString(),
  };
}

function pdfSafeFilename(paperId: string): string {
  return `${paperId.replace(/[^A-Za-z0-9._-]/g, '_')}.pdf`;
}

async function getCachedOrDownloadPdf(paperId: string, overridePdfUrl?: string): Promise<Buffer> {
  const cleanId = normalizeArxivId(paperId);
  const file = path.join(PDFS_DIR, pdfSafeFilename(cleanId));
  if (fs.existsSync(file)) {
    const buf = fs.readFileSync(file);
    if (buf.subarray(0, 4).toString() === '%PDF') return buf;
  }

  const targetUrl =
    overridePdfUrl && overridePdfUrl.startsWith('http')
      ? overridePdfUrl
      : `https://arxiv.org/pdf/${cleanId}`;
  const res = await fetch(targetUrl, {
    headers: { 'User-Agent': ARXIV_USER_AGENT, Accept: 'application/pdf,*/*' },
  });
  if (!res.ok) throw new Error(`PDF download returned HTTP ${res.status}`);
  const buf = Buffer.from(await res.arrayBuffer());
  if (buf.subarray(0, 4).toString() !== '%PDF') {
    throw new Error('Source did not return a valid PDF binary stream.');
  }
  fs.writeFileSync(file, buf);
  return buf;
}

function doesAuthorMatch(queryName: string, meta: Record<string, unknown>): boolean {
  const normTokens = (s: string) =>
    s
      .toLowerCase()
      .replace(/[^a-z0-9]+/g, ' ')
      .trim()
      .split(/\s+/)
      .filter(Boolean);
  const qt = normTokens(queryName);
  if (!qt.length) return false;
  const nameObj = (meta.name || {}) as {
    value?: string;
    preferred_name?: string;
    name_variants?: string[];
  };
  const candidates = [
    nameObj.value,
    nameObj.preferred_name,
    ...(nameObj.name_variants || []),
  ].filter(Boolean) as string[];
  if (!candidates.length) return false;

  const comma = queryName.indexOf(',');
  const surname = comma !== -1 ? normTokens(queryName.slice(0, comma))[0] || qt[0] : qt[qt.length - 1];
  const initial =
    comma !== -1
      ? normTokens(queryName.slice(comma + 1))[0]?.[0]
      : qt.length > 1
        ? qt[0][0]
        : undefined;

  return candidates.some((cand) => {
    const ct = normTokens(cand);
    if (!ct.includes(surname)) return false;
    if (!initial) return true;
    return ct.some((t) => t !== surname && t.startsWith(initial));
  });
}

async function handleMcpJsonRpc(reqBody: Record<string, unknown>): Promise<Record<string, unknown>> {
  const started = Date.now();
  const id = reqBody.id ?? null;
  const method = String(reqBody.method || '');
  const params = (reqBody.params || {}) as Record<string, unknown>;
  const cfg = getConfig();

  const makeOk = (result: unknown, toolName?: string, summary = 'OK') => {
    appendMcpActivity({
      transport: 'sandbox',
      method,
      toolName,
      status: 'ok',
      summary,
      durationMs: Date.now() - started,
    });
    return { jsonrpc: '2.0', id, result };
  };
  const makeErr = (code: number, message: string, toolName?: string) => {
    appendMcpActivity({
      transport: 'sandbox',
      method,
      toolName,
      status: 'error',
      summary: message,
      durationMs: Date.now() - started,
    });
    return { jsonrpc: '2.0', id, error: { code, message } };
  };

  if (method === 'initialize') {
    return makeOk({
      protocolVersion: '2024-11-05',
      capabilities: { tools: {} },
      serverInfo: { name: 'arXivLab MCP Server', version: '2.3.0' },
    });
  }
  if (method === 'tools/list') {
    return makeOk({
      tools: [
        { name: 'arxiv_search', description: 'Search live arXiv preprints', inputSchema: { type: 'object' } },
        { name: 'arxiv_get_paper', description: 'Fetch full metadata for an arXiv ID', inputSchema: { type: 'object' } },
        { name: 'arxiv_library_list', description: 'List papers saved in local arXivLab library', inputSchema: { type: 'object' } },
        { name: 'arxiv_library_save', description: 'Save an arXiv paper ID to local library', inputSchema: { type: 'object' } },
        { name: 'inspire_search_literature', description: 'Search INSPIRE-HEP literature records', inputSchema: { type: 'object' } },
        { name: 'inspire_search_jobs', description: 'Search INSPIRE-HEP physics job postings', inputSchema: { type: 'object' } },
      ],
    });
  }
  if (method === 'tools/call') {
    const toolName = String(params.name || '');
    const args = (params.arguments || {}) as Record<string, unknown>;
    try {
      let data: unknown;
      if (toolName === 'arxiv_search') {
        data = await runArxivSearch({
          query: String(args.query || ''),
          maxResults: Number(args.maxResults || 10),
        });
      } else if (toolName === 'arxiv_get_paper') {
        data = await fetchPaperByIdLive(String(args.id || ''));
      } else if (toolName === 'arxiv_library_list') {
        data = getLibrary();
      } else if (toolName === 'arxiv_library_save') {
        if (cfg.mcp.permissionMode === 'read_only') {
          return makeErr(-32001, 'MCP Server is in read_only permission mode.', toolName);
        }
        const paper = await fetchPaperByIdLive(String(args.id || ''));
        const lib = getLibrary().filter((p) => p.id !== paper.id);
        const saved: SavedPaper = {
          ...paper,
          savedAt: new Date().toISOString(),
          tags: Array.isArray(args.tags) ? args.tags.map(String) : [],
          notes: String(args.notes || ''),
          highlights: [],
        };
        lib.unshift(saved);
        saveLibrary(lib);
        data = saved;
      } else if (toolName === 'inspire_search_literature') {
        const url = buildInspireLiteratureUrl({
          query: String(args.query || ''),
          field: 'all',
          documentType: '',
          subject: '',
          yearFrom: '',
          yearTo: '',
          minCitations: 0,
          sortBy: 'mostrecent',
          size: Number(args.size || 10),
        });
        const r = await fetch(url, { headers: { 'User-Agent': INSPIRE_USER_AGENT, Accept: 'application/json' } });
        data = parseInspireLiteratureJson((await r.json()) as Record<string, unknown>, url);
      } else if (toolName === 'inspire_search_jobs') {
        const url = buildInspireJobsUrl({
          query: String(args.query || ''),
          status: 'open',
          rank: String(args.rank || ''),
          region: String(args.region || ''),
          category: String(args.category || ''),
          size: Number(args.size || 10),
        });
        const r = await fetch(url, { headers: { 'User-Agent': INSPIRE_USER_AGENT, Accept: 'application/json' } });
        data = parseInspireJobsJson((await r.json()) as Record<string, unknown>, url);
      } else {
        return makeErr(-32601, `Unknown MCP tool "${toolName}"`, toolName);
      }
      return makeOk(
        { content: [{ type: 'text', text: JSON.stringify(data, null, 2) }] },
        toolName,
        `Executed ${toolName}`
      );
    } catch (err: unknown) {
      return makeErr(-32000, (err as Error).message, toolName);
    }
  }
  return makeErr(-32601, `Unsupported MCP method "${method}"`);
}

async function startServer() {
  const app = express();
  app.use(express.json({ limit: '25mb' }));

  app.get('/api/health', (_req, res) => {
    res.json({ ok: true, mode: 'express-companion', port: PORT });
  });

  app.get('/api/app-info', (_req, res) => {
    const files = fs.existsSync(PDFS_DIR) ? fs.readdirSync(PDFS_DIR) : [];
    let bytes = 0;
    for (const f of files) {
      try {
        bytes += fs.statSync(path.join(PDFS_DIR, f)).size;
      } catch {
        // Ignore stat error
      }
    }
    res.json({
      version: '2.3.0',
      dataDir: DATA_DIR,
      pdfsDir: PDFS_DIR,
      cachedPdfCount: files.length,
      cachedPdfBytes: bytes,
      executablePath: 'arxivlab-web-companion (Rust/Tauri binary builds in Linux AppImage)',
    });
  });

  app.post('/api/arxiv/search', async (req, res) => {
    try {
      res.json(await runArxivSearch(req.body || {}));
    } catch (err: unknown) {
      res.status(502).json({ error: (err as Error).message });
    }
  });

  app.get('/api/arxiv/browse', async (req, res) => {
    try {
      const result = await browseArxivMailingList({
        category: String(req.query.category || 'hep-th'),
        mode: (String(req.query.mode || 'new') as ArxivFeedScope),
        section: (String(req.query.section || 'all') as ArxivBrowseSection),
        filterText: String(req.query.filterText || ''),
        maxResults: Number(req.query.maxResults || 50),
      });
      res.json(result);
    } catch (err: unknown) {
      res.status(502).json({ error: (err as Error).message });
    }
  });

  app.get('/api/arxiv/paper', async (req, res) => {
    try {
      res.json(await fetchPaperByIdLive(String(req.query.id || '')));
    } catch (err: unknown) {
      res.status(404).json({ error: (err as Error).message });
    }
  });

  app.get('/api/arxiv/pdf', async (req, res) => {
    try {
      const id = String(req.query.id || '');
      const overrideUrl = req.query.pdfUrl ? String(req.query.pdfUrl) : undefined;
      if (!id) return res.status(400).send('Missing paper id');
      const buf = await getCachedOrDownloadPdf(id, overrideUrl);
      res.setHeader('Content-Type', 'application/pdf');
      res.setHeader('Cache-Control', 'public, max-age=3600');
      res.send(buf);
    } catch (err: unknown) {
      res.status(502).send((err as Error).message);
    }
  });

  app.post('/api/arxiv/fulltext', async (req, res) => {
    try {
      const paper = (req.body?.paper || {}) as ArxivPaper;
      if (paper.htmlUrl && paper.htmlUrl.includes('arxiv.org/html/')) {
        const htmlRes = await fetch(paper.htmlUrl, {
          headers: { 'User-Agent': ARXIV_USER_AGENT },
          signal: AbortSignal.timeout(12000),
        });
        if (htmlRes.ok) {
          const html = await htmlRes.text();
          const articleMatch = html.match(/<article[^>]*>([\s\S]*?)<\/article>/i);
          const bodyHtml = articleMatch ? articleMatch[1] : html;
          const cleanText = stripHtmlParagraphs(bodyHtml).slice(0, 65000);
          if (cleanText.length > 250) {
            return res.json({ source: 'arxiv-html', text: cleanText });
          }
        }
      }
      res.json({
        source: 'abstract-fallback',
        text: `${paper.title || ''}\n\nAuthors: ${(paper.authors || []).join(', ')}\n\nAbstract:\n${paper.abstract || 'No abstract available.'}`,
      });
    } catch (err: unknown) {
      res.status(502).json({ error: (err as Error).message });
    }
  });

  app.post('/api/inspire/literature', async (req, res) => {
    try {
      const params = req.body as InspireLiteratureParams;
      const url = buildInspireLiteratureUrl(params);
      const ir = await fetch(url, {
        headers: { 'User-Agent': INSPIRE_USER_AGENT, Accept: 'application/json' },
      });
      if (!ir.ok) throw new Error(`INSPIRE-HEP API returned HTTP ${ir.status}`);
      const payload = (await ir.json()) as Record<string, unknown>;
      res.json(parseInspireLiteratureJson(payload, url));
    } catch (err: unknown) {
      res.status(502).json({ error: (err as Error).message });
    }
  });

  app.post('/api/inspire/jobs', async (req, res) => {
    try {
      const params = req.body as InspireJobsParams;
      const url = buildInspireJobsUrl(params);
      const ir = await fetch(url, {
        headers: { 'User-Agent': INSPIRE_USER_AGENT, Accept: 'application/json' },
      });
      if (!ir.ok) throw new Error(`INSPIRE-HEP Jobs API returned HTTP ${ir.status}`);
      const payload = (await ir.json()) as Record<string, unknown>;
      res.json(parseInspireJobsJson(payload, url));
    } catch (err: unknown) {
      res.status(502).json({ error: (err as Error).message });
    }
  });

  app.get('/api/inspire/author', async (req, res) => {
    const name = String(req.query.name || '').trim();
    const knownRecid = req.query.inspireRecid ? String(req.query.inspireRecid).trim() : '';
    const arxivUrl = `https://arxiv.org/search/?query=${encodeURIComponent(`"${name}"`)}&searchtype=author`;
    const googleScholarUrl = `https://scholar.google.com/scholar?q=${encodeURIComponent(`author:"${name}"`)}`;

    const out: AuthorResolution = {
      name,
      arxivUrl,
      arxivPaperCount: 0,
      arxivSamplePapers: [],
      googleScholarUrl,
      hasDirectPage: false,
    };

    try {
      const target = knownRecid
        ? `https://inspirehep.net/api/authors/${encodeURIComponent(knownRecid)}`
        : `https://inspirehep.net/api/authors?q=${encodeURIComponent(name)}&size=5`;
      const [ir, ar] = await Promise.allSettled([
        fetch(target, { headers: { 'User-Agent': INSPIRE_USER_AGENT, Accept: 'application/json' } }),
        runArxivSearch({ query: name, field: 'au', categories: [], maxResults: 3 }),
      ]);

      if (ir.status === 'fulfilled' && ir.value.ok) {
        const json = (await ir.value.json()) as Record<string, unknown>;
        const hit = knownRecid
          ? (json as { id?: string | number; metadata?: Record<string, unknown> })
          : (
              (json.hits as { hits?: Array<{ id?: string | number; metadata?: Record<string, unknown> }> })
                ?.hits || []
            ).find((cand) => cand.metadata && doesAuthorMatch(name, cand.metadata));
        if (hit?.id && hit.metadata) {
          out.inspireRecid = String(hit.id);
          out.inspireUrl = `https://inspirehep.net/authors/${hit.id}`;
          const pos = (hit.metadata.positions as Array<{ current?: boolean; institution?: string }>) || [];
          const curr = pos.find((p) => p.current) || pos[0];
          out.inspireAffiliation = curr?.institution;
          const ids = (hit.metadata.ids as Array<{ schema?: string; value?: string }>) || [];
          out.inspireOrcid = ids.find((i) => i.schema === 'ORCID')?.value;
          out.inspireCategories = ((hit.metadata.arxiv_categories as string[]) || []).slice(0, 4);
        }
      }

      if (ar.status === 'fulfilled') {
        out.arxivPaperCount = Math.max(ar.value.totalResults, ar.value.papers.length);
        out.arxivSamplePapers = ar.value.papers.slice(0, 3).map((p) => ({
          id: p.id,
          title: p.title,
          published: p.published,
        }));
      }
      out.hasDirectPage = Boolean(out.inspireUrl || out.arxivPaperCount > 0);
    } catch {
      // Return baseline links on network timeout
    }
    res.json(out);
  });

  app.get('/api/library', (_req, res) => {
    res.json({ papers: getLibrary() });
  });

  app.post('/api/library/paper', (req, res) => {
    const { paper, tags, notes, highlights } = req.body as {
      paper: ArxivPaper;
      tags?: string[];
      notes?: string;
      highlights?: PdfHighlight[];
    };
    if (!paper?.id) return res.status(400).json({ error: 'Missing paper payload' });
    const lib = getLibrary();
    const idx = lib.findIndex((p) => p.id === paper.id);
    const existing = idx >= 0 ? lib[idx] : undefined;
    const merged: SavedPaper = {
      ...paper,
      savedAt: existing?.savedAt || new Date().toISOString(),
      tags: tags ?? existing?.tags ?? [],
      notes: notes ?? existing?.notes ?? '',
      highlights: highlights ?? existing?.highlights ?? [],
      zoteroItemKey: existing?.zoteroItemKey,
      zoteroSyncedAt: existing?.zoteroSyncedAt,
    };
    if (idx >= 0) lib[idx] = merged;
    else lib.unshift(merged);
    saveLibrary(lib);
    res.json({ papers: lib });
  });

  app.patch('/api/library/annotations', (req, res) => {
    const { id, tags, notes, highlights } = req.body as {
      id: string;
      tags?: string[];
      notes?: string;
      highlights?: PdfHighlight[];
    };
    const lib = getLibrary();
    const idx = lib.findIndex((p) => p.id === id);
    if (idx < 0) return res.status(404).json({ error: `Paper "${id}" not found in library.` });
    if (tags !== undefined) lib[idx].tags = tags;
    if (notes !== undefined) lib[idx].notes = notes;
    if (highlights !== undefined) lib[idx].highlights = highlights;
    saveLibrary(lib);
    res.json({ papers: lib });
  });

  app.delete('/api/library/paper', (req, res) => {
    const id = String(req.query.id || '');
    const next = getLibrary().filter((p) => p.id !== id);
    saveLibrary(next);
    res.json({ papers: next });
  });

  app.post('/api/library/merge', (req, res) => {
    const incoming = ((req.body?.papers || []) as SavedPaper[]).filter((p) => p?.id);
    const lib = getLibrary();
    const map = new Map(lib.map((p) => [p.id, p]));
    let addedCount = 0;
    for (const p of incoming) {
      if (!map.has(p.id)) {
        addedCount += 1;
        map.set(p.id, p);
      }
    }
    const merged = Array.from(map.values());
    saveLibrary(merged);
    res.json({
      ok: true,
      message: `Merged ${addedCount} new paper(s); ${merged.length} total in library.`,
      addedCount,
      papers: merged,
    });
  });

  app.get('/api/config', (_req, res) => res.json(getConfig()));
  app.put('/api/config', (req, res) => {
    const next = req.body as AppConfig;
    writeJson(CONFIG_PATH, next);
    res.json(next);
  });

  app.post('/api/zotero/verify', async (req, res) => {
    const cfg = getConfig();
    if (req.body?.config) {
      cfg.zotero = req.body.config;
      writeJson(CONFIG_PATH, cfg);
    }
    try {
      if (cfg.zotero.mode === 'local_desktop') {
        const base = cfg.zotero.localEndpoint.replace(/\/+$/, '');
        const r = await fetch(`${base}/connector/ping`, {
          headers: { 'Zotero-Allowed-Request': 'true' },
          signal: AbortSignal.timeout(4000),
        });
        if (!r.ok) throw new Error(`Zotero Connector ping returned HTTP ${r.status}`);
        return res.json({
          ok: true,
          message: 'Connected to local Zotero Desktop Connector.',
          collections: [],
        });
      }
      if (!cfg.zotero.userId || !cfg.zotero.apiKey) {
        return res.json({
          ok: false,
          message: 'Enter both Zotero User ID and API Key first.',
          collections: [],
        });
      }
      const r = await fetch(
        `https://api.zotero.org/users/${encodeURIComponent(cfg.zotero.userId)}/collections`,
        {
          headers: { 'Zotero-API-Key': cfg.zotero.apiKey, 'Zotero-API-Version': '3' },
        }
      );
      if (!r.ok) throw new Error(`Zotero Web API returned HTTP ${r.status}`);
      const raw = (await r.json()) as Array<{ key?: string; data?: { name?: string }; meta?: { numItems?: number } }>;
      const collections = raw.map((c) => ({
        key: c.key || '',
        name: c.data?.name || 'Untitled',
        numItems: c.meta?.numItems,
      }));
      res.json({
        ok: true,
        message: `Verified Zotero Web API (${collections.length} collection(s)).`,
        collections,
      });
    } catch (err: unknown) {
      res.json({ ok: false, message: (err as Error).message, collections: [] });
    }
  });

  app.post('/api/zotero/push', async (req, res) => {
    const cfg = getConfig();
    const papers = (req.body?.papers || []) as SavedPaper[];
    try {
      if (cfg.zotero.mode === 'local_desktop') {
        const base = cfg.zotero.localEndpoint.replace(/\/+$/, '');
        const items = papers.map((p) => ({
          itemType: 'preprint',
          title: p.title,
          creators: p.authors.map((a) => {
            const parts = a.trim().split(/\s+/);
            const lastName = parts.pop() || a;
            return { creatorType: 'author', firstName: parts.join(' '), lastName };
          }),
          abstractNote: p.abstract,
          date: p.published.slice(0, 10),
          url: p.absUrl,
          DOI: p.doi || '',
          repository: 'arXiv',
          archiveID: `arXiv:${p.id}`,
          tags: (p.tags || []).map((tag) => ({ tag })),
        }));
        const r = await fetch(`${base}/connector/saveItems`, {
          method: 'POST',
          headers: { 'Content-Type': 'application/json', 'Zotero-Allowed-Request': 'true' },
          body: JSON.stringify({ items, uri: papers[0]?.absUrl || 'https://arxiv.org' }),
        });
        if (!r.ok && r.status !== 201) throw new Error(`Zotero Connector HTTP ${r.status}`);
        return res.json({
          ok: true,
          message: `Pushed ${papers.length} paper(s) to Zotero Desktop.`,
          syncedIds: papers.map((p) => p.id),
          failed: [],
        });
      }
      if (!cfg.zotero.userId || !cfg.zotero.apiKey) {
        throw new Error('Zotero User ID & API Key are required for Web API push.');
      }
      const items = papers.map((p) => ({
        itemType: 'journalArticle',
        title: p.title,
        creators: p.authors.map((a) => {
          const parts = a.trim().split(/\s+/);
          const lastName = parts.pop() || a;
          return { creatorType: 'author', firstName: parts.join(' '), lastName };
        }),
        abstractNote: p.abstract,
        date: p.published.slice(0, 10),
        url: p.absUrl,
        DOI: p.doi || '',
        extra: `arXiv:${p.id}`,
        collections: cfg.zotero.defaultCollectionKey ? [cfg.zotero.defaultCollectionKey] : [],
        tags: (p.tags || []).map((tag) => ({ tag })),
      }));
      const r = await fetch(
        `https://api.zotero.org/users/${encodeURIComponent(cfg.zotero.userId)}/items`,
        {
          method: 'POST',
          headers: {
            'Content-Type': 'application/json',
            'Zotero-API-Key': cfg.zotero.apiKey,
            'Zotero-API-Version': '3',
          },
          body: JSON.stringify(items),
        }
      );
      if (!r.ok) throw new Error(`Zotero Web API returned HTTP ${r.status}`);
      res.json({
        ok: true,
        message: `Synced ${papers.length} paper(s) to Zotero Web Library.`,
        syncedIds: papers.map((p) => p.id),
        failed: [],
      });
    } catch (err: unknown) {
      res.json({
        ok: false,
        message: (err as Error).message,
        syncedIds: [],
        failed: papers.map((p) => ({ id: p.id, error: (err as Error).message })),
      });
    }
  });

  app.post('/api/cloud/custom/test', async (req, res) => {
    const cloudCfg = req.body as CustomCloudConfig;
    const cfg = getConfig();
    cfg.cloud = cloudCfg;
    writeJson(CONFIG_PATH, cfg);
    try {
      if (!cloudCfg.endpointUrl.trim()) throw new Error('Enter an endpoint URL first.');
      const auth =
        cloudCfg.username || cloudCfg.passwordOrToken
          ? `Basic ${Buffer.from(`${cloudCfg.username}:${cloudCfg.passwordOrToken}`).toString('base64')}`
          : '';
      const r = await fetch(cloudCfg.endpointUrl, {
        method: cloudCfg.provider === 'webdav' ? 'OPTIONS' : 'GET',
        headers: auth ? { Authorization: auth } : undefined,
        signal: AbortSignal.timeout(7000),
      });
      res.json({
        ok: r.ok || r.status === 207 || r.status === 405,
        message: `Endpoint responded with HTTP ${r.status}`,
      });
    } catch (err: unknown) {
      res.json({ ok: false, message: (err as Error).message });
    }
  });

  app.post('/api/cloud/custom/push', async (_req, res) => {
    const cfg = getConfig();
    const papers = getLibrary();
    try {
      if (!cfg.cloud.endpointUrl.trim()) throw new Error('Configure a cloud endpoint URL first.');
      const cleanBase = cfg.cloud.endpointUrl.replace(/\/+$/, '');
      const remotePath = `/${cfg.cloud.remotePath.replace(/^\/+|\/+$/g, '')}`;
      const targetUrl =
        cfg.cloud.provider === 'webdav' ? `${cleanBase}${remotePath}/library.json` : cleanBase;
      const auth =
        cfg.cloud.username || cfg.cloud.passwordOrToken
          ? `Basic ${Buffer.from(`${cfg.cloud.username}:${cfg.cloud.passwordOrToken}`).toString('base64')}`
          : '';
      const r = await fetch(targetUrl, {
        method: cfg.cloud.provider === 'webdav' ? 'PUT' : 'POST',
        headers: {
          'Content-Type': 'application/json',
          ...(auth ? { Authorization: auth } : {}),
        },
        body: JSON.stringify({ exportedAt: new Date().toISOString(), papers }, null, 2),
      });
      if (!r.ok && r.status !== 201 && r.status !== 204) {
        throw new Error(`Remote returned HTTP ${r.status}`);
      }
      const syncedAt = new Date().toISOString();
      cfg.cloud.lastSyncedAt = syncedAt;
      writeJson(CONFIG_PATH, cfg);
      res.json({ ok: true, syncedAt, message: `Uploaded ${papers.length} paper(s) to remote.` });
    } catch (err: unknown) {
      res.status(502).json({ error: (err as Error).message });
    }
  });

  app.post('/api/cloud/custom/pull', async (_req, res) => {
    const cfg = getConfig();
    try {
      if (!cfg.cloud.endpointUrl.trim()) throw new Error('Configure a cloud endpoint URL first.');
      const cleanBase = cfg.cloud.endpointUrl.replace(/\/+$/, '');
      const remotePath = `/${cfg.cloud.remotePath.replace(/^\/+|\/+$/g, '')}`;
      const targetUrl =
        cfg.cloud.provider === 'webdav' ? `${cleanBase}${remotePath}/library.json` : cleanBase;
      const auth =
        cfg.cloud.username || cfg.cloud.passwordOrToken
          ? `Basic ${Buffer.from(`${cfg.cloud.username}:${cfg.cloud.passwordOrToken}`).toString('base64')}`
          : '';
      const r = await fetch(targetUrl, { headers: auth ? { Authorization: auth } : undefined });
      if (!r.ok) throw new Error(`Remote returned HTTP ${r.status}`);
      const payload = (await r.json()) as { papers?: SavedPaper[] } | SavedPaper[];
      const remote = Array.isArray(payload) ? payload : payload.papers || [];
      const lib = getLibrary();
      const map = new Map(lib.map((p) => [p.id, p]));
      let addedCount = 0;
      for (const p of remote) {
        if (p?.id && !map.has(p.id)) {
          addedCount += 1;
          map.set(p.id, p);
        }
      }
      const merged = Array.from(map.values());
      saveLibrary(merged);
      res.json({
        ok: true,
        addedCount,
        papers: merged,
        message: `Pulled & merged ${addedCount} new paper(s).`,
      });
    } catch (err: unknown) {
      res.status(502).json({ error: (err as Error).message });
    }
  });

  app.post('/api/cloud/gdrive/signin', (_req, res) => {
    res.status(400).json({
      error:
        'Google Drive OAuth loopback listener requires the native Linux AppImage / Tauri Desktop runtime.',
    });
  });

  app.post('/api/mcp/sandbox', async (req, res) => {
    res.json(await handleMcpJsonRpc((req.body || {}) as Record<string, unknown>));
  });

  app.get('/api/mcp/activity', (_req, res) => {
    res.json({ entries: getMcpActivity() });
  });

  app.post('/api/network/dns-probe', async (_req, res) => {
    const cfg = getConfig();
    const servers =
      cfg.network.dnsPreset === 'custom'
        ? cfg.network.customDnsServers
        : cfg.network.dnsPreset === 'cloudflare'
          ? ['1.1.1.1', '1.0.0.1']
          : cfg.network.dnsPreset === 'google'
            ? ['8.8.8.8', '8.8.4.4']
            : cfg.network.dnsPreset === 'quad9'
              ? ['9.9.9.9', '149.112.112.112']
              : cfg.network.dnsPreset === 'opendns'
                ? ['208.67.222.222', '208.67.220.220']
                : [];
    const resolver = new dns.Resolver();
    if (servers.length) {
      try {
        resolver.setServers(servers);
      } catch {
        // Ignore invalid server list
      }
    }
    const hosts = ['export.arxiv.org', 'arxiv.org', 'inspirehep.net', 'api.zotero.org'];
    const results: DnsProbeResult[] = [];
    for (const host of hosts) {
      const t0 = Date.now();
      try {
        const addresses = await resolver.resolve4(host);
        results.push({ host, addresses, latencyMs: Date.now() - t0, ok: true });
      } catch (err: unknown) {
        results.push({
          host,
          addresses: [],
          latencyMs: Date.now() - t0,
          ok: false,
          error: (err as Error).message,
        });
      }
    }
    res.json({ servers, results });
  });

  const httpServer = http.createServer(app);
  const hmrDisabled = process.env.DISABLE_HMR === 'true';

  if (process.env.NODE_ENV !== 'production') {
    const vite = await createViteServer({
      server: {
        middlewareMode: true,
        hmr: hmrDisabled ? false : { server: httpServer },
        ws: hmrDisabled ? false : { server: httpServer },
        watch: hmrDisabled ? null : undefined,
      },
      appType: 'spa',
    });

    if (hmrDisabled) {
      app.get('/@vite/client', async (req, res, next) => {
        try {
          const transformed = await vite.transformRequest('/@vite/client');
          if (!transformed) return next();
          // Keep Vite's updateStyle/removeStyle/createHotContext intact while disabling WebSocket transport.connect()
          const patched = transformed.code.replace(
            'transport.connect(createHMRHandler(handleMessage));',
            '/* HMR WebSocket disabled via DISABLE_HMR=true */'
          );
          res.setHeader('Content-Type', 'application/javascript');
          res.send(patched);
        } catch (err) {
          next(err);
        }
      });
    }

    app.use(vite.middlewares);
  } else {
    const distDir = path.resolve(process.cwd(), 'dist');
    app.use(express.static(distDir));
    app.get('*', (_req, res) => {
      res.sendFile(path.join(distDir, 'index.html'));
    });
  }

  httpServer.listen(PORT, '0.0.0.0', () => {
    console.log(`arXivLab server listening on http://localhost:${PORT}`);
  });
}

void startServer();
