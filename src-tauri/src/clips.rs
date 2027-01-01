//! The Clips page: what's in the recordings folder, and quick cuts that keep every audio track apart.

use crate::edit::{self, How};
use crate::media::{self, Args};
use crate::proc::{ext, stem, Ctx, Res, Staging};
use crate::record::markers::{self, Marker};
use crate::{formats, video};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Serialize, Clone, Debug)]
pub struct Found {
    pub path: PathBuf,
    /// What's before the date in its name: the game, or "Clip" or "Recording", or what somebody called it.
    pub title: String,
    /// What's after the date, such as "(edited)".
    pub rest: String,
    /// The date in its name, in this PC's own time: 2027-01-01T18:22:11.
    pub taken: Option<String>,
    /// Milliseconds since 1970.
    pub changed: u64,
    pub size: u64,
    /// Moments that were marked in it.
    pub marks: Vec<Marker>,
}

/// Splits "Game 2027-01-01 18-22-11 (edited)" at its date.
fn split(name: &str) -> Option<(&str, String, &str)> {
    name.char_indices().find_map(|(i, _)| {
        let s = name.get(i..i + 19)?;
        let fits = s.bytes().enumerate().all(|(n, b)| match n { 4 | 7 | 13 | 16 => b == b'-', 10 => b == b' ', _ => b.is_ascii_digit() });
        fits.then(|| (name[..i].trim(), format!("{}T{}", &s[..10], s[11..].replace('-', ":")), name[i + 19..].trim()))
    })
}

/// Every video in the folder, except one that's still being recorded.
pub fn library(folder: &Path) -> Vec<Found> {
    let Ok(files) = std::fs::read_dir(folder) else { return vec![] };
    let files: Vec<_> = files.flatten().collect();
    // Few clips have markers, and only those are looked into.
    let marked: HashSet<_> = files.iter().map(|f| f.file_name()).filter(|n| n.to_string_lossy().ends_with(".markers.json")).collect();
    files.iter().filter_map(|f| {
        let (path, about) = (f.path(), f.metadata().ok()?);
        if !about.is_file() || formats::kind_of(&path) != Some(formats::Kind::Video) || path.to_string_lossy().ends_with(crate::record::mp4::GROWING) { return None; }
        let name = stem(&path);
        let (title, taken, rest) = split(&name).map_or((name.as_str(), None, ""), |(t, at, r)| (t, Some(at), r));
        let marks = markers::beside(&path).file_name().is_some_and(|n| marked.contains(n));
        let changed = about.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |t| t.as_millis() as u64);
        Some(Found { title: title.into(), rest: rest.into(), taken, changed, size: about.len(), marks: if marks { markers::of(&path) } else { vec![] }, path })
    }).collect()
}

/// What its card shows: what kind of video it is, and a picture from the middle. The file is only looked into once for both.
pub fn look(src: &Path) -> Res<(media::Info, Vec<u8>)> {
    let info = media::probe(src)?;
    let shot = video::frame_of(src, info.duration / 2.0, &info).or_else(|_| video::frame_of(src, 0.0, &info))?;
    let small = image::load_from_memory(&shot).map_err(|e| e.to_string())?.thumbnail(720, 720);
    let mut out = vec![];
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 84).encode_image(&small.to_rgb8()).map_err(|e| e.to_string())?;
    Ok((info, out))
}

// ---- what cards show is kept, so a library of a thousand clips is there at once the next time

static LOOKS: OnceLock<PathBuf> = OnceLock::new();
pub fn keep_looks_in(dir: PathBuf) { let _ = LOOKS.set(dir); }
/// About two thousand clips. The ones nobody has looked at for the longest go first.
const ROOM: u64 = 160 << 20;

/// The same as `look`, in one piece: how long the description is, the description, and the picture.
pub fn card(src: &Path) -> Res<Vec<u8>> {
    match LOOKS.get() { Some(dir) => kept(dir, ROOM, src, drawn), None => drawn(src) }
}
fn drawn(src: &Path) -> Res<Vec<u8>> {
    let (info, picture) = look(src)?;
    let about = serde_json::to_vec(&info).map_err(|e| e.to_string())?;
    Ok([&(about.len() as u32).to_le_bytes()[..], &about, &picture].concat())
}

/// A clip that was changed, moved or renamed is another one. So is every clip once Decant says something else about them.
fn ticket(src: &Path) -> Option<String> {
    let m = std::fs::metadata(src).ok()?;
    let changed = m.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_nanos();
    let sum = Sha256::digest(format!("1|{}|{}|{changed}|{}", env!("CARGO_PKG_VERSION"), src.to_string_lossy().to_lowercase(), m.len()));
    Some(sum.iter().take(16).map(|b| format!("{b:02x}")).collect::<String>() + ".card")
}
/// Half of one, or something else altogether.
fn whole(card: &[u8]) -> bool {
    let Some(n) = card.first_chunk::<4>().map(|n| u32::from_le_bytes(*n) as usize) else { return false };
    card.get(4..4usize.saturating_add(n)).is_some_and(|a| a.starts_with(b"{") && a.ends_with(b"}")) && card.get(4 + n..).is_some_and(|p| p.starts_with(&[0xFF, 0xD8]) && p.ends_with(&[0xFF, 0xD9]))
}

fn kept(dir: &Path, room: u64, src: &Path, draw: impl Fn(&Path) -> Res<Vec<u8>>) -> Res<Vec<u8>> {
    let Some(file) = ticket(src).map(|t| dir.join(t)) else { return draw(src) };
    if let Ok(card) = std::fs::read(&file) {
        if whole(&card) {
            // When it was last looked at, which decides what goes first.
            let _ = std::fs::File::options().write(true).open(&file).and_then(|f| f.set_modified(SystemTime::now()));
            return Ok(card);
        }
    }
    let card = draw(src)?;
    // Keeping it is a nicety: a full drive isn't a reason to show nothing.
    let keep = || -> std::io::Result<()> {
        std::fs::create_dir_all(dir)?;
        let mut new = tempfile::Builder::new().prefix("new-").tempfile_in(dir)?;
        std::io::Write::write_all(&mut new, &card)?;
        new.persist(&file)?;
        Ok(())
    };
    if keep().is_ok() { tidy(dir, room, card.len() as u64); }
    Ok(card)
}
/// Adding them all up takes a moment, so it's only done now and then, or once enough was added.
fn tidy(dir: &Path, room: u64, added: u64) {
    static ADDED: Mutex<Option<u64>> = Mutex::new(None);
    let mut since = ADDED.lock().unwrap_or_else(|p| p.into_inner());
    let n = since.map(|n| n + added);
    if n.is_some_and(|n| n < room / 20) { *since = n; return }
    *since = Some(0);
    let mut all: Vec<(SystemTime, u64, PathBuf)> = std::fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|f| { let m = f.metadata().ok()?; Some((m.modified().ok()?, m.len(), f.path())) }).collect();
    let mut sum: u64 = all.iter().map(|f| f.1).sum();
    all.sort();
    for (_, size, p) in all {
        if sum <= room { break }
        if std::fs::remove_file(p).is_ok() { sum -= size; }
    }
}

#[derive(Deserialize, Clone, Debug)]
pub struct Cut {
    pub src: PathBuf,
    pub start: f64,
    pub end: f64,
    /// The audio tracks that stay. None keeps them all.
    pub tracks: Option<Vec<usize>>,
    pub gpu: bool,
    /// Copies the picture even if that makes it start a little early.
    pub fast: bool,
    /// Slows it down as well. That's another kind of clip: one picture and one sound, for showing to people.
    #[serde(default)]
    pub slow: Option<Slow>,
}
#[derive(Deserialize, Clone, Copy, Debug)]
pub struct Slow { pub speed: f64, pub how: How }

/// A highlight in slow motion, the way the editor would make it.
fn slowly(c: &Cut, slow: Slow, info: &media::Info, start: f64, end: f64, st: &Staging, ctx: &Ctx) -> Res<PathBuf> {
    let speed = if slow.speed.is_finite() { slow.speed.clamp(0.1, 1.0) } else { 0.5 };
    // A recording's first track is all the others together, so that's all there is to hear. Unless some of it was muted.
    let mixed = info.tracks.len() > 1 && info.tracks[0] == "Mix";
    let heard = match &c.tracks { Some(t) => t.clone(), None if mixed => vec![0], None => info.heard() };
    let piece = |track| edit::Row { duck: false, pieces: vec![edit::Piece { src: c.src.clone(), track, start, end, at: 0.0, gain: 0.0, speed }] };
    let name = stem(&c.src);
    edit::make(&edit::Edit {
        from: Some(c.src.clone()), clips: vec![edit::Part { src: c.src.clone(), start, end, crop: None, speed, smooth: slow.how == How::Ai }], rows: heard.into_iter().map(piece).collect(), length: (end - start) / speed,
        fade_in: 0.0, fade_out: 0.0, even: false, captions: vec![], target: "mp4".into(), name: format!("{} (slow-mo)", name.strip_suffix(" (edited)").unwrap_or(&name)), gpu: c.gpu, fast: false,
        style: Default::default(), lut: None, double: None, enlarge: None,
    }, st, ctx)
}

/// Trims a clip and leaves out muted tracks. It's only made again when it has to start somewhere new, so cutting
/// the end or muting loses no quality and takes a moment.
pub fn cut(c: &Cut, st: &Staging, ctx: &Ctx) -> Res<PathBuf> {
    let info = media::probe(&c.src)?;
    let (start, end) = (c.start.max(0.0), c.end.min(info.duration));
    if end - start < 0.1 { return Err("Nothing is left after trimming. Move the start or the end.".into()); }
    if let Some(slow) = c.slow { return slowly(c, slow, &info, start, end, st, ctx) }
    if let (false, Some(card)) = (start < 0.02 || c.fast, c.gpu.then(|| media::card(false)).flatten()) {
        match write(c, &info, start, end, Some(&format!("-pix_fmt {} -c:v {} {}", card.pixels(), card.encoder(false), card.by_quality(17))), st, ctx) {
            Err(e) if e != crate::proc::CANCELLED => {} // the processor can always do it
            done => return done,
        }
    }
    let again = (start >= 0.02 && !c.fast).then_some("-pix_fmt yuv420p -c:v libx264 -preset medium -crf 18");
    write(c, &info, start, end, again, st, ctx)
}

fn write(c: &Cut, info: &media::Info, start: f64, end: f64, again: Option<&str>, st: &Staging, ctx: &Ctx) -> Res<PathBuf> {
    let own = ext(&c.src);
    let kind = match own.as_str() { "mp4" | "mov" | "m4v" | "mkv" => own.as_str(), "webm" if again.is_none() => "webm", _ => "mkv" };
    let name = stem(&c.src);
    let out = st.path(format!("{} (edited).{kind}", name.strip_suffix(" (edited)").unwrap_or(&name)));
    let mixed = info.tracks.len() > 1 && info.tracks[0] == "Mix";
    // What's made again never needs much more than it had, or a trimmed clip could end up larger than the whole one.
    let had = std::fs::metadata(&c.src).map_or(0.0, |m| m.len() as f64 * 0.008 / info.duration.max(0.1));
    let most = (had * 1.1).max(1500.0) as u32;
    let mut args = Args::default().s(&format!("-ss {start:.3} -t {:.3}", end - start)).input(&c.src);
    let mut sound = String::from("-map 0:a?");
    if let Some(keep) = &c.tracks {
        sound = keep.iter().map(|t| format!("-map 0:a:{t} ")).collect();
        // Players only play the first track, so if that's everything together, it's made again from what's left.
        if mixed && keep.len() > 1 {
            args = args.s("-filter_complex").one(format!("{}amix=inputs={}:normalize=0[mix]", keep.iter().map(|t| format!("[0:a:{t}]")).collect::<String>(), keep.len()));
            sound = format!("-map [mix] {sound}");
        }
    }
    args = args.s("-map 0:v:0").s(sound.trim()).s("-c copy");
    if let Some(codec) = again { args = args.s("-vf").one(media::EVEN.to_string() + &media::to_sdr(info)).s(codec).s(&format!("-maxrate {most}k -bufsize {}k -c:a aac -b:a 192k", most * 2)); } // copied sound would still have what's before the start
    else if info.video == "hevc" && kind != "mkv" { args = args.s("-tag:v hvc1"); }
    if sound.starts_with("-map [mix]") { args = args.s("-c:a:0 aac -b:a:0 192k -metadata:s:a:0 title=Mix -metadata:s:a:0 handler_name=Mix"); }
    // A recording's own tracks aren't marked as the one to play, only its mix is. Whichever comes first now has to be.
    if c.tracks.as_ref().is_some_and(|k| !k.is_empty()) { args = args.s("-disposition:a 0 -disposition:a:0 default"); }
    let args = args.s("-avoid_negative_ts make_zero").s(if ["mkv", "webm"].contains(&kind) { "" } else { "-movflags +faststart" }).one(&out);
    media::ffmpeg(args, end - start, ctx, if again.is_some() { "Trimming" } else { "Saving without re-encoding" }, 0.0, 1.0)?;
    Ok(out)
}

/// To the Recycle Bin, where they can be got back from. Windows asks first about any that wouldn't fit in it.
pub fn recycle(paths: &[PathBuf]) -> Res {
    use std::os::windows::{ffi::OsStrExt, fs::OpenOptionsExt};
    use windows::Win32::UI::Shell::{SHFileOperationW, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_SILENT, FOF_WANTNUKEWARNING, FO_DELETE, SHFILEOPSTRUCTW};
    if paths.is_empty() { return Ok(()); }
    // Its markers go with it, and come back with it too.
    let paths = &markers::with(paths);
    if paths.iter().any(|p| !p.is_absolute()) { return Err("Couldn't delete this file.".into()); }
    // Windows says no straight away to a file that's being read, so it's only asked once nothing is reading it.
    for p in paths { let _ = crate::rename::patient(|| std::fs::OpenOptions::new().read(true).share_mode(0).open(p)); }
    let list: Vec<u16> = paths.iter().flat_map(|p| p.as_os_str().encode_wide().chain([0])).chain([0]).collect();
    let mut op = SHFILEOPSTRUCTW {
        wFunc: FO_DELETE, pFrom: windows::core::PCWSTR(list.as_ptr()),
        fFlags: (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_SILENT | FOF_WANTNUKEWARNING).0 as u16, ..Default::default()
    };
    let code = unsafe { SHFileOperationW(&mut op) };
    if code != 0 || op.fAnyOperationsAborted.as_bool() { return Err("Couldn't delete every file. One may be open in another app.".into()); }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_split_at_their_date() {
        let s = |n| split(n).map(|(t, at, r)| (t.to_string(), at, r.to_string()));
        let it = |t: &str, r: &str| Some((t.to_string(), "2027-01-01T18:22:11".to_string(), r.to_string()));
        assert_eq!(s("Counter-Strike 2 2027-01-01 18-22-11"), it("Counter-Strike 2", ""));
        assert_eq!(s("原神 é 2027-01-01 18-22-11 (edited) (2)"), it("原神 é", "(edited) (2)"));
        assert_eq!(s("2027-01-01 18-22-11"), it("", ""));
        assert_eq!(s("holiday 2027-01-01"), None);
    }

    #[test]
    fn looks_are_kept_until_the_clip_changes_or_room_runs_out() {
        let d = tempfile::tempdir().unwrap();
        let home = d.path().join("clip-cache");
        let drawn = std::cell::Cell::new(0);
        let picture = [&[0xFF, 0xD8][..], &[7; 1000], &[0xFF, 0xD9]].concat();
        let draw = |_: &Path| { drawn.set(drawn.get() + 1); Ok([&2u32.to_le_bytes()[..], b"{}", &picture].concat()) };
        let clip = |n: usize| { let p = d.path().join(format!("{n}.mp4")); if !p.exists() { std::fs::write(&p, n.to_string()).unwrap(); } p };
        let room = 5000; // four of them fit
        let ask = |n: usize| { let c = kept(&home, room, &clip(n), draw).unwrap(); assert!(whole(&c)); drawn.get() };
        assert_eq!((ask(1), ask(1), ask(2)), (1, 1, 2));
        std::fs::write(clip(1), "longer than it was").unwrap();
        assert_eq!((ask(1), ask(1)), (3, 3));
        // Something cut it short, so it's drawn again.
        let one = home.join(ticket(&clip(2)).unwrap());
        std::fs::write(&one, &std::fs::read(&one).unwrap()[..500]).unwrap();
        assert_eq!((ask(2), ask(2)), (4, 4));
        for n in 3..9 { ask(n); std::thread::sleep(std::time::Duration::from_millis(15)); ask(2); }
        let size: u64 = std::fs::read_dir(&home).unwrap().flatten().map(|f| f.metadata().unwrap().len()).sum();
        assert!(size <= room, "{size}");
        let n = drawn.get();
        assert_eq!(ask(2), n, "what's looked at stays");
        assert_eq!(ask(3), n + 1, "what isn't goes");
        assert!(kept(&home, room, &d.path().join("gone.mp4"), |_| Err("no".into())).is_err());
    }
    #[test]
    fn a_library_knows_its_markers() {
        let d = tempfile::tempdir().unwrap();
        for n in ["Game 2027-01-01 18-22-11.mp4", "b.mp4"] { std::fs::write(d.path().join(n), "x").unwrap(); }
        markers::write(&d.path().join("b.mp4"), &[Marker { at: 2.0, auto: true }]).unwrap();
        let mut all = library(d.path());
        all.sort_by(|a, b| b.title.cmp(&a.title));
        assert_eq!(all.iter().map(|c| (c.title.as_str(), c.marks.len())).collect::<Vec<_>>(), [("b", 1), ("Game", 0)]);
    }
}
