//! The "Recently deleted" window.

use super::*;

impl FolioApp {
    pub(crate) fn trash_window(&mut self, ctx: &egui::Context) {
        if !self.trash_open {
            return;
        }
        if self.confirm.is_none() && ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.trash_open = false;
            return;
        }

        let mut open = self.trash_open;
        let mut close = false;
        let mut restore: Option<u64> = None;
        let mut empty_bin = false;

        Window::new("Recently deleted")
            .id(Id::new("trash-window"))
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_width(560.0)
            .max_height(520.0)
            .show(ctx, |ui| {
                ui.label(
                    RichText::new(
                        "Everything you delete stays here until you put it back. It survives a restart.",
                    )
                    .size(11.5)
                    .color(C::ink_soft()),
                );
                ui.add_space(7.0);
                if self.trash.is_empty() {
                    Frame::NONE
                        .fill(C::card())
                        .stroke(Stroke::new(1.0_f32, C::line()))
                        .corner_radius(theme::radius(11))
                        .inner_margin(Margin::symmetric(13, 15))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(
                                RichText::new("Nothing in the bin.")
                                    .size(12.0)
                                    .italics()
                                    .color(C::muted()),
                            );
                        });
                } else {
                    ScrollArea::vertical()
                        .id_salt("trash-list")
                        .max_height(400.0)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            for item in self.trash.iter().rev() {
                                let id = item.id();
                                let kind = item.kind();
                                let title = item.title().to_string();
                                let context = item.context();
                                let story_gone = item
                                    .story_id()
                                    .map(|story_id| self.library.story(story_id).is_none())
                                    .unwrap_or(false);
                                let seconds =
                                    crate::model::now_millis().saturating_sub(item.deleted_at()) / 1000;
                                let age = if seconds < 5 {
                                    "just now".to_string()
                                } else if seconds < 60 {
                                    format!("{seconds}s ago")
                                } else {
                                    format!("{} min ago", seconds / 60)
                                };
                                Frame::NONE
                                    .fill(C::card())
                                    .stroke(Stroke::new(1.0_f32, C::line()))
                                    .corner_radius(theme::radius(11))
                                    .inner_margin(Margin::symmetric(12, 9))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.horizontal(|ui| {
                                            ui.vertical(|ui| {
                                                ui.horizontal(|ui| {
                                                    pill(ui, kind, C::ink_soft(), C::soft());
                                                    ui.label(
                                                        RichText::new(&title)
                                                            .font(serif_id(14.5))
                                                            .color(C::ink()),
                                                    );
                                                    ui.label(
                                                        RichText::new(&age).size(9.0).color(C::muted()),
                                                    );
                                                });
                                                ui.label(
                                                    RichText::new(if story_gone {
                                                        format!("{context}  ·  its story is still deleted")
                                                    } else {
                                                        context.clone()
                                                    })
                                                    .size(10.0)
                                                    .color(if story_gone { C::red() } else { C::muted() }),
                                                );
                                            });
                                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                                let button = Button::new(
                                                    RichText::new("Put back").size(10.5).strong().color(
                                                        if story_gone { C::muted() } else { C::ink() },
                                                    ),
                                                )
                                                .fill(C::soft())
                                                .stroke(Stroke::new(1.0_f32, C::line()))
                                                .corner_radius(theme::radius(7));
                                                if ui
                                                    .add_enabled(!story_gone, button)
                                                    .on_hover_text(if story_gone {
                                                        "Put the story back first"
                                                    } else {
                                                        "Return it to where it was"
                                                    })
                                                    .clicked()
                                                {
                                                    restore = Some(id);
                                                }
                                            });
                                        });
                                    });
                                ui.add_space(4.0);
                            }
                        });
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if primary(ui, "Done").clicked() {
                        close = true;
                    }
                    ui.label(
                        RichText::new(format!(
                            "{} in the bin",
                            plural(self.trash.len(), "item", "items")
                        ))
                        .size(9.5)
                        .color(C::muted()),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let button = Button::new(RichText::new("Empty bin").size(10.5).strong().color(
                            if self.trash.is_empty() {
                                C::muted()
                            } else {
                                C::red_deep()
                            },
                        ))
                        .fill(C::soft())
                        .stroke(Stroke::new(1.0_f32, C::line()))
                        .corner_radius(theme::radius(7));
                        if ui
                            .add_enabled(!self.trash.is_empty(), button)
                            .on_hover_text("Delete every item in the bin for good")
                            .clicked()
                        {
                            empty_bin = true;
                        }
                    });
                });
            });
        if close {
            open = false;
        }
        if empty_bin {
            self.confirm = Some(Confirm::EmptyTrash {
                count: self.trash.len(),
            });
        }
        if let Some(id) = restore {
            self.restore_trash(id);
        }
        self.trash_open = open;
    }
}
