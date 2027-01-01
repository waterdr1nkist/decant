//! Runs every feature on real files: each test makes its own inputs with the bundled tools.

use crate::proc::{ext, quiet, tool, Ctx, Staging, CANCELLED};
use crate::{edit, clean, clips, download, formats, images, keep, media, ocr, opened, pdf, photos, rename, sound, video, work, Done, Opened, Order, Work};
use crate::proc::Res;
use pdf::{Area, Edit, Item, Session, Style};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

fn dir() -> tempfile::TempDir { tempfile::Builder::new().prefix("decant test é ").tempdir().unwrap() }
fn fixture(n: &str) -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(n) }

fn ffmpeg(args: &str, out: &Path) {
    let r = quiet(tool("ffmpeg.exe")).args(["-loglevel", "error", "-y"]).args(args.split(' ')).arg(out).output().unwrap();
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
}
fn clip(d: &Path, name: &str, size: &str, seconds: u32) -> PathBuf {
    let out = d.join(name);
    ffmpeg(&format!("-f lavfi -i testsrc2=s={size}:r=30:d={seconds} -f lavfi -i sine=440:d={seconds} -pix_fmt yuv420p -c:v libx264 -preset ultrafast -crf 12 -c:a aac"), &out);
    out
}
fn convert(src: &Path, target: &str) -> Result<Done, String> {
    let out = src.parent().unwrap().join("out");
    work(&Work::Convert { src: src.into(), target: target.into(), quality: 85, model: "fast".into(), enlarge: None, to: None }, Some(&out), &Ctx::silent())
}
fn one(src: &Path, target: &str) -> PathBuf {
    let d = convert(src, target).unwrap_or_else(|e| panic!("{} -> {target}: {e}", src.display()));
    assert_eq!(ext(&d.outputs[0]), target);
    assert!(std::fs::metadata(&d.outputs[0]).unwrap().len() > 0);
    d.outputs[0].clone()
}
/// Nothing half-finished may be left behind.
fn no_leftovers(out: &Path) {
    for e in std::fs::read_dir(out).into_iter().flatten().flatten() {
        assert!(!e.file_name().to_string_lossy().starts_with(".decant-"), "left {:?}", e.path());
    }
}

// ---- images

#[test]
fn images_convert_to_every_format() {
    let d = dir();
    let mut img = image::RgbaImage::from_fn(640, 400, |x, y| image::Rgba([(x / 3) as u8, (y / 2) as u8, 90, 255]));
    for x in 0..100 { for y in 0..100 { img.put_pixel(x, y, image::Rgba([255, 0, 0, 0])); } }
    let png = d.path().join("my picture.png");
    img.save(&png).unwrap();
    for t in formats::targets(&png).into_iter().filter(|t| *t != "txt") {
        let out = one(&png, t);
        if t == "pdf" { assert!(std::fs::read(&out).unwrap().starts_with(b"%PDF")); continue; }
        // Read each one back through the app itself.
        let back = image::open(if t == "png" { out.clone() } else { one(&out, "png") }).unwrap();
        let want = if t == "ico" { (256, 256) } else { (640, 400) };
        assert_eq!((back.width(), back.height()), want, "{t}");
        let p = back.to_rgba8().get_pixel(if t == "ico" { 20 } else { 50 }, if t == "ico" { 68 } else { 50 }).0;
        match t {
            "webp" | "avif" | "gif" | "tiff" | "ico" | "tga" | "qoi" => assert!(p[3] < 40, "{t} lost transparency: {p:?}"),
            _ => assert!(p[0] > 240 && p[1] > 240 && p[2] > 240, "{t} should be white: {p:?}"),
        }
    }
    no_leftovers(&d.path().join("out"));
}

#[test]
fn iphone_photos_and_svgs_open() {
    let d = dir();
    let heic = d.path().join("IMG_1.heic");
    std::fs::copy(fixture("photo.heic"), &heic).unwrap();
    let out = image::open(one(&heic, "jpg")).unwrap().to_rgb8();
    assert_eq!(out.dimensions(), (1200, 800));
    let p = out.get_pixel(100, 100).0;
    assert!(p[0] > 220 && p[2] < 70, "{p:?}");
    let svg = d.path().join("a.svg");
    std::fs::write(&svg, r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 12"><rect width="24" height="12" fill="#00f"/><text x="2" y="9" font-family="Arial" font-size="8" fill="#fff">Hi</text></svg>"##).unwrap();
    let out = image::open(one(&svg, "png")).unwrap().to_rgb8();
    assert_eq!(out.dimensions(), (1024, 512));
    assert!(out.pixels().any(|p| p.0 == [255, 255, 255]), "text wasn't drawn");
}

// ---- audio, video, subtitles

#[test]
fn audio_converts_to_every_format() {
    let d = dir();
    let wav = d.path().join("tone.wav");
    ffmpeg("-f lavfi -i sine=440:d=2", &wav);
    for t in formats::targets(&wav).into_iter().filter(|t| !["srt", "txt"].contains(t)) {
        let i = media::probe(&one(&wav, t)).unwrap();
        assert!((i.duration - 2.0).abs() < 0.3, "{t}: {}", i.duration);
    }
}

#[test]
fn video_converts_to_every_format() {
    let d = dir();
    let src = clip(d.path(), "clip.mp4", "321x241", 1).with_file_name("odd.avi");
    ffmpeg("-f lavfi -i testsrc2=s=321x241:r=30:d=1 -f lavfi -i sine=440:d=1 -c:v mjpeg -c:a pcm_s16le", &src);
    for t in formats::targets(&src).into_iter().chain(["avi"]).filter(|t| !["avi", "srt", "txt"].contains(t)) {
        let i = media::probe(&one(&src, t)).unwrap();
        if ["mp4", "mkv", "mov", "webm", "wmv", "mpg", "gif"].contains(&t) { assert!(!i.video.is_empty(), "{t}"); }
        if t != "gif" { assert!(!i.audio.is_empty(), "{t}"); }
    }
    let mkv = one(&d.path().join("clip.mp4"), "mkv");
    assert_eq!(media::probe(&mkv).unwrap().video, "h264");
    assert_eq!(ext(&one(&one(&mkv, "gif"), "mp4")), "mp4");
}

#[test]
fn subtitles_convert() {
    let d = dir();
    let srt = d.path().join("s.srt");
    std::fs::write(&srt, "1\n00:00:01,000 --> 00:00:02,000\nHello <i>there</i>\n\n2\n00:00:03,000 --> 00:00:04,000\nBye\n").unwrap();
    assert!(std::fs::read_to_string(one(&srt, "vtt")).unwrap().contains("WEBVTT"));
    one(&srt, "ass");
    assert_eq!(std::fs::read_to_string(one(&srt, "txt")).unwrap(), "Hello there\r\nBye\r\n");
}

fn shrink(src: &Path, o: media::Compress) -> Done {
    work(&Work::Compress { src: src.into(), options: o }, None, &Ctx::silent()).unwrap()
}

#[test]
fn compression_hits_the_size_asked_for() {
    let d = dir();
    let src = clip(d.path(), "big.mp4", "1280x720", 6);
    let before = std::fs::metadata(&src).unwrap().len();
    assert!(before > 3 << 20, "{before}");
    for hevc in [false, true] {
        for gpu in [false, true] {
            let r = shrink(&src, media::Compress { target_mb: Some(1.5), quality: 0, hevc, max_height: Some(480), gpu });
            let size = std::fs::metadata(&r.outputs[0]).unwrap().len();
            assert!(size <= 1_572_864 && size > 700_000, "hevc={hevc} gpu={gpu}: {size}");
            let i = media::probe(&r.outputs[0]).unwrap();
            assert_eq!((i.height, i.video.as_str()), (480, if hevc { "hevc" } else { "h264" }));
            assert!((i.duration - 6.0).abs() < 0.2);
        }
    }
    let r = shrink(&src, media::Compress { target_mb: Some(500.0), quality: 0, hevc: false, max_height: None, gpu: false });
    assert!(r.outputs.is_empty() && r.note.contains("Already under"));
    assert_eq!(std::fs::metadata(&src).unwrap().len(), before);
}

#[test]
fn quality_works_and_portrait_is_capped_by_its_short_side() {
    let d = dir();
    let src = clip(d.path(), "phone.mp4", "720x1280", 3);
    let go = |quality, hevc, gpu| shrink(&src, media::Compress { target_mb: None, quality, hevc, max_height: Some(480), gpu });
    let (low, high) = (go(20, false, false), go(80, false, false));
    let i = media::probe(&low.outputs[0]).unwrap();
    assert_eq!(i.width, 480);
    assert!(low.after < high.after);
    assert!(!go(50, true, false).outputs.is_empty());
    assert!(!go(50, true, true).outputs.is_empty());
}

#[test]
fn impossible_sizes_are_explained() {
    let i = media::Info { duration: 3600.0, audio: "aac".into(), ..Default::default() };
    assert!(media::plan_bitrate(&i, 5.0).unwrap_err().contains("Try at least"));
}

#[test]
fn no_audio_track_is_lost_when_compressing() {
    let d = dir();
    let src = d.path().join("obs.mkv");
    // As other recorders do it: the game on one track and the microphone on another, and neither has both.
    ffmpeg("-f lavfi -i testsrc2=s=640x360:r=30:d=4 -f lavfi -i sine=300:d=4 -f lavfi -i sine=2000:d=4 -map 0 -map 1 -map 2 -c:v libx264 -preset ultrafast -crf 8 -pix_fmt yuv420p -c:a:0 aac -c:a:1 flac -metadata:s:a:0 title=Game -metadata:s:a:1 title=Mic", &src);
    let i = media::probe(&src).unwrap();
    assert_eq!((i.tracks.clone(), i.audio_codecs.clone(), i.needed()), (vec!["Game".to_string(), "Mic".into()], vec!["aac".to_string(), "flac".into()], vec![0, 1]));
    let (video, audio) = media::plan_bitrate(&i, 1.0).unwrap();
    assert!(f64::from(video + audio * 2) * 1000.0 * i.duration / 8.0 <= 1_048_576.0, "both tracks count");
    for target_mb in [None, Some(0.4)] {
        let out = compressed(&src, target_mb);
        let o = media::probe(&out).unwrap();
        assert_eq!(o.tracks, ["Game", "Mic"]);
        assert!(target_mb.is_none_or(|mb| std::fs::metadata(&out).unwrap().len() as f64 <= mb * 1_048_576.0));
        // The second one is still itself.
        assert!(loud(&out, 1, 1.0, 3.0) > 100);
    }
    // FLAC doesn't belong in an MP4, so looking at the first track alone isn't enough to copy them.
    let o = media::probe(&one(&src, "mp4")).unwrap();
    assert_eq!(o.audio_codecs, ["aac", "aac"]);
    // Decant's own start with a mix of the others.
    let ours = d.path().join("ours.mp4");
    ffmpeg("-f lavfi -i testsrc2=s=640x360:r=30:d=3 -f lavfi -i sine=300:d=3 -f lavfi -i sine=900:d=3 -map 0 -map 1 -map 2 -c:v libx264 -preset ultrafast -crf 8 -pix_fmt yuv420p -c:a aac -metadata:s:a:0 handler_name=Mix -metadata:s:a:1 handler_name=Microphone", &ours);
    assert_eq!(media::probe(&compressed(&ours, None)).unwrap().audio_codecs.len(), 1);
    no_leftovers(d.path());
}
fn compressed(src: &Path, target_mb: Option<f64>) -> PathBuf {
    work(&Work::Compress { src: src.into(), options: media::Compress { target_mb, quality: 40, hevc: false, max_height: None, gpu: false } }, None, &Ctx::silent()).unwrap().outputs[0].clone()
}

#[test]
fn cancelling_stops_quickly_and_cleans_up() {
    let d = dir();
    let src = clip(d.path(), "long.mp4", "1920x1080", 12);
    let cancel = Arc::new(AtomicBool::new(false));
    let ctx = Ctx::new(cancel.clone(), |_, _| {});
    let out = d.path().join("out");
    let job = std::thread::spawn({ let (src, out) = (src.clone(), out.clone()); move || work(&Work::Convert { src, target: "webm".into(), quality: 80, model: String::new(), enlarge: None, to: None }, Some(&out), &ctx) });
    std::thread::sleep(Duration::from_millis(1200));
    cancel.store(true, Ordering::Relaxed);
    let t = Instant::now();
    assert_eq!(job.join().unwrap().unwrap_err(), CANCELLED);
    assert!(t.elapsed() < Duration::from_secs(3), "{:?}", t.elapsed());
    no_leftovers(&out);
    assert_eq!(std::fs::read_dir(&out).unwrap().count(), 0);
}

#[test]
fn files_are_never_overwritten_and_bad_ones_are_explained() {
    let d = dir();
    let p = d.path().join("a.png");
    image::RgbImage::new(8, 8).save(&p).unwrap();
    assert!(one(&p, "jpg").ends_with("a.jpg"));
    assert!(one(&p, "jpg").ends_with("a (1).jpg"));
    let bad = d.path().join("bad.mp4");
    std::fs::write(&bad, b"not a video").unwrap();
    assert!(convert(&bad, "mp3").unwrap_err().contains("no readable"));
    assert!(convert(&d.path().join("gone.png"), "jpg").unwrap_err().contains("moved or deleted"));
}

// ---- tables and documents

#[test]
fn tables_survive_every_format() {
    let d = dir();
    let csv = d.path().join("t.csv");
    std::fs::write(&csv, "name;zip;score\nZoë;02134;3.5\n\"a;b\";99999;-2\n").unwrap();
    for t in formats::targets(&csv) { one(&csv, t); }
    let back = one(&one(&csv, "xlsx"), "json");
    let v: serde_json::Value = serde_json::from_slice(&std::fs::read(back).unwrap()).unwrap();
    assert_eq!(v[0], serde_json::json!({"name": "Zoë", "zip": "02134", "score": 3.5}));
    assert_eq!(v[1]["name"], "a;b");
    let json = d.path().join("book.json");
    std::fs::write(&json, r#"{"One":[{"a":1,"b":true}],"Two":[{"c":"x"}]}"#).unwrap();
    assert_eq!(convert(&one(&json, "xlsx"), "csv").unwrap().outputs.len(), 2);
}

const MD: &str = "# Big title\n\nA paragraph with **bold** text and é.\n\n- one\n- two\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n## Second part\n\nMore words here.\n";

#[test]
fn documents_convert_to_every_format() {
    let d = dir();
    let md = d.path().join("notes.md");
    std::fs::write(&md, MD).unwrap();
    let jobs: Vec<_> = formats::targets(&md).into_iter().map(|t| { let md = md.clone(); std::thread::spawn(move || one(&md, t)) }).collect();
    let made: Vec<PathBuf> = jobs.into_iter().map(|j| j.join().unwrap()).collect();
    let get = |e: &str| made.iter().find(|p| ext(p) == e).unwrap().clone();
    let text = pdf::plain_text(&get("pdf"), &Ctx::silent()).unwrap();
    assert!(text.contains("Big title") && text.contains("bold text and é"), "{text}");
    for e in ["docx", "odt", "rtf", "epub", "html"] {
        let back = std::fs::read_to_string(one(&get(e), "md")).unwrap();
        assert!(back.contains("Big title") && back.contains("**bold**"), "{e}: {back}");
    }
    let txt = d.path().join("plain.txt");
    std::fs::write(&txt, "1. not * markdown_here_\r\nsecond line\r\n\r\nnew para").unwrap();
    assert!(std::fs::read_to_string(one(&one(&txt, "docx"), "txt")).unwrap().contains("not * markdown_here_"));
}

#[test]
fn pdfs_become_documents_and_pictures() {
    let d = dir();
    let md = d.path().join("notes.md");
    std::fs::write(&md, MD).unwrap();
    let p = one(&md, "pdf");
    let back = std::fs::read_to_string(one(&p, "md")).unwrap();
    assert!(back.contains("# Big title") && back.contains("## Second part"), "{back}");
    one(&p, "docx");
    let img = image::open(one(&p, "jpg")).unwrap();
    assert!(img.width() > 1500);
}

#[test]
fn web_pages_keep_their_pictures_but_not_their_scripts() {
    let d = dir();
    image::RgbImage::from_pixel(300, 200, image::Rgb([250, 0, 0])).save(d.path().join("pic one.png")).unwrap();
    let page = d.path().join("page.html");
    std::fs::write(&page, "<!DOCTYPE html><body style='margin:0'><img src='pic one.png'><p id=x>Safe words</p><script>x.textContent='Script ran'</script>").unwrap();
    let p = one(&page, "pdf");
    let text = pdf::plain_text(&p, &Ctx::silent()).unwrap();
    assert!(text.contains("Safe words") && !text.contains("Script ran"), "{text}");
    let img = image::open(one(&p, "png")).unwrap().to_rgb8();
    assert!(img.pixels().any(|p| p[0] > 240 && p[1] < 20), "the picture is missing");
}

/// Whoever made a document could tell that it was opened, and from where, if its pictures were fetched.
#[test]
fn converting_a_document_never_goes_online() {
    let d = dir();
    let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    server.set_nonblocking(true).unwrap();
    let at = format!("http://{}", server.local_addr().unwrap());
    image::RgbImage::from_pixel(300, 200, image::Rgb([250, 0, 0])).save(d.path().join("near.png")).unwrap();
    // An é before the doctype, in an encoding of its own, used to put the guard in the wrong place.
    let page = format!("<!-- \u{e9}\u{130} --><!DOCTYPE html><meta http-equiv=refresh content='0;url={at}/moved'><link rel=stylesheet href='{at}/a.css'><style>@import '{at}/b.css'; p {{ background: url({at}/c.png) }}</style><img src='near.png'><img src='{at}/d.png'><p>Safe words</p><iframe src='{at}/e'></iframe>");
    let html = d.path().join("page.html");
    std::fs::write(&html, page).unwrap();
    let md = d.path().join("notes.md");
    std::fs::write(&md, format!("# Safe words\n\n![near](near.png)\n\n![far]({at}/f.png)\n")).unwrap();
    let text = pdf::plain_text(&one(&html, "pdf"), &Ctx::silent()).unwrap();
    assert!(text.contains("Safe words"), "{text}");
    let img = image::open(one(&one(&html, "pdf"), "png")).unwrap().to_rgb8();
    assert!(img.pixels().any(|p| p[0] > 240 && p[1] < 20), "the picture next to it is missing");
    for target in ["pdf", "html", "epub", "docx"] { one(&md, target); }
    for target in ["md", "docx"] { one(&html, target); }
    if let Ok((_, who)) = server.accept() { panic!("something was fetched ({who})"); }
}

// ---- PDF editing

fn style(size: f32) -> Style { Style { font: "Arial".into(), size, color: "#c02010".into(), bold: false, italic: false } }
fn blank(d: &Path) -> Session {
    let png = d.join("b.png");
    image::RgbImage::from_pixel(1240, 1754, image::Rgb([255, 255, 255])).save(&png).unwrap();
    Session::open(&one(&png, "pdf"), None).unwrap()
}
fn texts(s: &Session, page: u16) -> Vec<(String, Area, Vec<usize>, Style)> {
    s.items(page).unwrap().into_iter().filter_map(|i| match i { Item::Text { ids, area, text, style } => Some((text, area, ids, style)), _ => None }).collect()
}
fn reopened(s: &mut Session, d: &Path) -> Session {
    let p = d.join("saved.pdf");
    s.save(&p).unwrap();
    Session::open(&p, None).unwrap()
}
/// Average colour of an area of the rendered page.
fn look(s: &Session, page: u16, a: Area) -> [f32; 3] {
    let img = image::load_from_memory(&s.render(page, 800).unwrap()).unwrap().to_rgb8();
    let (w, h) = (img.width() as f32, img.height() as f32);
    let (mut sum, mut n) = ([0.0; 3], 0.0);
    for y in (a.y * h) as u32..((a.y + a.h) * h) as u32 { for x in (a.x * w) as u32..((a.x + a.w) * w) as u32 {
        for c in 0..3 { sum[c] += img.get_pixel(x, y)[c] as f32; }
        n += 1.0;
    } }
    sum.map(|v| v / n)
}

#[test]
fn text_can_be_added_changed_moved_and_undone() {
    let d = dir();
    let mut s = blank(d.path());
    s.edit(Edit::AddText { page: 0, x: 0.2, y: 0.3, text: "Hello world".into(), style: style(20.0) }).unwrap();
    let (t, a, ids, st) = texts(&s, 0).remove(0);
    assert_eq!((t.as_str(), st.size, st.color.as_str(), st.font.as_str()), ("Hello world", 20.0, "#c02010", "Arial"));
    assert!((a.x - 0.2).abs() < 0.01 && (a.y - 0.3).abs() < 0.015, "{a:?}");
    s.edit(Edit::SetText { page: 0, ids, text: "Zażółć 你".into(), style: Style { font: "Segoe UI".into(), size: 30.0, ..style(30.0) } }).unwrap();
    let (t, b, ids, st) = texts(&reopened(&mut s, d.path()), 0).remove(0);
    assert!(t.starts_with("Zażółć"), "{t}");
    assert!((st.size - 30.0).abs() < 0.2 && (b.x - a.x).abs() < 0.01);
    s.edit(Edit::Place { page: 0, ids: ids.clone(), dx: 0.1, dy: 0.25, scale: 2.0 }).unwrap();
    let (_, c, ..) = texts(&s, 0).remove(0);
    assert!((c.x - b.x - 0.1).abs() < 0.01 && (c.y - b.y - 0.25).abs() < 0.01 && (c.w / b.w - 2.0).abs() < 0.05, "{b:?} {c:?}");
    s.edit(Edit::Remove { page: 0, ids }).unwrap();
    assert!(texts(&s, 0).is_empty());
    for _ in 0..4 { s.undo().unwrap(); }
    assert!(texts(&s, 0).is_empty() && !s.state().unwrap().can_undo);
    s.redo().unwrap();
    assert_eq!(texts(&s, 0)[0].0, "Hello world");
}

#[test]
fn existing_text_in_a_real_document_can_be_edited() {
    let d = dir();
    let md = d.path().join("n.md");
    std::fs::write(&md, MD).unwrap();
    let mut s = Session::open(&one(&md, "pdf"), None).unwrap();
    let before = texts(&s, 0);
    let (_, a, ids, st) = before.iter().find(|t| t.0.contains("More words")).unwrap_or_else(|| panic!("{:?}", before.iter().map(|t| &t.0).collect::<Vec<_>>())).clone();
    s.edit(Edit::SetText { page: 0, ids, text: "Changed: QXZ 789!".into(), style: st }).unwrap();
    let after = texts(&reopened(&mut s, d.path()), 0);
    let new = after.iter().find(|t| t.0.contains("Changed: QXZ 789!")).unwrap_or_else(|| panic!("{:?}", after.iter().map(|t| &t.0).collect::<Vec<_>>()));
    assert!((new.1.x - a.x).abs() < 0.01 && (new.1.y - a.y).abs() < 0.02, "{a:?} {:?}", new.1);
    assert_eq!(after.len(), before.len());
    assert!(after.iter().any(|t| t.0.contains("Big title")));
}

#[test]
fn drawing_lands_where_it_was_drawn_even_on_rotated_pages() {
    let d = dir();
    for turn in [0, 90, 180, 270] {
        let mut s = blank(d.path());
        s.edit(Edit::Rotate { pages: vec![0], degrees: turn }).unwrap();
        s.edit(Edit::Shape { page: 0, shape: "rect".into(), from: [0.1, 0.1], to: [0.3, 0.2], color: "#ff0000".into(), width: 1.0, fill: true }).unwrap();
        assert!(look(&s, 0, Area { x: 0.12, y: 0.12, w: 0.16, h: 0.06 })[1] < 5.0, "{turn}");
        assert!(look(&s, 0, Area { x: 0.32, y: 0.1, w: 0.1, h: 0.1 })[1] > 250.0, "{turn}");
        let png = d.path().join("green.png");
        image::RgbImage::from_fn(40, 20, |_, y| image::Rgb(if y < 10 { [0, 200, 0] } else { [0, 0, 200] })).save(&png).unwrap();
        s.edit(Edit::AddImage { page: 0, area: Area { x: 0.5, y: 0.5, w: 0.2, h: 0.2 }, path: Some(png), data: None }).unwrap();
        let (top, low) = (look(&s, 0, Area { x: 0.55, y: 0.52, w: 0.1, h: 0.05 }), look(&s, 0, Area { x: 0.55, y: 0.63, w: 0.1, h: 0.05 }));
        assert!(top[1] > 150.0 && low[2] > 150.0, "{turn}: {top:?} {low:?}");
        s.edit(Edit::AddText { page: 0, x: 0.2, y: 0.8, text: "Upright words".into(), style: style(18.0) }).unwrap();
        let a = texts(&s, 0).remove(0).1;
        let st = s.state().unwrap();
        assert!(a.w * st.pages[0].w > a.h * st.pages[0].h * 3.0 && (a.x - 0.2).abs() < 0.02 && (a.y - 0.8).abs() < 0.03, "{turn}: {a:?}");
        s.edit(Edit::Ink { page: 0, strokes: vec![vec![[0.8, 0.1], [0.9, 0.1], [0.9, 0.2]]], color: "#000000".into(), width: 6.0 }).unwrap();
        assert!(look(&s, 0, Area { x: 0.82, y: 0.098, w: 0.06, h: 0.004 })[0] < 60.0, "{turn}");
        s.edit(Edit::Watermark { text: "DRAFT".into(), color: "#808080".into(), opacity: 0.3 }).unwrap();
        s.edit(Edit::PageNumbers { start: 7, position: "center".into() }).unwrap();
        assert!(texts(&s, 0).iter().any(|t| t.0 == "7" && t.1.y > 0.9 && (t.1.x - 0.5).abs() < 0.03), "{turn}");
    }
}

#[test]
fn highlight_snaps_to_text() {
    let d = dir();
    let mut s = blank(d.path());
    s.edit(Edit::AddText { page: 0, x: 0.1, y: 0.1, text: "Mark these words".into(), style: style(24.0) }).unwrap();
    s.edit(Edit::Highlight { page: 0, area: Area { x: 0.0, y: 0.08, w: 0.9, h: 0.08 }, color: "#ffee00".into() }).unwrap();
    let shape = s.items(0).unwrap().into_iter().find_map(|i| match i { Item::Shape { area, .. } => Some(area), _ => None }).unwrap();
    let text = texts(&s, 0).remove(0).1;
    assert!((shape.x - text.x).abs() < 0.01 && (shape.w - text.w).abs() < 0.03, "{shape:?} {text:?}");
}

#[test]
fn redaction_really_removes_the_text() {
    let d = dir();
    let mut s = blank(d.path());
    s.edit(Edit::AddText { page: 0, x: 0.1, y: 0.1, text: "Secret 12345".into(), style: style(24.0) }).unwrap();
    s.edit(Edit::AddText { page: 0, x: 0.1, y: 0.5, text: "Public".into(), style: style(24.0) }).unwrap();
    s.edit(Edit::AddBlank { at: 1 }).unwrap();
    s.edit(Edit::Redact { page: 0, areas: vec![Area { x: 0.08, y: 0.08, w: 0.4, h: 0.06 }] }).unwrap();
    assert_eq!(s.state().unwrap().pages.len(), 2);
    assert!(look(&s, 0, Area { x: 0.1, y: 0.09, w: 0.3, h: 0.04 })[0] < 10.0);
    assert!(look(&s, 0, Area { x: 0.1, y: 0.5, w: 0.1, h: 0.03 })[1] < 250.0, "the rest of the page should still show");
    let p = std::env::var_os("DECANT_KEEP").map(PathBuf::from).unwrap_or(d.path().into()).join("redacted.pdf");
    s.save(&p).unwrap();
    // Reading the page the way a person would still finds the rest, but nothing under the black.
    let read = pdf::plain_text(&p, &Ctx::silent()).unwrap().to_lowercase();
    assert!(read.contains("public") && !read.contains("secret") && !read.contains("123"), "{read}");
    assert!(texts(&Session::open(&p, None).unwrap(), 0).is_empty(), "no text may be left in the file");
}

#[test]
fn pages_can_be_arranged() {
    let d = dir();
    let mut s = blank(d.path());
    s.edit(Edit::AddText { page: 0, x: 0.1, y: 0.1, text: "A".into(), style: style(24.0) }).unwrap();
    let a = d.path().join("a.pdf");
    s.save(&a).unwrap();
    s.edit(Edit::AddPdf { at: 1, path: a.clone(), password: None }).unwrap();
    s.edit(Edit::AddPdf { at: 2, path: a, password: None }).unwrap();
    for (p, t) in [(1, "B"), (2, "C")] { let ids = texts(&s, p)[0].2.clone(); s.edit(Edit::SetText { page: p, ids, text: t.into(), style: style(24.0) }).unwrap(); }
    let order = |s: &Session| (0..s.state().unwrap().pages.len()).map(|i| texts(s, i as u16)[0].0.clone()).collect::<String>();
    assert_eq!(order(&s), "ABC");
    let keys: Vec<u64> = s.state().unwrap().pages.iter().map(|p| p.key).collect();
    s.edit(Edit::MovePage { from: 0, to: 2 }).unwrap();
    assert_eq!(order(&s), "BCA");
    assert_eq!(s.state().unwrap().pages.iter().map(|p| p.key).collect::<Vec<_>>(), [keys[1], keys[2], keys[0]]);
    s.edit(Edit::MovePage { from: 2, to: 0 }).unwrap();
    assert_eq!(order(&s), "ABC");
    s.edit(Edit::DeletePages { pages: vec![1] }).unwrap();
    assert_eq!(order(&reopened(&mut s, d.path())), "AC");
    assert!(s.edit(Edit::DeletePages { pages: vec![0, 1] }).is_err());
    assert_eq!(order(&s), "AC");
    assert_eq!(s.split(d.path()).unwrap().len(), 2);
    let e = d.path().join("e.pdf");
    s.extract(&[1], &e).unwrap();
    assert_eq!(order(&Session::open(&e, None).unwrap()), "C");
}

#[test]
fn forms_can_be_filled_in() {
    let d = dir();
    let mut s = Session::open(&fixture("form.pdf"), None).unwrap();
    for i in s.items(0).unwrap() {
        match i {
            Item::Field { id, .. } => s.edit(Edit::SetField { page: 0, id, value: "Ada Lovelace".into() }).unwrap(),
            Item::Check { id, checked, .. } => { assert!(!checked); s.edit(Edit::SetCheck { page: 0, id }).unwrap() }
            Item::Choice { id, ref options, .. } => {
                assert_eq!(options, &["Red", "Green"]);
                s.edit(Edit::SetChoice { page: 0, id, index: 1 }).unwrap()
            }
            _ => {}
        }
    }
    let items = reopened(&mut s, d.path()).items(0).unwrap();
    assert!(items.iter().any(|i| matches!(i, Item::Field { value, .. } if value == "Ada Lovelace")), "{items:?}");
    assert!(items.iter().any(|i| matches!(i, Item::Check { checked: true, .. })), "{items:?}");
    assert!(items.iter().any(|i| matches!(i, Item::Choice { value, .. } if value == "Green")), "{items:?}");
    assert!(look(&s, 0, Area { x: 0.1, y: 0.125, w: 0.25, h: 0.035 })[0] < 252.0, "the typed name should be visible");
}

// ---- downloads (these need the internet, so they only run when asked for)

#[test]
fn only_links_are_accepted() {
    for bad in ["", "hello", "--exec calc", "file:///c:/x", "https://a b"] { assert!(download::lookup(bad, false, &Ctx::silent()).is_err(), "{bad}"); }
}

const VIDEO: &str = "https://www.youtube.com/watch?v=aqz-KE-bpKQ"; // Big Buck Bunny, Creative Commons

#[test]
#[ignore = "uses the internet"]
fn youtube_lookup_and_downloads_work() {
    let d = dir();
    let f = download::lookup(VIDEO, false, &Ctx::silent()).unwrap();
    assert!(f.title.contains("Big Buck Bunny") && !f.playlist && f.heights.contains(&1080), "{f:?}");
    let get = |audio: Option<&str>| {
        let o = download::Download { url: VIDEO.into(), audio: audio.map(Into::into), max_height: Some(144), subtitles: false, part: None };
        work(&Work::Download { options: o }, Some(d.path()), &Ctx::silent()).unwrap().outputs.remove(0)
    };
    // The first starts from what was just looked up, the second has to ask the site again.
    let time = |what: &str| { let t = std::time::Instant::now(); let f = get(None); println!("{what}: {:.1} s", t.elapsed().as_secs_f32()); f };
    let v = media::probe(&time("already looked up")).unwrap();
    time("asked again");
    assert!(v.height <= 144 && !v.audio.is_empty() && v.duration > 600.0, "{v:?}");
    let a = get(Some("mp3"));
    assert_eq!(media::probe(&a).unwrap().audio, "mp3");
    for (audio, name) in [(None, "video"), (Some("mp3"), "audio")] {
        let o = download::Download { url: VIDEO.into(), audio: audio.map(Into::into), max_height: Some(144), subtitles: false, part: Some((60.5, Some(68.0))) };
        let part = media::probe(&work(&Work::Download { options: o }, Some(d.path()), &Ctx::silent()).unwrap().outputs[0]).unwrap();
        assert!((part.duration - 7.5).abs() < 0.4, "{name}: {}", part.duration);
    }
    no_leftovers(d.path());
}

// ---- being opened from Windows

#[test]
fn right_click_launches_name_their_tool_and_only_real_files() {
    let d = dir();
    let f = d.path().join("a b.mp4");
    std::fs::write(&f, "x").unwrap();
    let go = |a: &[&str]| opened(a.iter().map(|s| s.to_string()));
    let path = f.to_str().unwrap();
    assert_eq!(go(&["--compress", path]), Opened { tool: Some("compress"), paths: vec![f.clone()] });
    assert_eq!(go(&["--video", path]).tool, Some("video"));
    assert_eq!(go(&[path, "nothing.txt", "--unknown"]), Opened { tool: None, paths: vec![f.clone()] });
    // Chosen from the list on the taskbar.
    for (_, flag) in crate::shell::TASKS { assert!(go(&[flag]).tool.is_some(), "{flag}"); }
    assert_eq!(go(&["--recent", path]), Opened { tool: Some("recent"), paths: vec![f.clone()] });
    // A folder stands for what's in it.
    assert_eq!(go(&["--rename", d.path().to_str().unwrap()]), Opened { tool: Some("rename"), paths: vec![d.path().to_path_buf()] });
}

// ---- photos and PDFs in Compress, and albums

fn photo(d: &Path, name: &str, size: &str) -> PathBuf {
    let out = d.join(name);
    ffmpeg(&format!("-f lavfi -i testsrc2=s={size}:d=1,noise=alls=12 -frames:v 1"), &out);
    out
}
fn small(mb: Option<f64>, max_height: Option<u32>) -> media::Compress { media::Compress { target_mb: mb, quality: 60, hevc: false, max_height, gpu: false } }
fn size(p: &Path) -> u64 { std::fs::metadata(p).unwrap().len() }

#[test]
fn photos_get_smaller() {
    let d = dir();
    let png = photo(d.path(), "photo.png", "2400x1600");
    let q = shrink(&png, small(None, None));
    assert!(ext(&q.outputs[0]) == "jpg" && q.after.unwrap() * 3 < q.before.unwrap());
    for limit in [0.5, 0.05] {
        let r = shrink(&png, small(Some(limit), None));
        assert!(size(&r.outputs[0]) as f64 <= limit * 1_048_576.0, "{limit}: {:?}", r.after);
        assert!(size(&r.outputs[0]) as f64 > limit * 1_048_576.0 * 0.4, "{limit} wasted: {:?}", r.after);
    }
    assert_eq!(image::image_dimensions(&shrink(&png, small(None, Some(800))).outputs[0]).unwrap(), (1200, 800));
    assert!(shrink(&png, small(Some(500.0), None)).outputs.is_empty());
    let mut glass = image::open(&png).unwrap().to_rgba8();
    for x in 0..300 { for y in 0..300 { glass.put_pixel(x, y, image::Rgba([0, 0, 0, 0])); } }
    let see = d.path().join("glass.png");
    glass.save(&see).unwrap();
    let r = shrink(&see, small(None, None));
    assert_eq!(ext(&r.outputs[0]), "webp");
    assert!(image::open(&r.outputs[0]).unwrap().to_rgba8().get_pixel(100, 100)[3] < 20);
    no_leftovers(d.path());
}

#[test]
fn pdfs_get_smaller_and_keep_their_text() {
    let d = dir();
    let png = photo(d.path(), "p.png", "3000x2000");
    let mut s = blank(d.path());
    s.edit(Edit::AddImage { page: 0, area: Area { x: 0.1, y: 0.3, w: 0.8, h: 0.4 }, path: Some(png), data: None }).unwrap();
    s.edit(Edit::AddText { page: 0, x: 0.1, y: 0.1, text: "Still here".into(), style: style(20.0) }).unwrap();
    let p = d.path().join("big.pdf");
    s.save(&p).unwrap();
    let was = look(&s, 0, Area { x: 0.1, y: 0.3, w: 0.8, h: 0.4 });
    let r = shrink(&p, small(None, None));
    assert!(r.after.unwrap() * 3 < r.before.unwrap(), "{:?} -> {:?}", r.before, r.after);
    let after = Session::open(&r.outputs[0], None).unwrap();
    assert_eq!(texts(&after, 0)[0].0, "Still here");
    let now = look(&after, 0, Area { x: 0.1, y: 0.3, w: 0.8, h: 0.4 });
    assert!((0..3).all(|i| (was[i] - now[i]).abs() < 6.0), "{was:?} {now:?}");
    let r = shrink(&p, small(Some(0.2), None));
    assert!(size(&r.outputs[0]) <= 209_715, "{:?}", r.after);
    let e = work(&Work::Compress { src: p.clone(), options: small(Some(0.001), None) }, None, &Ctx::silent()).unwrap_err();
    assert!(e.contains("smallest"), "{e}");
}

#[test]
fn logos_in_a_pdf_stay_see_through_when_it_shrinks() {
    let d = dir();
    let mut logo = image::open(photo(d.path(), "p.png", "1600x1600")).unwrap().to_rgba8();
    for (x, y, p) in logo.enumerate_pixels_mut() { if x < 800 || y < 800 { p[3] = 0; } else { p[3] = 255; } }
    let png = d.path().join("logo.png");
    logo.save(&png).unwrap();
    let mut s = blank(d.path());
    let all = Area { x: 0.1, y: 0.1, w: 0.8, h: 0.5 };
    s.edit(Edit::Shape { page: 0, shape: "rect".into(), from: [0.1, 0.1], to: [0.9, 0.6], color: "#00c000".into(), width: 1.0, fill: true }).unwrap();
    s.edit(Edit::AddImage { page: 0, area: all, path: Some(png), data: None }).unwrap();
    let p = d.path().join("logo.pdf");
    s.save(&p).unwrap();
    let clear = Area { x: 0.15, y: 0.15, w: 0.3, h: 0.15 };
    let was = look(&s, 0, clear);
    assert!(was[1] > 150.0 && was[0] < 40.0, "the green should show through to begin with: {was:?}");
    let r = shrink(&p, small(None, None));
    let now = look(&Session::open(r.outputs.first().unwrap_or(&p), None).unwrap(), 0, clear);
    assert!((0..3).all(|i| (was[i] - now[i]).abs() < 4.0), "{was:?} became {now:?}");
}

#[test]
fn photos_combine_into_one_pdf_in_order() {
    let d = dir();
    let srcs: Vec<_> = [("red.png", [250, 0, 0]), ("a blue.png", [0, 0, 250])].iter().map(|(n, c)| {
        let p = d.path().join(n);
        image::RgbImage::from_pixel(600, 400, image::Rgb(*c)).save(&p).unwrap();
        p
    }).collect();
    let r = work(&Work::Album { srcs }, None, &Ctx::silent()).unwrap();
    let s = Session::open(&r.outputs[0], None).unwrap();
    assert_eq!(s.state().unwrap().pages.len(), 2);
    let all = Area { x: 0.2, y: 0.2, w: 0.6, h: 0.6 };
    assert!(look(&s, 0, all)[0] > 230.0 && look(&s, 1, all)[2] > 230.0);
}

// ---- video editing

fn cutting(src: &Path, start: f64, end: f64, crop: Option<Area>) -> edit::Part { edit::Part { src: src.into(), start, end, crop, speed: 1.0, smooth: false } }
/// An edit the way the page sends one: the clips back to back, each with its own sound underneath.
fn editing(clips: Vec<edit::Part>, gpu: bool, fast: bool) -> edit::Edit {
    let mut at = 0.0;
    let mut pieces = vec![];
    for c in &clips {
        if !media::probe(&c.src).unwrap().audio.is_empty() { pieces.push(edit::Piece { src: c.src.clone(), track: 0, start: c.start, end: c.end, at, gain: 0.0, speed: 1.0 }); }
        at += c.end - c.start;
    }
    edit::Edit { from: None, clips, rows: vec![edit::Row { duck: false, pieces }], length: at, fade_in: 0.0, fade_out: 0.0, even: false, captions: vec![], target: "mp4".into(), name: "made".into(), gpu, fast, style: Default::default(), lut: None, double: None, enlarge: None }
}
fn edited(edit: edit::Edit) -> Res<Done> { work(&Work::Edit { edit: Box::new(edit), fit: None }, None, &Ctx::silent()) }

#[test]
fn clips_are_trimmed_cropped_and_joined() {
    let d = dir();
    let a = clip(d.path(), "a.mp4", "640x360", 6);
    let b = d.path().join("quiet.mp4");
    ffmpeg("-f lavfi -i color=red:s=360x640:r=25:d=3 -pix_fmt yuv420p", &b);
    let go = |clips: Vec<edit::Part>, gpu| {
        let r = edited(editing(clips, gpu, false)).unwrap();
        (media::probe(&r.outputs[0]).unwrap(), r.outputs[0].clone())
    };
    let (i, _) = go(vec![cutting(&a, 1.25, 3.5, None)], false);
    assert!((i.duration - 2.25).abs() < 0.12 && (i.width, i.height) == (640, 360) && !i.audio.is_empty(), "{i:?}");
    let half = Area { x: 0.5, y: 0.0, w: 0.5, h: 1.0 };
    let (i, _) = go(vec![cutting(&a, 0.0, 1.0, Some(half))], true);
    assert_eq!((i.width, i.height), (320, 360));
    let (i, out) = go(vec![cutting(&a, 0.0, 2.0, None), cutting(&b, 1.0, 2.5, None), cutting(&a, 4.0, 5.0, None)], false);
    assert!((i.duration - 4.5).abs() < 0.15 && (i.width, i.height) == (640, 360), "{i:?}");
    // The upright clip sits in the middle, red, with black either side.
    let f = image::load_from_memory(&video::frame(&out, 2.7).unwrap()).unwrap().to_rgb8();
    assert!(f.get_pixel(f.width() / 2, f.height() / 2)[0] > 200 && f.get_pixel(10, 100)[0] < 30);
    let strip = image::load_from_memory(&video::strip(&a, 6.0, &Ctx::silent()).unwrap()).unwrap();
    assert_eq!((strip.width(), strip.height()), (16 * 160, 90));
    assert!(edited(editing(vec![cutting(&a, 2.0, 2.0, None)], false, false)).is_err());
    no_leftovers(d.path());
}

// ---- passwords and scans

/// Windows allows 32,767 letters in a command, and this takes more than that.
#[test]
fn an_edit_can_have_a_great_many_cuts() {
    let d = dir();
    let src = d.path().join("fast.mp4");
    ffmpeg("-f lavfi -i testsrc2=s=160x120:r=120:d=4 -f lavfi -i sine=440:d=4 -pix_fmt yuv420p -c:v libx264 -preset ultrafast -c:a aac", &src);
    let (many, long) = (70, 0.05);
    let e = editing((0..many).map(|n| cutting(&src, n as f64 * long, (n + 1) as f64 * long, None)).collect(), false, false);
    let made = media::probe(&edited(e).unwrap().outputs[0]).unwrap();
    assert!((made.duration - many as f64 * long).abs() < 0.2, "{}", made.duration);
    assert_eq!(made.fps.round(), 120.0, "as smooth as it was recorded");
}

/// Only the two kinds of text Decant makes, and a project comes back as it was.
#[test]
fn projects_are_written_whole_and_read_back() {
    let d = dir();
    let p = d.path().join("trip é.decant");
    crate::write_text(p.clone(), "{\"decant\":1}".into()).unwrap();
    crate::write_text(p.clone(), "{\"decant\":2}".into()).unwrap();
    assert_eq!(crate::read_project(p).unwrap(), "{\"decant\":2}");
    for bad in ["a.exe", "a.bat", "a"] { assert!(crate::write_text(d.path().join(bad), "x".into()).is_err()); }
    std::fs::write(d.path().join("a.srt"), "1").unwrap();
    assert!(crate::read_project(d.path().join("a.srt")).is_err() && crate::read_project(d.path().join("gone.decant")).is_err());
    assert_eq!(crate::file_stamp(d.path().join("a.srt")).unwrap().1, 1);
    assert_eq!(std::fs::read_dir(d.path()).unwrap().count(), 2, "nothing is left beside them");
}

#[test]
fn passwords_can_be_added_and_taken_off() {
    let d = dir();
    let mut s = blank(d.path());
    s.edit(Edit::AddText { page: 0, x: 0.1, y: 0.1, text: "Secret plan".into(), style: style(20.0) }).unwrap();
    let p = d.path().join("locked é.pdf");
    let word = "pass wörd --x";
    s.set_lock(Some(word.into())).unwrap();
    s.save(&p).unwrap();
    assert!(Session::open(&p, None).is_err() && Session::open(&p, Some("nope".into())).is_err());
    let mut again = Session::open(&p, Some(word.into())).unwrap();
    assert!(again.state().unwrap().locked);
    assert_eq!(texts(&again, 0)[0].0, "Secret plan");
    // Editing, undoing and saving all keep working, and it stays locked until told otherwise.
    again.edit(Edit::AddBlank { at: 1 }).unwrap();
    again.undo().unwrap();
    again.save(&p).unwrap();
    assert!(Session::open(&p, None).is_err());
    again.set_lock(None).unwrap();
    again.save(&p).unwrap();
    assert_eq!(texts(&Session::open(&p, None).unwrap(), 0)[0].0, "Secret plan");
    assert!(s.set_lock(Some(String::new())).is_err() && s.set_lock(Some("a\n--decrypt".into())).is_err());
}

#[test]
fn scans_can_be_read_searched_and_converted() { scans_work() }
/// DECANT_ORT has the runtime, and DECANT_OCR the add-on that reads instead of Windows.
#[test]
#[ignore = "needs the models"]
fn scans_can_be_read_offline() {
    let dir = |n: &str| PathBuf::from(std::env::var_os(n).unwrap());
    crate::addons::stand_in("onnx-directml", dir("DECANT_ORT"));
    crate::addons::stand_in("ocr-offline", dir("DECANT_OCR"));
    ocr::prefer(true);
    scans_work();
    // A full page.
    let d = self::dir();
    let mut s = blank(d.path());
    let say = ["Dear Ms Okafor, thank you for your letter of 3 March 2026.", "The total is £1,204.50 (incl. 20% VAT) for 12 items.", "Größe und Straße: schöne Grüße aus München.", "Café crème, déjà vu, señor Núñez, façade.", "Mail office@example.com or see www.example.com/help", "I don't know; it's \"fine\" - isn't it?"];
    for i in 0..36 { s.edit(Edit::AddText { page: 0, x: 0.1, y: 0.05 + i as f32 * 0.025, text: say[i % 6].into(), style: style(11.0) }).unwrap(); }
    let img = image::load_from_memory(&s.render(0, 2480).unwrap()).unwrap();
    let start = Instant::now();
    let text = ocr::text(&img).unwrap();
    println!("a page in {:.1} s\n{}", start.elapsed().as_secs_f64(), text.lines().take(6).collect::<Vec<_>>().join("\n"));
    assert_eq!(text.lines().count(), 36);
    assert_eq!(text.matches("thank you for your letter of 3 March 2026").count(), 6);
}
fn scans_work() {
    let d = dir();
    let mut s = blank(d.path());
    s.edit(Edit::AddText { page: 0, x: 0.1, y: 0.2, text: "The invoice total is 482 dollars".into(), style: style(18.0) }).unwrap();
    let typed = d.path().join("typed.pdf");
    s.save(&typed).unwrap();
    let real = texts(&s, 0).remove(0).1;
    let png = d.path().join("scan.png");
    std::fs::write(&png, s.render(0, 2480).unwrap()).unwrap();
    assert!(ocr::text(&image::open(&png).unwrap()).unwrap().contains("invoice total is 482"));
    assert!(std::fs::read_to_string(one(&png, "txt")).unwrap().contains("invoice"));
    let scan = one(&png, "pdf");
    assert!(std::fs::read_to_string(one(&scan, "txt")).unwrap().contains("invoice total"));
    assert!(std::fs::read_to_string(one(&scan, "md")).unwrap().contains("invoice total"));

    let mut s = Session::open(&scan, None).unwrap();
    let all = Area { x: 0.05, y: 0.1, w: 0.9, h: 0.3 };
    let before = look(&s, 0, all);
    let stopped = Ctx::new(Arc::new(AtomicBool::new(true)), |_, _| {});
    assert_eq!(s.read_scans(&stopped, |_, _| {}).unwrap_err(), CANCELLED);
    assert!(!s.state().unwrap().can_undo, "stopping leaves it as it was");
    assert_eq!(s.read_scans(&Ctx::silent(), |_, _| {}).unwrap(), 1);
    assert_eq!(look(&s, 0, all), before, "the added text must be invisible");
    let mut back = reopened(&mut s, d.path());
    assert!(pdf::plain_text(&d.path().join("saved.pdf"), &Ctx::silent()).unwrap().contains("invoice total is 482"));
    assert!(texts(&back, 0).is_empty(), "invisible text shouldn't get in the way of clicking");
    // Highlighting snaps to text, so where it lands shows the hidden text is in the right place.
    back.edit(Edit::Highlight { page: 0, area: Area { x: 0.02, y: 0.1, w: 0.96, h: 0.3 }, color: "#ff0000".into() }).unwrap();
    let blue = |x: f32| look(&back, 0, Area { x, y: real.y + real.h * 0.3, w: 0.01, h: real.h * 0.3 })[2];
    assert!(blue(real.x + 0.02) < 120.0 && blue(real.x + real.w - 0.03) < 120.0, "not highlighted");
    assert!(blue(real.x - 0.05) > 250.0 && blue(real.x + real.w + 0.04) > 250.0, "highlighted too far");
    assert!(s.read_scans(&Ctx::silent(), |_, _| {}).is_err(), "nothing left to read");
    // It can be copied, from where the words are.
    let found: Vec<(Area, String)> = s.items(0).unwrap().into_iter().filter_map(|i| match i { Item::Scan { area, text } => Some((area, text)), _ => None }).collect();
    assert_eq!(found.len(), 1, "{found:?}");
    let (area, text) = &found[0];
    assert!(text.contains("invoice total is 482"), "{text}");
    assert!((area.x - real.x).abs() < 0.02 && (area.y - real.y).abs() < 0.02 && (area.w - real.w).abs() < 0.03, "{area:?} {real:?}");
}

#[test]
fn undoing_back_to_the_saved_file_leaves_nothing_to_save() {
    let d = dir();
    let mut s = blank(d.path());
    let add = |s: &mut Session, t: &str| s.edit(Edit::AddText { page: 0, x: 0.1, y: 0.1, text: t.into(), style: style(14.0) }).unwrap();
    let dirty = |s: &Session| s.state().unwrap().dirty;
    assert!(!dirty(&s));
    add(&mut s, "one");
    assert!(dirty(&s));
    s.undo().unwrap();
    assert!(!dirty(&s), "back to how it was opened");
    s.redo().unwrap();
    s.save(&d.path().join("saved.pdf")).unwrap();
    add(&mut s, "two");
    s.undo().unwrap();
    assert!(!dirty(&s), "back to how it was saved");
    s.undo().unwrap();
    assert!(dirty(&s), "the saved file has something this doesn't");
    // As deep as what was saved, but not the same.
    add(&mut s, "three");
    assert!(dirty(&s));
    s.undo().unwrap();
    assert!(dirty(&s));
    s.save(&d.path().join("saved.pdf")).unwrap();
    assert!(s.edit(Edit::AddText { page: 0, x: 0.1, y: 0.1, text: " ".into(), style: style(14.0) }).is_err());
    assert!(!dirty(&s), "an edit that failed changed nothing");
    // A password isn't part of undo, so it counts for itself.
    s.set_lock(Some("pw".into())).unwrap();
    assert!(dirty(&s));
    s.set_lock(None).unwrap();
    assert!(!dirty(&s));
    // Far enough on, and the saved one has dropped off the end.
    for _ in 0..61 { s.edit(Edit::Rotate { pages: vec![0], degrees: 90 }).unwrap(); }
    while s.state().unwrap().can_undo { s.undo().unwrap(); }
    assert!(dirty(&s));
}

#[test]
fn what_a_pattern_finds_can_be_redacted_at_once() {
    let d = dir();
    let mut s = blank(d.path());
    s.edit(Edit::AddBlank { at: 1 }).unwrap();
    let add = |s: &mut Session, page: u16, y: f32, text: &str| s.edit(Edit::AddText { page, x: 0.1, y, text: text.into(), style: style(14.0) }).unwrap();
    add(&mut s, 0, 0.1, "Write to anna@example.com or call +44 20 7946 0958.");
    add(&mut s, 0, 0.3, "Nothing to hide here.");
    add(&mut s, 1, 0.5, "Card 4111 1111 1111 1111, and bob@example.org too.");
    let mails = s.find_pattern("email", "").unwrap();
    assert_eq!(mails.iter().map(|h| h.page).collect::<Vec<_>>(), [0, 1]);
    assert_eq!(mails[0].areas.len(), 1);
    let a = mails[0].areas[0];
    assert!((a.y - 0.1).abs() < 0.03 && a.x > 0.15 && a.w > 0.1 && a.w < 0.4, "{a:?}");
    assert_eq!((s.find_pattern("phone", "").unwrap().len(), s.find_pattern("card", "").unwrap().len(), s.find_pattern("id", "").unwrap().len()), (1, 1, 0));
    assert_eq!(s.find_pattern("custom", r"\b(anna|bob)@").unwrap().len(), 2);
    assert!(s.find_pattern("custom", "[").is_err());
    let pages = mails.into_iter().map(|h| pdf::Marked { page: h.page, areas: h.areas }).collect();
    s.edit(Edit::RedactMany { pages }).unwrap();
    assert!(s.find_pattern("email", "").unwrap().is_empty());
    s.undo().unwrap();
    assert_eq!(s.find_pattern("email", "").unwrap().len(), 2);
}

#[test]
fn redacting_several_pages_is_one_step() {
    let d = dir();
    let mut s = blank(d.path());
    s.edit(Edit::AddBlank { at: 1 }).unwrap();
    for page in 0..2 { s.edit(Edit::AddText { page, x: 0.1, y: 0.1, text: format!("secret {page}"), style: style(20.0) }).unwrap(); }
    let all = vec![Area { x: 0.05, y: 0.05, w: 0.6, h: 0.1 }];
    let on = |pages: &[u16]| Edit::RedactMany { pages: pages.iter().map(|p| pdf::Marked { page: *p, areas: all.clone() }).collect() };
    // The second page doesn't exist, so the first stays as it was too.
    let keys = |s: &Session| s.state().unwrap().pages.iter().map(|p| p.key).collect::<Vec<_>>();
    let before = keys(&s);
    assert!(s.edit(on(&[0, 9])).is_err());
    assert_eq!((texts(&s, 0).len(), keys(&s)), (1, before));
    s.edit(on(&[0, 1])).unwrap();
    assert!((0..2).all(|p| texts(&s, p).is_empty() && look(&s, p, Area { x: 0.1, y: 0.07, w: 0.4, h: 0.05 })[0] < 5.0));
    s.undo().unwrap();
    assert!((0..2).all(|p| texts(&s, p).len() == 1), "one undo brings both back");
    s.redo().unwrap();
    let back = reopened(&mut s, d.path());
    assert!((0..2).all(|p| back.find("secret").unwrap().is_empty() && texts(&back, p).is_empty()));
}

#[test]
fn highlights_follow_turned_pages_and_columns() {
    let d = dir();
    for turn in [0, 90, 180, 270] {
        let mut s = blank(d.path());
        s.edit(Edit::Rotate { pages: vec![0], degrees: turn }).unwrap();
        // Level with each other, in two columns.
        for (x, t) in [(0.1, "left words"), (0.6, "right words")] { s.edit(Edit::AddText { page: 0, x, y: 0.2, text: t.into(), style: style(14.0) }).unwrap(); }
        s.edit(Edit::Highlight { page: 0, area: Area { x: 0.05, y: 0.15, w: 0.9, h: 0.1 }, color: "#00ff00".into() }).unwrap();
        let marks: Vec<Area> = s.items(0).unwrap().into_iter().filter_map(|i| match i { Item::Shape { area, .. } => Some(area), _ => None }).collect();
        assert_eq!(marks.len(), 2, "{turn}: {marks:?}");
        for (m, (t, a, ..)) in marks.iter().zip(texts(&s, 0)) {
            assert!(m.w < 0.35 && m.h < 0.05 && m.x <= a.x + 0.01 && m.x + m.w >= a.x + a.w - 0.01, "{turn} {t}: {m:?} {a:?}");
        }
    }
}

#[test]
fn history_survives_a_damaged_file() {
    let d = dir();
    let home = d.path().join("new folder");
    assert_eq!(crate::past_in(&home).unwrap(), None);
    let list = r#"[{"id":"a","title":"Ünïcode.mp4"}]"#;
    crate::keep_past(&home, list).unwrap();
    assert_eq!(crate::past_in(&home).unwrap().as_deref(), Some(list));
    assert!(crate::keep_past(&home, "not a list").is_err());
    assert_eq!(crate::past_in(&home).unwrap().as_deref(), Some(list), "nonsense is never written over it");
    std::fs::write(home.join("history.json"), "[{\"id\":").unwrap();
    assert_eq!(crate::past_in(&home).unwrap(), None);
    assert!(home.join("history (damaged).json").exists(), "kept to one side");
    assert_eq!(std::fs::read_dir(&home).unwrap().count(), 1, "no scraps left behind");
}

#[test]
#[ignore = "downloads the speech model"]
fn speech_becomes_subtitles() {
    let d = dir();
    let wav = d.path().join("talk.wav");
    let say = format!("Add-Type -AssemblyName System.Speech; $s = New-Object System.Speech.Synthesis.SpeechSynthesizer; $s.SetOutputToWaveFile('{}'); $s.Speak('Welcome to the garden show. Today we are planting tomatoes and carrots.'); $s.Dispose()", wav.display());
    assert!(quiet("powershell.exe").args(["-NoProfile", "-Command", &say]).status().unwrap().success());
    let srt = std::fs::read_to_string(one(&wav, "srt")).unwrap();
    assert!(srt.starts_with("1\r\n00:00:0") && srt.contains(" --> ") && srt.to_lowercase().contains("tomatoes"), "{srt}");
    assert!(std::fs::read_to_string(one(&wav, "txt")).unwrap().to_lowercase().contains("carrots"));
    let hush = d.path().join("hush.wav");
    ffmpeg("-f lavfi -i anullsrc -t 3", &hush);
    assert!(convert(&hush, "srt").unwrap_err().contains("No speech"));
}

// ---- small pictures for lists

#[test]
fn files_with_something_to_show_get_a_small_picture() {
    let d = dir();
    let tall = d.path().join("tall.png");
    ffmpeg("-f lavfi -i testsrc=size=400x1200 -frames:v 1", &tall);
    let short = clip(d.path(), "blink.mp4", "320x180", 1); // nothing is there a second in
    let pdf = d.path().join("doc.pdf");
    let mut s = blank(d.path());
    s.save(&pdf).unwrap();
    let voice = d.path().join("voice.wav");
    ffmpeg("-f lavfi -i sine=duration=1", &voice);
    for f in [&tall, &short, &pdf] {
        let img = image::load_from_memory(&images::thumb(f).unwrap()).unwrap();
        assert!(img.width().max(img.height()) <= 180 && img.width().min(img.height()) >= 50, "{f:?} {}x{}", img.width(), img.height());
    }
    assert!(images::thumb(&voice).is_err(), "sound without a cover has nothing to show");
}

// ---- editing photos

#[test]
fn photos_turn_crop_shrink_and_take_a_mark() {
    let d = dir();
    // Left half red, right half blue, with a green bottom-left corner.
    let img = image::RgbImage::from_fn(400, 200, |x, y| if x < 40 && y > 160 { image::Rgb([0, 255, 0]) } else if x < 200 { image::Rgb([255, 0, 0]) } else { image::Rgb([0, 0, 255]) });
    let src = d.path().join("trip.png");
    img.save(&src).unwrap();
    let run = |edit: photos::Edit| {
        let done = work(&Work::Photo { src: src.clone(), edit }, None, &Ctx::silent()).unwrap();
        (done.outputs[0].clone(), image::open(&done.outputs[0]).unwrap().to_rgb8())
    };
    let (path, turned) = run(photos::Edit { turn: 1, target: "same".into(), quality: 90, ..Default::default() });
    assert_eq!(path.file_name().unwrap(), "trip (edited).png");
    assert_eq!(turned.dimensions(), (200, 400));
    assert_eq!(turned.get_pixel(5, 5).0, [0, 255, 0], "the bottom left goes to the top left");
    assert_eq!(turned.get_pixel(100, 300).0, [0, 0, 255]);
    let (_, flipped) = run(photos::Edit { flip: true, target: "png".into(), ..Default::default() });
    assert_eq!(flipped.get_pixel(395, 195).0, [0, 255, 0]);
    let (path, cropped) = run(photos::Edit { crop: Some(Area { x: 0.5, y: 0.0, w: 0.5, h: 1.0 }), longest: Some(100), target: "jpg".into(), quality: 95, ..Default::default() });
    assert_eq!((ext(&path).as_str(), cropped.dimensions()), ("jpg", (100, 100)));
    assert!(cropped.get_pixel(50, 50).0[2] > 230 && cropped.get_pixel(50, 50).0[0] < 25);
    for place in ["tl", "br", "c", "tile"] {
        let mark = photos::Mark { text: "© Sam & <Co>".into(), place: place.into(), size: 12.0, strength: 100.0 };
        let (_, marked) = run(photos::Edit { mark: Some(mark), target: "png".into(), ..Default::default() });
        let white = |from: (u32, u32), to: (u32, u32)| (from.0..to.0).flat_map(|x| (from.1..to.1).map(move |y| (x, y))).filter(|(x, y)| marked.get_pixel(*x, *y).0.iter().all(|c| *c > 200)).count();
        let (tl, br, middle) = (white((0, 0), (200, 50)), white((200, 150), (400, 200)), white((100, 75), (300, 125)));
        match place { "tl" => assert!(tl > 100 && br == 0 && middle == 0, "{tl} {br} {middle}"), "br" => assert!(br > 100 && tl == 0), "c" => assert!(middle > 100 && tl == 0 && br == 0), _ => assert!(tl > 20 && br > 20 && middle > 20, "{tl} {br} {middle}") }
    }
    no_leftovers(d.path());
}

#[test]
fn a_photo_preview_starts_with_its_real_size() {
    let d = dir();
    let src = d.path().join("big.png");
    image::RgbImage::from_pixel(3200, 1000, image::Rgb([9, 90, 200])).save(&src).unwrap();
    let b = photos::preview(&src, None, &Ctx::silent()).unwrap();
    assert_eq!((u32::from_le_bytes(b[..4].try_into().unwrap()), u32::from_le_bytes(b[4..8].try_into().unwrap())), (3200, 1000));
    assert_eq!(image::load_from_memory(&b[8..]).unwrap().width(), 1600);
}

/// Needs the model, so it only runs when asked. DECANT_MODEL is a folder that has it.
#[test]
#[ignore]
fn backgrounds_are_taken_away() {
    crate::addons::stand_in("bg-remover", std::env::var_os("DECANT_MODEL").unwrap().into());
    for f in std::env::var("DECANT_PHOTOS").unwrap().split(';') {
        let src = PathBuf::from(f);
        for back in ["clear", "#ffffff", "blur"] {
            let t = Instant::now();
            let edit = photos::Edit { back: Some(back.into()), target: "same".into(), quality: 90, ..Default::default() };
            let done = work(&Work::Photo { src: src.clone(), edit }, None, &Ctx::silent()).unwrap();
            println!("{:?} {back} {} ms", done.outputs, t.elapsed().as_millis());
        }
    }
}

// ---- hidden details

/// The notes of a camera: who, where and when, on a photo that's lying on its side.
fn camera_notes() -> Vec<u8> {
    let mut t = b"II*\0\x08\0\0\0".to_vec();
    let entry = |t: &mut Vec<u8>, tag: u16, kind: u16, count: u32, value: u32| { t.extend(tag.to_le_bytes()); t.extend(kind.to_le_bytes()); t.extend(count.to_le_bytes()); t.extend(value.to_le_bytes()); };
    t.extend(4u16.to_le_bytes());
    entry(&mut t, 0x010F, 2, 6, 200);
    entry(&mut t, 0x0112, 3, 1, 6);
    entry(&mut t, 0x8769, 4, 1, 70);
    entry(&mut t, 0x8825, 4, 1, 100);
    t.extend([0; 4]);
    t.resize(70, 0);
    t.extend(1u16.to_le_bytes());
    entry(&mut t, 0x9003, 2, 20, 210);
    t.resize(100, 0);
    t.extend(4u16.to_le_bytes());
    entry(&mut t, 1, 2, 2, u32::from_le_bytes(*b"N\0\0\0"));
    entry(&mut t, 2, 5, 3, 240);
    entry(&mut t, 3, 2, 2, u32::from_le_bytes(*b"W\0\0\0"));
    entry(&mut t, 4, 5, 3, 264);
    t.resize(200, 0);
    t.extend(b"Canon\0");
    t.resize(210, 0);
    t.extend(b"2026:08:14 09:30:05\0");
    t.resize(240, 0);
    for v in [51u32, 1, 30, 1, 0, 1, 0, 1, 7, 1, 30, 1] { t.extend(v.to_le_bytes()); }
    t
}
fn phone_photo(d: &Path) -> PathBuf {
    let plain = d.join("plain.jpg");
    image::RgbImage::from_fn(300, 200, |x, y| image::Rgb([x as u8, y as u8, 60])).save(&plain).unwrap();
    let bytes = std::fs::read(&plain).unwrap();
    let notes = [b"Exif\0\0".to_vec(), camera_notes()].concat();
    let mut all = vec![0xFF, 0xD8, 0xFF, 0xE1];
    all.extend((notes.len() as u16 + 2).to_be_bytes());
    all.extend(notes);
    all.extend([0xFF, 0xFE, 0, 9]);
    all.extend(b"my home");
    all.extend(&bytes[2..]);
    all.extend(b"a hidden video after the end");
    let out = d.join("IMG_1.jpg");
    std::fs::write(&out, all).unwrap();
    std::fs::remove_file(plain).unwrap();
    out
}
fn cleaned(src: &Path) -> Done { work(&Work::Clean { src: src.into() }, None, &Ctx::silent()).unwrap_or_else(|e| panic!("{}: {e}", src.display())) }

#[test]
fn photos_lose_their_notes_but_not_a_single_pixel() {
    let d = dir();
    let src = phone_photo(d.path());
    let found = clean::find(&src).unwrap();
    let value = |n: &str| found.iter().find(|f| f.name == n).map(|f| f.value.as_str());
    assert_eq!((value("Location"), value("Camera"), value("Date taken"), value("Comment")), (Some("51.50000, -0.12500"), Some("Canon"), Some("2026:08:14 09:30:05"), Some("my home")), "{found:?}");
    assert!(value("Extra data after the photo").is_some());
    let done = cleaned(&src);
    assert!(done.note.starts_with("Removed: Location, Camera, Date taken (+2)"), "{}", done.note);
    let clean = std::fs::read(&done.outputs[0]).unwrap();
    for gone in [&b"Canon"[..], b"my home", b"hidden video", b"2026:08"] { assert!(!clean.windows(gone.len()).any(|w| w == gone)); }
    // Read by the app itself, which turns photos the way their one remaining note says.
    let (before, after) = (one(&src, "png"), one(&done.outputs[0], "png"));
    let (a, b) = (image::open(before).unwrap(), image::open(after).unwrap());
    assert_eq!((a.width(), a.height()), (200, 300), "still upright");
    assert!(a.to_rgb8() == b.to_rgb8(), "the picture itself is untouched");
    assert_eq!(cleaned(&done.outputs[0]).outputs.len(), 0, "nothing left to clean");
    // And on a page of a PDF it's the right way up as well.
    assert_eq!(images::size(&src).unwrap(), (200, 300));
    let mut s = blank(d.path());
    s.edit(Edit::AddImage { page: 0, area: Area { x: 0.2, y: 0.2, w: 0.2, h: 0.2 }, path: Some(src.clone()), data: None }).unwrap();
    let (left, right) = (look(&s, 0, Area { x: 0.21, y: 0.3, w: 0.01, h: 0.01 }), look(&s, 0, Area { x: 0.38, y: 0.3, w: 0.01, h: 0.01 }));
    assert!((left[0] - right[0]).abs() < 30.0 && (left[1] - right[1]).abs() > 100.0, "lying on its side: {left:?} {right:?}");
    assert!(src.exists());
}

/// Whatever gets taken out has to be found first, or the file would be called clean and left as it is.
#[test]
fn nothing_hidden_passes_as_clean() {
    let d = dir();
    let p = |n: &str| d.path().join(n);
    let has = |f: &Path, name: &str| clean::find(f).unwrap().into_iter().find(|x| x.name == name).map(|x| x.value);
    let gone = |f: &Path, words: &[u8]| {
        let out = cleaned(f).outputs.pop().unwrap_or_else(|| panic!("{} was called clean", f.display()));
        assert!(clean::find(&out).unwrap().is_empty() && !std::fs::read(&out).unwrap().windows(words.len()).any(|w| w == words), "{}", f.display());
        out
    };
    let plain = p("plain.jpg");
    image::RgbImage::from_pixel(40, 30, image::Rgb([90, 120, 60])).save(&plain).unwrap();
    assert_eq!(clean::find(&plain).unwrap(), vec![]);
    let bytes = std::fs::read(&plain).unwrap();
    let noted = |name: &str, marker: u8, data: &[u8]| {
        let all = [&[0xFF, 0xD8, 0xFF, marker][..], &(data.len() as u16 + 2).to_be_bytes(), data, &bytes[2..]].concat();
        std::fs::write(p(name), all).unwrap();
        p(name)
    };
    let entry = |tag: u16, kind: u16, count: u32, v: u32| [&tag.to_le_bytes()[..], &kind.to_le_bytes(), &count.to_le_bytes(), &v.to_le_bytes()].concat();
    // Only which way up it is, and a small copy from before it was cropped.
    let small = b"\xFF\xD8 an uncropped face";
    let exif = [&b"Exif\0\0II*\0\x08\0\0\0\x01\0"[..], &entry(0x0112, 3, 1, 1), &26u32.to_le_bytes(), &[2, 0], &entry(0x0201, 4, 1, 56), &entry(0x0202, 4, 1, small.len() as u32), &[0; 4], small].concat();
    let f = noted("cropped.jpg", 0xE1, &exif);
    assert!(has(&f, "Hidden preview").is_some());
    gone(&f, b"uncropped face");
    // What's typed into its Properties in Windows.
    let wide: Vec<u8> = "Sam's flat\0".encode_utf16().flat_map(u16::to_le_bytes).collect();
    let exif = [&b"Exif\0\0II*\0\x08\0\0\0\x01\0"[..], &entry(0x9C9C, 1, wide.len() as u32, 26), &[0; 4], &wide].concat();
    let f = noted("typed.jpg", 0xE1, &exif);
    assert_eq!(has(&f, "Comments").as_deref(), Some("Sam's flat"));
    gone(&f, &wide[..10]);
    // A camera's own block, and a small copy in the very first one.
    gone(&noted("odd.jpg", 0xE5, b"a serial number"), b"serial");
    gone(&noted("first.jpg", 0xE0, b"JFXX\0\x10 a tiny face"), b"tiny face");
    // Squeezed words in a PNG, in both of the ways there are, and another photo's notes written out as letters.
    let png = p("plain.png");
    image::RgbImage::from_pixel(20, 20, image::Rgb([1, 2, 3])).save(&png).unwrap();
    let b = std::fs::read(&png).unwrap();
    let squeeze = |w: &[u8]| { let mut e = flate2::write::ZlibEncoder::new(vec![], Default::default()); std::io::Write::write_all(&mut e, w).unwrap(); e.finish().unwrap() };
    let with = |name: &str, kind: &[u8], data: Vec<u8>, after: &[u8]| {
        std::fs::write(p(name), [&b[..33], &(data.len() as u32).to_be_bytes(), kind, &data, &[0; 4], &b[33..], after].concat()).unwrap();
        p(name)
    };
    let f = with("z.png", b"zTXt", [&b"Author\0\0"[..], &squeeze(b"Ren\xE9")].concat(), b"");
    assert_eq!(has(&f, "Author").as_deref(), Some("Ren\u{e9}"));
    gone(&f, b"Author");
    let f = with("i.png", b"iTXt", [&b"Comment\0\x01\0en\0\0"[..], &squeeze("caf\u{e9} at home".as_bytes())].concat(), b"");
    assert_eq!(has(&f, "Comment").as_deref(), Some("caf\u{e9} at home"));
    let raw = [b"Exif\0\0".to_vec(), camera_notes()].concat();
    let hex = format!("\nexif\n{:8}\n{}\n", raw.len(), raw.chunks(36).map(|l| l.iter().map(|b| format!("{b:02x}")).collect::<String>()).collect::<Vec<_>>().join("\n"));
    let f = with("raw.png", b"zTXt", [&b"Raw profile type exif\0\0"[..], &squeeze(hex.as_bytes())].concat(), b"");
    assert_eq!(has(&f, "Location").as_deref(), Some("51.50000, -0.12500"));
    gone(&f, b"Raw profile");
    gone(&with("after.png", b"tEXt", b"a\0b".to_vec(), b"hidden after the end"), b"hidden after");
    // One short field of someone's own in a document.
    std::fs::write(p("letter.md"), "Hello there.").unwrap();
    let docx = one(&p("letter.md"), "docx");
    let mut zip = zip::ZipWriter::new_append(std::fs::OpenOptions::new().read(true).write(true).open(&docx).unwrap()).unwrap();
    if zip.start_file("docProps/custom.xml", zip::write::SimpleFileOptions::default()).is_ok() {
        std::io::Write::write_all(&mut zip, b"<Properties><property name=\"Client\"><vt:lpwstr>Sam</vt:lpwstr></property></Properties>").unwrap();
        zip.finish().unwrap();
        assert!(has(&docx, "Custom properties").is_some());
    }
    // Anyone's own name for it, and a picture of the first page.
    let bare = r#"<Properties xmlns="x"></Properties>"#;
    for (n, own, is) in [(1, r#"<op:Properties xmlns:op="x"><op:property name="Client"/></op:Properties>"#, true), (2, "<Properties><!--Sam--></Properties>", true), (3, bare, false)] {
        let f = p(&format!("own{n}.docx"));
        std::fs::copy(&docx, &f).unwrap();
        remade(&f, &[("docProps/custom.xml", own.as_bytes())]);
        assert_eq!(has(&f, "Custom properties").is_some(), is, "{own}");
    }
    let f = p("preview.docx");
    std::fs::copy(&docx, &f).unwrap();
    let rels = zip::ZipArchive::new(std::fs::File::open(&f).unwrap()).unwrap().by_name("_rels/.rels").map(|mut r| { let mut s = String::new(); std::io::Read::read_to_string(&mut r, &mut s).unwrap(); s }).unwrap();
    let rels = rels.replace("</Relationships>", r#"<Relationship Id="rId99" Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/thumbnail" Target="docProps/thumbnail.jpeg"/></Relationships>"#);
    remade(&f, &[("docProps/thumbnail.jpeg", b"PREVIEW-BYTES"), ("_rels/.rels", rels.as_bytes())]);
    assert!(has(&f, "Hidden preview").is_some());
    let out = gone(&f, b"PREVIEW-BYTES");
    let mut zip = zip::ZipArchive::new(std::fs::File::open(&out).unwrap()).unwrap();
    assert!(zip.by_name("docProps/thumbnail.jpeg").is_err());
    let mut left = String::new();
    std::io::Read::read_to_string(&mut zip.by_name("_rels/.rels").unwrap(), &mut left).unwrap();
    assert!(!left.contains("thumbnail") && left.contains("officeDocument"), "{left}");
    assert!(std::fs::read_to_string(one(&out, "txt")).unwrap().contains("Hello there"));
    // A PDF whose only notes are in Adobe's format.
    let notes = "<x:xmpmeta xmlns:x='adobe:ns:meta/'>SAM-WAS-HERE</x:xmpmeta>";
    let pdf = p("notes.pdf");
    std::fs::write(&pdf, written(&["<</Type/Catalog/Pages 2 0 R/Metadata 4 0 R>>".into(), "<</Type/Pages/Kids[3 0 R]/Count 1/MediaBox[0 0 200 200]>>".into(), "<</Type/Page/Parent 2 0 R>>".into(), format!("<</Type/Metadata/Subtype/XML/Length {}>>stream\n{notes}\nendstream", notes.len())], "")).unwrap();
    assert_eq!(clean::find(&pdf).unwrap(), [clean::Detail { name: "Editing notes".into(), value: "XMP".into() }]);
    gone(&pdf, b"SAM-WAS-HERE");
    // A see-through photo that has to be made anew stays see-through.
    let tif = p("logo.tif");
    image::RgbaImage::from_pixel(30, 30, image::Rgba([200, 10, 10, 90])).save(&tif).unwrap();
    let mut all = std::fs::read(&tif).unwrap();
    all.extend(b"<x:xmpmeta Sam");
    std::fs::write(&tif, all).unwrap();
    let out = gone(&tif, b"Sam");
    assert_eq!((ext(&out).as_str(), image::open(&out).unwrap().to_rgba8().get_pixel(5, 5)[3]), ("png", 90));
}

/// Puts these parts into a zipped file, in place of any with the same name.
fn remade(file: &Path, parts: &[(&str, &[u8])]) {
    use std::io::Write;
    let mut from = zip::ZipArchive::new(std::io::Cursor::new(std::fs::read(file).unwrap())).unwrap();
    let mut to = zip::ZipWriter::new(std::fs::File::create(file).unwrap());
    for n in 0..from.len() {
        let f = from.by_index_raw(n).unwrap();
        if !parts.iter().any(|(name, _)| f.name().unwrap() == *name) { to.raw_copy_file(f).unwrap(); }
    }
    for (name, data) in parts { to.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap(); to.write_all(data).unwrap(); }
    to.finish().unwrap();
}

#[test]
fn every_kind_of_file_can_be_cleaned() {
    let d = dir();
    let p = |n: &str| d.path().join(n);
    // PNG with words in it, the way picture generators leave their prompts.
    let png = p("art.png");
    image::RgbImage::from_pixel(50, 50, image::Rgb([1, 2, 3])).save(&png).unwrap();
    let b = std::fs::read(&png).unwrap();
    let words = b"tEXtprompt\0a secret cat";
    let mut with = b[..33].to_vec();
    with.extend((words.len() as u32 - 4).to_be_bytes());
    with.extend(words);
    with.extend([0; 4]);
    with.extend(&b[33..]);
    std::fs::write(&png, with).unwrap();
    ffmpeg("-f lavfi -i testsrc=s=160x120:r=10:d=1 -f lavfi -i sine=d=1 -metadata location=+51.5-000.1/ -metadata artist=Sam -metadata creation_time=2026-08-14T09:30:00Z -c:v libx264 -c:a aac -shortest", &p("clip.mp4"));
    ffmpeg("-f lavfi -i sine=d=1 -metadata artist=Sam -metadata title=Demo", &p("song.mp3"));
    ffmpeg("-f lavfi -i sine=d=1 -metadata artist=Sam", &p("song.flac"));
    ffmpeg("-f lavfi -i sine=d=1 -metadata artist=Sam", &p("song.ogg"));
    std::fs::write(p("letter.md"), "---\nauthor: Sam Secret\ntitle: Letter\n---\n\nHello there.").unwrap();
    let docx = one(&p("letter.md"), "docx");
    std::fs::write(p("report.md"), "---\ntitle: Sam Report\n---\n\nPage words").unwrap();
    let pdf = one(&p("report.md"), "pdf");
    for f in [png, p("clip.mp4"), p("song.mp3"), p("song.flac"), p("song.ogg"), docx, pdf] {
        assert!(!clean::find(&f).unwrap().is_empty(), "{} has something to find", f.display());
        let out = cleaned(&f).outputs[0].clone();
        let left = clean::find(&out).unwrap();
        assert!(left.is_empty(), "{}: {left:?}", f.display());
        let all = std::fs::read(&out).unwrap();
        for w in [&b"Sam"[..], b"secret cat", b"+51.5"] { assert!(!all.windows(w.len()).any(|x| x == w), "{}", f.display()); }
        // Still a working file.
        match ext(&out).as_str() {
            "png" => assert_eq!(image::open(&out).unwrap().width(), 50),
            "docx" => assert!(std::fs::read_to_string(one(&out, "txt")).unwrap().contains("Hello there")),
            "pdf" => assert!(pdf::plain_text(&out, &Ctx::silent()).unwrap().contains("Page words")),
            _ => assert!((media::probe(&out).unwrap().duration - 1.0).abs() < 0.2),
        }
    }
    no_leftovers(d.path());
}

// ---- editing sound

/// The loudest the file gets between two moments, as the editor's bars show it: 255 is full, and each 5.3 below that is a decibel.
fn loud(p: &Path, track: usize, from: f64, to: f64) -> i32 {
    let long = media::probe(p).unwrap().duration;
    let w = sound::wave(p, track, long, &Ctx::silent()).unwrap();
    let i = |t: f64| ((t / long * w.len() as f64) as usize).min(w.len() - 1);
    w[i(from)..=i(to)].iter().copied().max().unwrap().into()
}
fn piece(src: &Path, track: usize, start: f64, end: f64, at: f64, gain: f64) -> edit::Piece { edit::Piece { src: src.into(), track, start, end, at, gain, speed: 1.0 } }
fn sounding(rows: Vec<edit::Row>, length: f64, target: &str) -> edit::Edit {
    edit::Edit { from: None, clips: vec![], rows, length, fade_in: 0.0, fade_out: 0.0, even: false, captions: vec![], target: target.into(), name: "made".into(), gpu: false, fast: false, style: Default::default(), lut: None, double: None, enlarge: None }
}

#[test]
fn sound_is_cut_moved_faded_and_evened_out() {
    let d = dir();
    let (a, b) = (d.path().join("loud.wav"), d.path().join("quiet.mp3"));
    ffmpeg("-f lavfi -i sine=440:d=4 -af volume=12dB", &a);
    ffmpeg("-f lavfi -i sine=880:d=3 -af volume=-20dB", &b);
    let row = |pieces| edit::Row { duck: false, pieces };
    let run = |e| { let o = edited(e).unwrap().outputs[0].clone(); let long = media::probe(&o).unwrap().duration; (o, long) };

    let (out, long) = run(edit::Edit { fade_in: 1.0, fade_out: 0.5, ..sounding(vec![row(vec![piece(&a, 0, 1.0, 3.5, 0.0, 0.0)])], 2.5, "mp3") });
    assert_eq!(out.file_name().unwrap(), "made.mp3");
    assert!((long - 2.5).abs() < 0.1, "{long}");
    let (a0, a1, a2) = (loud(&out, 0, 0.0, 0.04), loud(&out, 0, 1.2, 1.6), loud(&out, 0, 2.44, 2.49));
    assert!(a0 + 40 < a1 && a2 + 20 < a1, "{a0} {a1} {a2}");

    // A hole cut out of the middle stays silent if what follows wasn't moved up.
    let (out, long) = run(sounding(vec![row(vec![piece(&a, 0, 0.0, 1.0, 0.0, 0.0), piece(&a, 0, 2.0, 4.0, 2.0, 0.0)])], 4.0, "wav"));
    assert!((long - 4.0).abs() < 0.05 && loud(&out, 0, 1.1, 1.9) == 0 && loud(&out, 0, 2.1, 3.9) > 200, "{long} {} {}", loud(&out, 0, 1.1, 1.9), loud(&out, 0, 2.1, 3.9));

    // Auto volume, as the page does it: each file is measured, then all of it is evened out.
    let both = |x, y| vec![row(vec![piece(&a, 0, 0.0, 4.0, 0.0, x), piece(&b, 0, 0.0, 3.0, 4.0, y)])];
    let (plain, _) = run(sounding(both(0.0, 0.0), 7.0, "wav"));
    let (even, _) = run(edit::Edit { even: true, ..sounding(both(sound::level(&a, 0, 0.0, 4.0), sound::level(&b, 0, 0.0, 3.0)), 7.0, "flac") });
    assert!(loud(&even, 0, 5.5, 6.5) > loud(&plain, 0, 5.5, 6.5) + 20, "the quiet part comes up");
    assert!((sound::level(&b, 0, 0.0, 3.0) - sound::level(&a, 0, 0.0, 3.0) - 32.0).abs() < 1.5, "levels are 32 dB apart");
    assert!(edited(sounding(vec![], 3.0, "mp3")).is_err());
    no_leftovers(d.path());
}

#[test]
fn rows_are_heard_together_and_music_makes_way_for_voices() {
    let d = dir();
    let (voice, music) = (d.path().join("voice.wav"), d.path().join("music.wav"));
    ffmpeg("-f lavfi -i sine=300:d=2 -af volume=6dB", &voice);
    ffmpeg("-f lavfi -i sine=3000:d=6", &music);
    let run = |duck| {
        let rows = vec![edit::Row { duck: false, pieces: vec![piece(&voice, 0, 0.0, 2.0, 2.0, 0.0)] }, edit::Row { duck, pieces: vec![piece(&music, 0, 0.0, 6.0, 0.0, 0.0)] }];
        let out = edited(sounding(rows, 6.0, "wav")).unwrap().outputs[0].clone();
        // Only the music's own tone is measured.
        let high = d.path().join(format!("high {duck}.wav"));
        assert!(quiet(tool("ffmpeg.exe")).args(["-y", "-loglevel", "error", "-i"]).arg(&out).args(["-af", "highpass=f=1500:p=2,highpass=f=1500:p=2"]).arg(&high).status().unwrap().success());
        (loud(&high, 0, 0.5, 1.5), loud(&high, 0, 3.0, 3.8), loud(&high, 0, 5.0, 5.8))
    };
    let (before, during, after) = run(false);
    assert!((before - during).abs() < 8 && (before - after).abs() < 8, "{before} {during} {after}");
    let (before, during, after) = run(true);
    assert!(during + 25 < before && (before - after).abs() < 10, "{before} {during} {after}");
}

#[test]
fn every_audio_track_can_be_used_by_itself() {
    let d = dir();
    let src = d.path().join("replay.mp4");
    ffmpeg("-f lavfi -i testsrc2=s=320x180:r=30:d=3 -f lavfi -i sine=300:d=3 -f lavfi -i anullsrc=r=48000:cl=stereo -map 0 -map 1 -map 2 -shortest -c:v libx264 -preset ultrafast -c:a aac -disposition:a:1 0 -metadata:s:a:0 handler_name=Mix -metadata:s:a:1 handler_name=Microphone", &src);
    assert_eq!(media::probe(&src).unwrap().tracks, ["Mix", "Microphone"]);
    let mut e = editing(vec![cutting(&src, 0.5, 2.5, None)], false, false);
    assert!(loud(&edited(e.clone()).unwrap().outputs[0], 0, 0.5, 1.5) > 150);
    e.rows[0].pieces[0].track = 1;
    assert_eq!(loud(&edited(e).unwrap().outputs[0], 0, 0.5, 1.5), 0);
    let one = edit::track(&src, 1, &Ctx::silent()).unwrap();
    let i = media::probe(&one).unwrap();
    assert!(i.video.is_empty() && (i.duration - 3.0).abs() < 0.2);
}

#[test]
fn captions_are_drawn_and_a_limit_is_kept() {
    let d = dir();
    let src = d.path().join("dark.mp4");
    ffmpeg("-f lavfi -i color=black:s=640x360:r=30:d=4 -pix_fmt yuv420p", &src);
    let word = |from: f64, text: &str| edit::Word { from, to: from + 0.4, text: text.into() };
    // The folder has every letter that means something to ffmpeg's filters.
    let odd = d.path().join("it's, [odd]; 100%");
    std::fs::create_dir(&odd).unwrap();
    let e = edit::Edit { captions: vec![vec![word(1.0, "Hello"), word(1.5, "there")]], ..editing(vec![cutting(&src, 0.0, 4.0, None)], false, false) };
    let out = work(&Work::Edit { edit: Box::new(e.clone()), fit: None }, Some(&odd), &Ctx::silent()).unwrap().outputs[0].clone();
    let white = |t| image::load_from_memory(&video::frame(&out, t).unwrap()).unwrap().to_luma8().pixels().filter(|p| p[0] > 200).count();
    assert!(white(0.5) == 0 && white(1.95) > 150 && white(3.0) == 0, "{} {} {}", white(0.5), white(1.95), white(3.0));

    let noisy = d.path().join("noisy.mp4");
    ffmpeg("-f lavfi -i nullsrc=s=640x360:r=30:d=4,geq=random(1)*255:128:128 -c:v libx264 -preset ultrafast -crf 10 -pix_fmt yuv420p", &noisy);
    let fit = media::Compress { target_mb: Some(1.0), quality: 50, hevc: false, max_height: None, gpu: false };
    let r = work(&Work::Edit { edit: Box::new(editing(vec![cutting(&noisy, 0.0, 4.0, None)], false, false)), fit: Some(fit) }, None, &Ctx::silent()).unwrap();
    let long = std::fs::metadata(&r.outputs[0]).unwrap().len();
    // A megabyte is 1,048,576 bytes, as Windows counts them.
    assert!(long <= 1_048_576, "{long}");
    assert_eq!((r.outputs.len(), r.before, r.after), (1, None, Some(long)));
    assert_eq!(r.outputs[0].file_name().unwrap(), "made.mp4");
    no_leftovers(d.path());
}

#[test]
fn a_song_loses_its_vocals_and_mono_says_why_not() {
    let d = dir();
    let (song, mono) = (d.path().join("song.wav"), d.path().join("mono.wav"));
    ffmpeg("-f lavfi -i sine=440:d=4 -f lavfi -i sine=1000:d=4 -filter_complex [0:a][1:a]amerge=inputs=2,pan=stereo|c0=c0+c1|c1=c0", &song);
    ffmpeg("-f lavfi -i sine=440:d=2 -ac 2", &mono);
    let out = edit::vocals(&song, 0, false, false, &Ctx::silent()).unwrap();
    assert!((media::probe(&out).unwrap().duration - 4.0).abs() < 0.03);
    // All that was on the right was the voice.
    let right = d.path().join("right.wav");
    ffmpeg(&format!("-i {} -af pan=mono|c0=c1", out.display().to_string().replace('\\', "/")), &right);
    assert!(loud(&right, 0, 1.0, 3.0) < 90 && loud(&out, 0, 1.0, 3.0) > 110, "{} {}", loud(&right, 0, 1.0, 3.0), loud(&out, 0, 1.0, 3.0));
    assert!(edit::vocals(&mono, 0, false, false, &Ctx::silent()).unwrap_err().contains("mono"));
    // It's saved beside the song, not beside Decant's own copy of it without vocals.
    let row = edit::Row { duck: false, pieces: vec![edit::Piece { src: out, track: 0, start: 0.0, end: 4.0, at: 0.0, gain: 0.0, speed: 1.0 }] };
    edited(edit::Edit { from: Some(song), ..sounding(vec![row], 4.0, "mp3") }).unwrap();
    assert!(d.path().join("made.mp3").exists());
}

// ---- new names

#[test]
fn names_follow_the_pattern_and_clashes_are_caught() {
    let d = dir();
    let make = |n: &str| { let p = d.path().join(n); std::fs::write(&p, n).unwrap(); p };
    let files = [make("b.txt"), make("IMG {date}.TXT"), make("a.txt")];
    let photo = phone_photo(d.path());
    let to = |files: &[PathBuf], r: rename::Rule| rename::plan(files, &r).into_iter().map(|r| r.problem.unwrap_or(r.to)).collect::<Vec<_>>();
    let rule = |pattern: &str| rename::Rule { pattern: pattern.into(), start: 1, ..Default::default() };
    assert_eq!(to(&files, rule("Trip {number}")), ["Trip 1.txt", "Trip 2.TXT", "Trip 3.txt"]);
    assert_eq!(to(&files, rename::Rule { digits: 3, start: 9, find: "IMG ".into(), case: "upper".into(), ..rule("{name}-{number}") }), ["B-009.txt", "{DATE}-010.TXT", "A-011.txt"]);
    assert_eq!(to(&[photo], rule("{date} {time}")), ["2026-08-14 09-30-05.jpg"]);
    // A camera can write anything where the date goes.
    let odd = d.path().join("odd.jpg");
    let bytes = std::fs::read(d.path().join("IMG_1.jpg")).unwrap();
    let i = bytes.windows(10).position(|w| w == b"2026:08:14").unwrap();
    std::fs::write(&odd, [&bytes[..i], "2026é08é1".as_bytes(), &bytes[i + 11..]].concat()).unwrap();
    assert!(to(&[odd], rule("{date}"))[0].ends_with(".jpg"));
    assert_eq!(to(&files[..2], rule("same"))[0], "Another file would get the same name");
    assert_eq!(to(&files[..1], rule("a")), ["A file with this name already exists"]);
    assert_eq!(to(&files[..1], rule("what?")), ["File names can't contain ?"]);
    assert_eq!(to(&files[..1], rule("  ")), ["The name would be empty"]);
    assert_eq!(to(&files[..1], rule("con")), ["Windows reserves this name"]);
    // Two files swap names, and it can all be taken back.
    let swap = vec![(files[0].clone(), files[2].clone()), (files[2].clone(), files[0].clone())];
    rename::apply(&swap).unwrap();
    assert_eq!(std::fs::read_to_string(&files[0]).unwrap(), "a.txt");
    rename::apply(&swap.iter().map(|(a, b)| (b.clone(), a.clone())).collect::<Vec<_>>()).unwrap();
    assert_eq!(std::fs::read_to_string(&files[0]).unwrap(), "b.txt");
    // One that's in use stops everything, and the others get their old names back.
    use std::os::windows::fs::OpenOptionsExt;
    let held = std::fs::OpenOptions::new().read(true).share_mode(1).open(&files[2]).unwrap();
    let e = rename::apply(&[(files[0].clone(), d.path().join("x.txt")), (files[2].clone(), d.path().join("y.txt"))]).unwrap_err();
    assert!(e.contains("a.txt couldn't be renamed"), "{e}");
    drop(held);
    assert!(files.iter().all(|f| f.exists()) && !d.path().join("x.txt").exists());
}

// ---- what new files take over

/// Runs one job written the way the page writes it, to try the engine on any file by hand.
/// DECANT_JOB is the job, DECANT_OUT the folder to save in.
#[test]
#[ignore = "only for trying things by hand"]
fn run_a_job() {
    for job in std::env::var("DECANT_JOB").unwrap().lines() {
        let t = std::time::Instant::now();
        let done = work(&serde_json::from_str(job).unwrap(), std::env::var_os("DECANT_OUT").map(PathBuf::from).as_deref(), &Ctx::silent());
        println!("{} ms {done:?}", t.elapsed().as_millis());
    }
}

/// Notes written the other way round (Motorola), with a small picture and a maker's block that mustn't come along.
fn turned_notes() -> Vec<u8> {
    let mut o = b"MM\0\x2A\0\0\0\x08".to_vec();
    let entry = |o: &mut Vec<u8>, tag: u16, kind: u16, count: u32, v: [u8; 4]| { o.extend(tag.to_be_bytes()); o.extend(kind.to_be_bytes()); o.extend(count.to_be_bytes()); o.extend(v); };
    o.extend(4u16.to_be_bytes());
    entry(&mut o, 0x010F, 2, 4, *b"Cam\0");
    entry(&mut o, 0x0112, 3, 1, [0, 6, 0, 0]);
    entry(&mut o, 0x8769, 4, 1, 62u32.to_be_bytes());
    entry(&mut o, 0x8825, 4, 1, 124u32.to_be_bytes());
    o.extend(0u32.to_be_bytes());
    assert_eq!(o.len(), 62);
    o.extend(3u16.to_be_bytes());
    entry(&mut o, 0x829D, 5, 1, 184u32.to_be_bytes());
    entry(&mut o, 0x9003, 2, 20, 104u32.to_be_bytes());
    entry(&mut o, 0x927C, 7, 4, *b"SECR");
    o.extend(0u32.to_be_bytes());
    assert_eq!(o.len(), 104);
    o.extend(b"2026:08:14 09:30:00\0");
    o.extend(2u16.to_be_bytes());
    entry(&mut o, 1, 2, 2, *b"N\0\0\0");
    entry(&mut o, 2, 5, 3, 160u32.to_be_bytes());
    o.extend(0u32.to_be_bytes());
    o.extend([0; 6]);
    for n in [51u32, 1, 30, 1, 0, 1, 28, 10] { o.extend(n.to_be_bytes()); }
    o
}

#[test]
fn photos_keep_their_notes_but_not_the_private_parts() {
    let old = turned_notes();
    let read = |b: &[u8]| -> Vec<u16> {
        let t = clean::Tiff::open(b).unwrap();
        let main = t.entries(t.start().unwrap());
        main.iter().chain(&t.child(&main, 0x8769)).chain(&t.child(&main, 0x8825)).map(|e| e.tag).collect()
    };
    assert_eq!(read(&keep::rewrite(&old, false).unwrap()), [0x010F, 0x8769, 0x829D, 0x9003]);
    let all = keep::rewrite(&old, true).unwrap();
    assert_eq!(read(&all), [0x010F, 0x8769, 0x8825, 0x829D, 0x9003, 1, 2]);
    assert!(!all.windows(4).any(|w| w == b"SECR"));
    // Anything broken is left out instead of crashing.
    for cut in 0..old.len() { let _ = keep::rewrite(&old[..cut], true); }

    let d = tempfile::tempdir().unwrap();
    let st = Staging::new(d.path()).unwrap();
    let img = image::DynamicImage::ImageRgb8(image::RgbImage::from_fn(64, 40, |x, y| image::Rgb([x as u8 * 3, y as u8 * 6, 90])));
    let src = d.path().join("shot.jpg");
    images::write(&img, &images::About { icc: None, exif: Some(old) }, "jpg", 90, &src, &st, &Ctx::silent()).unwrap();
    for target in ["png", "webp", "jpg"] {
        let made = work(&Work::Convert { src: src.clone(), target: target.into(), quality: 80, model: String::new(), enlarge: None, to: None }, Some(&d.path().join(target)), &Ctx::silent());
        // JPG to JPG isn't offered, so that one is compressed instead.
        let made = made.or_else(|_| work(&Work::Photo { src: src.clone(), edit: photos::Edit { target: "same".into(), quality: 80, ..Default::default() } }, Some(&d.path().join(target)), &Ctx::silent())).unwrap();
        let found = clean::find(&made.outputs[0]).unwrap();
        let has = |n: &str| found.iter().any(|f| f.name == n);
        assert!(has("Camera") && has("Date taken") && !has("Location"), "{target}: {found:?}");
        // Turned upright already, so it has to be taller than wide now, and stay that way when opened again.
        let p = images::load(&made.outputs[0], &st, &Ctx::silent()).unwrap().image;
        assert_eq!((p.width(), p.height()), (40, 64), "{target}");
    }
}

#[test]
fn a_job_keeps_the_choices_it_was_lined_up_with() {
    let d = tempfile::tempdir().unwrap();
    let src = phone_photo(d.path());
    let then = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_500_000_000);
    std::fs::File::options().write(true).open(&src).unwrap().set_modified(then).unwrap();
    let run = |more: &str| {
        let json = format!(r#"{{"kind":"convert","src":{},"target":"png","quality":80{more}}}"#, serde_json::to_string(&src).unwrap());
        let Order { work: w, keep } = serde_json::from_str(&json).unwrap();
        let mut ctx = Ctx::silent();
        ctx.keep = keep;
        let out = work(&w, None, &ctx).unwrap().outputs[0].clone();
        let found = clean::find(&out).unwrap();
        (found.iter().any(|f| f.name == "Location"), found.iter().any(|f| f.name == "Date taken"), std::fs::metadata(&out).unwrap().modified().unwrap() == then)
    };
    assert_eq!(run(r#","model":"","photoInfo":"all","keepDates":true"#), (true, true, true));
    assert_eq!(run(r#","model":"","photoInfo":"none","keepDates":false"#), (false, false, false));
    // From History, before jobs said so themselves: the settings decide.
    assert_eq!(run(""), (false, true, false));
    for old in [r#"{"kind":"download","options":{"url":"https://a.b","audio":null,"maxHeight":null,"subtitles":false,"part":[1,2.5]}}"#, r#"{"kind":"update","photoInfo":"noPlace","keepDates":false}"#] { serde_json::from_str::<Order>(old).unwrap(); }
}

#[test]
fn new_files_can_take_the_old_dates() {
    let d = tempfile::tempdir().unwrap();
    let (a, b) = (d.path().join("a.txt"), d.path().join("b.txt"));
    std::fs::write(&a, "a").unwrap();
    std::fs::write(&b, "b").unwrap();
    let then = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_500_000_000);
    std::fs::File::options().write(true).open(&a).unwrap().set_modified(then).unwrap();
    keep::copy_dates(&a, &[b.clone()]).unwrap();
    assert_eq!(std::fs::metadata(&b).unwrap().modified().unwrap(), then);
    assert_eq!(std::fs::metadata(&b).unwrap().created().unwrap(), std::fs::metadata(&a).unwrap().created().unwrap());
}
#[test]
fn wide_colours_look_the_same_everywhere() {
    let d = tempfile::tempdir().unwrap();
    let st = Staging::new(d.path()).unwrap();
    let img = image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(64, 48, image::Rgb([90, 170, 90])));
    let about = images::About { icc: Some(moxcms::ColorProfile::new_display_p3().encode().unwrap()), exif: None };
    let out = |t: &str| { let o = d.path().join(format!("a.{t}")); images::write(&img, &about, t, 95, &o, &st, &Ctx::silent()).unwrap(); o };
    // These say which colours they use, so the numbers stay as they are.
    for t in ["jpg", "png", "webp"] {
        let all = std::fs::read(out(t)).unwrap();
        assert!(all.windows(4).any(|w| w == b"ICC_" || w == b"iCCP" || w == b"ICCP"), "{t}");
    }
    // These can't. In ordinary colours, this green has less red and more green.
    for t in ["bmp", "tiff", "gif"] {
        let p = image::open(out(t)).unwrap().to_rgb8().get_pixel(9, 9).0;
        assert!(p[0] < 70 && p[1] >= 170, "{t}: {p:?}");
    }
}

#[test]
fn hdr_video_keeps_its_brightness() {
    let d = dir();
    // White as HDR video writes it: 58% of the scale in PQ, 75% in HLG. Shown as it is, that's a dull grey.
    for (curve, level) in [("smpte2084", 572), ("arib-std-b67", 721)] {
        let src = d.path().join(format!("{curve}.mp4"));
        ffmpeg(&format!("-f lavfi -i nullsrc=s=320x240:r=30:d=1,format=yuv420p10le,geq=lum={level}:cb=512:cr=512 -c:v libx265 -preset ultrafast -x265-params log-level=error:colorprim=bt2020:transfer={curve}:colormatrix=bt2020nc -color_primaries bt2020 -color_trc {curve} -colorspace bt2020nc -tag:v hvc1"), &src);
        assert!(media::probe(&src).unwrap().hdr, "{curve}");
        let bright = |p: &Path| image::load_from_memory(&video::frame(p, 0.3).unwrap()).unwrap().to_luma8().get_pixel(40, 40)[0];
        // The frames shown while editing have to match.
        assert!((215..=245).contains(&bright(&src)), "{curve}: {}", bright(&src));
        let small = media::Compress { target_mb: None, quality: 90, hevc: false, max_height: Some(120), gpu: true };
        let st = Staging::new(d.path()).unwrap();
        if let Some(o) = media::compress(&src, &small, &st, &Ctx::silent()).unwrap().output { assert!((215..=245).contains(&bright(&o)) && !media::probe(&o).unwrap().hdr, "{curve} compressed"); }
        for gpu in [false, true] {
            let r = edited(editing(vec![cutting(&src, 0.1, 0.9, None)], gpu, false)).unwrap();
            assert!((215..=245).contains(&bright(&r.outputs[0])), "{curve} edited: {}", bright(&r.outputs[0]));
        }
    }
}

#[test]
fn the_quick_hdr_table_matches_the_slow_sum() {
    let d = dir();
    for (curve, pq) in [("smpte2084", true), ("arib-std-b67", false)] {
        // From black to white, in colours as strong as film and phones record.
        let src = d.path().join(format!("{curve}.mkv"));
        ffmpeg(&format!("-f lavfi -i nullsrc=s=640x360:r=25:d=0.04,format=yuv420p10le,geq=lum=64+876*X/W:cb=512+70*sin(Y/20)*sin(PI*X/W):cr=512+70*cos(Y/33)*sin(PI*X/W) -c:v ffv1"), &src);
        let info = media::Info { hdr: true, pq, ..Default::default() };
        let shown = |f: &str| quiet(tool("ffmpeg.exe")).args(["-v", "error", "-i"]).arg(&src).args(["-vf", &format!("setparams=range=tv:color_primaries=bt2020:color_trc={curve}:colorspace=bt2020nc,{f}"), "-frames:v", "1", "-f", "rawvideo", "-"]).output().unwrap().stdout;
        let quick = shown(media::to_sdr(&info).trim_start_matches(','));
        assert!(media::to_sdr(&info).contains("lut3d"));
        let slow = shown("zscale=t=linear:npl=203,format=gbrpf32le,zscale=p=bt709,tonemap=mobius:param=0.5:peak=4.93:desat=0,zscale=t=bt709:m=bt709:r=tv,format=yuv420p");
        assert_eq!((quick.len(), slow.len()), (640 * 360 * 3 / 2, 640 * 360 * 3 / 2));
        let mut off: Vec<u8> = quick.iter().zip(&slow).map(|(a, b)| a.abs_diff(*b)).collect();
        let mean = off.iter().map(|o| f64::from(*o)).sum::<f64>() / off.len() as f64;
        off.sort_unstable();
        println!("{curve}: {mean:.2} on average, {} at worst for 99%, {} at worst", off[off.len() * 99 / 100], off[off.len() - 1]);
        assert!(mean < 1.0 && off[off.len() * 99 / 100] <= 6, "{curve}");
    }
}

#[test]
fn the_hdr_table_is_kept_anywhere_and_made_again() {
    let d = dir();
    // Everything that means something to ffmpeg's filters.
    let home = d.path().join("it's, [odd]; 100%");
    let at = media::table_in(&home, true).unwrap();
    let made = std::fs::metadata(&at).unwrap().modified().unwrap();
    assert_eq!(media::table_in(&home, true).unwrap(), at);
    assert_eq!(std::fs::metadata(&at).unwrap().modified().unwrap(), made, "it was there already");
    let ok = quiet(tool("ffmpeg.exe")).args(["-v", "error", "-f", "lavfi", "-i", "color=red:s=64x64:d=0.1", "-vf", &format!("format=gbrp10le,lut3d=file={}", edit::quoted(&at)), "-f", "null", "-"]).output().unwrap();
    assert!(ok.status.success(), "{}", String::from_utf8_lossy(&ok.stderr));
    std::fs::remove_dir_all(&home).unwrap();
    assert!(media::table_in(&home, true).unwrap().exists());
}

#[test]
fn an_instant_cut_copies_the_video() {
    let d = dir();
    let src = d.path().join("long.mp4");
    ffmpeg("-f lavfi -i testsrc2=s=640x360:r=30:d=12 -f lavfi -i sine=440:d=12 -c:v libx264 -preset ultrafast -g 60 -c:a aac", &src);
    let r = edited(editing(vec![cutting(&src, 5.0, 9.0, None)], false, true)).unwrap();
    let i = media::probe(&r.outputs[0]).unwrap();
    // Whole pictures come every 2 seconds, so it starts at 4 instead of 5.
    assert!(i.duration > 3.9 && i.duration < 5.2, "{}", i.duration);
    assert_eq!((i.video.as_str(), i.audio.as_str(), i.width), ("h264", "aac", 640));
    // Nothing was encoded again, so the same picture is still exactly the same.
    let md5 = |p: &Path, at: f64| quiet(tool("ffmpeg.exe")).args(["-loglevel", "error", "-ss", &at.to_string(), "-i"]).arg(p).args("-map 0:v -frames:v 1 -f md5 -".split(' ')).output().unwrap().stdout;
    assert_eq!(md5(&r.outputs[0], 0.0), md5(&src, 4.0));
}

#[test]
fn albums_keep_their_cover() {
    let d = dir();
    let src = d.path().join("song.flac");
    ffmpeg("-f lavfi -i sine=440:d=1 -f lavfi -i color=red:s=64x64:d=0.1 -map 0 -map 1 -frames:v 1 -c:v mjpeg -disposition:v attached_pic -metadata title=Song", &src);
    assert!(media::probe(&src).unwrap().cover);
    for target in ["mp3", "m4a"] {
        let r = work(&Work::Convert { src: src.clone(), target: target.into(), quality: 80, model: String::new(), enlarge: None, to: None }, None, &Ctx::silent()).unwrap();
        let i = media::probe(&r.outputs[0]).unwrap();
        assert!(i.cover && i.video.is_empty(), "{target}: {i:?}");
    }
    let r = work(&Work::Convert { src, target: "wav".into(), quality: 80, model: String::new(), enlarge: None, to: None }, None, &Ctx::silent()).unwrap();
    assert!(!media::probe(&r.outputs[0]).unwrap().cover);
}

/// DECANT_PDF is edited the way the page would, and saved beside itself. For checking with other programs.
#[test]
#[ignore = "only for trying things by hand"]
fn edit_a_pdf() {
    let src = PathBuf::from(std::env::var_os("DECANT_PDF").unwrap());
    let mut s = Session::open(&src, None).unwrap();
    for e in std::env::var("DECANT_JOB").unwrap().lines() { s.edit(serde_json::from_str(e).unwrap()).unwrap(); }
    s.undo().unwrap();
    s.redo().unwrap();
    s.save(&src.with_file_name("edited.pdf")).unwrap();
}

/// Two pages made by hand. The first one's secret is also in a form, a note, a bookmark, the title and the tags.
fn secrets() -> Vec<u8> {
    let text = |t: &str| { let c = format!("BT /F 14 Tf 72 700 Td ({t}) Tj ET"); format!("<</Length {}>>stream\n{c}\nendstream", c.len()) };
    let objects = [
        "<</Type/Catalog/Pages 2 0 R/AcroForm<</Fields[8 0 R 9 0 R]/XFA(SECRET-XFA)>>/Outlines 10 0 R/StructTreeRoot 13 0 R/MarkInfo<</Marked true>>>>".to_string(),
        "<</Type/Pages/Kids[3 0 R 4 0 R]/Count 2/MediaBox[0 0 595 842]>>".into(),
        "<</Type/Page/Parent 2 0 R/Contents 5 0 R/Resources<</Font<</F 7 0 R>>>>/Annots[8 0 R]>>".into(),
        "<</Type/Page/Parent 2 0 R/Contents 6 0 R/Resources<</Font<</F 7 0 R>>>>/Annots[9 0 R]>>".into(),
        text("SECRET-4711 Hidden"), text("Second page stays"),
        "<</Type/Font/Subtype/Type1/BaseFont/Helvetica>>".into(),
        "<</Type/Annot/Subtype/Widget/FT/Tx/T(pay)/V(SECRET-FIELD)/Rect[72 600 300 620]/P 3 0 R>>".into(),
        "<</Type/Annot/Subtype/Widget/FT/Tx/T(other)/V(keep me)/Rect[72 600 300 620]/P 4 0 R>>".into(),
        "<</Type/Outlines/First 11 0 R/Last 12 0 R/Count 2>>".into(),
        "<</Title(Case 4711)/Parent 10 0 R/Next 12 0 R/Dest[3 0 R/Fit]>>".into(),
        "<</Title(Other)/Parent 10 0 R/Prev 11 0 R/Dest[4 0 R/Fit]>>".into(),
        "<</Type/StructTreeRoot/K[14 0 R 15 0 R]>>".into(),
        "<</Type/StructElem/S/P/P 13 0 R/Pg 3 0 R/ActualText(SECRET-TAG)>>".into(),
        "<</Type/StructElem/S/P/P 13 0 R/Pg 4 0 R/ActualText(Kept tag)>>".into(),
        "<</Title(SECRET-TITLE)>>".into(),
    ];
    written(&objects, "/Info 16 0 R")
}
/// A PDF with these objects, the first of them its contents.
fn written(objects: &[String], more: &str) -> Vec<u8> {
    let (mut out, mut at) = (b"%PDF-1.7\n".to_vec(), vec![]);
    for (i, o) in objects.iter().enumerate() { at.push(out.len()); out.extend(format!("{} 0 obj\n{o}\nendobj\n", i + 1).bytes()); }
    let table = out.len();
    out.extend(format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).bytes());
    for a in at { out.extend(format!("{a:010} 00000 n \n").bytes()); }
    out.extend(format!("trailer<</Size {}/Root 1 0 R{more}>>\nstartxref\n{table}\n%%EOF", objects.len() + 1).bytes());
    out
}

#[test]
fn what_is_hidden_leaves_no_second_copy() {
    let d = dir();
    let (src, out) = (d.path().join("in.pdf"), d.path().join("out.pdf"));
    std::fs::write(&src, secrets()).unwrap();
    // Everything in the file, unpacked, the way someone looking for it would read it.
    let all = |p: &Path| String::from_utf8_lossy(&quiet(tool("qpdf.exe")).args(["--json-output", "--json-stream-data=inline", "--decode-level=all"]).arg(p).output().unwrap().stdout).into_owned();
    assert!(all(&src).contains("SECRET-FIELD") && all(&src).contains("SECRET-TAG"));

    let mut s = Session::open(&src, None).unwrap();
    assert_eq!(s.find("secret").unwrap().len(), 1);
    assert_eq!(s.find("SECOND PAGE").unwrap()[0].page, 1);
    let redact = || Edit::Redact { page: 0, areas: vec![Area { x: 0.1, y: 0.14, w: 0.4, h: 0.05 }] };
    s.edit(redact()).unwrap();
    s.undo().unwrap();
    s.redo().unwrap();
    s.save(&out).unwrap();
    let left = all(&out);
    assert!(!left.contains("SECRET") && !left.contains("4711") && !left.contains("Kept tag"), "{left}");
    assert!(left.contains("keep me") && left.contains("u:Redacted") && left.contains("u:Other"));
    assert!(s.find("secret").unwrap().is_empty());

    let mut s = Session::open(&src, None).unwrap();
    s.edit(Edit::DeletePages { pages: vec![0] }).unwrap();
    s.save(&out).unwrap();
    let left = all(&out);
    assert!(!left.contains("SECRET-FIELD") && !left.contains("SECRET-TAG") && !left.contains("SECRET-XFA"), "{left}");
    assert!(left.contains("keep me") && left.contains("Kept tag"));

    // Nothing was taken away, so nothing else may be.
    let mut s = Session::open(&src, None).unwrap();
    s.edit(redact()).unwrap();
    s.undo().unwrap();
    s.save(&out).unwrap();
    assert!(all(&out).contains("SECRET-FIELD") && all(&out).contains("SECRET-TITLE"));
}

// ---- clips

#[test]
fn a_file_in_use_for_a_moment_is_waited_for() {
    use std::os::windows::fs::OpenOptionsExt;
    let d = tempfile::tempdir().unwrap(); let (a, b) = (d.path().join("a.mp4"), d.path().join("b.mp4"));
    std::fs::write(&a, "x").unwrap();
    let busy = std::fs::OpenOptions::new().read(true).share_mode(1).open(&a).unwrap();
    let t = std::thread::spawn(move || { std::thread::sleep(std::time::Duration::from_millis(500)); drop(busy); });
    crate::rename::apply(&[(a.clone(), b.clone())]).unwrap(); t.join().unwrap();
    assert!(b.exists() && !a.exists());
}
#[test]
fn clips_are_cut_quickly_and_keep_their_tracks() {
    let d = dir();
    let src = d.path().join("My Game 2027-01-01 18-22-11.mp4");
    // A mix, a low note for the PC and a high one for the microphone.
    ffmpeg("-f lavfi -i testsrc2=s=320x240:r=30:d=6 -f lavfi -i sine=300:d=6 -f lavfi -i sine=2000:d=6 -filter_complex [1:a][2:a]amix=inputs=2:normalize=0[m] -map 0:v -map [m] -map 1:a -map 2:a -disposition:a 0 -disposition:a:0 default -g 60 -pix_fmt yuv420p -metadata:s:a:0 handler_name=Mix -metadata:s:a:1 handler_name=PC -metadata:s:a:2 handler_name=Microphone", &src);
    assert_eq!(media::probe(&src).unwrap().tracks, ["Mix", "PC", "Microphone"]);
    std::fs::write(d.path().join("Recording 2027-01-01 18-30-00 (recording).mp4"), "x").unwrap();
    std::fs::write(d.path().join("notes.txt"), "x").unwrap();
    let all = clips::library(d.path());
    assert_eq!(all.len(), 1);
    assert_eq!((&*all[0].title, all[0].taken.as_deref(), &*all[0].rest), ("My Game", Some("2027-01-01T18:22:11"), ""));
    let cut = |start, end, tracks: Option<Vec<usize>>| {
        let out = work(&Work::Clip { cut: clips::Cut { src: src.clone(), start, end, tracks, gpu: false, fast: false, slow: None }, fit: None }, None, &Ctx::silent()).unwrap().outputs[0].clone();
        let i = media::probe(&out).unwrap();
        (out, i)
    };
    // Only the end: copied, with every track.
    let (out, i) = cut(0.0, 4.0, None);
    assert_eq!(out.file_name().unwrap(), "My Game 2027-01-01 18-22-11 (edited).mp4");
    assert!((i.duration - 4.0).abs() < 0.1, "{i:?}");
    assert_eq!(i.tracks, ["Mix", "PC", "Microphone"]);
    // From the middle, to the frame: the picture is made again, and the sound stays in time.
    let size = |p: &Path| std::fs::metadata(p).unwrap().len();
    let (from_middle, i) = cut(1.5, 3.5, None);
    assert!((i.duration - 2.0).abs() < 0.1 && i.tracks.len() == 3, "{i:?}");
    assert!(size(&from_middle) < size(&src), "a part is larger than the whole");
    // Without the microphone. Its note is gone, and the PC's is still there.
    let (out, i) = cut(0.0, 6.0, Some(vec![1]));
    assert_eq!(i.tracks, ["PC"]);
    // It's marked as the track to play, or some players would stay silent.
    let said = quiet(tool("ffmpeg.exe")).arg("-i").arg(&out).output().unwrap();
    assert!(String::from_utf8_lossy(&said.stderr).lines().any(|l| l.contains("Audio:") && l.contains("(default)")), "no default track");
    let high = d.path().join("high.wav");
    assert!(quiet(tool("ffmpeg.exe")).args(["-loglevel", "error", "-i"]).arg(&out).args(["-af", "highpass=f=1500:p=2,highpass=f=1500:p=2", "-ac", "1"]).arg(&high).status().unwrap().success());
    assert!(loud(&high, 0, 1.0, 5.0) < 90 && loud(&out, 0, 1.0, 5.0) > 110, "{} {}", loud(&high, 0, 1.0, 5.0), loud(&out, 0, 1.0, 5.0));
    // Nothing but the picture, and a mix made again from two of them.
    assert!(cut(0.0, 6.0, Some(vec![])).1.tracks.is_empty());
    assert_eq!(cut(0.0, 2.0, Some(vec![1, 2])).1.tracks, ["Mix", "PC", "Microphone"]);
    let (about, picture) = clips::look(&src).unwrap();
    assert!(picture.len() > 1000 && (about.duration - 6.0).abs() < 0.2 && about.tracks.len() == 3, "{about:?}");
    no_leftovers(d.path());
}

// ---- looks for captions and colours, slow motion and larger pictures, without any add-on

/// How high the loudest note is, by how often the sound crosses zero.
fn pitch(p: &Path) -> f64 {
    let o = quiet(tool("ffmpeg.exe")).args(["-v", "error", "-ss", "0.5", "-t", "1", "-i"]).arg(p).args("-ac 1 -ar 48000 -f s16le -".split(' ')).output().unwrap().stdout;
    let s: Vec<i16> = o.chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]])).collect();
    s.windows(2).filter(|w| (w[0] < 0) != (w[1] < 0)).count() as f64 / 2.0 / (s.len() as f64 / 48_000.0)
}

#[test]
fn a_slow_clip_lasts_longer_and_sounds_as_high() {
    let d = dir();
    let a = clip(d.path(), "a.mp4", "320x180", 4);
    let mut e = editing(vec![cutting(&a, 1.0, 2.0, None), cutting(&a, 3.0, 4.0, None)], false, false);
    // The first at half the speed, then the second at twice.
    (e.clips[0].speed, e.clips[1].speed) = (0.5, 2.0);
    (e.rows[0].pieces[0].speed, e.rows[0].pieces[1].speed, e.rows[0].pieces[1].at) = (0.5, 2.0, 2.0);
    e.length = 2.5;
    e.double = Some(edit::How::Basic);
    let out = edited(e).unwrap().outputs[0].clone();
    let i = media::probe(&out).unwrap();
    assert!((i.duration - 2.5).abs() < 0.1 && (i.fps - 60.0).abs() < 0.1, "{i:?}");
    assert!((pitch(&out) - 440.0).abs() < 12.0, "{}", pitch(&out));
    // Half a second into the slow part is a quarter of a second into the file, and the second part starts where the first ends.
    let near = |t: f64, from: f64| {
        let pic = |p: &Path, t| image::load_from_memory(&video::frame(p, t).unwrap()).unwrap().to_rgb8();
        let (x, y) = (pic(&out, t), pic(&a, from));
        x.as_raw().iter().zip(y.as_raw()).map(|(a, b)| u64::from(a.abs_diff(*b))).sum::<u64>() as f64 / x.as_raw().len() as f64
    };
    assert!(near(0.51, 1.25) < near(0.51, 1.5) && near(2.26, 3.5) < near(2.26, 3.25), "{} {} {} {}", near(0.51, 1.25), near(0.51, 1.5), near(2.26, 3.5), near(2.26, 3.25));
}

#[test]
fn colours_and_size_change_without_an_add_on() {
    let d = dir();
    let src = d.path().join("grey.mp4");
    ffmpeg("-f lavfi -i color=0x999999:s=320x180:r=25:d=1 -pix_fmt yuv420p", &src);
    let own = d.path().join("it's [mine], 100%.cube");
    // Turns everything green.
    std::fs::write(&own, format!("LUT_3D_SIZE 2\n{}", "0 1 0\n".repeat(8))).unwrap();
    let go = |lut: Option<&str>, enlarge| {
        let out = edited(edit::Edit { lut: lut.map(Into::into), enlarge, ..editing(vec![cutting(&src, 0.0, 1.0, None)], false, false) }).unwrap().outputs[0].clone();
        (media::probe(&out).unwrap(), image::load_from_memory(&video::frame(&out, 0.5).unwrap()).unwrap().to_rgb8().get_pixel(100, 90).0)
    };
    let (i, was) = go(None, None);
    assert_eq!((i.width, i.height), (320, 180));
    let (_, warm) = go(Some("warm"), None);
    assert!(was[0].abs_diff(was[2]) < 4 && warm[0] > warm[2] + 6, "{was:?} {warm:?}");
    let (i, green) = go(own.to_str(), Some(edit::Enlarge { times: 4, how: edit::How::Basic }));
    assert!((i.width, i.height) == (1280, 720) && green[1] > 200 && green[0] < 60, "{i:?} {green:?}");
    assert!(edited(edit::Edit { lut: Some(r"C:\nowhere\x.cube".into()), ..editing(vec![cutting(&src, 0.0, 1.0, None)], false, false) }).unwrap_err().contains("moved or deleted"));
    no_leftovers(d.path());

    // The same in Convert, where the sound comes along.
    let talk = clip(d.path(), "talk.mp4", "160x120", 1);
    let larger = |target: &str| work(&Work::Convert { src: talk.clone(), target: target.into(), quality: 80, model: String::new(), enlarge: Some(edit::Enlarge { times: 2, how: edit::How::Basic }), to: None }, None, &Ctx::silent()).unwrap().outputs[0].clone();
    for (target, size) in [("mkv", (320, 240)), ("webm", (320, 240)), ("gif", (160, 120))] {
        let out = larger(target);
        let i = media::probe(&out).unwrap();
        assert!(out.file_name().unwrap() == format!("talk.{target}").as_str() && (i.width, i.height) == size && i.audio.is_empty() == (target == "gif"), "{i:?}");
    }
    assert!(media::probe(&larger("mp3")).unwrap().video.is_empty());
}

#[test]
fn a_photo_is_made_larger_after_its_crop_and_before_its_watermark() {
    let d = dir();
    let src = d.path().join("a.png");
    image::RgbImage::from_fn(200, 100, |x, _| image::Rgb([x as u8, 80, 120])).save(&src).unwrap();
    let go = |times, longest| {
        let edit = photos::Edit { crop: Some(Area { x: 0.5, y: 0.0, w: 0.5, h: 1.0 }), enlarge: Some(edit::Enlarge { times, how: edit::How::Basic }), longest, target: "same".into(), ..Default::default() };
        image::open(&work(&Work::Photo { src: src.clone(), edit }, None, &Ctx::silent()).unwrap().outputs[0]).unwrap().to_rgb8()
    };
    let big = go(4, None);
    assert_eq!(big.dimensions(), (400, 400));
    assert!(big.get_pixel(200, 200)[0].abs_diff(150) < 3);
    assert_eq!(go(2, Some(50)).dimensions(), (200, 200), "one or the other, never both");
}

#[test]
fn a_highlight_is_saved_in_slow_motion_with_its_markers() {
    let d = dir();
    let src = d.path().join("Game 2027-01-01 18-22-11.mp4");
    ffmpeg("-f lavfi -i testsrc2=s=160x120:r=30:d=6 -f lavfi -i sine=300:d=6 -f lavfi -i sine=2000:d=6 -filter_complex [1:a][2:a]amix=inputs=2:normalize=0[m] -map 0:v -map [m] -map 1:a -map 2:a -pix_fmt yuv420p -metadata:s:a:0 handler_name=Mix -metadata:s:a:1 handler_name=PC -metadata:s:a:2 handler_name=Microphone", &src);
    crate::record::markers::write(&src, &[crate::record::markers::Marker { at: 3.0, auto: false }]).unwrap();
    let go = |tracks: Option<Vec<usize>>| work(&Work::Clip { cut: clips::Cut { src: src.clone(), start: 2.0, end: 3.5, tracks, gpu: false, fast: false, slow: Some(clips::Slow { speed: 0.5, how: edit::How::Basic }) }, fit: None }, None, &Ctx::silent()).unwrap().outputs[0].clone();
    let out = go(None);
    assert_eq!(out.file_name().unwrap(), "Game 2027-01-01 18-22-11 (slow-mo).mp4");
    let i = media::probe(&out).unwrap();
    assert!((i.duration - 3.0).abs() < 0.1 && i.tracks.len() == 1, "{i:?}");
    assert!((crate::record::markers::of(&out)[0].at - 2.0).abs() < 0.01);
    // Without the microphone there's only the low note left.
    assert!((pitch(&go(Some(vec![1]))) - 300.0).abs() < 10.0);
    assert!(media::probe(&go(Some(vec![]))).unwrap().audio.is_empty());
}

/// DECANT_UPSCALER and DECANT_SLOWMO are the folders of the two add-ons. DECANT_SHOW is a folder for pictures of every caption look.
#[test]
#[ignore = "needs the add-ons and a graphics card"]
fn add_ons_take_part_in_an_edit() {
    let var = |v: &str| PathBuf::from(std::env::var_os(v).unwrap());
    crate::addons::stand_in("upscaler", var("DECANT_UPSCALER"));
    crate::addons::stand_in("slowmo-ai", var("DECANT_SLOWMO"));
    let d = dir();
    let a = clip(d.path(), "a.mp4", "320x180", 2);
    let mut e = editing(vec![cutting(&a, 0.5, 1.5, None), cutting(&a, 0.0, 0.5, None)], true, false);
    (e.clips[0].speed, e.clips[0].smooth, e.rows[0].pieces[0].speed, e.rows[0].pieces[1].at, e.length) = (0.25, true, 0.25, 4.0, 4.5);
    e.enlarge = Some(edit::Enlarge { times: 2, how: edit::How::Ai });
    let out = edited(e).unwrap().outputs[0].clone();
    let i = media::probe(&out).unwrap();
    assert!((i.duration - 4.5).abs() < 0.1 && (i.width, i.height) == (640, 360) && (i.fps - 30.0).abs() < 0.1, "{i:?}");
    // Smooth: hardly any two pictures in a row are the same.
    let o = quiet(tool("ffmpeg.exe")).args(["-v", "info", "-t", "3.8", "-i"]).arg(&out).args("-vf mpdecimate=max=0:hi=200:lo=100:frac=0.1 -an -f null -".split(' ')).output().unwrap();
    let text = String::from_utf8_lossy(&o.stderr).into_owned();
    let kept: u32 = text.rsplit("frame=").next().unwrap().trim().split(' ').next().unwrap().parse().unwrap();
    assert!(kept > 100, "{kept} of 114 are different");
    no_leftovers(d.path());

    let photo = d.path().join("p.jpg");
    image::RgbImage::from_fn(120, 80, |x, y| image::Rgb([(x * 2) as u8, (y * 3) as u8, 90])).save(&photo).unwrap();
    let edit = photos::Edit { enlarge: Some(edit::Enlarge { times: 2, how: edit::How::Ai }), target: "same".into(), quality: 90, ..Default::default() };
    let p = image::open(&work(&Work::Photo { src: photo, edit }, None, &Ctx::silent()).unwrap().outputs[0]).unwrap();
    assert_eq!((p.width(), p.height()), (240, 160));
    let big = work(&Work::Convert { src: a, target: "mkv".into(), quality: 80, model: String::new(), enlarge: Some(edit::Enlarge { times: 2, how: edit::How::Ai }), to: None }, None, &Ctx::silent()).unwrap().outputs[0].clone();
    let i = media::probe(&big).unwrap();
    assert!((i.width, i.height) == (640, 360) && i.audio == "aac" && (i.duration - 2.0).abs() < 0.1, "{i:?}");
}
#[test]
#[ignore = "makes pictures for somebody to look at, in DECANT_SHOW"]
fn caption_looks_are_drawn() {
    let (d, show) = (dir(), PathBuf::from(std::env::var_os("DECANT_SHOW").unwrap()));
    let src = d.path().join("a.mp4");
    ffmpeg("-f lavfi -i gradients=s=1280x720:c0=0x3a6ea5:c1=0xd8c9a0:x0=0:y0=0:x1=1280:y1=720:d=3:r=30:speed=0.00001 -pix_fmt yuv420p", &src);
    let word = |from: f64, text: &str| edit::Word { from, to: from + 0.45, text: text.into() };
    for look in ["plain", "minimal", "pop", "cinema", "box"] {
        let style = serde_json::from_str(&format!(r#"{{"look":"{look}"}}"#)).unwrap();
        let e = edit::Edit { style, captions: vec![vec![word(0.2, "This "), word(0.7, "is "), word(1.2, "what "), word(1.7, "every "), word(2.2, "look "), word(2.6, "does")]], ..editing(vec![cutting(&src, 0.0, 3.0, None)], false, false) };
        let out = edited(e).unwrap().outputs[0].clone();
        std::fs::write(show.join(format!("{look}.jpg")), video::frame(&out, 1.45).unwrap()).unwrap();
    }
}
