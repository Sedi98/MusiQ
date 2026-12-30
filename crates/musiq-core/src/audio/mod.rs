//! The audio path (ARCHITECTURE.md §5): decoder thread → ring → cpal callback.

pub(crate) mod decoder;
pub(crate) mod equalizer;
pub(crate) mod output;
mod resample;

use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, LazyLock};
use std::time::Duration;

use rtrb::Producer;
use symphonia::core::codecs::registry::CodecRegistry;

use crate::api::ReplayGain;

/// The `symphonia` codecs plus Opus (which it does not include).
pub(crate) static CODECS: LazyLock<CodecRegistry> = LazyLock::new(|| {
    let mut codecs = CodecRegistry::new();
    symphonia::default::register_enabled_codecs(&mut codecs);
    codecs.register_audio_decoder::<symphonia_opus::OpusDecoder>();
    codecs
});

/// Atomics shared between one stream and its callback.
#[derive(Debug, Default)]
pub(crate) struct Shared {
    pub paused: AtomicBool,
    /// The bits of an `f32`.
    pub volume: AtomicU32,
    /// Number of samples the decoder has written to the ring.
    pub written: AtomicU64,
    /// Number of samples the callback has read from (or dropped from) the ring.
    pub read: AtomicU64,
    /// The generation published by the decoder: when it changes, the callback empties the ring.
    pub generation: AtomicU64,
    /// The generation acknowledged by the callback.
    pub acked: AtomicU64,
    /// Start position of the current generation, in microseconds; `NO_BASE` = `Stop`.
    pub base_micros: AtomicU64,
    /// Crossfade length in microseconds; 0 = off.
    pub fade_micros: AtomicU64,
    /// Where the next track starts in terms of the `written` counter (crossfade): the
    /// callback resets the position when it reaches it. 0 = none.
    pub switch_at: AtomicU64,
    /// `ReplayGain` mode (`as u8`).
    pub replay_gain: AtomicU8,
    /// Equalizer (`equalizer::pack`).
    pub equalizer: AtomicU64,
}

/// The `Stop` generation: the callback does not touch the clock or position.
pub(crate) const NO_BASE: u64 = u64::MAX;

impl Shared {
    pub fn set_paused(&self, paused: bool) {
        self.paused.store(paused, Ordering::Relaxed);
    }

    pub fn set_volume(&self, volume: f32) {
        self.volume.store(volume.to_bits(), Ordering::Relaxed);
    }

    pub fn set_fade(&self, fade: Duration) {
        self.fade_micros
            .store(fade.as_micros() as u64, Ordering::Relaxed);
    }

    pub fn set_replay_gain(&self, mode: ReplayGain) {
        self.replay_gain.store(mode as u8, Ordering::Relaxed);
    }

    pub fn set_equalizer(&self, bits: u64) {
        self.equalizer.store(bits, Ordering::Relaxed);
    }

    pub fn replay_gain(&self) -> ReplayGain {
        match self.replay_gain.load(Ordering::Relaxed) {
            1 => ReplayGain::Track,
            2 => ReplayGain::Album,
            _ => ReplayGain::Off,
        }
    }

    /// Everything written to the ring has been read.
    pub fn is_drained(&self) -> bool {
        self.read.load(Ordering::Acquire) >= self.written.load(Ordering::Acquire)
    }

    /// The decoder calls this **after** it stops writing to the ring.
    pub fn publish(&self, generation: u64, base: Option<Duration>) {
        let micros = base.map_or(NO_BASE, |base| base.as_micros() as u64);
        self.base_micros.store(micros, Ordering::Relaxed);
        self.switch_at.store(0, Ordering::Relaxed);
        self.generation.store(generation, Ordering::Release);
    }

    /// The callback has emptied the ring: new samples can be written.
    pub fn is_flushed(&self) -> bool {
        self.acked.load(Ordering::Acquire) == self.generation.load(Ordering::Relaxed)
    }
}

/// The writing end of the ring and the device format: given to the decoder when a new stream opens.
pub(crate) struct Sink {
    pub producer: Producer<f32>,
    pub shared: Arc<Shared>,
    pub rate: u32,
    pub channels: usize,
    pub equalizer: equalizer::Equalizer,
}
