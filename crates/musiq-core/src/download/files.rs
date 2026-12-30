//! The downloaded file: tags and cover are written in the staging folder, then it
//! takes its final name in the library.

use std::fs::{self, File};
use std::io;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::time::Duration;

use lofty::config::WriteOptions;
use lofty::picture::{MimeType, Picture, PictureType};
use lofty::prelude::*;
use lofty::tag::Tag;

use crate::api::{DownloadError, DownloadRequest};
use crate::library::scan;

/// Longest file name without the extension, in bytes.
const NAME_LIMIT: usize = 150;
/// Side of the embedded cover.
const COVER_SIDE: u32 = 600;

/// The center square of a picture as JPEG.
pub(crate) fn cover(bytes: &[u8]) -> Option<Vec<u8>> {
    let image = image::load_from_memory(bytes).ok()?;
    let side = image.width().min(image.height());
    let square = image.crop_imm(
        (image.width() - side) / 2,
        (image.height() - side) / 2,
        side,
        side,
    );
    let side = side.min(COVER_SIDE);
    let square = square.thumbnail(side, side).to_rgb8();
    let mut jpeg = Vec::new();
    square
        .write_to(&mut io::Cursor::new(&mut jpeg), image::ImageFormat::Jpeg)
        .ok()?;
    Some(jpeg)
}

/// Checks that the file is whole, tags it and moves it into `request.folder`.
pub(crate) fn finish(staged: &Path, request: &DownloadRequest) -> Result<PathBuf, DownloadError> {
    let duration = File::open(staged)
        .ok()
        .and_then(|file| {
            catch_unwind(AssertUnwindSafe(|| scan::read_tags(staged, file)))
                .ok()
                .flatten()
        })
        .and_then(|track| track.duration);
    if !whole(duration, request.duration) {
        return Err(DownloadError::NoAudio);
    }
    // A file without tags still plays: not a reason to lose the download.
    match catch_unwind(AssertUnwindSafe(|| tag(staged, request))) {
        Ok(Ok(())) => {}
        Ok(Err(error)) => eprintln!("tags not written: {error}"),
        Err(_) => eprintln!("tags not written"),
    }
    place(staged, request).map_err(|error| {
        eprintln!("the download could not be saved: {error}");
        DownloadError::Disk
    })
}

/// `false` for a truncated or unreadable file.
fn whole(found: Option<Duration>, expected: Option<Duration>) -> bool {
    found.is_some_and(|found| expected.is_none_or(|expected| found >= expected * 9 / 10))
}

fn tag(path: &Path, request: &DownloadRequest) -> Result<(), Box<dyn std::error::Error>> {
    let kind = lofty::read_from_path(path)?.primary_tag_type();
    let mut tag = Tag::new(kind);
    for (value, set) in [
        (&request.title, Tag::set_title as fn(&mut Tag, String)),
        (&request.artist, Tag::set_artist),
        (&request.album, Tag::set_album),
    ] {
        if !value.trim().is_empty() {
            set(&mut tag, value.trim().to_owned());
        }
    }
    if let Some(cover) = &request.cover {
        let picture = Picture::unchecked(cover.to_vec())
            .pic_type(PictureType::CoverFront)
            .mime_type(MimeType::Jpeg)
            .build();
        tag.push_picture(picture);
    }
    tag.save_to_path(path, WriteOptions::default())?;
    Ok(())
}

/// Copies next to the target under a name the scanner ignores, then renames: a half
/// written file is never seen, also across drives.
fn place(staged: &Path, request: &DownloadRequest) -> io::Result<PathBuf> {
    let extension = staged.extension().and_then(|e| e.to_str()).unwrap_or("m4a");
    fs::create_dir_all(&request.folder)?;
    let target = free(&request.folder, &name(request), extension);
    let mut copy = target.clone().into_os_string();
    copy.push(".musiq-tmp");
    let result = fs::copy(staged, &copy).and_then(|_| fs::rename(&copy, &target));
    if result.is_err() {
        let _ = fs::remove_file(&copy);
    }
    result.map(|()| target)
}

/// "Artist - Title" made safe for every file system.
fn name(request: &DownloadRequest) -> String {
    let joined = match (request.artist.trim(), request.title.trim()) {
        ("", title) => title.to_owned(),
        (artist, title) => format!("{artist} - {title}"),
    };
    let mut name: String = joined
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            c if c.is_control() => ' ',
            c => c,
        })
        .collect();
    let mut end = name.len().min(NAME_LIMIT);
    while !name.is_char_boundary(end) {
        end -= 1;
    }
    name.truncate(end);
    // A leading dot hides the file; Windows drops trailing dots and spaces.
    let name = name.trim_matches([' ', '.']);
    let stem = name.split('.').next().unwrap_or_default().trim_end();
    let reserved = ["con", "prn", "aux", "nul"]
        .iter()
        .any(|r| stem.eq_ignore_ascii_case(r))
        || (stem.len() == 4
            && stem.get(..3).is_some_and(|port| {
                port.eq_ignore_ascii_case("com") || port.eq_ignore_ascii_case("lpt")
            })
            && stem.ends_with(|c: char| c.is_ascii_digit()));
    match name {
        "" => "track".to_owned(),
        name if reserved => format!("_{name}"),
        name => name.to_owned(),
    }
}

/// The first name not taken: nothing is overwritten.
fn free(folder: &Path, name: &str, extension: &str) -> PathBuf {
    let mut path = folder.join(format!("{name}.{extension}"));
    let mut number = 2;
    while path.exists() {
        path = folder.join(format!("{name} ({number}).{extension}"));
        number += 1;
    }
    path
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;

    fn request(artist: &str, title: &str, folder: PathBuf) -> DownloadRequest {
        DownloadRequest {
            url: "https://example.com".into(),
            title: title.into(),
            artist: artist.into(),
            album: "Album".into(),
            duration: Some(Duration::from_secs(3)),
            cover: None,
            folder,
        }
    }

    #[test]
    fn file_names_are_safe() {
        for (artist, title, expected) in [
            ("AC/DC", "T?N*T", "AC_DC - T_N_T"),
            ("", "...hidden. ", "hidden"),
            ("", "CON", "_CON"),
            ("", "com1.live", "_com1.live"),
            ("", " .. ", "track"),
            ("Aurora", "Ə song", "Aurora - Ə song"),
            // Four bytes, the third one inside a letter.
            ("", "Dağ", "Dağ"),
            ("", "Мы", "Мы"),
        ] {
            assert_eq!(name(&request(artist, title, PathBuf::new())), expected);
        }
        let long = name(&request("", &"ə".repeat(200), PathBuf::new()));
        assert_eq!(long.len(), NAME_LIMIT);
    }

    #[test]
    fn a_truncated_file_is_refused() {
        let seconds = Duration::from_secs;
        assert!(whole(Some(seconds(100)), Some(seconds(101))));
        assert!(whole(Some(seconds(1)), None));
        assert!(!whole(Some(seconds(10)), Some(seconds(200))));
        assert!(!whole(None, None));
    }

    #[test]
    fn the_file_is_tagged_moved_and_never_overwrites() {
        let dir = std::env::temp_dir().join(format!("musiq-finish-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sine.m4a");
        let mut picture = Vec::new();
        image::RgbImage::new(64, 32)
            .write_to(&mut io::Cursor::new(&mut picture), image::ImageFormat::Png)
            .unwrap();
        let mut request = request("Aurora", "Midnight", dir.join("library"));
        request.cover = cover(&picture).map(Arc::from);

        let staged = dir.join("audio.m4a");
        fs::copy(&fixture, &staged).unwrap();
        let first = finish(&staged, &request).unwrap();
        let second = finish(&staged, &request).unwrap();
        assert_eq!(first.file_name().unwrap(), "Aurora - Midnight.m4a");
        assert_eq!(second.file_name().unwrap(), "Aurora - Midnight (2).m4a");

        let tagged = lofty::read_from_path(&first).unwrap();
        let tag = tagged.primary_tag().unwrap();
        assert_eq!(tag.title().as_deref(), Some("Midnight"));
        assert_eq!(tag.artist().as_deref(), Some("Aurora"));
        assert_eq!(tag.album().as_deref(), Some("Album"));
        assert_eq!(tag.pictures().len(), 1);
        assert_eq!(fs::read_dir(dir.join("library")).unwrap().count(), 2);
        fs::remove_dir_all(dir).unwrap();
    }
}
