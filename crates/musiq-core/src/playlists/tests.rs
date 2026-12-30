use super::*;

fn known(names: &[&str]) -> Known {
    names
        .iter()
        .enumerate()
        .map(|(i, name)| (key(Path::new(name)), TrackId(i as u32)))
        .collect()
}

fn paths(names: &[&str]) -> Vec<PathBuf> {
    names.iter().map(PathBuf::from).collect()
}

fn tracks(lists: &Playlists, known: &Known, id: u32) -> Vec<u32> {
    let view = lists.view(known);
    let list = view.iter().find(|list| list.id == id).unwrap();
    list.tracks.iter().map(|t| t.0).collect()
}

#[test]
fn a_missing_entry_stays_in_place_and_does_not_shift_edits() {
    let mut lists = Playlists::default();
    lists.create("a", paths(&["0", "gone", "1", "2"]));
    let known = known(&["0", "1", "2"]);
    assert_eq!(tracks(&lists, &known, 1), [0, 1, 2]);
    assert_eq!(lists.view(&known)[1].missing, 1);
    // Position 1 in the UI is position 2 in the file.
    lists.shift(1, 1, TrackId(1), true, &known);
    assert_eq!(tracks(&lists, &known, 1), [1, 0, 2]);
    lists.remove(1, 1, TrackId(1), &known); // old position: dropped
    lists.remove(1, 2, TrackId(2), &known);
    assert_eq!(tracks(&lists, &known, 1), [1, 0]);
    assert_eq!(lists.view(&known)[1].missing, 1);
}

#[test]
fn favorites_hold_each_track_once_and_cannot_be_removed() {
    let mut lists = Playlists::default();
    let known = known(&["0", "1"]);
    lists.add(FAVORITES, paths(&["0", "0", "1"]));
    lists.rename(FAVORITES, "x");
    lists.delete(FAVORITES);
    assert_eq!(tracks(&lists, &known, FAVORITES), [0, 1]);
    lists.toggle_favorite("0".into());
    lists.toggle_favorite("1".into());
    lists.toggle_favorite("1".into());
    assert_eq!(tracks(&lists, &known, FAVORITES), [1]);
}

#[test]
fn an_exported_file_reads_back_and_never_replaces_an_unasked_one() {
    let temp = std::env::temp_dir().join(format!("musiq-m3u-{}", std::process::id()));
    std::fs::create_dir_all(&temp).unwrap();
    let songs = [
        temp.join("a song ə ş.mp3"),
        temp.join("sub").join("#2.flac"),
    ];
    let stored: Vec<OsString> = songs.iter().map(Into::into).collect();
    write_m3u(&stored, &temp.join("Mix")).unwrap();
    let file = temp.join("Mix.m3u8");
    let bytes = std::fs::read(&file).unwrap();
    assert_eq!(parse_m3u(&bytes, Path::new("")), songs);
    assert!(write_m3u(&[], &temp.join("Mix")).is_err());
    assert_eq!(std::fs::read(&file).unwrap(), bytes);
    // For a fully given name the dialog has already asked.
    write_m3u(&[], &file).unwrap();
    assert_eq!(std::fs::read(&file).unwrap(), b"#EXTM3U\n");
    std::fs::remove_dir_all(temp).unwrap();
}

#[test]
fn m3u_lines_become_paths_beside_the_playlist() {
    let root = std::path::absolute("m").unwrap();
    let text = "\u{feff}#EXTM3U\r\n#EXTINF:1,x\r\na/b.mp3\r\nc\\d.mp3\r\n\r\n../e.mp3\r\n";
    let expected = [root.join("a").join("b.mp3"), root.join("c").join("d.mp3")];
    let found = parse_m3u(text.as_bytes(), &root);
    assert_eq!(found[..2], expected);
    assert_eq!(found[2], root.parent().unwrap().join("e.mp3"));
    // Not UTF-8: in Windows-1254 ş = 0xFE.
    assert_eq!(parse_m3u(b"\xfe.mp3", &root), [root.join("ş.mp3")]);
    let url = if cfg!(windows) {
        "file:///C:/a%20b/%C9%99.mp3"
    } else {
        "file:///a%20b/%C9%99.mp3"
    };
    let absolute = if cfg!(windows) {
        "C:\\a b\\ə.mp3"
    } else {
        "/a b/ə.mp3"
    };
    assert_eq!(parse_m3u(url.as_bytes(), &root), [PathBuf::from(absolute)]);
}
