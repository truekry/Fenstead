//! The prompt editor, a second view in the side panel.

use super::*;

impl FolioApp {
    /// The prompt cards and layout editors, shown directly in Settings. They
    /// edit the page's copy; the page stores it when the frame ends.
    pub(crate) fn prompts_content(&self, ui: &mut Ui, prompts: &mut PromptSettings) {
        // What the two layouts would send right now. Built before the cards,
        // because they borrow the settings mutably.
        let (writing_size, chat_size) = self.prompt_sizes();

        ui.label(caps("INSTRUCTIONS", C::accent_deep()));
        ui.add(
            Label::new(
                RichText::new(
                    "Each function has its own instruction and target length. Empty uses the built-in text.",
                )
                .size(10.0)
                .color(C::muted()),
            )
            .wrap(),
        );
        ui.add_space(8.0);
        for kind in ai::PromptKind::ALL {
            prompt_card(ui, kind, prompts);
            if kind == ai::PromptKind::Summary {
                summary_merge_card(ui, prompts);
            }
            ui.add_space(8.0);
        }
        section_gap(ui);
        ui.label(caps("LAYOUTS", C::accent_deep()));
        ui.add(
            Label::new(
                RichText::new("The order of blocks sent with Continue and Chat.")
                    .size(10.0)
                    .color(C::muted()),
            )
            .wrap(),
        );
        ui.add_space(6.0);
        // Two layouts: Continue and the assistant. Rewrite and Elaborate do
        // not use one.
        prompt_layout_card(
            ui,
            LayoutKind::Writing,
            &mut prompts.order,
            &mut prompts.disabled,
            writing_size,
        );
        ui.add_space(8.0);
        prompt_layout_card(
            ui,
            LayoutKind::Chat,
            &mut prompts.chat_order,
            &mut prompts.chat_disabled,
            chat_size,
        );
    }

    /// What the two layouts would send right now, in the same estimate the
    /// budget uses: the system text, the assembled prompt and, for the
    /// assistant, its conversation and its memory. `None` when no chapter is
    /// open to build from.
    fn prompt_sizes(&self) -> (Option<PromptSize>, Option<PromptSize>) {
        let Some(story) = self.library.stories.get(self.active_story) else {
            return (None, None);
        };
        let Some(chapter) = story.chapters.get(self.active_chapter) else {
            return (None, None);
        };
        let settings = &self.library.settings;
        let window = settings.context_limit;
        let system = ai::estimated_tokens(ai::SYSTEM_PROMPT);
        let body_chars = chapter.body.chars().count();

        let writing = ai::chat_prompt_with_neighbours(
            story,
            chapter,
            Action::Continue,
            "",
            "",
            None,
            None,
            settings,
        );
        let writing_tokens = ai::prompt_tokens(&writing, &[], "");
        let writing_detail = format!(
            "System text {system} · layout {} · chapter excerpt {} characters. The assistant reads more of the chapter and adds its conversation, so its request is larger.",
            ai::estimated_tokens(&writing),
            ai::chapter_excerpt_chars(Action::Continue, settings).min(body_chars)
        );

        let chat = ai::chat_prompt_with_neighbours(
            story,
            chapter,
            Action::Brainstorm,
            &self.ai_input,
            "",
            None,
            None,
            settings,
        );
        let chat_tokens = ai::prompt_tokens(&chat, &chapter.chat, &chapter.chat_summary);
        let conversation =
            ai::history_tokens(&chapter.chat) + ai::estimated_tokens(&chapter.chat_summary);
        let mut parts: Vec<String> = Vec::new();
        if conversation > 0 {
            parts.push(format!("chat so far ≈ {conversation} tokens"));
        }
        if self.ai_input.trim().is_empty() {
            parts.push("plus your question".to_string());
        }
        let chat_note = (!parts.is_empty()).then(|| parts.join(" · "));
        let chat_detail = format!(
            "System text {system} · layout {} · chapter excerpt {} characters · chat so far {conversation} tokens.",
            ai::estimated_tokens(&chat),
            ai::chapter_excerpt_chars(Action::Brainstorm, settings).min(body_chars)
        );

        (
            Some(PromptSize {
                line: ai::size_line("Continue request", writing_tokens, window),
                tight: ai::size_is_tight(writing_tokens, window),
                detail: writing_detail,
                note: None,
            }),
            Some(PromptSize {
                line: ai::size_line("Assistant request", chat_tokens, window),
                tight: ai::size_is_tight(chat_tokens, window),
                detail: chat_detail,
                note: chat_note,
            }),
        )
    }
}
