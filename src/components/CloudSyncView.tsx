import { useState, type ChangeEvent } from 'react';
import { Cloud, Download, Loader2, RefreshCw, Upload } from 'lucide-react';
import {
  googleDrivePull,
  googleDrivePush,
  googleDriveSignIn,
  mergeLibraryPapers,
  pullCustomCloud,
  pushCustomCloud,
  saveConfig,
  saveTextFileToDisk,
  testCustomCloud,
} from '../client/api';
import type { AppConfig, SavedPaper } from '../shared/types';

interface CloudSyncViewProps {
  config: AppConfig;
  library: SavedPaper[];
  onConfigChange: (next: AppConfig) => void;
  onLibraryChange: (next: SavedPaper[]) => void;
}

export function CloudSyncView({
  config,
  library,
  onConfigChange,
  onLibraryChange,
}: CloudSyncViewProps) {
  const [cloud, setCloud] = useState(config.cloud);
  const [clientId, setClientId] = useState(config.googleDrive.clientId);
  const [clientSecret, setClientSecret] = useState(config.googleDrive.clientSecret);
  const [busy, setBusy] = useState(false);
  const [status, setStatus] = useState<{ ok: boolean; text: string } | null>(null);

  const runAction = async (fn: () => Promise<void>) => {
    setBusy(true);
    setStatus(null);
    try {
      await fn();
    } catch (err: unknown) {
      setStatus({ ok: false, text: (err as Error).message });
    } finally {
      setBusy(false);
    }
  };

  const handleFileImport = (e: ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (!file) return;
    void runAction(async () => {
      const text = await file.text();
      const parsed = JSON.parse(text) as { papers?: SavedPaper[] } | SavedPaper[];
      const papers = Array.isArray(parsed) ? parsed : parsed.papers || [];
      const res = await mergeLibraryPapers(papers);
      if (res.papers) onLibraryChange(res.papers);
      setStatus({ ok: true, text: res.message });
    });
  };

  return (
    <div className="mx-auto max-w-4xl space-y-5">
      {/* WebDAV / Custom HTTP Sync */}
      <div className="rounded-xl border border-slate-200 bg-white p-5">
        <div className="flex flex-wrap items-center justify-between gap-3 border-b border-slate-100 pb-4">
          <div className="flex items-center gap-2.5">
            <Cloud className="h-5 w-5 text-blue-600" aria-hidden="true" />
            <div>
              <h1 className="text-base font-semibold text-slate-900">
                WebDAV / Custom Cloud Sync
              </h1>
              <p className="text-xs text-slate-500">
                Synchronize your library JSON, highlights, and optionally cached PDFs to Nextcloud, ownCloud, or custom HTTP storage.
              </p>
            </div>
          </div>

          <div className="inline-flex rounded-lg border border-slate-200 bg-slate-100 p-0.5">
            <button
              type="button"
              onClick={() => setCloud((c) => ({ ...c, provider: 'webdav' }))}
              className={`rounded-md px-3 py-1.5 text-xs font-semibold ${
                cloud.provider === 'webdav' ? 'bg-white text-slate-900 shadow-xs' : 'text-slate-600'
              }`}
            >
              WebDAV
            </button>
            <button
              type="button"
              onClick={() => setCloud((c) => ({ ...c, provider: 'custom_http' }))}
              className={`rounded-md px-3 py-1.5 text-xs font-semibold ${
                cloud.provider === 'custom_http'
                  ? 'bg-white text-slate-900 shadow-xs'
                  : 'text-slate-600'
              }`}
            >
              Custom HTTP
            </button>
          </div>
        </div>

        <div className="mt-4 grid grid-cols-1 gap-4 sm:grid-cols-2">
          <div>
            <label className="block text-xs font-medium text-slate-700">Endpoint URL</label>
            <input
              type="url"
              value={cloud.endpointUrl}
              onChange={(e) => setCloud((c) => ({ ...c, endpointUrl: e.target.value }))}
              placeholder="https://cloud.example.com/remote.php/dav/files/user"
              className="mt-1 w-full rounded-lg border border-slate-200 px-3 py-2 font-mono text-xs"
            />
          </div>
          <div>
            <label className="block text-xs font-medium text-slate-700">Remote Folder Path</label>
            <input
              type="text"
              value={cloud.remotePath}
              onChange={(e) => setCloud((c) => ({ ...c, remotePath: e.target.value }))}
              placeholder="/arXivLab"
              className="mt-1 w-full rounded-lg border border-slate-200 px-3 py-2 font-mono text-xs"
            />
          </div>
          <div>
            <label className="block text-xs font-medium text-slate-700">Username</label>
            <input
              type="text"
              value={cloud.username}
              onChange={(e) => setCloud((c) => ({ ...c, username: e.target.value }))}
              className="mt-1 w-full rounded-lg border border-slate-200 px-3 py-2 text-xs"
            />
          </div>
          <div>
            <label className="block text-xs font-medium text-slate-700">
              App Password / Bearer Token
            </label>
            <input
              type="password"
              value={cloud.passwordOrToken}
              onChange={(e) => setCloud((c) => ({ ...c, passwordOrToken: e.target.value }))}
              className="mt-1 w-full rounded-lg border border-slate-200 px-3 py-2 font-mono text-xs"
            />
          </div>
        </div>

        <label className="mt-3 flex items-center gap-2 text-xs text-slate-700">
          <input
            type="checkbox"
            checked={cloud.includeCachedPdfs}
            onChange={(e) => setCloud((c) => ({ ...c, includeCachedPdfs: e.target.checked }))}
            className="rounded border-slate-300"
          />
          <span>Upload cached PDF binaries along with library metadata (WebDAV)</span>
        </label>

        <div className="mt-4 flex flex-wrap items-center gap-2">
          <button
            type="button"
            disabled={busy}
            onClick={() =>
              void runAction(async () => {
                const updated = await saveConfig({ ...config, cloud });
                onConfigChange(updated);
                setStatus({ ok: true, text: 'Cloud settings saved.' });
              })
            }
            className="rounded-lg bg-slate-900 px-3.5 py-2 text-xs font-semibold text-white hover:bg-slate-800 disabled:opacity-50"
          >
            Save Settings
          </button>
          <button
            type="button"
            disabled={busy}
            onClick={() =>
              void runAction(async () => {
                const res = await testCustomCloud(cloud);
                setStatus({ ok: res.ok, text: res.message });
              })
            }
            className="inline-flex items-center gap-1.5 rounded-lg border border-slate-200 bg-white px-3.5 py-2 text-xs font-semibold text-slate-700 hover:bg-slate-50"
          >
            {busy ? <Loader2 className="h-3.5 w-3.5 animate-spin" /> : <RefreshCw className="h-3.5 w-3.5" />}
            <span>Test Connection</span>
          </button>
          <button
            type="button"
            disabled={busy}
            onClick={() =>
              void runAction(async () => {
                await saveConfig({ ...config, cloud });
                const res = await pushCustomCloud();
                setStatus({ ok: res.ok, text: res.message });
              })
            }
            className="inline-flex items-center gap-1.5 rounded-lg border border-blue-200 bg-blue-50 px-3.5 py-2 text-xs font-semibold text-blue-800 hover:bg-blue-100"
          >
            <Upload className="h-3.5 w-3.5" />
            <span>Push Library</span>
          </button>
          <button
            type="button"
            disabled={busy}
            onClick={() =>
              void runAction(async () => {
                await saveConfig({ ...config, cloud });
                const res = await pullCustomCloud();
                if (res.papers) onLibraryChange(res.papers);
                setStatus({ ok: res.ok, text: res.message });
              })
            }
            className="inline-flex items-center gap-1.5 rounded-lg border border-slate-200 bg-white px-3.5 py-2 text-xs font-semibold text-slate-700 hover:bg-slate-50"
          >
            <Download className="h-3.5 w-3.5" />
            <span>Pull &amp; Merge</span>
          </button>
        </div>
      </div>

      {/* Google Drive Desktop OAuth */}
      <div className="rounded-xl border border-slate-200 bg-white p-5">
        <h2 className="text-sm font-semibold text-slate-900">Google Drive Desktop Sync</h2>
        <p className="mt-1 text-xs text-slate-500">
          Uses native loopback OAuth inside the Linux AppImage to store{' '}
          <code className="font-mono text-slate-700">arxivlab-library.json</code> in your Google Drive.
        </p>

        <div className="mt-3 grid grid-cols-1 gap-3 sm:grid-cols-2">
          <div>
            <label className="block text-xs font-medium text-slate-700">OAuth Client ID</label>
            <input
              type="text"
              value={clientId}
              onChange={(e) => setClientId(e.target.value)}
              className="mt-1 w-full rounded-lg border border-slate-200 px-3 py-2 font-mono text-xs"
            />
          </div>
          <div>
            <label className="block text-xs font-medium text-slate-700">
              Client Secret (optional)
            </label>
            <input
              type="password"
              value={clientSecret}
              onChange={(e) => setClientSecret(e.target.value)}
              className="mt-1 w-full rounded-lg border border-slate-200 px-3 py-2 font-mono text-xs"
            />
          </div>
        </div>

        <div className="mt-3 flex flex-wrap items-center gap-2">
          <button
            type="button"
            disabled={busy}
            onClick={() =>
              void runAction(async () => {
                const updated = await googleDriveSignIn(clientId, clientSecret);
                onConfigChange(updated);
                setStatus({
                  ok: true,
                  text: `Signed in to Google Drive${updated.googleDrive.userEmail ? ` (${updated.googleDrive.userEmail})` : ''}.`,
                });
              })
            }
            className="rounded-lg bg-slate-900 px-3.5 py-2 text-xs font-semibold text-white hover:bg-slate-800"
          >
            Sign In (Desktop Loopback)
          </button>
          <button
            type="button"
            disabled={busy || !config.googleDrive.accessToken}
            onClick={() =>
              void runAction(async () => {
                const res = await googleDrivePush();
                setStatus({ ok: res.ok, text: res.message });
              })
            }
            className="rounded-lg border border-slate-200 bg-white px-3.5 py-2 text-xs font-semibold text-slate-700 hover:bg-slate-50 disabled:opacity-40"
          >
            Push to Drive
          </button>
          <button
            type="button"
            disabled={busy || !config.googleDrive.accessToken}
            onClick={() =>
              void runAction(async () => {
                const res = await googleDrivePull();
                if (res.papers) onLibraryChange(res.papers);
                setStatus({ ok: res.ok, text: res.message });
              })
            }
            className="rounded-lg border border-slate-200 bg-white px-3.5 py-2 text-xs font-semibold text-slate-700 hover:bg-slate-50 disabled:opacity-40"
          >
            Pull from Drive
          </button>
        </div>
      </div>

      {/* Local Backup Export / Import */}
      <div className="rounded-xl border border-slate-200 bg-white p-5">
        <h2 className="text-sm font-semibold text-slate-900">Portable File Snapshot</h2>
        <div className="mt-3 flex flex-wrap items-center gap-3">
          <button
            type="button"
            onClick={() =>
              void runAction(async () => {
                const msg = await saveTextFileToDisk(
                  `arxivlab-backup-${new Date().toISOString().slice(0, 10)}.json`,
                  JSON.stringify({ exportedAt: new Date().toISOString(), papers: library }, null, 2)
                );
                setStatus({ ok: true, text: msg });
              })
            }
            className="inline-flex items-center gap-1.5 rounded-lg border border-slate-200 bg-white px-3.5 py-2 text-xs font-semibold text-slate-700 hover:bg-slate-50"
          >
            <Download className="h-3.5 w-3.5" />
            <span>Export JSON Snapshot</span>
          </button>

          <label className="inline-flex cursor-pointer items-center gap-1.5 rounded-lg border border-slate-200 bg-slate-50 px-3.5 py-2 text-xs font-semibold text-slate-700 hover:bg-slate-100">
            <Upload className="h-3.5 w-3.5" />
            <span>Import &amp; Merge JSON</span>
            <input type="file" accept=".json" onChange={handleFileImport} className="hidden" />
          </label>
        </div>
      </div>

      {status && (
        <div
          className={`rounded-xl border px-4 py-3 text-xs font-medium ${
            status.ok
              ? 'border-emerald-200 bg-emerald-50 text-emerald-800'
              : 'border-rose-200 bg-rose-50 text-rose-800'
          }`}
        >
          {status.text}
        </div>
      )}
    </div>
  );
}
