#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ai;
mod app;
mod crash;
mod folder;
mod fonts;
mod model;
mod pdf;
mod theme;

use eframe::egui;
use std::path::PathBuf;

fn main() -> eframe::Result<()> {
    let args = parse_args();
    if args.help {
        println!("Fenstead — a story studio with an AI writing partner");
        println!();
        println!("Usage: fenstead [--screenshot <file.png>] [--shots <folder>]");
        println!("  --screenshot  draw the window for a moment, save a PNG, then exit");
        println!("  --shots       run FENSTEAD_STEPS one by one and save each into <folder>");
        println!();
        println!("Look: White, Paper or Corpo, chosen in Settings.");
        println!("For screenshots one can be forced:");
        println!("  FENSTEAD_THEME=white   FENSTEAD_THEME=paper   FENSTEAD_THEME=corpo");
        println!("  FENSTEAD_VIEW=trash    one debug view (debug builds only):");
        println!("    title, write, lorebook (alias lore), export, trash, settings,");
        println!("    settings-connection, settings-model, settings-prompts, settings-data");
        println!("  FENSTEAD_STORY=2       select a story (1-based)");
        println!("  FENSTEAD_CHAPTER=3     select a chapter (1-based)");
        println!("  FENSTEAD_WINDOW=1040x680  the window size of a single screenshot");
        println!("The old FOLIO_* names (FOLIO_VIEW, FOLIO_STEPS, ...) still work as aliases.");
        println!();
        println!("A batch walks the views and sizes of FENSTEAD_STEPS, for example:");
        println!("  FENSTEAD_STEPS=\"title@1040x680,write@1040x680,export-epub@1440x900\" \\");
        println!("    fenstead --shots shots");
        return Ok(());
    }

    // A batch runs this same executable once per step. Each run gets its own
    // window and its own state, so one view cannot leak into the next.
    if let Some(dir) = args.shots {
        if !run_shots(&dir) {
            std::process::exit(1);
        }
        return Ok(());
    }
    let screenshot = args.screenshot;

    // One Fenstead per data folder. A second start asks the running window to
    // come forward and exits before any window of its own exists.
    let _instance = match screenshot {
        None => match model::start(&model::data_dir()) {
            model::Start::First(guard) => Some(guard),
            model::Start::Running => return Ok(()),
            model::Start::Unguarded(error) => {
                eprintln!("Fenstead could not lock its data folder: {error}");
                None
            }
        },
        // A screenshot run only reads; it must not steal the lock from an open
        // window, and must not be blocked by one either.
        Some(_) => None,
    };

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Fenstead — Story Studio")
        .with_inner_size([1440.0, 900.0])
        .with_min_inner_size([1040.0, 680.0]);
    if let Some(icon) = app_icon() {
        viewport = viewport.with_icon(icon);
    }

    if screenshot.is_some() {
        // Reproducible screenshots at the smallest window, without changing
        // what a normal run uses.
        if let Some(size) = debug_window_size() {
            viewport = viewport.with_inner_size(size);
        }
        // A check must never pull focus away from whatever the person is doing.
        viewport = viewport.with_active(false);
        #[cfg(target_os = "windows")]
        {
            viewport = viewport.with_window_level(egui::WindowLevel::AlwaysOnBottom);
        }
    }

    // A release window has no console: without this, a panic would just close
    // the app. The log lives next to the books and never contains settings.
    crash::install(&model::data_dir());

    let options = eframe::NativeOptions {
        viewport,
        vsync: true,
        centered: true,
        ..Default::default()
    };

    let shot = screenshot.clone();
    eframe::run_native(
        "Fenstead",
        options,
        Box::new(move |cc| Ok(Box::new(app::FolioApp::new(cc, shot.clone())))),
    )
}

/// The same logo the window draws top-left: an orange rounded square with a
/// white serif "F". `assets/icon.png` is rendered from this by
/// `tools/make_icon.py`; here it becomes the window and taskbar icon.
fn app_icon() -> Option<egui::IconData> {
    let bytes = include_bytes!("../assets/icon.png");
    let image = image::load_from_memory(bytes).ok()?.into_rgba8();
    let (width, height) = image.dimensions();
    Some(egui::IconData {
        rgba: image.into_raw(),
        width,
        height,
    })
}

/// New screenshot variables win; the old `FOLIO_*` names keep working.
fn env_alias(name: &str) -> Option<String> {
    std::env::var(format!("FENSTEAD_{name}"))
        .ok()
        .or_else(|| std::env::var(format!("FOLIO_{name}")).ok())
}

/// A size for screenshot checks: `FENSTEAD_WINDOW=1040x680`. Only read in
/// screenshot mode, so a normal run keeps the size the user chose.
fn debug_window_size() -> Option<[f32; 2]> {
    parse_window_size(&env_alias("WINDOW")?)
}

fn parse_window_size(value: &str) -> Option<[f32; 2]> {
    let (width, height) = value.split_once('x').or_else(|| value.split_once('X'))?;
    let width: f32 = width.trim().parse().ok()?;
    let height: f32 = height.trim().parse().ok()?;
    (width >= 320.0 && height >= 240.0 && width.is_finite() && height.is_finite())
        .then_some([width, height])
}

/// One entry of `FOLIO_STEPS`: a debug view and an optional window size.
#[derive(Debug, PartialEq)]
struct ShotStep {
    view: String,
    size: Option<[f32; 2]>,
}

/// `"main@1040x680, export-epub , settings@1600x900"`. An empty view is the
/// normal window; a size that does not parse is left out.
fn parse_shot_steps(text: &str) -> Vec<ShotStep> {
    text.split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(|item| match item.split_once('@') {
            Some((view, size)) => ShotStep {
                view: view.trim().to_string(),
                size: parse_window_size(size.trim()),
            },
            None => ShotStep {
                view: item.to_string(),
                size: None,
            },
        })
        .collect()
}

/// A name that says which view and size a shot shows, numbered in the order
/// the batch takes them.
fn shot_file_name(index: usize, step: &ShotStep) -> String {
    let mut view: String = step
        .view
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if view.is_empty() {
        view.push_str("main");
    }
    let [width, height] = step.size.unwrap_or([1440.0, 900.0]);
    format!(
        "{:02}-{view}-{}x{}.png",
        index + 1,
        width as i32,
        height as i32
    )
}

/// Runs this executable once per step. Each run gets its own window and its
/// own state, so the views cannot leak into each other.
fn run_shots(dir: &std::path::Path) -> bool {
    let steps = env_alias("STEPS")
        .map(|text| parse_shot_steps(&text))
        .unwrap_or_default();
    if steps.is_empty() {
        eprintln!("set FENSTEAD_STEPS, for example: main@1040x680,export-epub@1440x900");
        return false;
    }
    if let Err(error) = std::fs::create_dir_all(dir) {
        eprintln!("could not create {}: {error}", dir.display());
        return false;
    }
    let Ok(exe) = std::env::current_exe() else {
        eprintln!("could not find this executable");
        return false;
    };
    let mut ok = true;
    for (index, step) in steps.iter().enumerate() {
        let path = dir.join(shot_file_name(index, step));
        let mut command = std::process::Command::new(&exe);
        command.arg("--screenshot").arg(&path);
        command.env_remove("FENSTEAD_STEPS");
        command.env_remove("FOLIO_STEPS");
        if step.view.is_empty() {
            command.env_remove("FENSTEAD_VIEW");
            command.env_remove("FOLIO_VIEW");
        } else {
            command.env("FENSTEAD_VIEW", &step.view);
            command.env("FOLIO_VIEW", &step.view);
        }
        match step.size {
            Some([width, height]) => {
                let size = format!("{}x{}", width as i32, height as i32);
                command.env("FENSTEAD_WINDOW", &size);
                command.env("FOLIO_WINDOW", size);
            }
            None => {
                command.env_remove("FENSTEAD_WINDOW");
                command.env_remove("FOLIO_WINDOW");
            }
        }
        match command.status() {
            Ok(status) if status.success() && path.is_file() => println!("{}", path.display()),
            Ok(status) => {
                eprintln!("{} failed ({status})", path.display());
                ok = false;
            }
            Err(error) => {
                eprintln!("could not start a shot: {error}");
                ok = false;
            }
        }
    }
    ok
}

fn parse_args() -> Args {
    let mut args = Args::default();
    let mut rest = std::env::args().skip(1);
    while let Some(arg) = rest.next() {
        if arg == "--screenshot" {
            match rest.next() {
                Some(path) if !path.starts_with('-') => args.screenshot = Some(PathBuf::from(path)),
                _ => {
                    eprintln!("--screenshot needs a file path, e.g. --screenshot shots/now.png");
                    std::process::exit(2);
                }
            }
        } else if arg == "--shots" {
            match rest.next() {
                Some(path) if !path.starts_with('-') => args.shots = Some(PathBuf::from(path)),
                _ => {
                    eprintln!("--shots needs a folder, e.g. --shots review/shots");
                    std::process::exit(2);
                }
            }
        } else if let Some(path) = arg.strip_prefix("--screenshot=") {
            args.screenshot = Some(PathBuf::from(path));
        } else if let Some(path) = arg.strip_prefix("--shots=") {
            args.shots = Some(PathBuf::from(path));
        } else if arg == "--help" || arg == "-h" {
            args.help = true;
        }
    }
    args
}

#[derive(Default)]
struct Args {
    screenshot: Option<PathBuf>,
    shots: Option<PathBuf>,
    help: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_debug_window_size_is_parsed_without_accepting_tiny_windows() {
        assert_eq!(parse_window_size("1040x680"), Some([1040.0, 680.0]));
        assert_eq!(parse_window_size(" 1200 X 800 "), Some([1200.0, 800.0]));
        assert_eq!(parse_window_size("1040"), None);
        assert_eq!(parse_window_size("1040x"), None);
        assert_eq!(parse_window_size("100x100"), None);
    }

    #[test]
    fn a_shot_batch_reads_views_and_sizes() {
        let steps = parse_shot_steps(" main @ 1040x680 , export-epub@1440x900,trash ");
        assert_eq!(steps.len(), 3);
        assert_eq!(steps[0].view, "main");
        assert_eq!(steps[0].size, Some([1040.0, 680.0]));
        assert_eq!(steps[1].view, "export-epub");
        assert_eq!(steps[1].size, Some([1440.0, 900.0]));
        assert_eq!(steps[2].view, "trash");
        assert_eq!(steps[2].size, None);
        assert!(parse_shot_steps(" , ").is_empty());
    }

    #[test]
    fn a_shot_file_name_is_numbered_and_says_the_size() {
        let step = ShotStep {
            view: "summary".to_string(),
            size: Some([1600.0, 1000.0]),
        };
        assert_eq!(shot_file_name(0, &step), "01-summary-1600x1000.png");
        let normal = ShotStep {
            view: String::new(),
            size: None,
        };
        assert_eq!(shot_file_name(4, &normal), "05-main-1440x900.png");
    }

    #[test]
    fn the_window_icon_decodes_to_a_square_image() {
        let icon = app_icon().expect("assets/icon.png must decode");
        assert_eq!(icon.width, 256);
        assert_eq!(icon.height, 256);
        assert_eq!(icon.rgba.len(), 256 * 256 * 4);
        // The logo is an orange square with a white "F", not an empty canvas.
        assert!(icon.rgba.chunks(4).any(|pixel| pixel[..3] == [174, 82, 48]));
        assert!(icon
            .rgba
            .chunks(4)
            .any(|pixel| pixel[3] > 200 && pixel[0] > 240));
    }

    #[test]
    fn the_exe_icon_holds_every_size_windows_asks_for() {
        let bytes = include_bytes!("../assets/icon.ico");
        assert_eq!(&bytes[..4], &[0, 0, 1, 0], "an .ico header");
        let count = u16::from_le_bytes([bytes[4], bytes[5]]) as usize;
        let mut sizes = Vec::new();
        for index in 0..count {
            let width = bytes[6 + index * 16];
            sizes.push(if width == 0 { 256 } else { width as usize });
        }
        for wanted in [16, 32, 48, 256] {
            assert!(
                sizes.contains(&wanted),
                "the .ico needs a {wanted}px frame: {sizes:?}"
            );
        }
    }
}
