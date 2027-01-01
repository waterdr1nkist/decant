//! What two add-ons do with pictures: draw them larger (Real-ESRGAN), and draw the ones in between, for slow motion (RIFE).
//!
//! Both are programs of their own that run on the graphics card. Each run ends with the program, so nothing of it stays on the card. They take
//! folders of pictures, so a video is taken apart, done a batch at a time and put back together. A batch is only on the drive while it's worked on.

use crate::edit::{Enlarge, How};
use crate::media::{self, Args, Info};
use crate::proc::{beside_tools, run_hearing, Ctx, Gate, Res, CANCELLED};
use crate::{addons, net};
use image::imageops::FilterType;
use image::{DynamicImage, ImageFormat};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

const LARGER: &str = "upscaler";
const BETWEEN: &str = "slowmo-ai";
const UPSCALING: &str = "Upscaling";
const DRAWING: &str = "Drawing the frames in between";

/// Two at once would fight over the card's memory.
static CARD: Gate = Gate::new(1);

/// More than this takes longer than anybody waits, and more room than most drives have to spare.
pub const LONGEST: f64 = 120.0;
/// A video is never made larger than 4K, which is as large as most players and graphics cards go.
pub const WIDEST: u32 = 3840;
const FULL: &str = "This video is 4K already, so there's nothing to upscale.";
/// In millions of pixels. The tool always makes photos four times as wide, and that has to fit in memory.
const PHOTO: u32 = 13;

/// Whether there's a graphics card that can run these: one with Vulkan, and not Windows' own stand-in for one.
pub fn graphics() -> bool {
    use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIFactory1};
    static KNOWN: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *KNOWN.get_or_init(|| {
        let root = std::env::var_os("SystemRoot").map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from);
        root.join(r"System32\vulkan-1.dll").exists() && unsafe { CreateDXGIFactory1::<IDXGIFactory1>() }.is_ok_and(|f| (0..).map_while(|n| unsafe { f.EnumAdapters1(n) }.ok()).any(|a| unsafe { a.GetDesc1() }.is_ok_and(|d| d.VendorId != 0x1414)))
    })
}

/// One of the tools, in the folder above its own. It tells what kind of model it has from the folder's name, and reads that the way it's given.
fn program(id: &str, ctx: &Ctx) -> Res<(Command, String)> {
    let exe = addons::need(id, ctx)?;
    let (home, name) = exe.parent().and_then(|d| Some((d.parent()?, d.file_name()?.to_string_lossy().into_owned()))).ok_or("This add-on isn't installed.")?;
    let mut c = beside_tools(&exe);
    c.current_dir(home);
    Ok((c, name))
}
/// What went wrong, in words that help.
fn trouble(e: String, name: &str) -> String {
    if e == CANCELLED { return e }
    let low = e.to_lowercase();
    if low.contains("invalid gpu") || low.contains("no vulkan device") || low.contains("vkcreateinstance") { return format!("{name} needs a graphics card with Vulkan, and none was found. Use the basic method instead.") }
    if low.contains("vkallocatememory") || low.contains("vkqueuesubmit") || low.contains("out of memory") { return format!("The graphics card ran out of memory. Close any games, or use the basic method instead.") }
    format!("{name} stopped: {e}")
}

/// "12.34%", as the upscaler counts.
fn percent(line: &str) -> Option<f32> { line.strip_suffix('%')?.trim().parse::<f32>().ok().filter(|p| (0.0..=100.0).contains(p)).map(|p| p / 100.0) }

fn larger(input: &Path, out: &Path, model: &str, times: u32, ctx: &Ctx, hear: impl FnMut(&str) -> bool + Send + 'static) -> Res {
    let (mut c, home) = program(LARGER, ctx)?;
    let _in = CARD.enter(ctx)?;
    c.args(["-m", &home, "-n", model, "-s", &times.to_string(), "-f", if out.extension().is_some() { "png" } else { "jpg" }]).arg("-i").arg(input).arg("-o").arg(out);
    run_hearing(&mut c, ctx, hear).map_err(|e| trouble(e, "The AI upscaler"))
}

/// A photo two or four times as wide and as high, with its detail drawn anew. See-through parts stay that way.
pub fn photo(image: &DynamicImage, times: u32, work: &Path, ctx: &Ctx) -> Res<DynamicImage> {
    let (w, h) = (image.width(), image.height());
    if u64::from(w) * u64::from(h) > u64::from(PHOTO) * 1_000_000 { return Err(format!("This photo is large already. AI upscaling works on photos of up to {PHOTO} megapixels.")) }
    net::fits(work, u64::from(w) * u64::from(h) * 16 * 4)?;
    let (input, out) = (work.join("small.png"), work.join("large.png"));
    let plain = if image.color().has_alpha() { DynamicImage::from(image.to_rgba8()) } else { image.to_rgb8().into() };
    plain.save_with_format(&input, ImageFormat::Png).map_err(|e| e.to_string())?;
    ctx.progress(None, UPSCALING);
    let tell = ctx.clone();
    larger(&input, &out, "realesrgan-x4plus", 4, ctx, move |l| percent(l).inspect(|p| tell.progress(*p, UPSCALING)).is_some())?;
    let mut big = image::ImageReader::open(&out).map_err(|e| e.to_string())?;
    big.no_limits();
    let big = big.decode().map_err(|_| "The AI upscaler stopped: nothing was made.")?;
    let _ = (std::fs::remove_file(&input), std::fs::remove_file(&out));
    Ok(if times >= 4 { big } else { big.resize_exact(w * times, h * times, FilterType::Lanczos3) })
}

/// The same without the add-on: stretched, and no sharper than it was.
pub fn stretched(image: &DynamicImage, times: u32) -> Res<DynamicImage> {
    let (w, h) = (image.width().saturating_mul(times), image.height().saturating_mul(times));
    if u64::from(w) * u64::from(h) > u64::from(PHOTO) * 16_000_000 { return Err("This photo would become too large. Crop it, or choose a smaller size.".into()) }
    Ok(image.resize_exact(w, h, FilterType::Lanczos3))
}

/// The size a video has after it's made `times` as wide, and how many times that really is: never beyond 4K.
pub fn grown(w: u32, h: u32, times: u32) -> (u32, u32, f64) {
    let k = f64::from(times).min(f64::from(WIDEST) / f64::from(w.max(h).max(1))).max(1.0);
    let even = |v: u32| ((f64::from(v) * k / 2.0).round() as u32 * 2).max(2);
    (even(w), even(h), k)
}

/// Part of a video's picture. It's used instead of the original, from its start.
pub struct Take<'a> { pub src: &'a Path, pub start: f64, pub end: f64, /** Width, height, left and top. */ pub crop: Option<(u32, u32, u32, u32)> }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum What { /** Two or four times as wide. */ Larger(u32), /** This many pictures for every one there was. */ Between(u32) }

/// Pictures in one go. Starting a tool takes about half a second, and a batch has to fit on the drive.
const BATCH: usize = 96;

/// Draws a video's pictures larger, or the ones in between, and puts them back together without sound. `crf` is how closely it's kept: lower is closer.
pub fn video(t: &Take, what: What, crf: u32, gpu: bool, work: &Path, out: &Path, ctx: &Ctx) -> Res {
    let (label, name, id) = match what { What::Larger(_) => (UPSCALING, "The AI upscaler", LARGER), What::Between(_) => (DRAWING, "Smooth slow motion", BETWEEN) };
    let info = media::probe(t.src)?;
    if info.video.is_empty() { return Err("This file has no video track.".into()) }
    let long = t.end.min(if info.duration > 0.0 { info.duration } else { f64::MAX }) - t.start;
    if long > LONGEST + 0.5 { return Err(format!("{name} works on up to {} minutes of video at a time. Trim it first.", LONGEST as u32 / 60)) }
    let (w, h, x, y) = t.crop.unwrap_or_else(|| crate::video::cut(&info, None));
    let (bw, bh, k) = match what { What::Larger(n) => grown(w, h, n), What::Between(_) => (w, h, 1.0) };
    if matches!(what, What::Larger(_)) && k < 1.05 { return Err(FULL.into()) }
    addons::need(id, ctx)?;
    ctx.progress(0.0, label);
    let fps = if info.fps > 0.0 { info.fps.min(120.0) } else { 30.0 };
    let many = match what { What::Between(n) => n.clamp(2, 8) as usize, What::Larger(_) => 1 };
    let (frames, small, big) = ((long * fps).ceil() as u64, u64::from(w) * u64::from(h), u64::from(bw) * u64::from(bh));
    net::fits(work, frames * small / 2 + (BATCH * many) as u64 * big / 2 + frames * many as u64 * big / 16)?;

    // ---- taken apart
    let (all, now, new) = (work.join("all"), work.join("now"), work.join("new"));
    for d in [&all, &now, &new] { std::fs::create_dir_all(d).map_err(|e| e.to_string())?; }
    let args = Args::default().s(&format!("-ss {:.4} -t {long:.4}", t.start)).input(t.src).s("-map 0:v:0 -vf").one(format!("crop={w}:{h}:{x}:{y}{},setsar=1,fps={fps},format=yuvj444p", media::to_sdr(&info))).s("-q:v 2 -f image2").one(all.join("%08d.jpg"));
    media::ffmpeg(args, long, ctx, label, 0.0, 0.05)?;
    let count = std::fs::read_dir(&all).map_err(|e| e.to_string())?.count();
    if count == 0 { return Err("Couldn't read a frame from this video.".into()) }

    // ---- a batch at a time
    let file = |n: usize| format!("{n:08}.jpg");
    let shown = format!("setparams=range=pc:colorspace={0},scale={bw}:{bh}:flags=lanczos:in_range=pc:out_range=tv:in_color_matrix={1}:out_color_matrix={1},format=yuv420p,setparams=range=tv:colorspace={0}:color_primaries={0}:color_trc={0}", tags(&info), matrix(&info));
    let codec = codec(gpu, crf);
    let (mut list, mut from, mut part) = (String::new(), 0, 0);
    while from < count {
        ctx.check()?;
        let n = BATCH.min(count - from);
        // One more than it's for, so the pictures between this batch and the next are drawn too.
        let extra = usize::from(many > 1 && from + n < count);
        for i in from + 1..=from + n { std::fs::rename(all.join(file(i)), now.join(file(i))).map_err(|e| e.to_string())?; }
        if extra > 0 { std::fs::copy(all.join(file(from + n + 1)), now.join(file(from + n + 1))).map_err(|e| e.to_string())?; }
        let (due, before) = ((n + extra) * many, from);
        {
            let _counting = Counting::new(&new, ctx, move |made| 0.05 + 0.93 * (before as f32 + (made as f32 / due as f32).min(1.0) * n as f32) / count as f32, label);
            match what {
                What::Larger(_) => larger(&now, &new, "realesr-animevideov3", if k <= 2.0 { 2 } else { 4 }, ctx, |l| percent(l).is_some())?,
                What::Between(_) => {
                    let (mut c, home) = program(BETWEEN, ctx)?;
                    let _in = CARD.enter(ctx)?;
                    c.args(["-m", &home, "-n", &due.to_string(), "-f", "%08d.jpg"]).arg("-i").arg(&now).arg("-o").arg(&new);
                    // It can do without a card, slowly.
                    if !graphics() { c.args(["-g", "-1"]); }
                    run_hearing(&mut c, ctx, |_| false).map_err(|e| trouble(e, name))?;
                }
            }
        }
        // The one that's only there for what comes before it is left out again.
        let first = if many > 1 { 1 } else { from + 1 };
        let seg = work.join(format!("part{part}.mp4"));
        let encode = |codec: &str| media::ffmpeg(Args::default().s(&format!("-framerate {} -start_number {first}", fps * many as f64)).input(&new.join("%08d.jpg")).s(&format!("-frames:v {}", n * many)).s("-vf").one(shown.clone()).s(codec).one(&seg), 0.0, &ctx.hushed(), label, 0.0, 1.0);
        match encode(&codec) { Err(e) if e != CANCELLED && gpu => encode(&self::codec(false, crf))?, done => done? }
        list += &format!("file 'part{part}.mp4'\n");
        for d in [&now, &new] { for f in std::fs::read_dir(d).into_iter().flatten().flatten() { let _ = std::fs::remove_file(f.path()); } }
        (from, part) = (from + n, part + 1);
    }

    // ---- and back together
    let all_of = work.join("parts.txt");
    std::fs::write(&all_of, list).map_err(|e| e.to_string())?;
    media::ffmpeg(Args::default().s("-f concat -safe 0").input(&all_of).s("-c copy").one(out), 0.0, &ctx.hushed(), label, 0.0, 1.0)?;
    for n in 0..part { let _ = std::fs::remove_file(work.join(format!("part{n}.mp4"))); }
    for d in [&all, &now, &new] { let _ = std::fs::remove_dir_all(d); }
    ctx.progress(1.0, label);
    Ok(())
}
/// The same colours go in and come out, whatever they're said to be. Only what they're called has to be right afterwards.
fn tags(i: &Info) -> &'static str { if i.modern() { "bt709" } else { "smpte170m" } }
fn matrix(i: &Info) -> &'static str { if i.modern() { "bt709" } else { "bt601" } }
fn codec(gpu: bool, crf: u32) -> String {
    match gpu.then(|| media::card(false)).flatten() {
        Some(c) => format!("-pix_fmt {} -c:v {} {} -an", c.pixels(), c.encoder(false), c.by_quality(crf)),
        None => format!("-pix_fmt yuv420p -c:v libx264 -preset fast -crf {crf} -an"),
    }
}

/// Says how far a tool has come from how many pictures it has made, since one of them never says.
struct Counting(Arc<AtomicBool>, Option<std::thread::JoinHandle<()>>);
impl Counting {
    fn new(dir: &Path, ctx: &Ctx, far: impl Fn(usize) -> f32 + Send + 'static, label: &'static str) -> Self {
        let (done, dir, ctx) = (Arc::new(AtomicBool::new(false)), dir.to_path_buf(), ctx.clone());
        let stop = done.clone();
        Counting(done, Some(std::thread::spawn(move || while !stop.load(Ordering::Relaxed) {
            ctx.progress(far(std::fs::read_dir(&dir).map_or(0, |d| d.count())), label);
            std::thread::sleep(std::time::Duration::from_millis(250));
        })))
    }
}
impl Drop for Counting { fn drop(&mut self) { self.0.store(true, Ordering::Relaxed); if let Some(t) = self.1.take() { let _ = t.join(); } } }

/// A whole video with its picture made larger and its sound as it was. It's an MKV, which holds any kind of sound.
pub fn whole(src: &Path, e: Enlarge, work: &Path, ctx: &Ctx) -> Res<PathBuf> {
    let (info, times) = (media::probe(src)?, if e.times >= 4 { 4 } else { 2 });
    if info.video.is_empty() { return Err("This file has no video track.".into()) }
    let (picture, out) = (work.join("picture.mp4"), work.join(format!("{}.mkv", crate::proc::stem(src))));
    if info.duration <= 0.0 { return Err("Can't read how long this video is, so it can't be upscaled.".into()) }
    if e.how == How::Ai { video(&Take { src, start: 0.0, end: info.duration, crop: None }, What::Larger(times), 17, true, work, &picture, ctx)?; } else {
        let (w, h, k) = grown(info.width, info.height, times);
        if k < 1.05 { return Err(FULL.into()) }
        let args = |gpu| Args::default().input(src).s("-map 0:v:0 -vf").one(format!("scale={w}:{h}:flags=lanczos{}", media::to_sdr(&info))).s(&codec(gpu, 17)).one(&picture);
        match media::ffmpeg(args(true), info.duration, ctx, UPSCALING, 0.0, 1.0) { Err(e) if e != CANCELLED => media::ffmpeg(args(false), info.duration, ctx, UPSCALING, 0.0, 1.0)?, done => done? }
    }
    let sound: String = info.heard().iter().map(|i| format!("-map 1:a:{i} ")).collect();
    media::ffmpeg(Args::default().input(&picture).input(src).s("-map 0:v:0").s(&sound).s("-map_metadata 1 -c copy").one(&out), 0.0, &ctx.hushed(), UPSCALING, 0.0, 1.0)?;
    let _ = std::fs::remove_file(&picture);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::proc::{quiet, tool};

    #[test]
    fn a_video_never_grows_beyond_4k() {
        assert_eq!(grown(1280, 720, 2), (2560, 1440, 2.0));
        assert_eq!(grown(1920, 1080, 4), (3840, 2160, 2.0));
        assert_eq!(grown(1080, 1920, 2), (2160, 3840, 2.0));
        let (w, h, k) = grown(2560, 1440, 2);
        assert!((w, h) == (3840, 2160) && (k - 1.5).abs() < 1e-9);
        assert_eq!(grown(3840, 2160, 4), (3840, 2160, 1.0));
        assert_eq!(grown(5000, 2000, 2), (5000, 2000, 1.0), "and never shrinks");
        assert_eq!(grown(321, 181, 2), (642, 362, 2.0));
    }
    #[test]
    fn a_tool_that_only_counts_isnt_complaining() {
        assert_eq!([percent("12.50%"), percent("100.00%"), percent("0.00%")], [Some(0.125), Some(1.0), Some(0.0)]);
        for odd in ["", "%", "invalid gpu device", "[0 Some card]  queueC=2[8]", "400%", "NaN%"] { assert_eq!(percent(odd), None, "{odd}"); }
    }
    #[test]
    fn trouble_says_what_helps() {
        assert!(trouble("invalid gpu device".into(), "The AI upscaler").contains("basic method"));
        assert!(trouble("vkAllocateMemory failed -2".into(), "x").contains("ran out of memory"));
        assert_eq!(trouble(CANCELLED.into(), "x"), CANCELLED);
        assert_eq!(trouble("odd".into(), "It"), "It stopped: odd");
    }
    #[test]
    fn what_is_too_large_is_turned_away_before_anything_is_fetched() {
        let d = tempfile::tempdir().unwrap();
        let big = DynamicImage::new_luma8(5000, 3000);
        assert!(photo(&big, 2, d.path(), &Ctx::silent()).unwrap_err().contains("13 megapixels"));
        let src = d.path().join("a.mp4");
        assert!(quiet(tool("ffmpeg.exe")).args("-v error -f lavfi -i color=red:s=64x64:r=5:d=130 -c:v libx264 -preset ultrafast".split(' ')).arg(&src).status().unwrap().success());
        let e = video(&Take { src: &src, start: 0.0, end: 130.0, crop: None }, What::Larger(2), 17, false, d.path(), &d.path().join("b.mp4"), &Ctx::silent()).unwrap_err();
        assert!(e.contains("2 minutes"), "{e}");
        assert!(!d.path().join("all").exists());
    }

    /// DECANT_UPSCALER and DECANT_SLOWMO are the folders of the two add-ons, called what they are in the list.
    #[test]
    #[ignore = "needs the add-ons and a graphics card"]
    fn real_pictures_are_drawn() {
        let var = |v: &str| PathBuf::from(std::env::var_os(v).unwrap());
        addons::stand_in(LARGER, var("DECANT_UPSCALER"));
        addons::stand_in(BETWEEN, var("DECANT_SLOWMO"));
        let d = tempfile::Builder::new().prefix("decant é ").tempdir().unwrap();
        // ---- a photo with a see-through corner
        let img = image::RgbaImage::from_fn(160, 100, |x, y| if x < 20 && y < 20 { image::Rgba([0; 4]) } else { image::Rgba([(x * 255 / 160) as u8, 90, (y * 255 / 100) as u8, 255]) });
        for times in [2, 4] {
            let big = photo(&img.clone().into(), times, d.path(), &Ctx::silent()).unwrap().to_rgba8();
            assert_eq!(big.dimensions(), (160 * times, 100 * times));
            let (corner, right) = (big.get_pixel(5 * times, 5 * times).0, big.get_pixel(140 * times, 50 * times).0);
            assert!(corner[3] < 10 && right[3] > 245 && right[0].abs_diff(223) < 14 && right[1].abs_diff(90) < 14, "{corner:?} {right:?}");
        }
        // ---- a video longer than one batch. Its colours have to come out as they went in, and no picture may be lost or doubled.
        for (size, colour) in [("640x360", "smpte170m"), ("1280x720", "bt709")] {
            let src = d.path().join("in.mp4");
            assert!(quiet(tool("ffmpeg.exe")).args(format!("-v error -y -f lavfi -i color=0xC03020:s={size}:r=30:d=4 -f lavfi -i color=white:s=60x60:r=30:d=4 -filter_complex [0][1]overlay=x=t*80:y=100,format=yuv420p -c:v libx264 -crf 10 -colorspace {colour} -color_primaries {colour} -color_trc {colour}").split(' ')).arg(&src).status().unwrap().success());
            let was = media::probe(&src).unwrap();
            for (what, rate, count) in [(What::Larger(2), 30.0, 120), (What::Between(4), 120.0, 480), (What::Between(2), 60.0, 240)] {
                let (out, work) = (d.path().join("out.mp4"), d.path().join("work"));
                std::fs::create_dir_all(&work).unwrap();
                let start = std::time::Instant::now();
                video(&Take { src: &src, start: 0.0, end: 4.0, crop: None }, what, 12, true, &work, &out, &Ctx::silent()).unwrap();
                let now = media::probe(&out).unwrap();
                println!("{size} {what:?}: {:.1} s, {now:?}", start.elapsed().as_secs_f64());
                let k = if matches!(what, What::Larger(_)) { 2 } else { 1 };
                assert_eq!((now.width, now.height), (was.width * k, was.height * k));
                assert!((now.fps - rate).abs() < 0.1 && (now.duration - 4.0).abs() < 0.05, "{now:?}");
                assert_eq!(now.modern(), was.modern());
                let frames = quiet(tool("ffmpeg.exe")).args(["-v", "error", "-i"]).arg(&out).args("-vf scale=1:1,format=rgb24 -f rawvideo -".split(' ')).output().unwrap().stdout.len() / 3;
                assert_eq!(frames, count);
                let corner = |f: &Path| image::load_from_memory(&crate::video::frame(f, 2.0).unwrap()).unwrap().to_rgb8().get_pixel(10, 10).0;
                let (a, b) = (corner(&src), corner(&out));
                assert!(a.iter().zip(b).all(|(a, b)| a.abs_diff(b) < 8), "{size} {what:?}: {a:?} {b:?}");
                assert_eq!(std::fs::read_dir(&work).unwrap().count(), 1, "only the list of parts is left");
                std::fs::remove_dir_all(&work).unwrap();
            }
        }
    }
}
