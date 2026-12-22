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
    pub listing_section: Option<String>, // "new" | "cross" | "replacement"
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>, // "arxiv" | "inspirehep"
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

    pub fn slug(self) -> &'static str {
        match self {
            Self::Amber => "amber",
            Self::Emerald => "emerald",
            Self::Sky => "sky",
            Self::Rose => "rose",
        }
    }

    pub fn all() -> [Self; 4] {
        [Self::Amber, Self::Emerald, Self::Sky, Self::Rose]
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
    pub page: usize, // 1-indexed
    pub color: PdfHighlightColor,
    pub kind: String, // "text" | "area"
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArxivFeedScope {
    Search,
    New,
    Recent,
    Current,
}

impl ArxivFeedScope {
    pub fn label(self) -> &'static str {
        match self {
            Self::Search => "Search",
            Self::New => "New",
            Self::Recent => "Recent",
            Self::Current => "Current Month",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArxivBrowseSection {
    All,
    New,
    Cross,
    Replacement,
}

impl ArxivBrowseSection {
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::New => "New",
            Self::Cross => "Cross-listed",
            Self::Replacement => "Replacements",
        }
    }

    pub fn slug(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::New => "new",
            Self::Cross => "cross",
            Self::Replacement => "replacement",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArxivSearchField {
    All,
    Title,
    Author,
    Abstract,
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

    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All fields",
            Self::Title => "Title (ti)",
            Self::Author => "Author (au)",
            Self::Abstract => "Abstract (abs)",
            Self::Id => "arXiv ID",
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArxivSortBy {
    SubmittedDate,
    LastUpdatedDate,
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

    pub fn label(self) -> &'static str {
        match self {
            Self::SubmittedDate => "Submitted Date",
            Self::LastUpdatedDate => "Last Updated",
            Self::Relevance => "Relevance",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArxivSortOrder {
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

    pub fn label(self) -> &'static str {
        match self {
            Self::Descending => "Newest first",
            Self::Ascending => "Oldest first",
        }
    }
}

#[derive(Debug, Clone)]
pub struct ArxivSearchParams {
    pub query: String,
    pub field: ArxivSearchField,
    pub categories: Vec<String>,
    pub date_from: String,
    pub date_to: String,
    pub sort_by: ArxivSortBy,
    pub sort_order: ArxivSortOrder,
    pub start: usize,
    pub max_results: usize, // 0 means 250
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

#[derive(Debug, Clone)]
pub struct ArxivBrowseMeta {
    pub mode: String,
    pub category: String,
    pub mailing_label: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ArxivSearchResult {
    pub papers: Vec<ArxivPaper>,
    pub total_results: usize,
    pub start_index: usize,
    pub items_per_page: usize,
    pub query_url: String,
    pub fetched_at: String,
    pub browse_meta: Option<ArxivBrowseMeta>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InspireSearchField {
    All,
    Title,
    Author,
    Abstract,
    Eprint,
    Collaboration,
}

impl InspireSearchField {
    pub fn code(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Title => "title",
            Self::Author => "author",
            Self::Abstract => "abstract",
            Self::Eprint => "eprint",
            Self::Collaboration => "collaboration",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All fields",
            Self::Title => "Title",
            Self::Author => "Author",
            Self::Abstract => "Abstract",
            Self::Eprint => "eprint / arXiv ID",
            Self::Collaboration => "Collaboration",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InspireSortBy {
    MostRecent,
    MostCited,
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

    pub fn label(self) -> &'static str {
        match self {
            Self::MostRecent => "Most Recent",
            Self::MostCited => "Most Cited",
            Self::BestMatch => "Best Match",
        }
    }
}

#[derive(Debug, Clone)]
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

#[derive(Debug, Clone)]
pub struct InspireLiteratureResult {
    pub papers: Vec<ArxivPaper>,
    pub total_results: usize,
    pub query_url: String,
    pub fetched_at: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InspireJobStatus {
    Open,
    Closed,
    All,
}

impl InspireJobStatus {
    pub fn code(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Closed => "closed",
            Self::All => "all",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Open => "Open",
            Self::Closed => "Closed",
            Self::All => "All",
        }
    }
}

#[derive(Debug, Clone)]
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

#[derive(Debug, Clone)]
pub struct InspireJob {
    pub id: String,
    pub position: String,
    pub institutions: Vec<String>,
    pub ranks: Vec<String>,
    pub regions: Vec<String>,
    pub status: String,
    pub deadline_date: Option<String>,
    pub categories: Vec<String>,
    pub description_text: String,
    pub urls: Vec<String>,
    pub contacts: Vec<(Option<String>, Option<String>)>,
    pub inspire_url: String,
    pub updated: Option<String>,
}

#[derive(Debug, Clone)]
pub struct InspireJobsResult {
    pub jobs: Vec<InspireJob>,
    pub total_results: usize,
    pub query_url: String,
    pub fetched_at: String,
}

#[derive(Debug, Clone)]
pub struct AuthorSamplePaper {
    pub id: String,
    pub title: String,
    pub published: String,
}

#[derive(Debug, Clone)]
pub struct AuthorResolution {
    pub name: String,
    pub arxiv_url: String,
    pub arxiv_paper_count: usize,
    pub arxiv_sample_papers: Vec<AuthorSamplePaper>,
    pub inspire_url: Option<String>,
    pub inspire_recid: Option<String>,
    pub inspire_affiliation: Option<String>,
    pub inspire_orcid: Option<String>,
    pub inspire_categories: Vec<String>,
    pub google_scholar_url: String,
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
#[serde(rename_all = "camelCase")]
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
#[serde(rename_all = "camelCase")]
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
            port: 3344,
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
    pub transport: String, // "http" | "sse" | "stdio" | "sandbox"
    pub method: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_name: Option<String>,
    pub status: String, // "ok" | "denied" | "error"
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
#[serde(rename_all = "camelCase")]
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
#[serde(rename_all = "camelCase")]
pub struct GoogleDriveConfig {
    pub client_id: String,
    #[serde(default)]
    pub client_secret: String,
    #[serde(default)]
    pub access_token: String,
    #[serde(default)]
    pub refresh_token: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_email: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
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
    pub fn all() -> [Self; 6] {
        [
            Self::System,
            Self::Cloudflare,
            Self::Google,
            Self::Quad9,
            Self::Opendns,
            Self::Custom,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::System => "System Default",
            Self::Cloudflare => "Cloudflare (1.1.1.1)",
            Self::Google => "Google Public DNS (8.8.8.8)",
            Self::Quad9 => "Quad9 (9.9.9.9)",
            Self::Opendns => "OpenDNS (208.67.222.222)",
            Self::Custom => "Custom DNS Servers",
        }
    }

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

    pub fn description(self) -> &'static str {
        match self {
            Self::System => "Use the operating system resolver (/etc/resolv.conf on Linux).",
            Self::Cloudflare => "Fast privacy-focused public DNS.",
            Self::Google => "Global anycast DNS resolver.",
            Self::Quad9 => "Security-filtering non-profit DNS.",
            Self::Opendns => "Cisco OpenDNS public resolver.",
            Self::Custom => "Specify one or more IPv4/IPv6 nameservers.",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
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
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    pub zotero: ZoteroConfig,
    pub mcp: McpConfig,
    pub cloud: CustomCloudConfig,
    pub google_drive: GoogleDriveConfig,
    pub network: NetworkConfig,
}

pub struct ArxivCategoryOption {
    pub code: &'static str,
    pub label: &'static str,
    pub group: &'static str,
}

pub const ARXIV_CATEGORIES: &[ArxivCategoryOption] = &[
    ArxivCategoryOption { code: "hep-th", label: "High Energy Physics - Theory", group: "Physics" },
    ArxivCategoryOption { code: "hep-ph", label: "High Energy Physics - Phenomenology", group: "Physics" },
    ArxivCategoryOption { code: "hep-lat", label: "High Energy Physics - Lattice", group: "Physics" },
    ArxivCategoryOption { code: "hep-ex", label: "High Energy Physics - Experiment", group: "Physics" },
    ArxivCategoryOption { code: "gr-qc", label: "General Relativity & Quantum Cosmology", group: "Physics" },
    ArxivCategoryOption { code: "quant-ph", label: "Quantum Physics", group: "Physics" },
    ArxivCategoryOption { code: "math-ph", label: "Mathematical Physics", group: "Physics" },
    ArxivCategoryOption { code: "astro-ph", label: "Astrophysics", group: "Physics" },
    ArxivCategoryOption { code: "cond-mat", label: "Condensed Matter", group: "Physics" },
    ArxivCategoryOption { code: "nucl-th", label: "Nuclear Theory", group: "Physics" },
    ArxivCategoryOption { code: "physics.comp-ph", label: "Computational Physics", group: "Physics" },
    ArxivCategoryOption { code: "cs.AI", label: "Artificial Intelligence", group: "Computer Science" },
    ArxivCategoryOption { code: "cs.LG", label: "Machine Learning", group: "Computer Science" },
    ArxivCategoryOption { code: "cs.CL", label: "Computation & Language", group: "Computer Science" },
    ArxivCategoryOption { code: "cs.CV", label: "Computer Vision", group: "Computer Science" },
    ArxivCategoryOption { code: "cs.CR", label: "Cryptography & Security", group: "Computer Science" },
    ArxivCategoryOption { code: "cs.DC", label: "Distributed Computing", group: "Computer Science" },
    ArxivCategoryOption { code: "cs.OS", label: "Operating Systems", group: "Computer Science" },
    ArxivCategoryOption { code: "math.AG", label: "Algebraic Geometry", group: "Mathematics" },
    ArxivCategoryOption { code: "math.DG", label: "Differential Geometry", group: "Mathematics" },
    ArxivCategoryOption { code: "math.QA", label: "Quantum Algebra", group: "Mathematics" },
    ArxivCategoryOption { code: "math.OC", label: "Optimization & Control", group: "Mathematics" },
    ArxivCategoryOption { code: "stat.ML", label: "Machine Learning (Statistics)", group: "Statistics" },
    ArxivCategoryOption { code: "q-bio.BM", label: "Biomolecules", group: "Quantitative Biology" },
    ArxivCategoryOption { code: "q-bio.NC", label: "Neurons & Cognition", group: "Quantitative Biology" },
    ArxivCategoryOption { code: "q-fin.CP", label: "Computational Finance", group: "Quantitative Finance" },
];
