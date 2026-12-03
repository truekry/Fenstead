//! The window that starts a whole-chapter generation.

use super::*;

impl FolioApp {
    pub(crate) fn generate_chapter_window(&mut self, ctx: &egui::Context) {
        if !self.generate_open {
            return;
        }
        let mut open = self.generate_open;
        let mut generate = false;
        let mut cancel = false;
        let busy = self.job.is_some();
        let words = self.generate_words.clamp(2000, 12000);
        let blocks = ai::block_count(words, &self.library.settings);
        let block_size = ai::summary_block_size(&self.library.settings);
        let summary_window = self.library.settings.summary_window;
        Window::new("Generate chapter")
            .id(Id::new("generate-chapter-window"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(460.0)
            .show(ctx, |ui| {
                ui.label(
                    RichText::new(
                        "One chapter from the story bible, the recent summaries and the lorebook. The AI plans it, then writes it block by block.",
                    )
                    .size(10.5)
                    .color(C::muted()),
                );
                ui.add_space(6.0);
                field_label(ui, "Chapter title");
                ui.add(
                    TextEdit::singleline(&mut self.generate_title)
                        .font(serif_id(17.0))
                        .hint_text("Leave empty for a suggestion")
                        .desired_width(f32::INFINITY),
                );
                ui.add_space(6.0);
                field_label(ui, "Target words");
                ui.add(
                    egui::DragValue::new(&mut self.generate_words)
                        .range(2000..=12000)
                        .speed(50.0)
                        .suffix(" words"),
                );
                ui.add_space(6.0);
                field_label(ui, "Steering");
                ui.add(
                    TextEdit::multiline(&mut self.generate_steering)
                        .font(serif_id(13.5))
                        .hint_text("Leave empty and Folio decides.")
                        .desired_width(f32::INFINITY)
                        .desired_rows(4),
                );
                ui.add_space(5.0);
                ui.label(
                    RichText::new(format!(
                        "About {} of {block_size} words, using the last {summary_window} chapter summaries.",
                        plural(blocks, "block", "blocks")
                    ))
                    .size(9.5)
                    .color(C::muted()),
                );
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let go = Button::new(
                        RichText::new("Generate")
                            .size(12.0)
                            .strong()
                            .color(Color32::WHITE),
                    )
                    .fill(C::accent())
                    .stroke(Stroke::NONE)
                    .corner_radius(theme::radius(8))
                    .min_size(Vec2::new(0.0, 32.0));
                    if ui.add_enabled(!busy, go).clicked() {
                        generate = true;
                    }
                    if ghost(ui, "Cancel").clicked() {
                        cancel = true;
                    }
                });
                if busy {
                    ui.label(
                        RichText::new("Another reply is still running.")
                            .size(9.5)
                            .color(C::muted()),
                    );
                }
            });
        if cancel {
            open = false;
        }
        self.generate_open = open;
        if generate {
            // The start function closes the dialog as it creates the chapter.
            self.start_chapter_generation();
        }
    }

    /// Asked when recent chapters have no summary: write them first, go ahead,
    /// or go back to the inputs.
    pub(crate) fn generate_missing_window(&mut self, ctx: &egui::Context) {
        if self.generate_missing.is_empty() {
            return;
        }
        let count = self.generate_missing.len();
        let story_title = self
            .library
            .stories
            .get(self.active_story)
            .map(|story| story.title.clone())
            .unwrap_or_default();
        let titles: Vec<String> = self
            .library
            .stories
            .get(self.active_story)
            .map(|story| {
                story
                    .chapters
                    .iter()
                    .filter(|chapter| self.generate_missing.contains(&chapter.key))
                    .map(|chapter| chapter.title.clone())
                    .collect()
            })
            .unwrap_or_default();
        let mut listed = titles
            .iter()
            .take(5)
            .cloned()
            .collect::<Vec<_>>()
            .join(", ");
        if titles.len() > 5 {
            listed.push_str(&format!(" and {} more", titles.len() - 5));
        }
        let mut summarize = false;
        let mut anyway = false;
        let mut cancel = false;
        Window::new("Missing summaries")
            .id(Id::new("generate-missing-window"))
            .collapsible(false)
            .resizable(false)
            .default_width(460.0)
            .show(ctx, |ui| {
                ui.label(
                    RichText::new("MISSING SUMMARIES")
                        .size(9.5)
                        .strong()
                        .color(C::accent_deep()),
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new(format!(
                        "{} without a summary",
                        plural(count, "recent chapter", "recent chapters")
                    ))
                    .font(serif_id(21.0))
                    .color(C::ink()),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new(format!(
                        "In “{story_title}”: {listed}. Without a summary the AI sees less of what happened, and the new chapter may contradict it."
                    ))
                    .size(11.5)
                    .color(C::ink_soft()),
                );
                ui.add_space(10.0);
                ui.horizontal_wrapped(|ui| {
                    if primary(ui, "Summarize first").clicked() {
                        summarize = true;
                    }
                    if ghost(ui, "Generate anyway").clicked() {
                        anyway = true;
                    }
                    if ghost(ui, "Cancel").clicked() {
                        cancel = true;
                    }
                });
                ui.add_space(2.0);
                ui.label(
                    RichText::new("Summarize first writes them in the background, then starts the chapter.")
                        .size(9.5)
                        .color(C::muted()),
                );
            });
        if summarize {
            self.summarize_before_generation();
        } else if anyway {
            self.generate_missing.clear();
            self.begin_chapter_generation();
        } else if cancel {
            self.generate_missing.clear();
            self.generate_open = true;
        }
    }
}
