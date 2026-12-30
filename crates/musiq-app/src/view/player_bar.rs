//! PlayerBar (§5).

use crate::i18n::t;
use crate::state::plural;
use std::time::Duration;

use cpui::{Align, IconName, Response, Side, Sizing, Style, Ui};
use musiq_core::api::{Command, PlaybackState, Repeat, Sleep};

use super::settings::{choose_device, device_options};
use super::widgets::{Heart, IconButton, radio, slider};
use super::{ASIDE_FROM, player};
use crate::state::{Drag, Page, State, artist, title};
use crate::theme::Glass;

/// Position refresh interval while playing (ARCHITECTURE.md §8).
pub const POSITION_REFRESH: Duration = Duration::from_millis(250);

pub fn draw(ui: &mut Ui<'_>, state: &mut State, glass: &Glass, out: &mut Vec<Command>) {
    let width = ui.window_size().0;
    let (height, _) = player(state.mini);
    // The pill's corner radius is half its height.
    let shape = |style: Style| {
        let (_, radius) = player(state.mini);
        style.rounded(radius).border(1, glass.edge)
    };
    if !state.mini && width >= SINGLE {
        let style = shape(
            Style::row()
                .w_fill()
                .h(height)
                .pl(12)
                .pr(16)
                .gap(18)
                .items_center(),
        );
        ui.container(style).children(|ui| {
            let info = if width < ASIDE_FROM { 170.0 } else { 230.0 };
            ui.row()
                .w(info)
                .h_fill()
                .children(|ui| now_playing(ui, state));
            ui.row()
                .gap(6)
                .items_center()
                .children(|ui| transport(ui, state, out, 48.0));
            ui.row()
                .w_fill()
                .min_w(0)
                .gap(10)
                .items_center()
                .children(|ui| seek(ui, state, out));
            volume(ui, state, out);
        });
        return;
    }
    // In a narrow or mini window the buttons sit above the slider.
    let style = shape(
        Style::grid_cols(3)
            .w_fill()
            .h(height)
            .px(12)
            .gap_x(16)
            .items_center(),
    );
    let columns = if width < NARROW {
        [1.2, 1.6, 1.4]
    } else {
        [1.2, 1.8, 1.2]
    };
    ui.container(style)
        .col_weights(&columns)
        .row_weights(&[1.0])
        .children(|ui| {
            now_playing(ui, state);
            ui.column()
                .fill()
                .gap(4)
                .items_center()
                .justify_center()
                .children(|ui| {
                    ui.row()
                        .gap(6)
                        .items_center()
                        .children(|ui| transport(ui, state, out, 36.0));
                    ui.row()
                        .w_fill()
                        .gap(8)
                        .items_center()
                        .children(|ui| seek(ui, state, out));
                });
            volume(ui, state, out);
        });
}

/// Narrower windows do not fit in one row.
const SINGLE: f32 = 1000.0;
/// In even narrower windows the middle column gives room to the right column.
const NARROW: f32 = 920.0;

fn now_playing(ui: &mut Ui<'_>, state: &State) {
    let theme = ui.theme();
    let track = state.current();
    let side = if state.mini { 48.0 } else { 52.0 };
    ui.row().fill().gap(12).items_center().children(|ui| {
        // The cover is square in the mini window and round in the main bar.
        let (bitmap, corner) = match state.mini {
            true => (&state.cover.rounded, 8.0),
            false => (&state.cover.round, side / 2.0),
        };
        match (bitmap, track) {
            (Some(bitmap), Some(_)) => {
                ui.image(bitmap).size(side, side);
            }
            _ => {
                let place = ui.row().w(side).h(side).center();
                place.rounded(corner).bg(theme.muted).children(|ui| {
                    ui.icon(IconName::Music)
                        .size(20)
                        .text_color(theme.muted_foreground);
                });
            }
        }
        ui.column().w_fill().min_w(0).children(|ui| {
            if let Some(track) = track {
                ui.text(title(track)).font_semibold().truncate();
                ui.text(artist(track)).text_sm().muted().truncate();
            }
        });
    });
}

/// Shuffle, previous, play/pause, next, repeat. `size` = circle diameter.
fn transport(ui: &mut Ui<'_>, state: &mut State, out: &mut Vec<Command>, size: f32) {
    let theme = ui.theme();
    let playback = state.playback();
    let has_track = state.current().is_some();
    let (repeat, shuffle) = match &state.snapshot {
        Some(s) => (s.repeat, s.shuffle),
        None => Default::default(),
    };
    let lit = |on: bool| if on { theme.accent } else { theme.foreground };
    let button = IconButton::plain(lit(shuffle));
    if button.show(ui, IconName::Shuffle, t("shuffle")) {
        out.push(Command::SetShuffle(!shuffle));
    }
    let button = IconButton::plain(theme.foreground).enabled(has_track);
    if button.show(ui, IconName::SkipBack, t("previous")) {
        out.push(Command::Prev);
    }
    let (icon, label) = match playback {
        PlaybackState::Playing | PlaybackState::Loading => (IconName::Pause, t("pause")),
        PlaybackState::Stopped | PlaybackState::Paused => (IconName::Play, t("play")),
    };
    let play = IconButton {
        size,
        icon_size: if size > 40.0 { 20.0 } else { 16.0 },
        fill: Some((theme.accent, theme.accent_hover)),
        radius: size / 2.0,
        ..IconButton::plain(theme.accent_foreground).enabled(has_track)
    };
    if play.show(ui, icon, label) {
        out.push(Command::Toggle);
    }
    let button = IconButton::plain(theme.foreground).enabled(has_track);
    if button.show(ui, IconName::SkipForward, t("next")) {
        out.push(Command::Next);
    }
    let (next, label) = match repeat {
        Repeat::Off => (Repeat::All, t("repeat-off")),
        Repeat::All => (Repeat::One, t("repeat-all")),
        Repeat::One => (Repeat::Off, t("repeat-one")),
    };
    let button = IconButton {
        badge: (repeat == Repeat::One).then_some("1"),
        ..IconButton::plain(lit(repeat != Repeat::Off))
    };
    if button.show(ui, IconName::Repeat, label) {
        out.push(Command::SetRepeat(next));
    }
}

/// Elapsed time, position slider and duration.
fn seek(ui: &mut Ui<'_>, state: &mut State, out: &mut Vec<Command>) {
    let playback = state.playback();
    let has_track = state.current().is_some();
    let (duration, position) = match &state.snapshot {
        Some(s) => (s.duration, s.position.get()),
        None => Default::default(),
    };
    // The controller only answers `Seek` in these states.
    let seekable =
        matches!(playback, PlaybackState::Playing | PlaybackState::Paused) && !duration.is_zero();
    if !seekable {
        state.seek = Drag::default();
    }
    let length = if has_track {
        duration.as_secs_f32()
    } else {
        0.0
    };
    let position = if seekable {
        position.as_secs_f32()
    } else {
        0.0
    };
    let mut at = state.seek.value.unwrap_or(position).min(length);
    clock(ui, at, Align::End);
    let response = slider(ui, &mut at, 0.0..=length, Sizing::FILL, !seekable);
    unfocus(ui, &response);
    if release(&mut state.seek, &response, at) {
        out.push(Command::Seek(Duration::from_secs_f32(at)));
    }
    clock(ui, length, Align::Start);
}

fn volume(ui: &mut Ui<'_>, state: &mut State, out: &mut Vec<Command>) {
    let theme = ui.theme();
    let actual = state.snapshot.as_ref().map(|s| s.volume);
    let mut value = state.volume.value.or(actual).unwrap_or(1.0);
    let window = ui.window_size().0;
    let width = if window < ASIDE_FROM { 56 } else { 80 };
    // In the one-row layout it takes as much room as its own width.
    let row = ui.row();
    let row = if !state.mini && window >= SINGLE {
        row.h_fill()
    } else {
        row.fill()
    };
    row.gap(4).items_center().justify_end().children(|ui| {
        // The list does not fit in the mini window, which cannot grow.
        if !state.mini {
            sleep(ui, state, out);
            devices(ui, state, out);
        }
        let track = state.snapshot.as_ref().and_then(|s| s.track);
        let favorite = track.is_some_and(|track| state.favorite(track));
        let heart = Heart {
            on: favorite,
            color: theme.foreground,
            accent: theme.accent,
            enabled: track.is_some_and(|track| !state.is_guest(track)),
            motion: state.motion(),
        };
        if heart.show(ui, track)
            && let Some(track) = track
        {
            out.push(Command::ToggleFavorite(track));
        }
        // The mini window has no Queue page.
        if !state.mini {
            let queued = state.page == Page::Queue && state.search.is_empty();
            let color = if queued {
                theme.accent
            } else {
                theme.foreground
            };
            if IconButton::plain(color).show(ui, IconName::List, t("page-queue")) {
                state.toggle_page(Page::Queue);
                state.queue_reveal = true;
                ui.request_repaint();
            }
        }
        // A narrow window has no panel, and its button would squeeze the slider.
        if !state.mini && ui.window_size().0 >= ASIDE_FROM {
            let color = if state.prefs.panel {
                theme.accent
            } else {
                theme.foreground
            };
            if IconButton::plain(color).show(ui, IconName::Info, t("now-playing-panel")) {
                state.prefs.panel = !state.prefs.panel;
                ui.request_repaint();
            }
        }
        let (icon, label) = match value > 0.0 {
            true => (IconName::Volume, t("mute")),
            false => (IconName::VolumeOff, t("unmute")),
        };
        let button = IconButton::plain(theme.foreground).enabled(actual.is_some());
        if button.show(ui, icon, label)
            && let Some(command) = state.toggle_mute()
        {
            out.push(command);
        }
        let response = slider(ui, &mut value, 0.0..=1.0, width, actual.is_none());
        unfocus(ui, &response);
        if release(&mut state.volume, &response, value) {
            out.push(Command::SetVolume(value));
        }
    });
}

const SLEEP_MINUTES: [u64; 4] = [15, 30, 45, 60];

/// Sleep timer and "stop after this track". The choice lives in core: it turns
/// itself off when it fires.
fn sleep(ui: &mut Ui<'_>, state: &mut State, out: &mut Vec<Command>) {
    let theme = ui.theme();
    let actual = state.snapshot.as_ref().map(|s| s.sleep);
    let current = actual.unwrap_or_default();
    let color = match current {
        Sleep::Off => theme.foreground,
        Sleep::After(_) | Sleep::EndOfTrack => theme.accent,
    };
    let button = IconButton::plain(color).enabled(actual.is_some());
    let (_, response) = button.show_response(ui, IconName::Moon, t("sleep-timer"));
    let chosen = ui
        .popover(&response)
        .side(Side::Top)
        .align(Align::End)
        .children(|ui| {
            let mut choice = current;
            let mut clicked = false;
            ui.column().gap(8).children(|ui| {
                ui.text(t("sleep-timer")).font_semibold();
                clicked |= radio(ui, &mut choice, Sleep::Off, t("sleep-off")).clicked();
                for minutes in SLEEP_MINUTES {
                    ui.key(minutes, |ui| {
                        let value = Sleep::After(Duration::from_secs(minutes * 60));
                        let label = plural(minutes as usize, "minute");
                        clicked |= radio(ui, &mut choice, value, label).clicked();
                    });
                }
                clicked |=
                    radio(ui, &mut choice, Sleep::EndOfTrack, t("sleep-end-of-track")).clicked();
            });
            if clicked {
                ui.close_popover();
            }
            // Choosing the same duration again restarts the timer.
            ((clicked || choice != current).then_some(choice), clicked)
        });
    let Some((choice, clicked)) = chosen else {
        return;
    };
    // As in `devices`: an open popover owns the keyboard, and after a choice focus
    // does not stay on the button.
    state.menu_open = true;
    if let Some(choice) = choice {
        out.push(Command::SetSleep(choice));
    }
    if clicked {
        ui.clear_focus();
    }
}

/// Audio output button and popover; same list as in Settings.
fn devices(ui: &mut Ui<'_>, state: &mut State, out: &mut Vec<Command>) {
    let theme = ui.theme();
    let color = match state.prefs.device {
        Some(_) => theme.accent,
        None => theme.foreground,
    };
    let button = IconButton::plain(color);
    let (clicked, response) = button.show_response(ui, IconName::Headphones, t("audio-output"));
    // The list is refreshed on open: a device may have been plugged in or removed.
    if clicked {
        out.push(Command::ListOutputDevices);
    }
    let chosen = ui
        .popover(&response)
        .side(Side::Top)
        .align(Align::End)
        .children(|ui| {
            let before = state.prefs.device.as_ref().map(|d| d.id.clone());
            let mut id = before.clone();
            let mut clicked = false;
            ui.column().gap(8).children(|ui| {
                ui.text(t("audio-output")).font_semibold();
                for (i, (value, name)) in device_options(state).into_iter().enumerate() {
                    ui.key(i, |ui| {
                        clicked |= radio(ui, &mut id, value, name).clicked();
                    });
                }
            });
            // Arrow keys change the choice but do not close: otherwise the third device
            // could not be reached.
            if clicked {
                ui.close_popover();
            }
            ((id != before).then_some(id), clicked)
        });
    let Some((id, clicked)) = chosen else {
        return;
    };
    // An open popover owns the keyboard: global shortcuts must not fire.
    state.menu_open = true;
    if let Some(id) = id {
        choose_device(state, id);
        ui.request_repaint();
    }
    // cpui returns focus to the button: the next Space would open the popover.
    if clicked {
        ui.clear_focus();
    }
}

/// No focus stays after mouse use: otherwise the slider swallows arrow combinations
/// and Ctrl+↑ changes the position instead of the volume. Keyboard use keeps focus.
fn unfocus(ui: &mut Ui<'_>, response: &Response) {
    if response.released() {
        ui.clear_focus();
    }
}

/// `true` if the slider value must be sent now (ARCHITECTURE.md §7).
fn release(drag: &mut Drag, response: &Response, value: f32) -> bool {
    if response.changed() {
        drag.value = Some(value);
        drag.sent = false;
    }
    // `released` does not catch the keyboard: arrow keys change it without a press.
    let done = response.released() || (response.changed() && !response.pressed());
    let send = done && !drag.sent && drag.value.is_some();
    drag.sent |= send;
    send
}

fn clock(ui: &mut Ui<'_>, seconds: f32, align: Align) {
    let seconds = seconds as u64;
    ui.text(format_args!("{}:{:02}", seconds / 60, seconds % 60))
        .text_sm()
        .muted()
        .tabular_nums(true)
        .text_align(align)
        .w(40);
}
