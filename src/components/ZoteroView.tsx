import { useState } from 'react';
import { Bookmark, CheckCircle2, Loader2, RefreshCw, Send } from 'lucide-react';
import {
  pushPapersToZotero,
  saveConfig,
  verifyZoteroConnection,
} from '../client/api';
import type { AppConfig, SavedPaper, ZoteroCollection } from '../shared/types';

interface ZoteroViewProps {
  config: AppConfig;
  library: SavedPaper[];
  onConfigChange: (next: AppConfig) => void;
}

export function ZoteroView({ config, library, onConfigChange }: ZoteroViewProps) {
  const [zotero, setZotero] = useState(config.zotero);
  const [collections, setCollections] = useState<ZoteroCollection[]>([]);
  const [verifying, setVerifying] = useState(false);
  const [pushing, setPushing] = useState(false);
  const [saving, setSaving] = useState(false);
  const [status, setStatus] = useState<{ ok: boolean; text: string } | null>(null);

  const persist = async () => {
    setSaving(true);
    try {
      const updated = await saveConfig({ ...config, zotero });
      onConfigChange(updated);
      setStatus({ ok: true, text: 'Zotero configuration saved.' });
    } catch (err: unknown) {
      setStatus({ ok: false, text: (err as Error).message });
    } finally {
      setSaving(false);
    }
  };

  const handleVerify = async () => {
    setVerifying(true);
    setStatus(null);
    try {
      const res = await verifyZoteroConnection(zotero);
      setCollections(res.collections || []);
      setStatus({ ok: res.ok, text: res.message });
    } catch (err: unknown) {
      setStatus({ ok: false, text: (err as Error).message });
    } finally {
      setVerifying(false);
    }
  };

  const handleBatchPush = async () => {
    setPushing(true);
    setStatus(null);
    try {
      const res = await pushPapersToZotero(library);
      setStatus({ ok: res.ok, text: res.message });
    } catch (err: unknown) {
      setStatus({ ok: false, text: (err as Error).message });
    } finally {
      setPushing(false);
    }
  };

  return (
    <div className="mx-auto max-w-4xl space-y-5">
      <div className="rounded-xl border border-slate-200 bg-white p-5">
        <div className="flex flex-wrap items-center justify-between gap-3 border-b border-slate-100 pb-4">
          <div className="flex items-center gap-2.5">
            <Bookmark className="h-5 w-5 text-amber-600" aria-hidden="true" />
            <div>
              <h1 className="text-base font-semibold text-slate-900">Zotero Integration</h1>
              <p className="text-xs text-slate-500">
                Sync saved preprints directly to your Zotero Web Library API v3 or local Zotero Desktop Connector.
              </p>
            </div>
          </div>

          <div className="inline-flex rounded-lg border border-slate-200 bg-slate-100 p-0.5">
            <button
              type="button"
              onClick={() => setZotero((z) => ({ ...z, mode: 'web_api' }))}
              className={`rounded-md px-3 py-1.5 text-xs font-semibold ${
                zotero.mode === 'web_api' ? 'bg-white text-slate-900 shadow-xs' : 'text-slate-600'
              }`}
            >
              Web API v3
            </button>
            <button
              type="button"
              onClick={() => setZotero((z) => ({ ...z, mode: 'local_desktop' }))}
              className={`rounded-md px-3 py-1.5 text-xs font-semibold ${
                zotero.mode === 'local_desktop'
                  ? 'bg-white text-slate-900 shadow-xs'
                  : 'text-slate-600'
              }`}
            >
              Local Desktop Connector
            </button>
          </div>
        </div>

        <div className="mt-4 space-y-4">
          {zotero.mode === 'web_api' ? (
            <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
              <div>
                <label className="block text-xs font-medium text-slate-700">Zotero User ID</label>
                <input
                  type="text"
                  value={zotero.userId}
                  onChange={(e) => setZotero((z) => ({ ...z, userId: e.target.value }))}
                  placeholder="e.g. 12345678"
                  className="mt-1 w-full rounded-lg border border-slate-200 px-3 py-2 font-mono text-xs"
                />
              </div>
              <div>
                <label className="block text-xs font-medium text-slate-700">Zotero API Key</label>
                <input
                  type="password"
                  value={zotero.apiKey}
                  onChange={(e) => setZotero((z) => ({ ...z, apiKey: e.target.value }))}
                  placeholder="Write-enabled private key"
                  className="mt-1 w-full rounded-lg border border-slate-200 px-3 py-2 font-mono text-xs"
                />
              </div>
              <div>
                <label className="block text-xs font-medium text-slate-700">
                  Target Collection
                </label>
                {collections.length > 0 ? (
                  <select
                    value={zotero.defaultCollectionKey}
                    onChange={(e) =>
                      setZotero((z) => ({ ...z, defaultCollectionKey: e.target.value }))
                    }
                    className="mt-1 w-full rounded-lg border border-slate-200 bg-white px-3 py-2 text-xs"
                  >
                    <option value="">Root Library (My Library)</option>
                    {collections.map((c) => (
                      <option key={c.key} value={c.key}>
                        {c.name} ({c.key})
                      </option>
                    ))}
                  </select>
                ) : (
                  <input
                    type="text"
                    value={zotero.defaultCollectionKey}
                    onChange={(e) =>
                      setZotero((z) => ({ ...z, defaultCollectionKey: e.target.value }))
                    }
                    placeholder="Optional Collection Key (or Verify to fetch)"
                    className="mt-1 w-full rounded-lg border border-slate-200 px-3 py-2 font-mono text-xs"
                  />
                )}
              </div>
            </div>
          ) : (
            <div>
              <label className="block text-xs font-medium text-slate-700">
                Local Zotero Connector Endpoint
              </label>
              <input
                type="text"
                value={zotero.localEndpoint}
                onChange={(e) => setZotero((z) => ({ ...z, localEndpoint: e.target.value }))}
                placeholder="http://127.0.0.1:23119"
                className="mt-1 w-full max-w-md rounded-lg border border-slate-200 px-3 py-2 font-mono text-xs"
              />
              <p className="mt-1 text-[11px] text-slate-500">
                Ensure Zotero Desktop is running locally on your workstation.
              </p>
            </div>
          )}

          <label className="flex items-center gap-2 text-xs text-slate-700">
            <input
              type="checkbox"
              checked={zotero.autoSyncOnSave}
              onChange={(e) => setZotero((z) => ({ ...z, autoSyncOnSave: e.target.checked }))}
              className="rounded border-slate-300"
            />
            <span>Automatically push newly saved papers to Zotero</span>
          </label>

          <div className="flex flex-wrap items-center gap-2 pt-2">
            <button
              type="button"
              disabled={saving}
              onClick={() => void persist()}
              className="rounded-lg bg-slate-900 px-3.5 py-2 text-xs font-semibold text-white hover:bg-slate-800 disabled:opacity-50"
            >
              {saving ? 'Saving...' : 'Save Settings'}
            </button>
            <button
              type="button"
              disabled={verifying}
              onClick={() => void handleVerify()}
              className="inline-flex items-center gap-1.5 rounded-lg border border-slate-200 bg-white px-3.5 py-2 text-xs font-semibold text-slate-700 hover:bg-slate-50 disabled:opacity-50"
            >
              {verifying ? (
                <Loader2 className="h-3.5 w-3.5 animate-spin" />
              ) : (
                <RefreshCw className="h-3.5 w-3.5" />
              )}
              <span>Verify Connection</span>
            </button>
            <button
              type="button"
              disabled={pushing || library.length === 0}
              onClick={() => void handleBatchPush()}
              className="inline-flex items-center gap-1.5 rounded-lg border border-amber-200 bg-amber-50 px-3.5 py-2 text-xs font-semibold text-amber-900 hover:bg-amber-100 disabled:opacity-40"
            >
              {pushing ? (
                <Loader2 className="h-3.5 w-3.5 animate-spin" />
              ) : (
                <Send className="h-3.5 w-3.5" />
              )}
              <span>Push All Library Papers ({library.length})</span>
            </button>
          </div>

          {status && (
            <div
              className={`flex items-center gap-2 rounded-lg border px-3 py-2 text-xs font-medium ${
                status.ok
                  ? 'border-emerald-200 bg-emerald-50 text-emerald-800'
                  : 'border-rose-200 bg-rose-50 text-rose-800'
              }`}
            >
              <CheckCircle2 className="h-4 w-4 shrink-0" aria-hidden="true" />
              <span>{status.text}</span>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
