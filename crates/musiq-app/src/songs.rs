//! Order and selection of the "All songs" list (docs/pages.md §12).

use std::cmp::Ordering;
use std::sync::Arc;

use musiq_core::api::{Library, Track, TrackId};

use crate::collate;
use crate::state::title;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SortBy {
    #[default]
    Title,
    Artist,
    Album,
    Year,
    Duration,
}

#[derive(Default)]
pub struct Songs {
    pub by: SortBy,
    pub descending: bool,
    pub selected: Option<TrackId>,
    /// Scroll position of the list.
    pub offset: f32,
    /// The library produced a new order: even if the selected row moved, the list
    /// must not jump to it (§11: the scroll position is kept).
    pub keep_scroll: bool,
    /// Displayed order; `None` = must be re-sorted.
    ids: Option<Arc<[TrackId]>>,
}

impl Songs {
    pub fn library_changed(&mut self) {
        // Not shown yet, so there is no position to keep.
        self.keep_scroll |= self.ids.take().is_some();
    }

    /// Sorting by the user: the selected row scrolls into view.
    pub fn sort(&mut self, by: SortBy, descending: bool) {
        (self.by, self.descending) = (by, descending);
        (self.ids, self.keep_scroll) = (None, false);
    }

    /// Computed only on change: we do not sort 10,000 tracks every frame.
    pub fn ids(&mut self, library: &Library) -> Arc<[TrackId]> {
        let (by, descending) = (self.by, self.descending);
        self.ids
            .get_or_insert_with(|| sorted(library.tracks(), by, descending))
            .clone()
    }
}

/// Disc or track number: unnumbered last (§10).
type Number = (bool, u32);

/// Album key: tracks without an album last.
type Album = (bool, Option<Vec<u32>>);

struct Row {
    /// The selected column; `None` = no value, last in both directions.
    primary: Option<Vec<u32>>,
    /// Order within equal values, always ascending.
    rest: (Album, Number, Number, Vec<u32>),
    id: TrackId,
}

fn sorted(tracks: &[Track], by: SortBy, descending: bool) -> Arc<[TrackId]> {
    let text = |value: &Option<String>| value.as_deref().map(collate::key);
    let number = |n: Option<u32>| (n.is_none(), n.unwrap_or(0));
    let mut rows: Vec<Row> = tracks
        .iter()
        .map(|track| {
            let primary = match by {
                SortBy::Title => Some(collate::key(&title(track))),
                SortBy::Artist => text(&track.artist),
                SortBy::Album => text(&track.album),
                SortBy::Year => track.year.map(|year| vec![year]),
                SortBy::Duration => track.duration.map(|d| {
                    let ms = d.as_millis() as u64;
                    vec![(ms >> 32) as u32, ms as u32]
                }),
            };
            // Tracks of one artist or year go album by album.
            let grouped = matches!(by, SortBy::Artist | SortBy::Year);
            let album = match grouped {
                true => text(&track.album),
                false => None,
            };
            let (disc, at) = match by {
                SortBy::Artist | SortBy::Album | SortBy::Year => {
                    (number(track.disc), number(track.number))
                }
                _ => Default::default(),
            };
            let name = track.path.file_name().unwrap_or_default();
            Row {
                primary,
                rest: (
                    (album.is_none() && grouped, album),
                    disc,
                    at,
                    collate::key(&name.to_string_lossy()),
                ),
                id: track.id,
            }
        })
        .collect();
    rows.sort_unstable_by(|a, b| {
        let primary = match (&a.primary, &b.primary) {
            (Some(a), Some(b)) if descending => b.cmp(a),
            (Some(a), Some(b)) => a.cmp(b),
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => Ordering::Equal,
        };
        primary
            .then_with(|| a.rest.cmp(&b.rest))
            .then(a.id.cmp(&b.id))
    });
    rows.into_iter().map(|row| row.id).collect()
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, SystemTime};

    use super::*;

    fn track(id: u32, title: &str, artist: Option<&str>, number: Option<u32>) -> Track {
        Track {
            id: TrackId(id),
            path: format!("m/{id}.mp3").into(),
            title: Some(title.into()),
            artist: artist.map(Into::into),
            album_artist: None,
            album: Some("A".into()),
            genre: None,
            year: None,
            disc: None,
            number,
            duration: Some(Duration::from_secs(u64::from(id))),
            added: SystemTime::UNIX_EPOCH,
        }
    }

    #[test]
    fn a_track_without_an_album_follows_the_artists_albums() {
        let mut single = track(1, "a", Some("Zaur"), None);
        single.album = None;
        let library = Library::new(vec![single, track(2, "b", Some("Zaur"), Some(1))]);
        let mut songs = Songs::default();
        for descending in [false, true] {
            songs.sort(SortBy::Artist, descending);
            assert_eq!(*songs.ids(&library), [TrackId(2), TrackId(1)]);
        }
    }

    #[test]
    fn empty_values_stay_last_in_both_directions() {
        let library = Library::new(vec![
            track(1, "b", None, None),
            track(2, "a", Some("Zaur"), Some(2)),
            track(3, "c", Some("Əli"), Some(1)),
            track(4, "ç", Some("Zaur"), Some(1)),
        ]);
        let mut songs = Songs::default();
        let mut order = |by, descending| {
            songs.sort(by, descending);
            songs
                .ids(&library)
                .iter()
                .map(|id| id.0)
                .collect::<Vec<_>>()
        };
        assert_eq!(order(SortBy::Title, false), [2, 1, 3, 4]);
        assert_eq!(order(SortBy::Artist, false), [3, 4, 2, 1]);
        assert_eq!(order(SortBy::Artist, true), [4, 2, 3, 1]);
        assert_eq!(order(SortBy::Duration, true), [4, 3, 2, 1]);
        assert_eq!(order(SortBy::Album, false), [3, 4, 2, 1]);
        assert_eq!(order(SortBy::Year, false), [3, 4, 2, 1]);
    }

    #[test]
    fn years_go_both_ways_with_albums_kept_together() {
        let dated = |id, year, album: &str, number| {
            let mut track = track(id, "a", None, Some(number));
            (track.year, track.album) = (year, Some(album.into()));
            track
        };
        let library = Library::new(vec![
            dated(1, None, "A", 1),
            dated(2, Some(2001), "B", 2),
            dated(3, Some(1999), "A", 1),
            dated(4, Some(2001), "B", 1),
            dated(5, Some(2001), "A", 1),
        ]);
        let mut songs = Songs::default();
        for (descending, expected) in [(false, [3, 5, 4, 2, 1]), (true, [5, 4, 2, 3, 1])] {
            songs.sort(SortBy::Year, descending);
            let ids: Vec<_> = songs.ids(&library).iter().map(|id| id.0).collect();
            assert_eq!(ids, expected);
        }
    }
}
