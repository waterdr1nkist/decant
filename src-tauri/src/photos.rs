//! Editing photos: turning, cropping, resizing, a mark on top, and taking the background away.

use crate::images::{self, Picture};
use crate::pdf::Area;
use crate::proc::{ext, plain, stem, Ctx, Res, Staging};
use crate::net;
use image::imageops::{self, FilterType};
use image::{DynamicImage, GrayImage, Luma, Rgba, RgbaImage};
use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use windows::core::{Interface, HSTRING};
use windows::AI::MachineLearning::{LearningModel, LearningModelBinding, LearningModelSession, TensorFloat};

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
    pub mark: Option<Mark>,
    /// None keeps the background. Otherwise "clear", "blur" or a colour.
    pub back: Option<String>,
    /// A format, or "same".
    pub target: String,
    pub quality: u8,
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
    let image = apply(image, e, ctx)?;
    ctx.check()?;
    ctx.progress(None, "Saving");
    let t = target(src, e);
    let out = st.path(format!("{} (edited).{t}", stem(src)));
    images::write(&image, &about, t, e.quality, &out, st, ctx)?;
    Ok(out)
}

pub fn apply(mut image: DynamicImage, e: &Edit, ctx: &Ctx) -> Res<DynamicImage> {
    // The background is found in the whole photo, where there's the most to go on.
    if let Some(back) = &e.back { image = rebuild(&image, back, ctx)?; }
    if e.flip { image = image.fliph(); }
    image = match e.turn % 4 { 1 => image.rotate90(), 2 => image.rotate180(), 3 => image.rotate270(), _ => image };
    if let Some(a) = e.crop {
        let (w, h) = (image.width() as f32, image.height() as f32);
        let at = |v: f32, room: f32| (v.clamp(0.0, 1.0) * room).round() as u32;
        let (x, y) = (at(a.x, w).min(image.width() - 1), at(a.y, h).min(image.height() - 1));
        image = image.crop_imm(x, y, at(a.w, w).clamp(1, image.width() - x), at(a.h, h).clamp(1, image.height() - y));
    }
    if let Some(side) = e.longest.filter(|s| *s > 0 && *s < image.width().max(image.height())) {
        image = image.resize(side, side, FilterType::Lanczos3);
    }
    if let Some(m) = e.mark.as_ref().filter(|m| !m.text.trim().is_empty()) {
        let mut on = image.to_rgba8();
        stamp(&mut on, m)?;
        image = if image.color().has_alpha() { on.into() } else { DynamicImage::ImageRgba8(on).to_rgb8().into() };
    }
    Ok(image)
}

fn stamp(on: &mut RgbaImage, m: &Mark) -> Res {
    use resvg::{tiny_skia, usvg};
    let (w, h) = on.dimensions();
    let size = (w.min(h) as f32 * m.size.clamp(1.0, 40.0) / 100.0).max(6.0);
    let text: String = m.text.trim().chars().map(|c| match c { '&' => "&amp;".into(), '<' => "&lt;".into(), '>' => "&gt;".into(), c if c.is_control() => " ".into(), c => c.to_string() }).collect();
    let edge = size * 0.7;
    // White with a thin dark outline can be read on anything.
    let line = |x: f32, y: f32, anchor: &str, more: &str| format!(
        r##"<text x="{x}" y="{y}" text-anchor="{anchor}" {more} font-family="Segoe UI" font-weight="600" font-size="{size}" fill="#fff" stroke="#000" stroke-opacity="0.45" stroke-width="{}" paint-order="stroke">{text}</text>"##, size * 0.07);
    // One line only needs a strip as high as itself. Repeated, it needs the whole picture.
    let tiled = m.place == "tile";
    let tall = if tiled { h } else { (size * 1.5).ceil() as u32 };
    let body = if tiled {
        let (step_x, step_y) = (text.chars().count() as f32 * size * 0.6 + size * 2.5, size * 3.4);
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
const MODEL: (&str, u64, &str) = ("silueta.onnx", 44_173_029, "75da6c8d2f8096ec743d071951be73b4a8bc7b3e51d9a6625d63644f90ffeedb");
const SOURCE: &str = "https://github.com/danielgatis/rembg/releases/download/v0.0.0/";
static HOME: OnceLock<PathBuf> = OnceLock::new();
pub fn set_home(dir: PathBuf) { let _ = HOME.set(plain(&dir)); }
fn model() -> PathBuf { HOME.get().cloned().unwrap_or_else(|| std::env::temp_dir().join("decant-photos")).join(MODEL.0) }
pub fn model_ready() -> bool { model().exists() }
pub fn forget_model() -> Res {
    *KEPT.lock().unwrap_or_else(|p| p.into_inner()) = None;
    std::fs::remove_file(model()).map_err(|e| format!("Couldn't delete the background remover: {e}"))
}

/// Kept, because loading it takes longer than using it.
static KEPT: Mutex<Option<LearningModelSession>> = Mutex::new(None);
fn session(ctx: &Ctx) -> Res<LearningModelSession> {
    let mut kept = KEPT.lock().unwrap_or_else(|p| p.into_inner());
    if let Some(s) = &*kept { return Ok(s.clone()); }
    let file = model();
    if !file.exists() { net::file(&format!("{SOURCE}{}", MODEL.0), MODEL.1, MODEL.2, &file, ctx, "Downloading the background remover (one time)")?; }
    ctx.progress(None, "Finding the subject");
    let open = || LearningModelSession::CreateFromModel(&LearningModel::LoadFromFilePath(&HSTRING::from(file.as_os_str()))?);
    let s = open().map_err(|e| format!("Windows couldn't run the background remover: {}", e.message()))?;
    *kept = Some(s.clone());
    Ok(s)
}

/// How much each pixel belongs to the subject.
pub fn subject(img: &DynamicImage, ctx: &Ctx) -> Res<GrayImage> {
    const N: u32 = 320;
    unsafe { let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED); }
    let s = session(ctx)?;
    ctx.check()?;
    ctx.progress(None, "Finding the subject");
    let small = images::on_white(&img.resize_exact(N, N, FilterType::Triangle));
    let top = small.as_raw().iter().copied().max().unwrap_or(1).max(1) as f32;
    let mut data = Vec::with_capacity((N * N * 3) as usize);
    for (c, (mean, spread)) in [(0.485, 0.229), (0.456, 0.224), (0.406, 0.225)].into_iter().enumerate() {
        data.extend(small.pixels().map(|p| (p[c] as f32 / top - mean) / spread));
    }
    let find = || -> windows::core::Result<Vec<f32>> {
        let about = s.Model()?;
        let input = TensorFloat::CreateFromShapeArrayAndDataArray(&[1, 3, N as i64, N as i64], &data)?;
        let bind = LearningModelBinding::CreateFromSession(&s)?;
        bind.Bind(&about.InputFeatures()?.GetAt(0)?.Name()?, &input)?;
        let out = s.Evaluate(&bind, &HSTRING::new())?.Outputs()?.Lookup(&about.OutputFeatures()?.GetAt(0)?.Name()?)?;
        let view = out.cast::<TensorFloat>()?.GetAsVectorView()?;
        let mut all = vec![0.0; view.Size()? as usize];
        view.GetMany(0, &mut all)?;
        Ok(all)
    };
    let found = find().map_err(|e| format!("Windows couldn't run the background remover: {}", e.message()))?;
    let (low, high) = found.iter().fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
    if !(high - low > 0.05) { return Err("No clear subject was found in this photo.".into()); }
    let rough: Vec<f32> = found[..(N * N) as usize].iter().map(|v| (v - low) / (high - low)).collect();
    Ok(refine(img, &rough, N))
}

/// The model answers in 320 by 320 dots. This follows the photo's own edges to turn that into a sharp outline
/// (a guided filter, He et al. 2010): in every small area the outline is a straight-line function of brightness.
fn refine(img: &DynamicImage, rough: &[f32], n: u32) -> GrayImage {
    let k = (900.0 / img.width().max(img.height()) as f32).min(1.0);
    let (w, h) = (((img.width() as f32 * k) as u32).max(1), ((img.height() as f32 * k) as u32).max(1));
    let guide: Vec<f32> = img.resize_exact(w, h, FilterType::Triangle).to_luma8().as_raw().iter().map(|v| *v as f32 / 255.0).collect();
    let mask: Vec<f32> = (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).map(|(x, y)| at(rough, n, n, (x as f32 + 0.5) / w as f32, (y as f32 + 0.5) / h as f32)).collect();
    let r = (w.max(h) / 110).max(2) as usize;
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

fn rebuild(img: &DynamicImage, back: &str, ctx: &Ctx) -> Res<DynamicImage> {
    let mask = subject(img, ctx)?;
    ctx.check()?;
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
pub fn preview(src: &Path, cut: bool, ctx: &Ctx) -> Res<Vec<u8>> {
    let st = Staging::new(&std::env::temp_dir())?;
    let img = images::load(src, &st, ctx)?.plain();
    let small = if img.width().max(img.height()) > 1600 { img.resize(1600, 1600, FilterType::Triangle) } else { img.clone() };
    let small = if cut { rebuild(&small, "clear", ctx)? } else { small };
    let mut out = [img.width().to_le_bytes(), img.height().to_le_bytes()].concat();
    let mut file = std::io::Cursor::new(vec![]);
    if small.color().has_alpha() { small.to_rgba8().write_to(&mut file, image::ImageFormat::Png) }
    else { image::codecs::jpeg::JpegEncoder::new_with_quality(&mut file, 90).encode_image(&small.to_rgb8()) }.map_err(|e| e.to_string())?;
    out.extend(file.into_inner());
    Ok(out)
}
