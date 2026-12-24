//! The lorebook page: the active story's entries in a responsive card grid.

use super::*;

/// Reserve room for the category and three status badges on every card.
pub(crate) fn lore_columns(width: f32) -> usize {
    (width / 335.0).floor().max(1.0) as usize
}

impl FolioApp {
    pub(crate) fn ui_lorebook_page(&mut self, ctx: &egui::Context) {
        let focus = self.lore_focus.clone();
        let scroll_to_focus = self.lore_scroll;
        let (has_story, story_id, story_title, entries, body, mentioned) =
            match self.library.stories.get(self.active_story) {
                Some(story) => {
                    let body = story
                        .chapters
                        .get(self.active_chapter)
                        .map(|chapter| chapter.body.clone())
                        .unwrap_or_default();
                    let mentioned = story.mentioned_lore(&body).len();
                    (
                        true,
                        story.key.clone(),
                        story.title.clone(),
                        story.lore.clone(),
                        body,
                        mentioned,
                    )
                }
                None => (
                    false,
                    String::new(),
                    String::new(),
                    Vec::new(),
                    String::new(),
                    0,
                ),
            };
        let mut filter = self.lore_filter.clone();
        let mut lore_menu: Option<(String, LoreMenu)> = None;
        let mut edit_entry: Option<Option<String>> = None;
        let mut want_title = false;

        CentralPanel::default()
            .frame(
                Frame::NONE
                    .fill(C::paper())
                    .inner_margin(Margin::symmetric(34, 20)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.label(
                            RichText::new("Lorebook")
                                .font(serif_id(26.0))
                                .color(C::ink()),
                        );
                        if has_story {
                            ui.label(
                                RichText::new(&story_title).size(11.0).color(C::muted()),
                            );
                            ui.label(
                                RichText::new(format!(
                                    "{}  ·  {} in this chapter",
                                    plural(entries.len(), "entry", "entries"),
                                    mentioned
                                ))
                                .size(9.5)
                                .color(C::muted()),
                            );
                        }
                    });
                    ui.with_layout(Layout::right_to_left(Align::BOTTOM), |ui| {
                        let entry = Button::new(
                            RichText::new("+ Entry").size(11.5).color(C::ink_soft()),
                        )
                        .fill(Color32::TRANSPARENT)
                        .stroke(Stroke::new(1.0_f32, C::line()))
                        .corner_radius(theme::radius(8));
                        if ui.add_sized(Vec2::new(82.0, 28.0), entry).clicked() && has_story {
                            edit_entry = Some(None);
                        }
                    });
                });
                ui.add_space(6.0);
                ui.separator();
                ui.add_space(10.0);

                if !has_story {
                    ui.centered_and_justified(|ui| {
                        ui.vertical_centered(|ui| {
                            ui.set_max_width(380.0);
                            ui.label(
                                RichText::new("No story open")
                                    .font(serif_id(25.0))
                                    .color(C::ink()),
                            );
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(
                                    "Open a story from the title menu to see its lorebook.",
                                )
                                .size(11.5)
                                .color(C::muted()),
                            );
                            ui.add_space(14.0);
                            if primary(ui, "Choose a story").clicked() {
                                want_title = true;
                            }
                        });
                    });
                    return;
                }

                ui.horizontal_wrapped(|ui| {
                    ui.add(
                        TextEdit::singleline(&mut self.lore_search)
                            .id(Id::new("lorebook-search"))
                            .hint_text("Search lorebook")
                            .font(FontId::proportional(12.5))
                            .margin(Margin::symmetric(8, 5))
                            .desired_width((ui.available_width() - 380.0).clamp(180.0, 420.0)),
                    );
                    for category in ["All", "Character", "Place", "Faction", "Item", "Lore"] {
                        let active = filter == category;
                        if filter_chip(ui, category, active).clicked() {
                            filter = category.to_string();
                        }
                    }
                });
                ui.add_space(4.0);

                let search = self.lore_search.trim().to_lowercase();
                let visible: Vec<&LoreEntry> = entries
                    .iter()
                    .filter(|entry| {
                        (filter == "All" || entry.category == filter)
                            && (search.is_empty()
                                || entry.name.to_lowercase().contains(&search)
                                || entry.aliases.to_lowercase().contains(&search)
                                || entry.triggers.to_lowercase().contains(&search)
                                || entry.description.to_lowercase().contains(&search))
                    })
                    .collect();
                ui.label(
                    RichText::new(format!("{} of {} entries   ·   Click to open   ·   Right-click to pin or delete", visible.len(), entries.len()))
                        .size(10.5)
                        .color(C::muted()),
                );
                ui.add_space(4.0);

                if visible.is_empty() {
                    Frame::NONE
                        .fill(C::card())
                        .stroke(Stroke::new(1.0_f32, C::line()))
                        .corner_radius(theme::radius(11))
                        .inner_margin(Margin::symmetric(13, 15))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(
                                RichText::new(if entries.is_empty() {
                                    "No lore yet. Add the characters, places and rules the AI should remember."
                                } else {
                                    "Nothing matches that search."
                                })
                                .size(12.0)
                                .italics()
                                .color(C::muted()),
                            );
                        });
                    return;
                }

                let lower_body = body.to_lowercase();
                ui.spacing_mut().item_spacing = Vec2::splat(12.0);
                ScrollArea::vertical()
                    .id_salt("lorebook-grid")
                    .max_height((ui.available_height() - 8.0).max(120.0))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        let columns = lore_columns(ui.available_width());
                        for row in visible.chunks(columns) {
                            ui.columns(columns, |cells| {
                                for (cell, entry) in cells.iter_mut().zip(row) {
                                    let matched = entry.matched_term(&lower_body);
                                    let focused = focus.as_deref() == Some(entry.key.as_str());
                                    let response =
                                        lore_card(cell, entry, matched.as_deref(), focused);
                                    if response.clicked() {
                                        edit_entry = Some(Some(entry.key.clone()));
                                    }
                                    if focused && scroll_to_focus {
                                        response.scroll_to_me(Some(Align::Center));
                                    }
                                    let mut picked: Option<LoreMenu> = None;
                                    response.context_menu(|ui| {
                                        ui.set_min_width(176.0);
                                        ui.label(caps("Lore entry", C::muted()));
                                        ui.add_space(2.0);
                                        if menu_item(ui, "Edit", false).clicked() {
                                            picked = Some(LoreMenu::Edit);
                                            ui.close();
                                        }
                                        let pin_label = if entry.pinned { "Unpin" } else { "Pin" };
                                        if menu_item(ui, pin_label, false).clicked() {
                                            picked = Some(LoreMenu::TogglePin);
                                            ui.close();
                                        }
                                        ui.separator();
                                        if menu_item(ui, "Delete", true).clicked() {
                                            picked = Some(LoreMenu::Delete);
                                            ui.close();
                                        }
                                    });
                                    if let Some(action) = picked {
                                        lore_menu = Some((entry.key.clone(), action));
                                    }
                                }
                            });
                        }
                    });
            });

        self.lore_filter = filter;
        self.lore_scroll = false;
        if let Some((entry_id, action)) = lore_menu {
            match action {
                LoreMenu::Edit => self.edit_lore(Some(entry_id)),
                LoreMenu::TogglePin => {
                    if let Some(entry) = self
                        .library
                        .story_mut(&story_id)
                        .and_then(|story| story.lore.iter_mut().find(|e| e.key == entry_id))
                    {
                        entry.pinned = !entry.pinned;
                    }
                    self.mark_dirty();
                }
                LoreMenu::Delete => self.ask_delete_lore(story_id, entry_id),
            }
        }
        if let Some(entry) = edit_entry {
            self.edit_lore(entry);
        }
        if want_title {
            self.open_title();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_lore_cards_keep_their_grid_through_the_last_row() {
        let ctx = egui::Context::default();
        theme::install(&ctx, theme::Look::Paper, None);
        let mut entry = Library::sample().stories[0].lore[0].clone();
        entry.pinned = true;
        entry.invented = true;
        entry.aliases = "W".repeat(150);
        entry.triggers = "harbour, ship, lighthouse".repeat(10);
        for (width, count) in [(696.0, 10), (1096.0, 11), (1576.0, 25)] {
            let mut cards = Vec::new();
            let columns = lore_columns(width);
            let _ = ctx.run(egui::RawInput::default(), |ctx| {
                cards.clear();
                CentralPanel::default().show(ctx, |ui| {
                    ui.set_width(width);
                    ui.spacing_mut().item_spacing = Vec2::splat(12.0);
                    for start in (0..count).step_by(columns) {
                        ui.columns(columns, |cells| {
                            for cell in cells.iter_mut().take(count - start) {
                                let long = cards.len() % 2 == 1;
                                entry.name = "W".repeat(if long { 180 } else { 4 });
                                entry.description = "Some text. ".repeat(if long { 100 } else { 0 });
                                cards.push(lore_card(cell, &entry, Some("ship"), false).rect);
                            }
                        });
                    }
                });
            });
            assert_eq!(cards.len(), count);
            for (i, card) in cards.iter().enumerate() {
                assert!((card.width() - 1.5 * card.height()).abs() < 2.0, "{card:?}");
                assert!((card.left() - cards[i % columns].left()).abs() < 1.0);
                assert_eq!(card.top(), cards[i / columns * columns].top());
                if i >= columns {
                    assert!(card.top() > cards[i - columns].bottom());
                }
            }
        }
    }

    #[test]
    fn lore_grid_breakpoints() {
        assert_eq!(lore_columns(669.0), 1);
        assert_eq!(lore_columns(696.0), 2);
        assert_eq!(lore_columns(1096.0), 3);
        assert_eq!(lore_columns(1576.0), 4);
    }
}
