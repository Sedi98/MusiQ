//! Cover art: taken from the tags, or if the tags have none from `folder.jpg` /
//! `cover.jpg` (`.png`) in the track's folder, downscaled and written to a bounded
//! disk cache. Runs on a separate thread so the controller and scan do not wait.
//!
//! The file name is a hash of the image content: the tracks of an album share one
//! file, and the path changes when the tag changes. The least recently used file
//! (mtime) is deleted first.

use std::collections::HashMap;
use std::fs::{self, File};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{self, BufReader, Cursor};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender};
use std::time::SystemTime;

use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, ImageReader, Limits, RgbImage, imageops};
use lofty::config::ParseOptions;
use lofty::picture::PictureType;
use lofty::prelude::*;

use crate::api::TrackId;
use crate::controller::Msg;
use crate::library::scan;

/// Upper limit of the cache size on disk.
pub(crate) const LIMIT: u64 = 64 * 1024 * 1024;
/// Side of a cover (pixels): a 200 px area at 150% scale.
const SIZE: u32 = 320;
const QUALITY: u8 = 85;
/// Bumped when the processing rules change, so old cache files are not used.
const VERSION: u32 = 4;
/// Limits of the source image: a corrupt or huge image must not fill up memory.
const MAX_SOURCE_SIDE: u32 = 8192;
const MAX_DECODE_BYTES: u64 = 128 * 1024 * 1024;
/// Maximum size of a folder image: it is read whole.
const MAX_IMAGE_BYTES: u64 = 32 * 1024 * 1024;
/// Folder image names in order of preference. Case does not matter.
const FOLDER_IMAGES: [&str; 4] = ["folder.jpg", "cover.jpg", "folder.png", "cover.png"];

#[derive(Debug)]
pub(crate) struct CoverTask {
    pub(crate) track: TrackId,
    /// The track's file.
    pub(crate) path: PathBuf,
}

/// Replies to each request with one `Msg::Cover`; returns when the channel closes. The
/// newest request is served first: visible rows must not wait during fast scrolling.
pub(crate) fn run(dir: PathBuf, limit: u64, tasks: Receiver<CoverTask>, msgs: Sender<Msg>) {
    let mut cache = Cache::open(dir, limit);
    let mut pending = Vec::new();
    loop {
        if pending.is_empty() {
            match tasks.recv() {
                Ok(task) => pending.push(task),
                Err(_) => return,
            }
        }
        pending.extend(tasks.try_iter());
        let Some(CoverTask { track, path }) = pending.pop() else {
            continue;
        };
        // If a library panics on a corrupt file, the thread must not die.
        let cover = catch_unwind(AssertUnwindSafe(|| cache.cover(&path)))
            .ok()
            .flatten();
        if msgs.send(Msg::Cover { track, path: cover }).is_err() {
            return;
        }
    }
}

/// File path, modification time and size.
type Source = (PathBuf, SystemTime, u64);

struct Cache {
    dir: PathBuf,
    limit: u64,
    /// Size of the files in the cache. Outside deletion can make it too high; `make_room`
    /// then recounts.
    total: u64,
    /// So a repeated request does not read the tags. `None` = the file has no usable cover.
    known: HashMap<Source, Option<u64>>,
}

impl Cache {
    fn open(dir: PathBuf, limit: u64) -> Self {
        // Half-finished writes.
        for (path, ..) in entries(&dir) {
            if path.extension().is_some_and(|e| e == "tmp") {
                let _ = fs::remove_file(path);
            }
        }
        let mut cache = Self {
            dir,
            limit,
            total: 0,
            known: HashMap::new(),
        };
        cache.total = entries(&cache.dir).map(|(_, _, len)| len).sum();
        cache.make_room(0);
        cache
    }

    /// The cache path of the track's cover; created if missing. The image in the tags
    /// takes precedence over the one in the folder. The folder is checked every time: an
    /// image may be added or removed later.
    fn cover(&mut self, track: &Path) -> Option<PathBuf> {
        self.from(track, read_picture).or_else(|| {
            folder_images(track)
                .into_iter()
                .find_map(|image| self.from(&image, |image| fs::read(image).ok().map(Some)))
        })
    }

    /// The cache path of the image obtained from `file` with `read`. The outer `None` of
    /// `read` = the file was not read.
    fn from(
        &mut self,
        path: &Path,
        read: impl FnOnce(&Path) -> Option<Option<Vec<u8>>>,
    ) -> Option<PathBuf> {
        let meta = fs::metadata(path).ok()?;
        let source = (path.to_path_buf(), meta.modified().ok()?, meta.len());
        if let Some(&known) = self.known.get(&source) {
            let file = self.file(known?);
            if touch(&file) {
                return Some(file);
            }
        }

        // A read error is not remembered: the next request tries again.
        let Some(picture) = read(path)? else {
            self.known.insert(source, None);
            return None;
        };
        let mut hasher = DefaultHasher::new();
        (SIZE, QUALITY, VERSION).hash(&mut hasher);
        picture.hash(&mut hasher);
        let hash = hasher.finish();
        let file = self.file(hash);
        if !touch(&file) {
            let Some(jpeg) = thumbnail(&picture) else {
                self.known.insert(source, None);
                return None;
            };
            if let Err(error) = self.store(&file, &jpeg) {
                eprintln!("cover art not written: {error}");
                return None;
            }
        }
        self.known.insert(source, Some(hash));
        Some(file)
    }

    fn file(&self, hash: u64) -> PathBuf {
        self.dir.join(format!("{hash:016x}.jpg"))
    }

    fn store(&mut self, file: &Path, jpeg: &[u8]) -> io::Result<()> {
        let len = jpeg.len() as u64;
        if !self.make_room(len) {
            return Err(io::Error::other("no room in the cache"));
        }
        fs::create_dir_all(&self.dir)?;
        let temp = file.with_extension("tmp");
        let written = fs::write(&temp, jpeg).and_then(|()| fs::rename(&temp, file));
        if let Err(error) = written {
            let _ = fs::remove_file(&temp);
            return Err(error);
        }
        self.total += len;
        Ok(())
    }

    /// Makes room for `len` bytes: **before** writing, the limit is never exceeded.
    fn make_room(&mut self, len: u64) -> bool {
        if self.total + len <= self.limit {
            return true;
        }
        let mut files: Vec<_> = entries(&self.dir).collect();
        files.sort_by_key(|(_, used, _)| *used);
        self.total = files.iter().map(|(_, _, len)| len).sum();
        for (path, _, size) in files {
            if self.total + len <= self.limit {
                break;
            }
            match fs::remove_file(&path) {
                Ok(()) => self.total -= size,
                Err(error) if error.kind() == io::ErrorKind::NotFound => self.total -= size,
                Err(_) => {}
            }
        }
        self.total + len <= self.limit
    }
}

/// The cache's own files: (path, last use, size). Files with other names are left alone.
fn entries(dir: &Path) -> impl Iterator<Item = (PathBuf, SystemTime, u64)> {
    fs::read_dir(dir)
        .into_iter()
        .flatten()
        .filter_map(|entry| {
            let entry = entry.ok()?;
            let path = entry.path();
            let ours = path.file_stem()?.len() == 16
                && path
                    .file_stem()?
                    .to_str()?
                    .bytes()
                    .all(|b| b.is_ascii_hexdigit())
                && matches!(path.extension()?.to_str()?, "jpg" | "tmp");
            let meta = entry.metadata().ok()?;
            (ours && meta.is_file()).then(|| (path, meta.modified().ok(), meta.len()))
        })
        .map(|(path, used, len)| (path, used.unwrap_or(SystemTime::UNIX_EPOCH), len))
}

/// Marks the file as "used now". `false` = the file does not exist.
fn touch(file: &Path) -> bool {
    let Ok(file) = File::options().write(true).open(file) else {
        return false;
    };
    // If the time is not written, only the deletion order is less accurate.
    let _ = file.set_modified(SystemTime::now());
    true
}

/// The name of a folder image (the watcher uses it too).
pub(crate) fn is_folder_image(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| FOLDER_IMAGES.iter().any(|i| name.eq_ignore_ascii_case(i)))
}

/// The images in the track's folder, in order of preference.
fn folder_images(track: &Path) -> Vec<PathBuf> {
    let Some(entries) = track.parent().and_then(|dir| fs::read_dir(dir).ok()) else {
        return Vec::new();
    };
    let mut found: Vec<(usize, PathBuf)> = entries
        .filter_map(|entry| {
            let path = entry.ok()?.path();
            let name = path.file_name()?.to_str()?;
            let rank = FOLDER_IMAGES
                .iter()
                .position(|i| name.eq_ignore_ascii_case(i))?;
            let meta = fs::metadata(&path).ok()?;
            (meta.is_file() && meta.len() <= MAX_IMAGE_BYTES).then_some((rank, path))
        })
        .collect();
    found.sort();
    found.into_iter().map(|(_, path)| path).collect()
}

/// The image in the tags: the front cover first, then any. The outer `None` = the file
/// was not read.
fn read_picture(track: &Path) -> Option<Option<Vec<u8>>> {
    let file = BufReader::new(File::open(track).ok()?);
    let tagged = scan::probe(track, file, ParseOptions::new().read_properties(false))?;
    let pictures = || tagged.tags().iter().flat_map(|tag| tag.pictures());
    let picture = pictures()
        .find(|p| p.pic_type() == PictureType::CoverFront)
        .or_else(|| pictures().next());
    Some(picture.map(|p| p.data().to_vec()))
}

/// Drops borders, crops to a centred square, downscales to `SIZE` (never upscales) and
/// returns JPEG. The format is recognized from the bytes, not the MIME in the tag.
fn thumbnail(picture: &[u8]) -> Option<Vec<u8>> {
    let mut reader = ImageReader::new(Cursor::new(picture))
        .with_guessed_format()
        .ok()?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_SOURCE_SIDE);
    limits.max_image_height = Some(MAX_SOURCE_SIDE);
    limits.max_alloc = Some(MAX_DECODE_BYTES);
    reader.limits(limits);
    let image = trim(reader.decode().ok()?.into_rgb8());

    let side = image.width().min(image.height()).min(SIZE);
    let image = DynamicImage::ImageRgb8(image)
        .resize_to_fill(side, side, FilterType::Triangle)
        .into_rgb8();
    let mut jpeg = Vec::new();
    JpegEncoder::new_with_quality(&mut jpeg, QUALITY)
        .encode_image(&image)
        .ok()?;
    Some(jpeg)
}

/// Cuts borders baked into the image (e.g. the white and black bars on YouTube
/// covers); there may be several layers.
fn trim(mut image: RgbImage) -> RgbImage {
    for _ in 0..4 {
        let (width, height) = image.dimensions();
        let rows = bars(height, width, |line, at| image.get_pixel(at, line).0);
        let columns = bars(width, height, |line, at| image.get_pixel(line, at).0);
        if rows.is_none() && columns.is_none() {
            break;
        }
        let (top, bottom) = rows.unwrap_or_default();
        let (left, right) = columns.unwrap_or_default();
        let (width, height) = (width - left - right, height - top - bottom);
        image = imageops::crop_imm(&image, left, top, width, height).to_image();
    }
    image
}

/// Thickness of the bars on two opposite edges. So that a cover with a plain
/// background is left alone, only these count as a border: bars of one colour, of
/// roughly equal thickness, with a sharp edge; the picture inside must reach from
/// one side to the other on at least one edge (centred text or a logo does not).
fn bars(lines: u32, length: u32, pixel: impl Fn(u32, u32) -> [u8; 3]) -> Option<(u32, u32)> {
    if lines < 16 {
        return None;
    }
    let color = pixel(0, 0);
    let pixel = &pixel;
    let other = move |line| (0..length).filter(move |&at| differs(pixel(line, at), color));
    let solid = |line: &u32| other(*line).count() as u32 <= length / 100;
    let first = (0..lines).take_while(solid).count() as u32;
    let last = (0..lines).rev().take_while(solid).count() as u32;
    if first == 0 || last == 0 || first.abs_diff(last) > (lines / 40).max(2) {
        return None;
    }
    if first + last > lines / 4 * 3 {
        return None;
    }
    // JPEG may smear an edge over a row or two, and in a dark picture a whole row does
    // not differ from the bar: so three rows are checked.
    // Result: `Some(picture reaches edge to edge)` if the edge is sharp.
    let edge = |from: u32, step: i64| {
        let mut found = None;
        for i in 0..3 {
            let line = (i64::from(from) + i * step) as u32;
            let (mut count, mut low, mut high) = (0, length, 0);
            for at in other(line) {
                count += 1;
                low = low.min(at);
                high = high.max(at);
            }
            if count > length * 2 / 5 {
                let wide = high - low > length * 7 / 10;
                found = Some(wide || found == Some(true));
            }
        }
        found
    };
    let (near, far) = (edge(first, 1)?, edge(lines - 1 - last, -1)?);
    (near || far).then_some((first, last))
}

/// A difference larger than JPEG noise.
fn differs(a: [u8; 3], b: [u8; 3]) -> bool {
    a.iter().zip(b).any(|(&a, b)| a.abs_diff(b) > 24)
}

#[cfg(test)]
mod tests;
