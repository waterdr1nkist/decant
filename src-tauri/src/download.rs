//! Video downloads, through yt-dlp.

use crate::proc::{quiet, run, tool, Ctx, Res, Staging, CANCELLED};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::time::{Duration, Instant};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, OnceLock};

static HOME: OnceLock<PathBuf> = OnceLock::new();
static INSTALL: Mutex<()> = Mutex::new(());

pub fn set_home(dir: PathBuf) {
    let _ = HOME.set(dir);
}

/// The one Decant came with, until there's a newer one. YouTube changes often and yt-dlp updates itself to keep up, which it can only
/// do in the app's data folder, where it's allowed to replace its own file.
fn ytdlp() -> PathBuf {
    let bundled = tool("yt-dlp.exe");
    let Some(home) = HOME.get() else { return bundled };
    let _guard = INSTALL.lock().unwrap_or_else(|p| p.into_inner());
    newest(bundled, home, released)
}
fn newest(bundled: PathBuf, home: &Path, released: impl Fn(&Path) -> Vec<u32>) -> PathBuf {
    let (exe, stamp) = (home.join("yt-dlp.exe"), home.join("yt-dlp.bundled"));
    let size = |p: &Path| std::fs::metadata(p).map(|m| m.len()).ok();
    let Some(own) = size(&exe) else { return bundled };
    let shipped = size(&bundled).unwrap_or_default();
    // Decant 0.8.0 and older made a copy whether it was needed or not.
    let needless = own == shipped || {
        // Asking both takes a moment, so it's done once for every Decant.
        std::fs::read_to_string(&stamp).unwrap_or_default() != shipped.to_string() && bundled.exists() && released(&exe) < released(&bundled)
    };
    if needless {
        // If it's in use just now, it goes the next time.
        for f in [&exe, &stamp] { let _ = std::fs::remove_file(f); }
        return bundled;
    }
    let _ = std::fs::write(&stamp, shipped.to_string());
    exe
}
/// The one that may replace itself, which is a copy of the one in use if there isn't one yet.
fn own_copy() -> Res<PathBuf> {
    let now = ytdlp();
    let Some(home) = HOME.get() else { return Ok(now) };
    let (exe, failed) = (home.join("yt-dlp.exe"), |e: std::io::Error| format!("Couldn't set up the downloader: {e}"));
    if now != exe {
        std::fs::create_dir_all(home).map_err(failed)?;
        std::fs::copy(&now, &exe).map_err(failed)?;
    }
    Ok(exe)
}

/// Its versions are dates, such as 2026.12.08. Nothing if it doesn't run.
fn released(exe: &Path) -> Vec<u32> {
    let said = quiet(exe).arg("--version").output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default();
    said.split('.').filter_map(|n| n.parse().ok()).collect()
}

fn command(ctx: &Ctx) -> Res<Command> {
    let mut c = quiet(ytdlp());
    let mut deno = std::ffi::OsString::from("deno:");
    deno.push(crate::extras::DENO.get(ctx)?);
    c.args(["--ignore-config", "--no-warnings", "--encoding", "utf-8", "--js-runtimes"]).arg(deno)
        .arg("--ffmpeg-location").arg(tool("ffmpeg.exe"));
    Ok(c)
}

#[derive(Serialize, Debug)]
pub struct Entry { pub url: String, pub title: String, pub duration: Option<f64>, pub thumbnail: Option<String> }

#[derive(Serialize, Debug)]
pub struct Found {
    pub title: String,
    pub channel: String,
    pub playlist: bool,
    /// Video heights on offer, tallest first. Empty for playlists.
    pub heights: Vec<u64>,
    pub entries: Vec<Entry>,
}

const CHANGED: &str = "This site has changed, and the downloader can’t read it yet. An update usually comes within a few days.";

fn check_url(url: &str) -> Res<&str> {
    let url = url.trim();
    let ok = (url.starts_with("https://") || url.starts_with("http://")) && !url.contains(char::is_whitespace);
    if ok { Ok(url) } else { Err("That doesn't look like a link. It should start with https://".into()) }
}

/// yt-dlp's errors are written for the command line; say what the person can do instead.
fn explain(e: String) -> String {
    if e == CANCELLED { return e; }
    let last = e.lines().rev().find(|l| l.contains("ERROR")).unwrap_or(&e).to_string();
    let l = last.to_lowercase();
    let has = |s: &str| l.contains(s);
    if has("private video") { "This video is private.".into() }
    else if has("confirm your age") || has("age-restricted") { "This video is age-restricted. Decant can't sign in, so it can't download it.".into() }
    else if has("not a bot") { "YouTube wants proof that you're not a bot. Wait a while, then try again.".into() }
    else if has("members-only") || has("join this channel") { "This video is for channel members only.".into() }
    else if has("unavailable") || has("removed") { "This video is unavailable. It may have been removed or blocked in your country.".into() }
    else if has("unsupported url") { "No downloadable video was found at this link.".into() }
    else if has("getaddrinfo") || has("failed to resolve") || has("timed out") { "Couldn't reach the site. Check your internet connection.".into() }
    else if has("403") || has("unable to extract") || has("nsig") || has("signature") {
        CHANGED.into()
    } else {
        last.split("ERROR:").last().unwrap_or(&last).trim().chars().take(280).collect()
    }
}

/// What the site said about each video looked up lately. Downloading it can start from that, instead of asking all over again.
static SEEN: Mutex<Vec<(String, Instant, String)>> = Mutex::new(vec![]);
/// The addresses inside stop working after some hours.
const FRESH: Duration = Duration::from_secs(45 * 60);

pub fn lookup(url: &str, whole_playlist: bool, ctx: &Ctx) -> Res<Found> { with_newer(ctx, || find(url, whole_playlist, ctx)) }

fn find(url: &str, whole_playlist: bool, ctx: &Ctx) -> Res<Found> {
    let url = check_url(url)?;
    let mut json = String::new();
    let mut cmd = command(ctx)?;
    cmd.args(["--dump-single-json", "--flat-playlist", if whole_playlist { "--yes-playlist" } else { "--no-playlist" }, "--", url]);
    run(&mut cmd, ctx, |l| json.push_str(l)).map_err(explain)?;
    let v: Value = serde_json::from_str(&json).map_err(|_| "The site sent an unexpected response. Try again later.".to_string())?;
    let found = parse(&v, url);
    if let (false, [one]) = (found.playlist, &found.entries[..]) {
        let mut seen = SEEN.lock().unwrap();
        seen.retain(|(u, at, _)| at.elapsed() < FRESH && *u != one.url);
        seen.push((one.url.clone(), Instant::now(), json));
    }
    Ok(found)
}

fn text(v: &Value, keys: &[&str]) -> String {
    keys.iter().find_map(|k| v[*k].as_str()).unwrap_or_default().to_string()
}

fn parse(v: &Value, url: &str) -> Found {
    let entry = |e: &Value, url: &str| Entry {
        url: e["webpage_url"].as_str().or(e["url"].as_str()).unwrap_or(url).to_string(),
        title: text(e, &["title", "id"]),
        duration: e["duration"].as_f64(),
        thumbnail: e["thumbnail"].as_str().or(e["thumbnails"].as_array().and_then(|t| t.last()?["url"].as_str())).map(Into::into),
    };
    let list = v["entries"].as_array();
    let mut heights: Vec<u64> = v["formats"].as_array().into_iter().flatten()
        .filter(|f| f["vcodec"].as_str().is_some_and(|c| c != "none"))
        // Short side, so a portrait 1080x1920 clip counts as 1080p like it does on YouTube.
        .filter_map(|f| Some(f["height"].as_u64()?.min(f["width"].as_u64().unwrap_or(u64::MAX))))
        .filter(|h| *h >= 144).collect();
    heights.sort_unstable_by(|a, b| b.cmp(a));
    heights.dedup();
    Found {
        title: text(v, &["title", "id"]),
        channel: text(v, &["channel", "uploader", "extractor_key"]),
        playlist: list.is_some(),
        heights,
        entries: match list {
            // Private and deleted videos stay in playlists with no usable title.
            Some(l) => l.iter().filter(|e| !e.is_null() && !text(e, &["title"]).starts_with('[')).map(|e| entry(e, url)).collect(),
            None => vec![entry(v, url)],
        },
    }
}

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Download {
    pub url: String,
    /// "mp3" or "m4a" for sound only; anything else is a video.
    pub audio: Option<String>,
    pub max_height: Option<u32>,
    pub subtitles: bool,
    /// Only this part: from and to, in seconds. Without a `to`, it goes on to the end.
    #[serde(default)]
    pub part: Option<(f64, Option<f64>)>,
}

/// When a site has changed, a newer downloader usually knows about it. So that's fetched and tried once before giving up.
fn with_newer<T>(ctx: &Ctx, go: impl Fn() -> Res<T>) -> Res<T> {
    match go() {
        Err(e) if e == CHANGED => {
            ctx.progress(None, "Updating the downloader");
            let was = version();
            match update(ctx) {
                Err(stop) if stop == CANCELLED => Err(stop),
                Ok(now) if was.is_ok_and(|w| w != now) => go(),
                _ => Err(e),
            }
        }
        r => r,
    }
}

pub fn download(opt: &Download, st: &Staging, ctx: &Ctx) -> Res<Vec<PathBuf>> {
    let known = { let mut s = SEEN.lock().unwrap(); s.iter().position(|(u, at, _)| *u == opt.url && at.elapsed() < FRESH).map(|i| s.remove(i).2) };
    if let Some(json) = known {
        let info = st.path("info.json");
        if std::fs::write(&info, json).is_ok() {
            let got = fetch(opt, Some(&info), st, ctx);
            let _ = std::fs::remove_file(&info);
            // Anything wrong with it, and the site is asked again.
            if got.is_ok() || ctx.check().is_err() { return got; }
        }
    }
    with_newer(ctx, || fetch(opt, None, st, ctx))
}

fn fetch(opt: &Download, known: Option<&Path>, st: &Staging, ctx: &Ctx) -> Res<Vec<PathBuf>> {
    let url = check_url(&opt.url)?;
    let mut cmd = command(ctx)?;
    ctx.progress(None, "Getting video info");
    cmd.args(["--no-playlist", "--newline", "--progress", "--no-simulate", "--windows-filenames", "--embed-metadata",
              "--retries", "5", "--concurrent-fragments", "4", "-o", if opt.part.is_some() { "%(title).150B (part).%(ext)s" } else { "%(title).150B.%(ext)s" },
              "--progress-template", "download:DL|%(progress.downloaded_bytes)s|%(progress.total_bytes,progress.total_bytes_estimate)s|%(progress._speed_str)s|%(progress._eta_str)s",
              "--progress-template", "postprocess:PP|%(info.id)s",
              "--print", "after_move:FILE|%(filepath)s", "-P"]).arg(st.dir());
    let sound_only = match opt.audio.as_deref() {
        Some(a @ ("mp3" | "m4a")) => {
            cmd.args(["-f", "ba/b", "-x", "--audio-quality", "0", "--embed-thumbnail", "--convert-thumbnails", "jpg", "--audio-format", a]);
            true
        }
        _ => {
            // Best picture first, then prefer H.264 + AAC because everything can play it.
            let res = opt.max_height.map_or("res".into(), |h| format!("res:{h}"));
            cmd.args(["-f", "bv*+ba/b", "--merge-output-format", "mp4", "-S"]).arg(format!("{res},fps,vcodec:h264,acodec:aac"));
            if opt.subtitles {
                let info = known.and_then(|p| std::fs::read(p).ok()).and_then(|b| serde_json::from_slice(&b).ok());
                let langs = spoken(info.as_ref(), &crate::words::code());
                // Where a video has both kinds in one language, yt-dlp takes the ones a person wrote.
                if !langs.is_empty() { cmd.args(["--write-subs", "--write-auto-subs", "--embed-subs", "--sub-langs", &langs.join(",")]); }
            }
            false
        }
    };
    if let Some((from, to)) = opt.part {
        if !(from >= 0.0 && to.is_none_or(|to| to > from)) { return Err("The end must be after the start.".into()); }
        // Cutting exactly at these times, not at the nearest easy spot.
        cmd.args(["--download-sections", &format!("*{from}-{}", to.map_or("inf".into(), |t| t.to_string())), "--force-keyframes-at-cuts"]);
        // ffmpeg does the fetching here and doesn't report how far it is.
        ctx.progress(None, "Downloading the selected part");
    }
    match known { Some(info) => cmd.arg("--load-info-json").arg(info), None => cmd.args(["--", url]) };

    let mut files = vec![];
    let (mut part, mut last) = (0, 0.0f32);
    run(&mut cmd, ctx, |line| {
        if let Some(p) = line.strip_prefix("DL|") {
            let f: Vec<&str> = p.split('|').map(str::trim).collect();
            let n = |i: usize| f.get(i).and_then(|s| s.parse::<f32>().ok());
            let Some(done) = n(0).zip(n(1)).map(|(a, b)| if b > 0.0 { a / b } else { 0.0 }) else {
                return ctx.progress(None, "Downloading");
            };
            if done + 0.2 < last { part += 1; } // the picture finished and the sound started
            last = done;
            let overall = match (sound_only, part) { (true, _) => done * 0.92, (_, 0) => done * 0.85, _ => 0.85 + done * 0.1 };
            let speed = f.get(2).and_then(|s| speed(s)).map(|s| format!(" · {s}")).unwrap_or_default();
            ctx.progress(overall, &format!("Downloading{speed}"));
        } else if line.starts_with("PP|") {
            ctx.progress(0.97, "Finishing");
        } else if let Some(p) = line.strip_prefix("FILE|") {
            files.push(PathBuf::from(p));
        }
    }).map_err(explain)?;
    if files.is_empty() {
        return Err("Nothing was downloaded from this link.".into());
    }
    files.iter().map(|f| st.commit(Path::new(f))).collect()
}

/// Which subtitles to take: in the language Decant is in, and in English, which far more videos have. Those somebody wrote come
/// first, and only without any in that language, the ones the site made by listening.
/// `info` is what the site said about the video. Without it, yt-dlp picks by the shape of the name.
fn spoken(info: Option<&Value>, ours: &str) -> Vec<String> {
    let mut langs = vec![ours];
    if ours != "en" { langs.push("en"); }
    // "en", "en-US" or "zh-Hans-CN", but not "en-orig" or "en-de", which are made ones again under another name.
    let Some(info) = info else { return langs.iter().map(|l| format!("{l}(-[A-Z][A-Za-z]+)*")).collect() };
    let mut out: Vec<String> = vec![];
    for l in langs {
        let of = |k: &str| k == l || k.strip_prefix(l).is_some_and(|r| r.starts_with('-'));
        let written: Vec<String> = info["subtitles"].as_object().into_iter().flatten().map(|(k, _)| k.clone()).filter(|k| of(k)).collect();
        if !written.is_empty() { out.extend(written); continue; }
        // The first is what was heard, and the other may have been put through a translator.
        out.extend([format!("{l}-orig"), l.to_string()].into_iter().find(|k| info["automatic_captions"].get(k).is_some()));
    }
    out
}
#[test]
fn written_subtitles_come_before_made_ones() {
    let v = |s: &str| serde_json::from_str::<Value>(s).unwrap();
    let both = v(r#"{"subtitles":{"en-GB":[],"fr":[],"live_chat":[]},"automatic_captions":{"en":[],"en-orig":[],"de":[],"de-en-GB":[]}}"#);
    assert_eq!(spoken(Some(&both), "de"), ["de", "en-GB"]);
    assert_eq!(spoken(Some(&both), "en"), ["en-GB"]);
    assert_eq!(spoken(Some(&both), "fr"), ["fr", "en-GB"]);
    assert_eq!(spoken(Some(&v(r#"{"automatic_captions":{"en":[],"en-orig":[]}}"#)), "ja"), ["en-orig"]);
    assert!(spoken(Some(&v("{}")), "de").is_empty());
    // Asked for once, not twice.
    assert_eq!(spoken(None, "en").len(), 1);
    assert_eq!(spoken(None, "de").len(), 2);
}

pub fn version() -> Res<String> {
    let out = quiet(ytdlp()).arg("--version").output().map_err(|e| e.to_string())?;
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// The oldest yt-dlp Decant relies on: the one it's tested with and comes with. A test keeps it the same as in scripts/fetch-tools.ps1.
const OLDEST: &str = "2026.12.12";
/// What there is to know about the downloader: its version, when it last looked for a newer one (in milliseconds since 1970), and the oldest that will do.
#[derive(Serialize)]
pub struct State { version: String, checked: Option<u64>, oldest: &'static str, safe: bool }
fn dated(v: &str) -> Vec<u32> { v.trim().split('.').filter_map(|n| n.parse().ok()).collect() }
/// One that won't say how old it is counts as too old.
fn recent(v: &str) -> bool { dated(v) >= dated(OLDEST) }
const CHECKED: &str = "checked";
pub fn state() -> Res<State> {
    let version = version()?;
    Ok(State { checked: HOME.get().and_then(|h| std::fs::read_to_string(h.join(CHECKED)).ok()?.trim().parse().ok()), oldest: OLDEST, safe: recent(&version), version })
}

pub fn update(ctx: &Ctx) -> Res<String> {
    let mut cmd = quiet(own_copy()?);
    let done = run(cmd.arg("-U"), ctx, |_| {}).map_err(|e| if e == CANCELLED { e } else { format!("Couldn't update the downloader.\n{e}") });
    // Looked at again either way: if nothing newer came, the copy isn't needed.
    let now = version();
    done?;
    if let (Some(h), Ok(t)) = (HOME.get(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)) { let _ = std::fs::write(h.join(CHECKED), t.as_millis().to_string()); }
    now
}

/// yt-dlp's "5.23MiB/s", the way people are used to seeing it: "5.5 MB/s".
fn speed(s: &str) -> Option<String> {
    let at = s.find(|c: char| c.is_ascii_alphabetic())?;
    let (n, unit) = (s[..at].trim().parse::<f64>().ok()?, &s[at..]);
    let bytes = n * match unit { "B/s" => 1.0, "KiB/s" => 1024.0, "MiB/s" => 1048576.0, "GiB/s" => 1073741824.0, _ => return None };
    Some(if bytes >= 1e6 { format!("{:.1} MB/s", bytes / 1e6) } else { format!("{:.0} KB/s", bytes / 1e3) })
}
#[test]
fn the_downloader_is_only_copied_to_be_updated() {
    let d = tempfile::tempdir().unwrap();
    let (bundled, home) = (d.path().join("bundled.exe"), d.path().join("downloader"));
    let put = |p: &Path, text: &str| std::fs::write(p, text).unwrap();
    // The version is what's written in it.
    let asked = std::cell::Cell::new(0);
    let now = || newest(bundled.clone(), &home, |p| { asked.set(asked.get() + 1); vec![std::fs::read_to_string(p).unwrap().trim().parse().unwrap()] });
    put(&bundled, "20");
    assert_eq!(now(), bundled);
    assert!(!home.exists(), "nothing is copied");
    let exe = home.join("yt-dlp.exe");
    std::fs::create_dir(&home).unwrap();
    // It updated itself to a newer one, and that's the one to use.
    put(&exe, "30 ");
    assert_eq!((now(), now(), asked.get()), (exe.clone(), exe.clone(), 2));
    // A later Decant comes with one that's newer still.
    put(&bundled, "40  ");
    assert_eq!(now(), bundled);
    assert!(!exe.exists());
    // Left by an older Decant, and the very same.
    put(&exe, "40  ");
    put(&home.join("yt-dlp.bundled"), "4");
    assert_eq!(now(), bundled);
    assert!(!exe.exists() && std::fs::read_dir(&home).unwrap().count() == 0);
}
#[test]
fn an_old_downloader_is_noticed() {
    let script = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../scripts/fetch-tools.ps1")).unwrap();
    assert!(script.contains(&format!("yt-dlp/releases/download/{OLDEST}/yt-dlp.exe")), "the one it comes with is the oldest that will do");
    for ok in [OLDEST, "2026.12.12.233001", "2026.12.13", "2027.01.02"] { assert!(recent(ok), "{ok}"); }
    for old in ["2026.12.08", "2025.12.30", "", "error"] { assert!(!recent(old), "{old}"); }
}
#[test]
fn speeds_are_written_the_usual_way() {
    assert_eq!(speed("5.23MiB/s").as_deref(), Some("5.5 MB/s"));
    assert_eq!(speed("830.10KiB/s").as_deref(), Some("850 KB/s"));
    assert_eq!(speed("Unknown B/s"), None);
}
