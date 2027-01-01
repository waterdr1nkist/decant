//! The words Windows shows for Decant, in the language its pages are in: the menu by the clock, notifications and the
//! right-click menu. Everything else is said in English and put into the right language by the page (src/lang).

use std::collections::HashMap;
use std::sync::RwLock;

static WORDS: RwLock<Option<HashMap<String, String>>> = RwLock::new(None);
static CODE: RwLock<String> = RwLock::new(String::new());

pub fn learn(code: String, words: HashMap<String, String>) {
    *CODE.write().unwrap() = code;
    *WORDS.write().unwrap() = Some(words);
}

/// The language's code as video sites write it, for subtitles. English if the page hasn't said yet.
pub fn code() -> String {
    match CODE.read().unwrap().as_str() {
        c if c.starts_with("en") || c.is_empty() => "en".into(),
        // Sites list Chinese by how it's written, or by where it's spoken.
        "zh-CN" => "zh-Hans".into(),
        "zh-TW" => "zh-Hant".into(),
        c => c.split('-').next().unwrap_or("en").into(),
    }
}

pub fn say(english: &str) -> String {
    WORDS.read().unwrap().as_ref().and_then(|w| w.get(english)).cloned().unwrap_or_else(|| english.to_string())
}
/// A sentence with one thing filled in.
pub fn with(english: &str, what: &str) -> String { say(english).replacen("{}", what, 1).replacen("{1}", what, 1) }
