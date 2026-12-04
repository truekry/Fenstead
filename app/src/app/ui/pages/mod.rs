//! Full-page views under the workspace tabs.

use super::*;

mod export;
mod lorebook;
mod settings;
mod title;

impl FolioApp {
    /// Draw the page selected in `self.page`. The Write page is different: it
    /// keeps the chapter rail and the optional assistant panel, so it is drawn
    /// in `update` and never reaches this function.
    pub(crate) fn ui_page(&mut self, ctx: &egui::Context) {
        match self.page {
            Page::Title => self.ui_title_page(ctx),
            Page::NewStory => self.ui_new_story_page(ctx),
            Page::StoryDetails => self.ui_story_details_page(ctx),
            Page::Write => self.ui_center(ctx),
            Page::Lorebook => self.ui_lorebook_page(ctx),
            Page::Settings => self.ui_settings_page(ctx),
            Page::Export => self.ui_export_page(ctx),
        }
    }
}
