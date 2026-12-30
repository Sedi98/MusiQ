//! Shared part of both prototypes: arguments, starting the core, logging.
//!
//! `bench-x [file] [--full] [--size 1280x800] [--maximized] [--toggle-at 3,8] [--log <file>]`
//! `--full`: gradient background, glass panels, 16 rows and a 30 fps equalizer.

use std::io::Write;
use std::path::PathBuf;
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use musiq_core::api::{Command, Event, Library, Track, TrackId};
use musiq_core::{Core, Notify};

/// Equalizer frame interval (30 fps).
pub const FRAME: Duration = Duration::from_millis(33);
pub const POSITION_REFRESH: Duration = Duration::from_millis(250);
pub const ROWS: usize = 16;

#[derive(Clone, Default)]
pub struct Args {
    pub file: Option<PathBuf>,
    pub full: bool,
    pub maximized: bool,
    pub size: (u32, u32),
    pub toggle_at: Vec<u64>,
    pub log: Option<PathBuf>,
}

pub fn args() -> Args {
    let mut args = Args {
        size: (560, 160),
        ..Args::default()
    };
    let mut rest = std::env::args().skip(1);
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--full" => args.full = true,
            "--maximized" => args.maximized = true,
            "--size" => {
                let value = rest.next().expect("--size 1280x800");
                let (w, h) = value.split_once('x').expect("--size 1280x800");
                args.size = (w.parse().unwrap(), h.parse().unwrap());
            }
            "--toggle-at" => {
                let value = rest.next().expect("--toggle-at 3,8");
                args.toggle_at = value.split(',').map(|s| s.parse().unwrap()).collect();
            }
            "--log" => args.log = rest.next().map(PathBuf::from),
            _ => args.file = Some(arg.into()),
        }
    }
    args
}

/// Log: every line starts with the milliseconds elapsed since process start.
#[derive(Clone)]
pub struct Log {
    start: Instant,
    file: Option<Arc<Mutex<std::fs::File>>>,
}

impl Log {
    pub fn new(path: Option<&PathBuf>) -> Self {
        Self {
            start: Instant::now(),
            file: path.map(|p| Arc::new(Mutex::new(std::fs::File::create(p).unwrap()))),
        }
    }

    pub fn line(&self, text: impl std::fmt::Display) {
        if let Some(file) = &self.file {
            let ms = self.start.elapsed().as_millis();
            let _ = writeln!(file.lock().unwrap(), "{ms} {text}");
        }
    }

    pub fn elapsed(&self) -> Duration {
        self.start.elapsed()
    }
}

/// The file is queued 1000 times (so playback does not stop even with a short file), volume 0.
/// The `--toggle-at` seconds stand in for a media key: `Toggle` from a separate thread.
pub fn start(args: &Args, log: &Log, notify: Notify) -> Option<(Arc<Core>, Receiver<Event>)> {
    let path = args.file.as_ref()?;
    let (core, events) = musiq_core::start(notify);
    let core = Arc::new(core);
    let ids: Vec<TrackId> = (0..1000).map(TrackId).collect();
    core.set_library(Arc::new(Library::new(
        ids.iter()
            .map(|&id| Track {
                id,
                path: path.clone(),
                title: None,
                artist: None,
                album_artist: None,
                album: None,
                disc: None,
                number: None,
                duration: None,
                added: SystemTime::now(),
            })
            .collect(),
    )));
    core.send(Command::SetVolume(0.0));
    log.line("send PlayFrom");
    core.send(Command::PlayFrom {
        tracks: ids.into(),
        index: 0,
    });
    let (at, remote, log) = (args.toggle_at.clone(), core.clone(), log.clone());
    thread::spawn(move || {
        for seconds in at {
            thread::sleep(Duration::from_secs(seconds).saturating_sub(log.elapsed()));
            log.line("send Toggle");
            remote.send(Command::Toggle);
        }
    });
    Some((core, events))
}

/// Height of an equalizer bar (0.25..1), with the speeds from the mockup.
pub fn bar(index: usize, seconds: f32) -> f32 {
    let (period, delay) = [(0.9, 0.0), (0.6, 0.4), (0.75, 0.2)][index];
    let phase = (seconds + delay) / period * std::f32::consts::PI;
    0.25 + 0.75 * (0.5 - 0.5 * phase.cos())
}

pub fn clock(seconds: f32) -> String {
    let seconds = seconds as u64;
    format!("{}:{:02}", seconds / 60, seconds % 60)
}
