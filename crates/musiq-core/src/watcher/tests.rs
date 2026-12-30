use notify::event::{AccessKind, CreateKind, Flag, RemoveKind};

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
