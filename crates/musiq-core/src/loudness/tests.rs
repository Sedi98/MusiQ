use std::sync::mpsc::channel;

use super::*;

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

/// 3 s, 48 kHz, 16-bit stereo (or mono) 997 Hz sine WAV.
fn wav(path: &Path, amplitude: f32, channels: u16) {
    let frames = 48_000u32 * 3;
    let data = frames * u32::from(channels) * 2;
    let mut bytes = Vec::new();
    bytes.extend_from_slice(b"RIFF");
    bytes.extend((36 + data).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend(16u32.to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(channels.to_le_bytes());
    bytes.extend(48_000u32.to_le_bytes());
    bytes.extend((48_000 * u32::from(channels) * 2).to_le_bytes());
    bytes.extend((channels * 2).to_le_bytes());
    bytes.extend(16u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend(data.to_le_bytes());
    for n in 0..frames {
        let angle = std::f32::consts::TAU * 997.0 * n as f32 / 48_000.0;
        let sample = (angle.sin() * amplitude * 32767.0) as i16;
        for _ in 0..channels {
            bytes.extend(sample.to_le_bytes());
        }
    }
    std::fs::write(path, bytes).unwrap();
}

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("musiq-loudness-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Runs a task and updates `known`; returns how many results arrived.
fn analyze(groups: &[Vec<PathBuf>], known: &mut HashMap<PathBuf, Measured>) -> usize {
    let (msgs, inbox) = channel();
    let job = Job {
        groups: groups.to_vec(),
        known: known.clone(),
        cancel: Arc::default(),
        generation: 1,
    };
    work(job, &msgs);
    let mut count = 0;
    let mut last = None;
    for msg in inbox.try_iter() {
        let Msg::Loudness(report) = msg else {
            panic!("{msg:?}");
        };
        count += report.entries.len();
        last = Some((report.done, report.total));
        known.extend(report.entries);
    }
    let total = groups.iter().map(Vec::len).sum();
    assert_eq!(last, Some((total, total)));
    count
}

#[test]
fn a_full_scale_997_hz_sine_is_measured_by_the_standard() {
    let dir = temp("standard");
    let (stereo, mono) = (dir.join("stereo.wav"), dir.join("mono.wav"));
    wav(&stereo, 0.1, 2);
    wav(&mono, 0.1, 1);
    let cancel = AtomicBool::new(false);
    for path in [stereo, mono] {
        // -20 dBFS stereo sine = -20 LUFS; mono is the same from both speakers.
        let state = measure(&path, &cancel).unwrap();
        let loudness = state.loudness_global().unwrap();
        assert!((loudness + 20.0).abs() < 0.2, "{path:?}: {loudness}");
        assert!((peak(&state) - 0.1).abs() < 0.001);
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn an_album_shares_one_gain_and_is_remeasured_when_it_changes() {
    let dir = temp("album");
    let (loud, quiet, third) = (dir.join("a.wav"), dir.join("b.wav"), dir.join("c.wav"));
    wav(&loud, 0.5, 2);
    wav(&quiet, 0.05, 2);
    wav(&third, 0.5, 2);
    let mut known = HashMap::new();
    let groups = [vec![loud.clone(), quiet.clone()]];
    analyze(&groups, &mut known);
    let (a, b) = (known[&loud].gains, known[&quiet].gains);
    assert!((b.track.0.unwrap() - a.track.0.unwrap() - 20.0).abs() < 0.2);
    assert_eq!(a.album, b.album);
    assert_eq!(a.album.1, a.track.1);
    // Nothing is measured on the next launch.
    assert_eq!(analyze(&groups, &mut known), 0);
    // When the album grows, all of it is measured again.
    let groups = [vec![loud.clone(), quiet.clone(), third]];
    assert!(analyze(&groups, &mut known) >= 3);
    // So is a changed file.
    wav(&loud, 0.25, 2);
    let file = File::options().write(true).open(&loud).unwrap();
    file.set_modified(SystemTime::UNIX_EPOCH).unwrap();
    drop(file);
    analyze(&groups, &mut known);
    assert!((known[&loud].gains.track.0.unwrap() - a.track.0.unwrap() - 6.0).abs() < 0.2);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn silent_broken_and_missing_files_get_no_gain_and_are_not_retried() {
    let dir = temp("broken");
    let (silent, broken) = (dir.join("silent.wav"), dir.join("broken.mp3"));
    wav(&silent, 0.0, 2);
    std::fs::write(&broken, b"junk").unwrap();
    let groups = [
        vec![silent.clone()],
        vec![broken.clone()],
        vec![dir.join("missing.flac")],
    ];
    let mut known = HashMap::new();
    analyze(&groups, &mut known);
    // A missing file does not end up in the cache.
    assert_eq!(known.len(), 2);
    assert!(known.values().all(|m| m.gains.is_empty()), "{known:?}");
    assert_eq!(analyze(&groups, &mut known), 0);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_cancelled_job_reports_nothing() {
    let (msgs, inbox) = channel();
    let job = Job {
        groups: vec![vec![fixture("sine.flac")]],
        known: HashMap::new(),
        cancel: Arc::new(AtomicBool::new(true)),
        generation: 1,
    };
    work(job, &msgs);
    assert!(inbox.try_recv().is_err());
}

#[test]
fn an_unreachable_file_keeps_its_measurement() {
    let dir = temp("unplugged");
    let (path, away) = (dir.join("a.wav"), dir.join("away.wav"));
    wav(&path, 0.5, 2);
    let groups = [vec![path.clone()]];
    let mut known = HashMap::new();
    analyze(&groups, &mut known);
    let before = known[&path].clone();
    std::fs::rename(&path, &away).unwrap();
    assert_eq!(analyze(&groups, &mut known), 0);
    assert_eq!(known[&path], before);
    std::fs::rename(&away, &path).unwrap();
    assert_eq!(analyze(&groups, &mut known), 0);
    std::fs::remove_dir_all(dir).unwrap();
}
