use scraper::Html;
use url::Url;

use crate::arxiv::{build_arxiv_author_search_clause, parse_arxiv_atom_feed};
use crate::models::{
    ArxivPaper, AuthorDetail, AuthorResolution, AuthorSamplePaper, InspireJob, InspireJobContact,
    InspireJobStatus, InspireJobsParams, InspireJobsResult, InspireLiteratureParams,
    InspireLiteratureResult, InspireSearchField, InspireSortBy, NetworkConfig,
};
use crate::network::{build_http_client, DnsTarget};

const INSPIRE_USER_AGENT: &str = "arXivLab-Workstation/2.3 (https://inspirehep.net)";

fn format_inspire_author_name(raw: &str) -> String {
    let trimmed = raw.trim();
    if let Some((last, first)) = trimmed.split_once(',') {
        let first = first.trim();
        let last = last.trim();
        if !first.is_empty() {
            return format!("{first} {last}");
        }
    }
    trimmed.to_string()
}

pub fn build_inspire_author_clause(raw_author: &str) -> String {
    let clean = raw_author
        .replace('"', "")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if clean.is_empty() {
        return String::new();
    }
    let lower = clean.to_lowercase();
    if let Some(rest) = lower
        .strip_prefix("authors.recid:")
        .or_else(|| lower.strip_prefix("author.recid:"))
        .or_else(|| lower.strip_prefix("recid:"))
    {
        let digits: String = rest.trim().chars().filter(|c| c.is_ascii_digit()).collect();
        if !digits.is_empty() {
            return format!("authors.recid:{digits}");
        }
    }
    let normalized = if let Some((last, rest)) = clean.split_once(',') {
        let first_part = rest.trim();
        if first_part.is_empty() {
            last.trim().to_string()
        } else {
            format!("{first_part} {}", last.trim())
        }
    } else {
        clean
    };
    let tokens: Vec<String> = normalized
        .split_whitespace()
        .map(|t| t.trim_end_matches('.').trim().to_string())
        .filter(|t| !t.is_empty())
        .collect();
    if tokens.len() <= 1 {
        return format!("a {}", tokens.first().cloned().unwrap_or(normalized));
    }
    let meaningful: Vec<&str> = tokens
        .iter()
        .enumerate()
        .filter(|(idx, t)| *idx == tokens.len() - 1 || t.len() > 1)
        .map(|(_, t)| t.as_str())
        .collect();
    if meaningful.len() >= 2 {
        format!("a {}", meaningful.join(" "))
    } else {
        format!("a {}", tokens.join(" "))
    }
}

pub fn build_inspire_literature_url(params: &InspireLiteratureParams) -> String {
    let mut url = Url::parse("https://inspirehep.net/api/literature").unwrap();
    let mut clauses: Vec<String> = Vec::new();
    let q = params.query.trim();
    if !q.is_empty() {
        let q_lower = q.to_lowercase();
        let has_explicit = [
            "find ",
            "a ",
            "t ",
            "author:",
            "authors.recid:",
            "title:",
            "eprint:",
            "arxiv:",
            "cn:",
            "citcount:",
            "date:",
        ]
        .iter()
        .any(|p| q_lower.starts_with(p));
        if has_explicit || params.field == InspireSearchField::All {
            clauses.push(q.to_string());
        } else {
            let cleaned = q.replace('"', "");
            match params.field {
                InspireSearchField::All => clauses.push(q.to_string()),
                InspireSearchField::Title => clauses.push(format!("t \"{cleaned}\"")),
                InspireSearchField::Author => {
                    let clause = build_inspire_author_clause(q);
                    if !clause.is_empty() {
                        clauses.push(clause);
                    }
                }
                InspireSearchField::Abstract => clauses.push(format!("abs \"{cleaned}\"")),
                InspireSearchField::Eprint => {
                    let stripped = q
                        .trim_start_matches("arXiv:")
                        .trim_start_matches("arxiv:")
                        .trim();
                    clauses.push(format!("eprint {stripped}"));
                }
                InspireSearchField::Collaboration => clauses.push(format!("cn \"{cleaned}\"")),
            }
        }
    }

    let from_y = params.year_from.trim();
    let to_y = params.year_to.trim();
    let is_year = |y: &str| y.len() == 4 && y.chars().all(|c| c.is_ascii_digit());
    if is_year(from_y) && is_year(to_y) {
        clauses.push(format!("de {from_y}->{to_y}"));
    } else if is_year(from_y) {
        clauses.push(format!("de >= {from_y}"));
    } else if is_year(to_y) {
        clauses.push(format!("de <= {to_y}"));
    }
    if params.min_citations > 0 {
        clauses.push(format!("cited {}->9999999", params.min_citations));
    }

    let final_q = if clauses.is_empty() {
        "de >= 2024".to_string()
    } else {
        clauses.join(" and ")
    };

    let size = if params.size == 0 {
        250
    } else {
        params.size.clamp(1, 250)
    };

    {
        let mut pairs = url.query_pairs_mut();
        if !params.document_type.trim().is_empty() {
            pairs.append_pair("doc_type", params.document_type.trim());
        }
        if !params.subject.trim().is_empty() {
            pairs.append_pair("subject", params.subject.trim());
        }
        pairs.append_pair("q", &final_q);
        if params.sort_by != InspireSortBy::BestMatch {
            pairs.append_pair("sort", params.sort_by.code());
        }
        pairs.append_pair("size", &size.to_string());
    }
    url.to_string()
}

pub fn build_inspire_jobs_url(params: &InspireJobsParams) -> String {
    let mut url = Url::parse("https://inspirehep.net/api/jobs").unwrap();
    let size = if params.size == 0 {
        250
    } else {
        params.size.clamp(1, 250)
    };
    {
        let mut pairs = url.query_pairs_mut();
        let q = params.query.trim();
        if !q.is_empty() {
            pairs.append_pair("q", q);
        }
        if params.status.code() != "all" {
            pairs.append_pair("status", params.status.code());
        }
        if !params.rank.trim().is_empty() {
            pairs.append_pair("rank", params.rank.trim());
        }
        if !params.region.trim().is_empty() {
            pairs.append_pair("region", params.region.trim());
        }
        if !params.category.trim().is_empty() {
            pairs.append_pair("field_of_interest", params.category.trim());
        }
        pairs.append_pair("size", &size.to_string());
    }
    url.to_string()
}

pub fn parse_inspire_literature_response(
    payload: &serde_json::Value,
    query_url: &str,
) -> InspireLiteratureResult {
    let hits_obj = &payload["hits"];
    let total_results = hits_obj["total"]
        .as_u64()
        .or_else(|| hits_obj["total"]["value"].as_u64())
        .unwrap_or(0) as usize;

    let mut papers = Vec::new();
    if let Some(raw_hits) = hits_obj["hits"].as_array() {
        for hit in raw_hits {
            let inspire_id = hit["id"]
                .as_str()
                .map(|s| s.to_string())
                .or_else(|| hit["id"].as_u64().map(|n| n.to_string()))
                .unwrap_or_default();
            let meta = &hit["metadata"];
            if inspire_id.is_empty() || !meta.is_object() {
                continue;
            }
            let title = meta["titles"]
                .as_array()
                .and_then(|arr| arr.first())
                .and_then(|t| t["title"].as_str())
                .unwrap_or("Untitled INSPIRE Record")
                .trim()
                .to_string();

            let mut author_details = Vec::new();
            if let Some(raw_authors) = meta["authors"].as_array() {
                for a in raw_authors {
                    let name = format_inspire_author_name(a["full_name"].as_str().unwrap_or(""));
                    if name.is_empty() {
                        continue;
                    }
                    let recid = a["recid"]
                        .as_u64()
                        .map(|n| n.to_string())
                        .or_else(|| a["recid"].as_str().map(|s| s.to_string()))
                        .or_else(|| {
                            a["record"]["$ref"]
                                .as_str()
                                .and_then(|r| r.rsplit('/').next())
                                .map(|s| s.to_string())
                        });
                    let affiliation = a["affiliations"]
                        .as_array()
                        .and_then(|arr| arr.first())
                        .and_then(|aff| aff["value"].as_str())
                        .map(|s| s.to_string());
                    author_details.push(AuthorDetail {
                        name,
                        inspire_recid: recid,
                        affiliation,
                    });
                }
            }
            let authors: Vec<String> = author_details.iter().map(|a| a.name.clone()).collect();

            let first_eprint = meta["arxiv_eprints"].as_array().and_then(|a| a.first());
            let arxiv_id = first_eprint
                .and_then(|e| e["value"].as_str())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());

            let mut categories: Vec<String> = Vec::new();
            for arr in [
                meta["primary_arxiv_category"].as_array(),
                first_eprint.and_then(|e| e["categories"].as_array()),
            ]
            .into_iter()
            .flatten()
            {
                for c in arr {
                    if let Some(s) = c.as_str() {
                        if !s.is_empty() && !categories.iter().any(|x| x == s) {
                            categories.push(s.to_string());
                        }
                    }
                }
            }
            if let Some(icats) = meta["inspire_categories"].as_array() {
                for c in icats {
                    if let Some(s) = c["term"].as_str() {
                        if !s.is_empty() && !categories.iter().any(|x| x == s) {
                            categories.push(s.to_string());
                        }
                    }
                }
            }
            let primary_category = categories
                .first()
                .cloned()
                .unwrap_or_else(|| "HEP".to_string());
            if categories.is_empty() {
                categories.push(primary_category.clone());
            }

            let abstract_text = meta["abstracts"]
                .as_array()
                .and_then(|a| a.first())
                .and_then(|ab| ab["value"].as_str())
                .unwrap_or("")
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");

            let document_types: Vec<String> = meta["document_type"]
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .filter_map(|d| d.as_str().map(|s| s.trim().to_string()))
                        .filter(|s| !s.is_empty())
                        .collect()
                })
                .unwrap_or_default();

            let doi = meta["dois"]
                .as_array()
                .and_then(|arr| arr.first())
                .and_then(|d| d["value"].as_str())
                .map(|s| s.trim().to_string());

            let journal_ref = meta["publication_info"]
                .as_array()
                .and_then(|arr| arr.first())
                .and_then(|p| {
                    let jt = p["journal_title"].as_str()?;
                    let mut parts = vec![jt.to_string()];
                    if let Some(vol) = p["journal_volume"].as_str() {
                        parts.push(vol.to_string());
                    }
                    if let Some(yr) = p["year"].as_u64() {
                        parts.push(format!("({yr})"));
                    }
                    if let Some(pg) = p["page_start"].as_str() {
                        parts.push(pg.to_string());
                    }
                    Some(parts.join(" "))
                });

            let direct_doc_url = meta["documents"]
                .as_array()
                .and_then(|arr| arr.iter().find_map(|d| d["url"].as_str()))
                .map(|s| s.to_string());

            let earliest_date = meta["earliest_date"]
                .as_str()
                .or_else(|| meta["preprint_date"].as_str())
                .or_else(|| hit["created"].as_str())
                .unwrap_or("");
            let published = if earliest_date.is_empty() {
                chrono::Utc::now().to_rfc3339()
            } else {
                earliest_date.to_string()
            };
            let updated = hit["updated"]
                .as_str()
                .map(|s| s.to_string())
                .unwrap_or_else(|| published.clone());

            let inspire_url = format!("https://inspirehep.net/literature/{inspire_id}");
            let (id, versioned_id, pdf_url, abs_url, html_url) = if let Some(ax) = &arxiv_id {
                (
                    ax.clone(),
                    format!("{ax}v1"),
                    format!("https://arxiv.org/pdf/{ax}"),
                    format!("https://arxiv.org/abs/{ax}"),
                    format!("https://arxiv.org/html/{ax}v1"),
                )
            } else {
                let key = format!("inspire:{inspire_id}");
                (
                    key.clone(),
                    key,
                    direct_doc_url.unwrap_or_else(|| inspire_url.clone()),
                    inspire_url.clone(),
                    inspire_url.clone(),
                )
            };

            let citation_count = meta["citation_count"].as_u64();
            let texkey = meta["texkeys"]
                .as_array()
                .and_then(|a| a.first())
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());

            papers.push(ArxivPaper {
                id,
                versioned_id,
                title,
                authors,
                abstract_text,
                primary_category,
                categories,
                published,
                updated,
                pdf_url,
                abs_url,
                html_url,
                doi,
                journal_ref,
                comment: None,
                listing_section: None,
                source: Some("inspirehep".to_string()),
                inspire_id: Some(inspire_id),
                inspire_url: Some(inspire_url),
                document_types: if document_types.is_empty() {
                    None
                } else {
                    Some(document_types)
                },
                citation_count,
                texkey,
                author_details: if author_details.is_empty() {
                    None
                } else {
                    Some(author_details)
                },
            });
        }
    }

    InspireLiteratureResult {
        papers,
        total_results,
        query_url: query_url.to_string(),
        fetched_at: chrono::Utc::now().to_rfc3339(),
    }
}

fn strip_html_to_paragraphs(html: &str) -> String {
    let with_breaks = html
        .replace("<br>", "\n")
        .replace("<br/>", "\n")
        .replace("<br />", "\n")
        .replace("</p>", "\n\n")
        .replace("</div>", "\n\n")
        .replace("</li>", "\n");
    let doc = Html::parse_fragment(&with_breaks);
    let raw = doc.root_element().text().collect::<Vec<_>>().join("");
    raw.lines()
        .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n\n")
}

pub fn parse_inspire_jobs_response(
    payload: &serde_json::Value,
    query_url: &str,
) -> InspireJobsResult {
    let hits_obj = &payload["hits"];
    let total_results = hits_obj["total"]
        .as_u64()
        .or_else(|| hits_obj["total"]["value"].as_u64())
        .unwrap_or(0) as usize;

    let mut jobs = Vec::new();
    if let Some(raw_hits) = hits_obj["hits"].as_array() {
        for hit in raw_hits {
            let id = hit["id"]
                .as_str()
                .map(|s| s.to_string())
                .or_else(|| hit["id"].as_u64().map(|n| n.to_string()))
                .unwrap_or_default();
            let meta = &hit["metadata"];
            if id.is_empty() || !meta.is_object() {
                continue;
            }
            let position = meta["position"]
                .as_str()
                .unwrap_or("Research Position")
                .trim()
                .to_string();
            let institutions = meta["institutions"]
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .filter_map(|i| i["value"].as_str().map(|s| s.to_string()))
                        .collect()
                })
                .unwrap_or_default();
            let ranks = meta["ranks"]
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .filter_map(|r| r.as_str().map(|s| s.to_string()))
                        .collect()
                })
                .unwrap_or_default();
            let regions = meta["regions"]
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .filter_map(|r| r.as_str().map(|s| s.to_string()))
                        .collect()
                })
                .unwrap_or_default();
            let categories = meta["arxiv_categories"]
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .filter_map(|r| r.as_str().map(|s| s.to_string()))
                        .collect()
                })
                .unwrap_or_default();
            let urls = meta["urls"]
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .filter_map(|u| u["value"].as_str().map(|s| s.to_string()))
                        .collect()
                })
                .unwrap_or_default();
            let contacts = meta["contact_details"]
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .map(|c| InspireJobContact {
                            name: c["name"].as_str().map(|s| s.to_string()),
                            email: c["email"].as_str().map(|s| s.to_string()),
                        })
                        .collect()
                })
                .unwrap_or_default();

            jobs.push(InspireJob {
                id: id.clone(),
                position,
                institutions,
                ranks,
                regions,
                status: meta["status"].as_str().unwrap_or("open").to_string(),
                deadline_date: meta["deadline_date"].as_str().map(|s| s.to_string()),
                categories,
                description_text: strip_html_to_paragraphs(
                    meta["description"].as_str().unwrap_or(""),
                ),
                urls,
                contacts,
                inspire_url: format!("https://inspirehep.net/jobs/{id}"),
                updated: hit["updated"].as_str().map(|s| s.to_string()),
            });
        }
    }

    InspireJobsResult {
        jobs,
        total_results,
        query_url: query_url.to_string(),
        fetched_at: chrono::Utc::now().to_rfc3339(),
    }
}

pub async fn search_inspire_literature(
    params: &InspireLiteratureParams,
    network: &NetworkConfig,
) -> Result<InspireLiteratureResult, String> {
    let query_url = build_inspire_literature_url(params);
    let client = build_http_client(network, DnsTarget::Arxiv, 25)?;
    let res = client
        .get(&query_url)
        .header("User-Agent", INSPIRE_USER_AGENT)
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|e| format!("INSPIRE-HEP request failed: {e}"))?;
    if !res.status().is_success() {
        return Err(format!("INSPIRE-HEP API returned HTTP {}", res.status()));
    }
    let payload: serde_json::Value = res.json().await.map_err(|e| e.to_string())?;
    Ok(parse_inspire_literature_response(&payload, &query_url))
}

pub async fn search_inspire_jobs(
    params: &InspireJobsParams,
    network: &NetworkConfig,
) -> Result<InspireJobsResult, String> {
    let query_url = build_inspire_jobs_url(params);
    let client = build_http_client(network, DnsTarget::Arxiv, 25)?;
    let res = client
        .get(&query_url)
        .header("User-Agent", INSPIRE_USER_AGENT)
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|e| format!("INSPIRE-HEP Jobs request failed: {e}"))?;
    if !res.status().is_success() {
        return Err(format!(
            "INSPIRE-HEP Jobs API returned HTTP {}",
            res.status()
        ));
    }
    let payload: serde_json::Value = res.json().await.map_err(|e| e.to_string())?;
    Ok(parse_inspire_jobs_response(&payload, &query_url))
}

pub async fn lookup_inspire_metadata_for_arxiv(
    arxiv_id: &str,
    network: &NetworkConfig,
) -> Option<(Vec<String>, Option<String>, Option<String>, Option<u64>, Option<String>)> {
    let clean = arxiv_id
        .trim()
        .trim_start_matches("arXiv:")
        .trim_start_matches("arxiv:")
        .split('v')
        .next()
        .unwrap_or("")
        .to_string();
    if clean.is_empty() || clean.starts_with("inspire:") {
        return None;
    }
    let client = build_http_client(network, DnsTarget::Arxiv, 6).ok()?;
    let mut url = Url::parse("https://inspirehep.net/api/literature").ok()?;
    url.query_pairs_mut()
        .append_pair("q", &format!("eprint {clean}"))
        .append_pair("size", "1")
        .append_pair("fields", "document_type,citation_count,texkeys,control_number");

    let res = client
        .get(url.as_str())
        .header("User-Agent", INSPIRE_USER_AGENT)
        .header("Accept", "application/json")
        .send()
        .await
        .ok()?;
    if !res.status().is_success() {
        return None;
    }
    let json: serde_json::Value = res.json().await.ok()?;
    let hit = json["hits"]["hits"].as_array()?.first()?;
    let meta = &hit["metadata"];
    let doc_types: Vec<String> = meta["document_type"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(|s| s.to_string()))
                .collect()
        })
        .unwrap_or_default();
    let cite_count = meta["citation_count"].as_u64();
    let texkey = meta["texkeys"]
        .as_array()
        .and_then(|arr| arr.first())
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());
    let inspire_id = hit["id"]
        .as_str()
        .map(|s| s.to_string())
        .or_else(|| hit["id"].as_u64().map(|n| n.to_string()));
    let inspire_url = inspire_id
        .as_ref()
        .map(|id| format!("https://inspirehep.net/literature/{id}"));
    Some((doc_types, inspire_id, inspire_url, cite_count, texkey))
}

pub fn does_inspire_author_match_name(query_name: &str, meta: &serde_json::Value) -> bool {
    fn norm_tokens(val: &str) -> Vec<String> {
        val.to_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { ' ' })
            .collect::<String>()
            .split_whitespace()
            .map(|s| s.to_string())
            .collect()
    }
    let q_tokens = norm_tokens(query_name);
    if q_tokens.is_empty() {
        return false;
    }
    let name_obj = &meta["name"];
    let mut candidates: Vec<&str> = Vec::new();
    if let Some(v) = name_obj["value"].as_str() {
        candidates.push(v);
    }
    if let Some(v) = name_obj["preferred_name"].as_str() {
        candidates.push(v);
    }
    if let Some(arr) = name_obj["name_variants"].as_array() {
        for item in arr {
            if let Some(s) = item.as_str() {
                candidates.push(s);
            }
        }
    }
    if candidates.is_empty() {
        return false;
    }
    let (q_surname, q_first_initial) = if let Some((last, rest)) = query_name.split_once(',') {
        let lt = norm_tokens(last);
        let rt = norm_tokens(rest);
        (
            lt.first().cloned().unwrap_or_else(|| q_tokens[0].clone()),
            rt.first().and_then(|s| s.chars().next()),
        )
    } else {
        (
            q_tokens.last().cloned().unwrap(),
            if q_tokens.len() > 1 {
                q_tokens[0].chars().next()
            } else {
                None
            },
        )
    };
    candidates.into_iter().any(|cand| {
        let c_tokens = norm_tokens(cand);
        if !c_tokens.iter().any(|t| t == &q_surname) {
            return false;
        }
        match q_first_initial {
            None => true,
            Some(init) => c_tokens
                .iter()
                .any(|t| t != &q_surname && t.starts_with(init)),
        }
    })
}

pub async fn resolve_author_profiles(
    raw_name: &str,
    known_recid: Option<&str>,
    network: &NetworkConfig,
) -> AuthorResolution {
    let name = raw_name.trim().to_string();
    let encoded_name = url::form_urlencoded::byte_serialize(name.as_bytes()).collect::<String>();
    let quoted_author = format!("\"{name}\"");
    let encoded_quoted =
        url::form_urlencoded::byte_serialize(quoted_author.as_bytes()).collect::<String>();
    let scholar_q = format!("author:\"{name}\"");
    let encoded_scholar =
        url::form_urlencoded::byte_serialize(scholar_q.as_bytes()).collect::<String>();

    let arxiv_url = format!("https://arxiv.org/search/?query={encoded_quoted}&searchtype=author");
    let google_scholar_url = format!("https://scholar.google.com/scholar?q={encoded_scholar}");

    let mut inspire_recid = known_recid
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let mut inspire_url: Option<String> = None;
    let mut inspire_affiliation: Option<String> = None;
    let mut inspire_orcid: Option<String> = None;
    let mut inspire_categories: Vec<String> = Vec::new();
    let mut arxiv_paper_count = 0usize;
    let mut arxiv_sample_papers = Vec::new();

    if let Ok(client) = build_http_client(network, DnsTarget::Arxiv, 8) {
        let inspire_target = if let Some(recid) = &inspire_recid {
            format!("https://inspirehep.net/api/authors/{recid}")
        } else {
            format!("https://inspirehep.net/api/authors?q={encoded_name}&size=5")
        };

        let inspire_fut = async {
            let res = client
                .get(&inspire_target)
                .header("User-Agent", INSPIRE_USER_AGENT)
                .header("Accept", "application/json")
                .send()
                .await
                .ok()?;
            if !res.status().is_success() {
                return None;
            }
            let json: serde_json::Value = res.json().await.ok()?;
            if inspire_recid.is_some() {
                Some(json)
            } else {
                json["hits"]["hits"]
                    .as_array()?
                    .iter()
                    .find(|cand| does_inspire_author_match_name(&name, &cand["metadata"]))
                    .cloned()
            }
        };

        let au_clause = build_arxiv_author_search_clause(&name);
        let arxiv_fut = async {
            if au_clause.is_empty() {
                return None;
            }
            let mut url = Url::parse("https://export.arxiv.org/api/query").ok()?;
            url.query_pairs_mut()
                .append_pair("search_query", &au_clause)
                .append_pair("max_results", "3")
                .append_pair("sortBy", "submittedDate")
                .append_pair("sortOrder", "descending");
            let res = client.get(url.as_str()).send().await.ok()?;
            if !res.status().is_success() {
                return None;
            }
            let xml = res.text().await.ok()?;
            parse_arxiv_atom_feed(&xml, url.as_str()).ok()
        };

        let (inspire_hit, arxiv_res) = tokio::join!(inspire_fut, arxiv_fut);
        if let Some(hit) = inspire_hit {
            if let Some(id) = hit["id"]
                .as_str()
                .map(|s| s.to_string())
                .or_else(|| hit["id"].as_u64().map(|n| n.to_string()))
            {
                inspire_recid = Some(id.clone());
                inspire_url = Some(format!("https://inspirehep.net/authors/{id}"));
                let meta = &hit["metadata"];
                if let Some(positions) = meta["positions"].as_array() {
                    let current = positions
                        .iter()
                        .find(|p| p["current"].as_bool() == Some(true))
                        .or_else(|| positions.first());
                    inspire_affiliation = current
                        .and_then(|p| p["institution"].as_str())
                        .map(|s| s.to_string());
                }
                if let Some(ids) = meta["ids"].as_array() {
                    inspire_orcid = ids
                        .iter()
                        .find(|i| i["schema"].as_str() == Some("ORCID"))
                        .and_then(|i| i["value"].as_str())
                        .map(|s| s.to_string());
                }
                if let Some(cats) = meta["arxiv_categories"].as_array() {
                    inspire_categories = cats
                        .iter()
                        .filter_map(|c| c.as_str().map(|s| s.to_string()))
                        .take(4)
                        .collect();
                }
            }
        }
        if let Some(ar) = arxiv_res {
            arxiv_paper_count = ar.total_results.max(ar.papers.len());
            arxiv_sample_papers = ar
                .papers
                .into_iter()
                .take(3)
                .map(|p| AuthorSamplePaper {
                    id: p.id,
                    title: p.title,
                    published: p.published,
                })
                .collect();
        }
    }

    let has_direct_page = inspire_url.is_some() || arxiv_paper_count > 0;
    AuthorResolution {
        name,
        arxiv_url,
        arxiv_paper_count,
        arxiv_sample_papers,
        inspire_url,
        inspire_recid,
        inspire_affiliation,
        inspire_orcid,
        inspire_categories,
        google_scholar_url,
        has_direct_page,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_accurate_inspire_jobs_and_literature_urls() {
        let jobs_url = build_inspire_jobs_url(&InspireJobsParams {
            query: "lattice".into(),
            status: InspireJobStatus::Open,
            rank: "POSTDOC".into(),
            region: "Europe".into(),
            category: "hep-th".into(),
            size: 15,
        });
        assert!(jobs_url.starts_with("https://inspirehep.net/api/jobs?"));
        assert!(jobs_url.contains("q=lattice"));
        assert!(jobs_url.contains("status=open"));
        assert!(jobs_url.contains("rank=POSTDOC"));
        assert!(jobs_url.contains("region=Europe"));
        assert!(jobs_url.contains("field_of_interest=hep-th"));
        assert!(!jobs_url.contains("sort=mostrecent"));

        let lit_url = build_inspire_literature_url(&InspireLiteratureParams {
            query: "Maldacena, Juan Martin".into(),
            field: InspireSearchField::Author,
            document_type: "article".into(),
            min_citations: 100,
            ..Default::default()
        });
        assert!(lit_url.contains("doc_type=article"));
        assert!(lit_url.contains("a+Juan+Martin+Maldacena"));
        assert!(lit_url.contains("cited+100-%3E9999999"));
    }

    #[test]
    fn parses_inspire_literature_and_jobs() {
        let lit_json = serde_json::json!({
            "hits": {
                "total": 1,
                "hits": [{
                    "id": "451647",
                    "created": "1997-11-27T00:00:00+00:00",
                    "metadata": {
                        "titles": [{"title": "The Large N limit of superconformal field theories"}],
                        "authors": [{"full_name": "Maldacena, Juan Martin", "recid": 1001}],
                        "arxiv_eprints": [{"value": "hep-th/9711200", "categories": ["hep-th"]}],
                        "citation_count": 21000,
                        "texkeys": ["Maldacena:1997re"]
                    }
                }]
            }
        });
        let res = parse_inspire_literature_response(
            &lit_json,
            "https://inspirehep.net/api/literature",
        );
        assert_eq!(res.papers.len(), 1);
        assert_eq!(res.papers[0].id, "hep-th/9711200");
        assert_eq!(res.papers[0].authors[0], "Juan Martin Maldacena");
        assert_eq!(res.papers[0].citation_count, Some(21000));
        assert_eq!(res.papers[0].texkey.as_deref(), Some("Maldacena:1997re"));

        let jobs_json = serde_json::json!({
            "hits": {
                "total": { "value": 1 },
                "hits": [{
                    "id": "2750001",
                    "metadata": {
                        "position": "Postdoctoral Researcher in Quantum Gravity",
                        "institutions": [{"value": "CERN"}],
                        "ranks": ["POSTDOC"],
                        "regions": ["Europe"],
                        "status": "open",
                        "deadline_date": "2026-12-31",
                        "arxiv_categories": ["hep-th"],
                        "description": "<p>Join the theory group.</p>",
                        "urls": [{"value": "https://careers.cern/apply"}],
                        "contact_details": [{"name": "Chair", "email": "chair@cern.ch"}]
                    }
                }]
            }
        });
        let jres = parse_inspire_jobs_response(&jobs_json, "https://inspirehep.net/api/jobs");
        assert_eq!(jres.total_results, 1);
        assert_eq!(jres.jobs[0].institutions, vec!["CERN"]);
        assert_eq!(jres.jobs[0].contacts[0].email.as_deref(), Some("chair@cern.ch"));
    }
}
