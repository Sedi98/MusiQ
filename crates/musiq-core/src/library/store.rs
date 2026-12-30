//! Storage on disk: two files (library and settings) and the OS folders.
//!
//! File: `MSQ` + format number + postcard. Postcard is not self-describing: when a
//! struct changes, that file's number must be bumped and the reader of the old one
//! kept. `Track` is only in `library.bin` (`LIBRARY_VERSION`).

use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::api::Track;
use crate::queue::QueueState;

const MAGIC: &[u8; 3] = b"MSQ";
/// Format of every file other than the library.
const VERSION: u8 = 1;
/// 2: `genre` and `year` were added to `Track`.
const LIBRARY_VERSION: u8 = 2;
const LIBRARY: &str = "library.bin";
const SETTINGS: &str = "settings.bin";
const SESSION: &str = "session.bin";
const LOUDNESS: &str = "loudness.bin";
const PLAYLISTS: &str = "playlists.bin";
const PLAYS: &str = "plays.bin";

/// The folders the app writes files to.
#[derive(Debug, Clone)]
pub struct Dirs {
    /// Settings (volume).
    pub config: PathBuf,
    /// Library: paths belong to this machine, so it is not roaming.
    pub data: PathBuf,
    /// Files that can be deleted (`covers/`). On Windows the same folder as `data`.
    pub cache: PathBuf,
}

impl Dirs {
    /// The OS standard folders. `None` = the user's directory is unknown.
    pub fn system() -> Option<Self> {
        Some(Self {
            config: dirs::config_dir()?.join("MusiQ"),
            data: dirs::data_local_dir()?.join("MusiQ"),
            cache: dirs::cache_dir()?.join("MusiQ"),
        })
    }

    pub(crate) fn library_file(&self) -> PathBuf {
        self.data.join(LIBRARY)
    }

    pub(crate) fn session_file(&self) -> PathBuf {
        self.data.join(SESSION)
    }

    pub(crate) fn loudness_file(&self) -> PathBuf {
        self.data.join(LOUDNESS)
    }

    pub(crate) fn playlists_file(&self) -> PathBuf {
        self.data.join(PLAYLISTS)
    }

    pub(crate) fn plays_file(&self) -> PathBuf {
        self.data.join(PLAYS)
    }

    pub(crate) fn settings_file(&self) -> PathBuf {
        self.config.join(SETTINGS)
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub(crate) struct LibraryFile {
    /// `OsString`: a non-UTF-8 name must not break the whole write.
    pub(crate) folders: Vec<OsString>,
    pub(crate) tracks: Vec<Track>,
    /// The ID of a deleted track must not be handed out again.
    pub(crate) next_id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct Settings {
    pub(crate) volume: f32,
}

/// What is left at exit: the queue and playback position.
#[derive(Debug, Default, Serialize, Deserialize)]
pub(crate) struct Session {
    pub(crate) queue: QueueState,
    pub(crate) position: Duration,
    pub(crate) stopped: bool,
    /// Path of the current track: if the library was reset, the same ID may be another file.
    pub(crate) path: OsString,
}

/// For `Track::path`: serde's `PathBuf` only writes UTF-8 paths.
pub(crate) mod os_path {
    use std::ffi::OsString;
    use std::path::{Path, PathBuf};

    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub(crate) fn serialize<S: Serializer>(path: &Path, serializer: S) -> Result<S::Ok, S::Error> {
        path.as_os_str().serialize(serializer)
    }

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<PathBuf, D::Error> {
        OsString::deserialize(deserializer).map(Into::into)
    }
}

/// `Ok(None)` = the file does not exist, or its format was not recognized and it was
/// renamed to `.bak`. `Err` = what the file holds is unknown or it was not set aside:
/// it must not be overwritten.
pub(crate) fn load<T: DeserializeOwned>(path: &Path) -> io::Result<Option<T>> {
    load_with(path, |version, body| {
        (version == VERSION).then(|| postcard::from_bytes(body))
    })
}

/// Like `load`, but also reads the old library format.
pub(crate) fn load_library(path: &Path) -> io::Result<Option<LibraryFile>> {
    load_with(path, |version, body| match version {
        LIBRARY_VERSION => Some(postcard::from_bytes(body)),
        1 => Some(postcard::from_bytes::<v1::LibraryFile>(body).map(Into::into)),
        _ => None,
    })
}

/// `None` from `decode` = this format number is not recognized.
fn load_with<T>(
    path: &Path,
    decode: impl FnOnce(u8, &[u8]) -> Option<postcard::Result<T>>,
) -> io::Result<Option<T>> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    let decoded = match bytes.strip_prefix(MAGIC.as_slice()) {
        Some([version, body @ ..]) => decode(*version, body),
        _ => None,
    };
    let reason = match decoded {
        Some(Ok(value)) => return Ok(Some(value)),
        Some(Err(error)) => error.to_string(),
        None => "unknown format".to_owned(),
    };
    eprintln!("could not read {}: {reason}", path.display());
    fs::rename(path, path.with_extension("bak"))?;
    Ok(None)
}

pub(crate) fn save<T: Serialize>(path: &Path, value: &T) -> io::Result<()> {
    write(path, VERSION, value)
}

pub(crate) fn save_library(path: &Path, file: &LibraryFile) -> io::Result<()> {
    write(path, LIBRARY_VERSION, file)
}

/// Writes to a temporary file and renames it: no half-written file is left.
fn write<T: Serialize>(path: &Path, version: u8, value: &T) -> io::Result<()> {
    let mut header = MAGIC.to_vec();
    header.push(version);
    let bytes = postcard::to_extend(value, header).map_err(io::Error::other)?;

    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let temp = path.with_extension("tmp");
    let mut file = File::create(&temp)?;
    file.write_all(&bytes)?;
    file.sync_all()?;
    drop(file);
    fs::rename(&temp, path)
}

/// Format 1 of `library.bin`. The order of the fields must not be changed.
mod v1 {
    use std::ffi::OsString;
    use std::path::PathBuf;
    use std::time::{Duration, SystemTime};

    use serde::Deserialize;

    use super::os_path;
    use crate::api::TrackId;

    #[derive(Deserialize)]
    pub(super) struct LibraryFile {
        folders: Vec<OsString>,
        tracks: Vec<Track>,
        next_id: u32,
    }

    #[derive(Deserialize)]
    struct Track {
        id: TrackId,
        #[serde(with = "os_path")]
        path: PathBuf,
        title: Option<String>,
        artist: Option<String>,
        album_artist: Option<String>,
        album: Option<String>,
        disc: Option<u32>,
        number: Option<u32>,
        duration: Option<Duration>,
        added: SystemTime,
    }

    impl From<LibraryFile> for super::LibraryFile {
        fn from(old: LibraryFile) -> Self {
            let tracks = old.tracks.into_iter().map(|t| crate::api::Track {
                id: t.id,
                path: t.path,
                title: t.title,
                artist: t.artist,
                album_artist: t.album_artist,
                album: t.album,
                genre: None,
                year: None,
                disc: t.disc,
                number: t.number,
                duration: t.duration,
                added: t.added,
            });
            Self {
                folders: old.folders,
                tracks: tracks.collect(),
                next_id: old.next_id,
            }
        }
    }
}
