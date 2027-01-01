//! Two things that can be switched on: a folder whose new files are handled by themselves, and
//! noticing when a YouTube link is copied. Both only run while Decant is open.

use regex::Regex;
use std::collections::HashMap;
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::Duration;

/// Replaces the running watcher, if there is one.
fn swap(slot: &Mutex<Option<Arc<AtomicBool>>>, on: bool) -> Option<Arc<AtomicBool>> {
    let mut slot = slot.lock().unwrap();
    if let Some(old) = slot.take() { old.store(true, Ordering::Relaxed); }
    on.then(|| slot.insert(Arc::default()).clone())
}

/// Finds files that turn up in a folder and are finished being written.
pub struct Folder { dir: PathBuf, known: HashMap<PathBuf, u64> }

const DONE: u64 = u64::MAX;

impl Folder {
    /// Files already there are left alone.
    pub fn new(dir: &Path) -> Self {
        let mut f = Self { dir: dir.into(), known: HashMap::new() };
        f.known = f.list().unwrap_or_default().into_iter().map(|(p, _)| (p, DONE)).collect();
        f
    }
    /// None while the folder can't be read, as when its drive was unplugged.
    fn list(&self) -> Option<Vec<(PathBuf, u64)>> {
        Some(std::fs::read_dir(&self.dir).ok()?.flatten().filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_lowercase();
            let unfinished = name.starts_with(['.', '~']) || [".tmp", ".part", ".crdownload", ".download"].iter().any(|x| name.ends_with(x));
            let m = e.metadata().ok()?;
            (m.is_file() && !unfinished).then(|| (e.path(), m.len()))
        }).collect())
    }
    /// A file counts once its size has settled and no other program is still writing it.
    pub fn look(&mut self) -> Vec<PathBuf> {
        // What was seen is remembered, or everything would be new again once the drive is back.
        let Some(now) = self.list() else { return vec![] };
        let mut ready = vec![];
        for (path, size) in &now {
            let before = self.known.insert(path.clone(), *size);
            if before == Some(DONE) { self.known.insert(path.clone(), DONE); continue; }
            const FILE_SHARE_READ: u32 = 1;
            let free = || std::fs::OpenOptions::new().read(true).share_mode(FILE_SHARE_READ).open(path).is_ok();
            if before == Some(*size) && *size > 0 && free() {
                self.known.insert(path.clone(), DONE);
                ready.push(path.clone());
            }
        }
        // Forget files that were taken away, so the same name can come back later.
        self.known.retain(|p, _| now.iter().any(|(n, _)| n == p));
        ready
    }
}

pub fn folder(dir: Option<PathBuf>, found: impl Fn(PathBuf) + Send + 'static) {
    static RUNNING: Mutex<Option<Arc<AtomicBool>>> = Mutex::new(None);
    let Some((stop, dir)) = swap(&RUNNING, dir.is_some()).zip(dir) else { return };
    let mut folder = Folder::new(&dir);
    std::thread::spawn(move || while !stop.load(Ordering::Relaxed) {
        std::thread::sleep(Duration::from_millis(1200));
        if stop.load(Ordering::Relaxed) { break; }
        folder.look().into_iter().for_each(&found);
    });
}

pub fn video_link(text: &str) -> Option<&str> {
    static LINK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^https://(?:(?:www|m|music)\.)?(?:youtube\.com/(?:watch\?|shorts/|live/|playlist\?)|youtu\.be/)[\w\-?=&%./]+$").unwrap());
    Some(text.trim()).filter(|t| t.len() < 300 && LINK.is_match(t))
}

fn clipboard_text() -> Option<String> {
    use windows::Win32::Foundation::HGLOBAL;
    use windows::Win32::System::{DataExchange::*, Memory::*};
    const UNICODE_TEXT: u32 = 13;
    // SAFETY: the clipboard is closed again on every path, and the text is copied out while the
    // memory is locked, never reading past its size.
    unsafe {
        IsClipboardFormatAvailable(UNICODE_TEXT).ok()?;
        OpenClipboard(None).ok()?;
        let text = GetClipboardData(UNICODE_TEXT).ok().and_then(|h| {
            let mem = HGLOBAL(h.0);
            let start = GlobalLock(mem) as *const u16;
            if start.is_null() { return None; }
            let all = std::slice::from_raw_parts(start, GlobalSize(mem) / 2);
            let text = String::from_utf16_lossy(all.split(|c| *c == 0).next().unwrap_or(&[]));
            let _ = GlobalUnlock(mem);
            Some(text)
        });
        let _ = CloseClipboard();
        text
    }
}

/// Files copied in Explorer, for pasting into a list.
pub fn copied_files() -> Vec<PathBuf> {
    use windows::Win32::{System::DataExchange::*, UI::Shell::{DragQueryFileW, HDROP}};
    const FILES: u32 = 15;
    // SAFETY: the clipboard is closed again on every path, and each name is read into a buffer of the length Windows gave.
    unsafe {
        if IsClipboardFormatAvailable(FILES).is_err() || OpenClipboard(None).is_err() { return vec![]; }
        let files = GetClipboardData(FILES).map(|h| {
            let drop = HDROP(h.0);
            (0..DragQueryFileW(drop, u32::MAX, None)).map(|i| {
                let mut name = vec![0u16; DragQueryFileW(drop, i, None) as usize + 1];
                let n = DragQueryFileW(drop, i, Some(&mut name)) as usize;
                PathBuf::from(<std::ffi::OsString as std::os::windows::ffi::OsStringExt>::from_wide(&name[..n]))
            }).collect()
        }).unwrap_or_default();
        let _ = CloseClipboard();
        files
    }
}

pub fn clipboard(on: bool, found: impl Fn(String) + Send + 'static) {
    static RUNNING: Mutex<Option<Arc<AtomicBool>>> = Mutex::new(None);
    let Some(stop) = swap(&RUNNING, on) else { return };
    let change = || unsafe { windows::Win32::System::DataExchange::GetClipboardSequenceNumber() };
    let mut last = change();
    std::thread::spawn(move || while !stop.load(Ordering::Relaxed) {
        std::thread::sleep(Duration::from_millis(500));
        // Only looks inside after something new was copied.
        let now = change();
        if now == last { continue; }
        last = now;
        if let Some(link) = clipboard_text().as_deref().and_then(video_link) { found(link.to_string()); }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_new_finished_files_are_found() {
        let d = tempfile::tempdir().unwrap();
        let p = |n: &str| d.path().join(n);
        std::fs::write(p("old.png"), "x").unwrap();
        let mut f = Folder::new(d.path());
        std::fs::write(p("new.png"), "x").unwrap();
        std::fs::write(p("half.mp4.crdownload"), "x").unwrap();
        std::fs::create_dir(p("Decant")).unwrap();
        assert!(f.look().is_empty(), "its size hasn't settled yet");
        std::fs::write(p("new.png"), "xyz").unwrap();
        assert!(f.look().is_empty(), "it grew");
        let busy = std::fs::OpenOptions::new().append(true).open(p("new.png")).unwrap();
        assert!(f.look().is_empty(), "another program is still writing it");
        drop(busy);
        assert_eq!(f.look(), [p("new.png")]);
        assert!(f.look().is_empty(), "only once");
        std::fs::remove_file(p("new.png")).unwrap();
        f.look();
        std::fs::write(p("new.png"), "again").unwrap();
        f.look();
        assert_eq!(f.look(), [p("new.png")], "the same name can come back");
        // The drive is unplugged for a while, and nothing on it is new when it's back.
        let (here, gone) = (d.path().to_path_buf(), d.path().with_extension("unplugged"));
        std::fs::rename(&here, &gone).unwrap();
        assert!(f.look().is_empty() && f.look().is_empty());
        std::fs::rename(&gone, &here).unwrap();
        assert!(f.look().is_empty() && f.look().is_empty(), "everything would be converted again");
    }

    #[test]
    #[ignore = "changes what's on the clipboard"]
    fn copied_links_are_noticed_and_other_text_is_not() {
        let (tx, rx) = std::sync::mpsc::channel();
        clipboard(true, move |l| tx.send(l).unwrap());
        let copy = |t: &str| {
            let cmd = format!("Set-Clipboard -Value '{t}'");
            assert!(crate::proc::quiet("powershell.exe").args(["-NoProfile", "-Command", &cmd]).status().unwrap().success());
            std::thread::sleep(Duration::from_millis(900));
        };
        copy("just some words");
        assert!(rx.try_recv().is_err());
        copy("https://youtu.be/aqz-KE-bpKQ");
        assert_eq!(rx.try_recv().unwrap(), "https://youtu.be/aqz-KE-bpKQ");
        clipboard(false, |_| {});
        copy("https://youtu.be/jNQXAC9IVRw");
        assert!(rx.try_recv().is_err(), "it was switched off");
    }

    #[test]
    fn only_video_links_are_noticed() {
        for good in ["https://www.youtube.com/watch?v=aqz-KE-bpKQ", " https://youtu.be/aqz-KE-bpKQ?t=5 \n", "https://youtube.com/shorts/abc_123"] { assert!(video_link(good).is_some(), "{good}"); }
        for other in ["https://www.youtube.com/", "https://example.com/watch?v=1", "my password", "see https://youtu.be/x", "https://youtu.be.evil.com/x"] { assert!(video_link(other).is_none(), "{other}"); }
    }
}
