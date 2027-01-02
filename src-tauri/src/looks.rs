//! Style packs: what Decant looks and sounds like, from somebody else. A .decant-look is a zip with at most six small files in it, all of them only data:
//! docs/PACKS.md. Here the zip is checked and its text handed to the page. What the text may say is up to src/look/pack.ts, which reads it into numbers,
//! colours and one outline. Nothing in a pack is ever run, or put on the page the way it came.

use crate::addons::inside;
use crate::proc::{self, Res};
use serde::Serialize;
use std::collections::BTreeMap;
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};

/// Everything that can be in one, and how large it can be.
const FILES: [(&str, u64); 6] = [("manifest.json", 8 << 10), ("look.css", 16 << 10), ("vessel.svg", 16 << 10), ("voice.json", 32 << 10), ("font.woff2", 2 << 20), ("font-license.txt", 32 << 10)];
/// A whole pack.
const MOST: u64 = 3 << 20;
const NOT: &str = "This isn't a Decant style.";

/// The ones that come with Decant. They're packs like any other, and go through the same checks when they're installed.
/// Each is a world: its drawings, layout and movement are part of the app (src/look/worlds), and the pack says which, with its colours and sounds.
struct Own { id: &'static str, files: [(&'static str, &'static str); 3] }
macro_rules! own { ($($id:literal),+) => { [$(Own { id: $id, files: [
    ("manifest.json", include_str!(concat!("../looks/", $id, "/manifest.json"))), ("look.css", include_str!(concat!("../looks/", $id, "/look.css"))), ("voice.json", include_str!(concat!("../looks/", $id, "/voice.json"))),
] }),+] } }
const OWN: &[Own] = &own!("sakura", "ocean", "parchment", "stained", "atlas", "comic", "metro", "deco", "campfire", "polar", "e-ink", "decord");
/// These came with 0.8 and have made way for better ones. Nobody else's could have had their names, so what's left of them is Decant's to clear away.
const RETIRED: [&str; 2] = ["blueprint", "crt-terminal"];

/// A pack as the page gets it: its text, and whether there are letters to fetch.
#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Pack { id: String, /** Comes with Decant. */ own: bool, installed: bool, bytes: u64, font: bool, text: BTreeMap<String, String> }

/// Small letters, digits and dashes, so it's also a fine name for a file.
fn named(id: &str) -> bool { (2..=32).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-') && !id.starts_with('-') }
fn place(home: &Path, id: &str) -> Res<PathBuf> { if named(id) { Ok(home.join(format!("pack-{id}.decant-look"))) } else { Err(NOT.into()) } }

/// What's in a pack, if all of it may be there.
fn open(bytes: &[u8]) -> Res<BTreeMap<String, Vec<u8>>> {
    if bytes.len() as u64 > MOST { return Err("This style is too large. A style can be up to 3 MB.".into()) }
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|_| NOT)?;
    let mut got = BTreeMap::new();
    for i in 0..zip.len() {
        let f = zip.by_index(i).map_err(|_| NOT)?;
        let name = f.name().map(|n| n.to_string()).unwrap_or_default();
        if !inside(&name) || name.split('/').any(|p| p == "..") || f.is_symlink() { return Err("This style tries to put files outside its own folder, so it wasn't used.".into()) }
        let Some(&(known, most)) = FILES.iter().find(|(n, _)| *n == name) else { return Err(format!("This style has a file in it that doesn't belong there: {}", name.chars().filter(|c| !c.is_control()).take(40).collect::<String>())) };
        // What it says about its own size can be a lie, so no more than it may have is ever read.
        let mut data = vec![];
        f.take(most + 1).read_to_end(&mut data).map_err(|_| NOT)?;
        if data.len() as u64 > most { return Err(format!("{known} in this style is too large.")) }
        if got.insert(known.to_string(), data).is_some() { return Err(NOT.into()) }
    }
    if !got.contains_key("manifest.json") { return Err(NOT.into()) }
    for (name, data) in &got { if name == "font.woff2" { if !data.starts_with(b"wOF2") { return Err("The font in this style isn't a WOFF2 font.".into()) } } else { plain(name, data)?; } }
    if got.contains_key("font.woff2") && !got.get("font-license.txt").is_some_and(|l| String::from_utf8_lossy(l).to_uppercase().contains("SIL OPEN FONT LICENSE")) {
        return Err("The font in this style needs its licence beside it, and only the SIL Open Font License will do.".into())
    }
    Ok(got)
}
/// Text that couldn't run or fetch anything even if it were put on a page. It never is, but two locks are better than one.
fn plain(name: &str, data: &[u8]) -> Res {
    let text = std::str::from_utf8(data).map_err(|_| NOT)?;
    if text.contains('\0') { return Err(NOT.into()) }
    if name == "font-license.txt" { return Ok(()) }
    let low = text.to_lowercase().replace("http://www.w3.org/2000/svg", "");
    let bad = ["<script", "javascript:", "@import", "url(", "expression(", "://", "<foreignobject", "<!entity", "<!doctype", "data:"].into_iter().find(|b| low.contains(b));
    match bad { Some(b) => Err(format!("{name} in this style has something in it that isn't allowed: {b}")), None => Ok(()) }
}
fn pack(own: bool, installed: bool, bytes: u64, got: BTreeMap<String, Vec<u8>>) -> Res<Pack> {
    let font = got.contains_key("font.woff2");
    let text: BTreeMap<_, _> = got.into_iter().filter(|(n, _)| n != "font.woff2" && n != "font-license.txt").map(|(n, d)| (n, String::from_utf8_lossy(&d).into_owned())).collect();
    let id = serde_json::from_str::<serde_json::Value>(&text["manifest.json"]).ok().and_then(|m| m["id"].as_str().map(str::to_string)).filter(|id| named(id)).ok_or(NOT)?;
    Ok(Pack { id, own, installed, bytes, font, text })
}
fn load(file: &Path) -> Res<(Vec<u8>, BTreeMap<String, Vec<u8>>)> {
    if std::fs::metadata(file).map_err(|_| "This file was moved or deleted.")?.len() > MOST { return Err("This style is too large. A style can be up to 3 MB.".into()) }
    let bytes = std::fs::read(file).map_err(|e| e.to_string())?;
    open(&bytes).map(|got| (bytes, got))
}

/// Every pack there is: the ones that come with Decant, installed or not, and the ones somebody added. One that can't be read any more isn't listed.
pub fn all(home: &Path) -> Vec<Pack> {
    // Decant's own are always read from the app, so they get better when it does. The file only says that somebody wants to have it.
    let mut list: Vec<Pack> = OWN.iter().filter_map(|o| {
        let here = place(home, o.id).is_ok_and(|f| f.is_file());
        pack(true, here, o.files.iter().map(|(_, t)| t.len() as u64).sum(), o.files.iter().map(|(n, t)| (n.to_string(), t.as_bytes().to_vec())).collect()).ok()
    }).collect();
    for id in RETIRED { let _ = remove(home, id); }
    let mut more: Vec<Pack> = std::fs::read_dir(home).into_iter().flatten().flatten().filter_map(|e| {
        let id = e.file_name().to_str()?.strip_prefix("pack-")?.strip_suffix(".decant-look")?.to_string();
        if OWN.iter().any(|o| o.id == id) { return None }
        let (b, got) = load(&e.path()).ok()?;
        pack(false, true, b.len() as u64, got).ok().filter(|p| p.id == id)
    }).collect();
    more.sort_by(|a, b| a.id.cmp(&b.id));
    list.extend(more);
    list
}
/// Looks into a file somebody chose. Nothing is kept.
pub fn peek(file: &Path) -> Res<Pack> {
    if proc::ext(file) != "decant-look" { return Err(NOT.into()) }
    let (b, got) = load(file)?;
    let p = pack(false, false, b.len() as u64, got)?;
    if OWN.iter().any(|o| o.id == p.id) || RETIRED.contains(&p.id.as_str()) { return Err("This style has the same id as one that comes with Decant.".into()) }
    Ok(p)
}
/// Keeps a pack: one of Decant's own by its id, or a file as it came. One with the same id makes way for it.
pub fn install(home: &Path, id: Option<&str>, file: Option<&Path>) -> Res<String> {
    let (id, bytes) = match (id, file) {
        (Some(id), None) => { let o = OWN.iter().find(|o| o.id == id).ok_or(NOT)?; (o.id.to_string(), bundle(&o.files)?) }
        (None, Some(f)) => { let p = peek(f)?; (p.id, std::fs::read(f).map_err(|e| e.to_string())?) }
        _ => return Err(NOT.into()),
    };
    // The file may have changed since it was looked at, and Decant's own are checked like anybody else's.
    if pack(false, true, 0, open(&bytes)?)?.id != id { return Err(NOT.into()) }
    std::fs::create_dir_all(home).map_err(|e| e.to_string())?;
    let mut new = tempfile::NamedTempFile::new_in(home).map_err(|e| e.to_string())?;
    new.write_all(&bytes).map_err(|e| e.to_string())?;
    new.persist(place(home, &id)?).map_err(|e| e.error.to_string())?;
    Ok(id)
}
pub fn remove(home: &Path, id: &str) -> Res {
    match std::fs::remove_file(place(home, id)?) { Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()), _ => Ok(()) }
}
pub fn font(home: &Path, id: &str) -> Res<Vec<u8>> { load(&place(home, id)?)?.1.remove("font.woff2").ok_or_else(|| NOT.into()) }
fn bundle(files: &[(&str, &str)]) -> Res<Vec<u8>> {
    let mut zip = zip::ZipWriter::new(Cursor::new(vec![]));
    for (name, text) in files {
        zip.start_file(*name, zip::write::SimpleFileOptions::default()).map_err(|e| e.to_string())?;
        zip.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
    }
    Ok(zip.finish().map_err(|e| e.to_string())?.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;
    const M: &str = r#"{ "id": "mine" }"#;
    fn zipped(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut zip = zip::ZipWriter::new(Cursor::new(vec![]));
        for (n, d) in files { zip.start_file(*n, zip::write::SimpleFileOptions::default()).unwrap(); zip.write_all(d).unwrap(); }
        zip.finish().unwrap().into_inner()
    }
    fn refused(files: &[(&str, &[u8])]) -> String { open(&zipped(files)).unwrap_err() }

    #[test]
    fn decants_own_are_installed_listed_and_removed() {
        let d = tempfile::tempdir().unwrap();
        let home = d.path().join("looks");
        let before = all(&home);
        assert!(before.len() == OWN.len() && before.iter().all(|p| p.own && !p.installed));
        for o in OWN { assert_eq!(install(&home, Some(o.id), None).unwrap(), o.id); }
        let now = all(&home);
        assert!(now.iter().all(|p| p.own && p.installed && p.bytes > 0));
        // What comes out of the zip is what went in.
        for p in &before { let (_, got) = load(&place(&home, &p.id).unwrap()).unwrap(); assert_eq!(pack(true, false, p.bytes, got).unwrap().text, p.text, "{}", p.id); }
        remove(&home, "ocean").unwrap();
        remove(&home, "ocean").unwrap();
        assert!(!all(&home).iter().find(|p| p.id == "ocean").unwrap().installed);
        assert!(install(&home, Some("nobody"), None).is_err());
    }
    #[test]
    fn what_an_older_version_left_behind_is_brought_up_to_date() {
        let d = tempfile::tempdir().unwrap();
        // E-Ink was another look before, and the other two are no longer there at all.
        for id in ["e-ink", "blueprint", "crt-terminal"] { std::fs::write(d.path().join(format!("pack-{id}.decant-look")), zipped(&[("manifest.json", format!(r#"{{ "id": "{id}", "base": "plain" }}"#).as_bytes())])).unwrap(); }
        let now = all(d.path());
        assert_eq!(now.len(), OWN.len());
        let ink = now.iter().find(|p| p.id == "e-ink").unwrap();
        assert!(ink.installed && ink.text["manifest.json"].contains("\"eink\""));
        for id in RETIRED { assert!(!place(d.path(), id).unwrap().exists() && install(d.path(), Some(id), None).is_err()); }
    }
    #[test]
    fn a_pack_from_a_file_is_kept_as_it_came() {
        let d = tempfile::tempdir().unwrap();
        let (home, file) = (d.path().join("looks"), d.path().join("a é.decant-look"));
        let font: &[u8] = b"wOF2 and so on";
        std::fs::write(&file, zipped(&[("manifest.json", M.as_bytes()), ("look.css", b":root { --bg: #fff }"), ("font.woff2", font), ("font-license.txt", b"This is under the SIL Open Font License, Version 1.1.")])).unwrap();
        let p = peek(&file).unwrap();
        assert_eq!((p.id.as_str(), p.own, p.installed, p.font), ("mine", false, false, true));
        assert!(!home.exists());
        assert_eq!(install(&home, None, Some(&file)).unwrap(), "mine");
        assert_eq!(font, super::font(&home, "mine").unwrap());
        assert_eq!(all(&home).last().unwrap().id, "mine");
        // One that was damaged later is as good as gone, and takes nothing else with it.
        std::fs::write(home.join("pack-mine.decant-look"), b"PK").unwrap();
        assert_eq!(all(&home).len(), OWN.len());
        // It can't pass for one of Decant's own, or be another kind of file.
        std::fs::write(&file, zipped(&[("manifest.json", br#"{ "id": "sakura" }"#)])).unwrap();
        assert!(peek(&file).unwrap_err().contains("same id"));
        std::fs::write(&file, zipped(&[("manifest.json", br#"{ "id": "blueprint" }"#)])).unwrap();
        assert!(peek(&file).unwrap_err().contains("same id"));
        assert!(peek(&d.path().join("a.zip")).is_err());
    }
    #[test]
    fn nothing_gets_out_of_its_folder() {
        for bad in ["../evil.css", "..\\evil.css", "/etc/x", "C:/x.css", "a/../../x", "looks/../manifest.json", "a//b", "look.css.", "//server/x"] {
            assert!(refused(&[("manifest.json", M.as_bytes()), (bad, b"x")]).contains("outside its own folder"), "{bad}");
        }
        for id in ["..", "a/b", "a\\b", "", "x", "Mine", "-a", "con.txt", &"a".repeat(33)] { assert!(place(Path::new("x"), id).is_err(), "{id}"); }
        let mut zip = zip::ZipWriter::new(Cursor::new(vec![]));
        zip.add_symlink("look.css", "../../secret", zip::write::SimpleFileOptions::default()).unwrap();
        assert!(open(&zip.finish().unwrap().into_inner()).unwrap_err().contains("outside its own folder"));
    }
    #[test]
    fn only_what_belongs_there_and_only_so_much_of_it() {
        for bad in ["run.js", "index.html", "font.ttf", "sub/look.css", "manifest.json.exe", "LOOK.CSS"] { assert!(refused(&[("manifest.json", M.as_bytes()), (bad, b"x")]).contains("doesn't belong"), "{bad}"); }
        assert!(refused(&[("look.css", b"x")]).contains("isn't a Decant style"));
        // Nothing but spaces, so it's tiny until it's unpacked.
        assert!(refused(&[("manifest.json", M.as_bytes()), ("look.css", &vec![b' '; 40 << 20])]).contains("too large"));
        assert!(open(&vec![0; MOST as usize + 1]).unwrap_err().contains("up to 3 MB"));
        assert!(open(b"not a zip").is_err());
        assert!(refused(&[("manifest.json", b"\xff\xfe")]).contains("isn't a Decant style"));
        assert!(pack(false, false, 0, open(&zipped(&[("manifest.json", b"[]")])).unwrap()).is_err());
    }
    #[test]
    fn nothing_that_could_run_or_fetch_gets_in() {
        for (name, bad) in [
            ("vessel.svg", "<svg><script>alert(1)</script></svg>"), ("vessel.svg", "<svg><SCRIPT/></svg>"), ("vessel.svg", "<a href='JavaScript:x'/>"), ("vessel.svg", "<!DOCTYPE svg [<!ENTITY x SYSTEM 'f'>]>"), ("vessel.svg", "<svg><foreignObject/></svg>"),
            ("look.css", ":root { --bg: url(https://example.com/x) }"), ("look.css", ":root { --bg: URL( 'x' ) }"), ("look.css", "@import 'x.css';"), ("look.css", ":root { --x: http://example.com }"), ("look.css", ":root { --bg: data:x }"),
            ("voice.json", r#"{ "press": "https://example.com/a.mp3" }"#), ("manifest.json", r#"{ "id": "mine", "about": "see https://example.com" }"#),
        ] {
            let files: Vec<(&str, &[u8])> = if name == "manifest.json" { vec![(name, bad.as_bytes())] } else { vec![("manifest.json", M.as_bytes()), (name, bad.as_bytes())] };
            assert!(refused(&files).contains("isn't allowed"), "{bad}");
        }
        // The address every SVG starts with is only a name.
        assert!(open(&zipped(&[("manifest.json", M.as_bytes()), ("vessel.svg", br#"<svg xmlns="http://www.w3.org/2000/svg"/>"#)])).is_ok());
    }
    #[test]
    fn a_font_is_a_font_and_brings_its_licence() {
        let ofl: &[u8] = b"SIL OPEN FONT LICENSE Version 1.1";
        assert!(refused(&[("manifest.json", M.as_bytes()), ("font.woff2", b"MZ"), ("font-license.txt", ofl)]).contains("WOFF2"));
        assert!(refused(&[("manifest.json", M.as_bytes()), ("font.woff2", b"wOF2")]).contains("licence"));
        assert!(refused(&[("manifest.json", M.as_bytes()), ("font.woff2", b"wOF2"), ("font-license.txt", b"All rights reserved")]).contains("licence"));
    }
}
