use std::time::SystemTime;

use super::*;

fn snapshot(state: PlaybackState, track: Option<u32>, volume: f32) -> PlayerSnapshot {
    PlayerSnapshot {
        state,
        track: track.map(TrackId),
        duration: Duration::from_secs(60),
        volume,
        repeat: Default::default(),
        shuffle: false,
        sleep: musiq_core::api::Sleep::Off,
        position: Default::default(),
    }
}

fn player(state: PlaybackState, track: u32) -> Event {
    Event::Player(snapshot(state, Some(track), 1.0))
}

fn folder(status: FolderStatus) -> Folder {
    Folder {
        path: "m".into(),
        tracks: 0,
        status,
    }
}

fn one_track() -> Arc<Library> {
    Arc::new(Library::new(vec![Track {
        id: TrackId(1),
        path: "m/Name.mp3".into(),
        title: None,
        artist: None,
        album_artist: None,
        album: None,
        genre: None,
        year: None,
        disc: None,
        number: None,
        duration: None,
        added: SystemTime::UNIX_EPOCH,
    }]))
}

#[test]
fn content_follows_library_and_folders() {
    let mut state = State::default();
    let now = Instant::now();
    assert_eq!(state.content(), Content::Loading);

    state.apply(Event::Library(Arc::new(Library::default())), now);
    assert_eq!(state.content(), Content::NoFolders);

    for status in [FolderStatus::Queued, FolderStatus::Scanning { found: 0 }] {
        state.apply(Event::Folders([folder(status)].into()), now);
        assert_eq!(state.content(), Content::Scanning);
    }

    state.apply(Event::Folders([folder(FolderStatus::Idle)].into()), now);
    assert_eq!(state.content(), Content::NoTracks);

    state.apply(Event::Library(one_track()), now);
    assert_eq!(state.content(), Content::Ready);
}

#[test]
fn scan_line_sums_found_and_shows_unreadable_after_scans() {
    let mut state = State::default();
    let now = Instant::now();
    let folders = [
        folder(FolderStatus::Unreadable),
        folder(FolderStatus::Scanning { found: 3 }),
        folder(FolderStatus::Scanning { found: 4 }),
        folder(FolderStatus::Queued),
    ];
    state.apply(Event::Folders(folders.into()), now);
    assert_eq!(state.scan_line(), Some(ScanLine::Scanning(7)));

    state.apply(
        Event::Folders([folder(FolderStatus::Unreadable)].into()),
        now,
    );
    assert_eq!(state.scan_line(), Some(ScanLine::Unreadable));

    state.apply(Event::Folders([folder(FolderStatus::Idle)].into()), now);
    assert_eq!(state.scan_line(), None);
}

#[test]
fn file_toast_learns_skip_from_next_snapshot_and_expires() {
    let mut state = State::default();
    let now = Instant::now();
    state.apply(Event::Error(PlayerError::File(TrackId(1))), now);
    state.apply(player(PlaybackState::Loading, 2), now);
    // A later snapshot neither removes the notice nor changes its text.
    state.apply(player(PlaybackState::Stopped, 2), now);
    assert!(matches!(
        state.toast,
        Some((
            Toast::File {
                skipped: Some(true),
                ..
            },
            _
        ))
    ));
    let later = now + Duration::from_secs(5);
    assert_eq!(state.expire_toast(later), Some(Duration::from_secs(3)));
    assert_eq!(state.expire_toast(now + TOAST_LIFE), None);
    assert!(state.toast.is_none());
}

#[test]
fn all_failed_stays_until_closed() {
    let mut state = State::default();
    let now = Instant::now();
    state.apply(Event::Error(PlayerError::File(TrackId(1))), now);
    state.apply(Event::Error(PlayerError::AllFailed), now);
    assert_eq!(state.expire_toast(now + TOAST_LIFE * 2), None);
    assert!(matches!(state.toast, Some((Toast::AllFailed, _))));
}

#[test]
fn device_error_clears_only_on_playing() {
    let mut state = State::default();
    let now = Instant::now();
    state.apply(Event::Error(PlayerError::Device), now);
    for keeps in [PlaybackState::Paused, PlaybackState::Loading] {
        state.apply(player(keeps, 1), now);
        assert!(state.device_error);
    }
    state.apply(player(PlaybackState::Playing, 1), now);
    assert!(!state.device_error);
}

#[test]
fn cover_is_requested_once_per_track() {
    let mut state = State::default();
    let now = Instant::now();
    let first = state.apply(player(PlaybackState::Loading, 1), now);
    assert!(matches!(first, Some(Command::LoadCover(TrackId(1)))));
    assert!(
        state
            .apply(player(PlaybackState::Playing, 1), now)
            .is_none()
    );

    // A cache file that cannot be opened is requested only once more.
    let gone: Arc<Path> = Path::new("missing.jpg").into();
    let reply = || Event::Cover {
        track: TrackId(1),
        path: Some(gone.clone()),
    };
    assert!(state.apply(reply(), now).is_some());
    assert!(state.apply(reply(), now).is_none());
}

#[test]
fn drag_is_kept_until_the_sent_value_is_answered() {
    let mut state = State::default();
    let now = Instant::now();
    state.seek.value = Some(10.0);
    state.apply(player(PlaybackState::Playing, 1), now);
    assert_eq!(state.seek.value, Some(10.0));
    state.seek.sent = true;
    state.apply(player(PlaybackState::Playing, 1), now);
    assert_eq!(state.seek.value, None);
}

#[test]
fn mute_returns_to_previous_volume() {
    let mut state = State::default();
    let now = Instant::now();
    let volume = |command| match command {
        Some(Command::SetVolume(v)) => v,
        other => panic!("{other:?}"),
    };
    let at = |state: &mut State, v| {
        state.apply(
            Event::Player(snapshot(PlaybackState::Stopped, None, v)),
            now,
        );
    };
    at(&mut state, 0.0);
    assert_eq!(volume(state.toggle_mute()), 1.0);
    at(&mut state, 0.4);
    assert_eq!(volume(state.toggle_mute()), 0.0);
    at(&mut state, 0.0);
    assert_eq!(volume(state.toggle_mute()), 0.4);

    // The previous volume is remembered when the slider is dragged to zero too.
    at(&mut state, 0.7);
    at(&mut state, 0.0);
    assert_eq!(volume(state.toggle_mute()), 0.7);
}

#[test]
fn missing_tags_and_grouped_count() {
    let library = one_track();
    let track = &library.tracks()[0];
    assert_eq!(title(track), "Name");
    assert_eq!(artist(track), "Unknown artist");
    assert_eq!(count(7), "7");
    assert_eq!(count(1248), "1\u{a0}248");
    assert_eq!(count(1_000_000), "1\u{a0}000\u{a0}000");
    assert_eq!(plural(0, "track"), "0 tracks");
    assert_eq!(plural(1, "track"), "1 track");
    assert_eq!(plural(1248, "track"), "1\u{a0}248 tracks");
}

#[test]
fn cover_reply_is_decoded_from_the_cache_file() {
    let path = std::env::temp_dir().join(format!("musiq-cover-{}.jpg", std::process::id()));
    image::RgbImage::new(8, 8).save(&path).unwrap();
    let mut state = State::default();
    let now = Instant::now();
    state.apply(player(PlaybackState::Playing, 1), now);
    let reply = Event::Cover {
        track: TrackId(1),
        path: Some(path.as_path().into()),
    };
    assert!(state.apply(reply, now).is_none());
    std::fs::remove_file(&path).unwrap();
    assert_eq!(state.cover.rounded.as_ref().map(Bitmap::size), Some((8, 8)));
}
