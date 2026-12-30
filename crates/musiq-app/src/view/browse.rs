//! Home, Albums, Artists, Genres, their details and search results
//! (docs/pages.md §11, §13–§16, §18). Each is one virtual list with mixed rows:
//! headers, card rows and track rows scroll together.
//!
//! In a stack, what is declared later is on top: text and images swallow clicks
//! of the widget below, so the canvas of a card or row comes after its content.

use crate::i18n::{t, tr};
use std::sync::Arc;

use cpui::{IconName, Key, Sizing, Style, Ui, accesskit::Role};
use musiq_core::api::{Command, FAVORITES, PlaybackState, TrackId};

use super::menu::{self, Target};
use super::tracks::{BEAT, ROW, THUMB, beside, cover, equalizer, length, narrow};
use super::widgets::{IconButton, pressable_response};
use crate::index::{Found, Index, disc};
use crate::nav::{Detail, ViewState};
use crate::state::{Naming, Page, State, artist, count, counted, plural, title};

/// Minimum card width and gap between cards.
const CARD: f32 = 150.0;
const CARD_GAP: f32 = 16.0;
/// The part of a card below the cover: title and artist.
const CAPTION: f32 = 44.0;
/// Number shown in search before "Show all".
const FIRST: usize = 6;
/// Cover in the album header.
const COVER: f32 = 160.0;
/// Inner padding of the page panel and room for the scrollbar.
const PADDING: f32 = 24.0 + 14.0;
const NUMBER: f32 = 48.0;
const DURATION: f32 = 64.0;
const PLAYS: f32 = 64.0;
const YEAR: f32 = 48.0;
/// Heart and "…" (32 each) and the gap between them.
const BUTTONS: f32 = 68.0;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Section {
    Artists,
    Albums,
}

#[derive(Clone, Copy)]
enum Item {
    AlbumHead(usize),
    ArtistHead(usize),
    GenreHead(usize),
    PlaylistHead(u32),
    /// Results for “…”.
    ResultsHead,
    MostPlayedHead,
    RecentHead,
    Title(&'static str, Option<usize>),
    /// One row of the albums in `shelf`.
    Cards(usize, usize),
    Artist(usize),
    Genre(usize),
    Columns,
    Disc(u32),
    /// Index into `tracks`.
    Track(usize),
    ShowAll(Section),
}

/// What the first column of a track row shows.
#[derive(Clone, Copy, PartialEq)]
enum Numbers {
    /// Position of the row.
    Position,
    /// Track number from the tag.
    Tag,
}

#[derive(Clone, Copy)]
struct Columns {
    numbers: Numbers,
    artist: bool,
    album: bool,
    /// The "Plays" column.
    plays: bool,
    year: bool,
}

struct Listing {
    /// An open playlist: track rows are identified by position (a track may repeat).
    playlist: Option<u32>,
    items: Vec<Item>,
    /// Albums of the card rows.
    shelf: Vec<usize>,
    /// Track rows; "Play" and a row click play this list.
    tracks: Arc<[TrackId]>,
    columns: Columns,
}

impl Default for Listing {
    fn default() -> Self {
        Self {
            playlist: None,
            items: Vec::new(),
            shelf: Vec::new(),
            tracks: Arc::default(),
            columns: Columns {
                numbers: Numbers::Position,
                artist: true,
                album: true,
                plays: false,
                year: false,
            },
        }
    }
}

impl Listing {
    fn cards(&mut self, albums: &[usize], per_row: usize) {
        for row in albums.chunks(per_row) {
            let from = self.shelf.len();
            self.shelf.extend_from_slice(row);
            self.items.push(Item::Cards(from, self.shelf.len()));
        }
    }

    fn tracks(&mut self, tracks: Arc<[TrackId]>) {
        self.items.push(Item::Columns);
        self.items.extend((0..tracks.len()).map(Item::Track));
        self.tracks = tracks;
    }
}

/// Number of albums in a card row and the card width.
fn grid(page: f32) -> (usize, f32) {
    let width = page - PADDING;
    let columns = (((width + CARD_GAP) / (CARD + CARD_GAP)) as usize).max(1);
    let card = (width - CARD_GAP * (columns - 1) as f32) / columns as f32;
    (columns, card.floor())
}

pub fn draw(ui: &mut Ui<'_>, state: &mut State, out: &mut Vec<Command>) {
    let Some(index) = state.index() else { return };
    let (per_row, card) = grid(ui.window_size().0 - beside(state));
    let searching = !state.search.is_empty();
    let detail = state.detail.clone().filter(|_| !searching);
    let listing = if searching {
        let Some(found) = state.found() else { return };
        if found.is_empty() {
            let text = tr!("no-results-for", query = state.search.trim());
            ui.empty(t("nothing-found"))
                .icon(IconName::Search)
                .description(text);
            return;
        }
        results(&found, &state.results, per_row)
    } else if let Some(detail) = &detail {
        let listing = match detail {
            Detail::Album(key) => index.album(key).map(|at| album_page(state, &index, at)),
            Detail::Artist(key) => index.artist(key).map(|at| artist_page(&index, at, per_row)),
            Detail::Genre(key) => index.genre(key).map(|at| genre_page(&index, at, per_row)),
            Detail::Playlist(id) => playlist_page(state, *id),
            Detail::MostPlayed => Some(most_played_page(state)),
            Detail::RecentlyPlayed => Some(recent_page(state)),
        };
        let Some(listing) = listing else {
            let text = match detail {
                Detail::Album(_) => t("album-not-found"),
                Detail::Artist(_) => t("artist-not-found"),
                Detail::Genre(_) => t("genre-not-found"),
                Detail::Playlist(_) => t("playlist-not-found"),
                // Always built, even when empty.
                Detail::MostPlayed | Detail::RecentlyPlayed => return,
            };
            ui.empty(text).icon(IconName::Music);
            return;
        };
        listing
    } else {
        let Some(listing) = section(ui, state, &index, per_row) else {
            return;
        };
        listing
    };

    let narrow = narrow(state, ui.window_size().0);
    let columns = Columns {
        album: listing.columns.album && !narrow,
        year: listing.columns.year && !narrow,
        ..listing.columns
    };

    // Selection: ↑/↓ change it, Enter plays (§10).
    let total = listing.tracks.len();
    let view = if searching {
        &mut state.results
    } else {
        &mut state.view
    };
    view.selected = view.selected.filter(|&at| at < total);
    if total > 0 && !state.menu_was_open {
        let step = i64::from(ui.key_pressed(Key::Down)) - i64::from(ui.key_pressed(Key::Up));
        if step != 0 {
            let next = match view.selected {
                Some(at) => (at as i64 + step).clamp(0, total as i64 - 1) as usize,
                None => 0,
            };
            (view.selected, view.reveal) = (Some(next), true);
        }
        if let Some(at) = view.selected
            && ui.key_pressed(Key::Enter)
        {
            out.push(Command::PlayFrom {
                tracks: listing.tracks.clone(),
                index: at,
            });
        }
    }

    let playing = state.snapshot.as_ref().and_then(|s| s.track);
    let moving = state.playback() == PlaybackState::Playing && state.motion();
    if moving {
        state.beat = ui.elapsed().as_secs_f32();
    }

    let items = &listing.items;
    // Each view has its own scroll state.
    let list = ui.key((searching, &detail, state.page as u8), |ui| {
        ui.list(items.len())
            .estimated_row_height(ROW)
            .h_fill()
            .scrollbar_gutter()
            .row_key(|row| key(&listing, row))
            .show(|ui, row| {
                let mut frame = Frame {
                    state: &mut *state,
                    index: &index,
                    listing: &listing,
                    columns,
                    card,
                    searching,
                    playing,
                    moving,
                    out: &mut *out,
                };
                frame.item(ui, items[row]);
            })
    });

    let view = if searching {
        &mut state.results
    } else {
        &mut state.view
    };
    if std::mem::take(&mut view.restore) {
        ui.set_top_row(&list, view.at.0, view.at.1);
        ui.request_repaint();
    } else if std::mem::take(&mut view.reveal) {
        let at = items
            .iter()
            .position(|item| matches!(item, Item::Track(at) if Some(*at) == view.selected));
        if let Some(row) = at {
            ui.scroll_to_row(&list, row);
            ui.request_repaint();
        }
    } else {
        view.at = ui.top_row(&list);
    }
}

/// Stable row key: visible rows stay put when a row is added above.
fn key(listing: &Listing, row: usize) -> (u8, usize) {
    match listing.items[row] {
        Item::AlbumHead(_) => (0, 0),
        Item::ArtistHead(_) => (1, 0),
        Item::PlaylistHead(_) => (9, 0),
        Item::GenreHead(_) => (11, 0),
        Item::MostPlayedHead => (13, 0),
        Item::RecentHead => (14, 0),
        Item::ResultsHead => (15, 0),
        Item::Genre(at) => (12, at),
        Item::Title(..) => (2, row),
        Item::Cards(from, _) => (3, from),
        Item::Artist(at) => (4, at),
        Item::Columns => (5, 0),
        Item::Disc(n) => (6, n as usize),
        Item::Track(at) if listing.playlist.is_some() => (10, at),
        Item::Track(at) => (7, listing.tracks[at].0 as usize),
        Item::ShowAll(section) => (8, section as usize),
    }
}

/// Home, Albums, Artists: a fixed header with the list below.
fn section(ui: &mut Ui<'_>, state: &mut State, index: &Index, per_row: usize) -> Option<Listing> {
    let mut listing = Listing::default();
    let (heading, total) = match state.page {
        Page::Home => (t("recently-added"), None),
        Page::Albums => (t("page-albums"), Some(plural(index.albums.len(), "album"))),
        Page::Genres => (t("page-genres"), Some(plural(index.genres.len(), "genre"))),
        _ => (
            t("page-artists"),
            Some(plural(index.artists.len(), "artist")),
        ),
    };
    ui.row()
        .w_fill()
        .pt(8)
        .pb(12)
        .gap(12)
        .items_center()
        .children(|ui| {
            ui.title(heading);
            if let Some(total) = total {
                ui.text(total).muted();
            }
        });
    if state.page == Page::Artists {
        listing
            .items
            .extend((0..index.artists.len()).map(Item::Artist));
        return Some(listing);
    }
    if state.page == Page::Genres {
        listing
            .items
            .extend((0..index.genres.len()).map(Item::Genre));
        return Some(listing);
    }
    if index.albums.is_empty() {
        let empty = ui
            .empty(t("no-albums"))
            .icon(IconName::Music)
            .description(t("no-albums-description"));
        empty.children(|ui| {
            let response = ui.button(t("page-songs")).primary().response();
            if response.clicked() {
                ui.clear_focus();
                state.open_section(Page::Songs);
            }
        });
        return None;
    }
    if state.page == Page::Home {
        listing.cards(&index.recent, per_row);
    } else {
        let all: Vec<usize> = (0..index.albums.len()).collect();
        listing.cards(&all, per_row);
    }
    Some(listing)
}

fn album_page(state: &State, index: &Index, at: usize) -> Listing {
    let album = &index.albums[at];
    let library = state.library.as_deref();
    let tracks: Vec<_> = album
        .tracks
        .iter()
        .filter_map(|&id| library?.track(id))
        .collect();
    let first = tracks.first().map(|t| artist(t));
    let mut listing = Listing {
        columns: Columns {
            numbers: Numbers::Tag,
            artist: tracks.iter().any(|t| Some(artist(t)) != first),
            album: false,
            plays: false,
            year: false,
        },
        ..Listing::default()
    };
    listing.items.push(Item::AlbumHead(at));
    listing.items.push(Item::Columns);
    let discs = tracks.windows(2).any(|w| disc(w[0]) != disc(w[1]));
    let mut current = None;
    for (at, track) in tracks.iter().enumerate() {
        if discs && current != Some(disc(track)) {
            current = Some(disc(track));
            listing.items.push(Item::Disc(disc(track)));
        }
        listing.items.push(Item::Track(at));
    }
    listing.tracks = album.tracks.clone();
    listing
}

fn artist_page(index: &Index, at: usize, per_row: usize) -> Listing {
    let artist = &index.artists[at];
    let mut listing = Listing {
        columns: Columns {
            numbers: Numbers::Position,
            artist: false,
            album: true,
            plays: false,
            year: false,
        },
        ..Listing::default()
    };
    listing.items.push(Item::ArtistHead(at));
    if !artist.albums.is_empty() {
        listing.items.push(Item::Title(t("page-albums"), None));
        listing.cards(&artist.albums, per_row);
    }
    listing.items.push(Item::Title(t("songs"), None));
    listing.tracks(artist.tracks.clone());
    listing
}

fn genre_page(index: &Index, at: usize, per_row: usize) -> Listing {
    let genre = &index.genres[at];
    let mut listing = Listing::default();
    listing.columns.year = true;
    listing.items.push(Item::GenreHead(at));
    if !genre.albums.is_empty() {
        listing.items.push(Item::Title(t("page-albums"), None));
        listing.cards(&genre.albums, per_row);
    }
    listing.items.push(Item::Title(t("songs"), None));
    listing.tracks(genre.tracks.clone());
    listing
}

fn most_played_page(state: &State) -> Listing {
    let mut listing = Listing::default();
    listing.columns.plays = true;
    listing.items.push(Item::MostPlayedHead);
    if !state.most_played.is_empty() {
        listing.tracks(state.most_played.iter().map(|&(id, _)| id).collect());
    }
    listing
}

fn recent_page(state: &State) -> Listing {
    let mut listing = Listing::default();
    listing.items.push(Item::RecentHead);
    if !state.recently_played.is_empty() {
        listing.tracks(state.recently_played.clone());
    }
    listing
}

fn playlist_page(state: &State, id: u32) -> Option<Listing> {
    let list = state.playlist(id)?;
    let mut listing = Listing {
        playlist: Some(id),
        ..Listing::default()
    };
    listing.columns.year = id != FAVORITES;
    listing.items.push(Item::PlaylistHead(id));
    if !list.tracks.is_empty() {
        listing.tracks(list.tracks.clone());
    }
    Some(listing)
}

fn results(found: &Found, view: &ViewState, per_row: usize) -> Listing {
    let mut listing = Listing::default();
    listing.items.push(Item::ResultsHead);
    if !found.artists.is_empty() {
        let total = found.artists.len();
        listing
            .items
            .push(Item::Title(t("page-artists"), Some(total)));
        let shown = if view.all_artists { total } else { FIRST };
        let artists = found.artists.iter().take(shown);
        listing.items.extend(artists.map(|&at| Item::Artist(at)));
        if shown < total {
            listing.items.push(Item::ShowAll(Section::Artists));
        }
    }
    if !found.albums.is_empty() {
        let total = found.albums.len();
        listing
            .items
            .push(Item::Title(t("page-albums"), Some(total)));
        let shown = if view.all_albums {
            total
        } else {
            FIRST.min(total)
        };
        listing.cards(&found.albums[..shown], per_row);
        if shown < total {
            listing.items.push(Item::ShowAll(Section::Albums));
        }
    }
    if !found.songs.is_empty() {
        listing
            .items
            .push(Item::Title(t("songs"), Some(found.songs.len())));
        listing.tracks(found.songs.clone());
    }
    listing
}

struct Group<'a> {
    icon: IconName,
    name: &'a str,
    albums: usize,
    tracks: &'a Arc<[TrackId]>,
    detail: Detail,
}

struct Frame<'a> {
    state: &'a mut State,
    index: &'a Index,
    listing: &'a Listing,
    columns: Columns,
    card: f32,
    searching: bool,
    playing: Option<TrackId>,
    moving: bool,
    out: &'a mut Vec<Command>,
}

impl Frame<'_> {
    fn item(&mut self, ui: &mut Ui<'_>, item: Item) {
        match item {
            Item::AlbumHead(at) => self.album_head(ui, at),
            Item::ArtistHead(at) => self.artist_head(ui, at),
            Item::GenreHead(at) => {
                let genre = &self.index.genres[at];
                self.group_head(ui, &genre.name, genre.albums.len(), &genre.tracks);
            }
            Item::PlaylistHead(id) => self.playlist_head(ui, id),
            Item::MostPlayedHead => self.history_head(ui, t(super::playlists::MOST_PLAYED)),
            Item::RecentHead => self.history_head(ui, t(super::playlists::RECENT)),
            Item::ResultsHead => {
                let text = tr!("results-for", query = self.state.search.trim());
                ui.row().w_fill().pt(4).children(|ui| {
                    ui.title(text).w_fill().truncate();
                });
            }
            Item::Title(text, total) => {
                ui.row()
                    .w_fill()
                    .pt(16)
                    .pb(8)
                    .gap(8)
                    .items_center()
                    .children(|ui| {
                        ui.text(text).font_semibold();
                        if let Some(total) = total {
                            ui.text(count(total)).text_sm().muted();
                        }
                    });
            }
            Item::Cards(from, to) => {
                ui.row().w_fill().pb(CARD_GAP).gap(CARD_GAP).children(|ui| {
                    for &album in &self.listing.shelf[from..to] {
                        ui.key(album, |ui| self.card(ui, album));
                    }
                });
            }
            Item::Artist(at) => {
                let artist = &self.index.artists[at];
                self.group_row(
                    ui,
                    Group {
                        icon: IconName::User,
                        name: &artist.name,
                        albums: artist.albums.len(),
                        tracks: &artist.tracks,
                        detail: Detail::Artist(artist.key.clone()),
                    },
                );
            }
            Item::Genre(at) => {
                let genre = &self.index.genres[at];
                self.group_row(
                    ui,
                    Group {
                        icon: IconName::Tag,
                        name: &genre.name,
                        albums: genre.albums.len(),
                        tracks: &genre.tracks,
                        detail: Detail::Genre(genre.key.clone()),
                    },
                );
            }
            Item::Columns => self.header(ui),
            Item::Disc(n) => {
                ui.row().w_fill().px(8).pt(12).pb(4).children(|ui| {
                    ui.text(tr!("disc", n = n.to_string()))
                        .text_sm()
                        .font_semibold();
                });
            }
            Item::Track(at) => self.track(ui, at),
            Item::ShowAll(section) => {
                ui.row().w_fill().py(4).children(|ui| {
                    let response = ui.button(t("show-all")).outline().response();
                    if response.clicked() {
                        ui.clear_focus();
                        match section {
                            Section::Artists => self.state.results.all_artists = true,
                            Section::Albums => self.state.results.all_albums = true,
                        }
                        ui.request_repaint();
                    }
                });
            }
        }
    }

    fn play(&mut self, tracks: Arc<[TrackId]>, index: usize) {
        self.out.push(Command::PlayFrom { tracks, index });
    }

    fn play_button(&mut self, ui: &mut Ui<'_>, tracks: &Arc<[TrackId]>) {
        let theme = ui.theme();
        let button = IconButton {
            size: 40.0,
            fill: Some((theme.accent, theme.accent_hover)),
            radius: 20.0,
            ..IconButton::plain(theme.accent_foreground)
        };
        if button.show(ui, IconName::Play, t("play")) {
            self.play(tracks.clone(), 0);
        }
    }

    /// Turns shuffle on and starts from a random track.
    fn shuffle_button(&mut self, ui: &mut Ui<'_>, tracks: &Arc<[TrackId]>) {
        let response = ui.button(t("shuffle")).icon(IconName::Shuffle).outline();
        if response.response().clicked() && !tracks.is_empty() {
            ui.clear_focus();
            let seed = std::time::UNIX_EPOCH
                .elapsed()
                .map_or(0, |d| d.subsec_nanos() as usize);
            self.out.push(Command::SetShuffle(true));
            self.play(tracks.clone(), seed % tracks.len());
        }
    }

    fn album_head(&mut self, ui: &mut Ui<'_>, at: usize) {
        let index = self.index;
        let album = &index.albums[at];
        ui.row()
            .w_fill()
            .pt(8)
            .pb(16)
            .gap(16)
            .items_end()
            .children(|ui| {
                let bitmap = album
                    .tracks
                    .first()
                    .and_then(|&id| self.state.arts.get(id, self.out));
                cover(ui, bitmap.as_ref(), COVER);
                ui.column().w_fill().min_w(0).gap(4).children(|ui| {
                    ui.title(&album.name).truncate();
                    match album.artist_at {
                        Some(artist) => {
                            if link(ui, &album.artist) {
                                let key = index.artists[artist].key.clone();
                                self.state.open_detail(Detail::Artist(key));
                                ui.request_repaint();
                            }
                        }
                        None => {
                            ui.text(&album.artist).truncate();
                        }
                    }
                    let minutes = album.duration.as_secs().div_ceil(60);
                    let mut summary = format!(
                        "{} · {}",
                        plural(album.tracks.len(), "track"),
                        tr!("minutes-short", n = count(minutes as usize))
                    );
                    // With a reissue mixed in, the album's year is the oldest.
                    let library = self.state.library.as_deref();
                    let year = album
                        .tracks
                        .iter()
                        .filter_map(|&id| library?.track(id)?.year)
                        .min();
                    if let Some(year) = year {
                        summary = format!("{year} · {summary}");
                    }
                    ui.text(summary).text_sm().muted();
                    ui.row().pt(8).gap(8).items_center().children(|ui| {
                        self.play_button(ui, &album.tracks);
                        self.shuffle_button(ui, &album.tracks);
                    });
                });
            });
    }

    fn artist_head(&mut self, ui: &mut Ui<'_>, at: usize) {
        let artist = &self.index.artists[at];
        self.group_head(ui, &artist.name, artist.albums.len(), &artist.tracks);
    }

    /// Header of an artist or genre detail.
    fn group_head(&mut self, ui: &mut Ui<'_>, name: &str, albums: usize, tracks: &Arc<[TrackId]>) {
        let back = head(ui, name, &totals(albums, tracks.len()), false, |ui| {
            self.play_button(ui, tracks);
        });
        self.back(back);
    }

    fn back(&mut self, clicked: bool) {
        if clicked {
            self.state.back();
        }
    }

    /// Header of the two pages built from listening history.
    fn history_head(&mut self, ui: &mut Ui<'_>, name: &str) {
        // A list row places children side by side: the hint goes below the header.
        ui.column().w_fill().children(|ui| {
            let tracks = &self.listing.tracks;
            let summary = plural(tracks.len(), "track");
            let back = head(ui, name, &summary, false, |ui| {
                if !tracks.is_empty() {
                    self.play_button(ui, tracks);
                }
            });
            self.back(back);
            if tracks.is_empty() {
                ui.text(t("history-hint")).muted();
            }
        });
    }

    fn playlist_head(&mut self, ui: &mut Ui<'_>, id: u32) {
        let Some(list) = self.state.playlist(id).cloned() else {
            return;
        };
        let mut summary = plural(list.tracks.len(), "track");
        if list.missing > 0 {
            let missing = counted("not-in-library", list.missing);
            summary += &format!(" · {missing}");
        }
        // On a narrow page four buttons squeeze the name: they move to their own row.
        let stacked = id != FAVORITES && ui.window_size().0 - beside(self.state) < 1000.0;
        let name = super::playlists::name(&list);
        // A list row places children side by side: the hint goes below the header.
        ui.column().w_fill().children(|ui| {
            let back = head(ui, name, &summary, stacked, |ui| {
                if !list.tracks.is_empty() {
                    self.play_button(ui, &list.tracks);
                }
                if id != FAVORITES {
                    let rename = ui.button(t("rename")).icon(IconName::Edit).outline();
                    if rename.response().clicked() {
                        ui.clear_focus();
                        self.state.naming = Some(Naming::rename(&list));
                    }
                }
                // Missing tracks are written too.
                if !list.tracks.is_empty() || list.missing > 0 {
                    let export = ui.button(t("export-m3u")).icon(IconName::Share).outline();
                    if export.response().clicked() {
                        ui.clear_focus();
                        super::playlists::export(ui, self.state, &list);
                    }
                }
                if id != FAVORITES {
                    let delete = ui.button(t("delete")).icon(IconName::Trash).outline();
                    if delete.response().clicked() {
                        ui.clear_focus();
                        self.state.deleting = Some(id);
                    }
                }
            });
            self.back(back);
            if list.tracks.is_empty() {
                ui.text(t("add-to-playlist-hint")).muted();
            }
        });
    }

    fn card(&mut self, ui: &mut Ui<'_>, at: usize) {
        let index = self.index;
        let album = &index.albums[at];
        let side = self.card;
        let mut open = false;
        ui.stack().w(side).h(side + CAPTION).children(|ui| {
            let theme = ui.theme();
            ui.column().w(side).gap(2).children(|ui| {
                let bitmap = album
                    .tracks
                    .first()
                    .and_then(|&id| self.state.arts.get(id, self.out));
                cover(ui, bitmap.as_ref(), side);
                ui.row().w(side).pt(4).children(|ui| {
                    ui.text(&album.name).w_fill().truncate().font_semibold();
                });
                ui.row().w(side).children(|ui| {
                    ui.text(&album.artist).w_fill().truncate().text_sm().muted();
                });
            });

            let mut canvas = ui
                .canvas(side, side + CAPTION)
                .aria_role(Role::Button)
                .aria_label(format_args!("{}, {}", album.name, album.artist))
                .rounded(theme.radius);
            canvas = canvas.focusable().keys(&[Key::Enter, Key::Space]);
            let response = canvas.paint(|_| {});
            let keyed = ui.key_pressed_on(&response, Key::Enter)
                || ui.key_pressed_on(&response, Key::Space);
            // The play button is on top of the card: hover is judged by the card area.
            let area = response.rect();
            let over = ui.pointer().is_some_and(|(x, y)| {
                x >= area.x && x < area.x + area.w && y >= area.y && y < area.y + area.h
            });
            if over {
                ui.set_cursor(cpui::CursorIcon::Pointer);
            }
            if response.clicked() {
                ui.clear_focus();
            }
            open = response.clicked() || keyed;
            menu::show(ui, &response, self.state, self.out, |_| Target {
                tracks: album.tracks.clone(),
                album: Some(Detail::Album(album.key.clone())),
                artist: album
                    .artist_at
                    .map(|at| Detail::Artist(index.artists[at].key.clone())),
                ..Target::default()
            });

            if over {
                let place = Style::row().absolute().right(8).bottom(CAPTION + 8.0);
                ui.container(place).children(|ui| {
                    let button = IconButton {
                        size: 40.0,
                        fill: Some((theme.accent, theme.accent_hover)),
                        radius: 20.0,
                        ..IconButton::plain(theme.accent_foreground)
                    };
                    if button.show(ui, IconName::Play, t("play-album")) {
                        self.play(album.tracks.clone(), 0);
                    }
                });
            }
        });
        if open {
            self.state.open_detail(Detail::Album(album.key.clone()));
            ui.request_repaint();
        }
    }

    /// A row of the Artists and Genres lists.
    fn group_row(&mut self, ui: &mut Ui<'_>, group: Group<'_>) {
        let mut open = false;
        ui.stack().w_fill().h(ROW).children(|ui| {
            let theme = ui.theme();
            ui.row()
                .w_fill()
                .h(ROW)
                .px(8)
                .gap(12)
                .items_center()
                .children(|ui| {
                    let circle = ui.row().w(36).h(36).center();
                    circle.rounded(18).bg(theme.muted).children(|ui| {
                        ui.icon(group.icon)
                            .size(18)
                            .text_color(theme.muted_foreground);
                    });
                    ui.text(group.name).w_fill().truncate();
                    ui.text(totals(group.albums, group.tracks.len()))
                        .text_sm()
                        .muted();
                });
            let response;
            (open, response) = pressable_response(
                ui,
                Sizing::FILL,
                ROW,
                Role::Link,
                group.name,
                true,
                |p, hovered| {
                    if hovered {
                        let (w, h) = p.size();
                        p.rounded(cpui::Rect::new(0.0, 0.0, w, h), theme.radius, theme.muted);
                    }
                },
            );
            menu::show(ui, &response, self.state, self.out, |_| Target {
                tracks: group.tracks.clone(),
                artist: matches!(group.detail, Detail::Artist(_)).then(|| group.detail.clone()),
                ..Target::default()
            });
        });
        if open {
            self.state.open_detail(group.detail);
            ui.request_repaint();
        }
    }

    fn header(&mut self, ui: &mut Ui<'_>) {
        let columns = self.columns;
        // A list row places children side by side: a column is needed for the line.
        ui.column().w_fill().children(|ui| {
            ui.row().w_fill().px(8).py(4).gap(12).children(|ui| {
                ui.row().w(NUMBER).children(|ui| {
                    ui.text("#").text_sm().muted();
                });
                heading(ui, t("column-title"));
                if columns.artist {
                    heading(ui, t("column-artist"));
                }
                if columns.album {
                    heading(ui, t("column-album"));
                }
                if columns.plays {
                    ui.row().w(PLAYS).justify_end().children(|ui| {
                        ui.text(t("column-plays")).text_sm().muted();
                    });
                }
                if columns.year {
                    ui.row().w(YEAR).justify_end().children(|ui| {
                        ui.text(t("column-year")).text_sm().muted();
                    });
                }
                ui.row().w(DURATION).justify_end().children(|ui| {
                    ui.text(t("column-duration")).text_sm().muted();
                });
                ui.row().w(BUTTONS).children(|_| {});
            });
            ui.separator();
        });
    }

    fn track(&mut self, ui: &mut Ui<'_>, at: usize) {
        let id = self.listing.tracks[at];
        let library = self.state.library.clone();
        let Some(track) = library.as_deref().and_then(|library| library.track(id)) else {
            return;
        };
        let columns = self.columns;
        let current = self.playing == Some(id);
        let view = if self.searching {
            &self.state.results
        } else {
            &self.state.view
        };
        let selected = view.selected == Some(at);
        let beat = self.state.beat;
        let mut clicks = 0;
        ui.stack().w_fill().h(ROW).children(|ui| {
            let theme = ui.theme();
            ui.row()
                .w_fill()
                .h(ROW)
                .px(8)
                .gap(12)
                .items_center()
                .children(|ui| {
                    ui.row().w(NUMBER).children(|ui| {
                        if current {
                            equalizer(ui, beat, theme.accent);
                            return;
                        }
                        let number = match columns.numbers {
                            Numbers::Position => Some(at as u32 + 1),
                            Numbers::Tag => track.number,
                        };
                        if let Some(number) = number {
                            ui.text(number).text_sm().muted().tabular_nums(true);
                        }
                    });
                    ui.row()
                        .w_fill()
                        .min_w(0)
                        .gap(12)
                        .items_center()
                        .children(|ui| {
                            cover(ui, self.state.thumbs.get(id, self.out).as_ref(), THUMB);
                            let name = ui.text(title(track)).w_fill().truncate();
                            if current {
                                name.font_semibold();
                            }
                        });
                    if columns.artist {
                        cell(ui, artist(track));
                    }
                    if columns.album {
                        cell(ui, track.album.as_deref().unwrap_or("—"));
                    }
                    if columns.plays {
                        let plays = self.state.most_played.get(at).map_or(0, |&(_, n)| n);
                        ui.row().w(PLAYS).justify_end().children(|ui| {
                            ui.text(count(plays as usize)).text_sm().tabular_nums(true);
                        });
                    }
                    if columns.year {
                        ui.row().w(YEAR).justify_end().children(|ui| {
                            let year = track.year.map_or("—".to_owned(), |y| y.to_string());
                            ui.text(year).text_sm().muted().tabular_nums(true);
                        });
                    }
                    ui.row().w(DURATION).justify_end().children(|ui| {
                        ui.text(length(track.duration))
                            .text_sm()
                            .muted()
                            .tabular_nums(true);
                    });
                    ui.row().w(BUTTONS).children(|_| {});
                });
            let response = ui
                .canvas(Sizing::FILL, ROW)
                .aria_role(Role::Row)
                .aria_label(title(track))
                .rounded(theme.radius)
                .paint(|p| {
                    let (w, h) = p.size();
                    let area = cpui::Rect::new(0.0, 0.0, w, h);
                    if current {
                        p.rounded(area, theme.radius, theme.accent.alpha(0.1));
                    }
                    if selected {
                        p.rounded(area, theme.radius, theme.foreground.alpha(0.14));
                    } else if p.response().hovered() {
                        p.rounded(area, theme.radius, theme.muted);
                    }
                });
            if response.clicked() {
                ui.clear_focus();
                clicks = response.clicks();
            }
            let tracks = &self.listing.tracks;
            let entry = self.listing.playlist.map(|id| (id, at));
            menu::show(ui, &response, self.state, self.out, |state| Target {
                play: Some((tracks.clone(), at)),
                entry,
                ..Target::track(state, id)
            });
            // After the row canvas: the click must reach the button, not play the track.
            let place = Style::row()
                .absolute()
                .right(8)
                .top((ROW - 32.0) / 2.0)
                .gap(4);
            ui.container(place).children(|ui| {
                let favorite = self.state.favorite(id);
                let motion = self.state.motion();
                let (heart, _, more) = menu::row_buttons(ui, id, favorite, theme.accent, motion);
                if heart {
                    self.out.push(Command::ToggleFavorite(id));
                }
                menu::dropdown(ui, &more, self.state, self.out, |state| Target {
                    play: Some((tracks.clone(), at)),
                    entry,
                    ..Target::track(state, id)
                });
            });
        });
        if current && self.moving {
            ui.request_repaint_after(BEAT);
        }
        if clicks > 0 {
            let view = if self.searching {
                &mut self.state.results
            } else {
                &mut self.state.view
            };
            view.selected = Some(at);
            ui.request_repaint();
        }
        // The second of two clicks does not restart the track.
        if clicks == 1 {
            self.play(self.listing.tracks.clone(), at);
        }
    }
}

/// Header of a detail page: "← Back", name, count and buttons on the right
/// (or below). `true` = "Back" was pressed.
fn head(
    ui: &mut Ui<'_>,
    name: &str,
    summary: &str,
    stacked: bool,
    actions: impl FnOnce(&mut Ui<'_>),
) -> bool {
    let mut back = false;
    let mut title = |ui: &mut Ui<'_>| {
        if ui.button(t("back")).outline().response().clicked() {
            ui.clear_focus();
            back = true;
        }
        ui.row()
            .w_fill()
            .min_w(0)
            .gap(10)
            .items_center()
            .children(|ui| {
                ui.title(name).truncate();
                ui.text(summary).text_sm().muted();
            });
    };
    if stacked {
        ui.column().w_fill().pt(8).pb(12).gap(8).children(|ui| {
            ui.row()
                .w_fill()
                .gap(10)
                .items_center()
                .children(&mut title);
            ui.row().w_fill().gap(8).items_center().children(actions);
        });
    } else {
        ui.row()
            .w_fill()
            .pt(8)
            .pb(12)
            .gap(8)
            .items_center()
            .children(|ui| {
                title(ui);
                actions(ui);
            });
    }
    back
}

fn heading(ui: &mut Ui<'_>, text: &str) {
    ui.row().w_fill().min_w(0).children(|ui| {
        ui.text(text).text_sm().muted();
    });
}

fn cell(ui: &mut Ui<'_>, text: &str) {
    ui.row().w_fill().min_w(0).children(|ui| {
        ui.text(text).w_fill().truncate();
    });
}

fn totals(albums: usize, tracks: usize) -> String {
    format!("{} · {}", plural(albums, "album"), plural(tracks, "track"))
}

/// A link that looks like text.
fn link(ui: &mut Ui<'_>, text: &str) -> bool {
    let mut clicked = false;
    ui.row().children(|ui| {
        let response = ui.button(text).link().response();
        if response.clicked() {
            ui.clear_focus();
            clicked = true;
        }
    });
    clicked
}
