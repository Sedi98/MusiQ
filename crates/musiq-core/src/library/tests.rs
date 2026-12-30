use std::fs;
use std::sync::atomic::AtomicUsize;
use std::sync::mpsc::channel;
use std::time::Duration;

use lofty::config::WriteOptions;
use lofty::prelude::*;
use lofty::tag::{Tag, TagType};

use super::*;
use crate::api::{Command, Event};
use crate::controller::Msg;
use crate::library::store::{Dirs, Settings};

/// Scratch folder; deleted when the test ends.
struct Dir(PathBuf);

impl Dir {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "musiq-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    /// Copies the `sine.*` sample as `name`.
    fn add(&self, fixture: &str, name: &str) -> PathBuf {
        let target = self.0.join(name);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::copy(crate::testing::fixture(fixture), &target).unwrap();
        target
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn set_tags(path: &Path, title: &str) {
    let file = lofty::read_from_path(path).unwrap();
    let mut tag = Tag::new(file.primary_tag_type());
    tag.set_title(title.into());
    tag.set_artist("İfaçı".into());
    tag.set_album("Album".into());
    tag.set_disk(2);
    tag.set_track(7);
    tag.insert_text(ItemKey::AlbumArtist, "Albom ifaçısı".into());
    tag.save_to_path(path, WriteOptions::default()).unwrap();
}

fn set_year_and_genre(path: &Path, genre: &str, options: WriteOptions) {
    let file = lofty::read_from_path(path).unwrap();
    let mut tag = Tag::new(file.primary_tag_type());
    tag.set_genre(genre.into());
    tag.set_date("2019-05-03".parse().unwrap());
    tag.save_to_path(path, options).unwrap();
}

/// Runs `task` on this thread and feeds the reports to the catalog.
fn run(catalog: &mut Catalog, task: ScanTask) -> Vec<Change> {
    let (tasks, inbox) = channel();
    let (msgs, reports) = channel();
    tasks.send(task).unwrap();
    drop(tasks);
    scan::run(inbox, msgs);
    reports
        .try_iter()
        .map(|msg| match msg {
            Msg::Scan { scan, report } => catalog.report(scan, report),
            other => panic!("{other:?}"),
        })
        .collect()
}

fn rescan(catalog: &mut Catalog, path: &Path) -> Vec<Change> {
    let task = catalog.add(path).unwrap().unwrap();
    run(catalog, task)
}

/// (file name, track), sorted by name.
fn tracks(catalog: &Catalog) -> Vec<(String, Track)> {
    let mut tracks: Vec<_> = catalog
        .library()
        .tracks()
        .iter()
        .map(|t| {
            let name = t.path.file_name().unwrap().to_string_lossy().into_owned();
            (name, t.clone())
        })
        .collect();
    tracks.sort_by(|a, b| a.0.cmp(&b.0));
    tracks
}

fn names(catalog: &Catalog) -> Vec<String> {
    tracks(catalog).into_iter().map(|(name, _)| name).collect()
}

fn found(paths: &[&Path]) -> ScanReport {
    ScanReport::Found(
        paths
            .iter()
            .map(|path| ScannedTrack {
                path: path.to_path_buf(),
                ..ScannedTrack::default()
            })
            .collect(),
    )
}

fn done() -> ScanReport {
    ScanReport::Done { unread: Vec::new() }
}

/// An absolute path for tests that do not touch the file system.
fn abs(path: &str) -> PathBuf {
    std::env::temp_dir().join("musiq-virtual").join(path)
}

fn filled(catalog: &mut Catalog, folder: &str, files: &[&str]) {
    let task = catalog.add(&abs(folder)).unwrap().unwrap();
    let paths: Vec<PathBuf> = files.iter().map(|f| abs(folder).join(f)).collect();
    let paths: Vec<&Path> = paths.iter().map(PathBuf::as_path).collect();
    catalog.report(task.scan, found(&paths));
    catalog.report(task.scan, done());
}

#[test]
fn every_format_is_scanned_with_its_tags() {
    let dir = Dir::new();
    for (i, sine) in crate::testing::SINES.iter().enumerate() {
        let extension = sine.rsplit('.').next().unwrap();
        set_tags(&dir.add(sine, &format!("{i}.{extension}")), "Title");
    }
    let mut catalog = Catalog::default();
    rescan(&mut catalog, &dir.0);
    let tracks = tracks(&catalog);
    assert_eq!(tracks.len(), crate::testing::SINES.len());
    for (name, track) in &tracks {
        assert_eq!(track.title.as_deref(), Some("Title"), "{name}");
        assert_eq!(track.album.as_deref(), Some("Album"), "{name}");
        assert_eq!(track.number, Some(7), "{name}");
        let duration = track.duration.unwrap().as_secs_f64();
        assert!((duration - 3.0).abs() < 0.1, "{name}: {duration}");
    }
}

#[test]
fn opus_in_an_ogg_file_is_read() {
    let dir = Dir::new();
    let path = dir.add("sine.opus", "a.opus");
    set_tags(&path, "Title");
    // lofty writes the tag according to the extension: rename afterwards.
    fs::rename(&path, path.with_extension("ogg")).unwrap();
    let mut catalog = Catalog::default();
    rescan(&mut catalog, &dir.0);
    let tracks = tracks(&catalog);
    assert_eq!(tracks[0].1.title.as_deref(), Some("Title"));
    assert!(tracks[0].1.duration.is_some_and(|d| d.as_secs() >= 2));
}

#[test]
fn genre_and_year_are_read_from_every_format() {
    let dir = Dir::new();
    for (i, sine) in crate::testing::SINES.iter().enumerate() {
        let extension = sine.rsplit('.').next().unwrap();
        let path = dir.add(sine, &format!("{i}.{extension}"));
        set_year_and_genre(&path, "Muğam", WriteOptions::default());
    }
    let mut catalog = Catalog::default();
    rescan(&mut catalog, &dir.0);
    let tracks = tracks(&catalog);
    assert_eq!(tracks.len(), crate::testing::SINES.len());
    for (name, track) in &tracks {
        assert_eq!(track.genre.as_deref(), Some("Muğam"), "{name}");
        assert_eq!(track.year, Some(2019), "{name}");
    }
}

/// Many files have no full date, only `YEAR`; dates are also written with `/`.
#[test]
fn a_bare_or_loosely_written_year_is_read() {
    let dir = Dir::new();
    let write = |sine: &str, name: &str, kind: TagType, key: ItemKey, value: &str| {
        let mut tag = Tag::new(kind);
        assert!(tag.insert_text(key, value.into()), "{name}");
        let path = dir.add(sine, name);
        // A file with only ID3v1: the sample's ID3v2 tag is removed.
        if kind == TagType::Id3v1 {
            TagType::Id3v2
                .remove_from_path(&path, WriteOptions::default())
                .unwrap();
        }
        tag.save_to_path(path, WriteOptions::default()).unwrap();
    };
    let vorbis = TagType::VorbisComments;
    write("sine.flac", "a.flac", vorbis, ItemKey::Year, "1999");
    write("sine.ogg", "b.ogg", vorbis, ItemKey::Year, "1999");
    write("sine.mp3", "c.mp3", TagType::Id3v1, ItemKey::Year, "1999");
    write(
        "sine.flac",
        "d.flac",
        vorbis,
        ItemKey::RecordingDate,
        "1999/05/03",
    );
    write(
        "sine.flac",
        "e.flac",
        vorbis,
        ItemKey::RecordingDate,
        "03.05.1999",
    );
    let mut catalog = Catalog::default();
    rescan(&mut catalog, &dir.0);
    let years: Vec<_> = tracks(&catalog)
        .iter()
        .map(|(name, t)| (name.clone(), t.year))
        .collect();
    for (name, year) in &years {
        assert_eq!(*year, Some(1999), "{name}");
    }
}

/// In ID3v2.3 the year is in a separate frame (`TYER`); the genre may be a number.
#[test]
fn old_id3_years_and_numeric_genres_are_read() {
    let dir = Dir::new();
    let old = WriteOptions::default().use_id3v23(true);
    set_year_and_genre(&dir.add("sine.mp3", "a.mp3"), "(17)", old);
    set_year_and_genre(&dir.add("sine.mp3", "b.mp3"), "17", WriteOptions::default());
    dir.add("sine.mp3", "c.mp3");
    let mut catalog = Catalog::default();
    rescan(&mut catalog, &dir.0);
    let tracks = tracks(&catalog);
    for (name, track) in &tracks[..2] {
        assert_eq!(track.genre.as_deref(), Some("Rock"), "{name}");
        assert_eq!(track.year, Some(2019), "{name}");
    }
    assert_eq!(
        (tracks[2].1.genre.as_deref(), tracks[2].1.year),
        (None, None)
    );
}

/// Format 1 of `library.bin` (written by the code of that time; `OsString` is written
/// differently per platform).
#[test]
fn a_version_1_library_is_migrated() {
    let name = format!("library-v1-{}.bin", std::env::consts::FAMILY);
    let dir = Dir::new();
    let file = dir.0.join("library.bin");
    fs::copy(crate::testing::fixture(&name), &file).unwrap();

    let old = store::load_library(&file).unwrap().unwrap();
    assert_eq!(old.folders, ["/m", "/musiqi ə"]);
    assert_eq!(old.next_id, 9);
    let track = Track {
        id: TrackId(7),
        path: "/m/a ş.mp3".into(),
        title: Some("Ad".into()),
        artist: Some("İfaçı".into()),
        album_artist: Some("AA".into()),
        album: Some("Albom".into()),
        genre: None,
        year: None,
        disc: Some(2),
        number: Some(3),
        duration: Some(Duration::from_millis(61_500)),
        added: SystemTime::UNIX_EPOCH + Duration::from_secs(1_700_000_000),
    };
    assert_eq!(old.tracks, std::slice::from_ref(&track));
    assert!(file.exists() && !file.with_extension("bak").exists());

    // Written and read in the new format.
    store::save_library(&file, &old).unwrap();
    assert_eq!(fs::read(&file).unwrap()[3], 2);
    let new = store::load_library(&file).unwrap().unwrap();
    assert_eq!(new.tracks, [track]);
}

#[test]
fn scans_formats_subfolders_and_tags() {
    let dir = Dir::new();
    set_tags(&dir.add("sine.mp3", "a.mp3"), "Title");
    dir.add("sine.flac", "sub/café/b.FLAC");
    dir.add("sine.m4a", "sub/c.m4a");
    dir.add("sine.mp3", "...Album/d.mp3");
    dir.add("sine.mp3", "._a.mp3");
    fs::write(dir.0.join("broken.mp3"), b"not mp3").unwrap();
    fs::write(dir.0.join("cover.jpg"), b"jpg").unwrap();

    let mut catalog = Catalog::default();
    let changes = rescan(&mut catalog, &dir.0);
    assert_eq!(
        changes,
        [Change::Folders, Change::Progress, Change::Finished]
    );
    assert_eq!(names(&catalog), ["a.mp3", "b.FLAC", "c.m4a", "d.mp3"]);

    let tracks = tracks(&catalog);
    let tagged = &tracks[0].1;
    assert_eq!(tagged.title.as_deref(), Some("Title"));
    assert_eq!(tagged.artist.as_deref(), Some("İfaçı"));
    assert_eq!(tagged.album.as_deref(), Some("Album"));
    assert_eq!(tagged.album_artist.as_deref(), Some("Albom ifaçısı"));
    assert_eq!((tagged.disc, tagged.number), (Some(2), Some(7)));
    for (_, track) in &tracks {
        assert!(track.duration.is_some_and(|d| !d.is_zero()), "{track:?}");
    }
    assert_eq!(tracks[1].1.title, None);

    let folders = catalog.folders();
    assert_eq!(folders.len(), 1);
    assert_eq!(folders[0].tracks, 4);
    assert_eq!(folders[0].status, FolderStatus::Idle);
}

#[test]
fn rescan_keeps_ids_and_added_time() {
    let dir = Dir::new();
    dir.add("sine.mp3", "kept.mp3");
    let removed = dir.add("sine.flac", "removed.flac");
    let mut catalog = Catalog::default();
    rescan(&mut catalog, &dir.0);
    let before = tracks(&catalog);
    let kept = before[0].1.clone();
    assert_eq!(kept.title, None);

    std::thread::sleep(Duration::from_millis(20));
    set_tags(&dir.0.join("kept.mp3"), "New title");
    fs::remove_file(removed).unwrap();
    dir.add("sine.m4a", "new.m4a");
    rescan(&mut catalog, &dir.0);

    assert_eq!(names(&catalog), ["kept.mp3", "new.m4a"]);
    let after = tracks(&catalog);
    assert_eq!((after[0].1.id, after[0].1.added), (kept.id, kept.added));
    assert_eq!(after[0].1.title.as_deref(), Some("New title"));
    assert!(before.iter().all(|(_, t)| t.id != after[1].1.id));
    assert!(after[1].1.added > kept.added);
}

#[test]
fn missing_folder_is_unreadable_and_keeps_tracks() {
    let dir = Dir::new();
    let music = dir.0.join("music");
    dir.add("sine.mp3", "music/a.mp3");
    let mut catalog = Catalog::default();
    rescan(&mut catalog, &music);

    fs::remove_dir_all(&music).unwrap();
    let changes = rescan(&mut catalog, &music);
    assert_eq!(
        changes,
        [Change::Folders, Change::Unreadable(music.clone())]
    );
    assert_eq!(names(&catalog), ["a.mp3"]);
    assert_eq!(catalog.folders()[0].status, FolderStatus::Unreadable);
    assert_eq!(catalog.folders()[0].tracks, 1);
}

#[test]
fn unread_parts_keep_their_tracks() {
    let mut catalog = Catalog::default();
    filled(&mut catalog, "m", &["a.mp3", "sub/b.mp3", "sub2/c.mp3"]);
    let task = catalog.add(&abs("m")).unwrap().unwrap();
    catalog.report(
        task.scan,
        ScanReport::Done {
            unread: vec![abs("m").join("sub")],
        },
    );
    assert_eq!(names(&catalog), ["b.mp3"]);
}

#[test]
fn child_folder_is_refused_and_parent_replaces_children() {
    let mut catalog = Catalog::default();
    filled(&mut catalog, "Music/rock", &["a.mp3"]);
    filled(&mut catalog, "Music2", &["b.mp3"]);
    let before = tracks(&catalog);

    let inside = abs("Music/rock").join("x");
    assert_eq!(catalog.add(&inside).unwrap_err(), abs("Music/rock"));
    assert_eq!(catalog.folders().len(), 2);

    let child_scan = catalog.add(&abs("Music/rock")).unwrap().unwrap();
    let parent = catalog.add(&abs("Music")).unwrap().unwrap();
    assert!(child_scan.cancel.load(Ordering::Relaxed));
    assert_eq!(catalog.report(child_scan.scan, done()), Change::None);

    let paths: Vec<_> = catalog.folders().iter().map(|f| f.path.clone()).collect();
    assert_eq!(paths, [abs("Music2"), abs("Music")]);
    let a = abs("Music/rock").join("a.mp3");
    catalog.report(parent.scan, found(&[&a]));
    catalog.report(parent.scan, done());
    let after = tracks(&catalog);
    assert_eq!(after.len(), 2);
    assert_eq!(
        (after[0].1.id, after[0].1.added),
        (before[0].1.id, before[0].1.added)
    );
}

#[test]
fn pending_scan_is_not_restarted() {
    let mut catalog = Catalog::default();
    let task = catalog.add(&abs("m")).unwrap().unwrap();
    assert!(catalog.add(&abs("m")).unwrap().is_none());
    catalog.report(task.scan, ScanReport::Started);
    assert!(catalog.add(&abs("m")).unwrap().is_none());
    catalog.report(task.scan, done());
    assert!(catalog.add(&abs("m")).unwrap().is_some());
}

#[cfg(windows)]
#[test]
fn windows_paths_ignore_case() {
    let mut catalog = Catalog::default();
    filled(&mut catalog, "Music", &["a.mp3"]);
    let id = tracks(&catalog)[0].1.id;
    filled(&mut catalog, "MUSIC", &["A.mp3"]);
    assert_eq!(catalog.folders().len(), 1);
    assert_eq!(tracks(&catalog)[0].1.id, id);
    assert!(catalog.remove(&abs("music")));
    assert!(names(&catalog).is_empty());
}

#[test]
fn removed_folder_ignores_late_reports() {
    let mut catalog = Catalog::default();
    filled(&mut catalog, "other", &["o.mp3"]);
    let queued = catalog.add(&abs("m")).unwrap().unwrap();
    assert!(catalog.remove(&abs("m")));
    assert!(queued.cancel.load(Ordering::Relaxed));
    assert!(run(&mut catalog, queued).is_empty());

    let scanning = catalog.add(&abs("m")).unwrap().unwrap();
    catalog.report(scanning.scan, ScanReport::Started);
    assert!(catalog.remove(&abs("m")));
    let again = catalog.add(&abs("m")).unwrap().unwrap();
    let a = abs("m").join("a.mp3");
    assert_eq!(catalog.report(scanning.scan, found(&[&a])), Change::None);
    assert_eq!(names(&catalog), ["o.mp3"]);
    assert!(!again.cancel.load(Ordering::Relaxed));
    assert!(!catalog.remove(&abs("missing")));
}

/// With real threads: startup order, scan and removal. No audio device is opened.
#[test]
fn core_scans_and_removes_a_folder() {
    let dir = Dir::new();
    dir.add("sine.mp3", "a.mp3");
    dir.add("sine.flac", "b.flac");
    let (core, events) = crate::start(None, Arc::new(|| {}));
    let next = || events.recv_timeout(Duration::from_secs(10)).unwrap();

    assert!(matches!(next(), Event::Folders(f) if f.is_empty()));
    assert!(matches!(next(), Event::Library(l) if l.tracks().is_empty()));
    assert!(matches!(next(), Event::Player(_)));

    core.send(Command::ScanFolder(dir.0.clone()));
    let mut count = 0;
    loop {
        match next() {
            Event::Library(library) => count = library.tracks().len(),
            Event::Folders(f) if f[0].status == FolderStatus::Idle => break,
            _ => {}
        }
    }
    // The full library comes before the folder is idle.
    assert_eq!(count, 2);

    core.send(Command::RemoveFolder(dir.0.clone()));
    loop {
        if matches!(next(), Event::Library(l) if l.tracks().is_empty()) {
            break;
        }
    }
}

impl Dir {
    /// `Dirs` inside the scratch folder: the real user's files are not touched.
    fn dirs(&self) -> Dirs {
        Dirs {
            config: self.0.join("config"),
            data: self.0.join("data"),
            cache: self.0.join("cache"),
        }
    }
}

struct Session {
    core: crate::Core,
    events: std::sync::mpsc::Receiver<Event>,
}

/// What arrives at startup: the saved state, before the scan.
struct Opened {
    folders: Arc<[Folder]>,
    library: Arc<Library>,
    volume: f32,
}

impl Session {
    fn open(dirs: Dirs) -> (Self, Opened) {
        let (core, events) = crate::start(Some(dirs), Arc::new(|| {}));
        let session = Self { core, events };
        let Event::Folders(folders) = session.next() else {
            panic!("Folders must come first");
        };
        let Event::Library(library) = session.next() else {
            panic!("Library must come next");
        };
        let Event::Player(player) = session.next() else {
            panic!("Player must come next");
        };
        let opened = Opened {
            folders,
            library,
            volume: player.volume,
        };
        (session, opened)
    }

    fn next(&self) -> Event {
        self.events.recv_timeout(Duration::from_secs(10)).unwrap()
    }

    /// Waits for the scan to finish and returns the library published by then.
    fn scanned(&self) -> Arc<Library> {
        let mut published = None;
        loop {
            match self.next() {
                Event::Library(library) => published = Some(library),
                Event::Folders(folders)
                    if folders.iter().all(|f| {
                        matches!(f.status, FolderStatus::Idle | FolderStatus::Unreadable)
                    }) =>
                {
                    return published.expect("the library comes before the folders are idle");
                }
                _ => {}
            }
        }
    }
}

#[test]
fn reopening_keeps_folders_tracks_and_volume() {
    let dir = Dir::new();
    let music = dir.0.join("music");
    set_tags(&dir.add("sine.mp3", "music/a.mp3"), "Title");
    dir.add("sine.flac", "music/b.flac");

    let (session, opened) = Session::open(dir.dirs());
    assert!(opened.folders.is_empty());
    assert_eq!(opened.volume, 1.0);
    session.core.send(Command::ScanFolder(music.clone()));
    let before = session.scanned();
    assert_eq!(before.tracks().len(), 2);
    // Closed without waiting for the delay: `Drop` must write.
    session.core.send(Command::SetVolume(0.25));
    drop(session);

    std::thread::sleep(Duration::from_millis(20));
    let (session, opened) = Session::open(dir.dirs());
    assert_eq!(opened.volume, 0.25);
    assert_eq!(opened.folders.len(), 1);
    assert_eq!(opened.folders[0].path, music);
    assert_eq!(opened.folders[0].tracks, 2);
    assert_eq!(opened.folders[0].status, FolderStatus::Queued);
    assert_eq!(opened.library.tracks(), before.tracks());
    // The scan at startup does not change `id` or `added`.
    assert_eq!(session.scanned().tracks(), before.tracks());
}

#[test]
fn removed_ids_are_not_reused_after_reopening() {
    let dir = Dir::new();
    let music = dir.0.join("music");
    dir.add("sine.mp3", "music/a.mp3");
    let (session, _) = Session::open(dir.dirs());
    session.core.send(Command::ScanFolder(music.clone()));
    session.scanned();
    let last = dir.add("sine.mp3", "music/b.mp3");
    session.core.send(Command::ScanFolder(music.clone()));
    let highest = session.scanned().tracks()[1].id;
    drop(session);

    fs::remove_file(last).unwrap();
    let (session, _) = Session::open(dir.dirs());
    assert_eq!(session.scanned().tracks().len(), 1);
    drop(session);

    dir.add("sine.flac", "music/c.flac");
    let (session, _) = Session::open(dir.dirs());
    assert!(session.scanned().tracks()[1].id > highest);
}

#[test]
fn folder_missing_at_reopen_keeps_its_tracks() {
    let dir = Dir::new();
    let music = dir.0.join("music");
    dir.add("sine.mp3", "music/a.mp3");
    let (session, _) = Session::open(dir.dirs());
    session.core.send(Command::ScanFolder(music.clone()));
    let before = session.scanned();
    drop(session);

    fs::remove_dir_all(&music).unwrap();
    let (session, _) = Session::open(dir.dirs());
    assert_eq!(session.scanned().tracks(), before.tracks());
    drop(session);

    let (_session, opened) = Session::open(dir.dirs());
    assert_eq!(opened.library.tracks(), before.tracks());
}

#[test]
fn unreadable_files_are_set_aside() {
    let dir = Dir::new();
    let file = dir.0.join("library.bin");
    assert!(store::load_library(&file).unwrap().is_none());
    assert!(!file.with_extension("bak").exists());

    for bytes in [
        &b"junk"[..],
        b"MSQ\xff",
        b"MSQ\x01\xff\xff",
        b"MSQ\x02\xff\xff",
    ] {
        fs::write(&file, bytes).unwrap();
        assert!(store::load_library(&file).unwrap().is_none());
        assert!(!file.exists());
        assert_eq!(fs::read(file.with_extension("bak")).unwrap(), bytes);
    }

    store::save(&file, &Settings { volume: 0.5 }).unwrap();
    assert_eq!(store::load::<Settings>(&file).unwrap().unwrap().volume, 0.5);
}

#[test]
fn unreadable_library_is_not_overwritten() {
    let dir = Dir::new();
    dir.add("sine.mp3", "music/a.mp3");
    // An unreadable "file": a folder occupying the name.
    let file = dir.dirs().library_file();
    fs::create_dir_all(&file).unwrap();

    let (session, _) = Session::open(dir.dirs());
    session.core.send(Command::ScanFolder(dir.0.join("music")));
    assert_eq!(session.scanned().tracks().len(), 1);
    session.core.send(Command::SetVolume(0.5));
    drop(session);

    assert!(file.is_dir());
    assert!(!file.with_extension("bak").exists());
    assert!(!dir.dirs().settings_file().exists());
}

/// On Linux a file name may not be UTF-8.
#[cfg(unix)]
#[test]
fn non_utf8_paths_are_saved() {
    use std::os::unix::ffi::OsStringExt;

    let name = std::ffi::OsString::from_vec(b"/m/\xff.mp3".to_vec());
    let mut catalog = Catalog::default();
    let task = catalog.add(Path::new("/m")).unwrap().unwrap();
    catalog.report(task.scan, found(&[Path::new(&name)]));

    let dir = Dir::new();
    let file = dir.0.join("library.bin");
    store::save_library(&file, &catalog.snapshot()).unwrap();
    let restored = Catalog::restore(store::load_library(&file).unwrap().unwrap());
    assert_eq!(restored.library().tracks(), catalog.library().tracks());
}

/// `cargo test --release -p musiq-core load_10k -- --ignored --nocapture`
#[test]
#[ignore = "benchmark"]
fn load_10k_tracks() {
    let mut catalog = Catalog::default();
    let task = catalog.add(&abs("Music")).unwrap().unwrap();
    let tracks = (0..10_000u32).map(|i| {
        let artist = format!("Artist name {}", i / 100);
        let album = format!("A rather long album name {}", i / 10);
        ScannedTrack {
            path: abs("Music")
                .join(&artist)
                .join(&album)
                .join(format!("{:02} - Track title {i}.flac", i % 10 + 1)),
            title: Some(format!("Track title {i}")),
            artist: Some(artist.clone()),
            album_artist: Some(artist),
            album: Some(album),
            genre: Some("Pop".into()),
            year: Some(2000 + i % 25),
            disc: Some(1),
            number: Some(i % 10 + 1),
            duration: Some(Duration::from_micros(215_123_456)),
        }
    });
    catalog.report(task.scan, ScanReport::Found(tracks.collect()));
    catalog.report(task.scan, done());

    let dir = Dir::new();
    let file = dir.0.join("library.bin");
    let started = std::time::Instant::now();
    store::save_library(&file, &catalog.snapshot()).unwrap();
    let saved = started.elapsed();

    // The startup work: read, build the catalog, prepare the first two events.
    let started = std::time::Instant::now();
    let restored = Catalog::restore(store::load_library(&file).unwrap().unwrap());
    let library = restored.library();
    let folders = restored.folders();
    let loaded = started.elapsed();

    assert_eq!(library.tracks().len(), 10_000);
    assert_eq!(folders[0].tracks, 10_000);
    let size = fs::metadata(&file).unwrap().len();
    println!("load {loaded:?}, save {saved:?}, file {size} bytes");
}

#[test]
fn playlists_survive_a_removed_folder_and_an_import() {
    use crate::api::Playlist;

    let temp = Dir::new();
    let music = temp.0.join("music");
    temp.add("sine.flac", "music/a.flac");
    temp.add("sine.mp3", "music/b.mp3");
    let dirs = temp.dirs();
    let (core, events) = crate::start(Some(dirs.clone()), Arc::new(|| {}));
    let lists = |events: &std::sync::mpsc::Receiver<Event>| -> Arc<[Playlist]> {
        loop {
            match events.recv_timeout(Duration::from_secs(10)).unwrap() {
                Event::Playlists(lists) => return lists,
                _ => continue,
            }
        }
    };
    let names = |core_lists: &[Playlist]| core_lists[1].tracks.len();
    let m3u = temp.0.join("My mix.m3u");
    fs::write(&m3u, "music/b.mp3\nmusic/A.flac\nmusic/missing.mp3\n").unwrap();
    core.send(Command::ScanFolder(music.clone()));
    // Import after the library is filled.
    loop {
        let event = events.recv_timeout(Duration::from_secs(10)).unwrap();
        if let Event::Folders(folders) = event
            && folders.iter().any(|f| f.tracks == 2)
            && folders
                .iter()
                .all(|f| f.status == crate::api::FolderStatus::Idle)
        {
            break;
        }
    }
    core.send(Command::ImportPlaylist(m3u));
    let imported = lists(&events);
    assert_eq!(imported[1].name, "My mix");
    // On Windows case does not matter.
    let expected = if cfg!(windows) { 2 } else { 1 };
    assert_eq!(names(&imported), expected);

    core.send(Command::RemoveFolder(music.clone()));
    assert_eq!(lists(&events)[1].missing, expected);
    // Missing tracks are exported too.
    let exported = temp.0.join("export.m3u8");
    core.send(Command::ExportPlaylist {
        id: imported[1].id,
        path: exported.clone(),
    });
    loop {
        let event = events.recv_timeout(Duration::from_secs(10)).unwrap();
        if let Event::Exported(written) = event {
            assert_eq!(written, Some(expected));
            break;
        }
    }
    let text = fs::read_to_string(&exported).unwrap();
    assert_eq!(text.lines().skip(1).count(), expected);
    assert!(text.contains("b.mp3"), "{text}");
    core.send(Command::ScanFolder(music));
    loop {
        let back = lists(&events);
        if back[1].missing == 0 {
            assert_eq!(names(&back), expected);
            assert_ne!(back[1].tracks, imported[1].tracks, "the IDs are new");
            break;
        }
    }
    drop(core);
    let (_core, events) = crate::start(Some(dirs), Arc::new(|| {}));
    assert_eq!(lists(&events)[1].name, "My mix");
}

#[test]
fn a_bad_playlist_file_is_never_lost_and_blocks_nothing_else() {
    let temp = Dir::new();
    let music = temp.add("sine.flac", "music/a.flac");
    let dirs = temp.dirs();
    let file = dirs.data.join("playlists.bin");
    let session = || {
        let (core, events) = crate::start(Some(dirs.clone()), Arc::new(|| {}));
        core.send(Command::CreatePlaylist {
            name: "new".into(),
            tracks: Arc::default(),
        });
        core.send(Command::ScanFolder(music.parent().unwrap().to_path_buf()));
        drop(core);
        drop(events);
    };
    // Corrupt: kept under the `.bak` name.
    fs::create_dir_all(&dirs.data).unwrap();
    fs::write(&file, b"junk").unwrap();
    session();
    assert_eq!(fs::read(file.with_extension("bak")).unwrap(), b"junk");
    // Unreadable (it is a folder): left alone, while the library is written.
    fs::remove_file(&file).unwrap();
    fs::create_dir(&file).unwrap();
    fs::remove_file(dirs.library_file()).unwrap();
    session();
    assert!(file.is_dir());
    assert!(dirs.library_file().is_file());
}

#[test]
fn a_watched_folder_picks_up_changes_once() {
    use crate::api::FolderStatus;

    let temp = Dir::new();
    let music = temp.add("sine.flac", "music/a.flac");
    let music = music.parent().unwrap();
    let (core, events) = crate::start(Some(temp.dirs()), Arc::new(|| {}));
    // Wait for a library with `tracks` tracks and a quiet folder.
    let settle = |tracks: usize| {
        let (mut idle, mut found) = (false, 0);
        while !(idle && found == tracks) {
            match events.recv_timeout(Duration::from_secs(20)).unwrap() {
                // `Folders` at the end, followed by `Library`.
                Event::Folders(folders) => {
                    idle = folders.iter().all(|f| f.status == FolderStatus::Idle);
                }
                Event::Library(library) => found = library.tracks().len(),
                _ => {}
            }
        }
    };
    let quiet = || {
        let until = std::time::Instant::now() + Duration::from_secs(5);
        while let Some(left) = until.checked_duration_since(std::time::Instant::now()) {
            if let Ok(Event::Folders(folders)) = events.recv_timeout(left) {
                panic!("scan without a reason: {folders:?}");
            }
        }
    };
    core.send(Command::ScanFolder(music.to_path_buf()));
    settle(1);
    // A new file arriving with a subfolder.
    temp.add("sine.mp3", "music/new/b.mp3");
    settle(2);
    quiet();
    fs::rename(music.join("new"), temp.0.join("aside")).unwrap();
    settle(1);
    quiet();
    core.send(Command::RemoveFolder(music.to_path_buf()));
    settle_removed(&events);
    temp.add("sine.mp3", "music/c.mp3");
    quiet();
}

fn settle_removed(events: &std::sync::mpsc::Receiver<Event>) {
    loop {
        if let Event::Folders(folders) = events.recv_timeout(Duration::from_secs(10)).unwrap()
            && folders.is_empty()
        {
            return;
        }
    }
}

#[test]
fn a_tag_update_keeps_id_and_added_and_ignores_removed_tracks() {
    let dir = std::env::temp_dir().join(format!("musiq-update-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("sine.mp3");
    fs::copy(crate::testing::fixture("sine.mp3"), &path).unwrap();
    let mut catalog = Catalog::default();
    let task = catalog.add(&dir).unwrap().unwrap();
    run(&mut catalog, task);
    let before = tracks(&catalog)[0].1.clone();

    let edit = crate::api::TagEdit {
        title: Some("New".into()),
        ..Default::default()
    };
    let written = crate::library::tags::write(&before.path, &edit).unwrap();
    catalog.update(written);
    let after = tracks(&catalog)[0].1.clone();
    assert_eq!((after.id, after.added), (before.id, before.added));
    assert_eq!(after.title.as_deref(), Some("New"));

    catalog.remove(&dir);
    catalog.update(crate::library::tags::write(&before.path, &edit).unwrap());
    assert!(tracks(&catalog).is_empty());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn editing_tags_refreshes_the_library_and_keeps_ids_and_playlists() {
    use crate::api::{FAVORITES, TagEdit};

    let temp = Dir::new();
    temp.add("sine.mp3", "music/a.mp3");
    temp.add("sine.flac", "outside.flac");
    let (session, _) = Session::open(temp.dirs());
    session.core.send(Command::ScanFolder(temp.0.join("music")));
    let library = session.scanned();
    let before = library.tracks()[0].clone();
    session.core.send(Command::ToggleFavorite(before.id));

    let edit = TagEdit {
        title: Some("New".into()),
        ..TagEdit::default()
    };
    let run = |tracks: Vec<TrackId>| {
        session.core.send(Command::EditTags {
            tracks: tracks.into(),
            edit: edit.clone(),
        });
        let (mut library, mut lists) = (None, None);
        loop {
            match session.next() {
                Event::Library(found) => library = Some(found),
                Event::Playlists(found) => lists = Some(found),
                Event::TagsEdited {
                    written,
                    total,
                    failed,
                } => {
                    assert_eq!(failed, None);
                    return (library, lists, written, total);
                }
                _ => {}
            }
        }
    };
    let (library, lists, written, total) = run(vec![before.id]);
    assert_eq!((written, total), (1, 1));
    let library = library.expect("the new library arrives before the reply");
    let after = library.track(before.id).expect("the id is kept");
    assert_eq!(after.title.as_deref(), Some("New"));
    assert_eq!(after.added, before.added);
    if let Some(lists) = lists {
        let favorites = lists.iter().find(|l| l.id == FAVORITES).unwrap();
        assert_eq!(favorites.tracks[..], [before.id]);
        assert_eq!(favorites.missing, 0);
    }

    // The temporary track's file is not modified.
    let outside = temp.0.join("outside.flac");
    let original = fs::read(&outside).unwrap();
    session.core.send(Command::OpenFiles(vec![outside.clone()]));
    let guest = loop {
        if let Event::Queue { tracks, .. } = session.next()
            && tracks.first().is_some_and(|&id| id != before.id)
        {
            break tracks[0];
        }
    };
    session.core.send(Command::Stop);
    let (_, _, written, total) = run(vec![guest]);
    assert_eq!((written, total), (0, 0));
    assert_eq!(fs::read(&outside).unwrap(), original);
}
