//! Takes the voice out of a song, or keeps only the voice. Singing is nearly always mixed into the middle, the same on the
//! left and the right, while most instruments are spread out. So this listens, tone by tone, for what both sides share.
//! Nothing is learned or downloaded, and a song of any length uses the same little memory.

use crate::media::{self, Args};
use crate::proc::{last_words, leash, quiet, tool, Ctx, Res};
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::thread::JoinHandle;

const N: usize = 4096;
const HOP: usize = N / 4;
const RATE: f32 = 48_000.0;

#[derive(Clone, Copy, Default)]
pub struct C { pub re: f32, pub im: f32 }

/// The plain radix-2 transform of `n` samples, with its tables made once.
pub struct Fft { n: usize, turn: Vec<C>, order: Vec<usize> }
impl Fft {
    pub fn new(n: usize) -> Self {
        let turn = (0..n / 2).map(|i| { let a = -std::f64::consts::TAU * i as f64 / n as f64; C { re: a.cos() as f32, im: a.sin() as f32 } }).collect();
        let bits = n.trailing_zeros();
        Fft { n, turn, order: (0..n).map(|i| i.reverse_bits() >> (usize::BITS - bits)).collect() }
    }
    pub fn run(&self, x: &mut [C], back: bool) {
        for (i, j) in self.order.iter().copied().enumerate() { if i < j { x.swap(i, j) } }
        let mut size = 2;
        while size <= self.n {
            let (half, step) = (size / 2, self.n / size);
            for block in x.chunks_exact_mut(size) {
                let (low, high) = block.split_at_mut(half);
                for k in 0..half {
                    let w = self.turn[k * step];
                    let im = if back { -w.im } else { w.im };
                    let (a, b) = (low[k], high[k]);
                    let t = C { re: b.re * w.re - b.im * im, im: b.re * im + b.im * w.re };
                    low[k] = C { re: a.re + t.re, im: a.im + t.im };
                    high[k] = C { re: a.re - t.re, im: a.im - t.im };
                }
            }
            size *= 2;
        }
        if back { for v in x { v.re /= self.n as f32; v.im /= self.n as f32; } }
    }
}

/// Works through sound a hop at a time. What comes out is `N - HOP` samples behind what goes in.
struct Splitter { fft: Fft, window: Vec<f32>, input: Vec<[f32; 2]>, output: Vec<[f32; 2]>, ll: Vec<f32>, rr: Vec<f32>, lr: Vec<f32>, mask: Vec<f32>, band: Vec<f32>, voice: bool }
impl Splitter {
    fn new(voice: bool) -> Self {
        let bins = N / 2 + 1;
        // How much of each tone may be a voice: nothing under 100 Hz, where the kick and bass live, and less of the very highest.
        let band = (0..bins).map(|k| {
            let hz = k as f32 * RATE / N as f32;
            ((hz - 100.0) / 90.0).clamp(0.0, 1.0) * (1.0 - 0.6 * ((hz - 9_000.0) / 5_000.0).clamp(0.0, 1.0))
        }).collect();
        Splitter {
            fft: Fft::new(N), window: (0..N).map(|i| (std::f32::consts::PI * (i as f32 + 0.5) / N as f32).sin()).collect(),
            input: vec![[0.0; 2]; N], output: vec![[0.0; 2]; N], ll: vec![0.0; bins], rr: vec![0.0; bins], lr: vec![0.0; bins], mask: vec![0.0; bins], band, voice,
        }
    }
    /// Takes and gives `HOP` samples.
    fn step(&mut self, sound: &mut [[f32; 2]]) {
        self.input.copy_within(HOP.., 0);
        self.input[N - HOP..].copy_from_slice(sound);
        // Both sides fit in one transform, as the two halves of a complex number.
        let mut x: Vec<C> = self.input.iter().zip(&self.window).map(|(s, w)| C { re: s[0] * w, im: s[1] * w }).collect();
        self.fft.run(&mut x, false);
        let bins = N / 2 + 1;
        let side = |k: usize| {
            let (a, b) = (x[k], x[(N - k) % N]);
            (C { re: (a.re + b.re) / 2.0, im: (a.im - b.im) / 2.0 }, C { re: (a.im + b.im) / 2.0, im: (b.re - a.re) / 2.0 })
        };
        let sides: Vec<(C, C)> = (0..bins).map(side).collect();
        // Shared over the last few moments, so two instruments that meet for an instant don't count.
        const KEEP: f32 = 0.62;
        for (k, (l, r)) in sides.iter().enumerate() {
            self.ll[k] = KEEP * self.ll[k] + l.re * l.re + l.im * l.im;
            self.rr[k] = KEEP * self.rr[k] + r.re * r.re + r.im * r.im;
            self.lr[k] = KEEP * self.lr[k] + l.re * r.re + l.im * r.im;
        }
        for k in 0..bins {
            let near = k.saturating_sub(1)..(k + 2).min(bins);
            let (mut both, mut all) = (0.0, 1e-12);
            for j in near { both += self.lr[j]; all += self.ll[j] + self.rr[j]; }
            let alike = (2.0 * both / all).clamp(0.0, 1.0);
            let want = ((alike - 0.55) / 0.4).clamp(0.0, 1.0);
            let want = want * want * (3.0 - 2.0 * want) * self.band[k];
            // Opens at once and closes gently. Closing at once makes a watery sound.
            self.mask[k] = if want > self.mask[k] { want } else { 0.7 * self.mask[k] + 0.3 * want };
        }
        let mut y = vec![C::default(); N];
        for (k, (l, r)) in sides.iter().enumerate() {
            let m = self.mask[k];
            let mid = C { re: (l.re + r.re) / 2.0 * m, im: (l.im + r.im) / 2.0 * m };
            let (l, r) = if self.voice { (mid, mid) } else { (C { re: l.re - mid.re, im: l.im - mid.im }, C { re: r.re - mid.re, im: r.im - mid.im }) };
            y[k] = C { re: l.re - r.im, im: l.im + r.re };
            if k > 0 && k < N / 2 { y[N - k] = C { re: l.re + r.im, im: r.re - l.im }; }
        }
        self.fft.run(&mut y, true);
        for ((o, v), w) in self.output.iter_mut().zip(&y).zip(&self.window) { o[0] += v.re * w / 2.0; o[1] += v.im * w / 2.0; }
        sound.copy_from_slice(&self.output[..HOP]);
        self.output.copy_within(HOP.., 0);
        self.output[N - HOP..].fill([0.0; 2]);
    }
}

/// A track of a file as plain stereo samples, read as they're needed.
pub struct Hear { from: std::process::Child, _leash: Option<win32job::Job>, errors: Option<JoinHandle<String>>, read: BufReader<std::process::ChildStdout>, raw: Vec<u8> }
impl Hear {
    pub fn new(src: &Path, track: usize, rate: usize) -> Res<Self> {
        let mut from = quiet(tool("ffmpeg.exe")).args(["-hide_banner", "-loglevel", "error", "-nostdin", "-i"]).arg(src)
            .args(format!("-map 0:a:{track} -vn -ac 2 -ar {rate} -af aresample=async=1:first_pts=0 -f f32le pipe:1").split(' ')).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| e.to_string())?;
        let _leash = leash(&from);
        let errors = from.stderr.take().map(last_words);
        let read = BufReader::with_capacity(1 << 18, from.stdout.take().ok_or("No sound")?);
        Ok(Hear { from, _leash, errors, read, raw: vec![] })
    }
    /// Fills `into`, with silence after the end. Says how much was real.
    pub fn next(&mut self, into: &mut [[f32; 2]]) -> Res<usize> {
        self.raw.resize(into.len() * 8, 0);
        let mut have = 0;
        while have < self.raw.len() { match self.read.read(&mut self.raw[have..]).map_err(|e| e.to_string())? { 0 => break, n => have += n } }
        let count = have / 8;
        for (s, b) in into.iter_mut().zip(self.raw.chunks_exact(8)).take(count) { *s = [f32::from_le_bytes([b[0], b[1], b[2], b[3]]), f32::from_le_bytes([b[4], b[5], b[6], b[7]])]; }
        into[count..].fill([0.0; 2]);
        Ok(count)
    }
    /// Why there was nothing to hear.
    pub fn why(mut self) -> String {
        let _ = self.from.wait();
        match self.errors.take().and_then(|e| e.join().ok()).unwrap_or_default() {
            said if said.is_empty() || said.contains("matches no streams") => NONE.into(),
            said => format!("Couldn't read the audio of this file: {said}"),
        }
    }
}
impl Drop for Hear { fn drop(&mut self) { let _ = self.from.kill(); let _ = self.from.wait(); } }

/// A FLAC being made. It only gets its name once it's whole, and leaves nothing behind otherwise.
pub struct Keep { into: std::process::Child, _leash: Option<win32job::Job>, errors: Option<JoinHandle<String>>, write: Option<BufWriter<std::process::ChildStdin>>, part: PathBuf, to: PathBuf }
impl Keep {
    pub fn new(to: &Path, rate: usize) -> Res<Self> {
        let part = to.with_extension("part");
        let args = Args::default().s(&format!("-hide_banner -loglevel error -nostdin -y -f f32le -ar {rate} -ac 2 -i pipe:0 -c:a flac -compression_level 3 -sample_fmt s16 -f flac")).one(&part);
        let mut into = quiet(tool("ffmpeg.exe")).args(args.0).stdin(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| e.to_string())?;
        let _leash = leash(&into);
        let errors = into.stderr.take().map(last_words);
        let write = into.stdin.take().map(|w| BufWriter::with_capacity(1 << 18, w));
        Ok(Keep { into, _leash, errors, write, part, to: to.into() })
    }
    pub fn add(&mut self, sound: impl Iterator<Item = [f32; 2]>) -> Res {
        let w = self.write.as_mut().ok_or("No sound")?;
        for s in sound { for v in s { if w.write_all(&v.clamp(-1.0, 1.0).to_le_bytes()).is_err() { return Err(self.why()); } } }
        Ok(())
    }
    pub fn done(mut self) -> Res {
        let whole = self.write.take().ok_or("No sound")?.flush().is_ok();
        if !self.into.wait().is_ok_and(|s| s.success()) || !whole { return Err(self.why()); }
        std::fs::rename(&self.part, &self.to).map_err(|e| e.to_string())
    }
    /// Why it couldn't be saved, in the encoder's own words.
    fn why(&mut self) -> String {
        drop(self.write.take());
        let _ = self.into.wait();
        unsaved(&self.errors.take().and_then(|e| e.join().ok()).unwrap_or_default())
    }
}
fn unsaved(said: &str) -> String { if said.is_empty() || said.contains("o space left") { FULL.into() } else { format!("Couldn't save the separated audio: {said}") } }
impl Drop for Keep { fn drop(&mut self) { drop(self.write.take()); let _ = self.into.kill(); let _ = self.into.wait(); let _ = std::fs::remove_file(&self.part); } }
const FULL: &str = "Couldn't save the separated audio. Check that the drive isn't full.";

const MONO: &str = "This audio is mono, so the basic method can't separate its vocals. Try the AI model instead.";

/// How different the two sides are, next to how loud they are. So a quiet song counts as much as a loud one.
#[derive(Default)]
struct Sides { apart: f64, all: f64 }
impl Sides {
    fn add(&mut self, sound: &[[f32; 2]]) {
        for s in sound {
            let loud = s[0].abs() + s[1].abs();
            // What's as good as silent says nothing.
            if loud > 1e-4 { self.apart += f64::from((s[0] - s[1]).abs()); self.all += f64::from(loud); }
        }
    }
    /// Without two different sides there's no middle to tell apart.
    fn same(&self) -> bool { self.all > 0.0 && self.apart / self.all < 1e-3 }
}

/// `voice` keeps the voice, otherwise everything else is kept. Writes a FLAC.
pub fn split(src: &Path, track: usize, voice: bool, to: &Path, ctx: &Ctx) -> Res {
    let about = media::probe(src)?;
    // The file says so itself, so nobody waits for the whole song to hear it.
    if about.mono.get(track) == Some(&true) { return Err(MONO.into()); }
    let long = about.duration.max(0.1);
    let label = if voice { "Keeping only vocals" } else { "Removing vocals" };
    ctx.progress(0.0, label);
    let (mut from, mut into) = (Hear::new(src, track, RATE as usize)?, Keep::new(to, RATE as usize)?);
    let (mut work, mut sound) = (Splitter::new(voice), vec![[0.0f32; 2]; HOP]);
    let (mut heard, mut skip, mut left, mut apart) = (0usize, N - HOP, 0usize, Sides::default());
    loop {
        let count = from.next(&mut sound)?;
        if count == 0 && left == 0 { break }
        apart.add(&sound[..count]);
        heard += count;
        left += count;
        work.step(&mut sound);
        let first = skip.min(HOP);
        skip -= first;
        let give = (HOP - first).min(left);
        into.add(sound[first..first + give].iter().copied())?;
        left -= give;
        if heard / HOP % 24 == 0 { ctx.check()?; ctx.progress((heard as f64 / RATE as f64 / long) as f32, label); }
    }
    if heard == 0 { return Err(from.why()); }
    if apart.same() { return Err(MONO.into()); }
    into.done()
}
pub const NONE: &str = "This file has no audio track.";

#[cfg(test)]
mod tests {
    use super::*;
    /// A "voice" of 440 Hz in the middle, and a "guitar" of 1000 Hz on the left.
    fn run(voice: bool) -> Vec<[f32; 2]> {
        let mut work = Splitter::new(voice);
        let tone = |i: usize, hz: f32| (i as f32 * hz * std::f32::consts::TAU / RATE).sin() * 0.3;
        (0..40).flat_map(|h| {
            let mut s: Vec<[f32; 2]> = (h * HOP..(h + 1) * HOP).map(|i| [tone(i, 440.0) + tone(i, 1000.0), tone(i, 440.0)]).collect();
            work.step(&mut s);
            s
        }).skip(20 * HOP).collect()
    }
    fn strength(s: &[[f32; 2]], side: usize, hz: f32) -> f32 {
        let (mut a, mut b) = (0.0, 0.0);
        for (i, v) in s.iter().enumerate() { let t = i as f32 * hz * std::f32::consts::TAU / RATE; a += v[side] * t.cos(); b += v[side] * t.sin(); }
        (a * a + b * b).sqrt() * 2.0 / s.len() as f32
    }
    /// A song 60 dB down still has two sides, and the same sound on both is mono however loud it is.
    #[test]
    fn a_quiet_song_isnt_called_mono() {
        let is_mono = |loud: f32, right: f32| {
            let mut s = Sides::default();
            s.add(&(0..48_000).map(|i| { let v = |hz: f32| (i as f32 * hz * std::f32::consts::TAU / RATE).sin() * loud; [v(440.0) + v(900.0), v(440.0) + v(900.0) * right] }).collect::<Vec<_>>());
            s.same()
        };
        assert!(!is_mono(0.3, 0.2) && !is_mono(0.0005, 0.2));
        assert!(is_mono(0.3, 1.0) && is_mono(0.0005, 1.0));
        assert!(!Sides::default().same(), "silence isn't mono, there's just nothing to take out");
    }
    #[test]
    fn a_failed_save_says_why() {
        assert!(unsaved("").contains("full") && unsaved("part: No space left on device").contains("full"));
        assert!(unsaved("Permission denied").ends_with("Permission denied"));
    }
    #[test]
    fn the_middle_is_told_from_the_sides() {
        let music = run(false);
        assert!(strength(&music, 0, 440.0) < 0.02 && strength(&music, 0, 1000.0) > 0.28, "{} {}", strength(&music, 0, 440.0), strength(&music, 0, 1000.0));
        let voice = run(true);
        assert!(strength(&voice, 1, 440.0) > 0.28 && strength(&voice, 1, 1000.0) < 0.02, "{} {}", strength(&voice, 1, 440.0), strength(&voice, 1, 1000.0));
    }
}
