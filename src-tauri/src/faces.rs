//! Finds what somebody may want to hide in a photo: faces, with a small learned model (YuNet), and text, with what Windows has for that.
//! Both only say where things are. Hiding them is the privacy brush's work, so a face that was found is hidden exactly like one that was painted over.

use crate::mind::{About, Mind};
use crate::pdf::Area;
use crate::proc::{Com, Ctx, Res, Staging};
use crate::ort::{self, Place, Session, Tensor};
use crate::{addons, images, ocr};
use image::imageops::FilterType;
use image::{DynamicImage, RgbImage};
use std::path::Path;
use std::sync::Mutex;
use windows::core::HSTRING;
use windows::AI::MachineLearning::LearningModel;

const MODEL: &str = "privacy-blur";
/// The side of the picture the model looks at.
const N: u32 = 640;
/// It answers for every spot on three grids, one for each size of face: this many pixels from one spot to the next.
const STEPS: [usize; 3] = [8, 16, 32];
const SPOTS: usize = 80 * 80 + 40 * 40 + 20 * 20;
/// How sure it has to be. Low for a face finder: a box too many is one click, and a face that was missed is out there for good.
const SURE: f32 = 0.6;

static ABOUT: About = About {
    open: || LearningModel::LoadFromFilePath(&HSTRING::from(addons::file(MODEL).as_os_str())).map_err(say), shape: &[1, 3, N as i64, N as i64], out: SPOTS * 16, slow: 0.3, say,
    bad: "The face finder gave an answer that makes no sense. Repair it in Settings, under Add-ons.", best: Mutex::new(None),
};
fn say(e: windows::core::Error) -> String { format!("Windows couldn't run the face finder: {}", e.message()) }

/// A face in pixels, and how sure it is.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Face { x: f32, y: f32, w: f32, h: f32, sure: f32 }
impl Face {
    fn size(&self) -> f32 { self.w * self.h }
    fn shared(&self, o: &Face) -> f32 { ((self.x + self.w).min(o.x + o.w) - self.x.max(o.x)).max(0.0) * ((self.y + self.h).min(o.y + o.h) - self.y.max(o.y)).max(0.0) }
}

/// Reads the model's answer. For each size of face there's whether it's a face, whether anything is there, where, and five points on it that
/// aren't needed here. They come one kind after another, and each kind has all three sizes.
fn decode(out: &[f32]) -> Vec<Face> {
    let mut all = vec![];
    let mut first = 0;
    for step in STEPS {
        let side = N as usize / step;
        for i in 0..side * side {
            let n = first + i;
            let sure = (out[n].clamp(0.0, 1.0) * out[SPOTS + n].clamp(0.0, 1.0)).sqrt();
            if sure < SURE { continue }
            let b = &out[2 * SPOTS + n * 4..][..4];
            let s = step as f32;
            let (w, h) = (b[2].min(8.0).exp() * s, b[3].min(8.0).exp() * s);
            all.push(Face { x: ((i % side) as f32 + b[0]) * s - w / 2.0, y: ((i / side) as f32 + b[1]) * s - h / 2.0, w, h, sure });
        }
        first += side * side;
    }
    all
}

/// One box for each face: the surest one. Another is the same face if they share much of their room, or if it's mostly inside, as half a face at
/// the edge of a closer look is.
fn settle(mut all: Vec<Face>) -> Vec<Face> {
    all.sort_by(|a, b| b.sure.total_cmp(&a.sure));
    let mut out: Vec<Face> = vec![];
    for f in all {
        let same = |o: &Face| { let s = o.shared(&f); s / (o.size() + f.size() - s).max(1e-6) > 0.3 || s / f.size().min(o.size()).max(1e-6) > 0.7 };
        match out.iter_mut().find(|o| same(o)) {
            // The larger of the two, so nothing that was found sticks out.
            Some(o) => if f.size() > o.size() && f.sure > o.sure * 0.8 { *o = Face { sure: o.sure, ..f } },
            None => out.push(f),
        }
    }
    out
}

/// What the model looks at: blue, green and red one after another, as large as fits in the top left corner.
fn picture(img: &RgbImage) -> (Vec<f32>, f32) {
    let k = N as f32 / img.width().max(img.height()) as f32;
    let (w, h) = (((img.width() as f32 * k).round() as u32).clamp(1, N), ((img.height() as f32 * k).round() as u32).clamp(1, N));
    let small = image::imageops::resize(img, w, h, FilterType::Triangle);
    let side = N as usize;
    let mut data = vec![0.0; 3 * side * side];
    for (x, y, p) in small.enumerate_pixels() { for c in 0..3 { data[c * side * side + y as usize * side + x as usize] = p[2 - c] as f32; } }
    (data, k)
}

/// What runs the model. Windows can since Windows 11 and needs nothing for it. An older one may not know a model this new, and then it's the add-on that
/// other add-ons need too. On the processor either way: it's done before a graphics card would be ready.
enum Eyes { Windows(Mind), Own(Session) }
impl Eyes {
    fn look(&mut self, data: Vec<f32>) -> Res<Vec<f32>> {
        if let Eyes::Windows(m) = self {
            match m.run(&data) {
                Ok(out) => return Ok(out),
                Err(_) if ort::ready() => *self = Eyes::Own(Session::open(&addons::file(MODEL), Place::Processor)?),
                Err(e) => return Err(format!("{e}\nInstalling the Modern AI Runtime in Settings, under Add-ons, may help.")),
            }
        }
        let Eyes::Own(s) = self else { unreachable!() };
        let out = s.run(&[("input", &Tensor::Float(data, ABOUT.shape.to_vec()))], &ANSWERS)?.into_iter().map(Tensor::floats).collect::<Res<Vec<_>>>()?.concat();
        if out.len() == ABOUT.out { Ok(out) } else { Err(ABOUT.bad.into()) }
    }
}
/// What the model calls its answers, in the order Windows gives them.
const ANSWERS: [&str; 12] = ["cls_8", "cls_16", "cls_32", "obj_8", "obj_16", "obj_32", "bbox_8", "bbox_16", "bbox_32", "kps_8", "kps_16", "kps_32"];

/// The parts of a photo that get a look of their own: all of it, and in a larger one closer looks that overlap, for people far away.
fn looks(w: u32, h: u32) -> Vec<(u32, u32, u32, u32)> {
    let long = w.max(h);
    let mut all = vec![(0, 0, w, h)];
    // How many there are each way, and how many tenths of the photo each sees.
    for (n, part) in [(2, 6), (3, 4)] {
        if long <= N * n * 3 / 4 { break }
        let (a, b) = ((w * part).div_ceil(10), (h * part).div_ceil(10));
        for y in 0..n { for x in 0..n { all.push(((w - a) * x / (n - 1), (h - b) * y / (n - 1), a, b)); } }
    }
    all
}

fn faces(img: &DynamicImage, ctx: &Ctx) -> Res<Vec<Area>> {
    addons::need(MODEL, ctx)?;
    ctx.progress(None, "Looking for faces");
    let _com = Com::start();
    let rgb = images::on_white(img);
    let mut eyes = Eyes::Windows(Mind::on_processor(&ABOUT));
    let mut all = vec![];
    for (x, y, w, h) in looks(rgb.width(), rgb.height()) {
        ctx.check()?;
        let (data, k) = picture(&image::imageops::crop_imm(&rgb, x, y, w, h).to_image());
        all.extend(decode(&eyes.look(data)?).into_iter().map(|f| Face { x: f.x / k + x as f32, y: f.y / k + y as f32, w: f.w / k, h: f.h / k, sure: f.sure }));
    }
    let (w, h) = (rgb.width() as f32, rgb.height() as f32);
    Ok(settle(all).into_iter().filter_map(|f| area(f.x / w, f.y / h, f.w / w, f.h / h)).collect())
}

/// A box as fractions of the photo, without what's outside it.
fn area(x: f32, y: f32, w: f32, h: f32) -> Option<Area> {
    let (l, t, r, b) = (x.clamp(0.0, 1.0), y.clamp(0.0, 1.0), (x + w).clamp(0.0, 1.0), (y + h).clamp(0.0, 1.0));
    (r - l > 1e-4 && b - t > 1e-4).then_some(Area { x: l, y: t, w: r - l, h: b - t })
}

/// Where the faces are in a photo, or the lines of `text`, as fractions of it as it came. From the top down.
pub fn find(src: &Path, text: bool, ctx: &Ctx) -> Res<Vec<Area>> {
    ctx.progress(None, "Reading photo");
    let st = Staging::new(&std::env::temp_dir())?;
    let img = images::load(src, &st, ctx)?.plain();
    ctx.check()?;
    let mut all = if text {
        ctx.progress(None, "Looking for text");
        let _com = Com::start();
        ocr::read(&img)?.into_iter().filter_map(|l| area(l.x, l.y, l.w, l.h)).collect()
    } else { faces(&img, ctx)? };
    ctx.check()?;
    all.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)));
    Ok(all)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// An answer with faces in it: which grid, which spot, how sure, and the four numbers that say where.
    fn answer(faces: &[(usize, usize, usize, f32, [f32; 4])]) -> Vec<f32> {
        let mut out = vec![0.0; SPOTS * 16];
        for (grid, col, row, sure, b) in faces {
            let n = STEPS[..*grid].iter().map(|s| (640 / s) * (640 / s)).sum::<usize>() + row * (640 / STEPS[*grid]) + col;
            out[n] = *sure;
            out[SPOTS + n] = *sure;
            out[2 * SPOTS + n * 4..][..4].copy_from_slice(b);
        }
        out
    }
    #[test]
    fn boxes_are_where_the_model_says() {
        let got = decode(&answer(&[(0, 10, 20, 0.9, [0.5, 0.0, 2f32.ln(), 3f32.ln()]), (2, 19, 19, 0.7, [0.0, 0.5, 0.0, 0.0]), (1, 3, 3, 0.5, [0.0; 4])]));
        let near = |a: Face, b: [f32; 5]| [a.x, a.y, a.w, a.h, a.sure].iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-3);
        assert_eq!(got.len(), 2, "one that isn't sure enough is left out");
        assert!(near(got[0], [84.0 - 8.0, 160.0 - 12.0, 16.0, 24.0, 0.9]), "{got:?}");
        assert!(near(got[1], [608.0 - 16.0, 624.0 - 16.0, 32.0, 32.0, 0.7]), "{got:?}");
        // Nonsense stays a number.
        assert!(decode(&answer(&[(0, 0, 0, 1.0, [0.0, 0.0, 900.0, 900.0])]))[0].w.is_finite());
    }
    #[test]
    fn every_face_gets_one_box() {
        let f = |x, y, w, h, sure| Face { x, y, w, h, sure };
        let got = settle(vec![f(0.0, 0.0, 100.0, 100.0, 0.8), f(5.0, 5.0, 100.0, 100.0, 0.95), f(300.0, 0.0, 50.0, 50.0, 0.7), f(90.0, 0.0, 100.0, 100.0, 0.9)]);
        assert_eq!(got.iter().map(|f| (f.x, f.sure)).collect::<Vec<_>>(), [(5.0, 0.95), (90.0, 0.9), (300.0, 0.7)], "neighbours that only touch are two people");
        // Half of a face, from a closer look that ended there, is the same face. The whole one is what's kept.
        let got = settle(vec![f(0.0, 0.0, 40.0, 100.0, 0.9), f(0.0, 0.0, 100.0, 100.0, 0.85)]);
        assert_eq!(got, [f(0.0, 0.0, 100.0, 100.0, 0.9)]);
        assert!(settle(vec![]).is_empty());
    }
    #[test]
    fn a_large_photo_is_looked_at_more_closely() {
        assert_eq!(looks(800, 600), [(0, 0, 800, 600)]);
        assert_eq!([(961, 3), (1440, 1000), (1441, 1000)].map(|(w, h)| looks(w, h).len()), [5, 5, 14]);
        for (w, h) in [(4000, 3000), (961, 3), (1, 5000)] {
            let all = looks(w, h);
            assert!(all.iter().all(|(x, y, a, b)| *a > 0 && *b > 0 && x + a <= w && y + b <= h), "{w} {h}: {all:?}");
            // Nothing lies between two of them.
            for (n, from) in [(2, 1), (3, 5)] { if all.len() > from { for i in 0..n - 1 { let (l, r) = (all[from + i], all[from + i + 1]); assert!(l.0 + l.2 > r.0 || w == 1, "{l:?} {r:?}"); } } }
            assert!(all.iter().skip(1).any(|(x, y, a, b)| x + a == w && y + b == h));
        }
    }
    #[test]
    fn boxes_stay_on_the_photo() {
        let a = area(-0.1, 0.9, 0.3, 0.3).unwrap();
        assert!(a.x == 0.0 && (a.w - 0.2).abs() < 1e-6 && (a.y + a.h - 1.0).abs() < 1e-6);
        assert!(area(1.2, 0.0, 0.1, 0.1).is_none() && area(f32::NAN, 0.0, 0.1, 0.1).is_none());
    }
    #[test]
    fn a_tall_photo_keeps_its_shape() {
        let (data, k) = picture(&RgbImage::from_pixel(320, 1280, image::Rgb([10, 20, 30])));
        assert_eq!((k, data[0], data[640 * 640], data[2 * 640 * 640]), (0.5, 30.0, 20.0, 10.0));
        assert!(data[159] == 30.0 && data[160] == 0.0, "nothing beside it");
    }

    /// DECANT_FACES is a folder with the model, and DECANT_PHOTO a photo with faces in it.
    #[test]
    #[ignore = "needs the model"]
    fn faces_are_found() {
        addons::stand_in(MODEL, PathBuf::from(std::env::var_os("DECANT_FACES").unwrap()));
        let start = std::time::Instant::now();
        let got = find(&PathBuf::from(std::env::var_os("DECANT_PHOTO").unwrap()), false, &Ctx::silent()).unwrap();
        println!("{} faces in {:.2} s", got.len(), start.elapsed().as_secs_f64());
        for a in &got { println!("{:.3} {:.3} {:.3} {:.3}", a.x, a.y, a.w, a.h); }
        assert!(!got.is_empty());
        // Windows reads text by itself, so this only says what it found.
        let text = find(&PathBuf::from(std::env::var_os("DECANT_PHOTO").unwrap()), true, &Ctx::silent()).unwrap();
        println!("text: {text:?}");
        let _com = Com::start();
        // The add-on for older versions of Windows says the same.
        let Some(dir) = std::env::var_os("DECANT_ORT") else { return };
        addons::stand_in("onnx-directml", dir.into());
        let (data, _) = picture(&image::open(std::env::var_os("DECANT_PHOTO").unwrap()).unwrap().to_rgb8());
        let a = decode(&Eyes::Windows(Mind::on_processor(&ABOUT)).look(data.clone()).unwrap());
        let b = decode(&Eyes::Own(Session::open(&addons::file(MODEL), Place::Processor).unwrap()).look(data).unwrap());
        assert!(!a.is_empty() && a.len() == b.len() && a.iter().zip(&b).all(|(a, b)| (a.x - b.x).abs() < 0.1 && (a.h - b.h).abs() < 0.1));
    }
}
