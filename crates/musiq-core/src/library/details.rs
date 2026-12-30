//! Information read on demand from the track's file for the right panel: lyrics,
//! credits and audio format. Not added to `Track`: the `library.bin` format would
//! change and the lyrics of 10,000 tracks would stay in memory.
//!
//! Lyrics are local only: `<name>.lrc` next to the file, otherwise the tag.

use std::fs::{self, File};
use std::io::{BufReader, Read};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender};
use std::time::Duration;

use lofty::config::ParseOptions;
use lofty::prelude::*;
use lofty::tag::Tag;

use crate::api::{Details, Lyrics, TrackId};
use crate::controller::Msg;
use crate::library::scan;
use crate::playlists::decode_text;

/// Maximum size of an `.lrc` file.
const MAX_LRC: u64 = 512 * 1024;

#[derive(Debug)]
pub(crate) struct DetailsTask {
    pub(crate) track: TrackId,
    pub(crate) path: PathBuf,
}

/// Replies to each request with one `Msg::Details`; returns when the channel closes. Only
/// the last request matters, but all are answered.
pub(crate) fn run(tasks: Receiver<DetailsTask>, msgs: Sender<Msg>) {
    while let Ok(DetailsTask { track, path }) = tasks.recv() {
        // If a library panics on a corrupt file, the thread must not die.
        let details = catch_unwind(AssertUnwindSafe(|| read(&path))).unwrap_or_default();
        if msgs.send(Msg::Details { track, details }).is_err() {
            return;
        }
    }
}

/// Unread parts stay empty.
pub(crate) fn read(path: &Path) -> Details {
    let mut details = Details {
        format: path
            .extension()
            .and_then(|e| e.to_str())
            .map(str::to_ascii_uppercase),
        size: fs::metadata(path).ok().map(|meta| meta.len()),
        lyrics: sidecar(path),
        ..Details::default()
    };
    let options = ParseOptions::new().read_cover_art(false);
    let Some(tagged) = File::open(path)
        .ok()
        .and_then(|file| scan::probe(path, BufReader::new(file), options))
    else {
        return details;
    };
    let properties = tagged.properties();
    details.bitrate = properties.audio_bitrate().filter(|&n| n > 0);
    details.sample_rate = properties.sample_rate().filter(|&n| n > 0);
    details.channels = properties.channels().filter(|&n| n > 0);

    let tags = tagged.tags();
    let first = |keys: &[ItemKey]| {
        keys.iter()
            .flat_map(|&key| tags.iter().filter_map(move |tag| text(tag, key)))
            .next()
    };
    details.composer = first(&[ItemKey::Composer]);
    details.lyricist = first(&[ItemKey::Lyricist, ItemKey::Writer]);
    details.producer = first(&[ItemKey::Producer]);
    details.label = first(&[ItemKey::Label, ItemKey::Publisher]);
    if details.lyrics == Lyrics::None
        && let Some(found) = first(&[ItemKey::Lyrics, ItemKey::UnsyncLyrics])
    {
        details.lyrics = parse_lyrics(&found);
    }
    details
}

fn text(tag: &Tag, key: ItemKey) -> Option<String> {
    let value = tag.get_string(key)?.trim();
    (!value.is_empty()).then(|| value.to_owned())
}

fn sidecar(track: &Path) -> Lyrics {
    let mut bytes = Vec::new();
    let read = File::open(track.with_extension("lrc"))
        .and_then(|file| file.take(MAX_LRC).read_to_end(&mut bytes));
    match read {
        Ok(_) => parse_lyrics(&decode_text(&bytes)),
        Err(_) => Lyrics::None,
    }
}

/// LRC (`[01:02.50]words`) or plain text. A line may carry several times,
/// `[offset:±ms]` shifts them all, `<01:02.50>` word timings are dropped.
pub(crate) fn parse_lyrics(source: &str) -> Lyrics {
    let mut timed = Vec::new();
    let mut plain = Vec::new();
    let mut offset = 0i64;
    // In tags a lone `\r` is a line ending too.
    for line in source.split(['\n', '\r']) {
        let mut rest = line.trim_start_matches('\u{feff}').trim();
        let mut times = Vec::new();
        let mut metadata = false;
        while let Some((tag, after)) = rest.strip_prefix('[').and_then(|r| r.split_once(']')) {
            if let Some(time) = timestamp(tag) {
                times.push(time);
            } else if let Some((key, value)) = tag.split_once(':')
                && [
                    "ar", "ti", "al", "au", "by", "offset", "length", "re", "ve", "la",
                ]
                .iter()
                .any(|known| key.trim().eq_ignore_ascii_case(known))
            {
                metadata = true;
                if key.trim().eq_ignore_ascii_case("offset") {
                    offset = value.trim().parse().unwrap_or(0);
                }
            } else {
                // Something like `[Chorus]` is the text itself.
                break;
            }
            rest = after.trim_start();
        }
        let text = without_word_times(rest);
        if !times.is_empty() {
            timed.extend(times.into_iter().map(|time| (time, text.clone())));
        } else if !(metadata && text.is_empty()) {
            plain.push(text);
        }
    }
    if !timed.is_empty() {
        // A positive offset makes the lyrics appear earlier.
        for (time, _) in &mut timed {
            let shifted = (time.as_millis() as i64).saturating_sub(offset);
            *time = Duration::from_millis(shifted.max(0) as u64);
        }
        timed.sort_by_key(|&(time, _)| time);
        return Lyrics::Synced(timed);
    }
    let start = plain.iter().position(|line| !line.is_empty());
    let end = plain.iter().rposition(|line| !line.is_empty());
    match (start, end) {
        (Some(start), Some(end)) => Lyrics::Plain(plain.drain(start..=end).collect()),
        _ => Lyrics::None,
    }
}

/// `mm:ss`, `mm:ss.x`, `mm:ss.xx`, `mm:ss.xxx` (`:` is also accepted instead of `.`).
fn timestamp(tag: &str) -> Option<Duration> {
    let digits = |s: &str| !s.is_empty() && s.len() <= 4 && s.bytes().all(|b| b.is_ascii_digit());
    let (minutes, rest) = tag.split_once(':')?;
    let (seconds, fraction) = rest.split_once(['.', ':']).unwrap_or((rest, ""));
    if !digits(minutes) || !digits(seconds) || !(fraction.is_empty() || digits(fraction)) {
        return None;
    }
    let millis = match fraction.len() {
        0 => 0,
        1 => fraction.parse::<u64>().ok()? * 100,
        2 => fraction.parse::<u64>().ok()? * 10,
        _ => fraction[..3].parse().ok()?,
    };
    let seconds = minutes.parse::<u64>().ok()? * 60 + seconds.parse::<u64>().ok()?;
    Some(Duration::from_millis(seconds * 1000 + millis))
}

fn without_word_times(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while let Some((before, after)) = rest.split_once('<') {
        out.push_str(before);
        match after.split_once('>') {
            Some((tag, after)) if timestamp(tag).is_some() => rest = after,
            _ => {
                out.push('<');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use lofty::config::WriteOptions;
    use lofty::tag::TagType;

    use super::*;

    fn ms(time: u64) -> Duration {
        Duration::from_millis(time)
    }

    fn line(time: u64, text: &str) -> (Duration, String) {
        (ms(time), text.to_owned())
    }

    #[test]
    fn lrc_times_offsets_and_word_stamps() {
        let source = "\u{feff}[ti:Title]\r\n[offset:+500]\r\n[00:12.5][01:00.250]Refrain\r\n\
        [00:02.00]<00:02.10>First <00:02.60>line\r\n[00:20]\r\n";
        assert_eq!(
            parse_lyrics(source),
            Lyrics::Synced(vec![
                line(1500, "First line"),
                line(12000, "Refrain"),
                line(19500, ""),
                line(59750, "Refrain"),
            ])
        );
    }

    #[test]
    fn plain_text_keeps_brackets_and_inner_gaps() {
        assert_eq!(
            parse_lyrics("\n[Refrain]\none < two\n\nthree\n\n"),
            Lyrics::Plain(vec![
                "[Refrain]".into(),
                "one < two".into(),
                String::new(),
                "three".into(),
            ])
        );
        assert_eq!(parse_lyrics("[ar:X]\n\n"), Lyrics::None);
        assert_eq!(parse_lyrics(""), Lyrics::None);
    }

    /// Silent 8 kHz mono WAV.
    fn wav(path: &Path) {
        let data = [0u8; 1600];
        let mut bytes = b"RIFF".to_vec();
        bytes.extend((36 + data.len() as u32).to_le_bytes());
        bytes.extend(b"WAVEfmt ");
        bytes.extend(16u32.to_le_bytes());
        bytes.extend([1u16, 1].map(u16::to_le_bytes).concat());
        bytes.extend([8000u32, 16000].map(u32::to_le_bytes).concat());
        bytes.extend([2u16, 16].map(u16::to_le_bytes).concat());
        bytes.extend(b"data");
        bytes.extend((data.len() as u32).to_le_bytes());
        bytes.extend(data);
        fs::write(path, bytes).unwrap();
    }

    #[test]
    fn tags_give_credits_and_the_sidecar_wins() {
        let dir = std::env::temp_dir().join(format!("musiq-details-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("a.wav");
        wav(&path);
        let mut tag = Tag::new(TagType::Id3v2);
        tag.insert_text(ItemKey::Composer, "Üzeyir".into());
        assert!(tag.insert_text(ItemKey::UnsyncLyrics, "from tag".into()));
        tag.save_to_path(&path, WriteOptions::default()).unwrap();

        let details = read(&path);
        assert_eq!(details.composer.as_deref(), Some("Üzeyir"));
        assert_eq!(details.lyrics, Lyrics::Plain(vec!["from tag".into()]));
        assert_eq!(details.format.as_deref(), Some("WAV"));
        assert_eq!(
            (details.sample_rate, details.channels),
            (Some(8000), Some(1))
        );

        // Windows-1254: `ş` = 0xFE.
        fs::write(dir.join("a.lrc"), b"[00:01.00]\xfe").unwrap();
        assert_eq!(read(&path).lyrics, Lyrics::Synced(vec![line(1000, "ş")]));

        assert_eq!(read(&dir.join("missing.wav")).lyrics, Lyrics::None);
        fs::remove_dir_all(dir).unwrap();
    }
}
