use std::fs;
use std::path::PathBuf;

use directories::ProjectDirs;

use crate::citations::{merge_highlights, sort_highlights_by_reading_order};
use crate::models::{AppConfig, ArxivPaper, McpActivityEntry, PdfHighlight, SavedPaper};

#[derive(Clone, Debug)]
pub struct StoragePaths {
    pub data_dir: PathBuf,
    pub pdfs_dir: PathBuf,
    pub library_file: PathBuf,
    pub config_file: PathBuf,
    pub activity_file: PathBuf,
}

impl StoragePaths {
    pub fn from_dir(base: PathBuf) -> Self {
        let pdfs_dir = base.join("pdfs");
        let library_file = base.join("library.json");
        let config_file = base.join("config.json");
        let activity_file = base.join("mcp-activity.json");
        let _ = fs::create_dir_all(&base);
        let _ = fs::create_dir_all(&pdfs_dir);
        Self {
            data_dir: base,
            pdfs_dir,
            library_file,
            config_file,
            activity_file,
        }
    }

    pub fn discover() -> Self {
        let base = if let Ok(env_dir) = std::env::var("ARXIVLAB_DATA_DIR") {
            PathBuf::from(env_dir)
        } else if let Some(proj) = ProjectDirs::from("io", "arxivlab", "arXivLab") {
            proj.data_local_dir().to_path_buf()
        } else {
            PathBuf::from(".arxivlab-data")
        };
        Self::from_dir(base)
    }
}

pub fn safe_pdf_filename(paper_id: &str) -> String {
    let clean: String = paper_id
        .trim()
        .trim_start_matches("arXiv:")
        .trim_start_matches("arxiv:")
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();
    format!("{clean}.pdf")
}

fn default_seed_papers() -> Vec<SavedPaper> {
    vec![
        SavedPaper {
            paper: ArxivPaper {
                id: "hep-th/9711200".into(),
                versioned_id: "hep-th/9711200v3".into(),
                title: "The Large N Limit of Superconformal Field Theories and Supergravity".into(),
                authors: vec!["Juan Martin Maldacena".into()],
                abstract_text: "We show that the large N limit of certain conformal field theories in various dimensions include in their Hilbert space a sector describing supergravity on the product of Anti-de Sitter spacetimes, spheres and other compact manifolds.".into(),
                primary_category: "hep-th".into(),
                categories: vec!["hep-th".into()],
                published: "1997-11-27T00:00:00Z".into(),
                updated: "1998-01-22T00:00:00Z".into(),
                pdf_url: "https://arxiv.org/pdf/hep-th/9711200v3".into(),
                abs_url: "https://arxiv.org/abs/hep-th/9711200v3".into(),
                html_url: "https://arxiv.org/html/hep-th/9711200v3".into(),
                doi: Some("10.4310/ATMP.1998.v2.n2.a1".into()),
                journal_ref: Some("Adv.Theor.Math.Phys.2:231-252,1998".into()),
                comment: None,
                listing_section: None,
                source: Some("arxiv".into()),
                inspire_id: Some("451647".into()),
                inspire_url: Some("https://inspirehep.net/literature/451647".into()),
                document_types: Some(vec!["article".into()]),
                citation_count: None,
                texkey: Some("Maldacena:1997re".into()),
                author_details: None,
            },
            saved_at: "2026-11-10T09:00:00Z".into(),
            tags: vec!["AdS/CFT".into(), "holography".into()],
            notes: "Foundational AdS/CFT correspondence paper.".into(),
            highlights: None,
            zotero_item_key: None,
            zotero_synced_at: None,
            full_text_cached: None,
            full_text_excerpt: None,
            pdf_cached: None,
            pdf_size_bytes: None,
        },
        SavedPaper {
            paper: ArxivPaper {
                id: "1706.03762".into(),
                versioned_id: "1706.03762v7".into(),
                title: "Attention Is All You Need".into(),
                authors: vec![
                    "Ashish Vaswani".into(),
                    "Noam Shazeer".into(),
                    "Niki Parmar".into(),
                    "Jakob Uszkoreit".into(),
                    "Llion Jones".into(),
                    "Aidan N. Gomez".into(),
                    "Lukasz Kaiser".into(),
                    "Illia Polosukhin".into(),
                ],
                abstract_text: "The dominant sequence transduction models are based on complex recurrent or convolutional neural networks that include an encoder and a decoder configuration. We propose a new simple network architecture, the Transformer, based solely on attention mechanisms, dispensing with recurrence and convolutions entirely.".into(),
                primary_category: "cs.CL".into(),
                categories: vec!["cs.CL".into(), "cs.LG".into()],
                published: "2017-06-12T17:57:34Z".into(),
                updated: "2023-08-02T00:41:18Z".into(),
                pdf_url: "https://arxiv.org/pdf/1706.03762v7".into(),
                abs_url: "https://arxiv.org/abs/1706.03762v7".into(),
                html_url: "https://arxiv.org/html/1706.03762v7".into(),
                doi: None,
                journal_ref: None,
                comment: None,
                listing_section: None,
                source: Some("arxiv".into()),
                inspire_id: None,
                inspire_url: None,
                document_types: None,
                citation_count: None,
                texkey: None,
                author_details: None,
            },
            saved_at: "2026-11-12T10:00:00Z".into(),
            tags: vec!["transformers".into(), "architecture".into()],
            notes: "Multi-head self-attention reference.".into(),
            highlights: None,
            zotero_item_key: None,
            zotero_synced_at: None,
            full_text_cached: None,
            full_text_excerpt: None,
            pdf_cached: None,
            pdf_size_bytes: None,
        },
    ]
}

pub fn read_library(paths: &StoragePaths) -> Vec<SavedPaper> {
    if !paths.library_file.exists() {
        let seed = default_seed_papers();
        let _ = write_library(paths, &seed);
        return seed;
    }
    let Ok(raw) = fs::read_to_string(&paths.library_file) else {
        return Vec::new();
    };
    serde_json::from_str::<Vec<SavedPaper>>(&raw).unwrap_or_default()
}

pub fn write_library(paths: &StoragePaths, papers: &[SavedPaper]) -> Result<(), String> {
    let json = serde_json::to_string_pretty(papers).map_err(|e| e.to_string())?;
    fs::write(&paths.library_file, json).map_err(|e| e.to_string())
}

pub fn upsert_saved_paper(
    paths: &StoragePaths,
    incoming: SavedPaper,
) -> Result<Vec<SavedPaper>, String> {
    let mut list = read_library(paths);
    if let Some(idx) = list.iter().position(|p| p.paper.id == incoming.paper.id) {
        let existing = &list[idx];
        let mut updated = incoming;
        if updated.tags.is_empty() {
            updated.tags = existing.tags.clone();
        }
        if updated.notes.is_empty() {
            updated.notes = existing.notes.clone();
        }
        // Only merge highlights if incoming provided None (saving paper metadata);
        // if incoming explicitly passed Some(vec), respect edits/deletions.
        if updated.highlights.is_none() {
            updated.highlights = existing.highlights.clone();
        } else if let Some(ref mut hl) = updated.highlights {
            sort_highlights_by_reading_order(hl);
        }
        if updated.zotero_item_key.is_none() {
            updated.zotero_item_key = existing.zotero_item_key.clone();
            updated.zotero_synced_at = existing.zotero_synced_at.clone();
        }
        if updated.pdf_cached.is_none() {
            updated.pdf_cached = existing.pdf_cached;
            updated.pdf_size_bytes = existing.pdf_size_bytes;
        }
        if updated.full_text_excerpt.is_none() {
            updated.full_text_cached = existing.full_text_cached;
            updated.full_text_excerpt = existing.full_text_excerpt.clone();
        }
        list[idx] = updated;
    } else {
        list.insert(0, incoming);
    }
    write_library(paths, &list)?;
    Ok(list)
}

pub fn update_paper_annotations(
    paths: &StoragePaths,
    id: &str,
    tags: Option<Vec<String>>,
    notes: Option<String>,
    highlights: Option<Vec<PdfHighlight>>,
) -> Result<Vec<SavedPaper>, String> {
    let mut list = read_library(paths);
    let Some(item) = list.iter_mut().find(|p| p.paper.id == id) else {
        return Err(format!("Saved paper '{id}' not found."));
    };
    if let Some(t) = tags {
        item.tags = t;
    }
    if let Some(n) = notes {
        item.notes = n;
    }
    if let Some(mut hl) = highlights {
        sort_highlights_by_reading_order(&mut hl);
        item.highlights = Some(hl);
    }
    write_library(paths, &list)?;
    Ok(list)
}

pub fn merge_library_papers(
    paths: &StoragePaths,
    incoming: Vec<SavedPaper>,
) -> Result<(Vec<SavedPaper>, usize), String> {
    let mut current = read_library(paths);
    let mut added_count = 0usize;
    for item in incoming {
        if let Some(idx) = current.iter().position(|p| p.paper.id == item.paper.id) {
            let ex = &mut current[idx];
            for tag in item.tags {
                if !tag.is_empty() && !ex.tags.iter().any(|t| t == &tag) {
                    ex.tags.push(tag);
                }
            }
            if ex.notes.trim().is_empty() && !item.notes.trim().is_empty() {
                ex.notes = item.notes;
            }
            let merged_hl = merge_highlights(ex.highlights.as_deref(), item.highlights.as_deref());
            if !merged_hl.is_empty() {
                ex.highlights = Some(merged_hl);
            }
        } else {
            current.push(item);
            added_count += 1;
        }
    }
    write_library(paths, &current)?;
    Ok((current, added_count))
}

pub fn delete_saved_paper(paths: &StoragePaths, id: &str) -> Result<Vec<SavedPaper>, String> {
    let mut list = read_library(paths);
    list.retain(|p| p.paper.id != id);
    write_library(paths, &list)?;
    Ok(list)
}

pub fn read_config(paths: &StoragePaths) -> AppConfig {
    if !paths.config_file.exists() {
        let cfg = AppConfig::default();
        let _ = write_config(paths, &cfg);
        return cfg;
    }
    let Ok(raw) = fs::read_to_string(&paths.config_file) else {
        return AppConfig::default();
    };
    serde_json::from_str::<AppConfig>(&raw).unwrap_or_default()
}

pub fn write_config(paths: &StoragePaths, cfg: &AppConfig) -> Result<(), String> {
    let json = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    fs::write(&paths.config_file, json).map_err(|e| e.to_string())
}

pub fn read_mcp_activity(paths: &StoragePaths) -> Vec<McpActivityEntry> {
    let Ok(raw) = fs::read_to_string(&paths.activity_file) else {
        return Vec::new();
    };
    serde_json::from_str::<Vec<McpActivityEntry>>(&raw).unwrap_or_default()
}

pub fn append_mcp_activity(paths: &StoragePaths, entry: McpActivityEntry) {
    let mut list = read_mcp_activity(paths);
    list.insert(0, entry);
    list.truncate(120);
    if let Ok(json) = serde_json::to_string_pretty(&list) {
        let _ = fs::write(&paths.activity_file, json);
    }
}

pub fn write_cached_pdf(
    paths: &StoragePaths,
    paper_id: &str,
    bytes: &[u8],
) -> Result<PathBuf, String> {
    let path = paths.pdfs_dir.join(safe_pdf_filename(paper_id));
    fs::write(&path, bytes).map_err(|e| e.to_string())?;
    Ok(path)
}

pub fn read_cached_pdf(paths: &StoragePaths, paper_id: &str) -> Option<Vec<u8>> {
    let path = paths.pdfs_dir.join(safe_pdf_filename(paper_id));
    fs::read(path).ok()
}

pub fn cached_pdf_stats(paths: &StoragePaths) -> (usize, u64) {
    let mut count = 0usize;
    let mut bytes = 0u64;
    if let Ok(entries) = fs::read_dir(&paths.pdfs_dir) {
        for entry in entries.flatten() {
            if let Ok(meta) = entry.metadata() {
                if meta.is_file() {
                    count += 1;
                    bytes += meta.len();
                }
            }
        }
    }
    (count, bytes)
}
