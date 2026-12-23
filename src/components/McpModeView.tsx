import { useEffect, useState } from 'react';
import { Bot, Check, Copy, Play, RefreshCw } from 'lucide-react';
import { getMcpActivity, runMcpSandbox, saveConfig } from '../client/api';
import type { AppConfig, AppInfoDto, McpActivityEntry } from '../shared/types';

interface McpModeViewProps {
  config: AppConfig;
  appInfo: AppInfoDto | null;
  onConfigChange: (next: AppConfig) => void;
}

export function McpModeView({ config, appInfo, onConfigChange }: McpModeViewProps) {
  const [mcp, setMcp] = useState(config.mcp);
  const [activity, setActivity] = useState<McpActivityEntry[]>([]);
  const [sandboxTool, setSandboxTool] = useState('inspire_search_jobs');
  const [sandboxArgs, setSandboxArgs] = useState('{"query": "postdoc", "status": "open", "size": 5}');
  const [sandboxOutput, setSandboxOutput] = useState('');
  const [running, setRunning] = useState(false);
  const [copiedSnippet, setCopiedSnippet] = useState(false);

  const refreshActivity = async () => {
    try {
      setActivity(await getMcpActivity());
    } catch {
      // Ignore activity read error
    }
  };

  useEffect(() => {
    void refreshActivity();
  }, []);

  const claudeSnippet = JSON.stringify(
    {
      mcpServers: {
        arxivlab: {
          command: appInfo?.executablePath || 'arxivlab',
          args: ['--mcp-stdio'],
        },
      },
    },
    null,
    2
  );

  const handleRunSandbox = async () => {
    setRunning(true);
    setSandboxOutput('');
    try {
      const parsedArgs = JSON.parse(sandboxArgs || '{}');
      const res = await runMcpSandbox({
        jsonrpc: '2.0',
        id: Date.now(),
        method: 'tools/call',
        params: {
          name: sandboxTool,
          arguments: parsedArgs,
        },
      });
      setSandboxOutput(JSON.stringify(res, null, 2));
      await refreshActivity();
    } catch (err: unknown) {
      setSandboxOutput(`Error: ${(err as Error).message}`);
    } finally {
      setRunning(false);
    }
  };

  return (
    <div className="mx-auto max-w-5xl space-y-5">
      <div className="rounded-xl border border-slate-200 bg-white p-5">
        <div className="flex flex-wrap items-center justify-between gap-3 border-b border-slate-100 pb-4">
          <div className="flex items-center gap-2.5">
            <Bot className="h-5 w-5 text-blue-600" aria-hidden="true" />
            <div>
              <h1 className="text-base font-semibold text-slate-900">
                MCP AI Agent Server
              </h1>
              <p className="text-xs text-slate-500">
                Expose arXiv search, INSPIRE-HEP Literature/Jobs, and local Library tools over local stdio or HTTP SSE.
              </p>
            </div>
          </div>

          <div className="inline-flex rounded-lg border border-slate-200 bg-slate-100 p-0.5">
            <button
              type="button"
              onClick={() => setMcp((m) => ({ ...m, transportMode: 'local_stdio' }))}
              className={`rounded-md px-3 py-1.5 text-xs font-semibold ${
                mcp.transportMode === 'local_stdio'
                  ? 'bg-white text-slate-900 shadow-xs'
                  : 'text-slate-600'
              }`}
            >
              Local stdio
            </button>
            <button
              type="button"
              onClick={() => setMcp((m) => ({ ...m, transportMode: 'online_http' }))}
              className={`rounded-md px-3 py-1.5 text-xs font-semibold ${
                mcp.transportMode === 'online_http'
                  ? 'bg-white text-slate-900 shadow-xs'
                  : 'text-slate-600'
              }`}
            >
              HTTP / SSE
            </button>
          </div>
        </div>

        <div className="mt-4 grid grid-cols-1 gap-4 sm:grid-cols-3">
          <div>
            <label className="block text-xs font-medium text-slate-700">Permission Mode</label>
            <select
              value={mcp.permissionMode}
              onChange={(e) =>
                setMcp((m) => ({
                  ...m,
                  permissionMode: e.target.value as 'read_save' | 'read_only',
                }))
              }
              className="mt-1 w-full rounded-lg border border-slate-200 bg-white px-3 py-2 text-xs"
            >
              <option value="read_save">Read + Save to Library</option>
              <option value="read_only">Read Only</option>
            </select>
          </div>

          <div>
            <label className="block text-xs font-medium text-slate-700">HTTP Port</label>
            <input
              type="number"
              value={mcp.port}
              onChange={(e) => setMcp((m) => ({ ...m, port: Number(e.target.value) || 3847 }))}
              className="mt-1 w-full rounded-lg border border-slate-200 px-3 py-2 font-mono text-xs tabular-nums"
            />
          </div>

          <div>
            <label className="block text-xs font-medium text-slate-700">Bearer Token</label>
            <input
              type="text"
              value={mcp.bearerToken}
              onChange={(e) => setMcp((m) => ({ ...m, bearerToken: e.target.value }))}
              className="mt-1 w-full rounded-lg border border-slate-200 px-3 py-2 font-mono text-xs"
            />
          </div>
        </div>

        <div className="mt-3 flex flex-wrap items-center gap-4 text-xs text-slate-700">
          <label className="flex items-center gap-2">
            <input
              type="checkbox"
              checked={mcp.requireBearerToken}
              onChange={(e) => setMcp((m) => ({ ...m, requireBearerToken: e.target.checked }))}
            />
            <span>Require Bearer token on HTTP endpoint</span>
          </label>
          <button
            type="button"
            onClick={() => void saveConfig({ ...config, mcp }).then(onConfigChange)}
            className="rounded-lg bg-slate-900 px-3.5 py-1.5 text-xs font-semibold text-white hover:bg-slate-800"
          >
            Save MCP Config
          </button>
        </div>

        <div className="mt-4 border-t border-slate-100 pt-4">
          <div className="flex items-center justify-between">
            <span className="text-xs font-semibold text-slate-800">
              Claude Desktop / Cursor Client Config
            </span>
            <button
              type="button"
              onClick={async () => {
                await navigator.clipboard.writeText(claudeSnippet);
                setCopiedSnippet(true);
                setTimeout(() => setCopiedSnippet(false), 1500);
              }}
              className="inline-flex items-center gap-1 rounded border border-slate-200 px-2.5 py-1 text-xs font-medium text-slate-700 hover:bg-slate-50"
            >
              {copiedSnippet ? <Check className="h-3.5 w-3.5 text-emerald-700" /> : <Copy className="h-3.5 w-3.5" />}
              <span>{copiedSnippet ? 'Copied' : 'Copy JSON'}</span>
            </button>
          </div>
          <pre className="mt-2 overflow-x-auto rounded-lg border border-slate-200 bg-slate-50 p-3 font-mono text-[11px] text-slate-700">
            {claudeSnippet}
          </pre>
        </div>
      </div>

      {/* Interactive MCP Tool Sandbox & Activity */}
      <div className="grid grid-cols-1 gap-5 lg:grid-cols-2">
        <div className="rounded-xl border border-slate-200 bg-white p-5">
          <h2 className="text-sm font-semibold text-slate-900">Tool Call Sandbox</h2>
          <div className="mt-3 space-y-3">
            <select
              value={sandboxTool}
              onChange={(e) => setSandboxTool(e.target.value)}
              className="w-full rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 font-mono text-xs"
            >
              <option value="arxiv_search">arxiv_search</option>
              <option value="arxiv_get_paper">arxiv_get_paper</option>
              <option value="arxiv_library_list">arxiv_library_list</option>
              <option value="inspire_search_literature">inspire_search_literature</option>
              <option value="inspire_search_jobs">inspire_search_jobs</option>
            </select>

            <textarea
              rows={3}
              value={sandboxArgs}
              onChange={(e) => setSandboxArgs(e.target.value)}
              className="w-full rounded-lg border border-slate-200 px-3 py-2 font-mono text-xs"
            />

            <button
              type="button"
              disabled={running}
              onClick={() => void handleRunSandbox()}
              className="inline-flex items-center gap-1.5 rounded-lg bg-blue-600 px-3.5 py-2 text-xs font-semibold text-white hover:bg-blue-700 disabled:opacity-50"
            >
              <Play className="h-3.5 w-3.5" aria-hidden="true" />
              <span>{running ? 'Running...' : 'Execute JSON-RPC Call'}</span>
            </button>

            {sandboxOutput && (
              <pre className="max-h-60 overflow-auto rounded-lg border border-slate-200 bg-slate-900 p-3 font-mono text-[11px] text-slate-100">
                {sandboxOutput}
              </pre>
            )}
          </div>
        </div>

        <div className="rounded-xl border border-slate-200 bg-white p-5">
          <div className="flex items-center justify-between">
            <h2 className="text-sm font-semibold text-slate-900">Recent MCP Activity</h2>
            <button
              type="button"
              onClick={() => void refreshActivity()}
              className="inline-flex items-center gap-1 text-xs font-medium text-blue-700 hover:underline"
            >
              <RefreshCw className="h-3 w-3" aria-hidden="true" />
              <span>Refresh</span>
            </button>
          </div>

          <div className="mt-3 max-h-80 space-y-2 overflow-y-auto">
            {activity.length === 0 ? (
              <p className="py-8 text-center text-xs text-slate-400">
                No MCP calls recorded yet. Run a sandbox call to inspect JSON-RPC logs.
              </p>
            ) : (
              activity.map((entry) => (
                <div
                  key={entry.id}
                  className="rounded-lg border border-slate-200 bg-slate-50/70 p-2.5 text-xs"
                >
                  <div className="flex items-center justify-between font-mono text-[11px] tabular-nums">
                    <span className="font-semibold text-slate-800">
                      {entry.toolName || entry.method}
                    </span>
                    <span
                      className={
                        entry.status === 'ok' ? 'text-emerald-700' : 'text-rose-700'
                      }
                    >
                      {entry.status} · {entry.durationMs}ms
                    </span>
                  </div>
                  <p className="mt-1 text-slate-600">{entry.summary}</p>
                </div>
              ))
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
