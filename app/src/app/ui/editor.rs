//! The chapter desk: the editor, the steering bar and the draft block.

use super::*;

impl FolioApp {
    pub(crate) fn ui_center(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .frame(
                Frame::NONE
                    .fill(C::paper())
                    .inner_margin(Margin::symmetric(34, 16)),
            )
            .show(ctx, |ui| {
                if self.library.stories.is_empty() {
                    ui.add_space(90.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            RichText::new("A blank shelf.")
                                .font(serif_id(34.0))
                                .color(C::ink()),
                        );
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(
                                "Every story begins with a title and a premise.",
                            )
                            .font(serif_id(14.0))
                            .color(C::muted()),
                        );
                        ui.add_space(14.0);
                        if primary(ui, "Start a story").clicked() {
                            self.open_new_story();
                        }
                    });
                    return;
                }
                let Some(story) = self.library.stories.get(self.active_story) else {
                    ui.label("No story open.");
                    return;
                };
                if story.chapters.is_empty() {
                    let count = story.chapters.len() + 1;
                    ui.add_space(90.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            RichText::new("A blank book.")
                                .font(serif_id(32.0))
                                .color(C::ink()),
                        );
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(
                                "Start the first chapter yourself, or let the AI plan and write it.",
                            )
                            .font(serif_id(14.0))
                            .color(C::muted()),
                        );
                        ui.add_space(14.0);
                        ui.allocate_ui_with_layout(
                            Vec2::new(280.0, 32.0),
                            Layout::left_to_right(Align::Center),
                            |ui| {
                                if primary(ui, "Add a chapter").clicked() {
                                    self.new_chapter_title = format!("Chapter {count}");
                                    self.new_chapter_open = true;
                                }
                                if ghost(ui, "Generate chapter").clicked() {
                                    self.generate_title.clear();
                                    self.generate_steering.clear();
                                    self.generate_open = true;
                                }
                            },
                        );
                    });
                    return;
                }
                let Some(chapter) = story.chapters.get(self.active_chapter) else {
                    ui.label("No chapter open.");
                    return;
                };
                let story_title = story.title.clone();
                let story_id = story.key.clone();
                let chapter_id = chapter.key.clone();
                // The editor closure updates the body while it runs, so the
                // lorebook terms are read from a clone that outlives the borrow
                // of `self.library`.
                let story_lore = story.lore.clone();
                let mut title = chapter.title.clone();
                let mut body = chapter.body.clone();
                let mut steering = chapter.steering.clone();
                let original_title = title.clone();
                let original_body = body.clone();
                let original_steering = steering.clone();
                let mut formats = chapter.formats.clone();
                let original_formats = formats.clone();
                let stats = text_stats(&body);
                // What the draft block should show right now: the live one
                // while it grows, otherwise the saved draft under this chapter.
                let generating = self.job.as_ref().is_some_and(|job| {
                    matches!(job.kind, JobKind::GenerateChapter { .. })
                });
                let prose_streaming = generating
                    || self.job.as_ref().is_some_and(
                        |job| matches!(&job.kind, JobKind::Action(action) if action.is_prose()),
                    );
                let busy = self.job.is_some();
                let live_match = self
                    .draft_live
                    .as_ref()
                    .filter(|live| live.story_id == story_id && live.chapter_id == chapter_id);
                let (draft_shown, draft_error, draft_streaming) = match live_match {
                    Some(live) => (
                        Some(live.draft.clone()),
                        self.draft_error.clone(),
                        prose_streaming,
                    ),
                    // The plan has no text to stream, but Stop must stay reachable.
                    None => (
                        chapter.draft.clone(),
                        self.draft_error.clone(),
                        generating,
                    ),
                };
                let gen_progress = self
                    .gen_run
                    .as_ref()
                    .filter(|run| run.story_id == story_id && run.chapter_id == chapter_id)
                    .map(|run| {
                        if run.blocks.is_empty() {
                            "Planning the chapter…".to_string()
                        } else {
                            format!(
                                "Block {} of {}",
                                (run.next + 1).min(run.blocks.len()),
                                run.blocks.len()
                            )
                        }
                    });
                let user_scrolled = ui.input(|i| {
                    i.raw_scroll_delta.y.abs() > 0.5 || i.smooth_scroll_delta.y.abs() > 0.5
                });
                let follow = self.draft_follow && !user_scrolled;
                let reveal = self.draft_reveal;
                let mut draft_action = DraftAction::None;
                let mut menu_action: Option<SelectionAction> = None;
                let mut open_lore: Option<LoreHit> = None;
                let mut start_action: Option<Action> = None;

                // Type bar: the installed face the story is set in, and the
                // body size. The choice is applied after the editor borrows end.
                let type_bar_selection = self.editor_selection.clone();
                let mut font_path = self.library.writing_font.clone();
                let mut font_size = self.library.writing_size.clamp(10.0, 40.0);
                let mut font_changed = false;
                let mut restore_selection = false;
                let mut pending_set_this_frame = false;
                let mut clear_pending = false;
                let mut list_action: Option<(bool, Range<usize>)> = None;
                let mut want_proofread = false;
                let system_fonts = &self.system_fonts;
                ui.horizontal_wrapped(|ui| {
                    ui.label(caps("Type", C::muted())).on_hover_text(
                        "Ctrl+F find · Ctrl+H find & replace · F3 / Shift+F3 next / previous match · Ctrl+Z / Y undo / redo · Ctrl+A select all · Ctrl+X / C / V cut / copy / paste · Ctrl+Plus / Minus zoom the whole window",
                    );
                    let selected = if font_path.is_empty() {
                        "System default".to_string()
                    } else {
                        system_fonts
                            .iter()
                            .find(|font| font.path.display().to_string() == font_path)
                            .map(|font| font.name.clone())
                            .or_else(|| {
                                Path::new(&font_path)
                                    .file_stem()
                                    .and_then(|stem| stem.to_str())
                                    .map(str::to_string)
                            })
                            .unwrap_or_else(|| "System default".to_string())
                    };
                    // The writing face is independent of the look: the chapter
                    // text and draft always use it.
                    let font_pick = egui::ComboBox::from_id_salt("writing-font")
                        .selected_text(RichText::new(selected).size(11.0))
                        .width(170.0)
                        .show_ui(ui, |ui| {
                            ScrollArea::vertical()
                                .id_salt("writing-fonts")
                                .max_height(300.0)
                                .show(ui, |ui| {
                                    if ui
                                        .selectable_label(font_path.is_empty(), "System default")
                                        .clicked()
                                    {
                                        font_path.clear();
                                        font_changed = true;
                                        restore_selection = true;
                                        ui.close();
                                    }
                                    for font in system_fonts {
                                        let path = font.path.display().to_string();
                                        if ui
                                            .selectable_label(font_path == path, &font.name)
                                            .clicked()
                                        {
                                            font_path = path;
                                            font_changed = true;
                                            restore_selection = true;
                                            ui.close();
                                        }
                                    }
                                });
                        });
                    font_pick
                        .response
                        .on_hover_text("Choose the writing font");
                    let size = ui.add(
                        egui::DragValue::new(&mut font_size)
                            .range(10.0..=40.0)
                            .speed(0.5)
                            .max_decimals(1)
                            .suffix(" px"),
                    )
                    .on_hover_text("Writing size in pixels");
                    if size.changed() {
                        font_changed = true;
                    }
                    if size.lost_focus() {
                        restore_selection = true;
                    }
                    if ghost(ui, "Reset")
                        .on_hover_text("Reset the writing font and size")
                        .clicked()
                    {
                        font_path.clear();
                        font_size = crate::model::DEFAULT_WRITING_SIZE;
                        font_changed = true;
                        restore_selection = true;
                    }
                    let check = Button::new(
                        RichText::new("Spellcheck")
                            .size(10.5)
                            .color(C::ink_soft()),
                    )
                    .fill(C::soft())
                    .stroke(Stroke::new(1.0_f32, C::line()))
                    .corner_radius(theme::radius(8))
                    .min_size(Vec2::new(0.0, 24.0));
                    if ui
                        .add_enabled(!busy, check)
                        .on_hover_text(
                            "Proofread this chapter with the AI, paragraph by paragraph",
                        )
                        .clicked()
                    {
                        want_proofread = true;
                        restore_selection = true;
                    }
                    let lore_active = self.show_lore_triggers;
                    let lore = Button::new(
                        RichText::new("Lore")
                            .size(10.5)
                            .color(if lore_active { C::green() } else { C::ink_soft() }),
                    )
                    .fill(if lore_active {
                        C::green_soft()
                    } else {
                        C::soft()
                    })
                    .stroke(Stroke::new(
                        1.0_f32,
                        if lore_active { C::green() } else { C::line() },
                    ))
                    .corner_radius(theme::radius(8))
                    .min_size(Vec2::new(0.0, 24.0));
                    if ui
                        .add(lore)
                        .on_hover_text(
                            "Underline lorebook names, aliases and trigger words in this chapter",
                        )
                        .clicked()
                    {
                        self.show_lore_triggers = !self.show_lore_triggers;
                        restore_selection = true;
                    }
                    // Formatting toggles: a selection is formatted directly; a
                    // bare cursor sets the style for the next typed text.
                    let sel = type_bar_selection.clone();
                    let len = body.chars().count();
                    let format_enabled = sel.is_some();
                    // B
                    {
                        let active = format_active(
                            &sel,
                            &formats,
                            len,
                            self.editor_pending_format,
                            crate::model::FormatAttr::Bold,
                        );
                        let b = Button::new(RichText::new("B").size(10.5).strong().color(C::ink_soft()))
                            .fill(if active { C::line() } else { C::soft() })
                            .stroke(Stroke::new(1.0_f32, C::line()))
                            .corner_radius(theme::radius(8))
                            .min_size(Vec2::new(0.0, 24.0));
                        if ui
                            .add_enabled(format_enabled, b)
                            .on_hover_text("Bold")
                            .clicked()
                        {
                            pending_set_this_frame |= apply_format_click(
                                &sel,
                                &mut formats,
                                &mut self.editor_pending_format,
                                len,
                                crate::model::FormatAttr::Bold,
                            );
                            if let Some(range) = sel.clone() {
                                self.pending_selection = Some((chapter_id.clone(), range));
                            }
                        }
                    }
                    // I
                    {
                        let active = format_active(
                            &sel,
                            &formats,
                            len,
                            self.editor_pending_format,
                            crate::model::FormatAttr::Italic,
                        );
                        let b = Button::new(RichText::new("I").size(10.5).italics().color(C::ink_soft()))
                            .fill(if active { C::line() } else { C::soft() })
                            .stroke(Stroke::new(1.0_f32, C::line()))
                            .corner_radius(theme::radius(8))
                            .min_size(Vec2::new(0.0, 24.0));
                        if ui
                            .add_enabled(format_enabled, b)
                            .on_hover_text("Italic")
                            .clicked()
                        {
                            pending_set_this_frame |= apply_format_click(
                                &sel,
                                &mut formats,
                                &mut self.editor_pending_format,
                                len,
                                crate::model::FormatAttr::Italic,
                            );
                            if let Some(range) = sel.clone() {
                                self.pending_selection = Some((chapter_id.clone(), range));
                            }
                        }
                    }
                    // U
                    {
                        let active = format_active(
                            &sel,
                            &formats,
                            len,
                            self.editor_pending_format,
                            crate::model::FormatAttr::Underline,
                        );
                        let b = Button::new(RichText::new("U").size(10.5).underline().color(C::ink_soft()))
                            .fill(if active { C::line() } else { C::soft() })
                            .stroke(Stroke::new(1.0_f32, C::line()))
                            .corner_radius(theme::radius(8))
                            .min_size(Vec2::new(0.0, 24.0));
                        if ui
                            .add_enabled(format_enabled, b)
                            .on_hover_text("Underline")
                            .clicked()
                        {
                            pending_set_this_frame |= apply_format_click(
                                &sel,
                                &mut formats,
                                &mut self.editor_pending_format,
                                len,
                                crate::model::FormatAttr::Underline,
                            );
                            if let Some(range) = sel.clone() {
                                self.pending_selection = Some((chapter_id.clone(), range));
                            }
                        }
                    }
                    // Bullet list
                    {
                        let list_enabled = self.editor_selection.is_some();
                        let b = Button::new(RichText::new("•").size(10.5).color(C::ink_soft()))
                            .fill(C::soft())
                            .stroke(Stroke::new(1.0_f32, C::line()))
                            .corner_radius(theme::radius(8))
                            .min_size(Vec2::new(0.0, 24.0));
                        if ui
                            .add_enabled(list_enabled, b)
                            .on_hover_text("Bulleted list")
                            .clicked()
                        {
                            let sel_range = self.editor_selection.clone().unwrap_or(0..0);
                            self.editor_pending_format = None;
                            list_action = Some((false, sel_range));
                        }
                    }
                    // Numbered list
                    {
                        let list_enabled = self.editor_selection.is_some();
                        let b = Button::new(RichText::new("1.").size(10.5).color(C::ink_soft()))
                            .fill(C::soft())
                            .stroke(Stroke::new(1.0_f32, C::line()))
                            .corner_radius(theme::radius(8))
                            .min_size(Vec2::new(0.0, 24.0));
                        if ui
                            .add_enabled(list_enabled, b)
                            .on_hover_text("Numbered list")
                            .clicked()
                        {
                            let sel_range = self.editor_selection.clone().unwrap_or(0..0);
                            self.editor_pending_format = None;
                            list_action = Some((true, sel_range));
                        }
                    }
                });
                ui.add_space(4.0);

                ui.horizontal(|ui| {
                    let left = format!(
                        "{}   /   CHAPTER {} OF {}",
                        story_title.to_uppercase(),
                        self.active_chapter + 1,
                        story.chapters.len()
                    );
                    let right = format!("{} words  ·  {} min read", stats.words, (stats.words / 230).max(1));
                    // The word count keeps its room; a long story title is cut
                    // at the last word that fits instead of running under it.
                    let right_width = ui.fonts(|fonts| {
                        fonts
                            .layout_no_wrap(
                                right.clone(),
                                FontId::proportional(10.5),
                                C::muted(),
                            )
                            .size()
                            .x
                    });
                    let room = (ui.available_width() - right_width - 8.0).max(48.0);
                    ui.allocate_ui_with_layout(
                        Vec2::new(room, 14.0),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            ui.add(
                                Label::new(
                                    RichText::new(left).size(9.5).strong().color(C::muted()),
                                )
                                .truncate(),
                            );
                        },
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new(right).size(10.5).color(C::muted()))
                            .on_hover_text(format!(
                                "{} words\n{} characters\n{} characters without spaces\n{} paragraphs",
                                stats.words, stats.chars, stats.chars_no_spaces, stats.paragraphs
                            ));
                    });
                });
                ui.add_space(5.0);

                let title_response = ui.add(
                    TextEdit::singleline(&mut title)
                        .id(Id::new(("chapter-title", chapter_id.clone())))
                        .font(writing_id(31.0))
                        .text_color(C::ink())
                        .frame(false)
                        .desired_width(f32::INFINITY)
                );
                let _ = title_response;
                if self.job.is_some() {
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.spinner();
                    });
                    ui.add_space(6.0);
                } else {
                    ui.add_space(4.0);
                }

                // The note lives below the scrolling page, so it stays in sight
                // while the chapter scrolls and while a draft grows.
                // The Continue button becomes Stop while a prose draft for this
                // chapter is being written.
                let proofread_here = self.job.as_ref().is_some_and(|job| {
                    job.story_id == story_id
                        && job.chapter_id == chapter_id
                        && matches!(job.kind, JobKind::Proofread { .. })
                });
                let steering_streaming = proofread_here
                    || self.job.as_ref().is_some_and(|job| {
                        job.story_id == story_id
                            && job.chapter_id == chapter_id
                            && matches!(&job.kind, JobKind::Action(action) if action.is_prose())
                    });
                let steering_hint = if proofread_here {
                    let progress = self
                        .job
                        .as_ref()
                        .and_then(|job| job.stream.progress)
                        .map(|(done, total)| format!("{done}/{total}"))
                        .unwrap_or_else(|| "…".to_string());
                    format!(
                        "Proofreading {progress} — Stop leaves the chapter unchanged  ·  Select text and right-click for more"
                    )
                } else if steering_streaming {
                    "Writing — Stop keeps what arrived  ·  Select text and right-click for more"
                        .to_string()
                } else {
                    "Ctrl+Enter to continue  ·  Select text and right-click to rewrite, elaborate or add lore"
                        .to_string()
                };
                let mut stop_steering = false;
                TopBottomPanel::bottom(Id::new("steering-bar"))
                    .frame(Frame::NONE)
                    .show_inside(ui, |ui| {
                        ui.add_space(6.0);
                        if let Some(action) = steering_bar(
                            ui,
                            &mut steering,
                            busy,
                            steering_streaming,
                            &steering_hint,
                        ) {
                            match action {
                                SteeringAction::Continue => start_action = Some(Action::Continue),
                                SteeringAction::Stop => stop_steering = true,
                            }
                        }
                    });

                let selection_before = self.editor_selection.clone();
                let body_height = (ui.available_height() - 12.0).max(180.0);
                let editor_id = Id::new(("chapter-body", chapter_id.clone()));
                // While Find is open, matching words in this chapter carry a
                // background colour; the current one is stronger.
                let find_query = if self.showing(Tab::Find) {
                    self.find_query.trim().to_string()
                } else {
                    String::new()
                };
                let find_match_case = self.find_match_case;
                let find_whole_word = self.find_whole_word;
                let find_ranges = if find_query.is_empty() {
                    Vec::new()
                } else {
                    find_ranges_cached(&mut self.find_cache, &body, &find_query, find_match_case, find_whole_word)
                };
                let find_active = self.find_index.filter(|index| *index < find_ranges.len());
                if let Some((pending_id, range)) = self.pending_selection.clone() {
                    if pending_id == chapter_id {
                        let mut state = egui::text_edit::TextEditState::load(ui.ctx(), editor_id)
                            .unwrap_or_default();
                        state.cursor.set_char_range(Some(egui::text::CCursorRange::two(
                            egui::text::CCursor::new(range.start),
                            egui::text::CCursor::new(range.end),
                        )));
                        state.store(ui.ctx(), editor_id);
                        ui.memory_mut(|memory| memory.request_focus(editor_id));
                        self.pending_selection = None;
                    }
                }
                let scroll_out = ScrollArea::vertical()
                    .id_salt(("chapter-scroll", chapter_id.clone()))
                    .max_height(body_height)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let had_focus = ui.memory(|memory| memory.has_focus(editor_id));
                        let edit = TextEdit::multiline(&mut body)
                            .id(editor_id)
                            .font(writing_id(font_size))
                            .text_color(C::ink())
                            .frame(false)
                            .desired_width(ui.available_width())
                            .desired_rows(18);
                        let output = if formats.is_empty() && find_query.is_empty() {
                            edit.show(ui)
                        } else {
                            let mut layouter = |ui: &Ui,
                                                text: &dyn egui::TextBuffer,
                                                wrap_width: f32|
                             -> Arc<egui::Galley> {
                                let content = text.as_str();
                                let char_len = content.chars().count();
                                let mut job = egui::text::LayoutJob::default();
                                job.wrap.max_width = wrap_width;

                                // Boundaries from both format runs and find ranges.
                                let mut boundaries: Vec<usize> = vec![0, char_len];
                                for seg in crate::model::run_segments(&formats, char_len) {
                                    boundaries.push(seg.0.start);
                                    boundaries.push(seg.0.end);
                                }
                                let find_ranges_local = if find_query.is_empty() {
                                    Vec::new()
                                } else {
                                    find_char_ranges_opts(content, &find_query, find_match_case, find_whole_word)
                                };
                                for r in &find_ranges_local {
                                    boundaries.push(r.start);
                                    boundaries.push(r.end);
                                }
                                boundaries.sort();
                                boundaries.dedup();

                                // Map a char position to its find-range index, if any.
                                let find_index_of = |pos: usize| -> Option<usize> {
                                    find_ranges_local.iter().position(|r| r.start <= pos && pos < r.end)
                                };

                                for i in 0..boundaries.len().saturating_sub(1) {
                                    let b_start = boundaries[i];
                                    let b_end = boundaries[i + 1];
                                    if b_start >= b_end {
                                        continue;
                                    }
                                    let fmt_run = crate::model::run_format_at(&formats, b_start);
                                    let font_id = if fmt_run.bold && fmt_run.italic {
                                        theme::serif_bold_italic_id(font_size)
                                    } else if fmt_run.bold {
                                        theme::serif_bold_id(font_size)
                                    } else if fmt_run.italic {
                                        theme::serif_italic_id(font_size)
                                    } else {
                                        writing_id(font_size)
                                    };
                                    let mut text_format = TextFormat {
                                        font_id,
                                        color: C::ink(),
                                        italics: false,
                                        underline: if fmt_run.underline {
                                            Stroke::new(1.0_f32, C::ink())
                                        } else {
                                            Stroke::NONE
                                        },
                                        ..Default::default()
                                    };
                                    if let Some(fi) = find_index_of(b_start) {
                                        if Some(fi) == find_active {
                                            text_format.background = C::find_active_bg();
                                        } else {
                                            text_format.background = C::find_bg();
                                        }
                                    }
                                    let start_byte = byte_index(content, b_start);
                                    let end_byte = byte_index(content, b_end).min(content.len());
                                    if start_byte < end_byte {
                                        job.append(&content[start_byte..end_byte], 0.0, text_format);
                                    }
                                }
                                if boundaries.is_empty() && char_len == 0 {
                                    // nothing
                                }
                                ui.fonts(|fonts| fonts.layout_job(job))
                            };
                            edit.layouter(&mut layouter).show(ui)
                        };
                        let lore_matches = crate::app::lore_hits(&body, &story_lore);
                        if self.show_lore_triggers && !lore_matches.is_empty() {
                            paint_lore_underlines(ui, &output, &lore_matches);
                        }
                        if output.response.secondary_clicked() {
                            self.lore_menu_hit = lore_hit_at(ui, &output, &lore_matches);
                        }
                        let menu_lore = self.lore_menu_hit.clone();
                        let secondary_active = keep_selection_on_secondary(
                            ui,
                            editor_id,
                            had_focus,
                            &mut self.editor_selection,
                        );
                        if output.response.has_focus() && !secondary_active {
                            if let Some(cursor) = output.cursor_range {
                                self.editor_selection = Some(cursor.as_sorted_char_range());
                            }
                        }
                        // A bare cursor style is a mode for the next typed
                        // text. Moving the cursor or selecting text leaves that
                        // mode and follows the text again.
                        if !pending_set_this_frame
                            && body == original_body
                            && output.response.has_focus()
                            && (self.editor_selection != selection_before
                                || self
                                    .editor_selection
                                    .as_ref()
                                    .is_some_and(|range| range.start < range.end))
                        {
                            clear_pending = true;
                        }
                        // Prose actions on a marked passage. Right-click keeps
                        // the selection in egui, so the same range can be used
                        // for all three.
                        let has_selection = self.editor_selection.as_ref().is_some_and(|range| {
                            range.start < range.end && range.end <= body.chars().count()
                        });
                        let mut copy_requested = false;
                        let mut select_all_requested = false;
                        let mut find_requested = false;
                        let mut replace_requested = false;
                        output.response.context_menu(|ui| {
                            ui.set_width(220.0);
                            // Copy stays visible even without a selection, but
                            // greyed out; egui has no clipboard read, so Paste
                            // is keyboard-only.
                            if has_selection {
                                if menu_item(ui, "Copy", false).clicked() {
                                    copy_requested = true;
                                    ui.close();
                                }
                            } else {
                                let copy_resp = ui.add_enabled(
                                    false,
                                    Button::new(RichText::new("Copy").size(11.5).color(C::muted()))
                                        .frame(false)
                                        .fill(Color32::TRANSPARENT)
                                        .stroke(Stroke::NONE)
                                        .corner_radius(theme::radius(6))
                                        .min_size(Vec2::new(
                                            ui.available_width().max(140.0),
                                            26.0,
                                        )),
                                );
                                if copy_resp.clicked() {
                                    copy_requested = true;
                                    ui.close();
                                }
                            }
                            if menu_item(ui, "Select all", false).clicked() {
                                select_all_requested = true;
                                ui.close();
                            }
                            if menu_item(ui, "Find…", false).clicked() {
                                find_requested = true;
                                ui.close();
                            }
                            if menu_item(ui, "Replace…", false).clicked() {
                                replace_requested = true;
                                ui.close();
                            }
                            if let Some(hit) = &menu_lore {
                                ui.separator();
                                if menu_item(ui, "Lorebook", false).clicked() {
                                    open_lore = Some(hit.clone());
                                    ui.close();
                                }
                            }
                            if has_selection {
                                ui.separator();
                                ui.label(caps("Selected passage", C::muted()));
                                ui.add_space(2.0);
                                if menu_item(ui, "Rewrite", false).clicked() {
                                    menu_action = Some(SelectionAction::Rewrite);
                                    ui.close();
                                }
                                if menu_item(ui, "Elaborate", false).clicked() {
                                    menu_action = Some(SelectionAction::Elaborate);
                                    ui.close();
                                }
                                ui.separator();
                                if menu_item(ui, "Make lorebook entry", false).clicked() {
                                    menu_action = Some(SelectionAction::Lore);
                                    ui.close();
                                }
                            }
                        });
                        if copy_requested {
                            if let Some(range) = self.editor_selection.clone() {
                                ui.ctx().copy_text(slice_chars(&body, &range).to_string());
                            }
                        }
                        if select_all_requested {
                            self.pending_selection =
                                Some((chapter_id.clone(), 0..body.chars().count()));
                        }
                        if find_requested {
                            self.open_find();
                        }
                        if replace_requested {
                            self.open_find_replace();
                        }
                        if let Some(draft) = draft_shown.as_ref() {
                            ui.add_space(14.0);
                            draft_action = draft_block(
                                ui,
                                draft,
                                draft_streaming,
                                gen_progress.as_deref(),
                                draft_error.as_deref(),
                                follow,
                                reveal,
                                font_size,
                            );
                        }
                    });
                // Follow the growing draft until the author scrolls up. A fresh
                // draft keeps asking to scroll until the request has landed, so
                // a long chapter cannot leave it cut off at the bottom.
                if draft_shown.is_some() {
                    let at_bottom = scroll_out.state.offset.y + scroll_out.inner_rect.height()
                        >= scroll_out.content_size.y - 16.0;
                    if user_scrolled {
                        self.draft_follow = at_bottom;
                    }
                    if self.draft_reveal && (at_bottom || user_scrolled) {
                        self.draft_reveal = false;
                    }
                }
                // Read the marked words before the edited body is written back.
                let menu_passage = match menu_action {
                    Some(SelectionAction::Lore) => self
                        .editor_selection
                        .as_ref()
                        .map(|range| slice_chars(&body, range).to_string()),
                    _ => None,
                };

                if clear_pending {
                    self.editor_pending_format = None;
                }
                let mut formats_adjusted = false;
                if body != original_body {
                    crate::model::adjust_formats_with(
                        &mut formats,
                        &original_body,
                        &body,
                        self.editor_pending_format,
                    );
                    formats_adjusted = true;
                }
                if let Some((numbered, selection)) = list_action.take() {
                    let (new_body, new_range) = crate::app::text::toggle_list_prefixes_with_formats(
                        &body,
                        &mut formats,
                        &selection,
                        numbered,
                    );
                    body = new_body;
                    formats_adjusted = true;
                    self.editor_selection = None;
                    self.pending_selection = Some((chapter_id.clone(), new_range));
                }

                if title != original_title {
                    if let Some(chapter) = self
                        .library
                        .stories
                        .get_mut(self.active_story)
                        .and_then(|s| s.chapters.get_mut(self.active_chapter))
                    {
                        chapter.title = title;
                    }
                    self.mark_dirty();
                }
                if body != original_body {
                    if !formats_adjusted {
                        crate::model::adjust_formats(&mut formats, &original_body, &body);
                    }
                    if let Some(chapter) = self
                        .library
                        .stories
                        .get_mut(self.active_story)
                        .and_then(|s| s.chapters.get_mut(self.active_chapter))
                    {
                        chapter.body = body;
                    }
                    self.mark_dirty();
                }
                if formats != original_formats {
                    if let Some(chapter) = self
                        .library
                        .stories
                        .get_mut(self.active_story)
                        .and_then(|s| s.chapters.get_mut(self.active_chapter))
                    {
                        chapter.formats = formats;
                    }
                    self.mark_dirty();
                }
                if steering != original_steering {
                    if let Some(chapter) = self
                        .library
                        .stories
                        .get_mut(self.active_story)
                        .and_then(|s| s.chapters.get_mut(self.active_chapter))
                    {
                        chapter.steering = steering;
                    }
                    self.mark_dirty();
                }
                if font_changed {
                    self.library.writing_font = font_path;
                    self.library.writing_size = font_size.clamp(10.0, 40.0);
                    let path = Path::new(&self.library.writing_font).to_path_buf();
                    let choice = if path.as_os_str().is_empty() {
                        None
                    } else {
                        Some(path)
                    };
                    theme::install_fonts(ui.ctx(), choice.as_deref());
                    self.mark_dirty();
                }
                if restore_selection {
                    if let Some(range) = type_bar_selection.clone() {
                        self.pending_selection = Some((chapter_id.clone(), range));
                    }
                }

                match draft_action {
                    DraftAction::Accept => self.accept_draft(story_id.clone(), chapter_id.clone()),
                    DraftAction::Delete => self.discard_draft(story_id.clone(), chapter_id.clone()),
                    DraftAction::Retry => self.retry_draft(story_id.clone(), chapter_id.clone()),
                    DraftAction::Stop => self.stop_draft(story_id.clone(), chapter_id.clone()),
                    DraftAction::None => {}
                }
                if stop_steering {
                    if proofread_here {
                        self.stop_proofread(story_id.clone(), chapter_id.clone());
                    } else {
                        self.stop_draft(story_id.clone(), chapter_id.clone());
                    }
                }
                if let Some(action) = start_action {
                    self.run_action(action, String::new());
                }
                if let Some(hit) = open_lore {
                    let entry_id = self
                        .library
                        .stories
                        .get(self.active_story)
                        .and_then(|story| {
                            story
                                .lore
                                .iter()
                                .find(|entry| entry.key == hit.key || entry.name == hit.name)
                                .map(|entry| entry.key.clone())
                        });
                    self.open_page(Page::Lorebook);
                    self.lore_search.clear();
                    self.lore_filter = "All".to_string();
                    self.lore_focus = entry_id;
                    self.lore_scroll = self.lore_focus.is_some();
                }
                match menu_action {
                    Some(SelectionAction::Rewrite) => {
                        self.run_action(Action::Rewrite, String::new());
                    }
                    Some(SelectionAction::Elaborate) => {
                        self.run_action(Action::Elaborate, String::new());
                    }
                    Some(SelectionAction::Lore) => {
                        if let Some(passage) = menu_passage {
                            self.start_lore_entry(story_id.clone(), chapter_id.clone(), passage);
                        }
                    }
                    None => {}
                }
                if want_proofread {
                    self.start_proofread(story_id, chapter_id);
                }
            });
    }
}

fn paint_lore_underlines(
    ui: &Ui,
    output: &egui::text_edit::TextEditOutput,
    hits: &[crate::app::LoreHit],
) {
    let painter = ui.painter().with_clip_rect(output.text_clip_rect);
    let mut row_start = 0usize;
    for placed in &output.galley.rows {
        let row_len = placed.char_count_including_newline();
        let row_end = row_start + placed.char_count_excluding_newline();
        let y = output.galley_pos.y + placed.rect().bottom() - 1.5;
        for hit in hits {
            let start = hit.range.start.max(row_start);
            let end = hit.range.end.min(row_end);
            if start >= end {
                continue;
            }
            let x0 = output.galley_pos.x + placed.pos.x + placed.x_offset(start - row_start);
            let x1 = output.galley_pos.x + placed.pos.x + placed.x_offset(end - row_start);
            if x1 > x0 + 0.5 {
                painter.extend(egui::Shape::dotted_line(
                    &[egui::pos2(x0, y), egui::pos2(x1, y)],
                    C::green(),
                    3.0,
                    0.9,
                ));
            }
        }
        row_start += row_len;
    }
}

/// The lore hit under the pointer when the context menu opens, if any.
fn lore_hit_at(
    ui: &Ui,
    output: &egui::text_edit::TextEditOutput,
    hits: &[crate::app::LoreHit],
) -> Option<crate::app::LoreHit> {
    if hits.is_empty() {
        return None;
    }
    let pos = ui.ctx().input(|input| input.pointer.interact_pos())?;
    if !output.text_clip_rect.contains(pos) {
        return None;
    }
    let local = pos - output.galley_pos;
    let inside_row = output.galley.rows.iter().any(|row| {
        let rect = row.rect();
        local.y >= rect.top()
            && local.y <= rect.bottom()
            && local.x >= rect.left()
            && local.x <= rect.right()
    });
    if !inside_row {
        return None;
    }
    let cursor = output.galley.cursor_from_pos(local);
    let index = cursor.index;
    let probe = if hits.iter().any(|hit| hit.range.contains(&index)) {
        index
    } else {
        index.saturating_sub(1)
    };
    hits.iter().find(|hit| hit.range.contains(&probe)).cloned()
}

fn format_active(
    selection: &Option<Range<usize>>,
    formats: &[crate::model::FormatRun],
    len: usize,
    pending: Option<crate::model::RunFormat>,
    attr: crate::model::FormatAttr,
) -> bool {
    match selection {
        Some(range) if range.start < range.end => {
            crate::model::runs_have_format(formats, len, range, attr)
        }
        Some(range) => pending
            .unwrap_or_else(|| crate::model::run_format_at(formats, range.start))
            .has(attr),
        None => false,
    }
}

/// Returns true when a bare cursor received a pending style, so the editor
/// does not immediately clear it as a pointer move.
fn apply_format_click(
    selection: &Option<Range<usize>>,
    formats: &mut Vec<crate::model::FormatRun>,
    pending: &mut Option<crate::model::RunFormat>,
    len: usize,
    attr: crate::model::FormatAttr,
) -> bool {
    let Some(range) = selection else {
        return false;
    };
    if range.start < range.end {
        crate::model::toggle_run_format(formats, len, range.clone(), attr);
        *pending = None;
        false
    } else {
        let base = (*pending).unwrap_or_else(|| crate::model::run_format_at(formats, range.start));
        *pending = Some(base.toggled(attr));
        true
    }
}
