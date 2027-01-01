//! Tells voices from music with a learned model, so it also works when both sit in the same place, or when the sound is mono.
//! The model (an MDX-Net by the makers of Ultimate Vocal Remover) is downloaded once, when somebody first asks for it, and runs
//! in the machine learning that's part of Windows: on the graphics card when that's quicker, otherwise on the processor.
//!
//! It works on a picture of the sound: 2560 tones by 256 moments, for both sides. It paints the music, and the voice is what's left.

use crate::media;
use crate::mind::{About, Mind};
use crate::net;
use crate::proc::{plain, Com, Ctx, Res};
use crate::vocals::{Fft, Hear, Keep, C};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, OnceLock, TryLockError};
use std::time::Duration;
use windows::AI::MachineLearning::LearningModel;
use windows::Storage::Streams::{DataWriter, InMemoryRandomAccessStream, RandomAccessStreamReference};

const MODEL: (&str, u64, &str) = ("UVR-MDX-NET-Inst_HQ_4.onnx", 59_074_650, "af6de857b80f3ea7c4fd7b0380e7138f5ecf91da3e5f140c463b5aa6d927636f");
const SOURCE: &str = "https://github.com/k2-fsa/sherpa-onnx/releases/download/source-separation-models/";
/// Where the file says which version of the format it's in, and what it says.
const STAMPS: [(usize, u8, u8); 2] = [(1, 6, 4), (59_074_341, 13, 9)];

static HOME: OnceLock<PathBuf> = OnceLock::new();
pub fn set_home(dir: PathBuf) { let _ = HOME.set(plain(&dir)); }
fn model() -> PathBuf { HOME.get().cloned().unwrap_or_else(|| std::env::temp_dir().join("decant-stems")).join(MODEL.0) }
pub fn model_ready() -> bool { model().exists() }
pub fn forget_model() -> Res { std::fs::remove_file(model()).map_err(|e| format!("Couldn't delete the AI vocal remover: {e}")) }

const RATE: usize = 44_100;
/// Samples in one moment's transform, from one moment to the next, and the tones and moments in a picture.
const N: usize = 5 * M;
const M: usize = 1024;
const HOP: usize = 1024;
const TONES: usize = 2560;
const MOMENTS: usize = 256;
/// Samples in one picture: just under six seconds.
const LONG: usize = HOP * (MOMENTS - 1);
/// Pictures overlap by this much and fade into each other, because the model knows least about their edges.
const FADE: usize = LONG / 4;
const STEP: usize = LONG - FADE;
/// The model paints a touch too quietly. Measured on music without a voice.
const LOUDER: f32 = 1.015;

type Sound = Vec<[f32; 2]>;

/// A transform of 5120 samples: five of 1024, joined.
struct Five { part: Fft, turn: Vec<C> }
impl Five {
    fn new() -> Self { Five { part: Fft::new(M), turn: (0..N).map(|i| { let a = -std::f64::consts::TAU * i as f64 / N as f64; C { re: a.cos() as f32, im: a.sin() as f32 } }).collect() } }
    /// `back` isn't divided by the length.
    fn run(&self, x: &mut [C], parts: &mut [Vec<C>; 5], back: bool) {
        for (r, p) in parts.iter_mut().enumerate() {
            p.clear();
            p.extend(x.iter().skip(r).step_by(5));
            self.part.run(p, back);
        }
        let whole = if back { M as f32 } else { 1.0 };
        for (k, out) in x.iter_mut().enumerate() {
            let mut sum = C::default();
            for (r, p) in parts.iter().enumerate() {
                let (v, w) = (p[k % M], self.turn[r * k % N]);
                let im = if back { -w.im } else { w.im };
                sum.re += v.re * w.re - v.im * im;
                sum.im += v.re * im + v.im * w.re;
            }
            *out = C { re: sum.re * whole, im: sum.im * whole };
        }
    }
}

/// Turns sound into pictures and back.
struct Painter { fft: Five, window: Vec<f32>, parts: [Vec<C>; 5], line: Vec<C>, weight: Vec<f32> }
impl Painter {
    fn new() -> Self {
        let window: Vec<f32> = (0..N).map(|i| (0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / N as f64).cos()) as f32).collect();
        let mut weight = vec![0.0; LONG + N];
        for m in 0..MOMENTS { for (i, w) in window.iter().enumerate() { weight[m * HOP + i] += w * w; } }
        Painter { fft: Five::new(), window, parts: Default::default(), line: vec![C::default(); N], weight }
    }
    /// Left and right go through one transform, as the two halves of a complex number. The picture holds the real and imaginary
    /// half of the left, then of the right, each as tones by moments.
    fn paint(&mut self, sound: &[[f32; 2]], picture: &mut Vec<f32>) {
        picture.clear();
        picture.resize(4 * TONES * MOMENTS, 0.0);
        let half = (N / 2) as i64;
        let last = LONG as i64 - 1;
        for m in 0..MOMENTS {
            for (i, (c, w)) in self.line.iter_mut().zip(&self.window).enumerate() {
                // Mirrored at both ends.
                let at = ((m * HOP + i) as i64 - half).abs();
                let s = sound[(if at > last { 2 * last - at } else { at }) as usize];
                *c = C { re: s[0] * w, im: s[1] * w };
            }
            self.fft.run(&mut self.line, &mut self.parts, false);
            for k in 0..TONES {
                let (a, b) = (self.line[k], self.line[(N - k) % N]);
                for (c, v) in [(a.re + b.re) / 2.0, (a.im - b.im) / 2.0, (a.im + b.im) / 2.0, (b.re - a.re) / 2.0].into_iter().enumerate() { picture[(c * TONES + k) * MOMENTS + m] = v; }
            }
        }
    }
    fn listen(&mut self, picture: &[f32]) -> Sound {
        let mut all = vec![[0.0f32; 2]; LONG + N];
        for m in 0..MOMENTS {
            self.line.fill(C::default());
            for k in 0..TONES {
                let v = |c: usize| picture[(c * TONES + k) * MOMENTS + m];
                let (l, r) = (C { re: v(0), im: v(1) }, C { re: v(2), im: v(3) });
                if k == 0 { self.line[0] = C { re: l.re, im: r.re }; continue }
                self.line[k] = C { re: l.re - r.im, im: l.im + r.re };
                self.line[N - k] = C { re: l.re + r.im, im: r.re - l.im };
            }
            self.fft.run(&mut self.line, &mut self.parts, true);
            for ((o, c), w) in all[m * HOP..].iter_mut().zip(&self.line).zip(&self.window) { o[0] += c.re * w / N as f32; o[1] += c.im * w / N as f32; }
        }
        all[N / 2..N / 2 + LONG].iter().zip(&self.weight[N / 2..]).map(|(s, w)| [s[0] / w, s[1] / w]).collect()
    }
}

/// The music in one picture's worth of sound.
fn music(p: &mut Painter, sound: &[[f32; 2]], picture: &mut Vec<f32>, think: &mut impl FnMut(&mut Vec<f32>) -> Res) -> Res<Sound> {
    // Nothing to hear, nothing to work out.
    if sound.iter().all(|s| s[0].abs().max(s[1].abs()) < 1e-4) { return Ok(sound.to_vec()); }
    p.paint(sound, picture);
    // The deepest rumble, under 26 Hz, is never a voice. The model was taught without it.
    const DEEP: usize = 3 * MOMENTS;
    let mut deep = Vec::with_capacity(4 * DEEP);
    for side in picture.chunks_exact_mut(TONES * MOMENTS) { deep.extend_from_slice(&side[..DEEP]); side[..DEEP].fill(0.0); }
    think(picture)?;
    for v in picture.iter_mut() { *v *= LOUDER; }
    for (side, was) in picture.chunks_exact_mut(TONES * MOMENTS).zip(deep.chunks_exact(DEEP)) { side[..DEEP].copy_from_slice(was); }
    Ok(p.listen(picture))
}

/// Goes through sound of any length a picture at a time. Gives the sound, and the music in it, in order.
fn through(mut next: impl FnMut(&mut [[f32; 2]]) -> Res<usize>, mut think: impl FnMut(&mut Vec<f32>) -> Res, mut give: impl FnMut(&[[f32; 2]], &[[f32; 2]]) -> Res) -> Res<usize> {
    let mut painter = Painter::new();
    // It starts one fade early, in silence, so the very first moments are as good as the rest.
    let (mut sound, mut out, mut picture) = (vec![[0.0f32; 2]; LONG], vec![[0.0f32; 2]; LONG], vec![]);
    let (mut have, mut skip, mut left, mut heard) = (FADE, FADE, 0, 0);
    let rise: Vec<f32> = (0..FADE).map(|i| (std::f32::consts::FRAC_PI_2 * (i as f32 + 0.5) / FADE as f32).sin().powi(2)).collect();
    loop {
        let count = next(&mut sound[have..])?;
        heard += count;
        left += count;
        if left == 0 { return Ok(heard) }
        let found = music(&mut painter, &sound, &mut picture, &mut think)?;
        for (i, (o, f)) in out.iter_mut().zip(&found).enumerate() {
            let w = if i < FADE { rise[i] } else if i >= STEP { 1.0 - rise[i - STEP] } else { 1.0 };
            o[0] += f[0] * w;
            o[1] += f[1] * w;
        }
        let to = STEP.min(skip + left);
        give(&sound[skip..to], &out[skip..to])?;
        left -= to - skip;
        skip = 0;
        sound.copy_within(STEP.., 0);
        out.copy_within(STEP.., 0);
        out[FADE..].fill([0.0; 2]);
        have = FADE;
    }
}

// ---------------------------------------------------------------- the model

fn say(e: windows::core::Error) -> String { format!("Windows couldn't run the AI vocal remover: {}", e.message()) }

/// Opens the model. Its file says version 13 of the format, which Windows 10 can't read, but everything it uses has been the
/// same since version 9. So it's read into memory and called that.
fn open(file: &Path) -> Res<LearningModel> {
    let mut bytes = std::fs::read(file).map_err(|e| e.to_string())?;
    for (at, was, now) in STAMPS {
        match bytes.get_mut(at) { Some(b) if *b == was => *b = now, _ => return Err("The AI vocal remover is damaged. Remove it in Settings, then try again.".into()) }
    }
    let load = || {
        let stream = InMemoryRandomAccessStream::new()?;
        let w = DataWriter::CreateDataWriter(&stream)?;
        w.WriteBytes(&bytes)?;
        w.StoreAsync()?.join()?;
        w.DetachStream()?;
        LearningModel::LoadFromStream(&RandomAccessStreamReference::CreateFromStream(&stream)?)
    };
    load().map_err(say)
}

static ABOUT: About = About {
    open: || open(&model()), shape: &[1, 4, TONES as i64, MOMENTS as i64], out: 4 * TONES * MOMENTS, slow: 1.0, say,
    bad: "The AI model couldn't separate this audio. Try the basic method instead.", best: Mutex::new(None),
};

/// One at a time: two would both fetch the model and fight over the graphics card. One that was cancelled may still be finishing
/// its last picture when the next one starts.
fn turn(ctx: &Ctx) -> Res<MutexGuard<'static, ()>> {
    static ONE: Mutex<()> = Mutex::new(());
    loop {
        match ONE.try_lock() {
            Ok(one) => return Ok(one),
            Err(TryLockError::Poisoned(p)) => return Ok(p.into_inner()),
            Err(TryLockError::WouldBlock) => { ctx.check()?; std::thread::sleep(Duration::from_millis(50)); }
        }
    }
}

/// Writes the music and the voice of a track as two FLACs.
pub fn split(src: &Path, track: usize, music: &Path, voice: &Path, ctx: &Ctx) -> Res {
    const LABEL: &str = "Separating vocals";
    ctx.progress(None, LABEL);
    let _one = turn(ctx)?;
    let _com = Com::start();
    let file = model();
    if !file.exists() { net::file(&format!("{SOURCE}{}", MODEL.0), MODEL.1, MODEL.2, &file, ctx, "Downloading the AI vocal remover (one time)")?; }
    ctx.progress(None, LABEL);
    let long = media::probe(src)?.duration.max(0.1);
    let mut from = Hear::new(src, track, RATE)?;
    let (mut one, mut two) = (Keep::new(music, RATE)?, Keep::new(voice, RATE)?);
    let mut mind = Mind::new(&ABOUT);
    let mut done = 0;
    let heard = through(|into| from.next(into), |picture| { ctx.check()?; *picture = mind.run(picture)?; Ok(()) }, |sound, found| {
        one.add(found.iter().copied())?;
        two.add(sound.iter().zip(found).map(|(s, f)| [s[0] - f[0], s[1] - f[1]]))?;
        done += sound.len();
        ctx.progress((done as f64 / RATE as f64 / long) as f32, LABEL);
        ctx.check()
    })?;
    if heard == 0 { return Err(from.why()); }
    one.done()?;
    two.done()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::proc::CANCELLED;
    use std::time::Instant;

    fn noise(n: usize) -> Sound {
        let mut r = 7u32;
        let mut next = || { r = r.wrapping_mul(1_664_525).wrapping_add(1_013_904_223); (r >> 8) as f32 / (1 << 24) as f32 - 0.5 };
        (0..n).map(|_| [next(), next()]).collect()
    }
    fn worst(a: &[[f32; 2]], b: &[[f32; 2]]) -> f32 { a.iter().zip(b).map(|(a, b)| (a[0] - b[0]).abs().max((a[1] - b[1]).abs())).fold(0.0, f32::max) }

    /// With a model that calls everything music, what comes out is what went in: no gaps, seams or shifts.
    #[test]
    fn nothing_is_lost_between_pictures() {
        for long in [1, STEP + 1] {
            // Without the very highest tone, which the model doesn't look at.
            let mut all = noise(long);
            for i in (1..long).rev() { all[i] = [(all[i][0] + all[i - 1][0]) / 2.0, (all[i][1] + all[i - 1][1]) / 2.0]; }
            let (mut at, mut same, mut found) = (0, vec![], vec![]);
            let heard = through(|into| { let n = into.len().min(long - at); into[..n].copy_from_slice(&all[at..at + n]); into[n..].fill([0.0; 2]); at += n; Ok(n) }, |p| { p.iter_mut().for_each(|v| *v /= LOUDER); Ok(()) }, |s, f| { same.extend_from_slice(s); found.extend_from_slice(f); Ok(()) }).unwrap();
            assert_eq!((heard, same.len(), found.len()), (long, long, long));
            assert!(worst(&all, &same) == 0.0 && worst(&all, &found) < 2e-3, "{long}: {}", worst(&all, &found));
        }
    }

    /// The second of two waits for the first, and can be cancelled while it does.
    #[test]
    fn splits_take_turns() {
        let first = turn(&Ctx::silent()).unwrap();
        let ctx = Ctx::silent();
        let second = std::thread::spawn({ let ctx = ctx.clone(); move || turn(&ctx).map(|_| ()) });
        std::thread::sleep(Duration::from_millis(120));
        assert!(!second.is_finished());
        ctx.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
        assert_eq!(second.join().unwrap().unwrap_err(), CANCELLED);
        drop(first);
        assert!(turn(&Ctx::silent()).is_ok());
    }

    /// A tone lands where the model expects it, on its own side.
    #[test]
    fn pictures_show_the_right_tone() {
        let mut picture = vec![];
        let sound: Sound = (0..LONG).map(|i| [0.0, (std::f64::consts::TAU * 300.0 * i as f64 / N as f64).cos() as f32]).collect();
        Painter::new().paint(&sound, &mut picture);
        let at = |c: usize, k: usize| picture[(c * TONES + k) * MOMENTS + 128];
        assert!((at(2, 300).hypot(at(3, 300)) - N as f32 / 4.0).abs() < 1.0, "{}", at(2, 300));
        assert!(at(0, 300).hypot(at(1, 300)) < 0.01 && at(2, 340).hypot(at(3, 340)) < 0.01);
    }

    /// DECANT_MODEL, DECANT_SONG and DECANT_OUT say where things are.
    #[test]
    #[ignore = "needs the model"]
    fn a_song_is_separated() {
        let var = |v: &str| PathBuf::from(std::env::var_os(v).unwrap());
        set_home(var("DECANT_MODEL"));
        let (song, out) = (var("DECANT_SONG"), var("DECANT_OUT"));
        let _com = Com::start();
        let start = Instant::now();
        let ctx = Ctx::new(Default::default(), |_, _| {});
        split(&song, 0, &out.join("music.flac"), &out.join("voice.flac"), &ctx).unwrap();
        println!("whole song: {:.2} s", start.elapsed().as_secs_f64());
        for voice in [false, true] { if let Err(e) = crate::vocals::split(&song, 0, voice, &out.join(if voice { "basic-voice.flac" } else { "basic-music.flac" }), &ctx) { println!("basic: {e}"); } }
    }

    /// How long one picture takes on the graphics card and on the processor, and that a PC without a card gets the same answer.
    #[test]
    #[ignore = "needs the model"]
    fn the_model_is_timed() {
        set_home(PathBuf::from(std::env::var_os("DECANT_MODEL").unwrap()));
        let _com = Com::start();
        let picture = vec![0.01; 4 * TONES * MOMENTS];
        Mind::time(&ABOUT, &picture);
        let (one, two) = (Mind::new(&ABOUT).run(&picture).unwrap(), Mind::on_processor(&ABOUT).run(&picture).unwrap());
        let (apart, loud) = one.iter().zip(&two).fold((0.0f32, 0.0f32), |(a, l), (x, y)| (a.max((x - y).abs()), l.max(x.abs())));
        println!("card and processor differ by {apart:.5} at most, of {loud:.5}");
        assert!(apart < loud * 0.01);
    }
}
