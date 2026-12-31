//! End of track and errors with the real parts: controller + decoder thread + ring +
//! callback. Only the cpal device is missing: the test calls `Player::fill`.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime};

use crate::api::{
    Command, Event, Library, PlaybackState, PlayerError, PlayerSnapshot, PositionClock, Repeat,
    ReplayGain, Sleep, TagEdit, Track, TrackId,
};
use crate::audio::output::{Player, RING, ring};
use crate::audio::{Shared, Sink, decoder};
use crate::controller::{Controller, Msg, Output};

use PlaybackState::{Paused, Playing, Stopped};

const RATE: u32 = 48_000;
/// One second of samples (stereo).
const SECOND: u64 = RATE as u64 * 2;
/// A 3-second sample file; codec delay/padding is less than `SLACK`.
const TRACK: u64 = 3 * SECOND;
const SLACK: u64 = 10_000;
const RING_SAMPLES: u64 = SECOND * RING.as_millis() as u64 / 1000;

struct Device {
    sinks: Sender<Sink>,
    player: Option<Player>,
    /// The atomics of the last opened stream (readable after it closes too).
    shared: Arc<Shared>,
    stream: u64,
    clock: Arc<PositionClock>,
}

struct TestOutput(Rc<RefCell<Device>>);

impl Output for TestOutput {
    fn set_device(&mut self, _: Option<String>) {}
    fn set_equalizer(&mut self, _: Option<[i8; 10]>) {}
    fn open(&mut self, stream: u64, clock: &Arc<PositionClock>) -> bool {
        let (player, sink) = ring(RATE, 2, clock);
        let mut device = self.0.borrow_mut();
        device.stream = stream;
        device.shared = sink.shared.clone();
        device.clock = clock.clone();
        device.player = Some(player);
        device.sinks.send(sink).is_ok()
    }
    fn close(&mut self) {
        self.0.borrow_mut().player = None;
    }
    fn set_paused(&mut self, paused: bool) {
        self.0.borrow().shared.set_paused(paused);
    }
    fn set_volume(&mut self, volume: f32) {
        self.0.borrow().shared.set_volume(volume);
    }
    fn set_replay_gain(&mut self, mode: ReplayGain) {
        self.0.borrow().shared.set_replay_gain(mode);
    }
    fn set_fade(&mut self, fade: Duration) {
        self.0.borrow().shared.set_fade(fade);
    }
    fn is_drained(&self) -> bool {
        self.0.borrow().shared.is_drained()
    }
}

struct Rig {
    c: Controller<TestOutput>,
    device: Rc<RefCell<Device>>,
    inbox: Receiver<Msg>,
    decoder: JoinHandle<()>,
    events: Receiver<Event>,
    /// The last `Event::Player`.
    player: Option<PlayerSnapshot>,
    /// Track changes: (track, samples read from the ring up to that moment).
    tracks: Vec<(u32, u64)>,
    errors: Vec<PlayerError>,
    /// The callback is running.
    pumping: bool,
    /// Samples the callback asks for on each step of the loop.
    buffer: usize,
    /// Wait after each step.
    pace: Duration,
    /// The callback waits for the decoder instead of the clock: see `callback_may_run`.
    lockstep: bool,
    /// `written` as last seen, and since when it has not changed.
    last_write: (u64, Instant),
}

impl Rig {
    /// A library from the given files; `TrackId` = position in the list.
    fn new(files: &[&str]) -> Self {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
        Self::at(files.iter().map(|name| dir.join(name)).collect())
    }

    fn at(files: Vec<PathBuf>) -> Self {
        let (msgs, inbox) = channel();
        let (events_tx, events) = channel();
        let (tasks, decoder_tasks) = channel();
        let (sinks, decoder_sinks) = channel();
        let decoder = thread::spawn(move || decoder::run(decoder_tasks, decoder_sinks, msgs));
        let device = Rc::new(RefCell::new(Device {
            sinks,
            player: None,
            shared: Arc::default(),
            stream: 0,
            clock: Arc::default(),
        }));
        let mut c = Controller::new(
            TestOutput(device.clone()),
            tasks,
            channel().0,
            events_tx,
            Arc::new(|| {}),
        );
        let tracks = (0..).zip(files).map(|(id, path)| Track {
            id: TrackId(id),
            path,
            title: None,
            artist: None,
            album_artist: None,
            album: None,
            genre: None,
            year: None,
            disc: None,
            number: None,
            duration: None,
            added: SystemTime::UNIX_EPOCH,
        });
        c.handle(Msg::Library(Arc::new(Library::new(tracks.collect()))));
        Self {
            c,
            device,
            inbox,
            decoder,
            events,
            player: None,
            tracks: Vec::new(),
            errors: Vec::new(),
            pumping: true,
            buffer: SECOND as usize / 20,
            pace: Duration::ZERO,
            lockstep: false,
            last_write: (0, Instant::now()),
        }
    }

    fn send(&mut self, command: Command) {
        self.c.handle(Msg::Command(command));
        self.collect();
    }

    fn play(&mut self, len: u32) {
        let tracks = (0..len).map(TrackId).collect();
        self.send(Command::PlayFrom { tracks, index: 0 });
    }

    fn collect(&mut self) {
        let events: Vec<Event> = self.events.try_iter().collect();
        for event in events {
            match event {
                Event::Player(snapshot) => {
                    if let Some(TrackId(id)) = snapshot.track
                        && self.tracks.last().is_none_or(|&(last, _)| last != id)
                    {
                        self.tracks.push((id, self.read()));
                    }
                    self.player = Some(snapshot);
                }
                Event::Error(error) => self.errors.push(error),
                _ => {}
            }
        }
    }

    /// The engine loop + callback, until `done` is true. Fails when the audio stops
    /// moving, not when it is slow: in lockstep a loaded machine plays slower than
    /// real time.
    fn run_until(&mut self, done: impl Fn(&Self) -> bool) {
        let started = Instant::now();
        let mut moved = (self.counters(), started);
        let mut buffer = vec![0.0f32; self.buffer];
        while !done(self) {
            let counters = self.counters();
            if counters != moved.0 {
                moved = (counters, Instant::now());
            }
            assert!(
                // The total limit ends a run whose audio moves forever.
                moved.1.elapsed() < Duration::from_secs(20)
                    && started.elapsed() < Duration::from_secs(120),
                "stuck: (read, written) {counters:?} {:?} {:?} {:?}",
                self.player.as_ref().map(|p| p.state),
                self.tracks,
                self.errors
            );
            if let Ok(msg) = self.inbox.recv_timeout(Duration::from_millis(1)) {
                self.c.handle(msg);
            }
            if self.pumping
                && self.callback_may_run()
                && let Some(player) = &mut self.device.borrow_mut().player
            {
                player.fill(&mut buffer);
            }
            self.c.tick();
            self.collect();
            thread::sleep(self.pace);
        }
    }

    /// With `lockstep` the callback reads only from a full ring, so a decoder that is
    /// slow for a moment is never outrun. A pending flush needs the callback, and a
    /// decoder that has written nothing for a while has nothing more to write.
    fn callback_may_run(&mut self) -> bool {
        if !self.lockstep {
            return true;
        }
        let shared = self.device.borrow().shared.clone();
        let written = shared.written.load(Ordering::Acquire);
        if written != self.last_write.0 {
            self.last_write = (written, Instant::now());
        }
        self.buffered() >= RING_SAMPLES
            || !shared.is_flushed()
            || self.last_write.1.elapsed() > Duration::from_millis(500)
    }

    fn is(&self, state: PlaybackState) -> bool {
        self.player.as_ref().is_some_and(|p| p.state == state)
    }

    fn counters(&self) -> (u64, u64) {
        let written = self.device.borrow().shared.written.load(Ordering::Acquire);
        (self.read(), written)
    }

    fn read(&self) -> u64 {
        self.device.borrow().shared.read.load(Ordering::Acquire)
    }

    fn buffered(&self) -> u64 {
        let written = self.device.borrow().shared.written.load(Ordering::Acquire);
        written.saturating_sub(self.read())
    }

    fn position(&self) -> Duration {
        self.device.borrow().clock.get()
    }

    fn device_error(&mut self) {
        let stream = self.device.borrow().stream;
        self.c.handle(Msg::DeviceError { stream });
        self.collect();
    }

    /// Checks that the decoder is not stuck in any wait.
    fn close(self) {
        drop(self.c);
        self.decoder.join().unwrap();
    }
}

#[test]
fn next_track_follows_without_a_gap() {
    let mut rig = Rig::new(&["sine.flac", "sine.m4a"]);
    rig.play(2);
    rig.run_until(|r| r.is(Stopped));

    let [(0, _), (1, first)] = rig.tracks[..] else {
        panic!("{:?}", rig.tracks);
    };
    // The UI switches to the second track when the end of the first is in the ring (at most 300 ms).
    assert!(first + SECOND * 3 / 10 + SLACK >= TRACK, "{first}");
    assert!(first <= TRACK + SLACK, "{first}");
    assert!(rig.read().abs_diff(2 * TRACK) < 2 * SLACK, "{}", rig.read());
    assert!(rig.errors.is_empty());
    rig.close();
}

#[test]
fn broken_file_is_skipped() {
    let mut rig = Rig::new(&["sine.flac", "missing.mp3", "sine.mp3"]);
    rig.play(3);
    rig.run_until(|r| r.is(Stopped));

    assert_eq!(rig.errors, [PlayerError::File(TrackId(1))]);
    assert!(matches!(rig.tracks[..], [(0, _), (1, _), (2, _)]));
    assert!(rig.read().abs_diff(2 * TRACK) < 2 * SLACK, "{}", rig.read());
    rig.close();
}

#[test]
fn only_broken_files_do_not_loop_forever() {
    let mut rig = Rig::new(&["missing1.mp3", "missing2.flac"]);
    rig.send(Command::SetRepeat(Repeat::All));
    rig.play(2);
    rig.run_until(|r| r.is(Stopped));

    assert_eq!(
        rig.errors,
        [PlayerError::File(TrackId(0)), PlayerError::AllFailed]
    );
    // Nothing comes from the decoder after stopping.
    assert!(rig.inbox.recv_timeout(Duration::from_millis(100)).is_err());
    rig.close();
}

#[test]
fn recovers_from_a_device_lost_mid_track() {
    let mut rig = Rig::new(&["sine.flac"]);
    rig.play(1);
    rig.run_until(|r| r.position() >= Duration::from_secs(1));
    // The callback goes quiet, the ring fills, the decoder waits for space.
    rig.pumping = false;
    rig.run_until(|r| r.buffered() > SECOND / 4);
    let position = rig.position();

    rig.device_error();
    assert!(rig.is(Paused));
    assert_eq!(rig.errors, [PlayerError::Device]);
    assert!(rig.device.borrow().player.is_none(), "stream not closed");
    assert_eq!(rig.position(), position);

    rig.send(Command::Toggle);
    assert!(rig.is(Playing));
    rig.pumping = true;
    rig.run_until(|r| r.is(Stopped));
    // The new ring played only the remaining part; the track did not restart.
    let rest = TRACK - (position.as_secs_f64() * SECOND as f64) as u64;
    assert!(rig.read().abs_diff(rest) < SLACK, "{} {rest}", rig.read());
    rig.close();
}

#[test]
fn recovers_from_a_device_lost_before_the_flush_ack() {
    let mut rig = Rig::new(&["sine.flac"]);
    rig.pumping = false;
    rig.play(1);
    // The decoder sends `Ready` and waits for the callback's acknowledgement.
    rig.run_until(|r| r.is(Playing));

    rig.device_error();
    assert!(rig.is(Paused));
    rig.send(Command::Toggle);
    rig.pumping = true;
    rig.run_until(|r| r.is(Stopped));
    assert!(rig.read().abs_diff(TRACK) < SLACK, "{}", rig.read());
    rig.close();
}

/// Crossfade tests: if the callback outruns the decoder, the end held for the
/// transition goes into the ring and the tracks no longer overlap. So it moves in
/// lockstep, 20 ms at a time: less than one packet, so the held end grows back.
fn fading(files: &[&str], fade: Duration) -> Rig {
    let mut rig = Rig::new(files);
    rig.buffer = SECOND as usize / 50;
    rig.lockstep = true;
    rig.send(Command::SetCrossfade(fade));
    rig
}

#[test]
fn crossfade_overlaps_the_tracks() {
    let mut rig = fading(&["sine.flac", "sine.m4a"], Duration::from_secs(1));
    rig.play(2);
    rig.run_until(|r| r.tracks.len() == 2);
    // The transition starts in the last second of the first track.
    let first = rig.tracks[1].1;
    assert!(first.abs_diff(TRACK - SECOND) < SECOND / 2, "{first}");
    // The position counts from the start of the second track.
    rig.run_until(|r| r.read() > TRACK - SECOND + SECOND / 2);
    let position = rig.position();
    assert!(position < Duration::from_secs(1), "{position:?}");
    rig.run_until(|r| r.is(Stopped));

    let total = rig.read();
    assert!(total.abs_diff(2 * TRACK - SECOND) < SECOND / 4, "{total}");
    assert!(rig.errors.is_empty());
    rig.close();
}

#[test]
fn crossfade_is_at_most_half_of_a_short_track() {
    let mut rig = fading(&["sine.flac", "sine.flac"], Duration::from_secs(12));
    rig.play(2);
    rig.run_until(|r| r.is(Stopped));
    let total = rig.read();
    assert!(
        total.abs_diff(2 * TRACK - TRACK / 2) < SECOND / 4,
        "{total}"
    );
    rig.close();
}

#[test]
fn broken_file_after_a_crossfade_keeps_the_ending() {
    let mut rig = fading(&["sine.flac", "missing.mp3"], Duration::from_secs(1));
    rig.play(2);
    rig.run_until(|r| r.is(Stopped));
    assert_eq!(rig.errors, [PlayerError::File(TrackId(1))]);
    // The held end is played in full.
    let total = rig.read();
    assert!(total.abs_diff(TRACK) < SLACK, "{total}");
    rig.close();
}

#[test]
fn skipping_during_a_crossfade_starts_the_next_track_clean() {
    let mut rig = fading(
        &["sine.flac", "sine.m4a", "sine.mp3"],
        Duration::from_secs(1),
    );
    rig.play(3);
    rig.run_until(|r| r.tracks.len() == 2);
    rig.send(Command::Next);
    let before = rig.read();
    rig.run_until(|r| r.is(Stopped));
    assert!(matches!(rig.tracks[..], [(0, _), (1, _), (2, _)]));
    // There is no new ring: the old audio is dropped and the third track played in full.
    assert!(
        rig.read() - before >= TRACK - SLACK,
        "{}",
        rig.read() - before
    );
    rig.close();
}

#[test]
fn repeat_one_crossfades_into_itself() {
    let mut rig = fading(&["sine.flac"], Duration::from_secs(1));
    rig.send(Command::SetRepeat(Repeat::One));
    rig.play(1);
    rig.run_until(|r| r.position() >= Duration::from_millis(1500));
    // The position counts from the start again, the track does not change.
    rig.run_until(|r| r.position() < Duration::from_secs(1));
    rig.run_until(|r| r.position() >= Duration::from_millis(500));
    assert!(rig.is(Playing));
    assert!(matches!(rig.tracks[..], [(0, _)]));
    assert!(rig.errors.is_empty());
    rig.close();
}

#[test]
fn pause_and_resume_during_a_crossfade() {
    let mut rig = fading(&["sine.flac", "sine.m4a"], Duration::from_secs(1));
    rig.play(2);
    rig.run_until(|r| r.tracks.len() == 2);
    rig.send(Command::Toggle);
    let paused = rig.read();
    let steps = std::cell::Cell::new(0);
    rig.run_until(|_| steps.replace(steps.get() + 1) > 20);
    steps.set(0);
    assert!(rig.is(Paused));
    assert_eq!(rig.read(), paused);

    rig.send(Command::Toggle);
    rig.run_until(|r| r.is(Stopped));
    let total = rig.read();
    assert!(total.abs_diff(2 * TRACK - SECOND) < SECOND / 4, "{total}");
    rig.close();
}

#[test]
fn seek_during_a_crossfade_lands_in_the_new_track() {
    let mut rig = fading(&["sine.flac", "sine.m4a"], Duration::from_secs(1));
    rig.play(2);
    rig.run_until(|r| r.tracks.len() == 2);
    rig.send(Command::Seek(Duration::from_secs(2)));
    let before = rig.read();
    // If the old mark remained, the clock would jump back to zero.
    let mut lowest = Duration::MAX;
    while !rig.is(Stopped) {
        let read = rig.read();
        rig.run_until(|r| r.read() > read || r.is(Stopped));
        if !rig.is(Stopped) {
            lowest = lowest.min(rig.position());
        }
    }
    assert!(lowest >= Duration::from_secs(2), "{lowest:?}");
    let rest = rig.read() - before;
    assert!(rest.abs_diff(SECOND) < SECOND / 2, "{rest}");
    rig.close();
}

#[test]
fn gapless_resets_the_clock_at_the_boundary() {
    let mut rig = Rig::new(&["sine.flac", "sine.m4a"]);
    rig.pace = Duration::from_millis(1);
    rig.play(2);
    rig.run_until(|r| r.tracks.len() == 2);
    rig.run_until(|r| r.read() > TRACK + SECOND / 2);
    let position = rig.position();
    assert!(position < Duration::from_secs(1), "{position:?}");
    rig.send(Command::Seek(Duration::from_secs(2)));
    rig.run_until(|r| r.is(Stopped));
    assert!(rig.errors.is_empty());
    rig.close();
}

#[test]
fn broken_next_file_does_not_cut_a_gapless_ending() {
    let mut rig = Rig::new(&["sine.flac", "missing.mp3"]);
    rig.play(2);
    rig.run_until(|r| r.is(Stopped));
    assert_eq!(rig.errors, [PlayerError::File(TrackId(1))]);
    let total = rig.read();
    assert!(total.abs_diff(TRACK) < SLACK, "{total}");
    rig.close();
}

/// With a real clock (the callback writes it): each track counts once for both transition types.
#[test]
fn every_track_heard_through_is_counted_once() {
    for fade in [0, 1] {
        let mut rig = fading(&["sine.mp3", "sine.flac"], Duration::from_secs(fade));
        rig.play(2);
        rig.run_until(|rig| rig.is(Stopped));
        let counts: Vec<u32> = rig.c.plays.snapshot().iter().map(|p| p.1).collect();
        assert_eq!(counts, [1, 1], "crossfade: {fade}");
    }
}

/// Real decoder + ring + callback: the current track is heard to the end, nothing
/// of the next one is read.
#[test]
fn end_of_track_lets_nothing_of_the_next_track_through() {
    for (gapless, fade) in [(true, 0), (true, 1), (false, 0)] {
        let mut rig = fading(&["sine.flac", "sine.m4a"], Duration::from_secs(fade));
        rig.send(Command::SetGapless(gapless));
        rig.send(Command::SetSleep(Sleep::EndOfTrack));
        rig.play(2);
        rig.run_until(|r| r.is(Paused));
        // The next track is loaded and written to the ring, but not read.
        let steps = std::cell::Cell::new(0);
        rig.run_until(|_| steps.replace(steps.get() + 1) > 50);

        let case = format!("gapless {gapless}, fade {fade}");
        assert!(rig.read().abs_diff(TRACK) < SLACK, "{case}: {}", rig.read());
        assert_eq!(rig.position(), Duration::ZERO, "{case}");
        assert!(matches!(rig.tracks[..], [(0, _), (1, _)]), "{case}");
        assert!(rig.errors.is_empty(), "{case}");
        rig.close();
    }
}

/// Tags of the playing file and of the one opened for gapless are written: audio is not interrupted.
#[test]
fn tags_are_written_while_the_tracks_play() {
    let dir = std::env::temp_dir().join(format!("musiq-tags-play-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let files: Vec<PathBuf> = ["sine.flac", "sine.mp3"]
        .iter()
        .map(|name| {
            let to = dir.join(name);
            std::fs::copy(crate::testing::fixture(name), &to).unwrap();
            to
        })
        .collect();
    let mut rig = Rig::at(files.clone());
    rig.play(2);
    rig.run_until(|r| r.read() > SECOND / 2);
    let edit = TagEdit {
        title: Some("Çalınarkən".into()),
        ..TagEdit::default()
    };
    for file in &files {
        crate::library::tags::write(file, &edit).unwrap();
    }
    rig.run_until(|r| r.is(Stopped));
    assert!(rig.errors.is_empty(), "{:?}", rig.errors);
    assert_eq!(rig.tracks.len(), 2);
    rig.close();
    std::fs::remove_dir_all(dir).unwrap();
}
