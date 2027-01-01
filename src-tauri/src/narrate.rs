//! Reads a script aloud, for a video's voiceover. The good voices are an add-on (Kokoro), and it runs on this PC. Windows has voices of its own, which
//! need nothing and sound like it.

use crate::addons;
use crate::ort::{Place, Session, Tensor, ODD};
use crate::phones::Words;
use crate::proc::{unique, Com, Ctx, Gate, Res};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use windows::core::HSTRING;
use windows::Media::SpeechSynthesis::SpeechSynthesizer;
use windows::Storage::Streams::DataReader;

pub const MODEL: &str = "voiceover";
/// The add-on's voices. The first letter is the accent, American or British. src/edit/voice.ts has their names.
pub const VOICES: &[&str] = &["af_heart", "af_bella", "af_nicole", "am_michael", "am_fenrir", "am_puck", "bf_emma", "bm_george", "bm_fable"];
const RATE: u32 = 24_000;
/// The most signs the model takes at once, and about how many it likes best.
const MOST: usize = 510;
const NICE: usize = 220;
/// What one voice says differently for each length of sentence, in numbers.
const STYLE: usize = 256;
/// Between paragraphs, in seconds.
const REST: f32 = 0.45;
const NOTHING: &str = "There's nothing to read aloud in this text.";
/// About half an hour of speech.
const LONGEST: usize = 30_000;
static ONE: Gate = Gate::new(1);

/// Where voiceovers are kept. An edit only remembers where its files are, so they're never tidied away.
static HOME: OnceLock<PathBuf> = OnceLock::new();
pub fn set_home(dir: PathBuf) { let _ = HOME.set(dir); }

/// One of Windows' own.
#[derive(Serialize, Debug)]
pub struct Own { id: String, name: String, language: String }
pub fn windows_voices() -> Vec<Own> {
    let _com = Com::start();
    let all = || -> windows::core::Result<Vec<Own>> {
        // The one that's set in Windows goes first.
        let usual = SpeechSynthesizer::DefaultVoice().and_then(|v| v.Id()).unwrap_or_default();
        let mut all: Vec<Own> = SpeechSynthesizer::AllVoices()?.into_iter().filter_map(|v| Some(Own { id: v.Id().ok()?.to_string(), name: v.DisplayName().ok()?.to_string().trim_start_matches("Microsoft ").into(), language: v.Language().ok()?.to_string() })).collect();
        all.sort_by_key(|v| v.id != usual.to_string());
        Ok(all)
    };
    all().unwrap_or_default()
}

// ---------------------------------------------------------------- the file

/// Sound as a WAV: one channel of 16 bits.
fn wav(sound: &[f32], rate: u32) -> Vec<u8> {
    let bytes = sound.len() as u32 * 2;
    let mut b = Vec::with_capacity(44 + bytes as usize);
    b.extend(b"RIFF");
    b.extend((36 + bytes).to_le_bytes());
    b.extend(b"WAVEfmt ");
    b.extend(16u32.to_le_bytes());
    for v in [1u16, 1] { b.extend(v.to_le_bytes()); }
    for v in [rate, rate * 2] { b.extend(v.to_le_bytes()); }
    for v in [2u16, 16] { b.extend(v.to_le_bytes()); }
    b.extend(b"data");
    b.extend(bytes.to_le_bytes());
    for v in sound { b.extend(((v.clamp(-1.0, 1.0) * 32767.0).round() as i16).to_le_bytes()); }
    b
}
/// Its first words, which is what it's called in the timeline.
fn title(text: &str) -> String {
    let all: String = text.chars().map(|c| if c.is_control() || "<>:\"/\\|?*".contains(c) { ' ' } else { c }).collect();
    let mut out = String::new();
    for w in all.split_whitespace() {
        if out.chars().count() + w.chars().count() > 32 { break }
        if !out.is_empty() { out.push(' '); }
        out += w;
    }
    // Windows doesn't take a dot at the end, and has names of its own.
    let out = out.trim_matches(|c: char| !c.is_alphanumeric()).to_string();
    let taken = ["con", "prn", "aux", "nul"].contains(&out.to_lowercase().as_str());
    if out.is_empty() || taken { "Voiceover".into() } else { out }
}
fn keep(dir: &Path, text: &str, file: &[u8]) -> Res<PathBuf> {
    let blocked = |e: std::io::Error| format!("The voiceover couldn't be saved: {e}");
    std::fs::create_dir_all(dir).map_err(blocked)?;
    let to = unique(&dir.join(format!("{}.wav", title(text))));
    let mut new = tempfile::Builder::new().prefix(".voice-").tempfile_in(dir).map_err(blocked)?;
    std::io::Write::write_all(&mut new, file).map_err(blocked)?;
    new.persist_noclobber(&to).map_err(|e| blocked(e.error))?;
    Ok(to)
}

// ---------------------------------------------------------------- the good voices

/// The number of each sign.
struct Signs(HashMap<char, i64>);
impl Signs {
    fn read(json: &[u8]) -> Res<Self> {
        #[derive(Deserialize)]
        struct File { model: Model }
        #[derive(Deserialize)]
        struct Model { vocab: HashMap<String, i64> }
        let all = serde_json::from_slice::<File>(json).map_err(|_| ODD)?.model.vocab;
        Ok(Signs(all.into_iter().filter_map(|(k, v)| { let mut c = k.chars(); Some((c.next()?, v)).filter(|_| c.next().is_none()) }).collect()))
    }
    /// What the model reads, between two zeros. Signs it doesn't know are left out.
    fn numbers(&self, said: &str) -> Vec<i64> { std::iter::once(0).chain(said.chars().filter_map(|c| self.0.get(&c).copied()).take(MOST)).chain([0]).collect() }
}
/// Sentences put together until they're about as long as the model likes, and ones that are too long cut at a comma or a space.
fn pieces(sentences: &[String]) -> Vec<String> {
    let long = |s: &str| s.chars().count();
    let mut out: Vec<String> = vec![];
    for s in sentences {
        let mut rest = &s[..];
        while long(rest) > MOST {
            let end = rest.char_indices().nth(MOST).map_or(rest.len(), |c| c.0);
            let half = rest.char_indices().nth(MOST / 2).map_or(0, |c| c.0);
            let at = rest[half..end].rfind([',', ';', ':', '—']).map(|i| half + i + rest[half + i..].chars().next().map_or(1, char::len_utf8)).or_else(|| rest[..end].rfind(' ')).filter(|i| *i > 0).unwrap_or(end);
            out.push(rest[..at].trim().into());
            rest = rest[at..].trim_start();
        }
        match out.last_mut() {
            Some(l) if long(l) + 1 + long(rest) <= NICE => { l.push(' '); *l += rest; }
            _ => out.push(rest.into()),
        }
    }
    out.retain(|p| !p.is_empty());
    out
}
/// How a voice says something this long.
fn style(voice: &[u8], signs: usize) -> Res<Vec<f32>> {
    let rows = voice.len() / (STYLE * 4);
    if rows == 0 || voice.len() % (STYLE * 4) != 0 { return Err(ODD.into()) }
    let at = signs.saturating_sub(1).min(rows - 1) * STYLE * 4;
    Ok(voice[at..at + STYLE * 4].chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect())
}

fn learned(text: &str, voice: &str, speed: f32, ctx: &Ctx) -> Res<Vec<u8>> {
    addons::need(MODEL, ctx)?;
    let _mine = ONE.enter(ctx)?;
    ctx.progress(None, "Reading aloud");
    let load = |name: &str| std::fs::read(addons::beside(MODEL, name)).map_err(|_| ODD);
    let british = voice.starts_with('b');
    let at = if british { "gb" } else { "us" };
    let words = Words::read(&load(&format!("{at}_gold.json"))?, &load(&format!("{at}_silver.json"))?, british)?;
    let paragraphs: Vec<Vec<String>> = words.script(text).iter().map(|p| pieces(p)).collect();
    drop(words);
    let n = paragraphs.iter().flatten().count();
    if n == 0 { return Err(NOTHING.into()) }
    let (signs, looks) = (Signs::read(&load("tokenizer.json")?)?, load(&format!("{voice}.bin"))?);
    ctx.check()?;
    // DirectML turns down one of the model's steps, so a graphics card can't do it.
    let mut mind = Session::open(&addons::file(MODEL), Place::Cores)?;
    let (mut sound, mut done) = (vec![], 0);
    for p in &paragraphs {
        if !sound.is_empty() { sound.extend(std::iter::repeat_n(0.0, (REST * RATE as f32 / speed) as usize)); }
        for part in p {
            ctx.check()?;
            ctx.progress(done as f32 / n as f32, "Reading aloud");
            let ids = signs.numbers(part);
            let (long, style) = (ids.len() as i64, Tensor::Float(style(&looks, ids.len() - 2)?, vec![1, STYLE as i64]));
            let said = mind.run(&[("input_ids", &Tensor::Int(ids, vec![1, long])), ("style", &style), ("speed", &Tensor::Float(vec![speed], vec![1]))], &["waveform"])?.remove(0).floats()?;
            if said.is_empty() || said.iter().any(|v| !v.is_finite()) { return Err(ODD.into()) }
            sound.extend(said);
            done += 1;
        }
    }
    Ok(wav(&sound, RATE))
}

// ---------------------------------------------------------------- Windows' voices

fn windows_reads(text: &str, voice: &str, speed: f32) -> Res<Vec<u8>> {
    let _com = Com::start();
    let read = || -> windows::core::Result<Vec<u8>> {
        let s = SpeechSynthesizer::new()?;
        if let Some(v) = SpeechSynthesizer::AllVoices()?.into_iter().find(|v| v.Id().is_ok_and(|i| i == voice)) { s.SetVoice(&v)?; }
        s.Options()?.SetSpeakingRate(speed as f64)?;
        let stream = s.SynthesizeTextToStreamAsync(&HSTRING::from(text))?.join()?;
        let long = stream.Size()? as u32;
        let r = DataReader::CreateDataReader(&stream.GetInputStreamAt(0)?)?;
        r.LoadAsync(long)?.join()?;
        let mut b = vec![0; long as usize];
        r.ReadBytes(&mut b)?;
        Ok(b)
    };
    let b = read().map_err(|e| format!("Windows couldn't read this aloud: {}", e.message()))?;
    if b.len() <= 44 || !b.starts_with(b"RIFF") { return Err(NOTHING.into()) }
    Ok(b)
}

/// Reads a script aloud, into a file of its own. `voice` is one of the add-on's, or the name Windows has for one of its own.
pub fn make(text: &str, voice: &str, speed: f32, ctx: &Ctx) -> Res<PathBuf> {
    let text = text.trim();
    if !text.chars().any(char::is_alphanumeric) { return Err(NOTHING.into()) }
    if text.chars().count() > LONGEST { return Err("This script is too long. Split it into shorter parts.".into()) }
    let speed = if speed.is_finite() { speed.clamp(0.5, 2.0) } else { 1.0 };
    let file = if VOICES.contains(&voice) { learned(text, voice, speed, ctx)? } else { ctx.progress(None, "Reading aloud"); windows_reads(text, voice, speed)? };
    ctx.check()?;
    keep(HOME.get_or_init(|| std::env::temp_dir().join("decant-voiceovers")), text, &file)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wav_says_what_is_in_it() {
        let b = wav(&[0.0, 1.0, -1.0, 2.0, 0.5], RATE);
        assert_eq!(b.len(), 44 + 10);
        let (two, four) = (|at: usize| u16::from_le_bytes([b[at], b[at + 1]]), |at: usize| u32::from_le_bytes(b[at..at + 4].try_into().unwrap()));
        assert_eq!((&b[..4], &b[8..16], &b[36..40]), (&b"RIFF"[..], &b"WAVEfmt "[..], &b"data"[..]));
        // Everything after the first eight bytes, and everything after the last of the header.
        assert_eq!((four(4), four(40), four(16)), (46, 10, 16));
        assert_eq!((two(20), two(22), four(24), four(28), two(32), two(34)), (1, 1, 24_000, 48_000, 2, 16));
        // Too loud is as loud as it gets, and doesn't go round to the other side.
        assert_eq!(b[44..].chunks(2).map(|c| i16::from_le_bytes([c[0], c[1]])).collect::<Vec<_>>(), [0, 32767, -32767, 32767, 16384]);
        assert_eq!(wav(&[], RATE).len(), 44);
    }
    #[test]
    fn signs_become_the_numbers_the_model_knows() {
        let s = Signs::read(r#"{"model":{"vocab":{"$":0,"h":50,"ə":83,"l":54,"ˈ":156,"O":31,",":3," ":16,"ab":9}}}"#.as_bytes()).unwrap();
        assert_eq!(s.numbers("həlˈO, ?h"), [0, 50, 83, 54, 156, 31, 3, 16, 50, 0]);
        assert_eq!(s.numbers(""), [0, 0]);
        assert_eq!(s.numbers(&"h".repeat(2000)).len(), MOST + 2);
        assert!(Signs::read(b"no").is_err());
    }
    #[test]
    fn long_scripts_are_read_in_pieces() {
        let s = |n: usize| format!("{}.", "ab ".repeat(n).trim());
        // Short ones together, and none longer than it can be.
        assert_eq!(pieces(&[s(10), s(10), s(70), s(2)]).iter().map(|p| p.chars().count()).collect::<Vec<_>>(), [61, 217]);
        let all = pieces(&[format!("{}, {}", s(100).trim_end_matches('.'), s(300))]);
        assert!(all.len() >= 3 && all.iter().all(|p| p.chars().count() <= MOST));
        assert!(all[0].ends_with(','), "a comma is a good place to breathe");
        assert_eq!(all.join(" ").matches("ab").count(), 400);
        assert!(pieces(&["x".repeat(1200)]).iter().all(|p| p.chars().count() <= MOST));
    }
    #[test]
    fn a_voice_has_a_way_of_saying_every_length() {
        let voice: Vec<u8> = (0..3).flat_map(|r| [r as f32; STYLE]).flat_map(f32::to_le_bytes).collect();
        assert_eq!([0, 1, 2, 3, 400].map(|n| style(&voice, n).unwrap()[0]), [0.0, 0.0, 1.0, 2.0, 2.0]);
        assert!(style(&voice[1..], 1).is_err() && style(&[], 1).is_err());
        // Every voice that can be chosen comes with the add-on.
        let a = addons::ADDONS.iter().find(|a| a.id == MODEL).unwrap();
        for v in VOICES { assert!(a.artifacts.iter().any(|f| f.file == format!("{v}.bin") && f.size == 510 * STYLE as u64 * 4), "{v}"); }
        for f in ["us_gold.json", "us_silver.json", "gb_gold.json", "gb_silver.json", "tokenizer.json"] { assert!(a.artifacts.iter().any(|x| x.file == f)); }
    }
    #[test]
    fn a_voiceover_is_called_what_it_says() {
        for (text, name) in [("Hello, and welcome to my channel! Today", "Hello, and welcome to my channel"), ("  What is 1/2?\nNo idea. ", "What is 1 2 No idea"), ("...", "Voiceover"), ("Nul", "Voiceover"), ("Antidisestablishmentarianismisverylong", "Voiceover")] { assert_eq!(title(text), name); }
        let d = tempfile::tempdir().unwrap();
        let (a, b) = (keep(&d.path().join("new"), "Hi.", b"1").unwrap(), keep(&d.path().join("new"), "Hi.", b"2").unwrap());
        assert!(a != b && std::fs::read(a).unwrap() == b"1" && std::fs::read(b).unwrap() == b"2");
        for (text, why) in [("  ", NOTHING), ("?!", NOTHING)] { assert_eq!(make(text, "af_heart", 1.0, &Ctx::silent()).unwrap_err(), why); }
        assert!(make(&"a".repeat(LONGEST + 1), "af_heart", 1.0, &Ctx::silent()).unwrap_err().contains("too long"));
    }
    #[test]
    #[ignore = "needs a voice in Windows"]
    fn windows_reads_aloud() {
        let all = windows_voices();
        println!("{all:?}");
        let (slow, fast) = (windows_reads("Hello. This is Windows speaking.", &all[0].id, 0.8).unwrap(), windows_reads("Hello. This is Windows speaking.", &all[0].id, 1.6).unwrap());
        println!("{} and {} bytes, {} Hz", slow.len(), fast.len(), u32::from_le_bytes(slow[24..28].try_into().unwrap()));
        assert!(slow.len() > fast.len());
        if let Some(out) = std::env::var_os("DECANT_OUT") { std::fs::write(PathBuf::from(out).join("windows.wav"), slow).unwrap(); }
    }
    /// DECANT_ORT has the runtime, DECANT_VOICE the add-on's files, and what's said goes in DECANT_OUT. DECANT_SAY is what to say, and DECANT_WHO picks some voices.
    #[test]
    #[ignore = "needs the model"]
    fn the_narrator_reads_aloud() {
        let dir = |n: &str| PathBuf::from(std::env::var_os(n).unwrap());
        addons::stand_in("onnx-directml", dir("DECANT_ORT"));
        addons::stand_in(MODEL, dir("DECANT_VOICE"));
        let text = std::env::var("DECANT_SAY").unwrap();
        for v in std::env::var("DECANT_WHO").unwrap().split(' ') {
            let start = std::time::Instant::now();
            let b = learned(&text, v, 1.0, &Ctx::silent()).unwrap();
            println!("{v}: {:.1} s of speech in {:.1} s", (b.len() - 44) as f32 / 48_000.0, start.elapsed().as_secs_f64());
            std::fs::write(dir("DECANT_OUT").join(format!("{v}.wav")), b).unwrap();
        }
        assert!(crate::ort::let_go().is_ok());
    }
}
