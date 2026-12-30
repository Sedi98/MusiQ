//! Keyboard shortcuts (docs/pages.md §20). Space is in `view/mod.rs`, Ctrl+F and
//! "back" are in `page.rs`.

use std::time::Duration;

use cpui::{Key, Shortcut, Ui};
use musiq_core::api::{Command, PlaybackState, Repeat};

use crate::state::{Drag, State};

const SEEK_STEP: f32 = 5.0;
const VOLUME_STEP: f32 = 0.05;

/// The list in Settings: keys and the message id of what they do.
pub const HELP: [(&str, &str); 10] = [
    ("Space", "help-play-pause"),
    (
        keys("Ctrl+→ / Ctrl+←", "Cmd+→ / Cmd+←"),
        "help-next-previous",
    ),
    ("Shift+→ / Shift+←", "help-seek"),
    (keys("Ctrl+↑ / Ctrl+↓", "Cmd+↑ / Cmd+↓"), "help-volume"),
    ("Ctrl+M", "help-mute"),
    (keys("Ctrl+S", "Cmd+S"), "help-shuffle"),
    (keys("Ctrl+R", "Cmd+R"), "help-repeat"),
    (keys("Ctrl+F", "Cmd+F"), "help-search"),
    (keys("Alt+←", "Cmd+["), "help-back"),
    ("Esc", "help-clear-search"),
];

const fn keys(other: &'static str, mac: &'static str) -> &'static str {
    if cfg!(target_os = "macos") {
        mac
    } else {
        other
    }
}

/// Called after the widgets: a key swallowed by the focused one does not get here.
/// `volume`: the step returned by `take_volume`.
pub fn handle(ui: &Ui<'_>, state: &mut State, volume: f32, out: &mut Vec<Command>) {
    // Cmd on macOS; since Cmd+M minimizes the window, mute is Ctrl+M.
    let pressed = |shortcut| ui.shortcut_pressed(shortcut);
    if pressed(Shortcut::new('m').ctrl())
        && let Some(command) = state.toggle_mute()
    {
        out.push(command);
    }
    let Some(snapshot) = &state.snapshot else {
        return;
    };
    if pressed(Shortcut::command('s')) {
        out.push(Command::SetShuffle(!snapshot.shuffle));
    }
    if pressed(Shortcut::command('r')) {
        out.push(Command::SetRepeat(match snapshot.repeat {
            Repeat::Off => Repeat::All,
            Repeat::All => Repeat::One,
            Repeat::One => Repeat::Off,
        }));
    }
    if volume != 0.0 {
        // A second press before the reply is added on top of the first.
        let from = state.volume.value.unwrap_or(snapshot.volume);
        let to = (from + volume * VOLUME_STEP).clamp(0.0, 1.0);
        state.volume = sent(to);
        out.push(Command::SetVolume(to));
    }
    if snapshot.track.is_none() {
        return;
    }
    if pressed(Shortcut::command(Key::Right)) {
        out.push(Command::Next);
    }
    if pressed(Shortcut::command(Key::Left)) {
        out.push(Command::Prev);
    }
    let seek = step(
        Shortcut::new(Key::Right).shift(),
        Shortcut::new(Key::Left).shift(),
        ui,
    );
    let seekable = matches!(
        snapshot.state,
        PlaybackState::Playing | PlaybackState::Paused
    );
    if seek != 0.0 && seekable && !snapshot.duration.is_zero() {
        let from = state
            .seek
            .value
            .unwrap_or_else(|| snapshot.position.get().as_secs_f32());
        let to = (from + seek * SEEK_STEP).clamp(0.0, snapshot.duration.as_secs_f32());
        state.seek = sent(to);
        out.push(Command::Seek(Duration::from_secs_f32(to)));
    }
}

/// Ctrl+↑/↓ (Cmd on macOS): consumes it if pressed, so the list selection does not move.
/// Must be called before the widgets.
pub fn take_volume(ui: &mut Ui<'_>) -> f32 {
    let (up, down) = (Shortcut::command(Key::Up), Shortcut::command(Key::Down));
    let shortcuts = &ui.input().shortcuts;
    let (up, down) = (shortcuts.contains(&up), shortcuts.contains(&down));
    if up {
        ui.take_key(Key::Up);
    }
    if down {
        ui.take_key(Key::Down);
    }
    f32::from(i8::from(up) - i8::from(down))
}

/// +1, −1 or 0.
fn step(up: Shortcut, down: Shortcut, ui: &Ui<'_>) -> f32 {
    f32::from(i8::from(ui.shortcut_pressed(up)) - i8::from(ui.shortcut_pressed(down)))
}

/// The slider shows the sent value until the reply arrives.
fn sent(value: f32) -> Drag {
    Drag {
        value: Some(value),
        sent: true,
    }
}
