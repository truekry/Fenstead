//! Small shared pieces of the interface: buttons, cards and chips.

use super::*;

/// The left rail is fixed at this width. The side panel's maximum width is
/// derived from it, so the editor keeps a readable column at the smallest
/// window instead of being squeezed under the panel.
pub(crate) const LIBRARY_WIDTH: f32 = 266.0;
/// The narrowest the side panel may get. Below this, its sliders and fields
/// would be cut off; the settings say so when they are outgrown.
pub(crate) const DESK_MIN_WIDTH: f32 = 320.0;
/// The widest the side panel may get when the window has room.
pub(crate) const DESK_MAX_WIDTH: f32 = 640.0;
/// The column the chapter needs before the side panel may grow further.
pub(crate) const MIN_EDITOR_WIDTH: f32 = 420.0;

/// The width range of the right side panel for a given window width. At
/// 1040 px this leaves about 354 px, instead of painting the editor under a
/// 640 px panel.
pub(crate) fn desk_width_range(screen_width: f32) -> (f32, f32) {
    let room = (screen_width - LIBRARY_WIDTH - MIN_EDITOR_WIDTH).max(DESK_MIN_WIDTH);
    let max = room.min(DESK_MAX_WIDTH);
    (DESK_MIN_WIDTH.min(max), max)
}

/// The width a notice may use. A notice that grows with its text can become
/// wider than the window, and one whose wrapping label has no fixed width can
/// collapse into a narrow column. This keeps both ends in check.
pub(crate) fn toast_width(screen_width: f32) -> f32 {
    let room = (screen_width - 64.0).max(160.0);
    room.min(620.0).min((screen_width - 32.0).max(120.0))
}

/// The width of a confirmation dialog's text column. The frame around it adds
/// its own margins, so this stays a little narrower than the window.
pub(crate) fn confirm_width(screen_width: f32) -> f32 {
    let room = (screen_width - 96.0).max(240.0);
    room.min(460.0).min((screen_width - 48.0).max(200.0))
}

/// The orange F mark, drawn the same way in the top bar and the About window.
/// The .exe icon is the same shape, so there is no image to load.
pub(crate) fn brand_mark(ui: &mut Ui, size: f32, sense: Sense) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), sense);
    ui.painter().rect_filled(
        rect,
        CornerRadius::same((size * 0.28).round() as u8),
        theme::BRAND_ORANGE,
    );
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        "F",
        theme::brand_id(size * 0.625),
        Color32::WHITE,
    );
    response
}

/// Which of the two layouts a card edits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LayoutKind {
    /// Continue. The only recipe the author rearranges.
    Writing,
    /// The assistant's context, with its own order and switches.
    Chat,
}

impl LayoutKind {
    fn title(self) -> &'static str {
        match self {
            LayoutKind::Writing => "WRITING LAYOUT",
            LayoutKind::Chat => "CHAT LAYOUT",
        }
    }

    fn key(self) -> &'static str {
        match self {
            LayoutKind::Writing => "writing",
            LayoutKind::Chat => "chat",
        }
    }

    fn intro(self) -> &'static str {
        match self {
            LayoutKind::Writing => {
                "Order of blocks sent with Continue. Drag to reorder; click to switch a block off."
            }
            LayoutKind::Chat => "Order of blocks sent with Chat.",
        }
    }

    fn blocks(self) -> &'static [ai::PromptBlock] {
        match self {
            LayoutKind::Writing => &ai::PromptBlock::PROSE_ORDER,
            LayoutKind::Chat => &ai::PromptBlock::CHAT_ORDER,
        }
    }

    fn reset_label(self) -> &'static str {
        match self {
            LayoutKind::Writing => "Reset writing layout",
            LayoutKind::Chat => "Reset chat layout",
        }
    }
}

/// What a layout costs right now, with the numbers behind the line.
pub(crate) struct PromptSize {
    pub line: String,
    pub tight: bool,
    pub detail: String,
    /// A second, quieter line for what the number makes up: the chat so far,
    /// or the missing question. `None` leaves the line alone.
    pub note: Option<String>,
}

/// One card in the prompt editor: the function's name, the length it aims for,
/// and the instruction itself.
/// A layout card: equally sized blocks in reading order. Drag one onto another
/// to move it; double-click one to switch it off; Reset restores the standard
/// order and switches every block back on.
pub(crate) fn prompt_layout_card(
    ui: &mut Ui,
    kind: LayoutKind,
    saved: &mut Vec<String>,
    disabled: &mut Vec<String>,
    size: Option<PromptSize>,
) -> bool {
    let set = kind.blocks();
    let mut blocks = ai::normalized_order(saved, set);
    let mut off = ai::normalized_disabled(disabled, set);
    let mut changed = false;
    let mut drop: Option<(ai::PromptBlock, ai::PromptBlock)> = None;
    let mut hovered_block: Option<ai::PromptBlock> = None;
    let mut toggle: Option<ai::PromptBlock> = None;
    let mut reset = false;
    Frame::NONE
        .fill(C::card())
        .stroke(Stroke::new(1.0_f32, C::line()))
        .corner_radius(theme::radius(10))
        .inner_margin(Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(caps(kind.title(), C::accent_deep()));
            ui.label(RichText::new(kind.intro()).size(9.5).color(C::muted()));
            if let Some(size) = &size {
                ui.label(
                    RichText::new(&size.line)
                        .size(9.0)
                        .color(if size.tight {
                            theme::amber_text()
                        } else {
                            C::muted()
                        }),
                )
                .on_hover_text(&size.detail);
                if let Some(note) = &size.note {
                    ui.label(RichText::new(note).size(8.5).color(C::muted()));
                }
            }
            ui.add_space(5.0);
            let gap = ui.spacing().item_spacing.x;
            let available = ui.available_width();
            let columns = ((available / 150.0).floor() as usize).clamp(1, 4);
            let cell_w = ((available - gap * columns.saturating_sub(1) as f32) / columns as f32)
                .max(110.0);
            let cell_h: f32 = 34.0;
            let mut index = 0;
            while index < blocks.len() {
                ui.horizontal(|ui| {
                    for _ in 0..columns {
                        if index >= blocks.len() {
                            break;
                        }
                        let block = blocks[index];
                        let is_off = off.contains(&block);
                        let is_task = block == ai::PromptBlock::Task;
                        let id = Id::new(("prompt-block", kind.key(), block.name()));
                        let (cell, dropped) = ui.dnd_drop_zone::<ai::PromptBlock, _>(
                            Frame::NONE.corner_radius(theme::radius(8)),
                            |ui| {
                                ui.dnd_drag_source(id, block, |ui| {
                                    Frame::NONE
                                        .fill(if is_off { C::panel() } else { C::soft() })
                                        .stroke(Stroke::new(1.0_f32, C::line()))
                                        .corner_radius(theme::radius(8))
                                        .inner_margin(Margin::symmetric(8, 6))
                                        .show(ui, |ui| {
                                            ui.set_width((cell_w - 18.0).max(60.0));
                                            ui.set_height((cell_h - 12.0).max(16.0));
                                            ui.horizontal(|ui| {
                                                ui.label(
                                                    RichText::new("≡")
                                                        .size(11.0)
                                                        .color(C::muted()),
                                                );
                                                let name =
                                                    format!("{}. {}", index + 1, block.card_label());
                                                let color = if is_off { C::muted() } else { C::ink() };
                                                if is_task || is_off {
                                                    // The chip sits at the right edge;
                                                    // the name takes what is left.
                                                    ui.with_layout(
                                                        Layout::right_to_left(Align::Center),
                                                        |ui| {
                                                            if is_task {
                                                                pill(
                                                                    ui,
                                                                    "always on",
                                                                    C::green(),
                                                                    C::green_soft(),
                                                                );
                                                            } else {
                                                                pill(
                                                                    ui,
                                                                    "off",
                                                                    C::muted(),
                                                                    C::panel(),
                                                                );
                                                            }
                                                            ui.with_layout(
                                                                Layout::left_to_right(
                                                                    Align::Center,
                                                                ),
                                                                |ui| {
                                                                    ui.add(
                                                                        Label::new(
                                                                            RichText::new(&name)
                                                                                .size(10.0)
                                                                                .color(color),
                                                                        )
                                                                        .truncate(),
                                                                    );
                                                                },
                                                            );
                                                        },
                                                    );
                                                } else {
                                                    ui.add(
                                                        Label::new(
                                                            RichText::new(&name)
                                                                .size(10.0)
                                                                .color(color),
                                                        )
                                                        .truncate(),
                                                    );
                                                }
                                            });
                                        });
                                })
                                .response
                            },
                        );
                        // Remember the block under the pointer; its explanation
                        // is shown in the fixed line under the grid.
                        let chip = cell.inner;
                        let hovered = ui.rect_contains_pointer(chip.rect)
                            && !ui.ctx().is_being_dragged(id);
                        if hovered {
                            hovered_block = Some(block);
                        }
                        // A double-click switches the block off or on. It is read
                        // from the pointer instead of the cell response, because
                        // the cell only senses dragging.
                        if hovered
                            && ui.input(|input| {
                                input.pointer.button_double_clicked(PointerButton::Primary)
                            })
                        {
                            toggle = Some(block);
                        }
                        if let Some(dragged) = dropped {
                            drop = Some((*dragged, block));
                        }
                        index += 1;
                    }
                });
            }
            ui.add_space(6.0);
            // A fixed line instead of a tooltip: it cannot flicker or vanish.
            let hint = match hovered_block {
                Some(block) if off.contains(&block) => format!(
                    "{} is off — it is not sent. Double-click the block to switch it back on.",
                    block.label()
                ),
                Some(block) => format!("{} — {}", block.label(), block.hint()),
                None => {
                    "Double-click a block to disable it. Disabled blocks are not sent. Hover a block to see what it contains."
                        .to_string()
                }
            };
            Frame::NONE
                .fill(C::summary_bg())
                .corner_radius(theme::radius(8))
                .inner_margin(Margin::symmetric(8, 6))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.set_min_height(30.0);
                    ui.add(
                        Label::new(RichText::new(hint).size(9.5).color(C::muted())).wrap(),
                    );
                });
            ui.add_space(4.0);
            if ghost(ui, kind.reset_label()).clicked() {
                reset = true;
            }
        });
    if reset {
        ai::reset_layout(saved, disabled);
        off.clear();
        changed = true;
    } else if let Some(block) = toggle {
        if ai::toggle_disabled(disabled, block, set) {
            changed = true;
        }
    }
    if let Some((dragged, target)) = drop {
        if ai::move_block(&mut blocks, dragged, target) {
            *saved = blocks
                .iter()
                .map(|block| block.name().to_string())
                .collect();
            changed = true;
        }
    }
    changed
}

/// A word target that is typed, never dragged. The buffer lives in egui's
/// memory only while the field has focus, so a reset or a value change made
/// elsewhere shows up as soon as the field is left.
pub(crate) fn word_target(
    ui: &mut Ui,
    salt: &str,
    value: &mut u32,
    range: std::ops::RangeInclusive<u32>,
    hint: &str,
) -> bool {
    let id = Id::new(("word-target", salt));
    let text_id = id.with("text");
    let mut text = if ui.memory(|memory| memory.has_focus(id)) {
        ui.data_mut(|data| data.get_temp::<String>(text_id))
            .unwrap_or_else(|| value.to_string())
    } else {
        value.to_string()
    };
    let response = ui
        .add(
            TextEdit::singleline(&mut text)
                .id(id)
                .font(FontId::monospace(11.5))
                .horizontal_align(Align::RIGHT)
                .desired_width(46.0),
        )
        .on_hover_text(hint);
    let mut changed = false;
    if response.changed() {
        if let Ok(parsed) = text.trim().parse::<u32>() {
            let clamped = parsed.clamp(*range.start(), *range.end());
            if clamped != *value {
                *value = clamped;
                changed = true;
            }
        }
    }
    if response.has_focus() {
        ui.data_mut(|data| data.insert_temp(text_id, text));
    }
    changed
}

/// The second summary target: the range the block summaries are merged into.
/// The floor keeps a short chapter readable; the share lets a long chapter grow.
pub(crate) fn summary_merge_card(ui: &mut Ui, prompts: &mut PromptSettings) -> bool {
    let mut changed = false;
    let mut reset = false;
    let mut min = prompts
        .summary_min_words
        .unwrap_or(ai::DEFAULT_SUMMARY_MIN_WORDS);
    let mut percent = prompts
        .summary_max_percent
        .unwrap_or(ai::DEFAULT_SUMMARY_MAX_PERCENT);
    let edited = prompts.summary_min_words.is_some() || prompts.summary_max_percent.is_some();
    Frame::NONE
        .fill(C::card())
        .stroke(Stroke::new(1.0_f32, C::line()))
        .corner_radius(theme::radius(10))
        .inner_margin(Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new("Chapter summary (whole chapter)")
                        .size(12.5)
                        .strong()
                        .color(C::ink()),
                );
                if edited {
                    ui.label(RichText::new("edited").size(9.0).color(C::accent_deep()));
                }
            });
            ui.label(
                RichText::new(
                    "The block summaries are joined into one text inside this range.",
                )
                .size(9.0)
                .color(C::muted()),
            );
            ui.add_space(3.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("at least").size(9.5).color(C::muted()));
                if word_target(
                    ui,
                    "summary-merge-min",
                    &mut min,
                    ai::SUMMARY_MIN_WORDS_FLOOR..=ai::SUMMARY_MIN_WORDS_CEIL,
                    "The summary never falls below this, even for a short chapter. Lowest setting is 100 words.",
                ) {
                    changed = true;
                }
                ui.label(RichText::new("words").size(9.5).color(C::muted()));
            });
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("at most").size(9.5).color(C::muted()));
                if word_target(
                    ui,
                    "summary-merge-percent",
                    &mut percent,
                    ai::SUMMARY_MAX_PERCENT_FLOOR..=ai::SUMMARY_MAX_PERCENT_CEIL,
                    "The summary may grow to this share of the chapter's words. A 6,000-word chapter at 5 % gets up to 300 words.",
                ) {
                    changed = true;
                }
                ui.label(
                    RichText::new("% of the chapter")
                        .size(9.5)
                        .color(C::muted()),
                );
                if edited && ghost(ui, "Reset").clicked() {
                    reset = true;
                }
            });
        });
    if reset {
        prompts.summary_min_words = None;
        prompts.summary_max_percent = None;
        changed = true;
    } else if changed {
        prompts.summary_min_words = Some(min);
        prompts.summary_max_percent = Some(percent);
    }
    changed
}

pub(crate) fn prompt_card(ui: &mut Ui, kind: ai::PromptKind, prompts: &mut PromptSettings) -> bool {
    let mut changed = false;
    Frame::NONE
        .fill(C::card())
        .stroke(Stroke::new(1.0_f32, C::line()))
        .corner_radius(theme::radius(10))
        .inner_margin(Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let per_block = kind == ai::PromptKind::Summary;
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(kind.label())
                        .size(12.5)
                        .strong()
                        .color(C::ink()),
                );
                if kind.is_edited(prompts) {
                    ui.label(RichText::new("edited").size(9.0).color(C::accent_deep()));
                }
            });
            ui.horizontal_wrapped(|ui| {
                let mut words = kind.words(prompts);
                ui.label(
                    RichText::new(if per_block { "per block" } else { "aim for" })
                        .size(9.5)
                        .color(C::muted()),
                );
                let hint = if per_block {
                    "How many words each block summary should aim for. The whole-chapter target below sets the length of the merged text."
                } else {
                    "How many words the answer should aim for. No limit means Fenstead asks for no particular length and lets the reply use the room the endpoint gives it."
                };
                if word_target(ui, kind.label(), &mut words, kind.words_range(), hint) {
                    kind.slot_mut(prompts).words = Some(words);
                    changed = true;
                }
                ui.label(
                    RichText::new(if words == 0 { "— no limit" } else { "words" })
                        .size(9.5)
                        .color(C::muted()),
                );
                if ghost(ui, "Reset").clicked() {
                    let slot = kind.slot_mut(prompts);
                    slot.text.clear();
                    slot.words = None;
                    changed = true;
                }
            });
            ui.add_space(3.0);
            if per_block {
                ui.label(
                    RichText::new("The block size is in AI Settings.")
                        .size(9.0)
                        .color(C::muted()),
                );
                ui.add_space(2.0);
            }
            let default = kind.default_instruction();
            let mut shown = kind.base_text(prompts);
            let rows = if kind == ai::PromptKind::Summary { 4 } else { 3 };
            let response = ui.add(
                TextEdit::multiline(&mut shown)
                    .id(Id::new(("prompt-text", kind.label())))
                    .font(FontId::proportional(12.0))
                    .text_color(C::ink())
                    .desired_width(f32::INFINITY)
                    .desired_rows(rows),
            );
            if response.changed() {
                // Typing the default back in means "built-in", not a copy of it.
                let slot = kind.slot_mut(prompts);
                slot.text = if shown.trim() == default.trim() {
                    String::new()
                } else {
                    shown.clone()
                };
                changed = true;
            }
            ui.label(
                RichText::new(if kind.is_edited(prompts) {
                    "Your instruction is sent instead of the built-in one."
                } else {
                    "Built-in instruction."
                })
                .size(9.0)
                .italics()
                .color(C::muted()),
            );
        });
    changed
}

/// One of the two export choices, drawn as a card with a radio dot.
pub(crate) fn export_choice(ui: &mut Ui, selected: bool, title: &str, caption: &str) -> Response {
    let response = Frame::NONE
        .fill(if selected {
            C::accent_soft()
        } else {
            C::card()
        })
        .stroke(Stroke::new(
            1.0_f32,
            if selected { C::accent() } else { C::line() },
        ))
        .corner_radius(theme::radius(9))
        .inner_margin(Margin::symmetric(11, 9))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            // Inside the frame the margins are already gone; wrapping the
            // caption to this width keeps the card as wide as the panel
            // instead of pushing the panel wider every frame.
            let text_width = (ui.available_width() - 16.0 - ui.spacing().item_spacing.x).max(120.0);
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                let center = rect.center();
                ui.painter().circle_stroke(
                    center,
                    6.0,
                    Stroke::new(1.4_f32, if selected { C::accent() } else { C::muted() }),
                );
                if selected {
                    ui.painter().circle_filled(center, 3.2, C::accent());
                }
                ui.vertical(|ui| {
                    ui.set_max_width(text_width);
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.label(RichText::new(title).size(12.0).strong().color(C::ink()));
                    ui.add(Label::new(RichText::new(caption).size(9.5).color(C::muted())).wrap());
                });
            });
        })
        .response
        .interact(Sense::click());
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

pub(crate) fn truncate(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    let cut: String = text.chars().take(max.saturating_sub(1)).collect();
    format!("{cut}…")
}

/// egui's text edit treats a right-button press as the start of a click and
/// collapses the selection to the caret. Put the marked range back and keep it
/// from being overwritten this frame, so the highlight and the right-click menu
/// survive. Returns true while the right button is in play.
pub(crate) fn keep_selection_on_secondary(
    ui: &Ui,
    id: Id,
    had_focus: bool,
    selection: &mut Option<Range<usize>>,
) -> bool {
    if ui.input(|i| i.pointer.button_pressed(PointerButton::Secondary)) {
        if !had_focus {
            // The old words belong to whatever was focused before; a right
            // click into an unfocused page starts from nothing.
            *selection = None;
        } else if let Some(range) = selection
            .as_ref()
            .filter(|range| range.start < range.end)
            .cloned()
        {
            let mut state = egui::text_edit::TextEditState::load(ui.ctx(), id).unwrap_or_default();
            state
                .cursor
                .set_char_range(Some(egui::text::CCursorRange::two(
                    egui::text::CCursor::new(range.start),
                    egui::text::CCursor::new(range.end),
                )));
            state.store(ui.ctx(), id);
            ui.memory_mut(|memory| memory.request_focus(id));
        }
    }
    ui.input(|i| {
        i.pointer.button_pressed(PointerButton::Secondary)
            || i.pointer.button_down(PointerButton::Secondary)
            || i.pointer.button_released(PointerButton::Secondary)
    })
}

/// The author's note for the next stretch of prose, pinned under the scrolling
/// page. It sends nothing by itself; Continue reads it. Rewrite, Elaborate and
/// the lorebook pass live in the right-click menu on a selection. While a draft
/// is being written, the same button becomes Stop.
pub(crate) fn steering_bar(
    ui: &mut Ui,
    steering: &mut String,
    busy: bool,
    streaming: bool,
    hint: &str,
) -> Option<SteeringAction> {
    let mut action: Option<SteeringAction> = None;
    Frame::NONE
        .fill(C::panel())
        .stroke(Stroke::new(1.0_f32, C::line()))
        .corner_radius(theme::radius(12))
        .inner_margin(Margin::symmetric(14, 9))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(caps("Steering", C::muted()));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new("Leave empty and Fenstead decides.")
                            .size(9.5)
                            .color(C::muted()),
                    );
                });
            });
            let output = TextEdit::multiline(steering)
                .id(Id::new("steering-input"))
                .font(serif_id(13.5))
                .text_color(C::ink())
                .frame(false)
                .desired_width(f32::INFINITY)
                .desired_rows(2)
                .show(ui);
            let ctrl_enter = output.response.has_focus()
                && ui.input(|i| i.modifiers.command && i.key_pressed(Key::Enter));
            ui.add_space(4.0);
            let row_width = ui.available_width();
            ui.allocate_ui_with_layout(
                Vec2::new(row_width, 28.0),
                Layout::right_to_left(Align::Center),
                |ui| {
                    if streaming {
                        let stop = Button::new(
                            RichText::new("Stop")
                                .size(11.5)
                                .strong()
                                .color(C::accent_deep()),
                        )
                        .fill(C::accent_soft())
                        .stroke(Stroke::new(1.0_f32, C::accent_soft()))
                        .corner_radius(theme::radius(8))
                        .min_size(Vec2::new(0.0, 28.0));
                        if ui.add(stop).clicked() {
                            action = Some(SteeringAction::Stop);
                        }
                    } else {
                        let go = Button::new(
                            RichText::new("Continue scene")
                                .size(11.5)
                                .strong()
                                .color(Color32::WHITE),
                        )
                        .fill(C::accent())
                        .stroke(Stroke::NONE)
                        .corner_radius(theme::radius(8))
                        .min_size(Vec2::new(0.0, 28.0));
                        if ui.add_enabled(!busy, go).clicked() {
                            action = Some(SteeringAction::Continue);
                        }
                    }
                    // The hint gets only the room the button leaves, so it can
                    // never be drawn underneath the button in a narrow editor.
                    let room = ui.available_width();
                    ui.allocate_ui_with_layout(
                        Vec2::new(room, 18.0),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            ui.add(
                                Label::new(RichText::new(hint).size(8.5).color(C::muted()))
                                    .truncate(),
                            )
                            .on_hover_text(hint);
                        },
                    );
                },
            );
            if ctrl_enter && !busy && !streaming {
                action = Some(SteeringAction::Continue);
            }
        });
    action
}

/// The highlighted block under the chapter text. It shows the draft as it is
/// written and carries its own controls; the chapter itself never changes
/// until Accept.
#[allow(clippy::too_many_arguments)] // the draft block needs its whole state
pub(crate) fn draft_block(
    ui: &mut Ui,
    draft: &Draft,
    streaming: bool,
    progress: Option<&str>,
    error: Option<&str>,
    follow: bool,
    reveal: bool,
    font_size: f32,
) -> DraftAction {
    let kind = match draft.action.as_str() {
        "rewrite" => "rewrite — replaces the selection",
        "elaborate" => "elaborate — replaces the selection",
        "generate" => "generate — whole chapter",
        _ => "continue",
    };
    let words = draft.text.split_whitespace().count();
    let count = match progress {
        Some(progress) => format!("{progress} · {words} words"),
        None => format!("{words} words"),
    };
    let mut action = DraftAction::None;
    let frame = Frame::NONE
        .fill(C::draft_bg())
        .stroke(Stroke::new(1.0_f32, C::draft_line()))
        .corner_radius(theme::radius(14))
        .inner_margin(Margin::symmetric(16, 12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(caps("AI draft", C::accent_deep()));
                ui.label(RichText::new("·").size(9.5).color(C::muted()));
                ui.label(RichText::new(kind).size(9.5).color(C::muted()));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if streaming {
                        ui.spinner();
                    }
                    ui.label(RichText::new(count).size(10.0).color(C::muted()));
                });
            });
            ui.add_space(4.0);
            if draft.text.trim().is_empty() {
                ui.label(
                    RichText::new(if streaming {
                        progress.unwrap_or("Writing.")
                    } else {
                        "Nothing came back."
                    })
                    .font(writing_id(font_size))
                    .color(C::muted()),
                );
            } else {
                ui.label(
                    RichText::new(&draft.text)
                        .font(writing_id(font_size))
                        .color(C::ink()),
                );
            }
            if let Some(error) = error {
                ui.add_space(6.0);
                ui.label(RichText::new(error).size(10.5).color(C::red()));
            }
            if draft.stopped && !streaming {
                ui.add_space(4.0);
                ui.label(
                    RichText::new("Stopped early — you can keep what is here.")
                        .size(10.5)
                        .color(theme::amber_text()),
                );
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if streaming {
                    if ghost(ui, "Stop").clicked() {
                        action = DraftAction::Stop;
                    }
                } else {
                    if error.is_none()
                        && !draft.text.trim().is_empty()
                        && primary(ui, "Accept").clicked()
                    {
                        action = DraftAction::Accept;
                    }
                    if ghost(ui, "Delete").clicked() {
                        action = DraftAction::Delete;
                    }
                    if ghost(ui, "Retry").clicked() {
                        action = DraftAction::Retry;
                    }
                }
            });
        });
    if follow && (streaming || reveal) {
        ui.scroll_to_rect(frame.response.rect, Some(Align::BOTTOM));
    }
    action
}

pub(crate) fn caps(text: &str, color: Color32) -> RichText {
    RichText::new(text.to_uppercase())
        .size(9.5)
        .strong()
        .color(color)
}

/// The same breathing room between two settings sections everywhere.
pub(crate) fn section_gap(ui: &mut Ui) {
    ui.add_space(14.0);
    ui.separator();
    ui.add_space(8.0);
}

/// Decide the lamp from the two answers that came back. A model named by the
/// endpoint is what turns it green; a merely reachable server that stays quiet
/// about its models is not enough.
pub(crate) fn judge_probe(
    test: (bool, String),
    listed: &[String],
    models_error: Option<&str>,
    model: &str,
    context: usize,
) -> Probe {
    match test {
        (false, error) => Probe::Offline(error),
        (true, note) => {
            let wanted = model.trim();
            let named = if listed.iter().any(|name| name == wanted) {
                wanted.to_string()
            } else {
                listed.first().cloned().unwrap_or_default()
            };
            if named.is_empty() || models_error.is_some() {
                Probe::Offline(models_error.map(str::to_string).unwrap_or_else(|| {
                    "The endpoint answered, but named no model. Check the model name in Settings."
                        .to_string()
                }))
            } else {
                Probe::Online {
                    model: named,
                    context: (context > 0).then_some(context),
                    note,
                }
            }
        }
    }
}

/// The endpoint lamp, shaped like the "Saved" dot: one dot and one word, with
/// the whole story on hover.
pub(crate) fn probe_chip(ui: &mut Ui, probe: &Probe, base: &str, demo: bool) -> Response {
    let galley = ui.painter().layout_no_wrap(
        probe.label().to_string(),
        FontId::proportional(10.5),
        C::muted(),
    );
    let dot = 7.0;
    let gap = 5.0;
    let height = galley.size().y.max(16.0);
    let (rect, response) = ui.allocate_exact_size(
        Vec2::new(dot + gap + galley.size().x, height),
        Sense::click(),
    );
    let center_y = rect.center().y;
    ui.painter().circle_filled(
        Pos2::new(rect.left() + dot / 2.0, center_y),
        3.0,
        probe.color(),
    );
    ui.painter().galley(
        Pos2::new(rect.left() + dot + gap, center_y - galley.size().y / 2.0),
        galley,
        C::muted(),
    );
    response
        .on_hover_text(probe.hint(base, demo))
        .on_hover_cursor(CursorIcon::PointingHand)
}

pub(crate) fn top_action(ui: &mut Ui, label: &str, active: bool) -> Response {
    ui.add(
        Button::new(RichText::new(label).size(11.5).color(if active {
            C::accent_deep()
        } else {
            C::ink_soft()
        }))
        .fill(if active {
            C::accent_soft()
        } else {
            Color32::TRANSPARENT
        })
        .stroke(if active {
            Stroke::new(1.0_f32, C::accent_soft())
        } else {
            Stroke::new(1.0_f32, C::line())
        })
        .corner_radius(theme::radius(8))
        .min_size(Vec2::new(0.0, 28.0)),
    )
}

pub(crate) fn sidebar_action(ui: &mut Ui, label: &str) -> Response {
    ui.add(
        Button::new(RichText::new(label).size(11.5).color(C::sidebar_muted()))
            .frame(false)
            .fill(Color32::TRANSPARENT)
            .stroke(Stroke::NONE),
    )
}

pub(crate) fn ghost(ui: &mut Ui, label: &str) -> Response {
    ui.add(
        Button::new(RichText::new(label).size(10.5).color(C::muted()))
            .frame(false)
            .fill(Color32::TRANSPARENT)
            .stroke(Stroke::NONE),
    )
}

pub(crate) fn menu_item(ui: &mut Ui, label: &str, danger: bool) -> Response {
    let width = ui.available_width().max(140.0);
    let response = ui.add_sized(
        [width, 26.0],
        Button::new(RichText::new(label).size(11.5).color(if danger {
            C::red()
        } else {
            C::ink()
        }))
        .frame(false)
        .fill(Color32::TRANSPARENT)
        .stroke(Stroke::NONE)
        .corner_radius(theme::radius(6)),
    );
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

pub(crate) fn primary(ui: &mut Ui, label: &str) -> Response {
    // A button inherits its text alignment from the surrounding layout. In a
    // right-to-left header that means bottom-right, which left the label low
    // in the button. `add_sized` wraps the button in a centered layout, so the
    // text is centered vertically and horizontally; the width is measured so
    // the button still hugs its label.
    let font = FontId::proportional(12.0);
    let text_width = ui.fonts(|fonts| {
        fonts
            .layout_no_wrap(label.to_owned(), font, Color32::WHITE)
            .size()
            .x
    });
    let width = text_width + 2.0 * ui.spacing().button_padding.x;
    let button = Button::new(
        RichText::new(label)
            .size(12.0)
            .strong()
            .color(Color32::WHITE),
    )
    .fill(C::accent())
    .stroke(Stroke::NONE)
    .corner_radius(theme::radius(8))
    .min_size(Vec2::new(width, 32.0));
    ui.add_sized([width, 32.0], button)
}

pub(crate) fn pill(ui: &mut Ui, text: &str, fg: Color32, bg: Color32) -> Response {
    Frame::NONE
        .fill(bg)
        .corner_radius(theme::radius(6))
        .inner_margin(Margin::symmetric(6, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(8.5).strong().color(fg));
        })
        .response
}

/// A uniform cover thumbnail, or the title's first letter when there is no
/// cover. The height follows the stored book ratio, so nothing is cropped.
pub(crate) fn cover_thumb(
    ui: &mut Ui,
    cover: Option<&egui::TextureHandle>,
    title: &str,
    width: f32,
) {
    let size = Vec2::new(
        width,
        width * crate::model::COVER_HEIGHT as f32 / crate::model::COVER_WIDTH as f32,
    );
    if let Some(texture) = cover {
        ui.add(
            egui::Image::from_texture(texture)
                .fit_to_exact_size(size)
                .corner_radius(theme::radius(6)),
        );
    } else {
        Frame::NONE
            .fill(C::soft())
            .corner_radius(theme::radius(6))
            .show(ui, |ui| {
                ui.allocate_ui_with_layout(
                    size,
                    Layout::centered_and_justified(egui::Direction::LeftToRight),
                    |ui| {
                        let initial = title
                            .trim()
                            .split_whitespace()
                            .find(|word| {
                                !matches!(word.to_lowercase().as_str(), "the" | "a" | "an")
                            })
                            .and_then(|word| word.chars().next())
                            .or_else(|| title.trim().chars().next())
                            .unwrap_or('?')
                            .to_uppercase()
                            .to_string();
                        ui.label(
                            RichText::new(initial)
                                .font(serif_id(23.0))
                                .color(C::muted()),
                        );
                    },
                );
            });
    }
}

pub(crate) fn stat(ui: &mut Ui, value: usize, label: &str) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.label(
            RichText::new(format!("{value}"))
                .font(serif_id(19.0))
                .color(C::ink()),
        );
        ui.label(RichText::new(label).size(8.5).color(C::muted()));
    });
    ui.add_space(8.0);
}

pub(crate) fn filter_chip(ui: &mut Ui, label: &str, active: bool) -> Response {
    ui.add(
        Button::new(RichText::new(label).size(10.0).color(if active {
            Color32::WHITE
        } else {
            C::ink_soft()
        }))
        .fill(if active { C::accent() } else { C::card() })
        .stroke(if active {
            Stroke::NONE
        } else {
            Stroke::new(1.0_f32, C::line())
        })
        .corner_radius(theme::radius(6))
        .min_size(Vec2::new(0.0, 24.0)),
    )
}

pub(crate) fn field_label(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).size(9.5).strong().color(C::muted()));
    ui.add_space(1.0);
}

pub(crate) fn chapter_row(
    ui: &mut Ui,
    index: usize,
    title: &str,
    words: usize,
    state: &'static str,
    selected: bool,
) -> Response {
    let response = Frame::NONE
        .fill(if selected {
            C::sidebar_card()
        } else {
            Color32::TRANSPARENT
        })
        .corner_radius(theme::radius(9))
        .inner_margin(Margin::symmetric(8, 5))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (badge, _) = ui.allocate_exact_size(Vec2::splat(21.0), Sense::hover());
                ui.painter().circle_filled(
                    badge.center(),
                    10.0,
                    if selected {
                        C::accent()
                    } else {
                        C::sidebar_hover()
                    },
                );
                ui.painter().text(
                    badge.center(),
                    Align2::CENTER_CENTER,
                    format!("{}", index + 1),
                    FontId::proportional(9.5),
                    if selected {
                        Color32::WHITE
                    } else {
                        C::sidebar_muted()
                    },
                );
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.label(RichText::new(title).size(12.5).color(C::sidebar_text()));
                    ui.label(
                        RichText::new(format!("{words} words"))
                            .size(8.5)
                            .color(C::sidebar_muted()),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let color = if !state.starts_with("summary") && state != "not summarized" {
                        C::green()
                    } else if state == "not summarized" {
                        C::sidebar_muted()
                    } else if state.contains("needs") {
                        C::amber()
                    } else {
                        C::green()
                    };
                    let (dot, _) = ui.allocate_exact_size(Vec2::splat(7.0), Sense::hover());
                    ui.painter().circle_filled(dot.center(), 3.2, color);
                });
            });
        })
        .response
        .interact(Sense::click());
    response.on_hover_text(state)
}

/// A 3:2 preview. The editor keeps the full text, including paragraph breaks.
pub(crate) fn lore_card(
    ui: &mut Ui,
    entry: &LoreEntry,
    matched: Option<&str>,
    focused: bool,
) -> Response {
    let height = ui.available_width() * 2.0 / 3.0;
    Frame::NONE
        .fill(if focused { C::accent_soft() } else { C::card() })
        .stroke(Stroke::new(
            1.0_f32,
            if focused { C::accent() } else { C::line() },
        ))
        .corner_radius(theme::radius(11))
        .inner_margin(Margin::symmetric(15, 13))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.set_height(height - 28.0);
            ui.style_mut().interaction.selectable_labels = false;
            ui.spacing_mut().item_spacing.y = 7.0;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                pill(ui, &truncate(&entry.category, 12), C::accent_deep(), C::accent_soft());
                if entry.invented {
                    pill(ui, "invented", theme::amber_text(), C::amber_soft()).on_hover_text(
                        "Proposed by the assistant at your request; not taken from a chapter",
                    );
                }
                if entry.pinned {
                    pill(ui, "pinned", C::green(), C::green_soft());
                }
                if let Some(term) = matched {
                    pill(ui, "in chapter", C::green(), C::green_soft())
                        .on_hover_text(format!("“{term}” appears in this chapter"));
                }
            });
            let mut title = egui::text::LayoutJob::simple(
                entry.name.trim().to_owned(), serif_id(18.0), C::ink(), ui.available_width(),
            );
            title.wrap.max_rows = 2;
            // egui columns justify wrapped labels, stretching short title lines.
            ui.label(ui.fonts(|fonts| fonts.layout_job(title)));
            let details = [("Also", &entry.aliases), ("Triggers", &entry.triggers)];
            let footer = details.iter().filter(|(_, s)| !s.trim().is_empty()).count() as f32 * 18.0;
            let mut preview = egui::text::LayoutJob::simple(
                entry.description.split_whitespace().collect::<Vec<_>>().join(" "),
                FontId::proportional(13.0),
                C::ink_soft(),
                ui.available_width(),
            );
            preview.sections[0].format.line_height = Some(18.0);
            preview.wrap.max_rows = ((ui.available_height() - footer - 6.0) / 18.0).max(1.0) as usize;
            let preview = ui.fonts(|fonts| fonts.layout_job(preview));
            ui.add(Label::new(preview).show_tooltip_when_elided(false));
            if footer > 0.0 {
                ui.add_space((ui.available_height() - footer).max(0.0));
                ui.spacing_mut().item_spacing.y = 3.0;
                for (label, text) in details {
                    if !text.trim().is_empty() {
                        let text = format!("{label}: {}", text.trim());
                        ui.add(Label::new(RichText::new(text).size(11.0).color(C::muted())).truncate());
                    }
                }
            }
        })
        .response
        // A bare Frame senses hovering only, and egui reports a right-click just
        // for widgets that sense clicks. Without this the menu could never open.
        .interact(Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand)
}

pub(crate) fn avatar(ui: &mut Ui, letter: &str, user: bool) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
    ui.painter().circle_filled(
        rect.center(),
        9.0,
        if user { C::accent() } else { C::green_deep() },
    );
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        letter,
        FontId::proportional(8.5),
        Color32::WHITE,
    );
}

/// The small bin on the newest chat entry. Drawn rather than typed, so it looks
/// the same in every look and does not depend on a glyph font.
pub(crate) fn trash_button(ui: &mut Ui) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::click());
    if !ui.is_rect_visible(rect) {
        return response;
    }
    let painter = ui.painter();
    if response.hovered() {
        painter.rect_filled(rect, theme::radius(5), C::soft());
    }
    let color = if response.hovered() {
        C::accent()
    } else {
        C::muted()
    };
    let stroke = Stroke::new(1.0_f32, color);
    let body = rect.shrink(3.0);
    let lid = body.top() + 2.0;
    let floor = body.bottom();
    painter.line_segment(
        [egui::pos2(body.left(), lid), egui::pos2(body.right(), lid)],
        stroke,
    );
    let middle = body.center().x;
    painter.line_segment(
        [
            egui::pos2(middle - 2.0, lid - 2.0),
            egui::pos2(middle + 2.0, lid - 2.0),
        ],
        stroke,
    );
    painter.line_segment(
        [
            egui::pos2(body.left() + 0.5, lid + 1.0),
            egui::pos2(body.left() + 1.5, floor),
        ],
        stroke,
    );
    painter.line_segment(
        [
            egui::pos2(body.right() - 0.5, lid + 1.0),
            egui::pos2(body.right() - 1.5, floor),
        ],
        stroke,
    );
    painter.line_segment(
        [
            egui::pos2(body.left() + 1.5, floor),
            egui::pos2(body.right() - 1.5, floor),
        ],
        stroke,
    );
    for offset in [-1.5_f32, 1.5] {
        painter.line_segment(
            [
                egui::pos2(middle + offset, lid + 2.5),
                egui::pos2(middle + offset, floor - 1.5),
            ],
            stroke,
        );
    }
    if response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    response
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum AssistantChoice {
    Accept,
    Deny,
    Retry,
}

/// The assistant's proposal inside the chat: what it wants to do, a preview,
/// and the three answers. Nothing is applied here; the caller decides.
pub(crate) fn assistant_proposal_card(
    ui: &mut Ui,
    proposal: &AssistantProposal,
    chapter_title: &str,
) -> Option<AssistantChoice> {
    let mut choice = None;
    Frame::NONE
        .fill(C::accent_soft())
        .stroke(Stroke::new(1.0_f32, C::accent()))
        .corner_radius(theme::radius(11))
        .inner_margin(Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                avatar(ui, "F", false);
                ui.label(caps("ASSISTANT PROPOSAL", C::accent_deep()));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    pill(ui, "waits for you", C::accent_deep(), C::card());
                });
            });
            ui.add_space(3.0);
            match &proposal.action {
                ai::AssistantAction::Summary => {
                    ui.label(
                        RichText::new(format!("Write a new summary of “{chapter_title}”?"))
                            .font(serif_id(14.0))
                            .color(C::ink()),
                    );
                    ui.label(
                        RichText::new(
                            "The current summary is replaced when the run finishes. You can stop it in the AI panel.",
                        )
                        .size(9.5)
                        .color(C::muted()),
                    );
                }
                ai::AssistantAction::Lore(suggestion) => {
                    let updating = suggestion.target.is_some();
                    let name = if updating {
                        suggestion.target_name.clone()
                    } else {
                        suggestion.name.clone()
                    };
                    let head = if updating {
                        format!("Add these facts to “{name}”?")
                    } else {
                        format!("Create a lore entry “{name}”?")
                    };
                    ui.label(
                        RichText::new(head)
                            .font(serif_id(14.0))
                            .color(C::ink()),
                    );
                    ui.horizontal_wrapped(|ui| {
                        pill(ui, &suggestion.category, C::ink_soft(), C::card());
                        if !suggestion.aliases.trim().is_empty() {
                            ui.label(
                                RichText::new(format!("also: {}", suggestion.aliases.trim()))
                                    .size(9.0)
                                    .color(C::muted()),
                            );
                        }
                    });
                    if !suggestion.missing.trim().is_empty()
                        && !suggestion.missing.trim().eq_ignore_ascii_case("none")
                    {
                        ui.label(
                            RichText::new(format!(
                                "Not in this chapter: {}",
                                suggestion.missing.trim()
                            ))
                            .size(9.5)
                            .color(theme::amber_text()),
                        );
                    }
                    ui.add_space(3.0);
                    Frame::NONE
                        .fill(C::card())
                        .stroke(Stroke::new(1.0_f32, C::line()))
                        .corner_radius(theme::radius(9))
                        .inner_margin(Margin::symmetric(10, 8))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.add(
                                Label::new(
                                    RichText::new(suggestion.text.trim())
                                        .font(serif_id(13.0))
                                        .color(C::ink_soft())
                                        .line_height(Some(18.0)),
                                )
                                .wrap(),
                            );
                        });
                }
                ai::AssistantAction::Invent(suggestion) => {
                    let name = if suggestion.name.trim().is_empty() {
                        suggestion.target_name.trim()
                    } else {
                        suggestion.name.trim()
                    };
                    let what = match suggestion.category.to_ascii_lowercase().as_str() {
                        "place" => "place",
                        "faction" => "faction",
                        "item" => "item",
                        "lore" => "lore entry",
                        _ => "character",
                    };
                    ui.label(
                        RichText::new(format!("Create an invented {what} “{name}”?"))
                            .font(serif_id(14.0))
                            .color(C::ink()),
                    );
                    ui.horizontal_wrapped(|ui| {
                        pill(ui, &suggestion.category, C::ink_soft(), C::card());
                        pill(ui, "invented", theme::amber_text(), C::amber_soft());
                        if !suggestion.aliases.trim().is_empty() {
                            ui.label(
                                RichText::new(format!("also: {}", suggestion.aliases.trim()))
                                    .size(9.0)
                                    .color(C::muted()),
                            );
                        }
                    });
                    ui.label(
                        RichText::new(
                            "Invented at your request — not taken from the chapter. Accept adds it to the story memory.",
                        )
                        .size(9.5)
                        .color(C::muted()),
                    );
                    if !suggestion.missing.trim().is_empty()
                        && !suggestion.missing.trim().eq_ignore_ascii_case("none")
                    {
                        ui.label(
                            RichText::new(format!(
                                "Could not include: {}",
                                suggestion.missing.trim()
                            ))
                            .size(9.5)
                            .color(theme::amber_text()),
                        );
                    }
                    ui.add_space(3.0);
                    Frame::NONE
                        .fill(C::card())
                        .stroke(Stroke::new(1.0_f32, C::line()))
                        .corner_radius(theme::radius(9))
                        .inner_margin(Margin::symmetric(10, 8))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.add(
                                Label::new(
                                    RichText::new(suggestion.text.trim())
                                        .font(serif_id(13.0))
                                        .color(C::ink_soft())
                                        .line_height(Some(18.0)),
                                )
                                .wrap(),
                            );
                        });
                }
            }
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                if primary(ui, "Accept").clicked() {
                    choice = Some(AssistantChoice::Accept);
                }
                if ghost(ui, "Deny").clicked() {
                    choice = Some(AssistantChoice::Deny);
                }
                if ghost(ui, "Retry").clicked() {
                    choice = Some(AssistantChoice::Retry);
                }
            });
            ui.label(
                RichText::new("Nothing changes until you accept.")
                    .size(9.0)
                    .italics()
                    .color(C::muted()),
            );
        });
    choice
}

pub(crate) fn intro_bubble(ui: &mut Ui) {
    Frame::NONE
        .fill(C::green_soft())
        .corner_radius(theme::radius(11))
        .inner_margin(Margin::symmetric(11, 9))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                avatar(ui, "F", false);
                ui.label(RichText::new("FENSTEAD").size(8.5).strong().color(C::green()));
            });
            ui.add_space(1.0);
            ui.add(
                Label::new(
                    RichText::new(
                        "I can see this story's premise, its lorebook, the recap and the summaries, and this chapter. Ask what could happen next — or ask me to refresh the chapter summary or pull what the chapter says about a character, place or thing into the lorebook. I prepare it; you decide. I will also tell you honestly when something does not work.",
                    )
                    .font(serif_id(13.5))
                    .color(C::ink_soft())
                    .line_height(Some(19.0)),
                )
                .wrap(),
            );
        });
}

pub(crate) fn plural(count: usize, singular: &'static str, plural: &'static str) -> String {
    format!("{count} {}", if count == 1 { singular } else { plural })
}
