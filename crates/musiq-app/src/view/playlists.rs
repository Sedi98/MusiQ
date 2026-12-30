//! The "Playlists" page, name dialog, delete confirmation and M3U import.

use crate::i18n::t;
use std::sync::Arc;

use cpui::{FileDialog, IconName, Sizing, Ui, accesskit::Role};
use musiq_core::api::{Command, FAVORITES, Playlist, TrackId};

use super::widgets::pressable_response;
use crate::nav::Detail;
use crate::state::{Naming, State, plural};
use crate::theme;

pub const MOST_PLAYED: &str = "most-played";
pub const RECENT: &str = "recently-played";
const NAME_DIALOG: &str = "playlist-name";
const DELETE_DIALOG: &str = "playlist-delete";
pub const M3U_DIALOG: &str = "m3u";
const EXPORT_DIALOG: &str = "m3u-export";
/// Height of a list row.
const LINE: f32 = 56.0;

pub fn name(list: &Playlist) -> &str {
    if list.id == FAVORITES {
        t("favorites")
    } else {
        &list.name
    }
}

pub fn draw(ui: &mut Ui<'_>, state: &mut State, out: &mut Vec<Command>) {
    ui.row()
        .w_fill()
        .pt(8)
        .pb(12)
        .gap(8)
        .items_center()
        .children(|ui| {
            ui.title(state.page.name());
            ui.spacer();
            let response = ui
                .button(t("new-playlist"))
                .icon(IconName::Plus)
                .primary()
                .response();
            if response.clicked() {
                ui.clear_focus();
                state.naming = Some(Naming::new(Arc::default()));
            }
            let response = ui.button(t("import-m3u")).outline().response();
            if response.clicked() {
                ui.clear_focus();
                let mut dialog = FileDialog::open_files()
                    .title(t("import-m3u"))
                    .filter("M3U", &["m3u", "m3u8"]);
                if let Some(music) = dirs::audio_dir() {
                    dialog = dialog.directory(music);
                }
                ui.show_file_dialog(M3U_DIALOG, dialog);
            }
        });
    let lists = state.playlists.clone();
    ui.scroll().w_fill().h_fill().gap(2).children(|ui| {
        for list in lists.iter() {
            ui.key(list.id, |ui| row(ui, state, list, out));
            // Fixed rows at the top: after "Favorites".
            if list.id == FAVORITES {
                ui.key("most-played", |ui| {
                    let total = state.most_played.len();
                    let icon = IconName::Play;
                    history(ui, state, Detail::MostPlayed, t(MOST_PLAYED), icon, total);
                });
                ui.key("recent", |ui| {
                    let total = state.recently_played.len();
                    let icon = IconName::History;
                    history(ui, state, Detail::RecentlyPlayed, t(RECENT), icon, total);
                });
            }
        }
    });
}

/// A list built from listening history: cannot be renamed or deleted.
fn history(
    ui: &mut Ui<'_>,
    state: &mut State,
    detail: Detail,
    title: &str,
    icon: IconName,
    total: usize,
) {
    let mut open = false;
    ui.stack().w_fill().h(LINE).children(|ui| {
        let theme = ui.theme();
        ui.row()
            .w_fill()
            .h(LINE)
            .px(8)
            .gap(12)
            .items_center()
            .children(|ui| {
                ui.icon(icon).size(20).text_color(theme.muted_foreground);
                ui.text(title).w_fill().truncate();
                ui.text(plural(total, "track")).text_sm().muted();
            });
        (open, _) = pressable_response(
            ui,
            Sizing::FILL,
            LINE,
            Role::Link,
            title,
            true,
            |p, hovered| {
                if hovered {
                    let (w, h) = p.size();
                    p.rounded(cpui::Rect::new(0.0, 0.0, w, h), theme.radius, theme.muted);
                }
            },
        );
    });
    if open {
        state.open_detail(detail);
        ui.request_repaint();
    }
}

#[derive(Clone, Copy)]
enum Action {
    Play,
    Next,
    Last,
    Rename,
    Delete,
}

fn row(ui: &mut Ui<'_>, state: &mut State, list: &Playlist, out: &mut Vec<Command>) {
    let mut open = false;
    ui.stack().w_fill().h(LINE).children(|ui| {
        let theme = ui.theme();
        ui.row()
            .w_fill()
            .h(LINE)
            .px(8)
            .gap(12)
            .items_center()
            .children(|ui| {
                let icon = if list.id == FAVORITES {
                    IconName::Heart
                } else {
                    IconName::List
                };
                ui.icon(icon).size(20).text_color(theme.muted_foreground);
                ui.text(name(list)).w_fill().truncate();
                ui.text(plural(list.tracks.len(), "track"))
                    .text_sm()
                    .muted();
            });
        let response;
        (open, response) = pressable_response(
            ui,
            Sizing::FILL,
            LINE,
            Role::Link,
            name(list),
            true,
            |p, hovered| {
                if hovered {
                    let (w, h) = p.size();
                    p.rounded(cpui::Rect::new(0.0, 0.0, w, h), theme.radius, theme.muted);
                }
            },
        );
        menu(ui, &response, state, list, out);
    });
    if open {
        state.open_detail(Detail::Playlist(list.id));
        ui.request_repaint();
    }
}

fn menu(
    ui: &mut Ui<'_>,
    on: &cpui::Response,
    state: &mut State,
    list: &Playlist,
    out: &mut Vec<Command>,
) {
    let chosen = ui.context_menu(on).children(|ui| {
        let mut chosen = None;
        let mut item = |ui: &mut Ui<'_>, text: &str, action| {
            if ui.menu_item(text).clicked() {
                chosen = Some(action);
            }
        };
        if !list.tracks.is_empty() {
            item(ui, t("play"), Action::Play);
            item(ui, t("play-next"), Action::Next);
            item(ui, t("add-to-queue"), Action::Last);
        }
        if list.id != FAVORITES {
            item(ui, t("rename"), Action::Rename);
            item(ui, t("delete"), Action::Delete);
        }
        chosen
    });
    let Some(chosen) = chosen else {
        return;
    };
    state.menu_open = true;
    match chosen {
        Some(Action::Play) => out.push(play(&list.tracks)),
        Some(Action::Next) => out.push(Command::PlayNext(list.tracks.clone())),
        Some(Action::Last) => out.push(Command::Enqueue(list.tracks.clone())),
        Some(Action::Rename) => state.naming = Some(Naming::rename(list)),
        Some(Action::Delete) => state.deleting = Some(list.id),
        None => {}
    }
}

/// Save dialog: the file name is the playlist name.
pub fn export(ui: &mut Ui<'_>, state: &mut State, list: &Playlist) {
    state.exporting = Some(list.id);
    let mut dialog = FileDialog::save_file()
        .title(t("export-m3u"))
        .filter("M3U", &["m3u8", "m3u"])
        .file_name(file_name(name(list)));
    if let Some(music) = dirs::audio_dir() {
        dialog = dialog.directory(music);
    }
    ui.show_file_dialog(EXPORT_DIALOG, dialog);
}

/// With a character illegal in file names the Windows dialog does not open.
pub(super) fn file_name(list: &str) -> String {
    let safe = list.replace(|c: char| c.is_control() || r#"<>:"/\|?*"#.contains(c), "_");
    format!("{safe}.m3u8")
}

fn play(tracks: &Arc<[TrackId]>) -> Command {
    Command::PlayFrom {
        tracks: tracks.clone(),
        index: 0,
    }
}

/// Can be opened from any page (menu, import), so `view::draw` calls it.
pub fn dialogs(ui: &mut Ui<'_>, state: &mut State, out: &mut Vec<Command>) {
    if let Some([path]) = ui.file_dialog_result(M3U_DIALOG) {
        out.push(Command::ImportPlaylist(path.clone()));
    }
    if let Some([path]) = ui.file_dialog_result(EXPORT_DIALOG)
        && let Some(id) = state.exporting.take()
    {
        let path = path.clone();
        out.push(Command::ExportPlaylist { id, path });
    }
    name_dialog(ui, state, out);
    delete_dialog(ui, state, out);
}

fn name_dialog(ui: &mut Ui<'_>, state: &mut State, out: &mut Vec<Command>) {
    let Some(naming) = &mut state.naming else {
        return;
    };
    state.menu_open = true;
    if !std::mem::replace(&mut naming.opened, true) {
        ui.open_dialog(NAME_DIALOG);
    }
    let title = match naming.id {
        Some(_) => t("rename"),
        None => t("new-playlist"),
    };
    let mut save = false;
    ui.with_theme(theme::dialog(ui.theme()), |ui| {
        ui.dialog(NAME_DIALOG).title(title).children(|ui| {
            let field = ui
                .text_input(&mut naming.name)
                .placeholder(t("playlist-name"))
                .autofocus()
                .w_fill()
                .response();
            let button = ui.button(t("save")).primary().response();
            save = field.submitted() || button.clicked();
        });
    });
    let name = naming.name.trim().to_owned();
    if save && !name.is_empty() {
        out.push(match naming.id {
            Some(id) => Command::RenamePlaylist { id, name },
            None => Command::CreatePlaylist {
                name,
                tracks: naming.tracks.clone(),
            },
        });
        ui.close_dialog(NAME_DIALOG);
        state.naming = None;
    } else if ui.dialog_dismissed(NAME_DIALOG) {
        state.naming = None;
    }
}

fn delete_dialog(ui: &mut Ui<'_>, state: &mut State, out: &mut Vec<Command>) {
    let Some(id) = state.deleting else {
        return;
    };
    state.menu_open = true;
    if !std::mem::replace(&mut state.delete_opened, true) {
        ui.open_dialog(DELETE_DIALOG);
    }
    let confirmed = ui.with_theme(theme::dialog(ui.theme()), |ui| {
        ui.alert_dialog(DELETE_DIALOG, t("delete-playlist-title"))
            .description(t("delete-playlist-description"))
            .cancel(t("cancel"))
            .confirm(t("delete"))
            .danger()
            .confirmed()
    });
    if confirmed {
        out.push(Command::DeletePlaylist(id));
        // Do not stay on the page of the deleted playlist.
        if state.detail == Some(Detail::Playlist(id)) {
            state.back();
        }
    }
    if confirmed || ui.dialog_dismissed(DELETE_DIALOG) {
        (state.deleting, state.delete_opened) = (None, false);
    }
}
