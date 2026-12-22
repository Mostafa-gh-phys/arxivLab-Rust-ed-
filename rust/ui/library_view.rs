use std::collections::BTreeSet;

use eframe::egui::{self, CornerRadius, RichText};

use crate::app::{AppAction, ArxivLabApp, WorkspaceTab};
use crate::citations::{papers_to_bibtex_collection, papers_to_ris_collection};
use crate::network::format_bytes;
use crate::ui::{reader, theme};

pub fn render_library_view(app: &mut ArxivLabApp, ui: &mut egui::Ui) {
    let selected_paper = app
        .library_state
        .selected_paper_id
        .as_deref()
        .and_then(|id| app.find_saved(id))
        .or_else(|| app.saved_papers.first())
        .map(|sp| sp.paper.clone());

    // Right Reader Panel
    egui::Panel::right("library_reader_panel")
        .default_size(450.0)
        .min_size(340.0)
        .resizable(true)
        .frame(egui::Frame::NONE)
        .show(ui, |ui| {
            reader::render_paper_reader_panel(app, ui, selected_paper, WorkspaceTab::Library);
        });

    // Main Library List
    egui::CentralPanel::default()
        .frame(egui::Frame::NONE)
        .show(ui, |ui| {
            let mut categories = BTreeSet::new();
            let mut tags = BTreeSet::new();
            for sp in &app.saved_papers {
                categories.insert(sp.paper.primary_category.clone());
                for t in &sp.tags {
                    tags.insert(t.clone());
                }
            }

            // Filter & Export Header Card
            theme::card_frame().show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(format!("Saved Paper Library ({})", app.saved_papers.len()))
                            .size(14.0)
                            .strong(),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if theme::secondary_button(ui, "Export RIS").clicked() {
                            let papers: Vec<_> =
                                app.saved_papers.iter().map(|s| s.paper.clone()).collect();
                            let ris = papers_to_ris_collection(&papers);
                            if let Some(path) = rfd::FileDialog::new()
                                .set_file_name("arxivlab-library.ris")
                                .add_filter("RIS", &["ris"])
                                .save_file()
                            {
                                let _ = std::fs::write(&path, ris);
                                app.pending_actions.push(AppAction::ShowBanner(
                                    true,
                                    format!("Exported RIS to {}", path.display()),
                                ));
                            }
                        }
                        if theme::secondary_button(ui, "Export BibTeX").clicked() {
                            let papers: Vec<_> =
                                app.saved_papers.iter().map(|s| s.paper.clone()).collect();
                            let bib = papers_to_bibtex_collection(&papers);
                            if let Some(path) = rfd::FileDialog::new()
                                .set_file_name("arxivlab-library.bib")
                                .add_filter("BibTeX", &["bib"])
                                .save_file()
                            {
                                let _ = std::fs::write(&path, bib);
                                app.pending_actions.push(AppAction::ShowBanner(
                                    true,
                                    format!("Exported BibTeX to {}", path.display()),
                                ));
                            }
                        }
                    });
                });

                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut app.library_state.filter_query)
                            .desired_width(240.0)
                            .hint_text("Filter by title, ID, author, tag, or notes..."),
                    );
                    egui::ComboBox::from_id_salt("lib_cat_filter")
                        .selected_text(if app.library_state.category_filter == "all" {
                            "All Categories"
                        } else {
                            &app.library_state.category_filter
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut app.library_state.category_filter,
                                "all".to_string(),
                                "All Categories",
                            );
                            for c in &categories {
                                ui.selectable_value(
                                    &mut app.library_state.category_filter,
                                    c.clone(),
                                    c,
                                );
                            }
                        });
                    egui::ComboBox::from_id_salt("lib_tag_filter")
                        .selected_text(if app.library_state.tag_filter == "all" {
                            "All Tags"
                        } else {
                            &app.library_state.tag_filter
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut app.library_state.tag_filter,
                                "all".to_string(),
                                "All Tags",
                            );
                            for t in &tags {
                                ui.selectable_value(
                                    &mut app.library_state.tag_filter,
                                    t.clone(),
                                    t,
                                );
                            }
                        });
                });
            });

            ui.add_space(8.0);

            let q = app.library_state.filter_query.trim().to_lowercase();
            let cat_f = app.library_state.category_filter.clone();
            let tag_f = app.library_state.tag_filter.clone();
            let filtered: Vec<_> = app
                .saved_papers
                .iter()
                .filter(|sp| {
                    if cat_f != "all" && sp.paper.primary_category != cat_f {
                        return false;
                    }
                    if tag_f != "all" && !sp.tags.iter().any(|t| t == &tag_f) {
                        return false;
                    }
                    if q.is_empty() {
                        return true;
                    }
                    sp.paper.title.to_lowercase().contains(&q)
                        || sp.paper.id.to_lowercase().contains(&q)
                        || sp.paper.authors.iter().any(|a| a.to_lowercase().contains(&q))
                        || sp.tags.iter().any(|t| t.to_lowercase().contains(&q))
                        || sp.notes.to_lowercase().contains(&q)
                })
                .cloned()
                .collect();

            if filtered.is_empty() {
                theme::card_frame().show(ui, |ui| {
                    ui.label("No saved papers match your filters.");
                    if theme::primary_button(ui, "Browse arXiv").clicked() {
                        app.active_tab = WorkspaceTab::Search;
                    }
                });
                return;
            }

            egui::ScrollArea::vertical()
                .id_salt("library_list_scroll")
                .show(ui, |ui| {
                    for sp in filtered {
                        let pid = sp.paper.id.clone();
                        let is_sel =
                            app.library_state.selected_paper_id.as_deref() == Some(&pid);
                        let is_editing = app.library_state.editing_id.as_deref() == Some(&pid);

                        let frame = egui::Frame::new()
                            .fill(theme::BG_CARD)
                            .stroke(egui::Stroke::new(
                                if is_sel { 1.6 } else { 1.0 },
                                if is_sel {
                                    theme::ACCENT_BLUE
                                } else {
                                    theme::BORDER_SUBTLE
                                },
                            ))
                            .corner_radius(CornerRadius::same(10))
                            .inner_margin(egui::Margin::same(12));

                        frame.show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                theme::pill_badge(
                                    ui,
                                    &pid,
                                    theme::ACCENT_BLUE_SOFT,
                                    theme::ACCENT_BLUE,
                                );
                                theme::pill_badge(
                                    ui,
                                    &sp.paper.primary_category,
                                    theme::BG_SUBTLE,
                                    theme::TEXT_SECONDARY,
                                );
                                if sp.pdf_cached == Some(true) {
                                    let sz = sp
                                        .pdf_size_bytes
                                        .map(format_bytes)
                                        .unwrap_or_else(|| "cached".to_string());
                                    theme::pill_badge(
                                        ui,
                                        &format!("PDF {sz}"),
                                        theme::EMERALD_SOFT,
                                        theme::EMERALD,
                                    );
                                }
                                if sp.zotero_item_key.is_some() {
                                    theme::pill_badge(
                                        ui,
                                        "Zotero Synced",
                                        theme::EMERALD_SOFT,
                                        theme::EMERALD,
                                    );
                                }
                                if let Some(hl) = &sp.highlights {
                                    if !hl.is_empty() {
                                        theme::pill_badge(
                                            ui,
                                            &format!("{} highlights", hl.len()),
                                            theme::AMBER_SOFT,
                                            theme::AMBER,
                                        );
                                    }
                                }
                            });

                            ui.add_space(4.0);
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(&sp.paper.title)
                                            .size(13.5)
                                            .strong()
                                            .color(theme::TEXT_PRIMARY),
                                    )
                                    .fill(egui::Color32::TRANSPARENT)
                                    .frame(false),
                                )
                                .clicked()
                            {
                                app.library_state.selected_paper_id = Some(pid.clone());
                            }

                            ui.label(
                                RichText::new(sp.paper.authors.join(", "))
                                    .size(11.5)
                                    .color(theme::TEXT_SECONDARY),
                            );

                            if !sp.tags.is_empty() {
                                ui.add_space(3.0);
                                ui.horizontal_wrapped(|ui| {
                                    for t in &sp.tags {
                                        theme::pill_badge(
                                            ui,
                                            &format!("#{t}"),
                                            theme::BG_SUBTLE,
                                            theme::TEXT_SECONDARY,
                                        );
                                    }
                                });
                            }

                            if !sp.notes.is_empty() && !is_editing {
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new(&sp.notes)
                                        .size(11.5)
                                        .italics()
                                        .color(theme::TEXT_MUTED),
                                );
                            }

                            if is_editing {
                                ui.add_space(6.0);
                                ui.label(RichText::new("Tags (comma-separated):").size(11.0));
                                ui.text_edit_singleline(&mut app.library_state.draft_tags);
                                ui.label(RichText::new("Research Notes:").size(11.0));
                                ui.text_edit_multiline(&mut app.library_state.draft_notes);
                                ui.horizontal(|ui| {
                                    if theme::primary_button(ui, "Save Metadata").clicked() {
                                        let parsed_tags: Vec<String> = app
                                            .library_state
                                            .draft_tags
                                            .split(',')
                                            .map(|s| s.trim().to_string())
                                            .filter(|s| !s.is_empty())
                                            .collect();
                                        app.pending_actions.push(AppAction::UpdatePaperMeta {
                                            id: pid.clone(),
                                            tags: parsed_tags,
                                            notes: app.library_state.draft_notes.clone(),
                                        });
                                        app.library_state.editing_id = None;
                                    }
                                    if theme::secondary_button(ui, "Cancel").clicked() {
                                        app.library_state.editing_id = None;
                                    }
                                });
                            } else {
                                ui.add_space(6.0);
                                ui.horizontal_wrapped(|ui| {
                                    if theme::secondary_button(ui, "Inspect").clicked() {
                                        app.library_state.selected_paper_id = Some(pid.clone());
                                    }
                                    if theme::secondary_button(ui, "Open PDF").clicked() {
                                        app.library_state.selected_paper_id = Some(pid.clone());
                                        app.pending_actions
                                            .push(AppAction::LoadPdfForReader(sp.paper.clone()));
                                    }
                                    if theme::secondary_button(ui, "Edit Tags / Notes").clicked() {
                                        app.library_state.editing_id = Some(pid.clone());
                                        app.library_state.draft_tags = sp.tags.join(", ");
                                        app.library_state.draft_notes = sp.notes.clone();
                                    }
                                    if theme::secondary_button(ui, "Sync Zotero").clicked() {
                                        app.pending_actions
                                            .push(AppAction::SyncPapersToZotero(vec![sp.clone()]));
                                    }
                                    if ui
                                        .add(
                                            egui::Button::new(
                                                RichText::new("Delete")
                                                    .size(12.0)
                                                    .color(theme::ROSE),
                                            )
                                            .fill(theme::ROSE_SOFT)
                                            .corner_radius(CornerRadius::same(6)),
                                        )
                                        .clicked()
                                    {
                                        app.pending_actions
                                            .push(AppAction::DeleteSavedPaper(pid.clone()));
                                    }
                                });
                            }
                        });
                        ui.add_space(8.0);
                    }
                });
        });
}
