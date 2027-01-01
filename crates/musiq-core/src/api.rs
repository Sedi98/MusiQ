//! The contract between the UI and the core: the UI sends `Command`, receives `Event`
//! (ARCHITECTURE.md §3).
//!
//! `Event` carries the full value, not a diff.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime};

use serde::{Deserialize, Serialize};

use crate::library::store::os_path;

/// A track's permanent ID. Not a vector index: the same file keeps the same ID
/// when other tracks are removed or the folder is rescanned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct TrackId(pub u32);

/// The ID of the "Favorites" playlist: it cannot be deleted or renamed.
pub const FAVORITES: u32 = 0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Playlist {
    pub id: u32,
    /// Empty for "Favorites".
    pub name: String,
    /// Tracks found in the library.
    pub tracks: Arc<[TrackId]>,
    /// Number of entries that are in the file but not in the library.
    pub missing: usize,
}

#[derive(Debug, Clone)]
pub enum Command {
    CreatePlaylist {
        name: String,
        tracks: Arc<[TrackId]>,
    },
    RenamePlaylist {
        id: u32,
        name: String,
    },
    DeletePlaylist(u32),
    AddToPlaylist {
        id: u32,
        tracks: Arc<[TrackId]>,
    },
    /// `at` is a position in `Playlist::tracks`; if `track` is not there, the command is dropped.
    RemoveFromPlaylist {
        id: u32,
        at: usize,
        track: TrackId,
    },
    MoveInPlaylist {
        id: u32,
        at: usize,
        track: TrackId,
        up: bool,
    },
    ToggleFavorite(TrackId),
    /// A new playlist from an M3U file; the reply is `Event::Imported`.
    ImportPlaylist(PathBuf),
    /// Writes the playlist to a UTF-8 M3U file (missing tracks included); the reply
    /// is `Event::Exported`. If `path` is not `.m3u8` / `.m3u`, `.m3u8` is appended,
    /// and an existing file with that name is not overwritten.
    ExportPlaylist {
        id: u32,
        path: PathBuf,
    },
    /// Files opened from the OS ("Open with"): replaces the queue with them and plays;
    /// those arriving right after are appended. Files not in the library are not added
    /// to it (`Library::is_guest`). Non-audio files are dropped.
    OpenFiles(Vec<PathBuf>),
    /// Builds the queue from `tracks` and plays `tracks[index]`.
    PlayFrom {
        tracks: Arc<[TrackId]>,
        index: usize,
    },
    /// Inserts after the current track. If the queue is empty, plays like `PlayFrom`.
    PlayNext(Arc<[TrackId]>),
    /// Appends to the end of the queue. If the queue is empty, plays like `PlayFrom`.
    Enqueue(Arc<[TrackId]>),
    /// In the commands below `at` is a position in `Event::Queue`; if `track` is no
    /// longer there, the command is dropped.
    JumpTo {
        at: usize,
        track: TrackId,
    },
    /// The current track is not removed.
    RemoveFromQueue {
        at: usize,
        track: TrackId,
    },
    /// Moves an upcoming track one position up or down.
    MoveInQueue {
        at: usize,
        track: TrackId,
        up: bool,
    },
    ClearUpcoming,
    SetRepeat(Repeat),
    SetShuffle(bool),
    /// Sleep timer or "stop when the track ends". A new choice replaces the previous
    /// one; shown in `PlayerSnapshot::sleep`. Not persisted.
    SetSleep(Sleep),
    /// Play/pause. Recreates the audio output after a device error.
    Toggle,
    /// OS media keys: does nothing if already playing.
    Play,
    /// Does nothing if already paused or stopped.
    Pause,
    Stop,
    Next,
    Prev,
    Seek(Duration),
    /// 0.0 – 1.0.
    SetVolume(f32),
    /// Transition length to the next track when a track ends on its own; zero = off,
    /// at most 12 s. The core does not persist it: the UI sends it at startup.
    SetCrossfade(Duration),
    /// The next track follows without a gap when a track ends on its own (on by
    /// default). No effect while crossfade is on. Not persisted: the UI sends it at startup.
    SetGapless(bool),
    /// ReplayGain: levels loudness using the tag value, or a value measured in the
    /// background when there is no tag. The core does not persist it: the UI sends
    /// it at startup.
    SetReplayGain(ReplayGain),
    /// dB for each band (`EQ_BANDS`); `None` = off.
    SetEqualizer(Option<[i8; 10]>),
    /// Audio output device (`OutputDevice::id`); `None` = system default.
    /// If the chosen device is missing, no other one is used: `PlayerError::Device`.
    SetOutputDevice(Option<String>),
    /// The reply is `Event::OutputDevices`.
    ListOutputDevices,
    /// Adds a new folder; rescans it if already added.
    ScanFolder(PathBuf),
    /// Removes a folder from the library and cancels its running scan. Does not touch the disk.
    RemoveFolder(PathBuf),
    /// Moves files to the OS trash and removes them from the library; the reply is
    /// `Event::Deleted`. Temporary tracks are left alone.
    DeleteTracks(Arc<[TrackId]>),
    /// Requests cover art; the reply is `Event::Cover`. The UI sends it only for
    /// visible covers.
    LoadCover(TrackId),
    /// Reads the track's lyrics, credits and format from its file; the reply is
    /// `Event::Details`.
    LoadDetails(TrackId),
    /// Writes tags to the files and updates the library; the reply is
    /// `Event::TagsEdited`. Temporary tracks are not modified.
    EditTags {
        tracks: Arc<[TrackId]>,
        edit: TagEdit,
    },
    /// Installs or updates `yt-dlp`; the state is reported in `Event::Downloader`.
    InstallDownloader,
    /// Looks up what a link points to; the reply is `Event::Resolved` with the same
    /// `request`. A new look-up cancels the previous one (which gets no reply).
    ResolveLink {
        request: u64,
        url: String,
    },
    /// Downloads one at a time; the list is reported in `Event::Downloads`. A finished
    /// download leaves the list and its folder is scanned into the library.
    Download(Arc<DownloadRequest>),
    /// Stops a download or removes a failed one (`Download::id`).
    CancelDownload(u64),
    /// Asks for the latest release of MusiQ; the replies are `Event::Update`.
    CheckUpdate,
    /// Downloads the release last reported as `Update::Available`. Only for one with
    /// `Release::automatic`.
    InstallUpdate,
}

/// A release newer than the running one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    /// "0.4.0".
    pub version: String,
    /// The changelog sections of every newer version, Markdown; may be empty.
    pub notes: String,
    /// This copy can download and install it by itself.
    pub automatic: bool,
}

impl Release {
    /// The release page, for copies that cannot update themselves.
    pub fn page(&self) -> String {
        format!(
            "https://github.com/Sedi98/MusiQ/releases/tag/v{}",
            self.version
        )
    }
}

/// The state of updating MusiQ itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Update {
    Checking,
    /// The running version is the newest.
    Current,
    Available(Arc<Release>),
    Downloading(Arc<Release>),
    /// Downloaded and verified: the UI starts `Restart` and quits.
    Ready(Arc<Release>, Restart),
    /// `release` is `None` if the check itself failed.
    Failed {
        release: Option<Arc<Release>>,
        error: UpdateError,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateError {
    Network,
    /// The file could not be written.
    Disk,
    /// The downloaded file is not the published one.
    Checksum,
    /// The installer did not start, or anything else.
    Other,
}

/// What finishes an update after the app has quit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Restart {
    /// The Windows installer, and the folder to update.
    Setup { installer: PathBuf, dir: PathBuf },
    /// The AppImage, already replaced.
    AppImage(PathBuf),
}

impl Restart {
    /// Starts the installer or the new version; it waits for this process to end.
    pub fn launch(&self) -> std::io::Result<()> {
        match self {
            #[cfg(windows)]
            Restart::Setup { installer, dir } => {
                use std::os::windows::process::CommandExt;
                // `/D=` must be last and unquoted, even with spaces.
                let mut target = std::ffi::OsString::from("/D=");
                target.push(dir);
                std::process::Command::new(installer)
                    .args(["/S", "/UPDATE"])
                    .raw_arg(target)
                    .spawn()
                    .map(drop)
            }
            #[cfg(unix)]
            Restart::AppImage(file) => {
                use std::os::unix::process::CommandExt;
                let wait = r#"while kill -0 "$0" 2>/dev/null; do sleep 0.2; done; exec "$1""#;
                std::process::Command::new("sh")
                    .args(["-c", wait])
                    .arg(std::process::id().to_string())
                    .arg(file)
                    .process_group(0)
                    .spawn()
                    .map(drop)
            }
            _ => Err(std::io::ErrorKind::Unsupported.into()),
        }
    }
}

/// The state of the program that does the downloading.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Downloader {
    /// Not installed and not on `PATH`.
    Missing,
    Installing,
    Ready,
    /// Installing failed.
    Failed(DownloadError),
}

/// Why a link could not be looked up or downloaded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DownloadError {
    /// Not a link to a supported site.
    Unsupported,
    /// Nothing there that can be played without `ffmpeg`.
    NoAudio,
    /// Playlists are not supported.
    Playlist,
    /// A live stream has no end.
    Live,
    /// Private, removed or blocked.
    Unavailable,
    Network,
    /// `yt-dlp` or `curl` is missing or does not run.
    Tool,
    /// The file could not be written.
    Disk,
    Other,
}

/// What a link points to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preview {
    pub url: String,
    pub title: String,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub duration: Option<Duration>,
    /// Domain, e.g. "youtube.com".
    pub site: String,
    /// Bytes, may be an estimate.
    pub size: Option<u64>,
    /// Square JPEG.
    pub cover: Option<Arc<[u8]>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DownloadRequest {
    pub url: String,
    /// Written to the file's tags; an empty one is left out.
    pub title: String,
    pub artist: String,
    pub album: String,
    /// From the preview: a much shorter file is rejected.
    pub duration: Option<Duration>,
    pub cover: Option<Arc<[u8]>>,
    /// Destination folder; created if missing.
    pub folder: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Download {
    pub id: u64,
    pub request: Arc<DownloadRequest>,
    pub state: DownloadState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DownloadState {
    Queued,
    /// Percent.
    Running(u8),
    Failed(DownloadError),
}

/// Tag changes: `None` = leave the field alone, empty text or 0 = remove it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TagEdit {
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album_artist: Option<String>,
    pub album: Option<String>,
    pub genre: Option<String>,
    pub year: Option<u32>,
    pub disc: Option<u32>,
    pub number: Option<u32>,
}

/// The tag was not written; the file is unchanged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TagFailure {
    Denied,
    Missing,
    DiskFull,
    /// Another program is holding the file.
    Busy,
    /// The file cannot be read, or its format cannot store this tag.
    Unsupported,
}

/// A track's lyrics.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Lyrics {
    #[default]
    None,
    /// Untimed lines; an empty line separates stanzas.
    Plain(Vec<String>),
    /// Sorted by time; empty text = instrumental part.
    Synced(Vec<(Duration, String)>),
}

/// File information that is not stored in `Track`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Details {
    pub lyrics: Lyrics,
    pub composer: Option<String>,
    pub lyricist: Option<String>,
    pub producer: Option<String>,
    pub label: Option<String>,
    /// File extension, uppercase.
    pub format: Option<String>,
    /// kbit/s.
    pub bitrate: Option<u32>,
    /// Hz.
    pub sample_rate: Option<u32>,
    pub channels: Option<u8>,
    /// Bytes.
    pub size: Option<u64>,
}

/// Equalizer bands, Hz.
pub const EQ_BANDS: [u32; 10] = [31, 62, 125, 250, 500, 1000, 2000, 4000, 8000, 16000];
/// Maximum boost and cut of a single band, dB.
pub const EQ_MAX_DB: i8 = 12;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputDevice {
    /// Stable across launches.
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Repeat {
    #[default]
    Off,
    All,
    One,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ReplayGain {
    #[default]
    Off,
    /// Every track is levelled on its own.
    Track,
    /// Keeps the loudness differences within an album. Falls back to the track tag without an album tag.
    Album,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PlaybackState {
    #[default]
    Stopped,
    Loading,
    Playing,
    Paused,
}

/// Playback position. Written by the audio callback, read by the UI; no event is sent.
#[derive(Debug, Default)]
pub struct PositionClock {
    micros: AtomicU64,
}

impl PositionClock {
    pub fn get(&self) -> Duration {
        Duration::from_micros(self.micros.load(Ordering::Relaxed))
    }

    /// No locks or allocations: safe to call from the audio callback.
    pub fn set(&self, position: Duration) {
        self.micros
            .store(position.as_micros() as u64, Ordering::Relaxed);
    }

    /// Sets the position to `to` only if it is still `from`: a callback playing old
    /// audio cannot overwrite a new position written by the controller.
    pub(crate) fn advance(&self, from: Duration, to: Duration) -> bool {
        self.micros
            .compare_exchange(
                from.as_micros() as u64,
                to.as_micros() as u64,
                Ordering::Relaxed,
                Ordering::Relaxed,
            )
            .is_ok()
    }
}

#[derive(Debug, Clone)]
pub struct PlayerSnapshot {
    pub state: PlaybackState,
    pub track: Option<TrackId>,
    /// Zero if unknown.
    pub duration: Duration,
    pub volume: f32,
    pub repeat: Repeat,
    pub shuffle: bool,
    pub sleep: Sleep,
    pub position: Arc<PositionClock>,
}

/// When to stop. Turns `Off` by itself once it fires.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Sleep {
    #[default]
    Off,
    /// Pause after this long (wall-clock time: pausing does not stop it).
    After(Duration),
    /// When the current track ends, the next one is ready and paused.
    EndOfTrack,
}

/// An album's permanent key (docs/pages.md §10).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AlbumKey {
    /// It has an album artist tag.
    Tagged { album_artist: String, album: String },
    /// No album artist tag: albums with the same name are separated by folder.
    Untagged { album: String, folder: PathBuf },
}

/// An artist's permanent key. `None` = "Unknown artist".
pub type ArtistKey = Option<String>;

/// A missing tag is `None`; the text shown instead is the UI's business.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Track {
    pub id: TrackId,
    #[serde(with = "os_path")]
    pub path: PathBuf,
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album_artist: Option<String>,
    pub album: Option<String>,
    pub genre: Option<String>,
    pub year: Option<u32>,
    pub disc: Option<u32>,
    pub number: Option<u32>,
    pub duration: Option<Duration>,
    /// When it was first added; a rescan does not change it.
    pub added: SystemTime,
}

impl Track {
    /// `None` without an album tag.
    pub fn album_key(&self) -> Option<AlbumKey> {
        let album = self.album.clone()?;
        Some(match &self.album_artist {
            Some(album_artist) => AlbumKey::Tagged {
                album_artist: album_artist.clone(),
                album,
            },
            None => AlbumKey::Untagged {
                album,
                folder: self.path.parent().unwrap_or(Path::new("")).to_path_buf(),
            },
        })
    }

    pub fn artist_key(&self) -> ArtistKey {
        self.artist.clone()
    }
}

/// All tracks, sorted by `TrackId`.
#[derive(Debug, Default)]
pub struct Library {
    tracks: Vec<Track>,
    /// Temporarily opened files: `track` finds them, `tracks` does not contain them.
    guests: Vec<Track>,
}

impl Library {
    pub fn new(mut tracks: Vec<Track>) -> Self {
        tracks.sort_unstable_by_key(|track| track.id);
        Self {
            tracks,
            guests: Vec::new(),
        }
    }

    pub fn with_guests(mut self, mut guests: Vec<Track>) -> Self {
        guests.sort_unstable_by_key(|track| track.id);
        self.guests = guests;
        self
    }

    /// A temporarily opened track that does not belong to the library.
    pub fn is_guest(&self, id: TrackId) -> bool {
        self.guests.binary_search_by_key(&id, |t| t.id).is_ok()
    }

    pub fn tracks(&self) -> &[Track] {
        &self.tracks
    }

    pub fn track(&self, id: TrackId) -> Option<&Track> {
        [&self.tracks, &self.guests].into_iter().find_map(|list| {
            let index = list.binary_search_by_key(&id, |t| t.id).ok()?;
            Some(&list[index])
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FolderStatus {
    Idle,
    /// Waiting to be scanned.
    Queued,
    Scanning {
        /// Number of tracks found so far in this scan.
        found: usize,
    },
    /// The folder cannot be opened. Its tracks stay in the library.
    Unreadable,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Folder {
    pub path: PathBuf,
    pub tracks: usize,
    pub status: FolderStatus,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlayerError {
    /// The file could not be opened or decoded; the controller moves to the next one.
    File(TrackId),
    /// Every track failed in a row; playback stopped.
    AllFailed,
    /// The audio device is not working; playback is paused.
    Device,
    /// The folder could not be opened during a scan.
    Folder(PathBuf),
    /// The chosen folder is inside the already added `parent`.
    NestedFolder { parent: PathBuf },
}

#[derive(Debug, Clone)]
pub enum Event {
    /// The queue in play order; sent only when it changes.
    Queue {
        tracks: Arc<[TrackId]>,
        current: usize,
    },
    Player(PlayerSnapshot),
    /// Sent once at startup even if empty: this is how the UI tells "not arrived
    /// yet" apart from "empty".
    Library(Arc<Library>),
    /// The full list of folders. Arrives before the first `Library` at startup;
    /// scan progress and completion are reported with it too.
    Folders(Arc<[Folder]>),
    /// All playlists, "Favorites" first; only when they change.
    Playlists(Arc<[Playlist]>),
    /// Most played tracks (ID, count), highest first; only when they change. A
    /// track counts once half of it (at most 4 minutes) has been heard.
    MostPlayed(Arc<[(TrackId, u32)]>),
    /// Recently played tracks, newest first; only when they change. Counted by the
    /// same rule as `MostPlayed`.
    RecentlyPlayed(Arc<[TrackId]>),
    /// `found` of the `total` lines in the file were found; if zero, nothing is created.
    Imported {
        found: usize,
        total: usize,
    },
    /// Number of tracks written to the file; `None` = not written.
    Exported(Option<usize>),
    /// Loudness measurement for ReplayGain: running while `done < total`.
    Analysis {
        done: usize,
        total: usize,
    },
    /// The reply to `ListOutputDevices`.
    OutputDevices(Arc<[OutputDevice]>),
    /// The reply to `LoadCover`. `None` = no cover. The file is in the cache and may
    /// be deleted later: then `LoadCover` is sent again.
    Cover {
        track: TrackId,
        path: Option<Arc<Path>>,
    },
    /// The reply to `LoadDetails`; unread parts are empty.
    Details {
        track: TrackId,
        details: Arc<Details>,
    },
    /// The reply to `EditTags`: `written` of `total` files were written; `failed`
    /// is the first error. The new library arrives before this.
    TagsEdited {
        written: usize,
        total: usize,
        failed: Option<TagFailure>,
    },
    /// The reply to `DeleteTracks`: `deleted` of `total` files were moved to the
    /// trash; the rest are untouched. The new library arrives before this.
    Deleted {
        deleted: usize,
        total: usize,
    },
    Error(PlayerError),
    /// Sent at startup and on every change.
    Downloader(Downloader),
    /// The reply to `ResolveLink`.
    Resolved {
        request: u64,
        result: Result<Preview, DownloadError>,
    },
    /// Waiting, running and failed downloads, oldest first.
    Downloads(Arc<[Download]>),
    Update(Update),
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track(id: u32, album_artist: Option<&str>, album: Option<&str>, path: &str) -> Track {
        Track {
            id: TrackId(id),
            path: path.into(),
            title: None,
            artist: None,
            album_artist: album_artist.map(Into::into),
            album: album.map(Into::into),
            genre: None,
            year: None,
            disc: None,
            number: None,
            duration: None,
            added: SystemTime::UNIX_EPOCH,
        }
    }

    #[test]
    fn album_key_uses_album_artist_else_folder() {
        let tagged_1 = track(1, Some("A"), Some("X"), "m/one/1.mp3");
        let tagged_2 = track(2, Some("A"), Some("X"), "m/two/2.mp3");
        assert_eq!(tagged_1.album_key(), tagged_2.album_key());

        let same_folder = track(3, None, Some("X"), "m/one/3.mp3");
        let same_folder_2 = track(4, None, Some("X"), "m/one/4.mp3");
        let other_folder = track(5, None, Some("X"), "m/two/5.mp3");
        assert_eq!(same_folder.album_key(), same_folder_2.album_key());
        assert_ne!(same_folder.album_key(), other_folder.album_key());

        assert_eq!(track(6, Some("A"), None, "m/6.mp3").album_key(), None);
    }

    #[test]
    fn library_finds_tracks_by_id() {
        let library = Library::new(vec![
            track(9, None, None, "9.mp3"),
            track(2, None, None, "2.mp3"),
        ]);
        assert_eq!(library.track(TrackId(9)).unwrap().id, TrackId(9));
        assert_eq!(library.track(TrackId(2)).unwrap().id, TrackId(2));
        assert!(library.track(TrackId(3)).is_none());
    }
}
