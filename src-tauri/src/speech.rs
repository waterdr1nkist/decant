//! Turning speech into subtitles, on this PC, with whisper.cpp.

use crate::proc::{beside_tools, quiet, run, run_hearing, stem, Ctx, Res, Staging, CANCELLED};
use crate::edit::Word;
use crate::{addons, media};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// What each model is called on the page, and as an add-on.
const MODELS: [(&str, &str); 2] = [("fast", "whisper-fast"), ("accurate", "whisper-accurate")];
fn addon(model: &str) -> &'static str { MODELS.iter().find(|m| m.0 == model).unwrap_or(&MODELS[0]).1 }

#[derive(Serialize)]
pub struct ModelInfo { id: &'static str, mb: u64, ready: bool }

pub fn models() -> Vec<ModelInfo> {
    MODELS.iter().map(|(id, addon)| ModelInfo { id, mb: (addons::size(addon) + 500_000) / 1_000_000, ready: addons::ready(addon) }).collect()
}

pub fn forget(id: &str) -> Res {
    let (_, addon) = MODELS.iter().find(|m| m.0 == id).ok_or("Unknown speech model.")?;
    addons::remove(addon, false).map(drop)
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

/// The same tool, with a part that uses the graphics card. It's an add-on.
const FASTER: &str = "whisper-vulkan";
/// It didn't work on this PC, so it isn't tried again until Decant is started again.
static STUCK: AtomicBool = AtomicBool::new(false);
/// The tools to try, in order. The one that only uses the processor always comes last, and is only fetched if it's needed.
fn tools(faster: Option<PathBuf>, stuck: bool, card: impl FnOnce() -> bool) -> Vec<Option<PathBuf>> { faster.filter(|_| !stuck && card()).map(Some).into_iter().chain([None]).collect() }

/// Reads the line that names the language, like "whisper_full_with_state: auto-detected language: de (p = 0.98)".
fn named(line: &str) -> Option<String> { let code = line.split_once("auto-detected language:")?.1.split_whitespace().next()?; (tongue(code) != "auto").then(|| code.into()) }
/// The language that's spoken, by its first half a minute. Nothing if that can't be told.
fn detect(wav: &Path, model: &str, ctx: &Ctx) -> Res<Option<String>> {
    // Either of them can tell, and the small one is quicker.
    let brain = addons::need(addon(if addons::ready(addon("fast")) { "fast" } else { model }), ctx)?;
    let said = Arc::new(Mutex::new(None));
    let mut cmd = quiet(crate::extras::WHISPER.get(ctx)?);
    cmd.arg("--model").arg(&brain).arg("--file").arg(wav).arg("--detect-language");
    let found = said.clone();
    match run_hearing(&mut cmd, ctx, move |l| { let n = named(l); if n.is_some() { *found.lock().unwrap() = n; } true }) {
        Err(e) if e == CANCELLED => return Err(e),
        // It's only asked to save work, and can be done without.
        _ => {}
    }
    let code = said.lock().unwrap().take();
    Ok(code)
}

/// What's said, in lines, or word by word. Empty if nobody speaks. `english` has it written down in English, whatever is spoken.
#[allow(clippy::too_many_arguments)]
fn hear(src: &Path, track: usize, model: &str, language: &str, words: bool, english: bool, st: &Staging, ctx: &Ctx) -> Res<Vec<Cue>> {
    let info = media::probe(src)?;
    if info.audio.is_empty() { return Err("This file has no audio track.".into()); }
    let mut brain = if english { PathBuf::new() } else { addons::need(addon(model), ctx)? };
    let wav = st.path("speech.wav");
    media::voice(src, track, &wav, info.duration, ctx)?;
    // Nothing has to be translated if it's English already. The accurate model was never taught to translate, so the fast one does it.
    let foreign = english && (if tongue(language) == "auto" { detect(&wav, model, ctx)? } else { Some(language.into()) }).as_deref() != Some("en");
    if english { brain = addons::need(addon(if foreign { "fast" } else { model }), ctx)?; }

    ctx.progress(0.05, "Transcribing");
    let threads = std::thread::available_parallelism().map_or(4, |n| (n.get() / 2).clamp(2, 8));
    let mut cues: Vec<Cue> = vec![];
    for faster in tools(addons::ready(FASTER).then(|| addons::file(FASTER)), STUCK.load(Ordering::Relaxed), || media::card(false).is_some()) {
        let mut cmd = match &faster { Some(t) => beside_tools(t), None => quiet(crate::extras::WHISPER.get(ctx)?) };
        cmd.arg("--model").arg(&brain).arg("--file").arg(&wav).args(["--language", tongue(language), "--no-prints", "--threads", &threads.to_string()]);
        if words { cmd.args(["--max-len", "1", "--split-on-word"]); }
        if foreign { cmd.arg("--translate"); }
        cues.clear();
        match run(&mut cmd, ctx, |l| if let Some(c) = cue(l) {
            ctx.progress(0.05 + 0.95 * (c.to / info.duration.max(0.1)) as f32, "Transcribing");
            cues.push(c);
        }) {
            Ok(()) => break,
            Err(e) if e == CANCELLED => return Err(e),
            // An old driver, or a card that's full. The processor takes longer, and always works.
            Err(_) if faster.is_some() => { STUCK.store(true, Ordering::Relaxed); ctx.progress(0.05, "Transcribing"); }
            Err(e) => return Err(format!("Couldn't transcribe this file.\n{e}")),
        }
    }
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

/// Every word and when it's said, for captions. In English if that's wanted, whatever is spoken.
pub fn words(src: &Path, track: usize, model: &str, language: &str, english: bool, ctx: &Ctx) -> Res<Vec<Word>> {
    let st = Staging::new(&std::env::temp_dir())?;
    let mut out: Vec<Word> = vec![];
    for c in hear(src, track, model, language, true, english, &st, ctx)? {
        match out.last_mut() {
            // A full stop on its own belongs to the word before it.
            // So does the 't of don't.
            Some(w) if !c.text.contains(char::is_alphanumeric) || c.text.starts_with(['\'', '’']) && c.text.chars().count() < 4 => { w.text += &c.text; w.to = c.to.max(w.to); }
            _ => out.push(Word { from: c.from, to: c.to.max(c.from + 0.05), text: c.text }),
        }
    }
    Ok(out)
}

/// Saved with the language in its name if it's to be English: film.en.srt.
pub fn write_down(src: &Path, target: &str, model: &str, english: bool, st: &Staging, ctx: &Ctx) -> Res<PathBuf> {
    let cues = hear(src, 0, model, "auto", false, english, st, ctx)?;
    if cues.is_empty() { return Err("No speech was found in this file.".into()); }

    let out = st.path(format!("{}{}.{target}", stem(src), if english { ".en" } else { "" }));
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
    use super::*;
    #[test]
    fn the_graphics_card_goes_first_and_the_processor_is_always_there() {
        let faster = || Some(PathBuf::from("faster.exe"));
        assert_eq!(tools(faster(), false, || true), [faster(), None]);
        assert_eq!(tools(faster(), false, || false), [None], "no card");
        assert_eq!(tools(faster(), true, || panic!("already known")), [None], "it failed before");
        // Finding out about the card takes a moment, so nobody asks without the add-on.
        assert_eq!(tools(None, false, || panic!("nothing to use it with")), [None]);
    }
    /// DECANT_SPEECH has the fast model in it, DECANT_FASTER the add-on, and DECANT_TALK is somebody speaking. A broken add-on gives the same words.
    #[test]
    #[ignore = "needs the add-on"]
    fn the_add_on_is_used_and_isnt_needed() {
        let var = |v: &str| PathBuf::from(std::env::var_os(v).unwrap());
        addons::stand_in("whisper-fast", var("DECANT_SPEECH"));
        let hear = || { let t = std::time::Instant::now(); let w = words(&var("DECANT_TALK"), 0, "fast", "en", false, &Ctx::silent()).unwrap(); println!("{} words in {:.1} s, stuck: {}", w.len(), t.elapsed().as_secs_f64(), STUCK.load(Ordering::Relaxed)); w.iter().map(|w| w.text.to_lowercase()).collect::<Vec<_>>().join(" ") };
        let slow = hear();
        assert!(slow.contains("country"));
        let broken = tempfile::tempdir().unwrap();
        std::fs::write(broken.path().join("whisper-cli.exe"), b"MZ").unwrap();
        // The newest stand-in is the one that counts.
        addons::stand_in(FASTER, broken.path().into());
        assert_eq!(hear(), slow);
        assert!(STUCK.swap(false, Ordering::Relaxed));
        addons::stand_in(FASTER, var("DECANT_FASTER"));
        assert!(hear().contains("country") && !STUCK.load(Ordering::Relaxed));
    }
    /// Settings that were saved before these were add-ons still pick the right one.
    #[test]
    fn models_keep_their_old_names() {
        assert_eq!(["fast", "accurate", "", "huge"].map(super::addon), ["whisper-fast", "whisper-accurate", "whisper-fast", "whisper-fast"]);
        assert_eq!(super::models().iter().map(|m| (m.id, m.mb)).collect::<Vec<_>>(), [("fast", 60), ("accurate", 574)]);
    }
    #[test]
    fn the_language_is_read_from_what_the_tool_says() {
        assert_eq!(named("whisper_full_with_state: auto-detected language: de (p = 0.980000)").as_deref(), Some("de"));
        assert_eq!(named("auto-detected language: haw (p = 0.3)").as_deref(), Some("haw"));
        for odd in ["whisper_print_timings:    total time =   831.53 ms", "auto-detected language:", "auto-detected language: --translate", ""] { assert_eq!(named(odd), None); }
    }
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
