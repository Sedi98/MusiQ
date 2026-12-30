//! `yt-dlp` arguments and what it prints.

use std::path::Path;
use std::process::Command;
use std::time::Duration;

use serde_json::Value;

use super::process;
use crate::api::DownloadError;

/// Only formats that MusiQ plays without `ffmpeg`. HLS AAC is excluded: joined
/// without `ffmpeg` it is a broken file. Joined HLS MP3 is fine.
const FORMAT: &str = "ba[ext=m4a][protocol^=http]/ba[ext=mp3]/b[ext=mp3]";
/// Prefix of a progress line.
const PROGRESS: &str = "MUSIQ";

fn base(program: &Path) -> Command {
    let mut command = process::command(program);
    command.args(["--ignore-config", "--no-playlist", "--no-warnings"]);
    command.args([
        "--encoding",
        "utf-8",
        "--socket-timeout",
        "30",
        "-f",
        FORMAT,
    ]);
    command
}

/// Prints one JSON object describing the link.
pub(crate) fn resolve(program: &Path, url: &str) -> Command {
    let mut command = base(program);
    // `--flat-playlist`: a playlist link answers at once instead of reading every entry.
    command.args(["-J", "--flat-playlist", "--", url]);
    command
}

/// Downloads into `dir` as `audio.<ext>`.
pub(crate) fn download(program: &Path, url: &str, dir: &Path) -> Command {
    let mut command = base(program);
    command.args(["--newline", "--progress", "--no-mtime"]);
    command.arg("--progress-template");
    command.arg(format!(
        "download:{PROGRESS} %(progress.downloaded_bytes)s \
         %(progress.total_bytes,progress.total_bytes_estimate)s"
    ));
    command.arg("-P").arg(dir);
    command.args(["-o", "audio.%(ext)s", "--", url]);
    command
}

/// Percent from a progress line.
pub(crate) fn percent(line: &str) -> Option<u8> {
    let mut parts = line.strip_prefix(PROGRESS)?.split_whitespace();
    let done: f64 = parts.next()?.parse().ok()?;
    let total: f64 = parts.next()?.parse().ok()?;
    (total > 0.0).then(|| (done * 100.0 / total).clamp(0.0, 100.0) as u8)
}

/// What a link points to.
#[derive(Debug, PartialEq)]
pub(crate) struct Info {
    pub(crate) title: String,
    pub(crate) artist: Option<String>,
    pub(crate) album: Option<String>,
    pub(crate) duration: Option<Duration>,
    pub(crate) site: String,
    /// Bytes, may be an estimate.
    pub(crate) size: Option<u64>,
    /// JPEG and PNG pictures, the best one first.
    pub(crate) pictures: Vec<String>,
}

pub(crate) fn info(json: &str) -> Result<Info, DownloadError> {
    let value: Value = serde_json::from_str(json).map_err(|_| DownloadError::Other)?;
    let text = |key: &str| {
        let text = value.get(key)?.as_str()?.trim();
        (!text.is_empty()).then(|| text.to_owned())
    };
    if matches!(text("_type").as_deref(), Some("playlist" | "multi_video")) {
        return Err(DownloadError::Playlist);
    }
    if value.get("is_live").and_then(Value::as_bool) == Some(true) {
        return Err(DownloadError::Live);
    }
    let artists = value
        .get("artists")
        .and_then(Value::as_array)
        .map(|list| {
            let names: Vec<_> = list.iter().filter_map(Value::as_str).collect();
            names.join(", ")
        })
        .filter(|names| !names.is_empty());
    // YouTube names artist channels "<name> - Topic".
    let uploader = text("uploader").map(|name| match name.strip_suffix(" - Topic") {
        Some(artist) => artist.to_owned(),
        None => name,
    });
    let mut pictures: Vec<String> = value
        .get("thumbnails")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|thumbnail| thumbnail.get("url")?.as_str())
        .chain(value.get("thumbnail").and_then(Value::as_str))
        .filter(|url| is_picture(url))
        .map(str::to_owned)
        .collect();
    // The list is ordered worst first.
    pictures.reverse();
    Ok(Info {
        title: text("track")
            .or_else(|| text("title"))
            .ok_or(DownloadError::Unsupported)?,
        artist: artists.or_else(|| text("artist")).or(uploader),
        album: text("album"),
        duration: value
            .get("duration")
            .and_then(Value::as_f64)
            .filter(|seconds| *seconds > 0.0)
            .map(Duration::from_secs_f64),
        site: text("webpage_url_domain").unwrap_or_default(),
        size: ["filesize", "filesize_approx"]
            .iter()
            .find_map(|key| value.get(*key)?.as_u64()),
        pictures,
    })
}

fn is_picture(url: &str) -> bool {
    let path = url.split(['?', '#']).next().unwrap_or_default();
    let path = path.to_ascii_lowercase();
    is_web(url) && [".jpg", ".jpeg", ".png"].iter().any(|e| path.ends_with(e))
}

/// Only web links: never a file path or an option.
pub(crate) fn is_web(url: &str) -> bool {
    url.starts_with("https://") || url.starts_with("http://")
}

/// The meaning of an `ERROR:` text.
pub(crate) fn error(stderr: &str) -> DownloadError {
    let text = stderr.to_ascii_lowercase();
    let has = |list: &[&str]| list.iter().any(|part| text.contains(part));
    if has(&["requested format is not available", "drm"]) {
        DownloadError::NoAudio
    } else if has(&["unsupported url", "is not a valid url"]) {
        DownloadError::Unsupported
    } else if has(&[
        "private",
        "video unavailable",
        "sign in",
        "not available",
        "members-only",
        "http error 404",
        "http error 403",
    ]) {
        DownloadError::Unavailable
    } else if has(&[
        "unable to download",
        "getaddrinfo",
        "timed out",
        "connection",
        "resolve host",
        "network",
    ]) {
        DownloadError::Network
    } else if has(&[
        "no space left",
        "permission denied",
        "unable to open for writing",
    ]) {
        DownloadError::Disk
    } else {
        DownloadError::Other
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn video_info_is_read() {
        let json = r#"{"title":" Song ","uploader":"Aurora - Topic","duration":228.5,
            "webpage_url_domain":"youtube.com","filesize":4600000,
            "thumbnails":[{"url":"https://i/a.jpg"},{"url":"https://i/b.webp"},
            {"url":"https://i/c.jpg?x=1"}]}"#;
        let found = info(json).unwrap();
        assert_eq!(found.title, "Song");
        assert_eq!(found.artist.as_deref(), Some("Aurora"));
        assert_eq!(found.album, None);
        assert_eq!(found.duration, Some(Duration::from_millis(228_500)));
        assert_eq!(found.site, "youtube.com");
        assert_eq!(found.size, Some(4_600_000));
        assert_eq!(found.pictures, ["https://i/c.jpg?x=1", "https://i/a.jpg"]);

        let music = r#"{"title":"A - B (Official)","track":"B","artists":["A","C"],
            "album":"D","uploader":"label"}"#;
        let found = info(music).unwrap();
        assert_eq!(
            (found.title.as_str(), found.album.as_deref()),
            ("B", Some("D"))
        );
        assert_eq!(found.artist.as_deref(), Some("A, C"));
    }

    #[test]
    fn playlists_and_live_streams_are_refused() {
        let playlist = r#"{"_type":"playlist","title":"x"}"#;
        assert_eq!(info(playlist), Err(DownloadError::Playlist));
        let live = r#"{"title":"x","is_live":true}"#;
        assert_eq!(info(live), Err(DownloadError::Live));
        assert_eq!(info("null"), Err(DownloadError::Unsupported));
    }

    #[test]
    fn progress_and_errors_are_read() {
        assert_eq!(percent("MUSIQ 50 200"), Some(25));
        assert_eq!(percent("MUSIQ 50 200.0"), Some(25));
        assert_eq!(percent("MUSIQ 50 NA"), None);
        assert_eq!(percent("[download] 50%"), None);
        for (text, meaning) in [
            ("ERROR: Unsupported URL: x", DownloadError::Unsupported),
            (
                "ERROR: Requested format is not available. Use",
                DownloadError::NoAudio,
            ),
            (
                "ERROR: [youtube] x: Private video.",
                DownloadError::Unavailable,
            ),
            (
                "ERROR: Unable to download webpage: getaddrinfo failed",
                DownloadError::Network,
            ),
            ("ERROR: something new", DownloadError::Other),
        ] {
            assert_eq!(error(text), meaning, "{text}");
        }
    }

    #[test]
    fn only_web_links_are_accepted() {
        assert!(is_web("https://youtu.be/x"));
        assert!(!is_web("--exec=calc"));
        assert!(!is_web("file:///etc/passwd"));
    }
}
