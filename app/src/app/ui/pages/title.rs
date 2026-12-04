//! The title menu: the library as the page the app opens on.

use super::*;

/// The title page owns the whole window, so the window width is the width the
/// grid breakpoints are meant for.
fn title_columns(screen_width: f32) -> usize {
    if screen_width >= 1200.0 {
        3
    } else if screen_width >= 860.0 {
        2
    } else {
        1
    }
}

/// The story a grid cell shows, or `None` for the new-story tile. The tile is
/// always the first cell; the stories follow in library order.
fn story_for_cell(cell: usize, story_count: usize) -> Option<usize> {
    if cell == 0 {
        None
    } else {
        let index = cell - 1;
        (index < story_count).then_some(index)
    }
}

impl FolioApp {
    pub(crate) fn ui_title_page(&mut self, ctx: &egui::Context) {
        let screen_width = ctx.screen_rect().width();
        let chapters: usize = self.library.stories.iter().map(|s| s.chapters.len()).sum();
        let counts = format!(
            "{}  ·  {}  ·  {}",
            plural(self.library.stories.len(), "story", "stories"),
            plural(chapters, "chapter", "chapters"),
            plural(self.library.total_words() as usize, "word", "words")
        );
        let stories: Vec<(usize, String, String, String, String)> = self
            .library
            .stories
            .iter()
            .enumerate()
            .map(|(index, story)| {
                let meta = format!(
                    "{}  ·  {} words  ·  {}",
                    plural(story.chapters.len(), "chapter", "chapters"),
                    story.words(),
                    plural(story.lore.len(), "lore entry", "lore entries")
                );
                (
                    index,
                    story.key.clone(),
                    story.title.clone(),
                    meta,
                    story.cover.clone(),
                )
            })
            .collect();
        // Load the thumbnails once, before the grid borrows the library.
        let covers: Vec<Option<egui::TextureHandle>> = stories
            .iter()
            .map(|(_, _, _, _, cover)| self.cover_texture(ctx, cover))
            .collect();
        let active_story = self.active_story;
        let mut pick_story = None;
        let mut want_new_story = false;
        let mut want_settings = false;
        let mut story_menu: Option<(String, StoryMenu)> = None;

        CentralPanel::default()
            .frame(
                Frame::NONE
                    .fill(C::paper())
                    .inner_margin(Margin::symmetric(34, 24)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("Your library")
                                .font(serif_id(28.0))
                                .color(C::ink()),
                        );
                        ui.label(RichText::new(&counts).size(11.0).color(C::muted()));
                    });
                    ui.with_layout(Layout::right_to_left(Align::BOTTOM), |ui| {
                        if ghost(ui, "Settings").clicked() {
                            want_settings = true;
                        }
                    });
                });
                ui.add_space(18.0);

                if stories.is_empty() {
                    ui.centered_and_justified(|ui| {
                        ui.vertical_centered(|ui| {
                            ui.set_max_width(380.0);
                            ui.label(
                                RichText::new("A blank shelf")
                                    .font(serif_id(25.0))
                                    .color(C::ink()),
                            );
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(
                                    "No stories yet. Start one and give it a premise — the chapters and lorebook follow.",
                                )
                                .size(11.5)
                                .color(C::muted()),
                            );
                            ui.add_space(14.0);
                            if primary(ui, "Start a story").clicked() {
                                want_new_story = true;
                            }
                        });
                    });
                    return;
                }

                ScrollArea::vertical()
                    .id_salt("title-library")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let available = ui.available_width();
                        let columns = title_columns(screen_width);
                        let gap = ui.spacing().item_spacing.x;
                        let cell_w = ((available - gap * (columns - 1) as f32) / columns as f32)
                            .max(180.0);
                        // The extra tile is the one that creates a new story.
                        let tiles = stories.len() + 1;
                        let mut index = 0usize;
                        while index < tiles {
                            ui.horizontal(|ui| {
                                for _ in 0..columns {
                                    if index >= tiles {
                                        break;
                                    }
                                    let cell = index;
                                    index += 1;
                                    ui.allocate_ui_with_layout(
                                        Vec2::new(cell_w, 120.0),
                                        Layout::top_down(Align::LEFT),
                                        |ui| {
                                            let story_index = story_for_cell(cell, stories.len());
                                            if story_index.is_none() {
                                                let response = Frame::NONE
                                                    .fill(C::soft())
                                                    .stroke(Stroke::new(1.0_f32, C::line()))
                                                    .corner_radius(theme::radius(11))
                                                    .inner_margin(Margin::symmetric(12, 10))
                                                    .show(ui, |ui| {
                                                        ui.set_width(ui.available_width());
                                                        ui.set_min_height(96.0);
                                                        ui.centered_and_justified(|ui| {
                                                            ui.vertical_centered(|ui| {
                                                                ui.add_space(20.0);
                                                                ui.label(
                                                                    RichText::new("+")
                                                                        .font(serif_id(25.0))
                                                                        .color(C::muted()),
                                                                );
                                                                ui.label(
                                                                    RichText::new("New story")
                                                                        .size(12.0)
                                                                        .color(C::ink_soft()),
                                                                );
                                                            });
                                                        });
                                                    })
                                                    .response
                                                    .interact(Sense::click())
                                                    .on_hover_cursor(CursorIcon::PointingHand);
                                                if response.clicked() {
                                                    want_new_story = true;
                                                }
                                            } else {
                                                let story_index = story_index.expect("a story cell");
                                                let (_, story_id, title, meta, _) =
                                                    &stories[story_index];
                                                let cover = covers
                                                    .get(story_index)
                                                    .and_then(|cover| cover.as_ref());
                                                let selected = story_index == active_story;
                                                let tile = Frame::NONE
                                                    .fill(if selected {
                                                        C::accent_soft()
                                                    } else {
                                                        C::card()
                                                    })
                                                    .stroke(Stroke::new(
                                                        1.0_f32,
                                                        if selected { C::accent() } else { C::line() },
                                                    ))
                                                    .corner_radius(theme::radius(11))
                                                    .inner_margin(Margin::symmetric(12, 10))
                                                    .show(ui, |ui| {
                                                        ui.set_width(ui.available_width());
                                                        ui.set_min_height(96.0);
                                                        ui.horizontal(|ui| {
                                                            cover_thumb(ui, cover, title, 64.0);
                                                            ui.add_space(8.0);
                                                            ui.vertical(|ui| {
                                                                ui.add_space(28.0);
                                                                ui.label(
                                                                    RichText::new(title)
                                                                        .font(serif_id(15.5))
                                                                        .color(C::ink()),
                                                                );
                                                                ui.label(
                                                                    RichText::new(meta)
                                                                        .size(9.5)
                                                                        .color(C::muted()),
                                                                );
                                                            });
                                                        });
                                                    });
                                                let response = tile
                                                    .response
                                                    .interact(Sense::click())
                                                    .on_hover_cursor(CursorIcon::PointingHand);
                                                if response.clicked() {
                                                    pick_story = Some(story_index);
                                                }
                                                let mut picked = None;
                                                response.context_menu(|ui| {
                                                    ui.set_min_width(176.0);
                                                    ui.label(caps("Story", C::muted()));
                                                    ui.add_space(2.0);
                                                    if menu_item(ui, "Edit", false).clicked() {
                                                        picked = Some(StoryMenu::Edit);
                                                        ui.close();
                                                    }
                                                    ui.separator();
                                                    if menu_item(ui, "Delete", true).clicked() {
                                                        picked = Some(StoryMenu::Delete);
                                                        ui.close();
                                                    }
                                                });
                                                if let Some(action) = picked {
                                                    story_menu = Some((story_id.clone(), action));
                                                }
                                            }
                                        },
                                    );
                                }
                            });
                            ui.add_space(gap);
                        }
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new("Right-click a story to edit or delete it.")
                                .size(9.5)
                                .color(C::muted()),
                        );
                    });
            });

        if let Some(index) = pick_story {
            self.switch_story(index);
            self.open_page(Page::Write);
        }
        if want_new_story {
            self.open_new_story();
        }
        if want_settings {
            self.open_settings(SettingsSection::General);
        }
        if let Some((story_id, action)) = story_menu {
            match action {
                StoryMenu::Edit => self.open_story_editor_for(story_id),
                StoryMenu::Delete => self.ask_delete_story(story_id),
            }
            self.clamp();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{story_for_cell, title_columns};

    #[test]
    fn title_grid_breakpoints() {
        assert_eq!(title_columns(859.0), 1);
        assert_eq!(title_columns(860.0), 2);
        assert_eq!(title_columns(1199.0), 2);
        assert_eq!(title_columns(1200.0), 3);
    }

    #[test]
    fn the_new_story_tile_is_always_first() {
        assert_eq!(story_for_cell(0, 2), None);
        assert_eq!(story_for_cell(1, 2), Some(0));
        assert_eq!(story_for_cell(2, 2), Some(1));
        assert_eq!(story_for_cell(3, 2), None);
    }
}
