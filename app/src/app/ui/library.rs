//! The left rail: the chapters of the active story and the deleted-items icon.

use super::*;

impl FolioApp {
    pub(crate) fn ui_left(&mut self, ctx: &egui::Context) {
        let chapters: Vec<(usize, String, String, usize, &'static str)> = self
            .library
            .stories
            .get(self.active_story)
            .map(|s| {
                s.chapters
                    .iter()
                    .enumerate()
                    .map(|(i, c)| {
                        (
                            i,
                            c.key.clone(),
                            c.title.clone(),
                            c.words(),
                            c.summary_state(),
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        let active_chapter = self.active_chapter;
        let deleted = self.trash.len();
        let mut pick_chapter = None;
        let mut want_new_chapter = false;
        let mut want_generate = false;
        let mut chapter_menu: Option<(String, ChapterMenu)> = None;
        let mut want_trash = false;
        let mut want_about = false;

        egui::SidePanel::left("library")
            .exact_width(LIBRARY_WIDTH)
            .resizable(false)
            .frame(
                Frame::NONE
                    .fill(C::sidebar())
                    .inner_margin(Margin::symmetric(13, 15)),
            )
            .show(ctx, |ui| {
                ui.visuals_mut().override_text_color = Some(C::sidebar_text());
                // The trash sits at the foot of the rail, next to the version.
                TopBottomPanel::bottom(Id::new("library-footer"))
                    .frame(Frame::NONE)
                    .show_inside(ui, |ui| {
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            let response = trash_button(ui);
                            if response.clicked() {
                                want_trash = true;
                            }
                            let response = response.on_hover_text(if deleted == 0 {
                                "Recently deleted".to_string()
                            } else {
                                format!("Recently deleted ({deleted})")
                            });
                            let _ = response;
                            if deleted > 0 {
                                ui.label(
                                    RichText::new(deleted.to_string())
                                        .size(9.5)
                                        .color(C::sidebar_muted()),
                                );
                            }
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let version = ui.add(
                                    Label::new(
                                        RichText::new(format!("v{}", env!("CARGO_PKG_VERSION")))
                                            .size(9.5)
                                            .color(C::sidebar_muted()),
                                    )
                                    .sense(Sense::click()),
                                );
                                if version
                                    .on_hover_cursor(CursorIcon::PointingHand)
                                    .on_hover_text("About Fenstead")
                                    .clicked()
                                {
                                    want_about = true;
                                }
                            });
                        });
                    });

                ui.horizontal(|ui| {
                    ui.label(caps("Chapters", C::sidebar_muted()));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(chapters.len().to_string())
                                .size(10.0)
                                .color(C::sidebar_muted()),
                        );
                    });
                });
                ui.add_space(4.0);
                for (index, chapter_id, title, words, state) in &chapters {
                    let response =
                        chapter_row(ui, *index, title, *words, state, *index == active_chapter);
                    if response.clicked() {
                        pick_chapter = Some(*index);
                    }
                    let mut picked: Option<ChapterMenu> = None;
                    response.context_menu(|ui| {
                        ui.set_min_width(176.0);
                        ui.label(caps("Chapter", C::muted()));
                        ui.add_space(2.0);
                        if menu_item(ui, "Edit", false).clicked() {
                            picked = Some(ChapterMenu::Edit);
                            ui.close();
                        }
                        if menu_item(ui, "Summarize", false).clicked() {
                            picked = Some(ChapterMenu::Summarize);
                            ui.close();
                        }
                        ui.separator();
                        if menu_item(ui, "Delete", true).clicked() {
                            picked = Some(ChapterMenu::Delete);
                            ui.close();
                        }
                    });
                    if picked.is_some() {
                        chapter_menu = picked.map(|action| (chapter_id.clone(), action));
                    }
                    ui.add_space(1.0);
                }
                if chapters.is_empty() {
                    ui.add_space(5.0);
                    ui.label(
                        RichText::new("No chapters yet.")
                            .size(9.5)
                            .italics()
                            .color(C::sidebar_muted()),
                    );
                } else {
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new("Right-click a chapter to edit, summarize or delete it.")
                            .size(9.5)
                            .color(C::sidebar_muted()),
                    );
                }
                ui.add_space(4.0);
                if sidebar_action(ui, "+  New chapter").clicked() {
                    want_new_chapter = true;
                }
                if sidebar_action(ui, "+  Generate chapter").clicked() {
                    want_generate = true;
                }
            });

        if let Some(index) = pick_chapter {
            self.switch_chapter(index);
        }
        if want_new_chapter {
            if let Some(story) = self.library.stories.get(self.active_story) {
                self.new_chapter_open = true;
                self.new_chapter_title = format!("Chapter {}", story.chapters.len() + 1);
            }
        }
        if want_generate {
            self.generate_title.clear();
            self.generate_steering.clear();
            self.generate_open = true;
        }
        if want_trash {
            self.open_trash();
        }
        if want_about {
            self.open_settings(SettingsSection::About);
        }
        if let Some((chapter_id, action)) = chapter_menu {
            let story_id = self.story_id();
            match action {
                ChapterMenu::Edit => self.edit_chapter(story_id, chapter_id),
                ChapterMenu::Summarize => self.ask_summarize_chapter(story_id, chapter_id),
                ChapterMenu::Delete => self.ask_delete_chapter(story_id, chapter_id),
            }
        }
    }

    // ---------------------------------------------------------------- editor
}
