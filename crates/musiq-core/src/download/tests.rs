//! The manager's queue without network; one `#[ignore]` test uses the real network.

use std::sync::mpsc::channel;

use super::*;
use crate::api::Command;

fn request(url: &str, folder: PathBuf) -> Arc<DownloadRequest> {
    Arc::new(DownloadRequest {
        url: url.into(),
        title: "Title".into(),
        artist: "Artist".into(),
        album: String::new(),
        duration: None,
        cover: None,
        folder,
    })
}

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("musiq-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

/// The next event of the manager.
fn event(msgs: &Receiver<Msg>) -> Event {
    loop {
        if let Msg::Download(event) = msgs.recv_timeout(Duration::from_secs(120)).unwrap() {
            return *event;
        }
    }
}

#[test]
fn a_missing_program_fails_and_the_entry_can_be_removed() {
    let (own, tasks) = channel();
    let (msgs, received) = channel();
    let dir = temp("no-tool");
    let mut manager = Manager {
        tools: dir.join("bin"),
        staging: dir.join("staging"),
        own,
        msgs,
        program: None,
        list: Vec::new(),
        queue: VecDeque::new(),
        next_id: 0,
        running: None,
        resolving: None,
        installing: None,
        updating: None,
        release: None,
        stopping: Vec::new(),
    };
    manager.handle(Task::Start(request("https://example.com", dir.clone())));
    let Event::Downloads(list) = event(&received) else {
        panic!("no list");
    };
    assert_eq!(list[0].state, DownloadState::Failed(DownloadError::Tool));
    manager.handle(Task::Cancel(list[0].id));
    assert!(matches!(event(&received), Event::Downloads(list) if list.is_empty()));
    manager.handle(Task::Resolve {
        request: 7,
        url: "https://example.com".into(),
    });
    assert!(matches!(
        event(&received),
        Event::Resolved {
            request: 7,
            result: Err(DownloadError::Tool)
        }
    ));
    drop(tasks);
}

/// Installs the program, looks a free video up and downloads it:
/// `cargo test -p musiq-core real_download -- --ignored --nocapture`.
#[test]
#[ignore = "uses the network"]
fn real_download() {
    let dir = temp("real");
    let (own, tasks) = channel();
    let (msgs, received) = channel();
    let (tools, staging, sender) = (dir.join("bin"), dir.join("staging"), own.clone());
    let manager = thread::spawn(move || run(tasks, sender, msgs, tools, staging));
    own.send(Task::Install).unwrap();
    loop {
        match event(&received) {
            Event::Downloader(Downloader::Ready) if dir.join("bin").exists() => break,
            Event::Downloader(Downloader::Failed(error)) => panic!("install: {error:?}"),
            _ => {}
        }
    }
    let url = "https://www.youtube.com/watch?v=jNQXAC9IVRw".to_owned();
    own.send(Task::Resolve { request: 1, url }).unwrap();
    let preview = loop {
        if let Event::Resolved { result, .. } = event(&received) {
            break result.unwrap();
        }
    };
    println!(
        "{} / {:?} / {:?} / cover {:?}",
        preview.title,
        preview.artist,
        preview.duration,
        preview.cover.as_ref().map(|c| c.len())
    );
    let folder = dir.join("library");
    let mut wanted = (*request(&preview.url, folder.clone())).clone();
    wanted.duration = preview.duration;
    wanted.cover = preview.cover;
    own.send(Task::Start(Arc::new(wanted))).unwrap();
    loop {
        match received.recv_timeout(Duration::from_secs(120)).unwrap() {
            Msg::Downloaded(at) => {
                assert_eq!(at, folder);
                break;
            }
            Msg::Download(event) => {
                if let Event::Downloads(list) = *event {
                    for download in list.iter() {
                        println!("{:?}", download.state);
                        assert!(!matches!(download.state, DownloadState::Failed(_)));
                    }
                }
            }
            _ => {}
        }
    }
    let file = folder.join("Artist - Title.m4a");
    assert!(file.metadata().unwrap().len() > 10_000);
    // A second one, cancelled at once: shutdown must not leave a process or a file.
    let big = "https://www.youtube.com/watch?v=aqz-KE-bpKQ";
    own.send(Task::Start(request(big, folder.clone()))).unwrap();
    thread::sleep(Duration::from_secs(3));
    let started = Instant::now();
    own.send(Task::Shutdown).unwrap();
    manager.join().unwrap();
    assert!(started.elapsed() < Duration::from_secs(15));
    assert_eq!(fs::read_dir(&folder).unwrap().count(), 1);
    // The program just run may still be locked for a moment on Windows.
    let _ = fs::remove_dir_all(dir);
}

/// Through the public commands: the downloaded song must appear in the library.
#[test]
#[ignore = "uses the network"]
fn real_download_reaches_the_library() {
    let dir = temp("e2e");
    let dirs = crate::Dirs {
        config: dir.join("config"),
        data: dir.join("data"),
        cache: dir.join("cache"),
    };
    let (core, events) = crate::start(Some(dirs), Arc::new(|| {}));
    let next = || events.recv_timeout(Duration::from_secs(180)).unwrap();
    core.send(Command::InstallDownloader);
    // The program may also be on `PATH`: wait for the installed one.
    while !(matches!(next(), Event::Downloader(Downloader::Ready))
        && dir.join("data/bin").join(install::PROGRAM).is_file())
    {}
    core.send(Command::ResolveLink {
        request: 1,
        url: "https://www.youtube.com/watch?v=jNQXAC9IVRw".into(),
    });
    let preview = loop {
        if let Event::Resolved { result, .. } = next() {
            break result.unwrap();
        }
    };
    let folder = dir.join("music");
    core.send(Command::Download(Arc::new(DownloadRequest {
        url: preview.url,
        title: "Zoo".into(),
        artist: "Jawed".into(),
        album: "Test".into(),
        duration: preview.duration,
        cover: preview.cover,
        folder: folder.clone(),
    })));
    let track = loop {
        if let Event::Library(library) = next()
            && let Some(track) = library.tracks().first()
        {
            break track.clone();
        }
    };
    assert_eq!(track.title.as_deref(), Some("Zoo"));
    assert_eq!(track.artist.as_deref(), Some("Jawed"));
    assert_eq!(track.album.as_deref(), Some("Test"));
    assert!(track.duration.is_some());
    assert!(track.path.starts_with(&folder));
    core.send(Command::LoadCover(track.id));
    loop {
        if let Event::Cover { path, .. } = next() {
            assert!(path.is_some(), "no cover in the file");
            break;
        }
    }
    drop(core);
    let _ = fs::remove_dir_all(dir);
}
