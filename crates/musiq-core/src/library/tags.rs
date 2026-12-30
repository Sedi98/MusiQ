//! Writing tags to files. The user's file is not modified in place: the tag is written
//! to a copy next to it, the copy is read back and verified, and only then takes the
//! original's name. Each format is written with its own tag type: the generic `Tag`
//! would lose the fields it does not know.

use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufReader, Seek};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender};
use std::thread;
use std::time::Duration;

use lofty::aac::AacFile;
use lofty::config::{ParseOptions, WriteOptions};
use lofty::file::FileType;
use lofty::flac::FlacFile;
use lofty::id3::v2::{Id3v2Tag, Id3v2Version};
use lofty::iff::aiff::AiffFile;
use lofty::iff::wav::WavFile;
use lofty::mp4::Mp4File;
use lofty::mpeg::MpegFile;
use lofty::ogg::tag::VorbisComments;
use lofty::ogg::{OpusFile, VorbisFile};
use lofty::prelude::*;
use lofty::probe::Probe;
use lofty::tag::{MergeTag, SplitTag, Tag, TagType};

use crate::api::{TagEdit, TagFailure};
use crate::controller::Msg;
use crate::library::scan::{self, ScannedTrack};

/// Suffix of the copy: the scanner and watcher do not treat it as audio.
const SUFFIX: &str = ".musiq-tmp";

#[derive(Debug)]
pub(crate) struct TagTask {
    pub(crate) paths: Vec<PathBuf>,
    pub(crate) edit: TagEdit,
}

/// Replies to each task with one `Msg::Tags`; returns when the channel closes. An
/// error on one file does not stop the rest.
pub(crate) fn run(tasks: Receiver<TagTask>, msgs: Sender<Msg>) {
    while let Ok(TagTask { paths, edit }) = tasks.recv() {
        let total = paths.len();
        let mut written = Vec::new();
        let mut failed = None;
        for path in paths {
            match write(&path, &edit) {
                Ok(track) => written.push(track),
                Err(error) => {
                    failed.get_or_insert(failure(&error));
                }
            }
        }
        let report = Msg::Tags {
            written,
            total,
            failed,
        };
        if msgs.send(report).is_err() {
            return;
        }
    }
}

fn failure(error: &io::Error) -> TagFailure {
    if in_use(error) {
        return TagFailure::Busy;
    }
    match error.kind() {
        io::ErrorKind::PermissionDenied | io::ErrorKind::ReadOnlyFilesystem => TagFailure::Denied,
        io::ErrorKind::NotFound => TagFailure::Missing,
        io::ErrorKind::StorageFull => TagFailure::DiskFull,
        _ => TagFailure::Unsupported,
    }
}

/// Returns the file's new tags on success; on error the file is unchanged.
pub(crate) fn write(path: &Path, edit: &TagEdit) -> io::Result<ScannedTrack> {
    // A symbolic link must not be replaced by a regular file.
    let target = if fs::symlink_metadata(path)?.is_symlink() {
        fs::canonicalize(path)?
    } else {
        path.to_path_buf()
    };
    if fs::metadata(&target)?.permissions().readonly() {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    let before = read(&target, path)?;

    let mut name = OsString::from(target.file_name().unwrap_or_default());
    name.push(SUFFIX);
    let copy = target.with_file_name(name);

    let result = (|| {
        fs::copy(&target, &copy)?;
        // If a library panics on a corrupt file, the thread must not die.
        catch_unwind(AssertUnwindSafe(|| rewrite(&copy, path, edit)))
            .map_err(|_| io::Error::other("the tag was not written"))??;
        let after = read(&copy, path)?;
        if !applied(edit, &before, &after) {
            return Err(io::Error::other("the written tag failed verification"));
        }
        replace(&copy, &target)?;
        Ok(after)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&copy);
    }
    result
}

/// The tags as the scanner sees them; `path` is the path in the result.
fn read(file: &Path, path: &Path) -> io::Result<ScannedTrack> {
    let opened = File::open(file)?;
    let mut track = catch_unwind(AssertUnwindSafe(|| scan::read_tags(file, opened)))
        .ok()
        .flatten()
        .ok_or_else(|| io::Error::other("the file cannot be read as audio"))?;
    track.path = path.to_path_buf();
    Ok(track)
}

/// Windows: another process has opened the file without sharing it
/// (`ERROR_SHARING_VIOLATION`, `ERROR_LOCK_VIOLATION`).
fn in_use(error: &io::Error) -> bool {
    cfg!(windows) && matches!(error.raw_os_error(), Some(32 | 33))
}

/// On Windows an antivirus or indexer may hold the file briefly.
fn replace(from: &Path, to: &Path) -> io::Result<()> {
    let mut tries = 0;
    loop {
        match fs::rename(from, to) {
            Err(error)
                if tries < 5
                    && (in_use(&error) || error.kind() == io::ErrorKind::PermissionDenied) =>
            {
                tries += 1;
                thread::sleep(Duration::from_millis(100));
            }
            // Rename says "access denied"; opening for writing reveals the reason.
            Err(error) => {
                return Err(match OpenOptions::new().write(true).open(to) {
                    Err(cause) if in_use(&cause) => cause,
                    _ => error,
                });
            }
            Ok(()) => return Ok(()),
        }
    }
}

/// Changes the tag of `copy`; the format comes from `original`'s extension and the content.
fn rewrite(copy: &Path, original: &Path, edit: &TagEdit) -> io::Result<()> {
    let mut file = OpenOptions::new().read(true).write(true).open(copy)?;

    let mut probe = Probe::new(BufReader::new(&file));
    if let Some(kind) = FileType::from_path(original) {
        probe = probe.set_file_type(kind);
    }
    let probe = probe.guess_file_type()?;
    let kind = probe.file_type();
    let tagged = probe.read().map_err(io::Error::other)?;
    // The scanner reads the primary tag, or else the first one. When the primary tag is
    // created, the other one's data is carried over to it.
    let fallback = match tagged.primary_tag() {
        Some(_) => None,
        None => tagged.first_tag().cloned(),
    };
    file.rewind()?;

    let options = ParseOptions::new();
    macro_rules! id3v2 {
        ($format:ty) => {{
            let mut audio = <$format>::read_from(&mut file, options).map_err(io::Error::other)?;
            let old: Option<Id3v2Tag> = audio.remove_id3v2();
            // Older readers (Explorer) read 2.4 only partially: the version is kept.
            let v23 = old
                .as_ref()
                .is_none_or(|tag| tag.original_version() == Id3v2Version::V3);
            audio.set_id3v2(merged(old, fallback, TagType::Id3v2, edit));
            file.rewind()?;
            audio
                .save_to(&mut file, WriteOptions::new().use_id3v23(v23))
                .map_err(io::Error::other)?;
        }};
    }
    macro_rules! vorbis {
        ($format:ty) => {{
            let mut audio = <$format>::read_from(&mut file, options).map_err(io::Error::other)?;
            let mut comments = audio.vorbis_comments().clone();
            apply_vorbis(&mut comments, edit);
            audio.set_vorbis_comments(comments);
            file.rewind()?;
            audio
                .save_to(&mut file, WriteOptions::new())
                .map_err(io::Error::other)?;
        }};
    }
    match kind {
        Some(FileType::Mpeg) => id3v2!(MpegFile),
        Some(FileType::Aac) => id3v2!(AacFile),
        Some(FileType::Wav) => id3v2!(WavFile),
        Some(FileType::Aiff) => id3v2!(AiffFile),
        Some(FileType::Vorbis) => vorbis!(VorbisFile),
        Some(FileType::Opus) => vorbis!(OpusFile),
        Some(FileType::Flac) => {
            let mut audio = FlacFile::read_from(&mut file, options).map_err(io::Error::other)?;
            let comments = match audio.remove_vorbis_comments() {
                Some(mut comments) => {
                    apply_vorbis(&mut comments, edit);
                    comments
                }
                None => merged(None, fallback, TagType::VorbisComments, edit),
            };
            audio.set_vorbis_comments(comments);
            file.rewind()?;
            audio
                .save_to(&mut file, WriteOptions::new())
                .map_err(io::Error::other)?;
        }
        Some(FileType::Mp4) => {
            let mut audio = Mp4File::read_from(&mut file, options).map_err(io::Error::other)?;
            let old = audio.remove_ilst();
            audio.set_ilst(merged(old, fallback, TagType::Mp4Ilst, edit));
            file.rewind()?;
            audio
                .save_to(&mut file, WriteOptions::new())
                .map_err(io::Error::other)?;
        }
        _ => return Err(io::Error::other("tags cannot be written to this format")),
    }
    file.sync_all()
}

/// Applies the changes while keeping the unknown fields of the old tag.
fn merged<T>(old: Option<T>, fallback: Option<Tag>, kind: TagType, edit: &TagEdit) -> T
where
    T: SplitTag + From<Tag>,
    T::Remainder: MergeTag<Merged = T>,
{
    match old {
        Some(old) => {
            let (rest, mut tag) = old.split_tag();
            apply(&mut tag, edit);
            rest.merge_tag(tag)
        }
        None => {
            let mut tag = fallback.unwrap_or_else(|| Tag::new(kind));
            tag.re_map(kind);
            apply(&mut tag, edit);
            T::from(tag)
        }
    }
}

/// Vorbis comments are changed directly: lofty's round trip through `Tag` drops a
/// picture whose size it cannot read (not PNG or JPEG).
fn apply_vorbis(comments: &mut VorbisComments, edit: &TagEdit) {
    let mut set = |keys: &[&str], value: Option<String>| {
        let Some(value) = value else {
            return;
        };
        for key in keys {
            let _ = comments.remove(key);
        }
        if !value.is_empty() {
            comments.push(keys[0].to_owned(), value);
        }
    };
    let text = |value: &Option<String>| value.as_deref().map(|v| v.trim().to_owned());
    let number = |value: Option<u32>| {
        value.map(|v| match v {
            0 => String::new(),
            v => v.to_string(),
        })
    };
    set(&["TITLE"], text(&edit.title));
    set(&["ARTIST"], text(&edit.artist));
    set(&["ALBUMARTIST", "ALBUM ARTIST"], text(&edit.album_artist));
    set(&["ALBUM"], text(&edit.album));
    set(&["GENRE"], text(&edit.genre));
    set(&["TRACKNUMBER"], number(edit.number));
    set(&["DISCNUMBER"], number(edit.disc));
    set(&["DATE", "YEAR"], number(edit.year));
}

fn apply(tag: &mut Tag, edit: &TagEdit) {
    let texts = [
        (ItemKey::TrackTitle, &edit.title),
        (ItemKey::TrackArtist, &edit.artist),
        (ItemKey::AlbumArtist, &edit.album_artist),
        (ItemKey::AlbumTitle, &edit.album),
        (ItemKey::Genre, &edit.genre),
    ];
    for (key, value) in texts {
        if let Some(value) = value {
            tag.remove_key(key);
            let value = value.trim();
            if !value.is_empty() {
                tag.insert_text(key, value.to_owned());
            }
        }
    }
    for (key, value) in [
        (ItemKey::TrackNumber, edit.number),
        (ItemKey::DiscNumber, edit.disc),
    ] {
        if let Some(value) = value {
            tag.remove_key(key);
            if value > 0 {
                tag.insert_text(key, value.to_string());
            }
        }
    }
    if let Some(year) = edit.year {
        tag.remove_key(ItemKey::RecordingDate);
        tag.remove_key(ItemKey::Year);
        if year > 0 {
            tag.insert_text(ItemKey::RecordingDate, format!("{year:04}"));
        }
    }
}

/// Changed fields must read back as requested, the rest as before.
fn applied(edit: &TagEdit, before: &ScannedTrack, after: &ScannedTrack) -> bool {
    let text = |wanted: &Option<String>, old: &Option<String>, found: &Option<String>| {
        let expected = wanted.as_deref().map(str::trim).or(old.as_deref());
        found.as_deref().unwrap_or_default() == expected.unwrap_or_default()
    };
    let number = |wanted: Option<u32>, old: Option<u32>, found: Option<u32>| {
        found.unwrap_or(0) == wanted.or(old).unwrap_or(0)
    };
    let length = match (before.duration, after.duration) {
        (Some(old), Some(new)) => old.abs_diff(new) < Duration::from_millis(100),
        (old, new) => old == new,
    };
    length
        && text(&edit.title, &before.title, &after.title)
        && text(&edit.artist, &before.artist, &after.artist)
        && text(
            &edit.album_artist,
            &before.album_artist,
            &after.album_artist,
        )
        && text(&edit.album, &before.album, &after.album)
        && text(&edit.genre, &before.genre, &after.genre)
        && number(edit.year, before.year, after.year)
        && number(edit.disc, before.disc, after.disc)
        && number(edit.number, before.number, after.number)
}

#[cfg(test)]
mod tests;
