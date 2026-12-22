use eframe::egui::{self, RichText};

use crate::app::{AppAction, ArxivLabApp};
use crate::citations::papers_to_bibtex_collection;
use crate::mcp::{build_local_stdio_client_config, build_online_http_client_config, get_allowed_mcp_tools};
use crate::models::{
    app_version, CustomCloudProvider, DnsPreset, McpPermissionMode, McpTransportMode, SavedPaper,
    ZoteroConnectionMode,
};
use crate::network::{format_bytes, parse_custom_dns_input, resolve_effective_dns_servers};
use crate::storage::{cached_pdf_stats, merge_library_papers};
use crate::ui::theme;

pub fn render_zotero_view(app: &mut ArxivLabApp, ui: &mut egui::Ui) {
    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.columns(2, |cols| {
            // Left: Connection Settings
            theme::card_frame().show(&mut cols[0], |ui| {
                ui.label(RichText::new("Zotero Integration").size(15.0).strong());
                ui.label(
                    RichText::new("Push saved arXiv & INSPIRE-HEP papers directly to Zotero Cloud or your local Linux Zotero Desktop.")
                        .size(12.0)
                        .color(theme::TEXT_SECONDARY),
                );
                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    ui.selectable_value(
                        &mut app.config.zotero.mode,
                        ZoteroConnectionMode::WebApi,
                        "Zotero Web API",
                    );
                    ui.selectable_value(
                        &mut app.config.zotero.mode,
                        ZoteroConnectionMode::LocalDesktop,
                        "Local Desktop Connector",
                    );
                });
                ui.add_space(6.0);

                match app.config.zotero.mode {
                    ZoteroConnectionMode::WebApi => {
                        ui.label(RichText::new("Zotero User ID").size(11.5).strong());
                        ui.text_edit_singleline(&mut app.config.zotero.user_id);
                        ui.label(RichText::new("Zotero API Key").size(11.5).strong());
                        ui.add(
                            egui::TextEdit::singleline(&mut app.config.zotero.api_key)
                                .password(true),
                        );
                    }
                    ZoteroConnectionMode::LocalDesktop => {
                        ui.label(RichText::new("Local Desktop Endpoint").size(11.5).strong());
                        ui.text_edit_singleline(&mut app.config.zotero.local_endpoint);
                    }
                }

                ui.add_space(6.0);
                ui.label(RichText::new("Default Collection Key (optional)").size(11.5).strong());
                if app.zotero_state.collections.is_empty() {
                    ui.text_edit_singleline(&mut app.config.zotero.default_collection_key);
                } else {
                    egui::ComboBox::from_id_salt("zotero_col_combo")
                        .selected_text(if app.config.zotero.default_collection_key.is_empty() {
                            "My Library (Root)"
                        } else {
                            &app.config.zotero.default_collection_key
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut app.config.zotero.default_collection_key,
                                String::new(),
                                "My Library (Root)",
                            );
                            for c in &app.zotero_state.collections {
                                ui.selectable_value(
                                    &mut app.config.zotero.default_collection_key,
                                    c.key.clone(),
                                    format!("{} ({})", c.name, c.key),
                                );
                            }
                        });
                }

                ui.checkbox(
                    &mut app.config.zotero.auto_sync_on_save,
                    "Auto-sync newly saved papers",
                );

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if theme::primary_button(ui, "Save Config").clicked() {
                        app.pending_actions.push(AppAction::SaveConfig);
                    }
                    if theme::secondary_button(
                        ui,
                        if app.zotero_state.verifying {
                            "Verifying..."
                        } else {
                            "Verify & Load Collections"
                        },
                    )
                    .clicked()
                    {
                        app.pending_actions.push(AppAction::VerifyZotero);
                    }
                });

                if let Some((ok, msg)) = &app.zotero_state.status_msg {
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(msg)
                            .size(12.0)
                            .color(if *ok { theme::EMERALD } else { theme::ROSE }),
                    );
                }
            });

            // Right: Batch Push & BibTeX Preview
            theme::card_frame().show(&mut cols[1], |ui| {
                ui.label(RichText::new("Push Saved Papers to Zotero").size(14.0).strong());
                ui.horizontal_wrapped(|ui| {
                    if theme::secondary_button(ui, "Select All").clicked() {
                        for p in &app.saved_papers {
                            app.zotero_state.selected_ids.insert(p.paper.id.clone());
                        }
                    }
                    if theme::secondary_button(ui, "Unsynced Only").clicked() {
                        app.zotero_state.selected_ids.clear();
                        for p in &app.saved_papers {
                            if p.zotero_item_key.is_none() {
                                app.zotero_state.selected_ids.insert(p.paper.id.clone());
                            }
                        }
                    }
                    if theme::secondary_button(ui, "Toggle BibTeX Preview").clicked() {
                        app.zotero_state.show_bibtex_preview =
                            !app.zotero_state.show_bibtex_preview;
                    }
                });

                ui.add_space(6.0);
                let mut selected_papers: Vec<SavedPaper> = Vec::new();
                egui::ScrollArea::vertical()
                    .id_salt("zotero_papers_scroll")
                    .max_height(280.0)
                    .show(ui, |ui| {
                        for sp in &app.saved_papers {
                            let mut checked =
                                app.zotero_state.selected_ids.contains(&sp.paper.id);
                            let label = format!(
                                "[{}] {}{}",
                                sp.paper.id,
                                sp.paper.title,
                                if sp.zotero_item_key.is_some() {
                                    "  (Synced)"
                                } else {
                                    ""
                                }
                            );
                            if ui.checkbox(&mut checked, label).changed() {
                                if checked {
                                    app.zotero_state.selected_ids.insert(sp.paper.id.clone());
                                } else {
                                    app.zotero_state.selected_ids.remove(&sp.paper.id);
                                }
                            }
                            if checked {
                                selected_papers.push(sp.clone());
                            }
                        }
                    });

                ui.add_space(8.0);
                if theme::primary_button(
                    ui,
                    if app.zotero_state.syncing {
                        "Syncing..."
                    } else {
                        "Push Selected to Zotero"
                    },
                )
                .clicked()
                {
                    app.pending_actions
                        .push(AppAction::SyncPapersToZotero(selected_papers.clone()));
                }

                if app.zotero_state.show_bibtex_preview && !selected_papers.is_empty() {
                    ui.add_space(8.0);
                    let raw_papers: Vec<_> = selected_papers.iter().map(|s| s.paper.clone()).collect();
                    let bib = papers_to_bibtex_collection(&raw_papers);
                    theme::subtle_frame().show(ui, |ui| {
                        egui::ScrollArea::vertical()
                            .max_height(180.0)
                            .show(ui, |ui| {
                                ui.label(RichText::new(bib).monospace().size(11.0));
                            });
                    });
                }
            });
        });
    });
}

pub fn render_cloud_sync_view(app: &mut ArxivLabApp, ui: &mut egui::Ui) {
    egui::ScrollArea::vertical().show(ui, |ui| {
        if let Some((ok, msg)) = &app.cloud_state.status_msg {
            theme::card_frame().show(ui, |ui| {
                ui.label(
                    RichText::new(msg)
                        .size(12.5)
                        .strong()
                        .color(if *ok { theme::EMERALD } else { theme::ROSE }),
                );
            });
            ui.add_space(8.0);
        }

        ui.columns(2, |cols| {
            // Left: Google Drive OAuth Loopback Sync
            theme::card_frame().show(&mut cols[0], |ui| {
                ui.label(RichText::new("Google Drive Sync (OAuth Desktop Loopback)").size(14.5).strong());
                ui.label(
                    RichText::new("Sign in with Google via system browser loopback OAuth 2.0 and store arxivlab-library.json in your Drive AppData folder.")
                        .size(11.5)
                        .color(theme::TEXT_SECONDARY),
                );
                ui.add_space(6.0);
                ui.label(RichText::new("Google OAuth Client ID").size(11.5).strong());
                ui.text_edit_singleline(&mut app.config.google_drive.client_id);
                ui.label(RichText::new("Client Secret (optional for Desktop OAuth)").size(11.5).strong());
                ui.add(
                    egui::TextEdit::singleline(&mut app.config.google_drive.client_secret)
                        .password(true),
                );

                if let Some(email) = &app.config.google_drive.user_email {
                    ui.add_space(4.0);
                    theme::pill_badge(
                        ui,
                        &format!("Signed in: {email}"),
                        theme::EMERALD_SOFT,
                        theme::EMERALD,
                    );
                }
                if let Some(ts) = &app.config.google_drive.last_synced_at {
                    ui.label(
                        RichText::new(format!("Last synced: {ts}"))
                            .size(11.0)
                            .color(theme::TEXT_MUTED),
                    );
                }

                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    if theme::secondary_button(ui, "Save OAuth Config").clicked() {
                        app.pending_actions.push(AppAction::SaveConfig);
                    }
                    if app.config.google_drive.access_token.is_empty() {
                        if theme::primary_button(ui, "Sign in with Google").clicked() {
                            app.pending_actions.push(AppAction::GoogleDriveSignIn);
                        }
                    } else {
                        if theme::primary_button(ui, "Push to Drive").clicked() {
                            app.pending_actions.push(AppAction::GoogleDrivePush);
                        }
                        if theme::secondary_button(ui, "Pull & Merge").clicked() {
                            app.pending_actions.push(AppAction::GoogleDrivePull);
                        }
                        if theme::secondary_button(ui, "Sign Out").clicked() {
                            app.config.google_drive.access_token.clear();
                            app.config.google_drive.refresh_token.clear();
                            app.config.google_drive.user_email = None;
                            app.pending_actions.push(AppAction::SaveConfig);
                        }
                    }
                });
            });

            // Right: WebDAV / Custom HTTP & Local Snapshot
            theme::card_frame().show(&mut cols[1], |ui| {
                ui.label(RichText::new("WebDAV / Custom Cloud & Local Backup").size(14.5).strong());
                ui.horizontal(|ui| {
                    ui.selectable_value(
                        &mut app.config.cloud.provider,
                        CustomCloudProvider::Webdav,
                        "WebDAV (Nextcloud / ownCloud)",
                    );
                    ui.selectable_value(
                        &mut app.config.cloud.provider,
                        CustomCloudProvider::CustomHttp,
                        "Custom HTTP JSON",
                    );
                });
                ui.add_space(6.0);
                ui.label(RichText::new("Endpoint URL").size(11.5).strong());
                ui.text_edit_singleline(&mut app.config.cloud.endpoint_url);
                if app.config.cloud.provider == CustomCloudProvider::Webdav {
                    ui.label(RichText::new("Remote Folder Path").size(11.5).strong());
                    ui.text_edit_singleline(&mut app.config.cloud.remote_path);
                    ui.label(RichText::new("Username").size(11.5).strong());
                    ui.text_edit_singleline(&mut app.config.cloud.username);
                }
                ui.label(RichText::new("Password / Bearer Token").size(11.5).strong());
                ui.add(
                    egui::TextEdit::singleline(&mut app.config.cloud.password_or_token)
                        .password(true),
                );
                if app.config.cloud.provider == CustomCloudProvider::Webdav {
                    ui.checkbox(
                        &mut app.config.cloud.include_cached_pdfs,
                        "Also upload cached PDFs (/pdfs/)",
                    );
                }

                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    if theme::secondary_button(ui, "Save Cloud Config").clicked() {
                        app.pending_actions.push(AppAction::SaveConfig);
                    }
                    if theme::secondary_button(ui, "Test Connection").clicked() {
                        app.pending_actions.push(AppAction::TestCustomCloud);
                    }
                    if theme::primary_button(ui, "Push Backup").clicked() {
                        app.pending_actions.push(AppAction::PushCustomCloud);
                    }
                    if theme::secondary_button(ui, "Pull & Merge").clicked() {
                        app.pending_actions.push(AppAction::PullCustomCloud);
                    }
                });

                ui.separator();
                ui.label(RichText::new("Local JSON Snapshot").size(12.5).strong());
                ui.horizontal_wrapped(|ui| {
                    if theme::secondary_button(ui, "Export JSON Backup").clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .set_file_name("arxivlab-library-backup.json")
                            .add_filter("JSON", &["json"])
                            .save_file()
                        {
                            let json = serde_json::to_string_pretty(&serde_json::json!({
                                "app": "arXivLab",
                                "version": app_version(),
                                "exportedAt": chrono::Utc::now().to_rfc3339(),
                                "papers": app.saved_papers,
                            }))
                            .unwrap_or_default();
                            let _ = std::fs::write(&path, json);
                            app.pending_actions.push(AppAction::ShowBanner(
                                true,
                                format!("Exported JSON backup to {}", path.display()),
                            ));
                        }
                    }
                    if theme::secondary_button(ui, "Import & Merge JSON").clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("JSON", &["json"])
                            .pick_file()
                        {
                            if let Ok(raw) = std::fs::read_to_string(&path) {
                                if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) {
                                    let arr_val = if val.is_array() {
                                        Some(val)
                                    } else {
                                        val.get("papers").cloned()
                                    };
                                    if let Some(av) = arr_val {
                                        if let Ok(papers) =
                                            serde_json::from_value::<Vec<SavedPaper>>(av)
                                        {
                                            if let Ok((next, added)) =
                                                merge_library_papers(&app.paths, papers)
                                            {
                                                app.saved_papers = next;
                                                app.cloud_state.status_msg = Some((
                                                    true,
                                                    format!(
                                                        "Imported snapshot ({added} new paper(s) merged)."
                                                    ),
                                                ));
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                });
            });
        });
    });
}

pub fn render_mcp_mode_view(app: &mut ArxivLabApp, ui: &mut egui::Ui) {
    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.columns(2, |cols| {
            // Left: Server Policy & Client Configs
            theme::card_frame().show(&mut cols[0], |ui| {
                ui.label(RichText::new("MCP Server for AI Agents").size(15.0).strong());
                ui.label(
                    RichText::new(format!(
                        "Embedded Streamable HTTP & SSE server active on http://127.0.0.1:{} (plus native --mcp-stdio CLI mode).",
                        app.mcp_state.server_port
                    ))
                    .size(11.5)
                    .color(theme::TEXT_SECONDARY),
                );
                ui.add_space(6.0);

                ui.label(RichText::new("Transport Mode").size(11.5).strong());
                ui.horizontal(|ui| {
                    ui.selectable_value(
                        &mut app.config.mcp.transport_mode,
                        McpTransportMode::LocalStdio,
                        "Local Stdio (--mcp-stdio)",
                    );
                    ui.selectable_value(
                        &mut app.config.mcp.transport_mode,
                        McpTransportMode::OnlineHttp,
                        "Local HTTP / SSE",
                    );
                });

                ui.add_space(4.0);
                ui.label(RichText::new("Permission Policy").size(11.5).strong());
                ui.horizontal(|ui| {
                    ui.selectable_value(
                        &mut app.config.mcp.permission_mode,
                        McpPermissionMode::ReadSave,
                        "Read & Save",
                    );
                    ui.selectable_value(
                        &mut app.config.mcp.permission_mode,
                        McpPermissionMode::ReadOnly,
                        "Read Only",
                    );
                });

                ui.checkbox(
                    &mut app.config.mcp.require_bearer_token,
                    "Require Bearer Token on HTTP/SSE endpoints",
                );
                ui.checkbox(
                    &mut app.config.mcp.allow_zotero_push_from_agent,
                    "Allow save_paper tool to push to Zotero",
                );

                ui.horizontal(|ui| {
                    ui.label(RichText::new("Bearer Token:").size(11.5).strong());
                    if app.mcp_state.show_token {
                        ui.label(RichText::new(&app.config.mcp.bearer_token).monospace().size(11.0));
                    } else {
                        ui.label(RichText::new("••••••••••••••••••••").monospace().size(11.0));
                    }
                    if ui
                        .small_button(if app.mcp_state.show_token { "Hide" } else { "Show" })
                        .clicked()
                    {
                        app.mcp_state.show_token = !app.mcp_state.show_token;
                    }
                    if ui.small_button("Rotate").clicked() {
                        app.pending_actions.push(AppAction::RotateMcpToken);
                    }
                });

                if theme::primary_button(ui, "Save MCP Policy").clicked() {
                    app.pending_actions.push(AppAction::SaveConfig);
                }

                ui.separator();
                let exe_path = std::env::current_exe()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|_| "arxivlab".to_string());
                let snippet = match app.config.mcp.transport_mode {
                    McpTransportMode::LocalStdio => build_local_stdio_client_config(&exe_path),
                    McpTransportMode::OnlineHttp => build_online_http_client_config(&app.config.mcp),
                };
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Client Config (Claude Desktop / Cursor)").size(12.0).strong());
                    if theme::secondary_button(ui, "Copy JSON").clicked() {
                        ui.ctx().copy_text(snippet.clone());
                    }
                });
                theme::subtle_frame().show(ui, |ui| {
                    ui.label(RichText::new(&snippet).monospace().size(11.0));
                });
            });

            // Right: Live MCP Sandbox & Activity Log
            theme::card_frame().show(&mut cols[1], |ui| {
                ui.label(RichText::new("Interactive MCP Tool Sandbox").size(14.0).strong());
                let allowed = get_allowed_mcp_tools(app.config.mcp.permission_mode);
                ui.horizontal_wrapped(|ui| {
                    for tool in &allowed {
                        let active = app.mcp_state.selected_tool == tool.name;
                        if ui.selectable_label(active, tool.name).clicked() {
                            app.mcp_state.selected_tool = tool.name.to_string();
                            app.mcp_state.tool_args_json = match tool.name {
                                "search_arxiv" => {
                                    "{\n  \"query\": \"holographic\",\n  \"categories\": [\"hep-th\"],\n  \"max_results\": 3\n}".to_string()
                                }
                                "read_paper" => {
                                    "{\n  \"arxiv_id\": \"hep-th/9711200\",\n  \"include_full_text\": false\n}".to_string()
                                }
                                "save_paper" => {
                                    "{\n  \"arxiv_id\": \"hep-th/9711200\",\n  \"tags\": [\"mcp-agent\"]\n}".to_string()
                                }
                                "export_bibtex" => {
                                    "{\n  \"arxiv_id\": \"hep-th/9711200\"\n}".to_string()
                                }
                                _ => "{}".to_string(),
                            };
                        }
                    }
                });

                ui.add_space(6.0);
                ui.label(RichText::new("Arguments JSON:").size(11.5).strong());
                ui.add(
                    egui::TextEdit::multiline(&mut app.mcp_state.tool_args_json)
                        .code_editor()
                        .desired_rows(4)
                        .desired_width(f32::INFINITY),
                );
                ui.add_space(4.0);
                if theme::primary_button(
                    ui,
                    if app.mcp_state.running_sandbox {
                        "Running..."
                    } else {
                        "Execute Tool"
                    },
                )
                .clicked()
                {
                    app.pending_actions.push(AppAction::RunMcpSandboxTool);
                }

                if let Some(out) = &app.mcp_state.sandbox_output {
                    ui.add_space(6.0);
                    theme::subtle_frame().show(ui, |ui| {
                        egui::ScrollArea::vertical()
                            .id_salt("mcp_sandbox_out")
                            .max_height(180.0)
                            .show(ui, |ui| {
                                ui.label(RichText::new(out).monospace().size(10.5));
                            });
                    });
                }

                ui.separator();
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("MCP Activity Log ({})", app.mcp_state.activity.len()))
                            .size(12.5)
                            .strong(),
                    );
                    if ui.small_button("Refresh").clicked() {
                        app.pending_actions.push(AppAction::RefreshMcpActivity);
                    }
                });
                egui::ScrollArea::vertical()
                    .id_salt("mcp_activity_scroll")
                    .max_height(160.0)
                    .show(ui, |ui| {
                        for entry in &app.mcp_state.activity {
                            ui.label(
                                RichText::new(format!(
                                    "[{}] {} {} -> {} ({}ms)",
                                    entry.transport,
                                    entry.method,
                                    entry.tool_name.as_deref().unwrap_or(""),
                                    entry.summary,
                                    entry.duration_ms
                                ))
                                .size(11.0)
                                .color(if entry.status == "ok" {
                                    theme::TEXT_SECONDARY
                                } else {
                                    theme::ROSE
                                }),
                            );
                        }
                    });
            });
        });
    });
}

pub fn render_settings_view(app: &mut ArxivLabApp, ui: &mut egui::Ui) {
    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.columns(2, |cols| {
            // Left: Custom DNS Resolver
            theme::card_frame().show(&mut cols[0], |ui| {
                ui.label(RichText::new("Network & Custom DNS Resolver").size(15.0).strong());
                ui.label(
                    RichText::new("Override OS DNS with pure-Rust Hickory DNS for arXiv, INSPIRE-HEP, and Zotero requests.")
                        .size(11.5)
                        .color(theme::TEXT_SECONDARY),
                );
                ui.add_space(6.0);

                for preset in DnsPreset::all() {
                    ui.radio_value(&mut app.config.network.dns_preset, preset, preset.label());
                    ui.label(
                        RichText::new(format!("   {}", preset.description()))
                            .size(11.0)
                            .color(theme::TEXT_MUTED),
                    );
                }

                if app.config.network.dns_preset == DnsPreset::Custom {
                    ui.add_space(4.0);
                    ui.label(RichText::new("Custom DNS IPs (comma or space separated)").size(11.5).strong());
                    ui.text_edit_singleline(&mut app.settings_state.custom_dns_text);
                }

                ui.add_space(6.0);
                ui.checkbox(
                    &mut app.config.network.use_custom_dns_for_arxiv,
                    "Use custom DNS for arXiv & INSPIRE-HEP",
                );
                ui.checkbox(
                    &mut app.config.network.use_custom_dns_for_zotero,
                    "Use custom DNS for Zotero Web API",
                );

                let effective = resolve_effective_dns_servers(&app.config.network);
                ui.label(
                    RichText::new(format!(
                        "Effective DNS: {}",
                        if effective.is_empty() {
                            "OS System Resolver".to_string()
                        } else {
                            effective.join(", ")
                        }
                    ))
                    .size(11.5)
                    .color(theme::ACCENT_BLUE),
                );

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if theme::primary_button(ui, "Save DNS Settings").clicked() {
                        if app.config.network.dns_preset == DnsPreset::Custom {
                            let (valid, invalid) =
                                parse_custom_dns_input(&app.settings_state.custom_dns_text);
                            if !invalid.is_empty() {
                                app.pending_actions.push(AppAction::ShowBanner(
                                    false,
                                    format!("Invalid DNS IP(s): {}", invalid.join(", ")),
                                ));
                                return;
                            }
                            if valid.is_empty() {
                                app.pending_actions.push(AppAction::ShowBanner(
                                    false,
                                    "Enter at least one valid IPv4 or IPv6 DNS server.".to_string(),
                                ));
                                return;
                            }
                            app.config.network.custom_dns_servers = valid;
                        }
                        app.pending_actions.push(AppAction::SaveConfig);
                    }
                    if theme::secondary_button(
                        ui,
                        if app.settings_state.testing_dns {
                            "Probing..."
                        } else {
                            "Test DNS Latency"
                        },
                    )
                    .clicked()
                    {
                        app.pending_actions.push(AppAction::TestDns);
                    }
                });

                if let Some((servers, results)) = &app.settings_state.dns_probe {
                    ui.add_space(8.0);
                    theme::subtle_frame().show(ui, |ui| {
                        ui.label(
                            RichText::new(format!(
                                "Probe servers: {}",
                                if servers.is_empty() {
                                    "System".to_string()
                                } else {
                                    servers.join(", ")
                                }
                            ))
                            .size(11.5)
                            .strong(),
                        );
                        for r in results {
                            if r.ok {
                                ui.label(
                                    RichText::new(format!(
                                        "✓ {} -> {} ({} ms)",
                                        r.hostname,
                                        r.addresses.join(", "),
                                        r.latency_ms
                                    ))
                                    .size(11.0)
                                    .color(theme::EMERALD),
                                );
                            } else {
                                ui.label(
                                    RichText::new(format!(
                                        "✗ {} -> {}",
                                        r.hostname,
                                        r.error.as_deref().unwrap_or("Failed")
                                    ))
                                    .size(11.0)
                                    .color(theme::ROSE),
                                );
                            }
                        }
                    });
                }
            });

            // Right: Desktop App & Local Storage Info
            theme::card_frame().show(&mut cols[1], |ui| {
                ui.label(RichText::new("Desktop Workstation & Storage").size(15.0).strong());
                ui.add_space(6.0);
                let (pdf_count, pdf_bytes) = cached_pdf_stats(&app.paths);
                theme::subtle_frame().show(ui, |ui| {
                    ui.label(RichText::new(format!("Version: arXivLab v{}", app_version())).size(12.0).strong());
                    ui.label(RichText::new(format!("OS / Arch: {} / {}", std::env::consts::OS, std::env::consts::ARCH)).size(11.5));
                    ui.label(RichText::new(format!("Data Directory: {}", app.paths.data_dir.display())).size(11.5));
                    ui.label(RichText::new(format!("Saved Papers: {}", app.saved_papers.len())).size(11.5));
                    ui.label(
                        RichText::new(format!(
                            "Cached PDFs: {} file(s) ({})",
                            pdf_count,
                            format_bytes(pdf_bytes)
                        ))
                        .size(11.5),
                    );
                });

                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    if theme::secondary_button(ui, "Open Data Folder").clicked() {
                        let _ = open::that(&app.paths.data_dir);
                    }
                    if theme::secondary_button(ui, "Clear Cached PDFs").clicked() {
                        if let Ok(entries) = std::fs::read_dir(&app.paths.pdfs_dir) {
                            for entry in entries.flatten() {
                                let _ = std::fs::remove_file(entry.path());
                            }
                        }
                        app.pending_actions.push(AppAction::ShowBanner(
                            true,
                            "Cleared cached PDF files from disk.".to_string(),
                        ));
                    }
                });

                ui.separator();
                ui.label(RichText::new("Linux AppImage & CLI").size(13.0).strong());
                ui.label(
                    RichText::new("Launch with --mcp-stdio to attach this AppImage directly to Claude Desktop, Cursor, or Gemini CLI as a local MCP server.")
                        .size(11.5)
                        .color(theme::TEXT_SECONDARY),
                );
            });
        });
    });
}
