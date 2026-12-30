//! Settings page (§19).

use crate::i18n::{self, LANGUAGES, t, tr};
use cpui::{Theme, Ui};
use musiq_core::api::{EQ_BANDS, EQ_MAX_DB, OutputDevice, ReplayGain};

use super::page::heading;
use super::shortcuts::HELP;
use super::widgets::{toggle, vslider};
use crate::prefs::{CROSSFADES, EQ_PRESETS, ThemeMode};
use crate::state::{Page, State, count, plural};

pub fn draw(ui: &mut Ui<'_>, state: &mut State) {
    heading(ui, state.page.name());
    ui.scroll().w_fill().h_fill().gap(8).children(|ui| {
        ui.key("theme", |ui| appearance(ui, state));
        ui.key("language", |ui| language(ui, state));
        ui.key("motion", |ui| motion(ui, state));
        ui.key("gapless", |ui| gapless(ui, state));
        ui.key("crossfade", |ui| crossfade(ui, state));
        ui.key("replaygain", |ui| replay_gain(ui, state));
        ui.key("device", |ui| device(ui, state));
        ui.key("equalizer", |ui| equalizer(ui, state));
        if state.prefs.equalizer {
            ui.key("bands", |ui| bands(ui, state));
        }
        ui.key("library", |ui| library(ui, state));
        ui.key("shortcuts", shortcuts);
        ui.key("about", |ui| {
            card(ui, t("about"), "", |ui| {
                let version = env!("CARGO_PKG_VERSION");
                ui.text(format_args!("MusiQ {version}")).text_sm().muted();
            });
        });
    });
}

/// One setting: name and description on the left, control on the right.
fn card(ui: &mut Ui<'_>, name: &str, note: &str, control: impl FnOnce(&mut Ui<'_>)) {
    ui.row()
        .w_fill()
        .pl(8)
        .pr(16)
        .py(8)
        .gap(16)
        .items_center()
        .children(|ui| {
            ui.column().w_fill().min_w(0).gap(2).children(|ui| {
                ui.text(name).font_semibold();
                if !note.is_empty() {
                    ui.text(note).text_sm().muted().tabular_nums(true);
                }
            });
            control(ui);
        });
    ui.separator();
}

fn appearance(ui: &mut Ui<'_>, state: &mut State) {
    let before = state.prefs.theme;
    let mut mode = before;
    let mut clicked = false;
    card(ui, t("appearance"), "", |ui| {
        ui.with_theme(opaque_muted(ui.theme()), |ui| {
            ui.segmented(&mut mode).children(|group| {
                for (value, name) in [
                    (ThemeMode::System, t("theme-system")),
                    (ThemeMode::Light, t("theme-light")),
                    (ThemeMode::Dark, t("theme-dark")),
                ] {
                    clicked |= group.item(value, name).clicked();
                }
            });
        });
    });
    // If focus stayed after a click (even on the selected segment), Space would not
    // play/pause; when choosing with arrow keys focus must stay.
    if clicked {
        ui.clear_focus();
    }
    if mode != before {
        state.prefs.theme = mode;
        ui.set_appearance(mode.appearance());
        ui.request_repaint();
    }
}

fn language(ui: &mut Ui<'_>, state: &mut State) {
    let mut options = vec![(None, t("language-system"))];
    options.extend(LANGUAGES.iter().map(|&(tag, name, _)| (Some(tag), name)));
    let before = state.prefs.language;
    let mut chosen = before;
    card(ui, t("language"), "", |ui| {
        let response = ui.select(&mut chosen, &options).w(320).response();
        // No focus after a mouse choice: Space is play/pause.
        if response.changed() && ui.input().released {
            ui.clear_focus();
        }
    });
    if chosen != before {
        state.prefs.language = chosen;
        i18n::set(ui, chosen);
        // The fallback names ("Unknown artist") are built into the index.
        (state.index, state.found) = (None, None);
        ui.request_repaint();
    }
}

fn motion(ui: &mut Ui<'_>, state: &mut State) {
    let mut on = state.prefs.animations;
    let note = t("animations-description");
    card(ui, t("animations"), note, |ui| {
        toggle(ui, &mut on, note);
    });
    if on != state.prefs.animations {
        state.prefs.animations = on;
        ui.request_repaint();
    }
}

fn gapless(ui: &mut Ui<'_>, state: &mut State) {
    let mut on = state.prefs.gapless;
    // Crossfade overlaps the tracks anyway.
    let overridden = state.prefs.crossfade > 0;
    let note = if overridden {
        t("gapless-overridden")
    } else {
        t("gapless-description")
    };
    card(ui, t("gapless"), note, |ui| {
        toggle(ui, &mut on, note);
    });
    if on != state.prefs.gapless {
        state.prefs.gapless = on;
        ui.request_repaint();
    }
}

/// Moving to the next track when one ends; manual skips are immediate.
fn crossfade(ui: &mut Ui<'_>, state: &mut State) {
    let before = state.prefs.crossfade;
    let mut seconds = before;
    let mut clicked = false;
    card(ui, t("crossfade"), "", |ui| {
        ui.with_theme(opaque_muted(ui.theme()), |ui| {
            ui.segmented(&mut seconds).children(|group| {
                for value in CROSSFADES {
                    let name = match value {
                        0 => t("crossfade-off").to_owned(),
                        _ => format!("{value} s"),
                    };
                    clicked |= group.item(value, &name).clicked();
                }
            });
        });
    });
    // As with appearance: no focus after a click, so Space is play/pause.
    if clicked {
        ui.clear_focus();
    }
    if seconds != before {
        state.prefs.crossfade = seconds;
        ui.request_repaint();
    }
}

fn replay_gain(ui: &mut Ui<'_>, state: &mut State) {
    let before = state.prefs.replay_gain;
    let mut mode = before;
    let mut clicked = false;
    let progress = state
        .analysis
        .map(|(done, total)| tr!("analyzing", done = count(done), total = count(total)))
        .unwrap_or_default();
    card(ui, t("replay-gain"), &progress, |ui| {
        ui.with_theme(opaque_muted(ui.theme()), |ui| {
            ui.segmented(&mut mode).children(|group| {
                for (value, name) in [
                    (ReplayGain::Off, t("replay-gain-off")),
                    (ReplayGain::Track, t("replay-gain-track")),
                    (ReplayGain::Album, t("replay-gain-album")),
                ] {
                    clicked |= group.item(value, name).clicked();
                }
            });
        });
    });
    if clicked {
        ui.clear_focus();
    }
    if mode != before {
        state.prefs.replay_gain = mode;
        ui.request_repaint();
    }
}

/// Selectable outputs: "System default" and the connected devices. The chosen
/// device is shown even if it is not in the list.
pub(super) fn device_options(state: &State) -> Vec<(Option<String>, String)> {
    let found = state.devices.as_deref().unwrap_or_default();
    let mut options = vec![(None, t("system-default-device").to_owned())];
    options.extend(found.iter().map(|d| (Some(d.id.clone()), d.name.clone())));
    if let Some(chosen) = &state.prefs.device
        && !found.iter().any(|d| d.id == chosen.id)
    {
        let name = match state.devices {
            Some(_) => tr!("device-missing", name = &chosen.name),
            None => chosen.name.clone(),
        };
        options.push((Some(chosen.id.clone()), name));
    }
    options
}

/// Writes the choice into the settings; `app` sends it to core.
pub(super) fn choose_device(state: &mut State, id: Option<String>) {
    if state.prefs.device.as_ref().map(|d| &d.id) == id.as_ref() {
        return;
    }
    state.prefs.device = id.map(|id| {
        let name = state
            .devices
            .iter()
            .flat_map(|d| d.iter())
            .find(|d| d.id == id)
            .map_or_else(|| id.clone(), |d| d.name.clone());
        OutputDevice { id, name }
    });
}

fn device(ui: &mut Ui<'_>, state: &mut State) {
    let options = device_options(state);
    let before = state.prefs.device.as_ref().map(|d| d.id.clone());
    let mut id = before.clone();
    let mut clicked = false;
    card(ui, t("audio-output"), "", |ui| {
        let response = ui.select(&mut id, &options).w(320).response();
        clicked = response.clicked();
        // No focus after a mouse choice: Space is play/pause.
        if response.changed() && ui.input().released {
            ui.clear_focus();
        }
    });
    // The list is refreshed on open: a device may have been plugged in or removed.
    if clicked {
        state.devices_asked = false;
        ui.request_repaint();
    }
    if id != before {
        choose_device(state, id);
        ui.request_repaint();
    }
}

/// The switch and presets; the bands are on a separate card.
fn equalizer(ui: &mut Ui<'_>, state: &mut State) {
    let mut on = state.prefs.equalizer;
    let current = EQ_PRESETS.iter().position(|p| p.1 == state.prefs.bands);
    let mut options: Vec<(Option<usize>, &str)> = EQ_PRESETS
        .iter()
        .enumerate()
        .map(|(i, p)| (Some(i), t(p.0)))
        .collect();
    if current.is_none() {
        options.push((None, t("equalizer-custom")));
    }
    let mut preset = current;
    card(ui, t("equalizer"), "", |ui| {
        if on {
            let response = ui.select(&mut preset, &options).w(200).response();
            if response.changed() && ui.input().released {
                ui.clear_focus();
            }
        }
        toggle(ui, &mut on, t("equalizer-bands"));
    });
    if let Some(i) = preset.filter(|_| preset != current) {
        state.prefs.bands = EQ_PRESETS[i].1;
        ui.request_repaint();
    }
    if on != state.prefs.equalizer {
        state.prefs.equalizer = on;
        ui.request_repaint();
    }
}

/// Ten bands side by side: dB on top, a vertical slider in the middle, frequency below.
fn bands(ui: &mut Ui<'_>, state: &mut State) {
    ui.row().w_fill().pl(8).pr(16).py(10).children(|ui| {
        for (i, frequency) in EQ_BANDS.into_iter().enumerate() {
            let name = match frequency {
                ..1000 => format!("{frequency}"),
                _ => format!("{}k", frequency / 1000),
            };
            ui.key(i, |ui| band(ui, &name, &mut state.prefs.bands[i]));
        }
    });
    ui.separator();
}

fn band(ui: &mut Ui<'_>, name: &str, gain: &mut i8) {
    let max = i32::from(EQ_MAX_DB);
    let mut value = i32::from(*gain);
    ui.column().w_fill().gap(6).items_center().children(|ui| {
        let text = match value {
            0 => "0".to_owned(),
            _ => format!("{value:+}"),
        };
        ui.text(text).text_sm().muted().tabular_nums(true);
        let label = format!("{name} Hz");
        // No focus after the mouse: arrow shortcuts must not get stuck in the slider.
        if vslider(ui, &mut value, max, 96.0, &label) {
            ui.clear_focus();
        }
        ui.text(name).text_sm().muted().tabular_nums(true);
    });
    if value != i32::from(*gain) {
        *gain = value as i8;
        ui.request_repaint();
    }
}

fn shortcuts(ui: &mut Ui<'_>) {
    ui.column()
        .w_fill()
        .pl(8)
        .pr(16)
        .py(10)
        .gap(6)
        .children(|ui| {
            ui.text(t("shortcuts")).font_semibold();
            for (keys, action) in HELP {
                ui.key(keys, |ui| {
                    ui.row().w_fill().gap(16).children(|ui| {
                        ui.row().w_fill().min_w(0).children(|ui| {
                            ui.text(t(action)).text_sm();
                        });
                        let keys = match keys {
                            "Space" => t("key-space"),
                            keys => keys,
                        };
                        ui.text(keys).text_sm().muted();
                    });
                });
            }
        });
}

fn library(ui: &mut Ui<'_>, state: &mut State) {
    let tracks = state.library.as_ref().map_or(0, |l| l.tracks().len());
    let summary = format!(
        "{} · {}",
        plural(state.folders.len(), "folder"),
        plural(tracks, "track")
    );
    let mut open = false;
    card(ui, t("library"), &summary, |ui| {
        let response = ui.button(t("manage-folders")).outline().response();
        if response.clicked() {
            ui.clear_focus();
            open = true;
        }
    });
    if open {
        state.open_section(Page::Folders);
        ui.request_repaint();
    }
}

/// Replaces the transparency of cpui's `muted` (`tracks::table_theme`).
fn opaque_muted(theme: Theme) -> Theme {
    Theme {
        muted: theme.surface.mix(theme.foreground, 0.08),
        ..theme
    }
}
