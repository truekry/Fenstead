//! Book covers: normalising an imported image and finding it next to the book.
//!
//! Every cover gets the same portrait ratio, so the title menu, the PDF and the
//! EPUB all show the same frame. An imported image is stretched to that ratio,
//! never cropped, and keeps its own resolution within the 512..1476 by
//! 512..2244 box. The bytes live next to `<key>.json`, in
//! `stories/<key>.cover.jpg`.

use super::*;
use image::metadata::Orientation;
use image::{DynamicImage, ImageDecoder, ImageReader};

/// The largest cover the brief allows.
pub const COVER_WIDTH: u32 = 1476;
pub const COVER_HEIGHT: u32 = 2244;

/// A source smaller than this on either side is refused instead of upscaled.
pub const COVER_MIN: u32 = 512;

/// The width/height ratio every cover gets.
pub fn cover_ratio() -> f32 {
    COVER_WIDTH as f32 / COVER_HEIGHT as f32
}

/// The stored size for a source of `width` by `height`: the longer side keeps
/// the source's resolution, the other side follows the book ratio, and the
/// result is clamped to 512..1476 by 512..2244.
pub fn cover_size(width: u32, height: u32) -> (u32, u32) {
    let ratio = cover_ratio();
    let w = if width >= height {
        width as f32
    } else {
        height as f32 * ratio
    };
    let scale = (COVER_MIN as f32 / w).max(1.0).min(COVER_WIDTH as f32 / w);
    let w = (w * scale)
        .round()
        .clamp(COVER_MIN as f32, COVER_WIDTH as f32) as u32;
    let h = (w as f32 / ratio)
        .round()
        .clamp(COVER_MIN as f32, COVER_HEIGHT as f32) as u32;
    (w, h)
}

/// Read only the JPEG header to get its dimensions, for the PDF image object.
pub fn jpeg_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .ok()?
        .into_dimensions()
        .ok()
}

/// The file name a story's cover gets, next to its JSON file. Anything that
/// could act as a path separator is folded to `_`, so a hand-edited key cannot
/// write outside `stories/`.
pub fn cover_file_name(key: &str) -> String {
    let base: String = key
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
                ch
            } else {
                '_'
            }
        })
        .collect();
    format!("{base}.cover.jpg")
}

/// The cover's path inside the data folder. The stored value is a file name,
/// so a hand-edited `library.json` cannot point outside `stories/`.
pub fn cover_path(data_dir: &Path, file: &str) -> Option<PathBuf> {
    let name = Path::new(file.trim()).file_name()?.to_str()?;
    if name.trim().is_empty() || name == "." || name == ".." {
        return None;
    }
    Some(data_dir.join("stories").join(name))
}

/// Width and height of the small JPEG the title menu loads. Keeping a thumb
/// next to the cover stops startup from decoding every 1476 x 2244 original.
pub const COVER_THUMB_WIDTH: u32 = 160;
pub const COVER_THUMB_HEIGHT: u32 = 244;

/// The thumbnail's file name for a cover file.
pub fn cover_thumb_file_name(file: &str) -> Option<String> {
    let name = Path::new(file.trim()).file_name()?.to_str()?;
    if name.trim().is_empty() || name == "." || name == ".." {
        return None;
    }
    let stem = Path::new(name).file_stem()?.to_str()?;
    Some(format!("{stem}.thumb.jpg"))
}

pub fn cover_thumb_path(data_dir: &Path, file: &str) -> Option<PathBuf> {
    let name = cover_thumb_file_name(file)?;
    Some(data_dir.join("stories").join(name))
}

/// Read the 160 px thumbnail, creating and caching it from the full cover when
/// an older library has none yet.
pub fn ensure_cover_thumb(data_dir: &Path, file: &str) -> Option<Vec<u8>> {
    if file.trim().is_empty() {
        return None;
    }
    let thumb_path = cover_thumb_path(data_dir, file)?;
    if let Ok(bytes) = fs::read(&thumb_path) {
        if !bytes.is_empty() && image::load_from_memory(&bytes).is_ok() {
            return Some(bytes);
        }
    }
    let full_path = cover_path(data_dir, file)?;
    let full = fs::read(full_path).ok()?;
    let image = image::load_from_memory(&full).ok()?;
    let thumb = image.thumbnail(COVER_THUMB_WIDTH, COVER_THUMB_HEIGHT);
    let mut out = Vec::new();
    let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 85);
    encoder.encode_image(&thumb.to_rgb8()).ok()?;
    let _ = fs::write(&thumb_path, &out);
    Some(out)
}

/// Read the JPEG bytes for an export, if the cover exists and is usable.
pub fn read_cover(data_dir: &Path, file: &str) -> Option<Vec<u8>> {
    if file.trim().is_empty() {
        return None;
    }
    let path = cover_path(data_dir, file)?;
    let bytes = fs::read(path).ok().filter(|bytes| !bytes.is_empty())?;
    jpeg_dimensions(&bytes).map(|_| bytes)
}

/// Decode, stretch to the book ratio, and write the JPEG next to the story.
/// Returns the file name to store on the story.
pub fn import_cover(source: &Path, data_dir: &Path, key: &str) -> Result<String, String> {
    let image = read_image(source)?;
    if image.width() < COVER_MIN || image.height() < COVER_MIN {
        return Err(format!(
            "That image is too small. Choose one at least {COVER_MIN} px wide and high."
        ));
    }
    let (target_w, target_h) = cover_size(image.width(), image.height());
    let resized = image.resize_exact(target_w, target_h, image::imageops::FilterType::Lanczos3);
    let rgb = resized.to_rgb8();
    let mut jpeg = Vec::new();
    let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 90);
    encoder
        .encode_image(&rgb)
        .map_err(|error| format!("Could not prepare the cover: {error}"))?;

    let stories = data_dir.join("stories");
    fs::create_dir_all(&stories)
        .map_err(|error| format!("Could not create the stories folder: {error}"))?;
    let file = cover_file_name(key);
    let path = stories.join(&file);
    let tmp = stories.join(format!("{file}.tmp"));
    fs::write(&tmp, &jpeg).map_err(|error| format!("Could not write the cover: {error}"))?;
    if path.exists() {
        fs::remove_file(&path)
            .map_err(|error| format!("Could not replace the old cover: {error}"))?;
    }
    fs::rename(&tmp, &path).map_err(|error| {
        let _ = fs::remove_file(&tmp);
        format!("Could not store the cover: {error}")
    })?;
    if let Some(thumb_file) = cover_thumb_file_name(&file) {
        let thumb_path = stories.join(thumb_file);
        let thumb = resized.thumbnail(COVER_THUMB_WIDTH, COVER_THUMB_HEIGHT);
        let mut thumb_jpeg = Vec::new();
        let mut thumb_encoder =
            image::codecs::jpeg::JpegEncoder::new_with_quality(&mut thumb_jpeg, 85);
        let wrote = thumb_encoder.encode_image(&thumb.to_rgb8()).is_ok()
            && fs::write(&thumb_path, &thumb_jpeg).is_ok();
        if !wrote {
            // A stale thumbnail would otherwise outlive the new cover.
            let _ = fs::remove_file(&thumb_path);
        }
    }
    Ok(file)
}

/// Remove a cover file; a missing file is already the wanted state.
pub fn remove_cover(data_dir: &Path, file: &str) -> Result<(), String> {
    if let Some(thumb) = cover_thumb_path(data_dir, file) {
        let _ = fs::remove_file(&thumb);
    }
    let Some(path) = cover_path(data_dir, file) else {
        return Ok(());
    };
    match fs::remove_file(&path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("Could not remove the cover: {error}")),
    }
}

fn read_image(source: &Path) -> Result<DynamicImage, String> {
    let reader = ImageReader::open(source)
        .map_err(|error| format!("Could not open that image: {error}"))?
        .with_guessed_format()
        .map_err(|error| format!("Could not read that image: {error}"))?;
    let mut decoder = reader
        .into_decoder()
        .map_err(|error| format!("Could not read that image: {error}"))?;
    let orientation = decoder.orientation().unwrap_or(Orientation::NoTransforms);
    let mut image = DynamicImage::from_decoder(decoder)
        .map_err(|error| format!("Could not read that image: {error}"))?;
    image.apply_orientation(orientation);
    Ok(image)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgb, RgbImage};

    fn temp_dir(tag: &str) -> PathBuf {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|time| time.as_nanos())
            .unwrap_or(0);
        std::env::temp_dir().join(format!(
            "fenstead-cover-{tag}-{}-{stamp}",
            std::process::id()
        ))
    }

    #[test]
    fn an_imported_cover_is_stretched_to_the_book_ratio() {
        let dir = temp_dir("import");
        std::fs::create_dir_all(&dir).expect("temp folder");
        let source = dir.join("source.png");
        let mut image = RgbImage::new(640, 640);
        for pixel in image.pixels_mut() {
            *pixel = Rgb([120, 60, 30]);
        }
        image.save(&source).expect("source image");

        let file = import_cover(&source, &dir, "TEST").expect("import");
        assert_eq!(file, "TEST.cover.jpg");
        let stored = cover_path(&dir, &file).expect("cover path");
        let loaded = image::open(&stored).expect("stored cover");
        assert_eq!((loaded.width(), loaded.height()), cover_size(640, 640));

        let thumb_path = cover_thumb_path(&dir, &file).expect("thumb path");
        let thumb = image::open(&thumb_path).expect("stored thumb");
        assert_eq!(thumb.width(), COVER_THUMB_WIDTH);
        assert!(thumb.height().abs_diff(COVER_THUMB_HEIGHT) <= 1);

        // A library from before the thumb cache gets one on the next read.
        std::fs::remove_file(&thumb_path).expect("remove thumb");
        assert!(ensure_cover_thumb(&dir, &file).is_some());
        assert!(thumb_path.is_file());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn cover_size_keeps_resolution_and_clamps_to_the_box() {
        // Below the floor: grow to 512 wide and keep the ratio.
        assert_eq!(cover_size(512, 600), (512, 778));
        // Inside the box: keep the longer side's resolution.
        assert_eq!(cover_size(658, 1000), (658, 1000));
        assert_eq!(cover_size(800, 1000), (658, 1000));
        assert_eq!(cover_size(1000, 1000), (1000, 1520));
        assert_eq!(cover_size(600, 512), (600, 912));
        // Above the box: shrink to the largest allowed frame.
        assert_eq!(cover_size(3000, 4000), (1476, 2244));
        assert_eq!(cover_size(2000, 1000), (1476, 2244));
    }

    #[test]
    fn a_source_below_the_floor_is_refused() {
        let dir = temp_dir("small");
        std::fs::create_dir_all(&dir).expect("temp folder");
        let source = dir.join("small.png");
        RgbImage::new(300, 600).save(&source).expect("source image");
        let error = import_cover(&source, &dir, "SMALL").expect_err("too small");
        assert!(error.contains("512"), "{error}");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_broken_cover_is_not_used_for_export_or_thumbnails() {
        let dir = temp_dir("broken");
        let stories = dir.join("stories");
        std::fs::create_dir_all(&stories).expect("stories folder");
        std::fs::write(stories.join("BAD.cover.jpg"), b"not a jpeg").expect("broken cover");
        assert!(read_cover(&dir, "BAD.cover.jpg").is_none());
        assert!(ensure_cover_thumb(&dir, "BAD.cover.jpg").is_none());

        let source = dir.join("source.png");
        RgbImage::new(640, 640).save(&source).expect("source image");
        let file = import_cover(&source, &dir, "BAD").expect("import replaces it");
        assert!(read_cover(&dir, &file).is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_corrupt_thumbnail_is_rebuilt_from_the_cover() {
        let dir = temp_dir("corrupt-thumb");
        std::fs::create_dir_all(&dir).expect("temp folder");
        let source = dir.join("source.png");
        let mut image = RgbImage::new(640, 640);
        for pixel in image.pixels_mut() {
            *pixel = Rgb([20, 90, 160]);
        }
        image.save(&source).expect("source image");
        let file = import_cover(&source, &dir, "TEST").expect("import");
        let thumb_path = cover_thumb_path(&dir, &file).expect("thumb path");
        std::fs::write(&thumb_path, b"corrupt thumbnail").expect("corrupt thumb");

        let bytes = ensure_cover_thumb(&dir, &file).expect("rebuilt thumb");
        assert!(image::load_from_memory(&bytes).is_ok());
        assert_ne!(
            std::fs::read(&thumb_path).unwrap(),
            b"corrupt thumbnail".to_vec()
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn removing_a_cover_also_removes_its_thumbnail() {
        let dir = temp_dir("remove");
        std::fs::create_dir_all(&dir).expect("temp folder");
        let source = dir.join("source.png");
        RgbImage::new(640, 640).save(&source).expect("source image");
        let file = import_cover(&source, &dir, "TEST").expect("import");
        let cover = cover_path(&dir, &file).expect("cover path");
        let thumb = cover_thumb_path(&dir, &file).expect("thumb path");
        assert!(cover.is_file() && thumb.is_file());

        remove_cover(&dir, &file).expect("remove cover");
        assert!(!cover.exists() && !thumb.exists());
        remove_cover(&dir, &file).expect("missing cover is already gone");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_stored_cover_name_cannot_leave_the_stories_folder() {
        let dir = temp_dir("paths");
        assert_eq!(
            cover_path(&dir, "../escape.jpg"),
            Some(dir.join("stories").join("escape.jpg"))
        );
        assert_eq!(
            cover_thumb_path(&dir, "../escape.jpg"),
            Some(dir.join("stories").join("escape.thumb.jpg"))
        );
        assert!(cover_path(&dir, "   ").is_none());
        assert!(cover_path(&dir, "..").is_none());
        assert!(cover_thumb_path(&dir, "   ").is_none());
    }
}
