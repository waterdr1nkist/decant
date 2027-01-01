//! Turning speech into subtitles, on this PC, with whisper.cpp.

use crate::proc::{plain, quiet, run, stem, Ctx, Res, Staging, CANCELLED};
use crate::edit::Word;
use crate::{media, net};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

struct Model { id: &'static str, file: &'static str, size: u64, sha256: &'static str }
const MODELS: [Model; 2] = [
    Model { id: "fast", file: "ggml-base-q5_1.bin", size: 59_707_625, sha256: "422f1ae452ade6f30a004d7e5c6a43195e4433bc370bf23fac9cc591f01a8898" },
    Model { id: "accurate", file: "ggml-large-v3-turbo-q5_0.bin", size: 574_041_195, sha256: "394221709cd5ad1f40c46e6031ca61bce88931e6e088c188294c6d5a55ffa7e2" },
];
const SOURCE: &str = "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/";

static HOME: OnceLock<PathBuf> = OnceLock::new();
pub fn set_home(dir: PathBuf) { let _ = HOME.set(plain(&dir)); }
fn home() -> PathBuf { HOME.get().cloned().unwrap_or_else(|| std::env::temp_dir().join("decant-speech")) }

#[derive(Serialize)]
pub struct ModelInfo { id: &'static str, mb: u64, ready: bool }

pub fn models() -> Vec<ModelInfo> {
    MODELS.iter().map(|m| ModelInfo { id: m.id, mb: (m.size + 500_000) / 1_000_000, ready: home().join(m.file).exists() }).collect()
}

pub fn forget(id: &str) -> Res {
    let m = MODELS.iter().find(|m| m.id == id).ok_or("Unknown speech model.")?;
    std::fs::remove_file(home().join(m.file)).map_err(|e| format!("Couldn't delete the speech model: {e}"))
}

struct Cue { from: f64, to: f64, text: String }

fn stamp(t: f64) -> String {
    let ms = (t * 1000.0).round() as u64;
    format!("{:02}:{:02}:{:02},{:03}", ms / 3_600_000, ms / 60_000 % 60, ms / 1000 % 60, ms % 1000)
}

/// Reads a line like "[00:00:01.000 --> 00:00:03.500]   Hello."
fn cue(line: &str) -> Option<Cue> {
    let (times, text) = line.trim().strip_prefix('[')?.split_once(']')?;
    let (a, b) = times.split_once("-->")?;
    let secs = |s: &str| s.trim().split(':').try_fold(0.0, |t, p| Some(t * 60.0 + p.parse::<f64>().ok()?));
    Some(Cue { from: secs(a)?, to: secs(b)?, text: text.trim().into() })
}

/// Two or three letters that name a language. Anything else lets the model find out.
fn tongue(code: &str) -> &str { if (2..=3).contains(&code.len()) && code.bytes().all(|b| b.is_ascii_lowercase()) { code } else { "auto" } }

/// What's said, in lines, or word by word. Empty if nobody speaks.
fn hear(src: &Path, track: usize, model: &str, language: &str, words: bool, st: &Staging, ctx: &Ctx) -> Res<Vec<Cue>> {
    let info = media::probe(src)?;
    if info.audio.is_empty() { return Err("This file has no audio track.".into()); }
    let m = MODELS.iter().find(|m| m.id == model).unwrap_or(&MODELS[0]);
    let brain = home().join(m.file);
    {
        // Two files started together shouldn't both fetch it.
        static ONE: Mutex<()> = Mutex::new(());
        let _one = ONE.lock().unwrap_or_else(|p| p.into_inner());
        if !brain.exists() { net::file(&format!("{SOURCE}{}", m.file), m.size, m.sha256, &brain, ctx, "Downloading the speech model (one time)")?; }
    }
    let tool = crate::extras::WHISPER.get(ctx)?;
    let wav = st.path("speech.wav");
    media::voice(src, track, &wav, info.duration, ctx)?;

    ctx.progress(0.05, "Transcribing");
    let threads = std::thread::available_parallelism().map_or(4, |n| (n.get() / 2).clamp(2, 8));
    let mut cmd = quiet(tool);
    cmd.arg("--model").arg(&brain).arg("--file").arg(&wav).args(["--language", tongue(language), "--no-prints", "--threads", &threads.to_string()]);
    if words { cmd.args(["--max-len", "1", "--split-on-word"]); }
    let mut cues: Vec<Cue> = vec![];
    run(&mut cmd, ctx, |l| if let Some(c) = cue(l) {
        ctx.progress(0.05 + 0.95 * (c.to / info.duration.max(0.1)) as f32, "Transcribing");
        cues.push(c);
    }).map_err(|e| if e == CANCELLED { e } else { format!("Couldn't transcribe this file.\n{e}") })?;
    // Sounds are written as [Music] or (applause), and arrive in pieces when it goes word by word. That isn't speech.
    Ok(without_sounds(cues))
}

/// The most pieces a sound is made of. Anything longer isn't one: the mark that should end it is missing.
const ASIDE: usize = 8;
fn without_sounds(cues: Vec<Cue>) -> Vec<Cue> {
    let ends = |c: &Cue, mark: char| c.text.trim_end_matches(['.', ',', '!', '?', ':', ';']).ends_with(mark);
    let (mut out, mut i) = (vec![], 0);
    while i < cues.len() {
        let end = cues[i].text.chars().next().and_then(|c| Some(match c { '[' => ']', '(' => ')', '♪' => '♪', '*' => '*', _ => return None }));
        if let Some(mark) = end {
            let alone = cues[i].text.chars().count() == 1;
            let last = (i..cues.len().min(i + ASIDE)).find(|n| ends(&cues[*n], mark) && !(*n == i && alone));
            if let Some(n) = last { i = n + 1; continue }
            // Without an end, only the mark itself goes.
            let text = cues[i].text.trim_start_matches(['[', '(', '♪', '*']).trim().to_string();
            if !text.is_empty() { out.push(Cue { from: cues[i].from, to: cues[i].to, text }); }
        } else if !cues[i].text.is_empty() {
            out.push(Cue { from: cues[i].from, to: cues[i].to, text: cues[i].text.clone() });
        }
        i += 1;
    }
    out
}

/// Every word and when it's said, for captions.
pub fn words(src: &Path, track: usize, model: &str, language: &str, ctx: &Ctx) -> Res<Vec<Word>> {
    let st = Staging::new(&std::env::temp_dir())?;
    let mut out: Vec<Word> = vec![];
    for c in hear(src, track, model, language, true, &st, ctx)? {
        match out.last_mut() {
            // A full stop on its own belongs to the word before it.
            // So does the 't of don't.
            Some(w) if !c.text.contains(char::is_alphanumeric) || c.text.starts_with(['\'', '’']) && c.text.chars().count() < 4 => { w.text += &c.text; w.to = c.to.max(w.to); }
            _ => out.push(Word { from: c.from, to: c.to.max(c.from + 0.05), text: c.text }),
        }
    }
    Ok(out)
}

pub fn write_down(src: &Path, target: &str, model: &str, st: &Staging, ctx: &Ctx) -> Res<PathBuf> {
    let cues = hear(src, 0, model, "auto", false, st, ctx)?;
    if cues.is_empty() { return Err("No speech was found in this file.".into()); }

    let out = st.path(format!("{}.{target}", stem(src)));
    let text = if target == "txt" {
        // A pause of a second and a half starts a new paragraph.
        let mut t = cues[0].text.clone();
        for w in cues.windows(2) {
            t += if w[1].from - w[0].to > 1.5 { "\r\n\r\n" } else { " " };
            t += &w[1].text;
        }
        t + "\r\n"
    } else {
        cues.iter().enumerate().map(|(i, c)| format!("{}\r\n{} --> {}\r\n{}\r\n\r\n", i + 1, stamp(c.from), stamp(c.to), c.text)).collect()
    };
    std::fs::write(&out, text).map_err(|e| e.to_string())?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    #[test]
    fn only_sounds_are_left_out() {
        let heard = |all: &[&str]| super::without_sounds(all.iter().map(|t| super::Cue { from: 0.0, to: 1.0, text: t.to_string() }).collect()).into_iter().map(|c| c.text).collect::<Vec<_>>().join(" ");
        assert_eq!(heard(&["[Music]", "Hello", "(audience", "laughs)", "there"]), "Hello there");
        assert_eq!(heard(&["(applause).", "Thank", "you"]), "Thank you");
        assert_eq!(heard(&["♪", "la", "la", "♪", "Right"]), "Right");
        // The one that never ends used to take everything after it along.
        assert_eq!(heard(&["(laughs", "and", "then", "we", "went", "home", "and", "had", "some", "tea"]), "laughs and then we went home and had some tea");
    }
    #[test]
    fn a_language_is_a_short_code() { assert_eq!(["de", "haw", "auto", "", "--help", "DE"].map(super::tongue), ["de", "haw", "auto", "auto", "auto", "auto"]); }
    #[test]
    fn cues_are_read_and_stamped() {
        let c = super::cue("[01:02:03.500 --> 01:02:05.000]   Hello [there].").unwrap();
        assert_eq!((c.from, c.to, c.text.as_str()), (3723.5, 3725.0, "Hello [there]."));
        assert_eq!(super::stamp(c.from), "01:02:03,500");
        assert!(super::cue("whisper_init: loading").is_none());
    }
}
