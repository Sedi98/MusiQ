use std::fs;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::channel;
use std::time::Duration;

use image::{ImageFormat, Rgb, RgbImage};
use lofty::config::WriteOptions;
use lofty::picture::{MimeType, Picture};
use lofty::tag::Tag;

use super::*;
use crate::api::{Command, Event, Library, Track};
use crate::library::store::Dirs;

/// Scratch folder; deleted when the test ends.
struct Dir(PathBuf);

impl Dir {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "musiq-covers-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    /// Copies the `sine.*` sample as `name`.
    fn track(&self, fixture: &str, name: &str) -> PathBuf {
        let target = self.0.join(name);
        fs::copy(crate::testing::fixture(fixture), &target).unwrap();
        target
    }

    fn cache(&self, limit: u64) -> Cache {
        Cache::open(self.0.join("covers"), limit)
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A noisy image so the JPEG is not tiny. `seed` varies the content.
fn png(width: u32, height: u32, seed: u32) -> Vec<u8> {
    let image = RgbImage::from_fn(width, height, |x, y| {
        let n = (x.wrapping_mul(31) ^ y.wrapping_mul(17) ^ seed.wrapping_mul(101))
            .wrapping_mul(2_654_435_761);
        Rgb([(n >> 8) as u8, (n >> 16) as u8, (n >> 24) as u8])
    });
    let mut bytes = Cursor::new(Vec::new());
    image.write_to(&mut bytes, ImageFormat::Png).unwrap();
    bytes.into_inner()
}

fn embed(track: &Path, pictures: &[(PictureType, Vec<u8>)]) {
    let file = lofty::read_from_path(track).unwrap();
    let mut tag = Tag::new(file.primary_tag_type());
    for (kind, data) in pictures {
        let picture = Picture::unchecked(data.clone())
            .pic_type(*kind)
            .mime_type(MimeType::Png)
            .build();
        tag.push_picture(picture);
    }
    tag.save_to_path(track, WriteOptions::default()).unwrap();
}

fn front(data: Vec<u8>) -> [(PictureType, Vec<u8>); 1] {
    [(PictureType::CoverFront, data)]
}

fn size(cover: &Path) -> (u32, u32) {
    let bytes = fs::read(cover).unwrap();
    assert_eq!(image::guess_format(&bytes).unwrap(), ImageFormat::Jpeg);
    let image = image::load_from_memory(&bytes).unwrap();
    (image.width(), image.height())
}

fn used(dir: &Path) -> u64 {
    entries(dir).map(|(_, _, len)| len).sum()
}

#[test]
fn extracts_from_every_format_and_downscales() {
    let dir = Dir::new();
    let mut cache = dir.cache(LIMIT);
    for (i, fixture) in crate::testing::SINES.into_iter().enumerate() {
        let track = dir.track(fixture, fixture);
        embed(&track, &front(png(900, 600, i as u32)));
        let cover = cache.cover(&track).unwrap_or_else(|| panic!("{fixture}"));
        assert_eq!(size(&cover), (SIZE, SIZE), "{fixture}");
    }
}

/// An image file in the folder; its colour depends on `seed`.
fn image_file(dir: &Dir, name: &str, seed: u32) -> PathBuf {
    let path = dir.0.join(name);
    fs::write(&path, png(600, 400, seed)).unwrap();
    path
}

#[test]
fn folder_image_is_used_only_without_an_embedded_picture() {
    let dir = Dir::new();
    let mut cache = dir.cache(LIMIT);
    let bare = dir.track("sine.mp3", "a.mp3");
    let tagged = dir.track("sine.flac", "b.flac");
    embed(&tagged, &front(png(500, 500, 1)));
    let embedded = cache.cover(&tagged).unwrap();
    // The extension may lie: the format is recognized from the bytes.
    let image = image_file(&dir, "Folder.JPG", 2);
    let before = (
        fs::read(&image).unwrap(),
        fs::metadata(&image).unwrap().modified().unwrap(),
    );

    let from_folder = cache.cover(&bare).unwrap();
    assert_eq!(size(&from_folder), (SIZE, SIZE));
    assert_ne!(from_folder, embedded);
    assert_eq!(cache.cover(&tagged), Some(embedded));
    let second = dir.track("sine.ogg", "c.ogg");
    assert_eq!(cache.cover(&second), Some(from_folder.clone()));
    assert_eq!(cache.cover(&bare), Some(from_folder));
    let after = (
        fs::read(&image).unwrap(),
        fs::metadata(&image).unwrap().modified().unwrap(),
    );
    assert_eq!(after, before);
}

#[test]
fn folder_image_can_appear_change_and_disappear() {
    let dir = Dir::new();
    let mut cache = dir.cache(LIMIT);
    let track = dir.track("sine.mp3", "a.mp3");
    assert_eq!(cache.cover(&track), None);
    let image = image_file(&dir, "cover.jpg", 1);
    let first = cache.cover(&track).unwrap();
    fs::write(&image, png(610, 400, 2)).unwrap();
    let changed = cache.cover(&track).unwrap();
    assert_ne!(changed, first);
    fs::remove_file(image).unwrap();
    assert_eq!(cache.cover(&track), None);
}

#[test]
fn folder_wins_over_cover_and_a_broken_image_is_skipped() {
    let dir = Dir::new();
    let mut cache = dir.cache(LIMIT);
    let track = dir.track("sine.mp3", "a.mp3");
    image_file(&dir, "cover.png", 1);
    let cover = cache.cover(&track).unwrap();
    let folder = image_file(&dir, "folder.jpg", 2);
    assert_ne!(cache.cover(&track).unwrap(), cover);
    fs::write(folder, b"not a jpg").unwrap();
    assert_eq!(cache.cover(&track), Some(cover));
}

#[test]
fn small_picture_is_cropped_but_not_enlarged() {
    let dir = Dir::new();
    let track = dir.track("sine.flac", "a.flac");
    embed(&track, &front(png(100, 60, 0)));
    let cover = dir.cache(LIMIT).cover(&track).unwrap();
    assert_eq!(size(&cover), (60, 60));
}

#[test]
fn front_cover_is_preferred() {
    let dir = Dir::new();
    let track = dir.track("sine.flac", "a.flac");
    embed(
        &track,
        &[
            (PictureType::CoverBack, png(40, 40, 1)),
            (PictureType::CoverFront, png(50, 50, 2)),
        ],
    );
    let cover = dir.cache(LIMIT).cover(&track).unwrap();
    assert_eq!(size(&cover), (50, 50));
}

#[test]
fn missing_or_broken_picture_gives_none() {
    let dir = Dir::new();
    let mut cache = dir.cache(LIMIT);
    let plain = dir.track("sine.mp3", "plain.mp3");
    let broken = dir.track("sine.flac", "broken.flac");
    embed(&broken, &front(b"\x89PNG\r\n\x1a\nbroken".to_vec()));
    let garbage = dir.0.join("garbage.mp3");
    fs::write(&garbage, b"not audio").unwrap();

    for track in [&plain, &broken, &garbage, &dir.0.join("absent.mp3")] {
        assert_eq!(cache.cover(track), None, "{}", track.display());
        assert_eq!(cache.cover(track), None, "{}", track.display());
    }
    assert_eq!(used(&cache.dir), 0);
}

#[test]
fn tracks_share_a_file_and_retagging_changes_it() {
    let dir = Dir::new();
    let mut cache = dir.cache(LIMIT);
    let a = dir.track("sine.mp3", "a.mp3");
    let b = dir.track("sine.flac", "b.flac");
    embed(&a, &front(png(64, 64, 1)));
    embed(&b, &front(png(64, 64, 1)));
    let first = cache.cover(&a).unwrap();
    assert_eq!(cache.cover(&b), Some(first.clone()));
    assert_eq!(entries(&cache.dir).count(), 1);

    embed(&b, &front(png(80, 80, 2)));
    let second = cache.cover(&b).unwrap();
    assert_ne!(first, second);
    assert_eq!(size(&second), (80, 80));
}

#[test]
fn deleted_cache_file_is_made_again() {
    let dir = Dir::new();
    let mut cache = dir.cache(LIMIT);
    let track = dir.track("sine.flac", "a.flac");
    embed(&track, &front(png(64, 64, 0)));
    let cover = cache.cover(&track).unwrap();
    fs::remove_dir_all(&cache.dir).unwrap();
    assert_eq!(cache.cover(&track), Some(cover.clone()));
    assert!(cover.exists());
}

fn set_used(file: &Path, seconds: u64) {
    let file = File::options().write(true).open(file).unwrap();
    file.set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(seconds))
        .unwrap();
}

#[test]
fn limit_is_never_exceeded_and_oldest_goes_first() {
    let dir = Dir::new();
    let tracks: Vec<PathBuf> = (0..5)
        .map(|i| {
            let track = dir.track("sine.flac", &format!("{i}.flac"));
            embed(&track, &front(png(64, 64, i)));
            track
        })
        .collect();
    let one = thumbnail(&png(64, 64, 0)).unwrap().len() as u64;
    // Three files fit, a fourth does not (sizes are about the same).
    let limit = one * 7 / 2;
    let mut cache = dir.cache(limit);

    let mut covers = Vec::new();
    for (i, track) in tracks[..3].iter().enumerate() {
        let cover = cache.cover(track).unwrap();
        set_used(&cover, 1_000 + i as u64);
        covers.push(cover);
    }
    // The first is used again: the oldest is now the second.
    assert_eq!(cache.cover(&tracks[0]), Some(covers[0].clone()));

    cache.cover(&tracks[3]).unwrap();
    assert!(used(&cache.dir) <= limit);
    assert!(covers[0].exists());
    assert!(!covers[1].exists());
    assert!(covers[2].exists());

    for track in &tracks {
        cache.cover(track).unwrap();
        assert!(used(&cache.dir) <= limit);
    }
}

#[test]
fn opening_trims_to_the_limit_and_keeps_foreign_files() {
    let dir = Dir::new();
    let covers = dir.0.join("covers");
    fs::create_dir_all(&covers).unwrap();
    for (name, len) in [
        ("0000000000000001.jpg", 600),
        ("0000000000000002.jpg", 600),
        ("0000000000000003.tmp", 10),
        ("library.bin", 5_000),
    ] {
        fs::write(covers.join(name), vec![0; len]).unwrap();
    }
    set_used(&covers.join("0000000000000001.jpg"), 1_000);
    set_used(&covers.join("0000000000000002.jpg"), 2_000);

    Cache::open(covers.clone(), 1_000);
    assert!(!covers.join("0000000000000001.jpg").exists());
    assert!(covers.join("0000000000000002.jpg").exists());
    assert!(!covers.join("0000000000000003.tmp").exists());
    assert!(covers.join("library.bin").exists());
}

#[test]
fn too_large_cover_is_not_cached() {
    let dir = Dir::new();
    let track = dir.track("sine.flac", "a.flac");
    embed(&track, &front(png(64, 64, 0)));
    let mut cache = dir.cache(100);
    assert_eq!(cache.cover(&track), None);
    assert_eq!(used(&cache.dir), 0);
}

#[test]
fn newest_request_is_served_first_and_all_are_answered() {
    let dir = Dir::new();
    let (tasks, inbox) = channel();
    let (msgs, replies) = channel();
    for i in 0..3 {
        tasks
            .send(CoverTask {
                track: TrackId(i),
                path: dir.0.join("absent.mp3"),
            })
            .unwrap();
    }
    drop(tasks);
    run(dir.0.join("covers"), LIMIT, inbox, msgs);

    let order: Vec<u32> = replies
        .iter()
        .map(|msg| match msg {
            Msg::Cover { track, .. } => track.0,
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(order, [2, 1, 0]);
}

fn library(path: &Path) -> Arc<Library> {
    let track = Track {
        id: TrackId(7),
        path: path.to_path_buf(),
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
    };
    Arc::new(Library::new(vec![track]))
}

fn reply(events: &Receiver<Event>) -> (TrackId, Option<Arc<Path>>) {
    loop {
        if let Event::Cover { track, path } = events.recv_timeout(Duration::from_secs(10)).unwrap()
        {
            return (track, path);
        }
    }
}

/// With real threads. `data` and `cache` are the same folder, as on Windows.
#[test]
fn core_answers_every_cover_request() {
    let dir = Dir::new();
    let track = dir.track("sine.flac", "a.flac");
    embed(&track, &front(png(64, 64, 0)));
    let shared = dir.0.join("local");
    let dirs = Dirs {
        config: dir.0.join("config"),
        data: shared.clone(),
        cache: shared.clone(),
    };
    let (core, events) = crate::start(Some(dirs), Arc::new(|| {}));
    core.set_library(library(&track));

    core.send(Command::LoadCover(TrackId(7)));
    let (id, path) = reply(&events);
    let path = path.expect("expected cover art");
    assert_eq!(id, TrackId(7));
    assert!(path.starts_with(shared.join("covers")));
    assert_eq!(size(&path), (64, 64));

    core.send(Command::LoadCover(TrackId(99)));
    assert_eq!(reply(&events), (TrackId(99), None));
}

#[test]
fn core_without_dirs_answers_none() {
    let dir = Dir::new();
    let track = dir.track("sine.flac", "a.flac");
    let (core, events) = crate::start(None, Arc::new(|| {}));
    core.set_library(library(&track));
    core.send(Command::LoadCover(TrackId(7)));
    assert_eq!(reply(&events), (TrackId(7), None));
}

/// `side`×`side` PNG with colours from `paint(x, y)`.
fn painted(side: u32, paint: impl Fn(u32, u32) -> [u8; 3]) -> Vec<u8> {
    let image = image::RgbImage::from_fn(side, side, |x, y| image::Rgb(paint(x, y)));
    let mut bytes = Vec::new();
    image
        .write_to(&mut std::io::Cursor::new(&mut bytes), ImageFormat::Png)
        .unwrap();
    bytes
}

#[test]
fn baked_in_bars_are_cut_so_the_picture_fills_the_square() {
    const RED: [u8; 3] = [200, 30, 30];
    // White with a black bar inside: the same thickness at top and bottom.
    let source = painted(100, |_, y| match y {
        0..20 | 80.. => [255; 3],
        20..25 | 75..80 => [0; 3],
        _ => RED,
    });
    let cover = image::load_from_memory(&thumbnail(&source).unwrap())
        .unwrap()
        .into_rgb8();
    assert_eq!(cover.dimensions(), (50, 50));
    for (x, y) in [(0, 0), (49, 0), (0, 49), (49, 49)] {
        let [r, g, b] = cover.get_pixel(x, y).0;
        assert!(r > 150 && g < 90 && b < 90, "({x}, {y}): {r} {g} {b}");
    }
}

#[test]
fn a_plain_background_is_not_taken_for_bars() {
    let source = painted(100, |x, y| {
        let away = (x as f32 - 49.5).hypot(y as f32 - 49.5);
        if away < 30.0 {
            [30, 90, 200]
        } else {
            [230, 120, 30]
        }
    });
    let cover = image::load_from_memory(&thumbnail(&source).unwrap()).unwrap();
    assert_eq!((cover.width(), cover.height()), (100, 100));
}

#[test]
fn a_wide_wordmark_on_a_plain_cover_is_not_cut_out() {
    let source = painted(100, |x, y| {
        let inside = (27..73).contains(&x) && (30..70).contains(&y);
        let stroke = !(38..62).contains(&y) || (x / 6) % 2 == 0;
        if inside && stroke { [255; 3] } else { [0; 3] }
    });
    let cover = image::load_from_memory(&thumbnail(&source).unwrap()).unwrap();
    assert_eq!((cover.width(), cover.height()), (100, 100));
}

#[test]
fn a_tiny_picture_with_an_odd_pixel_is_kept_whole() {
    let source = painted(4, |x, y| if (x, y) == (1, 2) { [255; 3] } else { [0; 3] });
    let cover = image::load_from_memory(&thumbnail(&source).unwrap()).unwrap();
    assert_eq!((cover.width(), cover.height()), (4, 4));
}
