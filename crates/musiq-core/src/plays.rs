//! Play counts (`plays.bin`). Stored by file path like playlists: not lost when a
//! folder is removed and added again.

use std::collections::HashMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use serde::{Deserialize, Serialize};

use crate::api::TrackId;
use crate::playlists::Known;

/// Maximum number of tracks in "Most played" and "Recently played".
pub(crate) const SHOWN: usize = 100;
/// A long track counts after this long, without waiting for half of it.
const ENOUGH: Duration = Duration::from_secs(4 * 60);

/// How long a track must be heard to count: half of it, at most 4 minutes.
/// 4 minutes if the duration is unknown (zero).
pub(crate) fn threshold(duration: Duration) -> Duration {
    match duration.is_zero() {
        true => ENOUGH,
        false => (duration / 2).min(ENOUGH),
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
struct Stat {
    count: u32,
    last: SystemTime,
}

/// In the file: (`key(path)`, counter). `OsString`: a non-UTF-8 name must not break the write.
pub(crate) type PlaysFile = Vec<(OsString, u32, SystemTime)>;

#[derive(Debug, Default)]
pub(crate) struct Plays {
    /// The key is `key(path)`.
    stats: HashMap<PathBuf, Stat>,
}

impl Plays {
    pub(crate) fn restore(file: PlaysFile) -> Self {
        let stats = file
            .into_iter()
            .map(|(path, count, last)| (path.into(), Stat { count, last }));
        Self {
            stats: stats.collect(),
        }
    }

    pub(crate) fn snapshot(&self) -> PlaysFile {
        self.stats
            .iter()
            .map(|(path, stat)| (path.clone().into(), stat.count, stat.last))
            .collect()
    }

    /// `path` is a path that went through `key`.
    pub(crate) fn add(&mut self, path: &Path, now: SystemTime) {
        let stat = self.stats.entry(path.into()).or_insert(Stat {
            count: 0,
            last: now,
        });
        stat.count = stat.count.saturating_add(1);
        stat.last = now;
    }

    /// Tracks in the library: the last played first.
    pub(crate) fn recent(&self, known: &Known) -> Arc<[TrackId]> {
        let mut found: Vec<(SystemTime, TrackId)> = self
            .stats
            .iter()
            .filter_map(|(path, stat)| Some((stat.last, *known.get(path)?)))
            .collect();
        found.sort_unstable_by(|(x, a), (y, b)| y.cmp(x).then(a.cmp(b)));
        found.into_iter().take(SHOWN).map(|(_, id)| id).collect()
    }

    /// Tracks in the library: most played, ties broken by last played.
    pub(crate) fn top(&self, known: &Known) -> Arc<[(TrackId, u32)]> {
        let mut found: Vec<(TrackId, Stat)> = self
            .stats
            .iter()
            .filter_map(|(path, &stat)| Some((*known.get(path)?, stat)))
            .collect();
        found.sort_unstable_by(|(a, x), (b, y)| {
            (y.count, y.last).cmp(&(x.count, x.last)).then(a.cmp(b))
        });
        found
            .into_iter()
            .take(SHOWN)
            .map(|(id, stat)| (id, stat.count))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use std::time::UNIX_EPOCH;

    use super::*;

    fn at(seconds: u64) -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(seconds)
    }

    #[test]
    fn recent_is_ordered_by_the_last_listen() {
        let mut plays = Plays::default();
        let known: Known = (0..150)
            .map(|n| (PathBuf::from(format!("{n}.mp3")), TrackId(n)))
            .collect();
        for _ in 0..5 {
            plays.add(Path::new("1.mp3"), at(10));
        }
        plays.add(Path::new("2.mp3"), at(20));
        // The newest one, not in the library, is not shown.
        plays.add(Path::new("missing.mp3"), at(30));
        assert_eq!(*plays.recent(&known), [TrackId(2), TrackId(1)]);
        plays.add(Path::new("1.mp3"), at(40));
        assert_eq!(*plays.recent(&known), [TrackId(1), TrackId(2)]);
        assert_eq!(
            *Plays::restore(plays.snapshot()).recent(&known),
            [TrackId(1), TrackId(2)]
        );

        for n in 3..150u64 {
            plays.add(Path::new(&format!("{n}.mp3")), at(100 + n));
        }
        let recent = plays.recent(&known);
        assert_eq!(recent.len(), SHOWN);
        assert_eq!((recent[0], recent[SHOWN - 1]), (TrackId(149), TrackId(50)));
    }
}
