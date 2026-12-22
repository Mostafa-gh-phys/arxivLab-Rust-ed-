export interface ReleasePlan {
  rawTag: string;
  displayVersion: string;
  safeFilenameVersion: string;
  appImageFilename: string;
  isStrictSemver: boolean;
  dispatchCommand: string;
  tagPushCommand: string;
}

export interface RustModuleSpec {
  id: string;
  file: string;
  title: string;
  crates: string[];
  summary: string;
}

export const RUST_MODULES: RustModuleSpec[] = [
  {
    id: 'arxiv',
    file: 'rust/arxiv.rs',
    title: 'arXiv Search, Mailing Lists & PDF Downloader',
    crates: ['roxmltree', 'scraper', 'reqwest', 'url'],
    summary:
      'Atom XML parser, /list/<cat>/{new,recent,current} HTML scraper, ID normalization, HTML5 full-text extraction, and PDF caching.',
  },
  {
    id: 'inspire',
    file: 'rust/inspire.rs',
    title: 'INSPIRE-HEP Literature, Jobs & Author Resolver',
    crates: ['reqwest', 'serde_json', 'scraper', 'tokio'],
    summary:
      'Literature & HEP Jobs API clients, eprint citation enrichment, and concurrent arXiv + INSPIRE author profile resolution.',
  },
  {
    id: 'pdf',
    file: 'rust/pdf_viewer.rs',
    title: 'Pure-Rust PDF Rasterizer & Highlighter',
    crates: ['hayro', 'eframe'],
    summary:
      'CPU-based pure-Rust PDF page rendering to egui textures with zoom, 4-color region highlights, notes, and Markdown export.',
  },
  {
    id: 'zotero_cloud',
    file: 'rust/zotero.rs · rust/cloud.rs',
    title: 'Zotero API & Cloud Sync (Drive + WebDAV)',
    crates: ['reqwest', 'base64', 'tokio', 'open'],
    summary:
      'Zotero Web API v3 + Local Desktop Connector, Google Drive OAuth loopback flow, WebDAV MKCOL/PROPFIND/PUT, and JSON snapshots.',
  },
  {
    id: 'mcp',
    file: 'rust/mcp.rs',
    title: 'Embedded MCP Server (HTTP, SSE & --mcp-stdio)',
    crates: ['axum', 'tokio-stream', 'serde_json'],
    summary:
      'JSON-RPC 2.0 server exposing 5 research tools and library resources over Streamable HTTP, SSE, or direct binary --mcp-stdio.',
  },
  {
    id: 'network',
    file: 'rust/network.rs',
    title: 'Custom DNS Resolver & Latency Prober',
    crates: ['hickory-resolver', 'reqwest'],
    summary:
      'Custom reqwest::dns::Resolve adapter supporting Cloudflare, Google, Quad9, OpenDNS, and custom IPv4/IPv6 servers.',
  },
];

export function buildReleasePlan(
  rawInput: string,
  prerelease = false,
): ReleasePlan {
  const cleaned = rawInput.trim() || 'v2.3.0';
  const displayVersion = cleaned.startsWith('v') ? cleaned.slice(1) : cleaned;
  const safeDisplay = displayVersion || '2.3.0';
  const safeFilenameVersion = safeDisplay.replace(/[\s/:]+/g, '-');
  const isStrictSemver =
    /^\d+\.\d+\.\d+(?:[+-][0-9A-Za-z.-]+)?$/.test(safeDisplay);

  const prereleaseFlag = prerelease ? ' -f prerelease=true' : '';
  return {
    rawTag: cleaned,
    displayVersion: safeDisplay,
    safeFilenameVersion,
    appImageFilename: `arXivLab-${safeFilenameVersion}-x86_64.AppImage`,
    isStrictSemver,
    dispatchCommand: `gh workflow run release-appimage.yml -f version="${cleaned}" -f publish_release=true${prereleaseFlag}`,
    tagPushCommand: `git tag "${cleaned}" && git push origin "${cleaned}"`,
  };
}

export function filterRustModules(
  modules: RustModuleSpec[],
  query: string,
): RustModuleSpec[] {
  const q = query.trim().toLowerCase();
  if (!q) return modules;
  return modules.filter(
    (m) =>
      m.title.toLowerCase().includes(q) ||
      m.file.toLowerCase().includes(q) ||
      m.summary.toLowerCase().includes(q) ||
      m.crates.some((c) => c.toLowerCase().includes(q)),
  );
}
