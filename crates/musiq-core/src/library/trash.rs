//! Moving files to the OS trash. There is no permanent deletion: on a disk without a
//! trash the file stays where it is. It can be slow (Windows shell, network disk),
//! so it runs on a separate thread.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender};

use crate::controller::Msg;

/// Replies to each task with one `Msg::Trashed`; returns when the channel closes. An
/// error on one file does not stop the rest.
pub(crate) fn run(tasks: Receiver<Vec<PathBuf>>, msgs: Sender<Msg>) {
    while let Ok(paths) = tasks.recv() {
        let total = paths.len();
        let removed = paths.into_iter().filter(|path| remove(path)).collect();
        if msgs.send(Msg::Trashed { removed, total }).is_err() {
            return;
        }
    }
}

/// `true` = the file is no longer there.
fn remove(path: &Path) -> bool {
    match trash::delete(path) {
        Ok(()) => true,
        Err(error) => {
            eprintln!("not moved to trash: {}: {error}", path.display());
            // Another program deleted it. If the folder is gone too (disk removed), nothing is
            // known about the file.
            matches!(path.try_exists(), Ok(false)) && path.parent().is_some_and(Path::is_dir)
        }
    }
}
