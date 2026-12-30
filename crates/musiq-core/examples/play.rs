//! Plays one file: `cargo run -p musiq-core --example play -- <file> [volume 0..1]`

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::RecvTimeoutError;
use std::thread;
use std::time::{Duration, SystemTime};

use musiq_core::api::{Command, Event, Library, PlaybackState, Track, TrackId};

fn main() {
    let mut args = std::env::args().skip(1);
    let Some(path) = args.next().map(PathBuf::from) else {
        eprintln!("usage: play <file> [volume 0..1]");
        std::process::exit(2);
    };
    let volume = args.next().and_then(|v| v.parse().ok()).unwrap_or(1.0);

    let (core, events) = musiq_core::start(None, Arc::new(|| {}));
    core.set_library(Arc::new(Library::new(vec![Track {
        id: TrackId(0),
        path,
        title: None,
        artist: None,
        album_artist: None,
        album: None,
        genre: None,
        year: None,
        disc: None,
        number: None,
        duration: None,
        added: SystemTime::now(),
    }])));
    core.send(Command::SetVolume(volume));
    core.send(Command::PlayFrom {
        tracks: [TrackId(0)].into(),
        index: 0,
    });

    let mut player = None;
    let mut started = false;
    loop {
        match events.recv_timeout(Duration::from_secs(1)) {
            Ok(Event::Player(snapshot)) => {
                println!("{:?} (duration {:.1?})", snapshot.state, snapshot.duration);
                match snapshot.state {
                    PlaybackState::Stopped if started => break,
                    PlaybackState::Stopped => {}
                    _ => started = true,
                }
                player = Some(snapshot);
            }
            Ok(Event::Error(error)) => {
                eprintln!("error: {error:?}");
                std::process::exit(1);
            }
            Ok(_) => {}
            Err(RecvTimeoutError::Timeout) => {
                if let Some(player) = &player {
                    println!("  {:.1?}", player.position.get());
                }
            }
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    // Let the last samples in the device's own buffer play.
    thread::sleep(Duration::from_millis(300));
}
