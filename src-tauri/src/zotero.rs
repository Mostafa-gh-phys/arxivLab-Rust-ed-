use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::citations::paper_to_zotero_item;
use crate::models::{NetworkConfig, SavedPaper, ZoteroCollection, ZoteroConfig, ZoteroConnectionMode};
use crate::network::{build_http_client, DnsTarget};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZoteroVerifyResult {
    pub ok: bool,
    pub message: String,
    pub collections: Vec<ZoteroCollection>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZoteroFailedItem {
    pub id: String,
    pub error: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZoteroSyncResult {
    pub ok: bool,
    pub synced_count: usize,
    pub failed_count: usize,
    pub item_keys: HashMap<String, String>,
    pub synced_ids: Vec<String>,
    pub failed: Vec<ZoteroFailedItem>,
    pub message: String,
}

pub async fn verify_zotero_connection(
    cfg: &ZoteroConfig,
    network: &NetworkConfig,
) -> ZoteroVerifyResult {
    let client = match build_http_client(network, DnsTarget::Zotero, 15) {
        Ok(c) => c,
        Err(e) => {
            return ZoteroVerifyResult {
                ok: false,
                message: e,
                collections: Vec::new(),
            };
        }
    };

    match cfg.mode {
        ZoteroConnectionMode::LocalDesktop => {
            let base = cfg.local_endpoint.trim().trim_end_matches('/');
            let probe_url = format!("{base}/api/users/0/items?limit=1");
            let connector_url = format!("{base}/connector/ping");
            if let Ok(res) = client
                .get(&probe_url)
                .header("Zotero-API-Version", "3")
                .send()
                .await
            {
                if res.status().is_success() {
                    let collections = fetch_collections_from_url(
                        &client,
                        &format!("{base}/api/users/0/collections"),
                        None,
                    )
                    .await;
                    return ZoteroVerifyResult {
                        ok: true,
                        message: format!("Connected to Zotero Desktop Local API at {base}."),
                        collections,
                    };
                }
            }
            if let Ok(res) = client
                .get(&connector_url)
                .header("Zotero-Allowed-Request", "true")
                .send()
                .await
            {
                if res.status().is_success() {
                    return ZoteroVerifyResult {
                        ok: true,
                        message: format!("Connected to local Zotero Desktop at {base}."),
                        collections: Vec::new(),
                    };
                }
            }
            ZoteroVerifyResult {
                ok: false,
                message: format!(
                    "Could not reach Zotero Desktop at {base}. Make sure Zotero is running."
                ),
                collections: Vec::new(),
            }
        }
        ZoteroConnectionMode::WebApi => {
            let uid = cfg.user_id.trim();
            let key = cfg.api_key.trim();
            if uid.is_empty() || key.is_empty() {
                return ZoteroVerifyResult {
                    ok: false,
                    message: "Zotero User ID and API Key are required for Web API v3.".to_string(),
                    collections: Vec::new(),
                };
            }
            let url = format!("https://api.zotero.org/users/{uid}/collections?limit=50");
            match client
                .get(&url)
                .header("Zotero-API-Key", key)
                .header("Zotero-API-Version", "3")
                .send()
                .await
            {
                Ok(res) if res.status().is_success() => {
                    let raw: serde_json::Value = res.json().await.unwrap_or_default();
                    let collections = parse_collections(&raw);
                    ZoteroVerifyResult {
                        ok: true,
                        message: format!(
                            "Verified Zotero Web API v3 ({} collection(s) loaded).",
                            collections.len()
                        ),
                        collections,
                    }
                }
                Ok(res) => ZoteroVerifyResult {
                    ok: false,
                    message: format!("Zotero Web API returned HTTP {}.", res.status()),
                    collections: Vec::new(),
                },
                Err(e) => ZoteroVerifyResult {
                    ok: false,
                    message: format!("Zotero Web API connection failed: {e}"),
                    collections: Vec::new(),
                },
            }
        }
    }
}

async fn fetch_collections_from_url(
    client: &reqwest::Client,
    url: &str,
    api_key: Option<&str>,
) -> Vec<ZoteroCollection> {
    let mut req = client.get(url).header("Zotero-API-Version", "3");
    if let Some(k) = api_key {
        req = req.header("Zotero-API-Key", k);
    }
    let Ok(res) = req.send().await else {
        return Vec::new();
    };
    if !res.status().is_success() {
        return Vec::new();
    }
    let raw: serde_json::Value = res.json().await.unwrap_or_default();
    parse_collections(&raw)
}

fn parse_collections(raw: &serde_json::Value) -> Vec<ZoteroCollection> {
    let Some(arr) = raw.as_array() else {
        return Vec::new();
    };
    arr.iter()
        .filter_map(|item| {
            let key = item["key"]
                .as_str()
                .or_else(|| item["data"]["key"].as_str())?
                .to_string();
            let name = item["data"]["name"]
                .as_str()
                .unwrap_or("Untitled Collection")
                .to_string();
            let num_items = item["meta"]["numItems"].as_u64().map(|n| n as usize);
            Some(ZoteroCollection {
                key,
                name,
                num_items,
            })
        })
        .collect()
}

pub async fn push_papers_to_zotero(
    cfg: &ZoteroConfig,
    papers: &[SavedPaper],
    network: &NetworkConfig,
) -> ZoteroSyncResult {
    if papers.is_empty() {
        return ZoteroSyncResult {
            ok: false,
            synced_count: 0,
            failed_count: 0,
            item_keys: HashMap::new(),
            synced_ids: Vec::new(),
            failed: Vec::new(),
            message: "No papers selected to sync.".to_string(),
        };
    }

    let client = match build_http_client(network, DnsTarget::Zotero, 25) {
        Ok(c) => c,
        Err(e) => {
            return ZoteroSyncResult {
                ok: false,
                synced_count: 0,
                failed_count: papers.len(),
                item_keys: HashMap::new(),
                synced_ids: Vec::new(),
                failed: papers
                    .iter()
                    .map(|p| ZoteroFailedItem {
                        id: p.paper.id.clone(),
                        error: e.clone(),
                    })
                    .collect(),
                message: e,
            };
        }
    };

    let collection_keys: Vec<String> = if cfg.default_collection_key.trim().is_empty() {
        Vec::new()
    } else {
        vec![cfg.default_collection_key.trim().to_string()]
    };

    match cfg.mode {
        ZoteroConnectionMode::LocalDesktop => {
            let base = cfg.local_endpoint.trim().trim_end_matches('/');
            let endpoint = format!("{base}/connector/saveItems");
            let items: Vec<serde_json::Value> = papers
                .iter()
                .map(|sp| {
                    let mut v = paper_to_zotero_item(&sp.paper, &sp.tags, &[], &["arxivlab".into()]);
                    if let Some(obj) = v.as_object_mut() {
                        obj.remove("collections");
                        let cid = if sp.paper.id.starts_with("inspire:") {
                            sp.paper.id.clone()
                        } else {
                            format!("arxiv:{}", sp.paper.id)
                        };
                        obj.insert("id".into(), serde_json::Value::String(cid));
                    }
                    v
                })
                .collect();
            let session_id = format!("arxivlab-{}", uuid::Uuid::new_v4().simple());
            let body = serde_json::json!({
                "sessionID": session_id,
                "uri": papers[0].paper.abs_url,
                "items": items,
            });
            match client
                .post(&endpoint)
                .header("Zotero-Allowed-Request", "true")
                .json(&body)
                .send()
                .await
            {
                Ok(res) if res.status().is_success() => {
                    let mut item_keys = HashMap::new();
                    let mut synced_ids = Vec::new();
                    for p in papers {
                        item_keys.insert(p.paper.id.clone(), format!("local:{}", p.paper.id));
                        synced_ids.push(p.paper.id.clone());
                    }
                    ZoteroSyncResult {
                        ok: true,
                        synced_count: papers.len(),
                        failed_count: 0,
                        item_keys,
                        synced_ids,
                        failed: Vec::new(),
                        message: format!("Sent {} paper(s) to local Zotero Desktop.", papers.len()),
                    }
                }
                Ok(res) => {
                    let msg = format!("Zotero Connector returned HTTP {}.", res.status());
                    ZoteroSyncResult {
                        ok: false,
                        synced_count: 0,
                        failed_count: papers.len(),
                        item_keys: HashMap::new(),
                        synced_ids: Vec::new(),
                        failed: papers
                            .iter()
                            .map(|p| ZoteroFailedItem {
                                id: p.paper.id.clone(),
                                error: msg.clone(),
                            })
                            .collect(),
                        message: msg,
                    }
                }
                Err(e) => {
                    let msg = format!("Zotero Desktop request failed: {e}");
                    ZoteroSyncResult {
                        ok: false,
                        synced_count: 0,
                        failed_count: papers.len(),
                        item_keys: HashMap::new(),
                        synced_ids: Vec::new(),
                        failed: papers
                            .iter()
                            .map(|p| ZoteroFailedItem {
                                id: p.paper.id.clone(),
                                error: msg.clone(),
                            })
                            .collect(),
                        message: msg,
                    }
                }
            }
        }
        ZoteroConnectionMode::WebApi => {
            let uid = cfg.user_id.trim();
            let key = cfg.api_key.trim();
            if uid.is_empty() || key.is_empty() {
                let msg = "Configure Zotero User ID and API Key first.".to_string();
                return ZoteroSyncResult {
                    ok: false,
                    synced_count: 0,
                    failed_count: papers.len(),
                    item_keys: HashMap::new(),
                    synced_ids: Vec::new(),
                    failed: papers
                        .iter()
                        .map(|p| ZoteroFailedItem {
                            id: p.paper.id.clone(),
                            error: msg.clone(),
                        })
                        .collect(),
                    message: msg,
                };
            }
            let endpoint = format!("https://api.zotero.org/users/{uid}/items");
            let payload: Vec<serde_json::Value> = papers
                .iter()
                .map(|sp| paper_to_zotero_item(&sp.paper, &sp.tags, &collection_keys, &["arxivlab".into()]))
                .collect();
            match client
                .post(&endpoint)
                .header("Zotero-API-Key", key)
                .header("Zotero-API-Version", "3")
                .json(&payload)
                .send()
                .await
            {
                Ok(res) if res.status().is_success() => {
                    let json: serde_json::Value = res.json().await.unwrap_or_default();
                    let mut item_keys = HashMap::new();
                    let mut synced_ids = Vec::new();
                    if let Some(succ) = json["successful"].as_object() {
                        for (idx_str, created) in succ {
                            if let (Ok(idx), Some(item_key)) =
                                (idx_str.parse::<usize>(), created["key"].as_str())
                            {
                                if let Some(p) = papers.get(idx) {
                                    item_keys.insert(p.paper.id.clone(), item_key.to_string());
                                    synced_ids.push(p.paper.id.clone());
                                }
                            }
                        }
                    }
                    let mut failed = Vec::new();
                    if let Some(failed_obj) = json["failed"].as_object() {
                        for (idx_str, err_val) in failed_obj {
                            if let Ok(idx) = idx_str.parse::<usize>() {
                                if let Some(p) = papers.get(idx) {
                                    let err_msg = err_val["message"]
                                        .as_str()
                                        .unwrap_or("Zotero item validation error")
                                        .to_string();
                                    failed.push(ZoteroFailedItem {
                                        id: p.paper.id.clone(),
                                        error: err_msg,
                                    });
                                }
                            }
                        }
                    }
                    let synced_count = item_keys.len();
                    let failed_count = if failed.is_empty() {
                        papers.len().saturating_sub(synced_count)
                    } else {
                        failed.len()
                    };
                    ZoteroSyncResult {
                        ok: synced_count > 0,
                        synced_count,
                        failed_count,
                        item_keys,
                        synced_ids,
                        failed,
                        message: if failed_count == 0 {
                            format!("Synced {synced_count} paper(s) to Zotero Cloud.")
                        } else {
                            format!("Synced {synced_count}, failed {failed_count}.")
                        },
                    }
                }
                Ok(res) => {
                    let msg = format!("Zotero Web API returned HTTP {}.", res.status());
                    ZoteroSyncResult {
                        ok: false,
                        synced_count: 0,
                        failed_count: papers.len(),
                        item_keys: HashMap::new(),
                        synced_ids: Vec::new(),
                        failed: papers
                            .iter()
                            .map(|p| ZoteroFailedItem {
                                id: p.paper.id.clone(),
                                error: msg.clone(),
                            })
                            .collect(),
                        message: msg,
                    }
                }
                Err(e) => {
                    let msg = format!("Zotero Web API request failed: {e}");
                    ZoteroSyncResult {
                        ok: false,
                        synced_count: 0,
                        failed_count: papers.len(),
                        item_keys: HashMap::new(),
                        synced_ids: Vec::new(),
                        failed: papers
                            .iter()
                            .map(|p| ZoteroFailedItem {
                                id: p.paper.id.clone(),
                                error: msg.clone(),
                            })
                            .collect(),
                        message: msg,
                    }
                }
            }
        }
    }
}
