//! Playlists and "Favorites" (`playlists.bin`). Tracks are stored by file path, not
//! by ID: they are not lost when a folder is removed and added again.
//! A path that is not in the library stays in the list, it is just not shown.

use std::collections::HashMap;
use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::api::{FAVORITES, Playlist, TrackId};
use crate::library::key;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct List {
    id: u32,
    name: String,
    /// `OsString`: a non-UTF-8 name must not break the whole write.
    paths: Vec<OsString>,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct Playlists {
    next_id: u32,
    /// The first one is always "Favorites".
    lists: Vec<List>,
}

/// `key(path)` → track.
pub(crate) type Known = HashMap<PathBuf, TrackId>;

impl Default for Playlists {
    fn default() -> Self {
        Self {
            next_id: FAVORITES + 1,
            lists: vec![List {
                id: FAVORITES,
                name: String::new(),
                paths: Vec::new(),
            }],
        }
    }
}

impl Playlists {
    pub(crate) fn view(&self, known: &Known) -> Arc<[Playlist]> {
        self.lists
            .iter()
            .map(|list| {
                let tracks: Arc<[TrackId]> = list
                    .paths
                    .iter()
                    .filter_map(|path| known.get(&key(Path::new(path))).copied())
                    .collect();
                Playlist {
                    id: list.id,
                    name: list.name.clone(),
                    missing: list.paths.len() - tracks.len(),
                    tracks,
                }
            })
            .collect()
    }

    /// All paths in the file, including those not in the library.
    pub(crate) fn paths(&self, id: u32) -> Option<Vec<OsString>> {
        let list = self.lists.iter().find(|list| list.id == id)?;
        Some(list.paths.clone())
    }

    fn list(&mut self, id: u32) -> Option<&mut List> {
        self.lists.iter_mut().find(|list| list.id == id)
    }

    pub(crate) fn create(&mut self, name: &str, paths: Vec<PathBuf>) {
        let id = self.next_id;
        self.next_id += 1;
        self.lists.push(List {
            id,
            name: name.to_owned(),
            paths: paths.into_iter().map(Into::into).collect(),
        });
    }

    pub(crate) fn rename(&mut self, id: u32, name: &str) {
        if id != FAVORITES
            && let Some(list) = self.list(id)
        {
            name.clone_into(&mut list.name);
        }
    }

    pub(crate) fn delete(&mut self, id: u32) {
        if id != FAVORITES {
            self.lists.retain(|list| list.id != id);
        }
    }

    pub(crate) fn add(&mut self, id: u32, paths: Vec<PathBuf>) {
        let Some(list) = self.list(id) else {
            return;
        };
        for path in paths {
            // Each track appears once in "Favorites".
            if id != FAVORITES || !list.paths.iter().any(|old| same(old, &path)) {
                list.paths.push(path.into());
            }
        }
    }

    pub(crate) fn toggle_favorite(&mut self, path: PathBuf) {
        let Some(list) = self.list(FAVORITES) else {
            return;
        };
        let before = list.paths.len();
        list.paths.retain(|old| !same(old, &path));
        if list.paths.len() == before {
            list.paths.push(path.into());
        }
    }

    /// The UI's `at` counts only found tracks; this is the position in the file.
    /// `None` = `track` is no longer there.
    fn locate(&mut self, id: u32, at: usize, track: TrackId, known: &Known) -> Option<usize> {
        let list = self.list(id)?;
        let found = |path: &OsString| known.get(&key(Path::new(path))).copied();
        let (stored, resolved) = list
            .paths
            .iter()
            .enumerate()
            .filter_map(|(i, path)| Some((i, found(path)?)))
            .nth(at)?;
        (resolved == track).then_some(stored)
    }

    pub(crate) fn remove(&mut self, id: u32, at: usize, track: TrackId, known: &Known) {
        if let Some(stored) = self.locate(id, at, track, known)
            && let Some(list) = self.list(id)
        {
            list.paths.remove(stored);
        }
    }

    /// Swaps with the nearest *visible* neighbour.
    pub(crate) fn shift(&mut self, id: u32, at: usize, track: TrackId, up: bool, known: &Known) {
        let Some(stored) = self.locate(id, at, track, known) else {
            return;
        };
        let Some(list) = self.list(id) else {
            return;
        };
        let found = |i: &usize| known.contains_key(&key(Path::new(&list.paths[*i])));
        let other = if up {
            (0..stored).rev().find(found)
        } else {
            (stored + 1..list.paths.len()).find(found)
        };
        if let Some(other) = other {
            list.paths.swap(stored, other);
        }
    }
}

fn same(stored: &OsString, path: &Path) -> bool {
    key(Path::new(stored)) == key(path)
}

/// UTF-8, one absolute path per line. When we append the extension ourselves the
/// dialog has not asked about overwriting, so an existing file is left alone.
pub(crate) fn write_m3u(paths: &[OsString], to: &Path) -> std::io::Result<()> {
    let mut text = String::from("#EXTM3U\n");
    for path in paths {
        text.push_str(&path.to_string_lossy());
        text.push('\n');
    }
    let named = to
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("m3u8") || e.eq_ignore_ascii_case("m3u"));
    if named {
        return std::fs::write(to, text);
    }
    let mut to = to.as_os_str().to_owned();
    to.push(".m3u8");
    std::fs::File::create_new(to)?.write_all(text.as_bytes())
}

/// Follows the BOM if there is one; otherwise UTF-8, and failing that Windows-1254.
pub(crate) fn decode_text(bytes: &[u8]) -> std::borrow::Cow<'_, str> {
    match encoding_rs::Encoding::for_bom(bytes) {
        Some((encoding, _)) => encoding.decode(bytes).0,
        None => match std::str::from_utf8(bytes) {
            Ok(text) => text.into(),
            Err(_) => encoding_rs::WINDOWS_1254.decode(bytes).0,
        },
    }
}

/// The paths of an M3U / M3U8, made absolute relative to the playlist file's folder.
pub(crate) fn parse_m3u(bytes: &[u8], folder: &Path) -> Vec<PathBuf> {
    decode_text(bytes)
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| entry(line, folder))
        .collect()
}

fn entry(line: &str, folder: &Path) -> PathBuf {
    let line = match line.strip_prefix("file://") {
        Some(url) => {
            let path = percent_decoded(url.strip_prefix("localhost").unwrap_or(url));
            // `file:///C:/x` → `C:/x`.
            match path.strip_prefix('/') {
                Some(rest) if cfg!(windows) && rest.get(1..2) == Some(":") => rest.to_owned(),
                _ => path,
            }
        }
        None => line.to_owned(),
    };
    let line = match cfg!(windows) {
        true => line.replace('/', "\\"),
        false => line.replace('\\', "/"),
    };
    let mut path = PathBuf::new();
    for part in folder.join(line).components() {
        match part {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                path.pop();
            }
            other => path.push(other),
        }
    }
    path
}

fn percent_decoded(text: &str) -> String {
    let mut bytes = Vec::with_capacity(text.len());
    let mut rest = text.as_bytes();
    while let Some((&byte, tail)) = rest.split_first() {
        let hex = tail
            .get(..2)
            .filter(|_| byte == b'%')
            .and_then(|hex| std::str::from_utf8(hex).ok())
            .and_then(|hex| u8::from_str_radix(hex, 16).ok());
        match hex {
            Some(value) => {
                bytes.push(value);
                rest = &tail[2..];
            }
            None => {
                bytes.push(byte);
                rest = tail;
            }
        }
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

#[cfg(test)]
mod tests;
