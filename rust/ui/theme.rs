use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, RichText, Stroke, Vec2};

use crate::models::PdfHighlightColor;

pub const BG_APP: Color32 = Color32::from_rgb(248, 250, 252);
pub const BG_CARD: Color32 = Color32::from_rgb(255, 255, 255);
pub const BG_SUBTLE: Color32 = Color32::from_rgb(241, 245, 249);
pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(226, 232, 240);
pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(15, 23, 42);
pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(71, 85, 105);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(100, 116, 139);
pub const ACCENT_BLUE: Color32 = Color32::from_rgb(37, 99, 235);
pub const ACCENT_BLUE_SOFT: Color32 = Color32::from_rgb(239, 246, 255);
pub const EMERALD: Color32 = Color32::from_rgb(5, 150, 105);
pub const EMERALD_SOFT: Color32 = Color32::from_rgb(236, 253, 245);
pub const AMBER: Color32 = Color32::from_rgb(217, 119, 6);
pub const AMBER_SOFT: Color32 = Color32::from_rgb(255, 251, 235);
pub const ROSE: Color32 = Color32::from_rgb(225, 29, 72);
pub const ROSE_SOFT: Color32 = Color32::from_rgb(255, 241, 242);

pub fn apply_scholarly_light_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::light();
    visuals.window_fill = BG_CARD;
    visuals.panel_fill = BG_APP;
    visuals.extreme_bg_color = Color32::from_rgb(255, 255, 255);
    visuals.faint_bg_color = BG_SUBTLE;
    visuals.selection.bg_fill = ACCENT_BLUE;
    visuals.selection.stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.widgets.noninteractive.bg_fill = BG_CARD;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER_SUBTLE);
    visuals.widgets.inactive.bg_fill = BG_SUBTLE;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER_SUBTLE);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(226, 232, 240);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.active.bg_fill = ACCENT_BLUE_SOFT;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, ACCENT_BLUE);
    ctx.set_visuals(visuals);

    let mut style = (*ctx.global_style()).clone();
    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.button_padding = Vec2::new(10.0, 6.0);
    ctx.set_global_style(style);
}

pub fn card_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(BG_CARD)
        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::same(14))
}

pub fn subtle_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(BG_SUBTLE)
        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(egui::Margin::same(10))
}

pub fn pill_badge(ui: &mut egui::Ui, label: &str, bg: Color32, fg: Color32) {
    egui::Frame::new()
        .fill(bg)
        .stroke(Stroke::new(1.0, fg.linear_multiply(0.35)))
        .corner_radius(CornerRadius::same(5))
        .inner_margin(egui::Margin::symmetric(7, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(label).size(11.0).strong().color(fg));
        });
}

pub fn primary_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(label).size(12.5).strong().color(Color32::WHITE))
            .fill(ACCENT_BLUE)
            .corner_radius(CornerRadius::same(7)),
    )
}

pub fn secondary_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(label).size(12.5).color(TEXT_PRIMARY))
            .fill(BG_CARD)
            .stroke(Stroke::new(1.0, BORDER_SUBTLE))
            .corner_radius(CornerRadius::same(7)),
    )
}

pub fn highlight_overlay_color(color: PdfHighlightColor) -> Color32 {
    match color {
        PdfHighlightColor::Amber => Color32::from_rgba_unmultiplied(252, 211, 77, 105),
        PdfHighlightColor::Emerald => Color32::from_rgba_unmultiplied(110, 231, 183, 100),
        PdfHighlightColor::Sky => Color32::from_rgba_unmultiplied(125, 211, 252, 100),
        PdfHighlightColor::Rose => Color32::from_rgba_unmultiplied(253, 164, 175, 105),
    }
}

pub fn highlight_stroke_color(color: PdfHighlightColor) -> Color32 {
    match color {
        PdfHighlightColor::Amber => AMBER,
        PdfHighlightColor::Emerald => EMERALD,
        PdfHighlightColor::Sky => ACCENT_BLUE,
        PdfHighlightColor::Rose => ROSE,
    }
}

/// Paints the signature arXivLab geometric "X" emblem matching AppLogo.tsx.
pub fn paint_arxivlab_logo(ui: &mut egui::Ui, size: f32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::click());
    let painter = ui.painter_at(rect);

    let radius = size * 0.22;
    painter.rect_filled(rect, CornerRadius::same(radius as u8), Color32::from_rgb(15, 23, 42));
    painter.rect_stroke(
        rect,
        CornerRadius::same(radius as u8),
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 28)),
        egui::StrokeKind::Inside,
    );

    let s = |v: f32| rect.min + Vec2::splat(v * size);
    let sw = (size * 0.085).max(2.0);

    // Main white diagonal "\"
    painter.line_segment(
        [s(0.31), s(0.69)],
        Stroke::new(sw, Color32::from_rgb(248, 250, 252)),
    );
    // Lower-left blue accent "/"
    painter.line_segment(
        [Pos2::new(rect.min.x + 0.31 * size, rect.min.y + 0.69 * size), Pos2::new(rect.min.x + 0.465 * size, rect.min.y + 0.535 * size)],
        Stroke::new(sw, Color32::from_rgb(59, 130, 246)),
    );
    // Upper-right white "/"
    painter.line_segment(
        [Pos2::new(rect.min.x + 0.535 * size, rect.min.y + 0.465 * size), Pos2::new(rect.min.x + 0.69 * size, rect.min.y + 0.31 * size)],
        Stroke::new(sw, Color32::from_rgb(248, 250, 252)),
    );

    let _ = Rect::NOTHING;
    response
}
