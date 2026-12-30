use super::*;

fn flat_but(band: usize, gain: i8) -> [i8; BANDS] {
    std::array::from_fn(|i| if i == band { gain } else { 0 })
}

/// Level of a sine after filtering, in dB; the level reduction is not counted.
fn response(gains: [i8; BANDS], frequency: f64, rate: u32) -> f64 {
    let mut chain = Chain::new(pack(Some(gains)), rate, 1).unwrap();
    let (skip, count) = (rate as usize, rate as usize);
    let (mut input, mut output) = (0.0, 0.0);
    for i in 0..skip + count {
        let x = 0.1 * (TAU * frequency * i as f64 / f64::from(rate)).sin();
        let y = chain.filter(0, x);
        if i >= skip {
            input += x * x;
            output += y * y;
        }
    }
    10.0 * (output / input).log10()
}

#[test]
fn every_band_boosts_and_cuts_at_its_frequency() {
    for rate in [44_100, 48_000, 192_000] {
        for (band, &frequency) in EQ_BANDS.iter().enumerate() {
            for gain in [-12, 6] {
                let got = response(flat_but(band, gain), frequency.into(), rate);
                let wanted = f64::from(gain);
                assert!((got - wanted).abs() < 0.2, "{rate} {frequency}: {got}");
            }
            // Two octaves away there is almost no effect.
            let far = if band < 5 {
                frequency * 16
            } else {
                frequency / 16
            };
            let got = response(flat_but(band, 12), far.into(), rate);
            assert!(got.abs() < 1.0, "{rate} {frequency} → {far}: {got}");
        }
    }
}

#[test]
fn packing_keeps_every_gain_and_flat_is_off() {
    let gains = [-12, -7, -1, 0, 1, 5, 12, 3, -3, 9];
    assert_eq!(unpack(pack(Some(gains))), gains);
    assert_eq!(pack(Some([0; BANDS])), 0);
    assert_eq!(pack(None), 0);
    assert_eq!(unpack(pack(Some([100; BANDS]))), [EQ_MAX_DB; BANDS]);
}

/// Processes a stereo stream in chunks of `chunk` samples.
fn apply(eq: &mut Equalizer, input: &[f32], chunk: usize) -> Vec<f32> {
    input
        .chunks(chunk)
        .flat_map(|part| {
            part.iter()
                .enumerate()
                .map(|(i, &s)| eq.process(i % 2, s))
                .collect::<Vec<_>>()
        })
        .collect()
}

fn stereo(frequency: f64, amplitude: f64, frames: usize) -> Vec<f32> {
    (0..frames)
        .flat_map(|i| {
            let x = amplitude * (TAU * frequency * i as f64 / 48_000.0).sin();
            [x as f32, 0.0]
        })
        .collect()
}

fn equalizer(gains: [i8; BANDS]) -> Equalizer {
    let mut eq = Equalizer::default();
    eq.set(pack(Some(gains)), 48_000, 2);
    eq
}

#[test]
fn off_is_bit_exact() {
    let input = stereo(440.0, 1.0, 1000);
    let mut eq = Equalizer::default();
    eq.set(0, 48_000, 2);
    assert_eq!(apply(&mut eq, &input, 64), input);
}

#[test]
fn chunk_size_does_not_matter_and_channels_are_independent() {
    let input = stereo(1000.0, 0.3, 4000);
    let whole = apply(&mut equalizer(flat_but(5, 6)), &input, input.len());
    let parts = apply(&mut equalizer(flat_but(5, 6)), &input, 14);
    assert_eq!(whole, parts);
    assert!(whole.iter().skip(1).step_by(2).all(|&s| s == 0.0));
}

#[test]
fn full_boost_never_clips() {
    for frequency in [31.0, 90.0, 1000.0, 1414.0, 16_000.0] {
        let input = stereo(frequency, 1.0, 48_000);
        let out = apply(&mut equalizer([EQ_MAX_DB; BANDS]), &input, 512);
        // After the transition: the peak is attenuated by the curve's peak.
        let peak = out[24_000..].iter().fold(0.0f32, |p, s| p.max(s.abs()));
        assert!(peak <= 1.0, "{frequency}: {peak}");
        assert!(peak > 0.05, "{frequency}: {peak}");
    }
}

#[test]
fn a_low_device_rate_stays_finite() {
    let mut eq = Equalizer::default();
    eq.set(pack(Some([EQ_MAX_DB; BANDS])), 16_000, 1);
    for i in 0..16_000 {
        let out = eq.process(0, if i % 2 == 0 { 1.0 } else { -1.0 });
        assert!(out.is_finite() && out.abs() <= 1.0);
    }
}

#[test]
fn a_change_while_playing_does_not_jump() {
    let input = stereo(100.0, 0.3, 48_000);
    let mut eq = equalizer(flat_but(9, 3));
    let mut out = apply(&mut eq, &input[..20_000], 512);
    // A second change arriving before the transition ends is applied later.
    eq.set(pack(Some(flat_but(2, -12))), 48_000, 2);
    out.extend(apply(&mut eq, &input[20_000..20_200], 64));
    eq.set(0, 48_000, 2);
    out.extend(apply(&mut eq, &input[20_200..30_000], 512));
    eq.set(0, 48_000, 2);
    out.extend(apply(&mut eq, &input[30_000..], 512));
    let step = |s: &[f32]| {
        let left: Vec<f32> = s.iter().step_by(2).copied().collect();
        left.windows(2)
            .fold(0.0f32, |d, w| d.max((w[1] - w[0]).abs()))
    };
    // The largest difference between neighbouring samples of a 100 Hz sine is ≈ 0.004.
    assert!(step(&out[1000..]) < 0.008, "{}", step(&out[1000..]));
    assert_eq!(out[40_000..], input[40_000..]);
}

/// CPU cost: `cargo test -p musiq-core --release eq_cost -- --ignored --nocapture`.
#[test]
#[ignore = "benchmark"]
fn eq_cost() {
    for rate in [48_000, 192_000] {
        let mut eq = Equalizer::default();
        eq.set(pack(Some([3; BANDS])), rate, 2);
        let frames = rate as usize * 60;
        let started = std::time::Instant::now();
        let mut sum = 0.0;
        for i in 0..frames {
            let x = ((i % 101) as f32 - 50.0) / 101.0;
            sum += eq.process(0, x) + eq.process(1, -x);
        }
        let share = started.elapsed().as_secs_f64() / 60.0 * 100.0;
        println!("{rate} Hz stereo: {share:.3}% of one core ({sum})");
    }
}
