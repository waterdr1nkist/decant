//! What a new file takes over from the old one: when, where and with what a photo was taken, its colours, and the file's dates.
//!
//! The notes are written again from a short list instead of copied whole. So the small picture inside them never comes
//! along (it still shows what was cropped away), and neither does which way up the photo goes, which is already done.

use crate::clean::{self, Entry, Tiff};
use crate::proc::Res;
use image::DynamicImage;
use moxcms::{ColorProfile, DataColorSpace, Layout, TransformOptions};
use std::os::windows::fs::FileTimesExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

const NOTHING: u8 = 0;
const NO_PLACE: u8 = 1;
const ALL: u8 = 2;
// For jobs that don't say themselves: ones from History, made before they did.
static NOTES: AtomicU8 = AtomicU8::new(NO_PLACE);
static DATES: AtomicBool = AtomicBool::new(false);

/// `notes` is "all", "noPlace" or "none".
pub fn prefer(notes: &str, dates: bool) {
    NOTES.store(match notes { "all" => ALL, "none" => NOTHING, _ => NO_PLACE }, Ordering::Relaxed);
    DATES.store(dates, Ordering::Relaxed);
}

/// What one job takes over. It's settled when the job is lined up, so changing the setting afterwards doesn't change it.
#[derive(serde::Deserialize, Clone, Copy, Default, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Keep { pub photo_info: Option<Info>, pub keep_dates: Option<bool> }
#[derive(serde::Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum Info { All, NoPlace, None }

/// The notes of a photo, ready to go into a new one.
pub fn notes(src: &Path, keep: Keep) -> Option<Vec<u8>> {
    let want = match keep.photo_info { Some(Info::All) => ALL, Some(Info::NoPlace) => NO_PLACE, Some(Info::None) => NOTHING, None => NOTES.load(Ordering::Relaxed) };
    if want == NOTHING { return None }
    rewrite(&clean::notes(src)?, want == ALL)
}

/// Title, maker, model, software, date, author, copyright, and what Windows Explorer adds.
const MAIN: &[u16] = &[0x010E, 0x010F, 0x0110, 0x0131, 0x0132, 0x013B, 0x8298, 0x9C9B, 0x9C9C, 0x9C9D, 0x9C9E, 0x9C9F];
/// How it was taken. Not the maker's own block, because nobody else knows what's in it.
fn about_shot(tag: u16) -> bool {
    matches!(tag, 0x829A | 0x829D | 0x8822 | 0x8827 | 0x8830 | 0x9000 | 0x9003 | 0x9004 | 0x9010..=0x9012 | 0x9201..=0x920A | 0x9290..=0x9292 | 0xA402..=0xA406 | 0xA430..=0xA435)
}

type Note = (u16, u16, u32, Vec<u8>);

pub fn rewrite(old: &[u8], place: bool) -> Option<Vec<u8>> {
    let t = Tiff::open(old)?;
    let main = t.entries(t.start()?);
    let take = |list: &[Entry], keep: &dyn Fn(u16) -> bool| {
        let mut out: Vec<Note> = list.iter().filter(|e| keep(e.tag)).filter_map(|e| Some((e.tag, e.kind, e.count, t.little(e)?))).collect();
        out.sort_by_key(|n| n.0);
        out.dedup_by_key(|n| n.0);
        out
    };
    let mut first = take(&main, &|tag| MAIN.contains(&tag));
    let shot = take(&t.child(&main, 0x8769), &about_shot);
    let gps = if place { take(&t.child(&main, 0x8825), &|tag| tag <= 0x1F) } else { vec![] };
    if first.is_empty() && shot.is_empty() && gps.is_empty() { return None }

    let size = |list: &[Note]| 6 + list.iter().map(|n| 12 + if n.3.len() > 4 { n.3.len().next_multiple_of(2) } else { 0 }).sum::<usize>();
    let children = [(0x8769, &shot), (0x8825, &gps)];
    let mut at = 8 + size(&first) + 12 * children.iter().filter(|c| !c.1.is_empty()).count();
    for (tag, list) in children {
        if list.is_empty() { continue }
        first.push((tag, 4, 1, (at as u32).to_le_bytes().to_vec()));
        at += size(list);
    }
    first.sort_by_key(|n| n.0);

    let mut out = b"II*\0\x08\0\0\0".to_vec();
    for list in [&first, &shot, &gps].into_iter().filter(|l| !l.is_empty()) {
        out.extend((list.len() as u16).to_le_bytes());
        let mut far = vec![];
        let data_at = out.len() + list.len() * 12 + 4;
        for (tag, kind, count, data) in list {
            out.extend(tag.to_le_bytes());
            out.extend(kind.to_le_bytes());
            out.extend(count.to_le_bytes());
            if data.len() > 4 {
                out.extend(((data_at + far.len()) as u32).to_le_bytes());
                far.extend(data);
                if far.len() % 2 == 1 { far.push(0); }
            } else {
                out.extend(data);
                out.extend(&[0; 4][data.len()..]);
            }
        }
        out.extend([0; 4]);
        out.extend(far);
    }
    // All of it has to fit in one segment of a JPG.
    (out.len() < 65_000).then_some(out)
}

/// Whether a picture saved with these kinds of pixels can carry this profile. A wrong one would change its colours.
pub fn fits(icc: &[u8], grey: bool) -> bool { icc.get(16..20) == Some(if grey { b"GRAY" } else { b"RGB " }) }

/// Turns wide colours into the ones every program assumes, for formats that can't say which they use.
pub fn plain_colours(img: &DynamicImage, icc: Option<&[u8]>) -> Option<DynamicImage> {
    let from = ColorProfile::new_from_slice(icc?).ok().filter(|p| p.color_space == DataColorSpace::Rgb)?;
    let src = img.to_rgba8();
    let mut dst = image::RgbaImage::new(src.width(), src.height());
    let change = from.create_transform_8bit(Layout::Rgba, &ColorProfile::new_srgb(), Layout::Rgba, TransformOptions::default()).ok()?;
    change.transform(src.as_raw(), &mut dst).ok()?;
    let out = DynamicImage::ImageRgba8(dst);
    Some(if img.color().has_alpha() { out } else { out.to_rgb8().into() })
}

/// Puts the colour profile and the notes into a WebP that has neither.
pub fn into_webp(all: &[u8], w: u32, h: u32, icc: Option<&[u8]>, exif: Option<&[u8]>) -> Option<Vec<u8>> {
    if all.get(..4)? != b"RIFF" || all.get(8..12)? != b"WEBP" || (icc.is_none() && exif.is_none()) { return None }
    let chunk = |out: &mut Vec<u8>, name: &[u8; 4], data: &[u8]| {
        out.extend(name);
        out.extend((data.len() as u32).to_le_bytes());
        out.extend(data);
        if data.len() % 2 == 1 { out.push(0); }
    };
    let (mut body, mut i, mut flags) = (vec![], 12, 0u8);
    while i + 8 <= all.len() {
        let len = u32::from_le_bytes(all[i + 4..i + 8].try_into().ok()?) as usize;
        let data = all.get(i + 8..i + 8 + len)?;
        match &all[i..i + 4] {
            b"VP8X" => flags |= *data.first()?,
            b"ICCP" | b"EXIF" => {}
            name => {
                if name == b"ALPH" || name == b"VP8L" && data.get(4)? & 0x10 != 0 { flags |= 0x10; }
                chunk(&mut body, name.try_into().ok()?, data);
            }
        }
        i += 8 + len.next_multiple_of(2);
    }
    flags = flags & !0x28 | if icc.is_some() { 0x20 } else { 0 } | if exif.is_some() { 0x08 } else { 0 };
    let mut out = b"RIFF\0\0\0\0WEBP".to_vec();
    let side = |n: u32| (n - 1).to_le_bytes();
    let ([a, b, c, _], [d, e, f, _]) = (side(w.max(1)), side(h.max(1)));
    chunk(&mut out, b"VP8X", &[flags, 0, 0, 0, a, b, c, d, e, f]);
    if let Some(p) = icc { chunk(&mut out, b"ICCP", p); }
    out.extend(body);
    if let Some(n) = exif { chunk(&mut out, b"EXIF", n); }
    let size = (out.len() - 8) as u32;
    out[4..8].copy_from_slice(&size.to_le_bytes());
    Some(out)
}

/// Gives the new files the dates of the old one, if that's switched on. Not worth failing a finished job over.
pub fn dates(src: &Path, made: &[PathBuf], keep: Keep) {
    if keep.keep_dates.unwrap_or_else(|| DATES.load(Ordering::Relaxed)) { let _ = copy_dates(src, made); }
}
pub fn copy_dates(src: &Path, made: &[PathBuf]) -> Res {
    let m = std::fs::metadata(src).map_err(|e| e.to_string())?;
    let (Ok(changed), Ok(created)) = (m.modified(), m.created()) else { return Ok(()) };
    for p in made {
        let f = std::fs::OpenOptions::new().write(true).open(p).map_err(|e| e.to_string())?;
        f.set_times(std::fs::FileTimes::new().set_modified(changed).set_created(created)).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Whether a picture moves. Most formats can only keep its first frame.
pub fn moves(src: &Path) -> bool {
    let Ok(all) = std::fs::read(src) else { return false };
    let early = &all[..all.len().min(4096)];
    if all.starts_with(b"GIF8") {
        use image::AnimationDecoder;
        return image::codecs::gif::GifDecoder::new(std::io::Cursor::new(&all)).is_ok_and(|d| d.into_frames().take(2).filter(|f| f.is_ok()).count() == 2);
    }
    all.starts_with(b"\x89PNG") && early.windows(4).any(|w| w == b"acTL") || all.starts_with(b"RIFF") && early.windows(4).any(|w| w == b"ANIM")
}
