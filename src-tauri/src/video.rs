//! Cutting clips without re-encoding, and still pictures of them. Everything else is in edit.rs.

use crate::media::{self, Args, Info};
use crate::pdf::Area;
use crate::proc::{ext, quiet, stem, tool, Ctx, Res, Staging};
use std::path::{Path, PathBuf};

pub struct Clip {
    pub src: PathBuf,
    pub start: f64,
    pub end: f64,
}

fn even(v: f64) -> u32 { ((v / 2.0).round() as u32 * 2).max(2) }

/// Pixels to keep: (width, height, left, top).
pub fn cut(i: &Info, crop: Option<Area>) -> (u32, u32, u32, u32) {
    let (w, h) = (i.width as f64, i.height as f64);
    let Some(a) = crop else { return (even(w - 0.9), even(h - 0.9), 0, 0) };
    let f = |v: f32| v.clamp(0.0, 1.0) as f64;
    let (cw, ch) = (even(f(a.w) * w).clamp(16, i.width.max(16) & !1), even(f(a.h) * h).clamp(16, i.height.max(16) & !1));
    let place = |at: f64, room: u32| (at.round() as u32).min(room);
    (cw, ch, place(f(a.x) * w, i.width.saturating_sub(cw)), place(f(a.y) * h, i.height.saturating_sub(ch)))
}

/// Cuts one clip without touching its picture or sound, in a moment. A copy can only start where the video has a whole
/// picture, so it may begin a little earlier than asked.
pub fn cut_fast(c: &Clip, st: &Staging, ctx: &Ctx) -> Res<PathBuf> {
    let info = media::probe(&c.src)?;
    if c.end - c.start < 0.05 { return Err("Nothing is left after trimming. Move the start or the end.".into()); }
    let own = ext(&c.src);
    // Other formats don't all take a copied piece, and MKV takes anything.
    let kind = if ["mp4", "mov", "m4v", "mkv", "webm"].contains(&own.as_str()) { own.as_str() } else { "mkv" };
    let out = st.path(format!("{} (trimmed).{kind}", stem(&c.src)));
    let tag = if info.video == "hevc" && kind != "mkv" { "-tag:v hvc1" } else { "" };
    let flags = if ["mkv", "webm"].contains(&kind) { "" } else { "-movflags +faststart" };
    let args = Args::default().s(&format!("-ss {:.3} -t {:.3}", c.start, c.end - c.start)).input(&c.src)
        .s("-map 0:v:0 -map 0:a? -c copy -avoid_negative_ts make_zero").s(tag).s(flags).one(&out);
    media::ffmpeg(args, c.end - c.start, ctx, "Saving without re-encoding", 0.0, 1.0)?;
    Ok(out)
}

fn jpeg(args: Args) -> Res<Vec<u8>> {
    let out = quiet(tool("ffmpeg.exe")).args(["-hide_banner", "-nostdin", "-loglevel", "error"]).args(args.0)
        .args("-frames:v 1 -q:v 4 -f image2pipe -c:v mjpeg pipe:1".split(' ')).output().map_err(|e| e.to_string())?;
    if out.stdout.is_empty() { Err("Couldn't read a frame from this video.".into()) } else { Ok(out.stdout) }
}

/// One frame, for videos the window can't play itself.
pub fn frame(src: &Path, at: f64) -> Res<Vec<u8>> {
    frame_of(src, at, &media::probe(src).unwrap_or_default())
}
/// The same, when the file has been looked at already.
pub fn frame_of(src: &Path, at: f64, info: &media::Info) -> Res<Vec<u8>> {
    jpeg(Args::default().s(&format!("-ss {:.3}", at.max(0.0))).input(src).s("-vf").one(format!("scale='min(1280,iw)':-2{}", media::to_sdr(info))))
}

/// Sixteen frames side by side, to show what's where along the timeline.
pub fn strip(src: &Path, seconds: f64) -> Res<Vec<u8>> {
    const N: usize = 16;
    let info = media::probe(src)?;
    let mut args = Args::default();
    let (mut graph, mut pads) = (String::new(), String::new());
    for n in 0..N {
        args = args.s(&format!("-ss {:.3}", seconds * (n as f64 + 0.5) / N as f64)).input(src);
        graph += &format!("[{n}:v:0]scale=160:90:force_original_aspect_ratio=increase,crop=160:90,setsar=1{},format=yuvj420p[f{n}];", media::to_sdr(&info));
        pads += &format!("[f{n}]");
    }
    jpeg(args.s("-filter_complex").one(format!("{graph}{pads}hstack=inputs={N}")))
}
