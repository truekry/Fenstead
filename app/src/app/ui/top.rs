//! The top bar with the logo, the endpoint lamp and the window menu.

use super::*;

impl FolioApp {
    pub(crate) fn ui_top(&mut self, ctx: &egui::Context) {
        let on_title = self.page == Page::Title;
        let creating = self.page == Page::NewStory;
        let editing = self.page == Page::StoryDetails;
        let story_title = if creating {
            "New story".to_string()
        } else if editing {
            "Story details".to_string()
        } else if on_title {
            "Your library".to_string()
        } else {
            self.library
                .stories
                .get(self.active_story)
                .map(|s| s.title.clone())
                .unwrap_or_else(|| "No story".to_string())
        };
        let chapter_line = if creating {
            "A story, a premise and its narration settings.".to_string()
        } else if editing {
            "Premise, narration settings and cover.".to_string()
        } else if on_title {
            let chapters: usize = self.library.stories.iter().map(|s| s.chapters.len()).sum();
            format!(
                "{} stories  ·  {} chapters  ·  {} words",
                self.library.stories.len(),
                chapters,
                self.library.total_words()
            )
        } else {
            self.library
                .stories
                .get(self.active_story)
                .map(|s| {
                    if s.chapters.is_empty() {
                        "No chapters yet".to_string()
                    } else {
                        format!(
                            "Chapter {} of {}  ·  {} words",
                            self.active_chapter + 1,
                            s.chapters.len(),
                            s.chapters
                                .get(self.active_chapter)
                                .map(Chapter::words)
                                .unwrap_or(0)
                        )
                    }
                })
                .unwrap_or_else(|| "No story open".to_string())
        };
        let save_text = if self.shot.is_some() {
            "Saved".to_string()
        } else if self.dirty {
            "Saving…".to_string()
        } else {
            "Saved".to_string()
        };
        let mut want_title = false;
        let probe_base = self.library.settings.base_url.trim().to_string();
        let probe_demo = self.library.settings.is_demo();
        // A narrow window keeps the logo and the lamp, but drops the wordmark
        // and the chapter line so the story title never collides with them.
        let width = ctx.screen_rect().width();
        let roomy = width >= 1330.0;
        let with_chapter_line = width >= 1200.0;
        // The controls on the right need their own room; the title is cut
        // rather than running beneath them.
        let title_room = (width - 660.0).max(120.0);

        egui::TopBottomPanel::top("topbar")
            .exact_height(68.0)
            .frame(
                Frame::NONE
                    .fill(C::paper())
                    .inner_margin(Margin::symmetric(20, 13)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    let logo_response = brand_mark(ui, 32.0, Sense::click());
                    if logo_response.clicked() {
                        want_title = true;
                    }
                    ui.add_space(3.0);
                    if roomy {
                        ui.scope(|ui| {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            ui.label(
                                RichText::new("FENSTEAD")
                                    .size(17.0)
                                    .strong()
                                    .color(C::ink()),
                            );
                            ui.label(
                                RichText::new("STORY STUDIO")
                                    .size(8.5)
                                    .color(C::muted())
                                    .strong(),
                            );
                        });
                    }
                    ui.add_space(18.0);
                    ui.separator();
                    ui.add_space(14.0);
                    ui.scope(|ui| {
                        ui.set_max_width(title_room);
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.add(
                            Label::new(
                                RichText::new(story_title)
                                    .font(serif_id(19.0))
                                    .color(C::ink()),
                            )
                            .truncate(),
                        );
                        if with_chapter_line {
                            ui.add(
                                Label::new(
                                    RichText::new(chapter_line).size(10.5).color(C::muted()),
                                )
                                .truncate(),
                            );
                        }
                    });

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add_space(6.0);
                        if !on_title && !creating && !editing {
                            let color = if self.dirty { C::amber() } else { C::muted() };
                            let (dot_rect, _) =
                                ui.allocate_exact_size(Vec2::splat(7.0), Sense::hover());
                            ui.painter().circle_filled(dot_rect.center(), 3.0, color);
                            ui.label(RichText::new(save_text).size(10.5).color(C::muted()));
                            ui.add_space(12.0);
                            ui.separator();
                            ui.add_space(12.0);
                        }
                        let lamp = probe_chip(ui, &self.probe, &probe_base, probe_demo);
                        if lamp.clicked() {
                            if probe_demo {
                                self.open_settings(SettingsSection::AiSettings);
                            } else if self.test_rx.is_none() {
                                self.start_test();
                            }
                        }
                    });
                });
            });

        if want_title {
            self.open_title();
        }
    }

    // ---------------------------------------------------------------- library
}
