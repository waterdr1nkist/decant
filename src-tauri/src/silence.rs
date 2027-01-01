//! Finds where somebody speaks, so the dead air between can be cut out. A small learned model (Silero VAD) tells speech from games, music and
//! noise. Without it, ffmpeg goes by how loud it is, which is good enough for a quiet room.

use crate::media::{self, Args};
use crate::ort::{Place, Session, Tensor};
use crate::proc::{quiet, run, tool, Ctx, Res, CANCELLED};
use crate::vocals::{Hear, NONE};
use crate::{addons, sound};
use serde::Serialize;
use std::path::Path;

const MODEL: &str = "silero-vad";
const LABEL: &str = "Listening for speech";

/// A stretch somebody speaks in, in seconds into the file.
#[derive(Serialize, Clone, Copy, Debug, PartialEq)]
pub struct Span { pub from: f64, pub to: f64 }

const RATE: usize = 16_000;
/// The model hears this many samples at a time, and the end of what came before them.
const STEP: usize = 512;
const BEFORE: usize = 64;
const MOMENT: f64 = STEP as f64 / RATE as f64;

/// The model, and what it remembers of what it heard.
struct Listener { session: Session, state: Tensor, rate: Tensor, heard: Vec<f32> }
impl Listener {
    fn new(place: Place) -> Res<Self> {
        Ok(Listener { session: Session::open(&addons::file(MODEL), place)?, state: Tensor::Float(vec![0.0; 2 * 128], vec![2, 1, 128]), rate: Tensor::Int(vec![RATE as i64], vec![]), heard: vec![0.0; BEFORE + STEP] })
    }
    /// How likely it is that somebody speaks in the next `STEP` samples, from 0 to 1.
    fn next(&mut self, sound: &[f32]) -> Res<f32> {
        self.heard.copy_within(STEP.., 0);
        self.heard[BEFORE..].copy_from_slice(sound);
        let input = Tensor::Float(std::mem::take(&mut self.heard), vec![1, (BEFORE + STEP) as i64]);
        let out = self.session.run(&[("input", &input), ("state", &self.state), ("sr", &self.rate)], &["output", "stateN"]);
        self.heard = input.floats()?;
        let mut out = out?.into_iter();
        let said = out.next().and_then(|o| o.floats().ok()?.first().copied()).filter(|v| v.is_finite()).ok_or("The speech finder gave an answer that makes no sense. Repair it in Settings, under Add-ons.")?;
        if let Some(s) = out.next() { self.state = s; }
        Ok(said)
    }
}

/// Speech starts when the model is sure, and only ends once it's been unsure for a while, so a breath or a soft ending doesn't.
const STARTS: f32 = 0.5;
const ENDS: f32 = 0.35;
/// A gap shorter than this is part of what's said, and speech shorter than that was a cough or a click. In seconds.
const GAP: f64 = 0.3;
const LEAST: f64 = 0.2;
/// Turns how likely each moment is into stretches of speech.
fn spans(likely: &[f32], long: f64) -> Vec<Span> {
    let mut out: Vec<Span> = vec![];
    let mut from = None;
    for (i, p) in likely.iter().enumerate() {
        let at = i as f64 * MOMENT;
        match from {
            None if *p >= STARTS => from = Some(at),
            Some(f) if *p < ENDS => { out.push(Span { from: f, to: at }); from = None; }
            _ => {}
        }
    }
    if let Some(f) = from { out.push(Span { from: f, to: likely.len() as f64 * MOMENT }); }
    tidy(out, long)
}
/// Joins what's only a breath apart, and then drops what's too short to be speech.
fn tidy(all: Vec<Span>, long: f64) -> Vec<Span> {
    let mut out: Vec<Span> = vec![];
    for s in all {
        let s = Span { from: s.from.clamp(0.0, long), to: s.to.clamp(0.0, long) };
        match out.last_mut() { Some(l) if s.from - l.to < GAP => l.to = l.to.max(s.to), _ => out.push(s) }
    }
    out.retain(|s| s.to - s.from >= LEAST);
    out
}

/// Reads what ffmpeg says about silence, one fact in a line.
#[derive(Default)]
struct Quiet { since: Option<f64>, all: Vec<Span> }
impl Quiet {
    fn hear(&mut self, line: &str) {
        let Some((what, at)) = line.trim().split_once('=') else { return };
        let Ok(at) = at.trim().parse::<f64>() else { return };
        match what {
            "lavfi.silence_start" => self.since = Some(at),
            "lavfi.silence_end" => if let Some(from) = self.since.take() { self.all.push(Span { from, to: at }); },
            _ => {}
        }
    }
    /// Everything that isn't silent. Silence that never ended goes on to the end of the file.
    fn loud(mut self, long: f64) -> Vec<Span> {
        if let Some(from) = self.since { self.all.push(Span { from, to: long }); }
        let mut at = 0.0;
        let mut out = vec![];
        for q in self.all { if q.from > at { out.push(Span { from: at, to: q.from }); } at = q.to.max(at); }
        if long > at { out.push(Span { from: at, to: long }); }
        tidy(out, long)
    }
}
/// How quiet counts as silent: well below how loud the file is as a whole, so a soft recording isn't all silence and a loud one has some.
fn hush(loudness: f64) -> f64 { (loudness - 18.0).clamp(-60.0, -24.0) }

fn by_loudness(src: &Path, track: usize, long: f64, ctx: &Ctx) -> Res<Vec<Span>> {
    // `level` says what would bring it to -16.
    let limit = hush(-16.0 - sound::level(src, track, 0.0, long));
    ctx.check()?;
    let mut quiet_parts = Quiet::default();
    let args = Args::default().input(src).s(&format!("-map 0:a:{track} -vn -af aresample=async=1:first_pts=0,highpass=f=80,silencedetect=noise={limit:.1}dB:d={GAP},ametadata=mode=print:file=- -f null -"));
    run(quiet(tool("ffmpeg.exe")).args("-hide_banner -nostdin -loglevel error -nostats".split(' ')).args(args.0), ctx, |l| {
        quiet_parts.hear(l);
        // "frame:12 pts:12288 pts_time:0.256"
        if let Some(t) = l.split("pts_time:").nth(1).and_then(|t| t.trim().parse::<f64>().ok()) { ctx.progress((t / long) as f32, LABEL); }
    }).map_err(|e| if e == CANCELLED { e } else { format!("Couldn't read the audio of this file: {e}") })?;
    Ok(quiet_parts.loud(long))
}

fn by_model(src: &Path, track: usize, long: f64, ctx: &Ctx) -> Res<Vec<Span>> {
    addons::need(MODEL, ctx)?;
    ctx.progress(None, LABEL);
    // It hears a moment at a time, and each waits for the one before. A graphics card only makes that slower.
    let mut ear = Listener::new(Place::Processor)?;
    let mut from = Hear::new(src, track, RATE)?;
    let (mut sound, mut mono, mut likely) = (vec![[0.0f32; 2]; STEP], vec![0.0f32; STEP], vec![]);
    // It takes any sound that starts out of nothing for speech. So it hears the first second twice, and what it says the first time doesn't count.
    let mut first = vec![];
    loop {
        if from.next(&mut sound)? == 0 { break }
        for (m, s) in mono.iter_mut().zip(&sound) { *m = (s[0] + s[1]) / 2.0; }
        if first.len() < RATE {
            ear.next(&mono)?;
            first.extend_from_slice(&mono);
            if first.len() < RATE { continue }
            for m in first.chunks(STEP) { likely.push(ear.next(m)?); }
            continue;
        }
        likely.push(ear.next(&mono)?);
        if likely.len() % 64 == 0 { ctx.check()?; ctx.progress((likely.len() as f64 * MOMENT / long) as f32, LABEL); }
    }
    if first.is_empty() { return Err(from.why()) }
    if likely.is_empty() { for m in first.chunks(STEP) { likely.push(ear.next(m)?); } }
    Ok(spans(&likely, long.max(likely.len() as f64 * MOMENT)))
}

/// Where somebody speaks. `learned` uses the model. Empty if nobody does.
pub fn speech(src: &Path, track: usize, learned: bool, ctx: &Ctx) -> Res<Vec<Span>> {
    ctx.progress(None, LABEL);
    let info = media::probe(src)?;
    if track >= info.tracks.len().max(1) || info.audio.is_empty() { return Err(NONE.into()) }
    let long = info.duration.max(0.1);
    if learned { by_model(src, track, long, ctx) } else { by_loudness(src, track, long, ctx) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::proc::Com;
    use std::path::PathBuf;

    fn s(from: f64, to: f64) -> Span { Span { from, to } }
    /// Moments that are all as likely, for this many seconds.
    fn say(all: &[(f32, f64)]) -> Vec<f32> { all.iter().flat_map(|(p, long)| vec![*p; (long / MOMENT).round() as usize]).collect() }
    fn round(all: Vec<Span>) -> Vec<(f64, f64)> { all.iter().map(|s| ((s.from * 10.0).round() / 10.0, (s.to * 10.0).round() / 10.0)).collect() }

    #[test]
    fn speech_is_put_together_from_moments() {
        // A breath is part of a sentence, and a click isn't one.
        let heard = say(&[(0.1, 1.0), (0.9, 2.0), (0.1, 0.2), (0.9, 1.0), (0.0, 3.0), (0.9, 0.1), (0.0, 2.0), (0.8, 1.0)]);
        assert_eq!(round(spans(&heard, 60.0)), [(1.0, 4.2), (9.3, 10.3)]);
        // Unsure in the middle doesn't end it, and unsure at the start doesn't begin it.
        assert_eq!(round(spans(&say(&[(0.4, 1.0), (0.6, 1.0), (0.4, 1.0), (0.2, 1.0)]), 60.0)), [(1.0, 3.0)]);
        assert!(spans(&say(&[(0.2, 9.0)]), 9.0).is_empty() && spans(&[], 1.0).is_empty());
        assert_eq!(spans(&say(&[(0.9, 2.0)]), 1.5), [s(0.0, 1.5)], "never past the end");
    }
    #[test]
    fn words_a_breath_apart_become_one() {
        assert_eq!(tidy(vec![s(0.0, 0.1), s(0.35, 0.6), s(1.0, 1.1), s(2.0, 9.0)], 5.0), [s(0.0, 0.6), s(2.0, 5.0)]);
    }
    #[test]
    fn silence_from_ffmpeg_is_turned_round() {
        let heard = |lines: &[&str], long: f64| { let mut q = Quiet::default(); for l in lines { q.hear(l); } q.loud(long) };
        assert_eq!(heard(&["frame:9 pts:9 pts_time:1", "lavfi.silence_start=1.5", "lavfi.silence_end=3", "lavfi.silence_duration=1.5", "lavfi.silence_start=8"], 10.0), [s(0.0, 1.5), s(3.0, 8.0)]);
        assert_eq!(heard(&["lavfi.silence_start=0", "lavfi.silence_end=2"], 5.0), [s(2.0, 5.0)]);
        assert_eq!(heard(&[], 5.0), [s(0.0, 5.0)]);
        assert!(heard(&["lavfi.silence_start=0", "nonsense", "lavfi.silence_end=x"], 5.0).is_empty());
    }
    #[test]
    fn what_counts_as_silent_follows_the_recording() {
        assert_eq!([-16.0, -40.0, -70.0, 0.0].map(hush), [-34.0, -58.0, -60.0, -24.0]);
    }

    /// Loudness alone, on a real file: a tone, two seconds of almost nothing, and the tone again.
    #[test]
    fn quiet_parts_are_found_without_the_model() {
        let d = tempfile::tempdir().unwrap();
        let at = d.path().join("a.wav");
        assert!(quiet(tool("ffmpeg.exe")).args("-v error -f lavfi -i".split(' ')).arg("sine=440:d=6,volume='if(between(t,2,4),0.0005,0.6)':eval=frame").arg(&at).status().unwrap().success());
        let got = speech(&at, 0, false, &Ctx::silent()).unwrap();
        assert!(got.len() == 2 && (got[0].to - 2.0).abs() < 0.1 && (got[1].from - 4.0).abs() < 0.1 && (got[1].to - 6.0).abs() < 0.1, "{got:?}");
        assert_eq!(speech(&at, 3, false, &Ctx::silent()).unwrap_err(), NONE);
    }

    /// DECANT_ORT and DECANT_VAD are folders with the runtime and the model. DECANT_TALK is speech from 2 to 12 s and from 17 s on, with music or noise behind all of it.
    #[test]
    #[ignore = "needs the model"]
    fn speech_is_found_over_noise() {
        let var = |v: &str| PathBuf::from(std::env::var_os(v).unwrap());
        addons::stand_in("onnx-directml", var("DECANT_ORT"));
        addons::stand_in(MODEL, var("DECANT_VAD"));
        let _com = Com::start();
        for learned in [true, false] {
            let start = std::time::Instant::now();
            println!("learned {learned}: {:?} in {:.2} s", round(speech(&var("DECANT_TALK"), 0, learned, &Ctx::silent()).unwrap()), start.elapsed().as_secs_f64());
        }
        for place in [Place::Processor, Place::Card] {
            let mut ear = Listener::new(place).unwrap();
            let start = std::time::Instant::now();
            for _ in 0..300 { ear.next(&[0.01; STEP]).unwrap(); }
            println!("{place:?}: {:.2} ms for each moment", start.elapsed().as_secs_f64() * 1000.0 / 300.0);
        }
        let got = speech(&var("DECANT_TALK"), 0, true, &Ctx::silent()).unwrap();
        assert!((got[0].from - 2.0).abs() < 0.6 && got.iter().all(|s| s.to < 13.5 || s.from > 16.5), "{got:?}");
    }
}
