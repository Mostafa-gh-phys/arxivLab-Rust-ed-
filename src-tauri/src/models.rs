use serde::{Deserialize, Serialize};

pub fn app_version() -> &'static str {
    option_env!("ARXIVLAB_VERSION").unwrap_or(env!("CARGO_PKG_VERSION"))
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AuthorDetail {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inspire_recid: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub affiliation: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArxivPaper {
    pub id: String,
    pub versioned_id: String,
    pub title: String,
    pub authors: Vec<String>,
    #[serde(rename = "abstract")]
    pub abstract_text: String,
    pub primary_category: String,
    pub categories: Vec<String>,
    pub published: String,
    pub updated: String,
    pub pdf_url: String,
    pub abs_url: String,
    pub html_url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub doi: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub journal_ref: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub listing_section: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inspire_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inspire_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_types: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub citation_count: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub texkey: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author_details: Option<Vec<AuthorDetail>>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum PdfHighlightColor {
    Amber,
    Emerald,
    Sky,
    Rose,
}

impl PdfHighlightColor {
    pub fn label(self) -> &'static str {
        match self {
            Self::Amber => "Yellow",
            Self::Emerald => "Green",
            Self::Sky => "Blue",
            Self::Rose => "Pink",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PdfHighlightRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PdfHighlight {
    pub id: String,
    pub page: usize,
    pub color: PdfHighlightColor,
    pub kind: String,
    pub rects: Vec<PdfHighlightRect>,
    pub quote: String,
    pub note: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedPaper {
    #[serde(flatten)]
    pub paper: ArxivPaper,
    pub saved_at: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub notes: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub highlights: Option<Vec<PdfHighlight>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zotero_item_key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zotero_synced_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub full_text_cached: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub full_text_excerpt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pdf_cached: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pdf_size_bytes: Option<u64>,
}

impl SavedPaper {
    pub fn from_paper(paper: ArxivPaper) -> Self {
        Self {
            paper,
            saved_at: chrono::Utc::now().to_rfc3339(),
            tags: Vec::new(),
            notes: String::new(),
            highlights: None,
            zotero_item_key: None,
            zotero_synced_at: None,
            full_text_cached: None,
            full_text_excerpt: None,
            pdf_cached: None,
            pdf_size_bytes: None,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ArxivFeedScope {
    Search,
    New,
    Recent,
    Current,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ArxivBrowseSection {
    All,
    New,
    Cross,
    Replacement,
}

impl ArxivBrowseSection {
    pub fn slug(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::New => "new",
            Self::Cross => "cross",
            Self::Replacement => "replacement",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum ArxivSearchField {
    #[default]
    #[serde(rename = "all")]
    All,
    #[serde(rename = "ti")]
    Title,
    #[serde(rename = "au")]
    Author,
    #[serde(rename = "abs")]
    Abstract,
    #[serde(rename = "id")]
    Id,
}

impl ArxivSearchField {
    pub fn code(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Title => "ti",
            Self::Author => "au",
            Self::Abstract => "abs",
            Self::Id => "id",
        }
    }

    pub fn from_code(s: &str) -> Self {
        match s {
            "ti" => Self::Title,
            "au" => Self::Author,
            "abs" => Self::Abstract,
            "id" => Self::Id,
            _ => Self::All,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum ArxivSortBy {
    #[default]
    #[serde(rename = "submittedDate")]
    SubmittedDate,
    #[serde(rename = "lastUpdatedDate")]
    LastUpdatedDate,
    #[serde(rename = "relevance")]
    Relevance,
}

impl ArxivSortBy {
    pub fn code(self) -> &'static str {
        match self {
            Self::SubmittedDate => "submittedDate",
            Self::LastUpdatedDate => "lastUpdatedDate",
            Self::Relevance => "relevance",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum ArxivSortOrder {
    #[default]
    Descending,
    Ascending,
}

impl ArxivSortOrder {
    pub fn code(self) -> &'static str {
        match self {
            Self::Descending => "descending",
            Self::Ascending => "ascending",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ArxivSearchParams {
    pub query: String,
    pub field: ArxivSearchField,
    pub categories: Vec<String>,
    pub date_from: String,
    pub date_to: String,
    pub sort_by: ArxivSortBy,
    pub sort_order: ArxivSortOrder,
    pub start: usize,
    pub max_results: usize,
}

impl Default for ArxivSearchParams {
    fn default() -> Self {
        Self {
            query: String::new(),
            field: ArxivSearchField::All,
            categories: vec!["hep-th".to_string()],
            date_from: String::new(),
            date_to: String::new(),
            sort_by: ArxivSortBy::SubmittedDate,
            sort_order: ArxivSortOrder::Descending,
            start: 0,
            max_results: 15,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArxivBrowseMeta {
    pub mode: String,
    pub category: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mailing_label: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArxivSearchResult {
    pub papers: Vec<ArxivPaper>,
    pub total_results: usize,
    pub start_index: usize,
    pub items_per_page: usize,
    pub query_url: String,
    pub fetched_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub browse_meta: Option<ArxivBrowseMeta>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum InspireSearchField {
    #[default]
    All,
    Title,
    Author,
    Abstract,
    Eprint,
    Collaboration,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum InspireSortBy {
    #[default]
    #[serde(rename = "mostrecent")]
    MostRecent,
    #[serde(rename = "mostcited")]
    MostCited,
    #[serde(rename = "bestmatch")]
    BestMatch,
}

impl InspireSortBy {
    pub fn code(self) -> &'static str {
        match self {
            Self::MostRecent => "mostrecent",
            Self::MostCited => "mostcited",
            Self::BestMatch => "bestmatch",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct InspireLiteratureParams {
    pub query: String,
    pub field: InspireSearchField,
    pub document_type: String,
    pub subject: String,
    pub year_from: String,
    pub year_to: String,
    pub min_citations: u32,
    pub sort_by: InspireSortBy,
    pub size: usize,
}

impl Default for InspireLiteratureParams {
    fn default() -> Self {
        Self {
            query: String::new(),
            field: InspireSearchField::All,
            document_type: String::new(),
            subject: String::new(),
            year_from: String::new(),
            year_to: String::new(),
            min_citations: 0,
            sort_by: InspireSortBy::MostRecent,
            size: 15,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InspireLiteratureResult {
    pub papers: Vec<ArxivPaper>,
    pub total_results: usize,
    pub query_url: String,
    pub fetched_at: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum InspireJobStatus {
    #[default]
    Open,
    Closed,
    Pending,
    All,
}

impl InspireJobStatus {
    pub fn code(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Closed => "closed",
            Self::Pending => "pending",
            Self::All => "all",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct InspireJobsParams {
    pub query: String,
    pub status: InspireJobStatus,
    pub rank: String,
    pub region: String,
    pub category: String,
    pub size: usize,
}

impl Default for InspireJobsParams {
    fn default() -> Self {
        Self {
            query: String::new(),
            status: InspireJobStatus::Open,
            rank: String::new(),
            region: String::new(),
            category: String::new(),
            size: 15,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InspireJobContact {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InspireJob {
    pub id: String,
    pub position: String,
    pub institutions: Vec<String>,
    pub ranks: Vec<String>,
    pub regions: Vec<String>,
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deadline_date: Option<String>,
    pub categories: Vec<String>,
    pub description_text: String,
    pub urls: Vec<String>,
    pub contacts: Vec<InspireJobContact>,
    pub inspire_url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InspireJobsResult {
    pub jobs: Vec<InspireJob>,
    pub total_results: usize,
    pub query_url: String,
    pub fetched_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthorSamplePaper {
    pub id: String,
    pub title: String,
    pub published: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthorResolution {
    pub name: String,
    pub arxiv_url: String,
    pub arxiv_paper_count: usize,
    pub arxiv_sample_papers: Vec<AuthorSamplePaper>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inspire_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inspire_recid: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inspire_affiliation: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inspire_orcid: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub inspire_categories: Vec<String>,
    pub google_scholar_url: String,
    pub has_direct_page: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ZoteroConnectionMode {
    WebApi,
    LocalDesktop,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZoteroCollection {
    pub key: String,
    pub name: String,
    #[serde(default)]
    pub num_items: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ZoteroConfig {
    pub mode: ZoteroConnectionMode,
    pub user_id: String,
    pub api_key: String,
    pub default_collection_key: String,
    pub local_endpoint: String,
    pub auto_sync_on_save: bool,
}

impl Default for ZoteroConfig {
    fn default() -> Self {
        Self {
            mode: ZoteroConnectionMode::WebApi,
            user_id: String::new(),
            api_key: String::new(),
            default_collection_key: String::new(),
            local_endpoint: "http://127.0.0.1:23119".to_string(),
            auto_sync_on_save: false,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum McpTransportMode {
    LocalStdio,
    OnlineHttp,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum McpPermissionMode {
    ReadSave,
    ReadOnly,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct McpConfig {
    pub transport_mode: McpTransportMode,
    pub permission_mode: McpPermissionMode,
    pub port: u16,
    pub require_bearer_token: bool,
    pub bearer_token: String,
    pub allow_zotero_push_from_agent: bool,
    pub cache_full_text_on_agent_read: bool,
}

impl Default for McpConfig {
    fn default() -> Self {
        Self {
            transport_mode: McpTransportMode::LocalStdio,
            permission_mode: McpPermissionMode::ReadSave,
            port: 3847,
            require_bearer_token: false,
            bearer_token: format!("axl_{}", uuid::Uuid::new_v4().simple()),
            allow_zotero_push_from_agent: true,
            cache_full_text_on_agent_read: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpActivityEntry {
    pub id: String,
    pub timestamp: String,
    pub transport: String,
    pub method: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_name: Option<String>,
    pub status: String,
    pub summary: String,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CustomCloudProvider {
    Webdav,
    CustomHttp,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CustomCloudConfig {
    pub provider: CustomCloudProvider,
    pub endpoint_url: String,
    pub remote_path: String,
    pub username: String,
    pub password_or_token: String,
    pub include_cached_pdfs: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_synced_at: Option<String>,
}

impl Default for CustomCloudConfig {
    fn default() -> Self {
        Self {
            provider: CustomCloudProvider::Webdav,
            endpoint_url: String::new(),
            remote_path: "/arXivLab".to_string(),
            username: String::new(),
            password_or_token: String::new(),
            include_cached_pdfs: false,
            last_synced_at: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct GoogleDriveConfig {
    pub client_id: String,
    pub client_secret: String,
    pub access_token: String,
    pub refresh_token: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_email: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_synced_at: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DnsPreset {
    System,
    Cloudflare,
    Google,
    Quad9,
    Opendns,
    Custom,
}

impl DnsPreset {
    pub fn servers(self) -> &'static [&'static str] {
        match self {
            Self::System => &[],
            Self::Cloudflare => &["1.1.1.1", "1.0.0.1"],
            Self::Google => &["8.8.8.8", "8.8.4.4"],
            Self::Quad9 => &["9.9.9.9", "149.112.112.112"],
            Self::Opendns => &["208.67.222.222", "208.67.220.220"],
            Self::Custom => &[],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NetworkConfig {
    pub dns_preset: DnsPreset,
    pub custom_dns_servers: Vec<String>,
    pub use_custom_dns_for_arxiv: bool,
    pub use_custom_dns_for_zotero: bool,
}

impl Default for NetworkConfig {
    fn default() -> Self {
        Self {
            dns_preset: DnsPreset::System,
            custom_dns_servers: Vec::new(),
            use_custom_dns_for_arxiv: true,
            use_custom_dns_for_zotero: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct AppConfig {
    pub zotero: ZoteroConfig,
    pub mcp: McpConfig,
    pub cloud: CustomCloudConfig,
    pub google_drive: GoogleDriveConfig,
    pub network: NetworkConfig,
}
