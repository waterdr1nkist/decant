//! Trimming, cropping and joining clips.

use crate::media::{self, Args, Info};
use crate::pdf::Area;
use crate::proc::{quiet, stem, tool, Ctx, Res, Staging};
use serde::Deserialize;
use std::path::{Path, PathBuf};

#[derive(Deserialize, Clone, Debug)]
pub struct Clip {
    pub src: PathBuf,
    pub start: f64,
    pub end: f64,
    /// The part of the picture to keep, as fractions of it.
    pub crop: Option<Area>,
}

fn even(v: f64) -> u32 { ((v / 2.0).round() as u32 * 2).max(2) }

/// Pixels to keep: (width, height, left, top).
fn cut(i: &Info, crop: Option<Area>) -> (u32, u32, u32, u32) {
    let (w, h) = (i.width as f64, i.height as f64);
    let Some(a) = crop else { return (even(w - 0.9), even(h - 0.9), 0, 0) };
    let f = |v: f32| v.clamp(0.0, 1.0) as f64;
    let (cw, ch) = (even(f(a.w) * w).clamp(16, i.width.max(16) & !1), even(f(a.h) * h).clamp(16, i.height.max(16) & !1));
    let place = |at: f64, room: u32| (at.round() as u32).min(room);
    (cw, ch, place(f(a.x) * w, i.width.saturating_sub(cw)), place(f(a.y) * h, i.height.saturating_sub(ch)))
}

pub fn make(clips: &[Clip], gpu: bool, st: &Staging, ctx: &Ctx) -> Res<PathBuf> {
    let first = clips.first().ok_or("Add a video first.")?;
    let infos = clips.iter().map(|c| {
        let i = media::probe(&c.src)?;
        if i.video.is_empty() { return Err(format!("{} has no video track.", stem(&c.src))); }
        if c.end - c.start < 0.05 { return Err("Nothing is left after trimming. Move the start or the end.".into()); }
        Ok(i)
    }).collect::<Res<Vec<_>>>()?;
    // Everything is fitted to the first clip's shape and speed, with black bars where needed.
    let (w, h, ..) = cut(&infos[0], first.crop);
    let fps = if infos[0].fps > 0.0 { infos[0].fps.min(60.0) } else { 30.0 };
    let sound = infos.iter().any(|i| !i.audio.is_empty());

    let mut args = Args::default();
    let (mut graph, mut pads) = (String::new(), String::new());
    for (n, (c, i)) in clips.iter().zip(&infos).enumerate() {
        let long = c.end - c.start;
        args = args.s(&format!("-ss {:.3} -t {long:.3}", c.start)).input(&c.src);
        let (cw, ch, x, y) = cut(i, c.crop);
        graph += &format!("[{n}:v:0]crop={cw}:{ch}:{x}:{y},scale={w}:{h}:force_original_aspect_ratio=decrease:flags=lanczos,pad={w}:{h}:(ow-iw)/2:(oh-ih)/2,setsar=1,fps={fps},format=yuv420p,setpts=PTS-STARTPTS[v{n}];");
        pads += &format!("[v{n}]");
        if sound {
            // Silent clips get silence, or the sound of the next clip would slide forward.
            let from = if i.audio.is_empty() { "anullsrc=r=48000:cl=stereo".into() } else { format!("[{n}:a:0]aresample=48000:async=1:first_pts=0,aformat=channel_layouts=stereo") };
            graph += &format!("{from},apad,atrim=duration={long:.3},asetpts=PTS-STARTPTS[a{n}];");
            pads += &format!("[a{n}]");
        }
    }
    graph += &format!("{pads}concat=n={}:v=1:a={}[v]{}", clips.len(), sound as u8, if sound { "[a]" } else { "" });

    let what = if clips.len() > 1 { "joined" } else if first.crop.is_some() { "cropped" } else { "trimmed" };
    let out = st.path(format!("{} ({what}).mp4", stem(&first.src)));
    let gpu = gpu && media::encoder_works("h264_nvenc");
    let codec = if gpu { "-c:v h264_nvenc -preset p6 -rc vbr -cq 19 -b:v 0" } else { "-c:v libx264 -preset medium -crf 18" };
    let args = args.s("-filter_complex").one(graph).s("-map [v]").s(if sound { "-map [a] -c:a aac -b:a 192k" } else { "" }).s(codec).s("-movflags +faststart").one(&out);
    media::ffmpeg(args, clips.iter().map(|c| c.end - c.start).sum(), ctx, "Exporting video", 0.0, 1.0)?;
    Ok(out)
}

fn jpeg(args: Args) -> Res<Vec<u8>> {
    let out = quiet(tool("ffmpeg.exe")).args(["-hide_banner", "-nostdin", "-loglevel", "error"]).args(args.0)
        .args("-frames:v 1 -q:v 4 -f image2pipe -c:v mjpeg pipe:1".split(' ')).output().map_err(|e| e.to_string())?;
    if out.stdout.is_empty() { Err("Couldn't read a frame from this video.".into()) } else { Ok(out.stdout) }
}

/// One frame, for videos the window can't play itself.
pub fn frame(src: &Path, at: f64) -> Res<Vec<u8>> {
    jpeg(Args::default().s(&format!("-ss {:.3}", at.max(0.0))).input(src).s("-vf").one("scale='min(1280,iw)':-2"))
}

/// Ten frames side by side, to show what's where along the timeline.
pub fn strip(src: &Path, seconds: f64) -> Res<Vec<u8>> {
    const N: usize = 10;
    let mut args = Args::default();
    let (mut graph, mut pads) = (String::new(), String::new());
    for n in 0..N {
        args = args.s(&format!("-ss {:.3}", seconds * (n as f64 + 0.5) / N as f64)).input(src);
        graph += &format!("[{n}:v:0]scale=160:90:force_original_aspect_ratio=increase,crop=160:90,setsar=1,format=yuvj420p[f{n}];");
        pads += &format!("[f{n}]");
    }
    jpeg(args.s("-filter_complex").one(format!("{graph}{pads}hstack=inputs={N}")))
}
