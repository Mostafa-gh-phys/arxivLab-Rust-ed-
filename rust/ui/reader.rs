use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, RichText, Sense, Stroke, Vec2};

use crate::app::{AppAction, ArxivLabApp, PdfToolMode, ReaderSubView, WorkspaceTab};
use crate::citations::{
    format_highlights_markdown, paper_to_bibtex, paper_to_ris, sort_highlights_by_reading_order,
};
use crate::models::{
    ArxivPaper, AuthorResolution, PdfHighlight, PdfHighlightColor, PdfHighlightRect,
};
use crate::ui::theme;

pub fn render_author_banner(
    ui: &mut egui::Ui,
    banner: Option<&AuthorResolution>,
    loading: bool,
    on_dismiss: &mut bool,
    pending_actions: &mut Vec<AppAction>,
) {
    if !loading && banner.is_none() {
        return;
    }
    theme::card_frame().show(ui, |ui| {
        if loading {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(
                    RichText::new("Resolving author profile across arXiv and INSPIRE-HEP...")
                        .size(12.0)
                        .color(theme::TEXT_SECONDARY),
                );
            });
            return;
        }
        if let Some(res) = banner {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("Author: {}", res.name))
                        .size(13.5)
                        .strong()
                        .color(theme::TEXT_PRIMARY),
                );
                if let Some(aff) = &res.inspire_affiliation {
                    theme::pill_badge(ui, aff, theme::ACCENT_BLUE_SOFT, theme::ACCENT_BLUE);
                }
                if let Some(orcid) = &res.inspire_orcid {
                    theme::pill_badge(
                        ui,
                        &format!("ORCID: {orcid}"),
                        theme::EMERALD_SOFT,
                        theme::EMERALD,
                    );
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("Close").clicked() {
                        *on_dismiss = true;
                    }
                });
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(format!("arXiv papers: {}", res.arxiv_paper_count))
                        .size(11.5)
                        .color(theme::TEXT_SECONDARY),
                );
                if !res.inspire_categories.is_empty() {
                    ui.label(
                        RichText::new(format!("· Fields: {}", res.inspire_categories.join(", ")))
                            .size(11.5)
                            .color(theme::TEXT_MUTED),
                    );
                }
                if theme::secondary_button(ui, "Search in arXiv").clicked() {
                    pending_actions.push(AppAction::SearchAuthorInArxiv(res.name.clone()));
                }
                if theme::secondary_button(ui, "Search in INSPIRE-HEP").clicked() {
                    pending_actions.push(AppAction::SearchAuthorInInspire {
                        name: res.name.clone(),
                        recid: res.inspire_recid.clone(),
                    });
                }
                if let Some(iurl) = &res.inspire_url {
                    if ui.link("INSPIRE Author Page").clicked() {
                        let _ = open::that(iurl);
                    }
                }
                if ui.link("arXiv Author Search").clicked() {
                    let _ = open::that(&res.arxiv_url);
                }
                if ui.link("Google Scholar").clicked() {
                    let _ = open::that(&res.google_scholar_url);
                }
            });
            if !res.arxiv_sample_papers.is_empty() {
                ui.add_space(4.0);
                for sp in &res.arxiv_sample_papers {
                    ui.label(
                        RichText::new(format!("• [{}] {}", sp.id, sp.title))
                            .size(11.0)
                            .color(theme::TEXT_MUTED),
                    );
                }
            }
        }
    });
    ui.add_space(8.0);
}

pub fn render_paper_reader_panel(
    app: &mut ArxivLabApp,
    ui: &mut egui::Ui,
    paper: Option<ArxivPaper>,
    source_tab: WorkspaceTab,
) {
    let Some(paper) = paper else {
        theme::card_frame().show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(80.0);
                ui.label(
                    RichText::new("Select a paper to inspect")
                        .size(14.0)
                        .strong()
                        .color(theme::TEXT_PRIMARY),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new(
                        "Choose any entry to inspect its abstract, render & highlight the PDF in-app, extract full text, copy BibTeX/RIS, or sync to Zotero.",
                    )
                    .size(12.0)
                    .color(theme::TEXT_MUTED),
                );
                ui.add_space(80.0);
            });
        });
        return;
    };

    let is_saved = app.find_saved(&paper.id).is_some();
    let highlights: Vec<PdfHighlight> = app
        .find_saved(&paper.id)
        .and_then(|sp| sp.highlights.clone())
        .unwrap_or_default();

    theme::card_frame().show(ui, |ui| {
        // Header: ID badge + Subview Tabs
        ui.horizontal_wrapped(|ui| {
            theme::pill_badge(ui, &paper.id, theme::ACCENT_BLUE_SOFT, theme::ACCENT_BLUE);
            theme::pill_badge(
                ui,
                &paper.primary_category,
                theme::BG_SUBTLE,
                theme::TEXT_SECONDARY,
            );
            if let Some(cites) = paper.citation_count {
                theme::pill_badge(
                    ui,
                    &format!("{cites} citations"),
                    theme::AMBER_SOFT,
                    theme::AMBER,
                );
            }
        });
        ui.add_space(6.0);
        ui.label(
            RichText::new(&paper.title)
                .size(15.0)
                .strong()
                .color(theme::TEXT_PRIMARY),
        );
        ui.add_space(4.0);

        // Quick Action Row
        ui.horizontal_wrapped(|ui| {
            if is_saved {
                theme::pill_badge(ui, "Saved", theme::EMERALD_SOFT, theme::EMERALD);
            } else if theme::primary_button(ui, "Save to Library").clicked() {
                app.pending_actions.push(AppAction::SavePaper(paper.clone()));
            }
            if theme::secondary_button(ui, "Download PDF").clicked() {
                app.pending_actions
                    .push(AppAction::DownloadAndSavePdf(paper.clone()));
            }
            if theme::secondary_button(ui, "Sync Zotero").clicked() {
                let sp = app
                    .find_saved(&paper.id)
                    .cloned()
                    .unwrap_or_else(|| crate::models::SavedPaper::from_paper(paper.clone()));
                app.pending_actions
                    .push(AppAction::SyncPapersToZotero(vec![sp]));
            }
            if theme::secondary_button(ui, "Open PDF URL").clicked() {
                let _ = open::that(&paper.pdf_url);
            }
        });

        ui.add_space(8.0);

        // Subview Tabs
        ui.horizontal(|ui| {
            for (sv, label) in [
                (ReaderSubView::Overview, "Overview"),
                (ReaderSubView::Pdf, "PDF & Highlights"),
                (ReaderSubView::FullText, "Full Text"),
                (ReaderSubView::Bibtex, "BibTeX / RIS"),
            ] {
                let active = app.reader_state.active_subview == sv;
                let btn = egui::Button::new(RichText::new(label).size(12.0).color(if active {
                    theme::ACCENT_BLUE
                } else {
                    theme::TEXT_SECONDARY
                }))
                .fill(if active {
                    theme::ACCENT_BLUE_SOFT
                } else {
                    theme::BG_SUBTLE
                })
                .corner_radius(CornerRadius::same(6));
                if ui.add(btn).clicked() {
                    app.reader_state.active_subview = sv;
                    if sv == ReaderSubView::Pdf
                        && app.reader_state.pdf_paper_id.as_deref() != Some(&paper.id)
                    {
                        app.pending_actions
                            .push(AppAction::LoadPdfForReader(paper.clone()));
                    } else if sv == ReaderSubView::FullText
                        && app.reader_state.full_text_paper_id.as_deref() != Some(&paper.id)
                    {
                        app.pending_actions
                            .push(AppAction::LoadFullText(paper.clone()));
                    }
                }
            }
        });

        ui.separator();

        egui::ScrollArea::vertical()
            .id_salt("reader_body_scroll")
            .show(ui, |ui| match app.reader_state.active_subview {
                ReaderSubView::Overview => {
                    render_overview_subview(app, ui, &paper, &highlights, source_tab);
                }
                ReaderSubView::Pdf => {
                    render_pdf_subview(app, ui, &paper, &highlights);
                }
                ReaderSubView::FullText => {
                    render_fulltext_subview(app, ui, &paper);
                }
                ReaderSubView::Bibtex => {
                    render_bibtex_subview(app, ui, &paper);
                }
            });
    });
}

fn render_overview_subview(
    app: &mut ArxivLabApp,
    ui: &mut egui::Ui,
    paper: &ArxivPaper,
    highlights: &[PdfHighlight],
    source_tab: WorkspaceTab,
) {
    ui.label(
        RichText::new("Authors (click to inspect profile & papers)")
            .size(11.5)
            .strong()
            .color(theme::TEXT_MUTED),
    );
    ui.horizontal_wrapped(|ui| {
        for (idx, author) in paper.authors.iter().enumerate() {
            let recid = paper
                .author_details
                .as_ref()
                .and_then(|d| d.get(idx))
                .and_then(|a| a.inspire_recid.clone());
            if ui
                .add(
                    egui::Button::new(RichText::new(author).size(11.5).color(theme::ACCENT_BLUE))
                        .fill(theme::ACCENT_BLUE_SOFT)
                        .corner_radius(CornerRadius::same(5)),
                )
                .clicked()
            {
                app.pending_actions.push(AppAction::ResolveAuthor {
                    name: author.clone(),
                    inspire_recid: recid,
                    for_tab: source_tab,
                });
            }
        }
    });

    ui.add_space(8.0);
    theme::subtle_frame().show(ui, |ui| {
        ui.label(
            RichText::new(format!(
                "Published: {}  |  Updated: {}",
                paper.published.get(0..10).unwrap_or(&paper.published),
                paper.updated.get(0..10).unwrap_or(&paper.updated)
            ))
            .size(11.5)
            .color(theme::TEXT_SECONDARY),
        );
        ui.label(
            RichText::new(format!("Categories: {}", paper.categories.join(", ")))
                .size(11.5)
                .color(theme::TEXT_SECONDARY),
        );
        if let Some(jref) = &paper.journal_ref {
            ui.label(
                RichText::new(format!("Journal Ref: {jref}"))
                    .size(11.5)
                    .color(theme::TEXT_SECONDARY),
            );
        }
        if let Some(doi) = &paper.doi {
            ui.label(
                RichText::new(format!("DOI: {doi}"))
                    .size(11.5)
                    .color(theme::TEXT_SECONDARY),
            );
        }
        if let Some(comment) = &paper.comment {
            ui.label(
                RichText::new(format!("Comments: {comment}"))
                    .size(11.5)
                    .color(theme::TEXT_MUTED),
            );
        }
    });

    ui.add_space(8.0);
    ui.label(
        RichText::new("Abstract")
            .size(12.5)
            .strong()
            .color(theme::TEXT_PRIMARY),
    );
    ui.add_space(4.0);
    ui.label(
        RichText::new(&paper.abstract_text)
            .size(12.5)
            .color(theme::TEXT_PRIMARY),
    );

    ui.add_space(10.0);
    ui.horizontal_wrapped(|ui| {
        if ui.link("arXiv Abstract").clicked() {
            let _ = open::that(&paper.abs_url);
        }
        if ui.link("arXiv HTML5").clicked() {
            let _ = open::that(&paper.html_url);
        }
        if let Some(iurl) = &paper.inspire_url {
            if ui.link("INSPIRE-HEP Record").clicked() {
                let _ = open::that(iurl);
            }
        }
    });

    if !highlights.is_empty() {
        ui.add_space(10.0);
        ui.label(
            RichText::new(format!("Saved PDF Highlights ({})", highlights.len()))
                .size(12.5)
                .strong()
                .color(theme::TEXT_PRIMARY),
        );
        for h in highlights {
            theme::subtle_frame().show(ui, |ui| {
                ui.label(
                    RichText::new(format!("Page {} · {}", h.page, h.color.label()))
                        .size(11.5)
                        .strong()
                        .color(theme::highlight_stroke_color(h.color)),
                );
                if !h.quote.is_empty() {
                    ui.label(RichText::new(&h.quote).size(11.5).italics());
                }
                if !h.note.is_empty() {
                    ui.label(RichText::new(&h.note).size(11.5));
                }
            });
        }
    }
}

fn render_pdf_subview(
    app: &mut ArxivLabApp,
    ui: &mut egui::Ui,
    paper: &ArxivPaper,
    highlights: &[PdfHighlight],
) {
    // Toolbar
    ui.horizontal_wrapped(|ui| {
        if app.reader_state.pdf_bytes.is_none() && !app.reader_state.pdf_loading {
            if theme::primary_button(ui, "Load & Render PDF").clicked() {
                app.pending_actions
                    .push(AppAction::LoadPdfForReader(paper.clone()));
            }
        }

        if app.reader_state.pdf_total_pages > 0 {
            if ui.button("< Prev").clicked() && app.reader_state.pdf_page > 1 {
                let next_p = app.reader_state.pdf_page - 1;
                app.reader_state.pdf_page = next_p;
                if let Some(bytes) = app.reader_state.pdf_bytes.clone() {
                    app.pending_actions.push(AppAction::RequestRenderPdfPage {
                        paper_id: paper.id.clone(),
                        bytes,
                        page: next_p,
                        zoom: app.reader_state.pdf_zoom,
                    });
                }
            }
            ui.label(
                RichText::new(format!(
                    "Page {} / {}",
                    app.reader_state.pdf_page, app.reader_state.pdf_total_pages
                ))
                .size(12.0)
                .strong(),
            );
            if ui.button("Next >").clicked()
                && app.reader_state.pdf_page < app.reader_state.pdf_total_pages
            {
                let next_p = app.reader_state.pdf_page + 1;
                app.reader_state.pdf_page = next_p;
                if let Some(bytes) = app.reader_state.pdf_bytes.clone() {
                    app.pending_actions.push(AppAction::RequestRenderPdfPage {
                        paper_id: paper.id.clone(),
                        bytes,
                        page: next_p,
                        zoom: app.reader_state.pdf_zoom,
                    });
                }
            }

            ui.separator();
            for z in [0.85_f32, 1.0, 1.25, 1.5, 2.0] {
                let active = (app.reader_state.pdf_zoom - z).abs() < 0.05;
                if ui
                    .selectable_label(active, format!("{}%", (z * 100.0) as u32))
                    .clicked()
                {
                    app.reader_state.pdf_zoom = z;
                    if let Some(bytes) = app.reader_state.pdf_bytes.clone() {
                        app.pending_actions.push(AppAction::RequestRenderPdfPage {
                            paper_id: paper.id.clone(),
                            bytes,
                            page: app.reader_state.pdf_page,
                            zoom: z,
                        });
                    }
                }
            }
        }
    });

    ui.add_space(6.0);

    // Highlight tools row
    ui.horizontal_wrapped(|ui| {
        ui.selectable_value(&mut app.reader_state.pdf_tool, PdfToolMode::Pan, "Pan / View");
        ui.selectable_value(
            &mut app.reader_state.pdf_tool,
            PdfToolMode::HighlightArea,
            "Draw Highlight Box",
        );
        ui.separator();
        for color in PdfHighlightColor::all() {
            let active = app.reader_state.pdf_color == color;
            let stroke = theme::highlight_stroke_color(color);
            let btn = egui::Button::new(RichText::new(color.label()).size(11.5).color(stroke))
                .fill(if active {
                    theme::highlight_overlay_color(color)
                } else {
                    theme::BG_SUBTLE
                })
                .stroke(Stroke::new(if active { 1.5 } else { 1.0 }, stroke))
                .corner_radius(CornerRadius::same(5));
            if ui.add(btn).clicked() {
                app.reader_state.pdf_color = color;
            }
        }
        if !highlights.is_empty() && theme::secondary_button(ui, "Export Highlights (.md)").clicked() {
            let md = format_highlights_markdown(paper, highlights);
            if let Some(path) = rfd::FileDialog::new()
                .set_file_name(&format!("{}-highlights.md", paper.id.replace('/', "_")))
                .add_filter("Markdown", &["md"])
                .save_file()
            {
                let _ = std::fs::write(&path, md);
                app.pending_actions.push(AppAction::ShowBanner(
                    true,
                    format!("Exported highlights to {}", path.display()),
                ));
            }
        }
    });

    ui.add_space(6.0);

    if app.reader_state.pdf_loading {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label("Rendering PDF page in pure Rust (hayro)...");
        });
    }
    if let Some(err) = &app.reader_state.pdf_error {
        ui.label(RichText::new(err).size(12.0).color(theme::ROSE));
    }

    if let Some(tex) = app.reader_state.pdf_texture.clone() {
        let tex_size = tex.size_vec2();
        let avail_w = ui.available_width().max(260.0);
        let scale = (avail_w / tex_size.x).min(1.0);
        let display_size = tex_size * scale;

        let (rect, response) = ui.allocate_exact_size(display_size, Sense::click_and_drag());
        egui::Image::new((tex.id(), display_size)).paint_at(ui, rect);
        ui.painter().rect_stroke(
            rect,
            CornerRadius::ZERO,
            Stroke::new(1.0, theme::BORDER_SUBTLE),
            egui::StrokeKind::Inside,
        );

        // Paint existing highlights on current page
        let current_page = app.reader_state.pdf_page;
        let painter = ui.painter_at(rect);
        for h in highlights.iter().filter(|h| h.page == current_page) {
            for r in &h.rects {
                let h_rect = Rect::from_min_size(
                    Pos2::new(rect.min.x + r.x * rect.width(), rect.min.y + r.y * rect.height()),
                    Vec2::new(r.width * rect.width(), r.height * rect.height()),
                );
                painter.rect_filled(h_rect, CornerRadius::same(2), theme::highlight_overlay_color(h.color));
                painter.rect_stroke(
                    h_rect,
                    CornerRadius::same(2),
                    Stroke::new(1.2, theme::highlight_stroke_color(h.color)),
                    egui::StrokeKind::Inside,
                );
            }
        }

        // Interactive Highlight Box Dragging
        if app.reader_state.pdf_tool == PdfToolMode::HighlightArea {
            if response.drag_started() {
                if let Some(pos) = response.interact_pointer_pos() {
                    let norm = Pos2::new(
                        ((pos.x - rect.min.x) / rect.width()).clamp(0.0, 1.0),
                        ((pos.y - rect.min.y) / rect.height()).clamp(0.0, 1.0),
                    );
                    app.reader_state.drag_start_norm = Some(norm);
                    app.reader_state.drag_current_norm = Some(norm);
                }
            }
            if response.dragged() {
                if let Some(pos) = response.interact_pointer_pos() {
                    let norm = Pos2::new(
                        ((pos.x - rect.min.x) / rect.width()).clamp(0.0, 1.0),
                        ((pos.y - rect.min.y) / rect.height()).clamp(0.0, 1.0),
                    );
                    app.reader_state.drag_current_norm = Some(norm);
                }
            }
            if let (Some(a), Some(b)) = (
                app.reader_state.drag_start_norm,
                app.reader_state.drag_current_norm,
            ) {
                let min_x = a.x.min(b.x);
                let min_y = a.y.min(b.y);
                let max_x = a.x.max(b.x);
                let max_y = a.y.max(b.y);
                let preview = Rect::from_min_max(
                    Pos2::new(rect.min.x + min_x * rect.width(), rect.min.y + min_y * rect.height()),
                    Pos2::new(rect.min.x + max_x * rect.width(), rect.min.y + max_y * rect.height()),
                );
                painter.rect_filled(
                    preview,
                    CornerRadius::same(2),
                    theme::highlight_overlay_color(app.reader_state.pdf_color),
                );
                painter.rect_stroke(
                    preview,
                    CornerRadius::same(2),
                    Stroke::new(1.5, theme::highlight_stroke_color(app.reader_state.pdf_color)),
                    egui::StrokeKind::Inside,
                );
            }
            if response.drag_stopped() {
                if let (Some(a), Some(b)) = (
                    app.reader_state.drag_start_norm.take(),
                    app.reader_state.drag_current_norm.take(),
                ) {
                    let x = a.x.min(b.x);
                    let y = a.y.min(b.y);
                    let w = (a.x - b.x).abs();
                    let h = (a.y - b.y).abs();
                    if w > 0.015 && h > 0.01 {
                        let new_hl = PdfHighlight {
                            id: uuid::Uuid::new_v4().to_string(),
                            page: current_page,
                            color: app.reader_state.pdf_color,
                            kind: "area".to_string(),
                            rects: vec![PdfHighlightRect {
                                x,
                                y,
                                width: w,
                                height: h,
                            }],
                            quote: format!("Region on page {current_page}"),
                            note: String::new(),
                            created_at: chrono::Utc::now().to_rfc3339(),
                        };
                        let mut next = highlights.to_vec();
                        let new_id = new_hl.id.clone();
                        next.push(new_hl);
                        sort_highlights_by_reading_order(&mut next);
                        app.reader_state.selected_highlight_id = Some(new_id);
                        app.reader_state.draft_hl_quote = format!("Region on page {current_page}");
                        app.reader_state.draft_hl_note.clear();
                        app.pending_actions.push(AppAction::SaveHighlights {
                            paper: paper.clone(),
                            highlights: next,
                        });
                    }
                }
            }
        }
    }

    // Highlights inspector & note editor
    if !highlights.is_empty() {
        ui.add_space(10.0);
        ui.label(
            RichText::new(format!("Annotations ({})", highlights.len()))
                .size(12.5)
                .strong(),
        );
        let mut updated_list: Option<Vec<PdfHighlight>> = None;
        for hl in highlights {
            let selected = app.reader_state.selected_highlight_id.as_deref() == Some(&hl.id);
            theme::subtle_frame().show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("Page {} · {}", hl.page, hl.color.label()))
                            .size(11.5)
                            .strong()
                            .color(theme::highlight_stroke_color(hl.color)),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("Delete").clicked() {
                            let mut next = highlights.to_vec();
                            next.retain(|item| item.id != hl.id);
                            updated_list = Some(next);
                        }
                        if ui.small_button(if selected { "Done" } else { "Edit Note" }).clicked() {
                            if selected {
                                app.reader_state.selected_highlight_id = None;
                            } else {
                                app.reader_state.selected_highlight_id = Some(hl.id.clone());
                                app.reader_state.draft_hl_quote = hl.quote.clone();
                                app.reader_state.draft_hl_note = hl.note.clone();
                            }
                        }
                        if hl.page != app.reader_state.pdf_page && ui.small_button("Jump").clicked() {
                            app.reader_state.pdf_page = hl.page;
                            if let Some(bytes) = app.reader_state.pdf_bytes.clone() {
                                app.pending_actions.push(AppAction::RequestRenderPdfPage {
                                    paper_id: paper.id.clone(),
                                    bytes,
                                    page: hl.page,
                                    zoom: app.reader_state.pdf_zoom,
                                });
                            }
                        }
                    });
                });
                if selected {
                    ui.label(RichText::new("Excerpt / Label:").size(11.0));
                    ui.text_edit_singleline(&mut app.reader_state.draft_hl_quote);
                    ui.label(RichText::new("Note:").size(11.0));
                    ui.text_edit_multiline(&mut app.reader_state.draft_hl_note);
                    if theme::primary_button(ui, "Save Note").clicked() {
                        let mut next = highlights.to_vec();
                        if let Some(item) = next.iter_mut().find(|x| x.id == hl.id) {
                            item.quote = app.reader_state.draft_hl_quote.clone();
                            item.note = app.reader_state.draft_hl_note.clone();
                        }
                        updated_list = Some(next);
                        app.reader_state.selected_highlight_id = None;
                    }
                } else {
                    if !hl.quote.is_empty() {
                        ui.label(RichText::new(&hl.quote).size(11.5).italics());
                    }
                    if !hl.note.is_empty() {
                        ui.label(RichText::new(&hl.note).size(11.5));
                    }
                }
            });
        }
        if let Some(next) = updated_list {
            app.pending_actions.push(AppAction::SaveHighlights {
                paper: paper.clone(),
                highlights: next,
            });
        }
    }
}

fn render_fulltext_subview(app: &mut ArxivLabApp, ui: &mut egui::Ui, paper: &ArxivPaper) {
    if app.reader_state.full_text_loading {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label("Extracting readable full text from arXiv HTML5...");
        });
        return;
    }
    if let Some(err) = &app.reader_state.full_text_error {
        ui.label(RichText::new(err).size(12.0).color(theme::ROSE));
    }
    if let Some(src) = &app.reader_state.full_text_source {
        ui.label(
            RichText::new(format!("Source: {src}"))
                .size(11.5)
                .color(theme::TEXT_MUTED),
        );
        ui.add_space(4.0);
    }
    if let Some(body) = &app.reader_state.full_text_body {
        ui.label(RichText::new(body).size(12.0).color(theme::TEXT_PRIMARY));
    } else if theme::primary_button(ui, "Fetch Full Text").clicked() {
        app.pending_actions
            .push(AppAction::LoadFullText(paper.clone()));
    }
}

fn render_bibtex_subview(_app: &mut ArxivLabApp, ui: &mut egui::Ui, paper: &ArxivPaper) {
    let bibtex = paper_to_bibtex(paper);
    let ris = paper_to_ris(paper);

    ui.horizontal_wrapped(|ui| {
        if theme::primary_button(ui, "Copy BibTeX").clicked() {
            ui.ctx().copy_text(bibtex.clone());
        }
        if theme::secondary_button(ui, "Copy RIS").clicked() {
            ui.ctx().copy_text(ris.clone());
        }
        if theme::secondary_button(ui, "Save .bib File").clicked() {
            if let Some(path) = rfd::FileDialog::new()
                .set_file_name(&format!("{}.bib", paper.id.replace('/', "_")))
                .add_filter("BibTeX", &["bib"])
                .save_file()
            {
                let _ = std::fs::write(path, &bibtex);
            }
        }
    });

    ui.add_space(8.0);
    ui.label(RichText::new("BibTeX").size(12.0).strong());
    theme::subtle_frame().show(ui, |ui| {
        ui.label(RichText::new(&bibtex).monospace().size(11.5));
    });

    ui.add_space(8.0);
    ui.label(RichText::new("RIS").size(12.0).strong());
    theme::subtle_frame().show(ui, |ui| {
        ui.label(RichText::new(&ris).monospace().size(11.5));
    });
}
