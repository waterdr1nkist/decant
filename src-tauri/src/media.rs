//! Audio, video and subtitles, through ffmpeg.

use crate::proc::{ext, quiet, run, stem, tool, Ctx, Res, Staging, CANCELLED};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};

#[derive(Default, Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Info {
    pub duration: f64,
    pub width: u32,
    pub height: u32,
    pub fps: f64,
    pub video: String,
    pub audio: String,
    /// What each audio track is called, if it has a name.
    pub tracks: Vec<String>,
    /// Whether each of them has only one channel.
    #[serde(skip)]
    pub mono: Vec<bool>,
    /// What each of them is written in, and whether it has more than two channels.
    #[serde(skip)]
    pub audio_codecs: Vec<String>,
    #[serde(skip)]
    pub wide: Vec<bool>,
    pub audio_kbps: u32,
    /// Brighter and more colourful than ordinary video, as most new phones record it.
    pub hdr: bool,
    /// Which of the two HDR curves it uses: PQ, or HLG.
    #[serde(skip)]
    pub pq: bool,
    /// What the picture's colours are measured by, if the file says: true for HD's way, false for the older one.
    #[serde(skip)]
    pub hd: Option<bool>,
    /// More than two channels of sound.
    pub surround: bool,
    /// Album art.
    pub cover: bool,
}

impl Info {
    /// The audio tracks ffmpeg can read. Some phones add one of their own kind that nothing else understands.
    pub fn heard(&self) -> Vec<usize> { (0..self.audio_codecs.len()).filter(|i| !["none", "unknown", ""].contains(&self.audio_codecs[*i].as_str())).collect() }
    /// Whether its colours are HD's. A file that doesn't say is taken for that if it's as large as HD is, as players do. HDR becomes HD on the way in.
    pub fn modern(&self) -> bool { self.hdr || self.hd.unwrap_or(self.width.min(self.height) >= 720) }
    /// The ones that go into a smaller copy. Decant's own recordings start with a mix of all the others, so that's enough.
    /// Anywhere else, each may hold something the first one doesn't: a microphone, or another language.
    pub fn needed(&self) -> Vec<usize> {
        let all = self.heard();
        if all.len() > 1 && self.tracks.first().is_some_and(|t| t == "Mix") { vec![0] } else { all }
    }
}

fn capture(re: &str, text: &str) -> Option<String> {
    Regex::new(re).unwrap().captures(text).map(|c| c[1].to_string())
}

pub fn probe(path: &Path) -> Res<Info> {
    let out = quiet(tool("ffmpeg.exe")).args(["-hide_banner", "-i"]).arg(path).output()
        .map_err(|e| format!("Couldn't start ffmpeg: {e}"))?;
    let text = String::from_utf8_lossy(&out.stderr);
    let mut info = Info::default();
    if let Some(c) = Regex::new(r"Duration: (\d+):(\d+):([\d.]+)").unwrap().captures(&text) {
        let n = |i: usize| c[i].parse::<f64>().unwrap_or(0.0);
        info.duration = n(1) * 3600.0 + n(2) * 60.0 + n(3);
    }
    let mut naming = false;
    for line in text.lines() {
        if line.contains("Stream #") {
            naming = line.contains("Audio:");
            if naming {
                info.tracks.push(String::new());
                info.mono.push(line.contains(" mono") || line.contains(" 1 channels"));
                info.wide.push(["5.1", "6.1", "7.1", "5.0", "quad"].iter().any(|c| line.contains(c)));
                info.audio_codecs.push(capture(r"Audio: (\w+)", line).unwrap_or_default());
            }
        } else if let (true, Some(name), Some(last)) = (naming, capture(r"^\s+(?:handler_name|title)\s+: (.+)$", line), info.tracks.last_mut()) {
            // Most programs leave their own name here, or a word that means nothing.
            if last.is_empty() && !["SoundHandler", "Sound Media Handler", "SoundHandle"].contains(&name.trim()) && !name.contains("Handler") { *last = name.trim().into(); }
        }
        if line.contains("Video:") && line.contains("attached pic") {
            info.cover |= line.contains("mjpeg") || line.contains("png");
        } else if line.contains("Video:") && info.video.is_empty() {
            info.pq = line.contains("smpte2084");
            info.hdr = info.pq || line.contains("arib-std-b67");
            info.hd = if line.contains("bt709") { Some(true) } else { ["smpte170m", "bt470bg", "bt601"].iter().any(|c| line.contains(c)).then_some(false) };
            info.video = capture(r"Video: (\w+)", line).unwrap_or_default();
            if let Some(c) = Regex::new(r"\b(\d{2,5})x(\d{2,5})\b").unwrap().captures(line) {
                info.width = c[1].parse().unwrap_or(0);
                info.height = c[2].parse().unwrap_or(0);
            }
            info.fps = capture(r"([\d.]+) fps", line).and_then(|f| f.parse().ok()).unwrap_or(0.0);
        } else if line.contains("Audio:") && info.audio.is_empty() {
            info.surround = info.wide.last() == Some(&true);
            info.audio = info.audio_codecs.last().cloned().unwrap_or_default();
            info.audio_kbps = capture(r"(\d+) kb/s", line).and_then(|f| f.parse().ok()).unwrap_or(0);
        } else if let Some(turn) = capture(r"rotation of (-?[\d.]+)", line).and_then(|t| t.parse::<f64>().ok()) {
            if (turn.abs().round() as i64) % 180 == 90 {
                std::mem::swap(&mut info.width, &mut info.height);
            }
        }
    }
    if info.video.is_empty() && info.audio.is_empty() {
        return Err("This file has no readable audio or video.".into());
    }
    Ok(info)
}

/// Collects ffmpeg arguments that mix strings and paths.
#[derive(Clone, Default)]
pub struct Args(pub Vec<OsString>);
impl Args {
    pub fn s(mut self, line: &str) -> Self {
        self.0.extend(line.split_whitespace().map(OsString::from));
        self
    }
    /// One argument, kept whole even if it has spaces.
    pub fn one(mut self, v: impl Into<OsString>) -> Self {
        self.0.push(v.into());
        self
    }
    pub fn input(self, p: &Path) -> Self {
        self.s("-i").one(p)
    }
}

/// Runs ffmpeg; its progress fills the `from..to` part of the bar.
pub fn ffmpeg(args: Args, seconds: f64, ctx: &Ctx, label: &str, from: f32, to: f32) -> Res {
    let mut cmd = quiet(tool("ffmpeg.exe"));
    cmd.args("-hide_banner -nostdin -y -loglevel error -progress pipe:1 -nostats".split(' ')).args(args.0);
    let (mut at, mut speed) = (0.0, String::new());
    run(&mut cmd, ctx, |line| match line.split_once('=') {
        Some(("out_time_us", v)) => at = v.trim().parse::<f64>().unwrap_or(at * 1e6).max(0.0) / 1e6,
        Some(("speed", v)) => speed = v.trim().to_string(),
        Some(("progress", _)) => {
            let part = (seconds > 0.0).then(|| from + (to - from) * (at / seconds).min(1.0) as f32);
            let text = if speed.is_empty() || speed == "N/A" { label.to_string() } else { format!("{label} · {speed}") };
            ctx.progress(part, &text);
        }
        _ => {}
    })
    .map_err(|e| if e == CANCELLED { e } else { format!("This file couldn't be processed.\nFFmpeg: {e}") })
}

pub fn audio_args(target: &str) -> Option<&'static str> {
    Some(match target {
        "mp3" => "-c:a libmp3lame -q:a 2",
        "wav" => "-c:a pcm_s16le",
        "flac" => "-c:a flac",
        "m4a" | "aac" => "-c:a aac -b:a 192k",
        "ogg" => "-c:a libvorbis -q:a 6",
        "opus" => "-c:a libopus -b:a 160k",
        "wma" => "-c:a wmav2 -b:a 192k",
        "aiff" => "-c:a pcm_s16be",
        _ => return None,
    })
}

/// Goes at the end of a filter chain. Ordinary video can't hold HDR, and without this it comes out grey and washed out.
/// Everything up to about half of white stays as it was, and only what's brighter is squeezed in.
pub fn to_sdr(info: &Info) -> String {
    if !info.hdr { return String::new(); }
    let turn = match table(info.pq) {
        // zscale rather than scale at both ends: scale is a little quicker, but shifts the colours.
        Some(t) => format!("zscale=m=gbr:r=pc,format=gbrp10le,lut3d=file={},setparams=range=pc:color_primaries=bt709:color_trc=bt709:colorspace=gbr,zscale=m=bt709:r=tv", crate::edit::quoted(&t)),
        None => format!("{HDR},zscale=t=bt709:m=bt709:r=tv"),
    };
    format!(",{turn},sidedata=mode=delete,format=yuv420p")
}
const HDR: &str = "zscale=t=linear:npl=203,format=gbrpf32le,zscale=p=bt709,tonemap=mobius:param=0.5:peak=4.93:desat=0";

/// The HDR sum worked out once for 33 steps of each colour, which ffmpeg can look up faster than it can do the sum for every pixel.
/// It's made once and kept. If somebody clears it away, it's made again.
fn table(pq: bool) -> Option<PathBuf> {
    static MADE: Mutex<[Option<Option<PathBuf>>; 2]> = Mutex::new([None, None]);
    let mut made = MADE.lock().unwrap_or_else(|p| p.into_inner());
    let known = &mut made[usize::from(pq)];
    if known.as_ref().is_none_or(|k| k.as_ref().is_some_and(|t| !t.exists())) { *known = Some(table_in(&HOME.get().cloned().unwrap_or_else(|| std::env::temp_dir().join("Decant")), pq)); }
    known.clone().flatten()
}
static HOME: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
pub fn set_home(dir: PathBuf) { let _ = HOME.set(dir); }

pub fn table_in(dir: &Path, pq: bool) -> Option<PathBuf> {
    const N: usize = 33;
    let curve = if pq { "smpte2084" } else { "arib-std-b67" };
    let keep = dir.join(format!("hdr-{curve}-1.cube"));
    if keep.exists() { return Some(keep); }
    std::fs::create_dir_all(dir).ok()?;
    let work = tempfile::tempdir_in(dir).ok()?;
    let (from, to) = (work.path().join("in"), work.path().join("out.cube"));
    let step = |i: usize| ((i * 65535 + (N - 1) / 2) / (N - 1)) as u16;
    let every: Vec<u8> = (0..N * N * N).flat_map(|i| [step(i % N), step(i / N % N), step(i / N / N)]).flat_map(u16::to_le_bytes).collect();
    std::fs::write(&from, &every).ok()?;
    let out = quiet(tool("ffmpeg.exe")).args(["-v", "error", "-f", "rawvideo", "-pix_fmt", "rgb48le", "-s", &format!("{}x{N}", N * N), "-i"]).arg(&from)
        .args(["-vf", &format!("setparams=range=pc:color_primaries=bt2020:color_trc={curve}:colorspace=gbr,{HDR},zscale=t=bt709:r=pc,format=rgb48le"), "-f", "rawvideo", "-pix_fmt", "rgb48le", "-"]).output().ok()?.stdout;
    if out.len() != every.len() { return None; }
    let mut text = format!("LUT_3D_SIZE {N}\n");
    for c in out.chunks_exact(6) {
        let v = |i: usize| f32::from(u16::from_le_bytes([c[i], c[i + 1]])) / 65535.0;
        text += &format!("{:.6} {:.6} {:.6}\n", v(0), v(2), v(4));
    }
    std::fs::write(&to, text).ok()?;
    // Another Decant may be using it already, and then it's the same.
    if std::fs::rename(&to, &keep).is_err() && !keep.exists() { return None; }
    Some(keep)
}

/// Most codecs need even dimensions.
pub const EVEN: &str = "scale=trunc(iw/2)*2:trunc(ih/2)*2";

/// Asks ffmpeg for these audio tracks.
fn tracks(which: &[usize]) -> String { which.iter().map(|i| format!("-map 0:a:{i}")).collect::<Vec<_>>().join(" ") }

pub fn convert(src: &Path, target: &str, st: &Staging, ctx: &Ctx) -> Res<PathBuf> {
    let info = probe(src)?;
    let out = st.path(format!("{}.{target}", stem(src)));
    let input = Args::default().input(src);
    if let Some(codec) = audio_args(target) {
        if info.audio.is_empty() {
            return Err("This file has no audio track.".into());
        }
        // The cover is a picture inside the file. These formats have a place for it.
        let cover = if info.cover && ["mp3", "m4a", "flac"].contains(&target) { "-map 0:v:0 -c:v copy -disposition:v:0 attached_pic" } else { "-vn" };
        let input = input.s("-map 0:a:0").s(cover).s("-map_metadata 0").s(if target == "mp3" { "-id3v2_version 3" } else { "" });
        ffmpeg(input.s(codec).one(&out), info.duration, ctx, "Converting audio", 0.0, 1.0)?;
        return Ok(out);
    }
    if info.video.is_empty() {
        return Err("This file has no video track, so it can't be converted to video.".into());
    }
    if target == "gif" {
        let graph = format!("fps=15,scale='min(640,iw)':-2:flags=lanczos{},split[a][b];[a]palettegen=stats_mode=diff[p];[b][p]paletteuse=dither=bayer:bayer_scale=4", to_sdr(&info));
        ffmpeg(input.s("-an -filter_complex").one(graph).s("-loop 0").one(&out), info.duration, ctx, "Creating GIF", 0.0, 1.0)?;
        return Ok(out);
    }
    let heard = info.heard();
    let input = input.s("-map 0:v:0").s(&tracks(&heard));
    let mp4ish = target == "mp4" || target == "mov";
    let faststart = if mp4ish { "-movflags +faststart" } else { "" };
    if (mp4ish || target == "mkv") && ext(src) != "gif" {
        // If the streams already fit the new container, moving them over is instant and lossless.
        let fits = target == "mkv"
            || (["h264", "hevc", "av1"].contains(&info.video.as_str())
                && heard.iter().all(|i| ["aac", "mp3", "ac3", "eac3", "alac"].contains(&info.audio_codecs[*i].as_str())));
        if fits {
            let tag = if info.video == "hevc" && mp4ish { "-tag:v hvc1" } else { "" };
            match ffmpeg(input.clone().s("-c copy").s(tag).s(faststart).one(&out), info.duration, ctx, "Remuxing, no quality loss", 0.0, 1.0) {
                Err(e) if e != CANCELLED => {} // e.g. broken timestamps; the full encode copes
                done => return done.map(|_| out),
            }
        }
    }
    let codecs = match target {
        "webm" => "-c:v libvpx-vp9 -crf 31 -b:v 0 -row-mt 1 -cpu-used 4 -c:a libopus -b:a 128k",
        "avi" => "-c:v mpeg4 -q:v 3 -c:a libmp3lame -q:a 3",
        "wmv" => "-c:v wmv2 -b:v 6M -c:a wmav2 -b:a 192k",
        "mpg" => "-c:v mpeg2video -q:v 3 -c:a mp2 -b:a 192k",
        _ => "-c:v libx264 -crf 20 -preset medium -c:a aac -b:a 192k",
    };
    // MPEG-1/2 only allows a fixed list of frame rates.
    let rate = if target == "mpg" { "-r 30" } else { "" };
    ffmpeg(input.s("-vf").one(format!("{EVEN}{}", to_sdr(&info))).s("-pix_fmt yuv420p").s(rate).s(codecs).s(faststart).one(&out), info.duration, ctx, "Converting video", 0.0, 1.0)?;
    Ok(out)
}

pub fn convert_subtitle(src: &Path, target: &str, st: &Staging, ctx: &Ctx) -> Res<PathBuf> {
    let out = st.path(format!("{}.{target}", stem(src)));
    let made = if target == "txt" { st.path("cues.srt") } else { out.clone() };
    ffmpeg(Args::default().input(src).one(&made), 0.0, ctx, "Converting subtitles", 0.0, 1.0)?;
    if target == "txt" {
        let srt = std::fs::read_to_string(&made).map_err(|e| e.to_string())?.replace("\r\n", "\n");
        let tags = Regex::new(r"<[^>]+>|\{[^}]+\}").unwrap();
        let text: Vec<String> = srt.split("\n\n")
            .flat_map(|cue| cue.trim().lines().skip(2).map(|l| tags.replace_all(l, "").into_owned()).collect::<Vec<_>>())
            .collect();
        std::fs::write(&out, text.join("\r\n") + "\r\n").map_err(|e| e.to_string())?;
    }
    Ok(out)
}

/// The plain mono sound that speech recognition expects.
pub fn voice(src: &Path, track: usize, out: &Path, seconds: f64, ctx: &Ctx) -> Res {
    ffmpeg(Args::default().input(src).s(&format!("-map 0:a:{track} -vn -ac 1 -ar 16000 -c:a pcm_s16le")).one(out), seconds, ctx, "Reading audio", 0.0, 0.05)
}

/// Stills that the Rust image library can't read or write go through ffmpeg.
pub fn still(src: &Path, out: &Path, args: &str, ctx: &Ctx) -> Res {
    ffmpeg(Args::default().input(src).s(args).one(out), 0.0, ctx, "Converting image", 0.0, 1.0)
}

// ---------------------------------------------------------------- compression

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Compress {
    /// Aim for this size instead of a quality level.
    pub target_mb: Option<f64>,
    /// 0 (smallest) to 100 (best looking).
    pub quality: u32,
    pub hevc: bool,
    /// Cap on the short side, so portrait clips are treated like landscape ones.
    pub max_height: Option<u32>,
    pub gpu: bool,
}

#[derive(Serialize, Debug, Clone)]
pub struct Shrunk { pub output: Option<PathBuf>, pub before: u64, pub after: u64, pub note: String }

/// The kinds of graphics card that can encode video, best first. What they're called is part of each encoder's name.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Card { Nvidia, Amd, Intel }

impl Card {
    pub fn encoder(self, hevc: bool) -> String {
        format!("{}_{}", if hevc { "hevc" } else { "h264" }, match self { Card::Nvidia => "nvenc", Card::Amd => "amf", Card::Intel => "qsv" })
    }
    /// The one layout of pixels each of them takes.
    pub fn pixels(self) -> &'static str { if self == Card::Nvidia { "yuv420p" } else { "nv12" } }
    /// Looks like the processor's encoder does at this CRF.
    pub fn by_quality(self, crf: u32) -> String {
        match self {
            Card::Nvidia => format!("-preset p6 -rc vbr -cq {} -b:v 0", crf + 2),
            Card::Amd => format!("-quality quality -rc cqp -qp_i {} -qp_p {}", crf + 1, crf + 3),
            Card::Intel => format!("-preset slower -global_quality {}", crf + 2),
        }
    }
    pub fn by_size(self, kbps: u32) -> String {
        let how = match self { Card::Nvidia => "-preset p6 -rc vbr -multipass fullres", Card::Amd => "-quality quality -rc vbr_peak", Card::Intel => "-preset slower" };
        format!("{how} -b:v {kbps}k -maxrate {}k -bufsize {}k", kbps * 13 / 10, kbps * 2)
    }
}

/// The card this PC can really use, or None. An encoder being built in doesn't mean there's a card or a driver for it,
/// so each is tried once, at a size that none of them refuses.
pub fn card(hevc: bool) -> Option<Card> {
    static KNOWN: LazyLock<Mutex<HashMap<bool, Option<Card>>>> = LazyLock::new(Mutex::default);
    *KNOWN.lock().unwrap_or_else(|p| p.into_inner()).entry(hevc).or_insert_with(|| [Card::Nvidia, Card::Amd, Card::Intel].into_iter().find(|c| {
        quiet(tool("ffmpeg.exe")).args("-hide_banner -loglevel error -f lavfi -i color=black:s=1280x720:d=0.3 -pix_fmt".split(' ')).args([c.pixels(), "-c:v", &c.encoder(hevc)])
            .args(c.by_quality(24).split(' ')).args(["-f", "null", "-"]).output().is_ok_and(|o| o.status.success())
    }))
}

/// (video, audio) kbit/s that land just under `mb`. The second is for each audio track.
pub fn plan_bitrate(info: &Info, mb: f64) -> Res<(u32, u32)> {
    if info.duration <= 0.0 {
        return Err("Can't read this video's duration, so Target size won't work. Use Quality instead.".into());
    }
    let total = mb * 1_048_576.0 * 8.0 * 0.97 / info.duration / 1000.0;
    let (mut audio, many) = (0.0, info.needed().len().max(1) as f64);
    if !info.audio.is_empty() {
        let source = if info.audio_kbps > 0 { info.audio_kbps as f64 } else { 128.0 };
        audio = (total * if many > 1.0 { 0.2 / many } else { 0.12 }).min(128.0).min(source).max(32.0);
    }
    if total - audio * many < 60.0 {
        let floor = (60.0 + audio * many) * 1000.0 * info.duration / 8.0 / 0.97 / 1_048_576.0;
        return Err(format!("{mb} MB is too small for a video this long. Try at least {} MB.", floor.ceil().max(1.0)));
    }
    Ok(((total - audio * many) as u32, audio as u32))
}

/// Tries the graphics card first. If it gives up halfway (an old driver, or a game that needs it), the processor does it all again.
pub fn compress(src: &Path, opt: &Compress, st: &Staging, ctx: &Ctx) -> Res<Shrunk> {
    if let Some(c) = opt.gpu.then(|| card(opt.hevc)).flatten() {
        match compress_on(Some(c), src, opt, st, ctx) { Err(e) if e != CANCELLED => {} done => return done }
    }
    compress_on(None, src, opt, st, ctx)
}

fn compress_on(gpu: Option<Card>, src: &Path, opt: &Compress, st: &Staging, ctx: &Ctx) -> Res<Shrunk> {
    let before = std::fs::metadata(src).map_err(|e| e.to_string())?.len();
    let info = probe(src)?;
    if info.video.is_empty() {
        return Err("This file has no video track.".into());
    }
    let kept = |note: String| Shrunk { output: None, before, after: before, note };
    let limit = opt.target_mb.map(|mb| (mb * 1_048_576.0) as u64);
    if limit.is_some_and(|l| before <= l) {
        return Ok(kept(format!("Already under {} MB, so nothing was changed", opt.target_mb.unwrap())));
    }
    let encoder = gpu.map_or_else(|| if opt.hevc { "libx265" } else { "libx264" }.into(), |c| c.encoder(opt.hevc));
    let needed = info.needed();
    let stereo: String = needed.iter().enumerate().filter(|(_, i)| info.wide[**i]).map(|(at, _)| format!(" -ac:a:{at} 2")).collect();
    let out = st.path(format!("{} (smaller).mp4", stem(src)));

    let short = info.width.min(info.height);
    let scale = match opt.max_height {
        Some(h) if short > h && info.height <= info.width => format!("scale=-2:{h}:flags=lanczos"),
        Some(h) if short > h => format!("scale={h}:-2:flags=lanczos"),
        _ => EVEN.into(),
    };
    let base = Args::default().input(src).s("-map 0:v:0").s(&tracks(&needed)).s("-vf").one(scale + &to_sdr(&info))
        .s("-pix_fmt").s(gpu.map_or("yuv420p", Card::pixels)).s("-c:v").s(&encoder);
    // MP4 has another place for what a track is called than MKV, so the names are written again.
    let names = |a: Args| needed.iter().enumerate().filter(|(_, i)| needed.len() > 1 && !info.tracks[**i].is_empty()).fold(a, |a, (at, i)| a.s(&format!("-metadata:s:a:{at}")).one(format!("handler_name={}", info.tracks[*i])));
    let finish = |a: Args| names(a).s(if opt.hevc { "-tag:v hvc1" } else { "" }).s("-movflags +faststart").one(&out);
    let size = || std::fs::metadata(&out).map(|m| m.len()).map_err(|e| e.to_string());

    if let Some(limit) = limit {
        let (mut video, audio) = plan_bitrate(&info, opt.target_mb.unwrap())?;
        let sound = if audio > 0 && !needed.is_empty() { format!("-c:a aac -b:a {audio}k{stereo}") } else { "-an".into() };
        let mut tries = 0;
        loop {
            if let Some(c) = gpu {
                ffmpeg(finish(base.clone().s(&c.by_size(video)).s(&sound)), info.duration, ctx, "Compressing (GPU)", 0.0, 1.0)?;
            } else {
                let log = st.path("pass");
                let pass = |n: u8| {
                    let a = base.clone().s(&format!("-preset medium -b:v {video}k"));
                    if opt.hevc {
                        // x265 splits options on ':', which Windows paths contain, so escape it.
                        let stats = log.to_string_lossy().replace('\\', "/").replace(':', "\\:");
                        a.s("-x265-params").one(format!("log-level=error:pass={n}:stats={stats}"))
                    } else {
                        a.s(&format!("-pass {n} -passlogfile")).one(&log)
                    }
                };
                ffmpeg(pass(1).s("-an -f null NUL"), info.duration, ctx, "Pass 1 of 2, analysing", 0.0, 0.4)?;
                ffmpeg(finish(pass(2).s(&sound)), info.duration, ctx, "Pass 2 of 2, compressing", 0.4, 1.0)?;
            }
            let now = size()?;
            if now <= limit { break; }
            tries += 1;
            video = (video as f64 * limit as f64 / now as f64 * 0.95) as u32;
            if tries == 3 || video < 40 {
                return Err(format!("Couldn't fit this video into {} MB. Try a lower resolution or a larger size.", opt.target_mb.unwrap()));
            }
        }
    } else {
        // Quality 0..100 maps to CRF 36..18; x265 looks the same about 3 steps higher.
        let crf = 36 - (opt.quality.min(100) * 18 + 50) / 100 + if opt.hevc { 3 } else { 0 };
        let rate = if let Some(c) = gpu {
            c.by_quality(crf)
        } else if opt.hevc {
            format!("-preset medium -crf {crf} -x265-params log-level=error")
        } else {
            format!("-preset medium -crf {crf}")
        };
        let sound = if needed.is_empty() { String::new() } else { format!("-c:a aac -b:a 128k{stereo}") };
        let label = if gpu.is_some() { "Compressing (GPU)" } else { "Compressing" };
        ffmpeg(finish(base.s(&rate).s(&sound)), info.duration, ctx, label, 0.0, 1.0)?;
    }
    let after = size()?;
    if after >= before {
        return Ok(kept("Already well compressed. The new copy was bigger, so it wasn't kept".into()));
    }
    let note = format!("{}% smaller", (100.0 * (1.0 - after as f64 / before as f64)).round());
    Ok(Shrunk { output: Some(st.commit(&out)?), before, after, note })
}
