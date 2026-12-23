use std::collections::HashMap;

use scraper::{Html, Selector};
use url::Url;

use crate::models::{
    ArxivBrowseMeta, ArxivBrowseSection, ArxivFeedScope, ArxivPaper, ArxivSearchField,
    ArxivSearchParams, ArxivSearchResult, NetworkConfig,
};
use crate::network::{build_http_client, DnsTarget};

const ARXIV_API_BASE: &str = "https://export.arxiv.org/api/query";

pub fn normalize_arxiv_id(raw: &str) -> String {
    let mut s = raw.trim().to_string();
    if let Some(idx) = s.find("arxiv.org/") {
        let after = &s[idx + "arxiv.org/".len()..];
        let trimmed = after
            .trim_start_matches("abs/")
            .trim_start_matches("pdf/")
            .trim_start_matches("html/");
        s = trimmed.trim_end_matches(".pdf").to_string();
    }
    if s.to_lowercase().starts_with("arxiv:") {
        s = s[6..].trim().to_string();
    }
    if let Some(q_idx) = s.find('?') {
        s.truncate(q_idx);
    }
    if let Some(v_pos) = s.rfind('v') {
        let suffix = &s[v_pos + 1..];
        if !suffix.is_empty() && suffix.chars().all(|c| c.is_ascii_digit()) {
            let prefix = &s[..v_pos];
            if prefix.contains('.') || prefix.contains('/') {
                s = prefix.to_string();
            }
        }
    }
    s.trim_matches('/').to_string()
}

pub fn build_safe_pdf_download_filename(paper_id: &str, title: Option<&str>) -> String {
    let base_id: String = paper_id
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
    let base_id = if base_id.is_empty() {
        "paper".to_string()
    } else {
        base_id
    };
    if let Some(t) = title {
        let clean: String = t
            .trim()
            .chars()
            .filter(|c| {
                c.is_ascii_alphanumeric() || c.is_whitespace() || *c == '.' || *c == '_' || *c == '-'
            })
            .collect::<String>()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        let truncated: String = clean.chars().take(72).collect();
        let trimmed = truncated.trim();
        if !trimmed.is_empty() {
            return format!("{base_id} - {trimmed}.pdf");
        }
    }
    format!("{base_id}.pdf")
}

pub fn build_arxiv_author_search_clause(raw_author: &str) -> String {
    let cleaned = raw_author
        .replace('"', "")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if cleaned.is_empty() {
        return String::new();
    }
    let normalized = if let Some((last, rest)) = cleaned.split_once(',') {
        let first_part = rest.trim();
        if first_part.is_empty() {
            last.trim().to_string()
        } else {
            format!("{first_part} {}", last.trim())
        }
    } else {
        cleaned
    };
    let tokens: Vec<String> = normalized
        .split_whitespace()
        .map(|t| t.trim_end_matches('.').trim().to_string())
        .filter(|t| !t.is_empty())
        .collect();
    if tokens.len() <= 1 {
        return format!("au:{}", tokens.first().cloned().unwrap_or(normalized));
    }
    let meaningful: Vec<&str> = tokens
        .iter()
        .enumerate()
        .filter(|(idx, t)| *idx == tokens.len() - 1 || t.len() > 1)
        .map(|(_, t)| t.as_str())
        .collect();
    if meaningful.len() >= 2 {
        format!("au:\"{}\"", meaningful.join(" "))
    } else {
        format!("au:\"{}\"", tokens.join(" "))
    }
}

fn format_arxiv_date_bound(date_str: &str, edge: &str) -> Option<String> {
    let clean = date_str.trim();
    if clean.len() == 10
        && clean.as_bytes().get(4) == Some(&b'-')
        && clean.as_bytes().get(7) == Some(&b'-')
    {
        let compact = clean.replace('-', "");
        if compact.chars().all(|c| c.is_ascii_digit()) {
            let suffix = if edge == "start" { "0000" } else { "2359" };
            return Some(format!("{compact}{suffix}"));
        }
    }
    None
}

fn looks_like_arxiv_id(q: &str) -> bool {
    let q = q.trim();
    if q.starts_with("http://arxiv.org/") || q.starts_with("https://arxiv.org/") {
        return true;
    }
    let base = q.split('v').next().unwrap_or(q);
    if let Some((left, right)) = base.split_once('.') {
        if left.len() == 4
            && left.chars().all(|c| c.is_ascii_digit())
            && (4..=5).contains(&right.len())
            && right.chars().all(|c| c.is_ascii_digit())
        {
            return true;
        }
    }
    if let Some((cat, num)) = base.split_once('/') {
        if !cat.is_empty()
            && cat.chars().all(|c| c.is_ascii_lowercase() || c == '-')
            && num.len() == 7
            && num.chars().all(|c| c.is_ascii_digit())
        {
            return true;
        }
    }
    false
}

pub fn build_arxiv_query_url(params: &ArxivSearchParams) -> String {
    let mut url = Url::parse(ARXIV_API_BASE).expect("valid base URL");
    let query_text = params.query.trim();

    if params.field == ArxivSearchField::Id && !query_text.is_empty() {
        let id = normalize_arxiv_id(query_text);
        url.query_pairs_mut()
            .append_pair("id_list", &id)
            .append_pair("max_results", &params.max_results.max(1).to_string());
        return url.to_string();
    }

    if !query_text.is_empty()
        && params.field == ArxivSearchField::All
        && looks_like_arxiv_id(query_text)
    {
        let id = normalize_arxiv_id(query_text);
        url.query_pairs_mut()
            .append_pair("id_list", &id)
            .append_pair("max_results", "1");
        return url.to_string();
    }

    let mut clauses: Vec<String> = Vec::new();
    if !query_text.is_empty() {
        if params.field == ArxivSearchField::Author {
            let clause = build_arxiv_author_search_clause(query_text);
            if !clause.is_empty() {
                clauses.push(clause);
            }
        } else {
            let prefix = params.field.code();
            let tokens: Vec<&str> = query_text.split_whitespace().collect();
            if tokens.len() == 1 {
                clauses.push(format!("{prefix}:{}", tokens[0]));
            } else if tokens.len() > 1 {
                let joined = tokens
                    .iter()
                    .map(|t| format!("{prefix}:{t}"))
                    .collect::<Vec<_>>()
                    .join(" AND ");
                clauses.push(format!("({joined})"));
            }
        }
    }

    let cats: Vec<&str> = params
        .categories
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
    if cats.len() == 1 {
        clauses.push(format!("cat:{}", cats[0]));
    } else if cats.len() > 1 {
        let joined = cats
            .iter()
            .map(|c| format!("cat:{c}"))
            .collect::<Vec<_>>()
            .join(" OR ");
        clauses.push(format!("({joined})"));
    }

    let from_bound = format_arxiv_date_bound(&params.date_from, "start");
    let to_bound = format_arxiv_date_bound(&params.date_to, "end");
    if from_bound.is_some() || to_bound.is_some() {
        let start_str = from_bound.as_deref().unwrap_or("199101010000");
        let end_str = to_bound.as_deref().unwrap_or("209912312359");
        clauses.push(format!("submittedDate:[{start_str} TO {end_str}]"));
    }

    let search_query = if clauses.is_empty() {
        "cat:hep-th".to_string()
    } else {
        clauses.join(" AND ")
    };

    let requested_max = if params.max_results == 0 {
        250
    } else {
        params.max_results.clamp(1, 250)
    };

    url.query_pairs_mut()
        .append_pair("search_query", &search_query)
        .append_pair("start", &params.start.to_string())
        .append_pair("max_results", &requested_max.to_string())
        .append_pair("sortBy", params.sort_by.code())
        .append_pair("sortOrder", params.sort_order.code());

    url.to_string()
}

fn clean_ws(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn child_text(node: roxmltree::Node<'_, '_>, local_name: &str) -> Option<String> {
    node.children()
        .find(|n| n.is_element() && n.tag_name().name() == local_name)
        .and_then(|n| n.text())
        .map(clean_ws)
        .filter(|s| !s.is_empty())
}

pub fn parse_arxiv_atom_feed(xml: &str, query_url: &str) -> Result<ArxivSearchResult, String> {
    let doc = roxmltree::Document::parse(xml).map_err(|e| format!("XML parse error: {e}"))?;
    let Some(feed) = doc
        .root_element()
        .children()
        .chain(std::iter::once(doc.root_element()))
        .find(|n| n.is_element() && n.tag_name().name() == "feed")
    else {
        return Ok(ArxivSearchResult {
            papers: Vec::new(),
            total_results: 0,
            start_index: 0,
            items_per_page: 0,
            query_url: query_url.to_string(),
            fetched_at: chrono::Utc::now().to_rfc3339(),
            browse_meta: None,
        });
    };

    let total_results = child_text(feed, "totalResults")
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(0);
    let start_index = child_text(feed, "startIndex")
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(0);
    let items_per_page = child_text(feed, "itemsPerPage")
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(0);

    let mut papers = Vec::new();
    for entry in feed
        .children()
        .filter(|n| n.is_element() && n.tag_name().name() == "entry")
    {
        let raw_id_url = match child_text(entry, "id") {
            Some(v) => v,
            None => continue,
        };
        let versioned_id = raw_id_url
            .split("arxiv.org/abs/")
            .nth(1)
            .unwrap_or(&raw_id_url)
            .to_string();
        let id = normalize_arxiv_id(&versioned_id);
        let title = match child_text(entry, "title") {
            Some(t) if !t.eq_ignore_ascii_case("error") => t,
            _ => continue,
        };
        let abstract_text = child_text(entry, "summary").unwrap_or_default();

        let authors: Vec<String> = entry
            .children()
            .filter(|n| n.is_element() && n.tag_name().name() == "author")
            .filter_map(|a| child_text(a, "name"))
            .collect();

        let categories: Vec<String> = entry
            .children()
            .filter(|n| n.is_element() && n.tag_name().name() == "category")
            .filter_map(|c| c.attribute("term").map(|t| t.trim().to_string()))
            .filter(|s| !s.is_empty())
            .collect();

        let primary_category = entry
            .children()
            .find(|n| n.is_element() && n.tag_name().name() == "primary_category")
            .and_then(|n| n.attribute("term"))
            .map(|s| s.trim().to_string())
            .or_else(|| categories.first().cloned())
            .unwrap_or_else(|| "unclassified".to_string());

        let mut pdf_url = format!("https://arxiv.org/pdf/{id}");
        let mut abs_url = format!("https://arxiv.org/abs/{id}");
        for link in entry
            .children()
            .filter(|n| n.is_element() && n.tag_name().name() == "link")
        {
            let href = link.attribute("href").unwrap_or("").trim();
            if href.is_empty() {
                continue;
            }
            let title_attr = link.attribute("title").unwrap_or("").trim().to_lowercase();
            let rel_attr = link.attribute("rel").unwrap_or("").trim().to_lowercase();
            if title_attr == "pdf" {
                pdf_url = href.replacen("http://", "https://", 1);
            } else if rel_attr == "alternate" {
                abs_url = href.replacen("http://", "https://", 1);
            }
        }

        let doi = child_text(entry, "doi");
        let journal_ref = child_text(entry, "journal_ref");
        let comment = child_text(entry, "comment");
        let published = child_text(entry, "published").unwrap_or_default();
        let updated = child_text(entry, "updated").unwrap_or_else(|| published.clone());

        papers.push(ArxivPaper {
            id: id.clone(),
            versioned_id: versioned_id.clone(),
            title,
            authors,
            abstract_text,
            primary_category: primary_category.clone(),
            categories: if categories.is_empty() {
                vec![primary_category]
            } else {
                categories
            },
            published,
            updated,
            pdf_url,
            abs_url,
            html_url: format!("https://arxiv.org/html/{versioned_id}"),
            doi,
            journal_ref,
            comment,
            listing_section: None,
            source: Some("arxiv".to_string()),
            inspire_id: None,
            inspire_url: None,
            document_types: None,
            citation_count: None,
            texkey: None,
            author_details: None,
        });
    }

    let total_results = if total_results > 0 {
        total_results
    } else {
        papers.len()
    };
    let items_per_page = if items_per_page > 0 {
        items_per_page
    } else {
        papers.len()
    };

    Ok(ArxivSearchResult {
        papers,
        total_results,
        start_index,
        items_per_page,
        query_url: query_url.to_string(),
        fetched_at: chrono::Utc::now().to_rfc3339(),
        browse_meta: None,
    })
}

pub fn parse_arxiv_list_html(
    html: &str,
    category: &str,
    mode: ArxivFeedScope,
    section_filter: ArxivBrowseSection,
    filter_text: &str,
    max_results: usize,
    query_url: &str,
) -> ArxivSearchResult {
    let document = Html::parse_document(html);
    let dt_dd_sel = Selector::parse("dl dt, dl dd, h3").unwrap();
    let h3_sel = Selector::parse("h3").unwrap();
    let a_abs_sel = Selector::parse("a[title='Abstract'], a[href*='/abs/']").unwrap();
    let title_sel = Selector::parse("div.list-title").unwrap();
    let authors_sel = Selector::parse("div.list-authors a").unwrap();
    let comments_sel = Selector::parse("div.list-comments").unwrap();
    let jref_sel = Selector::parse("div.list-jref").unwrap();
    let subjects_sel = Selector::parse("div.list-subjects").unwrap();
    let primary_sub_sel = Selector::parse("span.primary-subject").unwrap();
    let abs_p_sel = Selector::parse("p.mathjax").unwrap();

    let mailing_label = document
        .select(&h3_sel)
        .next()
        .map(|el| clean_ws(&el.text().collect::<String>()))
        .filter(|s| !s.is_empty());

    let mut current_section = "new".to_string();
    let mut pending_id: Option<String> = None;
    let mut papers: Vec<ArxivPaper> = Vec::new();
    let now_iso = chrono::Utc::now().to_rfc3339();

    for node in document.select(&dt_dd_sel) {
        let tag = node.value().name();
        if tag == "h3" {
            let text = clean_ws(&node.text().collect::<String>()).to_lowercase();
            if text.contains("cross-list") || text.contains("cross list") {
                current_section = "cross".to_string();
            } else if text.contains("replacement") {
                current_section = "replacement".to_string();
            } else if text.contains("new submission") {
                current_section = "new".to_string();
            }
            continue;
        }
        if tag == "dt" {
            pending_id = node
                .select(&a_abs_sel)
                .next()
                .and_then(|a| a.value().attr("href"))
                .map(normalize_arxiv_id)
                .filter(|s| !s.is_empty());
            continue;
        }
        if tag == "dd" {
            let Some(id) = pending_id.take() else {
                continue;
            };
            let title_raw = node
                .select(&title_sel)
                .next()
                .map(|el| clean_ws(&el.text().collect::<String>()))
                .unwrap_or_default();
            let title = title_raw
                .strip_prefix("Title:")
                .unwrap_or(&title_raw)
                .trim()
                .to_string();
            if title.is_empty() {
                continue;
            }

            let authors: Vec<String> = node
                .select(&authors_sel)
                .map(|a| clean_ws(&a.text().collect::<String>()))
                .filter(|s| !s.is_empty())
                .collect();

            let comment = node
                .select(&comments_sel)
                .next()
                .map(|el| clean_ws(&el.text().collect::<String>()))
                .map(|s| s.strip_prefix("Comments:").unwrap_or(&s).trim().to_string())
                .filter(|s| !s.is_empty());

            let journal_ref = node
                .select(&jref_sel)
                .next()
                .map(|el| clean_ws(&el.text().collect::<String>()))
                .map(|s| s.strip_prefix("Journal-ref:").unwrap_or(&s).trim().to_string())
                .filter(|s| !s.is_empty());

            let mut primary_cat = category.to_string();
            let mut categories: Vec<String> = Vec::new();
            if let Some(subj) = node.select(&subjects_sel).next() {
                if let Some(prim) = subj.select(&primary_sub_sel).next() {
                    let pt = clean_ws(&prim.text().collect::<String>());
                    if let (Some(l), Some(r)) = (pt.rfind('('), pt.rfind(')')) {
                        if r > l + 1 {
                            primary_cat = pt[l + 1..r].trim().to_string();
                        }
                    }
                }
                let full_subj = clean_ws(&subj.text().collect::<String>());
                let mut rest = full_subj.as_str();
                while let Some(l) = rest.find('(') {
                    if let Some(r) = rest[l + 1..].find(')') {
                        let code = rest[l + 1..l + 1 + r].trim();
                        if !code.is_empty() && !categories.iter().any(|c| c == code) {
                            categories.push(code.to_string());
                        }
                        rest = &rest[l + 1 + r + 1..];
                    } else {
                        break;
                    }
                }
            }
            if categories.is_empty() {
                categories.push(primary_cat.clone());
            }

            let abstract_text = node
                .select(&abs_p_sel)
                .next()
                .map(|p| clean_ws(&p.text().collect::<String>()))
                .unwrap_or_default();

            papers.push(ArxivPaper {
                id: id.clone(),
                versioned_id: format!("{id}v1"),
                title,
                authors,
                abstract_text,
                primary_category: primary_cat,
                categories,
                published: now_iso.clone(),
                updated: now_iso.clone(),
                pdf_url: format!("https://arxiv.org/pdf/{id}"),
                abs_url: format!("https://arxiv.org/abs/{id}"),
                html_url: format!("https://arxiv.org/html/{id}v1"),
                doi: None,
                journal_ref,
                comment,
                listing_section: Some(current_section.clone()),
                source: Some("arxiv".to_string()),
                inspire_id: None,
                inspire_url: None,
                document_types: None,
                citation_count: None,
                texkey: None,
                author_details: None,
            });
        }
    }

    let filter_lower = filter_text.trim().to_lowercase();
    let filtered: Vec<ArxivPaper> = papers
        .into_iter()
        .filter(|p| {
            if section_filter != ArxivBrowseSection::All
                && p.listing_section.as_deref() != Some(section_filter.slug())
            {
                return false;
            }
            if !filter_lower.is_empty() {
                let hay = format!(
                    "{} {} {} {}",
                    p.title.to_lowercase(),
                    p.authors.join(" ").to_lowercase(),
                    p.id.to_lowercase(),
                    p.abstract_text.to_lowercase()
                );
                if !hay.contains(&filter_lower) {
                    return false;
                }
            }
            true
        })
        .collect();

    let total = filtered.len();
    let limit = if max_results == 0 {
        filtered.len()
    } else {
        max_results
    };
    let sliced: Vec<ArxivPaper> = filtered.into_iter().take(limit).collect();
    let count = sliced.len();

    let mode_label = match mode {
        ArxivFeedScope::Search => "search",
        ArxivFeedScope::New => "new",
        ArxivFeedScope::Recent => "recent",
        ArxivFeedScope::Current => "current",
    };

    ArxivSearchResult {
        papers: sliced,
        total_results: total,
        start_index: 0,
        items_per_page: count,
        query_url: query_url.to_string(),
        fetched_at: chrono::Utc::now().to_rfc3339(),
        browse_meta: Some(ArxivBrowseMeta {
            mode: mode_label.to_string(),
            category: category.to_string(),
            mailing_label,
        }),
    }
}

pub async fn search_arxiv(
    params: &ArxivSearchParams,
    network: &NetworkConfig,
) -> Result<ArxivSearchResult, String> {
    let query_url = build_arxiv_query_url(params);
    let client = build_http_client(network, DnsTarget::Arxiv, 25)?;
    let res = client
        .get(&query_url)
        .header("Accept", "application/atom+xml, application/xml, text/xml")
        .send()
        .await
        .map_err(|e| format!("arXiv request failed: {e}"))?;
    if !res.status().is_success() {
        return Err(format!("arXiv API returned HTTP {}", res.status()));
    }
    let body = res.text().await.map_err(|e| e.to_string())?;
    parse_arxiv_atom_feed(&body, &query_url)
}

pub async fn browse_arxiv_mailing(
    category: &str,
    mode: ArxivFeedScope,
    section: ArxivBrowseSection,
    filter_text: &str,
    max_results: usize,
    network: &NetworkConfig,
) -> Result<ArxivSearchResult, String> {
    let cat = if category.trim().is_empty() {
        "hep-th"
    } else {
        category.trim()
    };
    let path_seg = match mode {
        ArxivFeedScope::New => "new",
        ArxivFeedScope::Recent => "recent",
        ArxivFeedScope::Current => "current",
        ArxivFeedScope::Search => "new",
    };
    let limit_param = if mode == ArxivFeedScope::New {
        String::new()
    } else {
        let show_n = if max_results == 0 {
            250
        } else {
            max_results.max(50)
        };
        format!("?skip=0&show={show_n}")
    };
    let url = format!("https://arxiv.org/list/{cat}/{path_seg}{limit_param}");
    let client = build_http_client(network, DnsTarget::Arxiv, 25)?;
    let res = client
        .get(&url)
        .header("Accept", "text/html,application/xhtml+xml")
        .send()
        .await
        .map_err(|e| format!("arXiv browse failed: {e}"))?;
    if !res.status().is_success() {
        return Err(format!("arXiv listing returned HTTP {}", res.status()));
    }
    let html = res.text().await.map_err(|e| e.to_string())?;
    let mut parsed = parse_arxiv_list_html(
        &html,
        cat,
        mode,
        section,
        filter_text,
        max_results,
        &url,
    );

    // Enrich missing abstracts / dates via Atom API for up to 40 visible entries
    let enrich_ids: Vec<String> = parsed
        .papers
        .iter()
        .filter(|p| p.abstract_text.is_empty())
        .take(40)
        .map(|p| p.id.clone())
        .collect();
    if !enrich_ids.is_empty() {
        let mut api_url = Url::parse(ARXIV_API_BASE).unwrap();
        api_url
            .query_pairs_mut()
            .append_pair("id_list", &enrich_ids.join(","))
            .append_pair("max_results", &enrich_ids.len().to_string());
        if let Ok(api_res) = client
            .get(api_url.as_str())
            .header("Accept", "application/atom+xml, application/xml")
            .send()
            .await
        {
            if api_res.status().is_success() {
                if let Ok(xml) = api_res.text().await {
                    if let Ok(enriched) = parse_arxiv_atom_feed(&xml, api_url.as_str()) {
                        let by_id: HashMap<String, ArxivPaper> = enriched
                            .papers
                            .into_iter()
                            .map(|p| (p.id.clone(), p))
                            .collect();
                        for p in &mut parsed.papers {
                            if let Some(m) = by_id.get(&p.id) {
                                let section_keep = p.listing_section.clone();
                                *p = m.clone();
                                p.listing_section = section_keep;
                            }
                        }
                    }
                }
            }
        }
    }

    Ok(parsed)
}

pub async fn fetch_paper_by_id(
    raw_id: &str,
    network: &NetworkConfig,
) -> Result<ArxivPaper, String> {
    let id = normalize_arxiv_id(raw_id);
    if id.is_empty() {
        return Err("Invalid arXiv ID.".to_string());
    }
    let params = ArxivSearchParams {
        query: id.clone(),
        field: ArxivSearchField::Id,
        max_results: 1,
        ..Default::default()
    };
    let res = search_arxiv(&params, network).await?;
    res.papers
        .into_iter()
        .next()
        .ok_or_else(|| format!("No arXiv paper found for ID '{id}'."))
}

pub async fn download_paper_pdf_bytes(
    paper_id: &str,
    network: &NetworkConfig,
) -> Result<Vec<u8>, String> {
    let id = normalize_arxiv_id(paper_id);
    let candidates = [
        format!("https://arxiv.org/pdf/{id}.pdf"),
        format!("https://arxiv.org/pdf/{id}"),
    ];
    let client = build_http_client(network, DnsTarget::Arxiv, 45)?;
    let mut last_err = "Failed to download PDF from arXiv.".to_string();
    for url in candidates {
        match client
            .get(&url)
            .header("Accept", "application/pdf,*/*")
            .send()
            .await
        {
            Ok(resp) if resp.status().is_success() => {
                let bytes = resp.bytes().await.map_err(|e| e.to_string())?.to_vec();
                if bytes.starts_with(b"%PDF") {
                    return Ok(bytes);
                }
                last_err = format!("arXiv returned non-PDF content from {url}");
            }
            Ok(resp) => {
                last_err = format!("arXiv PDF endpoint returned HTTP {}", resp.status());
            }
            Err(e) => {
                last_err = e.to_string();
            }
        }
    }
    Err(last_err)
}

pub async fn fetch_paper_readable_content(
    paper: &ArxivPaper,
    network: &NetworkConfig,
) -> Result<(String, String), String> {
    if paper.id.starts_with("inspire:") {
        return Ok((
            "INSPIRE-HEP Record".to_string(),
            format!("{}\n\nAbstract:\n{}", paper.title, paper.abstract_text),
        ));
    }
    let client = build_http_client(network, DnsTarget::Arxiv, 20)?;
    let html_url = format!("https://arxiv.org/html/{}", paper.versioned_id);
    if let Ok(resp) = client.get(&html_url).send().await {
        if resp.status().is_success() {
            if let Ok(body) = resp.text().await {
                let doc = Html::parse_document(&body);
                let sel = Selector::parse("article, main, div.ltx_page_content, section").unwrap();
                let p_sel = Selector::parse("h1, h2, h3, p").unwrap();
                let mut blocks = Vec::new();
                if let Some(root) = doc.select(&sel).next() {
                    for el in root.select(&p_sel) {
                        let txt = clean_ws(&el.text().collect::<String>());
                        if txt.len() > 20 {
                            blocks.push(txt);
                        }
                        if blocks.len() > 140 {
                            break;
                        }
                    }
                }
                if !blocks.is_empty() {
                    return Ok((format!("arXiv HTML ({html_url})"), blocks.join("\n\n")));
                }
            }
        }
    }

    Ok((
        "arXiv Abstract Metadata".to_string(),
        format!(
            "{}\nAuthors: {}\n\nAbstract:\n{}",
            paper.title,
            paper.authors.join(", "),
            paper.abstract_text
        ),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_arxiv_ids_and_urls() {
        assert_eq!(normalize_arxiv_id("2401.12345v2"), "2401.12345");
        assert_eq!(
            normalize_arxiv_id("https://arxiv.org/abs/hep-th/9711200v3"),
            "hep-th/9711200"
        );
        assert_eq!(
            normalize_arxiv_id("https://arxiv.org/pdf/1706.03762v7.pdf"),
            "1706.03762"
        );
        assert_eq!(normalize_arxiv_id("arXiv:2305.01234"), "2305.01234");
    }

    #[test]
    fn builds_author_and_id_queries() {
        let p = ArxivSearchParams {
            query: "2401.12345".into(),
            field: ArxivSearchField::All,
            ..Default::default()
        };
        let url = build_arxiv_query_url(&p);
        assert!(url.contains("id_list=2401.12345"));

        let au = build_arxiv_author_search_clause("Witten, Edward");
        assert_eq!(au, "au:\"Edward Witten\"");
    }

    #[test]
    fn parses_atom_feed_xml() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
        <feed xmlns="http://www.w3.org/2005/Atom"
              xmlns:opensearch="http://a9.com/-/spec/opensearch/1.1/"
              xmlns:arxiv="http://arxiv.org/schemas/atom">
          <opensearch:totalResults>1</opensearch:totalResults>
          <entry>
            <id>http://arxiv.org/abs/2401.12345v1</id>
            <published>2024-01-22T18:00:00Z</published>
            <updated>2024-01-22T18:00:00Z</updated>
            <title>Test Quantum Gravity Paper</title>
            <summary>Abstract body here.</summary>
            <author><name>Alice Physicist</name></author>
            <arxiv:primary_category term="hep-th"/>
            <category term="hep-th"/>
            <category term="gr-qc"/>
            <link href="http://arxiv.org/abs/2401.12345v1" rel="alternate" type="text/html"/>
            <link title="pdf" href="http://arxiv.org/pdf/2401.12345v1" rel="related" type="application/pdf"/>
          </entry>
        </feed>"#;
        let parsed = parse_arxiv_atom_feed(xml, "https://export.arxiv.org/api/query").unwrap();
        assert_eq!(parsed.papers.len(), 1);
        assert_eq!(parsed.papers[0].id, "2401.12345");
        assert_eq!(parsed.papers[0].primary_category, "hep-th");
        assert_eq!(
            parsed.papers[0].pdf_url,
            "https://arxiv.org/pdf/2401.12345v1"
        );
    }
}
