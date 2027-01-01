//! Puts an edit together: pictures back to back, sounds on rows of their own, captions on top.
//! The page works out where everything goes (src/edit/edit.svelte.ts). Here it's only carried out.

use crate::frames::{self, Take, What};
use crate::grade;
use crate::media::{self, Args, Info};
use crate::pdf::Area;
use crate::proc::{stem, Ctx, Res, Staging, CANCELLED};
use crate::video::{self, Clip};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

/// A stretch of one audio track, and where it's heard.
#[derive(Deserialize, Clone, Debug)]
pub struct Piece {
    pub src: PathBuf,
    /// Which of the file's audio tracks.
    #[serde(default)]
    pub track: usize,
    pub start: f64,
    pub end: f64,
    /// Seconds into the result.
    pub at: f64,
    /// In decibels.
    pub gain: f64,
    /// How fast it's heard. The voice stays as high as it was.
    #[serde(default = "once")]
    pub speed: f64,
}
fn once() -> f64 { 1.0 }
/// Anything from ten times slower to eight times faster. What makes no sense is as it was.
fn pace(v: f64) -> f64 { if v.is_finite() && v > 0.0 { v.clamp(0.1, 8.0) } else { 1.0 } }
/// Pieces that never overlap each other.
#[derive(Deserialize, Clone, Debug)]
pub struct Row {
    /// Gets quieter while there's something on the other rows.
    #[serde(default)]
    pub duck: bool,
    pub pieces: Vec<Piece>,
}
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Word { pub from: f64, pub to: f64, pub text: String }
#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Edit {
    /// The file it started from, and so the folder it's saved beside. A piece may be a working copy of Decant's own instead,
    /// such as a song without its vocals.
    #[serde(default)]
    pub from: Option<PathBuf>,
    pub clips: Vec<Part>,
    pub rows: Vec<Row>,
    pub length: f64,
    pub fade_in: f64,
    pub fade_out: f64,
    /// Evens out quiet and loud parts, to the loudness streaming services use.
    pub even: bool,
    /// Each is one line on the screen.
    pub captions: Vec<Vec<Word>>,
    pub target: String,
    /// What the new file is called, without its ending.
    pub name: String,
    pub gpu: bool,
    /// Nothing but the start and the end changed, so the picture and sound can be copied as they are.
    pub fast: bool,
    /// What the captions look like.
    #[serde(default)]
    pub style: Style,
    /// A look for the colours: one of Decant's own by its name, or a .cube file. See grade.rs.
    #[serde(default)]
    pub lut: Option<String>,
    /// Twice as many pictures a second.
    #[serde(default)]
    pub double: Option<How>,
    /// A larger picture.
    #[serde(default)]
    pub enlarge: Option<Enlarge>,
}
/// Drawn by an add-on, or the way ffmpeg does it: pictures shown twice, or stretched.
#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum How { Ai, Basic }
#[derive(Deserialize, Clone, Copy, Debug)]
pub struct Enlarge { pub times: u32, pub how: How }
#[derive(Deserialize, Clone, Debug)]
pub struct Part {
    pub src: PathBuf, pub start: f64, pub end: f64, pub crop: Option<Area>,
    #[serde(default = "once")]
    pub speed: f64,
    /// Slowed down with the frames in between drawn by the add-on, instead of showing each for longer.
    #[serde(default)]
    pub smooth: bool,
}
impl Part { fn span(&self) -> f64 { (self.end - self.start) / pace(self.speed) } }

/// What captions look like, where they are and how large.
#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct Style {
    pub look: Look,
    pub place: Place,
    /// Times the usual size.
    pub size: f64,
    /// For the word that's being said, or the ones that were. "#rrggbb", or nothing for the look's own.
    pub colour: Option<String>,
}
impl Default for Style { fn default() -> Self { Style { look: Look::Plain, place: Place::Bottom, size: 1.0, colour: None } } }
#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Look { Plain, Minimal, Pop, Cinema, Box }
#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Place { Bottom, Middle, Top }

// ---------------------------------------------------------------- files made along the way

/// Sound taken out of a file for the editor: one track of several, or a song without its vocals. They're copies, kept a few days.
static KEEP: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
pub fn home() -> PathBuf { KEEP.get().cloned().unwrap_or_else(|| std::env::temp_dir().join("decant-edits")) }
/// The most they may take up together. The ones used longest ago go first.
const ROOM: u64 = 1 << 30;
/// Files an open edit plays, or an export is reading. They stay, whatever happens. One used twice is in here twice.
static HELD: Mutex<Vec<PathBuf>> = Mutex::new(vec![]);
fn held() -> MutexGuard<'static, Vec<PathBuf>> { HELD.lock().unwrap_or_else(|p| p.into_inner()) }
pub fn let_go(paths: &[PathBuf]) { let mut h = held(); for p in paths { if let Some(i) = h.iter().position(|x| x == p) { h.swap_remove(i); } } }
struct Hold(Vec<PathBuf>);
impl Hold { fn new(paths: Vec<PathBuf>) -> Self { held().extend(paths.iter().cloned()); Hold(paths) } }
impl Drop for Hold { fn drop(&mut self) { let_go(&self.0); } }

/// How much is kept now.
pub fn kept_size() -> u64 { std::fs::read_dir(home()).into_iter().flatten().flatten().filter_map(|e| e.metadata().ok()).map(|m| m.len()).sum() }
pub fn clear_kept() { tidy(&home(), 0, &held()); }
/// Takes the ones used longest ago away until no more than `room` is left.
fn tidy(dir: &Path, room: u64, stay: &[PathBuf]) {
    let mut all: Vec<_> = std::fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|e| { let m = e.metadata().ok()?; m.is_file().then(|| (m.modified().ok(), m.len(), e.path())) }).collect();
    all.sort();
    let mut total: u64 = all.iter().map(|f| f.1).sum();
    for (_, size, path) in all {
        if total <= room { break }
        // A .part is still being made.
        if stay.contains(&path) || path.extension().is_some_and(|e| e == "part") { continue }
        if std::fs::remove_file(&path).is_ok() { total -= size; }
    }
}
/// A file that's ready to use. Using it makes it the newest again.
fn ready(out: PathBuf) -> PathBuf {
    if let Ok(f) = std::fs::File::options().append(true).open(&out) { let _ = f.set_modified(std::time::SystemTime::now()); }
    let mut h = held();
    h.push(out.clone());
    tidy(&home(), ROOM, &h);
    out
}
pub fn set_home(dir: PathBuf) {
    const LONG: std::time::Duration = std::time::Duration::from_secs(3 * 24 * 3600);
    let old = |e: &std::fs::DirEntry| e.metadata().and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|a| a > LONG));
    for e in std::fs::read_dir(&dir).into_iter().flatten().flatten().filter(old) { let _ = std::fs::remove_file(e.path()); }
    let _ = KEEP.set(crate::proc::plain(&dir));
}
/// A name that's the same for as long as the file is.
fn kept(src: &Path, what: &str, ext: &str) -> Res<PathBuf> {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let dir = home();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let about = std::fs::metadata(src).map_err(|_| "This file was moved or deleted.")?;
    let mut h = DefaultHasher::new();
    (src, about.len(), about.modified().ok(), what).hash(&mut h);
    Ok(dir.join(format!("{:016x}.{ext}", h.finish())))
}
/// One audio track as a file of its own, for the window to play.
pub fn track(src: &Path, track: usize, ctx: &Ctx) -> Res<PathBuf> {
    let out = kept(src, &format!("track {track}"), "m4a")?;
    if out.exists() { return Ok(ready(out)) }
    let info = media::probe(src)?;
    let part = out.with_extension("part");
    let run = |codec: &str| media::ffmpeg(Args::default().input(src).s(&format!("-map 0:a:{track} -vn {codec} -f mp4")).one(&part), info.duration, ctx, "Reading audio", 0.0, 1.0);
    if info.audio != "aac" || run("-c copy").is_err() { run("-c:a aac -b:a 192k -ac 2")?; }
    std::fs::rename(&part, &out).map_err(|e| e.to_string())?;
    Ok(ready(out))
}
/// A track without its vocals, or only those. `learned` uses the model, which finds both at once.
pub fn vocals(src: &Path, track: usize, voice: bool, learned: bool, ctx: &Ctx) -> Res<PathBuf> {
    if learned {
        let (music, voices) = (kept(src, &format!("stems {track} music"), "flac")?, kept(src, &format!("stems {track} voice"), "flac")?);
        if !music.exists() || !voices.exists() { crate::stems::split(src, track, &music, &voices, ctx)?; }
        return Ok(ready(if voice { voices } else { music }));
    }
    let out = kept(src, &format!("vocals {track} {voice}"), "flac")?;
    if !out.exists() { crate::vocals::split(src, track, voice, &out, ctx)?; }
    Ok(ready(out))
}

/// A track with a cleaner voice. `learned` uses the add-on. A track without its vocals, or only those, can be cleaned too: that's a copy of its own.
pub fn cleaned(src: &Path, track: usize, strength: u8, learned: bool, ctx: &Ctx) -> Res<PathBuf> {
    let _hold = Hold::new(vec![src.to_path_buf()]);
    let out = kept(src, &format!("clean {track} {} {learned}", strength.min(100)), "flac")?;
    if !out.exists() { crate::denoise::clean(src, track, strength, learned, &out, ctx)?; }
    Ok(ready(out))
}

const CLEAN: &str = "aresample=48000:async=1:first_pts=0,aformat=sample_fmts=fltp:channel_layouts=stereo";
/// Left to itself, ffmpeg makes one channel 3 dB quieter when it becomes two.
const MONO: &str = "aresample=48000:async=1:first_pts=0,aformat=sample_fmts=fltp,pan=stereo|c0=c0|c1=c0";

/// Adds every row's files to the inputs, and returns the part of the graph that ends in [a].
fn sound(e: &Edit, mut args: Args, mut input: usize) -> Res<(Args, String, bool)> {
    let mut graph = String::new();
    let (mut lead, mut under) = (vec![], vec![]);
    let mut known: HashMap<&Path, Info> = HashMap::new();
    for (r, row) in e.rows.iter().enumerate() {
        let (mut pads, mut parts, mut now) = (String::new(), 0, 0.0);
        let mut pieces: Vec<&Piece> = row.pieces.iter().filter(|p| (p.end - p.start) / pace(p.speed) > 0.005 && p.at < e.length).collect();
        pieces.sort_by(|a, b| a.at.total_cmp(&b.at));
        for (n, p) in pieces.iter().enumerate() {
            if !known.contains_key(p.src.as_path()) { known.insert(&p.src, media::probe(&p.src)?); }
            let Some(mono) = known[p.src.as_path()].mono.get(p.track) else { return Err(format!("{} has no audio track.", stem(&p.src))) };
            let gap = p.at - now;
            if gap > 0.0005 {
                let _ = write!(graph, "anullsrc=r=48000:cl=stereo,atrim=duration={gap:.4},aformat=sample_fmts=fltp[g{r}x{n}];");
                let _ = write!(pads, "[g{r}x{n}]");
                parts += 1;
            }
            let speed = pace(p.speed);
            let long = ((p.end - p.start) / speed).min(e.length - p.at);
            args = args.s(&format!("-ss {:.4} -t {:.4}", p.start, long * speed)).input(&p.src);
            // A few thousandths of a second of fade, or every cut would click.
            let soft = (long / 4.0).min(0.004);
            let _ = write!(graph, "[{input}:a:{}]{}{},volume={:.2}dB,apad,atrim=duration={long:.4},asetpts=PTS-STARTPTS,afade=t=in:d={soft:.4},afade=t=out:st={:.4}:d={soft:.4}[p{r}x{n}];",
                p.track, if *mono { MONO } else { CLEAN }, tempo(speed), p.gain.clamp(-60.0, 24.0), long - soft);
            let _ = write!(pads, "[p{r}x{n}]");
            input += 1;
            parts += 1;
            now = p.at.max(now) + long;
        }
        if parts == 0 { continue }
        let _ = write!(graph, "{pads}concat=n={parts}:v=0:a=1,apad,atrim=duration={:.4}[r{r}];", e.length);
        if row.duck { &mut under } else { &mut lead }.push(format!("[r{r}]"));
    }
    if lead.is_empty() && under.is_empty() { return Ok((args, graph, false)) }
    let join = |pads: &[String], out: &str| if pads.len() == 1 { format!("{}anull[{out}];", pads[0]) } else { format!("{}amix=inputs={}:normalize=0:duration=longest[{out}];", pads.concat(), pads.len()) };
    match (lead.is_empty(), under.is_empty()) {
        (false, false) => {
            graph += &join(&lead, "l0");
            graph += &join(&under, "u0");
            graph += "[l0]asplit[l1][key];[u0][key]sidechaincompress=threshold=0.02:ratio=9:attack=25:release=450:makeup=1[u1];[l1][u1]amix=inputs=2:normalize=0:duration=longest[m];";
        }
        (false, true) => graph += &join(&lead, "m"),
        _ => graph += &join(&under, "m"),
    }
    let mut finish: Vec<String> = vec![];
    if e.even { finish.push("acompressor=threshold=-22dB:ratio=3:attack=15:release=350:knee=6,loudnorm=I=-16:TP=-1.5:LRA=11,aresample=48000".into()); }
    let (rise, fall) = (e.fade_in.clamp(0.0, e.length), e.fade_out.clamp(0.0, e.length));
    if rise > 0.0 { finish.push(format!("afade=t=in:d={rise:.3}")); }
    if fall > 0.0 { finish.push(format!("afade=t=out:st={:.3}:d={fall:.3}", e.length - fall)); }
    // Rows added up, or turned up, must never crackle.
    if !e.even { finish.push("alimiter=limit=0.97:level=false".into()); }
    let _ = write!(graph, "[m]{}[a]", finish.join(","));
    Ok((args, graph, true))
}

/// Makes sound slower or faster without changing how high it is. One step of it can only go down to half.
fn tempo(speed: f64) -> String {
    let (mut s, mut out) = (speed, String::new());
    while s < 0.5 { out += ",atempo=0.5"; s /= 0.5; }
    if (s - 1.0).abs() > 1e-6 { let _ = write!(out, ",atempo={s:.6}"); }
    out
}

/// "#rrggbb" the way libass writes it, back to front. Nothing if it isn't one.
fn ink(c: &str) -> Option<String> {
    let c = c.strip_prefix('#').filter(|c| c.len() == 6 && c.bytes().all(|b| b.is_ascii_hexdigit()))?;
    Some(format!("&H{}{}{}&", &c[4..], &c[2..4], &c[..2]).to_uppercase())
}
const WHITE: &str = "&HFFFFFF&";

/// Captions as a small script for libass. Every look moves in its own way: see LOOKS in src/edit/style.ts, which shows the same while somebody edits.
fn script(lines: &[Vec<Word>], w: u32, h: u32, style: &Style) -> String {
    let stamp = |t: f64| { let c = (t.max(0.0) * 100.0).round() as u64; format!("{}:{:02}:{:02}.{:02}", c / 360_000, c / 6000 % 60, c / 100 % 60, c % 100) };
    let look = style.look;
    // How much larger or smaller than usual, the letters, whether they're bold, the edge around them, its colour, what's behind, and the space between.
    let (times, font, bold, border, outline, shadow, edge, behind, apart) = match look {
        Look::Plain => (1.0, "Segoe UI Semibold", 0, 1, 0.045, 0.03, "&H30000000", "&H70000000", 0.0),
        Look::Minimal => (0.82, "Segoe UI", 0, 1, 0.06, 0.03, "&H78000000", "&H60000000", 0.0),
        Look::Pop => (1.12, "Segoe UI Black", 0, 1, 0.11, 0.0, "&H00000000", "&H00000000", 0.0),
        Look::Cinema => (0.95, "Segoe UI Semibold", 0, 1, 0.07, 0.0, "&H00000000", "&H00000000", 0.02),
        // One box behind the whole line. Its shadow is how far the box goes beyond the letters.
        Look::Box => (0.92, "Segoe UI", -1, 4, 0.0, 0.26, "&H00000000", "&H1E000000", 0.0),
    };
    // Upright video has little width, so its letters are sized by that.
    let size = (h as f64 * 0.058).min(w as f64 * 0.07) * times * if style.size.is_finite() { style.size.clamp(0.5, 2.0) } else { 1.0 };
    let (align, high) = match style.place { Place::Bottom => (2, if h > w { 0.78 } else { 0.9 }), Place::Middle => (5, 0.5), Place::Top => (8, if h > w { 0.14 } else { 0.08 }) };
    let (x, y) = (w / 2, (h as f64 * high) as u32);
    let lit = style.colour.as_deref().and_then(ink).or_else(|| matches!(look, Look::Pop | Look::Box).then(|| "&H4DE1FF&".into()));
    let spacing = if apart == 0.0 { "0".to_string() } else { format!("{:.1}", size * apart) };
    let mut out = format!("[Script Info]\nScriptType: v4.00+\nPlayResX: {w}\nPlayResY: {h}\nWrapStyle: 0\nScaledBorderAndShadow: yes\n\n[V4+ Styles]\nFormat: Name,Fontname,Fontsize,PrimaryColour,SecondaryColour,OutlineColour,BackColour,Bold,Italic,Underline,StrikeOut,ScaleX,ScaleY,Spacing,Angle,BorderStyle,Outline,Shadow,Alignment,MarginL,MarginR,MarginV,Encoding\nStyle: D,{font},{size:.0},&H00FFFFFF,&H00FFFFFF,{edge},{behind},{bold},0,0,0,100,100,{spacing},0,{border},{:.1},{:.1},{align},{m},{m},0,1\n\n[Events]\nFormat: Layer,Start,End,Style,Name,MarginL,MarginR,MarginV,Effect,Text\n", size * outline, size * shadow, m = w / 12);
    let rise = |ms: u32| format!("\\move({x},{},{x},{y},0,{ms})", y + (size * 0.3) as u32);
    let comes = match look {
        Look::Plain => format!("\\blur1.2\\fad(110,90){}", rise(150)),
        Look::Minimal => format!("\\blur{:.1}\\fad(160,180)\\pos({x},{y})", size * 0.06),
        Look::Pop => format!("\\blur0.6\\fad(50,60){}", rise(110)),
        Look::Cinema => format!("\\blur0.5\\fad(260,260)\\pos({x},{y})\\t(\\fsp{:.1})", size * (apart + 0.03)),
        Look::Box => format!("\\fad(80,60){}", rise(120)),
    };
    for (i, line) in lines.iter().enumerate() {
        let (Some(first), Some(last)) = (line.first(), line.last()) else { continue };
        // Stays a moment after the last word, but never into the next line.
        let next = lines.get(i + 1).and_then(|l| l.first()).map_or(f64::MAX, |n| n.from);
        let (from, to) = (first.from, (last.to + 0.35).min(next));
        if to - from < 0.05 { continue }
        let _ = write!(out, "Dialogue: 0,{},{},D,,0,0,0,,{{{comes}}}", stamp(from), stamp(to));
        for word in line {
            let ms = |t: f64| ((t - from) * 1000.0).max(0.0) as u64;
            let (at, end) = (ms(word.from), ms(word.to).max(ms(word.from) + 120));
            let tint = lit.as_ref().map_or(String::new(), |c| format!("\\1c{c}"));
            // What the word does when it's said, and once it has been.
            let tags = match look {
                Look::Plain => format!("\\alpha&H88&\\t({at},{},\\alpha&H00&{tint})", at + 110),
                Look::Minimal => format!("\\alpha&HFF&\\t({at},{0},\\1a&H00&\\3a&H78&\\4a&H60&{tint})", at + 180),
                Look::Pop => format!("\\1c{WHITE}\\fscx100\\fscy100\\t({at},{},{tint}\\fscx110\\fscy110)\\t({end},{},\\1c{WHITE}\\fscx100\\fscy100)", at + 70, end + 90),
                Look::Cinema => if tint.is_empty() { tint } else { format!("\\t({at},{},{tint})", at + 200) },
                Look::Box => format!("\\1c{WHITE}\\t({at},{},{tint})\\t({end},{},\\1c{WHITE})", at + 60, end + 60),
            };
            // Braces and backslashes mean something in this language.
            let text: String = word.text.chars().filter(|c| !matches!(c, '{' | '}' | '\\' | '\n' | '\r')).collect();
            if tags.is_empty() { out += &text } else { let _ = write!(out, "{{{tags}}}{text}"); }
        }
        out.push('\n');
    }
    out
}
/// A path as ffmpeg's filters want it: two rounds of escaping.
pub fn quoted(p: &Path) -> String {
    let guard = |s: &str, special: &str| s.chars().flat_map(|c| special.contains(c).then_some('\\').into_iter().chain([c])).collect::<String>();
    guard(&guard(&p.to_string_lossy().replace('\\', "/"), ":'"), "\\'[],;")
}

/// The graph goes in through a file. Windows allows 32,767 letters in a command, and an edit with many cuts needs more.
fn graph_file(graph: &str, st: &Staging) -> Res<PathBuf> {
    let file = st.path("graph.txt");
    std::fs::write(&file, graph).map_err(|e| e.to_string())?;
    Ok(file)
}

pub fn make(e: &Edit, st: &Staging, ctx: &Ctx) -> Res<PathBuf> {
    let _hold = Hold::new(e.rows.iter().flat_map(|r| &r.pieces).map(|p| p.src.clone()).collect());
    if e.length < 0.05 { return Err("Nothing is left to export. Add a file, or undo the last cut.".into()); }
    if let (true, [one]) = (e.fast, &e.clips[..]) {
        let made = video::cut_fast(&Clip { src: one.src.clone(), start: one.start, end: one.end, }, st, ctx)?;
        let named = st.path(format!("{}.{}", e.name, crate::proc::ext(&made)));
        if named != made { std::fs::rename(&made, &named).map_err(|e| e.to_string())?; }
        return Ok(named);
    }
    if e.clips.is_empty() { return only_sound(e, st, ctx) }
    let r = drawn(e, st, ctx)?;
    if let Some(c) = e.gpu.then(|| media::card(false)).flatten() {
        match with_picture(Some(c), e, &r, st, ctx) { Err(e) if e != CANCELLED => {} done => return done }
    }
    with_picture(None, e, &r, st, ctx)
}

/// The clips once the add-ons are done with them, how many pictures a second there will be, and how full the jar is by then.
struct Drawn { clips: Vec<Part>, fps: f64, from: f32 }
/// Draws the frames in between and the larger pictures, clip by clip. Without any of that it only works out how fast the pictures go by.
fn drawn(e: &Edit, st: &Staging, ctx: &Ctx) -> Res<Drawn> {
    let rate = |p: &Path| media::probe(p).map(|i| if i.fps > 0.0 { i.fps.min(120.0) } else { 30.0 });
    let first = rate(&e.clips[0].src)?;
    let fps = if e.double.is_some() { (first * 2.0).min(120.0) } else { first };
    let mut steps = vec![];
    for (n, c) in e.clips.iter().enumerate() {
        let speed = pace(c.speed);
        if (c.smooth && speed < 1.0) || e.double == Some(How::Ai) {
            let missing = fps / (rate(&c.src)? * speed);
            if missing > 1.05 { steps.push((n, What::Between((missing - 0.05).ceil().clamp(2.0, 8.0) as u32))); }
        }
        if let Some(Enlarge { times, how: How::Ai }) = e.enlarge { steps.push((n, What::Larger(if times >= 4 { 4 } else { 2 }))); }
    }
    let (mut clips, all) = (e.clips.clone(), steps.len());
    let share = if all == 0 { 0.0 } else { 0.85 };
    for (i, (n, what)) in steps.into_iter().enumerate() {
        let c = clips[n].clone();
        let info = media::probe(&c.src)?;
        let work = st.path(format!("drawing{i}"));
        std::fs::create_dir_all(&work).map_err(|e| e.to_string())?;
        let out = st.path(format!("drawn{i}.mp4"));
        let part = ctx.stretch(share * i as f32 / all as f32, share * (i + 1) as f32 / all as f32);
        frames::video(&Take { src: &c.src, start: c.start, end: c.end, crop: Some(video::cut(&info, c.crop)) }, what, 12, e.gpu, &work, &out, &part)?;
        let _ = std::fs::remove_dir_all(&work);
        // What the step before this one made has served its purpose.
        if c.src.starts_with(st.dir()) { let _ = std::fs::remove_file(&c.src); }
        clips[n] = Part { src: out, start: 0.0, end: c.end - c.start, crop: None, ..c };
    }
    Ok(Drawn { clips, fps, from: share })
}

fn only_sound(e: &Edit, st: &Staging, ctx: &Ctx) -> Res<PathBuf> {
    let codec = media::audio_args(&e.target).ok_or_else(|| format!("Can't save sound as {}.", e.target))?;
    let (args, graph, any) = sound(e, Args::default(), 0)?;
    if !any { return Err("Every track is muted, so there's nothing to export.".into()); }
    let out = st.path(format!("{}.{}", e.name, e.target));
    let args = args.s("-/filter_complex").one(graph_file(&graph, st)?).s("-map [a] -vn").s(codec).one(&out);
    media::ffmpeg(args, e.length, ctx, "Exporting audio", 0.0, 1.0)?;
    Ok(out)
}

fn with_picture(gpu: Option<media::Card>, e: &Edit, Drawn { clips, fps, from }: &Drawn, st: &Staging, ctx: &Ctx) -> Res<PathBuf> {
    let infos = clips.iter().map(|c| {
        let i = media::probe(&c.src)?;
        if i.video.is_empty() { Err(format!("{} has no video track.", stem(&c.src))) } else { Ok(i) }
    }).collect::<Res<Vec<Info>>>()?;
    // Everything is fitted to the first clip's shape and speed, with black bars where needed.
    let (mut w, mut h, ..) = video::cut(&infos[0], clips[0].crop);
    if let Some(Enlarge { times, how: How::Basic }) = e.enlarge { (w, h, _) = frames::grown(w, h, times.clamp(1, 4)); }
    let (mut args, mut graph, mut pads) = (Args::default(), String::new(), String::new());
    for (n, (c, i)) in clips.iter().zip(&infos).enumerate() {
        let (long, speed) = (c.span(), pace(c.speed));
        args = args.s(&format!("-ss {:.4} -t {:.4}", c.start, c.end - c.start)).input(&c.src);
        let (cw, ch, x, y) = video::cut(i, c.crop);
        // Before the pictures are counted, so a slow clip has as many a second as the others.
        let paced = if speed == 1.0 { String::new() } else { format!("setpts=(PTS-STARTPTS)/{speed},") };
        // A clip whose picture ends before its sound holds its last frame, so the next one starts on time.
        let _ = write!(graph, "[{n}:v:0]crop={cw}:{ch}:{x}:{y},scale={w}:{h}:force_original_aspect_ratio=decrease:flags=lanczos,pad={w}:{h}:(ow-iw)/2:(oh-ih)/2,setsar=1,{paced}fps={fps}{},format=yuv420p,setpts=PTS-STARTPTS,tpad=stop_mode=clone:stop_duration=1,trim=duration={long:.4}[v{n}];", media::to_sdr(i));
        let _ = write!(pads, "[v{n}]");
    }
    let _ = write!(graph, "{pads}concat=n={}:v=1:a=0", clips.len());
    if let Some(lut) = &e.lut { let _ = write!(graph, ",{}", grade::filter(&grade::file(lut, st.dir())?, infos[0].modern())); }
    if !e.captions.is_empty() {
        let file = st.path("captions.ass");
        std::fs::write(&file, script(&e.captions, w, h, &e.style)).map_err(|e| e.to_string())?;
        let _ = write!(graph, ",ass={}", quoted(&file));
    }
    graph += "[v];";
    let (args, more, any) = sound(e, args, clips.len())?;
    graph += &more;
    let out = st.path(format!("{}.mp4", e.name));
    let codec = gpu.map_or("-c:v libx264 -preset medium -crf 18".into(), |c| format!("-pix_fmt {} -c:v {} {}", c.pixels(), c.encoder(false), c.by_quality(17)));
    let args = args.s("-/filter_complex").one(graph_file(graph.trim_end_matches(';'), st)?).s("-map [v]").s(if any { "-map [a] -c:a aac -b:a 192k" } else { "" }).s(&codec).s("-movflags +faststart").one(&out);
    media::ffmpeg(args, e.length, ctx, "Exporting video", *from, 1.0)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn captions_keep_their_times_and_stay_harmless() {
        let w = |from, to, text: &str| Word { from, to, text: text.into() };
        let said = [vec![w(1.0, 1.4, "Hello"), w(1.5, 2.0, "{\\b1}you")], vec![w(2.1, 3.0, "Next")]];
        let s = script(&said, 1920, 1080, &Style::default());
        assert!(s.contains("Dialogue: 0,0:00:01.00,0:00:02.10,D"), "{s}"); // ends where the next begins
        assert!(s.contains("\\t(500,610,\\alpha&H00&)}b1you"), "{s}");
        // Exactly what it was before there were looks to choose from.
        assert!(s.contains("Style: D,Segoe UI Semibold,63,&H00FFFFFF,&H00FFFFFF,&H30000000,&H70000000,0,0,0,0,100,100,0,0,1,2.8,1.9,2,160,160,0,1\n"), "{s}");
        assert!(s.contains("{\\blur1.2\\fad(110,90)\\move(960,990,960,972,0,150)}{\\alpha&H88&\\t(0,110,\\alpha&H00&)}Hello"), "{s}");
    }
    #[test]
    fn every_look_of_the_captions_moves_in_its_own_way() {
        let w = |from, to, text: &str| Word { from, to, text: text.into() };
        let said = [vec![w(1.0, 1.4, "Hello "), w(1.5, 2.0, "you{\\p1}")]];
        let make = |json: &str| script(&said, 1920, 1080, &serde_json::from_str::<Style>(json).unwrap());
        let pop = make(r#"{"look":"pop"}"#);
        assert!(pop.contains("Segoe UI Black,70") && pop.contains("\\t(500,570,\\1c&H4DE1FF&\\fscx110\\fscy110)\\t(1000,1090,\\1c&HFFFFFF&\\fscx100\\fscy100)}youp1"), "{pop}");
        let boxed = make(r##"{"look":"box","place":"top","size":1.5,"colour":"#12abEF"}"##);
        assert!(boxed.contains(",-1,0,0,0,100,100,0,0,4,0.0,") && boxed.contains(",8,160,160,0,1") && boxed.contains("\\1c&HEFAB12&"), "{boxed}");
        let cinema = make(r#"{"look":"cinema","place":"middle"}"#);
        assert!(cinema.contains(",5,160,160,0,1") && cinema.contains("\\pos(960,540)") && cinema.contains("}Hello youp1\n"), "{cinema}");
        assert!(make(r#"{"look":"minimal"}"#).contains("\\alpha&HFF&\\t(500,680,\\1a&H00&\\3a&H78&\\4a&H60&)}youp1"));
        // Nothing but a colour counts as a colour, and a size stays within reason.
        let odd = make(r#"{"look":"pop","colour":"}{\\p1\\clip(","size":900}"#);
        assert!(odd.contains("&H4DE1FF&") && !odd.contains("clip") && odd.contains("Segoe UI Black,140"), "{odd}");
        for l in ["plain", "minimal", "pop", "cinema", "box"] { let s = make(&format!(r#"{{"look":"{l}"}}"#)); assert_eq!(s.matches("Dialogue:").count(), 1); assert!(!s.contains("{\\p1") && s.matches('{').count() == s.matches('}').count(), "{s}"); }
    }
    /// An edit the way an older Decant described it.
    #[test]
    fn an_edit_from_before_speeds_and_looks_means_the_same() {
        let e: Edit = serde_json::from_str(r#"{"clips":[{"src":"a.mp4","start":1,"end":3,"crop":null}],"rows":[{"pieces":[{"src":"a.mp4","start":1,"end":3,"at":0,"gain":0}]}],"length":2,"fadeIn":0,"fadeOut":0,"even":false,"captions":[],"target":"mp4","name":"a","gpu":false,"fast":false}"#).unwrap();
        assert!(e.lut.is_none() && e.double.is_none() && e.enlarge.is_none() && e.style.look == Look::Plain && e.style.size == 1.0);
        assert!(e.clips[0].span() == 2.0 && !e.clips[0].smooth && e.rows[0].pieces[0].speed == 1.0);
        assert_eq!([0.25, 0.5, 1.0, 2.0].map(tempo), [",atempo=0.5,atempo=0.500000", ",atempo=0.500000", "", ",atempo=2.000000"]);
        assert_eq!([0.0, -1.0, f64::NAN, f64::INFINITY, 0.001, 99.0].map(pace), [1.0, 1.0, 1.0, 1.0, 0.1, 8.0]);
    }
    #[test]
    fn what_was_used_longest_ago_goes_first() {
        let d = tempfile::tempdir().unwrap();
        let now = std::time::SystemTime::now();
        let make = |name: &str, ago: u64| { let p = d.path().join(name); std::fs::write(&p, [0; 100]).unwrap(); std::fs::File::options().append(true).open(&p).unwrap().set_modified(now - std::time::Duration::from_secs(ago)).unwrap(); p };
        let (oldest, old, new, growing) = (make("a.flac", 300), make("b.flac", 200), make("c.flac", 10), make("d.part", 400));
        tidy(d.path(), 1000, &[]);
        assert!(oldest.exists(), "there's room for all of them");
        tidy(d.path(), 300, std::slice::from_ref(&oldest));
        assert!(oldest.exists() && !old.exists() && new.exists() && growing.exists(), "the oldest is in use, so the next one goes");
        tidy(d.path(), 0, &[]);
        assert!(!oldest.exists() && !new.exists() && growing.exists());
    }
    #[test]
    fn paths_reach_a_filter_in_one_piece() { assert_eq!(quoted(Path::new(r"C:\a b\it's.ass")), r"C\\:/a b/it\\\'s.ass"); assert_eq!(quoted(Path::new("a, [b]")), r"a\, \[b\]"); }
}
