//! The "Queue" page: playback order; opened by the button on the PlayerBar.

use cpui::{IconName, Sizing, Ui, accesskit::Role};
use musiq_core::api::{Command, PlaybackState, TrackId};

use super::tracks::{BEAT, ROW, THUMB, cover, equalizer, length};
use crate::state::{State, artist, count, title};

pub fn draw(ui: &mut Ui<'_>, state: &mut State, out: &mut Vec<Command>) {
    let (tracks, current) = state.queue.clone();
    let waiting = tracks.len().saturating_sub(current + 1);
    ui.row()
        .w_fill()
        .pt(8)
        .pb(12)
        .gap(12)
        .items_center()
        .children(|ui| {
            ui.title(state.page.name());
            ui.text(format_args!("{} waiting", count(waiting))).muted();
            ui.spacer();
            if waiting > 0 {
                let response = ui.button("Clear upcoming").outline().response();
                if response.clicked() {
                    ui.clear_focus();
                    out.push(Command::ClearUpcoming);
                }
            }
        });
    let Some(library) = state.library.clone().filter(|_| !tracks.is_empty()) else {
        ui.empty("Queue is empty")
            .icon(IconName::List)
            .description("Play a song or choose \"Play next\" from the right-click menu.");
        return;
    };
    ui.text("Right-click a row to reorder or remove it.")
        .text_sm()
        .muted();
    let playing = state.playback() == PlaybackState::Playing && state.motion();
    if playing {
        state.beat = ui.elapsed().as_secs_f32();
    }
    let list = ui.list(tracks.len()).estimated_row_height(ROW);
    let list = list
        .h_fill()
        .scrollbar_gutter()
        // A track may be in the queue twice: the key is the position.
        .row_key(|at| at)
        .show(|ui, at| {
            let id = tracks[at];
            let Some(track) = library.track(id) else {
                return;
            };
            let is_current = at == current;
            let beat = state.beat;
            let mut play = false;
            ui.stack().w_fill().h(ROW).children(|ui| {
                let theme = ui.theme();
                ui.row()
                    .w_fill()
                    .h(ROW)
                    .px(8)
                    .gap(12)
                    .items_center()
                    .children(|ui| {
                        ui.row().w(48).children(|ui| {
                            if is_current {
                                equalizer(ui, beat, theme.accent);
                            } else {
                                ui.text(at + 1).text_sm().muted().tabular_nums(true);
                            }
                        });
                        cover(ui, state.thumbs.get(id, out).as_ref(), THUMB);
                        ui.row().w_fill().min_w(0).children(|ui| {
                            let name = ui.text(title(track)).w_fill().truncate();
                            if is_current {
                                name.font_semibold();
                            }
                        });
                        ui.row().w_fill().min_w(0).children(|ui| {
                            ui.text(artist(track)).w_fill().truncate().text_sm().muted();
                        });
                        ui.text(length(track.duration))
                            .text_sm()
                            .muted()
                            .tabular_nums(true);
                    });
                let response = ui
                    .canvas(Sizing::FILL, ROW)
                    .aria_role(Role::Row)
                    .aria_label(title(track))
                    .rounded(theme.radius)
                    .paint(|p| {
                        let (w, h) = p.size();
                        let area = cpui::Rect::new(0.0, 0.0, w, h);
                        if is_current {
                            p.rounded(area, theme.radius, theme.accent.alpha(0.1));
                        }
                        if p.response().hovered() {
                            p.rounded(area, theme.radius, theme.muted);
                        }
                    });
                if response.clicked() {
                    ui.clear_focus();
                    play = response.clicks() == 1 && !is_current;
                }
                menu(ui, &response, state, out, at, id);
            });
            if is_current && playing {
                ui.request_repaint_after(BEAT);
            }
            if play {
                out.push(Command::JumpTo { at, track: id });
            }
        });
    if std::mem::take(&mut state.queue_reveal) {
        ui.scroll_to_row(&list, current);
        ui.request_repaint();
    }
}

#[derive(Clone, Copy)]
enum Action {
    Play,
    Up,
    Down,
    Remove,
    Album,
    Artist,
    Reveal,
}

fn menu(
    ui: &mut Ui<'_>,
    on: &cpui::Response,
    state: &mut State,
    out: &mut Vec<Command>,
    at: usize,
    track: TrackId,
) {
    let (length, current) = (state.queue.0.len(), state.queue.1);
    let mut shared = None;
    let chosen = ui.context_menu(on).children(|ui| {
        let target = shared.insert(super::menu::Target::track(state, track));
        let mut chosen = None;
        let mut item = |ui: &mut Ui<'_>, text: &str, action| {
            if ui.menu_item(text).clicked() {
                chosen = Some(action);
            }
        };
        if at != current {
            item(ui, "Play now", Action::Play);
            if at > current + 1 {
                item(ui, "Move up", Action::Up);
            }
            if at > current && at + 1 < length {
                item(ui, "Move down", Action::Down);
            }
            item(ui, "Remove from queue", Action::Remove);
            ui.menu_separator();
        }
        if target.album.is_some() {
            item(ui, "Go to album", Action::Album);
        }
        if target.artist.is_some() {
            item(ui, "Go to artist", Action::Artist);
        }
        item(ui, "Show in folder", Action::Reveal);
        chosen
    });
    let Some(chosen) = chosen else {
        return;
    };
    state.menu_open = true;
    let (Some(action), Some(target)) = (chosen, shared) else {
        return;
    };
    match action {
        Action::Play => out.push(Command::JumpTo { at, track }),
        Action::Up => out.push(Command::MoveInQueue {
            at,
            track,
            up: true,
        }),
        Action::Down => out.push(Command::MoveInQueue {
            at,
            track,
            up: false,
        }),
        Action::Remove => out.push(Command::RemoveFromQueue { at, track }),
        Action::Album => super::menu::open(ui, state, target.album),
        Action::Artist => super::menu::open(ui, state, target.artist),
        Action::Reveal => {
            if let Some(file) = target.file {
                super::menu::reveal(&file);
            }
        }
    }
}
