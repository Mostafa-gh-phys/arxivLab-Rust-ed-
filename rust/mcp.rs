use std::convert::Infallible;
use std::sync::Arc;
use std::time::Instant;

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::sync::{broadcast, RwLock};
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::StreamExt;

use crate::arxiv::{
    download_paper_pdf_bytes, fetch_paper_by_id, fetch_paper_readable_content, normalize_arxiv_id,
    search_arxiv,
};
use crate::citations::{paper_to_bibtex, papers_to_bibtex_collection};
use crate::inspire::lookup_inspire_metadata_for_arxiv;
use crate::models::{
    app_version, ArxivSearchField, ArxivSearchParams, McpActivityEntry, McpConfig,
    McpPermissionMode, SavedPaper,
};
use crate::storage::{
    append_mcp_activity, read_config, read_library, upsert_saved_paper, write_cached_pdf,
    StoragePaths,
};
use crate::zotero::push_papers_to_zotero;

pub struct McpToolDescriptor {
    pub name: &'static str,
    pub description: &'static str,
    pub requires_write: bool,
    pub input_schema: fn() -> Value,
}

pub fn all_mcp_tools() -> Vec<McpToolDescriptor> {
    vec![
        McpToolDescriptor {
            name: "search_arxiv",
            description: "Search arxiv.org directly by keyword, date range (YYYY-MM-DD), and arXiv categories such as hep-th, gr-qc, quant-ph, or cs.AI.",
            requires_write: false,
            input_schema: || json!({
                "type": "object",
                "properties": {
                    "query": { "type": "string", "description": "Search keywords, title terms, author name, or arXiv ID." },
                    "field": { "type": "string", "enum": ["all", "ti", "au", "abs", "id"] },
                    "categories": { "type": "array", "items": { "type": "string" } },
                    "date_from": { "type": "string", "description": "YYYY-MM-DD" },
                    "date_to": { "type": "string", "description": "YYYY-MM-DD" },
                    "max_results": { "type": "number" }
                }
            }),
        },
        McpToolDescriptor {
            name: "read_paper",
            description: "Read full metadata, abstract, links, and extracted HTML/full-text sections for an arXiv paper ID.",
            requires_write: false,
            input_schema: || json!({
                "type": "object",
                "properties": {
                    "arxiv_id": { "type": "string" },
                    "include_full_text": { "type": "boolean" }
                },
                "required": ["arxiv_id"]
            }),
        },
        McpToolDescriptor {
            name: "save_paper",
            description: "Save an arXiv paper to the local library (and optionally push to Zotero or cache PDF).",
            requires_write: true,
            input_schema: || json!({
                "type": "object",
                "properties": {
                    "arxiv_id": { "type": "string" },
                    "tags": { "type": "array", "items": { "type": "string" } },
                    "notes": { "type": "string" },
                    "sync_zotero": { "type": "boolean" },
                    "download_pdf": { "type": "boolean" }
                },
                "required": ["arxiv_id"]
            }),
        },
        McpToolDescriptor {
            name: "list_saved_papers",
            description: "List papers saved in the local Linux library, optionally filtered by category or tag.",
            requires_write: false,
            input_schema: || json!({
                "type": "object",
                "properties": {
                    "category": { "type": "string" },
                    "tag": { "type": "string" }
                }
            }),
        },
        McpToolDescriptor {
            name: "export_bibtex",
            description: "Generate clean BibTeX citation entries for one arXiv ID or all saved papers.",
            requires_write: false,
            input_schema: || json!({
                "type": "object",
                "properties": {
                    "arxiv_id": { "type": "string" }
                }
            }),
        },
    ]
}

pub fn get_allowed_mcp_tools(mode: McpPermissionMode) -> Vec<McpToolDescriptor> {
    all_mcp_tools()
        .into_iter()
        .filter(|t| mode != McpPermissionMode::ReadOnly || !t.requires_write)
        .collect()
}

pub fn is_mcp_tool_allowed(tool_name: &str, mode: McpPermissionMode) -> bool {
    all_mcp_tools()
        .iter()
        .any(|t| t.name == tool_name && (mode != McpPermissionMode::ReadOnly || !t.requires_write))
}

pub fn build_local_stdio_client_config(binary_path: &str) -> String {
    serde_json::to_string_pretty(&json!({
        "mcpServers": {
            "arxivlab": {
                "command": binary_path,
                "args": ["--mcp-stdio"]
            }
        }
    }))
    .unwrap_or_default()
}

pub fn build_online_http_client_config(cfg: &McpConfig) -> String {
    let base = format!("http://127.0.0.1:{}", cfg.port);
    let mut headers = serde_json::Map::new();
    if cfg.require_bearer_token && !cfg.bearer_token.is_empty() {
        headers.insert(
            "Authorization".to_string(),
            Value::String(format!("Bearer {}", cfg.bearer_token)),
        );
    }
    let mut http_entry = serde_json::Map::new();
    http_entry.insert("type".to_string(), Value::String("streamable-http".to_string()));
    http_entry.insert("url".to_string(), Value::String(format!("{base}/mcp")));
    if !headers.is_empty() {
        http_entry.insert("headers".to_string(), Value::Object(headers.clone()));
    }

    let mut sse_entry = serde_json::Map::new();
    sse_entry.insert("type".to_string(), Value::String("sse".to_string()));
    sse_entry.insert("url".to_string(), Value::String(format!("{base}/mcp/sse")));
    if !headers.is_empty() {
        sse_entry.insert("headers".to_string(), Value::Object(headers));
    }

    serde_json::to_string_pretty(&json!({
        "mcpServers": {
            "arxivlab_remote": Value::Object(http_entry),
            "arxivlab_sse": Value::Object(sse_entry),
        }
    }))
    .unwrap_or_default()
}

pub async fn handle_mcp_json_rpc(
    req: &Value,
    transport: &str,
    paths: &StoragePaths,
) -> Option<Value> {
    let started = Instant::now();
    let id = req.get("id").cloned().unwrap_or(Value::Null);
    let method = req["method"].as_str().unwrap_or("");
    let params = req.get("params").cloned().unwrap_or_else(|| json!({}));
    let cfg = read_config(paths);
    let mcp_cfg = &cfg.mcp;

    let log = |status: &str, summary: String, tool_name: Option<String>| {
        append_mcp_activity(
            paths,
            McpActivityEntry {
                id: uuid::Uuid::new_v4().to_string(),
                timestamp: chrono::Utc::now().to_rfc3339(),
                transport: transport.to_string(),
                method: method.to_string(),
                tool_name,
                status: status.to_string(),
                summary,
                duration_ms: started.elapsed().as_millis().max(1) as u64,
            },
        );
    };

    if method == "notifications/initialized" || method == "notifications/cancelled" {
        return None;
    }
    if method == "ping" {
        return Some(json!({ "jsonrpc": "2.0", "id": id, "result": {} }));
    }
    if method == "initialize" {
        log("ok", format!("Initialized MCP session ({:?})", mcp_cfg.permission_mode), None);
        return Some(json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": {
                "protocolVersion": "2024-11-05",
                "capabilities": {
                    "tools": { "listChanged": false },
                    "resources": { "subscribe": false, "listChanged": false }
                },
                "serverInfo": {
                    "name": "arxivlab-mcp",
                    "version": app_version()
                }
            }
        }));
    }

    if method == "tools/list" {
        let tools: Vec<Value> = get_allowed_mcp_tools(mcp_cfg.permission_mode)
            .into_iter()
            .map(|t| {
                json!({
                    "name": t.name,
                    "description": t.description,
                    "inputSchema": (t.input_schema)()
                })
            })
            .collect();
        log("ok", format!("Listed {} allowed tools", tools.len()), None);
        return Some(json!({ "jsonrpc": "2.0", "id": id, "result": { "tools": tools } }));
    }

    if method == "resources/list" {
        let saved = read_library(paths);
        let mut resources = vec![json!({
            "uri": "arxiv://library",
            "name": "Saved Linux Paper Library",
            "description": format!("Index of {} saved arXiv papers on disk.", saved.len()),
            "mimeType": "application/json"
        })];
        for p in saved.iter().take(25) {
            resources.push(json!({
                "uri": format!("arxiv://paper/{}", p.paper.id),
                "name": p.paper.title,
                "description": format!("{} · {}", p.paper.primary_category, p.paper.authors.iter().take(2).cloned().collect::<Vec<_>>().join(", ")),
                "mimeType": "application/json"
            }));
        }
        log("ok", format!("Listed {} resources", resources.len()), None);
        return Some(json!({ "jsonrpc": "2.0", "id": id, "result": { "resources": resources } }));
    }

    if method == "resources/read" {
        let uri = params["uri"].as_str().unwrap_or("");
        let saved = read_library(paths);
        if uri == "arxiv://library" {
            let text = serde_json::to_string_pretty(&saved).unwrap_or_default();
            return Some(json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": { "contents": [{ "uri": uri, "mimeType": "application/json", "text": text }] }
            }));
        }
        if let Some(raw_id) = uri.strip_prefix("arxiv://paper/") {
            let clean = normalize_arxiv_id(raw_id);
            if let Some(found) = saved.into_iter().find(|p| p.paper.id == clean) {
                let text = serde_json::to_string_pretty(&found).unwrap_or_default();
                return Some(json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": { "contents": [{ "uri": uri, "mimeType": "application/json", "text": text }] }
                }));
            }
        }
        return Some(json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": { "code": -32602, "message": format!("Resource not found: {uri}") }
        }));
    }

    if method == "tools/call" {
        let tool_name = params["name"].as_str().unwrap_or("");
        let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));

        if !is_mcp_tool_allowed(tool_name, mcp_cfg.permission_mode) {
            log("denied", format!("Blocked '{tool_name}' in read-only mode"), Some(tool_name.to_string()));
            return Some(json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": { "code": -32601, "message": format!("Tool '{tool_name}' is not permitted in current MCP permission mode.") }
            }));
        }

        let tool_res: Result<Value, String> = match tool_name {
            "search_arxiv" => {
                let categories: Vec<String> = args["categories"]
                    .as_array()
                    .map(|a| a.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect())
                    .unwrap_or_default();
                let search_params = ArxivSearchParams {
                    query: args["query"].as_str().unwrap_or("").to_string(),
                    field: ArxivSearchField::from_code(args["field"].as_str().unwrap_or("all")),
                    categories,
                    date_from: args["date_from"].as_str().unwrap_or("").to_string(),
                    date_to: args["date_to"].as_str().unwrap_or("").to_string(),
                    max_results: args["max_results"].as_u64().unwrap_or(10).clamp(1, 30) as usize,
                    ..Default::default()
                };
                match search_arxiv(&search_params, &cfg.network).await {
                    Ok(res) => Ok(json!({
                        "totalResults": res.total_results,
                        "papers": res.papers
                    })),
                    Err(e) => Err(e),
                }
            }
            "read_paper" => {
                let arxiv_id = args["arxiv_id"].as_str().unwrap_or("");
                let include_ft = args["include_full_text"].as_bool().unwrap_or(true);
                match fetch_paper_by_id(arxiv_id, &cfg.network).await {
                    Ok(paper) => {
                        let mut excerpt = None;
                        let mut source_label = None;
                        if include_ft {
                            if let Ok((src, text)) = fetch_paper_readable_content(&paper, &cfg.network).await {
                                source_label = Some(src);
                                excerpt = Some(text.chars().take(12000).collect::<String>());
                            }
                        }
                        Ok(json!({
                            "paper": paper,
                            "fullTextSource": source_label,
                            "fullText": excerpt,
                        }))
                    }
                    Err(e) => Err(e),
                }
            }
            "save_paper" => {
                let arxiv_id = args["arxiv_id"].as_str().unwrap_or("");
                let tags: Vec<String> = args["tags"]
                    .as_array()
                    .map(|a| a.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect())
                    .unwrap_or_default();
                let notes = args["notes"].as_str().unwrap_or("").to_string();
                let download_pdf = args["download_pdf"].as_bool().unwrap_or(false);
                let sync_zotero = args["sync_zotero"].as_bool().unwrap_or(false);

                match fetch_paper_by_id(arxiv_id, &cfg.network).await {
                    Ok(mut paper) => {
                        if let Some((doc_types, iid, iurl, cites, texkey)) =
                            lookup_inspire_metadata_for_arxiv(&paper.id, &cfg.network).await
                        {
                            if !doc_types.is_empty() {
                                paper.document_types = Some(doc_types);
                            }
                            paper.inspire_id = iid;
                            paper.inspire_url = iurl;
                            paper.citation_count = cites;
                            paper.texkey = texkey;
                        }
                        let mut saved = SavedPaper::from_paper(paper);
                        saved.tags = tags;
                        saved.notes = notes;
                        if download_pdf {
                            if let Ok(bytes) = download_paper_pdf_bytes(&saved.paper.id, &cfg.network).await {
                                if write_cached_pdf(paths, &saved.paper.id, &bytes).is_ok() {
                                    saved.pdf_cached = Some(true);
                                    saved.pdf_size_bytes = Some(bytes.len() as u64);
                                }
                            }
                        }
                        if sync_zotero && mcp_cfg.allow_zotero_push_from_agent {
                            let zres = push_papers_to_zotero(&cfg.zotero, std::slice::from_ref(&saved), &cfg.network).await;
                            if let Some(k) = zres.item_keys.get(&saved.paper.id) {
                                saved.zotero_item_key = Some(k.clone());
                                saved.zotero_synced_at = Some(chrono::Utc::now().to_rfc3339());
                            }
                        }
                        let pid = saved.paper.id.clone();
                        match upsert_saved_paper(paths, saved) {
                            Ok(_) => Ok(json!({ "saved": true, "id": pid })),
                            Err(e) => Err(e),
                        }
                    }
                    Err(e) => Err(e),
                }
            }
            "list_saved_papers" => {
                let cat_filter = args["category"].as_str().unwrap_or("").trim().to_lowercase();
                let tag_filter = args["tag"].as_str().unwrap_or("").trim().to_lowercase();
                let saved = read_library(paths);
                let filtered: Vec<SavedPaper> = saved
                    .into_iter()
                    .filter(|p| {
                        if !cat_filter.is_empty()
                            && !p.paper.categories.iter().any(|c| c.to_lowercase() == cat_filter)
                        {
                            return false;
                        }
                        if !tag_filter.is_empty()
                            && !p.tags.iter().any(|t| t.to_lowercase() == tag_filter)
                        {
                            return false;
                        }
                        true
                    })
                    .collect();
                Ok(json!({ "count": filtered.len(), "papers": filtered }))
            }
            "export_bibtex" => {
                let target_id = args["arxiv_id"].as_str().unwrap_or("").trim();
                if !target_id.is_empty() {
                    let clean = normalize_arxiv_id(target_id);
                    let saved = read_library(paths);
                    if let Some(found) = saved.into_iter().find(|p| p.paper.id == clean) {
                        Ok(json!({ "bibtex": paper_to_bibtex(&found.paper) }))
                    } else {
                        match fetch_paper_by_id(&clean, &cfg.network).await {
                            Ok(p) => Ok(json!({ "bibtex": paper_to_bibtex(&p) })),
                            Err(e) => Err(e),
                        }
                    }
                } else {
                    let papers: Vec<_> = read_library(paths).into_iter().map(|s| s.paper).collect();
                    Ok(json!({ "bibtex": papers_to_bibtex_collection(&papers) }))
                }
            }
            _ => Err(format!("Unknown MCP tool '{tool_name}'")),
        };

        return match tool_res {
            Ok(data) => {
                log("ok", format!("Executed {tool_name}"), Some(tool_name.to_string()));
                Some(json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": {
                        "content": [{
                            "type": "text",
                            "text": serde_json::to_string_pretty(&data).unwrap_or_default()
                        }]
                    }
                }))
            }
            Err(err) => {
                log("error", format!("{tool_name}: {err}"), Some(tool_name.to_string()));
                Some(json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": {
                        "isError": true,
                        "content": [{ "type": "text", "text": err }]
                    }
                }))
            }
        };
    }

    Some(json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": { "code": -32601, "message": format!("Method '{method}' not found") }
    }))
}

pub async fn run_stdio_server() -> Result<(), Box<dyn std::error::Error>> {
    let paths = StoragePaths::discover();
    let stdin = tokio::io::stdin();
    let mut stdout = tokio::io::stdout();
    let mut lines = BufReader::new(stdin).lines();

    while let Ok(Some(line)) = lines.next_line().await {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let response = match serde_json::from_str::<Value>(trimmed) {
            Ok(req) => handle_mcp_json_rpc(&req, "stdio", &paths).await,
            Err(e) => Some(json!({
                "jsonrpc": "2.0",
                "id": Value::Null,
                "error": { "code": -32700, "message": format!("Parse error: {e}") }
            })),
        };
        if let Some(resp) = response {
            let out = format!("{}\n", serde_json::to_string(&resp)?);
            stdout.write_all(out.as_bytes()).await?;
            stdout.flush().await?;
        }
    }
    Ok(())
}

#[derive(Clone)]
struct McpHttpState {
    paths: StoragePaths,
    sse_tx: broadcast::Sender<String>,
    runtime_port: Arc<RwLock<u16>>,
}

fn check_bearer(headers: &HeaderMap, cfg: &McpConfig) -> bool {
    if !cfg.require_bearer_token {
        return true;
    }
    let Some(auth) = headers.get("authorization").and_then(|v| v.to_str().ok()) else {
        return false;
    };
    auth.strip_prefix("Bearer ").map(|t| t.trim()) == Some(cfg.bearer_token.trim())
}

async fn http_mcp_post(
    State(state): State<McpHttpState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> (StatusCode, Json<Value>) {
    let cfg = read_config(&state.paths);
    if !check_bearer(&headers, &cfg.mcp) {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({
                "jsonrpc": "2.0",
                "id": Value::Null,
                "error": { "code": -32001, "message": "Missing or invalid Bearer token." }
            })),
        );
    }
    match handle_mcp_json_rpc(&body, "http", &state.paths).await {
        Some(resp) => (StatusCode::OK, Json(resp)),
        None => (StatusCode::ACCEPTED, Json(json!({ "ok": true }))),
    }
}

async fn http_mcp_sse(
    State(state): State<McpHttpState>,
    headers: HeaderMap,
) -> Result<Sse<impl futures_util::Stream<Item = Result<Event, Infallible>>>, StatusCode> {
    let cfg = read_config(&state.paths);
    if !check_bearer(&headers, &cfg.mcp) {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let port = *state.runtime_port.read().await;
    let endpoint_event = Event::default()
        .event("endpoint")
        .data(format!("http://127.0.0.1:{port}/mcp/messages"));
    let rx = state.sse_tx.subscribe();
    let stream = futures_util::stream::once(async move { Ok(endpoint_event) }).chain(
        BroadcastStream::new(rx).filter_map(|res| match res {
            Ok(msg) => Some(Ok(Event::default().event("message").data(msg))),
            Err(_) => None,
        }),
    );
    Ok(Sse::new(stream).keep_alive(KeepAlive::default()))
}

async fn http_mcp_messages(
    State(state): State<McpHttpState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> (StatusCode, Json<Value>) {
    let cfg = read_config(&state.paths);
    if !check_bearer(&headers, &cfg.mcp) {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "Unauthorized" })),
        );
    }
    if let Some(resp) = handle_mcp_json_rpc(&body, "sse", &state.paths).await {
        let _ = state.sse_tx.send(serde_json::to_string(&resp).unwrap_or_default());
        (StatusCode::ACCEPTED, Json(resp))
    } else {
        (StatusCode::ACCEPTED, Json(json!({ "ok": true })))
    }
}

pub fn spawn_embedded_mcp_server(rt: &tokio::runtime::Handle, paths: StoragePaths, port: u16) {
    let (sse_tx, _) = broadcast::channel(64);
    let state = McpHttpState {
        paths,
        sse_tx,
        runtime_port: Arc::new(RwLock::new(port)),
    };
    rt.spawn(async move {
        let app = Router::new()
            .route("/mcp", post(http_mcp_post))
            .route("/mcp/sse", get(http_mcp_sse))
            .route("/mcp/messages", post(http_mcp_messages))
            .with_state(state);
        let addr = format!("127.0.0.1:{port}");
        if let Ok(listener) = tokio::net::TcpListener::bind(&addr).await {
            let _ = axum::serve(listener, app).await;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_only_mode_blocks_write_tools() {
        let ro_tools = get_allowed_mcp_tools(McpPermissionMode::ReadOnly);
        assert!(ro_tools.iter().all(|t| !t.requires_write));
        assert!(!is_mcp_tool_allowed("save_paper", McpPermissionMode::ReadOnly));
        assert!(is_mcp_tool_allowed("save_paper", McpPermissionMode::ReadSave));
        assert!(is_mcp_tool_allowed("search_arxiv", McpPermissionMode::ReadOnly));
    }

    #[tokio::test]
    async fn handles_mcp_initialize_and_tools_list() {
        let tmp = std::env::temp_dir().join(format!("axl_mcp_test_{}", uuid::Uuid::new_v4()));
        std::env::set_var("ARXIVLAB_DATA_DIR", &tmp);
        let paths = StoragePaths::discover();
        let init_req = json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize" });
        let init_res = handle_mcp_json_rpc(&init_req, "sandbox", &paths).await.unwrap();
        assert_eq!(init_res["result"]["serverInfo"]["name"], "arxivlab-mcp");

        let list_req = json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" });
        let list_res = handle_mcp_json_rpc(&list_req, "sandbox", &paths).await.unwrap();
        assert_eq!(list_res["result"]["tools"].as_array().unwrap().len(), 5);
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
