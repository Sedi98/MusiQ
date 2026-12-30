//! The library itself: folders, tracks and `TrackId`s (ARCHITECTURE.md §6).
//!
//! Synchronous, lives on the controller thread. Only `scan` touches the file
//! system.

pub(crate) mod covers;
pub(crate) mod details;
pub(crate) mod scan;
pub(crate) mod store;
pub(crate) mod tags;
pub(crate) mod trash;

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::SystemTime;

use crate::api::{Folder, FolderStatus, Library, Track, TrackId};
use scan::{ScanReport, ScanTask, ScannedTrack};
use store::LibraryFile;

/// What the controller has to send after a report.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Change {
    /// A report from a cancelled or old scan.
    None,
    /// Only the state of folders changed.
    Folders,
    /// A track was added and the scan goes on: the library may be sent sparingly.
    Progress,
    /// The scan has finished.
    Finished,
    /// The folder could not be opened; its tracks remain.
    Unreadable(PathBuf),
}

struct Scan {
    id: u64,
    cancel: Arc<AtomicBool>,
    /// Tracks found in this scan: the rest are removed at the end.
    seen: HashSet<TrackId>,
}

struct Entry {
    path: PathBuf,
    status: FolderStatus,
    scan: Option<Scan>,
}

impl Drop for Entry {
    /// The scan of a folder leaving the list is cancelled.
    fn drop(&mut self) {
        if let Some(scan) = &self.scan {
            scan.cancel.store(true, Ordering::Relaxed);
        }
    }
}

#[derive(Default)]
pub(crate) struct Catalog {
    folders: Vec<Entry>,
    /// The key is `key(path)`.
    tracks: HashMap<PathBuf, Track>,
    next_id: u32,
    next_scan: u64,
}

impl Catalog {
    /// A saved library; scans are started separately with `add`.
    pub(crate) fn restore(file: LibraryFile) -> Self {
        let folders = file.folders.into_iter().map(|path| Entry {
            path: path.into(),
            status: FolderStatus::Idle,
            scan: None,
        });
        Self {
            folders: folders.collect(),
            tracks: file.tracks.into_iter().map(|t| (key(&t.path), t)).collect(),
            next_id: file.next_id,
            next_scan: 0,
        }
    }

    pub(crate) fn snapshot(&self) -> LibraryFile {
        LibraryFile {
            folders: self.folders.iter().map(|f| f.path.clone().into()).collect(),
            tracks: self.tracks.values().cloned().collect(),
            next_id: self.next_id,
        }
    }

    pub(crate) fn folder_paths(&self) -> Vec<PathBuf> {
        self.folders.iter().map(|f| f.path.clone()).collect()
    }

    /// Adds a folder or queues it for a rescan. `Ok(None)` = a scan is already waiting
    /// or running. `Err` = the already added folder that contains it.
    pub(crate) fn add(&mut self, path: &Path) -> Result<Option<ScanTask>, PathBuf> {
        let Some(path) = normalize(path) else {
            return Ok(None);
        };
        let new = key(&path);
        let mut existing = None;
        for (index, folder) in self.folders.iter().enumerate() {
            let old = key(&folder.path);
            if old == new {
                existing = Some(index);
            } else if new.starts_with(&old) {
                return Err(folder.path.clone());
            }
        }
        let index = match existing {
            Some(index) if self.folders[index].scan.is_some() => return Ok(None),
            Some(index) => index,
            None => {
                // A parent folder replaces its subfolders; their tracks stay.
                self.folders.retain(|f| !key(&f.path).starts_with(&new));
                self.folders.push(Entry {
                    path,
                    status: FolderStatus::Queued,
                    scan: None,
                });
                self.folders.len() - 1
            }
        };

        self.next_scan += 1;
        let cancel = Arc::new(AtomicBool::new(false));
        let folder = &mut self.folders[index];
        folder.status = FolderStatus::Queued;
        folder.scan = Some(Scan {
            id: self.next_scan,
            cancel: cancel.clone(),
            seen: HashSet::new(),
        });
        Ok(Some(ScanTask {
            scan: self.next_scan,
            path: folder.path.clone(),
            cancel,
        }))
    }

    /// `false` = there is no such folder.
    pub(crate) fn remove(&mut self, path: &Path) -> bool {
        let Some(path) = normalize(path) else {
            return false;
        };
        let removed = key(&path);
        let before = self.folders.len();
        self.folders.retain(|f| key(&f.path) != removed);
        if self.folders.len() == before {
            return false;
        }
        self.tracks.retain(|k, _| !k.starts_with(&removed));
        true
    }

    /// Removes files deleted from disk from the library.
    pub(crate) fn forget(&mut self, paths: &[PathBuf]) {
        for path in paths {
            self.tracks.remove(&key(path));
        }
    }

    pub(crate) fn report(&mut self, scan: u64, report: ScanReport) -> Change {
        let Some(index) = self
            .folders
            .iter()
            .position(|f| f.scan.as_ref().is_some_and(|s| s.id == scan))
        else {
            return Change::None;
        };
        let folder = &mut self.folders[index];
        match report {
            ScanReport::Started => {
                folder.status = FolderStatus::Scanning { found: 0 };
                Change::Folders
            }
            ScanReport::Found(found) => {
                let Some(scan) = &mut folder.scan else {
                    return Change::None;
                };
                let now = SystemTime::now();
                for track in found {
                    let id = upsert(&mut self.tracks, &mut self.next_id, track, now);
                    scan.seen.insert(id);
                }
                folder.status = FolderStatus::Scanning {
                    found: scan.seen.len(),
                };
                Change::Progress
            }
            ScanReport::Done { unread } => {
                let Some(scan) = folder.scan.take() else {
                    return Change::None;
                };
                folder.status = FolderStatus::Idle;
                let root = key(&folder.path);
                let unread: Vec<PathBuf> = unread.iter().map(|p| key(p)).collect();
                // Nothing is known about tracks in the unread part: they stay.
                self.tracks.retain(|k, track| {
                    !k.starts_with(&root)
                        || scan.seen.contains(&track.id)
                        || unread.iter().any(|u| k.starts_with(u))
                });
                Change::Finished
            }
            ScanReport::Unreadable => {
                folder.scan = None;
                folder.status = FolderStatus::Unreadable;
                Change::Unreadable(folder.path.clone())
            }
        }
    }

    /// New data of a track whose tags were written; `id` and `added` stay. If it was
    /// removed from the library meanwhile, it is not added back.
    pub(crate) fn update(&mut self, found: ScannedTrack) {
        if self.tracks.contains_key(&key(&found.path)) {
            upsert(
                &mut self.tracks,
                &mut self.next_id,
                found,
                SystemTime::now(),
            );
        }
    }

    pub(crate) fn folders(&self) -> Arc<[Folder]> {
        self.folders
            .iter()
            .map(|folder| {
                let root = key(&folder.path);
                Folder {
                    path: folder.path.clone(),
                    tracks: self.tracks.keys().filter(|k| k.starts_with(&root)).count(),
                    status: folder.status,
                }
            })
            .collect()
    }

    pub(crate) fn library(&self) -> Library {
        Library::new(self.tracks.values().cloned().collect())
    }
}

/// The same file keeps its `id` and `added`, its tags are updated.
fn upsert(
    tracks: &mut HashMap<PathBuf, Track>,
    next_id: &mut u32,
    found: ScannedTrack,
    now: SystemTime,
) -> TrackId {
    let key = key(&found.path);
    let (id, added) = match tracks.get(&key) {
        Some(old) => (old.id, old.added),
        None => {
            let id = TrackId(*next_id);
            *next_id += 1;
            (id, now)
        }
    };
    tracks.insert(key, found.into_track(id, added));
    id
}

/// An absolute path without a trailing separator. Not `canonicalize`: on Windows it
/// returns `\\?\` and it does not work on a removed disk.
fn normalize(path: &Path) -> Option<PathBuf> {
    Some(std::path::absolute(path).ok()?.components().collect())
}

/// For comparing paths: on Windows case does not matter.
pub(crate) fn key(path: &Path) -> PathBuf {
    if cfg!(windows) {
        path.to_string_lossy().to_lowercase().into()
    } else {
        path.to_path_buf()
    }
}

#[cfg(test)]
mod tests;
