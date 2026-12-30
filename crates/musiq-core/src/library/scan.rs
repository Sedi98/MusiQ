//! The scanner thread: walks folders and reads tags. Sends results to the controller
//! in batches.

use std::fs::{self, File};
use std::io::BufReader;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::time::{Duration, Instant, SystemTime};

use lofty::config::ParseOptions;
use lofty::file::{FileType, TaggedFile};
use lofty::prelude::*;
use lofty::probe::Probe;

use crate::api::{Track, TrackId};
use crate::controller::Msg;

const EXTENSIONS: [&str; 9] = [
    "mp3", "flac", "m4a", "aac", "ogg", "opus", "wav", "aif", "aiff",
];
/// Sent when the batch is full or the waiting time is up.
const BATCH: usize = 200;
const BATCH_TIME: Duration = Duration::from_millis(500);

#[derive(Debug)]
pub(crate) struct ScanTask {
    pub(crate) scan: u64,
    pub(crate) path: PathBuf,
    pub(crate) cancel: Arc<AtomicBool>,
}

/// A file's tags; `TrackId` and the added time are assigned by `Catalog`.
#[derive(Debug, Default)]
pub(crate) struct ScannedTrack {
    pub(crate) path: PathBuf,
    pub(crate) title: Option<String>,
    pub(crate) artist: Option<String>,
    pub(crate) album_artist: Option<String>,
    pub(crate) album: Option<String>,
    pub(crate) genre: Option<String>,
    pub(crate) year: Option<u32>,
    pub(crate) disc: Option<u32>,
    pub(crate) number: Option<u32>,
    pub(crate) duration: Option<Duration>,
}

impl ScannedTrack {
    pub(crate) fn into_track(self, id: TrackId, added: SystemTime) -> Track {
        Track {
            id,
            path: self.path,
            title: self.title,
            artist: self.artist,
            album_artist: self.album_artist,
            album: self.album,
            genre: self.genre,
            year: self.year,
            disc: self.disc,
            number: self.number,
            duration: self.duration,
            added,
        }
    }
}

#[derive(Debug)]
pub(crate) enum ScanReport {
    Started,
    Found(Vec<ScannedTrack>),
    /// `unread` = subfolders and files that could not be read.
    Done {
        unread: Vec<PathBuf>,
    },
    /// The folder itself cannot be opened.
    Unreadable,
}

/// Runs tasks one at a time; returns when the channel closes.
pub(crate) fn run(tasks: Receiver<ScanTask>, msgs: Sender<Msg>) {
    while let Ok(task) = tasks.recv() {
        if !scan(&task, &msgs) {
            return;
        }
    }
}

/// `false` = the controller is gone.
fn scan(task: &ScanTask, msgs: &Sender<Msg>) -> bool {
    let cancelled = || task.cancel.load(Ordering::Relaxed);
    let send = |report| {
        msgs.send(Msg::Scan {
            scan: task.scan,
            report,
        })
        .is_ok()
    };
    if cancelled() {
        return true;
    }
    if !send(ScanReport::Started) {
        return false;
    }
    let Ok(root) = fs::read_dir(&task.path) else {
        return send(ScanReport::Unreadable);
    };

    let mut unread = Vec::new();
    let mut batch = Vec::new();
    let mut sent = Instant::now();
    let mut pending = vec![(task.path.clone(), root)];
    while let Some((dir, entries)) = pending.pop() {
        for entry in entries {
            if cancelled() {
                return true;
            }
            let Ok(entry) = entry else {
                // If we go on, the error may repeat forever (removed disk).
                unread.push(dir.clone());
                break;
            };
            // macOS metadata files. Other dot names may be music
            // (e.g. "...And Justice for All").
            if entry.file_name().as_encoded_bytes().starts_with(b"._") {
                continue;
            }
            let path = entry.path();
            let Ok(kind) = entry.file_type() else {
                unread.push(path);
                continue;
            };
            if kind.is_dir() {
                match fs::read_dir(&path) {
                    Ok(entries) => pending.push((path, entries)),
                    Err(_) => unread.push(path),
                }
                continue;
            }
            // Folder symlinks are not followed: they can form a loop.
            if !is_audio(&path) || (kind.is_symlink() && !path.is_file()) {
                continue;
            }
            let Ok(file) = File::open(&path) else {
                unread.push(path);
                continue;
            };
            // If a library panics on a corrupt file, the scanner thread must not die.
            let track = catch_unwind(AssertUnwindSafe(|| read_tags(&path, file)));
            if let Ok(Some(track)) = track {
                batch.push(track);
            }
            if batch.len() >= BATCH || (!batch.is_empty() && sent.elapsed() >= BATCH_TIME) {
                if !send(ScanReport::Found(std::mem::take(&mut batch))) {
                    return false;
                }
                sent = Instant::now();
            }
        }
    }

    // If the disk was removed during the scan, do not delete what was not found.
    if fs::read_dir(&task.path).is_err() {
        return send(ScanReport::Unreadable);
    }
    if !batch.is_empty() && !send(ScanReport::Found(batch)) {
        return false;
    }
    send(ScanReport::Done { unread })
}

pub(crate) fn is_audio(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| EXTENSIONS.iter().any(|known| e.eq_ignore_ascii_case(known)))
}

/// `None` = the file cannot be read as audio.
pub(super) fn probe(
    path: &Path,
    file: BufReader<File>,
    options: ParseOptions,
) -> Option<TaggedFile> {
    let mut probe = Probe::new(file).options(options);
    // If not recognized from the content, the extension stays.
    if let Some(file_type) = FileType::from_path(path) {
        probe = probe.set_file_type(file_type);
    }
    probe.guess_file_type().ok()?.read().ok()
}

/// `None` = the file cannot be read as audio. A file without tags is still a track.
pub(crate) fn read_tags(path: &Path, file: File) -> Option<ScannedTrack> {
    let options = ParseOptions::new().read_cover_art(false);
    let tagged = probe(path, BufReader::new(file), options)?;

    let duration = tagged.properties().duration();
    let mut track = ScannedTrack {
        path: path.to_path_buf(),
        duration: (!duration.is_zero()).then_some(duration),
        ..ScannedTrack::default()
    };
    if let Some(tag) = tagged.primary_tag().or_else(|| tagged.first_tag()) {
        track.title = text(tag.title().as_deref());
        track.artist = text(tag.artist().as_deref());
        track.album_artist = text(tag.get_string(ItemKey::AlbumArtist));
        track.album = text(tag.album().as_deref());
        track.genre = text(tag.genre().as_deref());
        track.year = [ItemKey::RecordingDate, ItemKey::Year]
            .into_iter()
            .find_map(|key| year(tag.get_string(key)?));
        track.disc = tag.disk();
        track.number = tag.track();
    }
    Some(track)
}

/// Tags of opened files. Unreadable ones are returned too: the decoder reports the error.
pub(crate) fn read_opened(paths: Vec<PathBuf>) -> Vec<ScannedTrack> {
    paths
        .into_iter()
        .filter_map(|path| std::path::absolute(path).ok())
        .filter(|path| is_audio(path) && !path.is_dir())
        .map(|path| {
            File::open(&path)
                .ok()
                .and_then(|file| {
                    catch_unwind(AssertUnwindSafe(|| read_tags(&path, file)))
                        .ok()
                        .flatten()
                })
                .unwrap_or_else(|| ScannedTrack {
                    path,
                    ..ScannedTrack::default()
                })
        })
        .collect()
}

/// The year in a date tag: `1999`, `1999-05-03`, `1999/05/03`, `03.05.1999`,
/// `19990503`. lofty's `date()` only reads the ISO form.
fn year(date: &str) -> Option<u32> {
    let part = date
        .split(|c: char| !c.is_ascii_digit())
        .find(|part| matches!(part.len(), 4 | 8))?;
    // An empty date such as `0000` is not a year.
    part[..4].parse().ok().filter(|&year| year > 0)
}

/// An empty tag is the same as a missing one.
fn text(value: Option<&str>) -> Option<String> {
    let value = value?.trim();
    (!value.is_empty()).then(|| value.to_owned())
}
