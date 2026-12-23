import { useMemo, useState } from 'react';
import { Globe, HardDrive, Loader2, Package, Settings } from 'lucide-react';
import { probeDnsTargets, saveConfig } from '../client/api';
import { DNS_PRESETS } from '../shared/constants';
import { formatBytes, summarizeReleaseMeta } from '../shared/releaseHelpers';
import type { AppConfig, AppInfoDto, DnsPreset, DnsProbeResult } from '../shared/types';

interface SettingsViewProps {
  config: AppConfig;
  appInfo: AppInfoDto | null;
  onConfigChange: (next: AppConfig) => void;
}

export function SettingsView({ config, appInfo, onConfigChange }: SettingsViewProps) {
  const [network, setNetwork] = useState(config.network);
  const [customServersText, setCustomServersText] = useState(
    config.network.customDnsServers.join(', ')
  );
  const [saving, setSaving] = useState(false);
  const [probing, setProbing] = useState(false);
  const [probeResults, setProbeResults] = useState<DnsProbeResult[]>([]);
  const [statusMsg, setStatusMsg] = useState<string | null>(null);

  const [releaseInput, setReleaseInput] = useState(appInfo?.version || '2.3.0');
  const releaseSummary = useMemo(() => summarizeReleaseMeta(releaseInput), [releaseInput]);

  const handleSaveDns = async () => {
    setSaving(true);
    setStatusMsg(null);
    const parsedServers = customServersText
      .split(/[\s,]+/)
      .map((s) => s.trim())
      .filter(Boolean);
    const nextNet = { ...network, customDnsServers: parsedServers };
    try {
      const updated = await saveConfig({ ...config, network: nextNet });
      onConfigChange(updated);
      setStatusMsg('Network & DNS configuration saved.');
    } catch (err: unknown) {
      setStatusMsg((err as Error).message);
    } finally {
      setSaving(false);
    }
  };

  const handleProbe = async () => {
    setProbing(true);
    try {
      const res = await probeDnsTargets();
      setProbeResults(res.results);
    } catch (err: unknown) {
      setStatusMsg((err as Error).message);
    } finally {
      setProbing(false);
    }
  };

  return (
    <div className="mx-auto max-w-4xl space-y-5">
      {/* Custom DNS & Network Diagnostics */}
      <div className="rounded-xl border border-slate-200 bg-white p-5">
        <div className="flex items-center gap-2.5 border-b border-slate-100 pb-3.5">
          <Globe className="h-5 w-5 text-blue-600" aria-hidden="true" />
          <div>
            <h1 className="text-base font-semibold text-slate-900">
              Custom DNS &amp; Network Diagnostics
            </h1>
            <p className="text-xs text-slate-500">
              Bypass ISP DNS filtering for arXiv, INSPIRE-HEP, and Zotero directly inside the Rust desktop resolver.
            </p>
          </div>
        </div>

        <div className="mt-4 grid grid-cols-1 gap-4 sm:grid-cols-2">
          <div>
            <label className="block text-xs font-medium text-slate-700">DNS Resolver Preset</label>
            <select
              value={network.dnsPreset}
              onChange={(e) =>
                setNetwork((n) => ({ ...n, dnsPreset: e.target.value as DnsPreset }))
              }
              className="mt-1 w-full rounded-lg border border-slate-200 bg-white px-3 py-2 text-xs"
            >
              {DNS_PRESETS.map((p) => (
                <option key={p.value} value={p.value}>
                  {p.label}
                </option>
              ))}
            </select>
          </div>

          <div>
            <label className="block text-xs font-medium text-slate-700">
              Custom DNS IPs (comma-separated)
            </label>
            <input
              type="text"
              disabled={network.dnsPreset !== 'custom'}
              value={customServersText}
              onChange={(e) => setCustomServersText(e.target.value)}
              placeholder="e.g. 1.1.1.1, 8.8.8.8"
              className="mt-1 w-full rounded-lg border border-slate-200 px-3 py-2 font-mono text-xs disabled:bg-slate-50 disabled:text-slate-400"
            />
          </div>
        </div>

        <div className="mt-3 flex flex-wrap gap-4 text-xs text-slate-700">
          <label className="flex items-center gap-2">
            <input
              type="checkbox"
              checked={network.useCustomDnsForArxiv}
              onChange={(e) =>
                setNetwork((n) => ({ ...n, useCustomDnsForArxiv: e.target.checked }))
              }
            />
            <span>Apply custom DNS to arXiv &amp; INSPIRE-HEP requests</span>
          </label>
          <label className="flex items-center gap-2">
            <input
              type="checkbox"
              checked={network.useCustomDnsForZotero}
              onChange={(e) =>
                setNetwork((n) => ({ ...n, useCustomDnsForZotero: e.target.checked }))
              }
            />
            <span>Apply custom DNS to Zotero Web API</span>
          </label>
        </div>

        <div className="mt-4 flex flex-wrap items-center gap-2">
          <button
            type="button"
            disabled={saving}
            onClick={() => void handleSaveDns()}
            className="rounded-lg bg-slate-900 px-3.5 py-2 text-xs font-semibold text-white hover:bg-slate-800"
          >
            {saving ? 'Saving...' : 'Save DNS Config'}
          </button>
          <button
            type="button"
            disabled={probing}
            onClick={() => void handleProbe()}
            className="inline-flex items-center gap-1.5 rounded-lg border border-slate-200 bg-white px-3.5 py-2 text-xs font-semibold text-slate-700 hover:bg-slate-50"
          >
            {probing && <Loader2 className="h-3.5 w-3.5 animate-spin" />}
            <span>Probe DNS Targets</span>
          </button>
        </div>

        {statusMsg && <p className="mt-2 font-mono text-[11px] text-emerald-700">{statusMsg}</p>}

        {probeResults.length > 0 && (
          <div className="mt-4 divide-y divide-slate-100 rounded-lg border border-slate-200 bg-slate-50 text-xs">
            {probeResults.map((r) => (
              <div
                key={r.host}
                className="flex flex-wrap items-center justify-between gap-2 px-3 py-2 font-mono tabular-nums"
              >
                <span className="font-semibold text-slate-800">{r.host}</span>
                <span className={r.ok ? 'text-emerald-700' : 'text-rose-700'}>
                  {r.ok
                    ? `${r.addresses.slice(0, 2).join(', ')} (${r.latencyMs}ms)`
                    : r.error || 'Failed'}
                </span>
              </div>
            ))}
          </div>
        )}
      </div>

      {/* Local Storage & PDF Cache */}
      <div className="rounded-xl border border-slate-200 bg-white p-5">
        <div className="flex items-center gap-2.5 border-b border-slate-100 pb-3">
          <HardDrive className="h-5 w-5 text-slate-700" aria-hidden="true" />
          <h2 className="text-sm font-semibold text-slate-900">Storage &amp; PDF Cache</h2>
        </div>

        {appInfo && (
          <dl className="mt-3 grid grid-cols-1 gap-3 text-xs sm:grid-cols-2">
            <div>
              <dt className="text-slate-500">Data Directory</dt>
              <dd className="mt-0.5 break-all font-mono text-slate-800">{appInfo.dataDir}</dd>
            </div>
            <div>
              <dt className="text-slate-500">Cached PDFs</dt>
              <dd className="mt-0.5 font-mono text-slate-800 tabular-nums">
                {appInfo.cachedPdfCount} file(s) · {formatBytes(appInfo.cachedPdfBytes)}
              </dd>
            </div>
          </dl>
        )}
      </div>

      {/* Linux AppImage Arbitrary Version Release Helper */}
      <div className="rounded-xl border border-slate-200 bg-white p-5">
        <div className="flex items-center gap-2.5 border-b border-slate-100 pb-3">
          <Package className="h-5 w-5 text-blue-600" aria-hidden="true" />
          <div>
            <h2 className="text-sm font-semibold text-slate-900">
              Linux AppImage Release Versioning
            </h2>
            <p className="text-xs text-slate-500">
              Preview how arbitrary tags (SemVer or calendar strings) map to Tauri AppImage artifacts and GitHub Releases.
            </p>
          </div>
        </div>

        <div className="mt-3 flex flex-wrap items-center gap-3">
          <input
            type="text"
            value={releaseInput}
            onChange={(e) => setReleaseInput(e.target.value)}
            placeholder="e.g. v2.3.0 or 2026.12.23-rc1"
            className="w-64 rounded-lg border border-slate-200 px-3 py-1.5 font-mono text-xs"
          />
          <span className="font-mono text-xs text-slate-600">
            Artifact: <strong>{releaseSummary.appImageFileName}</strong>
          </span>
        </div>

        <pre className="mt-3 overflow-x-auto rounded-lg border border-slate-200 bg-slate-50 p-3 font-mono text-[11px] text-slate-700">
          {`git tag "${releaseSummary.tag}" && git push origin "${releaseSummary.tag}"\n# Or trigger workflow_dispatch in GitHub Actions with version="${releaseSummary.displayVersion}"`}
        </pre>
      </div>
    </div>
  );
}
