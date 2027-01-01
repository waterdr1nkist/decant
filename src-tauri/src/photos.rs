//! Editing photos: turning, cropping, resizing, light, hiding parts, a mark on top, and taking the background away.

use crate::edit::{Enlarge, How};
use crate::erase;
use crate::frames;
use crate::images::{self, Picture};
use crate::pdf::Area;
use crate::mind::{About, Mind};
use crate::ort::{Place, Session, Tensor};
use crate::proc::{ext, stem, Com, Ctx, Gate, Res, Staging};
use crate::addons;
use image::imageops::{self, FilterType};
use image::{DynamicImage, GrayImage, Luma, Rgba, RgbaImage};
use serde::Deserialize;
use std::any::Any;
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime};
use windows::core::HSTRING;
use windows::AI::MachineLearning::LearningModel;

/// How closely the subject is looked at. Each has a model of its own.
#[derive(Deserialize, Clone, Copy, PartialEq, Debug, Default)]
#[serde(rename_all = "lowercase")]
pub enum Detail { #[default] Standard, High }

#[derive(Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Edit {
    /// Mirrored left to right, before it's turned.
    pub flip: bool,
    /// Quarter turns clockwise.
    pub turn: u8,
    /// The part to keep, as fractions of the turned picture.
    pub crop: Option<Area>,
    /// The longest side, in pixels. Never makes a photo bigger.
    pub longest: Option<u32>,
    /// Two or four times as wide and as high, instead of that.
    pub enlarge: Option<Enlarge>,
    pub mark: Option<Mark>,
    /// None keeps the background. Otherwise "clear", "blur" or a colour.
    pub back: Option<String>,
    pub detail: Detail,
    /// In steps of a camera: each is twice the light.
    pub exposure: f32,
    /// Both from -100 to 100.
    pub brightness: f32,
    pub contrast: f32,
    /// Parts nobody should be able to make out.
    pub hide: Vec<Stroke>,
    /// A format, or "same".
    pub target: String,
    pub quality: u8,
}

/// One go with the brush. Places are fractions of the photo as it came, before it's flipped or turned.
#[derive(Deserialize, Clone, Debug)]
pub struct Stroke {
    pub points: Vec<[f32; 2]>,
    /// The brush's width, as a fraction of the photo's shorter side.
    pub size: f32,
    /// Squares instead of a blur.
    #[serde(default)]
    pub pixels: bool,
    /// Takes away what's under it instead of hiding it. See erase.rs.
    #[serde(default)]
    pub erase: Option<How>,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Mark {
    pub text: String,
    /// Two letters for a corner, one for an edge, "c" for the middle, or "tile".
    pub place: String,
    /// Letter height, in percent of the picture's shorter side.
    pub size: f32,
    /// How strongly it shows, in percent.
    pub strength: f32,
}

/// The format an edited photo is saved in.
fn target(src: &Path, e: &Edit) -> &'static str {
    let own = ext(src);
    let want = match if e.target == "same" || e.target.is_empty() { own.as_str() } else { e.target.as_str() } {
        "png" | "svg" | "ico" | "gif" => "png",
        "webp" => "webp",
        "avif" => "avif",
        "tif" | "tiff" => "tiff",
        "bmp" => "bmp",
        _ => "jpg",
    };
    // These can't be see-through.
    if e.back.as_deref() == Some("clear") && matches!(want, "jpg" | "bmp") { "png" } else { want }
}

pub fn make(src: &Path, e: &Edit, st: &Staging, ctx: &Ctx) -> Res<PathBuf> {
    ctx.progress(None, "Reading photo");
    let Picture { image, about } = images::load(src, st, ctx)?;
    ctx.check()?;
    // The background is found in the whole photo as it came, where there's the most to go on.
    let mask = e.back.is_some().then(|| outline(src, &image, e.detail, ctx)).transpose()?;
    ctx.check()?;
    let image = erase::all(src, image, &e.hide, ctx)?;
    ctx.check()?;
    let image = apply(image, e, mask.as_deref(), |i, g| {
        let times = if g.times >= 4 { 4 } else { 2 };
        ctx.check()?;
        match g.how { How::Ai => frames::photo(&i, times, st.dir(), ctx), How::Basic => { ctx.progress(None, "Resizing"); frames::stretched(&i, times) } }
    })?;
    ctx.check()?;
    ctx.progress(None, "Saving");
    let t = target(src, e);
    let out = st.path(format!("{} (edited).{t}", stem(src)));
    images::write(&image, &about, t, e.quality, &out, st, ctx)?;
    Ok(out)
}

/// `grow` makes it larger, which may take an add-on.
fn apply(mut image: DynamicImage, e: &Edit, mask: Option<&GrayImage>, grow: impl FnOnce(DynamicImage, Enlarge) -> Res<DynamicImage>) -> Res<DynamicImage> {
    // First, so that a blurred background can't show what was hidden.
    if e.hide.iter().any(|s| s.erase.is_none()) {
        let mut on = image.to_rgba8();
        for s in e.hide.iter().filter(|s| s.erase.is_none()) { hide(&mut on, s); }
        image = if image.color().has_alpha() { on.into() } else { DynamicImage::ImageRgba8(on).to_rgb8().into() };
    }
    if e.exposure != 0.0 || e.brightness != 0.0 || e.contrast != 0.0 { image = relight(image, e); }
    if let (Some(back), Some(mask)) = (&e.back, mask) { image = rebuild(&image, mask, back)?; }
    if e.flip { image = image.fliph(); }
    image = match e.turn % 4 { 1 => image.rotate90(), 2 => image.rotate180(), 3 => image.rotate270(), _ => image };
    if let Some(a) = e.crop {
        let (w, h) = (image.width() as f32, image.height() as f32);
        let at = |v: f32, room: f32| (v.clamp(0.0, 1.0) * room).round() as u32;
        let (x, y) = (at(a.x, w).min(image.width() - 1), at(a.y, h).min(image.height() - 1));
        image = image.crop_imm(x, y, at(a.w, w).clamp(1, image.width() - x), at(a.h, h).clamp(1, image.height() - y));
    }
    if let Some(g) = e.enlarge { image = grow(image, g)?; }
    else if let Some(side) = e.longest.filter(|s| *s > 0 && *s < image.width().max(image.height())) {
        image = image.resize(side, side, FilterType::Lanczos3);
    }
    if let Some(m) = e.mark.as_ref().filter(|m| !m.text.trim().is_empty()) {
        let mut on = image.to_rgba8();
        stamp(&mut on, m)?;
        image = if image.color().has_alpha() { on.into() } else { DynamicImage::ImageRgba8(on).to_rgb8().into() };
    }
    Ok(image)
}

/// What a tone from 0 to 1 becomes. src/photo/tone.ts does the same sums for the preview.
fn lit(v: f32, e: &Edit) -> f32 {
    let linear = if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } * e.exposure.clamp(-3.0, 3.0).exp2();
    let v = if linear <= 0.003_130_8 { linear * 12.92 } else { 1.055 * linear.powf(1.0 / 2.4) - 0.055 } + e.brightness.clamp(-100.0, 100.0) * 0.004;
    let c = e.contrast.clamp(-100.0, 100.0) / 100.0;
    ((v.clamp(0.0, 1.0) - 0.5) * (1.0 + c * if c > 0.0 { 1.5 } else { 0.8 }) + 0.5).clamp(0.0, 1.0)
}

fn relight(mut image: DynamicImage, e: &Edit) -> DynamicImage {
    let eight = || (0..=255u32).map(|v| (lit(v as f32 / 255.0, e) * 255.0).round() as u8).collect::<Vec<_>>();
    let sixteen = || (0..=65_535u32).map(|v| (lit(v as f32 / 65_535.0, e) * 65_535.0).round() as u16).collect::<Vec<_>>();
    match &mut image {
        DynamicImage::ImageLuma8(i) => { let t = eight(); for p in i.pixels_mut() { p[0] = t[p[0] as usize]; } }
        DynamicImage::ImageRgb8(i) => { let t = eight(); for p in i.pixels_mut() { for c in &mut p.0 { *c = t[*c as usize]; } } }
        DynamicImage::ImageRgba8(i) => { let t = eight(); for p in i.pixels_mut() { for c in &mut p.0[..3] { *c = t[*c as usize]; } } }
        // More exact colours stay that way.
        DynamicImage::ImageRgb16(i) => { let t = sixteen(); for p in i.pixels_mut() { for c in &mut p.0 { *c = t[*c as usize]; } } }
        DynamicImage::ImageRgba16(i) => { let t = sixteen(); for p in i.pixels_mut() { for c in &mut p.0[..3] { *c = t[*c as usize]; } } }
        other => return relight(if other.color().has_alpha() { other.to_rgba8().into() } else { other.to_rgb8().into() }, e),
    }
    image
}

/// How coarse the squares or the blur are, in pixels. A wider brush is for something larger, which takes more to hide.
fn coarse(w: u32, h: u32, size: f32) -> f32 { (w.max(h) as f32 / 64.0).max(size.clamp(0.005, 1.0) * w.min(h) as f32 / 3.0).max(2.0) }

/// Half the brush's width, in pixels.
pub fn radius(s: &Stroke, w: u32, h: u32) -> f32 { s.size.clamp(0.005, 1.0) * w.min(h) as f32 / 2.0 }
/// A part of a photo near a stroke, and how far each of its pixels is from the middle of that stroke. Nothing if it's all outside.
pub struct Near { pub x: u32, pub y: u32, pub w: u32, pub h: u32, pub far: Vec<f32> }
/// `reach` is how far from the middle still matters. What's further may say any larger number.
pub fn near(s: &Stroke, w: u32, h: u32, reach: f32) -> Option<Near> {
    let points: Vec<(f32, f32)> = s.points.iter().filter(|p| p[0].is_finite() && p[1].is_finite()).map(|p| (p[0].clamp(-1.0, 2.0) * w as f32, p[1].clamp(-1.0, 2.0) * h as f32)).collect();
    let span = |v: &dyn Fn(&(f32, f32)) -> f32, room: u32| {
        let (low, high) = points.iter().map(v).fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v), b.max(v)));
        ((low - reach - 1.0).max(0.0) as u32, ((high + reach + 1.0).max(0.0) as u32).min(room))
    };
    if points.is_empty() { return None }
    let ((x0, x1), (y0, y1)) = (span(&|p| p.0, w), span(&|p| p.1, h));
    if x0 >= x1 || y0 >= y1 { return None }
    let (bw, bh) = (x1 - x0, y1 - y0);
    let mut far = vec![f32::MAX; (bw * bh) as usize];
    for pair in points.windows(2).chain(if points.len() == 1 { Some(&points[..]) } else { None }) {
        let (a, b) = (pair[0], pair[pair.len() - 1]);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let long = (dx * dx + dy * dy).max(1e-6);
        let side = |p: f32, q: f32, from: u32, to: u32| ((p.min(q) - reach - 1.0).max(from as f32) as u32, ((p.max(q) + reach + 2.0).max(0.0) as u32).min(to));
        let ((ax, bx), (ay, by)) = (side(a.0, b.0, x0, x1), side(a.1, b.1, y0, y1));
        for y in ay..by { for x in ax..bx {
            let (px, py) = (x as f32 + 0.5 - a.0, y as f32 + 0.5 - a.1);
            let k = ((px * dx + py * dy) / long).clamp(0.0, 1.0);
            let had = &mut far[((y - y0) * bw + x - x0) as usize];
            *had = had.min((px - k * dx).hypot(py - k * dy));
        } }
    }
    Some(Near { x: x0, y: y0, w: bw, h: bh, far })
}

/// Makes what's under the brush unreadable. src/photo/draw.ts shows the same.
fn hide(on: &mut RgbaImage, s: &Stroke) {
    let (w, h) = on.dimensions();
    let r = radius(s, w, h);
    let Some(Near { x: x0, y: y0, w: bw, h: bh, far }) = near(s, w, h, r) else { return };
    let (x1, y1) = (x0 + bw, y0 + bh);
    let size = coarse(w, h, s.size);
    // What's there before the brush, with a margin: a blur reaches out, and squares start from the photo's corner.
    let (mx, my, step) = if s.pixels { let step = size.round() as u32; (x0 / step * step, y0 / step * step, step) } else { let m = (size * 3.0) as u32; (x0.saturating_sub(m), y0.saturating_sub(m), 0) };
    let (ex, ey) = if s.pixels { (x1.next_multiple_of(step).min(w), y1.next_multiple_of(step).min(h)) } else { let m = (size * 3.0) as u32; ((x1 + m).min(w), (y1 + m).min(h)) };
    let mut part = imageops::crop_imm(on, mx, my, ex - mx, ey - my).to_image();
    // What's see-through has no colour to give.
    for p in part.pixels_mut() { let a = p[3] as u32; for c in &mut p.0[..3] { *c = (*c as u32 * a / 255) as u8; } }
    let soft = if s.pixels {
        let (cw, ch) = (part.width().div_ceil(step), part.height().div_ceil(step));
        let mut sums = vec![[0u64; 5]; (cw * ch) as usize];
        for (x, y, p) in part.enumerate_pixels() { let t = &mut sums[(y / step * cw + x / step) as usize]; for c in 0..4 { t[c] += p[c] as u64; } t[4] += 1; }
        RgbaImage::from_fn(part.width(), part.height(), |x, y| { let t = sums[(y / step * cw + x / step) as usize]; Rgba([0, 1, 2, 3].map(|c| (t[c] / t[4].max(1)) as u8)) })
    } else {
        // Blurring a small copy looks the same and is far quicker.
        let k = (4.0 / size).min(1.0);
        let small = imageops::resize(&part, ((part.width() as f32 * k) as u32).max(1), ((part.height() as f32 * k) as u32).max(1), FilterType::Triangle);
        imageops::resize(&imageops::blur(&small, size * k), part.width(), part.height(), FilterType::Triangle)
    };
    for y in y0..y1 { for x in x0..x1 {
        // How much of this pixel the brush covers.
        let c = (r + 0.5 - far[((y - y0) * bw + x - x0) as usize]).clamp(0.0, 1.0);
        if c == 0.0 { continue }
        let (s, p) = (soft.get_pixel(x - mx, y - my), on.get_pixel_mut(x, y));
        let a = (s[3] as u32).max(1);
        for i in 0..4 { let to = if i < 3 { (s[i] as u32 * 255 / a).min(255) as f32 } else { s[3] as f32 }; p[i] = (p[i] as f32 * (1.0 - c) + to * c).round() as u8; }
    } }
}

fn stamp(on: &mut RgbaImage, m: &Mark) -> Res {
    use resvg::{tiny_skia, usvg};
    let (w, h) = on.dimensions();
    let size = (w.min(h) as f32 * m.size.clamp(1.0, 40.0) / 100.0).max(6.0);
    // Counted before it's made safe for XML, where an & takes five letters.
    let letters = m.text.trim().chars().count() as f32;
    let text: String = m.text.trim().chars().map(|c| match c { '&' => "&amp;".into(), '<' => "&lt;".into(), '>' => "&gt;".into(), c if c.is_control() => " ".into(), c => c.to_string() }).collect();
    let edge = size * 0.7;
    // White with a thin dark outline can be read on anything.
    let line = |x: f32, y: f32, anchor: &str, more: &str| format!(
        r##"<text x="{x}" y="{y}" text-anchor="{anchor}" {more} font-family="Segoe UI" font-weight="600" font-size="{size}" fill="#fff" stroke="#000" stroke-opacity="0.45" stroke-width="{}" paint-order="stroke">{text}</text>"##, size * 0.07);
    // One line only needs a strip as high as itself. Repeated, it needs the whole picture.
    let tiled = m.place == "tile";
    let tall = if tiled { h } else { (size * 1.5).ceil() as u32 };
    let body = if tiled {
        let (step_x, step_y) = (letters * size * 0.6 + size * 2.5, size * 3.4);
        let reach = (w + h) as f32;
        let mut all = String::new();
        let (mut y, mut n) = (-reach, 0);
        while y < reach {
            let mut x = -reach + if n % 2 == 0 { 0.0 } else { step_x / 2.0 };
            while x < reach { all += &line(x, y, "start", ""); x += step_x; }
            y += step_y;
            n += 1;
        }
        format!(r#"<g transform="translate({} {}) rotate(-28)">{all}</g>"#, w / 2, h / 2)
    } else {
        let (x, anchor) = if m.place.contains('l') { (edge, "start") } else if m.place.contains('r') { (w as f32 - edge, "end") } else { (w as f32 / 2.0, "middle") };
        line(x, size * 1.08, anchor, "")
    };
    let svg = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{tall}">{body}</svg>"#);
    let fonts = usvg::FontdbResolver::system();
    let resolvers = usvg::Resolvers { font: &fonts, ..Default::default() };
    let tree = usvg::Tree::from_str(&svg, &usvg::Options::default(), &resolvers).map_err(|e| e.to_string())?;
    let mut map = tiny_skia::Pixmap::new(w, tall).ok_or("This photo is too large to watermark.")?;
    resvg::render(&tree, tiny_skia::Transform::identity(), &mut map.as_mut());
    let strength = m.strength.clamp(0.0, 100.0) / 100.0;
    let top = if tiled { 0.0 } else if m.place.starts_with('t') { edge * 0.6 } else if m.place.starts_with('b') { h as f32 - tall as f32 - edge * 0.4 } else { (h as f32 - tall as f32) / 2.0 }.round() as i64;
    let mark = RgbaImage::from_fn(w, tall, |x, y| {
        let c = map.pixel(x, y).unwrap().demultiply();
        Rgba([c.red(), c.green(), c.blue(), (c.alpha() as f32 * strength).round() as u8])
    });
    imageops::overlay(on, &mark, 0, top as i64);
    Ok(())
}

// ---------------------------------------------------------------- backgrounds

/// Finds the subject of a photo. A smaller U²-Net, run by the machine learning that's part of Windows.
const MODEL: &str = "bg-remover";
/// Closes the model, so its file can be deleted or moved. It isn't opened again for as long as what this gives is kept.
pub fn let_go() -> Box<dyn Any> {
    let _com = Com::start();
    let mut k = kept();
    k.mind = None;
    k.masks.clear();
    Box::new(k)
}

static ABOUT: About = About {
    open: || LearningModel::LoadFromFilePath(&HSTRING::from(addons::file(MODEL).as_os_str())).map_err(say), shape: &[1, 3, N as i64, N as i64], out: (N * N) as usize, slow: 0.3, say,
    bad: NOTHING, best: Mutex::new(None),
};
fn say(e: windows::core::Error) -> String { format!("Windows couldn't run the background remover: {}", e.message()) }

/// A file as it was: where, how long, and when it last changed. And how closely it was looked at.
type Was = (PathBuf, u64, Option<SystemTime>, Detail);
/// Kept between photos, because loading the model takes longer than using it, and because a photo that was just looked at is
/// usually saved next. Neither stays for good: a game may want the memory.
struct Kept { mind: Option<Mind>, masks: VecDeque<(Was, Arc<GrayImage>)>, used: Option<Instant>, watched: bool }
static KEPT: Mutex<Kept> = Mutex::new(Kept { mind: None, masks: VecDeque::new(), used: None, watched: false });
const MASKS: usize = 3;
const MIND_STAYS: Duration = Duration::from_secs(20);
const MASKS_STAY: Duration = Duration::from_secs(600);
fn kept() -> MutexGuard<'static, Kept> { KEPT.lock().unwrap_or_else(|p| p.into_inner()) }
impl Kept {
    fn recall(&mut self, was: &Was, size: (u32, u32)) -> Option<Arc<GrayImage>> {
        let i = self.masks.iter().position(|(w, m)| w == was && m.dimensions() == size)?;
        let found = self.masks.remove(i)?;
        self.masks.push_back(found.clone());
        Some(found.1)
    }
    fn remember(&mut self, was: Was, mask: Arc<GrayImage>) {
        self.masks.retain(|(w, _)| *w != was);
        self.masks.push_back((was, mask));
        if self.masks.len() > MASKS { self.masks.pop_front(); }
    }
    /// Called after every use. One thread waits for things to go quiet, then tidies up and ends.
    fn touch(&mut self) {
        self.used = Some(Instant::now());
        if std::mem::replace(&mut self.watched, true) { return }
        std::thread::spawn(|| {
            let _com = Com::start();
            loop {
                std::thread::sleep(Duration::from_secs(5));
                let mut k = kept();
                let quiet = k.used.map_or(MASKS_STAY, |u| u.elapsed());
                if quiet >= MIND_STAYS { k.mind = None; }
                if quiet >= MASKS_STAY || (k.mind.is_none() && k.masks.is_empty()) { k.masks.clear(); k.watched = false; return }
            }
        });
    }
}

/// How much each pixel of a photo belongs to the subject. Worked out once for each photo.
fn outline(src: &Path, img: &DynamicImage, detail: Detail, ctx: &Ctx) -> Res<Arc<GrayImage>> {
    let was = std::fs::metadata(src).ok().map(|m| (src.to_path_buf(), m.len(), m.modified().ok(), detail));
    if let Some(found) = was.as_ref().and_then(|w| kept().recall(w, (img.width(), img.height()))) { return Ok(found) }
    let made = Arc::new(match detail { Detail::Standard => subject(img, ctx), Detail::High => subject_closely(img, ctx) }?);
    let mut k = kept();
    if let Some(w) = was { k.remember(w, made.clone()); }
    k.touch();
    Ok(made)
}

/// The side of the picture the model looks at, and of its answer.
const N: u32 = 320;
const NOTHING: &str = "No clear subject was found in this photo.";
/// The middle and the spread of the reds, greens and blues a model was taught with.
type Taught = [(f32, f32); 3];
const USUAL: Taught = [(0.485, 0.229), (0.456, 0.224), (0.406, 0.225)];
/// What a model looks at: a square with all of the reds, then the greens and the blues.
fn square(img: &DynamicImage, n: u32, taught: Taught) -> Vec<f32> {
    let small = images::on_white(&img.resize_exact(n, n, FilterType::Triangle));
    let top = small.as_raw().iter().copied().max().unwrap_or(1).max(1) as f32;
    let mut data = Vec::with_capacity((n * n * 3) as usize);
    for (c, (mean, spread)) in taught.into_iter().enumerate() {
        data.extend(small.pixels().map(|p| (p[c] as f32 / top - mean) / spread));
    }
    data
}
/// How much each pixel belongs to the subject.
fn subject(img: &DynamicImage, ctx: &Ctx) -> Res<GrayImage> {
    let _com = Com::start();
    let data = square(img, N, USUAL);
    let found = {
        // Before the lock: whoever removes an add-on holds both, this one last.
        addons::need(MODEL, ctx)?;
        let mut k = kept();
        ctx.check()?;
        ctx.progress(None, "Finding the subject");
        let found = k.mind.get_or_insert_with(|| Mind::new(&ABOUT)).run(&data);
        k.touch();
        found?
    };
    ctx.check()?;
    Ok(refine(img, &spread(&found[..(N * N) as usize])?, N, 900, 110))
}
/// From nothing to surely, however sure the model was at most.
fn spread(said: &[f32]) -> Res<Vec<f32>> {
    let (low, high) = said.iter().fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
    if !(high - low > 0.05) || !(high - low).is_finite() { return Err(NOTHING.into()); }
    Ok(said.iter().map(|v| (v - low) / (high - low)).collect())
}

/// A larger one (IS-Net), which sees hair, spokes and leaves. Windows can't run it well, so the add-on that other add-ons need does.
const CLOSE: &str = "bg-remover-hd";
const CLOSE_N: u32 = 1024;
const CLOSE_TAUGHT: Taught = [(0.5, 1.0); 3];
/// What it takes up on a graphics card while it works. With less than this free, a game would have to make way for it, so the processor does it.
const CLOSE_ROOM: u64 = 1 << 30;
/// One at a time, however many photos are being saved.
static CLOSELY: Gate = Gate::new(1);

fn subject_closely(img: &DynamicImage, ctx: &Ctx) -> Res<GrayImage> {
    addons::need(CLOSE, ctx)?;
    let data = Tensor::Float(square(img, CLOSE_N, CLOSE_TAUGHT), vec![1, 3, CLOSE_N as i64, CLOSE_N as i64]);
    let _mine = CLOSELY.enter(ctx)?;
    ctx.progress(None, "Finding the subject");
    // It's closed as soon as it has answered, which gives everything back. Opening it again takes a second.
    let think = |place| Session::open(&addons::file(CLOSE), place)?.run(&[("input_image", &data)], &["output_image"]);
    let card = crate::ort::room() >= CLOSE_ROOM;
    let found = if card { think(Place::Card).or_else(|_| { ctx.check()?; think(Place::Cores) }) } else { think(Place::Cores) }?;
    ctx.check()?;
    closely(img, found.into_iter().next().ok_or(NOTHING)?.floats()?)
}
fn closely(img: &DynamicImage, said: Vec<f32>) -> Res<GrayImage> {
    if said.len() != (CLOSE_N * CLOSE_N) as usize || said.iter().any(|v| !v.is_finite()) { return Err("The background remover gave an answer that makes no sense. Repair it in Settings, under Add-ons.".into()) }
    Ok(refine(img, &spread(&said)?, CLOSE_N, 1800, 450))
}

/// The model answers in `n` by `n` dots. This follows the photo's own edges to turn that into a sharp outline
/// (a guided filter, He et al. 2010): in every small area the outline is a straight-line function of brightness.
/// It's worked out in a copy no larger than `side`, and `part` says how small the areas are. A rougher answer needs larger ones.
fn refine(img: &DynamicImage, rough: &[f32], n: u32, side: u32, part: u32) -> GrayImage {
    let k = (side as f32 / img.width().max(img.height()) as f32).min(1.0);
    let (w, h) = (((img.width() as f32 * k) as u32).max(1), ((img.height() as f32 * k) as u32).max(1));
    let guide: Vec<f32> = img.resize_exact(w, h, FilterType::Triangle).to_luma8().as_raw().iter().map(|v| *v as f32 / 255.0).collect();
    let mask: Vec<f32> = (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).map(|(x, y)| at(rough, n, n, (x as f32 + 0.5) / w as f32, (y as f32 + 0.5) / h as f32)).collect();
    let r = (w.max(h) / part).max(2) as usize;
    let mean = |v: &[f32]| blur(v, w as usize, h as usize, r);
    let times = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(a, b)| a * b).collect::<Vec<_>>();
    let (mi, mp, mii, mip) = (mean(&guide), mean(&mask), mean(&times(&guide, &guide)), mean(&times(&guide, &mask)));
    let a: Vec<f32> = (0..mi.len()).map(|i| (mip[i] - mi[i] * mp[i]) / (mii[i] - mi[i] * mi[i] + 4e-4)).collect();
    let b: Vec<f32> = (0..mi.len()).map(|i| mp[i] - a[i] * mi[i]).collect();
    let (a, b) = (mean(&a), mean(&b));
    let full = img.to_luma8();
    GrayImage::from_fn(img.width(), img.height(), |x, y| {
        let (u, v) = ((x as f32 + 0.5) / img.width() as f32, (y as f32 + 0.5) / img.height() as f32);
        let s = at(&a, w, h, u, v) * full.get_pixel(x, y)[0] as f32 / 255.0 + at(&b, w, h, u, v);
        // Nearly in is in and nearly out is out, so no haze is left behind.
        let s = ((s - 0.1) / 0.8).clamp(0.0, 1.0);
        Luma([(s * s * (3.0 - 2.0 * s) * 255.0).round() as u8])
    })
}

/// Reads between the dots of a small picture. `u` and `v` go from 0 to 1.
fn at(p: &[f32], w: u32, h: u32, u: f32, v: f32) -> f32 {
    let (x, y) = ((u * w as f32 - 0.5).clamp(0.0, (w - 1) as f32), (v * h as f32 - 0.5).clamp(0.0, (h - 1) as f32));
    let (x0, y0) = (x as usize, y as usize);
    let (x1, y1) = ((x0 + 1).min(w as usize - 1), (y0 + 1).min(h as usize - 1));
    let (fx, fy, w) = (x - x0 as f32, y - y0 as f32, w as usize);
    (p[y0 * w + x0] * (1.0 - fx) + p[y0 * w + x1] * fx) * (1.0 - fy) + (p[y1 * w + x0] * (1.0 - fx) + p[y1 * w + x1] * fx) * fy
}

/// The average of the square around each dot, at the same cost for any size of square.
fn blur(v: &[f32], w: usize, h: usize, r: usize) -> Vec<f32> {
    let pass = |v: &[f32], count: usize, len: usize, step: usize, across: usize| {
        let mut out = vec![0.0; v.len()];
        for line in 0..count {
            let i = |k: usize| line * across + k * step;
            let (mut sum, mut held) = (0.0f64, 0usize);
            for k in 0..len.min(r) { sum += v[i(k)] as f64; held += 1; }
            for k in 0..len {
                if k + r < len { sum += v[i(k + r)] as f64; held += 1; }
                if k > r { sum -= v[i(k - r - 1)] as f64; held -= 1; }
                out[i(k)] = (sum / held as f64) as f32;
            }
        }
        out
    };
    pass(&pass(v, h, w, 1, w), w, h, w, 1)
}

fn colour(hex: &str) -> Option<[u8; 3]> {
    let n = u32::from_str_radix(hex.strip_prefix('#').filter(|h| h.len() == 6)?, 16).ok()?;
    Some([(n >> 16) as u8, (n >> 8) as u8, n as u8])
}

fn rebuild(img: &DynamicImage, mask: &GrayImage, back: &str) -> Res<DynamicImage> {
    let mut top = img.to_rgba8();
    for (p, m) in top.pixels_mut().zip(mask.pixels()) { p[3] = (p[3] as u32 * m[0] as u32 / 255) as u8; }
    if back == "clear" { return Ok(top.into()); }
    let under = if back == "blur" {
        // Blurring a small copy looks the same and is far quicker.
        let small = images::on_white(&img.thumbnail(700, 700));
        let soft = imageops::blur(&small, small.width().max(small.height()) as f32 / 60.0);
        imageops::resize(&soft, img.width(), img.height(), FilterType::Triangle)
    } else {
        image::RgbImage::from_pixel(img.width(), img.height(), image::Rgb(colour(back).ok_or("Unknown colour.")?))
    };
    Ok(image::RgbImage::from_fn(img.width(), img.height(), |x, y| {
        let (t, u) = (top.get_pixel(x, y), under.get_pixel(x, y));
        let a = t[3] as u32;
        image::Rgb([0, 1, 2].map(|i| ((t[i] as u32 * a + u[i] as u32 * (255 - a) + 127) / 255) as u8))
    }).into())
}

/// A picture for the window: its real width and height as two numbers, then a smaller JPEG or PNG.
pub fn preview(src: &Path, cut: Option<Detail>, ctx: &Ctx) -> Res<Vec<u8>> {
    let st = Staging::new(&std::env::temp_dir())?;
    let img = images::load(src, &st, ctx)?.plain();
    let small = if img.width().max(img.height()) > 1600 { img.resize(1600, 1600, FilterType::Triangle) } else { img.clone() };
    // Found in the whole photo, so that saving it needs nothing more.
    let small = if let Some(detail) = cut { let m = outline(src, &img, detail, ctx)?; rebuild(&small, &imageops::resize(&*m, small.width(), small.height(), FilterType::Triangle), "clear")? } else { small };
    let mut out = [img.width().to_le_bytes(), img.height().to_le_bytes()].concat();
    let mut file = std::io::Cursor::new(vec![]);
    if small.color().has_alpha() { small.to_rgba8().write_to(&mut file, image::ImageFormat::Png) }
    else { image::codecs::jpeg::JpegEncoder::new_with_quality(&mut file, 90).encode_image(&small.to_rgb8()) }.map_err(|e| e.to_string())?;
    out.extend(file.into_inner());
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn photo() -> DynamicImage { image::RgbImage::from_fn(320, 200, |x, y| if (x / 2 + y / 2) % 2 == 0 { image::Rgb([20, 20, 20]) } else { image::Rgb([220, 220, 220]) }).into() }

    /// The page shows the same numbers: see tests/photo.test.ts.
    #[test]
    fn light_changes_as_the_preview_says() {
        let at = |exposure, brightness, contrast, v: u32| { let e = Edit { exposure, brightness, contrast, ..Default::default() }; (lit(v as f32 / 255.0, &e) * 255.0).round() as u8 };
        assert_eq!([at(0.0, 0.0, 0.0, 77), at(1.0, 0.0, 0.0, 100), at(-1.0, 0.0, 0.0, 100), at(0.0, 50.0, 0.0, 100), at(0.0, 0.0, 50.0, 100), at(0.0, 0.0, -50.0, 100), at(0.5, -20.0, 30.0, 180)], [77, 138, 71, 151, 79, 111, 218]);
        let bright = apply(photo(), &Edit { brightness: 25.0, ..Default::default() }, None, |i, _| Ok(i)).unwrap().to_rgb8();
        assert_eq!((bright.get_pixel(0, 0)[0], bright.get_pixel(2, 0)[0]), (46, 246));
        // 16-bit photos stay 16-bit, and see-through stays see-through.
        let deep = apply(photo().to_rgba16().into(), &Edit { exposure: 1.0, ..Default::default() }, None, |i, _| Ok(i)).unwrap();
        assert!(matches!(&deep, DynamicImage::ImageRgba16(i) if i.get_pixel(0, 0)[3] == u16::MAX && i.get_pixel(0, 0)[0] > 20 * 257));
    }

    #[test]
    fn the_brush_hides_what_it_touches_and_nothing_else() {
        let was = photo().to_rgb8();
        for pixels in [false, true] {
            let edit = Edit { hide: vec![Stroke { points: vec![[0.25, 0.5], [0.5, 0.5]], size: 0.3, pixels, erase: None }], ..Default::default() };
            let now = apply(photo(), &edit, None, |i, _| Ok(i)).unwrap().to_rgb8();
            // The brush is 60 pixels wide, from 80 to 160 along the middle.
            for (x, y) in [(80, 100), (120, 80), (120, 125), (160, 100), (55, 100)] { let v = now.get_pixel(x, y)[0]; assert!((90..=150).contains(&v), "{pixels} {x},{y}: {v}"); }
            for (x, y) in [(0, 0), (120, 65), (120, 135), (45, 100), (195, 100), (319, 199)] { assert_eq!(now.get_pixel(x, y), was.get_pixel(x, y), "{pixels} {x},{y}"); }
        }
        // A single tap, and one that runs off the photo.
        for points in [vec![[0.5, 0.5]], vec![[0.9, 0.9], [1.4, 1.5]]] { assert_ne!(apply(photo(), &Edit { hide: vec![Stroke { points, size: 0.1, pixels: true, erase: None }], ..Default::default() }, None, |i, _| Ok(i)).unwrap().to_rgb8(), was); }
        for points in [vec![], vec![[f32::NAN, 0.5]], vec![[1.9, 1.9]]] { assert_eq!(apply(photo(), &Edit { hide: vec![Stroke { points, size: 0.1, pixels: false, erase: None }], ..Default::default() }, None, |i, _| Ok(i)).unwrap().to_rgb8(), was); }
    }

    /// Repeated marks are as far apart as their letters need, and an & is one letter. In XML it's five.
    #[test]
    fn a_tiled_mark_counts_letters_as_they_look() {
        let ink = |text: &str| {
            let mut on = RgbaImage::from_pixel(900, 600, Rgba([0, 0, 0, 255]));
            stamp(&mut on, &Mark { text: text.into(), place: "tile".into(), size: 5.0, strength: 100.0 }).unwrap();
            on.pixels().filter(|p| p[0] > 128).count() as f32
        };
        // As wide as each other in this font, more or less. With the bug there'd be less than half as many.
        let (and, plain) = (ink("&&&&&&&&"), ink("GGGGGGGG"));
        assert!((0.7..1.6).contains(&(and / plain)), "{and} {plain}");
    }

    /// A job from before there was any of this.
    #[test]
    fn old_edits_still_open() {
        let e: Edit = serde_json::from_str(r#"{"flip":false,"turn":1,"crop":null,"longest":null,"mark":null,"back":null,"target":"same","quality":90}"#).unwrap();
        assert!(e.hide.is_empty() && e.exposure == 0.0 && e.turn == 1 && e.detail == Detail::Standard);
        assert!(serde_json::from_str::<Edit>(r#"{"back":"clear","detail":"high"}"#).unwrap().detail == Detail::High);
    }

    #[test]
    fn a_model_gets_a_square_around_the_middle() {
        let data = square(&image::RgbImage::from_fn(40, 20, |x, _| if x < 20 { image::Rgb([255, 0, 0]) } else { image::Rgb([0, 0, 255]) }).into(), 8, USUAL);
        assert_eq!(data.len(), 3 * 64);
        let near = |a: f32, b: f32| (a - b).abs() < 1e-3;
        // Red on the left and blue on the right, each in a sheet of its own.
        assert!(near(data[0], (1.0 - 0.485) / 0.229) && near(data[7], -0.485 / 0.229) && near(data[64], -0.456 / 0.224) && near(data[128], -0.406 / 0.225) && near(data[135], (1.0 - 0.406) / 0.225));
        // The brightest there is counts as white, so a dark photo isn't all shadow.
        let dark: DynamicImage = image::RgbImage::from_pixel(9, 9, image::Rgb([50, 50, 50])).into();
        assert!(near(square(&dark, 4, USUAL)[0], (1.0 - 0.485) / 0.229));
        // The detailed one only wants them around the middle.
        assert!(square(&dark, 4, CLOSE_TAUGHT).iter().all(|v| near(*v, 0.5)));
    }
    #[test]
    fn a_close_answer_becomes_an_outline_as_large_as_the_photo() {
        let n = CLOSE_N as usize;
        // The left half is the subject.
        let said: Vec<f32> = (0..n * n).map(|i| if i % n < n / 2 { 0.8 } else { 0.1 }).collect();
        let img: DynamicImage = image::RgbImage::from_fn(600, 300, |x, _| if x < 300 { image::Rgb([200, 180, 160]) } else { image::Rgb([20, 30, 40]) }).into();
        let m = closely(&img, said).unwrap();
        assert_eq!(m.dimensions(), (600, 300));
        for (x, want) in [(0, 255), (290, 255), (310, 0), (599, 0)] { assert_eq!(m.get_pixel(x, 150)[0], want, "{x}"); }
        // It sees the same everywhere, or it isn't an answer.
        assert_eq!(closely(&img, vec![0.3; n * n]).unwrap_err(), NOTHING);
        assert!(closely(&img, vec![1.0; 9]).is_err());
        let mut odd = vec![1.0; n * n];
        odd[7] = f32::NAN;
        assert!(closely(&img, odd).is_err());
    }

    #[test]
    fn only_the_last_outlines_are_kept() {
        let mut k = Kept { mind: None, masks: VecDeque::new(), used: None, watched: true };
        let was = |n: u64| (PathBuf::from("a.jpg"), n, None, Detail::Standard);
        for n in 0..3 { k.remember(was(n), Arc::new(GrayImage::new(4, 4))); }
        assert!(k.recall(&was(0), (4, 4)).is_some() && k.recall(&was(0), (5, 4)).is_none());
        k.remember(was(3), Arc::new(GrayImage::new(4, 4)));
        assert!(k.recall(&was(0), (4, 4)).is_some() && k.recall(&was(1), (4, 4)).is_none() && k.recall(&was(3), (4, 4)).is_some());
        // The same photo, looked at more closely, is another outline.
        let close = (PathBuf::from("a.jpg"), 3, None, Detail::High);
        assert!(k.recall(&close, (4, 4)).is_none());
        k.remember(close.clone(), Arc::new(GrayImage::from_pixel(4, 4, Luma([9]))));
        assert!(k.recall(&close, (4, 4)).unwrap().get_pixel(0, 0)[0] == 9 && k.recall(&was(3), (4, 4)).unwrap().get_pixel(0, 0)[0] == 0);
    }

    /// DECANT_ORT has the runtime, DECANT_CLOSE the model, DECANT_PHOTOS photos, and what's made of them goes in DECANT_OUT.
    #[test]
    #[ignore = "needs the model"]
    fn a_subject_is_cut_out_closely() {
        let dir = |n: &str| PathBuf::from(std::env::var_os(n).unwrap());
        addons::stand_in("onnx-directml", dir("DECANT_ORT"));
        addons::stand_in(CLOSE, dir("DECANT_CLOSE"));
        addons::stand_in(MODEL, dir("DECANT_CLOSE"));
        for f in std::fs::read_dir(dir("DECANT_PHOTOS")).unwrap().flatten().map(|f| f.path()) {
            for detail in [Detail::High, Detail::Standard] {
                let start = Instant::now();
                let first = preview(&f, Some(detail), &Ctx::silent());
                let took = start.elapsed().as_secs_f64();
                let again = Instant::now();
                let second = preview(&f, Some(detail), &Ctx::silent());
                assert!(first.is_ok(), "{} {detail:?}: {first:?}", stem(&f));
                println!("{} {detail:?}: {took:.2} s, then {:.2} s {}", stem(&f), again.elapsed().as_secs_f64(), first.as_ref().err().cloned().unwrap_or_default());
                assert_eq!(first, second);
                // On pink, where anything left over shows.
                if let Ok(b) = first {
                    let mut pink = RgbaImage::from_pixel(1, 1, Rgba([255, 0, 200, 255]));
                    let cut = image::load_from_memory(&b[8..]).unwrap().to_rgba8();
                    pink = imageops::resize(&pink, cut.width(), cut.height(), FilterType::Nearest);
                    imageops::overlay(&mut pink, &cut, 0, 0);
                    pink.save(dir("DECANT_OUT").join(format!("{}-{detail:?}.png", stem(&f)))).unwrap();
                }
            }
        }
        println!("{} MB free on the card", crate::ort::room() >> 20);
        // Nothing is open any more, or this would say that it's busy.
        assert!(crate::ort::let_go().is_ok());
    }

    #[test]
    #[ignore = "needs the model"]
    fn the_model_is_timed() {
        addons::stand_in(MODEL, PathBuf::from(std::env::var_os("DECANT_MODEL").unwrap()));
        let _com = Com::start();
        Mind::time(&ABOUT, &vec![0.1; (3 * N * N) as usize]);
    }
}
