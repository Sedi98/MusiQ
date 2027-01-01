//! UI state (ARCHITECTURE.md §6) and how events apply to it. Independent of core
//! and drawing, so every case is tested without an audio device.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use cpui::Bitmap;
use musiq_core::api::{
    Command, Details, Downloader, Event, FAVORITES, Folder, FolderStatus, Library, OutputDevice,
    PlaybackState, PlayerError, PlayerSnapshot, Playlist, Track, TrackId, Update,
};

use crate::i18n::{message, t};
use crate::index::{Found, Index};
use crate::link::Link;
use crate::nav::{Detail, Place, ViewState};
use crate::prefs::Prefs;
use crate::songs::Songs;
use crate::tag_form::{TagForm, failure_text};
use crate::thumbs::Thumbs;
use crate::view::backdrop::Backdrop;

/// How long a file or folder notice stays on screen (docs/pages.md §8).
pub const TOAST_LIFE: Duration = Duration::from_secs(8);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Page {
    #[default]
    Home,
    Songs,
    Albums,
    Artists,
    Genres,
    Folders,
    Playlists,
    /// Music from a link (§28).
    Download,
    /// Opened by the button on the PlayerBar, not in the sidebar.
    Queue,
    /// At the bottom of the sidebar, not in `ALL` (§19).
    Settings,
}

impl Page {
    pub const ALL: [Page; 8] = [
        Page::Home,
        Page::Songs,
        Page::Albums,
        Page::Artists,
        Page::Genres,
        Page::Folders,
        Page::Playlists,
        Page::Download,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Page::Home => t("page-home"),
            Page::Songs => t("page-songs"),
            Page::Albums => t("page-albums"),
            Page::Artists => t("page-artists"),
            Page::Genres => t("page-genres"),
            Page::Folders => t("page-folders"),
            Page::Playlists => t("page-playlists"),
            Page::Download => t("page-download"),
            Page::Queue => t("page-queue"),
            Page::Settings => t("page-settings"),
        }
    }
}

/// State of the page area with respect to the library (docs/pages.md §6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Content {
    /// The saved library has not arrived yet: nothing is shown.
    Loading,
    /// A scan is running, no tracks yet.
    Scanning,
    NoFolders,
    NoTracks,
    Ready,
}

/// The line at the bottom of the sidebar (docs/pages.md §7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScanLine {
    /// Tracks found so far in the running scans.
    Scanning(usize),
    Unreadable,
}

/// The open name dialog.
#[derive(Debug, Default)]
pub struct Naming {
    /// `None` = new playlist.
    pub id: Option<u32>,
    pub name: String,
    /// Tracks to add to the new playlist.
    pub tracks: Arc<[TrackId]>,
    /// `open_dialog` has been called.
    pub opened: bool,
}

impl Naming {
    pub fn new(tracks: Arc<[TrackId]>) -> Self {
        Self {
            tracks,
            ..Self::default()
        }
    }

    pub fn rename(list: &Playlist) -> Self {
        Self {
            id: Some(list.id),
            name: list.name.clone(),
            ..Self::default()
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Toast {
    /// Result of an M3U import.
    Imported {
        found: usize,
        total: usize,
    },
    /// Number of tracks written by an M3U export; `None` = not written.
    Exported(Option<usize>),
    /// A tag write error that arrived after the dialog was closed.
    Tags(String),
    /// `skipped`: whether playback moved to the next track. Unknown until the
    /// snapshot that follows the error.
    File {
        track: TrackId,
        skipped: Option<bool>,
    },
    AllFailed,
    /// `yt-dlp` could not be updated; the old one is still used.
    NotUpdated,
    /// `failed` of `total` files were not moved to the trash.
    NotDeleted {
        failed: usize,
        total: usize,
    },
    Nested {
        parent: PathBuf,
    },
}

/// A slider sent on release (ARCHITECTURE.md §7): keeps its own value while
/// dragging and until the reply arrives.
#[derive(Debug, Default, Clone, Copy)]
pub struct Drag {
    pub value: Option<f32>,
    pub sent: bool,
}

impl Drag {
    fn answered(&mut self) {
        if self.sent {
            *self = Self::default();
        }
    }
}

/// The open tab of the right panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AsideTab {
    #[default]
    Lyrics,
    About,
    Queue,
}

/// Cover of the playing track. The old one stays until the new reply arrives.
#[derive(Default)]
pub struct Cover {
    track: Option<TrackId>,
    path: Option<Arc<Path>>,
    /// Copy with rounded corners for the right panel.
    pub rounded: Option<Bitmap>,
    /// Circular copy for the PlayerBar.
    pub round: Option<Bitmap>,
    retried: bool,
}

/// Covers of grid cards: the cached image is downscaled to this side.
const ART_SIDE: u32 = 256;
/// Must exceed the number of cards visible in the largest window, or it thrashes.
const ART_LIMIT: usize = 96;

pub struct State {
    pub page: Page,
    pub search: String,
    /// The open album or artist; `page` is then the section selected in the sidebar.
    pub detail: Option<Detail>,
    pub view: ViewState,
    /// Separate state of the search results.
    pub results: ViewState,
    pub history: Vec<Place>,
    /// The search text `results` belongs to.
    pub query: String,
    pub index: Option<Arc<Index>>,
    pub found: Option<(String, Arc<Found>)>,
    /// Covers of grid cards and the album header.
    pub arts: Thumbs,
    pub library: Option<Arc<Library>>,
    pub folders: Arc<[Folder]>,
    pub snapshot: Option<PlayerSnapshot>,
    pub toast: Option<(Toast, Instant)>,
    pub device_error: bool,
    /// A single file via "Open with": the window has only the title bar and PlayerBar (§23).
    pub mini: bool,
    /// Folder awaiting confirmation of removal (§17).
    pub removing: Option<PathBuf>,
    /// Volume analysis: (analysed, total); only while running.
    pub analysis: Option<(usize, usize)>,
    /// Connected audio outputs; `None` = not received yet.
    pub devices: Option<Arc<[OutputDevice]>>,
    /// The list has already been requested while Settings is open.
    pub devices_asked: bool,
    /// "Favorites" first.
    pub playlists: Arc<[Playlist]>,
    pub naming: Option<Naming>,
    /// The open tag editor.
    pub editing: Option<TagForm>,
    /// Playlist awaiting delete confirmation.
    pub deleting: Option<u32>,
    pub delete_opened: bool,
    /// Tracks awaiting confirmation of deletion from disk.
    pub trashing: Option<Arc<[TrackId]>>,
    pub trash_opened: bool,
    /// Playlist whose save dialog is open.
    pub exporting: Option<u32>,
    /// Most played tracks and their play counts.
    pub most_played: Arc<[(TrackId, u32)]>,
    /// Recently played tracks, newest first.
    pub recently_played: Arc<[TrackId]>,
    /// Playback order and the position of the current track.
    pub queue: (Arc<[TrackId]>, usize),
    /// The Queue page must scroll to the current track.
    pub queue_reveal: bool,
    /// Table row whose "…" button was pressed.
    pub more_row: Option<TrackId>,
    /// Right-clicked table row.
    pub menu_row: Option<TrackId>,
    /// Whether a context menu is open in this and the previous pass.
    pub menu_open: bool,
    pub menu_was_open: bool,
    pub cover: Cover,
    /// Width of the right panel in this frame; 0 = hidden.
    pub aside: f32,
    /// `LoadDetails` has already been sent.
    pub details_asked: Option<TrackId>,
    /// Last reply; the panel ignores it if the track has changed.
    pub details: Option<(TrackId, Arc<Details>)>,
    pub aside_tab: AsideTab,
    /// Line the lyrics list last scrolled to.
    pub lyrics_followed: Option<usize>,
    pub seek: Drag,
    pub volume: Drag,
    pub songs: Songs,
    pub thumbs: Thumbs,
    pub backdrop: Backdrop,
    pub prefs: Prefs,
    pub link: Link,
    /// `None` = not checked in this run.
    pub update: Option<Update>,
    /// The new version's dialog is open.
    pub update_opened: bool,
    /// It has been closed: not shown again in this run.
    pub update_dismissed: bool,
    /// Animation is disabled in the OS.
    pub reduced_motion: bool,
    /// Equalizer time; advances only while playing.
    pub beat: f32,
    /// Volume before muting.
    pub(crate) unmuted: f32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            page: Page::default(),
            search: String::new(),
            detail: None,
            view: ViewState::default(),
            results: ViewState::default(),
            history: Vec::new(),
            query: String::new(),
            index: None,
            found: None,
            arts: Thumbs::sized(ART_SIDE, ART_LIMIT, 12.0 / 168.0),
            library: None,
            folders: Arc::default(),
            snapshot: None,
            toast: None,
            device_error: false,
            mini: false,
            removing: None,
            analysis: None,
            devices: None,
            devices_asked: false,
            playlists: [Playlist {
                id: FAVORITES,
                name: String::new(),
                tracks: Arc::default(),
                missing: 0,
            }]
            .into(),
            naming: None,
            editing: None,
            deleting: None,
            delete_opened: false,
            trashing: None,
            trash_opened: false,
            exporting: None,
            most_played: Arc::default(),
            recently_played: Arc::default(),
            queue: Default::default(),
            queue_reveal: false,
            menu_row: None,
            more_row: None,
            menu_open: false,
            menu_was_open: false,
            cover: Cover::default(),
            aside: 0.0,
            details_asked: None,
            details: None,
            aside_tab: AsideTab::default(),
            lyrics_followed: None,
            seek: Drag::default(),
            volume: Drag::default(),
            songs: Songs::default(),
            thumbs: Thumbs::default(),
            backdrop: Backdrop::default(),
            prefs: Prefs::default(),
            link: Link::default(),
            update: None,
            update_opened: false,
            update_dismissed: false,
            reduced_motion: false,
            beat: 0.0,
            unmuted: 0.0,
        }
    }
}

impl State {
    /// The equalizer may move: OS and user setting.
    pub fn playlist(&self, id: u32) -> Option<&Playlist> {
        self.playlists.iter().find(|list| list.id == id)
    }

    pub fn favorite(&self, track: TrackId) -> bool {
        self.playlist(FAVORITES)
            .is_some_and(|list| list.tracks.contains(&track))
    }

    /// A temporarily opened track: it cannot go to favorites or a playlist and has
    /// no album or artist page.
    pub fn is_guest(&self, track: TrackId) -> bool {
        self.library
            .as_ref()
            .is_some_and(|library| library.is_guest(track))
    }

    pub fn motion(&self) -> bool {
        self.prefs.animations && !self.reduced_motion
    }

    /// Applies an event; returns the command to send in response, if any.
    pub fn apply(&mut self, event: Event, now: Instant) -> Option<Command> {
        match event {
            Event::Player(snapshot) => return self.player(snapshot),
            Event::Library(library) => {
                self.library = Some(library);
                self.songs.library_changed();
                self.thumbs.library_changed();
                self.arts.library_changed();
                // Tags may have changed; the old reply stays until the new one.
                self.details_asked = None;
                (self.index, self.found) = (None, None);
            }
            Event::Folders(folders) => self.folders = folders,
            Event::Downloader(tool) => {
                let failed = matches!(tool, Downloader::Failed(_));
                if failed && self.link.installed {
                    self.toast = Some((Toast::NotUpdated, now));
                }
                self.link.installed |= tool == Downloader::Ready;
                self.link.tool = Some(tool);
            }
            Event::Resolved { request, result } => self.link.resolved(request, result),
            Event::Downloads(downloads) => self.link.downloads = downloads,
            Event::Update(update) => self.update = Some(update),
            Event::Queue { tracks, current } => self.queue = (tracks, current),
            Event::Playlists(lists) => self.playlists = lists,
            Event::MostPlayed(top) => self.most_played = top,
            Event::RecentlyPlayed(tracks) => self.recently_played = tracks,
            Event::Imported { found, total } => {
                self.toast = Some((Toast::Imported { found, total }, now));
            }
            Event::TagsEdited {
                written,
                total,
                failed,
            } => {
                let error = failed.map(|failure| failure_text(written, total, failure));
                match (&mut self.editing, error) {
                    (Some(form), None) if form.saving => form.done = true,
                    (Some(form), Some(error)) if form.saving => {
                        form.saving = false;
                        form.error = Some(error);
                    }
                    (_, Some(error)) => self.toast = Some((Toast::Tags(error), now)),
                    (_, None) => {}
                }
            }
            Event::Deleted { deleted, total } => {
                if deleted < total {
                    let failed = total - deleted;
                    self.toast = Some((Toast::NotDeleted { failed, total }, now));
                }
            }
            Event::Exported(tracks) => self.toast = Some((Toast::Exported(tracks), now)),
            Event::Analysis { done, total } => {
                self.analysis = (done < total).then_some((done, total));
            }
            Event::OutputDevices(devices) => self.devices = Some(devices),
            Event::Cover { track, path } => {
                self.thumbs.answer(track, path.clone());
                self.arts.answer(track, path.clone());
                return self.cover(track, path);
            }
            Event::Details { track, details } => {
                if self.details_asked == Some(track) {
                    self.details = Some((track, details));
                }
            }
            Event::Error(error) => match error {
                PlayerError::File(track) => {
                    self.toast = Some((
                        Toast::File {
                            track,
                            skipped: None,
                        },
                        now,
                    ));
                }
                PlayerError::AllFailed => self.toast = Some((Toast::AllFailed, now)),
                PlayerError::Device => self.device_error = true,
                PlayerError::NestedFolder { parent } => {
                    self.toast = Some((Toast::Nested { parent }, now));
                }
                // The folder state also arrives in `Folders`; the sidebar shows it.
                PlayerError::Folder(_) => {}
            },
        }
        None
    }

    fn player(&mut self, snapshot: PlayerSnapshot) -> Option<Command> {
        self.seek.answered();
        self.volume.answered();
        if snapshot.state == PlaybackState::Playing {
            self.device_error = false;
        }
        if let Some((Toast::File { skipped, .. }, _)) = &mut self.toast {
            skipped.get_or_insert(snapshot.state != PlaybackState::Stopped);
        }
        if snapshot.volume > 0.0 {
            self.unmuted = snapshot.volume;
        }
        let track = snapshot.track;
        self.snapshot = Some(snapshot);
        if track == self.cover.track {
            return None;
        }
        self.cover.track = track;
        self.cover.retried = false;
        self.lyrics_followed = None;
        match track {
            Some(track) => Some(Command::LoadCover(track)),
            None => {
                self.cover = Cover::default();
                None
            }
        }
    }

    fn cover(&mut self, track: TrackId, path: Option<Arc<Path>>) -> Option<Command> {
        if self.cover.track != Some(track) {
            return None;
        }
        let Some(path) = path else {
            self.cover.path = None;
            self.cover.rounded = None;
            self.cover.round = None;
            return None;
        };
        if self.cover.path.as_ref() == Some(&path) && self.cover.rounded.is_some() {
            return None;
        }
        let bitmap = std::fs::read(&path)
            .ok()
            .and_then(|bytes| Bitmap::from_jpeg(&bytes).ok());
        let failed = bitmap.is_none();
        self.cover.path = Some(path);
        self.cover.rounded = bitmap.as_ref().and_then(|b| rounded(b, 10.0 / 236.0));
        self.cover.round = bitmap.as_ref().and_then(|b| rounded(b, 0.5));
        // If the cache file was deleted meanwhile, it is requested once more.
        if failed && !self.cover.retried {
            self.cover.retried = true;
            return Some(Command::LoadCover(track));
        }
        None
    }

    /// Removes an expired notice; returns when the remaining one expires.
    pub fn expire_toast(&mut self, now: Instant) -> Option<Duration> {
        let (toast, since) = self.toast.as_ref()?;
        if *toast == Toast::AllFailed {
            return None;
        }
        let left = TOAST_LIFE.saturating_sub(now.saturating_duration_since(*since));
        if left.is_zero() {
            self.toast = None;
            return None;
        }
        Some(left)
    }

    pub fn playback(&self) -> PlaybackState {
        self.snapshot.as_ref().map_or_default(|s| s.state)
    }

    pub fn current(&self) -> Option<&Track> {
        let id = self.snapshot.as_ref()?.track?;
        self.library.as_ref()?.track(id)
    }

    pub fn content(&self) -> Content {
        let Some(library) = &self.library else {
            return Content::Loading;
        };
        if !library.tracks().is_empty() {
            Content::Ready
        } else if matches!(self.scan_line(), Some(ScanLine::Scanning(_))) {
            Content::Scanning
        } else if self.folders.is_empty() {
            Content::NoFolders
        } else {
            Content::NoTracks
        }
    }

    pub fn scan_line(&self) -> Option<ScanLine> {
        let mut found = None;
        let mut unreadable = false;
        for folder in self.folders.iter() {
            match folder.status {
                FolderStatus::Scanning { found: n } => *found.get_or_insert(0) += n,
                FolderStatus::Queued => {
                    found.get_or_insert(0);
                }
                FolderStatus::Unreadable => unreadable = true,
                FolderStatus::Idle => {}
            }
        }
        match found {
            Some(found) => Some(ScanLine::Scanning(found)),
            None => unreadable.then_some(ScanLine::Unreadable),
        }
    }

    /// Mutes or restores the previous volume.
    pub fn toggle_mute(&mut self) -> Option<Command> {
        let volume = self.snapshot.as_ref()?.volume;
        let to = if volume > 0.0 {
            0.0
        } else if self.unmuted > 0.0 {
            self.unmuted
        } else {
            // Started with the saved volume at zero: there is no value to return to.
            1.0
        };
        self.volume = Drag::default();
        Some(Command::SetVolume(to))
    }
}

/// Copy with rounded corners: cpui does not clip images. `corner` is the radius
/// relative to the shorter side (0.5 = circle).
pub(crate) fn rounded(bitmap: &Bitmap, corner: f32) -> Option<Bitmap> {
    let (width, height) = bitmap.size();
    let radius = width.min(height) as f32 * corner;
    let mut pixels = bitmap.rgba().to_vec();
    let side = radius.ceil() as u32;
    for y in 0..side.min(height) {
        for x in 0..side.min(width) {
            // From the centre of the corner circle to the pixel centre.
            let away = (radius - x as f32 - 0.5).hypot(radius - y as f32 - 0.5);
            let cover = (radius - away + 0.5).clamp(0.0, 1.0);
            for (x, y) in [
                (x, y),
                (width - 1 - x, y),
                (x, height - 1 - y),
                (width - 1 - x, height - 1 - y),
            ] {
                let alpha = &mut pixels[((y * width + x) * 4 + 3) as usize];
                *alpha = (f32::from(*alpha) * cover).round() as u8;
            }
        }
    }
    Bitmap::from_rgba(width, height, pixels)
}

/// The file name if there is no tag (docs/pages.md §10).
pub fn title(track: &Track) -> std::borrow::Cow<'_, str> {
    match &track.title {
        Some(title) => title.as_str().into(),
        None => track
            .path
            .file_stem()
            .unwrap_or(track.path.as_os_str())
            .to_string_lossy(),
    }
}

pub fn artist(track: &Track) -> &str {
    track
        .artist
        .as_deref()
        .unwrap_or_else(|| t("unknown-artist"))
}

/// `1248` → `1 248` (with a non-breaking space).
pub fn count(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() * 2);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push('\u{a0}');
        }
        out.push(c);
    }
    out
}

/// A count with its noun in the interface language: `1 track`, `2 tracks`.
pub fn plural(n: usize, noun: &str) -> String {
    counted(&format!("count-{noun}"), n)
}

/// A message whose wording depends on a number.
pub fn counted(id: &str, n: usize) -> String {
    message(id).arg("count", n).arg("n", count(n)).to_string()
}

#[cfg(test)]
mod scan_test;
#[cfg(test)]
mod tests;
