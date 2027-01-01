//! Hidden details: what a file says about you, and a copy without it.
//!
//! Photos, videos and sound keep their exact picture and sound: only the notes around them go. HEIC and a few
//! other photo kinds can't be taken apart like that, so those become a new JPG.

use crate::formats::{self, Kind};
use crate::media::{self, Args};
use crate::proc::{ext, quiet, stem, tool, Ctx, Res, Staging};
use crate::{images, pdf};
use serde::Serialize;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Detail { pub name: String, pub value: String }

const OFFICE: &[&str] = &["docx", "xlsx", "xlsm", "pptx"];

pub fn accepted() -> Vec<&'static str> {
    let photos = ["jpg", "jpeg", "jfif", "png", "webp", "heic", "heif", "avif", "tif", "tiff"];
    let media = formats::accepted().into_iter().filter(|e| matches!(formats::kind_of(Path::new(&format!("a.{e}"))), Some(Kind::Video | Kind::Audio)));
    photos.into_iter().chain(media).chain(OFFICE.iter().copied()).chain(["pdf"]).collect()
}

fn read(p: &Path) -> Res<Vec<u8>> { std::fs::read(p).map_err(|e| format!("Couldn't read this file: {e}")) }

/// Everything worth knowing about. Empty when there's nothing.
pub fn find(src: &Path) -> Res<Vec<Detail>> {
    let mut found = Found::default();
    match (ext(src).as_str(), formats::kind_of(src)) {
        ("jpg" | "jpeg" | "jfif", _) => jpeg(&read(src)?, |marker, data| found.jpeg(marker, data)).map(|_| ())?,
        ("png", _) => png(&read(src)?, |kind, data| found.png(kind, data)).map(|_| ())?,
        ("webp", _) => webp(&read(src)?, |kind, data| found.riff(kind, data)).map(|_| ())?,
        (e, _) if OFFICE.contains(&e) => found.office(src)?,
        ("heic" | "heif" | "avif" | "tif" | "tiff", _) => {
            let all = read(src)?;
            // The notes are one block somewhere inside. TIFF files are that block.
            if let Some(i) = inside(&all) { found.exif(&all[i..], i == 0); }
            if all.windows(11).any(|w| w == b"<x:xmpmeta ") { found.add("Editing notes", "XMP"); }
        }
        (_, Some(Kind::Pdf)) => for (name, value) in pdf::details(src)? { found.add(&name, &value); },
        (_, Some(Kind::Video | Kind::Audio)) => found.media(src)?,
        _ => return Err("Decant can't read metadata from this file type.".into()),
    }
    Ok(found.0)
}

#[derive(Default)]
struct Found(Vec<Detail>);

impl Found {
    fn add(&mut self, name: &str, value: &str) {
        let value: String = value.chars().filter(|c| !c.is_control()).take(200).collect();
        let d = Detail { name: name.into(), value: value.trim().into() };
        if !d.value.is_empty() && !self.0.iter().any(|x| x.name == d.name) { self.0.push(d); }
    }
    /// `whole` when it's a TIFF photo itself, which needs many of these to be shown at all.
    fn exif(&mut self, tiff: &[u8], whole: bool) {
        let Some(t) = Tiff::open(tiff) else { return };
        let main = t.start().map(|s| t.entries(s)).unwrap_or_default();
        let (more, place) = (t.child(&main, 0x8769), t.child(&main, 0x8825));
        if let (Some(lat), Some(lon)) = (t.degrees(&place, 1, 2), t.degrees(&place, 3, 4)) { self.add("Location", &format!("{lat:.5}, {lon:.5}")); }
        let say = |list: &[Entry], tag: u16| list.iter().find(|e| e.tag == tag).and_then(|e| t.text(e));
        let camera = [say(&main, 0x010F), say(&main, 0x0110)].into_iter().flatten().collect::<Vec<_>>();
        self.add("Camera", &match &camera[..] { [make, model] if model.to_lowercase().starts_with(&make.to_lowercase()) => model.clone(), all => all.join(" ") });
        for (name, list, tag) in [
            ("Date taken", &more, 0x9003), ("Date", &main, 0x0132), ("Author", &main, 0x013B), ("Copyright", &main, 0x8298), ("Description", &main, 0x010E),
            ("Software", &main, 0x0131), ("Camera owner", &more, 0xA430), ("Serial number", &more, 0xA431), ("Lens", &more, 0xA434), ("Lens serial number", &more, 0xA435),
        ] { if let Some(v) = say(list, tag) { self.add(name, &v); } }
        // What's typed into a photo's Properties in Windows.
        for (name, tag) in [("Title", 0x9C9B), ("Comments", 0x9C9C), ("Author", 0x9C9D), ("Keywords", 0x9C9E), ("Subject", 0x9C9F)] {
            if let Some(v) = main.iter().find(|e| e.tag == tag).and_then(|e| t.wide(e)) { self.add(name, &v); }
        }
        // A small copy, which many programs forget to change when the photo is cropped.
        let second = t.start().and_then(|s| t.four(s + 2 + t.two(s)? as usize * 12)).filter(|n| *n > 0 && !whole);
        if second.is_some_and(|n| t.entries(n as usize).iter().any(|e| [0x0201, 0x0111].contains(&e.tag))) { self.preview(); }
        // Anything else that isn't only about how the picture is stored still has to go.
        const PLAIN: &[u16] = &[0x0100, 0x0101, 0x0102, 0x0103, 0x0106, 0x0112, 0x0115, 0x011A, 0x011B, 0x011C, 0x0128, 0x0213, 0x8769, 0x9000, 0x9101, 0xA000, 0xA001, 0xA002, 0xA003, 0xA005, 0xEA1C];
        let odd = |list: &[Entry]| list.iter().any(|e| !PLAIN.contains(&e.tag));
        if self.0.is_empty() && (!place.is_empty() || odd(&more) || (!whole && odd(&main))) { self.camera(); }
    }
    fn preview(&mut self) { self.add("Hidden preview", "May show parts that were cropped out"); }
    fn camera(&mut self) { self.add("Camera settings", "Exposure, lens and so on"); }
    fn jpeg(&mut self, marker: u8, data: &[u8]) {
        match marker {
            0xE0 => self.preview(),
            0xE1 if data.starts_with(b"Exif\0\0") => self.exif(&data[6..], false),
            0xE1 => self.add("Editing notes", "XMP"),
            0xED => self.add("Caption and keywords", "IPTC"),
            0xFE => self.add("Comment", &String::from_utf8_lossy(data)),
            0xD9 => self.add("Extra data after the photo", &format!("{} KB", data.len().div_ceil(1024))),
            // Where the photo came from and who changed it, as some cameras and editors sign it.
            0xEB => self.add("Editing notes", "C2PA"),
            0xEC if data.starts_with(b"Ducky") => {}
            0xE3..=0xEF => self.camera(),
            _ => {}
        }
    }
    fn png(&mut self, kind: &[u8], data: &[u8]) {
        match kind {
            b"eXIf" => self.exif(data, false),
            b"IEND" => self.jpeg(0xD9, data),
            b"tIME" => if let [a, b, month, day, ..] = data { self.add("Date", &format!("{}-{month:02}-{day:02}", u16::from_be_bytes([*a, *b]))) },
            _ => {
                let mut parts = data.splitn(2, |b| *b == 0);
                let key = String::from_utf8_lossy(parts.next().unwrap_or_default()).into_owned();
                let rest = parts.next().unwrap_or_default();
                let text = match kind {
                    b"zTXt" => unpacked(rest.get(1..).unwrap_or_default()),
                    b"iTXt" => {
                        // After two bytes about packing come the language and the name in that language.
                        let words = rest.get(2..).unwrap_or_default().splitn(3, |b| *b == 0).nth(2).unwrap_or_default();
                        if rest.first() == Some(&1) { unpacked(words) } else { words.to_vec() }
                    }
                    _ => rest.to_vec(),
                };
                if key.starts_with("XML:com.adobe") { self.add("Editing notes", "XMP") }
                else if let Some(what) = key.strip_prefix("Raw profile type ") {
                    // The notes of another kind of photo, written out as letters: a name, a length and then the notes.
                    let hex: Vec<u8> = text.split(|b| *b == b'\n').filter(|l| !l.is_empty()).skip(2).flatten().filter_map(|b| (*b as char).to_digit(16)).map(|d| d as u8).collect();
                    let notes: Vec<u8> = hex.chunks_exact(2).map(|h| h[0] << 4 | h[1]).collect();
                    let before = self.0.len();
                    self.exif(notes.strip_prefix(b"Exif\0\0").unwrap_or(&notes), false);
                    if self.0.len() == before { self.add("Editing notes", &what.to_uppercase()) }
                }
                else { self.add(&key, if text.is_empty() && !rest.is_empty() { "…".into() } else { String::from_utf8(text).unwrap_or_else(|e| e.as_bytes().iter().map(|b| *b as char).collect()) }.as_str()) }
            }
        }
    }
    fn riff(&mut self, kind: &[u8], data: &[u8]) {
        if kind == b"EXIF" { self.exif(data.strip_prefix(b"Exif\0\0").unwrap_or(data), false) } else { self.add("Editing notes", "XMP") }
    }
    fn media(&mut self, src: &Path) -> Res {
        let out = quiet(tool("ffmpeg.exe")).args(["-hide_banner", "-loglevel", "error", "-nostdin", "-i"]).arg(src).args("-map 0:v? -map 0:a? -c copy -f ffmetadata pipe:1".split(' ')).output().map_err(|e| e.to_string())?;
        let mut chapter = false;
        for l in String::from_utf8_lossy(&out.stdout).lines() {
            if l.starts_with('[') { chapter = l == "[CHAPTER]"; }
            let Some((k, v)) = l.split_once('=').filter(|_| !chapter) else { continue };
            let key = k.to_lowercase();
            // How the file is put together, which says nothing about anyone.
            if ["major_brand", "minor_version", "compatible_brands", "encoder", "vendor_id", "handler_name", "language", "duration", "bps", "timecode"].contains(&key.as_str()) || key.starts_with("number_of_") || key.starts_with("_statistics") { continue }
            let short = key.rsplit('.').next().unwrap_or(&key).replace('_', " ");
            let name = match short.as_str() { "location" | "iso6709" | "location-eng" => "Location".into(), "creation time" | "creationdate" => "Date created".into(), "make" => "Camera maker".into(), "model" => "Camera".into(), s => capital(s) };
            self.add(&name, &v.replace('\\', ""));
        }
        Ok(())
    }
    fn office(&mut self, src: &Path) -> Res {
        let mut zip = zip::ZipArchive::new(std::fs::File::open(src).map_err(|e| e.to_string())?).map_err(|_| "This file is damaged or password-protected.")?;
        for (part, tags) in [
            ("docProps/core.xml", &[("Author", "dc:creator"), ("Last saved by", "cp:lastModifiedBy"), ("Title", "dc:title"), ("Subject", "dc:subject"), ("Comments", "dc:description"), ("Keywords", "cp:keywords"), ("Date created", "dcterms:created"), ("Date modified", "dcterms:modified"), ("Last printed", "cp:lastPrinted")][..]),
            ("docProps/app.xml", &[("Company", "Company"), ("Manager", "Manager"), ("Total editing time (min)", "TotalTime")][..]),
        ] {
            let mut xml = String::new();
            if zip.by_name(part).map(|mut f| f.read_to_string(&mut xml)).is_err() { continue }
            for (name, tag) in tags {
                let v = regex::Regex::new(&format!(r"<{tag}(?:\s[^>]*)?>([^<]*)</{tag}>")).unwrap().captures(&xml).map(|c| c[1].to_string()).unwrap_or_default();
                // The plain file made by cleaning has no time in it.
                if v != "0" { self.add(name, &v.replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">")); }
            }
        }
        let mut own = String::new();
        // However short, and whatever its author called things.
        let empty = regex::Regex::new(r"^\u{feff}?\s*(<\?xml[^>]*\?>)?\s*<(\w+:)?Properties\b[^>]*(/>|>\s*</(\w+:)?Properties>)\s*$").unwrap();
        if zip.by_name("docProps/custom.xml").is_ok_and(|mut f| f.read_to_string(&mut own).is_err() || !empty.is_match(&own)) { self.add("Custom properties", "Extra fields saved in the document"); }
        if !pictures(&mut zip).is_empty() { self.add("Hidden preview", "A picture of the first page"); }
        Ok(())
    }
}

/// The parts of an Office file that are a small picture of its first page. It can be older than the page itself.
fn pictures(zip: &mut zip::ZipArchive<std::fs::File>) -> Vec<String> {
    let mut rels = String::new();
    let _ = zip.by_name("_rels/.rels").map(|mut f| f.read_to_string(&mut rels));
    let named: Vec<String> = regex::Regex::new(PICTURE).unwrap().find_iter(&rels).filter_map(|m| Some(regex::Regex::new(r#"Target\s*=\s*["']/?([^"']+)"#).unwrap().captures(m.as_str())?[1].to_lowercase())).collect();
    zip.file_names().flatten().map(Into::into).filter(|n: &String| n.to_lowercase().starts_with("docprops/thumbnail.") || named.contains(&n.to_lowercase())).collect()
}
const PICTURE: &str = r#"<(\w+:)?Relationship\s[^>]*metadata/thumbnail["'][^>]*?(/>|>\s*</(\w+:)?Relationship>)"#;

/// Squeezed text in a PNG, or as much of it as can be read.
fn unpacked(b: &[u8]) -> Vec<u8> {
    let mut out = vec![];
    let _ = flate2::read::ZlibDecoder::new(b).take(1 << 20).read_to_end(&mut out);
    out
}

fn capital(s: &str) -> String { let mut c = s.chars(); c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default() }

/// Where the notes start in a TIFF, HEIC or AVIF. Most programs put a word in front of them, but not all.
fn inside(all: &[u8]) -> Option<usize> {
    let notes = |i: usize| all.get(i..).and_then(Tiff::open).is_some_and(|t| t.start().is_some_and(|s| (8..=64).contains(&s) && t.entries(s).first().is_some_and(|e| e.tag >= 0xFE && (1..=12).contains(&e.kind))));
    if Tiff::open(all).is_some() { return Some(0) }
    all.windows(6).position(|w| w == b"Exif\0\0").map(|i| i + 6).filter(|i| notes(*i))
        .or_else(|| all.windows(4).enumerate().filter(|(_, w)| *w == b"II*\0" || *w == b"MM\0*").map(|(i, _)| i).find(|i| notes(*i)))
}

/// The block of notes cameras write, wherever this kind of photo keeps it.
pub fn notes(src: &Path) -> Option<Vec<u8>> {
    let all = std::fs::read(src).ok()?;
    let mut found = None;
    let _ = if all.starts_with(&[0xFF, 0xD8]) { jpeg(&all, |m, d| if m == 0xE1 && found.is_none() { found = d.strip_prefix(b"Exif\0\0").map(Into::into) }) }
        else if all.starts_with(b"\x89PNG") { png(&all, |k, d| if k == b"eXIf" { found = Some(d.to_vec()) }) }
        else if all.starts_with(b"RIFF") { webp(&all, |k, d| if k == b"EXIF" { found = Some(d.strip_prefix(b"Exif\0\0").unwrap_or(d).to_vec()) }) }
        else {
            return inside(&all).map(|i| all[i..].to_vec());
        };
    found
}

/// When a photo was taken, as "2026:08:14 09:30:00".
pub fn taken(src: &Path) -> Option<String> {
    let start = { let mut b = vec![]; std::fs::File::open(src).ok()?.take(4 << 20).read_to_end(&mut b).ok()?; b };
    let t = Tiff::open(&start[inside(&start)?..])?;
    let main = t.entries(t.start()?);
    let more = t.child(&main, 0x8769);
    more.iter().find(|e| e.tag == 0x9003).and_then(|e| t.text(e)).filter(|d| d.len() >= 19 && d.is_ascii())
}

// ---------------------------------------------------------------- the notes cameras write

pub struct Tiff<'a> { all: &'a [u8], little: bool }
pub struct Entry { pub tag: u16, pub kind: u16, pub count: u32, at: usize }

impl<'a> Tiff<'a> {
    pub fn open(all: &'a [u8]) -> Option<Self> {
        let little = match all.get(..4)? { [b'I', b'I', 42, 0] => true, [b'M', b'M', 0, 42] => false, _ => return None };
        Some(Tiff { all, little })
    }
    fn two(&self, at: usize) -> Option<u16> { let b = self.all.get(at..at.checked_add(2)?)?.try_into().ok()?; Some(if self.little { u16::from_le_bytes(b) } else { u16::from_be_bytes(b) }) }
    fn four(&self, at: usize) -> Option<u32> { let b = self.all.get(at..at.checked_add(4)?)?.try_into().ok()?; Some(if self.little { u32::from_le_bytes(b) } else { u32::from_be_bytes(b) }) }
    pub fn start(&self) -> Option<usize> { self.four(4).map(|v| v as usize) }
    pub fn entries(&self, at: usize) -> Vec<Entry> {
        (0..self.two(at).unwrap_or(0).min(400) as usize).filter_map(|n| {
            let e = at + 2 + n * 12;
            let (tag, kind, count) = (self.two(e)?, self.two(e + 2)?, self.four(e + 4)?);
            let size = count as usize * match kind { 3 | 8 => 2, 4 | 9 => 4, 5 | 10 => 8, _ => 1 };
            Some(Entry { tag, kind, count, at: if size > 4 { self.four(e + 8)? as usize } else { e + 8 } })
        }).collect()
    }
    /// What a note says, with its numbers the way Intel writes them.
    pub fn little(&self, e: &Entry) -> Option<Vec<u8>> {
        let (unit, each) = match e.kind { 1 | 2 | 6 | 7 => (1, 1), 3 | 8 => (2, 2), 4 | 9 => (4, 4), 5 | 10 => (4, 8), _ => return None };
        let size = (e.count as usize).checked_mul(each).filter(|s| *s > 0 && *s < 60_000)?;
        let mut b = self.all.get(e.at..e.at.checked_add(size)?)?.to_vec();
        if !self.little { b.chunks_exact_mut(unit).for_each(<[u8]>::reverse); }
        Some(b)
    }
    pub fn child(&self, list: &[Entry], tag: u16) -> Vec<Entry> { list.iter().find(|e| e.tag == tag).and_then(|e| self.four(e.at)).map(|at| self.entries(at as usize)).unwrap_or_default() }
    fn text(&self, e: &Entry) -> Option<String> {
        if e.kind != 2 { return None }
        let b = self.all.get(e.at..e.at.checked_add(e.count as usize)?)?;
        Some(String::from_utf8_lossy(b.split(|c| *c == 0).next()?).trim().to_string()).filter(|s| !s.is_empty())
    }
    /// Words the way Windows writes them, two bytes a letter.
    fn wide(&self, e: &Entry) -> Option<String> {
        let b = self.all.get(e.at..e.at.checked_add(e.count as usize)?)?;
        let words: Vec<u16> = b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|c| *c != 0).collect();
        Some(String::from_utf16_lossy(&words)).filter(|s| !s.trim().is_empty())
    }
    fn degrees(&self, list: &[Entry], side: u16, tag: u16) -> Option<f64> {
        let e = list.iter().find(|e| e.tag == tag && e.count == 3)?;
        let part = |n: usize| Some(self.four(e.at + n * 8)? as f64 / (self.four(e.at + n * 8 + 4)? as f64).max(1.0));
        let v = part(0)? + part(1)? / 60.0 + part(2)? / 3600.0;
        let s = list.iter().find(|e| e.tag == side).and_then(|e| self.text(e)).unwrap_or_default();
        Some(if s == "S" || s == "W" { -v } else { v })
    }
}

fn orientation(tiff: &[u8]) -> u16 {
    Tiff::open(tiff).and_then(|t| { let e = t.entries(t.start()?); t.two(e.iter().find(|e| e.tag == 0x0112)?.at) }).filter(|o| (2..=8).contains(o)).unwrap_or(1)
}
/// The one note that has to stay: which way up the photo goes.
fn upright(o: u16) -> Vec<u8> { [&b"II*\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0"[..], &[o as u8, 0, 0, 0, 0, 0, 0, 0]].concat() }

// ---------------------------------------------------------------- taking files apart

const DAMAGED: &str = "This photo is damaged, so it couldn't be cleaned.";

/// Returns the photo without its notes, and calls `note` with each one it leaves out.
fn jpeg(all: &[u8], mut note: impl FnMut(u8, &[u8])) -> Res<Vec<u8>> {
    if !all.starts_with(&[0xFF, 0xD8]) { return Err("This isn't really a JPG file. Its extension may be wrong.".into()); }
    let (mut out, mut i, mut turn) = (vec![0xFF, 0xD8], 2, 1);
    let mut body = vec![];
    loop {
        while all.get(i) == Some(&0xFF) && all.get(i + 1) == Some(&0xFF) { i += 1; }
        let (Some(0xFF), Some(&m)) = (all.get(i), all.get(i + 1)) else { return Err(DAMAGED.into()) };
        if m == 0xD9 {
            body.extend([0xFF, 0xD9]);
            // Phones hide a second photo or a short video after the end.
            if all.len() > i + 2 && all[i + 2..].iter().any(|b| *b != 0) { note(0xD9, &all[i + 2..]); }
            break;
        }
        let len = u16::from_be_bytes([*all.get(i + 2).ok_or(DAMAGED)?, *all.get(i + 3).ok_or(DAMAGED)?]) as usize;
        let data = all.get(i + 4..i + 2 + len).ok_or(DAMAGED)?;
        let mut end = i + 2 + len;
        if m == 0xDA {
            // The picture itself runs until the next real marker.
            while !(all.get(end).ok_or(DAMAGED)? == &0xFF && !matches!(all.get(end + 1).ok_or(DAMAGED)?, 0 | 0xD0..=0xD7 | 0xFF)) { end += 1; }
        }
        // The first block can have a small copy of the photo in it too.
        let small = data.starts_with(b"JFXX\0") || (data.starts_with(b"JFIF\0") && matches!(data.get(12..14), Some([w, h]) if *w > 0 && *h > 0));
        let keep = match m { 0xE0 => !small, 0xEE => true, 0xE2 => data.starts_with(b"ICC_PROFILE"), 0xE1..=0xEF | 0xFE => false, _ => true };
        if keep { body.extend(&all[i..end]) } else {
            if m == 0xE1 && data.starts_with(b"Exif\0\0") { turn = orientation(&data[6..]); }
            note(m, data);
        }
        i = end;
    }
    if turn != 1 {
        let small = [b"Exif\0\0", &upright(turn)[..]].concat();
        out.extend([0xFF, 0xE1]);
        out.extend((small.len() as u16 + 2).to_be_bytes());
        out.extend(small);
    }
    out.extend(body);
    Ok(out)
}

fn png(all: &[u8], mut note: impl FnMut(&[u8], &[u8])) -> Res<Vec<u8>> {
    if !all.starts_with(b"\x89PNG\r\n\x1a\n") { return Err("This isn't really a PNG file. Its extension may be wrong.".into()); }
    let (mut out, mut i) = (all[..8].to_vec(), 8);
    while i < all.len() {
        let len = u32::from_be_bytes(all.get(i..i + 4).ok_or(DAMAGED)?.try_into().unwrap()) as usize;
        let chunk = all.get(i..i.checked_add(len + 12).ok_or(DAMAGED)?).ok_or(DAMAGED)?;
        let kind = &chunk[4..8];
        if [b"tEXt", b"zTXt", b"iTXt", b"eXIf", b"tIME"].iter().any(|k| *k == kind) { note(kind, &chunk[8..8 + len]) } else { out.extend(chunk) }
        i += chunk.len();
        if kind == b"IEND" {
            if all[i..].iter().any(|b| *b != 0) { note(b"IEND", &all[i..]); }
            break
        }
    }
    Ok(out)
}

fn webp(all: &[u8], mut note: impl FnMut(&[u8], &[u8])) -> Res<Vec<u8>> {
    if all.len() < 12 || &all[..4] != b"RIFF" || &all[8..12] != b"WEBP" { return Err("This isn't really a WebP file. Its extension may be wrong.".into()); }
    let (mut out, mut i, mut flags) = (all[..12].to_vec(), 12, None);
    while i + 8 <= all.len() {
        let len = u32::from_le_bytes(all[i + 4..i + 8].try_into().unwrap()) as usize;
        let end = (i + 8 + len + len % 2).min(all.len());
        let kind = &all[i..i + 4];
        let data = all.get(i + 8..i + 8 + len).ok_or(DAMAGED)?;
        if kind == b"EXIF" || kind == b"XMP " { note(kind, data) } else {
            if kind == b"VP8X" { flags = Some(out.len() + 8); }
            out.extend(&all[i..end]);
        }
        i = end;
    }
    if let Some(f) = flags { out[f] &= !0b1100; }
    let size = (out.len() - 8) as u32;
    out[4..8].copy_from_slice(&size.to_le_bytes());
    Ok(out)
}

fn office(src: &Path, out: &Path) -> Res {
    let bad = |_| "This file is damaged or password-protected.".to_string();
    let mut from = zip::ZipArchive::new(std::fs::File::open(src).map_err(|e| e.to_string())?).map_err(bad)?;
    let mut to = zip::ZipWriter::new(std::fs::File::create(out).map_err(|e| e.to_string())?);
    let small = pictures(&mut from);
    for n in 0..from.len() {
        let f = from.by_index_raw(n).map_err(bad)?;
        let head = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#;
        let name = f.name().map_err(bad)?.to_string();
        if small.contains(&name) { continue; }
        let plain = match name.as_str() {
            "docProps/core.xml" => format!(r#"{head}<cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties"/>"#),
            "docProps/app.xml" => format!(r#"{head}<Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/extended-properties"/>"#),
            "docProps/custom.xml" => format!(r#"{head}<Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/custom-properties" xmlns:vt="http://schemas.openxmlformats.org/officeDocument/2006/docPropsVTypes"/>"#),
            // Nothing may point to a picture that isn't there.
            "_rels/.rels" if !small.is_empty() => {
                drop(f);
                let mut rels = String::new();
                from.by_index(n).map_err(bad)?.read_to_string(&mut rels).map_err(|e| e.to_string())?;
                to.start_file(name, zip::write::SimpleFileOptions::default()).map_err(|e| e.to_string())?;
                to.write_all(regex::Regex::new(PICTURE).unwrap().replace_all(&rels, "").as_bytes()).map_err(|e| e.to_string())?;
                continue
            }
            _ => { to.raw_copy_file(f).map_err(|e| e.to_string())?; continue }
        };
        drop(f);
        to.start_file(name, zip::write::SimpleFileOptions::default()).map_err(|e| e.to_string())?;
        to.write_all(plain.as_bytes()).map_err(|e| e.to_string())?;
    }
    to.finish().map_err(|e| e.to_string())?;
    Ok(())
}

/// None when there was nothing to take out. Otherwise the clean copy, and what's gone.
pub fn make(src: &Path, st: &Staging, ctx: &Ctx) -> Res<Option<(PathBuf, String)>> {
    ctx.progress(None, "Checking for metadata");
    let found = find(src)?;
    if found.is_empty() { return Ok(None); }
    let e = ext(src);
    let mut out = st.path(format!("{} (clean).{e}", stem(src)));
    let put = |out: &Path, bytes: Vec<u8>| std::fs::write(out, bytes).map_err(|e| e.to_string());
    let mut redone = None;
    match (e.as_str(), formats::kind_of(src)) {
        ("jpg" | "jpeg" | "jfif", _) => put(&out, jpeg(&read(src)?, |_, _| {})?)?,
        ("png", _) => put(&out, png(&read(src)?, |_, _| {})?)?,
        ("webp", _) => put(&out, webp(&read(src)?, |_, _| {})?)?,
        (e, _) if OFFICE.contains(&e) => office(src, &out)?,
        (_, Some(Kind::Pdf)) => put(&out, pdf::without_details(src, ctx)?)?,
        (_, Some(Kind::Image)) => {
            let p = images::load(src, st, ctx)?;
            // A JPG can't be see-through.
            let kind = if images::see_through(&p.image) { "png" } else { "jpg" };
            out = st.path(format!("{} (clean).{kind}", stem(src)));
            images::write(&p.image, &images::About { icc: p.about.icc, exif: None }, kind, 95, &out, st, ctx)?;
            redone = Some(kind.to_uppercase());
        }
        (_, kind) => {
            let info = media::probe(src)?;
            let map = if kind == Some(Kind::Audio) { "-map 0:a" } else { "-map 0:v? -map 0:a? -map 0:s?" };
            let tag = if info.video == "hevc" && ["mp4", "mov", "m4v"].contains(&e.as_str()) { "-tag:v hvc1" } else { "" };
            let a = Args::default().input(src).s(map).s("-c copy -map_metadata -1 -map_metadata:s:v -1 -map_metadata:s:a -1 -map_chapters -1 -fflags +bitexact -flags:v +bitexact -flags:a +bitexact").s(tag).one(&out);
            media::ffmpeg(a, info.duration, ctx, "Removing metadata", 0.0, 1.0)?;
        }
    }
    // Looked at again, because a copy that's only nearly clean is worse than none.
    let left = find(&out)?;
    if !left.is_empty() { return Err(format!("Couldn't remove all metadata. Still in the file: {}.", left.iter().map(|d| d.name.clone()).collect::<Vec<_>>().join(", "))); }
    let names = found.iter().take(3).map(|d| d.name.as_str()).collect::<Vec<_>>().join(", ");
    let note = match (found.len().saturating_sub(3), redone) {
        (0, None) => format!("Removed: {names}"),
        (0, Some(kind)) => format!("Removed: {names}. Saved as a new {kind}"),
        (n, None) => format!("Removed: {names} (+{n})"),
        (n, Some(kind)) => format!("Removed: {names} (+{n}). Saved as a new {kind}"),
    };
    Ok(Some((out, note)))
}
