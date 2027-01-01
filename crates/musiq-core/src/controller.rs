//! The player's state machine (ARCHITECTURE.md §3). Synchronous: the controller thread
//! passes messages to `handle`, and calls `tick` during playback.
//!
//! A `DecoderTask` is sent to the decoder, replies come back as `Msg`. Every task has a
//! `job` number: a reply with an old number is ignored.

use std::collections::{HashMap, HashSet, VecDeque};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant, SystemTime};

use crate::Notify;
use crate::api::{
    Command, Details, EQ_MAX_DB, Event, FolderStatus, Library, OutputDevice, PlaybackState,
    PlayerError, PlayerSnapshot, Playlist, PositionClock, Repeat, ReplayGain, Sleep, TagEdit,
    TagFailure, Track, TrackId,
};
use crate::audio::output;
use crate::download;
use crate::library::covers::CoverTask;
use crate::library::details::DetailsTask;
use crate::library::scan::{self, ScanReport, ScanTask, ScannedTrack};
use crate::library::store::{self, Dirs, Session, Settings};
use crate::library::tags::TagTask;
use crate::library::{Catalog, Change, key};
use crate::loudness::{Gains, Job, Measured, Report};
use crate::playlists::{self, Known, Playlists};
use crate::plays::{self, Plays, PlaysFile};
use crate::queue::Queue;
use crate::watcher::WatchTask;

/// Minimum interval between sending `Library` during a scan.
const LIBRARY_INTERVAL: Duration = Duration::from_secs(1);
/// Volume is written once it has not changed for this long: a slider sends `SetVolume` repeatedly.
const VOLUME_SAVE_DELAY: Duration = Duration::from_millis(500);
/// The session is written this long after the queue or state changes.
const SESSION_DELAY: Duration = Duration::from_secs(1);
/// Interval for writing the position during playback (in case of a sudden exit).
const SESSION_INTERVAL: Duration = Duration::from_secs(30);
const LOUDNESS_SAVE_DELAY: Duration = Duration::from_secs(30);
/// The decoder holds this much of a track's end in memory (48 kHz stereo: ~4.6 MB).
const MAX_CROSSFADE: Duration = Duration::from_secs(12);

/// Opens arriving within this interval are one selection: Explorer launches the app
/// separately for each of many files.
const OPEN_BATCH: Duration = Duration::from_secs(1);

/// A larger clock advance between two `tick`s does not count as listening.
const LISTEN_STEP: Duration = Duration::from_secs(2);

/// A message on the controller's single input channel.
#[derive(Debug)]
pub(crate) enum Msg {
    Command(Command),
    /// The decoder opened the file. `None` = duration unknown.
    Ready {
        job: u64,
        duration: Option<Duration>,
    },
    /// The decoder wrote the file to the end into the ring.
    Finished {
        job: u64,
    },
    /// The file is decoded to the end (with crossfade its end is held in the decoder).
    /// The reply is `Join` or `Drain`.
    Ending {
        job: u64,
    },
    /// The file could not be opened or decoded.
    Failed {
        job: u64,
    },
    /// `stream` = the number given to `Output::open`.
    DeviceError {
        stream: u64,
    },
    /// The reply of the thread handling `ListOutputDevices`.
    OutputDevices(Vec<OutputDevice>),
    /// The reply of the thread handling `LoadDetails`.
    Details {
        track: TrackId,
        details: Details,
    },
    /// The reply of the thread handling `EditTags`.
    /// Files moved to the trash (no longer in place).
    Trashed {
        removed: Vec<PathBuf>,
        total: usize,
    },
    Tags {
        written: Vec<ScannedTrack>,
        total: usize,
        failed: Option<TagFailure>,
    },
    /// A ready library (the UI's path without scanning, and tests).
    Library(Arc<Library>),
    /// The scanner's report.
    Scan {
        scan: u64,
        report: ScanReport,
    },
    /// Progress of the loudness thread.
    Loudness(Report),
    /// The reply of the cover thread.
    Cover {
        track: TrackId,
        path: Option<PathBuf>,
    },
    /// Something changed in a watched folder.
    Changed(PathBuf),
    /// A read M3U file; `None` = could not be opened.
    Imported {
        name: String,
        paths: Option<Vec<PathBuf>>,
    },
    /// M3U export finished: number of tracks written.
    Exported(Option<usize>),
    /// An event of the download thread.
    Download(Box<Event>),
    /// A download was saved in this folder.
    Downloaded(PathBuf),
    /// Files of `OpenFiles` with their tags read.
    Opened(Vec<ScannedTrack>),
    /// Stops the thread loop (`engine.rs`).
    Shutdown,
}

#[derive(Debug, PartialEq)]
pub(crate) enum DecoderTask {
    /// Drop the previous task and play `path` from `position`. Reply: `Ready`, then
    /// `Finished`, or `Failed`. Seeking is done with this too.
    Play {
        job: u64,
        path: PathBuf,
        position: Duration,
        /// Measured ReplayGain; ignored for a file that has a tag.
        measured: Gains,
    },
    /// Drop the task and empty the ring.
    Stop,
    /// Reply to `Ending`: mix the start of `path` with the held end. The ring is not
    /// emptied. Replies are as for `Play`.
    Join {
        job: u64,
        path: PathBuf,
        measured: Gains,
    },
    /// Reply to `Ending` (no next track or gapless is off): play the held end as it is,
    /// then `Finished`.
    Drain,
}

/// The audio output. Lives on the controller thread (`Send` is not required).
pub(crate) trait Output {
    /// (Re)creates the stream and ring; errors of this stream must arrive with the number
    /// `stream`, and the playback position must be written to `clock`.
    /// `false` = the device did not open.
    fn open(&mut self, stream: u64, clock: &Arc<PositionClock>) -> bool;
    /// Drops the stream: a failing device must not be held throughout a pause.
    fn close(&mut self);
    fn set_paused(&mut self, paused: bool);
    fn set_volume(&mut self, volume: f32);
    /// Crossfade length; zero = off.
    fn set_fade(&mut self, fade: Duration);
    fn set_equalizer(&mut self, gains: Option<[i8; 10]>);
    fn set_replay_gain(&mut self, mode: ReplayGain);
    /// Device for the next `open`; `None` = system default.
    fn set_device(&mut self, id: Option<String>);
    /// The ring is empty.
    fn is_drained(&self) -> bool;
}

/// To tell whether `Event::Player` has changed.
type PlayerKey = (
    PlaybackState,
    Option<TrackId>,
    Duration,
    f32,
    Repeat,
    bool,
    Sleep,
);

pub(crate) struct Controller<O: Output> {
    output: O,
    decoder: Sender<DecoderTask>,
    scanner: Sender<ScanTask>,
    events: Sender<Event>,
    notify: Notify,
    /// `None` = there is no cache folder.
    covers: Option<Sender<CoverTask>>,
    downloads: Option<Sender<download::Task>>,
    details: Option<Sender<DetailsTask>>,
    tags: Option<Sender<TagTask>>,
    trash: Option<Sender<Vec<PathBuf>>>,
    /// Deletions awaiting a reply, in the order sent.
    deleting: VecDeque<Vec<TrackId>>,
    /// The loudness thread; `None` = not measured.
    loudness: Option<Sender<Job>>,
    measured: HashMap<PathBuf, Measured>,
    /// Cancel flag and number of the running measurement.
    measuring: Arc<AtomicBool>,
    generation: u64,
    /// When the measurements are to be written.
    save_loudness_at: Option<Instant>,
    /// The measured value of the current track: it does not change during the track,
    /// otherwise the level would jump on seek.
    gain: Option<(TrackId, Gains)>,
    catalog: Catalog,
    /// Temporary tracks; they do not go into the catalog or to disk.
    guests: Vec<Track>,
    /// The next temporary ID: counts down to stay away from the catalog's.
    next_guest: u32,
    /// Time of the last open.
    opened_at: Option<Instant>,
    /// The folder watcher thread; `None` = not watched.
    watcher: Option<Sender<WatchTask>>,
    /// Folders that changed while being scanned: rescanned after the scan.
    stale: Vec<PathBuf>,
    playlists: Playlists,
    /// `false` = `playlists.bin` was not read and will not be overwritten.
    playlists_writable: bool,
    /// The last `Event::Playlists`.
    sent_playlists: Arc<[Playlist]>,
    pub(crate) plays: Plays,
    /// `false` = `plays.bin` was not read and will not be overwritten.
    plays_writable: bool,
    /// The last `Event::MostPlayed`.
    sent_most: Arc<[(TrackId, u32)]>,
    /// The last `Event::RecentlyPlayed`.
    sent_recent: Arc<[TrackId]>,
    /// Time heard in the current playthrough (seeking does not count).
    listened: Duration,
    /// The current playthrough has already been counted.
    counted: bool,
    /// The position at the last addition to `listened`.
    heard_at: Duration,
    /// The thread reading an M3U sends its reply here.
    inbox: Option<Sender<Msg>>,
    /// `None` = nothing is saved (tests, example).
    dirs: Option<Dirs>,
    /// The catalog has changes not yet written to disk.
    unsaved_library: bool,
    /// When the volume is to be written.
    save_volume_at: Option<Instant>,
    /// When the session is to be written.
    save_session_at: Option<Instant>,
    /// Time of the last `Library` during a scan.
    published: Option<Instant>,
    library: Arc<Library>,
    queue: Queue,
    clock: Arc<PositionClock>,
    state: PlaybackState,
    duration: Duration,
    volume: f32,
    fade: Duration,
    gapless: bool,
    replay_gain: ReplayGain,
    equalizer: Option<[i8; 10]>,
    /// The chosen output device; `None` = system default.
    device: Option<String>,
    sleep: Sleep,
    /// The time of `Sleep::After`.
    sleep_at: Option<Instant>,
    /// The current track has been `Ready` at least once. `Paused` + `false` = still loading.
    ready: bool,
    decoder_done: bool,
    job: u64,
    /// `false` if there is no stream (not opened yet, or device error).
    output_open: bool,
    stream: u64,
    /// Number of tracks that failed in a row.
    failures: usize,
    sent: PlayerKey,
    /// `Queue::rev` of the last `Event::Queue`.
    sent_queue: u64,
    /// An event was sent during this message.
    emitted: bool,
}

impl<O: Output> Controller<O> {
    pub(crate) fn new(
        output: O,
        decoder: Sender<DecoderTask>,
        scanner: Sender<ScanTask>,
        events: Sender<Event>,
        notify: Notify,
    ) -> Self {
        let mut controller = Self {
            output,
            decoder,
            scanner,
            events,
            notify,
            covers: None,
            downloads: None,
            details: None,
            tags: None,
            trash: None,
            deleting: VecDeque::new(),
            loudness: None,
            measured: HashMap::new(),
            measuring: Arc::default(),
            generation: 0,
            save_loudness_at: None,
            gain: None,
            catalog: Catalog::default(),
            guests: Vec::new(),
            next_guest: u32::MAX,
            opened_at: None,
            watcher: None,
            stale: Vec::new(),
            playlists: Playlists::default(),
            playlists_writable: true,
            sent_playlists: Playlists::default().view(&Default::default()),
            plays: Plays::default(),
            plays_writable: true,
            sent_most: Arc::default(),
            sent_recent: Arc::default(),
            listened: Duration::ZERO,
            counted: false,
            heard_at: Duration::ZERO,
            inbox: None,
            dirs: None,
            unsaved_library: false,
            save_volume_at: None,
            save_session_at: None,
            published: None,
            library: Arc::default(),
            queue: Queue::new(),
            clock: Arc::default(),
            state: PlaybackState::Stopped,
            duration: Duration::ZERO,
            volume: 1.0,
            fade: Duration::ZERO,
            gapless: true,
            replay_gain: ReplayGain::Off,
            device: None,
            sleep: Sleep::Off,
            sleep_at: None,
            equalizer: None,
            ready: false,
            decoder_done: false,
            job: 0,
            output_open: false,
            stream: 0,
            failures: 0,
            sent: Default::default(),
            sent_queue: 0,
            emitted: false,
        };
        controller.sent = controller.key();
        controller
    }

    pub(crate) fn set_covers(&mut self, covers: Sender<CoverTask>) {
        self.covers = Some(covers);
    }

    pub(crate) fn set_details(&mut self, details: Sender<DetailsTask>) {
        self.details = Some(details);
    }

    pub(crate) fn set_watcher(&mut self, watcher: Sender<WatchTask>) {
        self.watcher = Some(watcher);
    }

    pub(crate) fn set_inbox(&mut self, inbox: Sender<Msg>) {
        self.inbox = Some(inbox);
    }

    pub(crate) fn set_downloads(&mut self, downloads: Sender<download::Task>) {
        self.downloads = Some(downloads);
    }

    pub(crate) fn set_loudness(&mut self, loudness: Sender<Job>) {
        self.loudness = Some(loudness);
    }

    pub(crate) fn handle(&mut self, msg: Msg) {
        let mut seeked = false;
        match msg {
            Msg::Command(Command::Seek(position)) => seeked = self.seek(position),
            Msg::Command(command) => self.command(command),
            Msg::Ready { job, duration } if job == self.job => self.decoder_ready(duration),
            Msg::Finished { job } if job == self.job => self.decoder_done = true,
            Msg::Failed { job } if job == self.job => self.file_failed(),
            Msg::Ending { job } if job == self.job => {
                self.track_ending();
                // With `Repeat::One` the track does not change, but the position resets.
                seeked = true;
            }
            // Reply to an old task.
            Msg::Ready { .. } | Msg::Finished { .. } | Msg::Failed { .. } | Msg::Ending { .. } => {}
            Msg::DeviceError { stream } => self.device_failed(stream),
            Msg::OutputDevices(found) => self.emit(Event::OutputDevices(found.into())),
            Msg::Library(library) => self.set_library(library),
            Msg::Scan { scan, report } => self.scanned(scan, report),
            Msg::Cover { track, path } => self.emit(Event::Cover {
                track,
                path: path.map(Into::into),
            }),
            Msg::Tags {
                written,
                total,
                failed,
            } => self.tags_written(written, total, failed),
            Msg::Trashed { removed, total } => self.trashed(&removed, total),
            Msg::Details { track, details } => self.emit(Event::Details {
                track,
                details: details.into(),
            }),
            Msg::Loudness(report) => self.measured_report(report),
            Msg::Changed(path) => self.folder_changed(path),
            Msg::Imported { name, paths } => self.imported(&name, paths),
            Msg::Exported(tracks) => self.emit(Event::Exported(tracks)),
            Msg::Opened(found) => self.opened(found),
            Msg::Download(event) => self.emit(*event),
            Msg::Downloaded(folder) => self.downloaded(folder),
            Msg::Shutdown => {}
        }
        self.publish(seeked);
    }

    /// Startup: `Folders`, `Library` (even if empty) and `Player` (which gives the UI
    /// the clock and volume).
    pub(crate) fn announce(&mut self) {
        self.emit_folders();
        self.set_library(self.library.clone());
        self.download(download::Task::Announce);
        self.publish(true);
    }

    /// Restores the saved library and volume and queues the folders for scanning.
    /// Called before `announce`.
    ///
    /// If one of the files cannot be read, nothing is written during this session.
    pub(crate) fn restore(&mut self, dirs: Dirs) {
        let settings = store::load::<Settings>(&dirs.settings_file());
        let library = store::load_library(&dirs.library_file());
        let writable = settings.is_ok() && library.is_ok();
        for error in [settings.as_ref().err(), library.as_ref().err()]
            .into_iter()
            .flatten()
        {
            eprintln!("could not read saved data, nothing will be written: {error}");
        }
        if let Ok(Some(settings)) = settings
            && !settings.volume.is_nan()
        {
            self.volume = settings.volume.clamp(0.0, 1.0);
        }
        if let Ok(Some(file)) = library {
            self.catalog = Catalog::restore(file);
            self.library = Arc::new(self.catalog.library());
            for path in self.catalog.folder_paths() {
                if let Ok(Some(task)) = self.catalog.add(&path) {
                    self.start_scan(task);
                }
            }
        }
        match store::load(&dirs.playlists_file()) {
            Ok(Some(playlists)) => self.playlists = playlists,
            Ok(None) => {}
            Err(error) => {
                eprintln!("could not read playlists, they will not be written: {error}");
                self.playlists_writable = false;
            }
        }
        match store::load::<PlaysFile>(&dirs.plays_file()) {
            Ok(Some(file)) => self.plays = Plays::restore(file),
            Ok(None) => {}
            Err(error) => {
                eprintln!("could not read play counts, they will not be written: {error}");
                self.plays_writable = false;
            }
        }
        // It is a cache: if unreadable, it is measured again.
        if let Ok(Some(file)) = store::load::<Vec<(OsString, Measured)>>(&dirs.loudness_file()) {
            self.measured = file
                .into_iter()
                .map(|(path, measured)| (path.into(), measured))
                .collect();
        }
        // An unreadable session does not prevent writing the library and volume.
        match store::load::<Session>(&dirs.session_file()) {
            Ok(Some(session)) => self.restore_session(session),
            Ok(None) => {}
            Err(error) => eprintln!("could not read the session: {error}"),
        }
        self.dirs = writable.then_some(dirs);
    }

    /// Restores the queue and position. Does not play or open the device: `Toggle`
    /// resumes where it left off, as after a device error.
    fn restore_session(&mut self, session: Session) {
        if !self.queue.restore(session.queue) {
            return;
        }
        let library = self.library.clone();
        let current = self.queue.current().and_then(|id| library.track(id));
        let Some(track) = current.filter(|t| t.path.as_os_str() == session.path) else {
            self.queue.play_from(&[], 0);
            return;
        };
        self.duration = track.duration.unwrap_or_default();
        self.queue.retain(|id| library.track(id).is_some());
        if !session.stopped {
            self.state = PlaybackState::Paused;
            self.set_clock(match self.duration.is_zero() {
                true => session.position,
                false => session.position.min(self.duration),
            });
        }
    }

    fn save_session(&mut self) {
        // The position advances while playing, so it must be written again.
        self.save_session_at = self.is_playing().then(|| Instant::now() + SESSION_INTERVAL);
        let Some(dirs) = &self.dirs else {
            return;
        };
        // A temporary track cannot be restored: the previous session stays.
        if self
            .queue
            .current()
            .is_some_and(|id| self.library.is_guest(id))
        {
            return;
        }
        let current = self.queue.current().and_then(|id| self.library.track(id));
        let session = Session {
            queue: self.queue.state(),
            position: self.clock.get(),
            stopped: self.state == PlaybackState::Stopped,
            path: current.map_or_else(Default::default, |t| t.path.clone().into()),
        };
        if let Err(error) = store::save(&dirs.session_file(), &session) {
            eprintln!("could not write the session: {error}");
        }
    }

    /// Time left until a pending write or timer: the thread must wake then even if no
    /// message arrives.
    pub(crate) fn due_in(&self) -> Option<Duration> {
        self.save_volume_at
            .into_iter()
            .chain(self.sleep_at)
            .chain(self.save_session_at)
            .chain(self.save_loudness_at)
            .min()
            .map(|at| at.saturating_duration_since(Instant::now()))
    }

    pub(crate) fn save_if_due(&mut self) {
        if self.save_volume_at.is_some_and(|at| Instant::now() >= at) {
            self.save_volume();
        }
        if self.save_session_at.is_some_and(|at| Instant::now() >= at) {
            self.save_session();
        }
        if self.save_loudness_at.is_some_and(|at| Instant::now() >= at) {
            self.save_loudness();
        }
    }

    /// Before exit: whatever has not been written.
    pub(crate) fn flush(&mut self) {
        // It holds the sender of its own channel: the channel does not close by itself.
        if let Some(watcher) = &self.watcher {
            let _ = watcher.send(WatchTask::Shutdown);
        }
        if self.save_volume_at.is_some() {
            self.save_volume();
        }
        if self.unsaved_library {
            self.save_library();
        }
        self.save_session();
        if self.save_loudness_at.is_some() {
            self.save_loudness();
        }
    }

    fn save_loudness(&mut self) {
        self.save_loudness_at = None;
        let Some(dirs) = &self.dirs else {
            return;
        };
        let file: Vec<(OsString, &Measured)> = self
            .measured
            .iter()
            .map(|(path, measured)| (path.clone().into(), measured))
            .collect();
        if let Err(error) = store::save(&dirs.loudness_file(), &file) {
            eprintln!("could not write the loudness cache: {error}");
        }
    }

    /// Sends files without a tag to have their loudness (re)measured; cancels the running
    /// job if ReplayGain is off. If a scan is not finished, called when it is.
    fn measure(&mut self) {
        let Some(loudness) = self.loudness.clone() else {
            return;
        };
        self.measuring.store(true, Ordering::Relaxed);
        self.generation += 1;
        if self.replay_gain == ReplayGain::Off {
            self.emit(Event::Analysis { done: 0, total: 0 });
            return;
        }
        let scanning = self.catalog.folders().iter().any(|folder| {
            matches!(
                folder.status,
                FolderStatus::Queued | FolderStatus::Scanning { .. }
            )
        });
        if scanning {
            return;
        }
        // Results for files that left the library are not kept.
        let paths: HashSet<&Path> = self.library.tracks().iter().map(|t| &*t.path).collect();
        self.measured.retain(|path, _| paths.contains(&**path));
        self.measuring = Arc::default();
        let _ = loudness.send(Job {
            groups: self.albums(),
            known: self.measured.clone(),
            cancel: self.measuring.clone(),
            generation: self.generation,
        });
    }

    /// The library's files grouped by album; the albums of the current and next track
    /// come first.
    fn albums(&self) -> Vec<Vec<PathBuf>> {
        let mut groups: Vec<Vec<PathBuf>> = Vec::new();
        let mut albums = HashMap::new();
        let mut of_track = HashMap::new();
        for track in self.library.tracks() {
            let group = match track.album_key() {
                Some(key) => *albums.entry(key).or_insert(groups.len()),
                None => groups.len(),
            };
            if group == groups.len() {
                groups.push(Vec::new());
            }
            groups[group].push(track.path.clone());
            of_track.insert(track.id, group);
        }
        let mut next = self.queue.clone();
        let soon = [self.queue.current(), next.advance()];
        let mut order: Vec<usize> = (0..groups.len()).collect();
        order.sort_by_key(|&group| {
            soon.iter()
                .position(|id| id.and_then(|id| of_track.get(&id)) == Some(&group))
                .unwrap_or(soon.len())
        });
        order
            .into_iter()
            .map(|group| std::mem::take(&mut groups[group]))
            .collect()
    }

    fn measured_report(&mut self, report: Report) {
        // Results of a cancelled job are correct too, only its progress is outdated.
        if !report.entries.is_empty() {
            self.measured.extend(report.entries);
            let soon = Instant::now() + LOUDNESS_SAVE_DELAY;
            if self.dirs.is_some() {
                self.save_loudness_at.get_or_insert(soon);
            }
        }
        if report.generation == self.generation {
            self.emit(Event::Analysis {
                done: report.done,
                total: report.total,
            });
        }
    }

    /// The measured value of the current track; stays the same until the track changes.
    fn measured_gain(&mut self, track: TrackId, path: &Path) -> Gains {
        match self.gain {
            Some((id, gains)) if id == track => gains,
            _ => {
                let gains = self.measured.get(path).map(|m| m.gains).unwrap_or_default();
                self.gain = Some((track, gains));
                gains
            }
        }
    }

    // A failed write is not retried at once: the next change writes again.
    fn save_volume(&mut self) {
        self.save_volume_at = None;
        let Some(dirs) = &self.dirs else {
            return;
        };
        let settings = Settings {
            volume: self.volume,
        };
        if let Err(error) = store::save(&dirs.settings_file(), &settings) {
            eprintln!("could not write settings: {error}");
        }
    }

    fn save_library(&mut self) {
        self.unsaved_library = false;
        let Some(dirs) = &self.dirs else {
            return;
        };
        if let Err(error) = store::save_library(&dirs.library_file(), &self.catalog.snapshot()) {
            eprintln!("could not write the library: {error}");
            // Tried once more on exit.
            self.unsaved_library = true;
        }
    }

    pub(crate) fn is_playing(&self) -> bool {
        self.state == PlaybackState::Playing
    }

    /// Checks the timer and the end of the track: the decoder is done **and** the ring is empty.
    pub(crate) fn tick(&mut self) {
        self.listen();
        self.sleep_if_due(Instant::now());
        if self.state == PlaybackState::Playing && self.decoder_done && self.output.is_drained() {
            self.failures = 0;
            let rest = self.sleep == Sleep::EndOfTrack;
            if rest {
                self.sleep = Sleep::Off;
            }
            if self.queue.advance().is_some() {
                if rest {
                    self.rest();
                } else {
                    self.state = PlaybackState::Loading;
                }
                self.start_current();
            } else {
                self.stop();
            }
            self.publish(false);
        }
    }

    fn set_sleep(&mut self, sleep: Sleep) {
        self.sleep = sleep;
        self.sleep_at = match sleep {
            Sleep::After(left) => Instant::now().checked_add(left),
            Sleep::Off | Sleep::EndOfTrack => None,
        };
    }

    fn sleep_if_due(&mut self, now: Instant) {
        if self.sleep_at.is_none_or(|at| now < at) {
            return;
        }
        self.set_sleep(Sleep::Off);
        if matches!(self.state, PlaybackState::Playing | PlaybackState::Loading) {
            self.state = PlaybackState::Paused;
        }
        self.publish(false);
    }

    /// Pauses before loading the next track: the output is muted before `publish`,
    /// otherwise the first samples written by the decoder would be heard.
    fn rest(&mut self) {
        self.state = PlaybackState::Paused;
        if self.output_open {
            self.output.set_paused(true);
        }
    }

    /// Accumulates clock advance as listening; counts the track once the threshold is passed.
    fn listen(&mut self) {
        if self.state != PlaybackState::Playing {
            return;
        }
        let position = self.clock.get();
        let step = position.saturating_sub(self.heard_at);
        self.heard_at = position;
        if step > LISTEN_STEP {
            return;
        }
        self.listened += step;
        if self.listened >= plays::threshold(self.duration) {
            let path = self.uncounted();
            self.record_play(path);
        }
    }

    /// Path of the current track, once per playthrough. A temporary track is not counted.
    fn uncounted(&mut self) -> Option<PathBuf> {
        if std::mem::replace(&mut self.counted, true) {
            return None;
        }
        self.queue.current().and_then(|id| self.paths(&[id]).pop())
    }

    fn record_play(&mut self, path: Option<PathBuf>) {
        let Some(path) = path else {
            return;
        };
        self.plays.add(&key(&path), SystemTime::now());
        self.publish_plays();
        if std::mem::take(&mut self.emitted) {
            (self.notify)();
        }
        let Some(dirs) = self.dirs.as_ref().filter(|_| self.plays_writable) else {
            return;
        };
        if let Err(error) = store::save(&dirs.plays_file(), &self.plays.snapshot()) {
            eprintln!("could not write play counts: {error}");
        }
    }

    fn publish_plays(&mut self) {
        let known = self.known();
        let top = self.plays.top(&known);
        if top != self.sent_most {
            self.sent_most = top.clone();
            self.emit(Event::MostPlayed(top));
        }
        let recent = self.plays.recent(&known);
        if recent != self.sent_recent {
            self.sent_recent = recent.clone();
            self.emit(Event::RecentlyPlayed(recent));
        }
    }

    /// A new playthrough: the counter starts from zero.
    fn new_listen(&mut self) {
        self.listened = Duration::ZERO;
        self.counted = false;
    }

    /// When the controller changes the position: the skipped part does not count as listening.
    fn set_clock(&mut self, position: Duration) {
        self.clock.set(position);
        self.heard_at = position;
    }

    fn command(&mut self, command: Command) {
        match command {
            Command::PlayFrom { tracks, index } => {
                self.opened_at = None;
                self.play_from(&tracks, index);
            }
            Command::OpenFiles(paths) => self.open_files(paths),
            Command::PlayNext(tracks) => self.add_to_queue(&tracks, true),
            Command::Enqueue(tracks) => self.add_to_queue(&tracks, false),
            Command::JumpTo { at, track } => {
                if self.queue.holds(at, track) {
                    self.failures = 0;
                    self.queue.jump(at);
                    self.state = PlaybackState::Loading;
                    self.start_current();
                }
            }
            Command::RemoveFromQueue { at, track } => {
                if self.queue.holds(at, track) {
                    self.queue.remove(at);
                }
            }
            Command::MoveInQueue { at, track, up } => {
                if self.queue.holds(at, track) {
                    self.queue.shift(at, up);
                }
            }
            Command::ClearUpcoming => self.queue.clear_upcoming(),
            Command::CreatePlaylist { name, tracks } => {
                let paths = self.paths(&tracks);
                self.playlists.create(&name, paths);
                self.playlists_edited();
            }
            Command::RenamePlaylist { id, name } => {
                self.playlists.rename(id, &name);
                self.playlists_edited();
            }
            Command::DeletePlaylist(id) => {
                self.playlists.delete(id);
                self.playlists_edited();
            }
            Command::AddToPlaylist { id, tracks } => {
                let paths = self.paths(&tracks);
                self.playlists.add(id, paths);
                self.playlists_edited();
            }
            Command::RemoveFromPlaylist { id, at, track } => {
                let known = self.known();
                self.playlists.remove(id, at, track, &known);
                self.playlists_edited();
            }
            Command::MoveInPlaylist { id, at, track, up } => {
                let known = self.known();
                self.playlists.shift(id, at, track, up, &known);
                self.playlists_edited();
            }
            Command::ToggleFavorite(track) => {
                if let Some(path) = self.paths(&[track]).pop() {
                    self.playlists.toggle_favorite(path);
                    self.playlists_edited();
                }
            }
            Command::ImportPlaylist(path) => self.import(path),
            Command::ExportPlaylist { id, path } => self.export(id, path),
            Command::SetRepeat(repeat) => self.queue.set_repeat(repeat),
            Command::SetShuffle(shuffle) => self.queue.set_shuffle(shuffle),
            Command::SetSleep(sleep) => self.set_sleep(sleep),
            Command::Toggle => self.toggle(),
            Command::Play => {
                if matches!(self.state, PlaybackState::Paused | PlaybackState::Stopped) {
                    self.toggle();
                }
            }
            Command::Pause => {
                if matches!(self.state, PlaybackState::Playing | PlaybackState::Loading) {
                    self.toggle();
                }
            }
            Command::Stop => self.stop(),
            Command::Next => self.next(),
            Command::Prev => self.prev(),
            Command::SetVolume(volume) => self.set_volume(volume),
            Command::SetCrossfade(fade) => self.set_fade(fade),
            Command::SetGapless(gapless) => self.gapless = gapless,
            Command::SetReplayGain(mode) => self.set_replay_gain(mode),
            Command::SetOutputDevice(id) => self.set_device(id),
            Command::SetEqualizer(gains) => self.set_equalizer(gains),
            Command::ListOutputDevices => self.list_devices(),
            // Handled separately in `handle`.
            Command::Seek(_) => {}
            Command::ScanFolder(path) => self.scan_folder(&path),
            Command::RemoveFolder(path) => self.remove_folder(&path),
            Command::DeleteTracks(tracks) => self.delete_tracks(&tracks),
            Command::LoadCover(track) => self.load_cover(track),
            Command::LoadDetails(track) => self.load_details(track),
            Command::EditTags { tracks, edit } => self.edit_tags(&tracks, edit),
            Command::InstallDownloader => self.download(download::Task::Install),
            Command::ResolveLink { request, url } => {
                self.download(download::Task::Resolve { request, url });
            }
            Command::Download(request) => self.download(download::Task::Start(request)),
            Command::CancelDownload(id) => self.download(download::Task::Cancel(id)),
            Command::CheckUpdate => self.download(download::Task::CheckUpdate),
            Command::InstallUpdate => self.download(download::Task::InstallUpdate),
        }
    }

    /// No request goes unanswered: without a track or cache, `None` at once.
    fn load_cover(&mut self, track: TrackId) {
        if let Some(covers) = &self.covers
            && let Some(found) = self.library.track(track)
        {
            let task = CoverTask {
                track,
                path: found.path.clone(),
            };
            if covers.send(task).is_ok() {
                return;
            }
        }
        self.emit(Event::Cover { track, path: None });
    }

    pub(crate) fn set_tags(&mut self, tags: Sender<TagTask>) {
        self.tags = Some(tags);
    }

    fn edit_tags(&mut self, tracks: &[TrackId], edit: TagEdit) {
        let paths: Vec<PathBuf> = tracks
            .iter()
            .filter(|&&id| !self.library.is_guest(id))
            .filter_map(|&id| self.library.track(id).map(|t| t.path.clone()))
            .collect();
        let total = paths.len();
        if let Some(worker) = &self.tags
            && worker.send(TagTask { paths, edit }).is_ok()
        {
            return;
        }
        self.tags_written(Vec::new(), total, Some(TagFailure::Unsupported));
    }

    fn tags_written(
        &mut self,
        written: Vec<ScannedTrack>,
        total: usize,
        failed: Option<TagFailure>,
    ) {
        let count = written.len();
        if count > 0 {
            for track in written {
                self.catalog.update(track);
            }
            self.publish_library();
            self.save_library();
            // The file changed: loudness is measured again.
            self.measure();
        }
        self.emit(Event::TagsEdited {
            written: count,
            total,
            failed,
        });
    }

    pub(crate) fn set_trash(&mut self, trash: Sender<Vec<PathBuf>>) {
        self.trash = Some(trash);
    }

    fn delete_tracks(&mut self, tracks: &[TrackId]) {
        let paths: Vec<PathBuf> = tracks
            .iter()
            .filter(|&&id| !self.library.is_guest(id))
            .filter_map(|&id| self.library.track(id).map(|t| t.path.clone()))
            .collect();
        let total = paths.len();
        if total == 0 {
            return;
        }
        if let Some(worker) = &self.trash
            && worker.send(paths).is_ok()
        {
            self.deleting.push_back(tracks.to_vec());
            return;
        }
        self.trashed(&[], total);
    }

    fn trashed(&mut self, removed: &[PathBuf], total: usize) {
        if !removed.is_empty() {
            self.catalog.forget(removed);
            self.emit_folders();
            self.publish_library();
            self.save_library();
            self.measure();
        }
        // After `publish_library`: `set_library` looks at the list.
        self.deleting.pop_front();
        self.emit(Event::Deleted {
            deleted: removed.len(),
            total,
        });
    }

    /// Like `load_cover`: no request goes unanswered.
    fn load_details(&mut self, track: TrackId) {
        if let Some(worker) = &self.details
            && let Some(found) = self.library.track(track)
        {
            let task = DetailsTask {
                track,
                path: found.path.clone(),
            };
            if worker.send(task).is_ok() {
                return;
            }
        }
        self.emit(Event::Details {
            track,
            details: Default::default(),
        });
    }

    fn play_from(&mut self, tracks: &[TrackId], index: usize) {
        self.failures = 0;
        self.queue.play_from(tracks, index);
        // The UI's list may be out of date.
        let library = &self.library;
        self.queue.retain(|id| library.track(id).is_some());
        if self.queue.current().is_some() {
            self.state = PlaybackState::Loading;
            self.start_current();
        } else {
            self.stop();
        }
    }

    fn add_to_queue(&mut self, tracks: &[TrackId], next: bool) {
        let library = &self.library;
        let known: Vec<TrackId> = tracks
            .iter()
            .copied()
            .filter(|&id| library.track(id).is_some())
            .collect();
        if self.queue.is_empty() {
            if !known.is_empty() {
                self.play_from(&known, 0);
            }
        } else if next {
            self.queue.insert_next(&known);
        } else {
            self.queue.append(&known);
        }
    }

    /// Tags are read on a separate thread (like `import`).
    fn open_files(&self, paths: Vec<PathBuf>) {
        let Some(inbox) = self.inbox.clone() else {
            return;
        };
        std::thread::spawn(move || {
            let _ = inbox.send(Msg::Opened(scan::read_opened(paths)));
        });
    }

    fn opened(&mut self, found: Vec<ScannedTrack>) {
        if found.is_empty() {
            return;
        }
        let append = self.state != PlaybackState::Stopped
            && !self.queue.is_empty()
            && self.opened_at.is_some_and(|at| at.elapsed() < OPEN_BATCH);
        self.opened_at = Some(Instant::now());
        // A pending session is written before the queue is replaced: it will not be later.
        if !append && self.save_session_at.is_some() {
            self.save_session();
        }

        let known = self.known();
        let before = self.guests.len();
        self.guests.retain(|guest| self.queue.contains(guest.id));
        let mut changed = self.guests.len() != before;
        let mut ids = Vec::with_capacity(found.len());
        for file in found {
            let wanted = key(&file.path);
            let old = known
                .get(&wanted)
                .copied()
                .or_else(|| Some(self.guests.iter().find(|g| key(&g.path) == wanted)?.id));
            ids.push(old.unwrap_or_else(|| {
                let id = TrackId(self.next_guest);
                self.next_guest -= 1;
                self.guests.push(file.into_track(id, SystemTime::now()));
                changed = true;
                id
            }));
        }
        if changed {
            let library = Library::new(self.library.tracks().to_vec());
            self.set_library(Arc::new(library.with_guests(self.guests.clone())));
        }
        if append {
            self.queue.append(&ids);
        } else {
            self.play_from(&ids, 0);
        }
    }

    /// Paths of library tracks only: a temporary track does not go into a playlist.
    fn paths(&self, tracks: &[TrackId]) -> Vec<PathBuf> {
        tracks
            .iter()
            .filter(|&&id| !self.library.is_guest(id))
            .filter_map(|&id| Some(self.library.track(id)?.path.clone()))
            .collect()
    }

    fn known(&self) -> Known {
        let tracks = self.library.tracks().iter();
        tracks.map(|t| (key(&t.path), t.id)).collect()
    }

    fn publish_playlists(&mut self) {
        let view = self.playlists.view(&self.known());
        if view != self.sent_playlists {
            self.sent_playlists = view.clone();
            self.emit(Event::Playlists(view));
        }
    }

    fn playlists_edited(&mut self) {
        self.publish_playlists();
        let Some(dirs) = self.dirs.as_ref().filter(|_| self.playlists_writable) else {
            return;
        };
        if let Err(error) = store::save(&dirs.playlists_file(), &self.playlists) {
            eprintln!("could not write playlists: {error}");
        }
    }

    /// The file is read on a separate thread: a slow disk must not delay `Join`.
    fn import(&self, path: PathBuf) {
        let Some(inbox) = self.inbox.clone() else {
            return;
        };
        std::thread::spawn(move || {
            let name = path.file_stem().unwrap_or_default();
            let name = name.to_string_lossy().into_owned();
            let folder = path.parent().unwrap_or(Path::new(""));
            let paths = std::fs::read(&path)
                .ok()
                .map(|bytes| playlists::parse_m3u(&bytes, folder));
            let _ = inbox.send(Msg::Imported { name, paths });
        });
    }

    fn export(&self, id: u32, path: PathBuf) {
        let (Some(inbox), Some(paths)) = (self.inbox.clone(), self.playlists.paths(id)) else {
            return;
        };
        std::thread::spawn(move || {
            let written = playlists::write_m3u(&paths, &path);
            let _ = inbox.send(Msg::Exported(written.ok().map(|()| paths.len())));
        });
    }

    fn imported(&mut self, name: &str, paths: Option<Vec<PathBuf>>) {
        let paths = paths.unwrap_or_default();
        let total = paths.len();
        let known = self.known();
        // Stored with the spelling used in the library.
        let found: Vec<TrackId> = paths
            .iter()
            .filter_map(|path| known.get(&key(path)).copied())
            .collect();
        self.emit(Event::Imported {
            found: found.len(),
            total,
        });
        if !found.is_empty() {
            let paths = self.paths(&found);
            self.playlists.create(name, paths);
            self.playlists_edited();
        }
    }

    fn emit_queue(&mut self) {
        self.sent_queue = self.queue.rev();
        self.emit(Event::Queue {
            tracks: self.queue.play_order().into(),
            current: self.queue.position(),
        });
    }

    fn toggle(&mut self) {
        match self.state {
            PlaybackState::Stopped => {
                if self.queue.current().is_some() {
                    self.failures = 0;
                    self.state = PlaybackState::Loading;
                    self.start_current();
                }
            }
            PlaybackState::Loading | PlaybackState::Playing => self.state = PlaybackState::Paused,
            PlaybackState::Paused => {
                // After a device error: the stream is created and playback resumes where it was.
                if !self.output_open {
                    self.load(self.clock.get());
                    if !self.output_open {
                        return;
                    }
                }
                self.state = if self.ready {
                    PlaybackState::Playing
                } else {
                    PlaybackState::Loading
                };
            }
        }
    }

    fn next(&mut self) {
        if self.queue.is_empty() {
            return;
        }
        self.failures = 0;
        if self.queue.next().is_some() {
            self.change_track();
        } else {
            self.stop();
        }
    }

    fn prev(&mut self) {
        self.failures = 0;
        if self.queue.prev().is_some() {
            self.change_track();
        }
    }

    /// `Next` / `Prev` / file error: if it was Paused, it stays Paused.
    fn change_track(&mut self) {
        if self.state != PlaybackState::Paused {
            self.state = PlaybackState::Loading;
        }
        self.start_current();
    }

    /// Loads the queue's current track from the start.
    fn start_current(&mut self) {
        self.gain = None;
        self.new_listen();
        let track = self.queue.current().and_then(|id| self.library.track(id));
        self.duration = track.and_then(|t| t.duration).unwrap_or_default();
        self.ready = false;
        if self.state == PlaybackState::Paused && !self.output_open {
            // The device is not working: loading is postponed until `Toggle`.
            self.halt();
            self.set_clock(Duration::ZERO);
        } else {
            self.load(Duration::ZERO);
        }
    }

    /// Sends the current track as a new decoder task from `position`. If the device does
    /// not open, the state becomes `Paused`.
    fn load(&mut self, position: Duration) {
        let Some(track) = self.queue.current().and_then(|id| self.library.track(id)) else {
            return;
        };
        let (id, path) = (track.id, track.path.clone());
        self.job += 1;
        self.decoder_done = false;
        self.set_clock(position);
        if !self.open_output() {
            self.state = PlaybackState::Paused;
            return;
        }
        let job = self.job;
        let measured = self.measured_gain(id, &path);
        // The channel only closes on shutdown.
        let _ = self.decoder.send(DecoderTask::Play {
            job,
            path,
            position,
            measured,
        });
    }

    fn open_output(&mut self) -> bool {
        if !self.output_open {
            self.stream += 1;
            self.output_open = self.output.open(self.stream, &self.clock);
            if self.output_open {
                self.output.set_volume(self.volume);
                self.output.set_fade(self.fade);
                self.output.set_replay_gain(self.replay_gain);
                self.output.set_equalizer(self.equalizer);
                self.output.set_paused(true);
            } else {
                self.error(PlayerError::Device);
            }
        }
        self.output_open
    }

    /// Stops the decoder; makes the expected replies stale.
    fn halt(&mut self) {
        self.job += 1;
        self.decoder_done = false;
        let _ = self.decoder.send(DecoderTask::Stop);
    }

    fn stop(&mut self) {
        self.halt();
        self.state = PlaybackState::Stopped;
        self.ready = false;
        self.set_clock(Duration::ZERO);
    }

    /// `true` = the position changed.
    fn seek(&mut self, position: Duration) -> bool {
        // In Loading the UI disables seek, in Stopped it is ignored.
        if !matches!(self.state, PlaybackState::Playing | PlaybackState::Paused) {
            return false;
        }
        let position = if self.duration.is_zero() {
            position
        } else {
            position.min(self.duration)
        };
        if self.output_open {
            self.load(position);
        } else {
            self.set_clock(position);
        }
        true
    }

    fn set_volume(&mut self, volume: f32) {
        if volume.is_nan() {
            return;
        }
        self.volume = volume.clamp(0.0, 1.0);
        self.save_volume_at = Some(Instant::now() + VOLUME_SAVE_DELAY);
        if self.output_open {
            self.output.set_volume(self.volume);
        }
    }

    fn set_replay_gain(&mut self, mode: ReplayGain) {
        if self.replay_gain == mode {
            return;
        }
        let was_off = self.replay_gain == ReplayGain::Off;
        self.replay_gain = mode;
        // A running measurement continues when switching track ↔ album.
        if was_off || mode == ReplayGain::Off {
            self.measure();
        }
        self.gain = None;
        if self.output_open {
            self.output.set_replay_gain(mode);
            // The buffered audio is at the old level: decode again from the current position.
            if self.state != PlaybackState::Stopped {
                self.load(self.clock.get());
            }
        }
    }

    /// No reload: the decoder applies it while writing to the ring.
    fn set_equalizer(&mut self, gains: Option<[i8; 10]>) {
        self.equalizer = gains.map(|g| g.map(|g| g.clamp(-EQ_MAX_DB, EQ_MAX_DB)));
        if self.output_open {
            self.output.set_equalizer(self.equalizer);
        }
    }

    /// The open stream is closed; if it was playing, it continues from the same place on
    /// the new device. When paused, the device is not opened until `Toggle`.
    fn set_device(&mut self, id: Option<String>) {
        if self.device == id {
            return;
        }
        self.device = id.clone();
        self.output.set_device(id);
        if !self.output_open {
            return;
        }
        self.output.close();
        self.output_open = false;
        self.halt();
        // After closing: the old callback no longer changes the clock.
        if matches!(self.state, PlaybackState::Playing | PlaybackState::Loading) {
            self.load(self.clock.get());
        }
    }

    fn list_devices(&self) {
        let Some(inbox) = self.inbox.clone() else {
            return;
        };
        std::thread::spawn(move || {
            let _ = inbox.send(Msg::OutputDevices(output::devices()));
        });
    }

    fn set_fade(&mut self, fade: Duration) {
        self.fade = fade.min(MAX_CROSSFADE);
        if self.output_open {
            self.output.set_fade(self.fade);
        }
    }

    /// Gapless and crossfade: the next track is joined now and becomes current in the UI
    /// at once (it is heard the ring length later, at most 300 ms). The callback resets
    /// the clock at that point.
    fn track_ending(&mut self) {
        self.failures = 0;
        if self.sleep == Sleep::EndOfTrack || (!self.gapless && self.fade.is_zero()) {
            // After the ring empties, `tick` opens the next track the usual way (or keeps it
            // paused).
            let _ = self.decoder.send(DecoderTask::Drain);
            return;
        }
        // What is left in the ring and the crossfade will still be heard. If there was a seek
        // to the end, what is left is less than that.
        let left = self.duration.saturating_sub(self.heard_at);
        let left = left.min(self.fade + Duration::from_secs(1));
        let heard = (self.listened + left >= plays::threshold(self.duration))
            .then(|| self.uncounted())
            .flatten();
        let next = self.queue.advance();
        let Some(track) = next.and_then(|id| self.library.track(id)) else {
            // The channel only closes on shutdown.
            let _ = self.decoder.send(DecoderTask::Drain);
            self.record_play(heard);
            return;
        };
        self.duration = track.duration.unwrap_or_default();
        let (id, path) = (track.id, track.path.clone());
        self.job += 1;
        self.ready = false;
        self.decoder_done = false;
        self.set_clock(Duration::ZERO);
        self.new_listen();
        let job = self.job;
        self.gain = None;
        let measured = self.measured_gain(id, &path);
        let _ = self.decoder.send(DecoderTask::Join {
            job,
            path,
            measured,
        });
        // After `Join`: writing to disk must not leave the ring empty.
        self.record_play(heard);
    }

    fn decoder_ready(&mut self, duration: Option<Duration>) {
        self.ready = true;
        if let Some(duration) = duration {
            self.duration = duration;
        }
        if self.state == PlaybackState::Loading {
            self.state = PlaybackState::Playing;
        }
    }

    fn file_failed(&mut self) {
        let Some(track) = self.queue.current() else {
            return;
        };
        // A broken track has "ended" too: the next one must not be heard.
        let rest = self.sleep == Sleep::EndOfTrack;
        if rest {
            self.sleep = Sleep::Off;
        }
        // `Ready` does not reset the counter: files that open and then fail would loop
        // forever with `Repeat::All`.
        self.failures += 1;
        if self.failures >= self.queue.len() {
            self.error(PlayerError::AllFailed);
            self.stop();
            return;
        }
        self.error(PlayerError::File(track));
        if self.queue.next().is_some() {
            if rest {
                self.rest();
            }
            self.change_track();
        } else {
            self.stop();
        }
    }

    fn device_failed(&mut self, stream: u64) {
        if !self.output_open || stream != self.stream {
            return;
        }
        self.output_open = false;
        self.output.close();
        // The position stays in the clock: `Toggle` continues from there.
        self.halt();
        self.error(PlayerError::Device);
        // Paused makes no sense with an empty queue.
        if self.queue.current().is_some() {
            self.state = PlaybackState::Paused;
        }
    }

    fn set_library(&mut self, library: Arc<Library>) {
        self.library = library.clone();
        self.emit(Event::Library(library.clone()));
        self.publish_playlists();
        self.publish_plays();
        let gone = |id| library.track(id).is_none();
        // The current track deleted by the user: the queue stays and moves to the next one.
        // This holds even if the scan sees the deletion before `Msg::Trashed`.
        let deleted = self
            .queue
            .current()
            .is_some_and(|id| gone(id) && self.deleting.iter().any(|d| d.contains(&id)));
        let next = deleted.then(|| self.queue.leave(gone));
        if !self.queue.retain(|id| !gone(id)) {
            self.stop();
            return;
        }
        match next {
            Some(true) if self.state != PlaybackState::Stopped => {
                self.failures = 0;
                self.change_track();
            }
            Some(_) => {
                self.stop();
                self.new_listen();
                self.gain = None;
                let current = self.queue.current().and_then(|id| library.track(id));
                self.duration = current.and_then(|t| t.duration).unwrap_or_default();
            }
            None => {}
        }
    }

    fn download(&self, task: download::Task) {
        if let Some(downloads) = &self.downloads {
            // The thread only stops on shutdown.
            let _ = downloads.send(task);
        }
    }

    /// Rescans the library folder that holds `folder`, or adds `folder` itself.
    fn downloaded(&mut self, folder: PathBuf) {
        let saved = key(&folder);
        let holder = self
            .catalog
            .folder_paths()
            .into_iter()
            .find(|root| saved.starts_with(key(root)));
        match holder {
            Some(root) => self.folder_changed(root),
            None => self.scan_folder(&folder),
        }
    }

    fn scan_folder(&mut self, path: &Path) {
        match self.catalog.add(path) {
            Ok(Some(task)) => {
                self.emit_folders();
                self.start_scan(task);
                self.save_library();
            }
            Ok(None) => {}
            Err(parent) => self.error(PlayerError::NestedFolder { parent }),
        }
    }

    fn remove_folder(&mut self, path: &Path) {
        if self.catalog.remove(path) {
            if let Some(watcher) = &self.watcher {
                let path = std::path::absolute(path).unwrap_or_else(|_| path.into());
                let _ = watcher.send(WatchTask::Unwatch(path));
            }
            self.emit_folders();
            self.publish_library();
            self.save_library();
            self.measure();
        }
    }

    fn scanned(&mut self, scan: u64, report: ScanReport) {
        match self.catalog.report(scan, report) {
            Change::None => {}
            Change::Folders => self.emit_folders(),
            Change::Progress => {
                self.unsaved_library = true;
                self.emit_folders();
                if self
                    .published
                    .is_none_or(|at| at.elapsed() >= LIBRARY_INTERVAL)
                {
                    self.publish_library();
                }
            }
            Change::Finished => {
                // A folder must not look idle before its tracks are in the library.
                self.publish_library();
                self.emit_folders();
                // The first batch of the next scan should show at once.
                self.published = None;
                self.save_library();
                self.measure();
                for path in std::mem::take(&mut self.stale) {
                    self.folder_changed(path);
                }
            }
            Change::Unreadable(path) => {
                // Batches that were throttled must not stay unsent to the UI.
                self.publish_library();
                self.emit_folders();
                self.published = None;
                self.save_library();
                self.measure();
                self.error(PlayerError::Folder(path));
            }
        }
    }

    /// Watches the folder and scans it, in this order (`watcher.rs`). Never refresh a
    /// watch after a scan: a change made during the refresh would be lost.
    fn start_scan(&self, task: ScanTask) {
        // The channels only close on shutdown.
        match &self.watcher {
            Some(watcher) => {
                let _ = watcher.send(WatchTask::Scan(task));
            }
            None => {
                let _ = self.scanner.send(task);
            }
        }
    }

    /// The watcher's notice: a normal scan. A folder not in the list is not added.
    fn folder_changed(&mut self, path: PathBuf) {
        let changed = key(&path);
        if !self
            .catalog
            .folder_paths()
            .iter()
            .any(|p| key(p) == changed)
        {
            return;
        }
        match self.catalog.add(&path) {
            Ok(Some(task)) => {
                self.emit_folders();
                self.start_scan(task);
            }
            // The running scan may have missed the change.
            Ok(None) => {
                if !self.stale.contains(&path) {
                    self.stale.push(path);
                }
            }
            Err(_) => {}
        }
    }

    fn emit_folders(&mut self) {
        let folders = self.catalog.folders();
        self.emit(Event::Folders(folders));
    }

    fn publish_library(&mut self) {
        self.published = Some(Instant::now());
        let library = self.catalog.library().with_guests(self.guests.clone());
        self.set_library(Arc::new(library));
    }

    fn error(&mut self, error: PlayerError) {
        self.emit(Event::Error(error));
    }

    fn emit(&mut self, event: Event) {
        // If the UI has closed, there is nowhere to send.
        let _ = self.events.send(event);
        self.emitted = true;
    }

    fn key(&self) -> PlayerKey {
        let track = self.queue.current();
        (
            self.state,
            track,
            track.map_or(Duration::ZERO, |_| self.duration),
            self.volume,
            self.queue.repeat(),
            self.queue.shuffle(),
            self.sleep,
        )
    }

    /// At the end of every message: matches the output's pause to the state, and if
    /// something changed sends `Event::Player` and one `notify`.
    fn publish(&mut self, seeked: bool) {
        if self.output_open {
            self.output.set_paused(self.state != PlaybackState::Playing);
        }
        let key = self.key();
        let queued = self.queue.rev() != self.sent_queue;
        if (key != self.sent || queued || seeked) && self.dirs.is_some() {
            let soon = Instant::now() + SESSION_DELAY;
            self.save_session_at = Some(self.save_session_at.map_or(soon, |at| at.min(soon)));
        }
        if key != self.sent || seeked {
            self.sent = key;
            let (state, track, duration, volume, repeat, shuffle, sleep) = key;
            self.emit(Event::Player(PlayerSnapshot {
                state,
                track,
                duration,
                volume,
                repeat,
                shuffle,
                sleep,
                position: self.clock.clone(),
            }));
        }
        // After `Player`: the UI learns the current track from it first.
        if queued {
            self.emit_queue();
        }
        if std::mem::take(&mut self.emitted) {
            (self.notify)();
        }
    }
}

#[cfg(test)]
mod tests;
