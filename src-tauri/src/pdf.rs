//! PDF reading and editing, on top of PDFium.
//!
//! The window works in fractions of the page as displayed: (0,0) is the top left corner and
//! (1,1) the bottom right. `Space` turns those into PDF points and back, including for pages
//! that are rotated or cropped.

use crate::docs::escape;
use crate::media::{Compress, Shrunk};
use crate::ocr;
use crate::proc::{quiet, run_with, tool, unique, Ctx, Res, Staging, CANCELLED};
use image::DynamicImage;
use pdfium_render::prelude::*;
use regex::{Regex, RegexBuilder};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::ffi::{c_int, c_ulong, c_void};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

fn lib() -> Res<&'static Pdfium> {
    static LIB: OnceLock<Result<Pdfium, String>> = OnceLock::new();
    LIB.get_or_init(|| Pdfium::bind_to_library(tool("pdfium.dll")).map(Pdfium::new).map_err(|e| format!("The PDF engine didn't load: {e:?}")))
        .as_ref().map_err(Clone::clone)
}

fn oops(e: PdfiumError) -> String {
    match e {
        PdfiumError::PdfiumLibraryInternalError(PdfiumInternalError::PasswordError) => NEEDS_PASSWORD.into(),
        PdfiumError::PdfiumLibraryInternalError(PdfiumInternalError::FormatError) => "This file is damaged or isn't a PDF.".into(),
        PdfiumError::PdfiumLibraryInternalError(PdfiumInternalError::SecurityError) => "This PDF uses a type of encryption Decant can't open.".into(),
        e => format!("The PDF engine reported a problem: {e:?}"),
    }
}
pub const NEEDS_PASSWORD: &str = "needs-password";

fn open(path: &Path, password: Option<&str>) -> Res<PdfDocument<'static>> {
    let bytes = std::fs::read(path).map_err(|e| format!("Couldn't open {}: {e}", path.display()))?;
    lib()?.load_pdf_from_byte_vec(bytes, password).map_err(oops)
}

fn pt(v: f32) -> PdfPoints { PdfPoints::new(v) }
fn rect(l: f32, b: f32, r: f32, t: f32) -> PdfRect { PdfRect::new(pt(b), pt(l), pt(t), pt(r)) }

// ------------------------------------------------------------- conversions

pub fn from_images(images: impl IntoIterator<Item = Res<DynamicImage>>, out: &Path) -> Res {
    let mut doc = lib()?.create_new_pdf().map_err(oops)?;
    for img in images { add_photo(&mut doc, &img?)?; }
    std::fs::write(out, doc.save_to_bytes().map_err(oops)?).map_err(|e| e.to_string())
}

fn add_photo(doc: &mut PdfDocument<'static>, img: &DynamicImage) -> Res {
    // 150 pixels per inch, shrunk to fit A4 or grown to nothing: small images stay small.
    let (w, h) = (img.width() as f32 * 72.0 / 150.0, img.height() as f32 * 72.0 / 150.0);
    let (max_w, max_h) = if w > h { (842.0, 595.0) } else { (595.0, 842.0) };
    let k = (max_w / w).min(max_h / h).min(1.0);
    let (w, h) = ((w * k).max(3.0), (h * k).max(3.0));
    let object = image_object(doc, img, w, h)?;
    let mut page = doc.pages_mut().create_page_at_end(PdfPagePaperSize::Custom(pt(w), pt(h))).map_err(oops)?;
    page.objects_mut().add_image_object(object).map_err(oops)?;
    Ok(())
}

/// Photos go in as JPEG to keep files small; anything with transparency goes in as it is.
fn image_object(doc: &PdfDocument<'static>, img: &DynamicImage, w: f32, h: f32) -> Res<PdfPageImageObject<'static>> {
    let mut object = if img.color().has_alpha() {
        PdfPageImageObject::new(doc, img)
    } else {
        let mut jpg = std::io::Cursor::new(vec![]);
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpg, 90).encode_image(&img.to_rgb8()).map_err(|e| e.to_string())?;
        jpg.set_position(0);
        PdfPageImageObject::new_from_jpeg_reader(doc, jpg)
    }.map_err(oops)?;
    object.scale(w, h).map_err(oops)?;
    Ok(object)
}

fn render(page: &PdfPage, width: u32) -> Res<DynamicImage> {
    let config = PdfRenderConfig::new().set_target_width(width as Pixels).set_maximum_height(12000).render_form_data(true);
    page.render_with_config(&config).and_then(|b| b.as_image()).map_err(oops)
}

pub fn first_page(src: &Path, width: u32) -> Res<DynamicImage> {
    let doc = open(src, None)?;
    let page = doc.pages().get(0).map_err(oops)?;
    render(&page, width)
}

pub fn to_images(src: &Path, target: &str, quality: u8, dir: &Path, name: &str, ctx: &Ctx) -> Res<Vec<PathBuf>> {
    let doc = open(src, None).map_err(locked)?;
    let n = doc.pages().len();
    let digits = n.to_string().len();
    let mut made = vec![];
    for i in 0..n {
        ctx.check()?;
        ctx.progress(i as f32 / n as f32, &format!("Page {} of {n}", i + 1));
        let page = doc.pages().get(i).map_err(oops)?;
        let img = render(&page, (page.width().value * 200.0 / 72.0).clamp(32.0, 8000.0) as u32)?;
        let out = dir.join(if n == 1 { format!("{name}.{target}") } else { format!("{name} - page {:0digits$}.{target}", i + 1) });
        if target == "jpg" {
            let f = std::fs::File::create(&out).map_err(|e| e.to_string())?;
            image::codecs::jpeg::JpegEncoder::new_with_quality(std::io::BufWriter::new(f), quality).encode_image(&img.to_rgb8())
        } else {
            img.to_rgb8().save(&out)
        }.map_err(|e| e.to_string())?;
        made.push(out);
    }
    Ok(made)
}

fn locked(e: String) -> String {
    if e == NEEDS_PASSWORD { "This PDF is password-protected. Remove the password in Edit PDF first.".into() } else { e }
}

const NO_TEXT: &str = "No text found in this PDF, even with OCR.";

pub fn plain_text(src: &Path, ctx: &Ctx) -> Res<String> {
    let doc = open(src, None).map_err(locked)?;
    let mut all = String::new();
    for page in doc.pages().iter() {
        ctx.check()?;
        let text = page.text().map_err(oops)?.all();
        if text.trim().is_empty() {
            ctx.progress(None, "Recognising text (OCR)");
            for l in ocr::read(&scan(&page)?)? { all += &l.text; all += "\r\n"; }
        } else {
            all += text.trim_end();
        }
        all += "\r\n\r\n";
    }
    if all.trim().is_empty() { Err(NO_TEXT.into()) } else { Ok(all) }
}

struct Line { text: String, size: f32, bold: bool, left: f32, right: f32, top: f32, bottom: f32 }

fn lines_of(page: &PdfPage) -> Res<Vec<Line>> {
    let text = page.text().map_err(oops)?;
    let mut lines: Vec<Line> = vec![];
    let mut fresh = true;
    for c in text.chars().iter() {
        let Some(ch) = c.unicode_char() else { continue };
        if ch == '\n' || ch == '\r' { fresh = true; continue; }
        if fresh {
            lines.push(Line { text: String::new(), size: 0.0, bold: true, left: f32::MAX, right: 0.0, top: 0.0, bottom: f32::MAX });
            fresh = false;
        }
        let line = lines.last_mut().unwrap();
        // PDFium marks a word split across lines with this character.
        line.text.push(if ch == '\u{2}' { '\u{ad}' } else { ch });
        if ch.is_whitespace() { continue; }
        line.size = line.size.max(c.scaled_font_size().value);
        let heavy = matches!(c.font_weight(), Some(PdfFontWeight::Weight600 | PdfFontWeight::Weight700Bold | PdfFontWeight::Weight800 | PdfFontWeight::Weight900));
        line.bold &= heavy || c.font_name().to_lowercase().contains("bold");
        if let Ok(b) = c.loose_bounds() {
            line.left = line.left.min(b.left().value);
            line.right = line.right.max(b.right().value);
            line.top = line.top.max(b.top().value);
            line.bottom = line.bottom.min(b.bottom().value);
        }
    }
    lines.retain(|l| !l.text.trim().is_empty());
    Ok(lines)
}

/// A page as a picture sharp enough to read small print in.
fn scan(page: &PdfPage) -> Res<DynamicImage> {
    render(page, (page.width().value * 300.0 / 72.0).clamp(600.0, 5000.0) as u32)
}

fn scanned_lines(page: &PdfPage) -> Res<Vec<Line>> {
    let found = ocr::read(&scan(page)?)?;
    let (w, h) = (page.width().value, page.height().value);
    let mut heights: Vec<f32> = found.iter().map(|l| l.h * h).collect();
    heights.sort_by(f32::total_cmp);
    let usual = heights.get(heights.len() / 2).copied().unwrap_or(10.0);
    Ok(found.into_iter().map(|l| {
        // Heights vary with the letters in a line, so only clearly bigger ones count as headings.
        let size = if l.h * h > usual * 1.5 { l.h * h } else { usual };
        let mid = h * (1.0 - l.y - l.h / 2.0);
        Line { text: l.text, size, bold: false, left: l.x * w, right: (l.x + l.w) * w, top: mid + size / 2.0, bottom: mid - size / 2.0 }
    }).collect())
}

/// Rebuilds headings, paragraphs and bullets from text positions. Layout and pictures are not kept.
pub fn to_html(src: &Path, ctx: &Ctx) -> Res<String> {
    let doc = open(src, None).map_err(locked)?;
    let n = doc.pages().len();
    let mut pages = vec![];
    for (i, page) in doc.pages().iter().enumerate() {
        ctx.check()?;
        ctx.progress(i as f32 / n as f32, "Reading PDF text");
        let mut lines = lines_of(&page)?;
        if lines.is_empty() {
            ctx.progress(i as f32 / n as f32, "Recognising text (OCR)");
            lines = scanned_lines(&page)?;
        }
        pages.push(lines);
    }
    // Body size is whatever most characters use.
    let mut counts: HashMap<i32, usize> = HashMap::new();
    for l in pages.iter().flatten() { *counts.entry((l.size * 2.0).round() as i32).or_default() += l.text.len(); }
    let body = counts.into_iter().max_by_key(|(_, n)| *n).ok_or(NO_TEXT)?.0 as f32 / 2.0;

    let mut html = String::new();
    for lines in &pages {
        let widest = lines.iter().map(|l| l.right).fold(0.0, f32::max);
        let mut i = 0;
        while i < lines.len() {
            let first = &lines[i];
            let mut text = first.text.trim().to_string();
            let mut last = first;
            i += 1;
            while let Some(next) = lines.get(i) {
                let gap = last.bottom - next.top;
                let same = (next.size - last.size).abs() < 0.6 && next.bold == last.bold && gap > -last.size && gap < last.size * 0.55;
                // A line that stops well short of the margin ends its paragraph.
                let ran_on = last.right > widest - (widest - last.left) * 0.2;
                if !same || !ran_on || bullet(&next.text).is_some() { break; }
                if text.ends_with('\u{ad}') { text.pop(); } else { text.push(' '); }
                text += next.text.trim();
                last = next;
                i += 1;
            }
            let k = first.size / body;
            let tag = if k > 1.7 { "h1" } else if k > 1.3 { "h2" } else if k > 1.12 || (first.bold && text.len() < 90) { "h3" } else { "p" };
            html += &match bullet(&text) {
                Some(rest) if tag == "p" => format!("<ul><li>{}</li></ul>", escape(rest)),
                _ => format!("<{tag}>{}</{tag}>", escape(&text)),
            };
        }
    }
    Ok(html.replace("</ul><ul>", ""))
}

fn bullet(s: &str) -> Option<&str> {
    let s = s.trim_start();
    ["•", "◦", "▪", "●", "‣", "–", "·", "\u{f0b7}"].iter().find_map(|b| s.strip_prefix(b)).map(str::trim)
}

// ------------------------------------------------------------- page geometry

#[derive(Clone, Copy, Debug)]
struct Space { w: f32, h: f32, turn: u16, left: f32, bottom: f32 }

#[derive(Deserialize, Serialize, Clone, Copy, Debug, Default, PartialEq)]
pub struct Area { pub x: f32, pub y: f32, pub w: f32, pub h: f32 }

impl Space {
    fn of(page: &PdfPage) -> Self {
        let turn = match page.rotation() { Ok(PdfPageRenderRotation::Degrees90) => 90, Ok(PdfPageRenderRotation::Degrees180) => 180, Ok(PdfPageRenderRotation::Degrees270) => 270, _ => 0 };
        let b = page.boundaries().bounding().map(|b| b.bounds).unwrap_or(rect(0.0, 0.0, 0.0, 0.0));
        Self { w: page.width().value, h: page.height().value, turn, left: b.left().value, bottom: b.bottom().value }
    }
    fn to_pdf(self, fx: f32, fy: f32) -> (f32, f32) {
        let (x, y) = (fx * self.w, fy * self.h);
        let (px, py) = match self.turn { 90 => (y, x), 180 => (self.w - x, y), 270 => (self.h - y, self.w - x), _ => (x, self.h - y) };
        (px + self.left, py + self.bottom)
    }
    fn to_view(self, px: f32, py: f32) -> (f32, f32) {
        let (x, y) = (px - self.left, py - self.bottom);
        let (dx, dy) = match self.turn { 90 => (y, x), 180 => (self.w - x, y), 270 => (self.w - y, self.h - x), _ => (x, self.h - y) };
        (dx / self.w, dy / self.h)
    }
    fn area_to_pdf(self, a: Area) -> PdfRect {
        let (x1, y1) = self.to_pdf(a.x, a.y);
        let (x2, y2) = self.to_pdf(a.x + a.w, a.y + a.h);
        rect(x1.min(x2), y1.min(y2), x1.max(x2), y1.max(y2))
    }
    fn area_to_view(self, r: &PdfRect) -> Area {
        let (x1, y1) = self.to_view(r.left().value, r.bottom().value);
        let (x2, y2) = self.to_view(r.right().value, r.top().value);
        Area { x: x1.min(x2), y: y1.min(y2), w: (x1 - x2).abs(), h: (y1 - y2).abs() }
    }
    /// Places something drawn upright at the origin so it looks upright at (x, y) on screen.
    fn upright(self, x: f32, y: f32) -> PdfMatrix {
        let (s, c) = match self.turn { 90 => (1.0, 0.0), 180 => (0.0, -1.0), 270 => (-1.0, 0.0), _ => (0.0, 1.0) };
        PdfMatrix::new(c, s, -s, c, x, y)
    }
}

// ------------------------------------------------------------- fonts

#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Style { pub font: String, pub size: f32, pub color: String, pub bold: bool, pub italic: bool }

/// (name, regular, bold, italic, bold italic) in the Windows font folder.
const FONTS: &[(&str, [&str; 4])] = &[
    ("Arial", ["arial", "arialbd", "ariali", "arialbi"]),
    ("Times New Roman", ["times", "timesbd", "timesi", "timesbi"]),
    ("Courier New", ["cour", "courbd", "couri", "courbi"]),
    ("Calibri", ["calibri", "calibrib", "calibrii", "calibriz"]),
    ("Segoe UI", ["segoeui", "segoeuib", "segoeuii", "segoeuiz"]),
    ("Verdana", ["verdana", "verdanab", "verdanai", "verdanaz"]),
    ("Georgia", ["georgia", "georgiab", "georgiai", "georgiaz"]),
    ("Trebuchet MS", ["trebuc", "trebucbd", "trebucit", "trebucbi"]),
    ("Tahoma", ["tahoma", "tahomabd", "tahoma", "tahomabd"]),
    ("Consolas", ["consola", "consolab", "consolai", "consolaz"]),
    ("Comic Sans MS", ["comic", "comicbd", "comici", "comicz"]),
    ("Segoe Script", ["segoesc", "segoescb", "segoesc", "segoescb"]),
    ("Ink Free", ["inkfree", "inkfree", "inkfree", "inkfree"]),
];

fn font_file(name: &str, bold: bool, italic: bool) -> Option<PathBuf> {
    let set = FONTS.iter().find(|(n, _)| *n == name)?.1;
    let dir = PathBuf::from(std::env::var_os("WINDIR")?).join("Fonts");
    Some(dir.join(format!("{}.ttf", set[bold as usize + 2 * italic as usize]))).filter(|p| p.exists())
}

pub fn font_names() -> Vec<&'static str> {
    FONTS.iter().map(|f| f.0).filter(|n| font_file(n, false, false).is_some()).collect()
}

/// The closest font this PC has to one named inside a PDF, such as "ABCDEF+Calibri-Bold".
fn closest_font(name: &str, serif: bool, mono: bool) -> &'static str {
    let bare: String = name.rsplit('+').next().unwrap_or(name).to_lowercase().chars().filter(char::is_ascii_alphanumeric).collect();
    let known = FONTS.iter().map(|f| f.0).find(|f| {
        let key: String = f.to_lowercase().trim_end_matches(" ms").trim_end_matches(" new roman").chars().filter(|c| *c != ' ').collect();
        bare.contains(&key)
    });
    known.unwrap_or(if mono || bare.contains("courier") || bare.contains("mono") { "Courier New" } else if serif || bare.contains("roman") || bare.contains("serif") && !bare.contains("sans") { "Times New Roman" } else { "Arial" })
}

fn builtin(style: &Style) -> Option<PdfFontBuiltin> {
    use PdfFontBuiltin::*;
    let set = match style.font.as_str() {
        "Arial" => [Helvetica, HelveticaBold, HelveticaOblique, HelveticaBoldOblique],
        "Times New Roman" => [TimesRoman, TimesBold, TimesItalic, TimesBoldItalic],
        "Courier New" => [Courier, CourierBold, CourierOblique, CourierBoldOblique],
        _ => return None,
    };
    set.into_iter().nth(style.bold as usize + 2 * style.italic as usize)
}

fn color(hex: &str, alpha: u8) -> PdfColor {
    let n = u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap_or(0);
    PdfColor::new((n >> 16) as u8, (n >> 8) as u8, n as u8, alpha)
}
fn hex(c: &PdfColor) -> String {
    format!("#{:02x}{:02x}{:02x}", c.red(), c.green(), c.blue())
}

// ------------------------------------------------------------- forms

/// Collects what PDFium saves. It sees the first two fields as its own FPDF_FILEWRITE.
#[repr(C)]
struct Writer { version: c_int, write: unsafe extern "C" fn(*mut Writer, *const c_void, c_ulong) -> c_int, out: Vec<u8> }
impl Writer {
    fn new() -> Self { Self { version: 1, write: Self::write, out: vec![] } }
    unsafe extern "C" fn write(w: *mut Writer, data: *const c_void, len: c_ulong) -> c_int {
        (*w).out.extend_from_slice(std::slice::from_raw_parts(data.cast(), len as usize));
        1
    }
}

enum Fill<'a> { Text(&'a str), Click, Choose(i32) }

/// Fills in a form field the way a person would in Chrome: click it, type, click away. PDFium
/// then updates the field wherever its value is kept, any radio buttons linked to it, and how it
/// looks. The friendlier wrapper only sets a value on the box itself, which many forms ignore.
fn use_form(pdf: &[u8], page: u16, at: (f64, f64), fill: Fill) -> Res<Vec<u8>> {
    let api = lib()?.bindings();
    // FPDF_FORMFILLINFO: a version number, then callbacks we leave empty. It's about 35 pointers
    // long, and PDFium reads it until the form environment is closed.
    let mut info = [0u64; 64];
    info[0] = 2;
    let mut out = Writer::new();
    // SAFETY: every handle is checked, used only here, and closed in reverse order. `pdf`, `info`
    // and `out` outlive the calls that use them.
    unsafe {
        let doc = api.FPDF_LoadMemDocument64(pdf, None);
        if doc.is_null() { return Err("Couldn't open this form.".into()); }
        let form = api.FPDFDOC_InitFormFillEnvironment(doc, info.as_mut_ptr().cast());
        let page = api.FPDF_LoadPage(doc, page as c_int);
        let ready = !form.is_null() && !page.is_null();
        if ready {
            let (x, y) = at;
            api.FORM_OnAfterLoadPage(page, form);
            api.FORM_OnMouseMove(form, page, 0, x, y);
            match fill {
                Fill::Click => {
                    api.FORM_OnLButtonDown(form, page, 0, x, y);
                    api.FORM_OnLButtonUp(form, page, 0, x, y);
                }
                Fill::Text(t) => {
                    api.FORM_OnFocus(form, page, 0, x, y);
                    api.FORM_SelectAllText(form, page);
                    let wide: Vec<u16> = t.replace("\r\n", "\r").replace('\n', "\r").encode_utf16().chain([0]).collect();
                    api.FORM_ReplaceSelection(form, page, wide.as_ptr().cast());
                }
                Fill::Choose(n) => {
                    api.FORM_OnFocus(form, page, 0, x, y);
                    api.FORM_SetIndexSelected(form, page, n, 1);
                }
            }
            api.FORM_ForceToKillFocus(form);
            api.FPDF_SaveAsCopy(doc, std::ptr::from_mut(&mut out).cast(), 0);
            api.FORM_OnBeforeClosePage(page, form);
        }
        if !page.is_null() { api.FPDF_ClosePage(page); }
        if !form.is_null() { api.FPDFDOC_ExitFormFillEnvironment(form); }
        api.FPDF_CloseDocument(doc);
    }
    if out.out.is_empty() { Err("Couldn't fill in that field.".into()) } else { Ok(out.out) }
}

// ------------------------------------------------------------- the open document

/// Pages that were deleted or redacted since the PDF was opened. Parts of them live elsewhere in the file, so saving has more to remove.
#[derive(Clone, Default)]
struct Gone { pages: bool, redacted: bool, words: Vec<String> }

struct Snapshot { bytes: Held, keys: Vec<u64>, gone: Gone }

/// A whole PDF, for undoing. Older ones are packed smaller. If that's no use, as with photos, they go to a file that Windows deletes as
/// soon as it's let go of, even if Decant crashes.
enum Held { Plain(Vec<u8>), Packed(Vec<u8>), Away(std::fs::File, usize) }
impl Held {
    fn memory(&self) -> usize { match self { Held::Plain(b) | Held::Packed(b) => b.len(), Held::Away(..) => 0 } }
    fn disk(&self) -> usize { if let Held::Away(_, n) = self { *n } else { 0 } }
    fn open(&mut self) -> Res<Vec<u8>> {
        let lost = |e: std::io::Error| format!("Couldn't undo that: {e}");
        match self {
            Held::Plain(b) => Ok(std::mem::take(b)),
            Held::Packed(b) => { let mut all = vec![]; flate2::read::DeflateDecoder::new(&b[..]).read_to_end(&mut all).map_err(lost)?; Ok(all) }
            Held::Away(f, n) => { let mut all = Vec::with_capacity(*n); f.seek(SeekFrom::Start(0)).and_then(|_| f.read_to_end(&mut all)).map_err(lost)?; Ok(all) }
        }
    }
    /// Takes less memory afterwards, if there's any way to.
    fn put_away(&mut self) {
        let Held::Plain(all) = self else { return };
        let pack = |b: &[u8]| { let mut z = flate2::write::DeflateEncoder::new(vec![], flate2::Compression::fast()); z.write_all(b).and_then(|()| z.finish()).ok() };
        // A piece from the middle tells whether it's worth trying, and saves seconds on a file full of photos.
        let some = &all[all.len() / 2..(all.len() / 2 + (1 << 20)).min(all.len())];
        if pack(some).is_some_and(|p| p.len() * 10 < some.len() * 6) {
            if let Some(p) = pack(all).filter(|p| p.len() * 10 < all.len() * 7) { *self = Held::Packed(p); return }
        }
        let away = || -> std::io::Result<std::fs::File> { let mut f = tempfile::tempfile()?; f.write_all(all)?; Ok(f) };
        // On a full drive it stays where it is.
        if let Ok(f) = away() { *self = Held::Away(f, all.len()); }
    }
}
/// Packs the oldest ones until what's left in memory fits. The last one on each side stays ready, since it's the one that's wanted next.
fn lighten(lists: [&mut Vec<Snapshot>; 2], most: usize) {
    let mut sum: usize = lists.iter().flat_map(|l| l.iter()).map(|s| s.bytes.memory()).sum();
    for l in lists {
        let ready = l.len().saturating_sub(1);
        for s in l.iter_mut().take(ready).filter(|s| matches!(s.bytes, Held::Plain(_))) {
            if sum <= most { return }
            let before = s.bytes.memory();
            s.bytes.put_away();
            sum -= before - s.bytes.memory().min(before);
        }
    }
}

pub struct Session {
    doc: PdfDocument<'static>,
    path: PathBuf,
    /// Asked for when the saved file is opened. In here the document is never locked.
    lock: Option<String>,
    /// One per page, replaced whenever that page changes, so the window knows what to redraw.
    keys: Vec<u64>,
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
    /// How many edits deep the saved file is, or None once undoing can't get back to it.
    clean_depth: Option<usize>,
    /// The password the saved file has.
    saved_lock: Option<String>,
    fonts: HashMap<String, PdfFontToken>,
    gone: Gone,
}

// SAFETY: only the font tokens (plain PDFium handles) stop this being automatic. PDFium calls
// are serialised by pdfium-render, and a session is only ever used through `CURRENT`'s lock.
unsafe impl Send for Session {}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct PageInfo { pub key: u64, pub w: f32, pub h: f32 }

#[derive(Serialize, Debug)]
pub struct Hit { pub page: u16, pub areas: Vec<Area> }

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct State { pub path: PathBuf, pub name: String, pub pages: Vec<PageInfo>, pub can_undo: bool, pub can_redo: bool, pub dirty: bool, pub locked: bool, pub signed: bool }

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase", tag = "type")]
pub enum Item {
    Text { ids: Vec<usize>, area: Area, text: String, style: Style },
    /// Text read from a scan, which sits invisibly over the picture. It can be copied, not changed.
    Scan { area: Area, text: String },
    Image { ids: Vec<usize>, area: Area },
    Shape { ids: Vec<usize>, area: Area },
    Field { id: usize, area: Area, value: String },
    Check { id: usize, area: Area, checked: bool, radio: bool },
    Choice { id: usize, area: Area, value: String, options: Vec<String> },
}

#[derive(Deserialize, Debug, Clone)]
pub struct Marked { pub page: u16, pub areas: Vec<Area> }

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase", tag = "op")]
pub enum Edit {
    AddText { page: u16, x: f32, y: f32, text: String, style: Style },
    SetText { page: u16, ids: Vec<usize>, text: String, style: Style },
    Remove { page: u16, ids: Vec<usize> },
    /// Moves by (dx, dy), then scales about the item's top left corner.
    Place { page: u16, ids: Vec<usize>, dx: f32, dy: f32, scale: f32 },
    Highlight { page: u16, area: Area, color: String },
    Ink { page: u16, strokes: Vec<Vec<[f32; 2]>>, color: String, width: f32 },
    Shape { page: u16, shape: String, from: [f32; 2], to: [f32; 2], color: String, width: f32, fill: bool },
    AddImage { page: u16, area: Area, path: Option<PathBuf>, data: Option<String> },
    Redact { page: u16, areas: Vec<Area> },
    /// Several pages at once. Either all of them are redacted or none are.
    RedactMany { pages: Vec<Marked> },
    SetField { page: u16, id: usize, value: String },
    /// Flips a tick box, or picks a radio button.
    SetCheck { page: u16, id: usize },
    SetChoice { page: u16, id: usize, index: i32 },
    Rotate { pages: Vec<u16>, degrees: i32 },
    DeletePages { pages: Vec<u16> },
    MovePage { from: u16, to: u16 },
    AddBlank { at: u16 },
    AddPdf { at: u16, path: PathBuf, password: Option<String> },
    PageNumbers { start: u32, position: String },
    Watermark { text: String, color: String, opacity: f32 },
}

fn fresh() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

/// What undoing may take: in memory before older steps are packed, in memory at the very most, and on the drive.
const UNDO_READY: usize = 50 << 20;
const UNDO_BYTES: usize = 400 << 20;
const UNDO_DISK: usize = 2 << 30;

impl Session {
    pub fn open(path: &Path, password: Option<String>) -> Res<Self> {
        let mut doc = open(path, password.as_deref())?;
        if let Some(p) = &password {
            let bytes = qpdf(&std::fs::read(path).map_err(|e| e.to_string())?, &["--decrypt".into(), format!("--password={p}")], &Ctx::quiet())?;
            doc = lib()?.load_pdf_from_byte_vec(bytes, None).map_err(oops)?;
        }
        let keys = doc.pages().as_range().map(|_| fresh()).collect();
        Ok(Self { doc, path: path.into(), saved_lock: password.clone(), lock: password, keys, undo: vec![], redo: vec![], clean_depth: Some(0), fonts: HashMap::new(), gone: Gone::default() })
    }

    /// Whether the saved file is any different from what's here. Undoing back to it counts as saved.
    fn dirty(&self) -> bool { self.clean_depth != Some(self.undo.len()) || self.lock != self.saved_lock }

    pub fn state(&self) -> Res<State> {
        let pages = self.doc.pages();
        let info = self.keys.iter().enumerate().map(|(i, key)| {
            let p = pages.get(i as PdfPageIndex).map_err(oops)?;
            Ok(PageInfo { key: *key, w: p.width().value, h: p.height().value })
        }).collect::<Res<_>>()?;
        Ok(State { path: self.path.clone(), name: self.path.file_name().unwrap_or_default().to_string_lossy().into(), pages: info,
                   can_undo: !self.undo.is_empty(), can_redo: !self.redo.is_empty(), dirty: self.dirty(), locked: self.lock.is_some(), signed: self.doc.signatures().iter().any(|s| !s.bytes().is_empty()) })
    }

    fn page(&self, i: u16) -> Res<PdfPage<'static>> {
        self.doc.pages().get(i as PdfPageIndex).map_err(oops)
    }

    pub fn render(&self, page: u16, width: u32) -> Res<Vec<u8>> {
        let img = render(&self.page(page)?, width.clamp(16, 6000))?.to_rgb8();
        let mut out = std::io::Cursor::new(vec![]);
        let enc = image::codecs::png::PngEncoder::new_with_quality(&mut out, image::codecs::png::CompressionType::Fast, image::codecs::png::FilterType::Sub);
        img.write_with_encoder(enc).map_err(|e| e.to_string())?;
        Ok(out.into_inner())
    }

    fn snapshot(&self) -> Res<Snapshot> {
        Ok(Snapshot { bytes: Held::Plain(self.doc.save_to_bytes().map_err(oops)?), keys: self.keys.clone(), gone: self.gone.clone() })
    }

    fn restore(&mut self, mut s: Snapshot) -> Res {
        let bytes = s.bytes.open()?;
        self.fonts.clear(); // they belong to the document being replaced
        self.doc = lib()?.load_pdf_from_byte_vec(bytes, None).map_err(oops)?;
        self.keys = s.keys;
        self.gone = s.gone;
        Ok(())
    }

    pub fn undo(&mut self) -> Res {
        if self.undo.is_empty() { return Ok(()) }
        let now = self.snapshot()?;
        let Some(s) = self.undo.pop() else { return Ok(()) };
        self.restore(s)?;
        self.redo.push(now);
        lighten([&mut self.undo, &mut self.redo], UNDO_READY);
        Ok(())
    }

    pub fn redo(&mut self) -> Res {
        if self.redo.is_empty() { return Ok(()) }
        let now = self.snapshot()?;
        let Some(s) = self.redo.pop() else { return Ok(()) };
        self.restore(s)?;
        self.undo.push(now);
        lighten([&mut self.undo, &mut self.redo], UNDO_READY);
        Ok(())
    }

    /// Applies one edit. If it fails part way, the document goes back to how it was.
    pub fn edit(&mut self, e: Edit) -> Res { self.change(|s| s.apply(e)) }

    fn change(&mut self, f: impl FnOnce(&mut Self) -> Res) -> Res {
        let before = self.snapshot()?;
        if let Err(problem) = f(self) {
            self.restore(before)?;
            return Err(problem);
        }
        // Saved further on and then undone: this edit takes the place of what was saved.
        self.clean_depth = self.clean_depth.filter(|d| *d <= self.undo.len());
        self.undo.push(before);
        self.redo.clear();
        lighten([&mut self.undo, &mut self.redo], UNDO_READY);
        let sum = |all: &[Snapshot], of: fn(&Held) -> usize| all.iter().map(|s| of(&s.bytes)).sum::<usize>();
        while self.undo.len() > 60 || (self.undo.len() > 1 && (sum(&self.undo, Held::memory) > UNDO_BYTES || sum(&self.undo, Held::disk) > UNDO_DISK)) {
            self.undo.remove(0);
            self.clean_depth = self.clean_depth.and_then(|d| d.checked_sub(1));
        }
        Ok(())
    }

    pub fn save(&mut self, to: &Path) -> Res {
        let mut bytes = self.doc.save_to_bytes().map_err(oops)?;
        // If this fails, nothing may be saved: a file that still holds what was hidden is worse than none.
        if self.gone.pages || self.gone.redacted { bytes = scrub(&bytes, &self.gone)?; }
        if let Some(p) = &self.lock {
            bytes = qpdf(&bytes, &["--encrypt".into(), format!("--user-password={p}"), format!("--owner-password={p}"), "--bits=256".into(), "--".into()], &Ctx::quiet())?;
        }
        write_whole(to, &bytes)?;
        self.path = to.into();
        self.clean_depth = Some(self.undo.len());
        self.saved_lock = self.lock.clone();
        Ok(())
    }

    /// The password takes effect when the PDF is saved.
    pub fn set_lock(&mut self, password: Option<String>) -> Res {
        if password.as_ref().is_some_and(|p| p.is_empty() || p.contains(['\n', '\r'])) { return Err("Enter a password first.".into()); }
        self.lock = password;
        Ok(())
    }

    /// Reads scanned pages and lays invisible text over them, so they can be searched and copied.
    /// Stopped part way, it leaves the PDF as it was.
    pub fn read_scans(&mut self, ctx: &Ctx, report: impl Fn(usize, usize)) -> Res<usize> {
        let mut read = 0;
        self.change(|s| {
            let n = s.keys.len();
            for i in 0..n as u16 {
                ctx.check()?;
                report(i as usize + 1, n);
                let mut p = s.begin(i)?;
                if !p.text().map_err(oops)?.all().trim().is_empty() { continue; }
                let found = ocr::read(&scan(&p)?)?;
                if found.is_empty() { continue; }
                let space = Space::of(&p);
                let style = Style { font: "Arial".into(), size: 10.0, color: "#000000".into(), bold: false, italic: false };
                for l in &found {
                    let font = s.font(&style, &l.text)?;
                    let mut t = PdfPageTextObject::new(&s.doc, &l.text, font, pt(10.0)).map_err(oops)?;
                    let natural = t.bounds().map_err(oops)?.to_rect().width().value.max(0.1);
                    let (kx, ky) = (l.w * space.w / natural, l.h * space.h / 10.0);
                    let (x, y) = space.to_pdf(l.x, l.y + l.h * 0.8);
                    let up = space.upright(x, y);
                    t.apply_matrix(PdfMatrix::new(up.a() * kx, up.b() * kx, up.c() * ky, up.d() * ky, up.e(), up.f())).map_err(oops)?;
                    t.set_render_mode(PdfPageTextRenderMode::Invisible).map_err(oops)?;
                    p.objects_mut().add_text_object(t).map_err(oops)?;
                }
                s.finish(p, i)?;
                read += 1;
            }
            if read == 0 { Err("No scanned text found. Any other text in this PDF is already searchable.".into()) } else { Ok(()) }
        })?;
        Ok(read)
    }

    /// Where this text is, on every page. Upper and lower case are the same.
    pub fn find(&self, what: &str) -> Res<Vec<Hit>> {
        let mut hits = vec![];
        if what.trim().is_empty() { return Ok(hits) }
        for i in 0..self.keys.len() as u16 {
            let p = self.page(i)?;
            let (space, text) = (Space::of(&p), p.text().map_err(oops)?);
            let search = text.search(what, &PdfSearchOptions::new()).map_err(oops)?;
            for found in search.iter(PdfSearchDirection::SearchForward) {
                let areas: Vec<Area> = found.iter().map(|s| space.area_to_view(&s.bounds())).collect();
                if !areas.is_empty() { hits.push(Hit { page: i, areas }); }
                if hits.len() >= 1000 { return Ok(hits) }
            }
        }
        Ok(hits)
    }

    /// The same for anything of one kind, such as every email address: see `pattern`. `text` is the pattern itself when somebody wrote their own.
    pub fn find_pattern(&self, kind: &str, text: &str) -> Res<Vec<Hit>> {
        let p = Pattern::of(kind, text)?;
        let mut hits = vec![];
        for i in 0..self.keys.len() as u16 {
            let page = self.page(i)?;
            let (space, words) = (Space::of(&page), page.text().map_err(oops)?);
            let chars = words.chars();
            // The page as one piece of text, and which letter on it each byte belongs to.
            let (mut all, mut whose) = (String::new(), vec![]);
            let mut joined = false;
            for (n, c) in chars.iter().enumerate() {
                let Some(ch) = c.unicode_char() else { continue };
                // PDFium's mark for a word that goes on in the next line.
                if ch == '\u{2}' { joined = true; continue }
                if joined && (ch == '\r' || ch == '\n') { continue }
                joined = false;
                all.push(ch);
                whose.resize(all.len(), n);
            }
            for found in p.find(&all) {
                let mut at = whose[found].to_vec();
                at.dedup();
                let areas = in_lines(at.into_iter().filter_map(|n| Some(space.area_to_view(&chars.get(n).ok()?.loose_bounds().ok()?))), &space);
                if !areas.is_empty() { hits.push(Hit { page: i, areas }); }
                if hits.len() >= 1000 { return Ok(hits) }
            }
        }
        Ok(hits)
    }

    pub fn extract(&self, pages: &[u16], to: &Path) -> Res {
        write_whole(to, &self.subset(pages)?)
    }

    pub fn split(&self, dir: &Path) -> Res<Vec<PathBuf>> {
        let name = crate::proc::stem(&self.path);
        let digits = self.keys.len().to_string().len();
        (0..self.keys.len() as u16).map(|i| {
            let out = unique(&dir.join(format!("{name} - page {:0digits$}.pdf", i + 1)));
            self.extract(&[i], &out)?;
            Ok(out)
        }).collect()
    }

    fn subset(&self, pages: &[u16]) -> Res<Vec<u8>> {
        let mut new = lib()?.create_new_pdf().map_err(oops)?;
        for (at, p) in pages.iter().enumerate() {
            new.pages_mut().copy_page_from_document(&self.doc, *p as PdfPageIndex, at as PdfPageIndex).map_err(oops)?;
        }
        new.save_to_bytes().map_err(oops)
    }

    // --- reading what's on a page

    /// Everything that can be selected. Text is grouped into lines, because PDFs often store
    /// a line as many little pieces.
    pub fn items(&self, page: u16) -> Res<Vec<Item>> {
        let page = self.page(page)?;
        let space = Space::of(&page);
        struct Run { scan: bool, ids: Vec<usize>, text: String, rect: PdfRect, m: PdfMatrix, style: Style }
        let mut runs: Vec<Run> = vec![];
        let mut out = vec![];
        for (i, object) in page.objects().iter().enumerate() {
            let Ok(quad) = object.bounds() else { continue };
            let r = quad.to_rect();
            match &object {
                PdfPageObject::Text(t) => {
                    let (text, scan) = (t.text(), t.render_mode() == PdfPageTextRenderMode::Invisible);
                    if text.trim().is_empty() && runs.is_empty() { continue; }
                    let (Ok(m), style) = (t.matrix(), style_of(t)) else { continue };
                    let joined = runs.last_mut().filter(|l| {
                        let gap = r.left().value - l.rect.right().value;
                        let upright = m.b().abs() < 0.01 && m.c().abs() < 0.01 && l.m.b().abs() < 0.01;
                        upright && l.scan == scan && (l.m.f() - m.f()).abs() < 0.5 && gap > -style.size * 0.3 && gap < style.size * 0.9
                            && l.style.font == style.font && l.style.bold == style.bold && l.style.color == style.color && (l.style.size - style.size).abs() < 0.3
                    });
                    match joined {
                        Some(l) => {
                            let gap = r.left().value - l.rect.right().value;
                            if gap > style.size * 0.16 && !l.text.ends_with(' ') && !text.starts_with(' ') { l.text.push(' '); }
                            l.text += &text;
                            l.ids.push(i);
                            l.rect = rect(l.rect.left().value.min(r.left().value), l.rect.bottom().value.min(r.bottom().value), l.rect.right().value.max(r.right().value), l.rect.top().value.max(r.top().value));
                        }
                        None if !text.trim().is_empty() => runs.push(Run { scan, ids: vec![i], text, rect: r, m, style }),
                        None => {}
                    }
                }
                PdfPageObject::Image(_) => out.push(Item::Image { ids: vec![i], area: space.area_to_view(&r) }),
                PdfPageObject::Path(_) => out.push(Item::Shape { ids: vec![i], area: space.area_to_view(&r) }),
                _ => {}
            }
        }
        out.extend(runs.into_iter().map(|l| {
            let (area, text) = (space.area_to_view(&l.rect), l.text.trim_end().into());
            if l.scan { Item::Scan { area, text } } else { Item::Text { ids: l.ids, area, text, style: l.style } }
        }));
        for (id, a) in page.annotations().iter().enumerate() {
            let (Some(field), Ok(b)) = (a.as_form_field(), a.bounds()) else { continue };
            let area = space.area_to_view(&b);
            match field {
                PdfFormField::Text(t) => out.push(Item::Field { id, area, value: t.value().unwrap_or_default() }),
                PdfFormField::Checkbox(c) => out.push(Item::Check { id, area, checked: c.is_checked().unwrap_or(false), radio: false }),
                PdfFormField::RadioButton(c) => out.push(Item::Check { id, area, checked: c.is_checked().unwrap_or(false), radio: true }),
                PdfFormField::ComboBox(c) => out.push(Item::Choice {
                    id, area,
                    value: c.value().unwrap_or_default(),
                    options: c.options().iter().map(|o| o.label().cloned().unwrap_or_default()).collect(),
                }),
                _ => {}
            }
        }
        Ok(out)
    }

    fn fill_in(&mut self, i: u16, id: usize, fill: Fill) -> Res {
        let at = {
            let p = self.page(i)?;
            let a = p.annotations().get(id).map_err(oops)?;
            let b = a.bounds().map_err(oops)?;
            ((b.left().value + b.right().value) as f64 / 2.0, (b.bottom().value + b.top().value) as f64 / 2.0)
        };
        let bytes = use_form(&self.doc.save_to_bytes().map_err(oops)?, i, at, fill)?;
        self.restore(Snapshot { bytes: Held::Plain(bytes), keys: self.keys.clone(), gone: self.gone.clone() })?;
        self.touch(i);
        Ok(())
    }

    // --- making changes

    fn font(&mut self, style: &Style, text: &str) -> Res<PdfFontToken> {
        // The PDF standard's own fonts add nothing to the file, but only cover Western text.
        let simple = text.chars().all(|c| matches!(c, ' '..='~' | '\u{a0}'..='\u{ff}'));
        if let Some(b) = builtin(style).filter(|_| simple) {
            return Ok(self.doc.fonts_mut().new_built_in(b));
        }
        let file = font_file(&style.font, style.bold, style.italic)
            .or_else(|| font_file(&style.font, false, false))
            .or_else(|| font_file("Segoe UI", style.bold, style.italic))
            .ok_or_else(|| format!("{} isn't installed on this PC.", style.font))?;
        let key = file.to_string_lossy().into_owned();
        if let Some(t) = self.fonts.get(&key) { return Ok(*t); }
        let t = self.doc.fonts_mut().load_true_type_from_file(&file, true).map_err(oops)?;
        self.fonts.insert(key, t);
        Ok(t)
    }

    /// `at` positions the first line's baseline; `size` is in the units of that matrix.
    fn write_text(&mut self, page: &mut PdfPage<'static>, text: &str, style: &Style, size: f32, at: PdfMatrix, alpha: u8) -> Res {
        let font = self.font(style, text)?;
        for (n, line) in text.lines().enumerate().filter(|(_, l)| !l.trim().is_empty()) {
            let mut t = PdfPageTextObject::new(&self.doc, line, font, pt(size)).map_err(oops)?;
            t.set_fill_color(color(&style.color, alpha)).map_err(oops)?;
            let drop = -(n as f32) * size * 1.25;
            t.apply_matrix(PdfMatrix::new(at.a(), at.b(), at.c(), at.d(), at.e() + at.c() * drop, at.f() + at.d() * drop)).map_err(oops)?;
            page.objects_mut().add_text_object(t).map_err(oops)?;
        }
        Ok(())
    }

    fn remove(page: &mut PdfPage<'static>, ids: &[usize]) -> Res {
        let mut ids = ids.to_vec();
        ids.sort_unstable();
        ids.dedup();
        for id in ids.into_iter().rev() { // from the end, so earlier positions stay valid
            page.objects_mut().remove_object_at_index(id).map_err(oops)?;
        }
        Ok(())
    }

    fn touch(&mut self, page: u16) { self.keys[page as usize] = fresh(); }

    /// Opens a page for a batch of changes; `finish` writes them all at once.
    fn begin(&self, i: u16) -> Res<PdfPage<'static>> {
        let mut p = self.page(i)?;
        p.set_content_regeneration_strategy(PdfPageContentRegenerationStrategy::Manual);
        Ok(p)
    }
    fn finish(&mut self, mut p: PdfPage<'static>, i: u16) -> Res {
        p.regenerate_content().map_err(oops)?;
        self.touch(i);
        Ok(())
    }

    fn redact(&mut self, i: u16, areas: &[Area]) -> Res {
        // Covering text leaves it in the file, where it can be copied out. Replacing the
        // page with a picture of itself is the only way to be sure it's gone.
        let p = self.page(i)?;
        let (w, h) = (p.width(), p.height());
        let (space, text) = (Space::of(&p), p.text().map_err(oops)?);
        for a in areas {
            let hidden = text.inside_rect(space.area_to_pdf(*a)).to_lowercase();
            self.gone.words.extend(hidden.split(|c: char| !c.is_alphanumeric()).filter(|w| w.chars().count() >= 4 || w.len() >= 3 && w.bytes().all(|b| b.is_ascii_digit())).map(String::from));
        }
        drop(text);
        self.gone.redacted = true;
        let mut img = render(&p, (w.value * 200.0 / 72.0).clamp(200.0, 6000.0) as u32)?.to_rgb8();
        drop(p);
        let (iw, ih) = (img.width() as f32, img.height() as f32);
        for a in areas {
            let clip = |v: f32, max: f32| v.clamp(0.0, max) as u32;
            for y in clip((a.y * ih).floor(), ih)..clip(((a.y + a.h) * ih).ceil(), ih) {
                for x in clip((a.x * iw).floor(), iw)..clip(((a.x + a.w) * iw).ceil(), iw) {
                    img.put_pixel(x, y, image::Rgb([0, 0, 0]));
                }
            }
        }
        let o = image_object(&self.doc, &DynamicImage::ImageRgb8(img), w.value, h.value)?;
        let mut new = self.doc.pages_mut().create_page_at_index(PdfPagePaperSize::Custom(w, h), i as PdfPageIndex).map_err(oops)?;
        new.objects_mut().add_image_object(o).map_err(oops)?;
        drop(new);
        self.page(i + 1)?.delete().map_err(oops)?;
        self.touch(i);
        Ok(())
    }

    fn apply(&mut self, e: Edit) -> Res {
        match e {
            Edit::AddText { page: i, x, y, text, style } => {
                if text.trim().is_empty() { return Err("Enter some text first.".into()); }
                let mut p = self.begin(i)?;
                let s = Space::of(&p);
                // The point is the top left of the text; the baseline sits about 0.9 em lower.
                let (px, py) = s.to_pdf(x, y + style.size * 0.9 / s.h);
                self.write_text(&mut p, &text, &style, style.size, s.upright(px, py), 255)?;
                self.finish(p, i)
            }
            Edit::SetText { page: i, ids, text, style } => {
                let first = *ids.iter().min().ok_or("Nothing is selected.")?;
                let mut p = self.begin(i)?;
                let (m, old_style, unscaled, scaled, font_name) = {
                    let object = p.objects().get(first).map_err(oops)?;
                    let old = object.as_text_object().ok_or("The selected item isn't text.")?;
                    let read = (old.matrix().map_err(oops)?, style_of(old), old.unscaled_font_size().value, old.scaled_font_size().value, old.font().name());
                    read
                };
                let size = unscaled * style.size / scaled.max(0.01);
                // An embedded font usually holds only the letters already used with it. When those
                // cover the new text, keep it so the edit is invisible.
                let have: HashSet<char> = p.objects().iter().filter_map(|o| o.as_text_object().filter(|t| t.font().name() == font_name).map(|t| t.text())).collect::<String>().chars().collect();
                let same_look = Style { size: style.size, color: style.color.clone(), ..old_style.clone() } == style;
                if same_look && !text.contains('\n') && text.chars().all(|c| have.contains(&c)) {
                    let mut object = p.objects().get(first).map_err(oops)?;
                    let t = object.as_text_object_mut().unwrap();
                    t.set_text(&text).map_err(oops)?;
                    if t.text().trim_end() == text.trim_end() {
                        if (style.size - old_style.size).abs() > 0.05 { t.set_unscaled_font_size(pt(size)).map_err(oops)?; }
                        if style.color != old_style.color { t.set_fill_color(color(&style.color, 255)).map_err(oops)?; }
                        drop(object);
                        Self::remove(&mut p, &ids.into_iter().filter(|x| *x != first).collect::<Vec<_>>())?;
                        return self.finish(p, i);
                    }
                }
                Self::remove(&mut p, &ids)?;
                self.write_text(&mut p, &text, &style, size, m, 255)?;
                self.finish(p, i)
            }
            Edit::Remove { page: i, ids } => {
                let mut p = self.begin(i)?;
                Self::remove(&mut p, &ids)?;
                self.finish(p, i)
            }
            Edit::Place { page: i, ids, dx, dy, scale } => {
                let p = self.begin(i)?;
                let s = Space::of(&p);
                let (ox, oy) = s.to_pdf(0.0, 0.0);
                let (tx, ty) = s.to_pdf(dx, dy);
                let mut objects = ids.iter().map(|id| p.objects().get(*id).map_err(oops)).collect::<Res<Vec<_>>>()?;
                let (mut left, mut top) = (f32::MAX, f32::MAX);
                for o in &objects {
                    let a = s.area_to_view(&o.bounds().map_err(oops)?.to_rect());
                    (left, top) = (left.min(a.x), top.min(a.y));
                }
                let (ax, ay) = s.to_pdf(left, top);
                let k = scale.clamp(0.02, 50.0);
                let m = PdfMatrix::new(k, 0.0, 0.0, k, ax * (1.0 - k) + tx - ox, ay * (1.0 - k) + ty - oy);
                for o in &mut objects { o.apply_matrix(m).map_err(oops)?; }
                drop(objects);
                self.finish(p, i)
            }
            Edit::Highlight { page: i, area, color: c } => {
                let mut p = self.begin(i)?;
                let space = Space::of(&p);
                for r in text_rects(&p, &space, area)? {
                    let mut o = PdfPagePathObject::new_rect(&self.doc, space.area_to_pdf(r), None, None, Some(color(&c, 255))).map_err(oops)?;
                    o.set_blend_mode(PdfPageObjectBlendMode::Multiply).map_err(oops)?;
                    p.objects_mut().add_path_object(o).map_err(oops)?;
                }
                self.finish(p, i)
            }
            Edit::Ink { page: i, strokes, color: c, width } => {
                let mut p = self.begin(i)?;
                let s = Space::of(&p);
                for stroke in strokes.iter().filter(|s| s.len() > 1) {
                    let at = |q: [f32; 2]| { let (x, y) = s.to_pdf(q[0], q[1]); (pt(x), pt(y)) };
                    let (x, y) = at(stroke[0]);
                    let mut o = PdfPagePathObject::new(&self.doc, x, y, Some(color(&c, 255)), Some(pt(width)), None).map_err(oops)?;
                    for q in &stroke[1..] { let (x, y) = at(*q); o.line_to(x, y).map_err(oops)?; }
                    o.set_line_cap(PdfPageObjectLineCap::Round).map_err(oops)?;
                    o.set_line_join(PdfPageObjectLineJoin::Round).map_err(oops)?;
                    p.objects_mut().add_path_object(o).map_err(oops)?;
                }
                self.finish(p, i)
            }
            Edit::Shape { page: i, shape, from, to, color: c, width, fill } => {
                let mut p = self.begin(i)?;
                let s = Space::of(&p);
                let ((x1, y1), (x2, y2)) = (s.to_pdf(from[0], from[1]), s.to_pdf(to[0], to[1]));
                let r = rect(x1.min(x2), y1.min(y2), x1.max(x2), y1.max(y2));
                let c = color(&c, 255);
                let (stroke, line, inside) = if fill { (None, None, Some(c)) } else { (Some(c), Some(pt(width)), None) };
                let o = match shape.as_str() {
                    "line" => PdfPagePathObject::new_line(&self.doc, pt(x1), pt(y1), pt(x2), pt(y2), c, pt(width)),
                    "ellipse" => PdfPagePathObject::new_ellipse(&self.doc, r, stroke, line, inside),
                    _ => PdfPagePathObject::new_rect(&self.doc, r, stroke, line, inside),
                }.map_err(oops)?;
                p.objects_mut().add_path_object(o).map_err(oops)?;
                self.finish(p, i)
            }
            Edit::AddImage { page: i, area, path, data } => {
                let img = match (path, data) {
                    // A phone saves a photo as the sensor saw it, with a note saying which way is up.
                    (Some(f), _) => Ok(crate::images::upright(&f)?),
                    (None, Some(d)) => {
                        use base64::Engine;
                        let raw = base64::engine::general_purpose::STANDARD.decode(d.rsplit(',').next().unwrap_or("")).map_err(|_| "Couldn't read that image.")?;
                        image::load_from_memory(&raw)
                    }
                    _ => return Err("No image selected.".into()),
                }.map_err(|e| format!("Couldn't read that picture: {e}"))?;
                let mut p = self.begin(i)?;
                let s = Space::of(&p);
                let mut o = image_object(&self.doc, &img, area.w * s.w, area.h * s.h)?;
                let (x, y) = s.to_pdf(area.x, area.y + area.h); // images grow up from their bottom left
                o.apply_matrix(s.upright(x, y)).map_err(oops)?;
                p.objects_mut().add_image_object(o).map_err(oops)?;
                self.finish(p, i)
            }
            Edit::Redact { page, areas } => self.redact(page, &areas),
            Edit::RedactMany { pages } => pages.iter().try_for_each(|m| self.redact(m.page, &m.areas)),
            Edit::SetField { page: i, id, value } => self.fill_in(i, id, Fill::Text(&value)),
            Edit::SetCheck { page: i, id } => self.fill_in(i, id, Fill::Click),
            Edit::SetChoice { page: i, id, index } => self.fill_in(i, id, Fill::Choose(index)),
            Edit::Rotate { pages, degrees } => {
                for i in pages {
                    let mut p = self.page(i)?;
                    let turn = (Space::of(&p).turn as i32 + degrees).rem_euclid(360);
                    p.set_rotation(match turn { 90 => PdfPageRenderRotation::Degrees90, 180 => PdfPageRenderRotation::Degrees180, 270 => PdfPageRenderRotation::Degrees270, _ => PdfPageRenderRotation::None });
                    self.touch(i);
                }
                Ok(())
            }
            Edit::DeletePages { mut pages } => {
                pages.sort_unstable();
                pages.dedup();
                if pages.len() >= self.keys.len() { return Err("A PDF needs at least one page.".into()); }
                self.gone.pages = true;
                for i in pages.into_iter().rev() {
                    self.page(i)?.delete().map_err(oops)?;
                    self.keys.remove(i as usize);
                }
                Ok(())
            }
            Edit::MovePage { from, to } => {
                let to = to.min(self.keys.len() as u16 - 1);
                if from == to { return Ok(()); }
                let copy = lib()?.load_pdf_from_byte_vec(self.subset(&[from])?, None).map_err(oops)?;
                self.page(from)?.delete().map_err(oops)?;
                self.doc.pages_mut().copy_page_from_document(&copy, 0, to as PdfPageIndex).map_err(oops)?;
                let key = self.keys.remove(from as usize);
                self.keys.insert(to as usize, key);
                Ok(())
            }
            Edit::AddBlank { at } => {
                let near = self.page(at.saturating_sub(1).min(self.keys.len() as u16 - 1))?;
                let size = PdfPagePaperSize::Custom(near.width(), near.height());
                self.doc.pages_mut().create_page_at_index(size, at as PdfPageIndex).map_err(oops)?;
                self.keys.insert(at as usize, fresh());
                Ok(())
            }
            Edit::AddPdf { at, path, password } => {
                let other = open(&path, password.as_deref())?;
                let n = other.pages().len();
                if n == 0 { return Err("That PDF has no pages.".into()); }
                self.doc.pages_mut().copy_page_range_from_document(&other, 0..=n - 1, at as PdfPageIndex).map_err(oops)?;
                for k in 0..n as usize { self.keys.insert(at as usize + k, fresh()); }
                Ok(())
            }
            Edit::PageNumbers { start, position } => {
                let style = Style { font: "Arial".into(), size: 10.0, color: "#333333".into(), bold: false, italic: false };
                for i in 0..self.keys.len() as u16 {
                    let text = (start + i as u32).to_string();
                    let mut p = self.begin(i)?;
                    let s = Space::of(&p);
                    let half = text.len() as f32 * 2.8 / s.w; // half the width of Helvetica digits at 10 pt
                    let x = match position.as_str() { "left" => 36.0 / s.w, "right" => 1.0 - 36.0 / s.w - 2.0 * half, _ => 0.5 - half };
                    let (px, py) = s.to_pdf(x, 1.0 - 26.0 / s.h);
                    self.write_text(&mut p, &text, &style, 10.0, s.upright(px, py), 255)?;
                    self.finish(p, i)?;
                }
                Ok(())
            }
            Edit::Watermark { text, color: c, opacity } => {
                let text = text.trim().replace('\n', " ");
                if text.is_empty() { return Err("Enter the watermark text first.".into()); }
                let style = Style { font: "Arial".into(), size: 100.0, color: c, bold: true, italic: false };
                for i in 0..self.keys.len() as u16 {
                    let mut p = self.begin(i)?;
                    let s = Space::of(&p);
                    let before = p.objects().len();
                    let alpha = (opacity.clamp(0.02, 1.0) * 255.0) as u8;
                    self.write_text(&mut p, &text, &style, 100.0, PdfMatrix::identity(), alpha)?;
                    // Measure at 100 pt, then size it to 70% of the diagonal and centre it.
                    let mut o = p.objects().get(before).map_err(oops)?;
                    let b = o.bounds().map_err(oops)?.to_rect();
                    let k = 0.7 * s.w.hypot(s.h) / b.width().value.max(1.0);
                    let k = k.min(1.6);
                    let slope = s.h.atan2(s.w) + (s.turn as f32).to_radians();
                    let (sin, cos) = (slope.sin() * k, slope.cos() * k);
                    let (mx, my) = ((b.left().value + b.right().value) / 2.0, (b.bottom().value + b.top().value) / 2.0);
                    let (cx, cy) = s.to_pdf(0.5, 0.5);
                    o.apply_matrix(PdfMatrix::new(cos, sin, -sin, cos, cx - (mx * cos - my * sin), cy - (mx * sin + my * cos))).map_err(oops)?;
                    drop(o);
                    self.finish(p, i)?;
                }
                Ok(())
            }
        }
    }
}

fn style_of(t: &PdfPageTextObject) -> Style {
    let f = t.font();
    let name = f.name();
    let low = name.to_lowercase();
    let heavy = matches!(f.weight(), Ok(PdfFontWeight::Weight700Bold | PdfFontWeight::Weight800 | PdfFontWeight::Weight900));
    Style {
        font: closest_font(&name, f.is_serif(), f.is_fixed_pitch()).into(),
        size: (t.scaled_font_size().value * 10.0).round() / 10.0,
        color: t.fill_color().map(|c| hex(&c)).unwrap_or("#000000".into()),
        bold: heavy || low.contains("bold"),
        italic: f.is_italic() || low.contains("italic") || low.contains("oblique"),
    }
}

/// Highlighting snaps to the lines of text it covers; over a picture it's just the box drawn.
/// Worked out as the page is seen, so a page that's turned has its lines across too.
fn text_rects(page: &PdfPage, space: &Space, wanted: Area) -> Res<Vec<Area>> {
    let text = page.text().map_err(oops)?;
    let inside = text.chars().iter().filter_map(|c| {
        let b = space.area_to_view(&c.loose_bounds().ok()?);
        let (cx, cy) = (b.x + b.w / 2.0, b.y + b.h / 2.0);
        (cx >= wanted.x && cx <= wanted.x + wanted.w && cy >= wanted.y && cy <= wanted.y + wanted.h).then_some(b)
    }).collect::<Vec<_>>();
    let lines = in_lines(inside.into_iter(), space);
    Ok(if lines.is_empty() { vec![wanted] } else { lines })
}
/// Puts letters that follow one another into one box per line.
fn in_lines(letters: impl Iterator<Item = Area>, space: &Space) -> Vec<Area> {
    let mut lines: Vec<Area> = vec![];
    for b in letters.filter(|b| b.w > 0.0) {
        match lines.last_mut() {
            // Level with the line so far and next to it. Across a wide gap is another column.
            Some(l) if (l.y + l.h - b.y - b.h).abs() < b.h * 0.4 && (b.x - l.x - l.w).max(l.x - b.x - b.w) * space.w < b.h * space.h * 1.5 => {
                let (x, y) = (l.x.min(b.x), l.y.min(b.y));
                *l = Area { x, y, w: (l.x + l.w).max(b.x + b.w) - x, h: (l.y + l.h).max(b.y + b.h) - y };
            }
            _ => lines.push(b),
        }
    }
    lines
}

// ------------------------------------------------------------- things people want to hide

/// What to look for, and whether something that looks right is right.
struct Pattern { shape: Regex, right: fn(&str) -> bool, /** One somebody wrote, taken at its word. */ own: bool }
impl Pattern {
    fn of(kind: &str, text: &str) -> Res<Self> {
        let (shape, right): (&str, fn(&str) -> bool) = match kind {
            "email" => (r"[\p{L}\p{N}._%+'-]+@[\p{L}\p{N}-]+(?:\.[\p{L}\p{N}-]+)*\.\p{L}{2,24}", |_| true),
            "phone" => (r"(?:\+|00)?(?:\(\+?\d{1,5}\)|\d{1,5})(?:[ \u{a0}./\u{2011}-]{0,2}(?:\(\d{1,5}\)|\d{1,5})){1,8}", is_phone),
            "card" => (r"\d(?:[ \u{a0}\u{2011}-]?\d){12,18}", is_card),
            "id" => (r"(?i)\d{3}[ -]\d{2}[ -]\d{4}|[A-CEGHJ-PR-TW-Z]{2} ?\d{2} ?\d{2} ?\d{2} ?[A-D]|\d{3}\.\d{3}\.\d{3}-\d{2}|[XYZ]?-?\d{7,8}-?[A-Z]", is_id),
            "custom" => (text, |_| true),
            _ => return Err("Unknown pattern.".into()),
        };
        // What somebody types may be anything. This engine never takes long over it, and the limit keeps it small.
        let shape = RegexBuilder::new(shape).case_insensitive(kind == "custom").multi_line(true).size_limit(4 << 20).build().map_err(|_| "This pattern can't be read. Check its brackets and special characters.")?;
        Ok(Self { shape, right, own: kind == "custom" })
    }
    /// Where they are. Part of a longer word or number doesn't count, except in a pattern somebody wrote.
    fn find(&self, all: &str) -> Vec<std::ops::Range<usize>> {
        let alone = |r: &std::ops::Range<usize>| {
            let (before, after) = (all[..r.start].chars().next_back(), all[r.end..].chars().next());
            !before.is_some_and(|c| c.is_alphanumeric() || c == '_') && !after.is_some_and(|c| c.is_alphanumeric() || c == '_')
        };
        self.shape.find_iter(all).filter(|m| !m.as_str().trim().is_empty() && (self.own || alone(&m.range()) && (self.right)(m.as_str()))).map(|m| m.range()).collect()
    }
}
fn digits(s: &str) -> Vec<u32> { s.chars().filter_map(|c| c.to_digit(10)).collect() }
/// The last digit of a card's number follows from the others, so a random one is right one time in ten.
fn is_card(s: &str) -> bool {
    let d = digits(s);
    let sum: u32 = d.iter().rev().enumerate().map(|(i, n)| if i % 2 == 1 { let n = n * 2; if n > 9 { n - 9 } else { n } } else { *n }).sum();
    d.iter().any(|n| *n > 0) && sum % 10 == 0
}
/// Seven to fifteen digits, written the way people write a number to call. Dates, amounts and card numbers look alike.
fn is_phone(s: &str) -> bool {
    let d = digits(s);
    let parts: Vec<&str> = s.split(|c: char| !c.is_ascii_digit()).filter(|p| !p.is_empty()).collect();
    let lengths: Vec<usize> = parts.iter().map(|p| p.len()).collect();
    let n = |i: usize| parts[i].parse::<u32>().unwrap_or(0);
    let date = parts.len() == 3 && !s.contains(['+', '(']) && (lengths == [4, 2, 2] && n(1) <= 12 && n(2) <= 31 || lengths[2] == 4 && lengths[0] <= 2 && lengths[1] <= 2 && n(0) <= 31 && n(1) <= 31);
    // 1.234.567 is an amount, and so is 1 234 567.
    let amount = parts.len() > 1 && !s.contains(['+', '(', '-', '/']) && !s.starts_with('0') && lengths[0] <= 3 && lengths[1..].iter().all(|l| *l == 3) && d.len() < 10;
    // Without any sign of being one, only a number that starts as they do at home.
    let sign = s.contains(['+', '(']) || s.starts_with('0') || parts.len() > 1;
    (7..=15).contains(&d.len()) && sign && !date && !amount && !(d.len() >= 13 && !s.starts_with('+') && is_card(s))
}
/// Social Security (US), National Insurance (UK), CPF (Brazil), DNI and NIE (Spain).
fn is_id(s: &str) -> bool {
    let d = digits(s);
    let letters: String = s.chars().filter(|c| c.is_ascii_alphabetic()).map(|c| c.to_ascii_uppercase()).collect();
    match (d.len(), letters.len()) {
        (9, 0) => { let part = |r: std::ops::Range<usize>| d[r].iter().fold(0, |a, n| a * 10 + n); !matches!(part(0..3), 0 | 666 | 900..) && part(3..5) != 0 && part(5..9) != 0 }
        (6, 3) => !["BG", "GB", "KN", "NK", "NT", "TN", "ZZ"].contains(&&letters[..2]),
        (11, 0) => {
            let check = |n: usize| { let sum: u32 = d[..n].iter().enumerate().map(|(i, v)| v * (n + 1 - i) as u32).sum(); sum * 10 % 11 % 10 == d[n] };
            d.iter().any(|n| *n != d[0]) && check(9) && check(10)
        }
        (8, 1) | (7, 2) => {
            let first = match (letters.len(), letters.as_bytes()[0]) { (1, _) | (2, b'X') => 0, (2, b'Y') => 1, (2, b'Z') => 2, _ => return false };
            let n = d.iter().fold(if letters.len() == 2 { first } else { 0 }, |a, n| a * 10 + n);
            b"TRWAGMYFPDXBNJZSQVHLCKE"[n as usize % 23] == *letters.as_bytes().last().unwrap()
        }
        _ => false,
    }
}

/// Runs a PDF through qpdf. The options go in through a pipe, because other programs can see
/// what's on a command line and these include passwords.
fn qpdf(pdf: &[u8], options: &[String], ctx: &Ctx) -> Res<Vec<u8>> {
    let dir = tempfile::tempdir().map_err(|e| e.to_string())?;
    let from = dir.path().join("in.pdf");
    std::fs::write(&from, pdf).map_err(|e| e.to_string())?;
    qpdf_on(&from, options, ctx)
}
fn qpdf_on(from: &Path, options: &[String], ctx: &Ctx) -> Res<Vec<u8>> {
    let dir = tempfile::tempdir().map_err(|e| e.to_string())?;
    let to = dir.path().join("out.pdf");
    // Each line is an option of its own, so a password with a line break in it could be one too.
    if options.iter().any(|o| o.contains(['\n', '\r', '\0'])) { return Err("A password can't contain line breaks.".into()) }
    let mut lines = vec!["--warning-exit-0".to_string()];
    lines.extend_from_slice(options);
    lines.extend([from.display().to_string(), to.display().to_string()]);
    // It ends when the job is cancelled, and never outlives Decant.
    let done = run_with(quiet(tool("qpdf.exe")).arg("@-"), Some(&lines.join("\n")), ctx, |_| {});
    match (done, std::fs::read(&to)) {
        (Ok(()), Ok(bytes)) => Ok(bytes),
        (Err(e), _) if e == CANCELLED => Err(e),
        (done, _) => Err(format!("This PDF couldn't be processed. {}", done.err().unwrap_or_default().lines().last().unwrap_or(""))),
    }
}

/// Takes out what's left of pages that are gone. A form keeps its answers, and a tagged PDF a second copy of its text,
/// in lists of their own, so deleting the page alone leaves them in the file. After redacting, everything else that could
/// repeat the hidden words goes too: the title, the tags, and bookmarks that name them.
fn scrub(pdf: &[u8], gone: &Gone) -> Res<Vec<u8>> {
    use serde_json::{json, Map, Value};
    let all: Value = serde_json::from_slice(&qpdf(pdf, &["--json-output".into(), "--json-stream-data=none".into()], &Ctx::quiet())?).map_err(|e| e.to_string())?;
    let objects = all["qpdf"][1].as_object().ok_or("This PDF couldn't be read again after editing.")?;
    let object = |r: &str| objects.get(&format!("obj:{r}")).map(|o| if o["value"].is_null() { &o["stream"]["dict"] } else { &o["value"] }).unwrap_or(&Value::Null);
    // Anything can be written in place or as a reference like "12 0 R".
    let follow = |v: &Value| -> Value { match v.as_str() { Some(r) if r.ends_with(" R") => object(r).clone(), _ => v.clone() } };
    let list = |v: &Value| follow(v).as_array().cloned().unwrap_or_default();
    let root = objects["trailer"]["value"]["/Root"].as_str().ok_or("This PDF has no contents.")?.to_string();
    let mut catalog = object(&root).clone();
    let mut changes = Map::new();

    let (mut pages, mut boxes) = (std::collections::HashSet::new(), std::collections::HashSet::new());
    let mut next = vec![catalog["/Pages"].clone()];
    while let Some(v) = next.pop() {
        let Some(r) = v.as_str() else { continue };
        if !pages.insert(r.to_string()) { continue }
        let node = object(r);
        next.extend(list(&node["/Kids"]));
        boxes.extend(list(&node["/Annots"]).iter().filter_map(|a| a.as_str().map(String::from)));
    }

    // Answers whose box isn't on any page.
    fn stays(v: &Value, object: &dyn Fn(&str) -> Value, boxes: &std::collections::HashSet<String>, changes: &mut Map<String, Value>, deep: u8) -> bool {
        let Some(r) = v.as_str().filter(|_| deep < 60) else { return true };
        let mut node = object(r);
        let kids = match node["/Kids"].as_str() { Some(k) => object(k), None => node["/Kids"].clone() };
        let kids = kids.as_array().cloned().unwrap_or_default();
        let left: Vec<Value> = kids.iter().filter(|k| stays(k, object, boxes, changes, deep + 1)).cloned().collect();
        let keep = if kids.is_empty() { node["/Subtype"] != "/Widget" || boxes.contains(r) } else { !left.is_empty() };
        if !keep { changes.insert(format!("obj:{r}"), json!({ "value": null })); }
        else if left.len() != kids.len() { node["/Kids"] = left.into(); changes.insert(format!("obj:{r}"), json!({ "value": node })); }
        keep
    }
    let mut form = follow(&catalog["/AcroForm"]);
    if form.is_object() {
        let left: Vec<Value> = list(&form["/Fields"]).into_iter().filter(|f| stays(f, &|r| object(r).clone(), &boxes, &mut changes, 0)).collect();
        form["/Fields"] = left.into();
        // A second copy of the whole form, in another format.
        form.as_object_mut().unwrap().remove("/XFA");
        catalog["/AcroForm"] = form;
    }
    // Tags can repeat a page's text. Those that don't belong to any page that's left lose it.
    fn on_a_page(v: &Value, object: &dyn Fn(&str) -> Value, pages: &std::collections::HashSet<String>, deep: u8) -> bool {
        let node = match v.as_str() { Some(r) => object(r), None => v.clone() };
        if node["/Pg"].as_str().is_some_and(|p| pages.contains(p)) { return true }
        let kids = match node["/K"].as_str() { Some(k) => object(k), None => node["/K"].clone() };
        deep < 40 && match &kids { Value::Array(a) => a.iter().any(|k| on_a_page(k, object, pages, deep + 1)), Value::Object(_) => on_a_page(&kids, object, pages, deep + 1), _ => false }
    }
    for (name, o) in objects {
        let mut v = o["value"].clone();
        if !v["/S"].is_string() || !["/ActualText", "/Alt", "/E", "/T"].iter().any(|k| !v[*k].is_null()) { continue }
        let above = std::iter::successors(Some(v.clone()), |n| n["/P"].as_str().map(|r| object(r).clone())).take(40).any(|n| n["/Pg"].as_str().is_some_and(|p| pages.contains(p)));
        if above || on_a_page(&v, &|r| object(r).clone(), &pages, 0) { continue }
        for k in ["/ActualText", "/Alt", "/E", "/T"] { v.as_object_mut().unwrap().remove(k); }
        changes.insert(name.clone(), json!({ "value": v }));
    }
    let mut options = vec![];
    if gone.redacted {
        for k in ["/StructTreeRoot", "/MarkInfo", "/Metadata"] { catalog.as_object_mut().unwrap().remove(k); }
        options.extend(["--remove-info".to_string(), "--remove-metadata".into(), "--remove-structure".into()]);
        let plain = |v: &Value| -> String {
            let s = v.as_str().unwrap_or_default();
            s.strip_prefix("u:").map(String::from).unwrap_or_else(|| {
                let b = s.strip_prefix("b:").unwrap_or_default();
                (0..b.len() / 2).filter_map(|i| u8::from_str_radix(b.get(i * 2..i * 2 + 2)?, 16).ok()).map(char::from).collect()
            }).to_lowercase()
        };
        let (mut next, mut seen) = (vec![follow(&catalog["/Outlines"])["/First"].clone()], std::collections::HashSet::new());
        while let Some(v) = next.pop() {
            let Some(r) = v.as_str().filter(|r| seen.insert(r.to_string())) else { continue };
            let mut mark = object(r).clone();
            next.extend([mark["/Next"].clone(), mark["/First"].clone()]);
            let title = plain(&follow(&mark["/Title"]));
            if gone.words.iter().any(|w| title.contains(w.as_str())) { mark["/Title"] = "u:Redacted".into(); changes.insert(format!("obj:{r}"), json!({ "value": mark })); }
        }
    }
    changes.insert(format!("obj:{root}"), json!({ "value": catalog }));
    let dir = tempfile::tempdir().map_err(|e| e.to_string())?;
    let file = dir.path().join("changes.json");
    std::fs::write(&file, json!({ "qpdf": [all["qpdf"][0], changes] }).to_string()).map_err(|e| e.to_string())?;
    options.insert(0, format!("--update-from-json={}", file.display()));
    // Writing it again leaves out everything nothing points to any more.
    qpdf(pdf, &options, &Ctx::quiet())
}

/// What a PDF says about who made it, when and with what.
pub fn details(src: &Path) -> Res<Vec<(String, String)>> {
    let doc = open(src, None).map_err(locked)?;
    use PdfDocumentMetadataTagType as T;
    let mut all: Vec<_> = [(T::Author, "Author"), (T::Title, "Title"), (T::Subject, "Subject"), (T::Keywords, "Keywords"), (T::Creator, "Application"), (T::Producer, "PDF producer"), (T::CreationDate, "Date created"), (T::ModificationDate, "Date modified")]
        .into_iter().filter_map(|(tag, name)| Some((name.to_string(), doc.metadata().get(tag)?.value().to_string()))).filter(|(_, v)| !v.trim().is_empty()).collect();
    for (_, v) in all.iter_mut().filter(|(_, v)| v.starts_with("D:") && v.len() >= 10 && v.is_ascii()) { *v = format!("{}-{}-{}", &v[2..6], &v[6..8], &v[8..10]); }
    // Most programs write all of that a second time, along with what was done to the file and in which order.
    if has_notes(src) { all.push(("Editing notes".into(), "XMP".into())); }
    Ok(all)
}
/// Whether the whole file has notes in Adobe's format. They can be packed away with other things, so only reading the PDF properly finds them.
fn has_notes(src: &Path) -> bool {
    let object = |which: &str| -> Option<serde_json::Value> {
        let b = qpdf_on(src, &["--json-output".into(), "--json-stream-data=none".into(), format!("--json-object={which}")], &Ctx::quiet()).ok()?;
        serde_json::from_slice::<serde_json::Value>(&b).ok()?["qpdf"][1].as_object()?.values().next().map(|o| o["value"].clone())
    };
    let root = object("trailer").and_then(|t| Some(t["/Root"].as_str()?.trim_end_matches(" R").replace(' ', ",")));
    root.and_then(|r| object(&r)).is_some_and(|c| !c["/Metadata"].is_null())
}

pub fn without_details(src: &Path, ctx: &Ctx) -> Res<Vec<u8>> {
    let bytes = qpdf_on(src, &["--remove-info".into(), "--remove-metadata".into()], ctx)?;
    Ok(undated(bytes))
}

/// qpdf always leaves the date it was changed. Blanked in place, so nothing else in the file moves.
fn undated(mut bytes: Vec<u8>) -> Vec<u8> {
    if let Some(i) = bytes.windows(9).rposition(|w| w == b"/ModDate ") {
        // Right after the name, or it's written another way and the next bracket is something else's.
        if bytes.get(i + 9) == Some(&b'(') { if let Some(n) = bytes[i + 10..].iter().position(|c| *c == b')') { bytes[i + 10..i + 10 + n].fill(b' '); } }
    }
    bytes
}

#[test]
fn only_a_date_is_blanked() {
    let after = |t: &str| String::from_utf8(undated(t.as_bytes().to_vec())).unwrap();
    assert_eq!(after("/ModDate (D:2026) /Title (Kept)"), "/ModDate (      ) /Title (Kept)");
    assert_eq!(after("(a) /ModDate <FEFF> /Title (Kept)"), "(a) /ModDate <FEFF> /Title (Kept)");
    assert_eq!(after("/ModDate "), "/ModDate ");
}

// ------------------------------------------------------------- making it smaller

/// Redraws the pictures in a PDF at `dpi` as JPEGs of this quality. Text and drawings stay sharp.
fn lighter(pdf: &[u8], dpi: f32, quality: u8, ctx: &Ctx) -> Res<Vec<u8>> {
    const IMAGE: c_int = 3;
    let api = lib()?.bindings();
    let mut out = Writer::new();
    // SAFETY: handles are checked and closed before `pdf` goes away. Pixels are copied out of each
    // bitmap using the size and row length PDFium reports for it.
    unsafe {
        let doc = api.FPDF_LoadMemDocument64(pdf, None);
        if doc.is_null() { return Err("This PDF couldn't be opened.".into()); }
        let pages = api.FPDF_GetPageCount(doc);
        let mut result = Ok(());
        for n in 0..pages {
            result = ctx.check();
            if result.is_err() { break; }
            ctx.progress(n as f32 / pages as f32, &format!("Page {} of {pages}", n + 1));
            let mut page = api.FPDF_LoadPage(doc, n);
            if page.is_null() { continue; }
            let mut changed = false;
            for k in 0..api.FPDFPage_CountObjects(page) {
                let object = api.FPDFPage_GetObject(page, k);
                if api.FPDFPageObj_GetType(object) != IMAGE || api.FPDFPageObj_HasTransparency(object) != 0 { continue; }
                let old = api.FPDFImageObj_GetImageDataRaw(object, std::ptr::null_mut(), 0) as usize;
                if old < 20_000 || must_stay(api, doc, page, object) { continue; } // small ones don't matter
                let Some(img) = pixels(api, object) else { continue };
                let (mut l, mut b, mut r, mut t) = (0f32, 0f32, 0f32, 0f32);
                api.FPDFPageObj_GetBounds(object, &mut l, &mut b, &mut r, &mut t);
                let need = (r - l).max(t - b) / 72.0 * dpi;
                let k = need / img.width().max(img.height()) as f32;
                let img = if k < 0.9 { img.resize((img.width() as f32 * k).max(8.0) as u32, (img.height() as f32 * k).max(8.0) as u32, image::imageops::FilterType::Triangle) } else { img };
                let mut jpg = vec![];
                if image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpg, quality).encode_image(&img).is_err() || jpg.len() * 10 > old * 9 { continue; }
                changed |= put_jpeg(api, &mut page, object, &jpg);
            }
            if changed { api.FPDFPage_GenerateContent(page); }
            api.FPDF_ClosePage(page);
        }
        const NOT_INCREMENTAL: c_ulong = 2;
        if result.is_ok() { api.FPDF_SaveAsCopy(doc, std::ptr::from_mut(&mut out).cast(), NOT_INCREMENTAL); }
        api.FPDF_CloseDocument(doc);
        result?;
    }
    // Leaves out the old pictures, which nothing points at any more, and packs the rest.
    qpdf(&out.out, &["--object-streams=generate".into(), "--recompress-flate".into(), "--compression-level=9".into()], ctx)
}

type Api = dyn PdfiumLibraryBindings;

/// JPEG can't hold see-through parts, and it makes pure black and white scans bigger and blurrier.
/// SAFETY: `object` must be an image on `page`, which must belong to `doc`.
unsafe fn must_stay(api: &Api, doc: FPDF_DOCUMENT, page: FPDF_PAGE, object: FPDF_PAGEOBJECT) -> bool {
    let mut about: FPDF_IMAGEOBJ_METADATA = std::mem::zeroed();
    if api.FPDFImageObj_GetImageMetadata(object, page, &mut about) == 0 || about.bits_per_pixel <= 1 { return true; }
    // PDFium only applies a picture's own mask when it draws it, so draw it and look.
    let map = api.FPDFImageObj_GetRenderedBitmap(doc, page, object);
    if map.is_null() { return true; }
    let (w, h, row) = (api.FPDFBitmap_GetWidth(map) as usize, api.FPDFBitmap_GetHeight(map) as usize, api.FPDFBitmap_GetStride(map) as usize);
    let start = api.FPDFBitmap_GetBuffer(map) as *const u8;
    const BGRA: c_int = 4;
    let clear = api.FPDFBitmap_GetFormat(map) == BGRA && !start.is_null() && row >= w * 4 && {
        // The outermost pixels can be faint just from smoothing.
        std::slice::from_raw_parts(start, row * h).chunks_exact(row).skip(2).take(h.saturating_sub(4))
            .any(|r| r[..w * 4].chunks_exact(4).skip(2).take(w.saturating_sub(4)).any(|p| p[3] < 250))
    };
    api.FPDFBitmap_Destroy(map);
    clear
}

/// SAFETY: `object` must be an image on an open page.
unsafe fn pixels(api: &Api, object: FPDF_PAGEOBJECT) -> Option<DynamicImage> {
    let map = api.FPDFImageObj_GetBitmap(object);
    if map.is_null() { return None; }
    let (w, h, row) = (api.FPDFBitmap_GetWidth(map) as usize, api.FPDFBitmap_GetHeight(map) as usize, api.FPDFBitmap_GetStride(map) as usize);
    let start = api.FPDFBitmap_GetBuffer(map) as *const u8;
    let step = match api.FPDFBitmap_GetFormat(map) { 1 => 1, 2 => 3, 3 => 4, _ => 0 };
    let img = (!start.is_null() && step > 0 && row >= w * step).then(|| {
        let all = std::slice::from_raw_parts(start, row * h);
        let rows = all.chunks_exact(row).flat_map(|r| r[..w * step].chunks_exact(step));
        if step == 1 {
            image::GrayImage::from_raw(w as u32, h as u32, rows.map(|p| p[0]).collect()).map(DynamicImage::ImageLuma8)
        } else {
            image::RgbImage::from_raw(w as u32, h as u32, rows.flat_map(|p| [p[2], p[1], p[0]]).collect()).map(DynamicImage::ImageRgb8)
        }
    }).flatten();
    api.FPDFBitmap_Destroy(map);
    img
}

/// SAFETY: `object` must be an image on `page`.
unsafe fn put_jpeg(api: &Api, page: &mut FPDF_PAGE, object: FPDF_PAGEOBJECT, jpg: &[u8]) -> bool {
    unsafe extern "C" fn block(data: *mut c_void, at: c_ulong, to: *mut u8, len: c_ulong) -> c_int {
        let jpg = &*(data as *const &[u8]);
        let Some(part) = jpg.get(at as usize..at as usize + len as usize) else { return 0 };
        std::ptr::copy_nonoverlapping(part.as_ptr(), to, part.len());
        1
    }
    let mut access = FPDF_FILEACCESS { m_FileLen: jpg.len() as c_ulong, m_GetBlock: Some(block), m_Param: std::ptr::from_ref(&jpg) as *mut c_void };
    // "Inline" means PDFium copies the file now, so it needn't outlive this call.
    api.FPDFImageObj_LoadJpegFileInline(page, 1, object, &mut access) != 0
}

pub fn compress(src: &Path, opt: &Compress, st: &Staging, ctx: &Ctx) -> Res<Shrunk> {
    let pdf = std::fs::read(src).map_err(|e| e.to_string())?;
    let before = pdf.len() as u64;
    let kept = |note: String| Ok(Shrunk { output: None, before, after: before, note });
    // Only to say so at once if it's damaged or needs a password.
    drop(lib()?.load_pdf_from_byte_slice(&pdf, None).map_err(|e| locked(oops(e)))?);
    let made = match opt.target_mb {
        None => {
            let q = opt.quality.min(100) as f32 / 100.0;
            lighter(&pdf, 80.0 + 120.0 * q, (38.0 + 45.0 * q) as u8, ctx)?
        }
        Some(mb) => {
            let limit = (mb * 1_048_576.0) as usize;
            if pdf.len() <= limit { return kept(format!("Already under {mb} MB, so nothing was changed")); }
            let mut best = None;
            let mut smallest = pdf.len();
            for (dpi, quality) in [(200.0, 82), (150.0, 72), (120.0, 60), (96.0, 48), (72.0, 36)] {
                let made = lighter(&pdf, dpi, quality, ctx)?;
                smallest = smallest.min(made.len());
                if made.len() <= limit { best = Some(made); break; }
            }
            best.ok_or_else(|| format!("The smallest this PDF can go is {:.1} MB.", smallest as f64 / 1_048_576.0 + 0.05))?
        }
    };
    let after = made.len() as u64;
    if after * 100 >= before * 98 { return kept("Already well compressed, so the original was kept".into()); }
    let out = st.path(format!("{} (smaller).pdf", crate::proc::stem(src)));
    std::fs::write(&out, made).map_err(|e| e.to_string())?;
    let note = format!("{}% smaller", (100.0 * (1.0 - after as f64 / before as f64)).round());
    Ok(Shrunk { output: Some(st.commit(&out)?), before, after, note })
}

/// Writes beside the target and swaps it in, so a crash can't leave half a PDF.
fn write_whole(to: &Path, bytes: &[u8]) -> Res {
    let dir = to.parent().ok_or("Choose a folder to save in.")?;
    let blocked = |e: std::io::Error| format!("Couldn't save {}: {e}", to.display());
    let mut tmp = tempfile::NamedTempFile::new_in(dir).map_err(blocked)?;
    std::io::Write::write_all(&mut tmp, bytes).map_err(blocked)?;
    tmp.persist(to).map_err(|e| {
        if e.error.kind() == std::io::ErrorKind::PermissionDenied { format!("{} is open in another app. Close it there, or save a copy.", to.display()) } else { blocked(e.error) }
    })?;
    Ok(())
}

pub static CURRENT: Mutex<Option<Session>> = Mutex::new(None);

pub fn with<T>(f: impl FnOnce(&mut Session) -> Res<T>) -> Res<T> {
    // A panic inside one edit shouldn't lock the editor for good.
    let mut guard = CURRENT.lock().unwrap_or_else(|p| p.into_inner());
    f(guard.as_mut().ok_or("No PDF is open.")?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(kind: &str, text: &str) -> Vec<String> { Pattern::of(kind, "").unwrap().find(text).into_iter().map(|r| text[r].to_string()).collect() }

    #[test]
    fn private_things_are_recognised() {
        assert_eq!(found("email", "Write to anna.b+news@mail.example.co.uk, or (jörg@müller.de). Not @home or a@b."), ["anna.b+news@mail.example.co.uk", "jörg@müller.de"]);
        let phones = ["+44 20 7946 0958", "(555) 010-4477", "555-010-4477", "0171/1234567", "+1 (555) 010 4477", "01 23 45 67 89", "020 7946 0958", "+48 601 234 567"];
        for p in phones { assert_eq!(found("phone", &format!("Call {p}, please")), [p], "{p}"); }
        for no in ["2027-01-02", "02.01.2027", "1/2/2027", "1.234.567", "12 345 678", "4111 1111 1111 1111", "Order 12345678", "page 12", "3.14159", "AB1234567890"] { assert!(found("phone", no).is_empty(), "{no}: {:?}", found("phone", no)); }
        for c in ["4111 1111 1111 1111", "5500-0000-0000-0004", "378282246310005"] { assert_eq!(found("card", &format!("Card: {c}.")), [c]); }
        for no in ["4111 1111 1111 1112", "0000 0000 0000 0000", "94111111111111111", "12345"] { assert!(found("card", no).is_empty(), "{no}"); }
        for i in ["078-05-1120", "AB 12 34 56 C", "AB123456C", "529.982.247-25", "12345678Z", "X1234567L"] { assert_eq!(found("id", &format!("ID {i}, seen")), [i]); }
        for no in ["000-12-3456", "666-12-3456", "912-12-3456", "529.982.247-26", "12345678A", "GB123456A"] { assert!(found("id", no).is_empty(), "{no}"); }
    }
    #[test]
    fn a_pattern_of_ones_own_is_taken_at_its_word() {
        let own = |p: &str, text: &str| Pattern::of("custom", p).map(|p| p.find(text).len());
        assert_eq!(own(r"case \d+", "Case 12 and CASE 7b"), Ok(2));
        assert_eq!(own("^", "a\nb"), Ok(0), "nothing at all isn't a place");
        assert!(own("(", "").unwrap_err().contains("brackets") && Pattern::of("other", "").is_err());
    }

    #[test]
    fn older_steps_make_room_and_come_back_whole() {
        let mut n = 1u32;
        let mut noise = || (0..3 << 20).map(|_| { n ^= n << 13; n ^= n >> 17; n ^= n << 5; n as u8 }).collect::<Vec<u8>>();
        let text = b"BT /F1 12 Tf (The same words again) Tj ET\n".repeat(80_000);
        let all = [text.clone(), noise(), text, noise()];
        let snap = |b: &Vec<u8>| Snapshot { bytes: Held::Plain(b.clone()), keys: vec![], gone: Gone::default() };
        let (mut undo, mut redo): (Vec<_>, Vec<_>) = (all.iter().map(snap).collect(), vec![snap(&all[1])]);
        lighten([&mut undo, &mut redo], 100 << 20);
        assert!(undo.iter().all(|s| matches!(s.bytes, Held::Plain(_))), "there's room enough");
        lighten([&mut undo, &mut redo], 8 << 20);
        assert!(matches!(undo[0].bytes, Held::Packed(_)) && matches!(undo[1].bytes, Held::Away(..)) && undo[1].bytes.disk() == 3 << 20);
        assert!(matches!(undo[3].bytes, Held::Plain(_)) && matches!(redo[0].bytes, Held::Plain(_)), "the next ones are ready");
        assert!(undo.iter().chain(&redo).map(|s| s.bytes.memory()).sum::<usize>() < 10 << 20);
        for (s, want) in undo.iter_mut().zip(&all) { assert!(s.bytes.open().unwrap() == *want); }
    }
}
