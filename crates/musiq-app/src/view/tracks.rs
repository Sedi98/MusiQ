//! Track list (docs/pages.md §10, §12): a virtual table with 48 px rows.

use crate::i18n::t;
use std::time::Duration;

use cpui::{
    Align, Bitmap, Color, IconName, Rect, Sort, SortDirection, TableColumn, Theme, Ui,
    accesskit::Role,
};
use musiq_core::api::{Command, FAVORITES, PlaybackState};

use super::menu::{self, Target};
use crate::songs::SortBy;
use crate::state::{State, artist, plural, title};

pub const ROW: f32 = 48.0;
/// Column of the heart and "…" buttons.
pub const ACTIONS: f32 = 88.0;
pub const THUMB: f32 = 32.0;
/// The Album column is hidden when the page is narrower than this.
pub const NARROW: f32 = 640.0;
/// Sidebar, right panel and gaps: the page is this much narrower than the window.
pub fn beside(state: &State) -> f32 {
    let aside = if state.aside > 0.0 {
        state.aside + super::GAP
    } else {
        0.0
    };
    super::SIDEBAR + 3.0 * super::GAP + aside
}

/// The Album (and Year) column does not fit. With the right panel open the limit is
/// higher: at 640-700 px only a few letters of the "Title" column would remain.
pub fn narrow(state: &State, window: f32) -> bool {
    let from = if state.aside > 0.0 {
        NARROW + 120.0
    } else {
        NARROW
    };
    window - beside(state) < from
}
/// Equalizer frame interval.
pub const BEAT: Duration = Duration::from_millis(100);

/// The "All songs" page.
pub fn songs(ui: &mut Ui<'_>, state: &mut State, out: &mut Vec<Command>) {
    let Some(library) = state.library.clone() else {
        return;
    };
    let ids = state.songs.ids(&library);
    let theme = ui.theme();
    ui.row()
        .w_fill()
        .pt(8)
        .pb(12)
        .gap(12)
        .items_center()
        .children(|ui| {
            ui.title(state.page.name());
            ui.text(plural(ids.len(), "track")).muted();
        });

    let wide = !narrow(state, ui.window_size().0);
    // A column and its sort key.
    let mut shown = vec![
        (TableColumn::new("#").w(48), None),
        (
            TableColumn::new(t("column-title")).w_fill(),
            Some(SortBy::Title),
        ),
        (
            TableColumn::new(t("column-artist")).w_fill(),
            Some(SortBy::Artist),
        ),
    ];
    if wide {
        shown.push((
            TableColumn::new(t("column-album")).w_fill(),
            Some(SortBy::Album),
        ));
    }
    if wide {
        let year = TableColumn::new(t("column-year")).w(64).align(Align::End);
        shown.push((year, Some(SortBy::Year)));
    }
    let duration = TableColumn::new(t("column-duration"))
        .w(80)
        .align(Align::End);
    shown.push((duration, Some(SortBy::Duration)));
    shown.push((TableColumn::new("").w(ACTIONS), None));
    let columns: Vec<_> = shown
        .iter()
        .map(|&(column, by)| match by {
            Some(_) => column.sortable(),
            None => column,
        })
        .collect();

    let direction = match state.songs.descending {
        true => SortDirection::Descending,
        false => SortDirection::Ascending,
    };
    let column = shown.iter().position(|(_, by)| *by == Some(state.songs.by));
    let mut sort = column.map(|column| Sort { column, direction });

    let before = state
        .songs
        .selected
        .and_then(|selected| ids.iter().position(|&id| id == selected));
    let mut selected = before;

    let playing = state.snapshot.as_ref().and_then(|s| s.track);
    let moving = state.playback() == PlaybackState::Playing && state.motion();
    if moving {
        state.beat = ui.elapsed().as_secs_f32();
    }
    let beat = state.beat;
    let favorites: std::collections::HashSet<_> = state
        .playlist(FAVORITES)
        .map(|list| list.tracks.iter().copied().collect())
        .unwrap_or_default();
    // The "…" menu is declared after the table, where `state` is free.
    let mut more = state.more_row;
    let motion = state.motion();
    let mut trigger = None;
    let thumbs = &mut state.thumbs;

    let response = ui.with_theme(table_theme(theme), |ui| {
        ui.table(&columns, ids.len())
            .row_height(ROW)
            .h_fill()
            .scrollbar_gutter()
            .selected(&mut selected)
            .sort(&mut sort)
            .show(|row, index| {
                let id = ids[index];
                let Some(track) = library.track(id) else {
                    return;
                };
                let current = playing == Some(id);
                row.cell(|ui| {
                    if !current {
                        ui.text(index + 1).text_sm().muted().tabular_nums(true);
                        return;
                    }
                    equalizer(ui, beat, theme.accent);
                    if moving {
                        ui.request_repaint_after(BEAT);
                    }
                });
                row.cell(|ui| {
                    ui.row().fill().gap(12).items_center().children(|ui| {
                        cover(ui, thumbs.get(id, out).as_ref(), THUMB);
                        let name = ui.text(title(track)).w_fill().truncate();
                        if current {
                            name.font_semibold();
                        }
                    });
                });
                row.text(artist(track)).truncate();
                if wide {
                    let album = track.album.as_deref().unwrap_or("—");
                    row.text(album).truncate();
                    let year = track.year.map(|year| year.to_string());
                    row.text(year.as_deref().unwrap_or("—"))
                        .muted()
                        .tabular_nums(true);
                }
                row.text(length(track.duration)).muted().tabular_nums(true);
                row.cell(|ui| {
                    ui.row().gap(4).items_center().children(|ui| {
                        let favorite = favorites.contains(&id);
                        let (heart, clicked, response) =
                            menu::row_buttons(ui, id, favorite, theme.accent, motion);
                        if heart {
                            out.push(Command::ToggleFavorite(id));
                        }
                        if clicked {
                            more = Some(id);
                        }
                        if more == Some(id) {
                            trigger = Some(response);
                        }
                    });
                });
            })
    });

    state.more_row = more;
    if let (Some(id), Some(trigger)) = (more, trigger) {
        let at = ids.iter().position(|&other| other == id);
        menu::dropdown(ui, &trigger, state, out, |state| Target {
            play: at.map(|at| (ids.clone(), at)),
            ..Target::track(state, id)
        });
    }

    // With a menu open the mouse is not over the row, so the row is remembered at
    // right-click time.
    let table = response.response();
    if table.secondary_clicked() {
        state.menu_row = response.hovered().and_then(|at| ids.get(at).copied());
        selected = response.hovered().or(selected);
    }
    if let Some(id) = state.menu_row {
        let at = ids.iter().position(|&other| other == id);
        menu::show(ui, &table, state, out, |state| Target {
            play: at.map(|at| (ids.clone(), at)),
            ..Target::track(state, id)
        });
    }

    // cpui scrolls to the selected row when its index changes.
    let area = response.response();
    // No selection means no jump, so that frame's scrolling is not lost.
    if std::mem::take(&mut state.songs.keep_scroll) && before.is_some() {
        ui.set_scroll_offset(&area, state.songs.offset);
        ui.request_repaint();
    } else {
        state.songs.offset = ui.scroll_offset(&area);
    }

    if selected != before {
        state.songs.selected = selected.and_then(|index| ids.get(index).copied());
    }
    // A single click plays; the second of two clicks does not restart. Without a
    // click, `activated` is Enter in the table.
    let clicks = response.response();
    let play = if clicks.clicked() {
        response.hovered().filter(|_| clicks.clicks() == 1)
    } else {
        response.activated()
    };
    if let Some(index) = play
        && index < ids.len()
    {
        out.push(Command::PlayFrom {
            tracks: ids.clone(),
            index,
        });
    }
    if response.sort_changed() {
        match sort {
            Some(sort) => {
                if let Some(by) = shown[sort.column].1 {
                    let descending = sort.direction == SortDirection::Descending;
                    state.songs.sort(by, descending);
                }
            }
            // cpui's third click cancels sorting; we flip the direction instead.
            None => {
                let by = state.songs.by;
                state.songs.sort(by, false);
            }
        }
        // Draw the new order right away.
        ui.request_repaint();
    }
}

/// Cover; a placeholder icon if there is none.
pub(super) fn cover(ui: &mut Ui<'_>, bitmap: Option<&Bitmap>, side: f32) {
    match bitmap {
        Some(bitmap) => {
            ui.image(bitmap).size(side, side);
        }
        None => {
            let theme = ui.theme();
            let place = ui.row().w(side).h(side).center();
            place.rounded_md().bg(theme.muted).children(|ui| {
                ui.icon(IconName::Music)
                    .size((side * 0.4).min(48.0))
                    .text_color(theme.muted_foreground);
            });
        }
    }
}

/// `3:07`; "—" if unknown.
pub(super) fn length(duration: Option<Duration>) -> String {
    match duration {
        Some(d) => {
            let s = d.as_secs();
            format!("{}:{:02}", s / 60, s % 60)
        }
        None => "—".to_owned(),
    }
}

/// cpui's table tints the selected row with `accent` and draws a frame; here the
/// selection is neutral (§2, DESIGN.md `selected`) and the frame is the panel's.
///
/// On hover cpui replaces the transparency of `muted` (`alpha(hover)`), so `muted`
/// must be opaque here, otherwise the row turns black or white.
fn table_theme(theme: Theme) -> Theme {
    Theme {
        accent: theme.foreground,
        muted: theme.surface.mix(theme.foreground, 0.05),
        border: theme.border.alpha(0.0),
        ..theme
    }
}

/// Marker of the playing track; frozen while `beat` does not change.
pub(super) fn equalizer(ui: &mut Ui<'_>, beat: f32, color: Color) {
    ui.canvas(14, 14)
        .aria_role(Role::Image)
        .aria_label(t("playing"))
        .paint(|p| {
            // Period and offset of each bar (docs/mockup.html `.eq`).
            for (i, (period, shift)) in [(0.9, 0.0), (0.6, 0.4), (0.75, 0.2)]
                .into_iter()
                .enumerate()
            {
                let phase = (beat + shift) / period;
                let wave = 0.5 - 0.5 * (phase * std::f32::consts::PI).cos();
                let height = 14.0 * (0.25 + 0.75 * wave);
                let bar = Rect::new(i as f32 * 5.0, 14.0 - height, 3.0, height);
                p.rounded(bar, 1.0, color);
            }
        });
}
