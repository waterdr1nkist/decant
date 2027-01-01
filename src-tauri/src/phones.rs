//! How English is said, for the narrator: text goes in, and the sounds come out in the signs its model was taught with.
//!
//! Most words are in Misaki's two dictionaries, which come with the model. This is what's round them: numbers and short forms written out, endings such
//! as -s and -ed, words made of two others, and for names nobody has heard of, the rules of spelling. No other program is asked, and none is linked.
//!
//! In these signs A is the vowel of "day", I of "my", O of "go", W of "how", Y of "boy" and Q of a British "go".

use crate::ort::ODD;
use crate::proc::Res;
use regex::{Captures, Regex};
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::OnceLock;

const VOWELS: &str = "AIOQWYaiuæɑɒɔəɛɜɪʊʌᵻɐ";
const MAIN: char = 'ˈ';
const SIDE: char = 'ˌ';
fn vowel(c: char) -> bool { VOWELS.contains(c) }

// ---------------------------------------------------------------- numbers and short forms

const UNITS: [&str; 20] = ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen"];
const TENS: [&str; 10] = ["", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"];
fn whole(n: u64) -> String {
    match n {
        0..=19 => UNITS[n as usize].into(),
        20..=99 => [TENS[n as usize / 10], if n % 10 > 0 { UNITS[n as usize % 10] } else { "" }].join(" ").trim_end().into(),
        100..=999 => format!("{} hundred{}", UNITS[n as usize / 100], if n % 100 > 0 { format!(" and {}", whole(n % 100)) } else { String::new() }),
        _ => {
            let (size, name) = [(1_000_000_000_000, "trillion"), (1_000_000_000, "billion"), (1_000_000, "million"), (1000, "thousand")].into_iter().find(|s| n >= s.0).unwrap();
            format!("{} {name}{}", whole(n / size), match n % size { 0 => String::new(), r @ 1..=99 => format!(" and {}", whole(r)), r => format!(" {}", whole(r)) })
        }
    }
}
fn one_by_one(digits: &str) -> String { digits.bytes().filter(u8::is_ascii_digit).map(|d| UNITS[(d - b'0') as usize]).collect::<Vec<_>>().join(" ") }
/// A number as it's written, with or without commas and a decimal point.
fn number(t: &str) -> String {
    let t = t.replace(',', "");
    let (a, b) = t.split_once('.').map_or((&t[..], ""), |(a, b)| (a, b));
    let front = if a.is_empty() { String::new() } else if (a.len() > 1 && a.starts_with('0')) || a.len() > 15 { one_by_one(a) } else { a.parse().map_or_else(|_| one_by_one(a), whole) };
    if b.is_empty() { front } else { format!("{front} point {}", one_by_one(b)).trim().into() }
}
/// 1984 is nineteen eighty four, and 2007 is two thousand seven.
fn year(n: u64) -> String {
    match (n / 100, n % 100) {
        (20, r @ 0..=9) => format!("two thousand{}", if r > 0 { format!(" {}", whole(r)) } else { String::new() }),
        (c, 0) => format!("{} hundred", whole(c)),
        (c, r @ 1..=9) => format!("{} oh {}", whole(c), whole(r)),
        (c, r) => format!("{} {}", whole(c), whole(r)),
    }
}
fn place(n: u64) -> String {
    let words = whole(n);
    let (front, last) = words.rsplit_once(' ').map_or(("", &words[..]), |(a, b)| (a, b));
    let last = match last { "one" => "first".into(), "two" => "second".into(), "three" => "third".into(), "five" => "fifth".into(), "eight" => "eighth".into(), "nine" => "ninth".into(), "twelve" => "twelfth".into(),
        t if t.ends_with('y') => format!("{}ieth", &t[..t.len() - 1]), t => format!("{t}th") };
    format!("{front} {last}").trim().into()
}
fn several(word: &str) -> String { if word.ends_with('y') { format!("{}ies", &word[..word.len() - 1]) } else if word.ends_with('x') { format!("{word}es") } else { format!("{word}s") } }

/// Short forms with a dot. The dot goes with them.
const SHORT: &[(&str, &str)] = &[("mr", "mister"), ("mrs", "missus"), ("ms", "miz"), ("dr", "doctor"), ("prof", "professor"), ("st", "saint"), ("jr", "junior"), ("sr", "senior"), ("vs", "versus"), ("etc", "et cetera"), ("approx", "approximately"), ("dept", "department"), ("fig", "figure"), ("vol", "volume"), ("ft", "feat")];
/// Short forms right after a number: one of them, and several.
const AFTER: &[(&str, &str, &str)] = &[("km/h", "kilometer per hour", "kilometers per hour"), ("mph", "mile per hour", "miles per hour"), ("km", "kilometer", "kilometers"), ("cm", "centimeter", "centimeters"), ("mm", "millimeter", "millimeters"), ("kg", "kilogram", "kilograms"), ("mg", "milligram", "milligrams"), ("lbs", "pounds", "pounds"), ("lb", "pound", "pounds"), ("oz", "ounce", "ounces"),
    ("ml", "milliliter", "milliliters"), ("kb", "kilobyte", "kilobytes"), ("mb", "megabyte", "megabytes"), ("gb", "gigabyte", "gigabytes"), ("tb", "terabyte", "terabytes"), ("khz", "kilohertz", "kilohertz"), ("mhz", "megahertz", "megahertz"), ("ghz", "gigahertz", "gigahertz"), ("hz", "hertz", "hertz"), ("fps", "frame per second", "frames per second"), ("ms", "millisecond", "milliseconds"), ("min", "minute", "minutes"), ("sec", "second", "seconds"), ("hrs", "hours", "hours"), ("hr", "hour", "hours")];

/// Writes out everything that isn't said as it's spelled.
fn spelled_out(text: &str) -> String {
    static ALL: OnceLock<Vec<Regex>> = OnceLock::new();
    let r = ALL.get_or_init(|| [
        r"(?i)\b([a-z]+)\.", r"(?i)\b(e\.g|i\.e)\.", r"([$£€])\s?(\d[\d,]*(?:\.\d+)?)(?:\s?(thousand|million|billion|trillion|k|m|bn|b)\b)?", r"\b(\d{1,2}):(\d\d)(?::\d\d)?(?:\s?([ap])\.?m\b\.?)?",
        r"(?i)\b(\d{1,2})\s?([ap])\.?m\b\.?", r"\b(\d[\d,]*)(?:st|nd|rd|th)\b", r"\b(\d{4}|\d\d)s\b", r"(\d)\s?[-–]\s?(\d)", r"(\d)\s?°\s?([CF])?\b", r"(\d)\s?%", r"(?i)\b(\d[\d,]*(?:\.\d+)?)\s?(km/h|mph|km|cm|mm|kg|mg|lbs|lb|oz|ml|kb|mb|gb|tb|khz|mhz|ghz|hz|fps|ms|min|sec|hrs|hr)\b",
        r"(?:^|(\s))[-−](\d)", r"\d[\d,]*(?:\.\d+)?|\.\d+",
    ].iter().map(|r| Regex::new(r).unwrap()).collect());
    let mut t = text.replace(['\u{2018}', '\u{2019}'], "'").replace(['\u{a0}', '\u{202f}'], " ");
    t = r[1].replace_all(&t, |c: &Captures| if c[1].eq_ignore_ascii_case("e.g") { "for example" } else { "that is" }).into();
    t = r[0].replace_all(&t, |c: &Captures| {
        let Some((_, long)) = SHORT.iter().find(|s| s.0.eq_ignore_ascii_case(&c[1])) else { return c[0].to_string() };
        long.to_string()
    }).into();
    t = r[2].replace_all(&t, |c: &Captures| {
        let (one, cent) = match &c[1] { "$" => ("dollar", "cent"), "£" => ("pound", "penny"), _ => ("euro", "cent") };
        if let Some(size) = c.get(3) { return format!("{} {} {one}s", number(&c[2]), match size.as_str() { "k" => "thousand", "m" => "million", "b" | "bn" => "billion", s => s }) }
        let (a, b) = c[2].split_once('.').unwrap_or((&c[2], ""));
        let (a, b): (u64, u64) = (a.replace(',', "").parse().unwrap_or(0), if b.len() == 2 { b.parse().unwrap_or(0) } else { 0 });
        if c[2].contains('.') && c[2].split('.').nth(1).is_some_and(|b| b.len() != 2) { return format!("{} {one}s", number(&c[2])) }
        let some = |n: u64, w: &str| if n == 1 { format!("one {w}") } else { format!("{} {}", whole(n), if w == "penny" { "pence".into() } else { several(w) }) };
        match (a, b) { (a, 0) => some(a, one), (0, b) => some(b, cent), (a, b) => format!("{} and {}", some(a, one), some(b, cent)) }
    }).into();
    // The last dot of a.m. may be the sentence's, too.
    let stops = |c: &Captures, t: &str| if c[0].ends_with('.') && t[c.get(0).unwrap().end()..].trim_start().chars().next().is_none_or(char::is_uppercase) { "." } else { "" };
    let half = |c: Option<regex::Match>| c.map_or("", |m| if m.as_str().eq_ignore_ascii_case("a") { " ay em" } else { " pee em" });
    let was = t.clone();
    t = r[3].replace_all(&was, |c: &Captures| {
        let (h, m): (u64, u64) = (c[1].parse().unwrap_or(0), c[2].parse().unwrap_or(0));
        let m = match m { 0 if c.get(3).is_some() => String::new(), 0 => " o'clock".into(), 1..=9 => format!(" oh {}", whole(m)), m => format!(" {}", whole(m)) };
        format!("{}{m}{}{}", whole(h), half(c.get(3)), stops(c, &was))
    }).into();
    let was = t.clone();
    t = r[4].replace_all(&was, |c: &Captures| format!("{}{}{}", number(&c[1]), half(c.get(2)), stops(c, &was))).into();
    t = r[5].replace_all(&t, |c: &Captures| c[1].replace(',', "").parse().map_or_else(|_| c[0].to_string(), place)).into();
    t = r[6].replace_all(&t, |c: &Captures| { let n: u64 = c[1].parse().unwrap_or(0); several(&if n >= 100 { year(n) } else { whole(n) }) }).into();
    t = r[7].replace_all(&t, "$1 to $2").into();
    t = r[8].replace_all(&t, |c: &Captures| format!("{} degrees {}", &c[1], match c.get(2).map(|m| m.as_str()) { Some("C") => "Celsius", Some("F") => "Fahrenheit", _ => "" })).into();
    t = r[9].replace_all(&t, "$1 percent").into();
    t = r[10].replace_all(&t, |c: &Captures| { let u = AFTER.iter().find(|a| a.0.eq_ignore_ascii_case(&c[2])).unwrap(); format!("{} {}", &c[1], if &c[1] == "1" { u.1 } else { u.2 }) }).into();
    t = r[11].replace_all(&t, "$1 minus $2").into();
    t = r[12].replace_all(&t, |c: &Captures| {
        let n = c[0].parse::<u64>().ok().filter(|n| c[0].len() == 4 && (1010..2100).contains(n));
        format!(" {} ", n.map_or_else(|| number(&c[0]), year))
    }).into();
    for (sign, word) in [("&", "and"), ("+", "plus"), ("@", "at"), ("=", "equals"), ("%", "percent"), ("/", ""), ("#", ""), ("_", "")] { t = t.replace(sign, &format!(" {word} ")); }
    t
}

// ---------------------------------------------------------------- words

/// How a word is said, which for some depends on what it does in the sentence.
#[derive(Deserialize, Debug)]
#[serde(untagged)]
enum Said { One(String), Many(HashMap<String, Option<String>>) }
pub struct Words { good: HashMap<String, Said>, more: HashMap<String, String>, british: bool }
/// What can be told about a word from the ones beside it.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
struct Place { /** Whether the next one starts with a vowel. Nothing at the end of a phrase. */ next: Option<bool>, /** NOUN or VERB, if the word before says so. */ kind: &'static str, before_to: bool }

/// Moves a sign for stress to just before the vowel it's about.
fn at_vowel(said: &str, sign: char) -> String { match said.find(vowel) { Some(i) => format!("{}{sign}{}", &said[..i], &said[i..]), None => said.into() } }
/// Louder or softer. 0.5 is for a word with a capital and 2 for one in capitals. -0.5 is for the second part of a word. This follows Misaki.
fn stress(said: &str, how: Option<f32>) -> String {
    let (main, side) = (said.contains(MAIN), said.contains(SIDE));
    match how {
        Some(h) if h < 0.0 && main => said.replace(SIDE, "").replace(MAIN, "ˌ"),
        Some(h) if (0.0..=1.0).contains(&h) && !main && !side => at_vowel(said, SIDE),
        Some(h) if h > 1.0 && !main && side => said.replace(SIDE, "ˈ"),
        Some(h) if h > 1.0 && !main => at_vowel(said, MAIN),
        _ => said.into(),
    }
}
fn capital(w: &str) -> String { let mut c = w.chars(); c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default() }

impl Words {
    pub fn read(good: &[u8], more: &[u8], british: bool) -> Res<Self> {
        Ok(Words { good: serde_json::from_slice(good).map_err(|_| ODD)?, more: serde_json::from_slice(more).map_err(|_| ODD)?, british })
    }
    /// A word as it's written in a dictionary, or with the other kind of first letter.
    fn find(&self, w: &str, at: Place) -> Option<String> {
        let other = if w.chars().next()?.is_uppercase() { w.to_lowercase() } else { capital(w) };
        // Turning USA into usa isn't the same word. Turning Hello into hello is.
        let other = Some(other).filter(|o| w.chars().skip(1).all(|c| !c.is_uppercase()) && o.chars().count() > 1);
        let all = [Some(w), other.as_deref()].into_iter().flatten();
        for w in all.clone() {
            match self.good.get(w) {
                Some(Said::One(s)) => return Some(s.clone()),
                Some(Said::Many(m)) => {
                    let pick = |k: &str| m.get(k).cloned().flatten();
                    return at.next.is_none().then(|| pick("None")).flatten().or_else(|| pick(at.kind)).or_else(|| pick("DEFAULT"))
                }
                None => {}
            }
        }
        let rare = all.into_iter().find_map(|w| self.more.get(w).cloned());
        rare
    }
    /// Letter by letter, as in PDF.
    fn letters(&self, w: &str) -> String {
        let all: String = w.chars().filter_map(|c| self.find(&c.to_uppercase().to_string(), Place { next: Some(false), ..Default::default() })).collect();
        // The last one is the loudest.
        let soft = all.replace(MAIN, "ˌ");
        soft.rfind(SIDE).map_or(soft.clone(), |i| format!("{}{MAIN}{}", &soft[..i], &soft[i + SIDE.len_utf8()..]))
    }
    /// What has an ending, if the rest of it is known.
    fn ended(&self, w: &str, at: Place) -> Option<String> {
        let last = |s: &str| s.chars().last().unwrap_or(' ');
        let known = |stem: &str| (stem.chars().count() > 1).then(|| self.find(stem, at)).flatten();
        let weak = if self.british { 'ɪ' } else { 'ᵻ' };
        // A t between two vowels is soft in American.
        let soft = |s: &str| { let mut c = s.chars().rev(); !self.british && c.next() == Some('t') && c.next().is_some_and(|v| "AIOWYiuæɑəɛɪɹʊʌ".contains(v)) };
        let (w, owner) = w.strip_suffix("s'").map_or((w.to_string(), false), |s| (format!("{s}s"), true));
        if let Some(stem) = w.strip_suffix("'s").or_else(|| w.strip_suffix('s').filter(|s| !s.ends_with('s'))) {
            let said = known(stem).or_else(|| w.strip_suffix("es").and_then(known)).or_else(|| w.strip_suffix("ies").and_then(|s| known(&format!("{s}y")))).or_else(|| w.ends_with("'s").then(|| self.say(stem, at)));
            if let Some(s) = said { let end = if "ptkfθ".contains(last(&s)) { "s".into() } else if "szʃʒʧʤ".contains(last(&s)) { format!("{weak}z") } else { "z".into() }; return Some(s + &end) }
        }
        if owner { return None }
        if let Some(stem) = w.strip_suffix("ed") {
            let twice = stem.chars().rev().take(2).collect::<Vec<_>>();
            let said = known(&format!("{stem}e")).or_else(|| known(stem)).or_else(|| stem.strip_suffix('i').and_then(|s| known(&format!("{s}y")))).or_else(|| (twice.len() == 2 && twice[0] == twice[1]).then(|| known(&stem[..stem.len() - 1])).flatten());
            if let Some(s) = said {
                return Some(match last(&s) { 't' if soft(&s) => format!("{}ɾᵻd", &s[..s.len() - 1]), 't' | 'd' => format!("{s}{weak}d"), c if "pkfθʃsʧ".contains(c) => s + "t", _ => s + "d" })
            }
        }
        if let Some(stem) = w.strip_suffix("ing").filter(|s| s.len() > 1) {
            let twice = stem.chars().rev().take(2).collect::<Vec<_>>();
            let said = known(stem).or_else(|| known(&format!("{stem}e"))).or_else(|| (twice.len() == 2 && twice[0] == twice[1] || stem.ends_with("ck")).then(|| known(&stem[..stem.len() - 1])).flatten());
            if let Some(s) = said { return Some(if soft(&s) { format!("{}ɾɪŋ", &s[..s.len() - 1]) } else { s + "ɪŋ" }) }
        }
        let er = if self.british { "ə" } else { "əɹ" };
        for (end, sound) in [("ness", "nəs"), ("less", "ləs"), ("ment", "mənt"), ("ful", "fᵊl"), ("able", "əbᵊl"), ("ly", "li"), ("ers", &format!("{er}z")[..]), ("er", er), ("ish", "ɪʃ"), ("y", "i")] {
            let Some(stem) = w.strip_suffix(end).filter(|s| s.len() > 2) else { continue };
            if let Some(s) = known(stem).or_else(|| known(&format!("{stem}e"))) { return Some(s + sound) }
        }
        for (start, sound) in [("un", "ˌʌn"), ("re", "ˌɹi"), ("pre", "ˌpɹi"), ("non", if self.british { "ˌnɒn" } else { "ˌnɑn" }), ("anti", "ˌænti"), ("micro", "ˌmIkɹO")] {
            if let Some(s) = w.strip_prefix(start).filter(|s| s.len() > 3).and_then(known) { return Some(self.ours(sound) + &s) }
        }
        None
    }
    /// Two words written as one, such as voiceover.
    fn doubled(&self, w: &str) -> Option<String> {
        if !w.is_ascii() || w.len() < 7 || w.contains('\'') { return None }
        let at = Place { next: Some(false), ..Default::default() };
        // Both are common words, and the longer the shorter one is, the likelier it's what was meant.
        let cut = (3..=w.len() - 3).filter(|i| [&w[..*i], &w[*i..]].iter().all(|p| self.good.contains_key(*p))).max_by_key(|i| (*i).min(w.len() - i))?;
        Some(self.find(&w[..cut], at)? + &stress(&self.find(&w[cut..], at)?, Some(-0.5)))
    }
    /// American signs for the accent that's asked for.
    fn ours(&self, said: &str) -> String {
        if !self.british { return said.into() }
        let all: Vec<char> = said.chars().collect();
        let mut out = String::new();
        for (i, c) in all.iter().enumerate() {
            match c {
                // An r is only heard before a vowel. Otherwise it makes the one before it longer.
                'ɹ' if i > 0 && !all.get(i + 1).is_some_and(|n| vowel(*n) || [MAIN, SIDE].contains(n)) => if "ɑɔɜ".contains(all[i - 1]) { out.push('ː') },
                'O' => out.push('Q'),
                'æ' => out.push('a'),
                'ɑ' if all.get(i + 1) != Some(&'ɹ') => out.push('ɒ'),
                c => out.push(*c),
            }
        }
        out
    }
    fn say(&self, w: &str, at: Place) -> String {
        let small = w.to_lowercase();
        let end = at.next.is_none();
        match small.as_str() {
            "a" if !end => return "ɐ".into(),
            "an" => return "ɐn".into(),
            "the" => return if at.next == Some(true) { "ði" } else { "ðə" }.into(),
            "to" if !end => return if at.next == Some(true) { "tʊ" } else { "tə" }.into(),
            "in" => return if end { "ˈɪn" } else { "ɪn" }.into(),
            "am" if w == "am" && !end => return "ɐm".into(),
            "i" => return "ˌI".into(),
            "used" if at.before_to => if let Some(Said::Many(m)) = self.good.get("used") { if let Some(Some(s)) = m.get("VBD") { return s.clone() } },
            _ => {}
        }
        let many = w.chars().filter(|c| c.is_alphabetic()).count();
        let shouted = many > 1 && w.chars().all(|c| !c.is_lowercase());
        let how = if w == small { None } else if shouted { Some(2.0) } else { Some(0.5) };
        let known = |w: &str| self.find(w, at).or_else(|| self.ended(w, at));
        if let Some(s) = known(w).or_else(|| known(&small)) { return stress(&s, how) }
        // YouTube is you and tube, and an iPhone is an i and a phone.
        let parts = humps(w);
        if parts.len() > 1 { return parts.iter().enumerate().map(|(i, p)| { let s = self.say(p, Place { next: Some(false), ..Default::default() }); if i > 0 { stress(&s, Some(-0.5)) } else { stress(&s, Some(2.0)) } }).collect() }
        let bare = without_accents(&small);
        // Nobody can say a word without vowels, and three capitals are usually a name for something longer.
        if many > 0 && (!bare.chars().any(|c| "aeiouy".contains(c)) || (shouted && many < 4)) { return self.letters(w) }
        // Nothing starts with two of the same but a name made of letters, such as ffmpeg.
        if let Some(c) = bare.chars().next().filter(|c| !"aeiouyl".contains(*c) && bare.chars().nth(1) == Some(*c) && many > 3) { return self.letters(&format!("{c}{c}")) + &self.say(&bare[2 * c.len_utf8()..], at) }
        if let Some(s) = (bare != small).then(|| known(&bare)).flatten() { return stress(&s, how) }
        self.doubled(&bare).unwrap_or_else(|| self.ours(&guess(&bare)))
    }
}
/// Parts that start with a capital of their own.
fn humps(w: &str) -> Vec<String> {
    let c: Vec<char> = w.chars().collect();
    let (mut out, mut part) = (vec![], String::new());
    for i in 0..c.len() {
        let new = i > 0 && c[i].is_uppercase() && (c[i - 1].is_lowercase() || c.get(i + 1).is_some_and(|n| n.is_lowercase()) && c[i - 1].is_uppercase());
        if new { out.push(std::mem::take(&mut part)); }
        part.push(c[i]);
    }
    out.push(part);
    out
}
fn without_accents(w: &str) -> String {
    w.chars().flat_map(|c| match c {
        'à'..='å' | 'ā' | 'ă' | 'ą' => "a", 'æ' => "ae", 'ç' | 'ć' | 'č' => "c", 'è'..='ë' | 'ē' | 'ę' | 'ě' => "e", 'ì'..='ï' | 'ī' | 'ı' => "i", 'ñ' | 'ń' | 'ň' => "n", 'ò'..='ö' | 'ø' | 'ō' | 'ő' => "o", 'œ' => "oe",
        'ù'..='ü' | 'ū' | 'ů' | 'ű' => "u", 'ý' | 'ÿ' => "y", 'ß' => "ss", 'š' | 'ś' | 'ş' => "sh", 'ž' | 'ź' | 'ż' => "z", 'ł' => "l", 'đ' | 'ď' => "d", 'ř' => "r", 'ť' | 'ţ' => "t", 'ğ' => "g", 'þ' => "th", 'ð' => "th",
        _ => return vec![c],
    }.chars().collect::<Vec<_>>()).collect()
}

/// From the spelling alone, for names that are in no dictionary. What's tried first is the longest: "tion" before "t".
fn guess(w: &str) -> String {
    const START: &[(&str, &str)] = &[("kn", "n"), ("wr", "ɹ"), ("gn", "n"), ("ps", "s"), ("x", "z"), ("wh", "w"), ("y", "j"), ("mc", "mək")];
    const ALL: &[(&str, &str)] = &[
        ("ation", "Aʃən"), ("tion", "ʃən"), ("sion", "ʒən"), ("cious", "ʃəs"), ("tious", "ʃəs"), ("cial", "ʃəl"), ("tial", "ʃəl"), ("ture", "ʧəɹ"), ("eigh", "A"), ("igh", "I"), ("ough", "O"), ("augh", "ɔ"), ("tch", "ʧ"), ("dge", "ʤ"), ("sch", "ʃ"), ("eau", "O"),
        ("ch", "ʧ"), ("sh", "ʃ"), ("ph", "f"), ("th", "θ"), ("ck", "k"), ("qu", "kw"), ("gh", "ɡ"), ("nk", "ŋk"), ("zh", "ʒ"), ("kh", "k"), ("rh", "ɹ"), ("cz", "ʧ"), ("sz", "ʃ"),
        ("ee", "i"), ("ea", "i"), ("oo", "u"), ("ou", "W"), ("ow", "O"), ("oi", "Y"), ("oy", "Y"), ("ai", "A"), ("ay", "A"), ("ei", "I"), ("au", "ɔ"), ("aw", "ɔ"), ("oa", "O"), ("ew", "u"), ("ue", "u"), ("ui", "u"), ("ie", "i"), ("eu", "u"), ("aa", "ɑ"),
        ("air", "ɛɹ"), ("ar", "ɑɹ"), ("er", "ɜɹ"), ("ir", "ɪɹ"), ("ur", "ɜɹ"), ("or", "ɔɹ"),
        ("b", "b"), ("d", "d"), ("f", "f"), ("h", "h"), ("j", "ʤ"), ("k", "k"), ("l", "l"), ("m", "m"), ("n", "n"), ("p", "p"), ("q", "k"), ("r", "ɹ"), ("t", "t"), ("v", "v"), ("w", "w"), ("x", "ks"), ("z", "z"),
    ];
    let w: String = w.chars().filter(char::is_ascii_lowercase).collect();
    let b = w.as_bytes();
    let is_vowel = |i: usize| b.get(i).is_some_and(|c| b"aeiouy".contains(c));
    let (mut out, mut i): (Vec<String>, usize) = (vec![], 0);
    while i < b.len() {
        let rest = &w[i..];
        let (c, end) = (b[i], i + 1 == b.len());
        // Two of the same are one sound.
        if !is_vowel(i) && b.get(i + 1) == Some(&c) { i += 1; continue }
        if let Some((from, to)) = (i == 0).then(|| START.iter().find(|s| rest.starts_with(s.0) && rest.len() > s.0.len())).flatten() { out.push(to.to_string()); i += from.len(); continue }
        if rest == "ng" || (rest.starts_with("ng") && !is_vowel(i + 2)) { out.push("ŋ".into()); i += 2; continue }
        if rest == "ey" { out.push("i".into()); break }
        // An r that starts the next syllable leaves the vowel alone.
        if let Some((from, to)) = ALL.iter().find(|s| rest.starts_with(s.0) && !(s.0.len() == 2 && s.0.ends_with('r') && is_vowel(i) && is_vowel(i + 2))) { out.push(to.to_string()); i += from.len(); continue }
        let soft = b.get(i + 1).is_some_and(|n| b"eiy".contains(n));
        // A consonant and a silent e at the end make a vowel long, as in "lane".
        let long = i + 3 == b.len() && !is_vowel(i + 1) && b[i + 2] == b'e';
        let open = is_vowel(i + 2) && !is_vowel(i + 1) && b.get(i + 1).is_some();
        out.push(match c {
            b'c' => if soft { "s" } else { "k" },
            b'g' => if soft { "ʤ" } else { "ɡ" },
            b's' => if i > 0 && is_vowel(i - 1) && (is_vowel(i + 1) || end) { "z" } else { "s" },
            b'e' if end && out.iter().any(|s| s.contains(vowel)) => "",
            b'a' => if long { "A" } else if end { "ə" } else if open { "ɑ" } else { "æ" },
            b'e' => if long || end { "i" } else { "ɛ" },
            b'i' | b'y' => if long { "I" } else if end || open { "i" } else { "ɪ" },
            b'o' => if long || end || open { "O" } else { "ɑ" },
            b'u' => if long || end || open { "u" } else { "ʌ" },
            _ => "",
        }.into());
        i += 1;
    }
    let beats: Vec<usize> = out.iter().enumerate().filter(|(_, s)| s.contains(vowel)).map(|(i, _)| i).collect();
    // The last but one is the loudest, unless there are only two or the word ends in -tion.
    let Some(loud) = (match beats.len() { 0 => None, 1 | 2 => Some(beats[0]), n => Some(beats[n - 2]) }) else { return out.concat() };
    out.iter().enumerate().map(|(i, s)| match s.as_str() {
        s if i == loud => at_vowel(s, MAIN),
        "æ" | "ɑ" => "ə".into(),
        "ɜɹ" => "əɹ".into(),
        s => s.into(),
    }).collect()
}

// ---------------------------------------------------------------- sentences

/// Words that are followed by a thing, and ones that are followed by something that's done.
const THINGS: &[&str] = &["the", "a", "an", "this", "that", "these", "those", "my", "your", "his", "her", "its", "our", "their", "no", "every", "some", "any", "new", "old", "first", "last", "next", "world"];
const DOINGS: &[&str] = &["to", "will", "would", "can", "could", "should", "may", "might", "must", "shall", "don't", "doesn't", "didn't", "won't", "can't", "i", "you", "we", "they", "let's", "please", "i'll", "you'll", "we'll", "they'll"];

/// Where a sentence ends, in signs. The model breathes there.
const STOPS: &str = ".!?…";
impl Words {
    /// A text in signs: a list for each paragraph, with its sentences.
    pub fn script(&self, text: &str) -> Vec<Vec<String>> {
        static PARTS: OnceLock<Regex> = OnceLock::new();
        let parts = PARTS.get_or_init(|| Regex::new(r"[\p{L}\p{M}]+(?:'[\p{L}\p{M}]+)*'?|\.{2,}|[;:,.!?…]|[—–]|\s-+\s|[()]").unwrap());
        text.lines().filter(|l| !l.trim().is_empty()).map(|line| {
            let line = spelled_out(line);
            let all: Vec<&str> = parts.find_iter(&line).map(|m| m.as_str().trim()).collect();
            let word = |t: &str| t.starts_with(char::is_alphabetic);
            // From the end, because how "the" is said depends on what comes after it.
            let (mut next, mut said) = (None, Vec::with_capacity(all.len()));
            for (i, t) in all.iter().enumerate().rev() {
                if !word(t) { next = None; said.push(match *t { ".." | "..." => "…".into(), "–" => "—".into(), t if t.starts_with("..") => "…".into(), t if t.starts_with('-') => "—".into(), "(" | ")" => ",".into(), t => t.to_string() }); continue }
                let before = i.checked_sub(1).map(|b| all[b].to_lowercase()).unwrap_or_default();
                let kind = if THINGS.contains(&before.as_str()) { "NOUN" } else if DOINGS.contains(&before.as_str()) { "VERB" } else { "DEFAULT" };
                let t = t.strip_suffix('\'').filter(|s| !s.ends_with('s')).unwrap_or(t);
                let s = self.say(t, Place { next, kind, before_to: all.get(i + 1).is_some_and(|n| n.eq_ignore_ascii_case("to")) });
                if let Some(c) = s.chars().find(|c| ![MAIN, SIDE].contains(c)) { next = Some(vowel(c)); }
                // The model knows the soft American t by this sign.
                said.push(s.replace('ɾ', "T").replace('ʔ', "t"));
            }
            let (mut out, mut now) = (vec![], String::new());
            for (t, s) in all.iter().zip(said.into_iter().rev()) {
                if s.is_empty() { continue }
                if word(t) { if !now.is_empty() { now.push(' '); } now += &s; continue }
                // One sign is enough, and none goes before the first word.
                if now.is_empty() || now.ends_with(|c: char| ";:,.!?…—".contains(c)) { continue }
                now += &s;
                if STOPS.contains(&s[..]) { out.push(std::mem::take(&mut now)); }
            }
            if !now.is_empty() { out.push(now); }
            out
        }).filter(|p| !p.is_empty()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_written_out() {
        for (from, to) in [
            ("7", "seven"), ("42", "forty two"), ("105", "one hundred and five"), ("1,250,000", "one million two hundred and fifty thousand"), ("3.14", "three point one four"), ("007", "zero zero seven"), ("1984", "nineteen eighty four"), ("2007", "two thousand seven"), ("2024", "twenty twenty four"), ("1905", "nineteen oh five"),
            ("$3.50", "three dollars and fifty cents"), ("$1", "one dollar"), ("£0.99", "ninety nine pence"), ("$5 million", "five million dollars"), ("$2.5bn", "two point five billion dollars"), ("9:30 a.m. today", "nine thirty ay em today"), ("at 9:30 a.m. Then", "at nine thirty ay em. Then"), ("7:05", "seven oh five"), ("3pm", "three pee em"), ("12:00", "twelve o'clock"),
            ("21st", "twenty first"), ("20th", "twentieth"), ("the 1990s", "the nineteen nineties"), ("5-10", "five to ten"), ("20 °C", "twenty degrees Celsius"), ("50%", "fifty percent"), ("60 fps", "sixty frames per second"), ("1 kg", "one kilogram"), ("-4", "minus four"), ("1080p", "ten eighty p"),
            ("Dr. Who & co", "doctor Who and co"), ("e.g. this", "for example this"), ("It ends.", "It ends."),
        ] { assert_eq!(spelled_out(from).split_whitespace().collect::<Vec<_>>().join(" "), to, "{from}"); }
    }
    /// A few words as they are in the real ones.
    fn few(british: bool) -> Words {
        let good = serde_json::json!({
            "the": "ðə", "to": { "DEFAULT": "tə", "None": "tˈu" }, "cat": "kˈæt", "watch": "wˈɑʧ", "start": "stˈɑɹt", "apple": "ˈæpᵊl", "voice": "vˈYs", "over": "ˈOvəɹ", "stop": "stˈɑp", "bake": "bˈAk", "carry": "kˈæɹi", "run": "ɹˈʌn", "you": "ju", "tube": "tˈub",
            "record": { "DEFAULT": "ɹˈɛkəɹd", "VERB": "ɹəkˈɔɹd" }, "used": { "DEFAULT": "jˈuzd", "VBD": "jˈust" }, "is": "ɪz", "kind": "kˈInd", "P": "pˈi", "D": "dˈi", "F": "ˈɛf", "I": "ˈI", "Paris": "pˈæɹəs", "one": "wˈʌn",
        });
        Words::read(good.to_string().as_bytes(), br#"{"zebra":"z\u02c8ib\u0279\u0259"}"#, british).unwrap()
    }
    fn says(w: &Words, t: &str) -> String { w.script(t).into_iter().flatten().collect::<Vec<_>>().join(" ") }
    #[test]
    fn words_are_said_as_their_neighbours_ask() {
        let w = few(false);
        assert_eq!(says(&w, "The cat is the apple."), "ðə kˈæt ɪz ði ˈæpᵊl.");
        assert_eq!(says(&w, "To record the record, to."), "tə ɹəkˈɔɹd ðə ɹˈɛkəɹd, tˈu.");
        assert_eq!(says(&w, "used to. Used."), "jˈust tˈu. jˈuzd.");
        // A capital at the start doesn't make another word, and a name is found without its own.
        assert_eq!(says(&w, "paris"), "pˈæɹəs");
        assert_eq!(says(&w, "zebra"), "zˈibɹə");
    }
    #[test]
    fn endings_follow_the_sound_before_them() {
        let w = few(false);
        for (word, said) in [("cats", "kˈæts"), ("cat's", "kˈæts"), ("watches", "wˈɑʧᵻz"), ("apples", "ˈæpᵊlz"), ("carries", "kˈæɹiz"), ("stopped", "stˈɑpt"), ("baked", "bˈAkt"), ("started", "stˈɑɹTᵻd"), ("carried", "kˈæɹid"), ("running", "ɹˈʌnɪŋ"), ("baking", "bˈAkɪŋ"), ("unkind", "ˌʌnkˈInd"), ("kindness", "kˈIndnəs"), ("voiceover", "vˈYsˌOvəɹ"), ("YouTube", "jˈutˌub"), ("PDF", "pˌidˌiˈɛf")] {
            assert_eq!(says(&w, word), said, "{word}");
        }
        assert_eq!(says(&few(true), "watches"), "wˈɑʧɪz");
    }
    #[test]
    fn a_name_nobody_knows_is_read_from_its_letters() {
        for (word, said) in [("blorp", "blˈɔɹp"), ("zane", "zˈAn"), ("knox", "nˈɑks"), ("phelan", "fˈɛlən"), ("shnitch", "ʃnˈɪʧ"), ("nation", "nˈAʃən"), ("gizmo", "ʤˈɪzmO")] { assert_eq!(guess(word), said, "{word}"); }
        // British has no r at the end of a syllable, and other vowels.
        assert_eq!(few(true).ours("blˈɔɹp"), "blˈɔːp");
        assert_eq!(few(true).ours("fˈɑks"), "fˈɒks");
        // Everybody can be said, whatever they're called.
        for odd in ["Łukasz", "Siân", "Bjørk", "Ngô", "Þór", "PDF"] { assert!(says(&few(false), &format!("the {odd}")).len() > "ðə ".len(), "{odd}"); }
    }
    #[test]
    fn a_text_is_cut_into_paragraphs_and_sentences() {
        let w = few(false);
        let all = w.script("The cat is over... Stop!  \n\n(run) the cat — run?!\n***\n");
        assert_eq!(all, [vec!["ðə kˈæt ɪz ˈOvəɹ…".to_string(), "stˈɑp!".into()], vec!["ɹˈʌn, ðə kˈæt— ɹˈʌn?".into()]]);
        assert!(w.script(" \n*** 🙂\n").is_empty());
    }
    /// DECANT_VOICE has the add-on's files.
    #[test]
    #[ignore = "needs the dictionaries"]
    fn real_sentences_are_said() {
        let dir = std::path::PathBuf::from(std::env::var_os("DECANT_VOICE").unwrap());
        for (at, british) in [("us", false), ("gb", true)] {
            let start = std::time::Instant::now();
            let w = Words::read(&std::fs::read(dir.join(format!("{at}_gold.json"))).unwrap(), &std::fs::read(dir.join(format!("{at}_silver.json"))).unwrap(), british).unwrap();
            println!("{at}: read in {:.2} s", start.elapsed().as_secs_f64());
            for t in ["Hello, and welcome to my channel! Today we're editing videos in Decant.", "I read the record yesterday, and I'd like to record it live at 9:30 a.m.", "Dr. Smith paid $3.50 for 21 apples in 1984; that's 50% more than NASA's PDF says.", "Svelte, Tauri, WiFi, YouTube, iPhone, ffmpeg and Kubernetes are words, too."] { println!("  {}", says(&w, t)); }
        }
    }
}
