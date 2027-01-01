//! Mouse and keyboard actions without a window. Coordinates are for 1280×800.

use std::sync::Arc;
use std::time::{Duration, Instant};

use cpui::{Context, FrameOutput, Key, Offscreen, Shortcut, Ui};
use musiq_core::api::{
    Command, Event, FAVORITES, Library, OutputDevice, PlaybackState, PlayerSnapshot, Playlist,
    Release, Repeat, Sleep, Track, TrackId, Update,
};

use super::shots::{all_folders, catalog, folders, library, player, state};
use crate::nav::Detail;
use crate::prefs::ThemeMode;
use crate::songs::SortBy;
use crate::state::{AsideTab, Naming, Page, State, TOAST_LIFE, Toast};
use crate::tag_form::{ALBUM, GENRE, NUMBER, TITLE, TagForm, YEAR};
use crate::theme;
use musiq_core::api::{TagEdit, TagFailure};

struct Harness {
    state: State,
    commands: Vec<Command>,
}

impl cpui::App for Harness {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        super::draw(ui, &mut self.state, &mut self.commands);
    }
}

struct Window {
    context: Context,
    target: Offscreen,
    app: Harness,
}

impl Window {
    fn new(state: State) -> Self {
        Self::scaled(state, 1.0)
    }

    fn scaled(state: State, scale: f32) -> Self {
        Self::sized(state, scale, (1280.0, 800.0))
    }

    /// The right panel is closed: coordinates are for the layout without it (the §26
    /// tests open it themselves).
    fn sized(mut state: State, scale: f32, (w, h): (f32, f32)) -> Self {
        state.prefs.panel = false;
        let mut window = Self {
            context: Context::new(theme::light()),
            target: Offscreen::with_fonts(w, h, scale, &theme::fonts()).unwrap(),
            app: Harness {
                state,
                commands: Vec::new(),
            },
        };
        window.frame();
        window.frame();
        window
    }

    fn playing(playback: PlaybackState) -> Self {
        Self::new(state(vec![
            folders(musiq_core::api::FolderStatus::Idle),
            Event::Library(library()),
            player(playback, Repeat::Off, false),
        ]))
    }

    fn frame(&mut self) -> FrameOutput {
        self.context.frame(&mut self.target, &mut self.app)
    }

    fn press(&mut self, at: (f32, f32)) {
        let input = &mut self.context.input;
        (input.pointer, input.pressed, input.down) = (Some(at), true, true);
        self.frame();
    }

    fn release(&mut self, at: (f32, f32)) {
        let input = &mut self.context.input;
        (input.pointer, input.released, input.down) = (Some(at), true, false);
        self.frame();
    }

    fn click(&mut self, at: (f32, f32)) {
        self.press(at);
        self.release(at);
        self.frame();
    }

    fn key(&mut self, key: Key) {
        self.context.input.push_shortcut(Shortcut::new(key));
        self.frame();
        self.frame();
    }

    fn type_text(&mut self, text: &str) {
        self.context.input.text.push_str(text);
        self.frame();
        self.frame();
    }

    fn right_click(&mut self, at: (f32, f32)) {
        let input = &mut self.context.input;
        (input.pointer, input.secondary) = (Some(at), true);
        self.frame();
        self.frame();
    }

    /// Selects the `n`-th context menu item with the keyboard.
    fn choose(&mut self, n: usize) {
        for _ in 0..n {
            self.key(Key::Down);
        }
        self.key(Key::Enter);
    }

    fn sent(&mut self) -> Vec<Command> {
        std::mem::take(&mut self.app.commands)
    }

    /// Without cover requests.
    fn acted(&mut self) -> Vec<Command> {
        let mut sent = self.sent();
        sent.retain(|c| !matches!(c, Command::LoadCover(_)));
        sent
    }
}

const ALBUMS: (f32, f32) = (50.0, 196.0);
const SHUFFLE: (f32, f32) = (284.0, 754.0);

#[test]
fn sidebar_opens_a_page_and_clears_the_search() {
    let mut window = Window::playing(PlaybackState::Paused);
    window.app.state.search = "ge".into();
    window.click(ALBUMS);
    assert_eq!(window.app.state.page, Page::Albums);
    assert!(window.app.state.search.is_empty());
}

#[test]
fn search_takes_ctrl_f_text_space_and_escape() {
    let mut window = Window::playing(PlaybackState::Paused);
    window.context.input.command = true;
    window.context.input.push_shortcut(Shortcut::command('f'));
    window.frame();
    window.context.input.command = false;
    window.frame();
    window.type_text("ge");
    window.key(Key::Space);
    assert!(window.app.state.search.starts_with("ge"));
    let toggled = window.sent().iter().any(|c| matches!(c, Command::Toggle));
    assert!(!toggled, "Space in the field is not play/pause");
    window.key(Key::Escape);
    assert!(window.app.state.search.is_empty());
}

#[test]
fn space_toggles_even_right_after_another_button() {
    let mut window = Window::playing(PlaybackState::Paused);
    window.key(Key::Space);
    assert!(matches!(window.sent()[..], [Command::Toggle]));
    window.click(SHUFFLE);
    assert!(matches!(window.sent()[..], [Command::SetShuffle(true)]));
    window.key(Key::Space);
    assert!(matches!(window.sent()[..], [Command::Toggle]));
}

#[test]
fn seek_and_volume_are_sent_only_on_release() {
    let mut window = Window::playing(PlaybackState::Paused);
    for (from, to) in [
        ((600.0, 754.0), (800.0, 754.0)),
        ((1190.0, 754.0), (1225.0, 754.0)),
    ] {
        window.press(from);
        window.context.input.pointer = Some(to);
        window.frame();
        assert!(window.sent().is_empty(), "nothing is sent while dragging");
        window.release(to);
        window.frame();
        let sent = window.sent();
        assert_eq!(sent.len(), 1, "{sent:?}");
        match (&sent[0], from.0 < 1000.0) {
            (Command::Seek(_), true) | (Command::SetVolume(_), false) => {}
            other => panic!("{other:?}"),
        }
    }
}

#[test]
fn repaints_are_requested_only_while_playing() {
    for (playback, wakes) in [
        (PlaybackState::Playing, true),
        (PlaybackState::Paused, false),
        (PlaybackState::Stopped, false),
    ] {
        let mut window = Window::playing(playback);
        for _ in 0..4 {
            window.frame();
        }
        let out = window.frame();
        assert_eq!(out.wake.is_some(), wakes, "{playback:?}");
        assert!(!out.repaint, "{playback:?}");
    }
}

#[test]
fn empty_library_button_opens_the_folder_dialog() {
    let mut window = Window::new(state(vec![Event::Library(Arc::default())]));
    window.press((686.0, 460.0));
    let input = &mut window.context.input;
    (input.released, input.down) = (true, false);
    let out = window.frame();
    let (id, dialog) = out.file_dialog.expect("a dialog must be requested");
    assert_eq!(dialog.directory, dirs::audio_dir());
    window.context.input.released = false;
    window.context.input.file_dialog = Some((id, vec!["m".into()]));
    window.frame();
    window.frame();
    let sent = window.sent();
    assert!(
        matches!(&sent[..], [Command::ScanFolder(path)] if path.as_os_str() == "m"),
        "{sent:?}"
    );
}

#[test]
fn expired_toast_leaves_the_screen_while_paused() {
    let pixels = |toast| {
        let mut window = Window::playing(PlaybackState::Stopped);
        window.app.state.toast = toast;
        window.frame();
        window.target.snapshot().pixels.clone()
    };
    let nested = |age| Some((Toast::Nested { parent: "m".into() }, Instant::now() - age));
    assert_ne!(
        pixels(nested(Duration::ZERO)),
        pixels(None),
        "the notice is drawn"
    );
    assert_eq!(pixels(nested(TOAST_LIFE)), pixels(None));
}

const FIRST_ROW: (f32, f32) = (400.0, 224.0);
const ARTIST_HEADER: (f32, f32) = (500.0, 174.0);

fn songs() -> Window {
    let mut window = Window::playing(PlaybackState::Paused);
    window.app.state.page = Page::Songs;
    window.frame();
    window.frame();
    window.sent();
    window
}

/// Only `PlayFrom`; visible rows also send `LoadCover`.
fn played(window: &mut Window) -> Vec<(usize, usize)> {
    window
        .sent()
        .into_iter()
        .filter_map(|command| match command {
            Command::PlayFrom { tracks, index } => Some((tracks.len(), index)),
            _ => None,
        })
        .collect()
}

#[test]
fn a_single_click_or_enter_plays_in_the_table() {
    let mut window = songs();
    window.click(FIRST_ROW);
    assert_eq!(window.app.state.songs.selected, Some(TrackId(1)));
    assert_eq!(played(&mut window), [(1248, 0)]);
    window.click(FIRST_ROW);
    assert!(
        played(&mut window).is_empty(),
        "the second click does not restart"
    );
    window.key(Key::Down);
    assert!(played(&mut window).is_empty(), "the arrow only selects");
    window.key(Key::Enter);
    assert_eq!(played(&mut window), [(1248, 1)]);
    // Space is play/pause even with the table focused.
    window.key(Key::Space);
    assert!(matches!(window.sent()[..], [Command::Toggle]));
    window.click(ARTIST_HEADER);
    assert!(played(&mut window).is_empty(), "the header does not play");
}

#[test]
fn a_click_below_the_last_row_plays_nothing() {
    let mut window = songs();
    window.app.state.apply(
        Event::Library(Arc::new(Library::new(vec![track(1)]))),
        Instant::now(),
    );
    window.frame();
    window.frame();
    window.click(FIRST_ROW);
    assert_eq!(played(&mut window), [(1, 0)]);
    window.click((FIRST_ROW.0, 500.0));
    assert!(played(&mut window).is_empty());
}

fn track(id: u32) -> Track {
    Track {
        id: TrackId(id),
        path: format!("m/{id}.mp3").into(),
        title: None,
        artist: None,
        album_artist: None,
        album: None,
        genre: None,
        year: None,
        disc: None,
        number: None,
        duration: None,
        added: std::time::SystemTime::UNIX_EPOCH,
    }
}

#[test]
fn the_title_bar_moves_and_controls_the_window() {
    let mut window = Window::playing(PlaybackState::Paused);
    // Press and release; the command is in the result of the release frame.
    let click = |window: &mut Window, x: f32| {
        window.press((x, 20.0));
        window.context.input.pointer = Some((x, 20.0));
        let input = &mut window.context.input;
        (input.released, input.down) = (true, false);
        let out = window.frame();
        window.context.input.released = false;
        window.frame();
        out
    };
    assert!(click(&mut window, 1165.0).minimize_window);
    assert_eq!(click(&mut window, 1211.0).window_maximized, Some(true));
    assert!(click(&mut window, 1270.0).request_close, "up to the corner");
    // The empty area of the bar drags the window, the buttons do not.
    assert!(!window.context.title_bar_widget_at(400.0, 20.0));
    for x in [1165.0, 1211.0, 1257.0] {
        assert!(window.context.title_bar_widget_at(x, 20.0), "{x}");
    }
    window.press((400.0, 20.0));
    window.context.input.pointer = Some((500.0, 60.0));
    assert!(window.frame().drag_window);
}

const SETTINGS: (f32, f32) = (50.0, 672.0);
const DARK: (f32, f32) = (1222.0, 175.0);

#[test]
fn settings_controls_leave_space_to_the_player() {
    let mut window = Window::playing(PlaybackState::Paused);
    window.context.set_themes(theme::light(), theme::dark());
    window.click(SETTINGS);
    // A new choice and the already selected segment.
    for _ in 0..2 {
        window.click(DARK);
        window.sent();
        window.key(Key::Space);
        assert!(matches!(window.sent()[..], [Command::Toggle]));
    }
}

#[test]
fn arrows_walk_through_the_theme_choices() {
    let mut window = Window::playing(PlaybackState::Paused);
    window.click(SETTINGS);
    for _ in 0..12 {
        window.key(Key::Tab);
        window.key(Key::Right);
        if window.app.state.prefs.theme != ThemeMode::System {
            break;
        }
    }
    window.key(Key::Right);
    assert_eq!(window.app.state.prefs.theme, ThemeMode::Dark);
}

/// The button of the new version's card, at the top of Settings.
const UPDATE: (f32, f32) = (1150.0, 176.0);

#[test]
fn a_new_version_is_installed_from_the_settings() {
    let mut window = Window::playing(PlaybackState::Paused);
    window.click(SETTINGS);
    let release = Arc::new(Release {
        version: "9.0.0".into(),
        notes: "## [9.0.0]\n- New".into(),
        automatic: true,
    });
    window
        .app
        .state
        .apply(Event::Update(Update::Available(release)), Instant::now());
    window.app.state.update_dismissed = true;
    window.frame();
    window.acted();
    window.click(UPDATE);
    let sent = window.acted();
    assert!(matches!(sent[..], [Command::InstallUpdate]), "{sent:?}");
}

#[test]
fn a_new_version_is_offered_in_a_dialog_once() {
    let mut window = Window::playing(PlaybackState::Paused);
    let release = Arc::new(Release {
        version: "9.0.0".into(),
        notes: String::new(),
        automatic: true,
    });
    window.app.state.apply(
        Event::Update(Update::Available(release.clone())),
        Instant::now(),
    );
    window.frame();
    window.frame();
    // The dialog owns the keyboard.
    window.acted();
    window.key(Key::Space);
    assert!(window.acted().is_empty());
    window.key(Key::Escape);
    assert!(window.app.state.update_dismissed);
    window
        .app
        .state
        .apply(Event::Update(Update::Available(release)), Instant::now());
    window.frame();
    window.acted();
    window.key(Key::Space);
    assert!(matches!(window.acted()[..], [Command::Toggle]));
}

/// "Download and install" in the dialog of a one-line change list.
const DIALOG_UPDATE: (f32, f32) = (793.0, 462.0);

#[test]
fn a_new_version_is_installed_from_the_dialog() {
    let mut window = Window::playing(PlaybackState::Paused);
    let release = Arc::new(Release {
        version: "9.0.0".into(),
        notes: "## [9.0.0]\n- New".into(),
        automatic: true,
    });
    window
        .app
        .state
        .apply(Event::Update(Update::Available(release)), Instant::now());
    window.frame();
    window.frame();
    window.acted();
    window.click(DIALOG_UPDATE);
    assert!(matches!(window.acted()[..], [Command::InstallUpdate]));
    // The dialog stays to show the download.
    assert!(!window.app.state.update_dismissed);
}

#[test]
fn settings_open_with_an_empty_library() {
    let mut window = Window::new(state(vec![Event::Library(Arc::default())]));
    window.context.set_themes(theme::light(), theme::dark());
    window.click(SETTINGS);
    assert_eq!(window.app.state.page, Page::Settings);
    // The "Dark" segment.
    window.click(DARK);
    assert_eq!(window.app.state.prefs.theme, ThemeMode::Dark);
    // The theme fades gradually.
    for _ in 0..30 {
        std::thread::sleep(Duration::from_millis(10));
        window.frame();
    }
    assert!(window.context.theme().is_dark());
}

#[test]
fn a_header_click_sorts_and_the_next_one_flips() {
    let mut window = songs();
    for descending in [false, true, false] {
        window.click(ARTIST_HEADER);
        let songs = &window.app.state.songs;
        assert_eq!((songs.by, songs.descending), (SortBy::Artist, descending));
    }
}

#[test]
fn only_visible_rows_ask_for_a_cover() {
    let mut window = Window::playing(PlaybackState::Paused);
    window.sent();
    window.app.state.page = Page::Songs;
    window.frame();
    window.frame();
    let asked = window.sent().len();
    assert!((5..30).contains(&asked), "{asked}");
}

/// Measurement: `cargo test --release -p musiq-app ten_thousand -- --ignored --nocapture`
#[test]
#[ignore = "timing"]
fn ten_thousand_rows_scroll() {
    let tracks = (0..10_000)
        .map(|id| Track {
            id: TrackId(id),
            path: format!("m/{}/{id}.mp3", id % 700).into(),
            title: Some(format!("Song {} unreachable city", id * 7919 % 10_000)),
            artist: Some(format!("Artist {}", id % 300)),
            album_artist: None,
            album: Some(format!("Album {}", id % 700)),
            genre: None,
            year: None,
            disc: None,
            number: Some(id % 12),
            duration: Some(Duration::from_secs(200)),
            added: std::time::SystemTime::UNIX_EPOCH,
        })
        .collect();
    let mut window = songs();
    let scale = std::env::var("MUSIQ_SCALE").map_or(1.0, |s| s.parse().unwrap());
    window.target = Offscreen::with_fonts(1280.0, 800.0, scale, &theme::fonts()).unwrap();
    window.app.state.apply(
        Event::Library(Arc::new(Library::new(tracks))),
        Instant::now(),
    );
    let start = Instant::now();
    window.frame();
    println!("sort + first frame: {:?}", start.elapsed());
    window.context.input.pointer = Some(FIRST_ROW);
    window.context.profile_frames(true);
    // Noisy images: a flat color decodes many times faster than a real file.
    let dir = std::env::temp_dir().join(format!("musiq-bench-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let covers: Vec<Arc<std::path::Path>> = (0..700)
        .map(|n: u32| {
            let path = dir.join(format!("{n}.jpg"));
            image::RgbImage::from_fn(320, 320, |x, y| {
                let v = (x * 7 + y * 13 + n).wrapping_mul(2_654_435_761) >> 16;
                image::Rgb([v as u8, (v >> 3) as u8, (x + y) as u8])
            })
            .save(&path)
            .unwrap();
            path.into()
        })
        .collect();
    let step = std::env::var("MUSIQ_STEP").map_or(400.0, |s| s.parse().unwrap());
    window.sent();
    let mut times: Vec<_> = (0..600)
        .map(|_| {
            window.context.input.scroll = step;
            let start = Instant::now();
            window.frame();
            let elapsed = start.elapsed();
            for command in window.sent() {
                if let Command::LoadCover(id) = command {
                    let path = covers[(id.0 % 700) as usize].clone();
                    let event = Event::Cover {
                        track: id,
                        path: Some(path),
                    };
                    window.app.state.apply(event, Instant::now());
                }
            }
            elapsed
        })
        .collect();
    if let Some(out) = std::env::var_os("MUSIQ_SHOTS") {
        std::thread::sleep(Duration::from_millis(300));
        window.frame();
        window.frame();
        let shot = window.target.snapshot();
        let rgb = shot
            .pixels
            .iter()
            .flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8])
            .collect();
        image::RgbImage::from_raw(shot.width, shot.height, rgb)
            .unwrap()
            .save(std::path::Path::new(&out).join("songs-scrolled.png"))
            .unwrap();
    }
    times.sort();
    for phase in ["layout", "paint"] {
        let mut t: Vec<_> = window
            .context
            .frame_times()
            .iter()
            .map(|f| if phase == "paint" { f.paint } else { f.layout })
            .collect();
        t.sort();
        println!("{phase}: median {:?}", t[t.len() / 2]);
    }
    println!(
        "frame: median {:?}, p95 {:?}, max {:?}",
        times[300], times[570], times[599]
    );
    // Equalizer: the track at the top of the list plays, only the time changes.
    window.context.input.pointer = None;
    window.context.input.scroll = -1e9;
    window.frame();
    window.context.input.scroll = 0.0;
    let ids = window
        .app
        .state
        .songs
        .ids(window.app.state.library.as_ref().unwrap());
    let mut snapshot = window.app.state.snapshot.clone().unwrap();
    (snapshot.state, snapshot.track) = (PlaybackState::Playing, Some(ids[0]));
    window.app.state.snapshot = Some(snapshot);
    for _ in 0..3 {
        window.frame();
    }
    let mut beats: Vec<_> = (0..30)
        .map(|_| {
            std::thread::sleep(Duration::from_millis(100));
            let start = Instant::now();
            window.frame();
            start.elapsed()
        })
        .collect();
    beats.sort();
    println!("equalizer frame: median {:?}", beats[15]);
    window.sent();

    // The scroll really happened.
    window.context.input.scroll = 0.0;
    window.sent();
    window.context.input.pointer = Some(FIRST_ROW);
    window.context.input.scroll = 4800.0;
    window.frame();
    window.context.input.scroll = 0.0;
    for _ in 0..30 {
        std::thread::sleep(Duration::from_millis(20));
        window.frame();
    }
    window.click(FIRST_ROW);
    let index = played(&mut window)[0].1;
    println!("first row after scrolling: {index}");
    assert!(index >= 90);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_library_chunk_during_a_scan_does_not_move_the_list() {
    let track = |id: u32, title: String| Track {
        id: TrackId(id),
        path: format!("m/{id}.mp3").into(),
        title: Some(title),
        artist: None,
        album_artist: None,
        album: None,
        genre: None,
        year: None,
        disc: None,
        number: None,
        duration: None,
        added: std::time::SystemTime::UNIX_EPOCH,
    };
    let mut tracks: Vec<_> = (0..200).map(|id| track(id, format!("m{id:03}"))).collect();
    let mut window = songs();
    let apply = |window: &mut Window, tracks: Vec<Track>| {
        let library = Event::Library(Arc::new(Library::new(tracks)));
        window.app.state.apply(library, Instant::now());
        for _ in 0..4 {
            window.frame();
        }
    };
    apply(&mut window, tracks.clone());
    window.click(FIRST_ROW);
    window.context.input.scroll = 2000.0;
    window.frame();
    window.context.input.scroll = 0.0;
    for _ in 0..30 {
        std::thread::sleep(Duration::from_millis(20));
        window.frame();
    }
    let before = window.app.state.songs.offset;
    assert!(before > 1000.0, "{before}");
    // A new track sorting before the selected one arrives.
    tracks.push(track(500, "a".into()));
    let library = Event::Library(Arc::new(Library::new(tracks)));
    window.app.state.apply(library, Instant::now());
    // On the first frame cpui still shows the selected row (todo.md, 15): only the
    // settled position is checked.
    for _ in 0..3 {
        window.frame();
    }
    assert_eq!(window.app.state.songs.selected, Some(TrackId(0)));
    assert_eq!(window.app.state.songs.offset, before);
}

#[test]
fn the_layout_holds_at_display_scales() {
    for scale in [1.25, 1.5, 2.0] {
        let mut window = Window::scaled(
            state(vec![
                folders(musiq_core::api::FolderStatus::Idle),
                Event::Library(library()),
                player(PlaybackState::Paused, Repeat::Off, false),
            ]),
            scale,
        );
        window.click(SHUFFLE);
        assert!(
            matches!(window.sent()[..], [Command::SetShuffle(true)]),
            "{scale}: PlayerBar is out of place"
        );
    }
}

/// A hovered row must stay light in the light theme (text readable).
#[test]
fn a_hovered_row_stays_readable() {
    let mut window = songs();
    window.context.input.pointer = Some(FIRST_ROW);
    for _ in 0..30 {
        std::thread::sleep(Duration::from_millis(10));
        window.frame();
    }
    let shot = window.target.snapshot();
    // A spot of the row without text.
    let pixel = shot.pixels[(FIRST_ROW.1 as u32 * shot.width + 560) as usize];
    let [_, r, g, b] = pixel.to_be_bytes();
    assert!(r > 200 && g > 200 && b > 200, "{r} {g} {b}");
}

/// Rows are in `shots::all_folders` order. Font metrics differ per OS:
/// every coordinate hits the button on Windows and Linux.
const RESCAN_X: f32 = 1125.0;
const REMOVE_X: f32 = 1225.0;
const ROW_Y: [f32; 4] = [175.0, 231.0, 286.0, 342.0];

fn folder_page() -> Window {
    let mut window = Window::playing(PlaybackState::Paused);
    window.app.state.apply(all_folders(), Instant::now());
    window.app.state.page = Page::Folders;
    window.frame();
    window.frame();
    window.sent();
    window
}

const CANCEL: (f32, f32) = (722.0, 431.0);
const CONFIRM: (f32, f32) = (800.0, 431.0);

#[test]
fn rescan_is_sent_only_for_an_idle_or_unreadable_folder() {
    let mut window = folder_page();
    window.click((RESCAN_X, ROW_Y[1]));
    window.click((RESCAN_X, ROW_Y[2]));
    assert!(
        window.sent().is_empty(),
        "scanning and queued ones are disabled"
    );
    for (row, expected) in [(0, "Azerbaijan"), (3, "Disk")] {
        window.click((RESCAN_X, ROW_Y[row]));
        let sent = window.sent();
        assert!(
            matches!(&sent[..], [Command::ScanFolder(path)] if path.to_string_lossy().ends_with(expected)),
            "{sent:?}"
        );
        // No focus stays on the button: Space is play/pause again.
        window.key(Key::Space);
        assert!(matches!(window.sent()[..], [Command::Toggle]));
    }
}

#[test]
fn a_folder_is_removed_only_after_confirmation() {
    let mut window = folder_page();
    let jazz = (REMOVE_X, ROW_Y[1]);
    window.click(jazz);
    assert!(
        window.sent().is_empty(),
        "nothing is sent without confirmation"
    );
    window.key(Key::Escape);
    window.click(CONFIRM);
    assert!(window.sent().is_empty(), "Esc closes the dialog");
    window.click(jazz);
    window.click(CANCEL);
    window.click(CONFIRM);
    assert!(window.sent().is_empty(), "Cancel");
    window.click(jazz);
    window.click(CONFIRM);
    let sent = window.sent();
    assert!(
        matches!(&sent[..], [Command::RemoveFolder(path)] if path.to_string_lossy().ends_with("Jazz")),
        "{sent:?}"
    );
    window.key(Key::Space);
    assert!(matches!(window.sent()[..], [Command::Toggle]));
}

fn browsing(page: Page) -> Window {
    let mut state = state(vec![
        folders(musiq_core::api::FolderStatus::Idle),
        Event::Library(catalog()),
        player(PlaybackState::Stopped, Repeat::Off, false),
    ]);
    state.open_section(page);
    let mut window = Window::new(state);
    window.frame();
    window.sent();
    window
}

/// First card of the Home page ("Atoll") and its play button.
const CARD_BODY: (f32, f32) = (199.0, 222.0);
const CARD_PLAY: (f32, f32) = (258.0, 296.0);
const BACK: (f32, f32) = (145.0, 112.0);

#[test]
fn a_card_opens_the_album_its_button_only_plays() {
    let mut window = browsing(Page::Home);
    // The play button only exists on hover.
    window.context.input.pointer = Some(CARD_PLAY);
    window.frame();
    window.frame();
    window.click(CARD_PLAY);
    assert_eq!(played(&mut window), [(5, 0)]);
    assert_eq!(
        window.app.state.detail, None,
        "the play button does not open the detail"
    );

    window.click(CARD_BODY);
    assert!(matches!(window.app.state.detail, Some(Detail::Album(_))));
    assert_eq!(window.app.state.page, Page::Albums);
    assert!(played(&mut window).is_empty());

    window.click(BACK);
    assert_eq!(window.app.state.detail, None);
    assert_eq!(window.app.state.page, Page::Home);
}

#[test]
fn alt_left_goes_back() {
    let mut window = browsing(Page::Home);
    window.click(CARD_BODY);
    let back = if cfg!(target_os = "macos") {
        Shortcut::command('[')
    } else {
        Shortcut::new(Key::Left).alt()
    };
    window.context.input.push_shortcut(back);
    window.frame();
    window.frame();
    assert_eq!(window.app.state.detail, None);
}

#[test]
fn an_album_plays_from_the_button_a_row_or_the_keyboard() {
    let mut window = browsing(Page::Home);
    window.click(CARD_BODY);
    window.sent();
    // "Play", the second row, ↓ and Enter.
    window.click((307.0, 283.0));
    assert_eq!(played(&mut window), [(5, 0)]);
    let second = (600.0, 415.0);
    window.click(second);
    assert_eq!(window.app.state.view.selected, Some(1));
    assert_eq!(played(&mut window), [(5, 1)]);
    window.click(second);
    assert!(
        played(&mut window).is_empty(),
        "the second click does not restart"
    );
    window.key(Key::Down);
    window.key(Key::Enter);
    assert_eq!(played(&mut window), [(5, 2)]);
}

#[test]
fn an_album_shuffle_button_turns_shuffle_on_and_plays_the_album() {
    let mut window = browsing(Page::Home);
    window.click(CARD_BODY);
    window.sent();
    window.click((393.0, 283.0));
    let sent = window.sent();
    assert!(
        matches!(&sent[..], [Command::SetShuffle(true), Command::PlayFrom { tracks, index }]
            if *index < tracks.len() && tracks.len() == 5),
        "{sent:?}"
    );
}

#[test]
fn an_artist_row_opens_the_artist() {
    let mut window = browsing(Page::Artists);
    window.click((500.0, 174.0));
    assert_eq!(
        window.app.state.detail,
        Some(Detail::Artist(Some("Aurora".into())))
    );
}

#[test]
fn a_genre_row_opens_the_genre_and_back_returns() {
    let mut window = browsing(Page::Genres);
    window.click((500.0, 174.0));
    assert_eq!(
        window.app.state.detail,
        Some(Detail::Genre(Some("jazz".into())))
    );
    assert_eq!(window.app.state.page, Page::Genres);
    window.click(BACK);
    assert_eq!(window.app.state.detail, None);
    assert_eq!(window.app.state.page, Page::Genres);
}

#[test]
fn the_most_played_row_opens_the_list_and_plays_it() {
    let mut window = browsing(Page::Playlists);
    window.app.state.apply(
        Event::MostPlayed([(TrackId(3), 5), (TrackId(1), 2)].into()),
        Instant::now(),
    );
    window.frame();
    // The row after "Favorites".
    window.click((500.0, 223.0));
    assert_eq!(window.app.state.detail, Some(Detail::MostPlayed));
    window.sent();
    window.key(Key::Down);
    window.key(Key::Enter);
    assert_eq!(played(&mut window), [(2, 0)]);
}

#[test]
fn the_recent_row_opens_the_list_and_plays_it() {
    let mut window = browsing(Page::Playlists);
    window.app.state.apply(
        Event::RecentlyPlayed([TrackId(3), TrackId(1)].into()),
        Instant::now(),
    );
    window.frame();
    // The row after "Most played".
    window.click((500.0, 273.0));
    assert_eq!(window.app.state.detail, Some(Detail::RecentlyPlayed));
    window.sent();
    window.key(Key::Down);
    window.key(Key::Enter);
    assert_eq!(played(&mut window), [(2, 0)]);
}

#[test]
fn typing_shows_results_and_escape_returns_to_the_page() {
    let mut window = browsing(Page::Albums);
    window.app.state.search = "midnight".into();
    window.frame();
    window.frame();
    let found = window.app.state.found().unwrap();
    assert_eq!((found.albums.len(), found.songs.len()), (1, 9));
    window.key(Key::Down);
    window.key(Key::Enter);
    assert_eq!(played(&mut window), [(9, 0)], "all results go to the queue");
    window.key(Key::Escape);
    assert!(window.app.state.search.is_empty());
    assert_eq!(window.app.state.page, Page::Albums);
}

#[test]
fn a_library_chunk_keeps_the_open_album() {
    let mut window = browsing(Page::Home);
    window.click(CARD_BODY);
    let detail = window.app.state.detail.clone();
    window
        .app
        .state
        .apply(Event::Library(catalog()), Instant::now());
    window.frame();
    assert_eq!(window.app.state.detail, detail);
    window
        .app
        .state
        .apply(Event::Library(library()), Instant::now());
    window.frame();
    assert_eq!(
        window.app.state.detail, detail,
        "the not-found state is shown"
    );
}

/// The row is selected even if the click lands on its text.
#[test]
fn a_click_on_the_text_of_a_row_counts() {
    let mut window = browsing(Page::Home);
    window.click(CARD_BODY);
    window.click((270.0, 366.0));
    assert_eq!(window.app.state.view.selected, Some(0));
    let mut window = browsing(Page::Artists);
    window.click((150.0, 174.0));
    assert!(window.app.state.detail.is_some());
}

/// `cargo test --release -p musiq-app browse_frame_time -- --ignored --nocapture`
#[test]
#[ignore = "timing"]
fn browse_frame_time() {
    let tracks = (0..10_000)
        .map(|id| Track {
            id: TrackId(id),
            path: format!("m/{}/{id}.mp3", id / 12).into(),
            title: Some(format!("Song {id} unreachable city")),
            artist: Some(format!("Artist {}", id / 40)),
            album_artist: None,
            album: Some(format!("Album {}", id / 12)),
            genre: None,
            year: None,
            disc: None,
            number: Some(id % 12 + 1),
            duration: Some(Duration::from_secs(200)),
            added: std::time::SystemTime::UNIX_EPOCH,
        })
        .collect();
    let library = Arc::new(Library::new(tracks));
    for (name, page, query) in [
        ("Albums", Page::Albums, ""),
        ("Artists", Page::Artists, ""),
        ("Search", Page::Home, "son"),
    ] {
        let mut window = browsing(page);
        window
            .app
            .state
            .apply(Event::Library(library.clone()), Instant::now());
        window.app.state.search = query.into();
        let start = Instant::now();
        window.frame();
        let first = start.elapsed();
        window.context.input.pointer = Some((600.0, 400.0));
        let mut times: Vec<_> = (0..200)
            .map(|_| {
                window.context.input.scroll = 400.0;
                let start = Instant::now();
                window.frame();
                start.elapsed()
            })
            .collect();
        times.sort();
        println!(
            "{name}: first {first:?}, median {:?}, p95 {:?}",
            times[100], times[190]
        );
    }
}

/// Presses a shortcut and returns the sent commands.
fn shortcut(window: &mut Window, shortcut: Shortcut) -> Vec<Command> {
    window.context.input.push_shortcut(shortcut);
    window.frame();
    window.frame();
    window.sent()
}

#[test]
fn shortcuts_control_the_player() {
    let mut window = Window::playing(PlaybackState::Paused);
    let next = Shortcut::command(Key::Right);
    assert!(matches!(shortcut(&mut window, next)[..], [Command::Next]));
    let prev = Shortcut::command(Key::Left);
    assert!(matches!(shortcut(&mut window, prev)[..], [Command::Prev]));
    let shuffle = Shortcut::command('s');
    assert!(matches!(
        shortcut(&mut window, shuffle)[..],
        [Command::SetShuffle(true)]
    ));
    let repeat = Shortcut::command('r');
    assert!(matches!(
        shortcut(&mut window, repeat)[..],
        [Command::SetRepeat(Repeat::All)]
    ));
    // Repeated presses accumulate even before the reply.
    let down = Shortcut::command(Key::Down);
    let first = shortcut(&mut window, down);
    let second = shortcut(&mut window, down);
    let (&[Command::SetVolume(a)], &[Command::SetVolume(b)]) = (&first[..], &second[..]) else {
        panic!("{first:?} {second:?}");
    };
    assert!((a - b - 0.05).abs() < 1e-4, "{a} {b}");
    let forward = Shortcut::new(Key::Right).shift();
    let first = shortcut(&mut window, forward);
    let second = shortcut(&mut window, forward);
    let (&[Command::Seek(a)], &[Command::Seek(b)]) = (&first[..], &second[..]) else {
        panic!("{first:?} {second:?}");
    };
    assert_eq!((b - a).as_secs(), 5);
}

#[test]
fn text_editing_keys_stay_in_the_search_field() {
    let mut window = Window::playing(PlaybackState::Paused);
    shortcut(&mut window, Shortcut::command('f'));
    window.type_text("abc");
    for key in [
        Shortcut::command(Key::Left),
        Shortcut::command(Key::Right),
        Shortcut::new(Key::Left).shift(),
        Shortcut::new(Key::Right).shift(),
    ] {
        let sent = shortcut(&mut window, key);
        assert!(sent.is_empty(), "{key:?}: {sent:?}");
    }
    assert_eq!(window.app.state.search, "abc");
}

#[test]
fn shortcuts_work_after_a_slider_was_dragged_with_the_mouse() {
    for slider in [(700.0, 754.0), (1210.0, 754.0)] {
        for (keys, expected) in [
            (Shortcut::command(Key::Right), "Next"),
            (Shortcut::command(Key::Left), "Prev"),
            (Shortcut::new(Key::Right).shift(), "Seek"),
            (Shortcut::command(Key::Up), "SetVolume"),
            (Shortcut::new(Key::Space), "Toggle"),
        ] {
            let mut window = Window::playing(PlaybackState::Paused);
            window.click(slider);
            window.sent();
            let sent = shortcut(&mut window, keys);
            assert_eq!(sent.len(), 1, "{slider:?} {expected}: {sent:?}");
            let got = format!("{:?}", sent[0]);
            assert!(got.starts_with(expected), "{slider:?} {expected}: {got}");
        }
    }
}

#[test]
fn volume_keys_do_not_move_the_list_selection() {
    let mut window = songs();
    // The second row is selected.
    window.key(Key::Down);
    window.key(Key::Down);
    window.key(Key::Enter);
    let before = played(&mut window);
    let sent = shortcut(&mut window, Shortcut::command(Key::Down));
    assert!(matches!(sent[..], [Command::SetVolume(_)]), "{sent:?}");
    window.key(Key::Enter);
    assert_eq!(played(&mut window), before);
}

/// A clicked table stays focused and grabs ↑/↓: the Ctrl ones must still go to
/// the volume, and the selection must not move.
#[test]
fn volume_keys_work_after_a_row_was_clicked() {
    let mut window = songs();
    window.click(FIRST_RESULT_ROW);
    let clicked = played(&mut window);
    for key in [Key::Up, Key::Down] {
        let sent = shortcut(&mut window, Shortcut::command(key));
        assert!(matches!(sent[..], [Command::SetVolume(_)]), "{sent:?}");
    }
    window.key(Key::Enter);
    assert_eq!(played(&mut window), clicked);
}

/// A single-line field does not use Ctrl+↑/↓: they change the volume while
/// searching too and do not touch the selection in the results.
#[test]
fn volume_keys_work_while_searching() {
    let mut window = songs();
    shortcut(&mut window, Shortcut::command('f'));
    window.type_text("a");
    window.key(Key::Down);
    window.key(Key::Enter);
    let before = played(&mut window);
    let sent = shortcut(&mut window, Shortcut::command(Key::Down));
    assert!(matches!(sent[..], [Command::SetVolume(_)]), "{sent:?}");
    window.key(Key::Enter);
    assert_eq!(played(&mut window), before);
}

const QUEUE: (f32, f32) = (1084.0, 754.0);
const HEART: (f32, f32) = (1048.0, 754.0);
const FIRST_RESULT_ROW: (f32, f32) = (400.0, 350.0);
const THIRD_QUEUE_ROW: (f32, f32) = (400.0, 327.0);

#[test]
fn a_song_row_menu_queues_that_row_and_nothing_else() {
    let mut window = Window::playing(PlaybackState::Paused);
    window.app.state.page = Page::Songs;
    window.frame();
    for (item, next) in [(2, true), (3, false)] {
        window.right_click(FIRST_ROW);
        window.acted();
        window.choose(item);
        let sent = window.acted();
        match &sent[..] {
            [Command::PlayNext(tracks)] if next => assert_eq!(tracks.len(), 1),
            [Command::Enqueue(tracks)] if !next => assert_eq!(tracks.len(), 1),
            other => panic!("{item}: {other:?}"),
        }
    }
}

#[test]
fn an_open_menu_owns_enter_and_escape() {
    let mut window = Window::playing(PlaybackState::Paused);
    window.app.state.page = Page::Songs;
    window.app.state.search = "a".into();
    window.frame();
    window.frame();
    // There is a selected row: without the menu Enter would play it.
    window.key(Key::Down);
    window.key(Key::Enter);
    assert!(matches!(window.acted()[..], [Command::PlayFrom { .. }]));
    let row = FIRST_RESULT_ROW;
    window.right_click(row);
    window.acted();
    window.key(Key::Escape);
    assert_eq!(window.app.state.search, "a", "Esc closes the menu");
    window.right_click(row);
    window.acted();
    window.choose(2);
    let sent = window.acted();
    assert!(matches!(sent[..], [Command::PlayNext(_)]), "{sent:?}");
}

#[test]
fn the_player_bar_button_opens_the_queue_and_rows_jump() {
    let mut window = Window::playing(PlaybackState::Playing);
    let tracks: Arc<[TrackId]> = [TrackId(1), TrackId(2), TrackId(1)].into();
    window
        .app
        .state
        .apply(Event::Queue { tracks, current: 0 }, Instant::now());
    window.click(QUEUE);
    assert_eq!(window.app.state.page, Page::Queue);
    window.acted();
    window.click(THIRD_QUEUE_ROW);
    let sent = window.acted();
    assert!(
        matches!(
            sent[..],
            [Command::JumpTo {
                at: 2,
                track: TrackId(1)
            }]
        ),
        "{sent:?}"
    );
}

#[test]
fn the_menu_keeps_its_keys_after_the_table_had_focus() {
    let mut window = Window::playing(PlaybackState::Paused);
    window.app.state.page = Page::Songs;
    window.frame();
    window.click(FIRST_ROW);
    assert!(matches!(window.acted()[..], [Command::PlayFrom { .. }]));
    window.right_click((FIRST_ROW.0, FIRST_ROW.1 + 48.0));
    window.acted();
    window.choose(2);
    let sent = window.acted();
    assert!(matches!(sent[..], [Command::PlayNext(_)]), "{sent:?}");
}

#[test]
fn the_queue_button_returns_to_where_it_was_opened() {
    let mut window = Window::playing(PlaybackState::Paused);
    let album = Detail::Artist(Some("missing".into()));
    window.app.state.open_detail(album.clone());
    window.frame();
    window.click(QUEUE);
    assert_eq!(window.app.state.page, Page::Queue);
    window.click(QUEUE);
    assert_eq!(window.app.state.detail, Some(album));
}

fn with_playlist(window: &mut Window, tracks: &[u32]) {
    let list = |id, name: &str, tracks: &[u32]| Playlist {
        id,
        name: name.into(),
        tracks: tracks.iter().map(|&id| TrackId(id)).collect(),
        missing: 0,
    };
    let lists = [list(FAVORITES, "", &[]), list(1, "Road", tracks)];
    window
        .app
        .state
        .apply(Event::Playlists(lists.into()), Instant::now());
    window.frame();
}

#[test]
fn enter_in_the_name_dialog_saves_and_does_not_play_the_selected_row() {
    let mut window = Window::playing(PlaybackState::Paused);
    with_playlist(&mut window, &[1, 2]);
    window.app.state.open_detail(Detail::Playlist(1));
    window.frame();
    window.frame();
    window.key(Key::Down);
    window.key(Key::Enter);
    assert!(matches!(window.acted()[..], [Command::PlayFrom { .. }]));
    let list = window.app.state.playlist(1).cloned().unwrap();
    window.app.state.naming = Some(Naming::rename(&list));
    window.frame();
    window.frame();
    window.type_text("mix");
    window.key(Key::Enter);
    let sent = window.acted();
    assert!(
        matches!(&sent[..], [Command::RenamePlaylist { id: 1, name }] if name.contains("mix")),
        "{sent:?}"
    );
    assert!(window.app.state.naming.is_none());
}

#[test]
fn the_suggested_export_name_is_a_legal_file_name() {
    let name = super::playlists::file_name("AC/DC: \"best of\"?");
    assert_eq!(name, "AC_DC_ _best of__.m3u8");
}

#[test]
fn the_heart_toggles_the_playing_track() {
    let mut window = Window::playing(PlaybackState::Paused);
    window.click(HEART);
    let sent = window.acted();
    assert!(matches!(sent[..], [Command::ToggleFavorite(_)]), "{sent:?}");
}

#[test]
fn an_opened_file_cannot_be_favorited() {
    let guest = Track {
        id: TrackId(u32::MAX),
        path: "outside.mp3".into(),
        title: None,
        artist: None,
        album_artist: None,
        album: None,
        genre: None,
        year: None,
        disc: None,
        number: None,
        duration: None,
        added: std::time::SystemTime::UNIX_EPOCH,
    };
    let library = Library::new(Vec::new()).with_guests(vec![guest]);
    let playing = Event::Player(PlayerSnapshot {
        state: PlaybackState::Paused,
        track: Some(TrackId(u32::MAX)),
        duration: Duration::from_secs(9),
        volume: 1.0,
        repeat: Repeat::Off,
        shuffle: false,
        sleep: Sleep::Off,
        position: Default::default(),
    });
    let mut window = Window::new(state(vec![
        folders(musiq_core::api::FolderStatus::Idle),
        Event::Library(library.into()),
        playing,
    ]));
    window.acted();
    window.click(HEART);
    let sent = window.acted();
    assert!(sent.is_empty(), "{sent:?}");
}

/// Opens the "Add to playlist" submenu of the right-click menu with the keyboard.
fn open_submenu(window: &mut Window, at: (f32, f32)) {
    window.right_click(at);
    window.acted();
    for _ in 0..5 {
        window.key(Key::Down);
    }
    window.key(Key::Right);
}

fn songs_with(lists: u32, size: (f32, f32)) -> Window {
    let mut window = Window::sized(
        state(vec![
            folders(musiq_core::api::FolderStatus::Idle),
            Event::Library(library()),
            player(PlaybackState::Paused, Repeat::Off, false),
        ]),
        1.0,
        size,
    );
    let list = |id: u32| Playlist {
        id,
        name: format!("P{id}"),
        tracks: Arc::default(),
        missing: 0,
    };
    let lists: Vec<_> = (0..=lists).map(list).collect();
    window
        .app
        .state
        .apply(Event::Playlists(lists.into()), Instant::now());
    window.app.state.page = Page::Songs;
    window.frame();
    window.frame();
    window
}

fn added(sent: &[Command]) -> u32 {
    match sent {
        [Command::AddToPlaylist { id, tracks }] if tracks.len() == 1 => *id,
        other => panic!("{other:?}"),
    }
}

#[test]
fn the_submenu_adds_the_song_by_keyboard_and_by_mouse() {
    let mut window = songs_with(1, (1280.0, 800.0));
    open_submenu(&mut window, FIRST_ROW);
    window.key(Key::Down);
    window.key(Key::Enter);
    assert_eq!(added(&window.acted()), 1);
    window.frame();
    assert!(!window.app.state.menu_open, "the menu closes");

    // With the mouse: the submenu opens on hovering the item.
    window.right_click(FIRST_ROW);
    window.context.input.pointer = Some(SUBMENU_ITEM);
    for _ in 0..3 {
        window.frame();
        std::thread::sleep(Duration::from_millis(200));
    }
    window.acted();
    window.click(SUBMENU_SECOND);
    assert_eq!(added(&window.acted()), 1);
    window.frame();
    assert!(!window.app.state.menu_open);
}

#[test]
fn a_new_playlist_from_the_menu_takes_the_song_and_plays_nothing() {
    let mut window = songs_with(1, (1280.0, 800.0));
    open_submenu(&mut window, FIRST_ROW);
    window.key(Key::Enter);
    for _ in 0..3 {
        window.frame();
    }
    assert!(window.app.state.naming.is_some(), "the dialog stays open");
    assert!(window.acted().is_empty());
    window.type_text("New");
    window.key(Key::Enter);
    let sent = window.acted();
    assert!(
        matches!(&sent[..], [Command::CreatePlaylist { name, tracks }]
            if name == "New" && tracks.len() == 1),
        "{sent:?}"
    );
}

#[test]
fn a_long_submenu_scrolls_to_the_last_playlist() {
    let mut window = songs_with(30, (1000.0, 500.0));
    open_submenu(&mut window, (400.0, 217.0));
    let input = &mut window.context.input;
    (input.pointer, input.scroll) = (Some(SUBMENU_WHEEL), 5000.0);
    window.frame();
    window.context.input.scroll = 5000.0;
    for _ in 0..3 {
        window.frame();
        window.context.input.scroll = 0.0;
    }
    window.click(SUBMENU_BOTTOM);
    assert_eq!(added(&window.acted()), 30);
}

#[test]
fn the_second_copy_in_a_playlist_is_the_one_removed() {
    let mut window = Window::playing(PlaybackState::Paused);
    with_playlist(&mut window, &[1, 1]);
    window.app.state.open_detail(Detail::Playlist(1));
    window.frame();
    window.frame();
    window.right_click(SECOND_PLAYLIST_ROW);
    window.acted();
    // The one before the last item: Remove from playlist.
    for _ in 0..8 {
        window.key(Key::Down);
    }
    window.key(Key::Enter);
    let sent = window.acted();
    assert!(
        matches!(
            sent[..],
            [Command::RemoveFromPlaylist {
                id: 1,
                at: 1,
                track: TrackId(1)
            }]
        ),
        "{sent:?}"
    );
}

const SUBMENU_ITEM: (f32, f32) = (480.0, 381.0);
const SUBMENU_SECOND: (f32, f32) = (630.0, 417.0);
const SUBMENU_WHEEL: (f32, f32) = (700.0, 300.0);
const SUBMENU_BOTTOM: (f32, f32) = (700.0, 477.0);
const SECOND_PLAYLIST_ROW: (f32, f32) = (400.0, 253.0);

/// The heart and "…" button of the first row.
const ROW_HEART: (f32, f32) = (1161.0, 224.0);
const ROW_MORE: (f32, f32) = (1197.0, 224.0);

#[test]
fn row_buttons_favorite_and_open_the_menu_without_playing() {
    let mut window = songs_with(1, (1280.0, 800.0));
    window.click(ROW_HEART);
    let sent = window.acted();
    assert!(matches!(sent[..], [Command::ToggleFavorite(_)]), "{sent:?}");
    window.click(ROW_MORE);
    assert!(window.acted().is_empty());
    assert!(window.app.state.menu_open);
    window.choose(2);
    let sent = window.acted();
    assert!(matches!(sent[..], [Command::PlayNext(_)]), "{sent:?}");
    // No focus stays after the menu: Space is play/pause again.
    window.key(Key::Space);
    let sent = window.acted();
    assert!(matches!(sent[..], [Command::Toggle]), "{sent:?}");
}

#[test]
fn playlist_row_buttons_act_on_that_row() {
    let mut window = Window::playing(PlaybackState::Paused);
    with_playlist(&mut window, &[1, 1]);
    window.app.state.open_detail(Detail::Playlist(1));
    window.frame();
    window.frame();
    window.click((PLAYLIST_HEART, SECOND_PLAYLIST_ROW.1));
    let sent = window.acted();
    assert!(
        matches!(sent[..], [Command::ToggleFavorite(TrackId(1))]),
        "{sent:?}"
    );
    window.click((PLAYLIST_HEART + 36.0, SECOND_PLAYLIST_ROW.1));
    for _ in 0..8 {
        window.key(Key::Down);
    }
    window.key(Key::Enter);
    let sent = window.acted();
    assert!(
        matches!(sent[..], [Command::RemoveFromPlaylist { id: 1, at: 1, .. }]),
        "{sent:?}"
    );
}

const PLAYLIST_HEART: f32 = 1186.0;

/// The "Audio output" list in Settings.
const DEVICE: (f32, f32) = (1092.0, 562.0);
/// The third row of the opened list.
const THIRD_DEVICE: (f32, f32) = (1092.0, 666.0);

#[test]
fn an_output_device_is_chosen_in_the_settings() {
    let mut window = Window::playing(PlaybackState::Paused);
    window.click(SETTINGS);
    assert!(matches!(window.acted()[..], [Command::ListOutputDevices]));
    let devices = [("a", "Speakers"), ("b", "Headphones")].map(|(id, name)| OutputDevice {
        id: id.into(),
        name: name.into(),
    });
    window
        .app
        .state
        .apply(Event::OutputDevices(devices.into()), Instant::now());
    window.frame();
    window.click(DEVICE);
    // The list is refreshed on open.
    assert!(matches!(window.acted()[..], [Command::ListOutputDevices]));
    // After a mouse choice Space does not open the list, it is play/pause.
    window.click(THIRD_DEVICE);
    assert_eq!(
        window.app.state.prefs.device.as_ref().map(|d| &*d.name),
        Some("Headphones")
    );
    window.acted();
    window.key(Key::Space);
    assert!(matches!(window.acted()[..], [Command::Toggle]));
}

/// The equalizer switch and the right side of the 31 Hz slider.
const EQ_SWITCH: (f32, f32) = (1229.0, 631.0);
const FIRST_BAND: (f32, f32) = (179.0, 625.0);
/// The bands start below the fold: the page is scrolled by this much, the switch with them.
const BANDS_SCROLL: f32 = 100.0;

#[test]
fn the_equalizer_is_switched_on_and_a_band_is_set_with_the_mouse() {
    let mut window = Window::playing(PlaybackState::Paused);
    window.click(SETTINGS);
    window.click(EQ_SWITCH);
    assert!(window.app.state.prefs.equalizer);
    window.frame();
    window.context.input.pointer = Some(FIRST_BAND);
    window.context.input.scroll = BANDS_SCROLL;
    window.frame();
    window.context.input.scroll = 0.0;
    // The scroll is animated.
    for _ in 0..30 {
        std::thread::sleep(Duration::from_millis(10));
        window.frame();
    }
    window.click(FIRST_BAND);
    let bands = window.app.state.prefs.bands;
    assert!(bands[0] > 6 && bands[1..] == [0; 9], "{bands:?}");
    // No focus stays after the mouse.
    window.acted();
    window.key(Key::Space);
    assert!(matches!(window.acted()[..], [Command::Toggle]));
    window.click((EQ_SWITCH.0, EQ_SWITCH.1 - BANDS_SCROLL));
    assert!(!window.app.state.prefs.equalizer);
    // The curve is kept when switched off.
    assert_eq!(window.app.state.prefs.bands, bands);
}

/// The "Audio output" button on the PlayerBar.
const OUTPUT_BUTTON: (f32, f32) = (1012.0, 754.0);
const THIRD_OUTPUT: (f32, f32) = (935.0, 708.0);

#[test]
fn an_output_device_is_chosen_from_the_player_bar() {
    let mut window = Window::playing(PlaybackState::Paused);
    window.click(OUTPUT_BUTTON);
    assert!(matches!(window.acted()[..], [Command::ListOutputDevices]));
    let devices = [("a", "Speakers"), ("b", "Headphones")].map(|(id, name)| OutputDevice {
        id: id.into(),
        name: name.into(),
    });
    window
        .app
        .state
        .apply(Event::OutputDevices(devices.into()), Instant::now());
    window.frame();
    // The third radio in the popover.
    window.click(THIRD_OUTPUT);
    assert_eq!(
        window.app.state.prefs.device.as_ref().map(|d| &*d.name),
        Some("Headphones")
    );
    // The popover is closed and no focus remains.
    window.frame();
    window.acted();
    window.key(Key::Space);
    assert!(matches!(window.acted()[..], [Command::Toggle]));
}

const MINI: (f32, f32) = (800.0, super::MINI_HEIGHT);
fn mini_window() -> Window {
    let mut state = state(vec![
        Event::Library(library()),
        player(PlaybackState::Paused, Repeat::Off, false),
    ]);
    state.mini = true;
    Window::sized(state, 1.0, MINI)
}

#[test]
fn mini_window_expands_on_a_device_error() {
    let mut window = mini_window();
    window.app.state.device_error = true;
    window.frame();
    assert!(!window.app.state.mini);
}

#[test]
fn mini_window_expands_for_a_notice() {
    let mut window = mini_window();
    window.app.state.toast = Some((Toast::AllFailed, Instant::now()));
    window.frame();
    assert!(!window.app.state.mini);
}

#[test]
fn mini_window_has_nothing_that_enlarges_it() {
    let mut window = mini_window();
    // In the full window the maximize, "Audio output" and "Queue" buttons are here.
    for at in [(731.0, 20.0), (596.0, 76.0), (668.0, 76.0)] {
        window.click(at);
        assert!(window.app.state.mini);
        assert_eq!(window.app.state.page, Page::default());
        assert!(!window.app.state.menu_open);
    }
}

/// A window with the right panel open.
fn with_panel((w, h): (f32, f32)) -> Window {
    let mut window = Window::sized(
        state(vec![
            folders(musiq_core::api::FolderStatus::Idle),
            Event::Library(library()),
            player(PlaybackState::Paused, Repeat::Off, false),
        ]),
        1.0,
        (w, h),
    );
    window.sent();
    window.app.state.prefs.panel = true;
    window.app.state.details_asked = None;
    window.frame();
    window.frame();
    window
}

fn asked(commands: &[Command]) -> usize {
    commands
        .iter()
        .filter(|c| matches!(c, Command::LoadDetails(TrackId(1248))))
        .count()
}

#[test]
fn the_panel_asks_once_and_ignores_other_answers() {
    let mut window = with_panel((1280.0, 800.0));
    assert_eq!(window.app.state.aside, 300.0);
    assert_eq!(asked(&window.sent()), 1);
    let answer = |track| Event::Details {
        track: TrackId(track),
        details: Default::default(),
    };
    window.app.state.apply(answer(1), Instant::now());
    assert!(
        window.app.state.details.is_none(),
        "reply for another track"
    );
    window.app.state.apply(answer(1248), Instant::now());
    assert!(window.app.state.details.is_some());
    window.frame();
    assert_eq!(asked(&window.sent()), 0);
    window
        .app
        .state
        .apply(Event::Library(library()), Instant::now());
    window.frame();
    assert_eq!(asked(&window.sent()), 1, "tags may have changed");
}

#[test]
fn the_panel_hides_in_a_narrow_window_without_losing_the_choice() {
    let mut window = with_panel((1079.0, 700.0));
    assert_eq!(window.app.state.aside, 0.0);
    assert!(window.app.state.prefs.panel);
    assert_eq!(asked(&window.sent()), 0);
}

#[test]
fn the_panel_is_closed_and_reopened() {
    let mut window = with_panel((1280.0, 800.0));
    window.click(CLOSE_PANEL);
    assert!(!window.app.state.prefs.panel);
    window.frame();
    assert_eq!(window.app.state.aside, 0.0);
    window.click(PANEL_BUTTON);
    assert!(window.app.state.prefs.panel);
}

const CLOSE_PANEL: (f32, f32) = (1244.0, 68.0);
const PANEL_BUTTON: (f32, f32) = (1120.0, 754.0);

#[test]
fn a_synced_line_seeks_to_its_time() {
    let mut window = with_panel((1280.0, 800.0));
    let lines = (1..=3).map(|i| (Duration::from_secs(10 * i), format!("line {i}")));
    let details = musiq_core::api::Details {
        lyrics: musiq_core::api::Lyrics::Synced(lines.collect()),
        ..Default::default()
    };
    let answer = Event::Details {
        track: TrackId(1248),
        details: Arc::new(details),
    };
    window.app.state.apply(answer, Instant::now());
    window.frame();
    window.frame();
    window.sent();
    // Searched in steps down from the card header: the first line that answers is the first one.
    let sought = (440..720).step_by(8).find_map(|y| {
        window.click((1020.0, y as f32));
        window.acted().into_iter().find_map(|c| match c {
            Command::Seek(to) => Some(to),
            _ => None,
        })
    });
    assert_eq!(sought, Some(Duration::from_secs(10)));
}

#[test]
fn the_queue_tab_lists_what_waits_and_a_row_jumps() {
    let mut window = with_panel((1280.0, 800.0));
    let queue = Event::Queue {
        tracks: [TrackId(1248), TrackId(1)].into(),
        current: 0,
    };
    window.app.state.apply(queue, Instant::now());
    window.frame();
    // The tab position depends on how many lines the title takes.
    for y in (440..560).step_by(8) {
        if window.app.state.aside_tab != AsideTab::Queue {
            window.click((1210.0, y as f32));
        }
    }
    assert_eq!(window.app.state.aside_tab, AsideTab::Queue);
    window.frame();
    window.acted();
    let jumped = (490..680).step_by(8).find_map(|y| {
        window.click((1040.0, y as f32));
        window.acted().into_iter().find_map(|c| match c {
            Command::JumpTo { at, track } => Some((at, track)),
            _ => None,
        })
    });
    assert_eq!(jumped, Some((1, TrackId(1))));
}

/// The "Sleep timer" button on the PlayerBar.
const SLEEP_BUTTON: (f32, f32) = (975.0, 754.0);
/// The last radio of the popover: "End of this track".
const END_OF_TRACK: (f32, f32) = (935.0, 708.0);

#[test]
fn stop_after_the_track_is_chosen_from_the_player_bar() {
    let mut window = Window::playing(PlaybackState::Paused);
    window.click(SLEEP_BUTTON);
    assert!(window.acted().is_empty());
    window.frame();
    window.click(END_OF_TRACK);
    assert!(matches!(
        window.acted()[..],
        [Command::SetSleep(Sleep::EndOfTrack)]
    ));
    // The popover is closed and no focus remains.
    window.frame();
    window.acted();
    window.key(Key::Space);
    assert!(matches!(window.acted()[..], [Command::Toggle]));
}

/// "30 minutes" in the popover.
const HALF_HOUR: (f32, f32) = (891.0, 628.0);

#[test]
fn choosing_the_same_timer_again_restarts_it() {
    let half = Sleep::After(std::time::Duration::from_secs(30 * 60));
    let mut window = Window::playing(PlaybackState::Paused);
    let Event::Player(snapshot) = player(PlaybackState::Paused, Repeat::Off, false) else {
        unreachable!();
    };
    let snapshot = PlayerSnapshot {
        sleep: half,
        ..snapshot
    };
    window
        .app
        .state
        .apply(Event::Player(snapshot), Instant::now());
    window.frame();
    window.click(SLEEP_BUTTON);
    window.frame();
    window.click(HALF_HOUR);
    assert!(matches!(window.acted()[..], [Command::SetSleep(chosen)] if chosen == half));
}

fn editor() -> Window {
    let mut window = songs_with(0, (1280.0, 800.0));
    window.right_click(FIRST_ROW);
    window.acted();
    // Second to last: "Edit tags…"; the last is delete.
    window.key(Key::Up);
    window.key(Key::Up);
    window.key(Key::Enter);
    for _ in 0..3 {
        window.frame();
    }
    assert!(window.app.state.editing.is_some(), "the dialog opens");
    window.acted();
    window
}

#[test]
fn the_tag_editor_sends_only_what_changed_and_closes_on_success() {
    let mut window = editor();
    // With no change, Enter just closes.
    window.key(Key::Enter);
    assert!(window.app.state.editing.is_none());
    assert!(window.acted().is_empty());

    let mut window = editor();
    window.type_text("X");
    window.key(Key::Enter);
    let sent = window.acted();
    let [Command::EditTags { tracks, edit }] = &sent[..] else {
        panic!("{sent:?}");
    };
    assert_eq!(tracks.len(), 1);
    assert!(
        edit.title.as_deref().is_some_and(|t| t.contains('X')),
        "{edit:?}"
    );
    assert_eq!(
        *edit,
        TagEdit {
            title: edit.title.clone(),
            ..TagEdit::default()
        }
    );

    // Not sent again while the reply is pending.
    window.key(Key::Enter);
    assert!(window.acted().is_empty());

    let failed = |failed: Option<TagFailure>| Event::TagsEdited {
        written: usize::from(failed.is_none()),
        total: 1,
        failed,
    };
    window
        .app
        .state
        .apply(failed(Some(TagFailure::Denied)), Instant::now());
    window.frame();
    let form = window
        .app
        .state
        .editing
        .as_ref()
        .expect("the dialog stays open");
    assert!(
        form.error
            .as_deref()
            .unwrap()
            .contains("The file is unchanged")
    );
    assert!(
        form.fields[TITLE].value.contains('X'),
        "typed text is not lost"
    );

    window.key(Key::Enter);
    assert_eq!(window.acted().len(), 1);
    window.app.state.apply(failed(None), Instant::now());
    window.frame();
    window.frame();
    assert!(window.app.state.editing.is_none());
}

#[test]
fn an_album_form_marks_mixed_fields_and_checks_numbers() {
    let library = super::shots::catalog();
    let album = library.tracks().iter().find_map(|t| t.album_key()).unwrap();
    let tracks: Arc<[TrackId]> = library
        .tracks()
        .iter()
        .filter(|t| t.album_key().as_ref() == Some(&album))
        .map(|t| t.id)
        .collect();
    let mut form = TagForm::new(&library, tracks, true).unwrap();
    assert_eq!(form.edit(), Ok(TagEdit::default()));
    // Track numbers differ, the album name is the same.
    assert!(form.fields[NUMBER].mixed && form.fields[TITLE].mixed);
    assert!(!form.fields[ALBUM].mixed);
    for wrong in ["20x6", "99"] {
        form.fields[YEAR].value = wrong.into();
        assert!(form.edit().is_err(), "{wrong}");
    }
    form.fields[YEAR].value = " 1999 ".into();
    form.fields[GENRE].value = "New genre".into();
    let edit = form.edit().unwrap();
    assert_eq!(edit.year, Some(1999));
    assert_eq!(edit.genre.as_deref(), Some("New genre"));
    assert_eq!((edit.title, edit.artist, edit.number), (None, None, None));
}

#[test]
fn an_equalizer_band_is_reached_with_tab_and_raised_with_the_arrow() {
    let mut window = Window::playing(PlaybackState::Paused);
    window.click(SETTINGS);
    window.click(EQ_SWITCH);
    let flat = window.app.state.prefs.bands;
    assert_eq!(flat, [0; 10]);
    for _ in 0..40 {
        window.key(Key::Tab);
        window.key(Key::Up);
        if window.app.state.prefs.bands == [1, 0, 0, 0, 0, 0, 0, 0, 0, 0] {
            return;
        }
        window.app.state.prefs.bands = flat;
    }
    panic!("the first band was not reached by keyboard");
}

/// The last menu item is "Delete from computer…".
fn choose_delete(window: &mut Window, at: (f32, f32)) {
    window.right_click(at);
    window.acted();
    window.key(Key::Up);
    window.key(Key::Enter);
    assert!(
        window.acted().is_empty(),
        "nothing is sent without confirmation"
    );
}

#[test]
fn a_track_is_deleted_only_after_confirmation() {
    let mut window = Window::playing(PlaybackState::Paused);
    with_playlist(&mut window, &[1, 2]);
    window.app.state.open_detail(Detail::Playlist(1));
    window.frame();
    window.frame();
    choose_delete(&mut window, SECOND_PLAYLIST_ROW);
    window.click(CANCEL);
    window.click(CONFIRM);
    assert!(window.acted().is_empty(), "Cancel");
    assert!(window.app.state.trashing.is_none());

    choose_delete(&mut window, SECOND_PLAYLIST_ROW);
    window.click(CONFIRM);
    let sent = window.acted();
    assert!(
        matches!(&sent[..], [Command::DeleteTracks(tracks)] if tracks[..] == [TrackId(2)]),
        "{sent:?}"
    );
}

#[test]
fn an_album_card_deletes_every_track_of_the_album() {
    let mut window = browsing(Page::Home);
    choose_delete(&mut window, CARD_BODY);
    let album = window
        .app
        .state
        .trashing
        .clone()
        .expect("the dialog did not open");
    assert!(album.len() > 1, "{album:?}");
    window.click(CONFIRM);
    let sent = window.acted();
    assert!(
        matches!(&sent[..], [Command::DeleteTracks(tracks)] if *tracks == album),
        "{sent:?}"
    );
}

/// Changes the process-wide language, so it must not run with the tests that read
/// English: `cargo test -p musiq-app the_language_is_chosen -- --ignored`.
/// With `MUSIQ_SHOTS` the open list is written there.
#[test]
#[ignore = "changes the global language"]
fn the_language_is_chosen_in_the_settings() {
    let out = std::env::var_os("MUSIQ_SHOTS").map(std::path::PathBuf::from);
    // "System default" and every language.
    const LANGUAGES_ROWS: usize = crate::i18n::LANGUAGES.len() + 1;
    for (size, select) in [((1280.0, 800.0), 1092.0), ((800.0, 500.0), 612.0)] {
        let mut window = Window::sized(state(vec![Event::Library(library())]), 1.0, size);
        window.app.state.page = Page::Settings;
        window.frame();
        window.frame();
        let save = |window: &mut Window, name: &str| {
            let Some(out) = &out else { return };
            std::thread::sleep(Duration::from_millis(300));
            window.frame();
            window.frame();
            let shot = window.target.snapshot();
            let rgb = shot
                .pixels
                .iter()
                .flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8])
                .collect();
            image::RgbImage::from_raw(shot.width, shot.height, rgb)
                .unwrap()
                .save(out.join(format!("{name}-{}.png", size.0)))
                .unwrap();
        };
        window.click((select, 240.0));
        save(&mut window, "language-open");
        // "System default", English, العربية, Azərbaycanca; the arrows start at the first row.
        for _ in 0..4 {
            window.key(Key::Down);
        }
        window.key(Key::Enter);
        save(&mut window, "language-az");
        assert_eq!(window.app.state.prefs.language, Some("az"));
        assert_eq!(crate::i18n::t("page-settings"), "Parametrlər");
        assert_eq!(Page::Settings.name(), "Parametrlər");
        // The last row is reached from the keyboard and scrolled into view.
        window.click((select, 240.0));
        for _ in 0..LANGUAGES_ROWS {
            window.key(Key::Down);
        }
        save(&mut window, "language-end");
        window.key(Key::Enter);
        assert_eq!(window.app.state.prefs.language, Some("zh-TW"));
        window.click((select, 240.0));
        window.key(Key::Down);
        window.key(Key::Enter);
        assert_eq!(window.app.state.prefs.language, None);
    }
}
