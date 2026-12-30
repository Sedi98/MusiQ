//! Small covers of list rows (docs/pages.md §10). Requested only for visible
//! rows; JPEGs are decoded on a separate thread so scrolling does not
//! stutter; the number of decoded images is limited.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

use cpui::Bitmap;
use musiq_core::api::{Command, TrackId};

/// Side (pixels): a 32 px area at 200% scale.
const SIDE: u32 = 64;
/// Number of images kept in memory (~4 MB).
const LIMIT: usize = 256;
/// Images that no frame has asked for this long are freed (`end_frame`).
const IDLE_LIFE: Duration = Duration::from_secs(30);
/// Wakes the UI when a decoded image is ready.
pub type Notify = Arc<dyn Fn() + Send + Sync>;

struct Worker {
    paths: Sender<Arc<Path>>,
    images: Receiver<(Arc<Path>, Option<Bitmap>)>,
}

pub struct Thumbs {
    /// Side of the decoded image and the maximum number kept in memory.
    side: u32,
    limit: usize,
    /// Corner radius relative to the side: cpui does not clip images.
    corner: f32,
    answers: HashMap<TrackId, Option<Arc<Path>>>,
    /// Requested since the library last changed.
    asked: HashSet<TrackId>,
    /// Keyed by path: an album's tracks share one file. Second = last use.
    images: HashMap<Arc<Path>, (Option<Bitmap>, u64)>,
    /// Handed to the thread, not returned yet.
    loading: HashSet<Arc<Path>>,
    /// Files that failed to read once.
    failed: HashSet<PathBuf>,
    frame: u64,
    /// Some image was asked for since the last `end_frame`.
    used: bool,
    /// Since when none has been.
    idle_since: Option<Instant>,
    worker: Option<Worker>,
    notify: Option<Notify>,
}

/// Size of list rows.
impl Default for Thumbs {
    fn default() -> Self {
        Self::sized(SIDE, LIMIT, 6.0 / 32.0)
    }
}

impl Thumbs {
    pub fn sized(side: u32, limit: usize, corner: f32) -> Self {
        Self {
            side,
            limit,
            corner,
            answers: HashMap::new(),
            asked: HashSet::new(),
            images: HashMap::new(),
            loading: HashSet::new(),
            failed: HashSet::new(),
            frame: 0,
            used: false,
            idle_since: None,
            worker: None,
            notify: None,
        }
    }

    pub fn set_notify(&mut self, notify: Notify) {
        self.notify = Some(notify);
    }

    /// Accepts the images decoded by the thread.
    pub fn begin_frame(&mut self) {
        self.frame += 1;
        let Some(worker) = &self.worker else { return };
        let done: Vec<_> = worker.images.try_iter().collect();
        for (path, image) in done {
            self.loading.remove(&path);
            // If the cache file was deleted meanwhile, it is requested once more.
            if image.is_none() && self.failed.insert(path.to_path_buf()) {
                let asked = &mut self.asked;
                self.answers.retain(|track, answer| {
                    let gone = answer.as_ref() == Some(&path);
                    if gone {
                        asked.remove(track);
                    }
                    !gone
                });
                continue;
            }
            if self.images.len() >= self.limit {
                let oldest = self.images.iter().min_by_key(|(_, (_, used))| *used);
                if let Some(path) = oldest.map(|(path, _)| path.clone()) {
                    self.images.remove(&path);
                }
            }
            self.images.insert(path, (image, self.frame));
        }
    }

    /// Frees the images once nothing has drawn them for `IDLE_LIFE`; they are
    /// decoded again when next shown. Returns when to call it again.
    pub fn end_frame(&mut self, now: Instant) -> Option<Duration> {
        if std::mem::take(&mut self.used) || self.images.is_empty() {
            self.idle_since = None;
            return None;
        }
        let since = *self.idle_since.get_or_insert(now);
        let left = IDLE_LIFE.saturating_sub(now.saturating_duration_since(since));
        if left.is_zero() {
            self.images = HashMap::new();
            self.idle_since = None;
            return None;
        }
        Some(left)
    }

    /// Tags may have changed. The old reply is shown until the new one arrives.
    pub fn library_changed(&mut self) {
        self.asked.clear();
    }

    pub fn answer(&mut self, track: TrackId, path: Option<Arc<Path>>) {
        self.answers.insert(track, path);
    }

    /// Image of a visible row; requests it if not there yet.
    pub fn get(&mut self, track: TrackId, out: &mut Vec<Command>) -> Option<Bitmap> {
        self.used = true;
        if self.asked.insert(track) {
            out.push(Command::LoadCover(track));
        }
        let path = self.answers.get(&track)?.as_ref()?;
        if let Some((image, used)) = self.images.get_mut(path) {
            *used = self.frame;
            return image.clone();
        }
        if self.loading.insert(path.clone()) {
            let path = path.clone();
            let (side, corner) = (self.side, self.corner);
            let worker = self
                .worker
                .get_or_insert_with(|| spawn(side, corner, self.notify.clone()));
            // Without a thread only the placeholder remains.
            let _ = worker.paths.send(path);
        }
        None
    }
}

/// The newest request is decoded first, so visible rows do not wait during
/// fast scrolling. Dropping `Thumbs` closes the channel and the thread returns.
fn spawn(side: u32, corner: f32, notify: Option<Notify>) -> Worker {
    let (paths, inbox) = channel::<Arc<Path>>();
    let (done, images) = channel();
    let run = move || {
        let mut pending = Vec::new();
        loop {
            if pending.is_empty() {
                match inbox.recv() {
                    Ok(path) => pending.push(path),
                    Err(_) => return,
                }
            }
            pending.extend(inbox.try_iter());
            let Some(path) = pending.pop() else { continue };
            let image = open(&path, side).and_then(|b| crate::state::rounded(&b, corner));
            if done.send((path, image)).is_err() {
                return;
            }
            if let Some(notify) = &notify {
                notify();
            }
        }
    };
    let builder = std::thread::Builder::new().name("musiq-thumbs".into());
    if let Err(error) = builder.spawn(run) {
        eprintln!("could not start the cover thread: {error}");
    }
    Worker { paths, images }
}

fn open(path: &Path, side: u32) -> Option<Bitmap> {
    let bytes = std::fs::read(path).ok()?;
    let image = image::load_from_memory_with_format(&bytes, image::ImageFormat::Jpeg).ok()?;
    // A small image is not upscaled.
    let side = side.min(image.width().max(image.height()));
    let image = image.thumbnail(side, side).to_rgba8();
    Bitmap::from_rgba(image.width(), image.height(), image.into_raw())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn jpeg(path: &Path) {
        image::RgbImage::new(80, 80).save(path).unwrap();
    }

    /// Repeats frames until the thread replies.
    fn wait(thumbs: &mut Thumbs, track: TrackId, out: &mut Vec<Command>) -> Bitmap {
        for _ in 0..1000 {
            thumbs.begin_frame();
            if let Some(image) = thumbs.get(track, out) {
                return image;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        panic!("image not decoded: {track:?}");
    }

    #[test]
    fn decodes_in_the_background_and_stays_bounded() {
        let dir = std::env::temp_dir().join(format!("musiq-thumbs-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut thumbs = Thumbs::default();
        let mut out = Vec::new();
        let ids: Vec<_> = (0..LIMIT as u32 + 10).map(TrackId).collect();
        for &id in &ids {
            let path = dir.join(format!("{}.jpg", id.0));
            jpeg(&path);
            assert!(thumbs.get(id, &mut out).is_none());
            thumbs.answer(id, Some(path.into()));
        }
        assert_eq!(out.len(), ids.len(), "each track is requested once");

        for &id in &ids {
            assert_eq!(wait(&mut thumbs, id, &mut out).size(), (SIDE, SIDE));
        }
        assert_eq!(thumbs.images.len(), LIMIT);
        assert_eq!(out.len(), ids.len());

        thumbs.library_changed();
        wait(&mut thumbs, *ids.last().unwrap(), &mut out);
        assert_eq!(out.len(), ids.len() + 1, "again after the library changes");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn unused_images_are_freed_and_decoded_again() {
        let path = std::env::temp_dir().join(format!("musiq-idle-{}.jpg", std::process::id()));
        jpeg(&path);
        let mut thumbs = Thumbs::default();
        let mut out = Vec::new();
        thumbs.get(TrackId(1), &mut out);
        thumbs.answer(TrackId(1), Some(path.as_path().into()));
        wait(&mut thumbs, TrackId(1), &mut out);
        let start = Instant::now();
        assert_eq!(thumbs.end_frame(start), None, "drawn in this frame");
        assert_eq!(thumbs.end_frame(start), Some(IDLE_LIFE));
        assert_eq!(thumbs.images.len(), 1);
        assert_eq!(thumbs.end_frame(start + IDLE_LIFE), None);
        assert!(thumbs.images.is_empty());
        wait(&mut thumbs, TrackId(1), &mut out);
        assert_eq!(out.len(), 1, "the path is still known");
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn a_missing_file_is_asked_again_only_once() {
        let mut thumbs = Thumbs::default();
        let mut out = Vec::new();
        let path: Arc<Path> = Path::new("missing.jpg").into();
        for _ in 0..4 {
            thumbs.begin_frame();
            thumbs.get(TrackId(1), &mut out);
            thumbs.answer(TrackId(1), Some(path.clone()));
            thumbs.get(TrackId(1), &mut out);
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        assert_eq!(out.len(), 2);
    }
}
