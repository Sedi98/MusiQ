//! Converts from the file's rate to the device's rate (on the decoder thread).

use rubato::audioadapter_buffers::direct::InterleavedSlice;
use rubato::{Fft, FixedSync, Resampler};

/// Input frames processed at a time (approximate).
const CHUNK: usize = 1024;

/// The converter for one track: a new one is created for every `Play`.
pub(crate) struct Resample {
    inner: Fft<f32>,
    channels: usize,
    rate_in: u64,
    rate_out: u64,
    /// Input that does not make a full chunk yet.
    pending: Vec<f32>,
    chunk: Vec<f32>,
    /// Output frames still to be dropped because of the filter delay.
    delay: usize,
    frames_in: u64,
    frames_out: u64,
}

impl Resample {
    pub(crate) fn new(rate_in: u32, rate_out: u32, channels: usize) -> Option<Self> {
        let inner = Fft::new(
            rate_in as usize,
            rate_out as usize,
            CHUNK,
            channels,
            FixedSync::Input,
        )
        .ok()?;
        Some(Self {
            chunk: vec![0.0; inner.output_frames_max() * channels],
            delay: inner.output_delay(),
            inner,
            channels,
            rate_in: rate_in.into(),
            rate_out: rate_out.into(),
            pending: Vec::new(),
            frames_in: 0,
            frames_out: 0,
        })
    }

    pub(crate) fn rate_in(&self) -> u32 {
        self.rate_in as u32
    }

    /// Number of frames `finish` will produce: those that went in but have not come out.
    pub(crate) fn remaining(&self) -> usize {
        let total = (self.frames_in * self.rate_out).div_ceil(self.rate_in);
        total.saturating_sub(self.frames_out) as usize
    }

    /// Replaces `output` with the samples that are ready (may be empty).
    pub(crate) fn push(&mut self, input: &[f32], output: &mut Vec<f32>) -> Option<()> {
        output.clear();
        self.frames_in += (input.len() / self.channels) as u64;
        self.pending.extend_from_slice(input);
        while self.pending.len() >= self.inner.input_frames_next() * self.channels {
            self.process(output)?;
        }
        Some(())
    }

    /// End of track: pushes out what is left in the filter with silence.
    pub(crate) fn finish(&mut self, output: &mut Vec<f32>) -> Option<()> {
        output.clear();
        let rest = self.remaining() * self.channels;
        while output.len() < rest {
            let needed = self.inner.input_frames_next() * self.channels;
            self.pending.resize(needed, 0.0);
            self.process(output)?;
        }
        output.truncate(rest);
        Some(())
    }

    /// Processes one chunk from `pending`.
    fn process(&mut self, output: &mut Vec<f32>) -> Option<()> {
        let frames = self.pending.len() / self.channels;
        let input = InterleavedSlice::new(&self.pending, self.channels, frames).ok()?;
        let capacity = self.chunk.len() / self.channels;
        let mut buffer =
            InterleavedSlice::new_mut(&mut self.chunk, self.channels, capacity).ok()?;
        let (read, written) = self
            .inner
            .process_into_buffer(&input, &mut buffer, None)
            .ok()?;
        self.pending.drain(..read * self.channels);
        let skip = self.delay.min(written);
        self.delay -= skip;
        self.frames_out += (written - skip) as u64;
        output.extend_from_slice(&self.chunk[skip * self.channels..written * self.channels]);
        Some(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_44100_to_48000() {
        // 1 second of 440 Hz mono sine, fed in uneven pieces.
        let input: Vec<f32> = (0..44_100)
            .map(|n| (std::f32::consts::TAU * 440.0 * n as f32 / 44_100.0).sin() * 0.5)
            .collect();
        let mut resample = Resample::new(44_100, 48_000, 1).unwrap();
        let (mut out, mut part) = (Vec::new(), Vec::new());
        for piece in input.chunks(1151) {
            resample.push(piece, &mut part).unwrap();
            out.extend_from_slice(&part);
        }
        resample.finish(&mut part).unwrap();
        out.extend_from_slice(&part);

        assert_eq!(out.len(), 48_000);
        // The delay is trimmed and the frequency preserved: it lines up with an ideal 48 kHz sine.
        let error = out[500..47_500]
            .iter()
            .enumerate()
            .map(|(i, sample)| {
                let n = (i + 500) as f32;
                (sample - (std::f32::consts::TAU * 440.0 * n / 48_000.0).sin() * 0.5).abs()
            })
            .fold(0.0f32, f32::max);
        assert!(error < 0.01, "{error}");
    }
}
