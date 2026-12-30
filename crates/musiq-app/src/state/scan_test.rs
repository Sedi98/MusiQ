//! Scan events of the real core go through `State` (no audio device needed).

use std::sync::Arc;
use std::time::{Duration, Instant};

use musiq_core::Dirs;
use musiq_core::api::Command;

use super::{Content, State};

#[test]
fn real_scan_events_end_ready_without_a_scan_line() {
    let root = std::env::temp_dir().join(format!("musiq-ui-scan-{}", std::process::id()));
    let music = root.join("music");
    std::fs::create_dir_all(&music).unwrap();
    let fixtures = concat!(env!("CARGO_MANIFEST_DIR"), "/../musiq-core/tests/fixtures");
    let names = [
        "sine.mp3",
        "sine.m4a",
        "sine.flac",
        "sine.ogg",
        "sine.opus",
        "sine-alac.m4a",
    ];
    for name in names {
        std::fs::copy(format!("{fixtures}/{name}"), music.join(name)).unwrap();
    }
    let dirs = Dirs {
        config: root.join("config"),
        data: root.join("data"),
        cache: root.join("cache"),
    };

    let (core, events) = musiq_core::start(Some(dirs), Arc::new(|| {}));
    core.send(Command::ScanFolder(music));
    let mut state = State::default();
    let deadline = Instant::now() + Duration::from_secs(10);
    let ready = |state: &State| state.content() == Content::Ready && state.scan_line().is_none();
    while !ready(&state) {
        let left = deadline.saturating_duration_since(Instant::now());
        let event = events.recv_timeout(left).expect("scan did not finish");
        state.apply(event, Instant::now());
    }
    assert_eq!(state.library.as_ref().unwrap().tracks().len(), names.len());

    drop(core);
    std::fs::remove_dir_all(root).unwrap();
}
