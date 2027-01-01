//! Giving many files new names, worked out and checked before anything changes.

use std::os::windows::ffi::OsStrExt;
use crate::clean;
use crate::proc::{stem, Res};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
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
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Row { pub from: PathBuf, pub to: String, pub problem: Option<String> }

/// (2026-08-14, 09-30-00): when a photo was taken, or when the file was last changed.
fn when(p: &Path) -> (String, String) {
    if let Some(t) = clean::taken(p) { return (t[..10].replace(':', "-"), t[11..19].replace(':', "-")); }
    let time = std::fs::metadata(p).map(|m| m.last_write_time()).unwrap_or(0);
    let file = FILETIME { dwLowDateTime: time as u32, dwHighDateTime: (time >> 32) as u32 };
    let (mut utc, mut t) = (SYSTEMTIME::default(), SYSTEMTIME::default());
    unsafe { let _ = FileTimeToSystemTime(&file, &mut utc); let _ = SystemTimeToTzSpecificLocalTime(None, &utc, &mut t); }
    (format!("{}-{:02}-{:02}", t.wYear, t.wMonth, t.wDay), format!("{:02}-{:02}-{:02}", t.wHour, t.wMinute, t.wSecond))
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
    let first = name.split('.').next().unwrap_or("").trim().to_uppercase();
    if ["CON", "PRN", "AUX", "NUL"].contains(&first.as_str()) || (first.len() == 4 && (first.starts_with("COM") || first.starts_with("LPT")) && first.ends_with(|c: char| c.is_ascii_digit())) {
        return Some("Windows reserves this name".into());
    }
    (full.encode_utf16().count() > 250).then(|| "The name is too long".into())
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
        let to = p.extension().map_or(name.clone(), |e| format!("{name}.{}", e.to_string_lossy()));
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
pub fn apply(pairs: &[(PathBuf, PathBuf)]) -> Res {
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
        if let Err(e) = patient(|| std::fs::rename(a, b)) {
            for (a, b) in steps[..n].iter().rev() { let _ = patient(|| std::fs::rename(b, a)); }
            let who = pairs[n % pairs.len()].0.file_name().unwrap_or_default().to_string_lossy();
            return Err(format!("{who} couldn't be renamed, so all original names were restored. It may be open in another app. ({e})"));
        }
    }
    Ok(())
}
