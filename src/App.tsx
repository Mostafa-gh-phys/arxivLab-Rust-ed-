import { useCallback, useEffect, useMemo, useState } from 'react';
import {
  getAppInfo,
  getConfig,
  getLibrary,
  pushPapersToZotero,
  subscribeLibraryUpdates,
  updatePaperAnnotations,
  upsertSavedPaper,
  deleteSavedPaper,
} from './client/api';
import { AddByIdModal } from './components/AddByIdModal';
import { CloudSyncView } from './components/CloudSyncView';
import { InspireWorkspace } from './components/InspireWorkspace';
import { LibraryView } from './components/LibraryView';
import { McpModeView } from './components/McpModeView';
import { PdfPreviewModal } from './components/PdfPreviewModal';
import { SearchWorkspace } from './components/SearchWorkspace';
import { SettingsView } from './components/SettingsView';
import { StandalonePdfPage } from './components/StandalonePdfPage';
import { TopBar } from './components/TopBar';
import { ZoteroView } from './components/ZoteroView';
import type {
  AppConfig,
  AppInfoDto,
  ArxivPaper,
  PdfHighlight,
  SavedPaper,
  WorkspaceTab,
} from './shared/types';

function readPdfPageRoute(): { pdfPage: boolean; paperId: string; paperJson: string | null } {
  const params = new URLSearchParams(window.location.search);
  const pdfPage = params.get('pdfPage') === '1';
  const paperId = params.get('paperId') || '';
  const paperJson = params.get('paper');
  return { pdfPage, paperId, paperJson };
}

export default function App() {
  const [route, setRoute] = useState(readPdfPageRoute);
  const [activeTab, setActiveTab] = useState<WorkspaceTab>('search');
  const [library, setLibrary] = useState<SavedPaper[]>([]);
  const [config, setConfig] = useState<AppConfig | null>(null);
  const [appInfo, setAppInfo] = useState<AppInfoDto | null>(null);
  const [addIdOpen, setAddIdOpen] = useState(false);
  const [studioPaper, setStudioPaper] = useState<ArxivPaper | null>(null);
  const [toast, setToast] = useState<string | null>(null);

  const [arxivAuthorJump, setArxivAuthorJump] = useState<{
    name: string;
    nonce: number;
  } | null>(null);
  const [inspireAuthorJump, setInspireAuthorJump] = useState<{
    name: string;
    inspireRecid?: string;
    nonce: number;
  } | null>(null);

  useEffect(() => {
    const onPop = () => setRoute(readPdfPageRoute());
    window.addEventListener('popstate', onPop);
    return () => window.removeEventListener('popstate', onPop);
  }, []);

  const refreshLibrary = useCallback(async () => {
    try {
      setLibrary(await getLibrary());
    } catch {
      // Non-fatal
    }
  }, []);

  useEffect(() => {
    if (route.pdfPage) return;
    void refreshLibrary();
    void getConfig().then(setConfig).catch(() => null);
    void getAppInfo().then(setAppInfo).catch(() => null);
    return subscribeLibraryUpdates(() => {
      void refreshLibrary();
    });
  }, [route.pdfPage, refreshLibrary]);

  const showToast = (msg: string) => {
    setToast(msg);
    setTimeout(() => setToast((curr) => (curr === msg ? null : curr)), 2800);
  };

  const libraryMap = useMemo(() => {
    const m = new Map<string, SavedPaper>();
    for (const p of library) m.set(p.id, p);
    return m;
  }, [library]);

  if (route.pdfPage && route.paperId) {
    return (
      <StandalonePdfPage paperId={route.paperId} initialPaperJson={route.paperJson} />
    );
  }

  const handleSavePaper = async (
    paper: ArxivPaper,
    opts?: { tags?: string[]; notes?: string; highlights?: PdfHighlight[] }
  ) => {
    const next = await upsertSavedPaper({
      paper,
      tags: opts?.tags,
      notes: opts?.notes,
      highlights: opts?.highlights,
    });
    setLibrary(next);
    showToast(`Saved ${paper.id} to Library`);
  };

  const handleUpdateAnnotations = async (
    id: string,
    patch: { tags?: string[]; notes?: string; highlights?: PdfHighlight[] }
  ) => {
    const next = await updatePaperAnnotations({ id, ...patch });
    setLibrary(next);
  };

  const handleDeletePaper = async (id: string) => {
    const next = await deleteSavedPaper(id);
    setLibrary(next);
    showToast(`Removed ${id} from Library`);
  };

  const handlePushZotero = async (paper: ArxivPaper) => {
    const existing = libraryMap.get(paper.id);
    const saved: SavedPaper = existing || {
      ...paper,
      savedAt: new Date().toISOString(),
      tags: [],
      notes: '',
      highlights: [],
    };
    const res = await pushPapersToZotero([saved]);
    if (!res.ok) throw new Error(res.message);
    showToast(res.message);
  };

  const handleSearchAuthorInArxiv = (authorName: string) => {
    setActiveTab('search');
    setArxivAuthorJump({ name: authorName, nonce: Date.now() });
  };

  const handleSearchAuthorInInspire = (authorName: string, inspireRecid?: string) => {
    setActiveTab('inspire');
    setInspireAuthorJump({ name: authorName, inspireRecid, nonce: Date.now() });
  };

  return (
    <div className="min-h-screen bg-slate-50 text-slate-900">
      <TopBar
        activeTab={activeTab}
        savedCount={library.length}
        version={appInfo?.version || '2.3.0'}
        onTabChange={setActiveTab}
        onOpenAddById={() => setAddIdOpen(true)}
      />

      <main className="mx-auto max-w-[1480px] px-4 py-5 sm:px-6">
        {activeTab === 'search' && (
          <SearchWorkspace
            libraryMap={libraryMap}
            externalAuthorSearch={arxivAuthorJump}
            onSavePaper={handleSavePaper}
            onUpdateAnnotations={handleUpdateAnnotations}
            onPushZotero={handlePushZotero}
            onOpenPdfStudio={(paper) => setStudioPaper(paper)}
            onSearchAuthorInInspire={handleSearchAuthorInInspire}
          />
        )}

        {activeTab === 'inspire' && (
          <InspireWorkspace
            libraryMap={libraryMap}
            externalAuthorSearch={inspireAuthorJump}
            onSavePaper={handleSavePaper}
            onUpdateAnnotations={handleUpdateAnnotations}
            onPushZotero={handlePushZotero}
            onOpenPdfStudio={(paper) => setStudioPaper(paper)}
            onSearchAuthorInArxiv={handleSearchAuthorInArxiv}
          />
        )}

        {activeTab === 'library' && (
          <LibraryView
            library={library}
            onSavePaper={handleSavePaper}
            onUpdateAnnotations={handleUpdateAnnotations}
            onDeletePaper={handleDeletePaper}
            onPushZotero={handlePushZotero}
            onOpenPdfStudio={(paper) => setStudioPaper(paper)}
            onSearchAuthorInArxiv={handleSearchAuthorInArxiv}
            onSearchAuthorInInspire={handleSearchAuthorInInspire}
          />
        )}

        {activeTab === 'zotero' && config && (
          <ZoteroView config={config} library={library} onConfigChange={setConfig} />
        )}

        {activeTab === 'cloud' && config && (
          <CloudSyncView
            config={config}
            library={library}
            onConfigChange={setConfig}
            onLibraryChange={setLibrary}
          />
        )}

        {activeTab === 'mcp' && config && (
          <McpModeView config={config} appInfo={appInfo} onConfigChange={setConfig} />
        )}

        {activeTab === 'settings' && config && (
          <SettingsView config={config} appInfo={appInfo} onConfigChange={setConfig} />
        )}
      </main>

      <AddByIdModal
        open={addIdOpen}
        onClose={() => setAddIdOpen(false)}
        onPaperLoaded={async (paper, andSave) => {
          if (andSave) await handleSavePaper(paper);
          setStudioPaper(paper);
        }}
      />

      <PdfPreviewModal
        paper={studioPaper}
        open={Boolean(studioPaper)}
        isSaved={Boolean(studioPaper && libraryMap.has(studioPaper.id))}
        savedHighlights={studioPaper ? libraryMap.get(studioPaper.id)?.highlights : undefined}
        onClose={() => setStudioPaper(null)}
        onSavePaper={async (paper, highlights) => {
          await handleSavePaper(paper, { highlights });
        }}
        onSaveHighlights={async (paper, highlights) => {
          if (libraryMap.has(paper.id)) {
            await handleUpdateAnnotations(paper.id, { highlights });
          } else {
            await handleSavePaper(paper, { highlights });
          }
        }}
        onSyncZotero={handlePushZotero}
        onSearchAuthorInArxiv={handleSearchAuthorInArxiv}
        onSearchAuthorInInspire={handleSearchAuthorInInspire}
      />

      {toast && (
        <div
          role="status"
          className="fixed right-5 bottom-5 z-50 rounded-lg border border-slate-800 bg-slate-900 px-3.5 py-2 text-xs font-medium text-white shadow-lg"
        >
          {toast}
        </div>
      )}
    </div>
  );
}
