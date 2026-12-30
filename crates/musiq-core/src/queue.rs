//! The play queue: repeat and shuffle rules (ARCHITECTURE.md §3).

use std::hash::{BuildHasher, RandomState};

use serde::{Deserialize, Serialize};

use crate::api::{Repeat, TrackId};

/// The state of the queue as written to disk.
#[derive(Debug, Default, Serialize, Deserialize)]
pub(crate) struct QueueState {
    tracks: Vec<TrackId>,
    order: Vec<u32>,
    cursor: u32,
    repeat: Repeat,
    shuffle: bool,
}

#[derive(Debug, Clone)]
pub struct Queue {
    /// The order sent by the UI.
    tracks: Vec<TrackId>,
    /// Play order: indices into `tracks`.
    order: Vec<usize>,
    /// Position of the current track in `order`. Always valid if the queue is not empty.
    cursor: usize,
    repeat: Repeat,
    shuffle: bool,
    rng: u64,
    /// Incremented when the order or current position changes.
    rev: u64,
}

impl Default for Queue {
    fn default() -> Self {
        Self::new()
    }
}

impl Queue {
    pub fn new() -> Self {
        Self::with_seed(RandomState::new().hash_one(0u8))
    }

    fn with_seed(seed: u64) -> Self {
        Self {
            tracks: Vec::new(),
            order: Vec::new(),
            cursor: 0,
            repeat: Repeat::Off,
            shuffle: false,
            // xorshift cannot leave the zero state.
            rng: seed.max(1),
            rev: 0,
        }
    }

    pub(crate) fn state(&self) -> QueueState {
        QueueState {
            tracks: self.tracks.clone(),
            order: self.order.iter().map(|&i| i as u32).collect(),
            cursor: self.cursor as u32,
            repeat: self.repeat,
            shuffle: self.shuffle,
        }
    }

    /// Restores the shuffle order as it was. `false` = the state is inconsistent and the
    /// queue is unchanged.
    pub(crate) fn restore(&mut self, state: QueueState) -> bool {
        let len = state.tracks.len();
        let order: Vec<usize> = state.order.iter().map(|&i| i as usize).collect();
        let mut seen = vec![false; len];
        let permutation = order.len() == len
            && order
                .iter()
                .all(|&i| seen.get_mut(i).is_some_and(|s| !std::mem::replace(s, true)));
        let cursor = state.cursor as usize;
        if !permutation || cursor >= len.max(1) {
            return false;
        }
        (self.tracks, self.order, self.cursor) = (state.tracks, order, cursor);
        (self.repeat, self.shuffle) = (state.repeat, state.shuffle);
        self.rev += 1;
        true
    }

    pub fn len(&self) -> usize {
        self.tracks.len()
    }

    pub fn is_empty(&self) -> bool {
        self.tracks.is_empty()
    }

    pub(crate) fn contains(&self, track: TrackId) -> bool {
        self.tracks.contains(&track)
    }

    pub fn current(&self) -> Option<TrackId> {
        self.order.get(self.cursor).map(|&i| self.tracks[i])
    }

    pub fn repeat(&self) -> Repeat {
        self.repeat
    }

    pub fn shuffle(&self) -> bool {
        self.shuffle
    }

    pub(crate) fn rev(&self) -> u64 {
        self.rev
    }

    /// Tracks in play order.
    pub(crate) fn play_order(&self) -> Vec<TrackId> {
        self.order.iter().map(|&i| self.tracks[i]).collect()
    }

    /// Position of the current track in `play_order`.
    pub(crate) fn position(&self) -> usize {
        self.cursor
    }

    /// Right after the current track. Does nothing on an empty queue.
    pub(crate) fn insert_next(&mut self, tracks: &[TrackId]) {
        let Some(&current) = self.order.get(self.cursor) else {
            return;
        };
        // After the current one in `tracks` too: so it stays there when shuffle is switched off.
        let at = current + 1;
        self.tracks.splice(at..at, tracks.iter().copied());
        for index in &mut self.order {
            if *index >= at {
                *index += tracks.len();
            }
        }
        let next = self.cursor + 1;
        self.order.splice(next..next, at..at + tracks.len());
        self.rev += 1;
    }

    /// To the end of the queue. Does nothing on an empty queue.
    pub(crate) fn append(&mut self, tracks: &[TrackId]) {
        if self.order.is_empty() {
            return;
        }
        let from = self.tracks.len();
        self.tracks.extend_from_slice(tracks);
        self.order.extend(from..self.tracks.len());
        self.rev += 1;
    }

    /// Whether the track at `at` really is `track`: the UI's list may lag behind.
    pub(crate) fn holds(&self, at: usize, track: TrackId) -> bool {
        self.order.get(at).is_some_and(|&i| self.tracks[i] == track)
    }

    pub(crate) fn jump(&mut self, at: usize) {
        if at < self.order.len() {
            self.cursor = at;
            self.rev += 1;
        }
    }

    /// The current track is not removed.
    pub(crate) fn remove(&mut self, at: usize) {
        if at >= self.order.len() || at == self.cursor {
            return;
        }
        let index = self.order.remove(at);
        self.tracks.remove(index);
        for other in &mut self.order {
            if *other > index {
                *other -= 1;
            }
        }
        if at < self.cursor {
            self.cursor -= 1;
        }
        self.rev += 1;
    }

    /// Moves an upcoming track one position up or down; it does not cross the current track.
    pub(crate) fn shift(&mut self, at: usize, up: bool) {
        let other = if up { at.wrapping_sub(1) } else { at + 1 };
        let waiting = |i: usize| i > self.cursor && i < self.order.len();
        if !waiting(at) || !waiting(other) {
            return;
        }
        if self.shuffle {
            self.order.swap(at, other);
        } else {
            // Without shuffle `order` is the identity: swap the tracks.
            self.tracks.swap(self.order[at], self.order[other]);
        }
        self.rev += 1;
    }

    /// Everything after the current track.
    pub(crate) fn clear_upcoming(&mut self) {
        while self.order.len() > self.cursor + 1 {
            self.remove(self.order.len() - 1);
        }
    }

    /// Replaces the queue. If `index` is out of range, the last track is taken.
    pub fn play_from(&mut self, tracks: &[TrackId], index: usize) -> Option<TrackId> {
        self.tracks = tracks.to_vec();
        self.rebuild_order(index.min(tracks.len().saturating_sub(1)));
        self.current()
    }

    pub fn set_repeat(&mut self, repeat: Repeat) {
        self.repeat = repeat;
    }

    /// The current track does not change.
    pub fn set_shuffle(&mut self, shuffle: bool) {
        if self.shuffle == shuffle {
            return;
        }
        self.shuffle = shuffle;
        if let Some(&current) = self.order.get(self.cursor) {
            self.rebuild_order(current);
        }
    }

    /// The user's `Next` and file errors. `Repeat::One` does not repeat here.
    /// `None` = the queue ended; the current track stays.
    // Not an Iterator: this is a command that changes the current track.
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<TrackId> {
        if self.cursor + 1 < self.order.len() {
            self.cursor += 1;
        } else if self.repeat == Repeat::All && !self.order.is_empty() {
            self.cursor = 0;
        } else {
            return None;
        }
        self.rev += 1;
        self.current()
    }

    /// The track ended on its own.
    pub fn advance(&mut self) -> Option<TrackId> {
        if self.repeat == Repeat::One {
            self.current()
        } else {
            self.next()
        }
    }

    /// At the start of the queue `All` wraps to the end, otherwise the current track is
    /// returned (played from the start). `None` only if the queue is empty.
    pub fn prev(&mut self) -> Option<TrackId> {
        if self.cursor > 0 {
            self.cursor -= 1;
        } else if self.repeat == Repeat::All {
            self.cursor = self.order.len().saturating_sub(1);
        }
        self.rev += 1;
        self.current()
    }

    /// When the current track is being deleted, before `retain`: the cursor moves to the
    /// next surviving track in play order (`Repeat::All` wraps around) and `true` is
    /// returned. With no next one it moves to the previous survivor: `false`.
    pub(crate) fn leave(&mut self, gone: impl Fn(TrackId) -> bool) -> bool {
        let stays = |&at: &usize| !gone(self.tracks[self.order[at]]);
        let after = self.cursor + 1..self.order.len();
        let wrapped = 0..if self.repeat == Repeat::All {
            self.cursor
        } else {
            0
        };
        let next = after.chain(wrapped).find(stays);
        let to = next.or_else(|| (0..self.cursor).rev().find(stays));
        if let Some(to) = to {
            self.cursor = to;
            self.rev += 1;
        }
        next.is_some()
    }

    /// Drops tracks that left the library. If the current track left, the queue is
    /// cleared and `false` is returned (docs/pages.md §17).
    pub fn retain(&mut self, keep: impl Fn(TrackId) -> bool) -> bool {
        let Some(current) = self.current() else {
            return true;
        };
        if self.tracks.iter().all(|&id| keep(id)) {
            return true;
        }
        self.rev += 1;
        if !keep(current) {
            self.tracks.clear();
            self.order.clear();
            self.cursor = 0;
            return false;
        }

        // Old index → new index.
        let mut kept = Vec::with_capacity(self.tracks.len());
        let new_index: Vec<Option<usize>> = self
            .tracks
            .iter()
            .map(|&id| {
                keep(id).then(|| {
                    kept.push(id);
                    kept.len() - 1
                })
            })
            .collect();

        self.cursor = self.order[..self.cursor]
            .iter()
            .filter(|&&i| new_index[i].is_some())
            .count();
        self.order = self.order.iter().filter_map(|&i| new_index[i]).collect();
        self.tracks = kept;
        true
    }

    /// Builds the play order with the track at index `current` staying current. With
    /// shuffle on it comes first and the rest are shuffled.
    fn rebuild_order(&mut self, current: usize) {
        self.rev += 1;
        self.order = (0..self.tracks.len()).collect();
        if !self.shuffle || self.order.is_empty() {
            self.cursor = current;
            return;
        }
        self.order.swap(0, current);
        for i in (2..self.order.len()).rev() {
            let j = 1 + (self.random() % i as u64) as usize;
            self.order.swap(i, j);
        }
        self.cursor = 0;
    }

    fn random(&mut self) -> u64 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        self.rng
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(range: std::ops::Range<u32>) -> Vec<TrackId> {
        range.map(TrackId).collect()
    }

    fn queue(len: u32, index: usize) -> Queue {
        let mut queue = Queue::with_seed(7);
        queue.play_from(&ids(0..len), index);
        queue
    }

    fn shuffled(len: u32, index: usize) -> Queue {
        let mut queue = Queue::with_seed(7);
        queue.set_shuffle(true);
        queue.play_from(&ids(0..len), index);
        queue
    }

    /// From the current track to the end.
    fn rest(queue: &mut Queue) -> Vec<TrackId> {
        let mut played = vec![queue.current().unwrap()];
        while let Some(id) = queue.next() {
            played.push(id);
        }
        played
    }

    fn sorted(mut tracks: Vec<TrackId>) -> Vec<TrackId> {
        tracks.sort();
        tracks
    }

    #[test]
    fn play_next_stays_next_when_shuffle_is_switched_off() {
        let mut queue = shuffled(8, 3);
        queue.insert_next(&ids(20..22));
        assert_eq!(queue.play_order()[1..3], ids(20..22));
        queue.set_shuffle(false);
        assert_eq!(queue.current(), Some(TrackId(3)));
        assert_eq!(queue.next(), Some(TrackId(20)));
        assert_eq!(queue.next(), Some(TrackId(21)));
        assert_eq!(queue.next(), Some(TrackId(4)));
    }

    #[test]
    fn edits_keep_the_current_track_with_and_without_shuffle() {
        for mut queue in [queue(6, 2), shuffled(6, 2)] {
            let at = queue.position();
            queue.append(&ids(2..3));
            queue.shift(at + 2, true);
            queue.shift(at + 1, true); // does not cross the current track
            let before = queue.play_order();
            queue.remove(at);
            assert_eq!(queue.play_order(), before);
            queue.remove(at + 1);
            assert_eq!(queue.play_order().len(), before.len() - 1);
            assert_eq!(queue.current(), Some(TrackId(2)));
            let mut copy = Queue::new();
            assert!(copy.restore(queue.state()));
            assert_eq!(copy.play_order(), queue.play_order());
            queue.clear_upcoming();
            assert_eq!(queue.next(), None);
        }
    }

    #[test]
    fn empty_queue_does_nothing() {
        let mut queue = Queue::with_seed(1);
        queue.set_repeat(Repeat::All);
        queue.set_shuffle(true);
        assert_eq!(queue.play_from(&[], 3), None);
        assert_eq!(queue.current(), None);
        assert_eq!(queue.next(), None);
        assert_eq!(queue.advance(), None);
        assert_eq!(queue.prev(), None);
        assert!(queue.retain(|_| false));
        assert!(queue.is_empty());
    }

    #[test]
    fn index_out_of_range_takes_last() {
        assert_eq!(queue(3, 99).current(), Some(TrackId(2)));
    }

    #[test]
    fn off_stops_at_end_and_keeps_current() {
        let mut queue = queue(3, 1);
        assert_eq!(queue.advance(), Some(TrackId(2)));
        assert_eq!(queue.advance(), None);
        assert_eq!(queue.next(), None);
        assert_eq!(queue.current(), Some(TrackId(2)));
    }

    #[test]
    fn all_wraps_both_ways() {
        let mut queue = queue(3, 2);
        queue.set_repeat(Repeat::All);
        assert_eq!(queue.advance(), Some(TrackId(0)));
        assert_eq!(queue.prev(), Some(TrackId(2)));
    }

    #[test]
    fn one_repeats_only_on_natural_end() {
        let mut queue = queue(3, 0);
        queue.set_repeat(Repeat::One);
        assert_eq!(queue.advance(), Some(TrackId(0)));
        assert_eq!(queue.next(), Some(TrackId(1)));
        assert_eq!(queue.prev(), Some(TrackId(0)));
        // At the edges it behaves like `Off`.
        assert_eq!(queue.prev(), Some(TrackId(0)));
        queue.play_from(&ids(0..3), 2);
        assert_eq!(queue.next(), None);
    }

    #[test]
    fn prev_at_start_restarts_current() {
        assert_eq!(queue(3, 0).prev(), Some(TrackId(0)));
    }

    #[test]
    fn single_track() {
        let mut queue = queue(1, 0);
        assert_eq!(queue.advance(), None);
        queue.set_repeat(Repeat::All);
        assert_eq!(queue.advance(), Some(TrackId(0)));
        assert_eq!(queue.prev(), Some(TrackId(0)));
        queue.set_shuffle(true);
        assert_eq!(queue.next(), Some(TrackId(0)));
    }

    #[test]
    fn duplicates_advance_by_position() {
        let mut queue = Queue::with_seed(1);
        queue.play_from(&[TrackId(5), TrackId(5), TrackId(6)], 0);
        assert_eq!(queue.next(), Some(TrackId(5)));
        assert_eq!(queue.next(), Some(TrackId(6)));
    }

    #[test]
    fn shuffle_plays_chosen_first_then_every_other_once() {
        let mut queue = shuffled(50, 10);
        let played = rest(&mut queue);
        assert_eq!(played[0], TrackId(10));
        assert_ne!(played, ids(0..50));
        assert_eq!(sorted(played), ids(0..50));
    }

    #[test]
    fn toggling_shuffle_keeps_current() {
        let mut queue = queue(20, 5);
        queue.set_shuffle(true);
        assert_eq!(queue.current(), Some(TrackId(5)));
        assert_eq!(queue.len(), 20);
        for _ in 0..3 {
            queue.next();
        }
        let current = queue.current().unwrap();
        queue.set_shuffle(false);
        assert_eq!(queue.current(), Some(current));
        // The original order continues from the current track.
        assert_eq!(rest(&mut queue), ids(current.0..20));
    }

    #[test]
    fn retain_drops_others_and_keeps_position() {
        let mut queue = queue(6, 3);
        assert!(queue.retain(|id| id.0 % 2 == 1));
        assert_eq!(queue.current(), Some(TrackId(3)));
        assert_eq!(queue.prev(), Some(TrackId(1)));
        assert_eq!(rest(&mut queue), [TrackId(1), TrackId(3), TrackId(5)]);
    }

    #[test]
    fn retain_while_shuffled_keeps_both_orders() {
        let mut queue = shuffled(20, 0);
        for _ in 0..8 {
            queue.next();
        }
        let current = queue.current().unwrap();
        let keep = |id: TrackId| id == current || id.0.is_multiple_of(2);
        let mut before = queue.order.iter().map(|&i| queue.tracks[i]);
        let expected: Vec<_> = before.by_ref().filter(|&id| keep(id)).collect();
        let played = expected.iter().position(|&id| id == current).unwrap();

        assert!(queue.retain(keep));
        assert_eq!(queue.current(), Some(current));
        assert_eq!(rest(&mut queue), expected[played..]);
        let current = queue.current().unwrap();
        queue.set_shuffle(false);
        assert_eq!(queue.current(), Some(current));
        assert!(queue.tracks.is_sorted());
    }

    #[test]
    fn retain_without_current_clears_but_keeps_settings() {
        let mut queue = shuffled(5, 2);
        queue.set_repeat(Repeat::All);
        assert!(!queue.retain(|id| id != TrackId(2)));
        assert!(queue.is_empty());
        assert_eq!(queue.current(), None);
        assert!(queue.shuffle());
        assert_eq!(queue.repeat(), Repeat::All);
    }
}
