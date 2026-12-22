use eframe::egui::{self, CornerRadius, RichText};

use crate::app::{AppAction, ArxivLabApp, WorkspaceTab};
use crate::models::{
    ArxivBrowseSection, ArxivFeedScope, ArxivPaper, ArxivSearchField, ArxivSortBy, ArxivSortOrder,
    ARXIV_CATEGORIES,
};
use crate::ui::{reader, theme};

const QUICK_CATEGORIES: &[&str] = &[
    "hep-th", "hep-ph", "gr-qc", "quant-ph", "cs.AI", "cs.LG", "math-ph", "astro-ph",
];

pub fn render_search_workspace(app: &mut ArxivLabApp, ui: &mut egui::Ui) {
    // Left Filter Sidebar
    egui::Panel::left("arxiv_filters_panel")
        .default_size(270.0)
        .min_size(230.0)
        .max_size(340.0)
        .resizable(true)
        .frame(theme::card_frame())
        .show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.label(
                    RichText::new("Feed Scope")
                        .size(12.0)
                        .strong()
                        .color(theme::TEXT_PRIMARY),
                );
                ui.horizontal_wrapped(|ui| {
                    for scope in [
                        ArxivFeedScope::Search,
                        ArxivFeedScope::New,
                        ArxivFeedScope::Recent,
                        ArxivFeedScope::Current,
                    ] {
                        let active = app.search_state.feed_scope == scope;
                        if ui.selectable_label(active, scope.label()).clicked() {
                            app.search_state.feed_scope = scope;
                            if scope != ArxivFeedScope::Search {
                                let first = app
                                    .search_state
                                    .selected_categories
                                    .first()
                                    .cloned()
                                    .unwrap_or_else(|| "hep-th".to_string());
                                app.search_state.selected_categories = vec![first];
                                app.pending_actions.push(AppAction::RunArxivBrowse);
                            }
                        }
                    }
                });

                ui.add_space(8.0);
                let is_mailing = app.search_state.feed_scope != ArxivFeedScope::Search;
                ui.label(
                    RichText::new(if is_mailing {
                        "Filter Mailing List"
                    } else {
                        "Search Query"
                    })
                    .size(12.0)
                    .strong(),
                );
                let q_resp = ui.add(
                    egui::TextEdit::singleline(&mut app.search_state.query)
                        .desired_width(f32::INFINITY)
                        .hint_text("Keywords, author, or arXiv ID..."),
                );
                if q_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    app.pending_actions.push(if is_mailing {
                        AppAction::RunArxivBrowse
                    } else {
                        AppAction::RunArxivSearch
                    });
                }

                if !is_mailing {
                    ui.add_space(6.0);
                    ui.label(RichText::new("Target Field").size(11.5).strong());
                    egui::ComboBox::from_id_salt("arxiv_field_combo")
                        .selected_text(app.search_state.field.label())
                        .show_ui(ui, |ui| {
                            for f in [
                                ArxivSearchField::All,
                                ArxivSearchField::Title,
                                ArxivSearchField::Author,
                                ArxivSearchField::Abstract,
                                ArxivSearchField::Id,
                            ] {
                                ui.selectable_value(&mut app.search_state.field, f, f.label());
                            }
                        });
                } else {
                    ui.add_space(6.0);
                    ui.label(RichText::new("Listing Section").size(11.5).strong());
                    ui.horizontal_wrapped(|ui| {
                        for sec in [
                            ArxivBrowseSection::All,
                            ArxivBrowseSection::New,
                            ArxivBrowseSection::Cross,
                            ArxivBrowseSection::Replacement,
                        ] {
                            if ui
                                .selectable_label(
                                    app.search_state.browse_section == sec,
                                    sec.label(),
                                )
                                .clicked()
                            {
                                app.search_state.browse_section = sec;
                                app.pending_actions.push(AppAction::RunArxivBrowse);
                            }
                        }
                    });
                }

                ui.add_space(8.0);
                ui.label(RichText::new("Categories").size(11.5).strong());
                ui.horizontal_wrapped(|ui| {
                    for code in QUICK_CATEGORIES {
                        let active = app
                            .search_state
                            .selected_categories
                            .iter()
                            .any(|c| c == code);
                        if ui.selectable_label(active, *code).clicked() {
                            if is_mailing {
                                app.search_state.selected_categories = vec![(*code).to_string()];
                                app.pending_actions.push(AppAction::RunArxivBrowse);
                            } else if active {
                                app.search_state
                                    .selected_categories
                                    .retain(|c| c != code);
                            } else {
                                app.search_state
                                    .selected_categories
                                    .push((*code).to_string());
                            }
                        }
                    }
                });

                egui::ComboBox::from_id_salt("arxiv_all_cats_combo")
                    .selected_text("Pick any category...")
                    .show_ui(ui, |ui| {
                        for cat in ARXIV_CATEGORIES {
                            let label = format!("{} — {}", cat.code, cat.label);
                            if ui.selectable_label(false, label).clicked() {
                                if is_mailing {
                                    app.search_state.selected_categories =
                                        vec![cat.code.to_string()];
                                    app.pending_actions.push(AppAction::RunArxivBrowse);
                                } else if !app
                                    .search_state
                                    .selected_categories
                                    .iter()
                                    .any(|c| c == cat.code)
                                {
                                    app.search_state
                                        .selected_categories
                                        .push(cat.code.to_string());
                                }
                            }
                        }
                    });

                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut app.search_state.custom_category)
                            .desired_width(140.0)
                            .hint_text("e.g. cond-mat.str-el"),
                    );
                    if theme::secondary_button(ui, "Add").clicked() {
                        let clean = app.search_state.custom_category.trim().to_string();
                        if !clean.is_empty() {
                            if is_mailing {
                                app.search_state.selected_categories = vec![clean];
                                app.pending_actions.push(AppAction::RunArxivBrowse);
                            } else if !app
                                .search_state
                                .selected_categories
                                .iter()
                                .any(|c| c == &clean)
                            {
                                app.search_state.selected_categories.push(clean);
                            }
                            app.search_state.custom_category.clear();
                        }
                    }
                });

                if !is_mailing {
                    ui.add_space(8.0);
                    ui.label(RichText::new("Date Range (YYYY-MM-DD)").size(11.5).strong());
                    ui.horizontal_wrapped(|ui| {
                        if ui.small_button("Any").clicked() {
                            app.search_state.date_from.clear();
                            app.search_state.date_to.clear();
                        }
                        if ui.small_button("7d").clicked() {
                            let now = chrono::Utc::now().date_naive();
                            app.search_state.date_from =
                                (now - chrono::Duration::days(7)).to_string();
                            app.search_state.date_to = now.to_string();
                        }
                        if ui.small_button("30d").clicked() {
                            let now = chrono::Utc::now().date_naive();
                            app.search_state.date_from =
                                (now - chrono::Duration::days(30)).to_string();
                            app.search_state.date_to = now.to_string();
                        }
                        if ui.small_button("1y").clicked() {
                            let now = chrono::Utc::now().date_naive();
                            app.search_state.date_from =
                                (now - chrono::Duration::days(365)).to_string();
                            app.search_state.date_to = now.to_string();
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut app.search_state.date_from)
                                .desired_width(95.0)
                                .hint_text("From"),
                        );
                        ui.add(
                            egui::TextEdit::singleline(&mut app.search_state.date_to)
                                .desired_width(95.0)
                                .hint_text("To"),
                        );
                    });

                    ui.add_space(6.0);
                    ui.label(RichText::new("Sort & Limit").size(11.5).strong());
                    egui::ComboBox::from_id_salt("arxiv_sort_combo")
                        .selected_text(app.search_state.sort_by.label())
                        .show_ui(ui, |ui| {
                            for s in [
                                ArxivSortBy::SubmittedDate,
                                ArxivSortBy::LastUpdatedDate,
                                ArxivSortBy::Relevance,
                            ] {
                                ui.selectable_value(&mut app.search_state.sort_by, s, s.label());
                            }
                        });
                    egui::ComboBox::from_id_salt("arxiv_order_combo")
                        .selected_text(app.search_state.sort_order.label())
                        .show_ui(ui, |ui| {
                            for o in [ArxivSortOrder::Descending, ArxivSortOrder::Ascending] {
                                ui.selectable_value(&mut app.search_state.sort_order, o, o.label());
                            }
                        });
                }

                ui.horizontal(|ui| {
                    ui.label(RichText::new("Results:").size(11.5));
                    for n in [10_usize, 15, 30, 50, 100] {
                        ui.selectable_value(&mut app.search_state.max_results, n, format!("{n}"));
                    }
                });

                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    let btn_label = if app.search_state.loading {
                        "Fetching..."
                    } else if is_mailing {
                        "Load Feed"
                    } else {
                        "Search arXiv"
                    };
                    if theme::primary_button(ui, btn_label).clicked() {
                        app.pending_actions.push(if is_mailing {
                            AppAction::RunArxivBrowse
                        } else {
                            AppAction::RunArxivSearch
                        });
                    }
                    if theme::secondary_button(ui, "Reset").clicked() {
                        app.search_state.query.clear();
                        app.search_state.date_from.clear();
                        app.search_state.date_to.clear();
                        app.search_state.selected_categories = vec!["hep-th".to_string()];
                        app.search_state.author_banner = None;
                    }
                });
            });
        });

    // Right Reader Panel
    let selected_paper = app.search_state.selected_paper.clone();
    egui::Panel::right("arxiv_reader_panel")
        .default_size(450.0)
        .min_size(340.0)
        .resizable(true)
        .frame(egui::Frame::NONE)
        .show(ui, |ui| {
            reader::render_paper_reader_panel(app, ui, selected_paper, WorkspaceTab::Search);
        });

    // Center Results Column
    egui::CentralPanel::default()
        .frame(egui::Frame::NONE)
        .show(ui, |ui| {
            let mut dismiss_author = false;
            reader::render_author_banner(
                ui,
                app.search_state.author_banner.as_ref(),
                app.search_state.author_loading,
                &mut dismiss_author,
                &mut app.pending_actions,
            );
            if dismiss_author {
                app.search_state.author_banner = None;
            }

            if app.search_state.loading {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("Querying arxiv.org...");
                });
            }
            if let Some(err) = &app.search_state.error {
                theme::card_frame().show(ui, |ui| {
                    ui.label(RichText::new(err).size(12.5).color(theme::ROSE));
                });
            }

            let saved_ids = app.saved_id_set();
            let selected_id = app
                .search_state
                .selected_paper
                .as_ref()
                .map(|p| p.id.clone());

            let result_opt = app.search_state.result.clone();
            if let Some(res) = result_opt {
                ui.horizontal(|ui| {
                    let subtitle = if let Some(meta) = &res.browse_meta {
                        format!(
                            "{} · {} ({} papers{})",
                            meta.mode,
                            meta.category,
                            res.papers.len(),
                            meta.mailing_label
                                .as_deref()
                                .map(|l| format!(" · {l}"))
                                .unwrap_or_default()
                        )
                    } else {
                        format!(
                            "Showing {} of {} results",
                            res.papers.len(),
                            res.total_results
                        )
                    };
                    ui.label(
                        RichText::new(subtitle)
                            .size(12.0)
                            .strong()
                            .color(theme::TEXT_SECONDARY),
                    );
                });
                ui.add_space(6.0);

                egui::ScrollArea::vertical()
                    .id_salt("arxiv_results_scroll")
                    .show(ui, |ui| {
                        for paper in &res.papers {
                            let is_saved = saved_ids.contains(&paper.id);
                            let is_sel = selected_id.as_deref() == Some(&paper.id);
                            render_paper_card(
                                ui,
                                paper,
                                is_saved,
                                is_sel,
                                &mut app.search_state.selected_paper,
                                &mut app.pending_actions,
                                WorkspaceTab::Search,
                            );
                            ui.add_space(8.0);
                        }
                    });
            }
        });
}

pub fn render_paper_card(
    ui: &mut egui::Ui,
    paper: &ArxivPaper,
    is_saved: bool,
    is_selected: bool,
    selected_slot: &mut Option<ArxivPaper>,
    pending_actions: &mut Vec<AppAction>,
    tab: WorkspaceTab,
) {
    let frame = egui::Frame::new()
        .fill(theme::BG_CARD)
        .stroke(egui::Stroke::new(
            if is_selected { 1.6 } else { 1.0 },
            if is_selected {
                theme::ACCENT_BLUE
            } else {
                theme::BORDER_SUBTLE
            },
        ))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::same(12));

    frame.show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            theme::pill_badge(ui, &paper.id, theme::ACCENT_BLUE_SOFT, theme::ACCENT_BLUE);
            theme::pill_badge(
                ui,
                &paper.primary_category,
                theme::BG_SUBTLE,
                theme::TEXT_SECONDARY,
            );
            if let Some(sec) = &paper.listing_section {
                let label = match sec.as_str() {
                    "cross" => "CROSS",
                    "replacement" => "REPLACE",
                    _ => "NEW",
                };
                theme::pill_badge(ui, label, theme::AMBER_SOFT, theme::AMBER);
            }
            if let Some(cites) = paper.citation_count {
                theme::pill_badge(
                    ui,
                    &format!("{cites} cites"),
                    theme::AMBER_SOFT,
                    theme::AMBER,
                );
            }
            ui.label(
                RichText::new(paper.published.get(0..10).unwrap_or(&paper.published))
                    .size(11.0)
                    .color(theme::TEXT_MUTED),
            );
        });

        ui.add_space(4.0);
        if ui
            .add(
                egui::Button::new(
                    RichText::new(&paper.title)
                        .size(13.5)
                        .strong()
                        .color(theme::TEXT_PRIMARY),
                )
                .fill(egui::Color32::TRANSPARENT)
                .frame(false),
            )
            .clicked()
        {
            *selected_slot = Some(paper.clone());
        }

        ui.horizontal_wrapped(|ui| {
            for (idx, au) in paper.authors.iter().take(6).enumerate() {
                let recid = paper
                    .author_details
                    .as_ref()
                    .and_then(|d| d.get(idx))
                    .and_then(|a| a.inspire_recid.clone());
                if ui
                    .link(RichText::new(au).size(11.5).color(theme::ACCENT_BLUE))
                    .clicked()
                {
                    pending_actions.push(AppAction::ResolveAuthor {
                        name: au.clone(),
                        inspire_recid: recid,
                        for_tab: tab,
                    });
                }
            }
            if paper.authors.len() > 6 {
                ui.label(
                    RichText::new(format!("+{} more", paper.authors.len() - 6))
                        .size(11.0)
                        .color(theme::TEXT_MUTED),
                );
            }
        });

        if !paper.abstract_text.is_empty() {
            ui.add_space(4.0);
            let snippet: String = paper.abstract_text.chars().take(240).collect();
            let suffix = if paper.abstract_text.chars().count() > 240 {
                "..."
            } else {
                ""
            };
            ui.label(
                RichText::new(format!("{snippet}{suffix}"))
                    .size(11.5)
                    .color(theme::TEXT_SECONDARY),
            );
        }

        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            if is_saved {
                theme::pill_badge(ui, "Saved", theme::EMERALD_SOFT, theme::EMERALD);
            } else if theme::primary_button(ui, "Save").clicked() {
                pending_actions.push(AppAction::SavePaper(paper.clone()));
            }
            if theme::secondary_button(ui, "Inspect").clicked() {
                *selected_slot = Some(paper.clone());
            }
            if theme::secondary_button(ui, "PDF").clicked() {
                *selected_slot = Some(paper.clone());
                pending_actions.push(AppAction::LoadPdfForReader(paper.clone()));
            }
            if theme::secondary_button(ui, "Download").clicked() {
                pending_actions.push(AppAction::DownloadAndSavePdf(paper.clone()));
            }
        });
    });
}
