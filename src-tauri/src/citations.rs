use serde_json::json;

use crate::models::{ArxivPaper, PdfHighlight};

fn escape_bibtex_value(value: &str) -> String {
    value
        .replace('{', "\\{")
        .replace('}', "\\}")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn build_bibtex_key(paper: &ArxivPaper) -> String {
    if let Some(texkey) = &paper.texkey {
        let cleaned: String = texkey
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == ':' || *c == '_' || *c == '-')
            .collect();
        if !cleaned.is_empty() {
            return cleaned;
        }
    }
    let first_author = paper.authors.first().map(|s| s.as_str()).unwrap_or("unknown");
    let last_name: String = first_author
        .split_whitespace()
        .last()
        .unwrap_or("arxiv")
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect::<String>()
        .to_lowercase();
    let year = paper.published.get(0..4).unwrap_or("0000");
    let clean_id: String = paper
        .id
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect();
    let prefix = if last_name.is_empty() {
        "arxiv"
    } else {
        last_name.as_str()
    };
    format!("{prefix}{year}_{clean_id}")
}

pub fn paper_to_bibtex(paper: &ArxivPaper) -> String {
    let key = build_bibtex_key(paper);
    let year = paper.published.get(0..4).unwrap_or("2026");
    let month = paper.published.get(5..7).unwrap_or("");
    let authors = paper.authors.join(" and ");
    let is_inspire_only = paper.id.starts_with("inspire:");
    let doc_types = paper.document_types.as_deref().unwrap_or(&[]);
    let entry_type = if doc_types.iter().any(|d| d == "thesis") {
        "phdthesis"
    } else if doc_types.iter().any(|d| d == "book") {
        "book"
    } else {
        "article"
    };

    let mut lines = vec![
        format!("@{entry_type}{{{key},"),
        format!("  title = {{{}}},", escape_bibtex_value(&paper.title)),
        format!("  author = {{{}}},", escape_bibtex_value(&authors)),
        format!("  year = {{{year}}},"),
    ];
    if month.len() == 2 && month.chars().all(|c| c.is_ascii_digit()) {
        lines.push(format!("  month = {{{month}}},"));
    }
    if !is_inspire_only {
        lines.push(format!("  eprint = {{{}}},", paper.id));
        lines.push("  archivePrefix = {arXiv},".to_string());
        lines.push(format!("  primaryClass = {{{}}},", paper.primary_category));
    }
    lines.push(format!("  url = {{{}}},", paper.abs_url));
    if let Some(doi) = &paper.doi {
        if !doi.is_empty() {
            lines.push(format!("  doi = {{{doi}}},"));
        }
    }
    if let Some(jref) = &paper.journal_ref {
        if !jref.is_empty() {
            lines.push(format!("  journal = {{{}}},", escape_bibtex_value(jref)));
        }
    } else if !is_inspire_only {
        lines.push(format!("  journal = {{arXiv preprint arXiv:{}}},", paper.id));
    }
    if !paper.abstract_text.is_empty() {
        lines.push(format!(
            "  abstract = {{{}}}",
            escape_bibtex_value(&paper.abstract_text)
        ));
    }
    lines.push("}".to_string());
    lines.join("\n")
}

pub fn papers_to_bibtex_collection(papers: &[ArxivPaper]) -> String {
    papers
        .iter()
        .map(paper_to_bibtex)
        .collect::<Vec<_>>()
        .join("\n\n")
}

pub fn paper_to_ris(paper: &ArxivPaper) -> String {
    let year = paper.published.get(0..4).unwrap_or("");
    let date_compact = paper.published.get(0..10).unwrap_or("").replace('-', "/");
    let is_inspire_only = paper.id.starts_with("inspire:");
    let is_thesis = paper
        .document_types
        .as_deref()
        .unwrap_or(&[])
        .iter()
        .any(|d| d == "thesis");

    let mut lines = vec![if is_thesis {
        "TY  - THES".to_string()
    } else {
        "TY  - ELEC".to_string()
    }];
    lines.push(format!("TI  - {}", paper.title));
    for author in &paper.authors {
        lines.push(format!("AU  - {author}"));
    }
    if !year.is_empty() {
        lines.push(format!("PY  - {year}"));
    }
    if !date_compact.is_empty() {
        lines.push(format!("DA  - {date_compact}"));
    }
    lines.push(format!("AB  - {}", paper.abstract_text));
    lines.push(format!("UR  - {}", paper.abs_url));
    lines.push(format!("L1  - {}", paper.pdf_url));
    lines.push(format!(
        "DB  - {}",
        if is_inspire_only {
            "INSPIRE-HEP"
        } else {
            "arXiv"
        }
    ));
    lines.push(format!(
        "AN  - {}",
        if is_inspire_only {
            paper.id.clone()
        } else {
            format!("arXiv:{}", paper.id)
        }
    ));
    for cat in &paper.categories {
        lines.push(format!("KW  - {cat}"));
    }
    if let Some(doi) = &paper.doi {
        if !doi.is_empty() {
            lines.push(format!("DO  - {doi}"));
        }
    }
    if let Some(jref) = &paper.journal_ref {
        if !jref.is_empty() {
            lines.push(format!("JO  - {jref}"));
        }
    }
    lines.push("ER  - ".to_string());
    lines.join("\n")
}

pub fn papers_to_ris_collection(papers: &[ArxivPaper]) -> String {
    papers
        .iter()
        .map(paper_to_ris)
        .collect::<Vec<_>>()
        .join("\n\n")
}

fn split_author_name(full_name: &str) -> (String, String) {
    let parts: Vec<&str> = full_name.split_whitespace().collect();
    match parts.as_slice() {
        [] => (String::new(), "Unknown".to_string()),
        [single] => (String::new(), (*single).to_string()),
        [rest @ .., last] => (rest.join(" "), (*last).to_string()),
    }
}

pub fn paper_to_zotero_item(
    paper: &ArxivPaper,
    saved_tags: &[String],
    collection_keys: &[String],
    extra_tags: &[String],
) -> serde_json::Value {
    let mut tag_set: Vec<String> = Vec::new();
    for t in paper
        .categories
        .iter()
        .chain(saved_tags.iter())
        .chain(extra_tags.iter())
    {
        if !t.is_empty() && !tag_set.iter().any(|x| x == t) {
            tag_set.push(t.clone());
        }
    }
    let tags: Vec<serde_json::Value> = tag_set.into_iter().map(|tag| json!({ "tag": tag })).collect();

    let is_inspire_only = paper.id.starts_with("inspire:");
    let doc_types = paper.document_types.as_deref().unwrap_or(&[]);
    let item_type = if doc_types.iter().any(|d| d == "thesis") {
        "thesis"
    } else if doc_types.iter().any(|d| d == "book") {
        "book"
    } else {
        "preprint"
    };

    let creators: Vec<serde_json::Value> = paper
        .authors
        .iter()
        .map(|name| {
            let (first, last) = split_author_name(name);
            json!({
                "creatorType": "author",
                "firstName": first,
                "lastName": last,
            })
        })
        .collect();

    let mut extra_lines = vec![
        if is_inspire_only {
            format!(
                "INSPIRE: {}",
                paper.inspire_id.as_deref().unwrap_or(&paper.id)
            )
        } else {
            format!("arXiv: {}", paper.id)
        },
        format!("Primary Category: {}", paper.primary_category),
    ];
    if let Some(jref) = &paper.journal_ref {
        if !jref.is_empty() {
            extra_lines.push(format!("Journal Ref: {jref}"));
        }
    }
    extra_lines.push(format!("PDF: {}", paper.pdf_url));

    json!({
        "itemType": item_type,
        "title": paper.title,
        "creators": creators,
        "abstractNote": paper.abstract_text,
        "genre": doc_types.first().map(|s| s.as_str()).unwrap_or("arXiv Preprint"),
        "repository": if is_inspire_only { "INSPIRE-HEP" } else { "arXiv" },
        "archiveID": if is_inspire_only { paper.id.clone() } else { format!("arXiv:{}", paper.id) },
        "date": paper.published.get(0..10).unwrap_or(""),
        "url": paper.abs_url,
        "DOI": paper.doi.as_deref().unwrap_or(""),
        "extra": extra_lines.join("\n"),
        "tags": tags,
        "collections": collection_keys,
    })
}

pub fn sort_highlights_by_reading_order(list: &mut [PdfHighlight]) {
    list.sort_by(|a, b| {
        a.page.cmp(&b.page).then_with(|| {
            let ay = a.rects.first().map(|r| r.y).unwrap_or(0.0);
            let by = b.rects.first().map(|r| r.y).unwrap_or(0.0);
            if (ay - by).abs() > 0.004 {
                ay.partial_cmp(&by).unwrap_or(std::cmp::Ordering::Equal)
            } else {
                let ax = a.rects.first().map(|r| r.x).unwrap_or(0.0);
                let bx = b.rects.first().map(|r| r.x).unwrap_or(0.0);
                ax.partial_cmp(&bx).unwrap_or(std::cmp::Ordering::Equal)
            }
        })
    });
}

pub fn merge_highlights(
    existing: Option<&[PdfHighlight]>,
    incoming: Option<&[PdfHighlight]>,
) -> Vec<PdfHighlight> {
    let mut out: Vec<PdfHighlight> = Vec::new();
    for h in existing.unwrap_or(&[]).iter().chain(incoming.unwrap_or(&[]).iter()) {
        if !h.id.is_empty() && !out.iter().any(|x| x.id == h.id) {
            out.push(h.clone());
        }
    }
    sort_highlights_by_reading_order(&mut out);
    out
}

pub fn format_highlights_markdown(paper: &ArxivPaper, highlights: &[PdfHighlight]) -> String {
    let mut sorted = highlights.to_vec();
    sort_highlights_by_reading_order(&mut sorted);
    let mut lines = vec![
        format!("# {}", paper.title),
        format!("ID: {} | Authors: {}", paper.id, paper.authors.join(", ")),
        String::new(),
    ];
    for h in sorted {
        let region_suffix = if h.kind == "area" { " region" } else { "" };
        lines.push(format!(
            "## Page {} ({}{})",
            h.page,
            h.color.label(),
            region_suffix
        ));
        if !h.quote.trim().is_empty() {
            let clean_quote = h.quote.split_whitespace().collect::<Vec<_>>().join(" ");
            lines.push(format!("> {clean_quote}"));
        }
        if !h.note.trim().is_empty() {
            lines.push(format!("Note: {}", h.note.trim()));
        }
        lines.push(String::new());
    }
    format!("{}\n", lines.join("\n").trim())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{PdfHighlightColor, PdfHighlightRect};

    fn sample_paper() -> ArxivPaper {
        ArxivPaper {
            id: "hep-th/9711200".to_string(),
            versioned_id: "hep-th/9711200v3".to_string(),
            title: "The Large N Limit of Superconformal Field Theories".to_string(),
            authors: vec!["Juan Martin Maldacena".to_string()],
            abstract_text: "We show that the large N limit...".to_string(),
            primary_category: "hep-th".to_string(),
            categories: vec!["hep-th".to_string()],
            published: "1997-11-27T00:00:00Z".to_string(),
            updated: "1998-01-22T00:00:00Z".to_string(),
            pdf_url: "https://arxiv.org/pdf/hep-th/9711200".to_string(),
            abs_url: "https://arxiv.org/abs/hep-th/9711200".to_string(),
            html_url: "https://arxiv.org/html/hep-th/9711200v3".to_string(),
            doi: None,
            journal_ref: None,
            comment: None,
            listing_section: None,
            source: None,
            inspire_id: None,
            inspire_url: None,
            document_types: None,
            citation_count: None,
            texkey: None,
            author_details: None,
        }
    }

    #[test]
    fn generates_clean_bibtex_and_ris() {
        let p = sample_paper();
        let bib = paper_to_bibtex(&p);
        assert!(bib.contains("@article{maldacena1997_hepth9711200,"));
        assert!(bib.contains("eprint = {hep-th/9711200},"));
        let ris = paper_to_ris(&p);
        assert!(ris.contains("AU  - Juan Martin Maldacena"));
        assert!(ris.contains("AN  - arXiv:hep-th/9711200"));
    }

    #[test]
    fn formats_highlights_markdown_in_reading_order() {
        let p = sample_paper();
        let h2 = PdfHighlight {
            id: "2".into(),
            page: 3,
            color: PdfHighlightColor::Sky,
            kind: "area".into(),
            rects: vec![PdfHighlightRect {
                x: 0.1,
                y: 0.2,
                width: 0.4,
                height: 0.1,
            }],
            quote: "Second quote".into(),
            note: "Check eq (4)".into(),
            created_at: "2026-01-01T00:00:00Z".into(),
        };
        let h1 = PdfHighlight {
            id: "1".into(),
            page: 1,
            color: PdfHighlightColor::Amber,
            kind: "text".into(),
            rects: vec![PdfHighlightRect {
                x: 0.1,
                y: 0.1,
                width: 0.5,
                height: 0.05,
            }],
            quote: "First quote".into(),
            note: "".into(),
            created_at: "2026-01-01T00:00:00Z".into(),
        };
        let md = format_highlights_markdown(&p, &[h2, h1]);
        let idx1 = md.find("First quote").unwrap();
        let idx2 = md.find("Second quote").unwrap();
        assert!(idx1 < idx2);
    }
}
