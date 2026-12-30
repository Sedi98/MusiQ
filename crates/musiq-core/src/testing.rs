//! Sample files for tests: a 3-second 440 Hz, 48 kHz stereo sine (0.2).

use std::path::PathBuf;
use std::sync::OnceLock;

/// One sample for every supported codec / container.
pub(crate) const SINES: [&str; 8] = [
    "sine.mp3",
    "sine.m4a",
    "sine.flac",
    "sine.ogg",
    "sine.opus",
    "sine-alac.m4a",
    "sine.wav",
    "sine.aiff",
];

/// The compressed ones are in the repo; WAV and AIFF (~570 KB each) are generated here.
pub(crate) fn fixture(name: &str) -> PathBuf {
    static PCM: OnceLock<PathBuf> = OnceLock::new();
    if !matches!(name, "sine.wav" | "sine.aiff") {
        return PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(name);
    }
    let dir = PCM.get_or_init(|| {
        let dir = std::env::temp_dir().join(format!("musiq-pcm-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("sine.wav"), wav()).unwrap();
        std::fs::write(dir.join("sine.aiff"), aiff()).unwrap();
        dir
    });
    dir.join(name)
}

const RATE: u32 = 48_000;
const FRAMES: u32 = RATE * 3;

fn samples() -> impl Iterator<Item = i16> {
    (0..FRAMES).flat_map(|i| {
        let angle = std::f64::consts::TAU * 440.0 * f64::from(i) / f64::from(RATE);
        let sample = (0.2 * angle.sin() * 32767.0).round() as i16;
        [sample, sample]
    })
}

fn wav() -> Vec<u8> {
    let data = FRAMES * 4;
    let mut out = Vec::new();
    out.extend(b"RIFF");
    out.extend((36 + data).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend([1u16, 2].into_iter().flat_map(u16::to_le_bytes));
    out.extend([RATE, RATE * 4].into_iter().flat_map(u32::to_le_bytes));
    out.extend([4u16, 16].into_iter().flat_map(u16::to_le_bytes));
    out.extend(b"data");
    out.extend(data.to_le_bytes());
    out.extend(samples().flat_map(i16::to_le_bytes));
    out
}

fn aiff() -> Vec<u8> {
    let data = FRAMES * 4;
    let mut out = Vec::new();
    out.extend(b"FORM");
    out.extend((4 + 26 + 16 + data).to_be_bytes());
    out.extend(b"AIFFCOMM");
    out.extend(18u32.to_be_bytes());
    out.extend(2u16.to_be_bytes());
    out.extend(FRAMES.to_be_bytes());
    out.extend(16u16.to_be_bytes());
    // 48000 in 80-bit "extended" format.
    out.extend([0x40, 0x0E, 0xBB, 0x80, 0, 0, 0, 0, 0, 0]);
    out.extend(b"SSND");
    out.extend((8 + data).to_be_bytes());
    out.extend([0; 8]);
    out.extend(samples().flat_map(i16::to_be_bytes));
    out
}
