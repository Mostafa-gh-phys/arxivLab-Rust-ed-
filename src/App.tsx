import { useMemo, useState } from 'react';
import {
  Check,
  Copy,
  Download,
  FileCode2,
  GitBranch,
  Layers,
  Package,
  Search,
  Terminal,
} from 'lucide-react';
import {
  buildReleasePlan,
  filterRustModules,
  RUST_MODULES,
} from './utils/releaseHelpers';

type PreviewTab = 'overview' | 'workflow' | 'modules';

function AppLogo({ size = 30 }: { size?: number }) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 512 512"
      fill="none"
      aria-hidden="true"
      className="shrink-0"
    >
      <defs>
        <linearGradient
          id="axl-bg"
          x1="256"
          y1="20"
          x2="256"
          y2="492"
          gradientUnits="userSpaceOnUse"
        >
          <stop offset="0%" stopColor="#141E30" />
          <stop offset="100%" stopColor="#090E18" />
        </linearGradient>
        <linearGradient
          id="axl-blue"
          x1="152"
          y1="360"
          x2="360"
          y2="152"
          gradientUnits="userSpaceOnUse"
        >
          <stop offset="0%" stopColor="#2563EB" />
          <stop offset="100%" stopColor="#60A5FA" />
        </linearGradient>
      </defs>
      <rect x="20" y="20" width="472" height="472" rx="112" fill="url(#axl-bg)" />
      <rect
        x="22"
        y="22"
        width="468"
        height="468"
        rx="110"
        stroke="#FFFFFF"
        strokeOpacity="0.10"
        strokeWidth="4"
      />
      <path
        d="M158 158 L354 354"
        stroke="#F8FAFC"
        strokeWidth="40"
        strokeLinecap="round"
      />
      <path
        d="M158 354 L238 274"
        stroke="url(#axl-blue)"
        strokeWidth="40"
        strokeLinecap="round"
      />
      <path
        d="M274 238 L354 158"
        stroke="#F8FAFC"
        strokeWidth="40"
        strokeLinecap="round"
      />
    </svg>
  );
}

const FEATURE_PARITY = [
  'arXiv Atom API search + New / Recent / Current mailing list HTML parser',
  'INSPIRE-HEP Literature & HEP Jobs workspace with citation & texkey enrichment',
  'Clickable Author Profile Resolution across arXiv, INSPIRE-HEP & Google Scholar',
  'Local XDG Library with tags, notes, BibTeX (.bib) & RIS (.ris) export',
  'Pure-Rust PDF rasterization (hayro) + 4-color region highlights & Markdown export',
  'Zotero Web API v3 & Local Desktop Connector (127.0.0.1:23119)',
  'Google Drive OAuth loopback sync, WebDAV (with PDFs), Custom HTTP & JSON backup',
  'Embedded MCP HTTP/SSE server + native --mcp-stdio binary mode + Sandbox',
  'Custom DNS resolver (Cloudflare, Google, Quad9, OpenDNS, Custom) via hickory-resolver',
];

export default function App() {
  const [activeTab, setActiveTab] = useState<PreviewTab>('overview');
  const [versionInput, setVersionInput] = useState('v2.3.0');
  const [prerelease, setPrerelease] = useState(false);
  const [moduleQuery, setModuleQuery] = useState('');
  const [copiedKey, setCopiedKey] = useState<string | null>(null);

  const releasePlan = useMemo(
    () => buildReleasePlan(versionInput, prerelease),
    [versionInput, prerelease],
  );

  const filteredModules = useMemo(
    () => filterRustModules(RUST_MODULES, moduleQuery),
    [moduleQuery],
  );

  const handleCopy = async (key: string, text: string) => {
    try {
      await navigator.clipboard.writeText(text);
      setCopiedKey(key);
      setTimeout(() => setCopiedKey(null), 1600);
    } catch {
      // Clipboard may be restricted in headless contexts
    }
  };

  return (
    <div className="min-h-screen bg-[#f8fafc] text-slate-900">
      <header className="sticky top-0 z-20 border-b border-slate-200 bg-white/95 backdrop-blur">
        <div className="mx-auto flex max-w-6xl items-center justify-between gap-4 px-4 py-2.5 sm:px-6">
          <nav
            aria-label="Primary sections"
            className="flex items-center gap-1 sm:gap-2"
          >
            {(
              [
                ['overview', 'Overview'],
                ['workflow', 'AppImage Release'],
                ['modules', 'Rust Modules'],
              ] as Array<[PreviewTab, string]>
            ).map(([id, label]) => {
              const active = activeTab === id;
              return (
                <button
                  key={id}
                  type="button"
                  onClick={() => setActiveTab(id)}
                  className={`rounded-lg px-3 py-1.5 text-xs font-medium transition-colors sm:text-sm ${
                    active
                      ? 'bg-blue-50 text-blue-700'
                      : 'text-slate-600 hover:bg-slate-100 hover:text-slate-900'
                  }`}
                >
                  {label}
                </button>
              );
            })}
          </nav>

          <div className="flex items-center gap-2.5">
            <AppLogo size={28} />
            <span className="text-sm font-semibold tracking-tight text-slate-900">
              arXivLab
            </span>
            <span className="rounded-md border border-blue-200 bg-blue-50 px-2 py-0.5 font-mono text-[11px] font-medium text-blue-700">
              Rust + egui
            </span>
          </div>
        </div>
      </header>

      <main className="mx-auto max-w-6xl px-4 py-8 sm:px-6">
        {activeTab === 'overview' && (
          <div className="space-y-6">
            <section className="rounded-xl border border-slate-200 bg-white p-6 shadow-xs">
              <div className="flex flex-col gap-4 md:flex-row md:items-center md:justify-between">
                <div className="space-y-1.5">
                  <h1 className="text-xl font-semibold tracking-tight text-slate-900 sm:text-2xl">
                    arXivLab Native Workstation (Rust + egui 0.38)
                  </h1>
                  <p className="max-w-2xl text-sm leading-relaxed text-slate-600">
                    Complete native Linux desktop rewrite of arXivLab using{' '}
                    <code className="rounded bg-slate-100 px-1.5 py-0.5 font-mono text-xs text-slate-800">
                      eframe
                    </code>{' '}
                    (glow/X11/Wayland) and pure-Rust crates, packaged with an
                    automated GitHub Actions workflow for arbitrary-version
                    Linux AppImage releases.
                  </p>
                </div>
                <div className="flex flex-wrap gap-2">
                  <button
                    type="button"
                    onClick={() => setActiveTab('workflow')}
                    className="inline-flex items-center gap-2 rounded-lg bg-blue-600 px-4 py-2 text-xs font-medium text-white transition-colors hover:bg-blue-700"
                  >
                    <Download className="h-3.5 w-3.5" aria-hidden="true" />
                    <span>Configure AppImage Release</span>
                  </button>
                  <button
                    type="button"
                    onClick={() => setActiveTab('modules')}
                    className="inline-flex items-center gap-2 rounded-lg border border-slate-300 bg-white px-4 py-2 text-xs font-medium text-slate-700 transition-colors hover:bg-slate-50"
                  >
                    <Layers className="h-3.5 w-3.5" aria-hidden="true" />
                    <span>Inspect Rust Crates</span>
                  </button>
                </div>
              </div>
            </section>

            <section className="grid gap-6 lg:grid-cols-2">
              <div className="rounded-xl border border-slate-200 bg-white p-6 shadow-xs">
                <h2 className="flex items-center gap-2 text-base font-semibold text-slate-900">
                  <Package className="h-4 w-4 text-blue-600" aria-hidden="true" />
                  <span>Feature Parity Checklist</span>
                </h2>
                <ul className="mt-4 space-y-2.5">
                  {FEATURE_PARITY.map((item) => (
                    <li
                      key={item}
                      className="flex items-start gap-2.5 text-sm text-slate-700"
                    >
                      <Check
                        className="mt-0.5 h-4 w-4 shrink-0 text-emerald-600"
                        aria-hidden="true"
                      />
                      <span>{item}</span>
                    </li>
                  ))}
                </ul>
              </div>

              <div className="space-y-4 rounded-xl border border-slate-200 bg-white p-6 shadow-xs">
                <h2 className="flex items-center gap-2 text-base font-semibold text-slate-900">
                  <Terminal className="h-4 w-4 text-blue-600" aria-hidden="true" />
                  <span>Repository Entrypoints</span>
                </h2>
                <div className="space-y-3 text-xs">
                  <div className="rounded-lg border border-slate-200 bg-slate-50 p-3">
                    <div className="font-semibold text-slate-800">
                      Cargo Manifest & Binary Entrypoint
                    </div>
                    <div className="mt-1 font-mono text-slate-600">
                      Cargo.toml · rust/main.rs · rust/app.rs
                    </div>
                  </div>
                  <div className="rounded-lg border border-slate-200 bg-slate-50 p-3">
                    <div className="font-semibold text-slate-800">
                      Linux AppImage CI & GitHub Releases
                    </div>
                    <div className="mt-1 font-mono text-slate-600">
                      .github/workflows/release-appimage.yml
                    </div>
                  </div>
                  <div className="rounded-lg border border-slate-200 bg-slate-50 p-3">
                    <div className="font-semibold text-slate-800">
                      Desktop Assets & Embedded App Icon
                    </div>
                    <div className="mt-1 font-mono text-slate-600">
                      assets/arxivlab.desktop · assets/icon.png
                    </div>
                  </div>
                </div>
              </div>
            </section>
          </div>
        )}

        {activeTab === 'workflow' && (
          <section className="rounded-xl border border-slate-200 bg-white p-6 shadow-xs">
            <div className="flex flex-col gap-2 border-b border-slate-100 pb-4">
              <h1 className="flex items-center gap-2 text-lg font-semibold text-slate-900">
                <GitBranch className="h-5 w-5 text-blue-600" aria-hidden="true" />
                <span>Linux AppImage Arbitrary Version Release Builder</span>
              </h1>
              <p className="text-sm text-slate-600">
                Test any arbitrary version tag (SemVer, calendar version, or
                custom label). The workflow injects{' '}
                <code className="rounded bg-slate-100 px-1 py-0.5 font-mono text-xs">
                  ARXIVLAB_VERSION
                </code>{' '}
                into the compiled binary, packages the x86_64 AppImage, and
                publishes it to GitHub Releases.
              </p>
            </div>

            <div className="mt-5 grid gap-6 md:grid-cols-2">
              <div className="space-y-4">
                <div>
                  <label
                    htmlFor="arbitrary-version-input"
                    className="block text-xs font-semibold uppercase tracking-wide text-slate-600"
                  >
                    Arbitrary Version / Release Tag
                  </label>
                  <input
                    id="arbitrary-version-input"
                    type="text"
                    value={versionInput}
                    onChange={(e) => setVersionInput(e.target.value)}
                    placeholder="e.g. v2.3.0, 2026.12.22, 3.0.0-rc1"
                    className="mt-1.5 w-full rounded-lg border border-slate-300 px-3 py-2 font-mono text-sm text-slate-900 focus:border-blue-600 focus:outline-none"
                  />
                </div>

                <div className="flex flex-wrap gap-2">
                  {['v2.3.0', '2026.12.22', '3.0.0-rc1', 'phys-edition-4'].map(
                    (preset) => (
                      <button
                        key={preset}
                        type="button"
                        onClick={() => setVersionInput(preset)}
                        className="rounded-md border border-slate-200 bg-slate-50 px-2.5 py-1 font-mono text-xs text-slate-700 hover:border-blue-300 hover:bg-blue-50"
                      >
                        {preset}
                      </button>
                    ),
                  )}
                </div>

                <label className="flex items-center gap-2 text-sm text-slate-700">
                  <input
                    type="checkbox"
                    checked={prerelease}
                    onChange={(e) => setPrerelease(e.target.checked)}
                    className="h-4 w-4 rounded border-slate-300 text-blue-600"
                  />
                  <span>Mark GitHub Release as pre-release</span>
                </label>
              </div>

              <div className="space-y-3 rounded-lg border border-slate-200 bg-slate-50 p-4">
                <div className="text-xs font-semibold uppercase tracking-wide text-slate-500">
                  Generated Release Artifacts
                </div>
                <div className="space-y-1.5 text-sm">
                  <div className="flex justify-between gap-2">
                    <span className="text-slate-600">GitHub Release Tag:</span>
                    <span className="font-mono font-medium text-slate-900">
                      {releasePlan.rawTag}
                    </span>
                  </div>
                  <div className="flex justify-between gap-2">
                    <span className="text-slate-600">AppImage Output:</span>
                    <span className="font-mono font-medium text-blue-700">
                      {releasePlan.appImageFilename}
                    </span>
                  </div>
                  <div className="flex justify-between gap-2">
                    <span className="text-slate-600">Cargo.toml Sync:</span>
                    <span className="font-mono text-xs text-slate-700">
                      {releasePlan.isStrictSemver
                        ? `Updates Cargo.toml to ${releasePlan.displayVersion}`
                        : `Injects ARXIVLAB_VERSION=${releasePlan.displayVersion}`}
                    </span>
                  </div>
                </div>

                <div className="pt-2">
                  <div className="flex items-center justify-between text-xs font-medium text-slate-700">
                    <span>Trigger via GitHub CLI</span>
                    <button
                      type="button"
                      onClick={() =>
                        handleCopy('gh', releasePlan.dispatchCommand)
                      }
                      className="inline-flex items-center gap-1 text-blue-600 hover:text-blue-700"
                    >
                      {copiedKey === 'gh' ? (
                        <Check className="h-3.5 w-3.5" aria-hidden="true" />
                      ) : (
                        <Copy className="h-3.5 w-3.5" aria-hidden="true" />
                      )}
                      <span>{copiedKey === 'gh' ? 'Copied' : 'Copy'}</span>
                    </button>
                  </div>
                  <pre className="mt-1 whitespace-pre-wrap break-all rounded-md border border-slate-200 bg-white p-2.5 font-mono text-xs text-slate-800">
                    {releasePlan.dispatchCommand}
                  </pre>
                </div>

                <div>
                  <div className="flex items-center justify-between text-xs font-medium text-slate-700">
                    <span>Or push Git tag</span>
                    <button
                      type="button"
                      onClick={() => handleCopy('tag', releasePlan.tagPushCommand)}
                      className="inline-flex items-center gap-1 text-blue-600 hover:text-blue-700"
                    >
                      {copiedKey === 'tag' ? (
                        <Check className="h-3.5 w-3.5" aria-hidden="true" />
                      ) : (
                        <Copy className="h-3.5 w-3.5" aria-hidden="true" />
                      )}
                      <span>{copiedKey === 'tag' ? 'Copied' : 'Copy'}</span>
                    </button>
                  </div>
                  <pre className="mt-1 whitespace-pre-wrap break-all rounded-md border border-slate-200 bg-white p-2.5 font-mono text-xs text-slate-800">
                    {releasePlan.tagPushCommand}
                  </pre>
                </div>
              </div>
            </div>
          </section>
        )}

        {activeTab === 'modules' && (
          <section className="space-y-4">
            <div className="flex flex-col gap-3 rounded-xl border border-slate-200 bg-white p-4 sm:flex-row sm:items-center sm:justify-between">
              <div>
                <h1 className="text-base font-semibold text-slate-900">
                  Rust Workstation Architecture
                </h1>
                <p className="text-xs text-slate-600">
                  Modular crates & domain services under{' '}
                  <code className="font-mono">rust/</code>
                </p>
              </div>
              <div className="relative">
                <Search
                  className="pointer-events-none absolute top-2.5 left-3 h-4 w-4 text-slate-400"
                  aria-hidden="true"
                />
                <input
                  type="text"
                  aria-label="Filter Rust modules"
                  value={moduleQuery}
                  onChange={(e) => setModuleQuery(e.target.value)}
                  placeholder="Filter by crate or module..."
                  className="w-full rounded-lg border border-slate-300 py-1.5 pr-3 pl-9 text-sm text-slate-900 focus:border-blue-600 focus:outline-none sm:w-64"
                />
              </div>
            </div>

            <div className="grid gap-4 md:grid-cols-2">
              {filteredModules.map((mod) => (
                <article
                  key={mod.id}
                  className="rounded-xl border border-slate-200 bg-white p-5 shadow-xs"
                >
                  <div className="flex items-center justify-between gap-2">
                    <h2 className="flex items-center gap-2 text-sm font-semibold text-slate-900">
                      <FileCode2
                        className="h-4 w-4 text-blue-600"
                        aria-hidden="true"
                      />
                      <span>{mod.title}</span>
                    </h2>
                  </div>
                  <div className="mt-1 font-mono text-xs text-blue-700">
                    {mod.file}
                  </div>
                  <p className="mt-2 text-xs leading-relaxed text-slate-600">
                    {mod.summary}
                  </p>
                  <div className="mt-3 flex flex-wrap gap-1.5">
                    {mod.crates.map((c) => (
                      <span
                        key={c}
                        className="rounded border border-slate-200 bg-slate-50 px-2 py-0.5 font-mono text-[11px] text-slate-700"
                      >
                        {c}
                      </span>
                    ))}
                  </div>
                </article>
              ))}
            </div>
          </section>
        )}
      </main>
    </div>
  );
}
