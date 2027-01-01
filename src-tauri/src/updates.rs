//! Looking for newer versions of Decant on its GitHub page.

use crate::proc::{quiet, Ctx, Res};
use crate::net;
use serde::Serialize;
use serde_json::Value;
use std::path::PathBuf;
use std::sync::Mutex;

const LATEST: &str = "https://api.github.com/repos/waterdr1nkist/decant/releases/latest";
const FILES: &str = "https://github.com/waterdr1nkist/decant/releases/download/";

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Update { pub version: String, pub page: String, #[serde(skip)] url: String, #[serde(skip)] sha256: String, #[serde(skip)] size: u64 }

/// What the last check found. The window can only say "install it", never what to install.
static FOUND: Mutex<Option<Update>> = Mutex::new(None);
static READY: Mutex<Option<(PathBuf, String)>> = Mutex::new(None);

fn numbers(v: &str) -> Option<[u32; 3]> {
    let mut n = v.trim_start_matches('v').split('.').map(|p| p.parse().ok());
    Some([n.next()??, n.next()??, n.next()??]).filter(|_| n.next().is_none())
}

fn newer(release: &Value, current: &str) -> Option<Update> {
    let version = release["tag_name"].as_str()?.trim_start_matches('v');
    if numbers(version)? <= numbers(current)? { return None; }
    let file = release["assets"].as_array()?.iter().find(|a| a["name"].as_str().is_some_and(|n| n.ends_with("_x64-setup.exe")))?;
    Some(Update {
        version: version.into(),
        page: release["html_url"].as_str()?.into(),
        url: file["browser_download_url"].as_str().filter(|u| u.starts_with(FILES))?.into(),
        // Without a checksum to compare there's no way to tell a damaged file, so don't offer it.
        sha256: file["digest"].as_str()?.strip_prefix("sha256:")?.into(),
        size: file["size"].as_u64()?,
    })
}

pub fn check(current: &str) -> Res<Option<Update>> {
    let release = serde_json::from_str(&net::text(LATEST)?).map_err(|_| "GitHub sent an unexpected response. Try again later.".to_string())?;
    let found = newer(&release, current);
    *FOUND.lock().unwrap() = found.clone();
    Ok(found)
}

pub fn fetch(ctx: &Ctx) -> Res {
    let u = FOUND.lock().unwrap().clone().ok_or("There's no update to install.")?;
    let to = std::env::temp_dir().join("Decant update").join(format!("Decant {} setup.exe", u.version));
    net::file(&u.url, u.size, &u.sha256, &to, ctx, "Downloading the update")?;
    *READY.lock().unwrap() = Some((to, u.sha256));
    Ok(())
}

/// Starts the downloaded installer, which replaces Decant and opens it again.
pub fn install() -> Res {
    let (setup, sha256) = READY.lock().unwrap().take().ok_or("The update hasn't been downloaded yet.")?;
    // It may have waited for hours in a folder that any program can write to.
    net::check(&setup, &sha256)?;
    quiet(&setup).args(["/P", "/R", "/UPDATE"]).spawn().map(drop).map_err(|e| format!("Couldn't start the installer: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_installer_that_changed_is_refused() {
        let d = tempfile::tempdir().unwrap();
        let file = d.path().join("setup.exe");
        std::fs::write(&file, "abc").unwrap();
        let sha = "BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD";
        net::check(&file, sha).unwrap();
        std::fs::write(&file, "abd").unwrap();
        *READY.lock().unwrap() = Some((file, sha.into()));
        assert!(install().unwrap_err().contains("wasn't used"));
    }

    #[test]
    fn only_newer_versions_from_our_own_page_are_offered() {
        let release = |tag: &str, url: &str, digest: Option<&str>| serde_json::json!({
            "tag_name": tag, "html_url": "https://github.com/x", "assets": [
                { "name": "notes.txt" },
                { "name": "Decant_9.9.9_x64-setup.exe", "browser_download_url": url, "digest": digest, "size": 5 }] });
        let good = format!("{FILES}v0.10.0/Decant_0.10.0_x64-setup.exe");
        let sha = Some("sha256:ab");
        assert_eq!(newer(&release("v0.10.0", &good, sha), "0.9.1").unwrap().version, "0.10.0");
        assert_eq!(newer(&release("v0.9.1", &good, sha), "0.9.1"), None);
        assert_eq!(newer(&release("v0.9.0", &good, sha), "0.9.1"), None);
        assert_eq!(newer(&release("v0.10.0", "https://example.com/setup.exe", sha), "0.9.1"), None);
        assert_eq!(newer(&release("v0.10.0", &good, None), "0.9.1"), None);
        assert_eq!(newer(&release("nightly", &good, sha), "0.9.1"), None);
        assert_eq!(newer(&serde_json::json!({ "message": "Not Found" }), "0.9.1"), None);
    }
}
