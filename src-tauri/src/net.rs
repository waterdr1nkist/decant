//! Fetching files, with the copy of curl that's part of Windows.

use crate::proc::{quiet, run, Ctx, Res, CANCELLED};
use sha2::{Digest, Sha256};
use std::io::Read;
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
