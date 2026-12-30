//! ReplayGain (ARCHITECTURE.md §5): reading it from tags and measuring the loudness
//! of files without tags (EBU R128, `musiq-loudness` thread). Nothing is written to
//! the music files.

use std::collections::HashMap;
use std::fs::File;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::time::{Duration, Instant, SystemTime};

use ebur128::{Channel, EbuR128, Mode};
use serde::{Deserialize, Serialize};
use symphonia::core::codecs::audio::AudioDecoderOptions;
use symphonia::core::errors::Error;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, FormatReader, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::{MetadataOptions, StandardTag, Tag};

use crate::api::ReplayGain;
use crate::audio::CODECS;
use crate::controller::Msg;

/// ReplayGain 2.0 target level.
const TARGET_LUFS: f64 = -18.0;
/// Target level of Opus `R128_*` tags.
const R128_LUFS: f64 = -23.0;
/// No combined gain is computed for an "album" larger than this (e.g. thousands of
/// "Unknown Album"): each track's state would stay in memory until the album is done.
const MAX_ALBUM: usize = 100;
/// Minimum interval between sending results to the controller.
const BATCH: Duration = Duration::from_secs(1);

/// ReplayGain values of one file: (dB, peak).
#[derive(Debug, Default, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub(crate) struct Gains {
    pub(crate) track: (Option<f32>, Option<f32>),
    pub(crate) album: (Option<f32>, Option<f32>),
}

impl Gains {
    /// The tags hold no gain at all: the measured value is used.
    pub(crate) fn is_empty(&self) -> bool {
        self.track.0.is_none() && self.album.0.is_none()
    }

    pub(crate) fn read(format: &mut dyn FormatReader, track: u32) -> Self {
        let mut gains = Self::default();
        let mut metadata = format.metadata();
        loop {
            if let Some(revision) = metadata.current() {
                let per_track = revision
                    .per_track
                    .iter()
                    .filter(|t| t.track_id == u64::from(track))
                    .flat_map(|t| &t.metadata.tags);
                for tag in revision.media.tags.iter().chain(per_track) {
                    gains.add(tag);
                }
            }
            if metadata.pop().is_none() {
                return gains;
            }
        }
    }

    fn add(&mut self, tag: &Tag) {
        // The raw name is checked too, for formats whose standard key is not recognized.
        let key = match &tag.std {
            Some(StandardTag::ReplayGainTrackGain(_)) => "track_gain",
            Some(StandardTag::ReplayGainTrackPeak(_)) => "track_peak",
            Some(StandardTag::ReplayGainAlbumGain(_)) => "album_gain",
            Some(StandardTag::ReplayGainAlbumPeak(_)) => "album_peak",
            _ => {
                let raw = tag.raw.key.to_ascii_lowercase();
                let name = raw.rsplit(':').next().unwrap_or_default();
                match name.strip_prefix("replaygain_") {
                    Some("track_gain") => "track_gain",
                    Some("track_peak") => "track_peak",
                    Some("album_gain") => "album_gain",
                    Some("album_peak") => "album_peak",
                    _ => return self.add_r128(name, &tag.raw.value.to_string()),
                }
            }
        };
        // "-6.50 dB" and "0.988".
        let value = tag.raw.value.to_string();
        let number = value
            .trim()
            .trim_end_matches(['d', 'D', 'b', 'B'])
            .trim_end()
            .parse::<f32>()
            .ok()
            .filter(|n| n.is_finite());
        let Some(number) = number else {
            return;
        };
        let slot = match key {
            "track_gain" => &mut self.track.0,
            "track_peak" => &mut self.track.1,
            "album_gain" => &mut self.album.0,
            _ => &mut self.album.1,
        };
        *slot = Some(number);
    }

    /// Opus tags (RFC 7845 §5.2.1): 1/256 dB, relative to -23 LUFS.
    /// `REPLAYGAIN_*` takes precedence if present.
    fn add_r128(&mut self, name: &str, value: &str) {
        let slot = match name {
            "r128_track_gain" => &mut self.track.0,
            "r128_album_gain" => &mut self.album.0,
            _ => return,
        };
        if let Ok(value) = value.trim().parse::<i16>() {
            let level = TARGET_LUFS - R128_LUFS;
            slot.get_or_insert(f32::from(value) / 256.0 + level as f32);
        }
    }

    /// The factor to multiply samples by. The peak does not exceed 1.0; if the peak is
    /// unknown, the audio is not amplified.
    pub(crate) fn factor(&self, mode: ReplayGain) -> f32 {
        let (first, second) = match mode {
            ReplayGain::Off => return 1.0,
            ReplayGain::Track => (self.track, self.album),
            ReplayGain::Album => (self.album, self.track),
        };
        let (gain, peak) = if first.0.is_some() { first } else { second };
        let Some(gain) = gain else {
            return 1.0;
        };
        let peak = peak.filter(|p| *p > 0.0).unwrap_or(1.0);
        10f32.powf(gain.clamp(-60.0, 30.0) / 20.0).min(1.0 / peak)
    }
}

/// The cached result of one file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Measured {
    len: u64,
    modified: Option<SystemTime>,
    /// Stamp of all files of the album; 0 = album not complete yet.
    album: u64,
    /// Empty = it has a tag, is silent or unreadable: not measured until the file changes.
    pub(crate) gains: Gains,
}

#[cfg(test)]
impl Measured {
    pub(crate) fn with(gains: Gains) -> Self {
        Self {
            len: 0,
            modified: None,
            album: 0,
            gains,
        }
    }
}

pub(crate) struct Job {
    /// Each group is one album, measured in order.
    pub(crate) groups: Vec<Vec<PathBuf>>,
    pub(crate) known: HashMap<PathBuf, Measured>,
    pub(crate) cancel: Arc<AtomicBool>,
    pub(crate) generation: u64,
}

/// Progress and new results.
#[derive(Debug)]
pub(crate) struct Report {
    pub(crate) generation: u64,
    pub(crate) entries: Vec<(PathBuf, Measured)>,
    pub(crate) done: usize,
    pub(crate) total: usize,
}

/// The thread's loop: ends when the task channel closes.
pub(crate) fn run(jobs: Receiver<Job>, msgs: Sender<Msg>) {
    while let Ok(job) = jobs.recv() {
        work(job, &msgs);
    }
}

fn work(mut job: Job, msgs: &Sender<Msg>) {
    let total = job.groups.iter().map(Vec::len).sum();
    let mut done = 0;
    let mut entries = Vec::new();
    let mut sent: Option<Instant> = None;
    let send = |entries: &mut Vec<_>, done| {
        let report = Report {
            generation: job.generation,
            entries: std::mem::take(entries),
            done,
            total,
        };
        // The channel only closes on shutdown.
        let _ = msgs.send(Msg::Loudness(report));
    };
    for group in std::mem::take(&mut job.groups) {
        if job.cancel.load(Ordering::Relaxed) {
            return;
        }
        // Unreachable file (removed disk): the old results are left alone.
        let Some(stamps) = group.iter().map(|p| stamp(p)).collect::<Option<Vec<_>>>() else {
            done += group.len();
            continue;
        };
        let mut hasher = DefaultHasher::new();
        for (path, stamp) in group.iter().zip(&stamps) {
            (path, stamp).hash(&mut hasher);
        }
        let album = hasher.finish().max(1);
        let fresh = group.iter().zip(&stamps).all(|(path, &(len, modified))| {
            job.known
                .get(path)
                .is_some_and(|m| (m.len, m.modified, m.album) == (len, modified, album))
        });
        if fresh {
            done += group.len();
            continue;
        }
        let tagged = group
            .iter()
            .all(|path| guarded(|| open(path).map(|o| !o.gains.is_empty())).unwrap_or(false));
        let mut results = Vec::new();
        for (path, &(len, modified)) in group.iter().zip(&stamps) {
            let state = match tagged {
                true => None,
                false => guarded(|| measure(path, &job.cancel)),
            };
            if job.cancel.load(Ordering::Relaxed) {
                return;
            }
            let gains = Gains {
                track: state
                    .as_ref()
                    .map_or((None, None), |s| gain(s.loudness_global().ok(), peak(s))),
                album: (None, None),
            };
            let measured = Measured {
                len,
                modified,
                album: 0,
                gains,
            };
            // The track level does not wait for the end of the album.
            entries.push((path.clone(), measured.clone()));
            let state = state.filter(|_| group.len() <= MAX_ALBUM);
            results.push((path.clone(), measured, state));
            done += 1;
            if sent.is_none_or(|at| at.elapsed() >= BATCH) {
                send(&mut entries, done);
                sent = Some(Instant::now());
            }
        }
        let states = || results.iter().filter_map(|(.., state)| state.as_ref());
        let loudness = EbuR128::loudness_global_multiple(states()).ok();
        let loudest = states().map(peak).fold(0.0, f32::max);
        let shared = match states().next() {
            Some(_) => gain(loudness, loudest),
            None => (None, None),
        };
        for (path, mut measured, state) in results {
            measured.album = album;
            if state.is_some() && group.len() <= MAX_ALBUM {
                measured.gains.album = shared;
            }
            entries.push((path, measured));
        }
    }
    send(&mut entries, total);
}

/// The loudness of silence is infinite: there is no gain.
fn gain(loudness: Option<f64>, peak: f32) -> (Option<f32>, Option<f32>) {
    match loudness.filter(|l| l.is_finite()) {
        Some(loudness) => (Some((TARGET_LUFS - loudness) as f32), Some(peak)),
        None => (None, None),
    }
}

fn peak(state: &EbuR128) -> f32 {
    (0..state.channels())
        .filter_map(|channel| state.sample_peak(channel).ok())
        .fold(0.0, f64::max) as f32
}

/// (size, mtime); `None` = the file is unreachable.
fn stamp(path: &Path) -> Option<(u64, Option<SystemTime>)> {
    let metadata = path.metadata().ok()?;
    Some((metadata.len(), metadata.modified().ok()))
}

/// A panic on a corrupt file must not kill the thread.
fn guarded<T>(work: impl FnOnce() -> Option<T>) -> Option<T> {
    catch_unwind(AssertUnwindSafe(work)).ok().flatten()
}

struct Opened {
    format: Box<dyn FormatReader>,
    track: u32,
    gains: Gains,
}

fn open(path: &Path) -> Option<Opened> {
    let source = MediaSourceStream::new(Box::new(File::open(path).ok()?), Default::default());
    let mut hint = Hint::new();
    if let Some(extension) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(extension);
    }
    let mut format = symphonia::default::get_probe()
        .probe(
            &hint,
            source,
            FormatOptions::default(),
            MetadataOptions::default(),
        )
        .ok()?;
    let track = format.default_track(TrackType::Audio)?.id;
    let gains = Gains::read(format.as_mut(), track);
    Some(Opened {
        format,
        track,
        gains,
    })
}

/// Decodes the whole file. `None` = cannot be opened, is empty or the job was cancelled.
pub(crate) fn measure(path: &Path, cancel: &AtomicBool) -> Option<EbuR128> {
    let Opened {
        mut format, track, ..
    } = open(path)?;
    let params = format
        .default_track(TrackType::Audio)?
        .codec_params
        .as_ref()?
        .audio()?;
    let mut decoder = CODECS
        .make_audio_decoder(params, &AudioDecoderOptions::default())
        .ok()?;
    let mut state: Option<EbuR128> = None;
    let mut samples = Vec::<f32>::new();
    while let Some(packet) = format.next_packet().ok()? {
        if cancel.load(Ordering::Relaxed) {
            return None;
        }
        if packet.track_id != track {
            continue;
        }
        let buffer = match decoder.decode(&packet) {
            Ok(buffer) => buffer,
            Err(Error::DecodeError(_)) => continue,
            Err(_) => return None,
        };
        let channels = buffer.spec().channels().count() as u32;
        if channels == 0 || buffer.samples_interleaved() == 0 {
            continue;
        }
        if state.is_none() {
            // Histogram: memory does not depend on the length of the file.
            let mode = Mode::I | Mode::SAMPLE_PEAK | Mode::HISTOGRAM;
            let mut new = EbuR128::new(channels, buffer.spec().rate(), mode).ok()?;
            // Mono plays from both speakers.
            if channels == 1 {
                new.set_channel(0, Channel::DualMono).ok()?;
            }
            state = Some(new);
        }
        buffer.copy_to_vec_interleaved(&mut samples);
        state.as_mut()?.add_frames_f32(&samples).ok()?;
    }
    state
}

#[cfg(test)]
mod tests;
