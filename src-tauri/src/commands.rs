use std::sync::Arc;

use serde::{Deserialize, Serialize};
use tauri::ipc::Response;
use tauri::{AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder};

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
use crate::mcp::handle_mcp_json_rpc;
use crate::models::{
    app_version, AppConfig, ArxivBrowseSection, ArxivFeedScope, ArxivPaper, ArxivSearchParams,
    ArxivSearchResult, AuthorResolution, InspireJobsParams, InspireJobsResult,
    InspireLiteratureParams, InspireLiteratureResult, McpActivityEntry, PdfHighlight, SavedPaper,
};
use crate::network::{probe_dns_targets, DnsProbeResult};
use crate::storage::{
    cached_pdf_stats, delete_saved_paper, merge_library_papers, read_cached_pdf, read_config,
    read_library, read_mcp_activity, update_paper_annotations, upsert_saved_paper,
    write_cached_pdf, write_config, StoragePaths,
};
use crate::zotero::{push_papers_to_zotero, verify_zotero_connection, ZoteroSyncResult, ZoteroVerifyResult};

pub struct AppState {
    pub paths: Arc<StoragePaths>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfoDto {
    pub version: String,
    pub data_dir: String,
    pub pdfs_dir: String,
    pub cached_pdf_count: usize,
    pub cached_pdf_bytes: u64,
    pub executable_path: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReadableContentDto {
    pub source: String,
    pub text: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CloudActionResultDto {
    pub ok: bool,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub synced_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub added_count: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub papers: Option<Vec<SavedPaper>>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DnsProbeResponseDto {
    pub servers: Vec<String>,
    pub results: Vec<DnsProbeResult>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavePaperPayload {
    pub paper: ArxivPaper,
    pub tags: Option<Vec<String>>,
    pub notes: Option<String>,
    pub highlights: Option<Vec<PdfHighlight>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateAnnotationsPayload {
    pub id: String,
    pub tags: Option<Vec<String>>,
    pub notes: Option<String>,
    pub highlights: Option<Vec<PdfHighlight>>,
}

#[tauri::command]
pub fn get_app_info(state: State<'_, AppState>) -> AppInfoDto {
    let (count, bytes) = cached_pdf_stats(&state.paths);
    let exe = std::env::current_exe()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|_| "arxivlab".to_string());
    AppInfoDto {
        version: app_version().to_string(),
        data_dir: state.paths.data_dir.display().to_string(),
        pdfs_dir: state.paths.pdfs_dir.display().to_string(),
        cached_pdf_count: count,
        cached_pdf_bytes: bytes,
        executable_path: exe,
    }
}

#[tauri::command]
pub async fn cmd_search_arxiv(
    params: ArxivSearchParams,
    state: State<'_, AppState>,
) -> Result<ArxivSearchResult, String> {
    let cfg = read_config(&state.paths);
    search_arxiv(&params, &cfg.network).await
}

#[tauri::command]
pub async fn cmd_browse_arxiv_mailing(
    category: String,
    mode: ArxivFeedScope,
    section: ArxivBrowseSection,
    filter_text: String,
    max_results: usize,
    state: State<'_, AppState>,
) -> Result<ArxivSearchResult, String> {
    let cfg = read_config(&state.paths);
    browse_arxiv_mailing(&category, mode, section, &filter_text, max_results, &cfg.network).await
}

#[tauri::command]
pub async fn cmd_fetch_paper_by_id(
    raw_id: String,
    state: State<'_, AppState>,
) -> Result<ArxivPaper, String> {
    let cfg = read_config(&state.paths);
    let mut paper = fetch_paper_by_id(&raw_id, &cfg.network).await?;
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
    Ok(paper)
}

#[tauri::command]
pub async fn cmd_fetch_readable_content(
    paper: ArxivPaper,
    state: State<'_, AppState>,
) -> Result<ReadableContentDto, String> {
    let cfg = read_config(&state.paths);
    let (source, text) = fetch_paper_readable_content(&paper, &cfg.network).await?;
    Ok(ReadableContentDto { source, text })
}

#[tauri::command]
pub async fn cmd_fetch_paper_pdf_bytes(
    paper_id: String,
    force_reload: bool,
    state: State<'_, AppState>,
) -> Result<Response, String> {
    if !force_reload {
        if let Some(cached) = read_cached_pdf(&state.paths, &paper_id) {
            return Ok(Response::new(cached));
        }
    }
    let cfg = read_config(&state.paths);
    let bytes = download_paper_pdf_bytes(&paper_id, &cfg.network).await?;
    let _ = write_cached_pdf(&state.paths, &paper_id, &bytes);
    Ok(Response::new(bytes))
}

#[tauri::command]
pub async fn cmd_save_pdf_to_disk(
    paper_id: String,
    title: Option<String>,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let bytes = if let Some(cached) = read_cached_pdf(&state.paths, &paper_id) {
        cached
    } else {
        let cfg = read_config(&state.paths);
        let downloaded = download_paper_pdf_bytes(&paper_id, &cfg.network).await?;
        let _ = write_cached_pdf(&state.paths, &paper_id, &downloaded);
        downloaded
    };
    let suggested = build_safe_pdf_download_filename(&paper_id, title.as_deref());
    let file = rfd::AsyncFileDialog::new()
        .set_file_name(&suggested)
        .add_filter("PDF Document", &["pdf"])
        .save_file()
        .await;
    if let Some(handle) = file {
        let path = handle.path().to_path_buf();
        std::fs::write(&path, &bytes).map_err(|e| e.to_string())?;
        Ok(format!("Saved PDF to {}", path.display()))
    } else {
        Err("Save cancelled.".to_string())
    }
}

#[tauri::command]
pub async fn cmd_save_text_file(
    suggested_name: String,
    content: String,
) -> Result<String, String> {
    let file = rfd::AsyncFileDialog::new()
        .set_file_name(&suggested_name)
        .save_file()
        .await;
    if let Some(handle) = file {
        let path = handle.path().to_path_buf();
        std::fs::write(&path, content).map_err(|e| e.to_string())?;
        Ok(format!("Saved {}", path.display()))
    } else {
        Err("Save cancelled.".to_string())
    }
}

#[tauri::command]
pub async fn cmd_search_inspire_literature(
    params: InspireLiteratureParams,
    state: State<'_, AppState>,
) -> Result<InspireLiteratureResult, String> {
    let cfg = read_config(&state.paths);
    search_inspire_literature(&params, &cfg.network).await
}

#[tauri::command]
pub async fn cmd_search_inspire_jobs(
    params: InspireJobsParams,
    state: State<'_, AppState>,
) -> Result<InspireJobsResult, String> {
    let cfg = read_config(&state.paths);
    search_inspire_jobs(&params, &cfg.network).await
}

#[tauri::command]
pub async fn cmd_resolve_author_profiles(
    name: String,
    inspire_recid: Option<String>,
    state: State<'_, AppState>,
) -> Result<AuthorResolution, String> {
    let cfg = read_config(&state.paths);
    Ok(resolve_author_profiles(
        &name,
        inspire_recid.as_deref(),
        &cfg.network,
    )
    .await)
}

#[tauri::command]
pub fn cmd_get_library(state: State<'_, AppState>) -> Vec<SavedPaper> {
    read_library(&state.paths)
}

#[tauri::command]
pub fn cmd_upsert_saved_paper(
    payload: SavePaperPayload,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Vec<SavedPaper>, String> {
    let mut sp = SavedPaper::from_paper(payload.paper);
    if let Some(t) = payload.tags {
        sp.tags = t;
    }
    if let Some(n) = payload.notes {
        sp.notes = n;
    }
    if let Some(h) = payload.highlights {
        sp.highlights = Some(h);
    }
    let next = upsert_saved_paper(&state.paths, sp)?;
    let _ = app.emit("library-updated", ());
    Ok(next)
}

#[tauri::command]
pub fn cmd_update_paper_annotations(
    payload: UpdateAnnotationsPayload,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Vec<SavedPaper>, String> {
    let next = update_paper_annotations(
        &state.paths,
        &payload.id,
        payload.tags,
        payload.notes,
        payload.highlights,
    )?;
    let _ = app.emit("library-updated", ());
    Ok(next)
}

#[tauri::command]
pub fn cmd_delete_saved_paper(
    id: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Vec<SavedPaper>, String> {
    let next = delete_saved_paper(&state.paths, &id)?;
    let _ = app.emit("library-updated", ());
    Ok(next)
}

#[tauri::command]
pub fn cmd_merge_library_papers(
    papers: Vec<SavedPaper>,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<CloudActionResultDto, String> {
    let (merged, added) = merge_library_papers(&state.paths, papers)?;
    let _ = app.emit("library-updated", ());
    Ok(CloudActionResultDto {
        ok: true,
        message: format!("Merged {added} new paper(s); {} total in library.", merged.len()),
        synced_at: None,
        added_count: Some(added),
        papers: Some(merged),
    })
}

#[tauri::command]
pub fn cmd_get_config(state: State<'_, AppState>) -> AppConfig {
    read_config(&state.paths)
}

#[tauri::command]
pub fn cmd_save_config(
    config: AppConfig,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<AppConfig, String> {
    write_config(&state.paths, &config)?;
    let _ = app.emit("config-updated", ());
    Ok(config)
}

#[tauri::command]
pub async fn cmd_verify_zotero(
    config: Option<crate::models::ZoteroConfig>,
    state: State<'_, AppState>,
) -> Result<ZoteroVerifyResult, String> {
    let mut app_cfg = read_config(&state.paths);
    if let Some(zc) = config {
        app_cfg.zotero = zc;
        let _ = write_config(&state.paths, &app_cfg);
    }
    Ok(verify_zotero_connection(&app_cfg.zotero, &app_cfg.network).await)
}

#[tauri::command]
pub async fn cmd_push_to_zotero(
    papers: Vec<SavedPaper>,
    state: State<'_, AppState>,
) -> Result<ZoteroSyncResult, String> {
    let cfg = read_config(&state.paths);
    Ok(push_papers_to_zotero(&cfg.zotero, &papers, &cfg.network).await)
}

#[tauri::command]
pub async fn cmd_test_custom_cloud(
    cloud_cfg: crate::models::CustomCloudConfig,
    state: State<'_, AppState>,
) -> Result<CloudActionResultDto, String> {
    let mut app_cfg = read_config(&state.paths);
    app_cfg.cloud = cloud_cfg;
    let _ = write_config(&state.paths, &app_cfg);
    let (ok, message) = test_custom_cloud_connection(&app_cfg.cloud, &app_cfg.network).await;
    Ok(CloudActionResultDto {
        ok,
        message,
        synced_at: None,
        added_count: None,
        papers: None,
    })
}

#[tauri::command]
pub async fn cmd_push_custom_cloud(
    state: State<'_, AppState>,
) -> Result<CloudActionResultDto, String> {
    let mut cfg = read_config(&state.paths);
    let papers = read_library(&state.paths);
    let (synced_at, message) =
        push_library_to_custom_cloud(&cfg.cloud, &papers, &state.paths, &cfg.network).await?;
    cfg.cloud.last_synced_at = Some(synced_at.clone());
    let _ = write_config(&state.paths, &cfg);
    Ok(CloudActionResultDto {
        ok: true,
        message,
        synced_at: Some(synced_at),
        added_count: None,
        papers: None,
    })
}

#[tauri::command]
pub async fn cmd_pull_custom_cloud(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<CloudActionResultDto, String> {
    let cfg = read_config(&state.paths);
    let remote = pull_library_from_custom_cloud(&cfg.cloud, &cfg.network).await?;
    let (merged, added) = merge_library_papers(&state.paths, remote)?;
    let _ = app.emit("library-updated", ());
    Ok(CloudActionResultDto {
        ok: true,
        message: format!("Pulled & merged {added} new paper(s)."),
        synced_at: None,
        added_count: Some(added),
        papers: Some(merged),
    })
}

#[tauri::command]
pub async fn cmd_google_drive_sign_in(
    client_id: String,
    client_secret: String,
    state: State<'_, AppState>,
) -> Result<AppConfig, String> {
    let mut cfg = read_config(&state.paths);
    cfg.google_drive.client_id = client_id;
    cfg.google_drive.client_secret = client_secret;
    let (access_token, refresh_token, email) =
        google_drive_sign_in_loopback(&cfg.google_drive, &cfg.network).await?;
    cfg.google_drive.access_token = access_token;
    if !refresh_token.is_empty() {
        cfg.google_drive.refresh_token = refresh_token;
    }
    cfg.google_drive.user_email = email;
    write_config(&state.paths, &cfg)?;
    Ok(cfg)
}

#[tauri::command]
pub async fn cmd_google_drive_push(
    state: State<'_, AppState>,
) -> Result<CloudActionResultDto, String> {
    let mut cfg = read_config(&state.paths);
    let papers = read_library(&state.paths);
    let (synced_at, message) =
        push_library_to_google_drive(&cfg.google_drive.access_token, &papers, &cfg.network).await?;
    cfg.google_drive.last_synced_at = Some(synced_at.clone());
    let _ = write_config(&state.paths, &cfg);
    Ok(CloudActionResultDto {
        ok: true,
        message,
        synced_at: Some(synced_at),
        added_count: None,
        papers: None,
    })
}

#[tauri::command]
pub async fn cmd_google_drive_pull(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<CloudActionResultDto, String> {
    let cfg = read_config(&state.paths);
    let remote = pull_library_from_google_drive(&cfg.google_drive.access_token, &cfg.network).await?;
    let (merged, added) = merge_library_papers(&state.paths, remote)?;
    let _ = app.emit("library-updated", ());
    Ok(CloudActionResultDto {
        ok: true,
        message: format!("Pulled & merged {added} paper(s) from Google Drive."),
        synced_at: None,
        added_count: Some(added),
        papers: Some(merged),
    })
}

#[tauri::command]
pub async fn cmd_mcp_sandbox(
    req: serde_json::Value,
    state: State<'_, AppState>,
) -> Result<serde_json::Value, String> {
    handle_mcp_json_rpc(&req, "sandbox", &state.paths)
        .await
        .ok_or_else(|| "MCP notification produced no response.".to_string())
}

#[tauri::command]
pub fn cmd_get_mcp_activity(state: State<'_, AppState>) -> Vec<McpActivityEntry> {
    read_mcp_activity(&state.paths)
}

#[tauri::command]
pub async fn cmd_probe_dns(state: State<'_, AppState>) -> Result<DnsProbeResponseDto, String> {
    let cfg = read_config(&state.paths);
    let (servers, results) = probe_dns_targets(&cfg.network).await;
    Ok(DnsProbeResponseDto { servers, results })
}

#[tauri::command]
pub fn cmd_open_external_url(url: String) -> Result<(), String> {
    open::that(url).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn cmd_open_pdf_window(
    paper_id: String,
    paper_json: String,
    app: AppHandle,
) -> Result<(), String> {
    let safe_label: String = paper_id
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    let label = format!("pdf-{safe_label}");
    if let Some(existing) = app.get_webview_window(&label) {
        let _ = existing.set_focus();
        return Ok(());
    }
    let encoded_id = url::form_urlencoded::byte_serialize(paper_id.as_bytes()).collect::<String>();
    let encoded_paper =
        url::form_urlencoded::byte_serialize(paper_json.as_bytes()).collect::<String>();
    let route = format!("index.html?pdfPage=1&paperId={encoded_id}&paper={encoded_paper}");
    WebviewWindowBuilder::new(&app, label, WebviewUrl::App(route.into()))
        .title(format!("arXivLab PDF Reader — {paper_id}"))
        .inner_size(1160.0, 860.0)
        .min_inner_size(760.0, 560.0)
        .build()
        .map_err(|e| e.to_string())?;
    Ok(())
}
