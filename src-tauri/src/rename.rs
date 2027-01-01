//! Giving many files new names, worked out and checked before anything changes.

use std::os::windows::ffi::OsStrExt;
use crate::proc::{ext, stem, Res};
use crate::{clean, formats, outside};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use windows::Win32::Foundation::{FILETIME, SYSTEMTIME};
use windows::Win32::System::Time::{FileTimeToSystemTime, SystemTimeToTzSpecificLocalTime};

#[derive(Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Rule {
    /// Text with {name}, {number}, {date}, {time} and {folder} in it. The ending of the file always stays.
    pub pattern: String,
    pub find: String,
    pub replace: String,
    /// "", "lower", "upper" or "title".
    pub case: String,
    pub start: u32,
    /// 0 is as many as the longest number needs.
    pub digits: usize,
    /// .JPG becomes .jpg.
    #[serde(rename = "lowerExt")]
    pub lower_ext: bool,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Row { pub from: PathBuf, pub to: String, pub problem: Option<String> }

type Moment = (String, String);
/// Names are worked out again at every letter that's typed, and looking inside a few hundred photos each time is slow.
/// A file that was changed since has another date or size, so it's looked at again.
static KNOWN: Mutex<Option<HashMap<(PathBuf, u64, u64), Moment>>> = Mutex::new(None);

fn when(p: &Path) -> Moment { when_by(p, look) }
fn when_by(p: &Path, look: impl FnOnce(&Path) -> Moment) -> Moment {
    let Ok(m) = std::fs::metadata(p) else { return look(p) };
    let key = (p.to_path_buf(), m.last_write_time(), m.len());
    if let Some(t) = KNOWN.lock().unwrap().as_ref().and_then(|k| k.get(&key)) { return t.clone(); }
    let t = look(p);
    let mut known = KNOWN.lock().unwrap();
    let known = known.get_or_insert_default();
    if known.len() > 20_000 { known.clear(); }
    known.insert(key, t.clone());
    t
}

/// Only these can say when they were taken. Cameras' own raw files are written the same way, even if Decant can't open them.
fn photo(p: &Path) -> bool {
    formats::kind_of(p) == Some(formats::Kind::Image) || ["dng", "cr2", "cr3", "nef", "arw", "orf", "rw2", "pef", "srw", "raf"].contains(&ext(p).as_str())
}

/// (2026-08-14, 09-30-00): when a photo was taken, or when the file was last changed.
fn look(p: &Path) -> Moment {
    if let Some(t) = photo(p).then(|| clean::taken(p)).flatten() { return (t[..10].replace(':', "-"), t[11..19].replace(':', "-")); }
    let time = std::fs::metadata(p).map(|m| m.last_write_time()).unwrap_or(0);
    let file = FILETIME { dwLowDateTime: time as u32, dwHighDateTime: (time >> 32) as u32 };
    let (mut utc, mut t) = (SYSTEMTIME::default(), SYSTEMTIME::default());
    unsafe { let _ = FileTimeToSystemTime(&file, &mut utc); let _ = SystemTimeToTzSpecificLocalTime(None, &utc, &mut t); }
    (format!("{}-{:02}-{:02}", t.wYear, t.wMonth, t.wDay), format!("{:02}-{:02}-{:02}", t.wHour, t.wMinute, t.wSecond))
}

/// Puts files in order, for the numbers they'll get: by "name" the way Explorer does it, by "date", oldest first, or by "size", smallest first.
pub fn sort(files: &mut [PathBuf], by: &str) {
    match by {
        "date" => files.sort_by_cached_key(|p| when(p)),
        "size" => files.sort_by_cached_key(|p| std::fs::metadata(p).map(|m| m.len()).unwrap_or(0)),
        _ => files.sort_by(|a, b| outside::by_name(a, b)),
    }
}

fn title(s: &str) -> String {
    let mut fresh = true;
    s.chars().flat_map(|c| {
        let out: Vec<char> = if fresh { c.to_uppercase().collect() } else { c.to_lowercase().collect() };
        fresh = !c.is_alphanumeric() && c != '\'' && c != '’';
        out
    }).collect()
}

fn wrong(name: &str, full: &str) -> Option<String> {
    if name.trim().is_empty() { return Some("The name would be empty".into()); }
    if let Some(c) = name.chars().find(|c| r#"\/:*?"<>|"#.contains(*c) || c.is_control()) { return Some(format!("File names can't contain {c}")); }
    if reserved(name) { return Some("Windows reserves this name".into()); }
    (full.encode_utf16().count() > 250).then(|| "The name is too long".into())
}
/// Names that are a device to Windows, whatever comes after the first dot.
pub fn reserved(name: &str) -> bool {
    let first = name.split('.').next().unwrap_or("").trim().to_uppercase();
    ["CON", "PRN", "AUX", "NUL"].contains(&first.as_str()) || (first.len() == 4 && (first.starts_with("COM") || first.starts_with("LPT")) && first.ends_with(|c: char| c.is_ascii_digit()))
}

pub fn plan(files: &[PathBuf], r: &Rule) -> Vec<Row> {
    let digits = if r.digits > 0 { r.digits } else { (r.start as usize + files.len().saturating_sub(1)).to_string().len() };
    let dated = r.pattern.contains("{date}") || r.pattern.contains("{time}");
    let mut rows: Vec<Row> = files.iter().enumerate().map(|(n, p)| {
        let mut name = stem(p);
        if !r.find.is_empty() { name = name.replace(&r.find, &r.replace); }
        name = match r.case.as_str() { "lower" => name.to_lowercase(), "upper" => name.to_uppercase(), "title" => title(&name), _ => name };
        let (date, time) = if dated { when(p) } else { Default::default() };
        let folder = p.parent().and_then(|d| d.file_name()).unwrap_or_default().to_string_lossy().into_owned();
        let number = format!("{:0digits$}", r.start as usize + n);
        // Every {word} is looked at once, so a file that's called {date} stays called that.
        let mut out = String::new();
        let mut rest = r.pattern.as_str();
        while let Some(i) = rest.find('{') {
            out += &rest[..i];
            rest = &rest[i..];
            let words = [("{name}", &name), ("{number}", &number), ("{date}", &date), ("{time}", &time), ("{folder}", &folder)];
            match words.into_iter().find(|(w, _)| rest.starts_with(w)) {
                Some((w, v)) => { out += v; rest = &rest[w.len()..]; }
                None => { out.push('{'); rest = &rest[1..]; }
            }
        }
        // Windows quietly drops spaces and dots from the end, so they never go in.
        let name = (out + rest).trim().trim_end_matches(['.', ' ']).to_string();
        let to = p.extension().map_or(name.clone(), |e| { let e = e.to_string_lossy(); format!("{name}.{}", if r.lower_ext { e.to_lowercase() } else { e.into_owned() }) });
        let problem = if !p.exists() { Some("This file was moved or deleted".into()) } else { wrong(&name, &to).or_else(|| (p.with_file_name(&to).as_os_str().encode_wide().count() > 259).then(|| "The name is too long".into())) };
        Row { from: p.clone(), to, problem }
    }).collect();
    let key = |p: &Path| p.to_string_lossy().to_lowercase();
    let leaving: HashSet<String> = rows.iter().filter(|r| r.problem.is_none()).map(|r| key(&r.from)).collect();
    let mut seen = HashMap::<String, usize>::new();
    for r in &rows { *seen.entry(key(&r.from.with_file_name(&r.to))).or_default() += 1; }
    for r in rows.iter_mut().filter(|r| r.problem.is_none()) {
        let to = r.from.with_file_name(&r.to);
        if seen[&key(&to)] > 1 { r.problem = Some("Another file would get the same name".into()); }
        else if to.exists() && !leaving.contains(&key(&to)) { r.problem = Some("A file with this name already exists".into()); }
    }
    rows
}

/// Tries again for a moment while something else is reading the file: often that's Decant itself, drawing its picture or its wave.
pub fn patient<T>(mut f: impl FnMut() -> std::io::Result<T>) -> std::io::Result<T> {
    let from = std::time::Instant::now();
    loop {
        match f() {
            // 32 and 33: in use by another process.
            Err(e) if matches!(e.raw_os_error(), Some(32 | 33)) && from.elapsed().as_secs() < 4 => std::thread::sleep(std::time::Duration::from_millis(120)),
            r => return r,
        }
    }
}

/// Renames every pair, or none. They step aside first, so files can swap names with each other.
/// A clip's markers go along with it.
pub fn apply(pairs: &[(PathBuf, PathBuf)]) -> Res {
    let along = crate::record::markers::along(pairs);
    for (_, to) in pairs.iter().filter(|(_, to)| !to.exists()) {
        // Left by a clip that's gone. It would only be in the way of the ones that belong here.
        let marks = crate::record::markers::beside(to);
        if along.iter().any(|(_, t)| *t == marks) { let _ = std::fs::remove_file(marks); }
    }
    apply_by(&[pairs, &along].concat(), |a, b| patient(|| std::fs::rename(a, b)))
}
fn apply_by(pairs: &[(PathBuf, PathBuf)], mut go: impl FnMut(&Path, &Path) -> std::io::Result<()>) -> Res {
    let pairs: Vec<_> = pairs.iter().filter(|(a, b)| a != b).collect();
    let going: HashSet<String> = pairs.iter().map(|(a, _)| a.to_string_lossy().to_lowercase()).collect();
    for (a, b) in &pairs {
        if a.parent() != b.parent() { return Err("Rename only gives files new names. It doesn't move them.".into()); }
        if !a.exists() { return Err(format!("{} was moved or deleted. Nothing was renamed.", a.display())); }
        if b.exists() && !going.contains(&b.to_string_lossy().to_lowercase()) { return Err(format!("{} already exists. Nothing was renamed.", b.file_name().unwrap_or_default().to_string_lossy())); }
    }
    let aside: Vec<PathBuf> = pairs.iter().enumerate().map(|(n, (a, _))| a.with_file_name(format!(".decant-{}-{n}.renaming", std::process::id()))).collect();
    let steps: Vec<(&Path, &Path)> = pairs.iter().zip(&aside).map(|((a, _), t)| (a.as_path(), t.as_path())).chain(pairs.iter().zip(&aside).map(|((_, b), t)| (t.as_path(), b.as_path()))).collect();
    for (n, (a, b)) in steps.iter().enumerate() {
        if let Err(e) = go(a, b) {
            let name = |p: &Path| p.file_name().unwrap_or_default().to_string_lossy().into_owned();
            // The pairs that couldn't go all the way back, and where each of them is now.
            let mut stuck: Vec<(usize, &Path)> = vec![];
            for (i, (a, b)) in steps[..n].iter().enumerate().rev() {
                let pair = i % pairs.len();
                if !stuck.iter().any(|s| s.0 == pair) && go(b, a).is_err() { stuck.push((pair, b)); }
            }
            let who = name(&pairs[n % pairs.len()].0);
            if !stuck.is_empty() {
                let list = stuck.iter().rev().map(|(i, at)| format!("{} → {}", name(at), name(&pairs[*i].0))).collect::<Vec<_>>().join(", ");
                return Err(format!("{who} couldn't be renamed, and some files didn't get their old names back. Rename these yourself: {list}. ({e})"));
            }
            return Err(format!("{who} couldn't be renamed, so all original names were restored. It may be open in another app. ({e})"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_date_is_read_once_until_the_file_changes() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("a.jpg");
        std::fs::write(&p, "one").unwrap();
        let looked = std::cell::Cell::new(0);
        let ask = || when_by(&p, |_| { looked.set(looked.get() + 1); (format!("day {}", looked.get()), String::new()) }).0;
        assert_eq!((ask(), ask(), looked.get()), ("day 1".into(), "day 1".into(), 1));
        // Another size, then another date with the same size.
        std::fs::write(&p, "three").unwrap();
        assert_eq!(ask(), "day 2");
        let then = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_500_000_000);
        std::fs::File::options().write(true).open(&p).unwrap().set_modified(then).unwrap();
        assert_eq!((ask(), ask(), looked.get()), ("day 3".into(), "day 3".into(), 3));
    }

    #[test]
    fn what_could_not_be_put_back_is_named() {
        let d = tempfile::tempdir().unwrap();
        let make = |n: &str| { let p = d.path().join(n); std::fs::write(&p, n).unwrap(); p };
        let files = [make("a.txt"), make("b.txt"), make("c.txt")];
        let pairs: Vec<_> = files.iter().enumerate().map(|(i, f)| (f.clone(), d.path().join(format!("{i}.txt")))).collect();
        // The last one never gets its new name, and the second one doesn't get its old one back.
        let e = apply_by(&pairs, |a, b| if b.ends_with("2.txt") || b.ends_with("b.txt") { Err(std::io::Error::other("in use")) } else { std::fs::rename(a, b) }).unwrap_err();
        assert!(e.starts_with("c.txt couldn't be renamed") && e.contains("-1.renaming → b.txt") && !e.contains("→ a.txt"), "{e}");
        assert!(files[0].exists() && !files[1].exists() && files[2].exists());
        // It's where the message says it is.
        let at = e.split(": ").nth(1).unwrap().split(" → ").next().unwrap();
        assert_eq!(std::fs::read_to_string(d.path().join(at)).unwrap(), "b.txt");
    }

    #[test]
    fn files_are_put_in_order_and_endings_made_small() {
        let d = tempfile::tempdir().unwrap();
        let make = |n: &str, size: usize, at: u64| {
            let p = d.path().join(n);
            std::fs::write(&p, vec![b'x'; size]).unwrap();
            std::fs::File::options().write(true).open(&p).unwrap().set_modified(std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_600_000_000 + at)).unwrap();
            p
        };
        let (a, b, c) = (make("shot 10.TXT", 1, 200_000), make("shot 9.txt", 3, 400_000), make("shot 2.txt", 2, 100_000));
        let by = |how: &str| { let mut f = vec![a.clone(), b.clone(), c.clone()]; sort(&mut f, how); f };
        assert_eq!(by("name"), [c.clone(), b.clone(), a.clone()]);
        assert_eq!(by("date"), [c.clone(), a.clone(), b.clone()]);
        assert_eq!(by("size"), [a.clone(), c.clone(), b.clone()]);
        let r = plan(&[a], &Rule { pattern: "{name}".into(), lower_ext: true, ..Default::default() });
        assert_eq!((r[0].to.as_str(), &r[0].problem), ("shot 10.txt", &None));
    }
}
