use std::sync::Arc;

use hayro::hayro_interpret::InterpreterSettings;
use hayro::hayro_syntax::Pdf;
use hayro::vello_cpu::color::palette::css::WHITE;
use hayro::{render, PixmapSettings, RenderCache, RenderSettings};

#[derive(Debug, Clone)]
pub struct RenderedPdfPage {
    pub paper_id: String,
    pub page: usize, // 1-indexed
    pub total_pages: usize,
    pub zoom_key: u32,
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
}

pub fn inspect_pdf_page_count(bytes: Arc<Vec<u8>>) -> Result<usize, String> {
    let pdf = Pdf::new(bytes).map_err(|e| format!("Invalid PDF file: {e:?}"))?;
    Ok(pdf.pages().len())
}

pub fn render_pdf_page_rgba(
    paper_id: String,
    bytes: Arc<Vec<u8>>,
    page_1_based: usize,
    zoom: f32,
) -> Result<RenderedPdfPage, String> {
    let pdf = Pdf::new(bytes).map_err(|e| format!("Unable to parse PDF: {e:?}"))?;
    let pages = pdf.pages();
    let total_pages = pages.len();
    if total_pages == 0 {
        return Err("PDF has 0 pages.".to_string());
    }
    let idx = page_1_based.saturating_sub(1).min(total_pages - 1);
    let page = &pages[idx];

    let cache = RenderCache::new();
    let interp = InterpreterSettings::default();
    let render_settings = RenderSettings::default();
    let clamped_zoom = zoom.clamp(0.5, 2.5);
    let pixmap_settings = PixmapSettings {
        x_scale: clamped_zoom,
        y_scale: clamped_zoom,
        bg_color: WHITE,
    };

    let pixmap = render(page, &cache, &interp, &render_settings, &pixmap_settings);
    let width = pixmap.width() as usize;
    let height = pixmap.height() as usize;
    let rgba = pixmap.data_as_u8_slice().to_vec();

    Ok(RenderedPdfPage {
        paper_id,
        page: idx + 1,
        total_pages,
        zoom_key: (clamped_zoom * 100.0).round() as u32,
        width,
        height,
        rgba,
    })
}
