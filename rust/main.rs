mod app;
mod arxiv;
mod citations;
mod cloud;
mod inspire;
mod mcp;
mod models;
mod network;
mod pdf_viewer;
mod storage;
mod ui;
mod zotero;

use eframe::egui;

fn load_app_icon() -> Option<egui::IconData> {
    let png_bytes = include_bytes!("../assets/icon.png");
    let img = image::load_from_memory(png_bytes).ok()?.into_rgba8();
    let (width, height) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();

    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("arXivLab {}", models::app_version());
        return Ok(());
    }

    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!(
            "arXivLab {} — Research Workstation (Rust + egui)\n\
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

    let mut viewport = egui::ViewportBuilder::default()
        .with_title(format!("arXivLab {}", models::app_version()))
        .with_inner_size([1360.0, 860.0])
        .with_min_inner_size([960.0, 640.0]);

    if let Some(icon) = load_app_icon() {
        viewport = viewport.with_icon(std::sync::Arc::new(icon));
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "arXivLab",
        options,
        Box::new(|cc| Ok(Box::new(app::ArxivLabApp::new(cc)))),
    )?;

    Ok(())
}
