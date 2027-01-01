//! Puts an edit together: pictures back to back, sounds on rows of their own, captions on top.
//! The page works out where everything goes (src/edit/edit.svelte.ts). Here it's only carried out.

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
}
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
}
#[derive(Deserialize, Clone, Debug)]
pub struct Part { pub src: PathBuf, pub start: f64, pub end: f64, pub crop: Option<Area> }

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
        let mut pieces: Vec<&Piece> = row.pieces.iter().filter(|p| p.end - p.start > 0.005 && p.at < e.length).collect();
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
            let long = (p.end - p.start).min(e.length - p.at);
            args = args.s(&format!("-ss {:.4} -t {long:.4}", p.start)).input(&p.src);
            // A few thousandths of a second of fade, or every cut would click.
            let soft = (long / 4.0).min(0.004);
            let _ = write!(graph, "[{input}:a:{}]{},volume={:.2}dB,apad,atrim=duration={long:.4},asetpts=PTS-STARTPTS,afade=t=in:d={soft:.4},afade=t=out:st={:.4}:d={soft:.4}[p{r}x{n}];",
                p.track, if *mono { MONO } else { CLEAN }, p.gain.clamp(-60.0, 24.0), long - soft);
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

/// Captions as a small script for libass. Each word is faint until it's spoken, and the line rises into place.
fn script(lines: &[Vec<Word>], w: u32, h: u32) -> String {
    let stamp = |t: f64| { let c = (t.max(0.0) * 100.0).round() as u64; format!("{}:{:02}:{:02}.{:02}", c / 360_000, c / 6000 % 60, c / 100 % 60, c % 100) };
    // Upright video has little width, so its letters are sized by that.
    let size = (h as f64 * 0.058).min(w as f64 * 0.07);
    let (x, y) = (w / 2, (h as f64 * if h > w { 0.78 } else { 0.9 }) as u32);
    let mut out = format!("[Script Info]\nScriptType: v4.00+\nPlayResX: {w}\nPlayResY: {h}\nWrapStyle: 0\nScaledBorderAndShadow: yes\n\n[V4+ Styles]\nFormat: Name,Fontname,Fontsize,PrimaryColour,SecondaryColour,OutlineColour,BackColour,Bold,Italic,Underline,StrikeOut,ScaleX,ScaleY,Spacing,Angle,BorderStyle,Outline,Shadow,Alignment,MarginL,MarginR,MarginV,Encoding\nStyle: D,Segoe UI Semibold,{size:.0},&H00FFFFFF,&H00FFFFFF,&H30000000,&H70000000,0,0,0,0,100,100,0,0,1,{:.1},{:.1},2,{m},{m},0,1\n\n[Events]\nFormat: Layer,Start,End,Style,Name,MarginL,MarginR,MarginV,Effect,Text\n", size * 0.045, size * 0.03, m = w / 12);
    for (i, line) in lines.iter().enumerate() {
        let (Some(first), Some(last)) = (line.first(), line.last()) else { continue };
        // Stays a moment after the last word, but never into the next line.
        let next = lines.get(i + 1).and_then(|l| l.first()).map_or(f64::MAX, |n| n.from);
        let (from, to) = (first.from, (last.to + 0.35).min(next));
        if to - from < 0.05 { continue }
        let _ = write!(out, "Dialogue: 0,{},{},D,,0,0,0,,{{\\blur1.2\\fad(110,90)\\move({x},{},{x},{y},0,150)}}", stamp(from), stamp(to), y + (size * 0.3) as u32);
        for word in line {
            let at = ((word.from - from) * 1000.0).max(0.0) as u64;
            // Braces and backslashes mean something in this language.
            let text: String = word.text.chars().filter(|c| !matches!(c, '{' | '}' | '\\' | '\n' | '\r')).collect();
            let _ = write!(out, "{{\\alpha&H88&\\t({at},{},\\alpha&H00&)}}{text}", at + 110);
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
    if let Some(c) = e.gpu.then(|| media::card(false)).flatten() {
        match with_picture(Some(c), e, st, ctx) { Err(e) if e != CANCELLED => {} done => return done }
    }
    with_picture(None, e, st, ctx)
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

fn with_picture(gpu: Option<media::Card>, e: &Edit, st: &Staging, ctx: &Ctx) -> Res<PathBuf> {
    let infos = e.clips.iter().map(|c| {
        let i = media::probe(&c.src)?;
        if i.video.is_empty() { Err(format!("{} has no video track.", stem(&c.src))) } else { Ok(i) }
    }).collect::<Res<Vec<Info>>>()?;
    // Everything is fitted to the first clip's shape and speed, with black bars where needed.
    let (w, h, ..) = video::cut(&infos[0], e.clips[0].crop);
    let fps = if infos[0].fps > 0.0 { infos[0].fps.min(120.0) } else { 30.0 };
    let (mut args, mut graph, mut pads) = (Args::default(), String::new(), String::new());
    for (n, (c, i)) in e.clips.iter().zip(&infos).enumerate() {
        let long = c.end - c.start;
        args = args.s(&format!("-ss {:.4} -t {long:.4}", c.start)).input(&c.src);
        let (cw, ch, x, y) = video::cut(i, c.crop);
        // A clip whose picture ends before its sound holds its last frame, so the next one starts on time.
        let _ = write!(graph, "[{n}:v:0]crop={cw}:{ch}:{x}:{y},scale={w}:{h}:force_original_aspect_ratio=decrease:flags=lanczos,pad={w}:{h}:(ow-iw)/2:(oh-ih)/2,setsar=1,fps={fps}{},format=yuv420p,setpts=PTS-STARTPTS,tpad=stop_mode=clone:stop_duration=1,trim=duration={long:.4}[v{n}];", media::to_sdr(i));
        let _ = write!(pads, "[v{n}]");
    }
    let _ = write!(graph, "{pads}concat=n={}:v=1:a=0", e.clips.len());
    if !e.captions.is_empty() {
        let file = st.path("captions.ass");
        std::fs::write(&file, script(&e.captions, w, h)).map_err(|e| e.to_string())?;
        let _ = write!(graph, ",ass={}", quoted(&file));
    }
    graph += "[v];";
    let (args, more, any) = sound(e, args, e.clips.len())?;
    graph += &more;
    let out = st.path(format!("{}.mp4", e.name));
    let codec = gpu.map_or("-c:v libx264 -preset medium -crf 18".into(), |c| format!("-pix_fmt {} -c:v {} {}", c.pixels(), c.encoder(false), c.by_quality(17)));
    let args = args.s("-/filter_complex").one(graph_file(graph.trim_end_matches(';'), st)?).s("-map [v]").s(if any { "-map [a] -c:a aac -b:a 192k" } else { "" }).s(&codec).s("-movflags +faststart").one(&out);
    media::ffmpeg(args, e.length, ctx, "Exporting video", 0.0, 1.0)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn captions_keep_their_times_and_stay_harmless() {
        let w = |from, to, text: &str| Word { from, to, text: text.into() };
        let s = script(&[vec![w(1.0, 1.4, "Hello"), w(1.5, 2.0, "{\\b1}you")], vec![w(2.1, 3.0, "Next")]], 1920, 1080);
        assert!(s.contains("Dialogue: 0,0:00:01.00,0:00:02.10,D"), "{s}"); // ends where the next begins
        assert!(s.contains("\\t(500,610,\\alpha&H00&)}b1you"), "{s}");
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
