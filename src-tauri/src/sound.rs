//! Trimming, joining and levelling sound.

use crate::media::{self, Args};
use crate::proc::{quiet, stem, tool, Ctx, Res, Staging};
use serde::Deserialize;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Stdio;

#[derive(Deserialize, Clone, Debug)]
pub struct Piece {
    pub src: PathBuf,
    pub start: f64,
    pub end: f64,
    /// In decibels.
    pub gain: f64,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Mix {
    pub pieces: Vec<Piece>,
    pub fade_in: f64,
    pub fade_out: f64,
    /// Brings everything to the loudness streaming services use.
    pub even: bool,
    pub target: String,
}

pub fn make(m: &Mix, st: &Staging, ctx: &Ctx) -> Res<PathBuf> {
    let first = m.pieces.first().ok_or("Add an audio file first.")?;
    let codec = media::audio_args(&m.target).ok_or_else(|| format!("Can't save sound as {}.", m.target))?;
    let mut args = Args::default();
    let (mut graph, mut pads, mut total) = (String::new(), String::new(), 0.0);
    for (n, p) in m.pieces.iter().enumerate() {
        if media::probe(&p.src)?.audio.is_empty() { return Err(format!("{} has no audio track.", stem(&p.src))); }
        let long = p.end - p.start;
        if long < 0.05 { return Err("Nothing is left after trimming. Move the start or the end.".into()); }
        args = args.s(&format!("-ss {:.3} -t {long:.3}", p.start)).input(&p.src);
        graph += &format!("[{n}:a:0]aresample=48000:async=1:first_pts=0,aformat=sample_fmts=fltp:channel_layouts=stereo,volume={:.2}dB,apad,atrim=duration={long:.3},asetpts=PTS-STARTPTS[a{n}];", p.gain.clamp(-40.0, 20.0) + if m.even { level(p) } else { 0.0 });
        pads += &format!("[a{n}]");
        total += long;
    }
    graph += &format!("{pads}concat=n={}:v=0:a=1", m.pieces.len());
    if m.even { graph += ",acompressor=threshold=-22dB:ratio=3:attack=15:release=350:knee=6,loudnorm=I=-16:TP=-1.5:LRA=11,aresample=48000"; }
    let (rise, fall) = (m.fade_in.clamp(0.0, total), m.fade_out.clamp(0.0, total));
    if rise > 0.0 { graph += &format!(",afade=t=in:d={rise:.3}"); }
    if fall > 0.0 { graph += &format!(",afade=t=out:st={:.3}:d={fall:.3}", total - fall); }
    // Turning it up must never make it crackle.
    if m.pieces.iter().any(|p| p.gain > 0.0) && !m.even { graph += ",alimiter=limit=0.97:level=false"; }
    graph += "[out]";
    let what = if m.pieces.len() > 1 { "joined" } else { "edited" };
    let out = st.path(format!("{} ({what}).{}", stem(&first.src), m.target));
    let args = args.s("-filter_complex").one(graph).s("-map [out] -vn").s(codec).one(&out);
    media::ffmpeg(args, total, ctx, "Exporting audio", 0.0, 1.0)?;
    Ok(out)
}

/// How many decibels bring this piece to the same loudness as the others. Silence is left alone.
fn level(p: &Piece) -> f64 {
    let out = quiet(tool("ffmpeg.exe")).args(["-hide_banner", "-nostats", "-nostdin", "-ss", &p.start.to_string(), "-t", &(p.end - p.start).to_string(), "-i"]).arg(&p.src)
        .args("-map 0:a:0 -vn -af ebur128=framelog=quiet -f null -".split(' ')).output();
    let text = out.map(|o| String::from_utf8_lossy(&o.stderr).into_owned()).unwrap_or_default();
    let loud = text.rsplit("I:").next().and_then(|t| t.split_whitespace().next()?.parse::<f64>().ok()).unwrap_or(-70.0);
    if loud <= -60.0 { 0.0 } else { (-16.0 - loud).clamp(-20.0, 30.0) }
}

/// How loud each of a thousand moments is, from 0 to 255.
pub fn wave(src: &Path, seconds: f64) -> Res<Vec<u8>> {
    const N: usize = 1000;
    const RATE: f64 = 4000.0;
    let mut child = quiet(tool("ffmpeg.exe")).args(["-hide_banner", "-loglevel", "error", "-nostdin", "-i"]).arg(src)
        .args(format!("-map 0:a:0 -vn -ac 1 -ar {RATE} -f s16le pipe:1").split(' ')).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|e| e.to_string())?;
    let mut loud = [0u16; N];
    let per = (seconds * RATE / N as f64).max(1.0);
    let (mut from, mut buf, mut at, mut odd) = (child.stdout.take().unwrap(), vec![0u8; 1 << 16], 0usize, 0usize);
    // A read can stop halfway through a number, so the leftover byte goes to the front of the next one.
    while let Ok(n @ 1..) = from.read(&mut buf[odd..]) {
        let have = n + odd;
        for s in buf[..have].chunks_exact(2) {
            let slot = &mut loud[((at as f64 / per) as usize).min(N - 1)];
            *slot = (*slot).max(i16::from_le_bytes([s[0], s[1]]).unsigned_abs());
            at += 1;
        }
        odd = have % 2;
        if odd == 1 { buf[0] = buf[have - 1]; }
    }
    let _ = child.wait();
    if at == 0 { return Err("This file has no audio track.".into()); }
    let top = loud.iter().copied().max().unwrap().max(300) as f32;
    // Quiet parts are lifted a little, the way ears hear them.
    Ok(loud.iter().map(|v| ((*v as f32 / top).powf(0.7) * 255.0) as u8).collect())
}
