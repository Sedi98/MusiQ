//! Interface language: one Fluent file per language in `locales/`, the system's language
//! unless one is chosen in Settings. English is the source; a missing text falls back to it.

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Once, PoisonError, RwLock};

use cpui::Locale;
use cpui::i18n::{Message, Translations};

macro_rules! file {
    ($tag:literal, $name:literal) => {
        (
            $tag,
            $name,
            include_str!(concat!("../locales/", $tag, ".ftl")),
        )
    };
}

/// `(tag, own name, Fluent file)`, the source language first.
pub const LANGUAGES: [(&str, &str, &str); 21] = [
    file!("en", "English"),
    file!("ar", "العربية"),
    file!("az", "Azərbaycanca"),
    file!("de", "Deutsch"),
    file!("es", "Español"),
    file!("fr", "Français"),
    file!("hi", "हिन्दी"),
    file!("id", "Bahasa Indonesia"),
    file!("it", "Italiano"),
    file!("ja", "日本語"),
    file!("ko", "한국어"),
    file!("nl", "Nederlands"),
    file!("pl", "Polski"),
    file!("pt", "Português"),
    file!("ru", "Русский"),
    file!("th", "ไทย"),
    file!("tr", "Türkçe"),
    file!("uk", "Українська"),
    file!("vi", "Tiếng Việt"),
    file!("zh-CN", "简体中文"),
    file!("zh-TW", "繁體中文"),
];

/// Index into `LANGUAGES` of the language on screen.
static CURRENT: AtomicUsize = AtomicUsize::new(0);

/// A text with `{ $name }` values filled in: `tr!("disc", n = 2)`.
macro_rules! tr {
    ($id:expr $(, $name:ident = $value:expr)+) => {
        $crate::i18n::message($id)$(.arg(stringify!($name), $value))+.to_string()
    };
}
pub(crate) use tr;

pub fn message(id: &str) -> Message<'_> {
    install();
    Message::new(id)
}

/// The text of a message without values. Each one is kept for the life of the process: the
/// widgets want `&'static str`, and there are only so many messages and languages.
pub fn t(id: &'static str) -> &'static str {
    type Cache = HashMap<(usize, &'static str), &'static str>;
    static CACHE: RwLock<Option<Cache>> = RwLock::new(None);
    let key = (CURRENT.load(Ordering::Relaxed), id);
    let cache = CACHE.read().unwrap_or_else(PoisonError::into_inner);
    if let Some(text) = cache.as_ref().and_then(|cache| cache.get(&key)) {
        return text;
    }
    drop(cache);
    let text = message(id).to_string().leak();
    let mut cache = CACHE.write().unwrap_or_else(PoisonError::into_inner);
    cache.get_or_insert_default().insert(key, text);
    text
}

fn translations() -> Translations {
    LANGUAGES
        .iter()
        .fold(Translations::new(), |all, &(tag, _, file)| {
            let all = all.add(tag, file);
            // cpui has its own text for English, Chinese, Japanese and Korean only.
            match Locale::for_language(tag) {
                Some(_) => all,
                None => all.locale(tag, framework(file)),
            }
        })
}

/// cpui's own text, taken from the `framework-…` lines of a file.
fn framework(file: &'static str) -> Locale {
    let mut locale = Locale::en();
    for (id, text) in file.lines().filter_map(|line| line.split_once(" = ")) {
        let field = match id {
            "framework-cut" => &mut locale.cut,
            "framework-copy" => &mut locale.copy,
            "framework-paste" => &mut locale.paste,
            "framework-select-all" => &mut locale.select_all,
            "framework-clear" => &mut locale.clear,
            "framework-close" => &mut locale.close,
            "framework-search" => &mut locale.search,
            "framework-no-results" => &mut locale.no_results,
            _ => continue,
        };
        *field = text.trim();
    }
    locale
}

fn install() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        translations().install();
        // cpui picks the system's language; `init` picks ours. Tests assert on English.
        cpui::i18n::set_language(LANGUAGES[0].0);
    });
}

/// The built-in tag equal to `tag`, if any.
pub fn known(tag: &str) -> Option<&'static str> {
    LANGUAGES
        .iter()
        .map(|language| language.0)
        .find(|known| known.eq_ignore_ascii_case(tag))
}

/// The built-in language that serves a system tag such as `zh_Hant_TW.UTF-8` or `pt-BR`.
fn serving(tag: &str) -> Option<&'static str> {
    let tag = tag.split(['.', '@']).next().unwrap_or_default();
    let mut parts = tag.split(['-', '_']).map(str::to_ascii_lowercase);
    let language = parts.next()?;
    match language.as_str() {
        // Chinese is chosen by script, or by region when the tag has no script.
        "zh" => {
            let parts: Vec<String> = parts.collect();
            let has = |wanted: &str| parts.iter().any(|part| part == wanted);
            let traditional = has("hant") || !has("hans") && (has("tw") || has("hk") || has("mo"));
            Some(if traditional { "zh-TW" } else { "zh-CN" })
        }
        // Some systems still report the old code for Indonesian.
        "in" => Some("id"),
        other => known(other),
    }
}

/// The language to show: the chosen one, else the first of the system's that is built in.
fn pick(chosen: Option<&str>, system: &[String]) -> &'static str {
    chosen
        .and_then(known)
        .or_else(|| system.iter().find_map(|tag| serving(tag)))
        .unwrap_or(LANGUAGES[0].0)
}

fn current_from(tag: &str) {
    let index = LANGUAGES.iter().position(|language| language.0 == tag);
    CURRENT.store(index.unwrap_or(0), Ordering::Relaxed);
}

/// At startup; `None` = the system's language.
pub fn init(chosen: Option<&str>) {
    install();
    let tag = pick(chosen, &cpui::preferred_languages());
    cpui::i18n::set_language(tag);
    current_from(tag);
}

/// From Settings: also switches cpui's own text and redraws.
pub fn set(ui: &mut cpui::Ui<'_>, chosen: Option<&str>) {
    install();
    let tag = pick(chosen, &cpui::preferred_languages());
    ui.set_language(tag);
    current_from(tag);
}

#[cfg(test)]
mod tests;
