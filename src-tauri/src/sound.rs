//! Measuring sound: how loud it is, and what its wave looks like.

use crate::proc::{leash, quiet, tool, Ctx, Res, LOOKS};
use std::io::Read;
use std::path::Path;
use std::process::Stdio;

/// How many decibels bring this stretch to the usual loudness. Silence is left alone.
pub fn level(src: &Path, track: usize, start: f64, end: f64) -> f64 {
    let _in = LOOKS.enter(&Ctx::quiet());
    let out = quiet(tool("ffmpeg.exe")).args(["-hide_banner", "-nostats", "-nostdin", "-ss", &start.to_string(), "-t", &(end - start).to_string(), "-i"]).arg(src)
        .args(format!("-map 0:a:{track} -vn -af ebur128=framelog=quiet -f null -").split(' ')).output();
    let text = out.map(|o| String::from_utf8_lossy(&o.stderr).into_owned()).unwrap_or_default();
    let loud = text.rsplit("I:").next().and_then(|t| t.split_whitespace().next()?.parse::<f64>().ok()).unwrap_or(-70.0);
    if loud <= -60.0 { 0.0 } else { (-16.0 - loud).clamp(-20.0, 30.0) }
}

/// How loud each moment is, from 0 to 255. 255 is as loud as a file can be.
pub fn wave(src: &Path, track: usize, seconds: f64, ctx: &Ctx) -> Res<Vec<u8>> {
    let _in = LOOKS.enter(ctx)?;
    // Twenty moments a second, so a long file can still be looked at closely.
    let count = ((seconds * 20.0) as usize).clamp(1000, 24_000);
    const RATE: f64 = 16000.0;
    let mut child = quiet(tool("ffmpeg.exe")).args(["-hide_banner", "-loglevel", "error", "-nostdin", "-i"]).arg(src)
        .args(format!("-map 0:a:{track} -vn -ac 1 -ar {RATE} -f s16le pipe:1").split(' ')).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|e| e.to_string())?;
    let job = leash(&child);
    let mut loud = vec![0u16; count];
    let per = (seconds * RATE / count as f64).max(1.0);
    let (mut from, mut buf, mut at, mut odd) = (child.stdout.take().unwrap(), vec![0u8; 1 << 16], 0usize, 0usize);
    // A read can stop halfway through a number, so the leftover byte goes to the front of the next one.
    while let Ok(n @ 1..) = from.read(&mut buf[odd..]) {
        if let Err(e) = ctx.check() { drop(job); let _ = child.kill(); let _ = child.wait(); return Err(e); }
        let have = n + odd;
        for s in buf[..have].chunks_exact(2) {
            let slot = &mut loud[((at as f64 / per) as usize).min(count - 1)];
            *slot = (*slot).max(i16::from_le_bytes([s[0], s[1]]).unsigned_abs());
            at += 1;
        }
        odd = have % 2;
        if odd == 1 { buf[0] = buf[have - 1]; }
    }
    let _ = child.wait();
    if at == 0 { return Err("This file has no audio track.".into()); }
    // In decibels, the way ears hear it: 255 is full, 0 is 48 below that.
    Ok(loud.iter().map(|v| ((20.0 * (*v as f32 / 32768.0).max(1e-5).log10() + 48.0).clamp(0.0, 48.0) / 48.0 * 255.0) as u8).collect())
}
