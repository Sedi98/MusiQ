use std::time::{Duration, Instant, SystemTime};

use musiq_core::api::{Library, Track, TrackId};

use super::*;

fn track(id: u32, path: &str) -> Track {
    Track {
        id: TrackId(id),
        path: path.into(),
        title: None,
        artist: None,
        album_artist: None,
        album: None,
        genre: None,
        year: None,
        disc: None,
        number: None,
        duration: Some(Duration::from_secs(60)),
        added: SystemTime::UNIX_EPOCH,
    }
}

fn tagged(id: u32, title: &str, artist: &str, album: &str, path: &str) -> Track {
    Track {
        title: Some(title.into()),
        artist: Some(artist.into()),
        album: Some(album.into()),
        ..track(id, path)
    }
}

fn ids(list: &[TrackId]) -> Vec<u32> {
    list.iter().map(|id| id.0).collect()
}

#[test]
fn genres_ignore_case_and_the_unknown_one_is_last() {
    let genre = |id, genre: Option<&str>, artist: &str, album: &str| Track {
        genre: genre.map(Into::into),
        ..tagged(id, "a", artist, album, &format!("m/{album}/{id}.mp3"))
    };
    let index = Index::new(&Library::new(vec![
        genre(1, Some("rock"), "Zaur", "B"),
        genre(2, None, "Zaur", "B"),
        genre(3, Some("Rock"), "Aygün", "C"),
        genre(4, Some("Jazz"), "Zaur", "A"),
    ]));
    let names: Vec<_> = index.genres.iter().map(|g| g.name.as_str()).collect();
    assert_eq!(names, ["Jazz", "Rock", "Unknown genre"]);
    let rock = &index.genres[index.genre(&Some("rock".into())).unwrap()];
    assert_eq!(ids(&rock.tracks), [3, 1], "by artist");
    assert_eq!(rock.albums.len(), 2);
    assert_eq!(ids(&index.genres[2].tracks), [2]);
}

#[test]
fn the_examples_of_the_specification_are_found() {
    let library = Library::new(vec![
        tagged(1, "Gecə", "Zaur", "Sevgi", "m/1.mp3"),
        tagged(2, "İşıq", "Əli", "Səhər", "m/2.mp3"),
        tagged(3, "İŞIQ", "Əli", "Səhər", "m/3.mp3"),
    ]);
    let index = Index::new(&library);
    let songs = |query| {
        let mut found = ids(&index.search(query).songs);
        found.sort();
        found
    };
    assert_eq!(songs("gece"), [1]);
    assert_eq!(songs("isiq"), [2, 3]);
    assert_eq!(songs("işıq"), [2, 3]);
    assert_eq!(songs("sevgi gece"), [1]);
    assert_eq!(songs("sevgi isiq"), [0u32; 0]);
    assert_eq!(songs("   "), [0u32; 0]);
    // A letter typed in decomposed form (o + U+0308).
    assert_eq!(fold("Go\u{308}y"), "goy");
    assert_eq!(index.search("zaur").artists.len(), 1);
    assert_eq!(index.search("seher eli").albums.len(), 1);
}

#[test]
fn albums_split_by_folder_unless_the_album_artist_is_tagged() {
    let mut a = tagged(1, "a", "Zaur", "X", "m/one/a.mp3");
    let mut b = tagged(2, "b", "Əli", "X", "m/one/b.mp3");
    let c = tagged(3, "c", "Zaur", "X", "m/two/c.mp3");
    let library = Library::new(vec![a.clone(), b.clone(), c.clone(), track(4, "m/4.mp3")]);
    let index = Index::new(&library);
    assert_eq!(index.albums.len(), 2);
    let artists: Vec<_> = index.albums.iter().map(|a| a.artist.as_str()).collect();
    assert_eq!(artists, ["Various artists", "Zaur"]);
    assert_eq!(index.albums[0].artist_at, None);
    assert!(index.albums[1].artist_at.is_some());
    // A track without an album is not among the albums; its artist is last.
    assert_eq!(index.artists.last().unwrap().name, "Unknown artist");

    a.album_artist = Some("VA".into());
    b.album_artist = Some("VA".into());
    let index = Index::new(&Library::new(vec![a, b, c]));
    assert_eq!(index.albums.len(), 2);
}

#[test]
fn tracks_go_by_disc_number_and_file_name() {
    let part = |id, disc, number, name: &str| Track {
        genre: None,
        year: None,
        disc,
        number,
        ..tagged(id, name, "Zaur", "X", &format!("m/{name}.mp3"))
    };
    let library = Library::new(vec![
        part(1, Some(2), Some(1), "d2"),
        part(2, None, None, "z"),
        part(3, None, None, "ç"),
        part(4, Some(1), Some(2), "two"),
        part(5, None, Some(1), "one"),
        tagged(6, "single", "Zaur", "Y", "m/6.mp3"),
        Track {
            artist: Some("Zaur".into()),
            ..track(7, "m/loose.mp3")
        },
    ]);
    let index = Index::new(&library);
    assert_eq!(ids(&index.albums[0].tracks), [5, 4, 3, 2, 1]);
    assert_eq!(index.albums[0].duration, Duration::from_secs(300));
    let zaur = &index.artists[0];
    assert_eq!(ids(&zaur.tracks), [5, 4, 3, 2, 1, 6, 7]);
    assert_eq!(zaur.albums, [0, 1]);
}

#[test]
fn recent_albums_go_by_day_then_artist_and_are_limited() {
    let day = |n: u64| SystemTime::UNIX_EPOCH + Duration::from_secs(n * 86_400 + 5);
    let mut tracks: Vec<_> = (0..30)
        .map(|i| Track {
            added: day(1),
            ..tagged(i, "t", "B", &format!("album {i:02}"), &format!("m/{i}.mp3"))
        })
        .collect();
    tracks.push(Track {
        added: day(2),
        ..tagged(30, "t", "Z", "new", "m/30.mp3")
    });
    let index = Index::new(&Library::new(tracks));
    assert_eq!(index.recent.len(), RECENT);
    assert_eq!(index.albums[index.recent[0]].name, "new");
    assert_eq!(index.albums[index.recent[1]].name, "album 00");
}

/// `cargo test --release -p musiq-app index_time -- --ignored --nocapture`
#[test]
#[ignore = "timing"]
fn index_time() {
    let library = Library::new(
        (0..10_000)
            .map(|i| {
                let name = format!("Song {i}");
                let artist = format!("Artist {}", i % 300);
                let album = format!("Album {}", i / 12);
                tagged(i, &name, &artist, &album, &format!("m/{}/{i}.mp3", i / 12))
            })
            .collect(),
    );
    let start = Instant::now();
    let index = Index::new(&library);
    println!("build: {:?}", start.elapsed());
    let start = Instant::now();
    let found = index.search("son 1");
    println!(
        "search: {:?} ({} songs)",
        start.elapsed(),
        found.songs.len()
    );
}
