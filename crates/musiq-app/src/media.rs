//! OS media keys and "now playing" (souvlaki: Windows SMTC, macOS Now
//! Playing, Linux MPRIS).
//!
//! While minimized cpui does not call `ui()`, so core events reach the UI through
//! a separate thread: it updates the OS, forwards the event and wakes the UI.
//! Media keys send commands straight to `Core` from their own callback thread.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use musiq_core::api::{
    Command, Event, Library, PlaybackState, PlayerSnapshot, PositionClock, TrackId,
};
use musiq_core::{Core, Remote};
use souvlaki::{
    MediaControlEvent, MediaControls, MediaMetadata, MediaPlayback, MediaPosition, PlatformConfig,
    SeekDirection,
};

use crate::state::{artist, title};

/// Step for a forward/back key with a known direction but no amount.
const STEP: Duration = Duration::from_secs(10);

/// Where the callback learns the position from.
type Clock = Arc<Mutex<Option<Arc<PositionClock>>>>;

/// Starts the forwarding thread and returns the event channel the UI reads.
///
/// `window` is the window's HWND on Windows. If media keys cannot be opened (for
/// example there is no D-Bus), events are still forwarded.
pub fn start(
    core: &Core,
    events: Receiver<Event>,
    window: Option<isize>,
    placeholder: Option<PathBuf>,
    wake: impl Fn() + Send + 'static,
) -> Receiver<Event> {
    let (out, inbox) = channel();
    let clock = Clock::default();
    let remote = core.remote();
    let controls = controls(window, remote.clone(), clock.clone());
    let run = move || {
        let mut controls = controls;
        let mut playing = NowPlaying::new(placeholder);
        for event in events.iter() {
            let mut pending = Some(event);
            // Pending events are forwarded together: the UI wakes once.
            while let Some(event) = pending.take().or_else(|| events.try_recv().ok()) {
                if let Event::Player(snapshot) = &event {
                    *clock.lock().unwrap_or_else(|e| e.into_inner()) =
                        Some(snapshot.position.clone());
                }
                if let Some(controls) = &mut controls {
                    playing.apply(&event, &remote, controls);
                }
                if out.send(event).is_err() {
                    return;
                }
            }
            wake();
        }
    };
    std::thread::Builder::new()
        .name("musiq-media".into())
        .spawn(run)
        .expect("failed to spawn thread");
    inbox
}

fn controls(window: Option<isize>, remote: Remote, clock: Clock) -> Option<MediaControls> {
    // Impossible on Windows without a window.
    if cfg!(windows) && window.is_none() {
        return None;
    }
    let config = PlatformConfig {
        display_name: "MusiQ",
        dbus_name: "musiq",
        hwnd: window.map(|handle| handle as *mut std::ffi::c_void),
    };
    let attached = MediaControls::new(config).and_then(|mut controls| {
        controls.attach(move |event| {
            let position = clock
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .as_ref()
                .map_or(Duration::ZERO, |clock| clock.get());
            if let Some(command) = command(event, position) {
                remote.send(command);
            }
        })?;
        Ok(controls)
    });
    attached
        .inspect_err(|error| eprintln!("could not open media controls: {error:?}"))
        .ok()
}

/// Command for an OS event. `position` = current playback position.
fn command(event: MediaControlEvent, position: Duration) -> Option<Command> {
    let step = |direction, by: Duration| match direction {
        SeekDirection::Forward => Command::Seek(position.saturating_add(by)),
        SeekDirection::Backward => Command::Seek(position.saturating_sub(by)),
    };
    Some(match event {
        MediaControlEvent::Play => Command::Play,
        MediaControlEvent::Pause => Command::Pause,
        MediaControlEvent::Toggle => Command::Toggle,
        MediaControlEvent::Next => Command::Next,
        MediaControlEvent::Previous => Command::Prev,
        MediaControlEvent::Stop => Command::Stop,
        MediaControlEvent::Seek(direction) => step(direction, STEP),
        MediaControlEvent::SeekBy(direction, by) => step(direction, by),
        MediaControlEvent::SetPosition(MediaPosition(to)) => Command::Seek(to),
        MediaControlEvent::SetVolume(volume) => Command::SetVolume(volume as f32),
        _ => return None,
    })
}

/// The track shown to the OS.
#[derive(Debug, Clone, PartialEq)]
struct Info {
    track: TrackId,
    title: String,
    artist: String,
    album: String,
    duration: Duration,
    cover: Option<String>,
}

struct NowPlaying {
    library: Arc<Library>,
    snapshot: Option<PlayerSnapshot>,
    /// Last cover reply.
    cover: Option<(TrackId, Option<Arc<Path>>)>,
    /// For a track without a cover: Windows does not clear the old image itself.
    placeholder: Option<PathBuf>,
    shown: Option<Info>,
    asked: Option<TrackId>,
}

impl NowPlaying {
    fn new(placeholder: Option<PathBuf>) -> Self {
        Self {
            library: Arc::default(),
            snapshot: None,
            cover: None,
            placeholder,
            shown: None,
            asked: None,
        }
    }

    fn apply(&mut self, event: &Event, remote: &Remote, controls: &mut MediaControls) {
        let player = matches!(event, Event::Player(_));
        if let Some(track) = self.take(event) {
            remote.send(Command::LoadCover(track));
        }
        if !matches!(
            event,
            Event::Player(_) | Event::Library(_) | Event::Cover { .. }
        ) {
            return;
        }
        let info = self.info();
        if info != self.shown {
            if let Some(info) = &info {
                let metadata = MediaMetadata {
                    title: Some(&info.title),
                    artist: Some(&info.artist),
                    album: Some(&info.album),
                    cover_url: info.cover.as_deref(),
                    duration: Some(info.duration),
                };
                if let Err(error) = controls.set_metadata(metadata) {
                    eprintln!("could not set media metadata: {error:?}");
                }
            }
            self.shown = info;
        }
        if player && let Err(error) = controls.set_playback(self.playback()) {
            eprintln!("could not set media playback state: {error:?}");
        }
    }

    /// Records the event; returns the track whose cover must be requested.
    fn take(&mut self, event: &Event) -> Option<TrackId> {
        match event {
            Event::Player(snapshot) => {
                self.snapshot = Some(snapshot.clone());
                if snapshot.track != self.asked {
                    self.asked = snapshot.track;
                    return snapshot.track;
                }
            }
            Event::Library(library) => self.library = library.clone(),
            Event::Cover { track, path } if Some(*track) == self.asked => {
                self.cover = Some((*track, path.clone()));
            }
            _ => {}
        }
        None
    }

    fn info(&self) -> Option<Info> {
        let snapshot = self.snapshot.as_ref()?;
        let track = self.library.track(snapshot.track?)?;
        let cover = match &self.cover {
            Some((id, path)) if *id == track.id => path.as_deref().or(self.placeholder.as_deref()),
            // The cover is not changed until the reply arrives.
            _ => None,
        };
        Some(Info {
            track: track.id,
            title: title(track).into_owned(),
            artist: artist(track).to_owned(),
            album: track.album.clone().unwrap_or_default(),
            duration: snapshot.duration,
            cover: cover.map(url),
        })
    }

    fn playback(&self) -> MediaPlayback {
        let Some(snapshot) = &self.snapshot else {
            return MediaPlayback::Stopped;
        };
        let progress = Some(MediaPosition(snapshot.position.get()));
        match snapshot.state {
            _ if snapshot.track.is_none() => MediaPlayback::Stopped,
            PlaybackState::Stopped => MediaPlayback::Stopped,
            PlaybackState::Paused => MediaPlayback::Paused { progress },
            PlaybackState::Loading | PlaybackState::Playing => MediaPlayback::Playing { progress },
        }
    }
}

/// On Windows souvlaki opens whatever follows `file://` as a plain path.
#[cfg(windows)]
fn url(path: &Path) -> String {
    format!("file://{}", path.display())
}

/// MPRIS and macOS want a URL.
#[cfg(not(windows))]
fn url(path: &Path) -> String {
    use std::fmt::Write;
    use std::os::unix::ffi::OsStrExt;
    let mut url = String::from("file://");
    for &byte in path.as_os_str().as_bytes() {
        match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'/' | b'-' | b'_' | b'.' | b'~' => {
                url.push(byte as char);
            }
            _ => {
                let _ = write!(url, "%{byte:02X}");
            }
        }
    }
    url
}

#[cfg(test)]
mod tests {
    use std::time::SystemTime;

    use musiq_core::api::{Repeat, Track};

    use super::*;

    #[test]
    fn events_map_to_commands() {
        let at = Duration::from_secs(30);
        let seek = |event| match command(event, at) {
            Some(Command::Seek(to)) => to.as_secs(),
            other => panic!("{other:?}"),
        };
        assert_eq!(seek(MediaControlEvent::Seek(SeekDirection::Forward)), 40);
        let back = MediaControlEvent::SeekBy(SeekDirection::Backward, Duration::from_secs(60));
        assert_eq!(seek(back), 0);
        assert!(matches!(
            command(MediaControlEvent::Play, at),
            Some(Command::Play)
        ));
        assert!(matches!(
            command(MediaControlEvent::Pause, at),
            Some(Command::Pause)
        ));
        assert!(command(MediaControlEvent::Raise, at).is_none());
    }

    #[test]
    fn the_track_its_cover_and_state_follow_the_events() {
        let track = |id| Track {
            id: TrackId(id),
            path: format!("m/{id}.mp3").into(),
            title: None,
            artist: Some("Zaur".into()),
            album_artist: None,
            album: None,
            genre: None,
            year: None,
            disc: None,
            number: None,
            duration: None,
            added: SystemTime::UNIX_EPOCH,
        };
        let player = |id, state| {
            Event::Player(PlayerSnapshot {
                state,
                track: Some(TrackId(id)),
                duration: Duration::from_secs(9),
                volume: 1.0,
                repeat: Repeat::Off,
                shuffle: false,
                sleep: musiq_core::api::Sleep::Off,
                position: Arc::default(),
            })
        };
        let mut now = NowPlaying::new(Some("placeholder.png".into()));
        now.take(&Event::Library(Arc::new(Library::new(vec![
            track(1),
            track(2),
        ]))));
        assert_eq!(now.info(), None);
        assert_eq!(
            now.take(&player(1, PlaybackState::Loading)),
            Some(TrackId(1))
        );
        assert!(matches!(now.playback(), MediaPlayback::Playing { .. }));
        assert_eq!(now.take(&player(1, PlaybackState::Paused)), None, "once");
        assert!(matches!(now.playback(), MediaPlayback::Paused { .. }));
        let info = now.info().unwrap();
        assert_eq!((info.title.as_str(), info.cover), ("1", None));

        now.take(&Event::Cover {
            track: TrackId(1),
            path: Some(Path::new("a.jpg").into()),
        });
        assert!(now.info().unwrap().cover.unwrap().ends_with("a.jpg"));
        now.take(&player(2, PlaybackState::Playing));
        assert_eq!(
            now.info().unwrap().cover,
            None,
            "the old cover does not linger"
        );
        now.take(&Event::Cover {
            track: TrackId(2),
            path: None,
        });
        assert!(
            now.info()
                .unwrap()
                .cover
                .unwrap()
                .ends_with("placeholder.png")
        );
    }
}
