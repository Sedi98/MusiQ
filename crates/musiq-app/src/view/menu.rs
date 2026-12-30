//! Right-click menu of a track, album and artist.

use crate::i18n::{t, tr};
use std::path::Path;
use std::sync::Arc;

use cpui::{Align, Color, IconName, Response, Ui};
use musiq_core::api::{Command, FAVORITES, TrackId};

use super::widgets::{Heart, more_button};
use crate::nav::Detail;
use crate::state::{Naming, State, counted, title};
use crate::tag_form::TagForm;
use crate::theme;

const DELETE_DIALOG: &str = "delete-tracks";
const NAME_LIMIT: usize = 32;

/// What the menu belongs to.
#[derive(Default)]
pub struct Target {
    /// Sent by "Play next" and "Add to queue".
    pub tracks: Arc<[TrackId]>,
    /// "Play": the list and start; `None` = `tracks` from the beginning.
    pub play: Option<(Arc<[TrackId]>, usize)>,
    pub album: Option<Detail>,
    pub artist: Option<Detail>,
    /// Single track: the "Favorites" item.
    pub track: Option<TrackId>,
    /// A row on a playlist page: (playlist, position).
    pub entry: Option<(u32, usize)>,
    /// "Show in folder".
    pub file: Option<std::path::PathBuf>,
    /// Temporary track: only the playback items and "Show in folder".
    pub guest: bool,
}

impl Target {
    /// One track: links from its tags, file path from the library.
    pub fn track(state: &State, id: TrackId) -> Self {
        let track = state.library.as_deref().and_then(|l| l.track(id));
        let guest = state.is_guest(id);
        let listed = track.filter(|_| !guest);
        Self {
            tracks: [id].into(),
            play: None,
            album: listed.and_then(|t| t.album_key()).map(Detail::Album),
            artist: listed.map(|t| Detail::Artist(t.artist_key())),
            file: track.map(|t| t.path.clone()),
            track: (!guest).then_some(id),
            entry: None,
            guest,
        }
    }
}

#[derive(Clone, Copy)]
enum Action {
    Play,
    Next,
    Last,
    Album,
    Artist,
    Reveal,
    Edit,
    Favorite,
    AddTo(u32),
    NewList,
    Remove,
    Up,
    Down,
    Delete,
}

/// Right-click menu.
pub fn show(
    ui: &mut Ui<'_>,
    on: &Response,
    state: &mut State,
    out: &mut Vec<Command>,
    target: impl FnOnce(&State) -> Target,
) {
    let mut shared = None;
    let chosen = ui
        .context_menu(on)
        .children(|ui| items(ui, state, shared.insert(target(state))));
    apply(ui, state, out, chosen, shared);
}

/// The same menu from the "…" button.
pub fn dropdown(
    ui: &mut Ui<'_>,
    on: &Response,
    state: &mut State,
    out: &mut Vec<Command>,
    target: impl FnOnce(&State) -> Target,
) {
    let mut shared = None;
    let chosen = ui
        .dropdown_menu(on)
        .align(Align::End)
        .children(|ui| items(ui, state, shared.insert(target(state))));
    // cpui returns focus to the button: the next Space would open the menu.
    if matches!(chosen, Some(Some(_))) {
        ui.clear_focus();
    }
    apply(ui, state, out, chosen, shared);
}

fn items(ui: &mut Ui<'_>, state: &State, target: &Target) -> Option<Action> {
    let mut chosen = None;
    let mut item = |ui: &mut Ui<'_>, icon: IconName, text: &str, action| {
        if ui.menu_item(text).icon(icon).clicked() {
            chosen = Some(action);
        }
    };
    item(ui, IconName::Play, t("play"), Action::Play);
    item(ui, IconName::SkipForward, t("play-next"), Action::Next);
    item(ui, IconName::List, t("add-to-queue"), Action::Last);
    ui.menu_separator();
    if let Some(track) = target.track {
        let text = if state.favorite(track) {
            t("favorite-remove")
        } else {
            t("favorite-add")
        };
        item(ui, IconName::Heart, text, Action::Favorite);
    }
    let mut added = None;
    let lists = state.playlists.clone();
    let mut playlists = |ui: &mut Ui<'_>| {
        if ui
            .menu_item(t("new-playlist-menu"))
            .icon(IconName::Plus)
            .clicked()
        {
            added = Some(Action::NewList);
        }
        let own = lists.len() - 1;
        if own == 0 {
            return;
        }
        // The menu panel does not scroll: a long list would leave the window.
        let row = ui.theme().row_height;
        let height = (own as f32 * row).min(ui.window_size().1 - 3.0 * row);
        ui.scroll().w_fill().h(height).children(|ui| {
            for list in lists.iter().filter(|list| list.id != FAVORITES) {
                ui.key(list.id, |ui| {
                    if ui.menu_item(&list.name).clicked() {
                        added = Some(Action::AddTo(list.id));
                    }
                });
            }
        });
    };
    if !target.guest {
        ui.submenu(t("add-to-playlist"))
            .icon(IconName::Plus)
            .children(&mut playlists);
    }
    if let Some((_, at)) = target.entry {
        if at > 0 {
            item(ui, IconName::ArrowUp, t("move-up"), Action::Up);
        }
        item(ui, IconName::ArrowDown, t("move-down"), Action::Down);
        item(
            ui,
            IconName::Trash,
            t("remove-from-playlist"),
            Action::Remove,
        );
    }
    if target.album.is_some() || target.artist.is_some() || target.file.is_some() {
        ui.menu_separator();
    }
    if target.album.is_some() {
        item(ui, IconName::Music, t("go-to-album"), Action::Album);
    }
    if target.artist.is_some() {
        item(ui, IconName::User, t("go-to-artist"), Action::Artist);
    }
    if target.file.is_some() {
        item(ui, IconName::Folder, t("show-in-folder"), Action::Reveal);
    }
    // A track row has `track`, an album card only `album`.
    if !target.guest {
        if target.track.is_some() {
            item(ui, IconName::Edit, t("edit-tags"), Action::Edit);
        } else if target.album.is_some() {
            item(ui, IconName::Edit, t("edit-album-tags"), Action::Edit);
        }
    }
    let delete = match (target.track, &target.album) {
        _ if target.guest => None,
        (Some(_), _) => Some(t("delete-from-computer")),
        (None, Some(_)) => Some(t("delete-album-from-computer")),
        (None, None) => None,
    };
    if let Some(text) = delete {
        ui.menu_separator();
        item(ui, IconName::Trash, text, Action::Delete);
    }
    added.or(chosen)
}

/// Heart and "…" buttons at the end of a track row.
pub fn row_buttons(
    ui: &mut Ui<'_>,
    id: TrackId,
    favorite: bool,
    accent: Color,
    motion: bool,
) -> (bool, bool, Response) {
    let heart = Heart {
        on: favorite,
        color: ui.theme().muted_foreground,
        accent,
        enabled: true,
        motion,
    };
    let heart = heart.show(ui, id);
    let (more, response) = more_button(ui);
    (heart, more, response)
}

fn apply(
    ui: &mut Ui<'_>,
    state: &mut State,
    out: &mut Vec<Command>,
    chosen: Option<Option<Action>>,
    shared: Option<Target>,
) {
    let Some(chosen) = chosen else {
        return;
    };
    state.menu_open = true;
    let (Some(action), Some(target)) = (chosen, shared) else {
        return;
    };
    match action {
        Action::Play => {
            let (tracks, index) = target.play.unwrap_or((target.tracks, 0));
            out.push(Command::PlayFrom { tracks, index });
        }
        Action::Next => out.push(Command::PlayNext(target.tracks)),
        Action::Last => out.push(Command::Enqueue(target.tracks)),
        Action::Album => open(ui, state, target.album),
        Action::Artist => open(ui, state, target.artist),
        Action::Reveal => {
            if let Some(file) = target.file {
                reveal(&file);
            }
        }
        Action::Edit => {
            let album = target.track.is_none();
            let tracks = match target.track {
                Some(track) => [track].into(),
                None => target.tracks,
            };
            state.editing = state
                .library
                .as_deref()
                .and_then(|library| TagForm::new(library, tracks, album));
            ui.request_repaint();
        }
        Action::Favorite => {
            if let Some(track) = target.track {
                out.push(Command::ToggleFavorite(track));
            }
        }
        Action::AddTo(id) => out.push(Command::AddToPlaylist {
            id,
            tracks: target.tracks,
        }),
        Action::NewList => state.naming = Some(Naming::new(target.tracks)),
        Action::Delete => {
            state.trashing = Some(match target.track {
                Some(track) => [track].into(),
                None => target.tracks,
            });
            ui.request_repaint();
        }
        Action::Remove | Action::Up | Action::Down => {
            let (Some((id, at)), Some(track)) = (target.entry, target.track) else {
                return;
            };
            out.push(match action {
                Action::Remove => Command::RemoveFromPlaylist { id, at, track },
                _ => Command::MoveInPlaylist {
                    id,
                    at,
                    track,
                    up: matches!(action, Action::Up),
                },
            });
        }
    }
}

/// A long name without spaces (a file name) does not wrap in the dialog, it overflows.
fn shortened(name: &str) -> std::borrow::Cow<'_, str> {
    match name.char_indices().nth(NAME_LIMIT) {
        Some((end, _)) => format!("{}…", &name[..end]).into(),
        None => name.into(),
    }
}

/// Confirmation of deletion from disk.
pub(super) fn delete_dialog(ui: &mut Ui<'_>, state: &mut State, out: &mut Vec<Command>) {
    let Some(tracks) = state.trashing.clone() else {
        return;
    };
    state.menu_open = true;
    if !std::mem::replace(&mut state.trash_opened, true) {
        ui.open_dialog(DELETE_DIALOG);
    }
    let (heading, text) = match tracks[..] {
        [id] => {
            let name = state
                .library
                .as_deref()
                .and_then(|library| library.track(id))
                .map(title)
                .unwrap_or_else(|| t("track-fallback").into());
            (
                t("delete-song-title").to_owned(),
                tr!(
                    "delete-song-description",
                    name = shortened(&name).to_string()
                ),
            )
        }
        _ => (
            counted("delete-songs-title", tracks.len()),
            t("delete-songs-description").to_owned(),
        ),
    };
    let confirmed = ui.with_theme(theme::dialog(ui.theme()), |ui| {
        ui.alert_dialog(DELETE_DIALOG, &heading)
            .description(&text)
            .cancel(t("cancel"))
            .confirm(t("delete"))
            .danger()
            .confirmed()
    });
    if confirmed {
        out.push(Command::DeleteTracks(tracks));
    }
    if confirmed || ui.dialog_dismissed(DELETE_DIALOG) {
        (state.trashing, state.trash_opened) = (None, false);
    }
}

pub(super) fn open(ui: &mut Ui<'_>, state: &mut State, detail: Option<Detail>) {
    if let Some(detail) = detail {
        state.open_detail(detail);
        ui.request_repaint();
    }
}

/// Shows the file in the OS file manager; does nothing on failure.
pub(super) fn reveal(file: &Path) {
    use std::process::Command;
    #[cfg(target_os = "windows")]
    let spawned = {
        use std::os::windows::process::CommandExt;
        let mut arg = std::ffi::OsString::from("/select,\"");
        arg.push(file);
        arg.push("\"");
        // `arg` would quote a path with spaces itself and explorer could not read it.
        Command::new("explorer").raw_arg(arg).spawn()
    };
    #[cfg(target_os = "macos")]
    let spawned = Command::new("open").arg("-R").arg(file).spawn();
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let spawned = Command::new("xdg-open")
        .arg(file.parent().unwrap_or(file))
        .spawn();
    match spawned {
        // No zombie left; explorer returns 1 even on success, so the result is ignored.
        Ok(mut child) => {
            std::thread::spawn(move || child.wait());
        }
        Err(error) => eprintln!("could not open the file manager: {error}"),
    }
}
