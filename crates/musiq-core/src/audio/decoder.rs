//! The decoder thread: opens the file, decodes it with symphonia and writes to the ring.
//! It never loads the whole file into RAM.

use std::collections::VecDeque;
use std::f32::consts::FRAC_PI_2;
use std::fs::File;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, TryRecvError};
use std::time::Duration;

use symphonia::core::codecs::audio::AudioDecoderOptions;
use symphonia::core::codecs::audio::well_known::CODEC_ID_OPUS;
use symphonia::core::errors::{Error, SeekErrorKind};
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, FormatReader, SeekMode, SeekTo, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::units::Time;

use super::resample::Resample;
use super::{CODECS, Sink};
use crate::controller::{DecoderTask, Msg};
use crate::loudness::Gains;

/// Interval between free-space checks while the ring is full (a new task wakes it at once).
const FULL_WAIT: Duration = Duration::from_millis(20);
/// Interval for checking the callback's acknowledgement.
const FLUSH_WAIT: Duration = Duration::from_millis(2);
/// After an Opus seek, decoding must start this far ahead (RFC 7845 §4.6).
const OPUS_PRE_ROLL: Duration = Duration::from_millis(80);

/// Audio the decoder has decoded but not yet written to the ring (device format).
/// Belongs to `run`: it survives `play` ending in an error or panic.
#[derive(Default)]
struct Buffers {
    /// Crossfade: the unmixed end of the previous track.
    tail: VecDeque<f32>,
    /// Audio of the current file.
    held: VecDeque<f32>,
    /// Frames already mixed with `tail`.
    mixed: usize,
    /// The current task is a `Join`: the ring holds audio of the previous track.
    joined: bool,
    /// The measured ReplayGain of the current track: for files without a tag.
    measured: Gains,
    /// Gapless: the not yet `finish`ed resampler of the ending track. A next file
    /// with the same rate continues with it, so the filter is not cut at the boundary.
    carry: Option<Resample>,
}

impl Buffers {
    /// Nothing will follow: audio left in the resampler moves to `tail`.
    fn finish_carry(&mut self) {
        if let Some(mut carry) = self.carry.take() {
            let mut rest = Vec::new();
            if carry.finish(&mut rest).is_some() {
                self.tail.extend(rest);
            }
        }
    }
}

/// How a task ended.
enum End {
    /// The file was written to the end or could not be opened; the controller was told.
    Done,
    /// A new task arrived.
    Next(DecoderTask),
    /// The task channel closed.
    Exit,
}

/// The thread's loop: ends when the task channel closes.
pub(crate) fn run(tasks: Receiver<DecoderTask>, sinks: Receiver<Sink>, msgs: Sender<Msg>) {
    let mut sink = None;
    let mut pending = None;
    let mut generation = 0;
    // `ending`: the `job` of the track whose end is held in `tail`.
    let mut buffers = Buffers::default();
    let mut ending = 0;
    loop {
        let Some(task) = pending.take().or_else(|| tasks.recv().ok()) else {
            return;
        };
        while let Ok(new) = sinks.try_recv() {
            sink = Some(new);
        }
        let (job, path, position) = match task {
            DecoderTask::Play {
                job,
                path,
                position,
                measured,
            } => {
                buffers = Buffers::default();
                buffers.measured = measured;
                flush(sink.as_mut(), &mut generation, Some(position));
                (job, path, position)
            }
            DecoderTask::Stop => {
                buffers = Buffers::default();
                flush(sink.as_mut(), &mut generation, None);
                continue;
            }
            // Audio in the ring is not dropped: this continues the ending track.
            DecoderTask::Join {
                job,
                path,
                measured,
            } => {
                (buffers.joined, buffers.mixed) = (true, 0);
                buffers.measured = measured;
                (job, path, Duration::ZERO)
            }
            // No next track: the held end is played as it is.
            DecoderTask::Drain => {
                buffers.finish_carry();
                match sink
                    .as_mut()
                    .and_then(|s| push(s, &mut buffers.tail, 0, &tasks))
                {
                    Some(End::Next(task)) => pending = Some(task),
                    Some(End::Exit) => return,
                    _ => {
                        let _ = msgs.send(Msg::Finished { job: ending });
                    }
                }
                continue;
            }
        };
        // A corrupt file can cause a panic in a library: if the thread died, nothing
        // would play until the app restarts. The ring is emptied on the next task.
        let end = match &mut sink {
            Some(sink) => guarded(|| play(job, &path, position, sink, &mut buffers, &tasks, &msgs)),
            None => None,
        };
        match end {
            Some(End::Done) => ending = job,
            Some(End::Next(task)) => pending = Some(task),
            Some(End::Exit) => return,
            None => match sink.as_mut().and_then(|s| salvage(s, &mut buffers, &tasks)) {
                Some(End::Next(task)) => pending = Some(task),
                Some(End::Exit) => return,
                _ => {
                    let _ = msgs.send(Msg::Failed { job });
                }
            },
        }
    }
}

/// The file could not be opened or broke halfway: wait until the audio already
/// decoded (the end of the previous track if mixing has not started) has played,
/// otherwise the controller's next `Play` would cut the ring. `Some` = the wait was interrupted.
fn salvage(sink: &mut Sink, buffers: &mut Buffers, tasks: &Receiver<DecoderTask>) -> Option<End> {
    // Once mixing has started, the rest of the previous one must not come back at full volume.
    if buffers.mixed > 0 {
        buffers.tail.clear();
    }
    buffers.tail.append(&mut buffers.held);
    buffers.finish_carry();
    // If the ring holds no previous track and there is nothing to write, do not wait:
    // waiting for the acknowledgement would swallow `Failed`.
    if buffers.tail.is_empty() && !buffers.joined {
        return None;
    }
    if let Some(end) = push(sink, &mut buffers.tail, 0, tasks) {
        return Some(end);
    }
    while !sink.shared.is_drained() {
        match tasks.recv_timeout(FULL_WAIT) {
            Ok(task) => return Some(End::Next(task)),
            Err(RecvTimeoutError::Disconnected) => return Some(End::Exit),
            Err(RecvTimeoutError::Timeout) => {}
        }
    }
    None
}

/// New generation: the callback drops the old audio in the ring.
fn flush(sink: Option<&mut Sink>, generation: &mut u64, base: Option<Duration>) {
    if let Some(sink) = sink {
        sink.equalizer.reset();
        *generation += 1;
        sink.shared.publish(*generation, base);
    }
}

/// A panic becomes `None`: the controller treats the file as failed and moves on.
fn guarded(play: impl FnOnce() -> Option<End>) -> Option<End> {
    catch_unwind(AssertUnwindSafe(play)).ok().flatten()
}

/// `None` = the file could not be opened or decoded.
///
/// If `buffers.tail` is not empty, it is the end of the previous track: it is mixed
/// with the start of this file. `Ending` is sent when the file ends. With crossfade
/// on, the end of the file is not written and stays in `tail`.
fn play(
    job: u64,
    path: &Path,
    position: Duration,
    sink: &mut Sink,
    buffers: &mut Buffers,
    tasks: &Receiver<DecoderTask>,
    msgs: &Sender<Msg>,
) -> Option<End> {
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
    let track = format.default_track(TrackType::Audio)?;
    let id = track.id;
    let mut num_frames = track.num_frames;
    let time_base = track.time_base;
    let params = track.codec_params.as_ref()?.audio()?;
    let mut decoder = CODECS
        .make_audio_decoder(params, &AudioDecoderOptions::default())
        .ok()?;
    let sample_rate = params.sample_rate;
    let opus = params.codec == CODEC_ID_OPUS;
    // Pre-skip in Ogg Opus: included in `num_frames`, but nobody trims it.
    let pre_skip = track.delay.filter(|_| opus).map(u64::from);
    // Codec-added silence in Opus and M4A (`symphonia` trims MP3 itself). Not applied
    // if the time unit is not a frame.
    let trim = sample_rate
        .zip(time_base)
        .filter(|(rate, base)| base.numer.get() == 1 && base.denom.get() == *rate)
        .and_then(|_| match pre_skip {
            Some(skip) => Some((skip, num_frames?.checked_sub(skip)?)),
            None => itunes_trim(format.as_mut(), num_frames?),
        });
    // After `itunes_trim`: drops old metadata revisions.
    let mut gains = Gains::read(format.as_mut(), id);
    let delay = trim.map_or(0, |(delay, _)| delay);
    let end = trim.map(|(delay, count)| (delay + count) as i64);
    num_frames = trim.map(|(_, count)| count).or(num_frames);
    let duration_at = |rate: u32| {
        num_frames.map(|frames| Duration::from_secs_f64(frames as f64 / f64::from(rate)))
    };

    // Timestamp of the first instant to be played after a seek.
    let mut start = trim.map(|(delay, _)| delay as i64);
    let mut at_end = false;
    if sample_rate
        .and_then(duration_at)
        .is_some_and(|duration| position >= duration && !position.is_zero())
    {
        // Seek to the end of the track (the controller clamps to the duration). The FLAC
        // reader cannot seek to the very end.
        at_end = true;
    } else if !position.is_zero() {
        // Rounded up: rounding down would land one frame early.
        let lead = sample_rate.map_or(Duration::ZERO, |rate| {
            Duration::from_nanos((delay * 1_000_000_000).div_ceil(u64::from(rate)))
        });
        let target = position + lead;
        let pre_roll = match opus {
            true => OPUS_PRE_ROLL.min(target),
            false => Duration::ZERO,
        };
        let time = Time::try_from_nanos_u128((target - pre_roll).as_nanos())?;
        let to = SeekTo::Time {
            time,
            track_id: Some(id),
        };
        match format.seek(SeekMode::Accurate, to) {
            Ok(seeked) => {
                decoder.reset();
                // In Opus the time unit is a 48 kHz frame.
                let skipped = (pre_roll.as_nanos() * 48_000 / 1_000_000_000) as i64;
                start = Some((seeked.required_ts.get() + skipped).max(delay as i64));
            }
            // Seek to the end of the track: nothing left to play.
            Err(Error::SeekError(SeekErrorKind::OutOfRange)) => at_end = true,
            Err(_) => return None,
        }
    }

    let mut decoded = Vec::<f32>::new();
    let mut mapped = Vec::<f32>::new();
    let mut resampled = Vec::<f32>::new();
    let mut resample = None;
    let mut ready = false;
    let Buffers {
        tail,
        held,
        mixed,
        joined,
        carry,
        measured,
    } = buffers;
    // A tag takes precedence over the measured value.
    if gains.is_empty() {
        gains = *measured;
    }
    held.clear();
    // Frames to be mixed.
    let mut overlap = 0;
    let mut duration = sample_rate.and_then(duration_at);
    loop {
        if at_end {
            break;
        }
        match tasks.try_recv() {
            Ok(task) => return Some(End::Next(task)),
            Err(TryRecvError::Disconnected) => return Some(End::Exit),
            Err(TryRecvError::Empty) => {}
        }
        let Some(packet) = format.next_packet().ok()? else {
            break;
        };
        if packet.track_id != id {
            continue;
        }
        // Time of the first frame after the encoder delay has been trimmed.
        let first = packet.pts.get() + packet.trim_start.get() as i64;
        let buffer = match decoder.decode(&packet) {
            Ok(buffer) => buffer,
            // A corrupt packet is skipped.
            Err(Error::DecodeError(_)) => continue,
            Err(_) => return None,
        };
        let channels = buffer.spec().channels().count();
        if channels == 0 || buffer.samples_interleaved() == 0 {
            continue;
        }
        let rate = buffer.spec().rate();
        if !ready {
            // Audio left in the previous track's resampler comes before the boundary.
            let pending = carry.as_ref().map_or(0, Resample::remaining);
            if let Some(mut old) = carry.take() {
                if old.rate_in() == rate {
                    resample = Some(old);
                } else {
                    old.finish(&mut resampled)?;
                    held.extend(&resampled);
                }
            }
            if rate != sink.rate && resample.is_none() {
                resample = Some(Resample::new(rate, sink.rate, sink.channels)?);
            }
            if *joined {
                // The position counts from zero starting at this sample.
                let written = sink.shared.written.load(Ordering::Relaxed);
                let mark = written + (pending * sink.channels) as u64;
                sink.shared.switch_at.store(mark, Ordering::Release);
            }
            duration = duration_at(rate);
            if !tail.is_empty() {
                // The transition never exceeds half of a short track.
                if let Some(half) = duration.map(|d| samples_in(d / 2, sink)) {
                    tail.truncate(half);
                }
                overlap = tail.len() / sink.channels;
            }
            msgs.send(Msg::Ready { job, duration }).ok()?;
            ready = true;
        }
        buffer.copy_to_vec_interleaved(&mut decoded);
        map_channels(&decoded, channels, sink.channels, &mut mapped);
        // Seek accuracy: frames before the target are dropped.
        let skip = match (start, time_base) {
            (Some(start), Some(base)) => {
                let lead = (start - first).max(0) as u128;
                let frames = lead * u128::from(base.numer.get()) * u128::from(rate)
                    / u128::from(base.denom.get());
                (frames as usize).saturating_mul(sink.channels)
            }
            _ => 0,
        };
        // Padding at the end: frames after `end` are dropped.
        let stop = end.map_or(mapped.len(), |end| {
            ((end - first).max(0) as usize).saturating_mul(sink.channels)
        });
        let stop = stop.min(mapped.len());
        let skip = skip.min(stop);
        // Before resampling and mixing: the ring may hold two tracks.
        let factor = gains.factor(sink.shared.replay_gain());
        if factor != 1.0 {
            for sample in &mut mapped[skip..stop] {
                *sample = (*sample * factor).clamp(-1.0, 1.0);
            }
        }
        let mut samples = &mapped[skip..stop];
        if let Some(resample) = &mut resample {
            resample.push(samples, &mut resampled)?;
            samples = &resampled;
        }
        mix(tail, held, samples, sink.channels, mixed, overlap);
        let keep = keep(sink, duration);
        if let Some(end) = push(sink, held, keep, tasks) {
            return Some(end);
        }
    }
    if !ready {
        if position.is_zero() {
            return None;
        }
        msgs.send(Msg::Ready { job, duration }).ok()?;
    }
    let keep = keep(sink, duration);
    if let Some(mut resample) = resample {
        if keep == 0 && tail.is_empty() {
            *carry = Some(resample);
        } else {
            resample.finish(&mut resampled)?;
            mix(tail, held, &resampled, sink.channels, mixed, overlap);
        }
    }
    // The file turned out shorter than the transition: the rest of the previous one fades out.
    let silence = vec![0.0; tail.len()];
    mix(tail, held, &silence, sink.channels, mixed, overlap);
    if let Some(end) = push(sink, held, keep, tasks) {
        return Some(end);
    }
    std::mem::swap(tail, held);
    let _ = msgs.send(Msg::Ending { job });
    Some(End::Done)
}

/// The `iTunSMPB` tag: (leading delay, length of the real audio) in frames. Ignored
/// if it does not fit the file's `frames` length.
fn itunes_trim(format: &mut dyn FormatReader, frames: u64) -> Option<(u64, u64)> {
    let metadata = format.metadata();
    let tag = metadata
        .current()?
        .media
        .tags
        .iter()
        .find(|tag| tag.raw.key.ends_with("iTunSMPB"))?;
    // Hexadecimal fields: 0, delay, padding, length, ...
    let value = tag.raw.value.to_string();
    let mut fields = value
        .split_whitespace()
        .skip(1)
        .map(|field| u64::from_str_radix(field, 16).ok());
    let (delay, padding, count) = (fields.next()??, fields.next()??, fields.next()??);
    let total = delay.checked_add(padding)?.checked_add(count)?;
    (count > 0 && total.abs_diff(frames) <= 4096 && delay + count <= frames)
        .then_some((delay, count))
}

fn samples_in(duration: Duration, sink: &Sink) -> usize {
    (duration.as_micros() * u128::from(sink.rate) / 1_000_000) as usize * sink.channels
}

/// Number of samples held back at the end of a track for crossfade.
fn keep(sink: &Sink, duration: Option<Duration>) -> usize {
    let fade = Duration::from_micros(sink.shared.fade_micros.load(Ordering::Relaxed));
    let fade = duration.map_or(fade, |duration| fade.min(duration / 2));
    samples_in(fade, sink)
}

/// Appends `incoming` to `held`; while `outgoing` lasts, mixes it in along a
/// constant-power (sin/cos) curve. `done` / `total` are in frames.
fn mix(
    outgoing: &mut VecDeque<f32>,
    held: &mut VecDeque<f32>,
    incoming: &[f32],
    channels: usize,
    done: &mut usize,
    total: usize,
) {
    for frame in incoming.chunks_exact(channels) {
        if outgoing.is_empty() {
            held.extend(frame);
            continue;
        }
        let (rise, fall) = (*done as f32 / total as f32 * FRAC_PI_2).sin_cos();
        for &sample in frame {
            let old = outgoing.pop_front().unwrap_or(0.0);
            held.push_back((old * fall + sample * rise).clamp(-1.0, 1.0));
        }
        *done += 1;
    }
}

/// After the callback has emptied the ring, writes from the start of `held` as
/// space allows and waits until no more than `keep` samples remain in `held`. If
/// there is space it also writes from within `keep`, so that start and seek are
/// not delayed. `Some` = writing was interrupted.
fn push(
    sink: &mut Sink,
    held: &mut VecDeque<f32>,
    keep: usize,
    tasks: &Receiver<DecoderTask>,
) -> Option<End> {
    while !sink.shared.is_flushed() {
        match tasks.recv_timeout(FLUSH_WAIT) {
            Ok(task) => return Some(End::Next(task)),
            Err(RecvTimeoutError::Disconnected) => return Some(End::Exit),
            Err(RecvTimeoutError::Timeout) => {}
        }
    }
    loop {
        let bits = sink.shared.equalizer.load(Ordering::Relaxed);
        sink.equalizer.set(bits, sink.rate, sink.channels);
        let free = sink.producer.slots().min(held.len());
        // Whole frames only: what is left in `tail` must start at a channel boundary.
        let count = free - free % sink.channels;
        if count > 0
            && let Ok(chunk) = sink.producer.write_chunk_uninit(count)
        {
            // The equalizer is applied to samples going into the ring: each exactly once.
            let (equalizer, channels) = (&mut sink.equalizer, sink.channels);
            let filtered = held.drain(..count).enumerate();
            chunk.fill_from_iter(filtered.map(|(i, s)| equalizer.process(i % channels, s)));
            sink.shared
                .written
                .fetch_add(count as u64, Ordering::Release);
        }
        if held.len() <= keep {
            return None;
        }
        if count > 0 {
            continue;
        }
        match tasks.recv_timeout(FULL_WAIT) {
            Ok(task) => return Some(End::Next(task)),
            Err(RecvTimeoutError::Disconnected) => return Some(End::Exit),
            Err(RecvTimeoutError::Timeout) => {}
        }
    }
}

/// Maps the file's channels to the device's channels: mono goes to the two front
/// channels, multichannel is averaged to mono, otherwise matching channels are copied.
fn map_channels(input: &[f32], from: usize, to: usize, output: &mut Vec<f32>) {
    output.clear();
    if from == to {
        output.extend_from_slice(input);
        return;
    }
    for frame in input.chunks_exact(from) {
        for channel in 0..to {
            output.push(if to == 1 {
                frame.iter().sum::<f32>() / from as f32
            } else if from == 1 && channel < 2 {
                frame[0]
            } else {
                frame.get(channel).copied().unwrap_or(0.0)
            });
        }
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod panic_tests {
    #[test]
    fn a_panicking_file_is_a_failed_file() {
        assert!(super::guarded(|| panic!("broken file")).is_none());
        assert!(super::guarded(|| Some(super::End::Done)).is_some());
    }
}
