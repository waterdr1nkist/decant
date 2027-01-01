//! Keeps the video of the replay in files on the drive instead of in memory.

// From Crust, https://github.com/kleo6647/Crust, changed to fit Decant.
// MIT License, Copyright (c) 2026 kleo6647. The full licence is in THIRD_PARTY.md.

use super::buffer::{Packet, SECOND, Shared};
use std::fs::{File, OpenOptions};
use std::io::Result;
use std::os::windows::fs::{FileExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use windows::Win32::Storage::FileSystem::{FILE_ATTRIBUTE_HIDDEN, FILE_ATTRIBUTE_SYSTEM, FILE_FLAG_DELETE_ON_CLOSE};

/// Seconds of video in one file. A file is deleted when the replay needs nothing in it anymore.
const FILE_SECONDS: i64 = 10;
const PREFIX: &str = "decant-clips-";
/// How long to wait, in tenths of a second, each time the drive doesn't work. A virus scanner or a drive that's waking up is done by then.
const WAITS: [u32; 5] = [2, 5, 10, 20, 40];

static HOME: OnceLock<PathBuf> = OnceLock::new();
/// Where the files go. Not beside the clips, because that folder is often kept in step with OneDrive, which would upload every one of them.
pub fn set_home(folder: PathBuf) {
    sweep(&folder);
    let _ = HOME.set(folder);
}
pub fn home() -> PathBuf { HOME.get().cloned().unwrap_or_else(|| std::env::temp_dir().join("decant-replay-buffer")) }
/// Windows deletes these files when the app ends or crashes, but not when the power goes out.
pub fn sweep(folder: &Path) {
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        if entry.file_name().to_string_lossy().starts_with(PREFIX) {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

/// A piece of a file.
#[derive(Clone)]
pub struct Place {
    file: Arc<File>,
    start: u64,
    length: usize,
}

impl Place {
    pub fn length(&self) -> usize { self.length }
    pub fn read(&self) -> Result<Arc<[u8]>> {
        let mut data = vec![0; self.length];
        let mut done = 0;
        while done < data.len() {
            match self.file.seek_read(&mut data[done..], self.start + done as u64)? {
                0 => return Err(std::io::ErrorKind::UnexpectedEof.into()),
                n => done += n,
            }
        }
        Ok(data.into())
    }
}

struct Writer<'a> {
    folder: &'a Path,
    files: Vec<Arc<File>>,
    /// Time of the first frame in the newest file, and the size of that file.
    begin: i64,
    size: u64,
    /// How many files there have been.
    count: u32,
    /// Something went wrong with the newest file, so the next frame starts another.
    broken: bool,
}

impl<'a> Writer<'a> {
    fn new(folder: &'a Path) -> Self {
        sweep(folder);
        Writer { folder, files: Vec::new(), begin: 0, size: 0, count: 0, broken: false }
    }

    fn write(&mut self, p: &Packet) -> Result<Place> {
        if self.broken || self.files.is_empty() || p.pts - self.begin >= FILE_SECONDS * SECOND {
            std::fs::create_dir_all(self.folder)?;
            self.count += 1;
            let path = self.folder.join(format!("{PREFIX}{}-{}-{}.tmp", std::process::id(), p.pts, self.count));
            let file = OpenOptions::new()
                .read(true)
                .write(true)
                .create_new(true)
                // Nobody else can open it, and Windows deletes it once this app lets go of it.
                .share_mode(0)
                // As a system file it stays out of sight even for people who let Explorer show hidden files.
                .attributes(FILE_ATTRIBUTE_HIDDEN.0 | FILE_ATTRIBUTE_SYSTEM.0)
                .custom_flags(FILE_FLAG_DELETE_ON_CLOSE.0)
                .open(path)?;
            self.files.push(Arc::new(file));
            (self.begin, self.size, self.broken) = (p.pts, 0, false);
        }
        let file = self.files.last().unwrap().clone();
        let start = self.size;
        let mut done = 0;
        while done < p.data.len() {
            done += file.seek_write(&p.data[done..], start + done as u64)?;
        }
        self.size += p.data.len() as u64;
        Ok(Place { file, start, length: p.data.len() })
    }

    fn pass(&mut self, shared: &Shared) -> Result<()> {
        // The drive may be slow, so nobody has to wait for it: new frames stay in memory until they are written.
        let waiting = shared.lock().unwrap().in_memory();
        let mut written = Vec::with_capacity(waiting.len());
        let mut trouble = None;
        for p in waiting {
            match self.write(&p) {
                Ok(place) => written.push((p.pts, place)),
                // What did get there counts, and the rest stays in memory until the next time.
                Err(e) => {
                    trouble = Some(e);
                    self.broken = true;
                    break;
                }
            }
        }
        shared.lock().unwrap().moved(written);
        // Closed here and not where the last frame is dropped, because deleting takes time too.
        let newest = self.files.len().saturating_sub(1);
        let mut n = 0;
        self.files.retain(|f| {
            n += 1;
            n > newest || Arc::strong_count(f) > 1
        });
        trouble.map_or(Ok(()), Err)
    }
}

/// Moves new frames to the drive twice a second. If that doesn't work it's tried again, a little later each time. When it
/// really can't be done, the replay goes on in memory.
pub fn run(shared: &Shared, folder: &Path, stop: &AtomicBool, report: impl Fn(&str)) {
    let mut writer = Writer::new(folder);
    let (mut wait, mut failed) = (5, 0);
    loop {
        for _ in 0..wait {
            std::thread::sleep(Duration::from_millis(100));
            if stop.load(Ordering::Relaxed) {
                return;
            }
        }
        match writer.pass(shared) {
            Ok(()) => (wait, failed) = (5, 0),
            Err(e) if failed == WAITS.len() => return report(&format!("Couldn't store the replay on disk, so it's kept in RAM. {e}")),
            Err(e) => {
                super::log(&format!("Replay on the drive: {e}"));
                (wait, failed) = (WAITS[failed], failed + 1);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::buffer::{Buffer, VideoFormat};
    use std::sync::Mutex;

    #[test]
    fn replay_reads_back_the_same_and_files_go_away() {
        let folder = std::env::temp_dir().join(format!("decant-clips-test-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join(format!("{PREFIX}old.tmp")), "left by a power cut").unwrap();
        std::fs::write(folder.join("my clip.mp4"), "keep").unwrap();
        let files = || std::fs::read_dir(&folder).unwrap().count() - 1;

        let shared: Shared = Arc::new(Mutex::new(Buffer::new(20, false)));
        shared.lock().unwrap().set_format(VideoFormat { width: 2, height: 2, fps: 10, bitrate: 1, hevc: false, header: vec![] });
        let mut writer = Writer::new(&folder);
        assert_eq!(files(), 0, "old file removed");
        let data = |i: i64| -> Arc<[u8]> { vec![i as u8; 1 + i as usize % 7].into() };
        let mut early = None;
        for i in 0..1000 {
            shared.lock().unwrap().push_video(Packet { pts: i * SECOND / 10, key: i % 10 == 0, data: data(i) });
            if i % 5 == 0 {
                writer.pass(&shared).unwrap();
                // The snapshot below holds on to its own files.
                assert!(early.is_some() || files() <= 4, "{} files for 20 seconds", files());
            }
            if i == 300 {
                early = shared.lock().unwrap().snapshot();
            }
        }
        let same = |s: &super::super::buffer::Snapshot| {
            for v in &s.video {
                assert_eq!(v.load().unwrap().data, data(v.pts * 10 / SECOND));
            }
        };
        // A snapshot stays readable while the replay moves on.
        same(&early.take().unwrap());
        writer.pass(&shared).unwrap();
        assert!(files() <= 4, "{} files for 20 seconds", files());
        let last = shared.lock().unwrap().snapshot().unwrap();
        assert!(last.video.len() >= 200);
        same(&last);
        drop((last, writer, shared));
        assert_eq!(files(), 0, "nothing is left behind");
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_drive_that_fails_for_a_moment_is_tried_again() {
        let d = tempfile::tempdir().unwrap();
        // A file where the folder should be, so nothing can be written there.
        let folder = d.path().join("replay-buffer");
        std::fs::write(&folder, "in the way").unwrap();
        let shared: Shared = Arc::new(Mutex::new(Buffer::new(20, false)));
        shared.lock().unwrap().set_format(VideoFormat { width: 2, height: 2, fps: 10, bitrate: 1, hevc: false, header: vec![] });
        for i in 0..30 {
            shared.lock().unwrap().push_video(Packet { pts: i * SECOND / 10, key: i % 10 == 0, data: vec![i as u8; 9].into() });
        }
        let stop = AtomicBool::new(false);
        std::thread::scope(|s| {
            s.spawn(|| run(&shared, &folder, &stop, |e| panic!("{e}")));
            std::thread::sleep(Duration::from_millis(600));
            assert_eq!(shared.lock().unwrap().in_memory().len(), 30, "nothing is lost meanwhile");
            std::fs::remove_file(&folder).unwrap();
            let begun = std::time::Instant::now();
            while !shared.lock().unwrap().in_memory().is_empty() && begun.elapsed() < Duration::from_secs(5) {
                std::thread::sleep(Duration::from_millis(20));
            }
            stop.store(true, Ordering::Relaxed);
        });
        let all = shared.lock().unwrap().snapshot().unwrap();
        assert!(shared.lock().unwrap().in_memory().is_empty());
        assert!(all.video.iter().enumerate().all(|(i, v)| v.load().unwrap().data[..] == [i as u8; 9]));
    }
}
