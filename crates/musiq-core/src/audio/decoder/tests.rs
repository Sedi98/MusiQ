//! Tests without a device: the sample files are a 3-second 440 Hz, 48 kHz stereo
//! sine (amplitude 0.2).

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::channel;

use rtrb::{Consumer, RingBuffer};

use super::*;
use crate::api::ReplayGain;
use crate::audio::Shared;
use crate::testing::{SINES, fixture};

const RATE: u32 = 48_000;

fn sink(capacity: usize, channels: usize) -> (Sink, Consumer<f32>) {
    let (producer, consumer) = RingBuffer::new(capacity);
    let sink = Sink {
        producer,
        shared: Arc::new(Shared::default()),
        rate: RATE,
        channels,
        equalizer: Default::default(),
    };
    (sink, consumer)
}

#[test]
fn decodes_every_format() {
    for name in SINES {
        let (mut sink, mut consumer) = sink(RATE as usize * 2 * 4, 2);
        let (_tasks_tx, tasks) = channel();
        let (msgs, inbox) = channel();
        let end = play(
            7,
            &fixture(name),
            Duration::ZERO,
            &mut sink,
            &mut Buffers::default(),
            &tasks,
            &msgs,
        );
        assert!(matches!(end, Some(End::Done)), "{name}");

        let Ok(Msg::Ready {
            job: 7,
            duration: Some(duration),
        }) = inbox.try_recv()
        else {
            panic!("{name}: no Ready");
        };
        assert!(
            (duration.as_secs_f64() - 3.0).abs() < 0.1,
            "{name}: {duration:?}"
        );
        assert!(
            matches!(inbox.try_recv(), Ok(Msg::Ending { job: 7 })),
            "{name}"
        );

        let samples = consumer.slots();
        // Codec delay/padding must not exceed a few packets.
        assert!(
            samples.abs_diff(RATE as usize * 2 * 3) < 2 * 5_000,
            "{name}: {samples}"
        );
        assert_eq!(
            sink.shared.written.load(Ordering::Relaxed),
            samples as u64,
            "{name}"
        );
        let peak = std::iter::from_fn(|| consumer.pop().ok()).fold(0.0f32, |p, s| p.max(s.abs()));
        assert!((0.15..0.3).contains(&peak), "{name}: peak {peak}");
    }
}

#[test]
fn unreadable_files_fail() {
    let (sink, _consumer) = sink(1024, 2);
    let (tasks_tx, tasks) = channel();
    let (sinks_tx, sinks) = channel();
    let (msgs, inbox) = channel();
    assert!(sinks_tx.send(sink).is_ok());
    let paths = [fixture("missing.mp3"), fixture("../../Cargo.toml")];
    for (job, path) in paths.into_iter().enumerate() {
        tasks_tx
            .send(DecoderTask::Play {
                job: job as u64,
                path,
                position: Duration::ZERO,
                measured: Gains::default(),
            })
            .unwrap();
    }
    drop(tasks_tx);
    run(tasks, sinks, msgs);
    for expected in 0..2 {
        assert!(matches!(inbox.try_recv(), Ok(Msg::Failed { job }) if job == expected));
    }
}

#[test]
fn new_task_interrupts_a_full_ring() {
    let (mut sink, consumer) = sink(512, 2);
    let (tasks_tx, tasks) = channel();
    tasks_tx.send(DecoderTask::Stop).unwrap();
    assert!(matches!(
        push(&mut sink, &mut VecDeque::from(vec![0.0; 2048]), 0, &tasks),
        Some(End::Next(DecoderTask::Stop))
    ));
    // Only as much as there was free space was written before the interruption.
    assert_eq!(consumer.slots(), 512);
}

#[test]
fn channels_are_mapped_to_the_device() {
    let mut out = Vec::new();
    map_channels(&[1.0, 2.0], 1, 2, &mut out);
    assert_eq!(out, [1.0, 1.0, 2.0, 2.0]);
    map_channels(&[1.0, 3.0], 2, 1, &mut out);
    assert_eq!(out, [2.0]);
    map_channels(&[1.0, 2.0], 2, 4, &mut out);
    assert_eq!(out, [1.0, 2.0, 0.0, 0.0]);
}

/// Decodes the file from `position` to the end.
fn decode_from(name: &str, position: Duration) -> Vec<f32> {
    let (mut sink, mut consumer) = sink(RATE as usize * 2 * 4, 2);
    let (_tasks_tx, tasks) = channel();
    let (msgs, inbox) = channel();
    let end = play(
        1,
        &fixture(name),
        position,
        &mut sink,
        &mut Buffers::default(),
        &tasks,
        &msgs,
    );
    assert!(matches!(end, Some(End::Done)), "{name} {position:?}");
    assert!(matches!(inbox.try_recv(), Ok(Msg::Ready { job: 1, .. })));
    assert!(matches!(inbox.try_recv(), Ok(Msg::Ending { job: 1 })));
    std::iter::from_fn(|| consumer.pop().ok()).collect()
}

#[test]
fn seek_starts_exactly_at_the_position() {
    for name in SINES {
        let full = decode_from(name, Duration::ZERO);
        let tail = decode_from(name, Duration::from_millis(1234));
        let skipped = RATE as usize * 1234 / 1000 * 2;
        assert_eq!(tail.len(), full.len() - skipped, "{name}");
        // The codec "warming up" after a seek may differ in the first packets.
        let settled = 2 * 4096;
        let difference = tail[settled..]
            .iter()
            .zip(&full[skipped + settled..])
            .fold(0.0f32, |d, (a, b)| d.max((a - b).abs()));
        assert!(difference < 0.01, "{name}: {difference}");
    }
}

#[test]
fn seek_to_the_end_finishes_without_failing() {
    for name in SINES {
        for millis in [2_990, 2_999, 3000, 60_000] {
            let rest = decode_from(name, Duration::from_millis(millis));
            assert!(rest.len() < 2 * 5_000, "{name} {millis}: {}", rest.len());
        }
    }
}

#[test]
fn resamples_to_the_device_rate() {
    let (out, _) = play_joined(&[fixture("sine.flac")], 44_100);
    assert_eq!(out.len(), 44_100 * 3);
    let peak = out.iter().fold(0.0f32, |p, s| p.max(s.abs()));
    assert!((0.15..0.3).contains(&peak), "peak {peak}");
}

#[test]
fn waits_for_the_callback_before_writing() {
    let (sink, consumer) = sink(1 << 20, 2);
    let shared = sink.shared.clone();
    let (tasks_tx, tasks) = channel();
    let (sinks_tx, sinks) = channel();
    let (msgs, inbox) = channel();
    assert!(sinks_tx.send(sink).is_ok());
    let decoder = std::thread::spawn(move || run(tasks, sinks, msgs));
    let play = |job| DecoderTask::Play {
        job,
        path: fixture("sine.flac"),
        position: Duration::from_secs(1),
        measured: Gains::default(),
    };

    tasks_tx.send(play(1)).unwrap();
    let wait = Duration::from_secs(5);
    assert!(matches!(
        inbox.recv_timeout(wait),
        Ok(Msg::Ready { job: 1, .. })
    ));
    std::thread::sleep(Duration::from_millis(30));
    assert_eq!(consumer.slots(), 0);
    assert_eq!(shared.base_micros.load(Ordering::Relaxed), 1_000_000);

    // A new task interrupts while the acknowledgement is being awaited.
    tasks_tx.send(play(2)).unwrap();
    assert!(matches!(
        inbox.recv_timeout(wait),
        Ok(Msg::Ready { job: 2, .. })
    ));
    assert_eq!(consumer.slots(), 0);

    let generation = shared.generation.load(Ordering::Acquire);
    shared.acked.store(generation, Ordering::Release);
    assert!(matches!(
        inbox.recv_timeout(wait),
        Ok(Msg::Ending { job: 2 })
    ));
    assert_eq!(consumer.slots(), RATE as usize * 2 * 2);

    drop(tasks_tx);
    decoder.join().unwrap();
}

#[test]
fn crossfade_keeps_the_power_constant() {
    let mut outgoing = VecDeque::from(vec![0.5f32; 100]);
    let (mut held, mut done) = (VecDeque::new(), 0);
    mix(&mut outgoing, &mut held, &[0.0; 100], 1, &mut done, 100);
    let fall: Vec<f32> = held.iter().map(|s| s / 0.5).collect();
    let mut outgoing = VecDeque::from(vec![0.0f32; 100]);
    let (mut held, mut done) = (VecDeque::new(), 0);
    mix(&mut outgoing, &mut held, &[0.5; 101], 1, &mut done, 100);
    // After the transition the new track passes through unchanged.
    assert_eq!(held[100], 0.5);
    for (fall, rise) in fall.iter().zip(held.iter().map(|s| s / 0.5)) {
        assert!((fall * fall + rise * rise - 1.0).abs() < 1e-5);
    }
}

#[test]
fn partial_writes_keep_whole_frames() {
    let (mut sink, mut consumer) = sink(6 * 4, 6);
    let (_tasks_tx, tasks) = channel();
    // The ring's wrap-around point falls in the middle of a frame.
    let mut held = VecDeque::with_capacity(64);
    held.extend([0.0; 61]);
    held.drain(..60);
    held.extend((0..60).map(|n| (n % 6) as f32));
    held.drain(..1);
    assert_ne!(held.as_slices().0.len() % 6, 0);
    let keep = held.len() - 6;
    let mut out = Vec::new();
    while !held.is_empty() {
        let limit = keep.min(held.len() - 6);
        assert!(push(&mut sink, &mut held, limit, &tasks).is_none());
        assert_eq!(held.len() % 6, 0);
        out.extend(std::iter::from_fn(|| consumer.pop().ok()));
    }
    let expected: Vec<f32> = (0..60).map(|n| (n % 6) as f32).collect();
    assert_eq!(out, expected);
}

#[test]
fn a_crossfade_keeps_the_channel_order() {
    // A stereo file on a 6-channel device: only the first two channels may have sound.
    let (sink, mut consumer) = sink(6 * 1000, 6);
    let shared = sink.shared.clone();
    shared.set_fade(Duration::from_secs(1));
    let (tasks_tx, tasks) = channel();
    let (sinks_tx, sinks) = channel();
    let (msgs, inbox) = channel();
    assert!(sinks_tx.send(sink).is_ok());
    let decoder = std::thread::spawn(move || run(tasks, sinks, msgs));
    let path = fixture("sine.flac");
    tasks_tx
        .send(DecoderTask::Play {
            job: 1,
            path: path.clone(),
            position: Duration::ZERO,
            measured: Gains::default(),
        })
        .unwrap();

    let mut out = Vec::new();
    let mut joined = false;
    loop {
        let generation = shared.generation.load(Ordering::Acquire);
        shared.acked.store(generation, Ordering::Release);
        let count = consumer.slots().min(6 * 960);
        out.extend(std::iter::from_fn(|| consumer.pop().ok()).take(count));
        shared.read.fetch_add(count as u64, Ordering::Release);
        match inbox.try_recv() {
            Ok(Msg::Ending { .. }) if !joined => {
                joined = true;
                let path = path.clone();
                tasks_tx
                    .send(DecoderTask::Join {
                        job: 2,
                        path,
                        measured: Gains::default(),
                    })
                    .unwrap();
            }
            Ok(Msg::Ending { .. }) => tasks_tx.send(DecoderTask::Drain).unwrap(),
            Ok(Msg::Finished { .. }) => break,
            Ok(Msg::Ready { .. }) | Err(_) => {}
            Ok(other) => panic!("{other:?}"),
        }
        std::thread::sleep(Duration::from_millis(4));
    }
    out.extend(std::iter::from_fn(|| consumer.pop().ok()));
    drop(tasks_tx);
    decoder.join().unwrap();

    assert!(joined);
    assert_eq!(out.len() % 6, 0);
    assert!(out.len() < 6 * 6 * RATE as usize, "not mixed");
    for frame in out.chunks(6) {
        assert_eq!(frame[2..], [0.0; 4]);
        assert_eq!(frame[0], frame[1]);
    }
}

/// Drains `run` in place of the callback: `paths` are `Join`ed one after another. Mono output.
fn play_joined(paths: &[PathBuf], rate: u32) -> (Vec<f32>, u64) {
    play_joined_with(paths, rate, 0)
}

fn play_joined_with(paths: &[PathBuf], rate: u32, equalizer: u64) -> (Vec<f32>, u64) {
    let (mut sink, mut consumer) = sink(4800, 1);
    sink.rate = rate;
    sink.shared.set_equalizer(equalizer);
    let shared = sink.shared.clone();
    let (tasks_tx, tasks) = channel();
    let (sinks_tx, sinks) = channel();
    let (msgs, inbox) = channel();
    assert!(sinks_tx.send(sink).is_ok());
    let decoder = std::thread::spawn(move || run(tasks, sinks, msgs));
    let mut rest = paths.iter().cloned();
    let path = rest.next().unwrap();
    let position = Duration::ZERO;
    tasks_tx
        .send(DecoderTask::Play {
            job: 1,
            path,
            position,
            measured: Gains::default(),
        })
        .unwrap();

    let (mut out, mut job, mut mark) = (Vec::new(), 1, 0);
    loop {
        let generation = shared.generation.load(Ordering::Acquire);
        shared.acked.store(generation, Ordering::Release);
        let before = out.len();
        out.extend(std::iter::from_fn(|| consumer.pop().ok()));
        let count = (out.len() - before) as u64;
        shared.read.fetch_add(count, Ordering::Release);
        mark = mark.max(shared.switch_at.load(Ordering::Acquire));
        match inbox.recv_timeout(Duration::from_millis(1)) {
            Ok(Msg::Ending { .. }) => match rest.next() {
                Some(path) => {
                    job += 1;
                    tasks_tx
                        .send(DecoderTask::Join {
                            job,
                            path,
                            measured: Gains::default(),
                        })
                        .unwrap();
                }
                None => tasks_tx.send(DecoderTask::Drain).unwrap(),
            },
            Ok(Msg::Finished { .. }) => break,
            Ok(Msg::Ready { .. }) | Err(RecvTimeoutError::Timeout) => {}
            other => panic!("{other:?}"),
        }
    }
    out.extend(std::iter::from_fn(|| consumer.pop().ok()));
    drop(tasks_tx);
    decoder.join().unwrap();
    (out, mark)
}

#[test]
fn joined_tracks_are_one_continuous_sine() {
    // A 3 s file holds a whole number of periods: two copies make one 6 s sine.
    for rate in [48_000, 44_100] {
        // Formats without extra codec samples.
        for name in [
            "sine.flac",
            "sine.ogg",
            "sine.opus",
            "sine-alac.m4a",
            "sine.wav",
            "sine.aiff",
        ] {
            let path = fixture(name);
            let (out, mark) = play_joined(&[path.clone(), path], rate);
            assert_eq!(out.len(), rate as usize * 6, "{rate}");
            let boundary = rate as usize * 3;
            assert!((mark as usize).abs_diff(boundary) <= 1, "{rate}: {mark}");
            let peak = out.iter().fold(0.0f32, |p, s| p.max(s.abs()));
            for (i, sample) in out.iter().enumerate().skip(boundary - 2000).take(4000) {
                let angle = std::f32::consts::TAU * 440.0 * i as f32 / rate as f32;
                let error = (sample - peak * angle.sin()).abs();
                assert!(error < 0.01, "{name} {rate} {i}: {error}");
            }
        }
    }
}

/// A copy of `sine.m4a` with an `iTunSMPB` tag.
fn tagged_m4a(name: &str, delay: u32, padding: u32, count: u32) -> PathBuf {
    use lofty::config::WriteOptions;
    use lofty::file::AudioFile;
    use lofty::mp4::{Atom, AtomData, AtomIdent, Ilst, Mp4File};

    let path = std::env::temp_dir().join(format!("musiq-{name}-{}.m4a", std::process::id()));
    std::fs::copy(fixture("sine.m4a"), &path).unwrap();
    let mut file = std::fs::File::open(&path).unwrap();
    let mut mp4 = Mp4File::read_from(&mut file, Default::default()).unwrap();
    let mut ilst = mp4.ilst().cloned().unwrap_or_else(Ilst::default);
    let value = format!(" 00000000 {delay:08X} {padding:08X} {count:016X}");
    ilst.insert(Atom::new(
        AtomIdent::Freeform {
            mean: "com.apple.iTunes".into(),
            name: "iTunSMPB".into(),
        },
        AtomData::UTF8(value),
    ));
    mp4.set_ilst(ilst);
    mp4.save_to_path(&path, WriteOptions::default()).unwrap();
    path
}

#[test]
fn m4a_is_trimmed_by_its_itunes_tag() {
    let untrimmed = decode_from("sine.m4a", Duration::ZERO);
    let frames = untrimmed.len() / 2;
    let (delay, count) = (1024, frames - 1024 - 500);
    let path = tagged_m4a("trim", delay as u32, 500, count as u32);
    let name = path.to_str().unwrap();
    let full = decode_from(name, Duration::ZERO);
    assert_eq!(full, untrimmed[delay * 2..(delay + count) * 2]);
    // Seek is also counted within the trimmed audio.
    let tail = decode_from(name, Duration::from_secs(1));
    assert_eq!(tail.len(), full.len() - 2 * RATE as usize);
    std::fs::remove_file(path).unwrap();

    // A tag that does not fit the length is ignored.
    let path = tagged_m4a("broken", 1024, 500, 100);
    let ignored = decode_from(path.to_str().unwrap(), Duration::ZERO);
    assert_eq!(ignored.len(), untrimmed.len());
    std::fs::remove_file(path).unwrap();
}

/// A copy of a sample file with ReplayGain tags.
fn gained(source: &str, name: &str, tags: &[(lofty::tag::ItemKey, &str)]) -> PathBuf {
    use lofty::config::WriteOptions;
    use lofty::file::TaggedFileExt;
    use lofty::tag::{Tag, TagExt};

    let extension = source.rsplit('.').next().unwrap();
    let file = format!("musiq-gain-{name}-{}.{extension}", std::process::id());
    let path = std::env::temp_dir().join(file);
    std::fs::copy(fixture(source), &path).unwrap();
    let kind = lofty::read_from_path(&path).unwrap().primary_tag_type();
    let mut tag = Tag::new(kind);
    for (key, value) in tags {
        assert!(tag.insert_text(*key, (*value).to_owned()), "{key:?}");
    }
    tag.save_to_path(&path, WriteOptions::default()).unwrap();
    path
}

/// Peak of the file decoded in the given mode.
fn peak(path: &Path, mode: ReplayGain) -> f32 {
    let (mut sink, mut consumer) = sink(RATE as usize * 2 * 4, 2);
    sink.shared.set_replay_gain(mode);
    let (_tasks_tx, tasks) = channel();
    let (msgs, _inbox) = channel();
    let buffers = &mut Buffers::default();
    let end = play(1, path, Duration::ZERO, &mut sink, buffers, &tasks, &msgs);
    assert!(matches!(end, Some(End::Done)));
    std::iter::from_fn(|| consumer.pop().ok()).fold(0.0f32, |p, s| p.max(s.abs()))
}

#[test]
fn opus_r128_gain_is_relative_to_replay_gain_level() {
    // -11 dB relative to -23 LUFS: -6 dB for our -18 LUFS.
    let path = gained("sine.opus", "r128", &[]);
    let mut tag = lofty::ogg::tag::VorbisComments::default();
    tag.push("R128_TRACK_GAIN".to_owned(), "-2821".to_owned());
    lofty::tag::TagExt::save_to_path(&tag, &path, lofty::config::WriteOptions::default()).unwrap();
    let plain = peak(&fixture("sine.opus"), ReplayGain::Track);
    let got = peak(&path, ReplayGain::Track);
    let factor = 10f32.powf((-2821.0 / 256.0 + 5.0) / 20.0);
    assert!((got - plain * factor).abs() < 0.01, "{got} {plain}");
    std::fs::remove_file(path).unwrap();
}

#[test]
fn replay_gain_scales_every_format() {
    use lofty::tag::ItemKey;
    // `symphonia` does not read the ID3 tag in WAV: the measured value applies there.
    for source in SINES.into_iter().filter(|&name| name != "sine.wav") {
        let plain = peak(&fixture(source), ReplayGain::Off);
        let tags = [
            (ItemKey::ReplayGainTrackGain, "-6.02 dB"),
            (ItemKey::ReplayGainAlbumGain, "-12.04 dB"),
        ];
        let path = gained(source, "modes", &tags);
        for (mode, factor) in [
            (ReplayGain::Off, 1.0),
            (ReplayGain::Track, 0.5),
            (ReplayGain::Album, 0.25),
        ] {
            let got = peak(&path, mode);
            assert!(
                (got - plain * factor).abs() < 0.01,
                "{source} {mode:?}: {got}"
            );
        }
        std::fs::remove_file(path).unwrap();
    }
}

#[test]
fn replay_gain_respects_the_peak_and_falls_back() {
    use lofty::tag::ItemKey;
    let plain = peak(&fixture("sine.flac"), ReplayGain::Off);
    // +20 dB would be 10 times, but a peak of 0.5 allows at most 2 times. There is
    // no album tag: the track tag applies.
    let tags = [
        (ItemKey::ReplayGainTrackGain, "+20.00 dB"),
        (ItemKey::ReplayGainTrackPeak, "0.5"),
    ];
    let path = gained("sine.flac", "peak", &tags);
    assert!((peak(&path, ReplayGain::Album) - plain * 2.0).abs() < 0.01);
    std::fs::remove_file(path).unwrap();
    // No gain if the peak is unknown; a file without tags or with a corrupt tag is unchanged.
    for (name, value) in [("nopeak", "+6 dB"), ("junk", "loud")] {
        let path = gained("sine.flac", name, &[(ItemKey::ReplayGainTrackGain, value)]);
        assert_eq!(peak(&path, ReplayGain::Track), plain, "{name}");
        std::fs::remove_file(path).unwrap();
    }
    assert_eq!(peak(&fixture("sine.flac"), ReplayGain::Track), plain);
}

/// A file decoded with a measured value lands at the target loudness.
#[test]
fn a_measured_file_plays_at_the_target_loudness() {
    let path = fixture("sine.flac");
    let cancel = std::sync::atomic::AtomicBool::new(false);
    let state = crate::loudness::measure(&path, &cancel).unwrap();
    let gain = -18.0 - state.loudness_global().unwrap() as f32;
    let measured = Gains {
        track: (Some(gain), Some(state.sample_peak(0).unwrap() as f32)),
        album: (None, None),
    };
    let (mut sink, mut consumer) = sink(RATE as usize * 2 * 4, 2);
    sink.shared.set_replay_gain(ReplayGain::Track);
    let (_tasks_tx, tasks) = channel();
    let (msgs, _inbox) = channel();
    let mut buffers = Buffers {
        measured,
        ..Default::default()
    };
    let end = play(
        1,
        &path,
        Duration::ZERO,
        &mut sink,
        &mut buffers,
        &tasks,
        &msgs,
    );
    assert!(matches!(end, Some(End::Done)));
    let out: Vec<f32> = std::iter::from_fn(|| consumer.pop().ok()).collect();
    let mut meter = ebur128::EbuR128::new(2, RATE, ebur128::Mode::I).unwrap();
    meter.add_frames_f32(&out).unwrap();
    let loudness = meter.loudness_global().unwrap();
    assert!((loudness + 18.0).abs() < 0.2, "{loudness}");
}

#[test]
fn the_equalizer_runs_across_a_gapless_join() {
    let path = fixture("sine.flac");
    let (plain, _) = play_joined(&[path.clone(), path.clone()], RATE);
    // The 500 Hz band attenuates the 440 Hz sine.
    let gains = [0, 0, 0, 0, -12, 0, 0, 0, 0, 0];
    let bits = crate::audio::equalizer::pack(Some(gains));
    let (out, _) = play_joined_with(&[path.clone(), path], RATE, bits);
    assert_eq!(out.len(), plain.len());
    // `play_joined` is for a mono device.
    let boundary = RATE as usize * 3;
    let around = |s: &[f32]| {
        let part = &s[boundary - 4000..boundary + 4000];
        let left = part;
        let peak = left.iter().fold(0.0f32, |p, s| p.max(s.abs()));
        let step = left
            .windows(2)
            .fold(0.0f32, |d, w| d.max((w[1] - w[0]).abs()));
        (peak, step)
    };
    let ((loud, _), (quiet, step)) = (around(&plain), around(&out));
    assert!(quiet < loud * 0.4, "{quiet} {loud}");
    // No jump at the boundary: no larger than the sine's own step.
    assert!(step < quiet * 0.07, "{step} {quiet}");
}
