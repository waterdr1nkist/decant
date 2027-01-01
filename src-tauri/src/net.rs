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

/// Downloads to `to`, which only appears once the whole file matches `sha256`.
pub fn file(url: &str, size: u64, sha256: &str, to: &Path, ctx: &Ctx, label: &str) -> Res {
    let dir = to.parent().unwrap();
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let part = tempfile::Builder::new().prefix("part-").tempfile_in(dir).map_err(|e| e.to_string())?.into_temp_path();
    let done = std::sync::atomic::AtomicBool::new(false);
    std::thread::scope(|s| {
        s.spawn(|| while !done.load(std::sync::atomic::Ordering::Relaxed) {
            let now = std::fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
            ctx.progress(now as f32 / size.max(1) as f32, &format!("{label} · {} of {} MB", now / 1_000_000, (size + 500_000) / 1_000_000));
            std::thread::sleep(std::time::Duration::from_millis(200));
        });
        let r = run(curl().args(["--retry", "3", "--output"]).arg(&*part).arg("--").arg(url), ctx, |_| {}).map_err(explain);
        done.store(true, std::sync::atomic::Ordering::Relaxed);
        r
    })?;
    if hash(&part)? != sha256.to_lowercase() {
        return Err("The download arrived damaged, so it wasn't used. Try again.".into());
    }
    part.persist(to).map_err(|e| e.to_string())
}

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

/// Whether a file that was downloaded earlier is still the one that arrived.
pub fn check(p: &Path, sha256: &str) -> Res {
    if hash(p)? == sha256.to_lowercase() { Ok(()) } else { Err("The download changed after it arrived, so it wasn't used. Try again.".into()) }
}

fn hash(p: &Path) -> Res<String> {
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
}
