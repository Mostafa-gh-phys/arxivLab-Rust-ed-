use std::collections::HashSet;
use std::sync::Arc;

use eframe::egui::{self, Color32, RichText, Stroke, Vec2};
use tokio::sync::mpsc;

use crate::arxiv::{
    browse_arxiv_mailing, build_safe_pdf_download_filename, download_paper_pdf_bytes,
    fetch_paper_by_id, fetch_paper_readable_content, search_arxiv,
};
use crate::cloud::{
    google_drive_sign_in_loopback, pull_library_from_custom_cloud,
    pull_library_from_google_drive, push_library_to_custom_cloud, push_library_to_google_drive,
    test_custom_cloud_connection,
};
use crate::inspire::{
    lookup_inspire_metadata_for_arxiv, resolve_author_profiles, search_inspire_jobs,
    search_inspire_literature,
};
use crate::mcp::{handle_mcp_json_rpc, spawn_embedded_mcp_server};
use crate::models::{
    app_version, AppConfig, ArxivBrowseSection, ArxivFeedScope, ArxivPaper, ArxivSearchField,
    ArxivSearchParams, ArxivSearchResult, ArxivSortBy, ArxivSortOrder, AuthorResolution,
    InspireJob, InspireJobStatus, InspireJobsParams, InspireJobsResult, InspireLiteratureParams,
    InspireLiteratureResult, InspireSearchField, InspireSortBy, McpActivityEntry, PdfHighlight,
    PdfHighlightColor, SavedPaper, ZoteroCollection,
};
use crate::network::{probe_dns_targets, DnsProbeResult};
use crate::pdf_viewer::{render_pdf_page_rgba, RenderedPdfPage};
use crate::storage::{
    delete_saved_paper, merge_library_papers, read_cached_pdf, read_config, read_library,
    read_mcp_activity, upsert_saved_paper, write_cached_pdf, write_config, write_library,
    StoragePaths,
};
use crate::ui;
use crate::zotero::{push_papers_to_zotero, verify_zotero_connection};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceTab {
    Search,
    Inspire,
    Library,
    Zotero,
    Cloud,
    Mcp,
    Settings,
}

impl WorkspaceTab {
    pub fn all() -> [Self; 7] {
        [
            Self::Search,
            Self::Inspire,
            Self::Library,
            Self::Zotero,
            Self::Cloud,
            Self::Mcp,
            Self::Settings,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Search => "arXiv",
            Self::Inspire => "INSPIRE-HEP",
            Self::Library => "Library",
            Self::Zotero => "Zotero",
            Self::Cloud => "Cloud Sync",
            Self::Mcp => "MCP Mode",
            Self::Settings => "Settings",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReaderSubView {
    Overview,
    Pdf,
    FullText,
    Bibtex,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PdfToolMode {
    Pan,
    HighlightArea,
}

pub struct ReaderUiState {
    pub active_subview: ReaderSubView,
    pub full_text_paper_id: Option<String>,
    pub full_text_source: Option<String>,
    pub full_text_body: Option<String>,
    pub full_text_loading: bool,
    pub full_text_error: Option<String>,
    pub pdf_paper_id: Option<String>,
    pub pdf_bytes: Option<Arc<Vec<u8>>>,
    pub pdf_loading: bool,
    pub pdf_error: Option<String>,
    pub pdf_page: usize,
    pub pdf_total_pages: usize,
    pub pdf_zoom: f32,
    pub pdf_rendered_page: usize,
    pub pdf_rendered_zoom_key: u32,
    pub pdf_texture: Option<egui::TextureHandle>,
    pub pdf_tool: PdfToolMode,
    pub pdf_color: PdfHighlightColor,
    pub drag_start_norm: Option<egui::Pos2>,
    pub drag_current_norm: Option<egui::Pos2>,
    pub selected_highlight_id: Option<String>,
    pub draft_hl_quote: String,
    pub draft_hl_note: String,
}

impl Default for ReaderUiState {
    fn default() -> Self {
        Self {
            active_subview: ReaderSubView::Overview,
            full_text_paper_id: None,
            full_text_source: None,
            full_text_body: None,
            full_text_loading: false,
            full_text_error: None,
            pdf_paper_id: None,
            pdf_bytes: None,
            pdf_loading: false,
            pdf_error: None,
            pdf_page: 1,
            pdf_total_pages: 0,
            pdf_zoom: 1.25,
            pdf_rendered_page: 0,
            pdf_rendered_zoom_key: 0,
            pdf_texture: None,
            pdf_tool: PdfToolMode::HighlightArea,
            pdf_color: PdfHighlightColor::Amber,
            drag_start_norm: None,
            drag_current_norm: None,
            selected_highlight_id: None,
            draft_hl_quote: String::new(),
            draft_hl_note: String::new(),
        }
    }
}

pub struct SearchUiState {
    pub feed_scope: ArxivFeedScope,
    pub browse_section: ArxivBrowseSection,
    pub query: String,
    pub field: ArxivSearchField,
    pub selected_categories: Vec<String>,
    pub custom_category: String,
    pub date_from: String,
    pub date_to: String,
    pub sort_by: ArxivSortBy,
    pub sort_order: ArxivSortOrder,
    pub max_results: usize,
    pub loading: bool,
    pub error: Option<String>,
    pub result: Option<ArxivSearchResult>,
    pub selected_paper: Option<ArxivPaper>,
    pub author_banner: Option<AuthorResolution>,
    pub author_loading: bool,
}

impl Default for SearchUiState {
    fn default() -> Self {
        Self {
            feed_scope: ArxivFeedScope::Search,
            browse_section: ArxivBrowseSection::All,
            query: String::new(),
            field: ArxivSearchField::All,
            selected_categories: vec!["hep-th".to_string()],
            custom_category: String::new(),
            date_from: String::new(),
            date_to: String::new(),
            sort_by: ArxivSortBy::SubmittedDate,
            sort_order: ArxivSortOrder::Descending,
            max_results: 15,
            loading: false,
            error: None,
            result: None,
            selected_paper: None,
            author_banner: None,
            author_loading: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InspireSectionMode {
    Literature,
    Jobs,
}

pub struct InspireUiState {
    pub mode: InspireSectionMode,
    pub lit_params: InspireLiteratureParams,
    pub min_citations_text: String,
    pub job_params: InspireJobsParams,
    pub loading: bool,
    pub error: Option<String>,
    pub lit_result: Option<InspireLiteratureResult>,
    pub jobs_result: Option<InspireJobsResult>,
    pub selected_paper: Option<ArxivPaper>,
    pub selected_job: Option<InspireJob>,
    pub author_banner: Option<AuthorResolution>,
    pub author_loading: bool,
}

impl Default for InspireUiState {
    fn default() -> Self {
        Self {
            mode: InspireSectionMode::Literature,
            lit_params: InspireLiteratureParams {
                query: "holography".to_string(),
                field: InspireSearchField::All,
                sort_by: InspireSortBy::MostRecent,
                size: 15,
                ..Default::default()
            },
            min_citations_text: "0".to_string(),
            job_params: InspireJobsParams {
                status: InspireJobStatus::Open,
                size: 15,
                ..Default::default()
            },
            loading: false,
            error: None,
            lit_result: None,
            jobs_result: None,
            selected_paper: None,
            selected_job: None,
            author_banner: None,
            author_loading: false,
        }
    }
}

#[derive(Default)]
pub struct LibraryUiState {
    pub filter_query: String,
    pub category_filter: String,
    pub tag_filter: String,
    pub selected_paper_id: Option<String>,
    pub editing_id: Option<String>,
    pub draft_tags: String,
    pub draft_notes: String,
}

#[derive(Default)]
pub struct ZoteroUiState {
    pub verifying: bool,
    pub syncing: bool,
    pub status_msg: Option<(bool, String)>,
    pub collections: Vec<ZoteroCollection>,
    pub selected_ids: HashSet<String>,
    pub show_bibtex_preview: bool,
}

#[derive(Default)]
pub struct CloudUiState {
    pub busy: bool,
    pub status_msg: Option<(bool, String)>,
}

pub struct McpUiState {
    pub show_token: bool,
    pub selected_tool: String,
    pub tool_args_json: String,
    pub running_sandbox: bool,
    pub sandbox_output: Option<String>,
    pub activity: Vec<McpActivityEntry>,
    pub server_port: u16,
}

impl Default for McpUiState {
    fn default() -> Self {
        Self {
            show_token: false,
            selected_tool: "list_saved_papers".to_string(),
            tool_args_json: "{}".to_string(),
            running_sandbox: false,
            sandbox_output: None,
            activity: Vec::new(),
            server_port: 3344,
        }
    }
}

#[derive(Default)]
pub struct SettingsUiState {
    pub custom_dns_text: String,
    pub testing_dns: bool,
    pub dns_probe: Option<(Vec<String>, Vec<DnsProbeResult>)>,
}

#[derive(Default)]
pub struct AddByIdUiState {
    pub open: bool,
    pub input: String,
    pub loading: bool,
    pub error: Option<String>,
    pub preview: Option<ArxivPaper>,
}

pub enum AppAction {
    RunArxivSearch,
    RunArxivBrowse,
    RunInspireLiterature,
    RunInspireJobs,
    LookupPaperById(String),
    SavePaper(ArxivPaper),
    DeleteSavedPaper(String),
    UpdatePaperMeta {
        id: String,
        tags: Vec<String>,
        notes: String,
    },
    SaveHighlights {
        paper: ArxivPaper,
        highlights: Vec<PdfHighlight>,
    },
    DownloadAndSavePdf(ArxivPaper),
    LoadPdfForReader(ArxivPaper),
    RequestRenderPdfPage {
        paper_id: String,
        bytes: Arc<Vec<u8>>,
        page: usize,
        zoom: f32,
    },
    LoadFullText(ArxivPaper),
    ResolveAuthor {
        name: String,
        inspire_recid: Option<String>,
        for_tab: WorkspaceTab,
    },
    SearchAuthorInArxiv(String),
    SearchAuthorInInspire {
        name: String,
        recid: Option<String>,
    },
    SyncPapersToZotero(Vec<SavedPaper>),
    VerifyZotero,
    SaveConfig,
    TestCustomCloud,
    PushCustomCloud,
    PullCustomCloud,
    GoogleDriveSignIn,
    GoogleDrivePush,
    GoogleDrivePull,
    RunMcpSandboxTool,
    RotateMcpToken,
    RefreshMcpActivity,
    TestDns,
    ShowBanner(bool, String),
}

pub enum AppEvent {
    ArxivSearchDone(Result<ArxivSearchResult, String>),
    InspireLitDone(Result<InspireLiteratureResult, String>),
    InspireJobsDone(Result<InspireJobsResult, String>),
    LookupPaperDone(Result<ArxivPaper, String>),
    PaperEnrichedAndSaved(SavedPaper),
    PdfDownloaded {
        paper_id: String,
        bytes: Result<Vec<u8>, String>,
        open_in_reader: bool,
        save_to_dialog: bool,
        title: String,
    },
    PdfPageRendered(Result<RenderedPdfPage, String>),
    FullTextLoaded {
        paper_id: String,
        result: Result<(String, String), String>,
    },
    AuthorResolved {
        for_tab: WorkspaceTab,
        resolution: AuthorResolution,
    },
    ZoteroVerified(crate::zotero::ZoteroVerifyResult),
    ZoteroSynced(crate::zotero::ZoteroSyncResult),
    CustomCloudTested(bool, String),
    CustomCloudPushed(Result<(String, String), String>),
    CustomCloudPulled(Result<(Vec<SavedPaper>, Option<String>), String>),
    GoogleDriveSignedIn(Result<(String, String, Option<String>), String>),
    GoogleDrivePushed(Result<(String, String), String>),
    GoogleDrivePulled(Result<Vec<SavedPaper>, String>),
    McpSandboxDone(String),
    DnsProbed(Vec<String>, Vec<DnsProbeResult>),
}

pub struct ArxivLabApp {
    pub rt: tokio::runtime::Runtime,
    pub tx: mpsc::UnboundedSender<AppEvent>,
    pub rx: mpsc::UnboundedReceiver<AppEvent>,
    pub paths: StoragePaths,
    pub config: AppConfig,
    pub saved_papers: Vec<SavedPaper>,
    pub active_tab: WorkspaceTab,
    pub banner: Option<(bool, String)>,
    pub search_state: SearchUiState,
    pub inspire_state: InspireUiState,
    pub library_state: LibraryUiState,
    pub reader_state: ReaderUiState,
    pub zotero_state: ZoteroUiState,
    pub cloud_state: CloudUiState,
    pub mcp_state: McpUiState,
    pub settings_state: SettingsUiState,
    pub add_by_id: AddByIdUiState,
    pub pending_actions: Vec<AppAction>,
}

impl ArxivLabApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        ui::theme::apply_scholarly_light_theme(&cc.egui_ctx);
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("tokio runtime");
        let (tx, rx) = mpsc::unbounded_channel();
        let paths = StoragePaths::discover();
        let config = read_config(&paths);
        let saved_papers = read_library(&paths);
        let activity = read_mcp_activity(&paths);

        spawn_embedded_mcp_server(rt.handle(), paths.clone(), config.mcp.port);

        let mut settings_state = SettingsUiState::default();
        settings_state.custom_dns_text = config.network.custom_dns_servers.join(", ");

        let mut mcp_state = McpUiState::default();
        mcp_state.activity = activity;
        mcp_state.server_port = config.mcp.port;

        let mut library_state = LibraryUiState {
            category_filter: "all".to_string(),
            tag_filter: "all".to_string(),
            selected_paper_id: saved_papers.first().map(|p| p.paper.id.clone()),
            ..Default::default()
        };
        let _ = &mut library_state;

        let mut zotero_state = ZoteroUiState::default();
        for p in &saved_papers {
            zotero_state.selected_ids.insert(p.paper.id.clone());
        }

        let mut app = Self {
            rt,
            tx,
            rx,
            paths,
            config,
            saved_papers,
            active_tab: WorkspaceTab::Search,
            banner: None,
            search_state: SearchUiState::default(),
            inspire_state: InspireUiState::default(),
            library_state,
            reader_state: ReaderUiState::default(),
            zotero_state,
            cloud_state: CloudUiState::default(),
            mcp_state,
            settings_state,
            add_by_id: AddByIdUiState::default(),
            pending_actions: vec![AppAction::RunArxivSearch],
        };
        app.process_actions(&cc.egui_ctx);
        app
    }

    pub fn saved_id_set(&self) -> HashSet<String> {
        self.saved_papers
            .iter()
            .map(|p| p.paper.id.clone())
            .collect()
    }

    pub fn find_saved(&self, id: &str) -> Option<&SavedPaper> {
        self.saved_papers.iter().find(|p| p.paper.id == id)
    }

    fn reset_reader_for_paper(&mut self, paper_id: &str) {
        if self.reader_state.pdf_paper_id.as_deref() != Some(paper_id) {
            self.reader_state.active_subview = ReaderSubView::Overview;
            self.reader_state.pdf_paper_id = None;
            self.reader_state.pdf_bytes = None;
            self.reader_state.pdf_texture = None;
            self.reader_state.pdf_error = None;
            self.reader_state.pdf_page = 1;
            self.reader_state.pdf_total_pages = 0;
            self.reader_state.pdf_rendered_page = 0;
            self.reader_state.selected_highlight_id = None;
            self.reader_state.full_text_paper_id = None;
            self.reader_state.full_text_body = None;
            self.reader_state.full_text_error = None;
        }
    }

    fn drain_events(&mut self, ctx: &egui::Context) {
        while let Ok(ev) = self.rx.try_recv() {
            match ev {
                AppEvent::ArxivSearchDone(res) => {
                    self.search_state.loading = false;
                    match res {
                        Ok(data) => {
                            self.search_state.error = None;
                            if self.search_state.selected_paper.is_none() {
                                self.search_state.selected_paper = data.papers.first().cloned();
                            }
                            self.search_state.result = Some(data);
                        }
                        Err(err) => {
                            self.search_state.error = Some(err);
                        }
                    }
                }
                AppEvent::InspireLitDone(res) => {
                    self.inspire_state.loading = false;
                    match res {
                        Ok(data) => {
                            self.inspire_state.error = None;
                            if self.inspire_state.selected_paper.is_none() {
                                self.inspire_state.selected_paper = data.papers.first().cloned();
                            }
                            self.inspire_state.lit_result = Some(data);
                        }
                        Err(err) => self.inspire_state.error = Some(err),
                    }
                }
                AppEvent::InspireJobsDone(res) => {
                    self.inspire_state.loading = false;
                    match res {
                        Ok(data) => {
                            self.inspire_state.error = None;
                            if self.inspire_state.selected_job.is_none() {
                                self.inspire_state.selected_job = data.jobs.first().cloned();
                            }
                            self.inspire_state.jobs_result = Some(data);
                        }
                        Err(err) => self.inspire_state.error = Some(err),
                    }
                }
                AppEvent::LookupPaperDone(res) => {
                    self.add_by_id.loading = false;
                    match res {
                        Ok(paper) => {
                            self.add_by_id.error = None;
                            self.add_by_id.preview = Some(paper);
                        }
                        Err(err) => self.add_by_id.error = Some(err),
                    }
                }
                AppEvent::PaperEnrichedAndSaved(saved) => {
                    let pid = saved.paper.id.clone();
                    let title = saved.paper.title.clone();
                    if let Ok(next) = upsert_saved_paper(&self.paths, saved) {
                        self.saved_papers = next;
                        self.zotero_state.selected_ids.insert(pid);
                        self.banner = Some((true, format!("Saved \"{title}\" to local library.")));
                    }
                }
                AppEvent::PdfDownloaded {
                    paper_id,
                    bytes,
                    open_in_reader,
                    save_to_dialog,
                    title,
                } => {
                    self.reader_state.pdf_loading = false;
                    match bytes {
                        Ok(raw) => {
                            let size_bytes = raw.len() as u64;
                            let _ = write_cached_pdf(&self.paths, &paper_id, &raw);
                            if let Some(existing) =
                                self.saved_papers.iter().find(|p| p.paper.id == paper_id).cloned()
                            {
                                let mut updated = existing;
                                updated.pdf_cached = Some(true);
                                updated.pdf_size_bytes = Some(size_bytes);
                                if let Ok(next) = upsert_saved_paper(&self.paths, updated) {
                                    self.saved_papers = next;
                                }
                            }
                            if save_to_dialog {
                                let suggested =
                                    build_safe_pdf_download_filename(&paper_id, Some(&title));
                                if let Some(path) = rfd::FileDialog::new()
                                    .set_file_name(&suggested)
                                    .add_filter("PDF Document", &["pdf"])
                                    .save_file()
                                {
                                    match std::fs::write(&path, &raw) {
                                        Ok(()) => {
                                            self.banner = Some((
                                                true,
                                                format!("Saved PDF to {}", path.display()),
                                            ));
                                        }
                                        Err(e) => {
                                            self.banner = Some((
                                                false,
                                                format!("Failed to write PDF: {e}"),
                                            ));
                                        }
                                    }
                                }
                            }
                            if open_in_reader {
                                let arc = Arc::new(raw);
                                self.reader_state.pdf_paper_id = Some(paper_id.clone());
                                self.reader_state.pdf_bytes = Some(Arc::clone(&arc));
                                self.reader_state.pdf_error = None;
                                self.reader_state.pdf_page = 1;
                                self.pending_actions.push(AppAction::RequestRenderPdfPage {
                                    paper_id,
                                    bytes: arc,
                                    page: 1,
                                    zoom: self.reader_state.pdf_zoom,
                                });
                            }
                        }
                        Err(err) => {
                            self.reader_state.pdf_error = Some(err.clone());
                            self.banner = Some((false, err));
                        }
                    }
                }
                AppEvent::PdfPageRendered(res) => {
                    self.reader_state.pdf_loading = false;
                    match res {
                        Ok(rendered) => {
                            let img = egui::ColorImage::from_rgba_unmultiplied(
                                [rendered.width, rendered.height],
                                &rendered.rgba,
                            );
                            let tex = ctx.load_texture(
                                format!("pdf_page_{}_{}", rendered.paper_id, rendered.page),
                                img,
                                egui::TextureOptions::LINEAR,
                            );
                            self.reader_state.pdf_total_pages = rendered.total_pages;
                            self.reader_state.pdf_page = rendered.page;
                            self.reader_state.pdf_rendered_page = rendered.page;
                            self.reader_state.pdf_rendered_zoom_key = rendered.zoom_key;
                            self.reader_state.pdf_texture = Some(tex);
                            self.reader_state.pdf_error = None;
                        }
                        Err(err) => {
                            self.reader_state.pdf_error = Some(err);
                        }
                    }
                }
                AppEvent::FullTextLoaded { paper_id, result } => {
                    self.reader_state.full_text_loading = false;
                    match result {
                        Ok((src, text)) => {
                            self.reader_state.full_text_paper_id = Some(paper_id);
                            self.reader_state.full_text_source = Some(src);
                            self.reader_state.full_text_body = Some(text);
                            self.reader_state.full_text_error = None;
                        }
                        Err(err) => {
                            self.reader_state.full_text_error = Some(err);
                        }
                    }
                }
                AppEvent::AuthorResolved {
                    for_tab,
                    resolution,
                } => match for_tab {
                    WorkspaceTab::Search => {
                        self.search_state.author_loading = false;
                        self.search_state.author_banner = Some(resolution);
                    }
                    WorkspaceTab::Inspire => {
                        self.inspire_state.author_loading = false;
                        self.inspire_state.author_banner = Some(resolution);
                    }
                    _ => {}
                },
                AppEvent::ZoteroVerified(res) => {
                    self.zotero_state.verifying = false;
                    self.zotero_state.collections = res.collections;
                    self.zotero_state.status_msg = Some((res.ok, res.message));
                }
                AppEvent::ZoteroSynced(res) => {
                    self.zotero_state.syncing = false;
                    let now = chrono::Utc::now().to_rfc3339();
                    for (pid, key) in &res.item_keys {
                        if let Some(mut sp) = self.find_saved(pid).cloned() {
                            sp.zotero_item_key = Some(key.clone());
                            sp.zotero_synced_at = Some(now.clone());
                            if let Ok(next) = upsert_saved_paper(&self.paths, sp) {
                                self.saved_papers = next;
                            }
                        }
                    }
                    self.zotero_state.status_msg = Some((res.ok, res.message.clone()));
                    self.banner = Some((res.ok, res.message));
                }
                AppEvent::CustomCloudTested(ok, msg) => {
                    self.cloud_state.busy = false;
                    self.cloud_state.status_msg = Some((ok, msg));
                }
                AppEvent::CustomCloudPushed(res) => {
                    self.cloud_state.busy = false;
                    match res {
                        Ok((ts, msg)) => {
                            self.config.cloud.last_synced_at = Some(ts);
                            let _ = write_config(&self.paths, &self.config);
                            self.cloud_state.status_msg = Some((true, msg));
                        }
                        Err(err) => self.cloud_state.status_msg = Some((false, err)),
                    }
                }
                AppEvent::CustomCloudPulled(res) => {
                    self.cloud_state.busy = false;
                    match res {
                        Ok((papers, synced_at)) => {
                            match merge_library_papers(&self.paths, papers) {
                                Ok((next, added)) => {
                                    self.saved_papers = next;
                                    if let Some(ts) = synced_at {
                                        self.config.cloud.last_synced_at = Some(ts);
                                        let _ = write_config(&self.paths, &self.config);
                                    }
                                    self.cloud_state.status_msg = Some((
                                        true,
                                        format!(
                                            "Pulled remote backup ({added} new paper(s) merged, {} total).",
                                            self.saved_papers.len()
                                        ),
                                    ));
                                }
                                Err(e) => self.cloud_state.status_msg = Some((false, e)),
                            }
                        }
                        Err(err) => self.cloud_state.status_msg = Some((false, err)),
                    }
                }
                AppEvent::GoogleDriveSignedIn(res) => {
                    self.cloud_state.busy = false;
                    match res {
                        Ok((access, refresh, email)) => {
                            self.config.google_drive.access_token = access;
                            if !refresh.is_empty() {
                                self.config.google_drive.refresh_token = refresh;
                            }
                            self.config.google_drive.user_email = email.clone();
                            let _ = write_config(&self.paths, &self.config);
                            self.cloud_state.status_msg = Some((
                                true,
                                format!(
                                    "Connected to Google Drive{}.",
                                    email
                                        .map(|e| format!(" ({e})"))
                                        .unwrap_or_default()
                                ),
                            ));
                        }
                        Err(err) => self.cloud_state.status_msg = Some((false, err)),
                    }
                }
                AppEvent::GoogleDrivePushed(res) => {
                    self.cloud_state.busy = false;
                    match res {
                        Ok((ts, msg)) => {
                            self.config.google_drive.last_synced_at = Some(ts);
                            let _ = write_config(&self.paths, &self.config);
                            self.cloud_state.status_msg = Some((true, msg));
                        }
                        Err(err) => self.cloud_state.status_msg = Some((false, err)),
                    }
                }
                AppEvent::GoogleDrivePulled(res) => {
                    self.cloud_state.busy = false;
                    match res {
                        Ok(papers) => match merge_library_papers(&self.paths, papers) {
                            Ok((next, added)) => {
                                self.saved_papers = next;
                                self.cloud_state.status_msg = Some((
                                    true,
                                    format!(
                                        "Pulled snapshot from Google Drive ({added} new paper(s) merged)."
                                    ),
                                ));
                            }
                            Err(e) => self.cloud_state.status_msg = Some((false, e)),
                        },
                        Err(err) => self.cloud_state.status_msg = Some((false, err)),
                    }
                }
                AppEvent::McpSandboxDone(out) => {
                    self.mcp_state.running_sandbox = false;
                    self.mcp_state.sandbox_output = Some(out);
                    self.mcp_state.activity = read_mcp_activity(&self.paths);
                    self.saved_papers = read_library(&self.paths);
                }
                AppEvent::DnsProbed(servers, results) => {
                    self.settings_state.testing_dns = false;
                    self.settings_state.dns_probe = Some((servers, results));
                }
            }
        }
    }

    pub fn process_actions(&mut self, ctx: &egui::Context) {
        let actions = std::mem::take(&mut self.pending_actions);
        for action in actions {
            match action {
                AppAction::RunArxivSearch => {
                    self.search_state.loading = true;
                    self.search_state.error = None;
                    let params = ArxivSearchParams {
                        query: self.search_state.query.clone(),
                        field: self.search_state.field,
                        categories: self.search_state.selected_categories.clone(),
                        date_from: self.search_state.date_from.clone(),
                        date_to: self.search_state.date_to.clone(),
                        sort_by: self.search_state.sort_by,
                        sort_order: self.search_state.sort_order,
                        start: 0,
                        max_results: self.search_state.max_results,
                    };
                    let net = self.config.network.clone();
                    let tx = self.tx.clone();
                    let c = ctx.clone();
                    self.rt.spawn(async move {
                        let res = search_arxiv(&params, &net).await;
                        let _ = tx.send(AppEvent::ArxivSearchDone(res));
                        c.request_repaint();
                    });
                }
                AppAction::RunArxivBrowse => {
                    self.search_state.loading = true;
                    self.search_state.error = None;
                    let cat = self
                        .search_state
                        .selected_categories
                        .first()
                        .cloned()
                        .unwrap_or_else(|| "hep-th".to_string());
                    let scope = self.search_state.feed_scope;
                    let section = self.search_state.browse_section;
                    let filter_text = self.search_state.query.clone();
                    let max_r = self.search_state.max_results;
                    let net = self.config.network.clone();
                    let tx = self.tx.clone();
                    let c = ctx.clone();
                    self.rt.spawn(async move {
                        let res =
                            browse_arxiv_mailing(&cat, scope, section, &filter_text, max_r, &net)
                                .await;
                        let _ = tx.send(AppEvent::ArxivSearchDone(res));
                        c.request_repaint();
                    });
                }
                AppAction::RunInspireLiterature => {
                    self.inspire_state.loading = true;
                    self.inspire_state.error = None;
                    self.inspire_state.lit_params.min_citations = self
                        .inspire_state
                        .min_citations_text
                        .trim()
                        .parse::<u32>()
                        .unwrap_or(0);
                    let params = self.inspire_state.lit_params.clone();
                    let net = self.config.network.clone();
                    let tx = self.tx.clone();
                    let c = ctx.clone();
                    self.rt.spawn(async move {
                        let res = search_inspire_literature(&params, &net).await;
                        let _ = tx.send(AppEvent::InspireLitDone(res));
                        c.request_repaint();
                    });
                }
                AppAction::RunInspireJobs => {
                    self.inspire_state.loading = true;
                    self.inspire_state.error = None;
                    let params = self.inspire_state.job_params.clone();
                    let net = self.config.network.clone();
                    let tx = self.tx.clone();
                    let c = ctx.clone();
                    self.rt.spawn(async move {
                        let res = search_inspire_jobs(&params, &net).await;
                        let _ = tx.send(AppEvent::InspireJobsDone(res));
                        c.request_repaint();
                    });
                }
                AppAction::LookupPaperById(raw_id) => {
                    self.add_by_id.loading = true;
                    self.add_by_id.error = None;
                    self.add_by_id.preview = None;
                    let net = self.config.network.clone();
                    let tx = self.tx.clone();
                    let c = ctx.clone();
                    self.rt.spawn(async move {
                        let res = fetch_paper_by_id(&raw_id, &net).await;
                        let _ = tx.send(AppEvent::LookupPaperDone(res));
                        c.request_repaint();
                    });
                }
                AppAction::SavePaper(paper) => {
                    let net = self.config.network.clone();
                    let tx = self.tx.clone();
                    let c = ctx.clone();
                    self.rt.spawn(async move {
                        let mut p = paper;
                        if p.inspire_id.is_none() {
                            if let Some((doc_types, iid, iurl, cites, texkey)) =
                                lookup_inspire_metadata_for_arxiv(&p.id, &net).await
                            {
                                if !doc_types.is_empty() {
                                    p.document_types = Some(doc_types);
                                }
                                p.inspire_id = iid;
                                p.inspire_url = iurl;
                                p.citation_count = cites;
                                p.texkey = texkey;
                            }
                        }
                        let saved = SavedPaper::from_paper(p);
                        let _ = tx.send(AppEvent::PaperEnrichedAndSaved(saved));
                        c.request_repaint();
                    });
                }
                AppAction::DeleteSavedPaper(id) => {
                    if let Ok(next) = delete_saved_paper(&self.paths, &id) {
                        self.saved_papers = next;
                        if self.library_state.selected_paper_id.as_deref() == Some(&id) {
                            self.library_state.selected_paper_id =
                                self.saved_papers.first().map(|p| p.paper.id.clone());
                        }
                        self.banner = Some((true, format!("Removed {id} from library.")));
                    }
                }
                AppAction::UpdatePaperMeta { id, tags, notes } => {
                    if let Some(mut sp) = self.find_saved(&id).cloned() {
                        sp.tags = tags;
                        sp.notes = notes;
                        if let Ok(next) = upsert_saved_paper(&self.paths, sp) {
                            self.saved_papers = next;
                            self.banner = Some((true, "Updated tags & notes.".to_string()));
                        }
                    }
                }
                AppAction::SaveHighlights { paper, highlights } => {
                    let mut sp = self
                        .find_saved(&paper.id)
                        .cloned()
                        .unwrap_or_else(|| SavedPaper::from_paper(paper));
                    sp.highlights = Some(highlights);
                    if let Ok(next) = upsert_saved_paper(&self.paths, sp) {
                        self.saved_papers = next;
                    }
                }
                AppAction::DownloadAndSavePdf(paper) => {
                    let pid = paper.id.clone();
                    let title = paper.title.clone();
                    if let Some(cached) = read_cached_pdf(&self.paths, &pid) {
                        let _ = self.tx.send(AppEvent::PdfDownloaded {
                            paper_id: pid,
                            bytes: Ok(cached),
                            open_in_reader: false,
                            save_to_dialog: true,
                            title,
                        });
                        ctx.request_repaint();
                    } else {
                        let net = self.config.network.clone();
                        let tx = self.tx.clone();
                        let c = ctx.clone();
                        self.rt.spawn(async move {
                            let bytes = download_paper_pdf_bytes(&pid, &net).await;
                            let _ = tx.send(AppEvent::PdfDownloaded {
                                paper_id: pid,
                                bytes,
                                open_in_reader: false,
                                save_to_dialog: true,
                                title,
                            });
                            c.request_repaint();
                        });
                    }
                }
                AppAction::LoadPdfForReader(paper) => {
                    self.reset_reader_for_paper(&paper.id);
                    self.reader_state.active_subview = ReaderSubView::Pdf;
                    let pid = paper.id.clone();
                    if let Some(cached) = read_cached_pdf(&self.paths, &pid) {
                        let arc = Arc::new(cached);
                        self.reader_state.pdf_paper_id = Some(pid.clone());
                        self.reader_state.pdf_bytes = Some(Arc::clone(&arc));
                        self.reader_state.pdf_page = 1;
                        self.pending_actions.push(AppAction::RequestRenderPdfPage {
                            paper_id: pid,
                            bytes: arc,
                            page: 1,
                            zoom: self.reader_state.pdf_zoom,
                        });
                    } else {
                        self.reader_state.pdf_loading = true;
                        self.reader_state.pdf_error = None;
                        let title = paper.title.clone();
                        let net = self.config.network.clone();
                        let tx = self.tx.clone();
                        let c = ctx.clone();
                        self.rt.spawn(async move {
                            let bytes = download_paper_pdf_bytes(&pid, &net).await;
                            let _ = tx.send(AppEvent::PdfDownloaded {
                                paper_id: pid,
                                bytes,
                                open_in_reader: true,
                                save_to_dialog: false,
                                title,
                            });
                            c.request_repaint();
                        });
                    }
                }
                AppAction::RequestRenderPdfPage {
                    paper_id,
                    bytes,
                    page,
                    zoom,
                } => {
                    self.reader_state.pdf_loading = true;
                    let tx = self.tx.clone();
                    let c = ctx.clone();
                    self.rt.spawn_blocking(move || {
                        let res = render_pdf_page_rgba(paper_id, bytes, page, zoom);
                        let _ = tx.send(AppEvent::PdfPageRendered(res));
                        c.request_repaint();
                    });
                }
                AppAction::LoadFullText(paper) => {
                    self.reset_reader_for_paper(&paper.id);
                    self.reader_state.active_subview = ReaderSubView::FullText;
                    self.reader_state.full_text_loading = true;
                    self.reader_state.full_text_error = None;
                    let pid = paper.id.clone();
                    let net = self.config.network.clone();
                    let tx = self.tx.clone();
                    let c = ctx.clone();
                    self.rt.spawn(async move {
                        let res = fetch_paper_readable_content(&paper, &net).await;
                        let _ = tx.send(AppEvent::FullTextLoaded {
                            paper_id: pid,
                            result: res,
                        });
                        c.request_repaint();
                    });
                }
                AppAction::ResolveAuthor {
                    name,
                    inspire_recid,
                    for_tab,
                } => {
                    match for_tab {
                        WorkspaceTab::Search => self.search_state.author_loading = true,
                        WorkspaceTab::Inspire => self.inspire_state.author_loading = true,
                        _ => {}
                    }
                    let net = self.config.network.clone();
                    let tx = self.tx.clone();
                    let c = ctx.clone();
                    self.rt.spawn(async move {
                        let resolution =
                            resolve_author_profiles(&name, inspire_recid.as_deref(), &net).await;
                        let _ = tx.send(AppEvent::AuthorResolved {
                            for_tab,
                            resolution,
                        });
                        c.request_repaint();
                    });
                }
                AppAction::SearchAuthorInArxiv(name) => {
                    self.active_tab = WorkspaceTab::Search;
                    self.search_state.feed_scope = ArxivFeedScope::Search;
                    self.search_state.field = ArxivSearchField::Author;
                    self.search_state.query = name.clone();
                    self.search_state.selected_categories.clear();
                    self.pending_actions.push(AppAction::RunArxivSearch);
                    self.pending_actions.push(AppAction::ResolveAuthor {
                        name,
                        inspire_recid: None,
                        for_tab: WorkspaceTab::Search,
                    });
                }
                AppAction::SearchAuthorInInspire { name, recid } => {
                    self.active_tab = WorkspaceTab::Inspire;
                    self.inspire_state.mode = InspireSectionMode::Literature;
                    self.inspire_state.lit_params.field = InspireSearchField::Author;
                    self.inspire_state.lit_params.query = recid
                        .as_deref()
                        .map(|r| format!("recid:{r}"))
                        .unwrap_or_else(|| name.clone());
                    self.pending_actions.push(AppAction::RunInspireLiterature);
                    self.pending_actions.push(AppAction::ResolveAuthor {
                        name,
                        inspire_recid: recid,
                        for_tab: WorkspaceTab::Inspire,
                    });
                }
                AppAction::SyncPapersToZotero(papers) => {
                    self.zotero_state.syncing = true;
                    let zcfg = self.config.zotero.clone();
                    let net = self.config.network.clone();
                    let tx = self.tx.clone();
                    let c = ctx.clone();
                    self.rt.spawn(async move {
                        let res = push_papers_to_zotero(&zcfg, &papers, &net).await;
                        let _ = tx.send(AppEvent::ZoteroSynced(res));
                        c.request_repaint();
                    });
                }
                AppAction::VerifyZotero => {
                    self.zotero_state.verifying = true;
                    let zcfg = self.config.zotero.clone();
                    let net = self.config.network.clone();
                    let tx = self.tx.clone();
                    let c = ctx.clone();
                    self.rt.spawn(async move {
                        let res = verify_zotero_connection(&zcfg, &net).await;
                        let _ = tx.send(AppEvent::ZoteroVerified(res));
                        c.request_repaint();
                    });
                }
                AppAction::SaveConfig => {
                    if let Err(e) = write_config(&self.paths, &self.config) {
                        self.banner = Some((false, format!("Failed to save config: {e}")));
                    } else {
                        self.banner = Some((true, "Configuration saved to disk.".to_string()));
                    }
                }
                AppAction::TestCustomCloud => {
                    self.cloud_state.busy = true;
                    let ccfg = self.config.cloud.clone();
                    let net = self.config.network.clone();
                    let tx = self.tx.clone();
                    let c = ctx.clone();
                    self.rt.spawn(async move {
                        let (ok, msg) = test_custom_cloud_connection(&ccfg, &net).await;
                        let _ = tx.send(AppEvent::CustomCloudTested(ok, msg));
                        c.request_repaint();
                    });
                }
                AppAction::PushCustomCloud => {
                    self.cloud_state.busy = true;
                    let ccfg = self.config.cloud.clone();
                    let papers = self.saved_papers.clone();
                    let paths = self.paths.clone();
                    let net = self.config.network.clone();
                    let tx = self.tx.clone();
                    let c = ctx.clone();
                    self.rt.spawn(async move {
                        let res = push_library_to_custom_cloud(&ccfg, &papers, &paths, &net).await;
                        let _ = tx.send(AppEvent::CustomCloudPushed(res));
                        c.request_repaint();
                    });
                }
                AppAction::PullCustomCloud => {
                    self.cloud_state.busy = true;
                    let ccfg = self.config.cloud.clone();
                    let net = self.config.network.clone();
                    let tx = self.tx.clone();
                    let c = ctx.clone();
                    self.rt.spawn(async move {
                        let res = pull_library_from_custom_cloud(&ccfg, &net).await;
                        let _ = tx.send(AppEvent::CustomCloudPulled(res));
                        c.request_repaint();
                    });
                }
                AppAction::GoogleDriveSignIn => {
                    self.cloud_state.busy = true;
                    let gcfg = self.config.google_drive.clone();
                    let net = self.config.network.clone();
                    let tx = self.tx.clone();
                    let c = ctx.clone();
                    self.rt.spawn(async move {
                        let res = google_drive_sign_in_loopback(&gcfg, &net).await;
                        let _ = tx.send(AppEvent::GoogleDriveSignedIn(res));
                        c.request_repaint();
                    });
                }
                AppAction::GoogleDrivePush => {
                    self.cloud_state.busy = true;
                    let token = self.config.google_drive.access_token.clone();
                    let papers = self.saved_papers.clone();
                    let net = self.config.network.clone();
                    let tx = self.tx.clone();
                    let c = ctx.clone();
                    self.rt.spawn(async move {
                        let res = push_library_to_google_drive(&token, &papers, &net).await;
                        let _ = tx.send(AppEvent::GoogleDrivePushed(res));
                        c.request_repaint();
                    });
                }
                AppAction::GoogleDrivePull => {
                    self.cloud_state.busy = true;
                    let token = self.config.google_drive.access_token.clone();
                    let net = self.config.network.clone();
                    let tx = self.tx.clone();
                    let c = ctx.clone();
                    self.rt.spawn(async move {
                        let res = pull_library_from_google_drive(&token, &net).await;
                        let _ = tx.send(AppEvent::GoogleDrivePulled(res));
                        c.request_repaint();
                    });
                }
                AppAction::RunMcpSandboxTool => {
                    self.mcp_state.running_sandbox = true;
                    let tool = self.mcp_state.selected_tool.clone();
                    let args_val: serde_json::Value =
                        serde_json::from_str(&self.mcp_state.tool_args_json)
                            .unwrap_or_else(|_| serde_json::json!({}));
                    let req = serde_json::json!({
                        "jsonrpc": "2.0",
                        "id": 1,
                        "method": "tools/call",
                        "params": {
                            "name": tool,
                            "arguments": args_val
                        }
                    });
                    let paths = self.paths.clone();
                    let tx = self.tx.clone();
                    let c = ctx.clone();
                    self.rt.spawn(async move {
                        let resp = handle_mcp_json_rpc(&req, "sandbox", &paths).await;
                        let pretty = serde_json::to_string_pretty(&resp).unwrap_or_default();
                        let _ = tx.send(AppEvent::McpSandboxDone(pretty));
                        c.request_repaint();
                    });
                }
                AppAction::RotateMcpToken => {
                    self.config.mcp.bearer_token =
                        format!("axl_{}", uuid::Uuid::new_v4().simple());
                    let _ = write_config(&self.paths, &self.config);
                    self.banner = Some((true, "Rotated MCP Bearer token.".to_string()));
                }
                AppAction::RefreshMcpActivity => {
                    self.mcp_state.activity = read_mcp_activity(&self.paths);
                    self.saved_papers = read_library(&self.paths);
                }
                AppAction::TestDns => {
                    self.settings_state.testing_dns = true;
                    let net = self.config.network.clone();
                    let tx = self.tx.clone();
                    let c = ctx.clone();
                    self.rt.spawn(async move {
                        let (servers, results) = probe_dns_targets(&net).await;
                        let _ = tx.send(AppEvent::DnsProbed(servers, results));
                        c.request_repaint();
                    });
                }
                AppAction::ShowBanner(ok, msg) => {
                    self.banner = Some((ok, msg));
                }
            }
        }
    }

    fn render_top_bar(&mut self, ui: &mut egui::Ui) {
        let frame = egui::Frame::new()
            .fill(ui::theme::BG_CARD)
            .stroke(Stroke::new(1.0, ui::theme::BORDER_SUBTLE))
            .inner_margin(egui::Margin::symmetric(16, 8));

        egui::Panel::top("arxivlab_top_bar")
            .frame(frame)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    // Left: Workspace navigation tabs
                    let saved_count = self.saved_papers.len();
                    for tab in WorkspaceTab::all() {
                        let active = self.active_tab == tab;
                        let text = if tab == WorkspaceTab::Library {
                            format!("{} ({saved_count})", tab.label())
                        } else {
                            tab.label().to_string()
                        };
                        let rich = if active {
                            RichText::new(text)
                                .size(13.0)
                                .strong()
                                .color(ui::theme::ACCENT_BLUE)
                        } else {
                            RichText::new(text)
                                .size(13.0)
                                .color(ui::theme::TEXT_SECONDARY)
                        };
                        let btn = egui::Button::new(rich)
                            .fill(if active {
                                ui::theme::ACCENT_BLUE_SOFT
                            } else {
                                Color32::TRANSPARENT
                            })
                            .stroke(if active {
                                Stroke::new(1.0, ui::theme::ACCENT_BLUE.linear_multiply(0.3))
                            } else {
                                Stroke::NONE
                            })
                            .corner_radius(egui::CornerRadius::same(6));
                        if ui.add(btn).clicked() {
                            self.active_tab = tab;
                            if tab == WorkspaceTab::Mcp {
                                self.pending_actions.push(AppAction::RefreshMcpActivity);
                            }
                        }
                    }

                    // Center/Right spacing + Logo + Version + Add by ID
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui::theme::primary_button(ui, "+ Add by ID").clicked() {
                            self.add_by_id.open = true;
                        }
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(format!("v{}", app_version()))
                                .size(11.0)
                                .color(ui::theme::TEXT_MUTED),
                        );
                        if ui::theme::paint_arxivlab_logo(ui, 28.0).clicked() {
                            self.active_tab = WorkspaceTab::Search;
                        }
                    });
                });
            });
    }

    fn render_add_by_id_modal(&mut self, ctx: &egui::Context) {
        if !self.add_by_id.open {
            return;
        }
        let mut open = self.add_by_id.open;
        egui::Window::new("Fetch & Save arXiv Paper by ID")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(480.0)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.label(
                    RichText::new("arXiv Identifier or URL (e.g. 2401.12345, hep-th/9711200)")
                        .size(12.0)
                        .color(ui::theme::TEXT_SECONDARY),
                );
                ui.horizontal(|ui| {
                    let resp = ui.add(
                        egui::TextEdit::singleline(&mut self.add_by_id.input)
                            .desired_width(340.0)
                            .hint_text("2401.12345 or https://arxiv.org/abs/..."),
                    );
                    let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    if ui::theme::primary_button(
                        ui,
                        if self.add_by_id.loading {
                            "Looking up..."
                        } else {
                            "Lookup"
                        },
                    )
                    .clicked()
                        || enter
                    {
                        let q = self.add_by_id.input.trim().to_string();
                        if q.is_empty() {
                            self.add_by_id.error =
                                Some("Enter an arXiv ID or URL first.".to_string());
                        } else {
                            self.pending_actions.push(AppAction::LookupPaperById(q));
                        }
                    }
                });

                if let Some(err) = &self.add_by_id.error {
                    ui.add_space(6.0);
                    ui.label(RichText::new(err).size(12.0).color(ui::theme::ROSE));
                }

                if let Some(paper) = self.add_by_id.preview.clone() {
                    ui.add_space(8.0);
                    ui::theme::subtle_frame().show(ui, |ui| {
                        ui.label(
                            RichText::new(&paper.title)
                                .size(13.5)
                                .strong()
                                .color(ui::theme::TEXT_PRIMARY),
                        );
                        ui.label(
                            RichText::new(format!(
                                "{} · {}",
                                paper.id,
                                paper.authors.join(", ")
                            ))
                            .size(11.5)
                            .color(ui::theme::TEXT_SECONDARY),
                        );
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(
                                paper.abstract_text.chars().take(260).collect::<String>() + "...",
                            )
                            .size(11.5)
                            .color(ui::theme::TEXT_MUTED),
                        );
                    });
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui::theme::primary_button(ui, "Save to Library").clicked() {
                            self.pending_actions.push(AppAction::SavePaper(paper));
                            self.add_by_id.open = false;
                            self.add_by_id.preview = None;
                            self.add_by_id.input.clear();
                        }
                        if ui::theme::secondary_button(ui, "Cancel").clicked() {
                            self.add_by_id.open = false;
                        }
                    });
                }
            });
        if !open {
            self.add_by_id.open = false;
        }
    }
}

impl eframe::App for ArxivLabApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.drain_events(&ctx);
        if !self.pending_actions.is_empty() {
            self.process_actions(&ctx);
        }

        self.render_top_bar(ui);

        if let Some((ok, text)) = self.banner.clone() {
            let (bg, fg) = if ok {
                (ui::theme::EMERALD_SOFT, ui::theme::EMERALD)
            } else {
                (ui::theme::ROSE_SOFT, ui::theme::ROSE)
            };
            egui::Panel::top("status_banner")
                .frame(
                    egui::Frame::new()
                        .fill(bg)
                        .stroke(Stroke::new(1.0, fg.linear_multiply(0.25)))
                        .inner_margin(egui::Margin::symmetric(16, 6)),
                )
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&text).size(12.0).strong().color(fg));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("Dismiss").clicked() {
                                self.banner = None;
                            }
                        });
                    });
                });
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(ui::theme::BG_APP).inner_margin(egui::Margin::same(12)))
            .show(ui, |ui| match self.active_tab {
                WorkspaceTab::Search => ui::search_view::render_search_workspace(self, ui),
                WorkspaceTab::Inspire => ui::inspire_view::render_inspire_workspace(self, ui),
                WorkspaceTab::Library => ui::library_view::render_library_view(self, ui),
                WorkspaceTab::Zotero => ui::integrations_view::render_zotero_view(self, ui),
                WorkspaceTab::Cloud => ui::integrations_view::render_cloud_sync_view(self, ui),
                WorkspaceTab::Mcp => ui::integrations_view::render_mcp_mode_view(self, ui),
                WorkspaceTab::Settings => ui::integrations_view::render_settings_view(self, ui),
            });

        self.render_add_by_id_modal(&ctx);

        if !self.pending_actions.is_empty() {
            self.process_actions(&ctx);
        }
    }
}
