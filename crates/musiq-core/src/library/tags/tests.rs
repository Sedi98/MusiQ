use std::fs;

use lofty::picture::{MimeType, Picture, PictureType};
use lofty::tag::TagExt;

use super::*;
use crate::testing::fixture;

fn dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("musiq-tags-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Silent ADTS frames (44.1 kHz mono).
fn adts() -> Vec<u8> {
    [
        0xFF, 0xF1, 0x50, 0x40, 0x01, 0x7F, 0xFC, 0x01, 0x18, 0x20, 0x07,
    ]
    .repeat(200)
}

fn sources(dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = crate::testing::SINES
        .iter()
        .map(|name| {
            let to = dir.join(name);
            fs::copy(fixture(name), &to).unwrap();
            to
        })
        .collect();
    let aac = dir.join("sine.aac");
    fs::write(&aac, adts()).unwrap();
    files.push(aac);
    files
}

fn full() -> TagEdit {
    TagEdit {
        title: Some("Yeni ad şəə".into()),
        artist: Some("İfaçı".into()),
        album_artist: Some("Albom ifaçısı".into()),
        album: Some("Album".into()),
        genre: Some("Synthwave".into()),
        year: Some(2026),
        disc: Some(2),
        number: Some(7),
    }
}

#[test]
fn every_format_is_written_and_read_back() {
    let dir = dir("formats");
    for path in sources(&dir) {
        let name = path.display().to_string();
        let found = write(&path, &full()).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(found.path, path, "{name}");
        let after = read(&path, &path).unwrap();
        assert!(applied(&full(), &after, &after), "{name}: {after:?}");
        assert!(!dir.join(format!("{}{SUFFIX}", name)).exists());

        // Empty text and 0 remove a field, `None` keeps it.
        let clear = TagEdit {
            genre: Some(String::new()),
            year: Some(0),
            number: Some(0),
            ..TagEdit::default()
        };
        write(&path, &clear).unwrap_or_else(|e| panic!("{name}: {e}"));
        let after = read(&path, &path).unwrap();
        assert_eq!(
            (after.genre, after.year, after.number),
            (None, None, None),
            "{name}"
        );
        assert_eq!(after.title.as_deref(), Some("Yeni ad şəə"), "{name}");
        assert_eq!(after.disc, Some(2), "{name}");
    }
    assert!(
        fs::read_dir(&dir)
            .unwrap()
            .all(|e| { !e.unwrap().path().to_string_lossy().ends_with(SUFFIX) })
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cover_lyrics_gain_and_unknown_fields_survive() {
    let dir = dir("keep");
    let art = || {
        // A 1×1 PNG header: Vorbis reads the picture's size.
        Picture::unchecked(
            b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR\0\0\0\x01\0\0\0\x01\x08\x02\0\0\0\x90wS\xde".to_vec(),
        )
        .pic_type(PictureType::CoverFront)
        .mime_type(MimeType::Png)
        .build()
    };
    for path in sources(&dir) {
        let name = path.display().to_string();
        let kind = FileType::from_path(&path).unwrap();
        // In MP4 the only atom for lyrics is `©lyr`.
        let lyrics = match kind {
            FileType::Mp4 => ItemKey::Lyrics,
            _ => ItemKey::UnsyncLyrics,
        };
        let mut tag = Tag::new(kind.primary_tag_type());
        tag.push_picture(art());
        tag.insert_text(lyrics, "sınaq sözləri".into());
        tag.insert_text(ItemKey::ReplayGainTrackGain, "-6.50 dB".into());
        tag.insert_text(ItemKey::Composer, "Bəstəkar".into());
        tag.insert_text(ItemKey::TrackTotal, "12".into());
        tag.save_to_path(&path, WriteOptions::new())
            .unwrap_or_else(|e| panic!("{name}: {e}"));

        let edit = TagEdit {
            title: Some("Başqa".into()),
            number: Some(3),
            ..TagEdit::default()
        };
        write(&path, &edit).unwrap_or_else(|e| panic!("{name}: {e}"));

        let tagged = Probe::open(&path)
            .unwrap()
            .guess_file_type()
            .unwrap()
            .read()
            .unwrap();
        let tag = tagged.primary_tag().unwrap();
        assert_eq!(tag.pictures().len(), 1, "{name}");
        assert_eq!(tag.pictures()[0].data(), art().data(), "{name}");
        for (key, value) in [
            (lyrics, "sınaq sözləri"),
            (ItemKey::ReplayGainTrackGain, "-6.50 dB"),
            (ItemKey::Composer, "Bəstəkar"),
            (ItemKey::TrackTotal, "12"),
        ] {
            assert_eq!(tag.get_string(key), Some(value), "{name}: {key:?}");
        }
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn an_unreadable_picture_and_custom_vorbis_fields_survive() {
    use lofty::ogg::tag::VorbisComments;
    use lofty::ogg::{OggPictureStorage, VorbisFile};
    use lofty::picture::PictureInformation;

    let dir = dir("vorbis");
    let path = dir.join("sine.ogg");
    fs::copy(fixture("sine.ogg"), &path).unwrap();
    let mut comments = VorbisComments::new();
    comments.push("MUSIQ_CUSTOM".into(), "qalır".into());
    let gif = Picture::unchecked(b"GIF89a".to_vec())
        .pic_type(PictureType::CoverFront)
        .mime_type(MimeType::Gif)
        .build();
    comments
        .insert_picture(gif, Some(PictureInformation::default()))
        .unwrap();
    comments.save_to_path(&path, WriteOptions::new()).unwrap();

    write(&path, &full()).unwrap();

    let mut file = File::open(&path).unwrap();
    let audio = VorbisFile::read_from(&mut file, ParseOptions::new()).unwrap();
    let kept = audio.vorbis_comments();
    assert_eq!(kept.get("MUSIQ_CUSTOM"), Some("qalır"));
    assert_eq!(kept.pictures().len(), 1);
    assert_eq!(kept.pictures()[0].0.data(), b"GIF89a");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn id3v2_private_frames_survive() {
    use lofty::id3::v2::{Frame, PrivateFrame};

    let dir = dir("private");
    let path = dir.join("sine.mp3");
    fs::copy(fixture("sine.mp3"), &path).unwrap();
    let mut tag = Id3v2Tag::new();
    tag.insert(Frame::Private(PrivateFrame::new("musiq", vec![1, 2, 3])));
    tag.save_to_path(&path, WriteOptions::new()).unwrap();

    write(&path, &full()).unwrap();

    let mut file = File::open(&path).unwrap();
    let audio = MpegFile::read_from(&mut file, ParseOptions::new()).unwrap();
    let kept = audio
        .id3v2()
        .unwrap()
        .into_iter()
        .any(|f| matches!(f, Frame::Private(_)));
    assert!(kept);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_failed_write_leaves_the_file_alone() {
    let dir = dir("fail");
    let broken = dir.join("broken.mp3");
    fs::write(&broken, b"this is not audio").unwrap();
    assert!(write(&broken, &full()).is_err());
    assert_eq!(fs::read(&broken).unwrap(), b"this is not audio");

    let locked = dir.join("sine.flac");
    fs::copy(fixture("sine.flac"), &locked).unwrap();
    let original = fs::read(&locked).unwrap();
    let mut permissions = fs::metadata(&locked).unwrap().permissions();
    permissions.set_readonly(true);
    fs::set_permissions(&locked, permissions.clone()).unwrap();
    let error = write(&locked, &full()).unwrap_err();
    assert_eq!(failure(&error), TagFailure::Denied);
    assert_eq!(fs::read(&locked).unwrap(), original);
    #[expect(clippy::permissions_set_readonly_false)]
    permissions.set_readonly(false);
    fs::set_permissions(&locked, permissions).unwrap();

    assert_eq!(
        failure(&write(&dir.join("missing.mp3"), &full()).unwrap_err()),
        TagFailure::Missing
    );
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 2);
    fs::remove_dir_all(dir).unwrap();
}

/// It is also written while the decoder holds the file open (the playing track and the
/// one opened for gapless); the old handle keeps reading the old content.
#[test]
fn an_open_file_can_still_be_replaced() {
    use std::io::Read;

    let dir = dir("open");
    let path = dir.join("sine.mp3");
    fs::copy(fixture("sine.mp3"), &path).unwrap();
    let original = fs::read(&path).unwrap();
    let mut playing = File::open(&path).unwrap();

    write(&path, &full()).unwrap();

    let mut heard = Vec::new();
    playing.read_to_end(&mut heard).unwrap();
    assert_eq!(heard, original);
    fs::remove_dir_all(dir).unwrap();
}

/// The tag's own fields (except the title): converting to the generic `Tag` would hide a loss.
fn native(path: &Path) -> Vec<String> {
    use lofty::id3::v2::FrameId;

    let mut file = File::open(path).unwrap();
    let mut fields: Vec<String> = match FileType::from_path(path).unwrap() {
        FileType::Mp4 => {
            let audio = Mp4File::read_from(&mut file, ParseOptions::new()).unwrap();
            audio
                .ilst()
                .into_iter()
                .flat_map(|tag| tag.into_iter())
                .map(|atom| format!("{atom:?}"))
                .filter(|atom| !atom.contains("[169, 110, 97, 109]"))
                .collect()
        }
        _ => {
            let audio = MpegFile::read_from(&mut file, ParseOptions::new()).unwrap();
            let title = FrameId::Valid("TIT2".into());
            audio
                .id3v2()
                .into_iter()
                .flat_map(|tag| tag.into_iter())
                .filter(|frame| *frame.id() != title)
                .map(|frame| format!("{frame:?}"))
                .collect()
        }
    };
    fields.sort();
    fields
}

#[test]
fn a_title_edit_leaves_every_native_field_as_it_was() {
    use lofty::TextEncoding;
    use lofty::id3::v2::{CommentFrame, ExtendedTextFrame, Frame, FrameId, TextInformationFrame};
    use lofty::mp4::{Atom, AtomData, AtomIdent, Ilst};

    let dir = dir("native");
    let title = TagEdit {
        title: Some("New".into()),
        ..TagEdit::default()
    };
    let check = |path: &Path, name: &str| {
        let before = native(path);
        assert!(!before.is_empty(), "{name}");
        write(path, &title).unwrap();
        assert_eq!(native(path), before, "{name}");
    };

    for v23 in [false, true] {
        let path = dir.join("sine.mp3");
        fs::copy(fixture("sine.mp3"), &path).unwrap();
        let mut tag = Id3v2Tag::new();
        let mut text = |id: &'static str, value: &str| {
            tag.insert(Frame::Text(TextInformationFrame::new(
                FrameId::Valid(id.into()),
                TextEncoding::UTF8,
                value.to_owned(),
            )));
        };
        text("TPE1", "Birinci\0İkinci");
        text("TCON", "Rock\0Pop");
        text("TRCK", "3/12");
        text("TDRC", "2020-05-03");
        tag.insert(Frame::Comment(CommentFrame::new(
            TextEncoding::UTF8,
            *b"aze",
            "note",
            "şərh",
        )));
        tag.insert(Frame::UserText(ExtendedTextFrame::new(
            TextEncoding::UTF8,
            "CUSTOM",
            "dəyər",
        )));
        tag.save_to_path(&path, WriteOptions::new().use_id3v23(v23))
            .unwrap();
        check(&path, if v23 { "2.3" } else { "2.4" });
    }

    let path = dir.join("sine.m4a");
    fs::copy(fixture("sine.m4a"), &path).unwrap();
    let mut tag = Ilst::new();
    for (ident, values) in [(*b"\xa9ART", ["A", "B"]), (*b"\xa9gen", ["Rock", "Pop"])] {
        let data = values.map(|v| AtomData::UTF8(v.to_owned()));
        tag.insert(Atom::from_collection(AtomIdent::Fourcc(ident), data.into()).unwrap());
    }
    tag.save_to_path(&path, WriteOptions::new()).unwrap();
    check(&path, "m4a");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn an_older_tag_is_carried_over_to_the_new_one() {
    use lofty::id3::v1::Id3v1Tag;
    use lofty::iff::wav::RiffInfoList;

    let dir = dir("older");
    let title = TagEdit {
        title: Some("New".into()),
        ..TagEdit::default()
    };

    let wav = dir.join("sine.wav");
    fs::copy(fixture("sine.wav"), &wav).unwrap();
    let mut riff = RiffInfoList::default();
    riff.set_artist("Artist".into());
    riff.set_album("Album".into());
    riff.save_to_path(&wav, WriteOptions::new()).unwrap();

    let mp3 = dir.join("sine.mp3");
    fs::copy(fixture("sine.mp3"), &mp3).unwrap();
    TagType::Id3v2
        .remove_from_path(&mp3, WriteOptions::new())
        .unwrap();
    let mut old = Id3v1Tag::default();
    old.set_artist("Artist".into());
    old.set_album("Album".into());
    old.save_to_path(&mp3, WriteOptions::new()).unwrap();

    for path in [wav, mp3] {
        let found = write(&path, &title).unwrap();
        assert_eq!(found.title.as_deref(), Some("New"), "{path:?}");
        assert_eq!(found.artist.as_deref(), Some("Artist"), "{path:?}");
        assert_eq!(found.album.as_deref(), Some("Album"), "{path:?}");
    }
    fs::remove_dir_all(dir).unwrap();
}

#[cfg(windows)]
#[test]
fn a_file_held_by_another_program_is_reported_as_busy() {
    use std::os::windows::fs::OpenOptionsExt;

    let dir = dir("busy");
    let path = dir.join("sine.mp3");
    fs::copy(fixture("sine.mp3"), &path).unwrap();
    let original = fs::read(&path).unwrap();
    // Shared for reading only (`FILE_SHARE_READ`).
    let held = OpenOptions::new()
        .read(true)
        .share_mode(1)
        .open(&path)
        .unwrap();

    let error = write(&path, &full()).unwrap_err();
    assert_eq!(failure(&error), TagFailure::Busy, "{error:?}");
    drop(held);
    assert_eq!(fs::read(&path).unwrap(), original);
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
    fs::remove_dir_all(dir).unwrap();
}
