use eframe::egui::{self, CornerRadius, RichText};

use crate::app::{AppAction, ArxivLabApp, InspireSectionMode, WorkspaceTab};
use crate::models::{InspireJobStatus, InspireSearchField, InspireSortBy};
use crate::ui::{reader, search_view, theme};

const INSPIRE_DOC_TYPES: &[(&str, &str)] = &[
    ("", "All types"),
    ("article", "Article"),
    ("thesis", "Thesis"),
    ("book", "Book"),
    ("proceedings", "Proceedings"),
    ("conference paper", "Conference Paper"),
    ("note", "Note"),
    ("report", "Report"),
    ("lectures", "Lectures"),
];

const INSPIRE_SUBJECTS: &[&str] = &[
    "",
    "Theory-HEP",
    "Phenomenology-HEP",
    "Experiment-HEP",
    "Lattice",
    "Astrophysics",
    "General Physics",
    "Gravitation and Cosmology",
    "Quantum Physics",
    "Math and Math Physics",
    "Computing",
];

pub fn render_inspire_workspace(app: &mut ArxivLabApp, ui: &mut egui::Ui) {
    // Left Sidebar
    egui::Panel::left("inspire_filters_panel")
        .default_size(270.0)
        .min_size(230.0)
        .max_size(340.0)
        .resizable(true)
        .frame(theme::card_frame())
        .show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.label(RichText::new("INSPIRE-HEP Section").size(12.0).strong());
                ui.horizontal(|ui| {
                    if ui
                        .selectable_label(
                            app.inspire_state.mode == InspireSectionMode::Literature,
                            "Literature",
                        )
                        .clicked()
                    {
                        app.inspire_state.mode = InspireSectionMode::Literature;
                    }
                    if ui
                        .selectable_label(
                            app.inspire_state.mode == InspireSectionMode::Jobs,
                            "HEP Jobs",
                        )
                        .clicked()
                    {
                        app.inspire_state.mode = InspireSectionMode::Jobs;
                        if app.inspire_state.jobs_result.is_none() {
                            app.pending_actions.push(AppAction::RunInspireJobs);
                        }
                    }
                });
                ui.add_space(8.0);

                match app.inspire_state.mode {
                    InspireSectionMode::Literature => {
                        ui.label(RichText::new("Literature Query").size(11.5).strong());
                        let q_resp = ui.add(
                            egui::TextEdit::singleline(&mut app.inspire_state.lit_params.query)
                                .desired_width(f32::INFINITY)
                                .hint_text("e.g. Witten, AdS/CFT, 1706.03762..."),
                        );
                        if q_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                            app.pending_actions.push(AppAction::RunInspireLiterature);
                        }

                        ui.add_space(6.0);
                        ui.label(RichText::new("Field").size(11.5).strong());
                        egui::ComboBox::from_id_salt("inspire_field_combo")
                            .selected_text(app.inspire_state.lit_params.field.label())
                            .show_ui(ui, |ui| {
                                for f in [
                                    InspireSearchField::All,
                                    InspireSearchField::Title,
                                    InspireSearchField::Author,
                                    InspireSearchField::Abstract,
                                    InspireSearchField::Eprint,
                                    InspireSearchField::Collaboration,
                                ] {
                                    ui.selectable_value(
                                        &mut app.inspire_state.lit_params.field,
                                        f,
                                        f.label(),
                                    );
                                }
                            });

                        ui.add_space(6.0);
                        ui.label(RichText::new("Document Type").size(11.5).strong());
                        let current_dt_label = INSPIRE_DOC_TYPES
                            .iter()
                            .find(|(code, _)| *code == app.inspire_state.lit_params.document_type)
                            .map(|(_, l)| *l)
                            .unwrap_or("All types");
                        egui::ComboBox::from_id_salt("inspire_doctype_combo")
                            .selected_text(current_dt_label)
                            .show_ui(ui, |ui| {
                                for (code, label) in INSPIRE_DOC_TYPES {
                                    if ui
                                        .selectable_label(
                                            app.inspire_state.lit_params.document_type == *code,
                                            *label,
                                        )
                                        .clicked()
                                    {
                                        app.inspire_state.lit_params.document_type =
                                            (*code).to_string();
                                    }
                                }
                            });

                        ui.add_space(6.0);
                        ui.label(RichText::new("Subject").size(11.5).strong());
                        let cur_subj = if app.inspire_state.lit_params.subject.is_empty() {
                            "All subjects"
                        } else {
                            &app.inspire_state.lit_params.subject
                        };
                        egui::ComboBox::from_id_salt("inspire_subject_combo")
                            .selected_text(cur_subj)
                            .show_ui(ui, |ui| {
                                for subj in INSPIRE_SUBJECTS {
                                    let label = if subj.is_empty() { "All subjects" } else { *subj };
                                    if ui
                                        .selectable_label(
                                            app.inspire_state.lit_params.subject == *subj,
                                            label,
                                        )
                                        .clicked()
                                    {
                                        app.inspire_state.lit_params.subject = (*subj).to_string();
                                    }
                                }
                            });

                        ui.add_space(6.0);
                        ui.label(RichText::new("Years & Min Citations").size(11.5).strong());
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::TextEdit::singleline(
                                    &mut app.inspire_state.lit_params.year_from,
                                )
                                .desired_width(70.0)
                                .hint_text("From"),
                            );
                            ui.add(
                                egui::TextEdit::singleline(
                                    &mut app.inspire_state.lit_params.year_to,
                                )
                                .desired_width(70.0)
                                .hint_text("To"),
                            );
                        });
                        ui.horizontal(|ui| {
                            ui.label("Min cites:");
                            ui.add(
                                egui::TextEdit::singleline(
                                    &mut app.inspire_state.min_citations_text,
                                )
                                .desired_width(70.0),
                            );
                        });

                        ui.add_space(6.0);
                        ui.label(RichText::new("Sort By").size(11.5).strong());
                        egui::ComboBox::from_id_salt("inspire_sort_combo")
                            .selected_text(app.inspire_state.lit_params.sort_by.label())
                            .show_ui(ui, |ui| {
                                for s in [
                                    InspireSortBy::MostRecent,
                                    InspireSortBy::MostCited,
                                    InspireSortBy::BestMatch,
                                ] {
                                    ui.selectable_value(
                                        &mut app.inspire_state.lit_params.sort_by,
                                        s,
                                        s.label(),
                                    );
                                }
                            });

                        ui.add_space(10.0);
                        if theme::primary_button(
                            ui,
                            if app.inspire_state.loading {
                                "Searching..."
                            } else {
                                "Search INSPIRE Literature"
                            },
                        )
                        .clicked()
                        {
                            app.pending_actions.push(AppAction::RunInspireLiterature);
                        }
                    }
                    InspireSectionMode::Jobs => {
                        ui.label(RichText::new("Jobs Search").size(11.5).strong());
                        ui.add(
                            egui::TextEdit::singleline(&mut app.inspire_state.job_params.query)
                                .desired_width(f32::INFINITY)
                                .hint_text("Institution, topic, or keyword..."),
                        );
                        ui.add_space(6.0);
                        ui.label(RichText::new("Status").size(11.5).strong());
                        ui.horizontal(|ui| {
                            for st in [
                                InspireJobStatus::Open,
                                InspireJobStatus::Closed,
                                InspireJobStatus::All,
                            ] {
                                ui.selectable_value(
                                    &mut app.inspire_state.job_params.status,
                                    st,
                                    st.label(),
                                );
                            }
                        });
                        ui.add_space(6.0);
                        ui.label(RichText::new("Rank (e.g. POSTDOC, PHD)").size(11.5).strong());
                        ui.add(
                            egui::TextEdit::singleline(&mut app.inspire_state.job_params.rank)
                                .desired_width(f32::INFINITY),
                        );
                        ui.label(RichText::new("Region (e.g. Europe, North America)").size(11.5).strong());
                        ui.add(
                            egui::TextEdit::singleline(&mut app.inspire_state.job_params.region)
                                .desired_width(f32::INFINITY),
                        );
                        ui.label(RichText::new("arXiv Category (e.g. hep-th)").size(11.5).strong());
                        ui.add(
                            egui::TextEdit::singleline(&mut app.inspire_state.job_params.category)
                                .desired_width(f32::INFINITY),
                        );

                        ui.add_space(10.0);
                        if theme::primary_button(
                            ui,
                            if app.inspire_state.loading {
                                "Searching..."
                            } else {
                                "Search HEP Jobs"
                            },
                        )
                        .clicked()
                        {
                            app.pending_actions.push(AppAction::RunInspireJobs);
                        }
                    }
                }
            });
        });

    // Right Reader / Job Inspector Panel
    match app.inspire_state.mode {
        InspireSectionMode::Literature => {
            let sel = app.inspire_state.selected_paper.clone();
            egui::Panel::right("inspire_reader_panel")
                .default_size(450.0)
                .min_size(340.0)
                .resizable(true)
                .frame(egui::Frame::NONE)
                .show(ui, |ui| {
                    reader::render_paper_reader_panel(app, ui, sel, WorkspaceTab::Inspire);
                });
        }
        InspireSectionMode::Jobs => {
            let sel_job = app.inspire_state.selected_job.clone();
            egui::Panel::right("inspire_job_panel")
                .default_size(450.0)
                .min_size(340.0)
                .resizable(true)
                .frame(theme::card_frame())
                .show(ui, |ui| {
                    if let Some(job) = sel_job {
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            theme::pill_badge(
                                ui,
                                &job.status.to_uppercase(),
                                theme::EMERALD_SOFT,
                                theme::EMERALD,
                            );
                            ui.add_space(4.0);
                            ui.label(RichText::new(&job.position).size(15.0).strong());
                            if !job.institutions.is_empty() {
                                ui.label(
                                    RichText::new(job.institutions.join(" · "))
                                        .size(12.5)
                                        .color(theme::ACCENT_BLUE),
                                );
                            }
                            ui.add_space(6.0);
                            if let Some(dl) = &job.deadline_date {
                                ui.label(RichText::new(format!("Deadline: {dl}")).size(11.5));
                            }
                            if !job.ranks.is_empty() {
                                ui.label(
                                    RichText::new(format!("Ranks: {}", job.ranks.join(", ")))
                                        .size(11.5),
                                );
                            }
                            if !job.regions.is_empty() {
                                ui.label(
                                    RichText::new(format!("Regions: {}", job.regions.join(", ")))
                                        .size(11.5),
                                );
                            }
                            ui.separator();
                            ui.label(RichText::new(&job.description_text).size(12.0));
                            ui.add_space(8.0);
                            if ui.link("Open on INSPIRE-HEP Jobs").clicked() {
                                let _ = open::that(&job.inspire_url);
                            }
                            for url in &job.urls {
                                if ui.link(url).clicked() {
                                    let _ = open::that(url);
                                }
                            }
                        });
                    } else {
                        ui.label(
                            RichText::new("Select a job posting to read full details.")
                                .size(12.5)
                                .color(theme::TEXT_MUTED),
                        );
                    }
                });
        }
    }

    // Center Results
    egui::CentralPanel::default()
        .frame(egui::Frame::NONE)
        .show(ui, |ui| {
            let mut dismiss_author = false;
            reader::render_author_banner(
                ui,
                app.inspire_state.author_banner.as_ref(),
                app.inspire_state.author_loading,
                &mut dismiss_author,
                &mut app.pending_actions,
            );
            if dismiss_author {
                app.inspire_state.author_banner = None;
            }

            if app.inspire_state.loading {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("Querying inspirehep.net...");
                });
            }
            if let Some(err) = &app.inspire_state.error {
                theme::card_frame().show(ui, |ui| {
                    ui.label(RichText::new(err).size(12.5).color(theme::ROSE));
                });
            }

            match app.inspire_state.mode {
                InspireSectionMode::Literature => {
                    let saved_ids = app.saved_id_set();
                    let sel_id = app
                        .inspire_state
                        .selected_paper
                        .as_ref()
                        .map(|p| p.id.clone());
                    let res_opt = app.inspire_state.lit_result.clone();
                    if let Some(res) = res_opt {
                        ui.label(
                            RichText::new(format!(
                                "INSPIRE Literature: {} of {} hits",
                                res.papers.len(),
                                res.total_results
                            ))
                            .size(12.0)
                            .strong()
                            .color(theme::TEXT_SECONDARY),
                        );
                        ui.add_space(6.0);
                        egui::ScrollArea::vertical()
                            .id_salt("inspire_lit_scroll")
                            .show(ui, |ui| {
                                for paper in &res.papers {
                                    let is_saved = saved_ids.contains(&paper.id);
                                    let is_sel = sel_id.as_deref() == Some(&paper.id);
                                    search_view::render_paper_card(
                                        ui,
                                        paper,
                                        is_saved,
                                        is_sel,
                                        &mut app.inspire_state.selected_paper,
                                        &mut app.pending_actions,
                                        WorkspaceTab::Inspire,
                                    );
                                    ui.add_space(8.0);
                                }
                            });
                    } else if !app.inspire_state.loading {
                        theme::card_frame().show(ui, |ui| {
                            ui.label("Click 'Search INSPIRE Literature' to query INSPIRE-HEP.");
                        });
                    }
                }
                InspireSectionMode::Jobs => {
                    let jobs_opt = app.inspire_state.jobs_result.clone();
                    if let Some(res) = jobs_opt {
                        ui.label(
                            RichText::new(format!(
                                "HEP Jobs: {} of {} openings",
                                res.jobs.len(),
                                res.total_results
                            ))
                            .size(12.0)
                            .strong()
                            .color(theme::TEXT_SECONDARY),
                        );
                        ui.add_space(6.0);
                        egui::ScrollArea::vertical()
                            .id_salt("inspire_jobs_scroll")
                            .show(ui, |ui| {
                                for job in &res.jobs {
                                    let is_sel = app
                                        .inspire_state
                                        .selected_job
                                        .as_ref()
                                        .map(|j| j.id == job.id)
                                        .unwrap_or(false);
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
                                                &job.status,
                                                theme::EMERALD_SOFT,
                                                theme::EMERALD,
                                            );
                                            for r in &job.ranks {
                                                theme::pill_badge(
                                                    ui,
                                                    r,
                                                    theme::ACCENT_BLUE_SOFT,
                                                    theme::ACCENT_BLUE,
                                                );
                                            }
                                        });
                                        ui.add_space(4.0);
                                        if ui
                                            .add(
                                                egui::Button::new(
                                                    RichText::new(&job.position)
                                                        .size(13.5)
                                                        .strong()
                                                        .color(theme::TEXT_PRIMARY),
                                                )
                                                .fill(egui::Color32::TRANSPARENT)
                                                .frame(false),
                                            )
                                            .clicked()
                                        {
                                            app.inspire_state.selected_job = Some(job.clone());
                                        }
                                        ui.label(
                                            RichText::new(job.institutions.join(" · "))
                                                .size(12.0)
                                                .color(theme::TEXT_SECONDARY),
                                        );
                                        if let Some(dl) = &job.deadline_date {
                                            ui.label(
                                                RichText::new(format!("Deadline: {dl}"))
                                                    .size(11.0)
                                                    .color(theme::TEXT_MUTED),
                                            );
                                        }
                                    });
                                    ui.add_space(8.0);
                                }
                            });
                    }
                }
            }
        });
}
