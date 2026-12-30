use notify::event::{AccessKind, CreateKind, Flag, RemoveKind};

use std::sync::mpsc::channel;

use super::*;

#[test]
fn only_changes_that_matter_ask_for_a_scan() {
    let roots = [PathBuf::from("m"), PathBuf::from("other")];
    let hit = |kind: EventKind, path: &str| {
        let event = Event::new(kind).add_path(path.into());
        changed(&roots, Ok(event)).count()
    };
    let create = EventKind::Create(CreateKind::File);
    assert_eq!(hit(create, "m/a.mp3"), 1);
    assert_eq!(hit(create, "m/cover.jpg"), 1);
    assert_eq!(hit(create, "m/Folder.PNG"), 1);
    assert_eq!(hit(create, "m/other.jpg"), 0);
    assert_eq!(hit(create, "m/a.LRC"), 1);
    assert_eq!(hit(create, "elsewhere/a.mp3"), 0);
    assert_eq!(hit(EventKind::Access(AccessKind::Any), "m/a.mp3"), 0);
    assert_eq!(hit(EventKind::Remove(RemoveKind::Any), "m/Album"), 1);
    let overflow = Event::new(EventKind::Other).set_flag(Flag::Rescan);
    assert_eq!(changed(&roots, Ok(overflow)).count(), 2);
}

/// A change made right after the scanner gets its task must be reported: the scan
/// may already have passed that file.
#[test]
fn a_scan_starts_only_once_its_folder_is_watched() {
    let root = std::env::temp_dir().join(format!("musiq-watch-first-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    let (tasks, inbox) = channel();
    let (msgs, changes) = channel();
    let (scanner, scans) = channel();
    let own = tasks.clone();
    let thread = std::thread::spawn(move || run(inbox, own, msgs, scanner));

    // The second round refreshes an existing watch.
    for round in 0..2 {
        let task = ScanTask {
            scan: round,
            path: root.clone(),
            cancel: Default::default(),
        };
        tasks.send(WatchTask::Scan(task)).unwrap();
        assert_eq!(scans.recv_timeout(QUIET).unwrap().scan, round);
        std::fs::write(root.join(format!("{round}.mp3")), b"x").unwrap();
        assert!(
            changes.recv_timeout(QUIET * 4).is_ok(),
            "round {round}: the change is lost"
        );
    }

    tasks.send(WatchTask::Shutdown).unwrap();
    thread.join().unwrap();
    std::fs::remove_dir_all(root).unwrap();
}
