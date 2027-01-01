//! Cleans up a voice: takes the fan, the hiss and the traffic out from behind it. A learned tool (DeepFilterNet) does that well, and is downloaded
//! when somebody asks for it. Without it ffmpeg does what it can: everything under a voice goes, and steady noise is turned down.
//!
//! The learned one wants a whole file and keeps all of it in memory, so it gets a minute at a time. Each minute starts a second early, for it to get
//! used to the noise, and goes on a little longer, to fade into the next one.

use crate::media::{self, Args};
use crate::proc::{beside_tools, run, Ctx, Res, Staging, CANCELLED};
use crate::vocals::{Hear, Keep};
use crate::{addons, edit};
use std::io::{BufWriter, Write};
use std::path::Path;

const MODEL: &str = "voice-denoise";
const LABEL: &str = "Cleaning up voices";

/// The only rate the tool works at.
const RATE: usize = 48_000;
const LONG: usize = 60 * RATE;
const EARLY: usize = RATE;
const FADE: usize = RATE / 10;
/// What's sent after the part that counts. The tool keeps the last few hundredths of a second of everything to itself.
const LATE: usize = FADE + RATE / 10;

/// How far noise may be turned down, in decibels. At full strength there's no limit.
fn limit(strength: u8) -> u32 { if strength >= 100 { 100 } else { 6 + u32::from(strength) * 34 / 100 } }

/// What ffmpeg does instead. Voices have nothing under 80 Hz, where most of a room's rumble is.
pub fn basic(strength: u8) -> String {
    let s = f64::from(strength.min(100)) / 100.0;
    format!("highpass=f=80,afftdn=nr={:.1}:nf={:.1}:tn=1", 6.0 + 24.0 * s, -50.0 + 20.0 * s)
}

/// Writes a track with a cleaner voice, as a FLAC.
pub fn clean(src: &Path, track: usize, strength: u8, learned: bool, to: &Path, ctx: &Ctx) -> Res {
    ctx.progress(None, LABEL);
    let info = media::probe(src)?;
    if track >= info.tracks.len().max(1) || info.audio.is_empty() { return Err(crate::vocals::NONE.into()) }
    if !learned {
        let part = to.with_extension("part");
        let args = Args::default().input(src).s(&format!("-map 0:a:{track} -vn -af aresample={RATE}:async=1:first_pts=0,{} -ac 2 -c:a flac -compression_level 3 -sample_fmt s16 -f flac", basic(strength))).one(&part);
        return media::ffmpeg(args, info.duration, ctx, LABEL, 0.0, 1.0).and_then(|()| std::fs::rename(&part, to).map_err(|e| e.to_string())).inspect_err(|_| { let _ = std::fs::remove_file(&part); });
    }
    let tool = addons::need(MODEL, ctx)?;
    ctx.progress(0.0, LABEL);
    let st = Staging::new(&edit::home())?;
    let (given, made) = (st.path("sound.wav"), st.path("clean"));
    let out = made.join("sound.wav");
    let (mut from, mut into) = (Hear::new(src, track, RATE)?, Keep::new(to, RATE)?);
    let mut done = 0;
    let heard = pieces(|s| from.next(s), |sound| {
        ctx.check()?;
        write(&given, sound).map_err(|e| format!("Can't save to {}: {e}", edit::home().display()))?;
        run(beside_tools(&tool).args(["-D", "-a", &limit(strength).to_string(), "-o"]).arg(&made).arg(&given), ctx, |_| {})
            .map_err(|e| if e == CANCELLED { e } else { format!("The AI voice cleaner stopped: {e}") })?;
        read(&out, sound.len())
    }, |sound| {
        into.add(sound.iter().copied())?;
        done += sound.len();
        ctx.progress((done as f64 / RATE as f64 / info.duration.max(0.1)) as f32, LABEL);
        ctx.check()
    })?;
    if heard == 0 { return Err(from.why()) }
    into.done()
}

/// Goes through sound of any length a piece at a time, and gives exactly as much as there was.
fn pieces(mut next: impl FnMut(&mut [[f32; 2]]) -> Res<usize>, mut clean: impl FnMut(&[[f32; 2]]) -> Res<Vec<[f32; 2]>>, mut give: impl FnMut(&[[f32; 2]]) -> Res) -> Res<usize> {
    // The first one starts in silence.
    let mut sound = vec![[0.0f32; 2]; EARLY + LONG + LATE];
    let mut heard = next(&mut sound[EARLY..])?;
    let (mut left, mut tail) = (heard, None::<Vec<[f32; 2]>>);
    let mut more = heard == LONG + LATE;
    while left > 0 {
        // No longer than what's there, so a short clip doesn't take as long as a minute.
        let mut out = clean(&sound[..EARLY + left.min(LONG) + LATE])?;
        if let Some(t) = tail.take() {
            for (i, (o, t)) in out[EARLY..].iter_mut().zip(&t).enumerate() { let k = (i as f32 + 0.5) / FADE as f32; for c in 0..2 { o[c] = t[c] * (1.0 - k) + o[c] * k; } }
        }
        let n = left.min(LONG);
        give(&out[EARLY..EARLY + n])?;
        left -= n;
        tail = Some(out[EARLY + n..EARLY + n + FADE].to_vec());
        sound.copy_within(LONG.., 0);
        let fresh = &mut sound[EARLY + LATE..];
        if more { let got = next(fresh)?; heard += got; left += got; more = got == LONG; } else { fresh.fill([0.0; 2]); }
    }
    Ok(heard)
}

/// A plain 16-bit WAV. One channel if both are the same, which is half the work.
fn write(to: &Path, sound: &[[f32; 2]]) -> std::io::Result<()> {
    let sides: u16 = if sound.iter().all(|s| s[0] == s[1]) { 1 } else { 2 };
    let mut f = BufWriter::new(std::fs::File::create(to)?);
    let (bytes, rate) = (sound.len() as u32 * 2 * u32::from(sides), RATE as u32);
    f.write_all(b"RIFF")?;
    f.write_all(&(36 + bytes).to_le_bytes())?;
    f.write_all(b"WAVEfmt \x10\0\0\0\x01\0")?;
    f.write_all(&sides.to_le_bytes())?;
    f.write_all(&rate.to_le_bytes())?;
    f.write_all(&(rate * 2 * u32::from(sides)).to_le_bytes())?;
    f.write_all(&(2 * sides).to_le_bytes())?;
    f.write_all(b"\x10\0data")?;
    f.write_all(&bytes.to_le_bytes())?;
    for s in sound { for v in &s[..sides as usize] { f.write_all(&((v.clamp(-1.0, 1.0) * 32767.0).round() as i16).to_le_bytes())?; } }
    f.flush()
}
/// Reads one back as it was made, with silence at the end if it's shorter than `want`.
fn read(from: &Path, want: usize) -> Res<Vec<[f32; 2]>> {
    const ODD: &str = "The AI voice cleaner gave back something that isn't sound. Repair it in Settings, under Add-ons.";
    let b = std::fs::read(from).map_err(|_| ODD)?;
    let two = |at: usize| b.get(at..at + 2).map(|v| u16::from_le_bytes([v[0], v[1]]));
    if b.get(..4) != Some(b"RIFF") || b.get(8..12) != Some(b"WAVE") { return Err(ODD.into()) }
    let (mut at, mut sides) = (12, 0);
    while let Some(head) = b.get(at..at + 8) {
        let long = u32::from_le_bytes([head[4], head[5], head[6], head[7]]) as usize;
        let body = at + 8;
        match &head[..4] {
            b"fmt " => { if two(body + 14) != Some(16) { return Err(ODD.into()) } sides = usize::from(two(body + 2).unwrap_or(0)); }
            b"data" if matches!(sides, 1 | 2) => {
                let one = |v: &[u8]| f32::from(i16::from_le_bytes([v[0], v[1]])) / 32767.0;
                let mut out: Vec<_> = b[body..b.len().min(body.saturating_add(long))].chunks_exact(2 * sides).take(want).map(|s| [one(s), one(&s[2 * (sides - 1)..])]).collect();
                out.resize(want, [0.0; 2]);
                return Ok(out)
            }
            _ => {}
        }
        at = body.saturating_add(long).saturating_add(long % 2);
    }
    Err(ODD.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::proc::{quiet, tool};
    use std::path::PathBuf;

    #[test]
    fn strength_goes_from_gentle_to_all_of_it() {
        assert_eq!([0, 50, 99, 100, 255].map(limit), [6, 23, 39, 100, 100]);
        assert_eq!(basic(0), "highpass=f=80,afftdn=nr=6.0:nf=-50.0:tn=1");
        assert_eq!(basic(80), "highpass=f=80,afftdn=nr=25.2:nf=-34.0:tn=1");
        assert_eq!(basic(100), basic(200));
    }
    /// With a tool that changes nothing, and loses the end of everything it's given as the real one does, what comes out is what went in.
    #[test]
    fn nothing_is_lost_between_minutes() {
        for long in [1, 1000, LONG, LONG + LATE - 1, LONG + LATE, LONG + LATE + 1, 2 * LONG + LATE, 2 * LONG + 12_345] {
            let sample = |i: usize| [(i % 977) as f32 / 977.0, (i % 1009) as f32 / 1009.0];
            let (mut at, mut given, mut went) = (0, 0, 0usize);
            let heard = pieces(|s| { let n = s.len().min(long - at); for (i, v) in s.iter_mut().enumerate() { *v = if i < n { sample(at + i) } else { [0.0; 2] }; } at += n; Ok(n) },
                |s| { given += s.len(); let mut o = s.to_vec(); let end = o.len() - 1440; o[end..].fill([0.0; 2]); Ok(o) },
                |s| { for v in s { let w = sample(went); assert!((v[0] - w[0]).abs() < 1e-5 && (v[1] - w[1]).abs() < 1e-5, "{long}: {went}"); went += 1; } Ok(()) }).unwrap();
            assert_eq!((heard, went), (long, long));
            assert!(given <= long + (long / LONG + 1) * (EARLY + LATE), "{long}: {given}");
        }
        assert_eq!(pieces(|_| Ok(0), |_| panic!(), |_| panic!()).unwrap(), 0);
    }
    #[test]
    fn sound_survives_the_trip() {
        let d = tempfile::tempdir().unwrap();
        let at = d.path().join("a.wav");
        for s in [vec![[0.5, -0.25], [1.0, -1.0], [2.0, 0.0]], vec![[0.25, 0.25], [-0.5, -0.5]]] {
            write(&at, &s).unwrap();
            let got = read(&at, s.len() + 1).unwrap();
            assert!(got.iter().zip(s.iter().chain([&[0.0; 2]])).all(|(a, b)| (0..2).all(|c| (a[c] - b[c].clamp(-1.0, 1.0)).abs() < 1e-4)), "{got:?}");
        }
        assert_eq!(std::fs::metadata(&at).unwrap().len(), 44 + 2 * 2, "one channel is enough when both are the same");
        for bad in [&b""[..], b"RIFF", b"RIFF\0\0\0\0WAVEdata\xff\xff\xff\xff", b"<html>nothing here</html>"] { std::fs::write(&at, bad).unwrap(); assert!(read(&at, 1).is_err()); }
        assert!(read(&d.path().join("gone.wav"), 1).is_err());
    }
    /// How loud the quiet between words is, in decibels: the quietest tenth of a second.
    fn floor(f: &Path) -> f64 {
        let mut h = Hear::new(f, 0, RATE).unwrap();
        let (mut s, mut low) = (vec![[0.0f32; 2]; RATE / 10], f64::MAX);
        while h.next(&mut s).unwrap() == s.len() { low = low.min(s.iter().map(|v| f64::from(v[0] * v[0])).sum::<f64>() / s.len() as f64); }
        10.0 * (low + 1e-12).log10()
    }
    /// A tone that comes and goes over a steady hiss.
    fn hissy(d: &Path) -> PathBuf {
        let at = d.join("a.wav");
        assert!(quiet(tool("ffmpeg.exe")).args("-v error -f lavfi -i sine=330:d=6:r=48000,volume='if(lt(mod(t,2),1),0.5,0)':eval=frame -f lavfi -i anoisesrc=color=white:amplitude=0.02:r=48000:d=6:seed=7 -filter_complex [0][1]amix=inputs=2:normalize=0 -c:a pcm_s16le".split(' ')).arg(&at).status().unwrap().success());
        at
    }
    #[test]
    fn hiss_is_turned_down_without_the_add_on() {
        let d = tempfile::tempdir().unwrap();
        let (src, out) = (hissy(d.path()), d.path().join("b.flac"));
        clean(&src, 0, 80, false, &out, &Ctx::silent()).unwrap();
        let (was, now) = (floor(&src), floor(&out));
        assert!(was - now > 6.0, "{was:.1} dB, then {now:.1}");
        assert!((media::probe(&out).unwrap().duration - 6.0).abs() < 0.05);
        assert!(!out.with_extension("part").exists());
    }
    /// DECANT_CLEANER is a folder with the tool, and DECANT_TALK a voice with noise behind it.
    #[test]
    #[ignore = "needs the add-on"]
    fn a_voice_is_cleaned() {
        let var = |v: &str| PathBuf::from(std::env::var_os(v).unwrap());
        addons::stand_in(MODEL, var("DECANT_CLEANER"));
        let d = tempfile::tempdir().unwrap();
        let src = var("DECANT_TALK");
        println!("as it came: {:.1} dB, {:.3} s", floor(&src), media::probe(&src).unwrap().duration);
        for (strength, learned) in [(100, true), (50, true), (80, false)] {
            let out = d.path().join("out.flac");
            let start = std::time::Instant::now();
            clean(&src, 0, strength, learned, &out, &Ctx::silent()).unwrap();
            println!("{strength} learned {learned}: {:.1} dB, {:.3} s long, took {:.1} s", floor(&out), media::probe(&out).unwrap().duration, start.elapsed().as_secs_f64());
            assert!((media::probe(&src).unwrap().duration - media::probe(&out).unwrap().duration).abs() < 0.01);
            assert!(floor(&out) < floor(&src) - 6.0);
            if learned { println!("it's {} samples late", late(&src, &out)); assert_eq!(late(&src, &out), 0); }
            std::fs::remove_file(&out).unwrap();
        }
    }
    /// By how many samples one file is behind another, from -600 to 600.
    fn late(a: &Path, b: &Path) -> i64 {
        let take = |f: &Path| { let mut s = vec![[0.0f32; 2]; 4 * RATE]; Hear::new(f, 0, RATE).unwrap().next(&mut s).unwrap(); s };
        let (a, b) = (take(a), take(b));
        (-600i64..=600).max_by(|x, y| {
            let like = |by: i64| (1000..a.len() - 1000).step_by(3).map(|i| f64::from(a[i][0]) * f64::from(b[(i as i64 + by) as usize][0])).sum::<f64>();
            like(*x).total_cmp(&like(*y))
        }).unwrap()
    }
}
