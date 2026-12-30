//! State of the tag editor: fields, which ones changed and error text.

use std::sync::Arc;

use musiq_core::api::{Library, TagEdit, TagFailure, Track, TrackId};

use crate::i18n::{message, t, tr};
use crate::state::{count, plural};

/// Order of the fields in the form.
pub const TITLE: usize = 0;
pub const ARTIST: usize = 1;
pub const ALBUM: usize = 2;
pub const ALBUM_ARTIST: usize = 3;
pub const GENRE: usize = 4;
pub const YEAR: usize = 5;
pub const NUMBER: usize = 6;
pub const DISC: usize = 7;

/// Message ids of the field names.
pub const LABELS: [&str; 8] = [
    "tag-title",
    "tag-artist",
    "tag-album",
    "tag-album-artist",
    "tag-genre",
    "tag-year",
    "tag-track-number",
    "tag-disc-number",
];

#[derive(Debug, Default, Clone)]
pub struct Field {
    pub value: String,
    initial: String,
    /// The album's tracks have different values.
    pub mixed: bool,
}

#[derive(Debug)]
pub struct TagForm {
    tracks: Arc<[TrackId]>,
    pub album: bool,
    pub fields: [Field; 8],
    /// The file name for one track, the track count for an album.
    pub subtitle: String,
    pub error: Option<String>,
    /// Waiting for the reply.
    pub saving: bool,
    /// Written: the dialog must close.
    pub done: bool,
    /// `open_dialog` has been called.
    pub opened: bool,
}

impl TagForm {
    /// `None` = none of the tracks is in the library.
    pub fn new(library: &Library, tracks: Arc<[TrackId]>, album: bool) -> Option<Self> {
        let found: Vec<&Track> = tracks.iter().filter_map(|&id| library.track(id)).collect();
        let first = *found.first()?;
        let fields = std::array::from_fn(|at| {
            let value = read(first, at);
            if found.iter().all(|track| read(track, at) == value) {
                Field {
                    initial: value.clone(),
                    value,
                    mixed: false,
                }
            } else {
                Field {
                    mixed: true,
                    ..Field::default()
                }
            }
        });
        let subtitle = if album {
            plural(found.len(), "track")
        } else {
            first
                .path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default()
        };
        Some(Self {
            tracks,
            album,
            fields,
            subtitle,
            error: None,
            saving: false,
            done: false,
            opened: false,
        })
    }

    pub fn tracks(&self) -> Arc<[TrackId]> {
        self.tracks.clone()
    }

    /// Only the changed fields. `Err` = text shown to the user.
    pub fn edit(&self) -> Result<TagEdit, &'static str> {
        let changed = |at: usize| {
            let field = &self.fields[at];
            let value = field.value.trim();
            (value != field.initial).then(|| value.to_owned())
        };
        let number = |at: usize| match changed(at) {
            None => Ok(None),
            Some(value) if value.is_empty() => Ok(Some(0)),
            Some(value) if value.len() <= 4 && value.bytes().all(|b| b.is_ascii_digit()) => {
                Ok(value.parse().ok())
            }
            Some(_) => Err(t("tags-error-number")),
        };
        // The year has four digits: the scanner cannot read `99`.
        let year = number(YEAR)?;
        if year.is_some_and(|year| year != 0) && self.fields[YEAR].value.trim().len() != 4 {
            return Err(t("tags-error-year"));
        }
        Ok(TagEdit {
            title: changed(TITLE),
            artist: changed(ARTIST),
            album: changed(ALBUM),
            album_artist: changed(ALBUM_ARTIST),
            genre: changed(GENRE),
            year,
            number: number(NUMBER)?,
            disc: number(DISC)?,
        })
    }
}

fn read(track: &Track, at: usize) -> String {
    let text = |value: &Option<String>| value.clone().unwrap_or_default();
    let number = |value: Option<u32>| value.map(|v| v.to_string()).unwrap_or_default();
    match at {
        TITLE => text(&track.title),
        ARTIST => text(&track.artist),
        ALBUM => text(&track.album),
        ALBUM_ARTIST => text(&track.album_artist),
        GENRE => text(&track.genre),
        YEAR => number(track.year),
        NUMBER => number(track.number),
        _ => number(track.disc),
    }
}

/// Text about the files that were not written.
pub fn failure_text(written: usize, total: usize, failure: TagFailure) -> String {
    let reason = match failure {
        TagFailure::Denied => t("tags-reason-denied"),
        TagFailure::Missing => t("tags-reason-missing"),
        TagFailure::DiskFull => t("tags-reason-disk-full"),
        TagFailure::Busy => t("tags-reason-busy"),
        TagFailure::Unsupported => t("tags-reason-unsupported"),
    };
    if total == 1 {
        tr!("tags-error-file", reason = reason)
    } else {
        let left = total - written;
        let wrote = message("tags-wrote")
            .arg("count", total)
            .arg("n", count(total))
            .arg("written", count(written))
            .to_string();
        let unchanged = message("tags-unchanged")
            .arg("count", left)
            .arg("n", count(left))
            .arg("reason", reason)
            .to_string();
        format!("{wrote} {unchanged}")
    }
}
