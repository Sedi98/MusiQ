use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::time::SystemTime;

use super::*;
use crate::api::Track;
use crate::library::scan::ScannedTrack;

use PlaybackState::{Loading, Paused, Playing, Stopped};

const STATES: [PlaybackState; 4] = [Stopped, Loading, Playing, Paused];

#[derive(Default)]
struct Device {
    broken: bool,
    stream: u64,
    paused: bool,
    volume: f32,
    fade: Duration,
    replay_gain: ReplayGain,
    drained: bool,
    closed: bool,
    selected: Option<String>,
    equalizer: Option<[i8; 10]>,
    opens: usize,
}

struct FakeOutput(Rc<RefCell<Device>>);

impl Output for FakeOutput {
    fn open(&mut self, stream: u64, _: &Arc<PositionClock>) -> bool {
        let mut device = self.0.borrow_mut();
        device.stream = stream;
        device.closed = false;
        device.opens += 1;
        // The device named "none" is not connected.
        !device.broken && device.selected.as_deref() != Some("none")
    }
    fn close(&mut self) {
        self.0.borrow_mut().closed = true;
    }
    fn set_paused(&mut self, paused: bool) {
        self.0.borrow_mut().paused = paused;
    }
    fn set_volume(&mut self, volume: f32) {
        self.0.borrow_mut().volume = volume;
    }
    fn set_replay_gain(&mut self, mode: ReplayGain) {
        self.0.borrow_mut().replay_gain = mode;
    }
    fn set_fade(&mut self, fade: Duration) {
        self.0.borrow_mut().fade = fade;
    }
    fn set_equalizer(&mut self, gains: Option<[i8; 10]>) {
        self.0.borrow_mut().equalizer = gains;
    }
    fn set_device(&mut self, id: Option<String>) {
        self.0.borrow_mut().selected = id;
    }
    fn is_drained(&self) -> bool {
        self.0.borrow().drained
    }
}

/// A controller with a fake decoder (the task channel) and fake output.
struct Rig {
    c: Controller<FakeOutput>,
    device: Rc<RefCell<Device>>,
    tasks: Receiver<DecoderTask>,
    events: Receiver<Event>,
    scans: Receiver<ScanTask>,
    notified: Arc<AtomicUsize>,
}

fn library(ids: &[u32]) -> Arc<Library> {
    let tracks = ids
        .iter()
        .map(|&id| Track {
            id: TrackId(id),
            path: path(id),
            title: None,
            artist: None,
            album_artist: None,
            album: None,
            genre: None,
            year: None,
            disc: None,
            number: None,
            duration: Some(secs(100)),
            added: SystemTime::UNIX_EPOCH,
        })
        .collect();
    Arc::new(Library::new(tracks))
}

fn path(id: u32) -> PathBuf {
    format!("{id}.mp3").into()
}

fn secs(secs: u64) -> Duration {
    Duration::from_secs(secs)
}

impl Rig {
    fn new() -> Self {
        let device = Rc::new(RefCell::new(Device::default()));
        let (task_tx, tasks) = channel();
        let (event_tx, events) = channel();
        let (scan_tx, scans) = channel();
        let notified = Arc::new(AtomicUsize::new(0));
        let count = notified.clone();
        let mut c = Controller::new(
            FakeOutput(device.clone()),
            task_tx,
            scan_tx,
            event_tx,
            Arc::new(move || {
                count.fetch_add(1, Ordering::Relaxed);
            }),
        );
        c.handle(Msg::Library(library(&[0, 1, 2])));
        let rig = Self {
            c,
            device,
            tasks,
            scans,
            events,
            notified,
        };
        rig.drain();
        rig
    }

    /// Any state with a three-track queue.
    fn in_state(state: PlaybackState) -> Self {
        let mut rig = Self::new();
        rig.play(0);
        match state {
            Loading => {}
            Playing => rig.ready(),
            Paused => {
                rig.ready();
                rig.send(Command::Toggle);
            }
            Stopped => rig.send(Command::Stop),
        }
        assert_eq!(rig.state(), state);
        rig.drain();
        rig
    }

    fn playing(index: usize) -> Self {
        let mut rig = Self::new();
        rig.play(index);
        rig.ready();
        rig.drain();
        rig
    }

    fn send(&mut self, command: Command) {
        self.c.handle(Msg::Command(command));
    }

    fn play(&mut self, index: usize) {
        let tracks = [TrackId(0), TrackId(1), TrackId(2)].into();
        self.send(Command::PlayFrom { tracks, index });
    }

    fn ready(&mut self) {
        let job = self.c.job;
        self.c.handle(Msg::Ready {
            job,
            duration: None,
        });
    }

    fn finished(&mut self) {
        let job = self.c.job;
        self.c.handle(Msg::Finished { job });
    }

    fn fail(&mut self) {
        let job = self.c.job;
        self.c.handle(Msg::Failed { job });
    }

    fn device_error(&mut self) {
        let stream = self.device.borrow().stream;
        self.c.handle(Msg::DeviceError { stream });
    }

    /// The decoder finishes, the ring drains.
    fn end_track(&mut self) {
        self.finished();
        self.device.borrow_mut().drained = true;
        self.c.tick();
        self.device.borrow_mut().drained = false;
    }

    fn state(&self) -> PlaybackState {
        self.c.state
    }

    fn current(&self) -> Option<u32> {
        self.c.queue.current().map(|id| id.0)
    }

    fn position(&self) -> Duration {
        self.c.clock.get()
    }

    fn drain(&self) {
        self.tasks.try_iter().for_each(drop);
        self.events.try_iter().for_each(drop);
    }

    fn last_task(&self) -> Option<DecoderTask> {
        self.tasks.try_iter().last()
    }

    fn errors(&self) -> Vec<PlayerError> {
        self.events
            .try_iter()
            .filter_map(|event| match event {
                Event::Error(error) => Some(error),
                _ => None,
            })
            .collect()
    }

    /// The last decoder task plays this track from `position` with the current `job`.
    fn assert_playing_task(&self, id: u32, position: Duration) {
        assert_eq!(
            self.last_task(),
            Some(DecoderTask::Play {
                job: self.c.job,
                path: path(id),
                position,
                measured: Gains::default(),
            })
        );
    }
}

// The transition table of ARCHITECTURE.md §3, row by row.

#[test]
fn row01_play_from_loads_from_any_state() {
    for state in STATES {
        let mut rig = Rig::in_state(state);
        rig.play(1);
        assert_eq!(rig.state(), Loading, "{state:?}");
        rig.assert_playing_task(1, Duration::ZERO);
    }
}

#[test]
fn row02_toggle_when_stopped_loads_current() {
    let mut rig = Rig::in_state(Stopped);
    rig.send(Command::Toggle);
    assert_eq!(rig.state(), Loading);
    rig.assert_playing_task(0, Duration::ZERO);
}

#[test]
fn row02_toggle_with_empty_queue_does_nothing() {
    let mut rig = Rig::new();
    rig.send(Command::Toggle);
    assert_eq!(rig.state(), Stopped);
    assert_eq!(rig.last_task(), None);
    assert!(rig.events.try_recv().is_err());
}

#[test]
fn row03_loading_becomes_playing_when_ready() {
    let mut rig = Rig::in_state(Loading);
    assert!(rig.device.borrow().paused);
    rig.ready();
    assert_eq!(rig.state(), Playing);
    assert!(!rig.device.borrow().paused);
}

#[test]
fn row04_toggle_while_loading_pauses_and_stays_paused() {
    let mut rig = Rig::in_state(Loading);
    rig.send(Command::Toggle);
    assert_eq!(rig.state(), Paused);
    rig.ready();
    assert_eq!(rig.state(), Paused);
    assert!(rig.device.borrow().paused);
}

#[test]
fn row04_toggle_twice_before_ready_returns_to_loading() {
    let mut rig = Rig::in_state(Loading);
    rig.send(Command::Toggle);
    rig.send(Command::Toggle);
    assert_eq!(rig.state(), Loading);
}

#[test]
fn row05_toggle_switches_playing_and_paused() {
    let mut rig = Rig::in_state(Playing);
    rig.send(Command::Toggle);
    assert_eq!(rig.state(), Paused);
    assert!(rig.device.borrow().paused);
    rig.send(Command::Toggle);
    assert_eq!(rig.state(), Playing);
    assert!(!rig.device.borrow().paused);
    // Pause does not touch the decoder.
    assert_eq!(rig.last_task(), None);
}

#[test]
fn row06_next_and_prev_load_neighbor_from_any_state() {
    for state in STATES {
        let expected = if state == Paused { Paused } else { Loading };

        let mut rig = Rig::in_state(state);
        rig.send(Command::Next);
        assert_eq!((rig.state(), rig.current()), (expected, Some(1)));
        rig.assert_playing_task(1, Duration::ZERO);

        rig.send(Command::Prev);
        assert_eq!((rig.state(), rig.current()), (expected, Some(0)));
        rig.assert_playing_task(0, Duration::ZERO);
    }
}

#[test]
fn row06_next_while_paused_then_toggle_waits_for_ready() {
    let mut rig = Rig::in_state(Paused);
    rig.send(Command::Next);
    rig.send(Command::Toggle);
    assert_eq!(rig.state(), Loading);
    rig.ready();
    assert_eq!(rig.state(), Playing);
}

#[test]
fn row06_next_past_end_stops_and_empty_queue_ignores_it() {
    let mut rig = Rig::playing(2);
    rig.send(Command::Next);
    assert_eq!((rig.state(), rig.current()), (Stopped, Some(2)));
    assert_eq!(rig.last_task(), Some(DecoderTask::Stop));

    let mut rig = Rig::new();
    rig.send(Command::Next);
    rig.send(Command::Prev);
    assert_eq!(rig.state(), Stopped);
    assert_eq!(rig.last_task(), None);
}

#[test]
fn row07_finished_and_drained_advances() {
    let mut rig = Rig::playing(0);
    rig.end_track();
    assert_eq!((rig.state(), rig.current()), (Loading, Some(1)));
    rig.assert_playing_task(1, Duration::ZERO);
}

#[test]
fn row07_end_of_queue_stops() {
    let mut rig = Rig::playing(2);
    rig.end_track();
    assert_eq!((rig.state(), rig.current()), (Stopped, Some(2)));
}

#[test]
fn row07_needs_both_finished_and_drained_while_playing() {
    let mut rig = Rig::playing(0);
    rig.device.borrow_mut().drained = true;
    rig.c.tick();
    assert_eq!(rig.current(), Some(0));

    rig.device.borrow_mut().drained = false;
    rig.finished();
    rig.c.tick();
    assert_eq!(rig.current(), Some(0));

    // Waits while paused, moves on when resumed.
    rig.send(Command::Toggle);
    rig.device.borrow_mut().drained = true;
    rig.c.tick();
    assert_eq!(rig.current(), Some(0));
    rig.send(Command::Toggle);
    rig.c.tick();
    assert_eq!(rig.current(), Some(1));
}

#[test]
fn row07_repeat_one_replays_on_natural_end_only() {
    let mut rig = Rig::playing(0);
    rig.send(Command::SetRepeat(Repeat::One));
    rig.end_track();
    assert_eq!((rig.state(), rig.current()), (Loading, Some(0)));

    rig.fail();
    assert_eq!(rig.current(), Some(1));
}

#[test]
fn row08_seek_keeps_state() {
    for state in [Playing, Paused] {
        let mut rig = Rig::in_state(state);
        rig.send(Command::Seek(secs(30)));
        assert_eq!(rig.state(), state);
        assert_eq!(rig.position(), secs(30));
        rig.assert_playing_task(0, secs(30));
        // The UI is told about the position change.
        assert!(matches!(rig.events.try_recv(), Ok(Event::Player(_))));
        rig.ready();
        assert_eq!(rig.state(), state);
    }
}

#[test]
fn row08_seek_is_clamped_and_cancels_old_finish() {
    let mut rig = Rig::playing(0);
    let old = rig.c.job;
    rig.finished();
    rig.send(Command::Seek(secs(500)));
    assert_eq!(rig.position(), secs(100));

    rig.c.handle(Msg::Finished { job: old });
    rig.device.borrow_mut().drained = true;
    rig.c.tick();
    assert_eq!((rig.state(), rig.current()), (Playing, Some(0)));
}

#[test]
fn row08_seek_while_paused_before_ready_restarts_there() {
    let mut rig = Rig::in_state(Loading);
    rig.send(Command::Toggle);
    rig.send(Command::Seek(secs(10)));
    rig.assert_playing_task(0, secs(10));
    rig.ready();
    assert_eq!(rig.state(), Paused);
}

#[test]
fn row09_seek_is_ignored_when_stopped() {
    for state in [Stopped, Loading] {
        let mut rig = Rig::in_state(state);
        rig.send(Command::Seek(secs(30)));
        assert_eq!((rig.state(), rig.position()), (state, Duration::ZERO));
        assert_eq!(rig.last_task(), None);
        assert!(rig.events.try_recv().is_err());
    }
}

#[test]
fn row10_file_error_reports_and_skips() {
    for state in [Loading, Playing, Paused] {
        let mut rig = Rig::in_state(state);
        rig.fail();
        let expected = if state == Paused { Paused } else { Loading };
        assert_eq!((rig.state(), rig.current()), (expected, Some(1)));
        // `Error` first, then `Player` (docs/pages.md §8).
        assert!(matches!(
            rig.events.try_recv(),
            Ok(Event::Error(PlayerError::File(TrackId(0))))
        ));
        assert!(matches!(rig.events.try_recv(), Ok(Event::Player(_))));
    }
}

#[test]
fn row10_file_error_on_last_track_stops() {
    let mut rig = Rig::playing(2);
    rig.fail();
    assert_eq!(rig.state(), Stopped);
    assert_eq!(rig.errors(), [PlayerError::File(TrackId(2))]);
}

#[test]
fn row11_device_error_pauses_from_any_state() {
    for state in STATES {
        let mut rig = Rig::in_state(state);
        rig.device_error();
        assert_eq!((rig.state(), rig.current()), (Paused, Some(0)), "{state:?}");
        assert!(rig.device.borrow().closed);
        assert_eq!(rig.errors(), [PlayerError::Device]);
    }
}

#[test]
fn row11_device_error_with_empty_queue_stays_stopped() {
    let mut rig = Rig::new();
    rig.play(0);
    rig.send(Command::Stop);
    rig.c.handle(Msg::Library(library(&[])));
    rig.drain();
    rig.device_error();
    assert_eq!(rig.state(), Stopped);
    assert_eq!(rig.errors(), [PlayerError::Device]);
}

#[test]
fn row11_stale_device_error_is_ignored() {
    let mut rig = Rig::in_state(Playing);
    let old = rig.device.borrow().stream;
    rig.device_error();
    rig.send(Command::Toggle);
    rig.drain();
    rig.c.handle(Msg::DeviceError { stream: old });
    assert_eq!(rig.state(), Playing);
    assert!(!rig.device.borrow().closed);
    assert!(rig.errors().is_empty());
}

#[test]
fn row12_toggle_after_device_error_reopens_and_resumes() {
    let mut rig = Rig::in_state(Playing);
    rig.send(Command::SetVolume(0.5));
    rig.c.clock.set(secs(42));
    let old = rig.device.borrow().stream;
    rig.device_error();
    rig.device.borrow_mut().volume = 0.0;

    rig.send(Command::Toggle);
    assert_eq!(rig.state(), Playing);
    assert!(rig.device.borrow().stream > old);
    assert_eq!(rig.device.borrow().volume, 0.5);
    assert!(!rig.device.borrow().paused);
    rig.assert_playing_task(0, secs(42));
}

#[test]
fn row12_failed_reopen_stays_paused() {
    let mut rig = Rig::in_state(Playing);
    rig.c.clock.set(secs(42));
    rig.device_error();
    rig.device.borrow_mut().broken = true;
    rig.drain();

    rig.send(Command::Toggle);
    assert_eq!(rig.state(), Paused);
    assert_eq!(rig.errors(), [PlayerError::Device]);
    assert_eq!(rig.position(), secs(42));
}

#[test]
fn row12_commands_while_device_is_lost_defer_loading() {
    let mut rig = Rig::in_state(Playing);
    rig.device_error();
    rig.drain();

    rig.send(Command::Next);
    assert_eq!((rig.state(), rig.current()), (Paused, Some(1)));
    rig.send(Command::Seek(secs(7)));
    assert_eq!(rig.last_task(), Some(DecoderTask::Stop));

    rig.send(Command::Toggle);
    assert_eq!(rig.state(), Loading);
    rig.assert_playing_task(1, secs(7));
}

#[test]
fn row13_removed_current_track_stops_and_clears_queue() {
    for state in STATES {
        let mut rig = Rig::in_state(state);
        rig.c.handle(Msg::Library(library(&[1, 2])));
        assert_eq!((rig.state(), rig.current()), (Stopped, None), "{state:?}");
        assert!(rig.c.queue.is_empty());
    }
}

#[test]
fn row14_removed_other_tracks_leave_state_alone() {
    for state in STATES {
        let mut rig = Rig::in_state(state);
        rig.c.handle(Msg::Library(library(&[0, 2])));
        assert_eq!((rig.state(), rig.current()), (state, Some(0)));
        assert_eq!(rig.c.queue.len(), 2);
        assert_eq!(rig.last_task(), None);
        // The library and the queue that lost a track changed, the player did not.
        assert!(matches!(rig.events.try_recv(), Ok(Event::Library(_))));
        assert!(matches!(rig.events.try_recv(), Ok(Event::Queue { .. })));
        assert!(rig.events.try_recv().is_err());
    }
}

#[test]
fn row15_stop_from_any_state() {
    for state in STATES {
        let mut rig = Rig::in_state(state);
        rig.c.clock.set(secs(5));
        rig.send(Command::Stop);
        assert_eq!((rig.state(), rig.position()), (Stopped, Duration::ZERO));
        assert_eq!(rig.current(), Some(0));
    }
}

// Cases outside the table.

#[test]
fn stale_decoder_messages_are_ignored() {
    let mut rig = Rig::playing(0);
    let old = rig.c.job;
    rig.send(Command::Next);
    rig.drain();
    rig.c.handle(Msg::Failed { job: old });
    rig.c.handle(Msg::Ready {
        job: old,
        duration: None,
    });
    rig.c.handle(Msg::Finished { job: old });
    assert_eq!((rig.state(), rig.current()), (Loading, Some(1)));
    assert!(!rig.c.decoder_done);
    assert!(rig.events.try_recv().is_err());
}

#[test]
fn all_tracks_failing_stops_even_with_repeat_all() {
    // Some files open and then break.
    for opens_first in [false, true] {
        let mut rig = Rig::playing(1);
        rig.send(Command::SetRepeat(Repeat::All));
        rig.drain();
        for _ in 0..3 {
            if opens_first {
                rig.ready();
            }
            rig.fail();
        }
        assert_eq!(rig.state(), Stopped);
        let errors = rig.errors();
        assert_eq!(errors.len(), 3);
        assert_eq!(errors[2], PlayerError::AllFailed);
    }
}

#[test]
fn a_finished_track_or_user_command_resets_the_failure_count() {
    let mut rig = Rig::playing(0);
    rig.send(Command::SetRepeat(Repeat::All));
    rig.fail();
    rig.fail();
    rig.ready();
    rig.end_track();
    rig.fail();
    rig.fail();
    assert_ne!(rig.state(), Stopped);
    rig.send(Command::Next);
    rig.fail();
    rig.fail();
    assert_ne!(rig.state(), Stopped);
}

#[test]
fn play_from_skips_ids_that_left_the_library() {
    let mut rig = Rig::new();
    let tracks: Arc<[TrackId]> = [TrackId(9), TrackId(1)].into();
    rig.send(Command::PlayFrom {
        tracks: tracks.clone(),
        index: 1,
    });
    assert_eq!((rig.state(), rig.current()), (Loading, Some(1)));
    assert_eq!(rig.c.queue.len(), 1);

    rig.send(Command::PlayFrom { tracks, index: 0 });
    assert_eq!((rig.state(), rig.current()), (Stopped, None));
}

#[test]
fn first_play_with_broken_device_pauses() {
    let mut rig = Rig::new();
    rig.device.borrow_mut().broken = true;
    rig.play(0);
    assert_eq!(rig.state(), Paused);
    assert_eq!(rig.errors(), [PlayerError::Device]);

    rig.device.borrow_mut().broken = false;
    rig.send(Command::Toggle);
    assert_eq!(rig.state(), Loading);
    rig.assert_playing_task(0, Duration::ZERO);
}

#[test]
fn volume_is_clamped_and_nan_ignored() {
    let mut rig = Rig::playing(0);
    rig.send(Command::SetVolume(2.0));
    assert_eq!(rig.c.volume, 1.0);
    rig.send(Command::SetVolume(-1.0));
    rig.send(Command::SetVolume(f32::NAN));
    assert_eq!(rig.device.borrow().volume, 0.0);
}

#[test]
fn notifies_once_per_change_and_not_at_all_otherwise() {
    let mut rig = Rig::playing(0);
    let before = rig.notified.load(Ordering::Relaxed);
    rig.send(Command::Toggle);
    assert_eq!(rig.notified.load(Ordering::Relaxed), before + 1);
    rig.send(Command::SetShuffle(false));
    rig.c.tick();
    assert_eq!(rig.notified.load(Ordering::Relaxed), before + 1);
}

#[test]
fn closed_receivers_do_not_panic() {
    let device = Rc::new(RefCell::new(Device::default()));
    let mut c = Controller::new(
        FakeOutput(device),
        channel().0,
        channel().0,
        channel().0,
        Arc::new(|| {}),
    );
    c.handle(Msg::Library(library(&[0])));
    c.handle(Msg::Command(Command::PlayFrom {
        tracks: [TrackId(0)].into(),
        index: 0,
    }));
    assert_eq!(c.state, Loading);
}

/// Scans `folder` and reports `files` as found; track `id`s are sequential.
fn scan(rig: &mut Rig, folder: &str, files: &[&str]) {
    let folder = std::env::temp_dir().join("musiq-virtual").join(folder);
    rig.send(Command::ScanFolder(folder.clone()));
    let task = rig.scans.try_recv().unwrap();
    let found = files
        .iter()
        .map(|file| ScannedTrack {
            path: folder.join(file),
            ..ScannedTrack::default()
        })
        .collect();
    for report in [
        ScanReport::Found(found),
        ScanReport::Done { unread: Vec::new() },
    ] {
        rig.c.handle(Msg::Scan {
            scan: task.scan,
            report,
        });
    }
}

fn remove(rig: &mut Rig, folder: &str) {
    let folder = std::env::temp_dir().join("musiq-virtual").join(folder);
    rig.send(Command::RemoveFolder(folder));
}

#[test]
fn removing_folders_affects_playback_only_for_the_current_track() {
    let mut rig = Rig::new();
    scan(&mut rig, "a", &["1.mp3"]);
    scan(&mut rig, "b", &["2.mp3"]);
    rig.send(Command::PlayFrom {
        tracks: [TrackId(0), TrackId(1)].into(),
        index: 0,
    });
    rig.ready();

    remove(&mut rig, "b");
    assert_eq!((rig.state(), rig.current()), (Playing, Some(0)));
    assert_eq!(rig.c.queue.len(), 1);

    remove(&mut rig, "a");
    assert_eq!((rig.state(), rig.current()), (Stopped, None));
    assert!(rig.c.queue.is_empty());
}

#[test]
fn scan_batches_are_throttled_but_the_end_is_not() {
    let mut rig = Rig::new();
    let folder = std::env::temp_dir().join("musiq-virtual");
    rig.send(Command::ScanFolder(folder.clone()));
    let task = rig.scans.try_recv().unwrap();
    rig.drain();

    let libraries = |rig: &mut Rig, report| {
        rig.c.handle(Msg::Scan {
            scan: task.scan,
            report,
        });
        rig.events
            .try_iter()
            .filter_map(|event| match event {
                Event::Library(library) => Some(library.tracks().len()),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let batch = |name: &str| {
        ScanReport::Found(vec![ScannedTrack {
            path: folder.join(name),
            ..ScannedTrack::default()
        }])
    };
    assert_eq!(libraries(&mut rig, batch("1.mp3")), [1]);
    assert!(libraries(&mut rig, batch("2.mp3")).is_empty());
    let done = ScanReport::Done { unread: Vec::new() };
    assert_eq!(libraries(&mut rig, done), [2]);
}

#[test]
fn a_folder_stops_scanning_only_after_its_tracks_are_published() {
    for end in [
        ScanReport::Done { unread: Vec::new() },
        ScanReport::Unreadable,
    ] {
        let mut rig = Rig::new();
        let folder = std::env::temp_dir().join("musiq-virtual");
        rig.send(Command::ScanFolder(folder.clone()));
        let task = rig.scans.try_recv().unwrap();
        rig.drain();
        let batch = |name: &str| {
            ScanReport::Found(vec![ScannedTrack {
                path: folder.join(name),
                ..ScannedTrack::default()
            }])
        };
        // The second batch is throttled: only the end of the scan publishes it.
        for report in [ScanReport::Started, batch("1.mp3"), batch("2.mp3"), end] {
            rig.c.handle(Msg::Scan {
                scan: task.scan,
                report,
            });
        }

        let mut published = 0;
        let mut at_the_end = None;
        for event in rig.events.try_iter() {
            match event {
                Event::Library(library) => published = library.tracks().len(),
                Event::Folders(folders)
                    if matches!(
                        folders[0].status,
                        FolderStatus::Idle | FolderStatus::Unreadable
                    ) =>
                {
                    at_the_end.get_or_insert(published);
                }
                _ => {}
            }
        }
        assert_eq!(at_the_end, Some(2));
    }
}

#[test]
fn nested_folder_is_reported() {
    let mut rig = Rig::new();
    scan(&mut rig, "a", &[]);
    rig.drain();
    let parent = std::env::temp_dir().join("musiq-virtual").join("a");
    rig.send(Command::ScanFolder(parent.join("b")));
    assert_eq!(rig.errors(), [PlayerError::NestedFolder { parent }]);
    assert!(rig.scans.try_recv().is_err());
}

#[test]
fn unreadable_folder_still_publishes_throttled_tracks() {
    let mut rig = Rig::new();
    let folder = std::env::temp_dir().join("musiq-virtual");
    rig.send(Command::ScanFolder(folder.clone()));
    let task = rig.scans.try_recv().unwrap();
    rig.drain();
    let batch = |name: &str| {
        ScanReport::Found(vec![ScannedTrack {
            path: folder.join(name),
            ..ScannedTrack::default()
        }])
    };
    for report in [batch("1.mp3"), batch("2.mp3"), ScanReport::Unreadable] {
        rig.c.handle(Msg::Scan {
            scan: task.scan,
            report,
        });
    }
    let last = rig.events.try_iter().filter_map(|event| match event {
        Event::Library(library) => Some(library.tracks().len()),
        _ => None,
    });
    assert_eq!(last.last(), Some(2));
}

#[test]
fn play_and_pause_are_idempotent() {
    for (start, play, pause) in [
        (Stopped, Loading, Stopped),
        (Loading, Loading, Paused),
        (Playing, Playing, Paused),
        (Paused, Playing, Paused),
    ] {
        let mut rig = Rig::in_state(start);
        rig.send(Command::Play);
        assert_eq!(rig.state(), play, "{start:?} → Play");
        let mut rig = Rig::in_state(start);
        rig.send(Command::Pause);
        assert_eq!(rig.state(), pause, "{start:?} → Pause");
    }
}

#[test]
fn crossfade_joins_the_next_track_without_a_loading_state() {
    let mut rig = Rig::playing(0);
    rig.send(Command::SetCrossfade(secs(60)));
    assert_eq!(rig.device.borrow().fade, MAX_CROSSFADE);
    let job = rig.c.job;
    let _ = rig.tasks.try_iter().count();
    rig.c.handle(Msg::Ending { job });
    assert_eq!(rig.c.queue.current(), Some(TrackId(1)));
    assert_eq!(rig.state(), Playing);
    assert_eq!(
        rig.tasks.try_iter().collect::<Vec<_>>(),
        [DecoderTask::Join {
            job: job + 1,
            path: path(1),
            measured: Gains::default(),
        }]
    );
    // A second `Ending` from the old `job` does not switch tracks.
    rig.c.handle(Msg::Ending { job });
    assert_eq!(rig.c.queue.current(), Some(TrackId(1)));
}

#[test]
fn crossfade_drains_the_last_track() {
    let mut rig = Rig::playing(2);
    let job = rig.c.job;
    let _ = rig.tasks.try_iter().count();
    rig.c.handle(Msg::Ending { job });
    assert_eq!(
        rig.tasks.try_iter().collect::<Vec<_>>(),
        [DecoderTask::Drain]
    );
    assert_eq!(rig.state(), Playing);
    rig.c.handle(Msg::Finished { job });
    rig.device.borrow_mut().drained = true;
    rig.c.tick();
    assert_eq!(rig.state(), Stopped);
}

#[test]
fn without_gapless_the_next_track_is_opened_after_the_ring_drains() {
    let mut rig = Rig::playing(0);
    rig.send(Command::SetGapless(false));
    let job = rig.c.job;
    let _ = rig.tasks.try_iter().count();
    rig.c.handle(Msg::Ending { job });
    assert_eq!(rig.c.queue.current(), Some(TrackId(0)));
    assert_eq!(
        rig.tasks.try_iter().collect::<Vec<_>>(),
        [DecoderTask::Drain]
    );
    rig.c.handle(Msg::Finished { job });
    rig.device.borrow_mut().drained = true;
    rig.c.tick();
    assert_eq!(rig.c.queue.current(), Some(TrackId(1)));
    assert!(matches!(
        rig.tasks.try_iter().collect::<Vec<_>>()[..],
        [DecoderTask::Play { .. }]
    ));

    // With crossfade on, the transition still happens.
    rig.ready();
    rig.send(Command::SetCrossfade(secs(3)));
    let job = rig.c.job;
    let _ = rig.tasks.try_iter().count();
    rig.c.handle(Msg::Ending { job });
    assert!(matches!(
        rig.tasks.try_iter().collect::<Vec<_>>()[..],
        [DecoderTask::Join { .. }]
    ));
}

/// A controller that saves into a temporary folder.
fn stored(name: &str) -> (Rig, Dirs) {
    let root = std::env::temp_dir().join(format!("musiq-session-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let dirs = Dirs {
        config: root.join("config"),
        data: root.join("data"),
        cache: root.join("cache"),
    };
    let mut rig = Rig::new();
    rig.c.dirs = Some(dirs.clone());
    (rig, dirs)
}

/// A new controller with the library `library` restores the session.
fn reopened(dirs: &Dirs, library: Arc<Library>) -> Rig {
    let mut rig = Rig::new();
    rig.c.set_library(library);
    let session = store::load(&dirs.session_file()).unwrap().unwrap();
    rig.c.restore_session(session);
    rig.drain();
    rig
}

#[test]
fn the_session_resumes_paused_where_it_was_left() {
    let (mut rig, dirs) = stored("resume");
    rig.send(Command::SetShuffle(true));
    rig.send(Command::SetRepeat(Repeat::All));
    rig.play(1);
    rig.ready();
    rig.c.clock.set(secs(42));
    rig.c.flush();
    rig.send(Command::Next);
    let next = rig.c.queue.current();

    let mut again = reopened(&dirs, library(&[0, 1, 2]));
    assert_eq!(again.state(), Paused);
    assert_eq!(again.c.queue.current(), Some(TrackId(1)));
    assert_eq!(again.c.clock.get(), secs(42));
    assert!(again.c.queue.shuffle());
    assert_eq!(again.c.queue.repeat(), Repeat::All);
    // Nothing goes to the decoder until Toggle.
    assert!(again.tasks.try_iter().next().is_none());
    again.send(Command::Toggle);
    assert!(matches!(
        again.tasks.try_iter().collect::<Vec<_>>()[..],
        [DecoderTask::Play { position, .. }] if position == secs(42)
    ));
    // The shuffle order is the same too.
    again.send(Command::Next);
    assert_eq!(again.c.queue.current(), next);
    std::fs::remove_dir_all(dirs.data.parent().unwrap()).unwrap();
}

#[test]
fn a_session_for_other_files_is_dropped() {
    let (mut rig, dirs) = stored("stale");
    rig.play(1);
    rig.c.flush();
    // The same IDs, different files.
    let mut tracks = library(&[0, 1, 2]).tracks().to_vec();
    tracks[1].path = "other.mp3".into();
    let again = reopened(&dirs, Arc::new(Library::new(tracks)));
    assert_eq!(again.state(), Stopped);
    assert_eq!(again.c.queue.current(), None);
    std::fs::remove_dir_all(dirs.data.parent().unwrap()).unwrap();
}

#[test]
fn a_broken_session_keeps_the_library_writable() {
    let (_, dirs) = stored("broken");
    std::fs::create_dir_all(&dirs.data).unwrap();
    std::fs::write(dirs.session_file(), b"junk").unwrap();
    let mut rig = Rig::new();
    rig.c.restore(dirs.clone());
    assert!(rig.c.dirs.is_some());
    assert_eq!(rig.c.queue.current(), None);
    std::fs::remove_dir_all(dirs.data.parent().unwrap()).unwrap();
}

#[test]
fn replay_gain_reloads_the_current_position() {
    let mut rig = Rig::playing(0);
    let _ = rig.tasks.try_iter().count();
    rig.c.clock.set(secs(10));
    rig.send(Command::SetReplayGain(ReplayGain::Track));
    assert_eq!(rig.device.borrow().replay_gain, ReplayGain::Track);
    assert!(matches!(
        rig.tasks.try_iter().collect::<Vec<_>>()[..],
        [DecoderTask::Play { position, .. }] if position == secs(10)
    ));
    // The same mode disturbs nothing.
    rig.send(Command::SetReplayGain(ReplayGain::Track));
    assert!(rig.tasks.try_iter().next().is_none());
}

#[test]
fn loudness_is_measured_only_with_replay_gain_on() {
    let mut rig = Rig::playing(1);
    let (jobs_tx, jobs) = channel();
    rig.c.set_loudness(jobs_tx);
    let _ = rig.tasks.try_iter().count();
    rig.send(Command::SetReplayGain(ReplayGain::Track));
    let job = jobs.try_recv().unwrap();
    // The album of the current track, then of the next one, comes first.
    assert_eq!(job.groups, [vec![path(1)], vec![path(2)], vec![path(0)]]);
    // Changing the mode does not disturb the running job, turning it off cancels it.
    rig.send(Command::SetReplayGain(ReplayGain::Album));
    assert!(jobs.try_recv().is_err());
    assert!(!job.cancel.load(std::sync::atomic::Ordering::Relaxed));
    rig.send(Command::SetReplayGain(ReplayGain::Off));
    assert!(job.cancel.load(std::sync::atomic::Ordering::Relaxed));
    assert!(jobs.try_recv().is_err());
}

#[test]
fn measured_gains_reach_the_decoder_and_stay_for_the_track() {
    let gains = |db| Gains {
        track: (Some(db), Some(0.5)),
        album: (None, None),
    };
    let report = |id, db| {
        Msg::Loudness(Report {
            generation: 0,
            entries: vec![(path(id), Measured::with(gains(db)))],
            done: 1,
            total: 1,
        })
    };
    let sent = |rig: &Rig| match rig.tasks.try_iter().last() {
        Some(DecoderTask::Play { measured, .. } | DecoderTask::Join { measured, .. }) => measured,
        other => panic!("{other:?}"),
    };
    let mut rig = Rig::playing(0);
    rig.c.handle(report(1, -3.0));
    rig.send(Command::Next);
    assert_eq!(sent(&rig), gains(-3.0));
    rig.ready();
    // A late result for the playing track does not make the level jump on seek.
    rig.c.handle(report(1, -9.0));
    rig.send(Command::Seek(secs(5)));
    assert_eq!(sent(&rig), gains(-3.0));
    rig.ready();
    rig.c.handle(report(2, -6.0));
    let job = rig.c.job;
    rig.c.handle(Msg::Ending { job });
    assert_eq!(sent(&rig), gains(-6.0));
}

fn queued(rig: &Rig) -> Option<(Vec<u32>, usize)> {
    let last = rig.events.try_iter().filter_map(|event| match event {
        Event::Queue { tracks, current } => Some((tracks.iter().map(|id| id.0).collect(), current)),
        _ => None,
    });
    last.last()
}

fn tracks(ids: &[u32]) -> Arc<[TrackId]> {
    ids.iter().map(|&id| TrackId(id)).collect()
}

#[test]
fn queue_edits_reach_the_ui_and_stale_positions_are_ignored() {
    let mut rig = Rig::playing(0);
    rig.drain();
    rig.send(Command::PlayNext(tracks(&[2])));
    rig.send(Command::Enqueue(tracks(&[0, 99])));
    assert_eq!(queued(&rig), Some((vec![0, 2, 1, 2, 0], 0)));
    let at = |at, id| (at, TrackId(id));
    let (index, track) = at(1, 1);
    rig.send(Command::RemoveFromQueue { at: index, track });
    assert_eq!(queued(&rig), None);
    let (index, track) = at(1, 2);
    rig.send(Command::MoveInQueue {
        at: index,
        track,
        up: false,
    });
    assert_eq!(queued(&rig), Some((vec![0, 1, 2, 2, 0], 0)));
    rig.send(Command::JumpTo {
        at: 3,
        track: TrackId(2),
    });
    assert_eq!(queued(&rig), Some((vec![0, 1, 2, 2, 0], 3)));
    assert_eq!(rig.c.queue.current(), Some(TrackId(2)));
    rig.send(Command::ClearUpcoming);
    assert_eq!(queued(&rig), Some((vec![0, 1, 2, 2], 3)));
}

#[test]
fn an_empty_queue_starts_playing_what_is_added() {
    let mut rig = Rig::new();
    rig.send(Command::Enqueue(tracks(&[1, 2])));
    assert_eq!(rig.c.queue.current(), Some(TrackId(1)));
    assert_eq!(rig.c.state, Loading);
}

#[test]
fn play_next_after_join_follows_the_joined_track() {
    let mut rig = Rig::playing(0);
    let job = rig.c.job;
    rig.c.handle(Msg::Ending { job });
    // The joined track is already current: the new track comes after it.
    rig.send(Command::PlayNext(tracks(&[0])));
    assert_eq!(rig.c.queue.play_order(), *tracks(&[0, 1, 0, 2]));
    assert_eq!(rig.c.queue.current(), Some(TrackId(1)));
}

// "Open with": temporary tracks.

fn opened(rig: &mut Rig, names: &[&str]) {
    let found = names
        .iter()
        .map(|&name| ScannedTrack {
            path: name.into(),
            ..ScannedTrack::default()
        })
        .collect();
    rig.c.handle(Msg::Opened(found));
}

#[test]
fn opened_file_plays_without_joining_the_library() {
    let mut rig = Rig::playing(0);
    opened(&mut rig, &["out.mp3"]);
    let id = rig.c.queue.current().unwrap();
    assert!(rig.c.library.is_guest(id));
    assert_eq!(rig.c.library.track(id).unwrap().path, Path::new("out.mp3"));
    assert_eq!(rig.c.library.tracks().len(), 3);
    assert_eq!(rig.state(), Loading);
    // The UI must know the track before `Player`.
    let events: Vec<Event> = rig.events.try_iter().collect();
    let library = events.iter().position(|e| matches!(e, Event::Library(_)));
    let player = events.iter().position(|e| matches!(e, Event::Player(_)));
    assert!(library.unwrap() < player.unwrap());
}

#[test]
fn opened_library_file_uses_its_id() {
    let mut rig = Rig::new();
    opened(&mut rig, &["1.mp3"]);
    assert_eq!(rig.current(), Some(1));
    assert!(rig.c.guests.is_empty());
}

#[test]
fn files_opened_together_are_queued_and_a_later_open_replaces() {
    let mut rig = Rig::new();
    opened(&mut rig, &["a.mp3"]);
    opened(&mut rig, &["b.mp3"]);
    assert_eq!(rig.c.queue.len(), 2);
    assert_eq!(
        rig.c
            .library
            .track(rig.c.queue.current().unwrap())
            .unwrap()
            .path,
        Path::new("a.mp3")
    );

    rig.c.opened_at = Instant::now().checked_sub(OPEN_BATCH);
    opened(&mut rig, &["a.mp3"]);
    assert_eq!(rig.c.queue.len(), 1);
}

#[test]
fn open_after_play_from_replaces_the_queue() {
    let mut rig = Rig::new();
    opened(&mut rig, &["a.mp3"]);
    rig.play(0);
    opened(&mut rig, &["b.mp3"]);
    assert_eq!(rig.c.queue.len(), 1);
}

#[test]
fn a_rescan_keeps_the_opened_track() {
    let mut rig = Rig::new();
    opened(&mut rig, &["a.mp3"]);
    rig.ready();
    let id = rig.c.queue.current().unwrap();
    rig.send(Command::ScanFolder("music".into()));
    let scan = rig.scans.try_recv().unwrap().scan;
    rig.c.handle(Msg::Scan {
        scan,
        report: ScanReport::Done { unread: Vec::new() },
    });
    assert_eq!(rig.state(), Playing);
    assert!(rig.c.library.is_guest(id));
}

#[test]
fn opened_track_stays_out_of_playlists() {
    let mut rig = Rig::new();
    opened(&mut rig, &["a.mp3"]);
    let id = rig.c.queue.current().unwrap();
    rig.drain();
    rig.send(Command::ToggleFavorite(id));
    assert!(
        !rig.events
            .try_iter()
            .any(|e| matches!(e, Event::Playlists(_)))
    );
}

#[test]
fn an_opened_file_does_not_overwrite_the_saved_session() {
    let (mut rig, dirs) = stored("opened");
    rig.play(1);
    rig.c.flush();
    opened(&mut rig, &["a.mp3"]);
    rig.c.flush();
    let again = reopened(&dirs, library(&[0, 1, 2]));
    assert_eq!(again.current(), Some(1));
    std::fs::remove_dir_all(dirs.data.parent().unwrap()).unwrap();
}

fn choose(rig: &mut Rig, id: &str) {
    rig.send(Command::SetOutputDevice(Some(id.into())));
}

#[test]
fn a_new_device_continues_from_the_same_position() {
    let mut rig = Rig::playing(1);
    rig.c.clock.set(secs(30));
    choose(&mut rig, "dac");
    assert_eq!(rig.device.borrow().selected.as_deref(), Some("dac"));
    assert_eq!(rig.device.borrow().opens, 2);
    assert_eq!(rig.state(), Playing);
    assert!(!rig.device.borrow().paused);
    let tasks: Vec<_> = rig.tasks.try_iter().collect();
    assert!(
        matches!(tasks[..], [DecoderTask::Stop, DecoderTask::Play { position, .. }] if position == secs(30))
    );
    assert!(rig.errors().is_empty());

    // A late error from the old stream does not close the new device.
    let old = rig.device.borrow().stream - 1;
    rig.c.handle(Msg::DeviceError { stream: old });
    assert_eq!(rig.state(), Playing);

    // Choosing the same device again does nothing.
    rig.drain();
    choose(&mut rig, "dac");
    assert_eq!(rig.device.borrow().opens, 2);
    assert_eq!(rig.last_task(), None);
}

#[test]
fn a_new_device_is_not_opened_until_playback() {
    for state in [Paused, Stopped] {
        let mut rig = Rig::in_state(state);
        choose(&mut rig, "dac");
        assert_eq!(rig.state(), state);
        assert_eq!(rig.device.borrow().opens, 1, "{state:?}");
        assert!(rig.device.borrow().closed);
        rig.send(Command::Toggle);
        assert_eq!(rig.device.borrow().opens, 2, "{state:?}");
        assert!(matches!(rig.last_task(), Some(DecoderTask::Play { .. })));
    }
}

#[test]
fn a_missing_device_pauses_and_the_default_does_not_start_by_itself() {
    let mut rig = Rig::playing(0);
    rig.c.clock.set(secs(12));
    choose(&mut rig, "none");
    assert_eq!((rig.state(), rig.position()), (Paused, secs(12)));
    assert_eq!(rig.last_task(), Some(DecoderTask::Stop));
    assert_eq!(rig.errors(), [PlayerError::Device]);

    rig.send(Command::SetOutputDevice(None));
    assert_eq!(rig.state(), Paused);
    assert_eq!(rig.last_task(), None);
    rig.send(Command::Toggle);
    assert!(!rig.device.borrow().broken);
    assert_eq!(rig.state(), Playing);
    rig.assert_playing_task(0, secs(12));
}

#[test]
fn the_equalizer_survives_a_reopen_and_reloads_nothing() {
    let mut rig = Rig::playing(0);
    rig.send(Command::SetEqualizer(Some([100; 10])));
    assert_eq!(rig.device.borrow().equalizer, Some([12; 10]));
    assert_eq!(rig.last_task(), None);
    // After a device error the new stream gets the setting too.
    rig.device_error();
    rig.device.borrow_mut().equalizer = None;
    rig.send(Command::Toggle);
    assert_eq!(rig.device.borrow().equalizer, Some([12; 10]));
}

/// Like the callback: the position advances second by second, with a `tick` at each step.
fn hear(rig: &mut Rig, seconds: u64) {
    for _ in 0..seconds {
        let position = rig.position() + secs(1);
        rig.c.clock.set(position);
        rig.c.tick();
    }
}

/// The last `Event::MostPlayed` (ID, count); `None` if there was no event.
fn most_played(rig: &Rig) -> Option<Vec<(u32, u32)>> {
    rig.events
        .try_iter()
        .filter_map(|event| match event {
            Event::MostPlayed(top) => Some(top.iter().map(|(id, n)| (id.0, *n)).collect()),
            _ => None,
        })
        .last()
}

#[test]
fn a_track_counts_once_when_half_of_it_is_heard() {
    let mut rig = Rig::playing(1);
    hear(&mut rig, 49);
    assert_eq!(most_played(&rig), None);
    hear(&mut rig, 1);
    assert_eq!(most_played(&rig), Some(vec![(1, 1)]));
    hear(&mut rig, 40);
    rig.end_track();
    assert_eq!(most_played(&rig), None);
}

#[test]
fn seeking_pausing_and_skipping_do_not_count() {
    let mut rig = Rig::playing(0);
    hear(&mut rig, 30);
    rig.send(Command::Seek(secs(90)));
    rig.ready();
    hear(&mut rig, 10);
    assert_eq!(
        most_played(&rig),
        None,
        "seek does not count the skipped part"
    );
    // Seeking back does not erase what was accumulated: 40 + 10.
    rig.send(Command::Seek(secs(0)));
    rig.ready();
    rig.send(Command::Toggle);
    hear(&mut rig, 20);
    assert_eq!(most_played(&rig), None, "paused time is not counted");
    rig.send(Command::Toggle);
    // The clock had not advanced while paused.
    rig.c.set_clock(secs(0));
    hear(&mut rig, 10);
    assert_eq!(most_played(&rig), Some(vec![(0, 1)]));

    let mut rig = Rig::playing(0);
    hear(&mut rig, 40);
    rig.send(Command::Next);
    rig.ready();
    hear(&mut rig, 40);
    assert_eq!(most_played(&rig), None, "each track is counted separately");
}

#[test]
fn a_replayed_or_joined_track_counts_again() {
    for gapless in [true, false] {
        let mut rig = Rig::playing(0);
        rig.send(Command::SetGapless(gapless));
        rig.send(Command::SetRepeat(Repeat::One));
        for _ in 0..2 {
            hear(&mut rig, 100);
            let job = rig.c.job;
            rig.c.handle(Msg::Ending { job });
            if !gapless {
                rig.end_track();
            }
            rig.ready();
        }
        assert_eq!(most_played(&rig), Some(vec![(0, 2)]), "gapless: {gapless}");
    }
}

#[test]
fn a_seek_to_the_end_does_not_count_the_crossfade() {
    let mut rig = Rig::playing(0);
    rig.send(Command::SetCrossfade(secs(12)));
    hear(&mut rig, 38);
    rig.send(Command::Seek(secs(99)));
    rig.ready();
    let job = rig.c.job;
    rig.c.handle(Msg::Ending { job });
    assert_eq!(most_played(&rig), None);

    // A crossfade left in the same place without seeking will be heard: 38 + 12 = 50.
    let mut rig = Rig::playing(0);
    rig.send(Command::SetCrossfade(secs(12)));
    hear(&mut rig, 38);
    let job = rig.c.job;
    rig.c.handle(Msg::Ending { job });
    assert_eq!(most_played(&rig), Some(vec![(0, 1)]));
}

#[test]
fn an_unknown_duration_needs_four_minutes() {
    assert_eq!(plays::threshold(Duration::ZERO), secs(240));
    assert_eq!(plays::threshold(secs(3600)), secs(240));
    let mut rig = Rig::playing(0);
    rig.c.duration = Duration::ZERO;
    hear(&mut rig, 239);
    assert_eq!(most_played(&rig), None);
    hear(&mut rig, 1);
    assert_eq!(most_played(&rig), Some(vec![(0, 1)]));
}

#[test]
fn guests_are_not_counted() {
    let mut rig = Rig::new();
    rig.c.handle(Msg::Opened(vec![ScannedTrack {
        path: "guest.mp3".into(),
        duration: Some(secs(100)),
        ..ScannedTrack::default()
    }]));
    rig.ready();
    hear(&mut rig, 80);
    assert_eq!(most_played(&rig), None);
    assert!(rig.c.plays.snapshot().is_empty());
}

#[test]
fn play_counts_are_saved_and_ordered() {
    let root = std::env::temp_dir().join(format!("musiq-plays-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let dirs = Dirs {
        config: root.join("config"),
        data: root.join("data"),
        cache: root.join("cache"),
    };
    let mut rig = Rig::new();
    rig.c.dirs = Some(dirs.clone());
    for index in [2, 1, 2] {
        rig.play(index);
        rig.ready();
        hear(&mut rig, 50);
    }
    assert_eq!(most_played(&rig), Some(vec![(2, 2), (1, 1)]));

    let mut again = Rig::new();
    again.c.restore(dirs.clone());
    again.c.handle(Msg::Library(library(&[0, 1, 2])));
    assert_eq!(most_played(&again), Some(vec![(2, 2), (1, 1)]));
    // A track that left the library is not shown, its count stays.
    again.c.handle(Msg::Library(library(&[1])));
    assert_eq!(most_played(&again), Some(vec![(1, 1)]));
    again.c.handle(Msg::Library(library(&[1, 2])));
    assert_eq!(most_played(&again), Some(vec![(2, 2), (1, 1)]));
    std::fs::remove_dir_all(&root).unwrap();
}

/// The last `Event::RecentlyPlayed`; `None` if there was no event.
fn recently_played(rig: &Rig) -> Option<Vec<u32>> {
    rig.events
        .try_iter()
        .filter_map(|event| match event {
            Event::RecentlyPlayed(tracks) => Some(tracks.iter().map(|id| id.0).collect()),
            _ => None,
        })
        .last()
}

#[test]
fn a_counted_play_is_announced_as_recent() {
    let mut rig = Rig::playing(1);
    hear(&mut rig, 50);
    assert_eq!(recently_played(&rig), Some(vec![1]));
    rig.c.handle(Msg::Library(library(&[0])));
    assert_eq!(recently_played(&rig), Some(vec![]));
    rig.c.handle(Msg::Library(library(&[0, 1])));
    assert_eq!(recently_played(&rig), Some(vec![1]));
}

// Sleep timer and "stop after this track".

/// The decoder has decoded the file to the end.
fn ending(rig: &mut Rig) {
    let job = rig.c.job;
    rig.c.handle(Msg::Ending { job });
}

/// Checks as if `after` had passed: no real waiting.
fn later(rig: &mut Rig, after: Duration) {
    rig.c.sleep_if_due(Instant::now() + after);
}

fn minutes(minutes: u64) -> Duration {
    secs(minutes * 60)
}

#[test]
fn end_of_track_neither_joins_nor_plays_the_next_one() {
    for (gapless, fade) in [(true, 0), (true, 3), (false, 0)] {
        let case = format!("gapless {gapless}, fade {fade}");
        let mut rig = Rig::playing(0);
        rig.send(Command::SetGapless(gapless));
        rig.send(Command::SetCrossfade(secs(fade)));
        rig.send(Command::SetSleep(Sleep::EndOfTrack));
        rig.drain();

        ending(&mut rig);
        assert_eq!(rig.last_task(), Some(DecoderTask::Drain), "{case}");
        assert_eq!((rig.state(), rig.current()), (Playing, Some(0)), "{case}");

        rig.end_track();
        assert_eq!((rig.state(), rig.current()), (Paused, Some(1)), "{case}");
        assert!(rig.device.borrow().paused, "{case}");
        assert_eq!(rig.c.sleep, Sleep::Off, "{case}");
        rig.assert_playing_task(1, Duration::ZERO);

        rig.ready();
        assert_eq!(rig.state(), Paused, "{case}");
        rig.send(Command::Toggle);
        assert_eq!(rig.state(), Playing, "{case}");
    }
}

#[test]
fn end_of_track_stops_at_the_end_of_the_queue() {
    let mut rig = Rig::playing(2);
    rig.send(Command::SetSleep(Sleep::EndOfTrack));
    ending(&mut rig);
    rig.end_track();
    assert_eq!((rig.state(), rig.c.sleep), (Stopped, Sleep::Off));
}

#[test]
fn end_of_track_with_repeat_one_rests_at_the_start() {
    let mut rig = Rig::playing(1);
    rig.send(Command::SetRepeat(Repeat::One));
    rig.send(Command::SetSleep(Sleep::EndOfTrack));
    ending(&mut rig);
    rig.end_track();
    assert_eq!((rig.state(), rig.current()), (Paused, Some(1)));
    assert_eq!(rig.position(), Duration::ZERO);
}

#[test]
fn end_of_track_rests_after_a_broken_file() {
    let mut rig = Rig::playing(0);
    rig.send(Command::SetSleep(Sleep::EndOfTrack));
    rig.fail();
    assert_eq!((rig.state(), rig.current()), (Paused, Some(1)));
    assert!(rig.device.borrow().paused);
    assert_eq!(rig.c.sleep, Sleep::Off);
}

#[test]
fn end_of_track_cancelled_while_draining_moves_on() {
    let mut rig = Rig::playing(0);
    rig.send(Command::SetSleep(Sleep::EndOfTrack));
    ending(&mut rig);
    rig.send(Command::SetSleep(Sleep::Off));
    rig.end_track();
    assert_eq!((rig.state(), rig.current()), (Loading, Some(1)));
}

#[test]
fn end_of_track_follows_a_skip_to_the_new_track() {
    let mut rig = Rig::playing(0);
    rig.send(Command::SetSleep(Sleep::EndOfTrack));
    rig.send(Command::Next);
    rig.ready();
    assert_eq!(rig.c.sleep, Sleep::EndOfTrack);
    ending(&mut rig);
    rig.end_track();
    assert_eq!((rig.state(), rig.current()), (Paused, Some(2)));
}

#[test]
fn sleep_timer_pauses_when_due_and_not_before() {
    for state in [Playing, Loading] {
        let mut rig = Rig::in_state(state);
        rig.send(Command::SetSleep(Sleep::After(minutes(15))));
        rig.drain();
        later(&mut rig, minutes(14));
        assert_eq!(rig.state(), state);

        later(&mut rig, minutes(16));
        assert_eq!(
            (rig.state(), rig.c.sleep),
            (Paused, Sleep::Off),
            "{state:?}"
        );
        assert!(rig.device.borrow().paused);
        assert!(rig.events.try_iter().any(|event| matches!(
            event,
            Event::Player(PlayerSnapshot {
                sleep: Sleep::Off,
                ..
            })
        )));
        assert_eq!(rig.c.sleep_at, None);
    }
}

#[test]
fn sleep_timer_only_resets_when_nothing_plays() {
    for state in [Paused, Stopped] {
        let mut rig = Rig::in_state(state);
        rig.send(Command::SetSleep(Sleep::After(minutes(15))));
        later(&mut rig, minutes(16));
        assert_eq!((rig.state(), rig.c.sleep), (state, Sleep::Off), "{state:?}");
        // An expired timer does not cut a later playback.
        rig.send(Command::Toggle);
        later(&mut rig, minutes(17));
        assert_ne!(rig.state(), Paused, "{state:?}");
    }
}

#[test]
fn a_new_sleep_choice_replaces_the_old_one() {
    let mut rig = Rig::playing(0);
    rig.send(Command::SetSleep(Sleep::After(minutes(15))));
    assert!(rig.c.due_in().is_some_and(|wait| wait <= minutes(15)));
    rig.send(Command::SetSleep(Sleep::EndOfTrack));
    assert_eq!(rig.c.sleep_at, None);
    later(&mut rig, minutes(60));
    assert_eq!(rig.state(), Playing);
}

#[test]
fn end_of_track_is_cleared_when_every_file_fails() {
    let mut rig = Rig::new();
    rig.send(Command::PlayFrom {
        tracks: [TrackId(0)].into(),
        index: 0,
    });
    rig.send(Command::SetSleep(Sleep::EndOfTrack));
    rig.fail();
    assert_eq!((rig.state(), rig.c.sleep), (Stopped, Sleep::Off));
}

/// Two folders, two tracks in the queue, the first one playing; the test itself is the
/// deletion thread.
fn deletable() -> (Rig, Receiver<Vec<PathBuf>>) {
    let mut rig = Rig::new();
    let (trash, tasks) = channel();
    rig.c.set_trash(trash);
    scan(&mut rig, "a", &["1.mp3"]);
    scan(&mut rig, "b", &["2.mp3"]);
    rig.send(Command::PlayFrom {
        tracks: [TrackId(0), TrackId(1)].into(),
        index: 0,
    });
    rig.ready();
    rig.drain();
    (rig, tasks)
}

fn deleted(events: &[Event]) -> (usize, usize) {
    let found = events.iter().find_map(|event| match event {
        Event::Deleted { deleted, total } => Some((*deleted, *total)),
        _ => None,
    });
    found.expect("no Deleted event")
}

#[test]
fn deleting_another_track_removes_it_and_keeps_playing() {
    let (mut rig, tasks) = deletable();
    rig.send(Command::DeleteTracks([TrackId(1)].into()));
    let paths = tasks.try_recv().unwrap();
    assert!(paths[0].ends_with("2.mp3"), "{paths:?}");
    assert_eq!(
        rig.c.library.tracks().len(),
        2,
        "nothing comes out before the reply"
    );

    rig.c.handle(Msg::Trashed {
        removed: paths,
        total: 1,
    });
    assert_eq!(rig.c.library.tracks().len(), 1);
    assert_eq!((rig.state(), rig.current()), (Playing, Some(0)));
    assert_eq!(rig.c.queue.len(), 1);
    let events: Vec<Event> = rig.events.try_iter().collect();
    assert_eq!(deleted(&events), (1, 1));
    let counts = events.iter().find_map(|event| match event {
        Event::Folders(folders) => Some(folders.iter().map(|f| f.tracks).collect::<Vec<_>>()),
        _ => None,
    });
    assert_eq!(counts, Some(vec![1, 0]), "folder counts are updated");
}

fn delete(rig: &mut Rig, tasks: &Receiver<Vec<PathBuf>>, ids: &[u32]) {
    let ids: Vec<TrackId> = ids.iter().map(|&id| TrackId(id)).collect();
    rig.send(Command::DeleteTracks(ids.into()));
    let removed = tasks.try_recv().unwrap();
    let total = removed.len();
    rig.c.handle(Msg::Trashed { removed, total });
}

#[test]
fn deleting_the_current_track_plays_the_next_one_and_keeps_the_queue() {
    let (mut rig, tasks) = deletable();
    delete(&mut rig, &tasks, &[0]);
    assert_eq!((rig.state(), rig.current()), (Loading, Some(1)));
    assert_eq!(rig.c.queue.len(), 1);
    let task = rig.last_task();
    assert!(
        matches!(&task, Some(DecoderTask::Play { path, .. }) if path.ends_with("2.mp3")),
        "{task:?}"
    );
}

#[test]
fn deleting_the_current_track_while_paused_stays_paused_on_the_next_one() {
    let (mut rig, tasks) = deletable();
    rig.send(Command::Toggle);
    delete(&mut rig, &tasks, &[0]);
    assert_eq!((rig.state(), rig.current()), (Paused, Some(1)));
}

#[test]
fn deleting_the_last_track_of_the_queue_stops_but_keeps_the_rest() {
    let (mut rig, tasks) = deletable();
    rig.send(Command::Next);
    rig.ready();
    delete(&mut rig, &tasks, &[1]);
    assert_eq!((rig.state(), rig.current()), (Stopped, Some(0)));
    assert_eq!(rig.c.queue.len(), 1);
}

#[test]
fn deleting_the_last_track_wraps_when_the_queue_repeats() {
    let (mut rig, tasks) = deletable();
    rig.send(Command::SetRepeat(Repeat::All));
    rig.send(Command::Next);
    rig.ready();
    delete(&mut rig, &tasks, &[1]);
    assert_eq!((rig.state(), rig.current()), (Loading, Some(0)));
}

#[test]
fn deleting_every_queued_track_stops_with_an_empty_queue() {
    let (mut rig, tasks) = deletable();
    delete(&mut rig, &tasks, &[0, 1]);
    assert_eq!((rig.state(), rig.current()), (Stopped, None));
}

#[test]
fn a_scan_that_sees_the_deletion_first_still_moves_to_the_next_track() {
    let (mut rig, tasks) = deletable();
    rig.send(Command::DeleteTracks([TrackId(0)].into()));
    let _ = tasks.try_recv().unwrap();
    scan(&mut rig, "a", &[]);
    assert_eq!((rig.state(), rig.current()), (Loading, Some(1)));
}

#[test]
fn a_file_that_was_not_trashed_stays_in_the_library() {
    let (mut rig, tasks) = deletable();
    rig.send(Command::DeleteTracks([TrackId(0), TrackId(1)].into()));
    let mut removed = tasks.try_recv().unwrap();
    removed.retain(|path| path.ends_with("2.mp3"));
    rig.c.handle(Msg::Trashed { removed, total: 2 });
    assert!(rig.c.library.track(TrackId(0)).is_some());
    assert!(rig.c.library.track(TrackId(1)).is_none());
    assert_eq!((rig.state(), rig.current()), (Playing, Some(0)));
    assert_eq!(deleted(&rig.events.try_iter().collect::<Vec<_>>()), (1, 2));
}

#[test]
fn unknown_tracks_are_not_sent_to_the_trash() {
    let (mut rig, tasks) = deletable();
    rig.send(Command::DeleteTracks([TrackId(99)].into()));
    assert!(tasks.try_recv().is_err());
}

#[test]
fn an_opened_file_outside_the_library_is_not_deleted() {
    let (mut rig, tasks) = deletable();
    rig.c.handle(Msg::Opened(vec![ScannedTrack {
        path: "guest.mp3".into(),
        ..ScannedTrack::default()
    }]));
    let guest = rig.c.queue.current().unwrap();
    assert!(rig.c.library.is_guest(guest));
    rig.send(Command::DeleteTracks([guest].into()));
    assert!(tasks.try_recv().is_err());
}
