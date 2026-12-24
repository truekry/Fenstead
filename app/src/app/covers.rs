//! Book covers in the title menu and the story editor.

use super::*;

impl FolioApp {
    /// The cover thumbnail for `file`, loaded once and kept in memory. `None`
    /// is cached too, so a missing file is not re-read every frame.
    pub(crate) fn cover_texture(
        &mut self,
        ctx: &egui::Context,
        file: &str,
    ) -> Option<egui::TextureHandle> {
        if file.trim().is_empty() {
            return None;
        }
        if let Some(cached) = self.cover_textures.get(file) {
            return cached.clone();
        }
        let loaded = self.load_cover_texture(ctx, file);
        self.cover_textures.insert(file.to_string(), loaded.clone());
        loaded
    }

    fn load_cover_texture(&self, ctx: &egui::Context, file: &str) -> Option<egui::TextureHandle> {
        let dir = self.cover_dir.as_deref()?;
        let bytes = crate::model::ensure_cover_thumb(dir, file)?;
        let image = image::load_from_memory(&bytes).ok()?;
        let preview = image.to_rgba8();
        let size = [preview.width() as usize, preview.height() as usize];
        let pixels = egui::ColorImage::from_rgba_unmultiplied(size, preview.as_raw());
        Some(ctx.load_texture(
            format!("cover:{file}"),
            pixels,
            egui::TextureOptions::LINEAR,
        ))
    }

    /// Open the system file dialog, normalise the chosen image and store it
    /// next to the story. The cover is applied at once, not with Save.
    pub(crate) fn choose_cover_for(&mut self, story_id: String) {
        let Some(story) = self.library.story(&story_id) else {
            return;
        };
        let key = story.key.clone();
        let old_file = story.cover.clone();
        let Some(dir) = self.store.as_ref().map(|store| store.dir().to_path_buf()) else {
            self.notify("The library is not open yet.", true);
            return;
        };
        let Some(source) = crate::folder::pick_image("Choose a cover image", Some(&dir)) else {
            return;
        };
        match crate::model::import_cover(&source, &dir, &key) {
            Ok(file) => {
                if let Some(story) = self.library.story_mut(&story_id) {
                    story.cover = file.clone();
                }
                if old_file != file {
                    self.cover_textures.remove(&old_file);
                }
                self.cover_textures.remove(&file);
                self.mark_dirty();
                self.notify("Cover saved.", false);
            }
            Err(error) => self.notify(error, true),
        }
    }

    /// Remove the cover file and clear the field on the story.
    pub(crate) fn remove_cover_for(&mut self, story_id: String) {
        let Some(file) = self
            .library
            .story(&story_id)
            .map(|story| story.cover.clone())
        else {
            return;
        };
        if file.is_empty() {
            return;
        }
        if let Some(dir) = self.store.as_ref().map(|store| store.dir().to_path_buf()) {
            if let Err(error) = crate::model::remove_cover(&dir, &file) {
                self.notify(error, true);
                return;
            }
        }
        if let Some(story) = self.library.story_mut(&story_id) {
            story.cover.clear();
        }
        self.cover_textures.remove(&file);
        self.mark_dirty();
        self.notify("Cover removed.", false);
    }

    /// The stored JPEG bytes for an export, if the story has a usable cover.
    pub(crate) fn cover_bytes_for(&self, story: &crate::model::Story) -> Option<Vec<u8>> {
        let dir = self.cover_dir.as_deref()?;
        crate::model::read_cover(dir, &story.cover)
    }
}
