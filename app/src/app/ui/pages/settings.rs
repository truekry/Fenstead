//! The settings page: categories on the left, one form on the right.

use super::*;

fn settings_head(ui: &mut Ui, title: &str, note: &str) {
    ui.label(caps(title, C::accent_deep()));
    ui.add(Label::new(RichText::new(note).size(10.5).color(C::ink_soft())).wrap());
    ui.add_space(8.0);
}

/// One look as a small preview: sidebar, page lines and accent, drawn in the
/// palette the button would switch to.
fn look_card(ui: &mut Ui, look: crate::theme::Look, selected: bool) -> Response {
    let palette = crate::theme::palette_for(look);
    let width = 168.0;
    let preview_height = 48.0;
    Frame::NONE
        .fill(palette.paper)
        .stroke(Stroke::new(
            1.0_f32,
            if selected {
                palette.accent
            } else {
                palette.line
            },
        ))
        .corner_radius(theme::radius(9))
        .inner_margin(Margin::symmetric(9, 8))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.set_width(width);
                let (rect, _) =
                    ui.allocate_exact_size(Vec2::new(width, preview_height), Sense::hover());
                {
                    let sidebar_width = 34.0;
                    let sidebar = egui::Rect::from_min_size(
                        rect.min,
                        Vec2::new(sidebar_width, preview_height),
                    );
                    let page = egui::Rect::from_min_size(
                        egui::pos2(rect.min.x + sidebar_width, rect.min.y),
                        Vec2::new(rect.width() - sidebar_width, preview_height),
                    );
                    let painter = ui.painter();
                    painter.rect_filled(page, theme::radius(4), palette.panel);
                    painter.rect_filled(sidebar, theme::radius(4), palette.sidebar);
                    for (index, line_width) in [18.0, 13.0, 21.0].into_iter().enumerate() {
                        let line = egui::Rect::from_min_size(
                            egui::pos2(
                                sidebar.left() + 7.0,
                                sidebar.top() + 10.0 + index as f32 * 7.0,
                            ),
                            Vec2::new(line_width, 2.0),
                        );
                        painter.rect_filled(line, 1.0, palette.sidebar_muted);
                    }
                    for (index, line_width) in [74.0, 92.0, 58.0].into_iter().enumerate() {
                        let line = egui::Rect::from_min_size(
                            egui::pos2(page.left() + 9.0, page.top() + 10.0 + index as f32 * 7.0),
                            Vec2::new(line_width, 2.0),
                        );
                        painter.rect_filled(
                            line,
                            1.0,
                            if index == 0 {
                                palette.ink
                            } else {
                                palette.muted
                            },
                        );
                    }
                    let accent = egui::Rect::from_min_size(
                        egui::pos2(page.right() - 36.0, page.bottom() - 12.0),
                        Vec2::new(27.0, 6.0),
                    );
                    painter.rect_filled(accent, 3.0, palette.accent);
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(look.label())
                            .size(11.0)
                            .strong()
                            .color(if selected {
                                if look.is_dark() {
                                    palette.accent_deep
                                } else {
                                    palette.accent
                                }
                            } else {
                                palette.ink
                            }),
                    );
                    if selected {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let (rect, _) =
                                ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                            ui.painter()
                                .circle_filled(rect.center(), 3.0, palette.accent);
                        });
                    }
                });
            });
        })
        .response
        .interact(Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(look.note())
}

/// One banned phrase as a chip. Returns `(toggle, remove)`.
fn banned_chip(ui: &mut Ui, phrase: &BannedPhrase) -> (bool, bool) {
    let text = RichText::new(phrase.text.as_str())
        .size(11.0)
        .color(if phrase.on {
            C::accent_deep()
        } else {
            C::muted()
        });
    let text = if phrase.on {
        text
    } else {
        text.strikethrough()
    };
    // A Button reports its size before placement, so `horizontal_wrapped`
    // actually wraps long rows of chips instead of letting them run off the page.
    let response = ui
        .add(
            Button::new(text)
                .fill(if phrase.on {
                    C::accent_soft()
                } else {
                    C::soft()
                })
                .stroke(Stroke::new(
                    1.0_f32,
                    if phrase.on { C::accent() } else { C::line() },
                ))
                .corner_radius(theme::radius(14))
                .min_size(Vec2::new(0.0, 24.0)),
        )
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(if phrase.on {
            "On — the AI avoids it. Click to switch it off; right-click to remove."
        } else {
            "Off — not sent. Click to switch it on; right-click to remove."
        });
    let toggle = response.clicked();
    let mut remove = false;
    response.context_menu(|ui| {
        if menu_item(ui, "Remove", true).clicked() {
            remove = true;
            ui.close();
        }
    });
    (toggle, remove)
}

/// The moment this executable was compiled, from `build.rs`.
fn build_stamp() -> String {
    let secs = env!("FENSTEAD_BUILD_TIME")
        .parse::<u64>()
        .unwrap_or_default();
    crate::crash::utc_stamp(secs)
}

/// The width a full slider may use beside the category rail in this window.
fn sampling_width(ui: &Ui) -> f32 {
    (ui.ctx().screen_rect().width() - 360.0)
        .clamp(220.0, 820.0)
        .min(ui.available_width())
}

/// A label, its current value and a full-width slider underneath — the shape
/// sampling panels use in other AI front ends.
fn sampling_row(
    ui: &mut Ui,
    label: &str,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    decimals: usize,
    hint: &str,
) {
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(11.0).color(C::ink()))
            .on_hover_text(hint);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                RichText::new(format!("{value:.decimals$}"))
                    .size(10.5)
                    .color(C::muted())
                    .monospace(),
            );
        });
    });
    let previous = ui.spacing().slider_width;
    ui.spacing_mut().slider_width = sampling_width(ui);
    ui.add(egui::Slider::new(value, range).show_value(false));
    ui.spacing_mut().slider_width = previous;
}

fn sampling_int_row(
    ui: &mut Ui,
    label: &str,
    value: &mut u32,
    range: std::ops::RangeInclusive<u32>,
    hint: &str,
) {
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(11.0).color(C::ink()))
            .on_hover_text(hint);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                RichText::new(value.to_string())
                    .size(10.5)
                    .color(C::muted())
                    .monospace(),
            );
        });
    });
    let previous = ui.spacing().slider_width;
    ui.spacing_mut().slider_width = sampling_width(ui);
    ui.add(egui::Slider::new(value, range).show_value(false));
    ui.spacing_mut().slider_width = previous;
}

impl FolioApp {
    pub(crate) fn ui_settings_page(&mut self, ctx: &egui::Context) {
        let mut s = self.library.settings.clone();
        let mut do_test = false;
        let mut do_save = false;
        let mut do_export = false;
        let mut pick_section = None;
        let section = self.settings_section;
        let testing = self.test_rx.is_some();
        let fetching_models = self.models_rx.is_some();
        let test_status = self.test_status.clone();
        let store_dir = self.store.as_ref().map(|store| store.dir().to_path_buf());
        let store_path = self
            .store
            .as_ref()
            .map(|store| {
                format!(
                    "{}  ·  {} books in stories\\",
                    store.dir().display(),
                    self.library.stories.len()
                )
            })
            .unwrap_or_else(|| {
                if self.shot.is_some() {
                    format!(
                        "%APPDATA%\\Fenstead  ·  {} books in stories\\",
                        self.library.stories.len()
                    )
                } else {
                    "Preview — nothing is saved".to_string()
                }
            });

        CentralPanel::default()
            .frame(
                Frame::NONE
                    .fill(C::paper())
                    .inner_margin(Margin::symmetric(34, 20)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("Settings")
                                .font(serif_id(26.0))
                                .color(C::ink()),
                        );
                        ui.label(
                            RichText::new("Saved with this library")
                                .size(10.5)
                                .color(C::muted()),
                        );
                    });
                });
                ui.add_space(12.0);
                ui.separator();
                ui.add_space(10.0);

                let page_right = ui.max_rect().right();
                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width(220.0);
                        for item in SettingsSection::ALL {
                            let active = item == section;
                            let response = Frame::NONE
                                .fill(if active {
                                    C::accent_soft()
                                } else {
                                    Color32::TRANSPARENT
                                })
                                .corner_radius(theme::radius(8))
                                .inner_margin(Margin::symmetric(10, 6))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        let (bar, _) = ui.allocate_exact_size(
                                            Vec2::new(3.0, 16.0),
                                            Sense::hover(),
                                        );
                                        if active {
                                            ui.painter()
                                                .rect_filled(bar, theme::radius(2), C::accent());
                                        }
                                        ui.label(
                                            RichText::new(item.title()).size(11.5).color(
                                                if active {
                                                    C::accent_deep()
                                                } else {
                                                    C::ink_soft()
                                                },
                                            ),
                                        );
                                    });
                                })
                                .response
                                .interact(Sense::click());
                            if response.clicked() {
                                pick_section = Some(item);
                            }
                        }
                    });
                    ui.add_space(18.0);
                    ui.separator();
                    ui.add_space(12.0);
                    // The content column may use what the page leaves beside the
                    // rail, up to 820. Without the cap the inner max width grows
                    // past the window at 1040 px and clips fields and prompts.
                    let remaining = (page_right - ui.cursor().left()).max(240.0);

                    ScrollArea::vertical()
                        .id_salt("settings-page-scroll")
                        .max_width(remaining)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.vertical(|ui| {
                            ui.set_max_width(ui.available_width().min(820.0));
                            match section {
                                SettingsSection::General => settings_head(
                                    ui,
                                    "GENERAL",
                                    "Appearance and story data for this library.",
                                ),
                                SettingsSection::AiSettings => settings_head(
                                    ui,
                                    "AI SETTINGS",
                                    "Any OpenAI-compatible endpoint. Leave empty for the demo writer.",
                                ),
                                SettingsSection::Prompts => settings_head(
                                    ui,
                                    "PROMPTS",
                                    "Instructions and target lengths for each AI function.",
                                ),
                                SettingsSection::BannedPhrases => settings_head(
                                    ui,
                                    "BANNED PHRASES",
                                    "Words and phrases the AI must never use. Only the ones switched on are sent.",
                                ),
                                SettingsSection::About => settings_head(
                                    ui,
                                    "ABOUT",
                                    "Version, credits and license.",
                                ),
                            }
                            match section {
                                SettingsSection::General => {
                                    ui.label(caps("APPEARANCE", C::accent_deep()));
                                    let mut chosen = theme::look();
                                    ui.horizontal_wrapped(|ui| {
                                        for option in crate::theme::Look::ALL {
                                            if look_card(ui, option, chosen == option).clicked() {
                                                chosen = option;
                                            }
                                        }
                                    });
                                    if chosen != theme::look() {
                                        theme::apply_style(ui.ctx(), chosen);
                                        self.library.look = chosen;
                                        self.mark_dirty();
                                    }
                                    section_gap(ui);
                                    ui.label(caps("STORY DATA", C::accent_deep()));
                                    ui.horizontal(|ui| {
                                        if ghost(ui, "Save now").clicked() {
                                            do_save = true;
                                        }
                                        if ghost(ui, "Export story").clicked() {
                                            do_export = true;
                                        }
                                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                            if let Some(dir) = &store_dir {
                                                if ghost(ui, "Open data folder").clicked() {
                                                    crate::folder::open_folder(dir);
                                                }
                                            }
                                        });
                                    });
                                    ui.add(
                                        Label::new(
                                            RichText::new(store_path)
                                                .size(9.5)
                                                .color(C::muted())
                                                .monospace(),
                                        )
                                        .wrap(),
                                    );
                                    ui.add(
                                        Label::new(
                                            RichText::new(
                                                "Saves automatically. Ctrl+S saves now.",
                                            )
                                            .size(9.5)
                                            .italics()
                                            .color(C::muted()),
                                        )
                                        .wrap(),
                                    );
                                }
                                SettingsSection::AiSettings => {
                                    ui.label(caps("CONNECTION", C::accent_deep()));
                                    field_label(ui, "Endpoint address");
                                    ui.add(
                                        TextEdit::singleline(&mut s.base_url)
                                            .font(FontId::proportional(12.5))
                                            .hint_text(RichText::new("https://…").color(C::muted()))
                                            .desired_width(f32::INFINITY),
                                    );
                                    let note = endpoint_note(&s);
                                    if !note.is_empty() {
                                        ui.label(
                                            RichText::new(note).size(9.5).color(C::muted()),
                                        );
                                    }
                                    ui.add_space(6.0);
                                    field_label(ui, "API key");
                                    ui.add(
                                        TextEdit::singleline(&mut s.api_key)
                                            .font(FontId::monospace(12.0))
                                            .password(!self.show_key)
                                            .hint_text(RichText::new("Paste the key").color(C::muted()))
                                            .desired_width(f32::INFINITY),
                                    );
                                    ui.horizontal(|ui| {
                                        ui.checkbox(&mut self.show_key, "Show key");
                                        if !s.api_key.is_empty()
                                            && ghost(ui, "Clear key").clicked()
                                        {
                                            s.api_key.clear();
                                        }
                                    });
                                    ui.label(
                                        RichText::new("Stored only on this computer.")
                                            .size(9.5)
                                            .color(C::muted()),
                                    );
                                    ui.add_space(8.0);
                                    ui.horizontal(|ui| {
                                        let button = Button::new(
                                            RichText::new(if testing {
                                                "Testing…"
                                            } else {
                                                "Test connection"
                                            })
                                            .size(11.5)
                                            .color(C::ink())
                                            .strong(),
                                        )
                                        .fill(C::soft())
                                        .stroke(Stroke::new(1.0_f32, C::line()))
                                        .corner_radius(theme::radius(8));
                                        let can_test =
                                            !testing && !s.base_url.trim().is_empty();
                                        if ui
                                            .add_enabled(can_test, button)
                                            .on_hover_text(
                                                "Check the endpoint and load its model list",
                                            )
                                            .clicked()
                                        {
                                            do_test = true;
                                        }
                                        if let Some((ok, message)) = &test_status {
                                            ui.add(
                                                Label::new(
                                                    RichText::new(message).size(10.5).color(
                                                        if *ok {
                                                            C::green()
                                                        } else {
                                                            C::red()
                                                        },
                                                    ),
                                                )
                                                .wrap(),
                                            );
                                        }
                                    });
                                    section_gap(ui);
                                    ui.label(caps("MODEL", C::accent_deep()));
                                    let same_endpoint =
                                        self.models_from == s.base_url.trim();
                                    let connected =
                                        same_endpoint && !self.models.is_empty();
                                    ui.add_enabled_ui(connected, |ui| {
                                        egui::ComboBox::from_id_salt("model-pick")
                                            .selected_text(if connected {
                                                if s.model.trim().is_empty() {
                                                    "Select a model".to_string()
                                                } else {
                                                    truncate(&s.model, 48)
                                                }
                                            } else if s.base_url.trim().is_empty() {
                                                "Demo writer".to_string()
                                            } else {
                                                "Test the connection first".to_string()
                                            })
                                            .width(320.0)
                                            .show_ui(ui, |ui| {
                                                for name in &self.models {
                                                    ui.selectable_value(
                                                        &mut s.model,
                                                        name.clone(),
                                                        name,
                                                    );
                                                }
                                            });
                                    });
                                    if fetching_models && same_endpoint {
                                        ui.label(
                                            RichText::new(
                                                "Asking the endpoint for models…",
                                            )
                                            .size(9.5)
                                            .color(C::muted()),
                                        );
                                    } else if same_endpoint {
                                        if let Some(error) = &self.models_error {
                                            ui.add(
                                                Label::new(
                                                    RichText::new(error)
                                                        .size(9.5)
                                                        .color(C::red()),
                                                )
                                                .wrap(),
                                            );
                                        } else if connected {
                                            ui.label(
                                                RichText::new(
                                                    context_line(s.context_limit),
                                                )
                                                .size(9.5)
                                                .color(C::muted()),
                                            );
                                        } else if !s.base_url.trim().is_empty() {
                                            ui.label(
                                                RichText::new(
                                                    "No models reported by the endpoint.",
                                                )
                                                .size(9.5)
                                                .color(C::muted()),
                                            );
                                        }
                                    } else if !s.base_url.trim().is_empty() {
                                        ui.label(
                                            RichText::new(
                                                "Test the connection to load models.",
                                            )
                                            .size(9.5)
                                            .color(C::muted()),
                                        );
                                    }
                                    section_gap(ui);
                                    ui.label(caps("SAMPLING", C::accent_deep()));
                                    sampling_row(
                                        ui,
                                        "Temperature",
                                        &mut s.temperature,
                                        0.0..=2.0,
                                        2,
                                        "How much the model varies. Lower is more predictable; higher is more surprising. 0.8 is a good default.",
                                    );
                                    sampling_row(
                                        ui,
                                        "Top P",
                                        &mut s.top_p,
                                        0.0..=1.0,
                                        2,
                                        "Keep the most likely tokens until their combined chance reaches this. 1.0 keeps all of them.",
                                    );
                                    sampling_int_row(
                                        ui,
                                        "Top K",
                                        &mut s.top_k,
                                        0..=100,
                                        "Keep only the K most likely tokens. 0 turns the limit off.",
                                    );
                                    sampling_row(
                                        ui,
                                        "Min P",
                                        &mut s.min_p,
                                        0.0..=1.0,
                                        2,
                                        "Drop tokens whose chance is below this fraction of the best token. 0 turns the rule off.",
                                    );
                                    sampling_row(
                                        ui,
                                        "Top A",
                                        &mut s.top_a,
                                        0.0..=1.0,
                                        2,
                                        "Keep tokens at least this fraction as likely as the best one. 0 turns the rule off.",
                                    );
                                    sampling_row(
                                        ui,
                                        "Repetition Penalty",
                                        &mut s.repetition_penalty,
                                        0.5..=2.0,
                                        2,
                                        "Penalise tokens that already appeared. 1.0 is neutral, higher is stronger.",
                                    );
                                    sampling_row(
                                        ui,
                                        "Frequency Penalty",
                                        &mut s.frequency_penalty,
                                        -2.0..=2.0,
                                        2,
                                        "Penalise tokens by how often they already appeared. 0.0 is neutral.",
                                    );
                                    sampling_row(
                                        ui,
                                        "Presence Penalty",
                                        &mut s.presence_penalty,
                                        -2.0..=2.0,
                                        2,
                                        "Penalise tokens that already appeared at all. 0.0 is neutral.",
                                    );
                                    ui.add_space(4.0);
                                    ui.label(
                                        RichText::new(
                                            "Top K, Min P, Top A and Repetition Penalty are only sent when moved off neutral; not every endpoint accepts them.",
                                        )
                                        .size(9.0)
                                        .color(C::muted()),
                                    );
                                    section_gap(ui);
                                    ui.label(caps("WRITING", C::accent_deep()));
                                    ui.add(
                                        egui::Slider::new(&mut s.max_tokens, 128..=2048)
                                            .text("Reply tokens")
                                            .logarithmic(true),
                                    );
                                    ui.add_space(8.0);
                                    field_label(ui, "Summaries in the AI context");
                                    ui.add(
                                        egui::Slider::new(
                                            &mut s.summary_window,
                                            0..=crate::model::MAX_SUMMARY_WINDOW,
                                        )
                                        .text("recent summaries sent in full"),
                                    );
                                    ui.add_space(6.0);
                                    field_label(ui, "Long chapters");
                                    ui.horizontal_wrapped(|ui| {
                                        let mut block = s.summary_block_size as u32;
                                        if word_target(
                                            ui,
                                            "summary-block-size",
                                            &mut block,
                                            ai::SUMMARY_BLOCK_MIN_WORDS as u32
                                                ..=ai::SUMMARY_BLOCK_MAX_WORDS as u32,
                                            "Words per summary block. A block ends at the last sentence end.",
                                        ) {
                                            s.summary_block_size = block as usize;
                                        }
                                        ui.label(
                                            RichText::new("words per summary block")
                                                .size(9.5)
                                                .color(C::muted()),
                                        );
                                    });
                                    ui.add(
                                        Label::new(
                                            RichText::new(
                                                "Older chapters fold into the story-so-far recap.",
                                            )
                                            .size(9.5)
                                            .color(C::muted()),
                                        )
                                        .wrap(),
                                    );
                                }
                                SettingsSection::Prompts => {
                                    self.prompts_content(ui, &mut s.prompts);
                                }
                                SettingsSection::BannedPhrases => {
                                    self.banned_content(ui, &mut s.banned_phrases);
                                }
                                SettingsSection::About => {
                                    self.about_content(ui);
                                }
                            }
                            });
                        });
                });
            });

        if let Some(section) = pick_section {
            self.settings_section = section;
        }
        if s != self.library.settings {
            // An answer about the old address says nothing about the new one.
            let moved = s.base_url.trim() != self.library.settings.base_url.trim()
                || s.api_key != self.library.settings.api_key;
            self.library.settings = s;
            if moved {
                self.test_status = None;
            }
            self.mark_dirty();
        }
        if do_test {
            self.start_test();
        }
        if do_export {
            self.open_export();
        }
        if do_save {
            self.save_now();
            self.notify("Saved to your library.", false);
        }
    }

    /// The Banned Phrases section: chips to switch on/off, one field to add.
    fn banned_content(&mut self, ui: &mut Ui, banned: &mut Vec<BannedPhrase>) {
        let mut toggle = None;
        let mut remove = None;
        if banned.is_empty() {
            ui.label(
                RichText::new("No phrases yet.")
                    .size(11.0)
                    .italics()
                    .color(C::muted()),
            );
        } else {
            // The page's right column can report an unbounded width, so cap the
            // chips to the room the window actually leaves beside the rail.
            let width = (ui.ctx().screen_rect().width() - 360.0).clamp(260.0, 820.0);
            ui.set_max_width(width);
            ui.horizontal_wrapped(|ui| {
                for (index, phrase) in banned.iter().enumerate() {
                    let (clicked, dropped) = banned_chip(ui, phrase);
                    if clicked {
                        toggle = Some(index);
                    }
                    if dropped {
                        remove = Some(index);
                    }
                }
            });
        }
        if let Some(index) = toggle {
            banned[index].on = !banned[index].on;
        }
        if let Some(index) = remove {
            banned.remove(index);
        }
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            let field = ui.add(
                TextEdit::singleline(&mut self.banned_draft)
                    .hint_text("Add a phrase you never want to read again…")
                    .desired_width(360.0),
            );
            let entered = field.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter));
            if primary(ui, "Add").clicked() || entered {
                let text = self.banned_draft.trim().to_string();
                if !text.is_empty()
                    && !banned
                        .iter()
                        .any(|phrase| phrase.text.eq_ignore_ascii_case(&text))
                {
                    banned.push(BannedPhrase { text, on: true });
                }
                self.banned_draft.clear();
            }
        });
        ui.add_space(4.0);
        let on = banned.iter().filter(|phrase| phrase.on).count();
        ui.label(
            RichText::new(format!(
                "{on} of {} switched on — only these are sent with Continue, Rewrite, Elaborate and generated chapters.",
                banned.len()
            ))
            .size(9.5)
            .color(C::muted()),
        );
    }

    /// Settings → About: the same information the version label links to.
    fn about_content(&self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            brand_mark(ui, 64.0, Sense::hover());
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(format!("Fenstead {}", env!("CARGO_PKG_VERSION")))
                        .font(serif_id(24.0))
                        .color(C::ink()),
                );
                ui.label(
                    RichText::new("Made by truekry with the help of DeepSeek V4.1 Flash.")
                        .size(12.0)
                        .color(C::ink_soft()),
                );
            });
        });
        section_gap(ui);
        ui.label(caps("LICENSE", C::accent_deep()));
        ui.label(
            RichText::new("Released under the MIT license.")
                .size(11.5)
                .color(C::ink_soft()),
        );
        section_gap(ui);
        ui.label(caps("BUILD", C::accent_deep()));
        ui.label(
            RichText::new(format!("Built {} UTC", build_stamp()))
                .size(11.0)
                .color(C::muted()),
        );
        section_gap(ui);
        ui.label(caps("PROJECT", C::accent_deep()));
        ui.hyperlink_to(
            "github.com/truekry/Fenstead",
            "https://github.com/truekry/Fenstead",
        );
    }
}
