#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod collate;
mod i18n;
mod index;
mod link;
mod media;
mod nav;
mod prefs;
mod songs;
mod state;
mod tag_form;
mod theme;
mod thumbs;
mod view;

use std::path::{Path, PathBuf};

use cpui::{Bitmap, Options};
use cpui_desktop::{Acquired, SingleInstance};
use musiq_core::Dirs;

use crate::prefs::Prefs;

fn main() -> Result<(), cpui::Error> {
    // Before anything else: a second launch exits without touching any file. The name
    // matches the macOS bundle identifier.
    let instance = match SingleInstance::acquire("app.musiq.player") {
        Ok(Acquired::Held(instance)) => Some(instance),
        Ok(Acquired::Forwarded) => return Ok(()),
        // An unresponsive instance (or one run as administrator): a second window is
        // better than not opening at all.
        Err(error) => {
            eprintln!("single-instance check failed: {error}");
            None
        }
    };
    let prefs_file = Dirs::system().map(|dirs| dirs.config.join("ui.conf"));
    let prefs = prefs_file.as_deref().map(Prefs::load).unwrap_or_default();
    i18n::init(prefs.language);
    let files = arguments();
    // A single file via "Open with": a PlayerBar-only window. The minimum size cannot
    // change later (cpui), so it is chosen at startup.
    let mini = matches!(files.as_slice(), [file] if file.is_file());
    let (size, min_size) = if mini {
        (app::MINI_SIZE, app::MINI_SIZE)
    } else {
        (app::FULL_SIZE, (800.0, 500.0))
    };
    let mut options = Options::new("MusiQ")
        // Same name as in `musiq.desktop` on Linux.
        .app_id("musiq")
        .size(size.0, size.1)
        .min_size(min_size.0, min_size.1)
        // The Windows cascade position can push the bottom of the window off screen.
        .centered()
        // We draw the title bar ourselves (`view/titlebar.rs`).
        .decorations(false)
        .themes(theme::light(), theme::dark())
        .fonts(theme::fonts())
        // Chosen at startup so the wrong theme does not flash.
        .appearance(prefs.theme.appearance());
    if let Some(icon) = icon() {
        options = options.icon(icon);
    }
    cpui::run(
        options,
        app::App::new(prefs, prefs_file, instance, files, mini),
    )
}

/// Files passed by "Open with". Non-audio ones are dropped by the core.
fn arguments() -> Vec<PathBuf> {
    let cwd = std::env::current_dir().unwrap_or_default();
    std::env::args_os()
        .skip(1)
        .map(|arg| resolve(&cwd, &arg))
        .collect()
}

/// A relative path is resolved against the launch working directory.
pub fn resolve(cwd: &Path, arg: &std::ffi::OsStr) -> PathBuf {
    cwd.join(arg)
}

/// Window icon.
fn icon() -> Option<Bitmap> {
    let bytes = include_bytes!("../../../packaging/icons/musiq.png");
    let image = image::load_from_memory_with_format(bytes, image::ImageFormat::Png).ok()?;
    let image = image.to_rgba8();
    Bitmap::from_rgba(image.width(), image.height(), image.into_raw())
}
