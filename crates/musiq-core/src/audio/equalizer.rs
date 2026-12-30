//! 10-band equalizer (ARCHITECTURE.md §5). Applied on the decoder thread to the
//! samples written to the ring: track boundaries and transitions do not cut it,
//! and a change is heard after the ring length (≤ 300 ms).

use std::f64::consts::{PI, TAU};

use crate::api::{EQ_BANDS, EQ_MAX_DB};

const BANDS: usize = EQ_BANDS.len();
/// One octave per band.
const Q: f64 = std::f64::consts::SQRT_2;
/// Transition from the old setting to the new one: a sudden change would click.
const BLEND_MS: u32 = 20;

/// The setting in one `u64`: 5 bits per band (0..=24), the top bit is "on".
/// 0 = off or flat.
pub(crate) fn pack(gains: Option<[i8; BANDS]>) -> u64 {
    let Some(gains) = gains else { return 0 };
    let gains = gains.map(|g| g.clamp(-EQ_MAX_DB, EQ_MAX_DB));
    if gains == [0; BANDS] {
        return 0;
    }
    gains.iter().enumerate().fold(1 << 63, |bits, (i, &g)| {
        bits | u64::from((g + EQ_MAX_DB) as u8) << (i * 5)
    })
}

fn unpack(bits: u64) -> [i8; BANDS] {
    std::array::from_fn(|i| ((bits >> (i * 5)) & 31) as i8 - EQ_MAX_DB)
}

/// Peaking biquad (RBJ): b0, b1, b2, a1, a2.
type Coefficients = [f64; 5];

const IDENTITY: Coefficients = [1.0, 0.0, 0.0, 0.0, 0.0];

fn peaking(frequency: f64, gain: i8, rate: f64) -> Coefficients {
    // A band close to Nyquist (e.g. 8 kHz on a 16 kHz headset) is skipped.
    if gain == 0 || frequency >= 0.45 * rate {
        return IDENTITY;
    }
    let amplitude = 10f64.powf(f64::from(gain) / 40.0);
    let angle = TAU * frequency / rate;
    let alpha = angle.sin() / (2.0 * Q);
    let a0 = 1.0 + alpha / amplitude;
    let middle = -2.0 * angle.cos() / a0;
    [
        (1.0 + alpha * amplitude) / a0,
        middle,
        (1.0 - alpha * amplitude) / a0,
        middle,
        (1.0 - alpha / amplitude) / a0,
    ]
}

/// The filters of one setting and their memory.
struct Chain {
    coefficients: [Coefficients; BANDS],
    /// Attenuated by the peak of the combined curve so the audio does not clip.
    preamp: f64,
    state: Vec<[[f64; 2]; BANDS]>,
}

impl Chain {
    fn new(bits: u64, rate: u32, channels: usize) -> Option<Self> {
        if bits == 0 {
            return None;
        }
        let rate = f64::from(rate);
        let gains = unpack(bits);
        let coefficients = std::array::from_fn(|i| peaking(f64::from(EQ_BANDS[i]), gains[i], rate));
        Some(Self {
            preamp: 1.0 / peak(&coefficients, rate).max(1.0),
            coefficients,
            state: vec![[[0.0; 2]; BANDS]; channels],
        })
    }

    /// The filtered sample, without the level reduction.
    fn filter(&mut self, channel: usize, sample: f64) -> f64 {
        let mut x = sample;
        for (c, z) in self.coefficients.iter().zip(&mut self.state[channel]) {
            let y = c[0] * x + z[0];
            z[0] = c[1] * x - c[3] * y + z[1];
            z[1] = c[2] * x - c[4] * y;
            // Keep denormals from loading the CPU during long silence.
            for v in z {
                if v.abs() < 1e-20 {
                    *v = 0.0;
                }
            }
            x = y;
        }
        x
    }
}

/// The largest boost of all bands combined (neighbours add up).
fn peak(coefficients: &[Coefficients; BANDS], rate: f64) -> f64 {
    const POINTS: u32 = 512;
    let top = (0.5 * rate).min(22_000.0);
    (0..=POINTS)
        .map(|i| {
            let frequency = 10.0 * (top / 10.0).powf(f64::from(i) / f64::from(POINTS));
            let w = (TAU * frequency / rate).min(PI);
            coefficients.iter().map(|c| magnitude(c, w)).product()
        })
        .fold(0.0, f64::max)
}

fn magnitude(&[b0, b1, b2, a1, a2]: &Coefficients, w: f64) -> f64 {
    let part = |c0: f64, c1: f64, c2: f64| {
        let re = c0 + c1 * w.cos() + c2 * (2.0 * w).cos();
        let im = c1 * w.sin() + c2 * (2.0 * w).sin();
        re.hypot(im)
    };
    part(b0, b1, b2) / part(1.0, a1, a2)
}

/// The equalizer of one stream.
#[derive(Default)]
pub(crate) struct Equalizer {
    bits: u64,
    current: Option<Chain>,
    /// While a transition is running: the old chain and the remaining frames.
    old: Option<Chain>,
    left: u32,
    length: u32,
}

impl Equalizer {
    /// A new setting. If a transition is running, it waits until that finishes.
    pub(crate) fn set(&mut self, bits: u64, rate: u32, channels: usize) {
        if bits == self.bits || self.left > 0 {
            return;
        }
        self.bits = bits;
        self.old = std::mem::replace(&mut self.current, Chain::new(bits, rate, channels));
        self.length = rate * BLEND_MS / 1000;
        self.left = self.length;
    }

    /// On seek and track change: leftovers of the old audio must not carry over.
    pub(crate) fn reset(&mut self) {
        (self.old, self.left) = (None, 0);
        if let Some(chain) = &mut self.current {
            chain.state.fill([[0.0; 2]; BANDS]);
        }
    }

    /// The next sample; `channel` is its position within the frame. When off, the input
    /// is returned bit for bit.
    pub(crate) fn process(&mut self, channel: usize, sample: f32) -> f32 {
        if self.left == 0 && self.current.is_none() {
            return sample;
        }
        let mut new = run(&mut self.current, channel, sample);
        if self.left > 0 {
            let old = run(&mut self.old, channel, sample);
            let mix = f64::from(self.left) / f64::from(self.length);
            new += (old - new) * mix;
            if channel + 1 == self.channels() {
                self.left -= 1;
                if self.left == 0 {
                    self.old = None;
                }
            }
        }
        new.clamp(-1.0, 1.0) as f32
    }

    fn channels(&self) -> usize {
        let chain = self.current.as_ref().or(self.old.as_ref());
        chain.map_or(1, |c| c.state.len())
    }
}

fn run(chain: &mut Option<Chain>, channel: usize, sample: f32) -> f64 {
    match chain {
        Some(chain) => chain.filter(channel, f64::from(sample)) * chain.preamp,
        None => f64::from(sample),
    }
}

#[cfg(test)]
mod tests;
