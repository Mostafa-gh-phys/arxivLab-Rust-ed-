#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod arxiv;
mod citations;
mod cloud;
mod commands;
mod inspire;
mod mcp;
mod models;
mod network;
mod storage;
mod zotero;

use std::sync::Arc;

use commands::AppState;
use storage::{read_config, StoragePaths};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();

    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("arXivLab {}", models::app_version());
        return Ok(());
    }

    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!(
            "arXivLab {} — Research Workstation (Tauri v2 + Pure Rust)\n\
             \n\
             USAGE:\n\
               arxivlab                Launch the desktop workstation GUI\n\
               arxivlab --mcp-stdio    Run as a Model Context Protocol (MCP) stdio server\n\
               arxivlab --version      Print application version\n",
            models::app_version()
        );
        return Ok(());
    }

    if args.iter().any(|a| a == "--mcp-stdio") {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()?;
        rt.block_on(mcp::run_stdio_server())?;
        return Ok(());
    }

    let paths = Arc::new(StoragePaths::discover());
    let cfg = read_config(&paths);
    let mcp_port = if cfg.mcp.port == 0 { 3847 } else { cfg.mcp.port };
    let mcp_paths = (*paths).clone();

    tauri::Builder::default()
        .manage(AppState {
            paths: paths.clone(),
        })
        .setup(move |_app| {
            mcp::spawn_embedded_mcp_server(mcp_paths.clone(), mcp_port);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_app_info,
            commands::cmd_search_arxiv,
            commands::cmd_browse_arxiv_mailing,
            commands::cmd_fetch_paper_by_id,
            commands::cmd_fetch_readable_content,
            commands::cmd_fetch_paper_pdf_bytes,
            commands::cmd_save_pdf_to_disk,
            commands::cmd_save_text_file,
            commands::cmd_search_inspire_literature,
            commands::cmd_search_inspire_jobs,
            commands::cmd_resolve_author_profiles,
            commands::cmd_get_library,
            commands::cmd_upsert_saved_paper,
            commands::cmd_update_paper_annotations,
            commands::cmd_delete_saved_paper,
            commands::cmd_merge_library_papers,
            commands::cmd_get_config,
            commands::cmd_save_config,
            commands::cmd_verify_zotero,
            commands::cmd_push_to_zotero,
            commands::cmd_test_custom_cloud,
            commands::cmd_push_custom_cloud,
            commands::cmd_pull_custom_cloud,
            commands::cmd_google_drive_sign_in,
            commands::cmd_google_drive_push,
            commands::cmd_google_drive_pull,
            commands::cmd_mcp_sandbox,
            commands::cmd_get_mcp_activity,
            commands::cmd_probe_dns,
            commands::cmd_open_external_url,
            commands::cmd_open_pdf_window,
        ])
        .run(tauri::generate_context!())?;

    Ok(())
}
