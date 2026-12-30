//! Watching the library folders. Events are collected: once a folder has been quiet
//! for `QUIET`, one `Msg::Changed` goes to the controller, which starts a normal
//! scan.
//!
//! Every scan goes through this thread, so that it starts only once its folder is
//! watched: the scan finds what changed before that, the watch reports the rest.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

use notify::event::ModifyKind;
use notify::{Event, EventKind, RecursiveMode, Watcher};

use crate::controller::Msg;
use crate::library::covers::is_folder_image;
use crate::library::key;
use crate::library::scan::{ScanTask, is_audio};

const QUIET: Duration = Duration::from_millis(2500);

pub(crate) enum WatchTask {
    /// Start watching the task's folder, then hand the task to the scanner. If already
    /// watched, the watch is refreshed (a returning disk).
    Scan(ScanTask),
    Unwatch(PathBuf),
    Event(notify::Result<Event>),
    Shutdown,
}

/// `own` = the sender of this thread's channel: `notify` writes events into it.
pub(crate) fn run(
    tasks: Receiver<WatchTask>,
    own: Sender<WatchTask>,
    msgs: Sender<Msg>,
    scanner: Sender<ScanTask>,
) {
    let handler = move |event| {
        let _ = own.send(WatchTask::Event(event));
    };
    let mut watcher = match notify::recommended_watcher(handler) {
        Ok(watcher) => watcher,
        Err(error) => {
            eprintln!("folders are not watched: {error}");
            // Scans still pass through here.
            while let Ok(task) = tasks.recv() {
                match task {
                    WatchTask::Scan(task) => {
                        let _ = scanner.send(task);
                    }
                    WatchTask::Shutdown => break,
                    _ => {}
                }
            }
            return;
        }
    };
    let mut roots: Vec<PathBuf> = Vec::new();
    // Changed folder → when to scan it.
    let mut pending: HashMap<PathBuf, Instant> = HashMap::new();
    loop {
        let task = match pending.values().min() {
            Some(at) => tasks.recv_timeout(at.saturating_duration_since(Instant::now())),
            None => tasks.recv().map_err(|_| RecvTimeoutError::Disconnected),
        };
        match task {
            Ok(WatchTask::Scan(scan)) => {
                let path = scan.path.clone();
                // A parent folder replaces the watches of its subfolders.
                roots.retain(|old| {
                    let inside = key(old).starts_with(key(&path));
                    if inside {
                        // If the folder is already deleted, so is its watch.
                        let _ = watcher.unwatch(old);
                    }
                    !inside
                });
                if let Err(error) = watcher.watch(&path, RecursiveMode::Recursive) {
                    eprintln!("{} is not watched: {error}", path.display());
                }
                roots.push(path);
                // The channel only closes on shutdown.
                let _ = scanner.send(scan);
            }
            Ok(WatchTask::Unwatch(path)) => {
                let removed = key(&path);
                roots.retain(|old| {
                    let same = key(old) == removed;
                    if same {
                        let _ = watcher.unwatch(old);
                    }
                    !same
                });
                pending.retain(|old, _| key(old) != removed);
            }
            Ok(WatchTask::Event(event)) => {
                let at = Instant::now() + QUIET;
                pending.extend(changed(&roots, event).map(|root| (root.clone(), at)));
            }
            Ok(WatchTask::Shutdown) | Err(RecvTimeoutError::Disconnected) => return,
            Err(RecvTimeoutError::Timeout) => {}
        }
        let now = Instant::now();
        pending.retain(|root, at| {
            let due = *at <= now;
            if due {
                let _ = msgs.send(Msg::Changed(root.clone()));
            }
            !due
        });
    }
}

/// The folders for which an event requires a rescan.
fn changed(roots: &[PathBuf], event: notify::Result<Event>) -> impl Iterator<Item = &PathBuf> {
    // If the buffer overflowed or an error occurred, what changed is unknown.
    let (all, paths) = match event {
        Ok(event) if !event.need_rescan() => {
            let relevant = event.paths.iter().any(|path| relevant(&event.kind, path));
            (false, if relevant { event.paths } else { Vec::new() })
        }
        _ => (true, Vec::new()),
    };
    roots.iter().filter(move |root| {
        // macOS reports the real path in events (`/var` → `/private/var`).
        let real = cfg!(target_os = "macos")
            .then(|| root.canonicalize().ok())
            .flatten();
        let root = key(root);
        all || paths.iter().any(|path| {
            key(path).starts_with(&root) || real.as_ref().is_some_and(|real| path.starts_with(real))
        })
    })
}

fn relevant(kind: &EventKind, path: &Path) -> bool {
    match kind {
        // The scan's own reads produce this on Linux: it would loop forever.
        EventKind::Access(_) => false,
        // It may be a deleted or renamed folder, which can no longer be checked.
        EventKind::Remove(_) | EventKind::Modify(ModifyKind::Name(_)) => true,
        // A new folder may be moved in with its contents.
        EventKind::Create(_) => is_read(path) || path.is_dir(),
        // A change to a cover or lyrics file also triggers a scan: the UI requests them again.
        _ => is_read(path),
    }
}

/// A file the app reads: audio, folder image, `.lrc`.
fn is_read(path: &Path) -> bool {
    let lyrics = path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("lrc"));
    is_audio(path) || is_folder_image(path) || lyrics
}

#[cfg(test)]
mod tests;
