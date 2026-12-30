//! cpal output. The `Stream` is created on the controller thread and stays there.

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::sync::mpsc::Sender;
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{ErrorKind, FromSample, SampleFormat, SizedSample, StreamConfig};
use rtrb::{Consumer, RingBuffer};

use super::{NO_BASE, Shared, Sink, equalizer};
use crate::api::{OutputDevice, PositionClock, ReplayGain};
use crate::controller::{Msg, Output};

/// Ring capacity.
pub(crate) const RING: Duration = Duration::from_millis(300);

pub(crate) struct CpalOutput {
    stream: Option<cpal::Stream>,
    shared: Arc<Shared>,
    sinks: Sender<Sink>,
    msgs: Sender<Msg>,
    /// `None` = system default.
    device: Option<String>,
}

/// Connected output devices. Each one is probed: do not call on the controller thread.
pub(crate) fn devices() -> Vec<OutputDevice> {
    let Ok(found) = cpal::default_host().output_devices() else {
        return Vec::new();
    };
    found
        .filter_map(|device| {
            Some(OutputDevice {
                id: device.id().ok()?.to_string(),
                name: device.description().ok()?.name().to_owned(),
            })
        })
        .collect()
}

impl CpalOutput {
    pub(crate) fn new(sinks: Sender<Sink>, msgs: Sender<Msg>) -> Self {
        Self {
            stream: None,
            shared: Arc::default(),
            sinks,
            msgs,
            device: None,
        }
    }

    fn build(&mut self, stream: u64, clock: &Arc<PositionClock>) -> Option<()> {
        let host = cpal::default_host();
        // If the chosen device is missing, do not fall back to the default: sound must
        // not come out of an unexpected place.
        let device = match &self.device {
            Some(id) => host.device_by_id(&id.parse().ok()?)?,
            None => host.default_output_device()?,
        };
        let default = device.default_output_config().ok()?;
        let config = default.config();
        let channels = usize::from(config.channels);
        let (player, sink) = ring(config.sample_rate, channels, clock);
        let shared = sink.shared.clone();
        let msgs = self.msgs.clone();
        let on_error = move |error: cpal::Error| {
            // These do not stop the stream; every other error counts as a device error.
            if !matches!(
                error.kind(),
                ErrorKind::Xrun | ErrorKind::DeviceChanged | ErrorKind::RealtimeDenied
            ) {
                let _ = msgs.send(Msg::DeviceError { stream });
            }
        };

        let built = match default.sample_format() {
            SampleFormat::F32 => build::<f32>(&device, config, player, on_error),
            SampleFormat::I16 => build::<i16>(&device, config, player, on_error),
            SampleFormat::U16 => build::<u16>(&device, config, player, on_error),
            SampleFormat::I32 => build::<i32>(&device, config, player, on_error),
            _ => None,
        }?;
        built.play().ok()?;

        // The decoder sees the `Sink` sent before `Play`.
        self.sinks.send(sink).ok()?;
        self.shared = shared;
        self.stream = Some(built);
        Some(())
    }
}

impl Output for CpalOutput {
    fn open(&mut self, stream: u64, clock: &Arc<PositionClock>) -> bool {
        self.close();
        self.build(stream, clock).is_some()
    }

    fn close(&mut self) {
        self.stream = None;
    }

    fn set_device(&mut self, id: Option<String>) {
        self.device = id;
    }

    fn set_paused(&mut self, paused: bool) {
        self.shared.set_paused(paused);
    }

    fn set_volume(&mut self, volume: f32) {
        self.shared.set_volume(volume);
    }

    fn set_replay_gain(&mut self, mode: ReplayGain) {
        self.shared.set_replay_gain(mode);
    }

    fn set_fade(&mut self, fade: Duration) {
        self.shared.set_fade(fade);
    }

    fn set_equalizer(&mut self, gains: Option<[i8; 10]>) {
        self.shared.set_equalizer(equalizer::pack(gains));
    }

    fn is_drained(&self) -> bool {
        self.shared.is_drained()
    }
}

fn build<T: SizedSample + FromSample<f32>>(
    device: &cpal::Device,
    config: StreamConfig,
    mut player: Player,
    on_error: impl FnMut(cpal::Error) + Send + 'static,
) -> Option<cpal::Stream> {
    device
        .build_output_stream(
            config,
            move |data: &mut [T], _: &cpal::OutputCallbackInfo| player.fill(data),
            on_error,
            None,
        )
        .ok()
}

/// The ring of one stream: the callback side and the `Sink` to hand to the decoder.
pub(crate) fn ring(rate: u32, channels: usize, clock: &Arc<PositionClock>) -> (Player, Sink) {
    let frames = (u128::from(rate) * RING.as_millis() / 1000) as usize;
    let (producer, consumer) = RingBuffer::new(frames * channels);
    let shared = Arc::new(Shared::default());
    let player = Player {
        consumer,
        shared: shared.clone(),
        clock: clock.clone(),
        channels,
        rate,
        generation: 0,
        base: Duration::ZERO,
        written: Duration::ZERO,
        frames: 0,
    };
    let sink = Sink {
        producer,
        shared,
        rate,
        channels,
        equalizer: Default::default(),
    };
    (player, sink)
}

/// Callback state. No allocation, locks, I/O or logging in `fill`.
pub(crate) struct Player {
    consumer: Consumer<f32>,
    shared: Arc<Shared>,
    clock: Arc<PositionClock>,
    channels: usize,
    rate: u32,
    generation: u64,
    /// Start position of the current generation.
    base: Duration,
    /// The position last written to the clock (or expected from the controller).
    written: Duration,
    /// Frames played in the current generation.
    frames: u64,
}

impl Player {
    /// Seek or track change: the old audio in the ring is dropped. On `Stop` the clock
    /// is not written (the position kept after a device error is stored there).
    fn flush(&mut self, generation: u64) {
        let count = self.consumer.slots();
        if let Ok(chunk) = self.consumer.read_chunk(count) {
            chunk.commit_all();
            self.shared.read.fetch_add(count as u64, Ordering::Release);
        }
        self.generation = generation;
        self.frames = 0;
        let micros = self.shared.base_micros.load(Ordering::Relaxed);
        if micros != NO_BASE {
            self.base = Duration::from_micros(micros);
            // After the controller wrote the base to the clock, this callback may have
            // overwritten it with the old position (when the base equals `written`): put it
            // back. If someone else is the writer, nothing changes.
            self.clock.advance(self.written, self.base);
            self.written = self.base;
        }
        self.shared.acked.store(generation, Ordering::Release);
    }

    pub(crate) fn fill<T: SizedSample + FromSample<f32>>(&mut self, data: &mut [T]) {
        // Before the pause check: otherwise a seek while paused would not be acknowledged.
        let generation = self.shared.generation.load(Ordering::Acquire);
        if generation != self.generation {
            self.flush(generation);
        }
        if self.shared.paused.load(Ordering::Relaxed) {
            data.fill(T::EQUILIBRIUM);
            return;
        }
        let volume = f32::from_bits(self.shared.volume.load(Ordering::Relaxed));
        // Whole frames only: half a frame would swap the channels.
        let available = self.consumer.slots().min(data.len());
        let count = available - available % self.channels;
        let mut filled = 0;
        if let Ok(chunk) = self.consumer.read_chunk(count) {
            let (first, second) = chunk.as_slices();
            for (out, sample) in data.iter_mut().zip(first.iter().chain(second)) {
                *out = T::from_sample(sample * volume);
            }
            chunk.commit_all();
            filled = count;
        }
        data[filled..].fill(T::EQUILIBRIUM);
        if filled > 0 {
            self.frames += (filled / self.channels) as u64;
            // Crossfade: the next track started in this buffer, the position counts from it.
            let end = self.shared.read.load(Ordering::Relaxed) + filled as u64;
            let mark = self.shared.switch_at.load(Ordering::Acquire);
            if mark != 0 && end > mark {
                let _ = self.shared.switch_at.compare_exchange(
                    mark,
                    0,
                    Ordering::Relaxed,
                    Ordering::Relaxed,
                );
                self.frames = (end - mark) / self.channels as u64;
                self.base = Duration::ZERO;
                // If the controller has already reset the clock, nothing changes.
                self.clock.advance(self.written, self.base);
                self.written = self.base;
            }
            let position =
                self.base + Duration::from_micros(self.frames * 1_000_000 / u64::from(self.rate));
            if self.clock.advance(self.written, position) {
                self.written = position;
            }
            self.shared.read.fetch_add(filled as u64, Ordering::Release);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn player(samples: &[f32]) -> Player {
        let (mut producer, consumer) = RingBuffer::new(64);
        let _ = producer.push_partial_slice(samples);
        let shared = Arc::new(Shared::default());
        shared.volume.store(1.0f32.to_bits(), Ordering::Relaxed);
        Player {
            consumer,
            shared,
            clock: Arc::default(),
            channels: 2,
            rate: 1000,
            generation: 0,
            base: Duration::ZERO,
            written: Duration::ZERO,
            frames: 0,
        }
    }

    #[test]
    fn applies_volume_and_advances_clock() {
        let mut player = player(&[1.0, -1.0, 0.5, -0.5]);
        player
            .shared
            .volume
            .store(0.5f32.to_bits(), Ordering::Relaxed);
        let mut data = [9.0f32; 4];
        player.fill(&mut data);
        assert_eq!(data, [0.5, -0.5, 0.25, -0.25]);
        assert_eq!(player.clock.get(), Duration::from_millis(2));
        assert_eq!(player.shared.read.load(Ordering::Relaxed), 4);
    }

    #[test]
    fn underrun_writes_silence_and_keeps_whole_frames() {
        let mut player = player(&[1.0, 1.0, 1.0]);
        let mut data = [9.0f32; 6];
        player.fill(&mut data);
        assert_eq!(data, [1.0, 1.0, 0.0, 0.0, 0.0, 0.0]);
        assert_eq!(player.consumer.slots(), 1);
    }

    #[test]
    fn paused_consumes_nothing() {
        let mut player = player(&[1.0, 1.0]);
        player.shared.paused.store(true, Ordering::Relaxed);
        player.clock.set(Duration::from_secs(7));
        let mut data = [9i16; 2];
        player.fill(&mut data);
        assert_eq!(data, [0, 0]);
        assert_eq!(player.consumer.slots(), 2);
        assert_eq!(player.clock.get(), Duration::from_secs(7));
    }

    #[test]
    fn seek_while_paused_flushes_and_acks() {
        let mut player = player(&[1.0, 1.0, 1.0, 1.0]);
        player.shared.written.store(4, Ordering::Relaxed);
        player.shared.paused.store(true, Ordering::Relaxed);
        // The controller sets the clock, the decoder publishes the generation.
        player.clock.set(Duration::from_secs(30));
        player.shared.publish(1, Some(Duration::from_secs(30)));
        assert!(!player.shared.is_flushed());

        let mut data = [9.0f32; 2];
        player.fill(&mut data);
        assert!(player.shared.is_flushed());
        assert_eq!(data, [0.0, 0.0]);
        assert_eq!(player.consumer.slots(), 0);
        // Dropped samples also count as read for `is_drained`.
        assert_eq!(player.shared.read.load(Ordering::Relaxed), 4);
        assert_eq!(player.clock.get(), Duration::from_secs(30));
    }

    #[test]
    fn position_continues_from_the_new_base() {
        let (mut producer, consumer) = RingBuffer::new(64);
        let mut player = player(&[]);
        player.consumer = consumer;
        let _ = producer.push_partial_slice(&[1.0; 4]);
        let mut data = [0.0f32; 4];
        player.fill(&mut data);
        assert_eq!(player.clock.get(), Duration::from_millis(2));

        player.clock.set(Duration::from_secs(5));
        player.shared.publish(1, Some(Duration::from_secs(5)));
        player.fill(&mut data);
        let _ = producer.push_partial_slice(&[1.0; 4]);
        player.fill(&mut data);
        assert_eq!(player.clock.get(), Duration::from_millis(5002));
    }

    #[test]
    fn reseek_to_the_same_base_does_not_freeze_the_clock() {
        let (mut producer, consumer) = RingBuffer::new(64);
        let mut player = player(&[]);
        player.consumer = consumer;
        let _ = producer.push_partial_slice(&[1.0; 8]);
        let mut data = [0.0f32; 4];
        // The controller writes the base (0) again and one more buffer of old audio plays.
        player.clock.set(Duration::ZERO);
        player.fill(&mut data);
        player.shared.publish(1, Some(Duration::ZERO));
        player.fill(&mut data);
        assert_eq!(player.clock.get(), Duration::ZERO);
        let _ = producer.push_partial_slice(&[1.0; 4]);
        player.fill(&mut data);
        assert_eq!(player.clock.get(), Duration::from_millis(2));
    }

    #[test]
    fn stop_leaves_the_clock_alone() {
        let mut player = player(&[1.0; 4]);
        let mut data = [0.0f32; 4];
        player.fill(&mut data);
        player.shared.publish(1, None);
        player.fill(&mut data);
        assert!(player.shared.is_flushed());
        assert_eq!(player.clock.get(), Duration::from_millis(2));
    }

    #[test]
    fn old_generation_cannot_overwrite_the_clock() {
        let mut player = player(&[1.0; 8]);
        let mut data = [0.0f32; 4];
        player.fill(&mut data);
        // The controller has seeked, the decoder has not yet published the generation.
        player.clock.set(Duration::from_secs(30));
        player.fill(&mut data);
        assert_eq!(data, [1.0; 4]);
        assert_eq!(player.clock.get(), Duration::from_secs(30));
    }
}
