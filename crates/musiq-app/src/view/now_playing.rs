//! The "Now playing" panel on the right (docs/pages.md §26): cover and title stay
//! put, the "Lyrics / About / Queue" tabs below take the remaining height.

use crate::i18n::{t, tr};
use std::sync::Arc;
use std::time::Duration;

use cpui::{
    Align, Color, Font, FontWeight, IconName, Painter, Rect, Sizing, Style, Ui, accesskit::Role,
};
use musiq_core::api::{Command, Details, Lyrics, PlaybackState, Track, TrackId};

use super::tracks::{THUMB, cover, length};
use super::widgets::{IconButton, pressable};
use super::{ASIDE, menu, panel};
use crate::nav::Detail;
use crate::state::{AsideTab, Page, State, artist, count, counted, plural, title};
use crate::theme::Glass;

/// Inner padding of the panel.
const PAD: f32 = 16.0;
/// Largest and smallest side of the cover; with less room there is no cover.
const COVER: f32 = 236.0;
const COVER_MIN: f32 = 96.0;
/// Part of the window height not left to the cover: title bar, PlayerBar,
/// panel header, title, tabs and the minimum tab height.
const BESIDE_COVER: f32 = 520.0;
const TAB: f32 = 30.0;
const QUEUE_ROW: f32 = 48.0;
/// Lines visible above the current lyric.
const LINES_ABOVE: usize = 2;

pub fn draw(ui: &mut Ui<'_>, state: &mut State, glass: &Glass, out: &mut Vec<Command>) {
    let Some(track) = state.current().cloned() else {
        return;
    };
    // `State::apply` returns one command and that is the cover; so this is requested here.
    if state.details_asked != Some(track.id) {
        state.details_asked = Some(track.id);
        out.push(Command::LoadDetails(track.id));
    }
    let height = ui.window_size().1;
    let style = panel(ui, glass, Style::column().w(ASIDE).h_fill().p(PAD).gap(12));
    ui.container(style).children(|ui| {
        header(ui, state, &track);
        let side = (height - BESIDE_COVER).min(COVER).floor();
        if side >= COVER_MIN {
            ui.row().w_fill().justify_center().children(|ui| {
                cover(ui, state.cover.rounded.as_ref(), side);
            });
        }
        ui.key("name", |ui| name(ui, state, &track));
        ui.key("tabs", |ui| tabs(ui, state));
        // Each track and tab has its own scroll state.
        ui.key((track.id.0, state.aside_tab as u8), |ui| {
            ui.column()
                .w_fill()
                .h_fill()
                .children(|ui| match state.aside_tab {
                    AsideTab::Lyrics => lyrics(ui, state, &track, out),
                    AsideTab::About => about(ui, state, &track),
                    AsideTab::Queue => queue(ui, state, out),
                });
        });
    });
}

/// Album name (click: album), "Show in folder" and the close button.
fn header(ui: &mut Ui<'_>, state: &mut State, track: &Track) {
    let color = ui.theme().muted_foreground;
    let album = track.album_key().filter(|_| !state.is_guest(track.id));
    ui.row().w_fill().gap(4).items_center().children(|ui| {
        ui.column().w_fill().min_w(0).children(|ui| {
            let name = track.album.as_deref().unwrap_or_else(|| t("now-playing"));
            let enabled = album.is_some();
            if link(
                ui,
                name,
                color,
                (13.0, FontWeight::SEMIBOLD),
                enabled,
                true,
                Align::Start,
            ) {
                menu::open(ui, state, album.map(Detail::Album));
            }
        });
        let button = IconButton::plain(color);
        if button.show(ui, IconName::Folder, t("show-in-folder")) {
            menu::reveal(&track.path);
        }
        let button = IconButton::plain(color);
        if button.show(ui, IconName::Close, t("close-panel")) {
            state.prefs.panel = false;
            ui.request_repaint();
        }
    });
}

fn name(ui: &mut Ui<'_>, state: &mut State, track: &Track) {
    let theme = ui.theme();
    let guest = state.is_guest(track.id);
    ui.column().w_fill().gap(2).items_center().children(|ui| {
        ui.text(title(track))
            .w_fill()
            .text_size(20)
            .font_bold()
            .text_align(Align::Center)
            .line_clamp(2);
        let name = artist(track);
        let color = theme.muted_foreground;
        let align = Align::Center;
        if link(
            ui,
            name,
            color,
            (14.0, FontWeight::NORMAL),
            !guest,
            true,
            align,
        ) {
            menu::open(ui, state, Some(Detail::Artist(track.artist_key())));
        }
    });
}

/// Clickable text with a chosen color (split into lines). `true` = pressed. Plain
/// text takes no clicks, so the whole text is one link.
fn link(
    ui: &mut Ui<'_>,
    text: &str,
    color: Color,
    (size, weight): (f32, FontWeight),
    enabled: bool,
    one_line: bool,
    align: Align,
) -> bool {
    let mut element = ui
        .rich_text(|t| {
            if enabled {
                t.link(text, ()).text_color(color).font_weight(weight);
            } else {
                t.text(text).text_color(color).font_weight(weight);
            }
        })
        .text_size(size)
        .text_align(align)
        .w_fill();
    if one_line {
        element = element.truncate();
    }
    let clicked = element.clicked_key().is_some();
    if clicked {
        ui.clear_focus();
    }
    clicked
}

fn tabs(ui: &mut Ui<'_>, state: &mut State) {
    let width = ((ASIDE - 2.0 * PAD - 8.0) / 3.0).floor();
    let theme = ui.theme();
    let group = ui.row().w_fill().p(2).gap(2).rounded(theme.radius);
    group.bg(theme.muted).children(|ui| {
        for (tab, name) in [
            (AsideTab::Lyrics, t("tab-lyrics")),
            (AsideTab::About, t("tab-about")),
            (AsideTab::Queue, t("tab-queue")),
        ] {
            let selected = state.aside_tab == tab;
            // Not keyed by the name: two translations may be equal.
            ui.key(tab as u8, |ui| {
                // The PlayerBar also has "Queue": the screen reader must tell them apart.
                let label = tr!("tab-label", name = name);
                let paint = |p: &mut Painter<'_>, hovered: bool| {
                    let theme = *p.theme();
                    let (w, h) = p.size();
                    let area = Rect::new(0.0, 0.0, w, h);
                    if selected {
                        p.rounded(area, theme.radius_sm, theme.surface);
                    } else if hovered {
                        p.rounded(area, theme.radius, theme.muted);
                    }
                    let mut font = Font::ui(theme.font_size_sm);
                    let mut color = theme.muted_foreground;
                    if selected {
                        font = font.weight(FontWeight::SEMIBOLD);
                        color = theme.foreground;
                    }
                    let x = (w - p.measure(font, name)) / 2.0;
                    let y = (h - theme.font_size_sm * 1.35) / 2.0;
                    p.text(font, (x, y), name, color);
                };
                if pressable(ui, width, TAB, Role::Tab, &label, true, paint) && !selected {
                    state.aside_tab = tab;
                    state.lyrics_followed = None;
                    ui.request_repaint();
                }
            });
        }
    });
}

/// `None` for a track whose reply has not arrived.
fn details<'a>(state: &'a State, track: &Track) -> Option<&'a Arc<Details>> {
    let (id, details) = state.details.as_ref()?;
    (*id == track.id).then_some(details)
}

fn lyrics(ui: &mut Ui<'_>, state: &mut State, track: &Track, out: &mut Vec<Command>) {
    // `Arc`, not a copy: this function runs every frame.
    let Some(found) = details(state, track).cloned() else {
        return;
    };
    let theme = ui.theme();
    match &found.lyrics {
        Lyrics::None => {
            ui.column()
                .w_fill()
                .h_fill()
                .gap(4)
                .items_center()
                .justify_center()
                .children(|ui| {
                    ui.text(t("no-lyrics")).text_sm().muted();
                    ui.text(t("no-lyrics-hint")).text_sm().muted();
                });
        }
        Lyrics::Plain(lines) => {
            ui.list(lines.len())
                .estimated_row_height(24.0)
                .h_fill()
                .scrollbar_gutter()
                .row_key(|at| at)
                .show(|ui, at| {
                    // An empty line separates stanzas.
                    let line = &lines[at];
                    ui.text(if line.is_empty() { " " } else { line })
                        .w_fill()
                        .text_size(16);
                });
        }
        Lyrics::Synced(lines) => {
            let position = state
                .snapshot
                .as_ref()
                .map_or(Duration::ZERO, |s| s.position.get());
            let seekable = matches!(
                state.playback(),
                PlaybackState::Playing | PlaybackState::Paused
            );
            let current = current_line(lines, position);
            let list = ui
                .list(lines.len())
                .estimated_row_height(36.0)
                .h_fill()
                .scrollbar_gutter()
                .row_key(|at| at)
                .show(|ui, at| {
                    let (time, text) = &lines[at];
                    let text = if text.is_empty() { "♪" } else { text };
                    let color = match current {
                        Some(now) if at == now => theme.accent,
                        Some(now) if at < now => theme.muted_foreground,
                        _ => theme.foreground,
                    };
                    ui.column().w_fill().py(5).children(|ui| {
                        if link(
                            ui,
                            text,
                            color,
                            (19.0, FontWeight::BOLD),
                            seekable,
                            false,
                            Align::Start,
                        ) {
                            out.push(Command::Seek(*time));
                        }
                    });
                });
            if let Some(row) = follow(&mut state.lyrics_followed, current) {
                ui.set_top_row(&list, row, 0.0);
                ui.request_repaint();
            }
        }
    }
}

/// The line the list should scroll to. Only when the current line changes, so
/// you can browse by hand in between. Returning before the first word scrolls up.
fn follow(followed: &mut Option<usize>, current: Option<usize>) -> Option<usize> {
    if *followed == current {
        return None;
    }
    *followed = current;
    Some(current.unwrap_or(0).saturating_sub(LINES_ABOVE))
}

/// The last line that started by the given position.
fn current_line(lines: &[(Duration, String)], position: Duration) -> Option<usize> {
    lines
        .partition_point(|&(time, _)| time <= position)
        .checked_sub(1)
}

/// Name on the left, value on the right.
fn fact(ui: &mut Ui<'_>, name: &str, value: &str) {
    ui.row().w_fill().gap(12).children(|ui| {
        ui.text(name).text_sm().muted();
        ui.spacer();
        ui.row().max_w(180.0).children(|ui| {
            ui.text(value)
                .text_sm()
                .text_align(Align::End)
                .line_clamp(2);
        });
    });
}

fn about(ui: &mut Ui<'_>, state: &mut State, track: &Track) {
    let mut credits = vec![(t("fact-artist"), artist(track).to_owned())];
    let mut facts: Vec<(&str, String)> = Vec::new();
    if let Some(year) = track.year {
        facts.push((t("fact-year"), year.to_string()));
    }
    if let Some(genre) = &track.genre {
        facts.push((t("fact-genre"), genre.clone()));
    }
    if let Some(number) = track.number {
        facts.push((t("fact-track-number"), number.to_string()));
    }
    facts.push((t("fact-duration"), length(track.duration)));
    if let Some(details) = details(state, track) {
        credits.extend(
            [
                (t("fact-composer"), &details.composer),
                (t("fact-lyricist"), &details.lyricist),
                (t("fact-producer"), &details.producer),
                (t("fact-label"), &details.label),
            ]
            .into_iter()
            .filter_map(|(role, name)| Some((role, name.clone()?))),
        );
        let rows = [
            (
                t("fact-format"),
                [
                    details.format.clone(),
                    details.bitrate.map(|n| format!("{n} kbit/s")),
                ],
            ),
            (
                t("fact-audio"),
                [details.sample_rate.map(khz), details.channels.map(channels)],
            ),
        ];
        for (name, parts) in rows {
            let parts: Vec<_> = parts.into_iter().flatten().collect();
            if !parts.is_empty() {
                facts.push((name, parts.join(" · ")));
            }
        }
        if let Some(size) = details.size {
            facts.push((t("fact-size"), megabytes(size)));
        }
    }
    let played = state.most_played.iter().find(|(id, _)| *id == track.id);
    if let Some(&(_, times)) = played {
        facts.push((t("fact-plays"), count(times as usize)));
    }
    let listed = !state.is_guest(track.id);
    if let Some(index) = state.index().filter(|_| listed)
        && let Some(at) = index.artist(&track.artist_key())
    {
        let found = &index.artists[at];
        let line = format!(
            "{} · {}",
            plural(found.tracks.len(), "song"),
            plural(found.albums.len(), "album")
        );
        facts.push((t("fact-by-artist"), line));
    }
    if let Some(file) = track.path.file_name() {
        facts.push((t("fact-file"), file.to_string_lossy().into_owned()));
    }
    let line = ui.theme().border;
    let area = ui.scroll().w_fill().h_fill().gap(8).scrollbar_gutter();
    area.children(|ui| {
        for (role, name) in &credits {
            ui.column().w_fill().children(|ui| {
                ui.text(name).w_fill().line_clamp(2);
                ui.text(*role).text_sm().muted();
            });
        }
        ui.column().w_fill().h(1).bg(line).children(|_| {});
        for (name, value) in &facts {
            fact(ui, name, value);
        }
    });
}

fn khz(hz: u32) -> String {
    let khz = f64::from(hz) / 1000.0;
    format!("{khz} kHz")
}

fn channels(n: u8) -> String {
    match n {
        1 => t("channels-mono").to_owned(),
        2 => t("channels-stereo").to_owned(),
        n => counted("channels-other", n.into()),
    }
}

fn megabytes(bytes: u64) -> String {
    format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
}

/// Tracks waiting in the queue.
fn queue(ui: &mut Ui<'_>, state: &mut State, out: &mut Vec<Command>) {
    let (tracks, current) = state.queue.clone();
    let from = current + 1;
    let waiting: &[TrackId] = tracks.get(from..).unwrap_or_default();
    let accent = ui.theme().accent;
    ui.column().w_fill().h_fill().gap(4).children(|ui| {
        ui.row().w_fill().gap(8).items_center().children(|ui| {
            ui.row().w_fill().children(|ui| {
                ui.text(tr!("waiting", n = count(waiting.len())))
                    .text_sm()
                    .muted();
            });
            // Fixed, wide enough for the longest translation; the text is right-aligned.
            ui.row().w(140).justify_end().children(|ui| {
                let weight = FontWeight::SEMIBOLD;
                if link(
                    ui,
                    t("open-queue"),
                    accent,
                    (13.0, weight),
                    true,
                    true,
                    Align::Start,
                ) {
                    if state.page != Page::Queue || !state.search.is_empty() {
                        state.toggle_page(Page::Queue);
                    }
                    state.queue_reveal = true;
                    ui.request_repaint();
                }
            });
        });
        let Some(library) = state.library.clone() else {
            return;
        };
        ui.list(waiting.len())
            .row_height(QUEUE_ROW)
            .h_fill()
            .scrollbar_gutter()
            .row_key(|at| at)
            .show(|ui, at| {
                let id = waiting[at];
                let Some(track) = library.track(id) else {
                    return;
                };
                let theme = ui.theme();
                ui.stack().w_fill().h(QUEUE_ROW).children(|ui| {
                    ui.row()
                        .w_fill()
                        .h(QUEUE_ROW)
                        .gap(10)
                        .items_center()
                        .children(|ui| {
                            cover(ui, state.thumbs.get(id, out).as_ref(), THUMB);
                            ui.column().w_fill().min_w(0).children(|ui| {
                                ui.text(title(track)).w_fill().truncate();
                                ui.text(artist(track)).w_fill().truncate().text_sm().muted();
                            });
                        });
                    let label = tr!("play-track", title = title(track).to_string());
                    let paint = |p: &mut Painter<'_>, hovered: bool| {
                        if hovered {
                            let (w, h) = p.size();
                            p.rounded(Rect::new(0.0, 0.0, w, h), theme.radius, theme.muted);
                        }
                    };
                    let role = Role::Row;
                    if pressable(ui, Sizing::FILL, QUEUE_ROW, role, &label, true, paint) {
                        out.push(Command::JumpTo {
                            at: from + at,
                            track: id,
                        });
                    }
                });
            });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_current_line() {
        let lines: Vec<_> = [5, 10, 15]
            .map(|s| (Duration::from_secs(s), String::new()))
            .into();
        let at = |s| current_line(&lines, Duration::from_secs(s));
        assert_eq!(
            (at(0), at(5), at(12), at(99)),
            (None, Some(0), Some(1), Some(2))
        );
    }

    #[test]
    fn the_list_follows_the_line_and_returns_for_the_intro() {
        let mut followed = None;
        assert_eq!(follow(&mut followed, None), None);
        assert_eq!(follow(&mut followed, Some(9)), Some(7));
        assert_eq!(follow(&mut followed, Some(9)), None);
        assert_eq!(follow(&mut followed, None), Some(0));
        assert_eq!(follow(&mut followed, None), None);
    }

    #[test]
    fn audio_facts() {
        assert_eq!(
            (khz(44100), khz(48000)),
            ("44.1 kHz".into(), "48 kHz".into())
        );
        assert_eq!(megabytes(3 * 1024 * 1024 / 2), "1.5 MB");
    }
}
