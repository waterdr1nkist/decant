//! Fetching files, with the copy of curl that's part of Windows.

use crate::proc::{quiet, run, Ctx, Res, CANCELLED};
use sha2::{Digest, Sha256};
use std::io::Read;
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::process::Command;

fn curl() -> Command {
    let root = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
    let mut c = quiet(PathBuf::from(root).join(r"System32\curl.exe"));
    c.args(["--fail", "--silent", "--show-error", "--location", "--proto", "=https", "--proto-redir", "=https", "--connect-timeout", "15", "--user-agent", "Decant"]);
    c
}

fn explain(e: String) -> String {
    if e == CANCELLED { e } else { "Couldn't download it. Check your internet connection, then try again.".into() }
}

pub fn text(url: &str) -> Res<String> {
    let mut out = String::new();
    run(curl().args(["--max-time", "30", "--"]).arg(url), &Ctx::new(Default::default(), |_, _| {}), |l| { out += l; out.push('\n'); }).map_err(explain)?;
    Ok(out)
}

/// Bytes free on the drive this folder is on, or will be on once it's made.
pub fn room(folder: &Path) -> Option<u64> {
    let near = folder.ancestors().find(|p| p.is_dir())?;
    let mut free = 0;
    unsafe { windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW(&windows::core::HSTRING::from(near), Some(&mut free), None, None) }.ok()?;
    Some(free)
}
/// What's left over for everything else on the drive.
const SPARE: u64 = 100 << 20;
/// Whether this much more fits, asked before anything is fetched or copied. A drive that can't say gets the benefit of the doubt.
pub fn fits(folder: &Path, bytes: u64) -> Res {
    match room(folder) {
        Some(free) if free < bytes.saturating_add(SPARE) => Err(format!("There isn't enough free space on this drive. It needs {} MB, and {} MB is free.", bytes.saturating_add(SPARE).div_ceil(1_000_000), free / 1_000_000)),
        _ => Ok(()),
    }
}

/// A file to fetch: where from, how large it is, and what it has to add up to.
pub struct Want<'a> { pub url: &'a str, pub size: u64, pub sha256: &'a str, pub label: &'a str }
const DAMAGED: &str = "The download arrived damaged, so it wasn't used. Try again.";

fn length(p: &Path) -> u64 { std::fs::metadata(p).map(|m| m.len()).unwrap_or(0) }

/// Runs curl, and says how far the file has come while it does.
fn fetch(w: &Want, part: &Path, ctx: &Ctx, more: &[&str]) -> Res {
    let done = std::sync::atomic::AtomicBool::new(false);
    std::thread::scope(|s| {
        s.spawn(|| while !done.load(std::sync::atomic::Ordering::Relaxed) {
            let now = length(part);
            ctx.progress(now as f32 / w.size.max(1) as f32, &format!("{} · {} of {} MB", w.label, now / 1_000_000, (w.size + 500_000) / 1_000_000));
            std::thread::sleep(std::time::Duration::from_millis(200));
        });
        let r = run(curl().args(["--retry", "3"]).args(more).arg("--output").arg(part).arg("--").arg(w.url), ctx, |_| {});
        done.store(true, std::sync::atomic::Ordering::Relaxed);
        r
    })
}

/// Downloads to `to`, which only appears once the whole file matches `sha256`.
pub fn file(url: &str, size: u64, sha256: &str, to: &Path, ctx: &Ctx, label: &str) -> Res {
    let dir = to.parent().unwrap();
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    fits(dir, size)?;
    let part = tempfile::Builder::new().prefix("part-").tempfile_in(dir).map_err(|e| e.to_string())?.into_temp_path();
    fetch(&Want { url, size, sha256, label }, &part, ctx, &[]).map_err(explain)?;
    if !same(&part, sha256)? { return Err(DAMAGED.into()); }
    part.persist(to).map_err(|e| e.to_string())
}

/// The same for a large file, which carries on from `part` if an earlier go was cut off or cancelled. What there is of it stays for the next go.
pub fn resumable(w: &Want, part: &Path, to: &Path, ctx: &Ctx) -> Res { resume(w, part, to, ctx, &[]) }

/// How often it picks up where it left off by itself, as long as it gets further each time.
const GOES: u32 = 8;
fn resume(w: &Want, part: &Path, to: &Path, ctx: &Ctx, more: &[&str]) -> Res {
    for p in [part, to] { std::fs::create_dir_all(p.parent().unwrap()).map_err(|e| format!("Can't save to {}: {e}", p.parent().unwrap().display()))?; }
    let whole = || -> Res<bool> { Ok(length(part) == w.size && same(part, w.sha256)?) };
    let drop_it = || if part.exists() { std::fs::remove_file(part).map_err(|e| e.to_string()) } else { Ok(()) };
    // As long as the real one or longer, and still not it: nothing can be added to make it right.
    if length(part) >= w.size && !whole()? { drop_it()?; }
    fits(part.parent().unwrap(), w.size.saturating_sub(length(part)))?;
    // curl only asks for a length when the server gives one, so a file that never ends is stopped here too.
    let most = w.size.to_string();
    let mut args = vec!["--continue-at", "-", "--max-filesize", &most, "--speed-limit", "1000", "--speed-time", "60"];
    args.extend(more);
    let (mut again, mut goes) = (false, 0);
    while !whole()? {
        ctx.check()?;
        let had = length(part);
        let got = fetch(w, part, ctx, &args);
        let useless = match &got {
            Err(e) if e == CANCELLED => return got,
            Err(e) => had > 0 && refused(e),
            Ok(()) => !whole()?,
        };
        if useless {
            drop_it()?;
            // Once from the beginning, in case the piece that was there is what's wrong. If that was the beginning, it's the file.
            if had == 0 || std::mem::replace(&mut again, true) { return Err(got.err().map_or(DAMAGED.into(), explain)); }
        } else if let Err(e) = got {
            goes += 1;
            if length(part) <= had || goes >= GOES { return Err(explain(e)); }
            std::thread::sleep(std::time::Duration::from_millis(500));
        }
    }
    // Safely on the drive before it gets its name, so a power cut can't leave something that only looks whole.
    std::fs::File::options().write(true).open(part).and_then(|f| f.sync_all()).map_err(|e| e.to_string())?;
    crate::rename::patient(|| std::fs::rename(part, to)).map_err(|e| format!("Can't save to {}: {e}", to.parent().unwrap().display()))
}

/// The server can't carry on from the middle of this file: it ignores the request (33, 36) or has nothing there (416).
fn refused(e: &str) -> bool { ["curl: (33)", "curl: (36)", "error: 416"].iter().any(|s| e.contains(s)) }

/// The most a small picture from a website may weigh.
const SMALL: u64 = 2 << 20;

/// A small picture from a website, for the list of downloads. The address comes from whatever site a link led to,
/// so it has to be an ordinary public one, and what arrives has to be a picture.
pub fn picture(url: &str) -> Res<Vec<u8>> {
    let url = public(url)?;
    let part = tempfile::Builder::new().prefix("decant-").tempfile().map_err(|e| e.to_string())?.into_temp_path();
    let mut from = String::new();
    run(curl().args(["--globoff", "--max-redirs", "3", "--max-filesize", &SMALL.to_string(), "--max-time", "10", "--write-out", "%{remote_ip}", "--output"]).arg(&*part).arg("--").arg(url.as_str()), &Ctx::quiet(), |l| from.push_str(l)).map_err(explain)?;
    // A public name can still lead to something at home.
    if from.trim().parse().is_ok_and(at_home) { return Err(NO_PICTURE.into()); }
    if std::fs::metadata(&part).map_err(|e| e.to_string())?.len() > SMALL { return Err(NO_PICTURE.into()); }
    let b = std::fs::read(&part).map_err(|e| e.to_string())?;
    if drawn(&b) { Ok(b) } else { Err(NO_PICTURE.into()) }
}
const NO_PICTURE: &str = "There's no picture at this address.";

/// Only https, only the usual port, and only a name: never this PC, its network or a file.
fn public(url: &str) -> Res<tauri::Url> {
    let u = tauri::Url::parse(url).map_err(|_| NO_PICTURE)?;
    let name = u.domain().ok_or(NO_PICTURE)?.trim_end_matches('.').to_lowercase();
    let inside = !name.contains('.') || ["localhost", "local", "internal", "lan", "home", "arpa"].contains(&name.rsplit('.').next().unwrap_or_default());
    if u.scheme() != "https" || u.port().is_some() || !u.username().is_empty() || u.password().is_some() || inside { return Err(NO_PICTURE.into()); }
    Ok(u)
}

fn at_home(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(a) => a.is_loopback() || a.is_private() || a.is_link_local() || a.is_unspecified(),
        IpAddr::V6(a) => a.to_ipv4_mapped().map_or(a.is_loopback() || a.is_unspecified() || matches!(a.segments()[0], 0xFC00..=0xFDFF | 0xFE80..=0xFEBF), |a| at_home(a.into())),
    }
}

/// JPG, PNG or WebP, whatever the site calls it.
fn drawn(b: &[u8]) -> bool { b.starts_with(&[0xFF, 0xD8, 0xFF]) || b.starts_with(b"\x89PNG\r\n\x1A\n") || (b.starts_with(b"RIFF") && b.get(8..12) == Some(b"WEBP")) }

/// Whether a file is exactly the one it should be.
pub fn same(p: &Path, sha256: &str) -> Res<bool> { Ok(hash(p)?.eq_ignore_ascii_case(sha256)) }
/// Whether a file that was downloaded earlier is still the one that arrived.
pub fn check(p: &Path, sha256: &str) -> Res {
    if same(p, sha256)? { Ok(()) } else { Err("The download changed after it arrived, so it wasn't used. Try again.".into()) }
}

pub fn hash(p: &Path) -> Res<String> {
    let mut h = Sha256::new();
    let mut f = std::fs::File::open(p).map_err(|e| e.to_string())?;
    let mut buf = vec![0; 1 << 20];
    loop {
        let n = f.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 { break; }
        h.update(&buf[..n]);
    }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_pictures_only_come_from_public_places() {
        for ok in ["https://i.ytimg.com/vi/abc/hq720.jpg?sqp=-oay&rs=AOn4", "https://pbs.twimg.com:443/media/x.png"] { assert!(public(ok).is_ok(), "{ok}"); }
        for no in ["http://i.ytimg.com/a.jpg", "file:///C:/Windows/win.ini", "https://localhost/a.jpg", "https://LOCALHOST./a.jpg", "https://a.localhost/x", "https://127.0.0.1/a.jpg", "https://2130706433/a.jpg", "https://0x7f.1/a.jpg",
            "https://192.168.1.1/a.jpg", "https://[::1]/a.jpg", "https://8.8.8.8/a.jpg", "https://nas.local/a.jpg", "https://router/a.jpg", "https://me:pw@i.ytimg.com/a.jpg", "https://i.ytimg.com:8443/a.jpg", "ftp://i.ytimg.com/a.jpg", "data:image/png;base64,AA", "--output", ""] {
            assert!(public(no).is_err(), "{no}");
        }
        for home in ["127.0.0.1", "10.1.2.3", "172.16.0.1", "192.168.0.9", "169.254.1.1", "0.0.0.0", "::1", "fd00::1", "fe80::1", "::ffff:192.168.0.1"] { assert!(at_home(home.parse().unwrap()), "{home}"); }
        for away in ["142.250.1.1", "2a00:1450:4009::1", "::ffff:142.250.1.1"] { assert!(!at_home(away.parse().unwrap()), "{away}"); }
    }

    #[test]
    fn only_pictures_count_as_pictures() {
        assert!(drawn(b"\xFF\xD8\xFF\xE0....") && drawn(b"\x89PNG\r\n\x1A\n....") && drawn(b"RIFF\x10\0\0\0WEBPVP8 "));
        for no in [&b""[..], b"\xFF\xD8", b"<html>", b"RIFF\x10\0\0\0WAVE", b"RIFF", b"GIF89a", b"<svg onload=alert(1)>", b"MZ\x90"] { assert!(!drawn(no), "{no:?}"); }
    }

    /// A website for one file. It answers every request the way `how` says, and remembers from where each was asked to start.
    fn serve(body: Vec<u8>, how: fn(usize, u64, &[u8]) -> (String, Vec<u8>)) -> (String, std::sync::Arc<std::sync::Mutex<Vec<u64>>>) {
        use std::io::{BufRead, BufReader, Write};
        let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let at = format!("http://{}/a.bin", server.local_addr().unwrap());
        let asked = std::sync::Arc::new(std::sync::Mutex::new(vec![]));
        std::thread::spawn({ let asked = asked.clone(); move || for (n, c) in server.incoming().enumerate() {
            let mut c = c.unwrap();
            let lines = BufReader::new(c.try_clone().unwrap()).lines().map_while(Result::ok).take_while(|l| !l.is_empty()).collect::<Vec<_>>();
            let from = lines.iter().find_map(|l| l.to_lowercase().strip_prefix("range: bytes=")?.strip_suffix('-')?.parse().ok()).unwrap_or(0);
            asked.lock().unwrap().push(from);
            let (head, data) = how(n, from, &body);
            let _ = c.write_all(format!("HTTP/1.1 {head}\r\nConnection: close\r\n\r\n").as_bytes()).and_then(|()| c.write_all(&data));
        }});
        (at, asked)
    }
    /// What a proper server does.
    fn ranged(from: u64, b: &[u8]) -> (String, Vec<u8>) {
        if from == 0 { return (format!("200 OK\r\nContent-Length: {}", b.len()), b.to_vec()) }
        if from as usize >= b.len() { return ("416 Range Not Satisfiable\r\nContent-Length: 0".into(), vec![]) }
        (format!("206 Partial Content\r\nContent-Length: {}\r\nContent-Range: bytes {from}-{}/{}", b.len() - from as usize, b.len() - 1, b.len()), b[from as usize..].to_vec())
    }
    /// A download that may start with `had`. Gives how it went, what's left of the part, and the file.
    fn go(had: Option<&[u8]>, body: &[u8], sha: &str, how: fn(usize, u64, &[u8]) -> (String, Vec<u8>)) -> (Res, Option<Vec<u8>>, Option<Vec<u8>>, Vec<u64>) {
        let d = tempfile::tempdir().unwrap();
        let (part, to) = (d.path().join(r".partial\a.part"), d.path().join(r"a\a.bin"));
        if let Some(h) = had { std::fs::create_dir_all(part.parent().unwrap()).unwrap(); std::fs::write(&part, h).unwrap(); }
        let (url, asked) = serve(body.to_vec(), how);
        // Only these tests may use http, and only with this PC.
        let r = resume(&Want { url: &url, size: body.len() as u64, sha256: sha, label: "" }, &part, &to, &Ctx::silent(), &["--proto", "=http", "--noproxy", "*", "--retry", "0"]);
        let asked = asked.lock().unwrap().clone();
        (r, std::fs::read(&part).ok(), std::fs::read(&to).ok(), asked)
    }
    fn sample() -> (Vec<u8>, String) {
        let b: Vec<u8> = (0..300_000u32).flat_map(|n| n.to_le_bytes()).collect();
        let sha = Sha256::digest(&b).iter().map(|b| format!("{b:02x}")).collect();
        (b, sha)
    }

    #[test]
    fn a_download_carries_on_where_it_stopped() {
        let (b, sha) = sample();
        let (r, part, file, asked) = go(Some(&b[..500_000]), &b, &sha, |_, from, b| ranged(from, b));
        r.unwrap();
        assert!(file.as_deref() == Some(&b[..]) && part.is_none(), "the part became the file");
        assert_eq!(asked, [500_000], "only the rest was asked for");
        // All of it was there already, and only had to get its name.
        let (r, _, file, asked) = go(Some(&b), &b, &sha, |_, from, b| ranged(from, b));
        assert!(r.is_ok() && file.as_deref() == Some(&b[..]) && asked.is_empty());
    }
    #[test]
    fn a_dropped_connection_is_picked_up_again() {
        let (b, sha) = sample();
        let (r, _, file, asked) = go(None, &b, &sha, |n, from, b| { let (head, mut data) = ranged(from, b); if n == 0 { data.truncate(400_000); } (head, data) });
        r.unwrap();
        assert!(file.as_deref() == Some(&b[..]));
        assert_eq!(asked, [0, 400_000]);
        // One that gets no further gives up, and keeps what it has.
        let (r, part, file, _) = go(Some(&b[..1000]), &b, &sha, |_, _, _| ("503 Service Unavailable\r\nContent-Length: 0".into(), vec![]));
        assert!(r.unwrap_err().contains("internet connection") && file.is_none());
        assert_eq!(part.unwrap().len(), 1000);
    }
    #[test]
    fn a_part_that_cant_be_used_is_thrown_away_once() {
        let (b, sha) = sample();
        let good = |how, had: &[u8], want: &[u64]| {
            let (r, part, file, asked) = go(Some(had), &b, &sha, how);
            r.unwrap();
            assert!(file.as_deref() == Some(&b[..]) && part.is_none());
            assert_eq!(asked, want);
        };
        // Damaged: what's added to it can't make it right.
        good(|_, from, b| ranged(from, b), &[7; 900], &[900, 0]);
        // Longer than the file, or as long and not the same: that's known without asking.
        good(|_, from, b| ranged(from, b), &vec![7; b.len() + 5], &[0]);
        good(|_, from, b| ranged(from, b), &vec![7; b.len()], &[0]);
        // A server that always sends everything, and one that says there's nothing there.
        good(|_, _, b| ranged(0, b), &b[..900], &[900, 0]);
        good(|n, from, b| if n == 0 { ranged(u64::MAX, b) } else { ranged(from, b) }, &b[..900], &[900, 0]);
    }
    #[test]
    fn the_wrong_file_is_never_kept() {
        let (b, sha) = sample();
        let (r, part, file, asked) = go(None, &b, &sha, |_, from, b| { let mut w = b.to_vec(); w[9] ^= 1; ranged(from, &w) });
        assert_eq!(r.unwrap_err(), DAMAGED);
        assert!(part.is_none() && file.is_none());
        assert_eq!(asked, [0], "a whole new file that's wrong isn't fetched twice");
        let (r, part, _, asked) = go(Some(&b[..900]), &b, &sha, |_, from, b| { let mut w = b.to_vec(); w[9000] ^= 1; ranged(from, &w) });
        assert_eq!(r.unwrap_err(), DAMAGED);
        assert!(part.is_none() && asked == [900, 0]);
    }
    #[test]
    fn only_https_is_fetched() {
        let d = tempfile::tempdir().unwrap();
        let (url, asked) = serve(vec![1; 9], |_, from, b| ranged(from, b));
        assert!(resumable(&Want { url: &url, size: 9, sha256: "", label: "" }, &d.path().join("p"), &d.path().join("t"), &Ctx::silent()).is_err());
        assert!(asked.lock().unwrap().is_empty() && !d.path().join("t").exists());
    }
    #[test]
    fn a_full_drive_is_noticed_beforehand() {
        let d = tempfile::tempdir().unwrap();
        let free = room(&d.path().join(r"not\made\yet")).unwrap();
        assert!(free > 0 && fits(d.path(), free).unwrap_err().contains("free space") && fits(d.path(), u64::MAX).is_err());
        assert!(room(Path::new("")).is_none() && fits(Path::new(""), u64::MAX).is_ok(), "a drive that can't say");
    }
}
