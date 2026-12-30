//! State of the Download page (docs/pages.md §28).

use std::path::PathBuf;
use std::sync::Arc;

use cpui::Bitmap;
use musiq_core::api::{Command, Download, DownloadError, DownloadRequest, Downloader, Preview};

use crate::state::rounded;

/// Corner radius of the preview cover, as a share of its side.
const CORNER: f32 = 10.0 / 180.0;

/// What the link field has led to.
#[derive(Default)]
pub enum Found {
    #[default]
    Nothing,
    Looking,
    Failed(DownloadError),
    Ready(Box<Form>),
}

/// The preview with the fields the user may change before downloading.
pub struct Form {
    pub preview: Preview,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub cover: Option<Bitmap>,
}

pub struct Link {
    /// Text of the link field.
    pub url: String,
    /// The text of the previous pass, to tell a paste from typing.
    typed: String,
    /// The link that was last looked up.
    asked: String,
    /// Number of the last look-up: older replies are dropped.
    request: u64,
    pub found: Found,
    /// `None` until the core reports it.
    pub tool: Option<Downloader>,
    pub downloads: Arc<[Download]>,
    /// The program has worked in this run.
    pub installed: bool,
}

impl Default for Link {
    fn default() -> Self {
        Self {
            url: String::new(),
            typed: String::new(),
            asked: String::new(),
            request: 0,
            found: Found::Nothing,
            tool: None,
            downloads: Arc::default(),
            installed: false,
        }
    }
}

/// Characters of `new` between what it shares with `old` at both ends.
fn inserted(old: &str, new: &str) -> usize {
    let same = |a: &mut dyn Iterator<Item = char>, b: &mut dyn Iterator<Item = char>| {
        a.zip(b).take_while(|(a, b)| a == b).count()
    };
    let start = same(&mut old.chars(), &mut new.chars());
    let end = same(&mut old.chars().rev(), &mut new.chars().rev());
    let (old, new) = (old.chars().count(), new.chars().count());
    new.saturating_sub(start + end.min(old.min(new) - start))
}

fn is_web(url: &str) -> bool {
    ["https://", "http://"]
        .iter()
        .any(|scheme| url.len() > scheme.len() && url.starts_with(scheme))
}

impl Link {
    /// Looks the text of the field up; `None` if it is not a web link.
    pub fn look_up(&mut self) -> Option<Command> {
        let url = self.url.trim().to_owned();
        self.typed.clone_from(&self.url);
        if url.is_empty() {
            return None;
        }
        self.asked.clone_from(&url);
        if !is_web(&url) {
            self.found = Found::Failed(DownloadError::Unsupported);
            return None;
        }
        self.request += 1;
        self.found = Found::Looking;
        Some(Command::ResolveLink {
            request: self.request,
            url,
        })
    }

    /// After the field has been drawn: a pasted link is looked up at once, a typed
    /// one waits for Enter.
    pub fn changed(&mut self) -> Option<Command> {
        if self.url == self.typed {
            return None;
        }
        let pasted = inserted(&self.typed, &self.url) > 1;
        self.typed.clone_from(&self.url);
        let url = self.url.trim();
        if url != self.asked {
            // The preview belongs to another link.
            self.found = Found::Nothing;
            self.request += 1;
        }
        (pasted && is_web(url)).then(|| self.look_up()).flatten()
    }

    pub fn resolved(&mut self, request: u64, result: Result<Preview, DownloadError>) {
        if request != self.request {
            return;
        }
        self.found = match result {
            Ok(preview) => Found::Ready(Box::new(Form {
                title: preview.title.clone(),
                artist: preview.artist.clone().unwrap_or_default(),
                album: preview.album.clone().unwrap_or_default(),
                cover: preview
                    .cover
                    .as_deref()
                    .and_then(|jpeg| Bitmap::from_jpeg(jpeg).ok())
                    .and_then(|bitmap| rounded(&bitmap, CORNER)),
                preview,
            })),
            Err(error) => Found::Failed(error),
        };
    }

    /// Empties the field and drops the preview.
    pub fn clear(&mut self) {
        self.url.clear();
        self.typed.clear();
        self.asked.clear();
        self.request += 1;
        self.found = Found::Nothing;
    }

    /// Starts downloading what is in the preview into `folder`.
    pub fn start(&mut self, folder: PathBuf) -> Option<Command> {
        let Found::Ready(form) = &self.found else {
            return None;
        };
        let request = DownloadRequest {
            url: form.preview.url.clone(),
            title: form.title.clone(),
            artist: form.artist.clone(),
            album: form.album.clone(),
            duration: form.preview.duration,
            cover: form.preview.cover.clone(),
            folder,
        };
        self.clear();
        Some(Command::Download(Arc::new(request)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn preview(title: &str) -> Preview {
        Preview {
            url: "https://youtu.be/a".into(),
            title: title.into(),
            artist: Some("Aurora".into()),
            album: None,
            duration: None,
            site: "youtube.com".into(),
            size: None,
            cover: None,
        }
    }

    #[test]
    fn a_pasted_link_is_looked_up_and_a_typed_one_waits() {
        let mut link = Link::default();
        for text in ["h", "ht", "htt", "http", "https://a"] {
            link.url = text.into();
            // The last step adds several characters at once: a paste.
            assert_eq!(link.changed().is_some(), text == "https://a", "{text}");
        }
        link.url = "https://ab".into();
        assert!(link.changed().is_none());
        assert!(matches!(link.found, Found::Nothing));
        assert!(link.look_up().is_some());
    }

    #[test]
    fn a_link_pasted_over_one_of_the_same_length_is_looked_up() {
        let mut link = Link {
            url: "https://youtu.be/abc".into(),
            ..Link::default()
        };
        assert!(link.changed().is_some());
        link.url = "https://youtu.be/xyz".into();
        assert!(link.changed().is_some());
        // One typed or deleted character waits for Enter.
        for text in ["https://youtu.be/xyzw", "https://youtu.be/xyz"] {
            link.url = text.into();
            assert!(link.changed().is_none(), "{text}");
        }
    }

    #[test]
    fn an_old_reply_is_dropped() {
        let mut link = Link {
            url: "https://youtu.be/a".into(),
            ..Link::default()
        };
        let Some(Command::ResolveLink { request: old, .. }) = link.look_up() else {
            panic!("no look-up");
        };
        link.url = "https://youtu.be/b".into();
        let Some(Command::ResolveLink { request, .. }) = link.look_up() else {
            panic!("no look-up");
        };
        link.resolved(old, Ok(preview("A")));
        assert!(matches!(link.found, Found::Looking));
        link.resolved(request, Ok(preview("B")));
        let Some(Command::Download(wanted)) = link.start("music".into()) else {
            panic!("no download");
        };
        assert_eq!(
            (wanted.title.as_str(), wanted.artist.as_str()),
            ("B", "Aurora")
        );
        assert!(link.url.is_empty() && matches!(link.found, Found::Nothing));
    }

    #[test]
    fn text_that_is_not_a_link_is_refused_without_a_command() {
        let mut link = Link {
            url: "--exec=calc".into(),
            ..Link::default()
        };
        assert!(link.look_up().is_none());
        assert!(matches!(
            link.found,
            Found::Failed(DownloadError::Unsupported)
        ));
    }
}
