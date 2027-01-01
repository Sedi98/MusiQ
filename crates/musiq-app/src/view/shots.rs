//! Draws every state without a window and writes PNGs, to check by eye:
//! `MUSIQ_SHOTS=<folder> cargo test -p musiq-app shots -- --ignored`

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};

use cpui::{Context, Key, Offscreen, Shortcut, Theme, Ui};
use musiq_core::api::{
    Command, Details, Event, FAVORITES, Folder, FolderStatus, Library, Lyrics, PlaybackState,
    PlayerError, PlayerSnapshot, Playlist, Repeat, Sleep, Track, TrackId,
};

use crate::nav::Detail;
use crate::state::{AsideTab, Page, State};
use crate::state::{Naming, Toast};
use crate::theme;

struct Shot(State, Vec<Command>);

thread_local! {
    static HOVER: std::cell::Cell<Option<(f32, f32)>> = const { std::cell::Cell::new(None) };
}

impl cpui::App for Shot {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        super::draw(ui, &mut self.0, &mut self.1);
    }
}

pub(super) fn library() -> Arc<Library> {
    let track = |id, title: &str, artist: &str| Track {
        id: TrackId(id),
        path: format!("m/{id}.mp3").into(),
        title: Some(title.into()),
        artist: Some(artist.into()),
        album_artist: None,
        album: None,
        genre: None,
        year: None,
        disc: None,
        number: None,
        duration: None,
        added: SystemTime::UNIX_EPOCH,
    };
    let mut tracks: Vec<_> = (1..1248).map(|id| track(id, "Air", "Artist")).collect();
    tracks.push(track(
        1248,
        "Unspoken words at midnight on top of the old iron bridge",
        "Marcus Hale and the City Chamber Orchestra",
    ));
    Arc::new(Library::new(tracks))
}

pub(super) fn folders(status: FolderStatus) -> Event {
    Event::Folders(
        [Folder {
            path: "m".into(),
            tracks: 0,
            status,
        }]
        .into(),
    )
}

/// Each of the four states, one with a long path.
pub(super) fn all_folders() -> Event {
    let folder = |path: &str, tracks, status| Folder {
        path: path.into(),
        tracks,
        status,
    };
    let long = r"C:\Users\Listener\Music\Archive_2019_2024_all_recordings_concerts_and_rehearsals\Azerbaijan";
    Event::Folders(
        [
            folder(long, 1248, FolderStatus::Idle),
            folder(r"D:\Music\Jazz", 0, FolderStatus::Scanning { found: 2310 }),
            folder(r"D:\Music\Classical", 0, FolderStatus::Queued),
            folder(r"E:\Disk", 56, FolderStatus::Unreadable),
        ]
        .into(),
    )
}

pub(super) fn player(state: PlaybackState, repeat: Repeat, shuffle: bool) -> Event {
    let snapshot = PlayerSnapshot {
        state,
        track: Some(TrackId(1248)),
        duration: std::time::Duration::from_secs(197),
        volume: 0.7,
        repeat,
        shuffle,
        sleep: Sleep::Off,
        position: Default::default(),
    };
    snapshot.position.set(std::time::Duration::from_secs(72));
    Event::Player(snapshot)
}

pub(super) fn state(events: Vec<Event>) -> State {
    let mut state = State::default();
    for event in events {
        state.apply(event, Instant::now());
    }
    state
}

/// One colored image per album; every third album has no cover.
fn cover_file(dir: &std::path::Path, album: u32) -> Option<Arc<std::path::Path>> {
    if album % 3 == 2 {
        return None;
    }
    let path = dir.join(format!("cover-{album}.jpg"));
    image::RgbImage::from_fn(320, 320, |x, y| {
        let base = album.wrapping_mul(97);
        image::Rgb([
            (base % 200) as u8 + (x / 8) as u8,
            (base * 3 % 200) as u8 + (y / 8) as u8,
            (base * 7 % 200) as u8 + ((x + y) / 16) as u8,
        ])
    })
    .save(&path)
    .unwrap();
    Some(path.into())
}

/// A few albums and artists; `TrackId / 100` = album number.
pub(super) fn catalog() -> Arc<Library> {
    let albums = [
        ("Songs of love", "Zach Keller", 12, 1),
        ("Midnight", "Aurora", 9, 1),
        (
            "Neon city",
            "Marcus Hale and the City Chamber Orchestra",
            14,
            2,
        ),
        (
            "Echoes of unspoken words on the iron bridge",
            "Aurora",
            6,
            1,
        ),
        ("Quiet snow", "Zach Keller", 8, 1),
        ("Fragrance", "Sabina", 10, 1),
        ("The road", "Elliot", 7, 1),
        ("Atoll", "Elliot", 5, 1),
    ];
    let mut tracks = Vec::new();
    for (album, (name, artist, len, discs)) in albums.into_iter().enumerate() {
        for i in 0..len {
            let id = album as u32 * 100 + i;
            let number = i * discs % len + 1;
            tracks.push(Track {
                id: TrackId(id),
                path: format!("m/{album}/{i:02}.mp3").into(),
                title: Some(format!("Song {number}, {name}")),
                artist: Some(artist.into()),
                album_artist: None,
                album: Some(name.into()),
                genre: ["Pop", "Jazz", "Mugham"].get(album % 4).map(|&g| g.into()),
                year: (album != 3).then_some(2015 + album as u32),
                disc: (discs > 1).then_some(i / (len / discs) + 1),
                number: Some(i % (len / discs) + 1),
                duration: Some(std::time::Duration::from_secs(150 + u64::from(i) * 13)),
                added: SystemTime::UNIX_EPOCH
                    + std::time::Duration::from_secs(u64::from(album as u32) * 86_400),
            });
        }
    }
    Arc::new(Library::new(tracks))
}

/// By track number: synced, plain or no lyrics.
fn details(track: u32) -> Details {
    let words = [
        "Night is falling on the city",
        "Lonely lights along the streets",
        "",
        "Your voice is still in my ears",
        "A window opens at the end of the long road and I am waiting there",
        "Come back",
        "Come back to me",
        "The sea is calm, the wind is still",
        "The morning breaks",
    ];
    let lyrics = match track % 3 {
        0 => Lyrics::Synced(
            (0..)
                .map(|i| Duration::from_secs(20 * i))
                .zip(words.map(String::from))
                .collect(),
        ),
        1 => Lyrics::Plain(words.map(String::from).into()),
        _ => Lyrics::None,
    };
    Details {
        lyrics,
        composer: Some("Zach Keller".into()),
        lyricist: Some("Sabina".into()),
        format: Some("FLAC".into()),
        bitrate: Some(1011),
        sample_rate: Some(44_100),
        channels: Some(2),
        size: Some(31_457_280),
        ..Details::default()
    }
}

/// A track played from an album with the right panel open.
fn now_playing(track: u32) -> State {
    // Checks a long file name too.
    let mut tracks = catalog().tracks().to_vec();
    for t in tracks.iter_mut().filter(|t| t.id.0 >= 200) {
        t.path =
            "m/07 - A very long file name that does not fit in the panel on one line.flac".into();
    }
    let snapshot = PlayerSnapshot {
        state: PlaybackState::Paused,
        track: Some(TrackId(track)),
        duration: Duration::from_secs(197),
        volume: 0.7,
        repeat: Repeat::Off,
        shuffle: false,
        sleep: Sleep::Off,
        position: Default::default(),
    };
    snapshot.position.set(Duration::from_secs(72));
    let queue = Event::Queue {
        tracks: [TrackId(track), TrackId(track + 1)].into(),
        current: 0,
    };
    let mut s = state(vec![
        folders(FolderStatus::Idle),
        Event::Library(Arc::new(Library::new(tracks))),
        Event::Player(snapshot),
        queue,
    ]);
    s.open_section(Page::Albums);
    s
}

fn save(dir: &std::path::Path, name: &str, theme: Theme, size: (f32, f32), state: State) {
    save_with(dir, name, theme, size, state, None, &[]);
}

/// `menu`: at the end this point is right-clicked.
fn save_with(
    dir: &std::path::Path,
    name: &str,
    theme: Theme,
    size: (f32, f32),
    state: State,
    menu: Option<(f32, f32)>,
    keys: &[Key],
) {
    let mut context = Context::new(theme);
    // `MUSIQ_ONLY=a,b` renders only those shots.
    if std::env::var("MUSIQ_ONLY").is_ok_and(|only| !only.split(',').any(|o| o == name)) {
        return;
    }
    let scale = std::env::var("MUSIQ_SCALE").map_or(1.0, |s| s.parse().unwrap());
    let mut target = Offscreen::with_fonts(size.0, size.1, scale, &crate::theme::fonts()).unwrap();
    let mut app = Shot(state, Vec::new());
    // The cursor is over the list: the hover color shows too.
    context.input.pointer = HOVER.get().or(Some((size.0 / 2.0, size.1 / 2.0)));
    // Widths are measured only on the second frame, and transitions must finish.
    for _ in 0..4 {
        context.frame(&mut target, &mut app);
    }
    // Cover requests are answered and decoded images are awaited.
    for _ in 0..3 {
        for command in std::mem::take(&mut app.1) {
            if let Command::LoadCover(track) = command {
                let path = cover_file(dir, track.0 / 100);
                let event = Event::Cover { track, path };
                app.0.apply(event, Instant::now());
            } else if let Command::LoadDetails(track) = command {
                let details = details(track.0).into();
                app.0
                    .apply(Event::Details { track, details }, Instant::now());
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(150));
        for _ in 0..3 {
            context.frame(&mut target, &mut app);
        }
    }
    if let Some(at) = menu {
        (context.input.pointer, context.input.secondary) = (Some(at), true);
        for _ in 0..4 {
            context.frame(&mut target, &mut app);
            std::thread::sleep(std::time::Duration::from_millis(150));
        }
        for &key in keys {
            context.input.push_shortcut(Shortcut::new(key));
            context.frame(&mut target, &mut app);
            std::thread::sleep(std::time::Duration::from_millis(150));
            context.frame(&mut target, &mut app);
        }
    }
    let shot = target.snapshot();
    let rgb = shot
        .pixels
        .iter()
        .flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8])
        .collect();
    image::RgbImage::from_raw(shot.width, shot.height, rgb)
        .unwrap()
        .save(dir.join(format!("{name}.png")))
        .unwrap();
}

#[test]
#[ignore = "writes PNGs, needs MUSIQ_SHOTS"]
fn shots() {
    if let Ok(tag) = std::env::var("MUSIQ_LANG") {
        crate::i18n::init(Some(&tag));
    }
    let dir = PathBuf::from(std::env::var_os("MUSIQ_SHOTS").expect("MUSIQ_SHOTS"));
    let empty = || Event::Library(Arc::default());
    let full = |extra: Vec<Event>| {
        let mut events = vec![folders(FolderStatus::Idle), Event::Library(library())];
        events.extend(extra);
        state(events)
    };
    let size = (1280.0, 800.0);
    let min = (800.0, 500.0);

    for (theme, suffix) in [(theme::light(), "light"), (theme::dark(), "dark")] {
        for (track, lyrics) in [(0, "synced"), (1, "plain"), (2, "none")] {
            let name = format!("now-{lyrics}-{suffix}");
            save(&dir, &name, theme, size, now_playing(track));
        }
        for (tab, name) in [(AsideTab::About, "about"), (AsideTab::Queue, "queue")] {
            let mut s = now_playing(0);
            s.aside_tab = tab;
            save(&dir, &format!("now-{name}-{suffix}"), theme, size, s);
        }
    }
    // Long artist (200) and album (300) names; cursor over the panel.
    for track in [200, 300] {
        for (tab, name) in [(AsideTab::Lyrics, "lyrics"), (AsideTab::About, "about")] {
            let mut s = now_playing(track);
            s.aside_tab = tab;
            HOVER.set(Some((1120.0, 560.0)));
            let name = format!("now-long-{track}-{name}");
            save(&dir, &name, theme::light(), size, s);
            HOVER.set(None);
        }
    }
    save(
        &dir,
        "now-narrow",
        theme::light(),
        (1080.0, 700.0),
        now_playing(0),
    );
    let editor = |album: bool| {
        let mut s = full(vec![player(PlaybackState::Paused, Repeat::Off, false)]);
        s.page = Page::Songs;
        s.apply(Event::Library(catalog()), Instant::now());
        let library = catalog();
        let first = library
            .tracks()
            .iter()
            .find(|t| t.album_key().is_some())
            .unwrap();
        let tracks = library
            .tracks()
            .iter()
            .filter(|t| match album {
                true => t.album_key() == first.album_key(),
                false => t.id == first.id,
            })
            .map(|t| t.id)
            .collect();
        s.editing = crate::tag_form::TagForm::new(&library, tracks, album);
        s
    };
    save(&dir, "tags-light", theme::light(), size, editor(false));
    save(&dir, "tags-album-dark", theme::dark(), size, editor(true));
    // A field that differs between tracks: "mixed".
    let mut mixed = editor(true);
    if let Some(form) = &mut mixed.editing {
        for at in [crate::tag_form::ARTIST, crate::tag_form::GENRE] {
            form.fields[at].value.clear();
            form.fields[at].mixed = true;
        }
    }
    save(&dir, "tags-mixed-light", theme::light(), size, mixed);
    let mut failed_tags = editor(false);
    if let Some(form) = &mut failed_tags.editing {
        form.error = Some(crate::tag_form::failure_text(
            0,
            1,
            musiq_core::api::TagFailure::Denied,
        ));
    }
    save(&dir, "tags-error-min", theme::light(), min, failed_tags);

    let mut songs_beside = now_playing(1);
    songs_beside.open_section(Page::Songs);
    save(&dir, "now-songs", theme::light(), size, songs_beside);

    let songs = |playback| {
        let mut s = full(vec![player(playback, Repeat::Off, false)]);
        s.page = Page::Songs;
        // Selection scrolls the list to the end, to the playing track.
        s.songs.selected = Some(TrackId(1248));
        s
    };
    save(
        &dir,
        "songs-light",
        theme::light(),
        size,
        songs(PlaybackState::Playing),
    );
    save(
        &dir,
        "songs-dark",
        theme::dark(),
        size,
        songs(PlaybackState::Paused),
    );
    save(
        &dir,
        "songs-min",
        theme::light(),
        min,
        songs(PlaybackState::Paused),
    );

    let mut mini = songs(PlaybackState::Playing);
    mini.mini = true;
    let bar = (800.0, super::MINI_HEIGHT);
    save(&dir, "mini-light", theme::light(), bar, mini);

    let playing = || full(vec![player(PlaybackState::Playing, Repeat::One, true)]);
    save(&dir, "playing-light", theme::light(), size, playing());
    save(&dir, "playing-dark", theme::dark(), size, playing());
    save(&dir, "playing-min", theme::light(), min, playing());

    let none = state(vec![empty()]);
    save(&dir, "no-folders", theme::light(), size, none);
    let scanning = state(vec![folders(FolderStatus::Scanning { found: 0 }), empty()]);
    save(&dir, "scanning", theme::dark(), size, scanning);
    let no_tracks = state(vec![folders(FolderStatus::Unreadable), empty()]);
    save(&dir, "no-tracks", theme::light(), size, no_tracks);

    let mut failed = full(vec![
        folders(FolderStatus::Scanning { found: 1248 }),
        Event::Error(PlayerError::File(TrackId(1248))),
        player(PlaybackState::Playing, Repeat::All, false),
    ]);
    failed.page = Page::Songs;
    save(&dir, "file-error", theme::light(), size, failed);

    let both = full(vec![
        Event::Error(PlayerError::Device),
        player(PlaybackState::Paused, Repeat::Off, false),
        Event::Error(PlayerError::AllFailed),
    ]);
    save(&dir, "device-error", theme::dark(), min, both);

    let mut search = full(vec![player(PlaybackState::Stopped, Repeat::Off, false)]);
    search.search = "midnight".into();
    save(&dir, "search", theme::light(), size, search);

    let loading = full(vec![player(PlaybackState::Loading, Repeat::Off, false)]);
    save(&dir, "loading", theme::dark(), size, loading);
    let parent =
        r"C:\Users\Listener\Music\Archive_2019_2024_all_recordings_and_concerts\Azerbaijan";
    let nested = full(vec![Event::Error(PlayerError::NestedFolder {
        parent: parent.into(),
    })]);
    save(&dir, "nested-folder", theme::light(), min, nested);

    let page = |events: Vec<Event>| {
        let mut s = full(events);
        s.page = Page::Folders;
        s
    };
    save(
        &dir,
        "folders-light",
        theme::light(),
        size,
        page(vec![all_folders()]),
    );
    save(
        &dir,
        "folders-dark-min",
        theme::dark(),
        min,
        page(vec![all_folders()]),
    );
    let mut none = state(vec![Event::Folders([].into()), empty()]);
    none.page = Page::Folders;
    save(&dir, "folders-empty", theme::light(), size, none);

    let browse = || {
        let mut s = state(vec![
            folders(FolderStatus::Idle),
            Event::Library(catalog()),
            player(PlaybackState::Stopped, Repeat::Off, false),
        ]);
        if let Some(snapshot) = &mut s.snapshot {
            (snapshot.state, snapshot.track) = (PlaybackState::Playing, Some(TrackId(201)));
        }
        s
    };
    let index = browse().index().unwrap();
    for (suffix, theme, size) in [
        ("light", theme::light(), size),
        ("dark", theme::dark(), size),
        ("min", theme::light(), min),
    ] {
        let shot = |name: &str, state: State| {
            save(&dir, &format!("{name}-{suffix}"), theme, size, state);
        };
        for (name, page) in [
            ("home", Page::Home),
            ("albums", Page::Albums),
            ("artists", Page::Artists),
            ("genres", Page::Genres),
            ("songs", Page::Songs),
        ] {
            let mut s = browse();
            s.open_section(page);
            shot(name, s);
        }
        let mut s = browse();
        let album = index.albums.iter().find(|a| a.name == "Neon city");
        s.open_detail(Detail::Album(album.unwrap().key.clone()));
        s.view.selected = Some(2);
        shot("album", s);
        let mut s = browse();
        s.open_detail(Detail::Artist(Some("Aurora".into())));
        shot("artist", s);
        let mut s = browse();
        s.open_detail(Detail::Genre(Some("jazz".into())));
        shot("genre", s);
        let mut s = browse();
        s.open_section(Page::Playlists);
        s.most_played = [(TrackId(201), 14), (TrackId(3), 9), (TrackId(505), 1)].into();
        shot("lists", s);
        let mut s = browse();
        s.most_played = [(TrackId(201), 14), (TrackId(3), 9), (TrackId(505), 1)].into();
        s.open_detail(Detail::MostPlayed);
        shot("most-played", s);
        let mut s = browse();
        s.open_detail(Detail::MostPlayed);
        shot("most-played-empty", s);
        let mut s = browse();
        s.recently_played = [TrackId(3), TrackId(505), TrackId(201)].into();
        s.open_detail(Detail::RecentlyPlayed);
        shot("recent", s);
        let mut s = browse();
        s.open_detail(Detail::RecentlyPlayed);
        shot("recent-empty", s);
        let mut s = browse();
        s.search = "au".into();
        shot("results", s);
        let mut s = browse();
        s.search = "zzz".into();
        shot("no-results", s);
        let mut s = browse();
        s.open_detail(Detail::Artist(Some("missing".into())));
        shot("gone", s);
    }
    for (name, theme, size) in [
        ("settings-light", theme::light(), size),
        ("settings-dark", theme::dark(), size),
        ("settings-min", theme::light(), min),
        ("equalizer", theme::light(), (1280.0, 1100.0)),
        ("equalizer-min", theme::dark(), (800.0, 1100.0)),
    ] {
        let mut s = browse();
        s.prefs.equalizer = name.starts_with("equalizer");
        s.prefs.bands = [6, 5, 4, 2, 0, 0, -3, -6, 2, 12];
        s.analysis = Some((1234, 10000));
        s.open_section(Page::Settings);
        save(&dir, name, theme, size, s);
    }
    for (name, theme, size) in [
        ("update-light", theme::light(), size),
        ("update-dark", theme::dark(), size),
        ("update-min", theme::light(), min),
        ("update-long", theme::light(), min),
    ] {
        let mut s = browse();
        // The card in Settings; in the others, the dialog over another page.
        s.update_dismissed = name == "update-light";
        s.open_section(if s.update_dismissed {
            Page::Settings
        } else {
            Page::Home
        });
        let release = musiq_core::api::Release {
            version: "0.4.0".into(),
            notes:
                "## [0.4.0]\n\n### Added\n- MusiQ can update itself from the Settings page, and \
                    shows what changed in every version newer than yours before it does.\n\n\
                    ### Fixed\n- A folder scan no longer shows as finished too early."
                    .into(),
            automatic: true,
        };
        let mut release = release;
        if name == "update-long" {
            release
                .notes
                .push_str(&"\n- Another change in this version.".repeat(25));
        }
        s.apply(
            Event::Update(musiq_core::api::Update::Available(release.into())),
            Instant::now(),
        );
        save(&dir, name, theme, size, s);
    }
    for (suffix, theme, size) in [("light", theme::light(), size), ("min", theme::dark(), min)] {
        let mut s = full(vec![player(PlaybackState::Playing, Repeat::Off, false)]);
        let ids = [1248, 3, 4, 3, 5].map(TrackId);
        s.apply(
            Event::Queue {
                tracks: ids.into(),
                current: 1,
            },
            Instant::now(),
        );
        s.open_section(Page::Queue);
        save(&dir, &format!("queue-{suffix}"), theme, size, s);
        let name = format!("menu-{suffix}");
        let at = (size.0 / 2.0, size.1 / 2.0);
        save_with(
            &dir,
            &name,
            theme,
            size,
            songs(PlaybackState::Paused),
            Some(at),
            &[],
        );
    }
    for (suffix, theme, size) in [("light", theme::light(), size), ("min", theme::dark(), min)] {
        let lists = || {
            let list = |id, name: String, tracks: &[u32], missing| Playlist {
                id,
                name,
                tracks: tracks.iter().copied().map(TrackId).collect(),
                missing,
            };
            let mut lists = vec![
                list(FAVORITES, String::new(), &[201, 3], 0),
                list(1, "Road trip".into(), &[201, 3, 3, 105], 2),
            ];
            lists.extend((2..30).map(|i| list(i, format!("Playlist {i}"), &[], 0)));
            let mut s = browse();
            s.apply(Event::Playlists(lists.into()), Instant::now());
            s
        };
        let mut s = lists();
        s.open_section(Page::Playlists);
        save(&dir, &format!("playlists-{suffix}"), theme, size, s);
        let mut s = lists();
        s.open_section(Page::Songs);
        // The fifth item is a submenu; → opens it.
        let mut keys = [Key::Down; 6];
        keys[5] = Key::Right;
        let name = format!("submenu-{suffix}");
        let at = (size.0 / 2.0, size.1 / 2.0);
        save_with(&dir, &name, theme, size, s, Some(at), &keys);
        let mut s = lists();
        s.open_detail(Detail::Playlist(1));
        save(&dir, &format!("playlist-{suffix}"), theme, size, s);
        let mut s = lists();
        s.open_section(Page::Playlists);
        s.naming = Some(Naming::new(Default::default()));
        s.toast = Some((
            Toast::Imported {
                found: 9,
                total: 12,
            },
            Instant::now(),
        ));
        save(&dir, &format!("naming-{suffix}"), theme, size, s);
    }
    let mut untagged = full(Vec::new());
    untagged.open_section(Page::Albums);
    save(&dir, "no-albums", theme::light(), size, untagged);
}

#[test]
#[ignore = "writes PNGs, needs MUSIQ_SHOTS"]
fn download_shots() {
    use musiq_core::api::{
        Download, DownloadError, DownloadRequest, DownloadState, Downloader, Preview,
    };

    if let Ok(tag) = std::env::var("MUSIQ_LANG") {
        crate::i18n::init(Some(&tag));
    }
    let dir = PathBuf::from(std::env::var_os("MUSIQ_SHOTS").expect("MUSIQ_SHOTS"));
    let mut jpeg = Vec::new();
    image::RgbImage::from_fn(300, 300, |x, y| {
        image::Rgb([90, (x / 2) as u8, (y / 2) as u8])
    })
    .write_to(
        &mut std::io::Cursor::new(&mut jpeg),
        image::ImageFormat::Jpeg,
    )
    .unwrap();
    let request = |title: &str| {
        Arc::new(DownloadRequest {
            url: "https://youtube.com/watch?v=a".into(),
            title: title.into(),
            artist: "Aurora".into(),
            album: String::new(),
            duration: None,
            cover: None,
            folder: "m".into(),
        })
    };
    let downloads = [
        ("Song 4, Atoll", DownloadState::Running(62)),
        (
            "Echoes of unspoken words on the iron bridge",
            DownloadState::Queued,
        ),
        (
            "The road home",
            DownloadState::Failed(DownloadError::Network),
        ),
    ]
    .into_iter()
    .zip(1..)
    .map(|((title, state), id)| Download {
        id,
        request: request(title),
        state,
    })
    .collect::<Vec<_>>();
    let page = |tool: Downloader, extra: Vec<Event>| {
        let mut events = vec![
            all_folders(),
            Event::Library(catalog()),
            Event::Downloader(tool),
        ];
        events.extend(extra);
        let mut s = state(events);
        s.page = Page::Download;
        s.prefs.download_dir = Some("m".into());
        s
    };
    let preview = || {
        let mut s = page(
            Downloader::Ready,
            vec![Event::Downloads(downloads.clone().into())],
        );
        s.link.url = "https://youtube.com/watch?v=Xq7LmA2".into();
        s.link.look_up();
        s.link.resolved(
            1,
            Ok(Preview {
                url: s.link.url.clone(),
                title: "Midnight".into(),
                artist: Some("Aurora".into()),
                album: Some("Midnight".into()),
                duration: Some(std::time::Duration::from_secs(228)),
                site: "youtube.com".into(),
                size: Some(4_600_000),
                cover: Some(jpeg.clone().into()),
            }),
        );
        s
    };
    for (theme, suffix) in [(theme::light(), "light"), (theme::dark(), "dark")] {
        for (w, h, size) in [(1280.0, 800.0, "wide"), (800.0, 500.0, "min")] {
            let mut failed = page(Downloader::Ready, Vec::new());
            failed.link.url = "https://example.com/x".into();
            failed.link.look_up();
            failed.link.resolved(1, Err(DownloadError::Unavailable));
            let states = [
                ("missing", page(Downloader::Missing, Vec::new())),
                ("preview", preview()),
                ("failed", failed),
            ];
            // The usual case: a song is loaded, so the right panel is open.
            if size == "wide" {
                let mut with_panel = now_playing(0);
                let ready = preview();
                with_panel.link = ready.link;
                with_panel.prefs.download_dir = Some("m".into());
                with_panel.open_section(Page::Download);
                save(
                    &dir,
                    &format!("dl-playing-{suffix}"),
                    theme,
                    (w, h),
                    with_panel,
                );
            }
            for (name, s) in states {
                save(
                    &dir,
                    &format!("dl-{name}-{size}-{suffix}"),
                    theme,
                    (w, h),
                    s,
                );
            }
        }
    }
}
