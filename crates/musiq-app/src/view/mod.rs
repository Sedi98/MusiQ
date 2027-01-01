//! Drawing of the window (docs/pages.md §1–§9). Knows nothing about the core:
//! reads `State` and writes commands to send into a list.

pub mod backdrop;
mod browse;
mod download;
mod folders;
mod menu;
mod notices;
mod now_playing;
mod page;
mod player_bar;
mod playlists;
mod queue;
mod settings;
mod shortcuts;
#[cfg(test)]
mod shots;
mod sidebar;
mod tags;
#[cfg(test)]
mod tests;
mod titlebar;
mod tracks;
mod widgets;

use std::time::Instant;

use cpui::{Key, Style, Ui};
use musiq_core::api::{Command, PlaybackState};

use crate::state::Page;
use crate::state::State;
use crate::theme::{self, Glass};

/// Gap between panels and at the edges.
const GAP: f32 = 8.0;
const PLAYER_BAR: f32 = 76.0;
/// PlayerBar of the mini window: the window stays 800×120.
const MINI_BAR: f32 = 72.0;
const SIDEBAR: f32 = 84.0;
/// Width of the right panel (§26).
const ASIDE: f32 = 300.0;
/// In a narrower window the right panel is hidden: no room for the page.
const ASIDE_FROM: f32 = 1080.0;

/// Width of the right panel; 0 if hidden.
fn aside(state: &State, window: f32) -> f32 {
    let shown =
        state.prefs.panel && !state.mini && window >= ASIDE_FROM && state.current().is_some();
    if shown { ASIDE } else { 0.0 }
}
/// Height of the window with only the title bar and PlayerBar.
pub const MINI_HEIGHT: f32 = titlebar::HEIGHT + MINI_BAR + GAP;

pub fn draw(ui: &mut Ui<'_>, state: &mut State, out: &mut Vec<Command>) {
    let glass = glass(ui);
    // Notices do not fit in the bar; a window maximized by double click is full too.
    if state.device_error || state.toast.is_some() {
        state.mini = false;
    }
    // Before drawing: if removed later, the old notice would stay on screen while paused.
    if let Some(left) = state.expire_toast(Instant::now()) {
        ui.request_repaint_after(left);
    }
    // `ui` may run twice per frame, but a reply must be sent once:
    // cpui delivers it in only one pass (`view/tests.rs`).
    if let Some([path]) = ui.file_dialog_result(folders::FOLDER_DIALOG) {
        out.push(Command::ScanFolder(path.clone()));
    }
    if let Some([path]) = ui.file_dialog_result(download::DIALOG) {
        state.prefs.download_dir = Some(path.clone());
    }
    // The device list is requested again each time Settings opens.
    if state.page != Page::Settings {
        state.devices_asked = false;
    } else if !std::mem::replace(&mut state.devices_asked, true) {
        out.push(Command::ListOutputDevices);
    }
    // An open menu owns the keyboard: shortcuts underneath must not fire. It has not
    // been drawn yet in this pass, so the previous state is used.
    state.menu_was_open = std::mem::take(&mut state.menu_open);
    // Before the widgets: a clicked table swallows ↑/↓ with Ctrl too.
    let volume = match state.menu_was_open {
        true => 0.0,
        false => shortcuts::take_volume(ui),
    };
    // Constant within a frame: layout, background and columns must see the same width.
    state.aside = aside(state, ui.window_size().0);
    // When the panel reopens, lyrics must scroll to the current line.
    if state.aside == 0.0 {
        state.lyrics_followed = None;
    }
    state.thumbs.begin_frame();
    state.arts.begin_frame();
    ui.stack().w_fill().h_fill().children(|ui| {
        // Size given explicitly: otherwise the image pixel size is taken as logical size
        // and pushes the PlayerBar off screen at scales above 100%.
        let (w, h) = ui.window_size();
        if let Some(backdrop) =
            state
                .backdrop
                .get(ui, glass, state.device_error, state.mini, state.aside)
        {
            ui.image(backdrop).size(w, h);
        }
        ui.column().w_fill().h_fill().children(|ui| {
            // Outside the panels: the close button must reach the corner.
            ui.key("titlebar", |ui| titlebar::draw(ui, state.mini));
            ui.column()
                .w_fill()
                .h_fill()
                .px(GAP)
                .pb(GAP)
                .gap(GAP)
                // The bar stays at the bottom even if the mini window is made taller.
                .justify_end()
                .children(|ui| {
                    if !state.mini {
                        ui.row().w_fill().h_fill().gap(GAP).children(|ui| {
                            ui.key("sidebar", |ui| sidebar::draw(ui, state, glass));
                            ui.key("page", |ui| page::draw(ui, state, glass, out));
                            if state.aside > 0.0 {
                                ui.key("now", |ui| now_playing::draw(ui, state, glass, out));
                            }
                        });
                    }
                    // A conditional panel without a key would shift the ids of widgets below.
                    if state.device_error {
                        ui.key("device", |ui| notices::device(ui, glass, out));
                    }
                    ui.key("player", |ui| player_bar::draw(ui, state, glass, out));
                });
        });
        ui.key("toast", |ui| notices::toast(ui, state));
    });
    playlists::dialogs(ui, state, out);
    tags::dialog(ui, state, out);
    menu::delete_dialog(ui, state, out);
    settings::update_dialog(ui, state, out);

    // Space swallowed by a focused widget (search field, button) does not get here.
    if !state.menu_was_open {
        if state.current().is_some() && ui.key_pressed(Key::Space) {
            out.push(Command::Toggle);
        }
        shortcuts::handle(ui, state, volume, out);
    }
    // No repaint is requested while paused or stopped (ARCHITECTURE.md §8).
    if state.playback() == PlaybackState::Playing {
        ui.request_repaint_after(player_bar::POSITION_REFRESH);
    }
    // Card covers are the largest cache: not kept while no card is on screen.
    if let Some(left) = state.arts.end_frame(Instant::now()) {
        ui.request_repaint_after(left);
    }
}

fn glass(ui: &Ui<'_>) -> &'static Glass {
    if ui.theme().is_dark() {
        &theme::GLASS_DARK
    } else {
        &theme::GLASS_LIGHT
    }
}

/// Shape and 1 px border of a glass panel; `backdrop` draws its gradient.
fn panel(_: &Ui<'_>, glass: &Glass, style: Style) -> Style {
    style.rounded(theme::PANEL_RADIUS).border(1, glass.edge)
}

/// Height and corner of the PlayerBar: a pill in the large window.
fn player(mini: bool) -> (f32, f32) {
    if mini {
        (MINI_BAR, theme::PANEL_RADIUS)
    } else {
        (PLAYER_BAR, PLAYER_BAR / 2.0)
    }
}
