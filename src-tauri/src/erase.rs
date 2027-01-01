//! The magic eraser: takes something out of a photo and paints what could have been behind it.
//!
//! The model (LaMa, Suvorov et al. 2021) looks at a square of 512 by 512. So a piece of the photo around the brush is cut out, made that large, and
//! only what was brushed is taken from the answer, with a soft edge. A long thin line, such as a cable across the sky, is done a piece at a time: in one
//! square it would be a hair, and what came back a smear.

use crate::addons;
use crate::edit::How;
use crate::images::{self, Picture};
use crate::keep;
use crate::ort::{Place, Session, Tensor, ODD};
use crate::photos::{near, radius, Near, Stroke};
use crate::proc::{Ctx, Gate, Res, Staging};
use image::imageops::{self, FilterType};
use image::{DynamicImage, Rgb, Rgb32FImage, Rgba, RgbaImage};
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime};

pub const MODEL: &str = "magic-eraser";
/// The side of the square the model looks at.
const N: u32 = 512;
static ONE: Gate = Gate::new(1);

/// A square of the photo, or as much of one as the photo has. `side` is how long its sides would be.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Window { x: u32, y: u32, w: u32, h: u32, side: u32 }
impl Window {
    /// Around a point, and moved so that as much of it as possible is inside the photo.
    fn around(cx: f32, cy: f32, side: u32, w: u32, h: u32) -> Self {
        let (ww, wh) = (side.min(w), side.min(h));
        let start = |c: f32, long: u32, room: u32| (c - long as f32 / 2.0).round().clamp(0.0, (room - long) as f32) as u32;
        Window { x: start(cx, ww, w), y: start(cy, wh, h), w: ww, h: wh, side }
    }
    /// Whether a pixel is far enough inside to have seen what's all round it. The photo's own edges don't count: there's nothing beyond them.
    fn heart(&self, x: u32, y: u32, w: u32, h: u32) -> bool {
        let m = self.side / 8;
        (self.x == 0 || x >= self.x + m) && (self.y == 0 || y >= self.y + m) && (self.x + self.w == w || x + m < self.x + self.w) && (self.y + self.h == h || y + m < self.y + self.h)
    }
}

/// The soft edge, in pixels: outside of the brush, where old and new are mixed.
fn feather(r: f32) -> f32 { (r * 0.3).clamp(2.0, 24.0) }
/// How much of the new picture shows this far from the middle of the brush. All of it under the brush, none past the soft edge, and no corner on the way.
fn share(far: f32, r: f32) -> f32 { let k = ((r + feather(r) - far) / feather(r)).clamp(0.0, 1.0); k * k * (3.0 - 2.0 * k) }

/// The squares that a stroke is done in.
fn windows(s: &Stroke, n: &Near, r: f32, w: u32, h: u32) -> Vec<Window> {
    let reach = r + feather(r);
    let long = n.w.max(n.h);
    let whole = |side: u32| vec![Window::around(n.x as f32 + n.w as f32 / 2.0, n.y as f32 + n.h as f32 / 2.0, side, w, h)];
    // Half of the square is for what's round it, which is all the model has to go on.
    let all = (long * 2).max(N);
    let small = ((reach * 8.0).ceil() as u32).max(N);
    let covered = n.far.iter().filter(|d| **d < reach).count() as f32 / (n.w * n.h) as f32;
    if all <= small + small / 2 || covered > 0.3 { return whole(all) }
    // A step is as far as a square's heart sees on either side of a brush this wide.
    let step = small as f32 / 2.0;
    let points: Vec<[f32; 2]> = s.points.iter().filter(|p| p[0].is_finite() && p[1].is_finite()).map(|p| [p[0].clamp(0.0, 1.0) * w as f32, p[1].clamp(0.0, 1.0) * h as f32]).collect();
    let mut out: Vec<Window> = vec![];
    let mut put = |p: [f32; 2]| { let at = Window::around(p[0], p[1], small, w, h); if !out.contains(&at) { out.push(at) } };
    put(points[0]);
    let mut left = step;
    for pair in points.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let d = (b[0] - a[0]).hypot(b[1] - a[1]);
        let mut done = 0.0;
        while d - done >= left { done += left; left = step; put([a[0] + (b[0] - a[0]) * done / d, a[1] + (b[1] - a[1]) * done / d]); }
        left -= d - done;
    }
    put(points[points.len() - 1]);
    // Somebody who scribbled all over the photo would wait for minutes.
    if out.len() > 24 { whole(all) } else { out }
}

/// What the model is shown: the square with all of the reds, then the greens and the blues, from 0 to 1. And what it should fill in, as ones.
fn shown(on: &RgbaImage, hole: impl Fn(u32, u32) -> bool, at: Window) -> (Vec<f32>, Vec<f32>) {
    let part = Rgb32FImage::from_fn(at.w, at.h, |x, y| { let p = on.get_pixel(at.x + x, at.y + y); Rgb([0, 1, 2].map(|i| p[i] as f32 / 255.0)) });
    let k = N as f32 / at.side as f32;
    let (w, h) = (((at.w as f32 * k).round() as u32).clamp(1, N), ((at.h as f32 * k).round() as u32).clamp(1, N));
    let small = if (w, h) == (at.w, at.h) { part } else { imageops::resize(&part, w, h, FilterType::Triangle) };
    // A dot with any of it in the hole is in the hole: what's being taken away shouldn't be seen round its edge.
    let mut dots = vec![false; (w * h) as usize];
    for y in 0..at.h { for x in 0..at.w { if hole(at.x + x, at.y + y) {
        let cell = |v: u32, to: u32, from: u32| (v as u64 * to as u64 / from as u64) as u32;
        for dy in cell(y, h, at.h)..=(((y + 1) as u64 * h as u64).div_ceil(at.h as u64) as u32 - 1).min(h - 1) { for dx in cell(x, w, at.w)..=(((x + 1) as u64 * w as u64).div_ceil(at.w as u64) as u32 - 1).min(w - 1) { dots[(dy * w + dx) as usize] = true; } }
    } } }
    // A photo with less than a square in it goes on as in a mirror.
    let mirror = |v: u32, n: u32| { let v = v % (2 * n); if v < n { v } else { 2 * n - 1 - v } };
    let mut image = Vec::with_capacity((N * N * 3) as usize);
    for c in 0..3 { for y in 0..N { for x in 0..N { image.push(small.get_pixel(mirror(x, w), mirror(y, h))[c].clamp(0.0, 1.0)); } } }
    let mask = (0..N).flat_map(|y| (0..N).map(move |x| (x, y))).map(|(x, y)| dots[(mirror(y, h) * w + mirror(x, w)) as usize] as u8 as f32).collect();
    (image, mask)
}

/// The model's answer, as large as the piece of the photo was. From 0 to 1: resizing cuts off everything above.
fn answered(said: &[f32], at: Window) -> Res<Rgb32FImage> {
    let n = (N * N) as usize;
    if said.len() != n * 3 || said.iter().any(|v| !v.is_finite()) { return Err(ODD.into()) }
    let k = N as f32 / at.side as f32;
    let (w, h) = (((at.w as f32 * k).round() as u32).clamp(1, N), ((at.h as f32 * k).round() as u32).clamp(1, N));
    let small = Rgb32FImage::from_fn(w, h, |x, y| { let i = (y * N + x) as usize; Rgb([said[i], said[n + i], said[2 * n + i]].map(|v| (v / 255.0).clamp(0.0, 1.0))) });
    Ok(if (w, h) == (at.w, at.h) { small } else { imageops::resize(&small, at.w, at.h, FilterType::CatmullRom) })
}

/// Without the model: the colours from all round, run together. Good enough for a speck on a wall or a bird in the sky.
/// Every other step is half as large, until the hole is gone. On the way back each fills in the holes of the one before.
fn smooth(image: &[f32], mask: &[f32]) -> Vec<f32> {
    let n = (N * N) as usize;
    let mut levels = vec![(N as usize, (0..n).map(|i| { let k = 1.0 - mask[i]; [image[i] * k, image[n + i] * k, image[2 * n + i] * k, k] }).collect::<Vec<[f32; 4]>>())];
    while levels.last().unwrap().0 > 1 {
        let (side, from) = levels.last().unwrap();
        let (side, half) = (*side, side / 2);
        let next = (0..half * half).map(|i| {
            let (x, y) = (i % half * 2, i / half * 2);
            let mut sum = [0.0f32; 4];
            for j in [y * side + x, y * side + x + 1, (y + 1) * side + x, (y + 1) * side + x + 1] { for c in 0..4 { sum[c] += from[j][c]; } }
            // At most one: a dot that's known doesn't count for more because all of it is.
            let k = if sum[3] > 1.0 { 1.0 / sum[3] } else { 1.0 };
            sum.map(|v| v * k)
        }).collect();
        levels.push((half, next));
    }
    let (_, mut whole) = levels.pop().unwrap();
    let mut half = 1usize;
    for (side, own) in levels.into_iter().rev() {
        whole = (0..side * side).map(|i| {
            let (x, y) = (i % side, i / side);
            // Between the four nearest, so that no squares are left to see.
            let at = |v: usize| { let f = (v as f32 - 0.5) / 2.0; let low = f.floor(); ((low.max(0.0) as usize), ((low + 1.0) as usize).min(half - 1), f - low) };
            let ((x0, x1, fx), (y0, y1, fy)) = (at(x), at(y));
            let mut out = own[i];
            for c in 0..4 {
                let under = (whole[y0 * half + x0][c] * (1.0 - fx) + whole[y0 * half + x1][c] * fx) * (1.0 - fy) + (whole[y1 * half + x0][c] * (1.0 - fx) + whole[y1 * half + x1][c] * fx) * fy;
                out[c] += under * (1.0 - own[i][3]);
            }
            out
        }).collect();
        half = side;
    }
    let mut out = vec![0.0; n * 3];
    for (i, p) in whole.iter().enumerate() { let k = p[3].max(1e-6); for c in 0..3 { out[c * n + i] = p[c] / k * 255.0; } }
    out
}

/// What goes over the photo where something was erased. See-through where the photo still shows.
pub struct Patch { pub x: u32, pub y: u32, pub over: RgbaImage }
impl Patch {
    fn onto(&self, on: &mut RgbaImage) {
        for (x, y, p) in self.over.enumerate_pixels() {
            let (a, to) = (p[3] as f32 / 255.0, on.get_pixel_mut(self.x + x, self.y + y));
            for i in 0..3 { to[i] = (to[i] as f32 * (1.0 - a) + p[i] as f32 * a).round() as u8; }
        }
    }
}

/// Works out one stroke. `think` is asked about one square at a time: the picture, the hole, and back comes the picture without one, from 0 to 255.
fn patch(on: &RgbaImage, s: &Stroke, ctx: &Ctx, mut think: impl FnMut(Vec<f32>, Vec<f32>) -> Res<Vec<f32>>) -> Res<Option<Patch>> {
    let (w, h) = on.dimensions();
    let r = radius(s, w, h);
    let reach = r + feather(r);
    let Some(n) = near(s, w, h, reach) else { return Ok(None) };
    let index = |x: u32, y: u32| (x >= n.x && y >= n.y && x < n.x + n.w && y < n.y + n.h).then(|| ((y - n.y) * n.w + x - n.x) as usize);
    // What's still to be filled in, and the photo with what has been.
    let mut left: Vec<bool> = n.far.iter().map(|d| *d < reach).collect();
    if !left.contains(&true) { return Ok(None) }
    let mut now = on.clone();
    let plan = windows(s, &n, r, w, h);
    let many = plan.len();
    let all = n.w.max(n.h) * 2;
    for (i, at) in plan.into_iter().enumerate() {
        ctx.check()?;
        ctx.progress((many > 1).then_some(i as f32 / many as f32), "Erasing");
        let (image, mask) = shown(&now, |x, y| index(x, y).is_some_and(|i| left[i]), at);
        if !mask.contains(&1.0) { continue }
        let said = answered(&think(image, mask)?, at)?;
        for y in at.y.max(n.y)..(at.y + at.h).min(n.y + n.h) { for x in at.x.max(n.x)..(at.x + at.w).min(n.x + n.w) {
            let Some(i) = index(x, y).filter(|i| left[*i]) else { continue };
            // In one large square everything is as good as it gets. Of several, the next one sees more of what's at the edge of this one.
            if many > 1 && at.side < all && !at.heart(x, y, w, h) { continue }
            let (c, p) = (said.get_pixel(x - at.x, y - at.y), now.get_pixel_mut(x, y));
            for k in 0..3 { p[k] = (c[k] * 255.0).round().clamp(0.0, 255.0) as u8; }
            left[i] = false;
        } }
    }
    let over = RgbaImage::from_fn(n.w, n.h, |x, y| {
        let (i, p) = ((y * n.w + x) as usize, now.get_pixel(n.x + x, n.y + y));
        Rgba([p[0], p[1], p[2], if left[i] { 0 } else { (share(n.far[i], r) * 255.0).round() as u8 }])
    });
    Ok(Some(Patch { x: n.x, y: n.y, over }))
}

/// The model, while it's open, and when it was last asked something. Somebody who erases one thing usually erases another, and opening it takes as long as an answer.
struct Open { session: Option<Session>, used: Option<Instant>, watched: bool }
static OPEN: Mutex<Open> = Mutex::new(Open { session: None, used: None, watched: false });
const OPEN_STAYS: Duration = Duration::from_secs(20);
fn opened() -> MutexGuard<'static, Open> { OPEN.lock().unwrap_or_else(|p| p.into_inner()) }
/// Closes it, for when its files or the runtime's are about to go.
pub fn rest() { opened().session = None; }

/// It's always the processor that does it: DirectML turns down one of the model's multiplications, so a graphics card can't. That leaves its memory alone, too.
fn think(image: Vec<f32>, mask: Vec<f32>) -> Res<Vec<f32>> {
    let side = N as i64;
    let (image, mask) = (Tensor::Float(image, vec![1, 3, side, side]), Tensor::Float(mask, vec![1, 1, side, side]));
    let mut o = opened();
    if o.session.is_none() { o.session = Some(Session::open(&addons::file(MODEL), Place::Cores)?); }
    let said = o.session.as_mut().unwrap().run(&[("image", &image), ("mask", &mask)], &["output"]);
    o.used = Some(Instant::now());
    if !std::mem::replace(&mut o.watched, true) {
        std::thread::spawn(|| loop {
            std::thread::sleep(Duration::from_secs(5));
            let mut o = opened();
            if o.session.is_none() || o.used.is_none_or(|u| u.elapsed() >= OPEN_STAYS) { o.session = None; o.watched = false; return }
        });
    }
    said?.into_iter().next().ok_or(ODD)?.floats()
}
fn one(on: &RgbaImage, s: &Stroke, ctx: &Ctx) -> Res<Option<Patch>> {
    match s.erase { Some(How::Ai) => {
            addons::need(MODEL, ctx)?;
            let _mine = ONE.enter(ctx)?;
            ctx.progress(None, "Erasing");
            patch(on, s, ctx, think)
        }
        _ => patch(on, s, ctx, |image, mask| Ok(smooth(&image, &mask))) }
}

// ---------------------------------------------------------------- what was made already

/// A file as it was, and every stroke up to this one: each is worked out on what the ones before it left.
type Was = (PathBuf, u64, Option<SystemTime>, String);
/// What was just shown is usually saved next, and should look the same. It doesn't stay for good.
struct Kept { made: VecDeque<(Was, Arc<Patch>)>, used: Option<Instant>, watched: bool }
static KEPT: Mutex<Kept> = Mutex::new(Kept { made: VecDeque::new(), used: None, watched: false });
/// In bytes.
const MOST: usize = 128 << 20;
const STAYS: Duration = Duration::from_secs(600);
impl Kept {
    fn recall(&mut self, was: &Was) -> Option<Arc<Patch>> { self.used = Some(Instant::now()); self.made.iter().find(|(w, _)| w == was).map(|(_, p)| p.clone()) }
    fn remember(&mut self, was: Was, p: Arc<Patch>) {
        self.used = Some(Instant::now());
        self.made.retain(|(w, _)| *w != was);
        self.made.push_back((was, p));
        while self.made.len() > 1 && self.made.iter().map(|(_, p)| p.over.as_raw().len()).sum::<usize>() > MOST { self.made.pop_front(); }
        if std::mem::replace(&mut self.watched, true) { return }
        std::thread::spawn(|| loop {
            std::thread::sleep(Duration::from_secs(30));
            let mut k = kept();
            if k.used.is_none_or(|u| u.elapsed() >= STAYS) { k.made.clear(); k.watched = false; return }
        });
    }
}
fn kept() -> MutexGuard<'static, Kept> { KEPT.lock().unwrap_or_else(|p| p.into_inner()) }

/// Erases in turn, and gives back the picture with the last patch. `strokes` may have others among them, which are left alone.
fn erased(src: &Path, image: &DynamicImage, strokes: &[Stroke], ctx: &Ctx) -> Res<(RgbaImage, Option<Arc<Patch>>)> {
    let was = std::fs::metadata(src).ok().map(|m| (src.to_path_buf(), m.len(), m.modified().ok()));
    let (mut on, mut last, mut before) = (image.to_rgba8(), None, String::new());
    for s in strokes.iter().filter(|s| s.erase.is_some()) {
        ctx.check()?;
        before += &format!("{s:?}");
        let key = was.clone().map(|(a, b, c)| (a, b, c, before.clone()));
        let had = key.as_ref().and_then(|k| kept().recall(k)).filter(|p| p.x + p.over.width() <= on.width() && p.y + p.over.height() <= on.height());
        last = match had {
            Some(p) => Some(p),
            None => one(&on, s, ctx)?.map(|p| { let p = Arc::new(p); if let Some(k) = key { kept().remember(k, p.clone()); } p }),
        };
        if let Some(p) = &last { p.onto(&mut on); }
    }
    Ok((on, last))
}

/// A photo with everything erased that should be.
pub fn all(src: &Path, image: DynamicImage, strokes: &[Stroke], ctx: &Ctx) -> Res<DynamicImage> {
    if strokes.iter().all(|s| s.erase.is_none()) { return Ok(image) }
    let on = erased(src, &image, strokes, ctx)?.0;
    Ok(if image.color().has_alpha() { on.into() } else { DynamicImage::ImageRgba8(on).to_rgb8().into() })
}

/// The last stroke's patch for the window: where it goes, as four fractions of the photo, and then a PNG. Nothing more than the four if the brush missed the photo.
/// It's no finer than the picture the window has.
pub fn look(src: &Path, strokes: &[Stroke], ctx: &Ctx) -> Res<Vec<u8>> {
    let st = Staging::new(&std::env::temp_dir())?;
    let Picture { image, about } = images::load(src, &st, ctx)?;
    ctx.check()?;
    let (w, h) = (image.width(), image.height());
    let Some(p) = erased(src, &image, strokes, ctx)?.1 else { return Ok(vec![0; 16]) };
    let over: DynamicImage = p.over.clone().into();
    let over = keep::plain_colours(&over, about.icc.as_deref()).unwrap_or(over);
    let k = (1600.0 / w.max(h) as f32).min(1.0);
    let (pw, ph) = (over.width(), over.height());
    let over = if k < 1.0 { over.resize_exact(((pw as f32 * k).ceil() as u32).max(1), ((ph as f32 * k).ceil() as u32).max(1), FilterType::Triangle) } else { over };
    let mut out: Vec<u8> = [p.x as f32 / w as f32, p.y as f32 / h as f32, pw as f32 / w as f32, ph as f32 / h as f32].into_iter().flat_map(f32::to_le_bytes).collect();
    let mut file = std::io::Cursor::new(vec![]);
    over.write_to(&mut file, image::ImageFormat::Png).map_err(|e| e.to_string())?;
    out.extend(file.into_inner());
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn stroke(points: &[[f32; 2]], size: f32, how: How) -> Stroke { Stroke { points: points.to_vec(), size, pixels: false, erase: Some(how) } }

    #[test]
    fn a_square_stays_inside_the_photo() {
        // In the middle, in a corner, and of a photo that has less than one.
        assert_eq!(Window::around(2000.0, 1500.0, 512, 4000, 3000), Window { x: 1744, y: 1244, w: 512, h: 512, side: 512 });
        assert_eq!(Window::around(3.0, 2999.0, 512, 4000, 3000), Window { x: 0, y: 2488, w: 512, h: 512, side: 512 });
        assert_eq!(Window::around(150.0, 90.0, 512, 300, 200), Window { x: 0, y: 0, w: 300, h: 200, side: 512 });
        let at = Window::around(2000.0, 1500.0, 512, 4000, 3000);
        assert!(at.heart(2000, 1500, 4000, 3000) && !at.heart(1750, 1500, 4000, 3000) && !at.heart(2000, 1750, 4000, 3000));
        // At the photo's own edge there's nothing more to see.
        assert!(Window::around(3.0, 1500.0, 512, 4000, 3000).heart(0, 1500, 4000, 3000));
    }
    #[test]
    fn the_edge_is_soft_and_only_outside_of_the_brush() {
        for r in [3.0, 20.0, 400.0] {
            let f = feather(r);
            assert!((2.0..=24.0).contains(&f));
            assert_eq!((share(0.0, r), share(r, r), share(r + f, r), share(r + f + 50.0, r)), (1.0, 1.0, 0.0, 0.0));
            assert!((share(r + f / 2.0, r) - 0.5).abs() < 1e-4);
            let all: Vec<f32> = (0..=40).map(|i| share(r + f * i as f32 / 40.0, r)).collect();
            assert!(all.windows(2).all(|p| p[0] >= p[1]));
        }
    }
    #[test]
    fn a_blob_is_one_square_and_a_cable_is_several() {
        let plan = |s: &Stroke, w, h| { let r = radius(s, w, h); let n = near(s, w, h, r + feather(r)).unwrap(); (windows(s, &n, r, w, h), n) };
        let (small, _) = plan(&stroke(&[[0.5, 0.5]], 0.02, How::Ai), 4000, 3000);
        assert_eq!(small, [Window { x: 1744, y: 1244, w: 512, h: 512, side: 512 }]);
        // Twice as large as what was brushed.
        let (blob, n) = plan(&stroke(&[[0.5, 0.5], [0.52, 0.5]], 0.3, How::Ai), 4000, 3000);
        assert!(blob.len() == 1 && blob[0].side == n.w.max(n.h) * 2);
        // Every part of a cable is in the heart of a square.
        for line in [vec![[0.01, 0.1], [0.99, 0.7]], vec![[0.0, 0.5], [0.3, 0.45], [1.0, 0.5]]] {
            let s = stroke(&line, 0.01, How::Ai);
            let (cable, n) = plan(&s, 4000, 3000);
            assert!((6..=24).contains(&cable.len()) && cable.iter().all(|c| c.side == 512), "{}", cable.len());
            let reach = radius(&s, 4000, 3000) + feather(radius(&s, 4000, 3000));
            for y in (0..n.h).step_by(3) { for x in (0..n.w).step_by(3) {
                if n.far[(y * n.w + x) as usize] < reach { assert!(cable.iter().any(|c| x + n.x >= c.x && y + n.y >= c.y && x + n.x < c.x + c.w && y + n.y < c.y + c.h && c.heart(x + n.x, y + n.y, 4000, 3000)), "{x} {y}"); }
            } }
        }
    }
    #[test]
    fn the_model_sees_the_piece_and_the_hole_at_its_own_size() {
        let on = RgbaImage::from_fn(300, 200, |x, _| if x < 150 { Rgba([255, 0, 0, 255]) } else { Rgba([0, 0, 255, 255]) });
        let n = (N * N) as usize;
        // Less photo than square: one to one, and then mirrored.
        let (image, mask) = shown(&on, |x, y| x == 149 && y == 10, Window::around(150.0, 100.0, 512, 300, 200));
        assert_eq!((image.len(), mask.len()), (3 * n, n));
        assert!(image[10] == 1.0 && image[160] == 0.0 && image[2 * n + 160] == 1.0 && image[2 * n + 305] == 1.0 && image[500] == 1.0);
        assert_eq!(mask.iter().enumerate().filter(|(_, m)| **m == 1.0).map(|(i, _)| (i % 512, i / 512)).collect::<Vec<_>>(), [(149, 10), (450, 10), (149, 389), (450, 389), (149, 410), (450, 410)]);
        // Made smaller, and a hole of one pixel is still a hole.
        let large = RgbaImage::from_pixel(2048, 2048, Rgba([10, 20, 30, 255]));
        let (image, mask) = shown(&large, |x, y| x == 1000 && y == 7, Window::around(1024.0, 1024.0, 2048, 2048, 2048));
        assert!((image[5] - 10.0 / 255.0).abs() < 1e-4 && mask.iter().sum::<f32>() == 1.0 && mask[512 + 250] == 1.0);
        // And back.
        let back = answered(&[vec![7.0; n], vec![8.0; n], vec![9.0; n]].concat(), Window { x: 3, y: 4, w: 1000, h: 700, side: 1000 }).unwrap();
        assert!(back.dimensions() == (1000, 700) && back.pixels().all(|p| (p[0] * 255.0 - 7.0).abs() < 1e-2 && (p[2] * 255.0 - 9.0).abs() < 1e-2));
        for odd in [vec![], vec![0.0; 5], vec![f32::NAN; 3 * n]] { assert_eq!(answered(&odd, Window { x: 0, y: 0, w: 9, h: 9, side: 512 }).unwrap_err(), ODD); }
    }
    #[test]
    fn only_what_was_brushed_changes() {
        let was = RgbaImage::from_fn(900, 700, |x, y| Rgba([(x % 251) as u8, (y % 241) as u8, 90, if x < 5 { 0 } else { 255 }]));
        for s in [stroke(&[[0.5, 0.5]], 0.1, How::Ai), stroke(&[[0.02, 0.1], [0.98, 0.9]], 0.01, How::Ai), stroke(&[[0.0, 0.0], [0.1, 0.0]], 0.2, How::Ai)] {
            let mut on = was.clone();
            let mut asked = 0;
            let p = patch(&was, &s, &Ctx::silent(), |_, mask| { asked += 1; assert!(mask.contains(&1.0)); Ok([vec![200.0; (N * N) as usize], vec![100.0; (N * N) as usize], vec![0.0; (N * N) as usize]].concat()) }).unwrap().unwrap();
            p.onto(&mut on);
            let (r, n) = (radius(&s, 900, 700), near(&s, 900, 700, 200.0).unwrap());
            for (x, y, p) in on.enumerate_pixels() {
                let far = if x >= n.x && y >= n.y && x < n.x + n.w && y < n.y + n.h { n.far[((y - n.y) * n.w + x - n.x) as usize] } else { f32::MAX };
                let old = was.get_pixel(x, y);
                if far <= r { assert_eq!((p[0], p[1], p[2]), (200, 100, 0), "{x} {y}"); }
                if far > r + feather(r) { assert_eq!(p, old, "{x} {y}"); }
                // What was see-through still is.
                assert_eq!(p[3], old[3]);
            }
            assert!(asked >= 1);
        }
        for miss in [vec![], vec![[f32::NAN, 0.0]], vec![[1.9, 1.9]]] { assert!(patch(&was, &stroke(&miss, 0.1, How::Ai), &Ctx::silent(), |_, _| unreachable!()).unwrap().is_none()); }
    }
    #[test]
    fn without_the_model_the_colours_around_run_together() {
        // A sky that gets lighter further down, with something black in it.
        let sky = |y: u32| (80 + y / 4) as u8;
        let mut photo = RgbaImage::from_fn(600, 400, |_, y| Rgba([sky(y), sky(y), 220, 255]));
        for y in 180..220 { for x in 280..320 { photo.put_pixel(x, y, Rgba([0, 0, 0, 255])); } }
        let d = tempfile::tempdir().unwrap();
        let src = d.path().join("sky.png");
        photo.save(&src).unwrap();
        let s = stroke(&[[0.47, 0.47], [0.53, 0.53]], 0.16, How::Basic);
        let out = all(&src, photo.clone().into(), std::slice::from_ref(&s), &Ctx::silent()).unwrap().to_rgba8();
        for (_, y, p) in out.enumerate_pixels() { assert!((p[0] as i32 - sky(y) as i32).abs() <= 6 && (p[2] as i32 - 220).abs() <= 2, "{y}: {p:?}"); }
        // The window is told where it goes, and gets the same again without waiting.
        let (a, b) = (look(&src, std::slice::from_ref(&s), &Ctx::silent()).unwrap(), look(&src, std::slice::from_ref(&s), &Ctx::silent()).unwrap());
        assert_eq!(a, b);
        let at: Vec<f32> = a[..16].chunks(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect();
        assert!(at[0] > 0.3 && at[1] > 0.3 && at[0] + at[2] < 0.7 && at[1] + at[3] < 0.7, "{at:?}");
        assert!(image::load_from_memory(&a[16..]).unwrap().to_rgba8().pixels().any(|p| p[3] == 255));
        assert_eq!(look(&src, &[stroke(&[[1.9, 1.9]], 0.1, How::Basic)], &Ctx::silent()).unwrap(), [0; 16]);
        // Hiding isn't erasing.
        let hide = Stroke { erase: None, ..s };
        assert_eq!(all(&src, photo.clone().into(), &[hide], &Ctx::silent()).unwrap().to_rgba8(), photo);
    }

    /// DECANT_ORT has the runtime, DECANT_LAMA the model, DECANT_PHOTOS photos, and what's made of them goes in DECANT_OUT. DECANT_STROKE says where: x,y x,y … and the size.
    #[test]
    #[ignore = "needs the model"]
    fn something_is_erased() {
        let dir = |n: &str| PathBuf::from(std::env::var_os(n).unwrap());
        addons::stand_in("onnx-directml", dir("DECANT_ORT"));
        addons::stand_in(MODEL, dir("DECANT_LAMA"));
        let line = std::env::var("DECANT_STROKE").unwrap();
        let mut words: Vec<&str> = line.split(' ').collect();
        let size: f32 = words.pop().unwrap().parse().unwrap();
        let points: Vec<[f32; 2]> = words.iter().map(|w| { let (x, y) = w.split_once(',').unwrap(); [x.parse().unwrap(), y.parse().unwrap()] }).collect();
        for f in std::fs::read_dir(dir("DECANT_PHOTOS")).unwrap().flatten().map(|f| f.path()) {
            let photo = image::open(&f).unwrap();
            for how in [How::Ai, How::Basic] {
                let start = Instant::now();
                let out = all(&f, photo.clone(), &[stroke(&points, size, how)], &Ctx::silent()).unwrap();
                println!("{} {how:?} {}x{}: {:.2} s", f.display(), photo.width(), photo.height(), start.elapsed().as_secs_f64());
                out.to_rgb8().save(dir("DECANT_OUT").join(format!("{}-{how:?}.png", crate::proc::stem(&f)))).unwrap();
            }
        }
        // It stays open for the next one, until it's told to go.
        assert!(crate::ort::let_go().is_err());
        rest();
        assert!(crate::ort::let_go().is_ok());
    }
}
