//! The story editor and the new-story window.

use super::*;

/// A row of choice chips. The caller shows the selected choice's description
/// below the row, so it updates with the click in the same frame.
fn choice_row<T: Copy + PartialEq>(
    ui: &mut Ui,
    label: &str,
    value: &mut T,
    options: &[(T, &'static str)],
) {
    field_label(ui, label);
    ui.horizontal_wrapped(|ui| {
        for (option, text) in options {
            let selected = *value == *option;
            let mut rich = RichText::new(*text).size(10.5);
            rich = if selected {
                rich.color(C::accent_deep()).strong()
            } else {
                rich.color(C::ink_soft())
            };
            let button = Button::new(rich)
                .fill(if selected {
                    C::accent_soft()
                } else {
                    C::soft()
                })
                .stroke(Stroke::new(
                    1.0_f32,
                    if selected { C::accent() } else { C::line() },
                ))
                .corner_radius(theme::radius(8))
                .min_size(Vec2::new(0.0, 26.0));
            if ui.add(button).clicked() && !selected {
                *value = *option;
            }
        }
    });
}

fn choice_hint(ui: &mut Ui, text: &str) {
    ui.add(Label::new(RichText::new(text).size(9.5).color(C::muted())).wrap());
}

/// The narration settings that travel with the premise. Shared by the new-story
/// window and the story editor, so both always offer the same choices.
fn story_setup_fields(ui: &mut Ui, setup: &mut StorySetup) {
    ui.add_space(4.0);
    ui.label(caps("NARRATION", C::accent_deep()));
    choice_row(
        ui,
        "Point of View",
        &mut setup.point_of_view,
        &PointOfView::ALL.map(|value| (value, value.label())),
    );
    choice_hint(ui, setup.point_of_view.description());
    ui.add_space(8.0);

    field_label(ui, "Prose Style");
    egui::ComboBox::from_id_salt("story-prose-style")
        .selected_text(setup.prose_style.label())
        .width(ui.available_width().min(280.0))
        .show_ui(ui, |ui| {
            for style in ProseStyle::ALL {
                ui.selectable_value(&mut setup.prose_style, style, style.label());
            }
        });
    ui.add_space(8.0);

    choice_row(
        ui,
        "Tense",
        &mut setup.tense,
        &Tense::ALL.map(|value| (value, value.label())),
    );
    choice_hint(ui, setup.tense.description());
    ui.add_space(8.0);

    choice_row(
        ui,
        "Content Rating",
        &mut setup.content_rating,
        &ContentRating::ALL.map(|value| (value, value.label())),
    );
    choice_hint(ui, setup.content_rating.description());
    ui.add_space(8.0);

    field_label(ui, "House Rules");
    ui.add(
        TextEdit::multiline(&mut setup.house_rules)
            .font(FontId::proportional(12.0))
            .desired_width(f32::INFINITY)
            .desired_rows(3)
            .hint_text("Anything the narrator must always (or never) do…"),
    );
}

impl FolioApp {
    /// The story details form as a full page, reached from the title menu.
    pub(crate) fn ui_story_details_page(&mut self, ctx: &egui::Context) {
        let Some(story_id) = self.story_editor_story_id.clone() else {
            self.open_title();
            return;
        };
        let (story_title, cover_file) = self
            .library
            .story(&story_id)
            .map(|story| (story.title.clone(), story.cover.clone()))
            .unwrap_or_default();
        let cover = self.cover_texture(ctx, &cover_file);
        let mut save = false;
        let mut cancel = false;
        let mut choose_cover = false;
        let mut remove_cover = false;
        CentralPanel::default()
            .frame(
                Frame::NONE
                    .fill(C::paper())
                    .inner_margin(Margin::symmetric(34, 20)),
            )
            .show(ctx, |ui| {
                ScrollArea::vertical()
                    .id_salt("story-details-page")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.set_max_width(760.0);
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(
                                        RichText::new("Story details")
                                            .font(serif_id(26.0))
                                            .color(C::ink()),
                                    );
                                    ui.label(
                                        RichText::new(format!("In “{story_title}”"))
                                            .size(10.5)
                                            .color(C::muted()),
                                    );
                                });
                                ui.with_layout(
                                    Layout::right_to_left(Align::Center),
                                    |ui| {
                                        if ghost(ui, "Cancel").clicked() {
                                            cancel = true;
                                        }
                                        if primary(ui, "Save changes").clicked() {
                                            save = true;
                                        }
                                    },
                                );
                            });
                            ui.add_space(12.0);
                            ui.separator();
                            ui.add_space(10.0);
                            field_label(ui, "Title");
                            ui.add(
                                TextEdit::singleline(&mut self.story_title_draft)
                                    .font(serif_id(20.0))
                                    .desired_width(f32::INFINITY),
                            );
                            ui.add_space(6.0);
                            field_label(ui, "Premise");
                            ui.add(
                                TextEdit::multiline(&mut self.story_premise_draft)
                                    .font(FontId::proportional(12.5))
                                    .desired_width(f32::INFINITY)
                                    .desired_rows(4),
                            );
                            ui.label(
                                RichText::new(
                                    "The title, premise, narration settings and relevant lore go into every AI request. Keep the premise short.",
                                )
                                .size(9.5)
                                .color(C::muted()),
                            );
                            story_setup_fields(ui, &mut self.story_setup_draft);
                            ui.add_space(8.0);
                            field_label(ui, "Cover");
                            ui.horizontal(|ui| {
                                cover_thumb(ui, cover.as_ref(), &story_title, 84.0);
                                ui.add_space(10.0);
                                ui.vertical(|ui| {
                                    let choose_label = if cover_file.is_empty() {
                                        "Choose image…"
                                    } else {
                                        "Replace image…"
                                    };
                                    if ghost(ui, choose_label).clicked() {
                                        choose_cover = true;
                                    }
                                    if !cover_file.is_empty()
                                        && ghost(ui, "Remove cover").clicked()
                                    {
                                        remove_cover = true;
                                    }
                                    ui.add_space(2.0);
                                    ui.add(
                                        Label::new(
                                            RichText::new(
                                                "PNG or JPEG. The cover keeps its resolution within the 512–1476 × 512–2244 box and is stretched to the book ratio; larger images are reduced to 1476 × 2244.",
                                            )
                                            .size(9.0)
                                            .color(C::muted()),
                                        )
                                        .wrap(),
                                    );
                                });
                            });
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new("Delete is in the story's right-click menu.")
                                    .size(9.5)
                                    .italics()
                                    .color(C::muted()),
                            );
                        });
                    });
            });
        if cancel {
            self.story_editor_story_id = None;
            self.open_title();
        }
        if choose_cover {
            self.choose_cover_for(story_id.clone());
        }
        if remove_cover {
            self.remove_cover_for(story_id.clone());
        }
        if save {
            let title = self.story_title_draft.trim().to_string();
            if title.is_empty() {
                self.notify("A story needs a title.", true);
                return;
            }
            let setup = StorySetup {
                house_rules: self.story_setup_draft.house_rules.trim().to_string(),
                ..self.story_setup_draft.clone()
            };
            if let Some(story) = self.library.story_mut(&story_id) {
                story.title = title;
                story.premise = self.story_premise_draft.trim().to_string();
                story.setup = setup;
            }
            self.mark_dirty();
            self.story_editor_story_id = None;
            self.open_title();
            self.notify("Story details saved.", false);
        }
    }

    /// The new-story form as a full page, reached from the title menu. It has
    /// no tab of its own; the logo and Cancel lead back to the library.
    pub(crate) fn ui_new_story_page(&mut self, ctx: &egui::Context) {
        let mut create = false;
        let mut cancel = false;
        CentralPanel::default()
            .frame(
                Frame::NONE
                    .fill(C::paper())
                    .inner_margin(Margin::symmetric(34, 20)),
            )
            .show(ctx, |ui| {
                ScrollArea::vertical()
                    .id_salt("new-story-page")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.set_max_width(760.0);
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(
                                        RichText::new("New story")
                                            .font(serif_id(26.0))
                                            .color(C::ink()),
                                    );
                                    ui.label(
                                        RichText::new(
                                            "A story, a premise and its narration settings. The first chapter comes next.",
                                        )
                                        .size(10.5)
                                        .color(C::muted()),
                                    );
                                });
                                ui.with_layout(
                                    Layout::right_to_left(Align::Center),
                                    |ui| {
                                        if ghost(ui, "Cancel").clicked() {
                                            cancel = true;
                                        }
                                        if primary(ui, "Create story").clicked() {
                                            create = true;
                                        }
                                    },
                                );
                            });
                            ui.add_space(12.0);
                            ui.separator();
                            ui.add_space(10.0);
                            field_label(ui, "Title");
                            ui.add(
                                TextEdit::singleline(&mut self.new_story_title)
                                    .font(serif_id(20.0))
                                    .desired_width(f32::INFINITY),
                            );
                            ui.add_space(8.0);
                            field_label(ui, "Premise");
                            ui.add(
                                TextEdit::multiline(&mut self.new_story_premise)
                                    .font(FontId::proportional(12.5))
                                    .desired_width(f32::INFINITY)
                                    .desired_rows(5),
                            );
                            ui.label(
                                RichText::new(
                                    "The title, premise, narration settings and relevant lore go into every AI request. Keep the premise short.",
                                )
                                .size(9.5)
                                .color(C::muted()),
                            );
                            story_setup_fields(ui, &mut self.new_story_setup);
                        });
                    });
            });
        if cancel {
            self.open_title();
        }
        if create {
            self.create_story();
        }
    }
}
