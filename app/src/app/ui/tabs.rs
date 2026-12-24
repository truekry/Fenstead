//! The workspace tab strip: four pages on the left, page actions on the right.

use super::*;

/// A page tab: quiet text, a hover wash and a short accent underline when it
/// is the page on screen.
fn tab_label(ui: &mut Ui, label: &str, title: &str, active: bool) -> Response {
    let text =
        RichText::new(label)
            .size(11.5)
            .strong()
            .color(if active { C::ink() } else { C::muted() });
    // Reserve the hover wash before the label is painted. Filling the rect
    // afterwards would cover the text, which is what made it vanish on hover.
    let background = ui.painter().add(egui::Shape::Noop);
    let response = ui.add(
        Button::new(text)
            .frame(false)
            .min_size(Vec2::new(0.0, 28.0)),
    );
    if active {
        let rect = egui::Rect::from_min_size(
            egui::pos2(response.rect.left(), response.rect.bottom() - 2.0),
            Vec2::new(response.rect.width(), 2.0),
        );
        ui.painter().rect_filled(rect, 0, C::accent());
    } else if response.hovered() {
        ui.painter().set(
            background,
            egui::Shape::rect_filled(response.rect, theme::radius(5), C::soft()),
        );
    }
    response.on_hover_text(title)
}

fn page_tab(ui: &mut Ui, page: Page, active: bool) -> Response {
    tab_label(ui, page.short(), page.title(), active)
}

impl FolioApp {
    pub(crate) fn ui_tabs(&mut self, ctx: &egui::Context) {
        if self.page == Page::Title
            || self.page == Page::NewStory
            || self.page == Page::StoryDetails
        {
            return;
        }

        let mut want_page: Option<Page> = None;
        let mut want_ai = false;
        let mut want_find = false;

        egui::TopBottomPanel::top("workspace-tabs")
            .exact_height(44.0)
            .frame(
                Frame::NONE
                    .fill(C::panel())
                    .inner_margin(Margin::symmetric(20, 0)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    if tab_label(ui, "Home", "Back to the story selection", false).clicked() {
                        want_page = Some(Page::Title);
                    }
                    for page in Page::TABS {
                        if page_tab(ui, page, self.showing_page(page)).clicked() {
                            want_page = Some(page);
                        }
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        if self.page == Page::Write {
                            // Added right-to-left: Find sits at the far right.
                            if top_action(ui, "Find", self.showing(Tab::Find)).clicked() {
                                want_find = true;
                            }
                            if top_action(ui, "Chat", self.showing(Tab::Ai)).clicked() {
                                want_ai = true;
                            }
                        } else if top_action(ui, "Back to writing", false).clicked() {
                            want_page = Some(Page::Write);
                        }
                    });
                });
            });

        if let Some(page) = want_page {
            if page == Page::Export && self.page != Page::Export {
                self.open_export();
            } else {
                self.open_page(page);
            }
        }
        if want_ai {
            self.toggle_tab(Tab::Ai);
        }
        if want_find {
            if self.showing(Tab::Find) {
                self.right_open = false;
            } else {
                self.open_find();
            }
        }
    }
}
