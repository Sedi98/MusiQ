use super::*;

#[test]
fn every_language_is_complete_and_parses() {
    assert_eq!(translations().check(), Vec::<String>::new());
}

#[test]
fn the_system_tag_chooses_a_built_in_language() {
    let system = |tag: &str| pick(None, &[tag.to_owned()]);
    for (tag, expected) in [
        ("az-Latn-AZ", "az"),
        ("pt_PT.UTF-8", "pt"),
        ("de-AT", "de"),
        ("in", "id"),
        ("zh-CN", "zh-CN"),
        ("zh-Hans-TW", "zh-CN"),
        ("zh-Hant", "zh-TW"),
        ("zh-HK", "zh-TW"),
        ("sv-SE", "en"),
        ("", "en"),
    ] {
        assert_eq!(system(tag), expected, "{tag}");
    }
    let preferred = ["sv-SE".to_owned(), "fr-FR".to_owned()];
    assert_eq!(pick(None, &preferred), "fr");
    assert_eq!(pick(Some("ja"), &preferred), "ja");
    assert_eq!(pick(Some("xx"), &preferred), "fr");
}

#[test]
fn counts_choose_the_plural_form() {
    assert_eq!(crate::state::plural(1, "track"), "1 track");
    assert_eq!(crate::state::plural(1248, "song"), "1\u{a0}248 songs");
    assert_eq!(tr!("disc", n = 2), "Disc 2");
}
