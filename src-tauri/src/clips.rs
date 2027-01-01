//! The Clips page: what's in the recordings folder, and quick cuts that keep every audio track apart.

use crate::media::{self, Args};
use crate::proc::{ext, stem, Ctx, Res, Staging};
use crate::{formats, video};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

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
    files.flatten().filter_map(|f| {
        let (path, about) = (f.path(), f.metadata().ok()?);
        if !about.is_file() || formats::kind_of(&path) != Some(formats::Kind::Video) || path.to_string_lossy().ends_with(crate::record::mp4::GROWING) { return None; }
        let name = stem(&path);
        let (title, taken, rest) = split(&name).map_or((name.as_str(), None, ""), |(t, at, r)| (t, Some(at), r));
        let changed = about.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |t| t.as_millis() as u64);
        Some(Found { title: title.into(), rest: rest.into(), taken, changed, size: about.len(), path })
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
}

/// Trims a clip and leaves out muted tracks. It's only made again when it has to start somewhere new, so cutting
/// the end or muting loses no quality and takes a moment.
pub fn cut(c: &Cut, st: &Staging, ctx: &Ctx) -> Res<PathBuf> {
    let info = media::probe(&c.src)?;
    let (start, end) = (c.start.max(0.0), c.end.min(info.duration));
    if end - start < 0.1 { return Err("Nothing is left after trimming. Move the start or the end.".into()); }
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
}
