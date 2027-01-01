//! Reading text in pictures with PP-OCRv4, for when Windows can't or somebody prefers it. One model finds the lines, one says which are upside down,
//! and one reads them. They're an add-on, along with the runtime they run in. The steps and their numbers are RapidOCR's.

use crate::ocr::Line;
use crate::ort::{Place, Session, Tensor};
use crate::proc::Res;
use crate::{addons, images};
use image::imageops::{self, FilterType};
use image::{DynamicImage, Rgb, RgbImage};
use std::ops::Range;

pub const PACK: &str = "ocr-offline";
const FINDS: &str = "ch_PP-OCRv4_det_infer.onnx";
const TURNS: &str = "ch_ppocr_mobile_v2.0_cls_infer.onnx";
const READS: &str = "ch_PP-OCRv4_rec_infer.onnx";
const KNOWS: &str = "ppocr_keys_v1.txt";
const ODD: &str = "Offline OCR gave an answer that makes no sense. Repair it in Settings, under Add-ons.";

/// How high a line is when it's read.
const HIGH: u32 = 48;
/// Lines are read a few at a time, and about equally long ones together.
const TOGETHER: usize = 6;
/// Longer ones are squeezed. This is about 250 letters.
const LONGEST: u32 = 4000;

pub fn read(img: &DynamicImage) -> Res<Vec<Line>> {
    let img = images::on_white(img);
    let open = |name: &str| Session::open(&addons::beside(PACK, name), Place::Cores);
    let mut spots = find(&img, &mut open(FINDS)?)?;
    if spots.is_empty() { return Ok(vec![]) }
    turn(&img, &mut spots, &mut open(TURNS)?)?;
    let list = std::fs::read_to_string(addons::beside(PACK, KNOWS)).map_err(|e| e.to_string())?;
    let known = known(&list);
    let mut reads = open(READS)?;
    let (w, h) = (img.width() as f32, img.height() as f32);
    let lines = letters(&img, &spots, &known, &mut reads)?.into_iter().zip(&spots).filter_map(|(text, s)| {
        let (x, y) = (s.across(), s.down());
        Some(Line { text: text?, x: x.start / w, y: y.start / h, w: (x.end - x.start) / w, h: (y.end - y.start) / h })
    }).collect();
    Ok(in_order(lines, w / h))
}

/// The colours of pictures of one size, in the order and around the middle that the models were taught: all of the blues, then the greens and the reds.
/// What a narrower one leaves over is grey.
fn sheets(all: &[RgbImage], w: u32, h: u32) -> Tensor {
    let one = (w * h) as usize;
    let mut data = vec![0.0; all.len() * 3 * one];
    for (n, img) in all.iter().enumerate() {
        for (x, y, p) in img.enumerate_pixels() { for c in 0..3 { data[(n * 3 + c) * one + (y * w + x) as usize] = p[2 - c] as f32 / 127.5 - 1.0; } }
    }
    Tensor::Float(data, vec![all.len() as i64, 3, h as i64, w as i64])
}
fn ask(s: &mut Session, give: &Tensor, want: &str, count: usize) -> Res<Vec<f32>> {
    let said = s.run(&[("x", give)], &[want])?.into_iter().next().ok_or(ODD)?.floats()?;
    if said.len() != count || said.iter().any(|v| !v.is_finite()) { Err(ODD.into()) } else { Ok(said) }
}

// Finding lines.

type Point = (f32, f32);
fn far(a: Point, b: Point) -> f32 { (a.0 - b.0).hypot(a.1 - b.1) }
/// A line of text, at whatever angle. Its corners, starting above its first letter and going round like a clock.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Spot([Point; 4]);
impl Spot {
    fn wide(&self) -> f32 { far(self.0[0], self.0[1]) }
    fn high(&self) -> f32 { far(self.0[0], self.0[3]) }
    fn span(&self, of: fn(&Point) -> f32) -> Range<f32> { let v = self.0.iter().map(of); v.clone().fold(f32::MAX, f32::min)..v.fold(f32::MIN, f32::max) }
    fn across(&self) -> Range<f32> { self.span(|p| p.0) }
    fn down(&self) -> Range<f32> { self.span(|p| p.1) }
    /// Starting at a corner further on, which turns it a quarter to the left each time.
    fn turned(mut self, corners: usize) -> Self { self.0.rotate_left(corners); self }
    /// Larger on every side.
    fn grown(self, by: f32) -> Self {
        let [a, b, _, d] = self.0;
        let step = |to: Point, n: f32| ((to.0 - a.0) / n.max(0.01) * by, (to.1 - a.1) / n.max(0.01) * by);
        let (x, y) = (step(b, self.wide()), step(d, self.high()));
        let at = |p: Point, i: f32, j: f32| (p.0 + x.0 * i + y.0 * j, p.1 + x.1 * i + y.1 * j);
        Spot([at(self.0[0], -1.0, -1.0), at(self.0[1], 1.0, -1.0), at(self.0[2], 1.0, 1.0), at(self.0[3], -1.0, 1.0)])
    }
}

/// The size the finder looks at: small print has to be large enough, and both sides a multiple of 32.
fn looked_at(w: u32, h: u32) -> (u32, u32) {
    let (short, long) = (w.min(h) as f32, w.max(h) as f32);
    let k = (736.0 / short).max(1.0).min(2000.0 / long);
    let side = |n: u32| ((n as f32 * k / 32.0).round() as u32 * 32).max(32);
    (side(w), side(h))
}
fn find(img: &RgbImage, s: &mut Session) -> Res<Vec<Spot>> {
    let (w, h) = looked_at(img.width(), img.height());
    let small = imageops::resize(img, w, h, FilterType::Triangle);
    let sure = ask(s, &sheets(&[small], w, h), "sigmoid_0.tmp_0", (w * h) as usize)?;
    let (kx, ky) = (img.width() as f32 / w as f32, img.height() as f32 / h as f32);
    let inside = |p: Point| ((p.0 * kx).clamp(0.0, img.width() as f32), (p.1 * ky).clamp(0.0, img.height() as f32));
    Ok(spots(&sure, w as usize, h as usize).into_iter().map(|s| Spot(s.0.map(inside))).filter(|s| s.wide() > 3.0 && s.high() > 3.0)
        // Letters above one another, or a page on its side. It's read from the top down, as if somebody turned their head to the right.
        .map(|s| if s.high() / s.wide() >= 1.5 { s.turned(1) } else { s }).collect())
}
/// How sure the finder is of each dot, made into lines. It only marks the middle of a line, so they're made larger again.
fn spots(sure: &[f32], w: usize, h: usize) -> Vec<Spot> {
    let on = |x: usize, y: usize| sure[y * w + x] > 0.3;
    // A little thicker, so a line with a faint spot stays one.
    let mut left: Vec<bool> = (0..w * h).map(|i| { let (x, y) = (i % w, i / w); on(x, y) || x > 0 && on(x - 1, y) || y > 0 && on(x, y - 1) || x > 0 && y > 0 && on(x - 1, y - 1) }).collect();
    let (mut all, mut todo) = (vec![], vec![]);
    for start in 0..w * h {
        if !std::mem::take(&mut left[start]) { continue }
        todo.push(start);
        let mut dots = vec![];
        while let Some(i) = todo.pop() {
            let (x, y) = (i % w, i / w);
            dots.push((x as f32, y as f32));
            for ny in y.saturating_sub(1)..(y + 2).min(h) { for nx in x.saturating_sub(1)..(x + 2).min(w) { if std::mem::take(&mut left[ny * w + nx]) { todo.push(ny * w + nx); } } }
        }
        let Some(s) = around(dots) else { continue };
        let (wide, high) = (s.wide(), s.high());
        if wide.min(high) < 3.0 || average(sure, w, h, &s) < 0.5 { continue }
        all.push(s.grown(wide * high * 1.6 / (2.0 * (wide + high))));
    }
    all
}
/// The smallest rectangle around all of these, at any angle.
fn around(mut dots: Vec<Point>) -> Option<Spot> {
    dots.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let turn = |a: Point, b: Point, c: Point| (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
    // Only the outermost matter (Andrew's monotone chain).
    let half = |dots: &mut dyn Iterator<Item = Point>| dots.fold(vec![], |mut out: Vec<Point>, p| {
        while let [.., a, b] = out[..] { if turn(a, b, p) <= 0.0 { out.pop(); } else { break } }
        out.push(p);
        out
    });
    let (mut edge, back) = (half(&mut dots.iter().copied()), half(&mut dots.iter().rev().copied()));
    edge.pop();
    edge.extend(&back[..back.len() - 1]);
    // One of its sides always lies along the rectangle.
    let best = (0..edge.len()).filter_map(|i| {
        let (a, b) = (edge[i], edge[(i + 1) % edge.len()]);
        let n = far(a, b);
        if n == 0.0 { return None }
        let (x, y) = ((b.0 - a.0) / n, (b.1 - a.1) / n);
        let (mut u, mut v) = ((f32::MAX, f32::MIN), (f32::MAX, f32::MIN));
        for p in &edge { let (s, t) = (p.0 * x + p.1 * y, p.1 * x - p.0 * y); u = (u.0.min(s), u.1.max(s)); v = (v.0.min(t), v.1.max(t)); }
        let at = |s: f32, t: f32| (s * x - t * y, s * y + t * x);
        Some(((u.1 - u.0) * (v.1 - v.0), [at(u.0, v.0), at(u.1, v.0), at(u.1, v.1), at(u.0, v.1)]))
    }).min_by(|a, b| a.0.total_cmp(&b.0))?.1;
    // The two on the left, then the two on the right, each from the top down.
    let mut c = best;
    c.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (l, r) = (if c[0].1 <= c[1].1 { (c[0], c[1]) } else { (c[1], c[0]) }, if c[2].1 <= c[3].1 { (c[2], c[3]) } else { (c[3], c[2]) });
    Some(Spot([l.0, r.0, r.1, l.1]))
}
/// How sure it is on average, inside a line.
fn average(sure: &[f32], w: usize, h: usize, s: &Spot) -> f32 {
    let (mut sum, mut n) = (0.0, 0);
    let (across, down) = (s.across(), s.down());
    for y in down.start.max(0.0) as usize..(down.end as usize + 1).min(h) {
        for x in across.start.max(0.0) as usize..(across.end as usize + 1).min(w) {
            let p = (x as f32, y as f32);
            let within = (0..4).all(|i| { let (a, b) = (s.0[i], s.0[(i + 1) % 4]); (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0) >= -0.5 });
            if within { sum += sure[y * w + x]; n += 1; }
        }
    }
    if n == 0 { 0.0 } else { sum / n as f32 }
}

// Reading them.

/// A line cut out of the picture and laid flat, as high as the models want it.
fn flat(img: &RgbImage, s: &Spot, most: u32) -> RgbImage {
    let (w, h) = (s.wide().round().clamp(1.0, 20_000.0) as u32, s.high().round().clamp(1.0, 20_000.0) as u32);
    let [a, b, _, d] = s.0;
    let cut = RgbImage::from_fn(w, h, |x, y| {
        let (i, j) = ((x as f32 + 0.5) / w as f32, (y as f32 + 0.5) / h as f32);
        dot(img, a.0 + (b.0 - a.0) * i + (d.0 - a.0) * j - 0.5, a.1 + (b.1 - a.1) * i + (d.1 - a.1) * j - 0.5)
    });
    imageops::resize(&cut, ((HIGH as f32 * w as f32 / h as f32).ceil() as u32).clamp(1, most), HIGH, FilterType::Triangle)
}
/// The colour between four dots.
fn dot(img: &RgbImage, x: f32, y: f32) -> Rgb<u8> {
    let (x, y) = (x.clamp(0.0, img.width() as f32 - 1.0), y.clamp(0.0, img.height() as f32 - 1.0));
    let (l, t) = (x as u32, y as u32);
    let (r, b) = ((l + 1).min(img.width() - 1), (t + 1).min(img.height() - 1));
    let (i, j) = (x.fract(), y.fract());
    let at = |x, y, c: usize| img.get_pixel(x, y)[c] as f32;
    Rgb([0, 1, 2].map(|c| ((at(l, t, c) * (1.0 - i) + at(r, t, c) * i) * (1.0 - j) + (at(l, b, c) * (1.0 - i) + at(r, b, c) * i) * j).round() as u8))
}

/// Turns the ones that are upside down.
fn turn(img: &RgbImage, spots: &mut [Spot], s: &mut Session) -> Res {
    const WIDE: u32 = 192;
    for some in spots.chunks_mut(TOGETHER) {
        let cut: Vec<_> = some.iter().map(|s| flat(img, s, WIDE)).collect();
        let said = ask(s, &sheets(&cut, WIDE, HIGH), "save_infer_model/scale_0.tmp_1", some.len() * 2)?;
        for (s, said) in some.iter_mut().zip(said.chunks(2)) { if said[1] > 0.9 { *s = s.turned(2); } }
    }
    Ok(())
}

/// What each answer of the reader means. The first is nothing at all, and the last is a space, neither of which is in the list.
fn known(list: &str) -> Vec<&str> { [""].into_iter().chain(list.lines()).chain([" "]).collect() }
/// What each line says, or nothing if it can't tell.
fn letters(img: &RgbImage, spots: &[Spot], known: &[&str], s: &mut Session) -> Res<Vec<Option<String>>> {
    let mut all = vec![None; spots.len()];
    let mut order: Vec<usize> = (0..spots.len()).collect();
    let long = |i: &usize| spots[*i].wide() / spots[*i].high().max(1.0);
    order.sort_by(|a, b| long(a).total_cmp(&long(b)));
    for some in order.chunks(TOGETHER) {
        let cut: Vec<_> = some.iter().map(|i| flat(img, &spots[*i], LONGEST)).collect();
        let wide = cut.iter().map(|c| c.width()).max().unwrap_or(1).max(320).next_multiple_of(8);
        let steps = wide as usize / 8;
        let said = ask(s, &sheets(&cut, wide, HIGH), "softmax_11.tmp_0", some.len() * steps * known.len())?;
        for (i, said) in some.iter().zip(said.chunks(steps * known.len())) { all[*i] = spelt(said, known).filter(|(_, sure)| *sure >= 0.5).map(|t| t.0); }
    }
    Ok(all)
}
/// The reader says what it sees at every step along a line, and how sure it is of everything it might be. The same twice in a row is one letter, unless
/// there's nothing in between. Gives the text, and how sure it was on average.
///
/// It learned mostly from Chinese, which has no spaces, and is never quite sure of one. But it suspects one far more between two words (0.02 and up) than
/// within one (0.002 at most), so a suspicion is enough.
fn spelt(said: &[f32], known: &[&str]) -> Option<(String, f32)> {
    const SUSPECTED: f32 = 0.01;
    let spaced = |c: Option<char>| c.is_some_and(|c| !c.is_whitespace() && c < '\u{2e80}');
    let (mut text, mut sure, mut n, mut last, mut gap) = (String::new(), 0.0, 0, 0, 0.0f32);
    for step in said.chunks(known.len()) {
        let (best, v) = step.iter().enumerate().fold((0, f32::MIN), |m, (i, v)| if *v > m.1 { (i, *v) } else { m });
        if best != 0 && best != last {
            if gap > SUSPECTED && spaced(text.chars().last()) && spaced(known[best].chars().next()) { text.push(' '); }
            text += known[best];
            sure += v;
            n += 1;
        }
        gap = if best == 0 { gap.max(step[known.len() - 1]) } else { 0.0 };
        last = best;
    }
    let text = text.trim().to_string();
    (!text.is_empty()).then(|| (text, sure / n as f32))
}

/// From the top down, and from left to right in every row. Pieces of one line that were found apart are put together. `wide` is how many times wider than
/// high the picture is, because everything is in fractions of it.
fn in_order(mut lines: Vec<Line>, wide: f32) -> Vec<Line> {
    let middle = |l: &Line| l.y + l.h / 2.0;
    lines.sort_by(|a, b| middle(a).total_cmp(&middle(b)));
    let mut rows: Vec<Vec<Line>> = vec![];
    for l in lines {
        match rows.last_mut() {
            // Measured from the first one in the row, so that a slope doesn't pull the next row in.
            Some(row) if middle(&l) - middle(&row[0]) < l.h.min(row[0].h) * 0.5 => row.push(l),
            _ => rows.push(vec![l]),
        }
    }
    let mut all: Vec<Line> = vec![];
    for mut row in rows {
        row.sort_by(|a, b| a.x.total_cmp(&b.x));
        let first = all.len();
        for l in row {
            match all[first..].last_mut() {
                Some(a) if (l.x - a.x - a.w) * wide < a.h.min(l.h) * 0.7 && a.h.max(l.h) < a.h.min(l.h) * 1.6 => {
                    let (r, b) = ((a.x + a.w).max(l.x + l.w), (a.y + a.h).max(l.y + l.h));
                    a.y = a.y.min(l.y);
                    (a.w, a.h) = (r - a.x, b - a.y);
                    a.text += " ";
                    a.text += &l.text;
                }
                _ => all.push(l),
            }
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    const KNOWN: &str = "a\nb\nc\n字";
    /// What the reader would say if it saw these, one at each step. What's left over goes to everything but the space.
    fn said(steps: &[(usize, f32)]) -> Vec<f32> { steps.iter().flat_map(|(at, sure)| (0..6).map(move |i| if i == *at { *sure } else if i == 5 { 0.0 } else { (1.0 - sure) / 4.0 })).collect() }

    #[test]
    fn steps_become_letters() {
        let known = known(KNOWN);
        assert_eq!(known, ["", "a", "b", "c", "字", " "]);
        let read = |steps: &[(usize, f32)]| spelt(&said(steps), &known);
        // The same letter twice only counts twice with a gap between them.
        assert_eq!(read(&[(0, 0.9), (1, 1.0), (1, 1.0), (0, 0.9), (1, 1.0), (2, 1.0), (5, 1.0), (5, 1.0), (3, 1.0)]), Some(("aab c".into(), 1.0)));
        // Nothing in between isn't part of how sure it is.
        let (text, sure) = read(&[(1, 0.9), (0, 0.4), (2, 0.7)]).unwrap();
        assert!(text == "ab" && (sure - 0.8).abs() < 1e-5);
        assert!(read(&[(0, 1.0); 4]).is_none() && read(&[(0, 1.0), (5, 1.0), (0, 1.0)]).is_none() && read(&[]).is_none());
        // A space it only suspects, which counts between two words but not in Chinese.
        let gap = |a: usize, b: usize, space: f32| { let mut s = said(&[(a, 1.0), (0, 0.9), (b, 1.0)]); s[11] = space; spelt(&s, &known).unwrap().0 };
        assert_eq!([gap(1, 2, 0.03), gap(1, 2, 0.001), gap(1, 4, 0.03), gap(4, 4, 0.03)], ["a b", "ab", "a字", "字字"]);
    }

    fn line(text: &str, x: f32, y: f32, w: f32, h: f32) -> Line { Line { text: text.into(), x, y, w, h } }
    #[test]
    fn lines_come_in_the_order_they_are_read() {
        let texts = |l: Vec<Line>| in_order(l, 1.0).into_iter().map(|l| l.text).collect::<Vec<_>>();
        // The right one is a little higher, as in a photo that isn't straight.
        assert_eq!(texts(vec![line("fourth", 0.5, 0.29, 0.2, 0.05), line("third", 0.1, 0.3, 0.2, 0.05), line("second", 0.5, 0.1, 0.2, 0.05), line("first", 0.1, 0.11, 0.2, 0.05)]), ["first", "second", "third", "fourth"]);
        // Rows that slope down don't run into the next.
        assert_eq!(texts((0..4).map(|i| line(&i.to_string(), 0.8 - i as f32 * 0.2, 0.1 + i as f32 * 0.02, 0.1, 0.03)).collect()), ["0", "1", "2", "3"]);
        // One line that was found in two pieces.
        let l = in_order(vec![line("world", 0.32, 0.1, 0.2, 0.05), line("Hello", 0.1, 0.11, 0.2, 0.05)], 1.0);
        assert!(l.len() == 1 && l[0].text == "Hello world" && (l[0].w - 0.42).abs() < 1e-5 && (l[0].y - 0.1).abs() < 1e-5 && (l[0].h - 0.06).abs() < 1e-5);
        // The same distance is more in a wide picture.
        assert_eq!(in_order(vec![line("world", 0.32, 0.1, 0.2, 0.05), line("Hello", 0.1, 0.11, 0.2, 0.05)], 3.0).len(), 2);
        assert!(texts(vec![]).is_empty());
    }

    #[test]
    fn a_line_is_found_at_any_angle() {
        let (w, h) = (200usize, 120usize);
        // A bar of 100 by 12 around the middle, tilted.
        for tilt in [0.0f32, 0.2, -0.3] {
            let (sin, cos) = tilt.sin_cos();
            let sure: Vec<f32> = (0..w * h).map(|i| { let (x, y) = ((i % w) as f32 - 100.0, (i / w) as f32 - 60.0); if (x * cos + y * sin).abs() <= 50.0 && (y * cos - x * sin).abs() <= 6.0 { 0.9 } else { 0.05 } }).collect();
            let all = spots(&sure, w, h);
            assert_eq!(all.len(), 1, "{tilt}");
            let s = all[0];
            let by = 100.0 * 12.0 * 1.6 / 224.0;
            assert!((s.wide() - 100.0 - 2.0 * by).abs() < 4.0 && (s.high() - 12.0 - 2.0 * by).abs() < 4.0, "{tilt}: {s:?}");
            let (a, b) = (s.0[0], s.0[1]);
            assert!(((b.1 - a.1).atan2(b.0 - a.0) - tilt).abs() < 0.03 && a.0 < b.0, "{tilt}: {s:?}");
        }
        // Too small, or not sure enough.
        assert!(spots(&(0..w * h).map(|i| if i == 5000 { 0.9 } else { 0.0 }).collect::<Vec<_>>(), w, h).is_empty());
        assert!(spots(&(0..w * h).map(|i| if i / w < 20 { 0.4 } else { 0.0 }).collect::<Vec<_>>(), w, h).is_empty());
        assert!(spots(&vec![0.0; w * h], w, h).is_empty());
    }

    #[test]
    fn a_line_is_laid_flat() {
        // Red on the left, blue on the right, and dark along the top.
        let img = RgbImage::from_fn(300, 100, |x, y| if y < 20 { Rgb([0, 0, 0]) } else if x < 150 { Rgb([255, 0, 0]) } else { Rgb([0, 0, 255]) });
        let s = Spot([(50.0, 20.0), (250.0, 20.0), (250.0, 60.0), (50.0, 60.0)]);
        let f = flat(&img, &s, LONGEST);
        assert_eq!(f.dimensions(), (240, HIGH));
        assert!(f.get_pixel(5, 24) == &Rgb([255, 0, 0]) && f.get_pixel(234, 24) == &Rgb([0, 0, 255]));
        // Upside down, it starts at the other end.
        assert_eq!(flat(&img, &s.turned(2), LONGEST).get_pixel(5, 24), &Rgb([0, 0, 255]));
        assert_eq!(flat(&img, &s, 192).dimensions(), (192, HIGH));
        // Blue comes first, and grey fills it up.
        let Tensor::Float(v, shape) = sheets(&[f], 320, HIGH) else { panic!() };
        assert_eq!(shape, [1, 3, 48, 320]);
        let at = |c: usize, x: usize| v[(c * 48 + 24) * 320 + x];
        assert!(at(0, 5) == -1.0 && at(2, 5) == 1.0 && at(0, 234) == 1.0 && at(1, 300) == 0.0);
    }

    #[test]
    fn the_finder_gets_a_size_it_can_use() {
        assert_eq!(looked_at(1000, 1000), (992, 992));
        assert_eq!(looked_at(400, 300), (992, 736));
        assert_eq!(looked_at(4000, 3000), (2016, 1504));
        // However long it is, it isn't made larger than can be looked at.
        assert_eq!(looked_at(8000, 40), (2016, 32));
    }

    /// DECANT_ORT has the runtime, DECANT_OCR the models, and DECANT_PHOTOS pictures with text.
    #[test]
    #[ignore = "needs the models"]
    fn text_is_read() {
        let dir = |n: &str| std::path::PathBuf::from(std::env::var_os(n).unwrap());
        addons::stand_in("onnx-directml", dir("DECANT_ORT"));
        addons::stand_in(PACK, dir("DECANT_OCR"));
        for f in std::fs::read_dir(dir("DECANT_PHOTOS")).unwrap().flatten().map(|f| f.path()) {
            let img = image::open(&f).unwrap();
            let start = std::time::Instant::now();
            let found = read(&img).unwrap();
            println!("== {} {}x{}: {:.2} s, {} lines", f.display(), img.width(), img.height(), start.elapsed().as_secs_f64(), found.len());
            for l in found.iter().take(12) { println!("{:.3} {:.3} {:.3} {:.3}  {}", l.x, l.y, l.w, l.h, l.text); }
            assert!(found.iter().all(|l| l.x >= 0.0 && l.y >= 0.0 && l.x + l.w <= 1.001 && l.y + l.h <= 1.001));
        }
    }
}
