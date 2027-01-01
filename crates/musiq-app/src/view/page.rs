//! Search field (§4), "← Back" (§10), empty states (§6) and choice of the open page.

use crate::i18n::t;
use cpui::{IconName, Key, Shortcut, Style, Ui};
use musiq_core::api::Command;

use super::{browse, download, folders, panel, playlists, queue, settings, tracks};
use crate::nav::Detail;
use crate::state::{Content, Page, State};
use crate::theme::Glass;

pub fn draw(ui: &mut Ui<'_>, state: &mut State, glass: &Glass, out: &mut Vec<Command>) {
    let style = Style::column().w_fill().h_fill().px(12).pt(12).pb(8).gap(8);
    let style = panel(ui, glass, style);
    ui.container(style).children(|ui| {
        search(ui, state, glass);
        back(ui, state);
        state.sync_search();
        let searching = !state.search.is_empty();
        ui.column().w_fill().h_fill().children(|ui| {
            // The Folders page has its own empty state (§17).
            if !searching && state.detail.is_none() && state.page == Page::Folders {
                folders::draw(ui, state, out);
                return;
            }
            // Works with an empty library too.
            if !searching && state.detail.is_none() && state.page == Page::Download {
                download::draw(ui, state, out);
                return;
            }
            // Also opens with an empty library.
            if !searching && state.detail.is_none() && state.page == Page::Settings {
                settings::draw(ui, state, out);
                return;
            }
            if !searching && state.detail.is_none() && state.page == Page::Playlists {
                playlists::draw(ui, state, out);
                return;
            }
            if !searching && state.detail.is_none() && state.page == Page::Queue {
                queue::draw(ui, state, out);
                return;
            }
            match state.content() {
                Content::Loading => {}
                // The detail of a deleted album or artist shows its own state (§14, §16).
                _ if !searching && state.detail.is_some() => browse::draw(ui, state, out),
                Content::Ready if !searching && state.page == Page::Songs => {
                    tracks::songs(ui, state, out);
                }
                Content::Ready => browse::draw(ui, state, out),
                content => empty(ui, content),
            }
        });
    });
}

/// The "← Back" button and its shortcut: Alt+← (Cmd+[ on macOS).
fn back(ui: &mut Ui<'_>, state: &mut State) {
    if state.history.is_empty() {
        return;
    }
    let shortcut = if cfg!(target_os = "macos") {
        Shortcut::command('[')
    } else {
        Shortcut::new(Key::Left).alt()
    };
    let mut pressed = ui.shortcut_pressed(shortcut);
    // Hidden while searching: the results are on top anyway.
    let inner = state.detail.is_some() || state.page == Page::Queue;
    // Details other than albums draw the button left of the name in their header
    // (`browse::head`); for a missing detail it stays here.
    let own = match &state.detail.clone() {
        Some(Detail::Artist(key)) => state.index().is_some_and(|i| i.artist(key).is_some()),
        Some(Detail::Genre(key)) => state.index().is_some_and(|i| i.genre(key).is_some()),
        Some(Detail::Playlist(id)) => state.playlist(*id).is_some(),
        Some(Detail::MostPlayed | Detail::RecentlyPlayed) => true,
        Some(Detail::Album(_)) | None => false,
    };
    if inner && !own && state.search.is_empty() {
        ui.key("back", |ui| {
            ui.row().w_fill().children(|ui| {
                let response = ui.button(t("back")).outline().response();
                if response.clicked() {
                    ui.clear_focus();
                    pressed = true;
                }
            });
        });
    }
    if pressed {
        state.back();
    }
}

pub(super) fn heading(ui: &mut Ui<'_>, text: &str) {
    ui.row().w_fill().pt(8).pb(12).children(|ui| {
        ui.title(text);
    });
}

fn search(ui: &mut Ui<'_>, state: &mut State, glass: &Glass) {
    let theme = ui.theme();
    // Before the field: the focused field must not swallow Esc.
    // With a menu open, Esc closes the menu.
    if !state.search.is_empty() && !state.menu_was_open && ui.take_key(Key::Escape) {
        state.search.clear();
    }
    let field = ui
        .row()
        .w_fill()
        .h(36)
        .pl(12)
        .pr(4)
        .gap(8)
        .items_center()
        .rounded_md()
        .bg(theme.muted)
        .focus_within(|s| s.ring(2, theme.accent));
    field.children(|ui| {
        ui.icon(IconName::Search).text_color(theme.muted_foreground);
        let input = ui
            .text_input(&mut state.search)
            .placeholder(t("search-placeholder"))
            .w_fill()
            .unframed()
            .response();
        if ui.shortcut_pressed(Shortcut::command('f')) {
            ui.focus(&input);
        }
        ui.row()
            .h(24)
            .px(8)
            .gap(4)
            .items_center()
            .rounded(theme.radius_sm)
            .bg(glass.accent_soft)
            .children(|ui| {
                ui.text(t("search-library")).text_sm();
            });
    });
}

fn empty(ui: &mut Ui<'_>, content: Content) {
    let (icon, title, text) = match content {
        Content::NoFolders => (
            IconName::FolderPlus,
            t("empty-library"),
            t("empty-library-description"),
        ),
        Content::Scanning => (
            IconName::Search,
            t("scanning-folder"),
            t("scanning-folder-description"),
        ),
        Content::NoTracks => (IconName::Music, t("no-songs"), t("no-songs-description")),
        Content::Loading | Content::Ready => return,
    };
    let empty = ui.empty(title).icon(icon).description(text);
    if content == Content::Scanning {
        return;
    }
    empty.children(folders::add_button);
}
