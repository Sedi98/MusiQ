//! Views derived from the library: albums, artists and search (docs/pages.md
//! §10, §18). Built once per `Event::Library`, not every frame.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use musiq_core::api::{AlbumKey, ArtistKey, Library, Track, TrackId};

use crate::collate;
use crate::i18n::t;
use crate::state::{artist, title};

/// Number of albums on the Home page (§11).
pub const RECENT: usize = 24;

pub struct Album {
    pub key: AlbumKey,
    pub name: String,
    /// Artist shown on the card.
    pub artist: String,
    /// The artist's index, if present in the Artists list.
    pub artist_at: Option<usize>,
    /// Ordered by disc, track number, file name.
    pub tracks: Arc<[TrackId]>,
    pub duration: Duration,
    /// Date of the most recently added track.
    added: SystemTime,
    words: String,
}

pub struct Artist {
    pub key: ArtistKey,
    pub name: String,
    /// Ordered by album, disc, track; tracks without an album go last.
    pub tracks: Arc<[TrackId]>,
    /// Indices into `Index::albums`, in album order.
    pub albums: Vec<usize>,
    words: String,
}

/// Genre key: lowercased. `None` = "Unknown genre".
pub type GenreKey = Option<String>;

pub struct Genre {
    pub key: GenreKey,
    pub name: String,
    /// Ordered by artist, album, disc, track.
    pub tracks: Arc<[TrackId]>,
    /// Indices into `Index::albums`, in album order.
    pub albums: Vec<usize>,
}

pub struct Index {
    /// By name, then by artist.
    pub albums: Vec<Album>,
    /// By name; "Unknown artist" goes last.
    pub artists: Vec<Artist>,
    /// By name; "Unknown genre" goes last.
    pub genres: Vec<Genre>,
    /// Albums for the Home page: newest first.
    pub recent: Vec<usize>,
    /// Tracks by title, with their searchable text.
    songs: Vec<(TrackId, String)>,
    album_at: HashMap<AlbumKey, usize>,
    artist_at: HashMap<ArtistKey, usize>,
    genre_at: HashMap<GenreKey, usize>,
}

/// Search result: `albums` and `artists` are indices into `Index`.
#[derive(Default)]
pub struct Found {
    pub artists: Vec<usize>,
    pub albums: Vec<usize>,
    pub songs: Arc<[TrackId]>,
}

impl Found {
    pub fn is_empty(&self) -> bool {
        self.artists.is_empty() && self.albums.is_empty() && self.songs.is_empty()
    }
}

/// Common simplified form of the query and the text (§18): "İşıq" → "isiq".
pub fn fold(text: &str) -> String {
    text.chars()
        // `İ`.to_lowercase() yields `i` + a combining dot: the dot is dropped below.
        .flat_map(char::to_lowercase)
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
        .map(|c| match c {
            'ə' => 'e',
            'ı' => 'i',
            'ö' => 'o',
            'ü' => 'u',
            'ğ' => 'g',
            'ş' => 's',
            'ç' => 'c',
            c => c,
        })
        .collect()
}

/// Fields are separated by newlines: a word never matches across two fields.
fn words<'a>(fields: impl IntoIterator<Item = &'a str>) -> String {
    let mut out = String::new();
    for field in fields {
        out.push_str(&fold(field));
        out.push('\n');
    }
    out
}

/// Order within an album: disc, track number (unnumbered last), file name.
type Place = (u32, (bool, u32), Vec<u32>, TrackId);

fn place(track: &Track) -> Place {
    let name = track.path.file_name().unwrap_or_default();
    (
        disc(track),
        (track.number.is_none(), track.number.unwrap_or(0)),
        collate::key(&name.to_string_lossy()),
        track.id,
    )
}

fn genre_key(track: &Track) -> GenreKey {
    track.genre.as_deref().map(str::to_lowercase)
}

/// A track without a disc tag is on the first disc.
pub fn disc(track: &Track) -> u32 {
    track.disc.unwrap_or(1)
}

fn days(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() / 86_400)
}

impl Index {
    pub fn new(library: &Library) -> Self {
        let mut grouped: HashMap<AlbumKey, Vec<&Track>> = HashMap::new();
        let mut by_artist: HashMap<ArtistKey, Vec<&Track>> = HashMap::new();
        let mut by_genre: HashMap<GenreKey, Vec<&Track>> = HashMap::new();
        for track in library.tracks() {
            if let Some(key) = track.album_key() {
                grouped.entry(key).or_default().push(track);
            }
            by_artist.entry(track.artist_key()).or_default().push(track);
            by_genre.entry(genre_key(track)).or_default().push(track);
        }

        let mut albums: Vec<(Vec<u32>, Vec<u32>, Album)> = grouped
            .into_iter()
            .map(|(key, mut tracks)| {
                tracks.sort_by_cached_key(|track| place(track));
                let (name, shown) = match &key {
                    AlbumKey::Tagged {
                        album_artist,
                        album,
                    } => (album.clone(), album_artist.clone()),
                    AlbumKey::Untagged { album, .. } => {
                        let first = artist(tracks[0]);
                        let same = tracks.iter().all(|t| artist(t) == first);
                        (
                            album.clone(),
                            if same { first } else { t("various-artists") }.to_owned(),
                        )
                    }
                };
                let added = tracks.iter().map(|t| t.added).max().unwrap_or(UNIX_EPOCH);
                let album = Album {
                    words: words([name.as_str(), shown.as_str()]),
                    duration: tracks.iter().filter_map(|t| t.duration).sum(),
                    tracks: tracks.iter().map(|t| t.id).collect(),
                    artist: shown,
                    artist_at: None,
                    added,
                    name,
                    key,
                };
                (
                    collate::key(&album.name),
                    collate::key(&album.artist),
                    album,
                )
            })
            .collect();
        // Keeps the order stable for the same name and artist (different folders).
        albums.sort_by(|a, b| (&a.0, &a.1, &a.2.tracks).cmp(&(&b.0, &b.1, &b.2.tracks)));
        let mut albums: Vec<Album> = albums.into_iter().map(|(.., album)| album).collect();
        let album_at: HashMap<AlbumKey, usize> = albums
            .iter()
            .enumerate()
            .map(|(i, album)| (album.key.clone(), i))
            .collect();

        let mut artists: Vec<(bool, Vec<u32>, Artist)> = by_artist
            .into_iter()
            .map(|(key, mut tracks)| {
                let album_of = |t: &Track| t.album_key().and_then(|k| album_at.get(&k).copied());
                tracks.sort_by_cached_key(|t| {
                    let album = album_of(t);
                    (album.is_none(), album, place(t))
                });
                let mut in_albums: Vec<usize> = tracks.iter().filter_map(|t| album_of(t)).collect();
                in_albums.dedup();
                let name = artist(tracks[0]).to_owned();
                let artist = Artist {
                    words: words([name.as_str()]),
                    tracks: tracks.iter().map(|t| t.id).collect(),
                    albums: in_albums,
                    name,
                    key,
                };
                (artist.key.is_none(), collate::key(&artist.name), artist)
            })
            .collect();
        artists.sort_by(|a, b| (a.0, &a.1, &a.2.key).cmp(&(b.0, &b.1, &b.2.key)));
        let artists: Vec<Artist> = artists.into_iter().map(|(.., artist)| artist).collect();
        let artist_at: HashMap<ArtistKey, usize> = artists
            .iter()
            .enumerate()
            .map(|(i, artist)| (artist.key.clone(), i))
            .collect();
        let by_name: HashMap<&str, usize> = artists
            .iter()
            .enumerate()
            .map(|(i, artist)| (artist.name.as_str(), i))
            .collect();
        for album in &mut albums {
            album.artist_at = by_name.get(album.artist.as_str()).copied();
        }

        let mut genres: Vec<(bool, Vec<u32>, Genre)> = by_genre
            .into_iter()
            .map(|(key, mut tracks)| {
                let album_of = |t: &Track| t.album_key().and_then(|k| album_at.get(&k).copied());
                // With differently spelled tags the name always comes from the same track.
                tracks.sort_by_cached_key(|t| {
                    let album = album_of(t);
                    (
                        t.artist.is_none(),
                        collate::key(artist(t)),
                        album.is_none(),
                        album,
                        place(t),
                    )
                });
                let mut in_albums: Vec<usize> = tracks.iter().filter_map(|t| album_of(t)).collect();
                in_albums.sort_unstable();
                in_albums.dedup();
                let name = tracks[0]
                    .genre
                    .as_deref()
                    .unwrap_or_else(|| t("unknown-genre"))
                    .to_owned();
                let genre = Genre {
                    tracks: tracks.iter().map(|t| t.id).collect(),
                    albums: in_albums,
                    name,
                    key,
                };
                (genre.key.is_none(), collate::key(&genre.name), genre)
            })
            .collect();
        genres.sort_by(|a, b| (a.0, &a.1, &a.2.key).cmp(&(b.0, &b.1, &b.2.key)));
        let genres: Vec<Genre> = genres.into_iter().map(|(.., genre)| genre).collect();
        let genre_at = genres
            .iter()
            .enumerate()
            .map(|(i, genre)| (genre.key.clone(), i))
            .collect();

        let mut recent: Vec<usize> = (0..albums.len()).collect();
        recent.sort_by_cached_key(|&i| {
            let album = &albums[i];
            (
                std::cmp::Reverse(days(album.added)),
                collate::key(&album.artist),
                collate::key(&album.name),
                i,
            )
        });
        recent.truncate(RECENT);

        let mut songs: Vec<(Vec<u32>, TrackId, String)> = library
            .tracks()
            .iter()
            .map(|track| {
                let name = title(track);
                let fields = [
                    name.as_ref(),
                    artist(track),
                    track.album.as_deref().unwrap_or(""),
                ];
                (collate::key(&name), track.id, words(fields))
            })
            .collect();
        songs.sort_by(|a, b| (&a.0, a.1).cmp(&(&b.0, b.1)));

        Self {
            albums,
            artists,
            recent,
            songs: songs.into_iter().map(|(_, id, text)| (id, text)).collect(),
            album_at,
            artist_at,
            genres,
            genre_at,
        }
    }

    pub fn album(&self, key: &AlbumKey) -> Option<usize> {
        self.album_at.get(key).copied()
    }

    pub fn artist(&self, key: &ArtistKey) -> Option<usize> {
        self.artist_at.get(key).copied()
    }

    pub fn genre(&self, key: &GenreKey) -> Option<usize> {
        self.genre_at.get(key).copied()
    }

    /// Every word of the query must be a substring of at least one field.
    pub fn search(&self, query: &str) -> Found {
        let query = fold(query);
        let wanted: Vec<&str> = query.split_whitespace().collect();
        if wanted.is_empty() {
            return Found::default();
        }
        let hit = |text: &str| wanted.iter().all(|word| text.contains(word));
        Found {
            artists: (0..self.artists.len())
                .filter(|&i| hit(&self.artists[i].words))
                .collect(),
            albums: (0..self.albums.len())
                .filter(|&i| hit(&self.albums[i].words))
                .collect(),
            songs: self
                .songs
                .iter()
                .filter(|(_, text)| hit(text))
                .map(|(id, _)| *id)
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests;
