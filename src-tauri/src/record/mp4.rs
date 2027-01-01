// From Crust, https://github.com/kleo6647/Crust, changed to fit Decant.
// MIT License, Copyright (c) 2026 kleo6647. The full licence is in THIRD_PARTY.md.

use super::audio::{BLOCK, RATE, mix};
use super::buffer::{Event, Packet, SECOND, Snapshot, Sound, VideoFormat};
use super::markers::{self, Span};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Receiver;
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::core::{HSTRING, Result};

pub struct Mp4Writer {
    writer: IMFSinkWriter,
    video: u32,
    audio: u32,
    /// If the microphone is kept apart: files with only the sound of the PC and only the microphone, while it's being written.
    /// `join` makes them the second and third track. They're marked as extras, so players still choose the first, with everything.
    parts: Vec<(IMFSinkWriter, u32)>,
    frame: i64,
    /// Time of the first keyframe, which becomes 0 in the file.
    base: Option<i64>,
    /// Sound that arrived before the first keyframe did.
    early_audio: Vec<Sound>,
    /// The time being written: where it starts, and where it stops while the recording is paused.
    from: i64,
    to: Option<i64>,
    /// When the last frame ends.
    end: i64,
    /// The stretches of time that are in it, for finding where something marked ended up.
    spans: Vec<Span>,
}

pub fn pack(high: u32, low: u32) -> u64 {
    (high as u64) << 32 | low as u64
}

/// Shared by the encoder output and the MP4 track, so both agree on size, speed and colour.
pub fn set_video_attributes(t: &IMFMediaType, width: u32, height: u32, fps: u32) -> Result<()> {
    unsafe {
        t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
        t.SetUINT64(&MF_MT_FRAME_SIZE, pack(width, height))?;
        t.SetUINT64(&MF_MT_FRAME_RATE, pack(fps, 1))?;
        t.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, pack(1, 1))?;
        t.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)?;
        t.SetUINT32(&MF_MT_VIDEO_PRIMARIES, MFVideoPrimaries_BT709.0 as u32)?;
        t.SetUINT32(&MF_MT_TRANSFER_FUNCTION, MFVideoTransFunc_709.0 as u32)?;
        t.SetUINT32(&MF_MT_YUV_MATRIX, MFVideoTransferMatrix_BT709.0 as u32)?;
        t.SetUINT32(&MF_MT_VIDEO_NOMINAL_RANGE, MFNominalRange_16_235.0 as u32)
    }
}

pub fn sample(time: i64, duration: i64, key: bool, data: &[u8]) -> Result<IMFSample> {
    unsafe {
        let buffer = MFCreateMemoryBuffer(data.len() as u32)?;
        let mut to = std::ptr::null_mut();
        buffer.Lock(&mut to, None, None)?;
        std::ptr::copy_nonoverlapping(data.as_ptr(), to, data.len());
        buffer.Unlock()?;
        buffer.SetCurrentLength(data.len() as u32)?;
        let sample = MFCreateSample()?;
        sample.AddBuffer(&buffer)?;
        sample.SetSampleTime(time)?;
        sample.SetSampleDuration(duration)?;
        if key {
            sample.SetUINT32(&MFSampleExtension_CleanPoint, 1)?;
        }
        Ok(sample)
    }
}

/// Adds a sound track, compressed on the way in.
unsafe fn add_sound(writer: &IMFSinkWriter) -> Result<u32> {
    let audio_type = |subtype, bytes_per_second| -> Result<IMFMediaType> {
        unsafe {
            let t = MFCreateMediaType()?;
            t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)?;
            t.SetGUID(&MF_MT_SUBTYPE, subtype)?;
            t.SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, 2)?;
            t.SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, RATE as u32)?;
            t.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16)?;
            t.SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, bytes_per_second)?;
            Ok(t)
        }
    };
    unsafe {
        let track = writer.AddStream(&audio_type(&MFAudioFormat_AAC, 24_000)?)?;
        let pcm = audio_type(&MFAudioFormat_PCM, (RATE * BLOCK) as u32)?;
        pcm.SetUINT32(&MF_MT_AUDIO_BLOCK_ALIGNMENT, BLOCK as u32)?;
        writer.SetInputMediaType(track, &pcm, None)?;
        Ok(track)
    }
}

/// The files with only the sound of the PC and only the microphone, next to a clip.
pub fn part_names(clip: &Path) -> [PathBuf; 2] {
    let name = clip.file_stem().unwrap_or_default().to_string_lossy();
    ["Game", "Microphone"].map(|part| clip.with_file_name(format!("{name} {part}.m4a")))
}

impl Mp4Writer {
    /// `safe` writes it in pieces of a few seconds that play even if the rest never comes. See `settle`.
    pub fn new(path: &Path, f: &VideoFormat, apart: bool, safe: bool) -> Result<Self> {
        unsafe {
            let mut attributes = None;
            MFCreateAttributes(&mut attributes, 2)?;
            let attributes = attributes.unwrap();
            attributes.SetUINT32(&MF_SINK_WRITER_DISABLE_THROTTLING, 1)?;
            if safe { attributes.SetGUID(&MF_TRANSCODE_CONTAINERTYPE, &MFTranscodeContainerType_FMPEG4)?; }
            let writer = MFCreateSinkWriterFromURL(&HSTRING::from(path), None, &attributes)?;

            // Same type in and out: the video is copied into the file, not encoded again.
            let kind = MFCreateMediaType()?;
            set_video_attributes(&kind, f.width, f.height, f.fps)?;
            kind.SetGUID(&MF_MT_SUBTYPE, if f.hevc { &MFVideoFormat_HEVC } else { &MFVideoFormat_H264 })?;
            kind.SetUINT32(&MF_MT_AVG_BITRATE, f.bitrate)?;
            kind.SetBlob(&MF_MT_MPEG_SEQUENCE_HEADER, &f.header)?;
            let video = writer.AddStream(&kind)?;
            writer.SetInputMediaType(video, &kind, None)?;

            let audio = add_sound(&writer)?;
            let mut parts = Vec::new();
            for part in part_names(path).into_iter().filter(|_| apart) {
                let writer = MFCreateSinkWriterFromURL(&HSTRING::from(part.as_path()), None, &attributes)?;
                let track = add_sound(&writer)?;
                writer.BeginWriting()?;
                parts.push((writer, track));
            }

            writer.BeginWriting()?;
            Ok(Mp4Writer { writer, video, audio, parts, frame: SECOND / f.fps as i64, base: None, early_audio: Vec::new(), from: 0, to: None, end: 0, spans: Vec::new() })
        }
    }

    fn write(&self, stream: u32, time: i64, duration: i64, key: bool, data: &[u8]) -> Result<()> {
        unsafe { self.writer.WriteSample(stream, &sample(time, duration, key, data)?) }
    }

    pub fn write_video(&mut self, p: &Packet) -> Result<()> {
        // A file can only start, or go on after a pause, with a whole picture.
        if (self.base.is_none() || self.to.is_some()) && !p.key {
            return Ok(());
        }
        let base = match (self.base, self.to) {
            (None, _) => p.pts,
            // The paused time is taken out of everything that follows.
            (Some(b), Some(to)) => b + p.pts - to,
            (Some(b), None) => b,
        };
        if self.base.is_none() || self.to.take().is_some() {
            self.from = p.pts;
            self.spans.push((p.pts, p.pts, base));
        }
        self.base = Some(base);
        for a in std::mem::take(&mut self.early_audio) {
            self.write_audio(&a)?;
        }
        self.end = p.pts + self.frame;
        if let Some(s) = self.spans.last_mut() { s.1 = self.end; }
        self.write(self.video, p.pts - base, self.frame, p.key, &p.data)
    }

    /// Leaves out everything until the next frame that's written.
    pub fn pause(&mut self) {
        if self.base.is_some() && self.to.is_none() { self.to = Some(self.end); }
        self.early_audio.clear();
    }

    pub fn write_audio(&mut self, s: &Sound) -> Result<()> {
        let Some(base) = self.base else {
            self.early_audio.push(s.clone());
            return Ok(());
        };
        if self.to.is_some() { self.early_audio.push(s.clone()); }
        let time = (base, self.from, self.to);
        let (pc, Some(mic)) = s else { return write_sound(&self.writer, self.audio, time, &s.0) };
        write_sound(&self.writer, self.audio, time, &mix(pc.clone(), &mut [mic.clone()].into(), 100))?;
        for ((writer, track), p) in self.parts.iter().zip([pc, mic]) {
            write_sound(writer, *track, time, p)?;
        }
        Ok(())
    }

    /// Finishes the file, and says which moments are in it.
    pub fn finish(mut self) -> Result<Vec<Span>> {
        let spans = std::mem::take(&mut self.spans);
        for (writer, _) in &self.parts {
            // The clip itself matters more.
            if let Err(e) = unsafe { writer.Finalize() } {
                super::log(&format!("Sound file: {}", e.message()));
            }
        }
        unsafe { self.writer.Finalize() }.map(|()| spans)
    }
}

/// Writes the part of a sound that's between `from` and `to`. `base` is the time that's 0 in the file.
fn write_sound(writer: &IMFSinkWriter, track: u32, (base, from, to): (i64, i64, Option<i64>), p: &Packet) -> Result<()> {
    let at = |time: i64| (((time - p.pts).max(0) * RATE / SECOND * BLOCK) as usize).min(p.data.len());
    let (start, end) = (at(from), to.map_or(p.data.len(), at));
    if start >= end {
        return Ok(());
    }
    let data = &p.data[start..end];
    let duration = data.len() as i64 / BLOCK * SECOND / RATE;
    unsafe { writer.WriteSample(track, &sample((p.pts.max(from) - base).max(0), duration, false, data)?) }
}

/// `<folder>\<kind> 2026-12-27 18-30-05.mp4`, with a number added if that name is taken.
pub fn new_path(folder: &Path, kind: &str) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(folder)?;
    let t = unsafe { GetLocalTime() };
    let name = format!(
        "{kind} {}-{:02}-{:02} {:02}-{:02}-{:02}",
        t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond
    );
    let mut path = folder.join(format!("{name}.mp4"));
    let mut n = 2;
    while path.exists() {
        path = folder.join(format!("{name} ({n}).mp4"));
        n += 1;
    }
    Ok(path)
}

pub fn save_replay(folder: &Path, kind: &str, s: Snapshot) -> std::result::Result<PathBuf, String> {
    let path = new_path(folder, kind).map_err(|e| e.to_string())?;
    let write = || -> Result<Vec<Span>> {
        let mut w = Mp4Writer::new(&path, &s.format, s.apart, false)?;
        let mut audio = s.audio.iter().peekable();
        for v in &s.video {
            w.write_video(&v.load()?)?;
            while let Some(a) = audio.next_if(|a| a.0.pts <= v.pts) {
                w.write_audio(a)?;
            }
        }
        w.finish()
    };
    let spans = match write() {
        Ok(s) => s,
        // Half a clip is of no use to anyone.
        Err(e) => {
            let _ = std::fs::remove_file(&path);
            drop_parts(&path);
            return Err(e.message().to_string());
        }
    };
    if s.apart {
        let made = path.with_extension("tmp");
        if !(join(&path, &made) && std::fs::rename(&made, &path).is_ok()) { let _ = std::fs::remove_file(&made); }
        // The clip has all the sound in it, also when the parts couldn't be added.
        drop_parts(&path);
    }
    // The clip matters more than its markers.
    let _ = markers::write(&path, &markers::within(&spans));
    Ok(path)
}

/// What a recording is called until it's finished. Whatever goes wrong, this file plays up to its last few seconds.
pub(crate) const GROWING: &str = " (recording).mp4";

/// Puts the two parts into the video, after the track with everything. Nothing is encoded again.
fn join(clip: &Path, made: &Path) -> bool {
    let whole = |p: &PathBuf| crate::media::probe(p).is_ok_and(|i| !i.audio.is_empty());
    let parts: Vec<PathBuf> = part_names(clip).into_iter().filter(whole).collect();
    let run = |parts: &[PathBuf]| {
        let mut args = crate::media::Args::default().input(clip);
        for p in parts { args = args.input(p); }
        args = args.s("-map 0");
        for (n, name) in ["PC audio", "Microphone"].iter().enumerate().take(parts.len()) {
            args = args.s(&format!("-map {}:a:0 -disposition:a:{} 0", n + 1, n + 1)).s(&format!("-metadata:s:a:{}", n + 1)).one(format!("handler_name={name}"));
        }
        if !parts.is_empty() { args = args.s("-disposition:a:0 default -metadata:s:a:0 handler_name=Mix"); }
        crate::media::ffmpeg(args.s("-c copy -movflags +faststart -f mp4").one(made), 0.0, &crate::proc::Ctx::quiet(), "", 0.0, 1.0).is_ok()
    };
    // Both or neither: one of them alone would have the wrong name. The video matters more than either.
    (parts.len() == 2 && run(&parts)) || run(&[])
}
fn drop_parts(clip: &Path) { for p in part_names(clip) { let _ = std::fs::remove_file(p); } }

/// Turns a file that was written in pieces into an ordinary MP4, without touching its picture or sound.
/// If that fails, for example because the drive is full, the pieces are kept: most programs play those too.
pub fn settle(growing: &Path) -> std::result::Result<PathBuf, String> {
    // For a while it's there twice. Filling the drive only to fail at the end helps nobody.
    let size: u64 = part_names(growing).iter().map(PathBuf::as_path).chain([growing]).filter_map(|p| std::fs::metadata(p).ok()).map(|m| m.len()).sum();
    settle_in(growing, growing.parent().and_then(room).is_none_or(|free| free >= size + LEAST_ROOM))
}
fn settle_in(growing: &Path, roomy: bool) -> std::result::Result<PathBuf, String> {
    let name = growing.file_name().unwrap_or_default().to_string_lossy();
    let want = growing.with_file_name(format!("{}.mp4", name.strip_suffix(GROWING).unwrap_or(&name)));
    let made = growing.with_extension("tmp");
    let long = |p: &Path| crate::media::probe(p).map(|i| i.duration);
    let fine = roomy && join(growing, &made)
        // Looked at before the first one goes.
        && matches!((long(growing), long(&made)), (Ok(a), Ok(b)) if b > 0.0 && b + 2.0 > a);
    let out = crate::proc::unique(&want);
    let from = if fine { &made } else { let _ = std::fs::remove_file(&made); growing };
    std::fs::rename(from, &out).map_err(|e| format!("Couldn't save {}: {e}", out.display()))?;
    if fine { let _ = std::fs::remove_file(growing); }
    // The video has all the sound in it, also when the parts couldn't be added.
    drop_parts(growing);
    Ok(out)
}
/// Takes away the start of a file with nothing in it yet, which is a few hundred bytes.
fn drop_empty(growing: &Path) {
    if std::fs::metadata(growing).is_ok_and(|m| m.len() < 4096) { let _ = std::fs::remove_file(growing); drop_parts(growing); }
}

/// Recordings that were cut off by a crash or a power cut, made whole. Only for when nothing is being recorded.
pub fn rescue(folder: &Path) -> Vec<PathBuf> {
    let files = std::fs::read_dir(folder).into_iter().flatten().flatten().map(|e| e.path());
    files.filter(|p| p.to_string_lossy().ends_with(GROWING)).filter_map(|p| {
        if crate::media::probe(&p).is_err() { drop_empty(&p); return None }
        settle(&p).ok()
    }).collect()
}

/// Bytes free on the drive this folder is on.
fn room(folder: &Path) -> Option<u64> {
    let mut free = 0;
    unsafe { windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW(&HSTRING::from(folder), Some(&mut free), None, None) }.ok()?;
    Some(free)
}
/// Stopping here leaves enough to finish the file, and Windows something to breathe.
const LEAST_ROOM: u64 = 300 << 20;

/// Writes events until the sender is dropped. A display change starts a new file, and nothing is written while `paused`.
/// The second half of the answer is what ended it early.
pub fn record(folder: &Path, kind: &str, events: Receiver<Event>, paused: &AtomicBool) -> (Vec<PathBuf>, Option<String>) {
    let mut files: Vec<PathBuf> = Vec::new();
    let mut writer: Option<Mp4Writer> = None;
    // What's in each of the files.
    let mut spans: Vec<Vec<Span>> = Vec::new();
    let mut looked = std::time::Instant::now();
    let run = || -> std::result::Result<(), String> {
        let text = |e: windows::core::Error| e.message().to_string();
        for event in events {
            let rest = paused.load(Ordering::Relaxed);
            match event {
                Event::Format(f, apart) => {
                    if let Some(w) = writer.take() {
                        spans.push(w.finish().map_err(text)?);
                    }
                    let path = new_path(folder, kind).map_err(|e| e.to_string())?;
                    let path = path.with_file_name(format!("{}{GROWING}", path.file_stem().unwrap_or_default().to_string_lossy()));
                    files.push(path.clone());
                    writer = Some(Mp4Writer::new(&path, &f, apart, true).map_err(text)?);
                }
                Event::Video(p) => {
                    if let Some(w) = &mut writer {
                        if rest { w.pause() } else { w.write_video(&p).map_err(text)? }
                    }
                }
                Event::Audio(p) => {
                    if let Some(w) = &mut writer {
                        if !rest || w.to.is_none() { w.write_audio(&p).map_err(text)?; }
                    }
                }
            }
            if looked.elapsed().as_secs() >= 2 {
                looked = std::time::Instant::now();
                if room(folder).is_some_and(|r| r < LEAST_ROOM) { return Err(FULL.into()); }
            }
        }
        Ok(())
    };
    let ended = run().err();
    // Even after something went wrong: what's there already can be kept.
    let last = writer.and_then(|w| w.finish().map(|s| spans.push(s)).err()).map(|e| e.message().to_string());
    let made = files.iter().enumerate().filter(|(_, f)| crate::media::probe(f).is_ok() || { drop_empty(f); false }).filter_map(|(n, f)| {
        let made = settle(f).ok()?;
        if let Some(s) = spans.get(n) { let _ = markers::write(&made, &markers::within(s)); }
        Some(made)
    }).collect();
    (made, ended.or(last))
}
pub const FULL: &str = "The drive is almost full, so the recording was stopped and saved.";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::audio;
    use std::sync::{Arc, mpsc};

    /// Ten seconds of video with a beep every second, as the recorder would hand it over.
    fn events() -> Vec<Event> {
        let d = tempfile::tempdir().unwrap();
        let out = d.path().join("v.h264");
        let ok = crate::proc::quiet(crate::proc::tool("ffmpeg.exe")).args("-loglevel error -f lavfi -i testsrc2=s=320x240:r=30:d=10 -pix_fmt yuv420p -c:v libx264 -preset ultrafast -tune zerolatency -x264-params slices=1:aud=1:scenecut=0 -g 30 -bf 0".split(' ')).arg(&out).status().unwrap().success();
        assert!(ok);
        let all = std::fs::read(&out).unwrap();
        // Every frame starts with a marker: 0 0 0 1 9.
        let at: Vec<_> = all.windows(5).enumerate().filter(|(_, w)| *w == [0, 0, 0, 1, 9]).map(|(i, _)| i).chain([all.len()]).collect();
        let frames: Vec<&[u8]> = at.windows(2).map(|w| &all[w[0]..w[1]]).collect();
        assert_eq!(frames.len(), 300);
        let sps = all.windows(4).position(|w| w == [0, 0, 1, 0x67]).unwrap() - 1;
        let idr = all.windows(4).position(|w| w == [0, 0, 1, 0x65] || w == [0, 0, 1, 6]).unwrap() - 1;
        let mut list = vec![Event::Format(Arc::new(VideoFormat { width: 320, height: 240, fps: 30, bitrate: 1_000_000, hevc: false, header: all[sps..idr].into() }), false)];
        for (n, f) in frames.iter().enumerate() {
            let pts = SECOND + n as i64 * SECOND / 30;
            list.push(Event::Video(Packet { pts, key: n % 30 == 0, data: (*f).into() }));
            // A thirtieth of a second of sound, loud in the first tenth of every second.
            let sound: Vec<u8> = (0..1600).flat_map(|i| { let v = if n % 30 < 3 { if i / 24 % 2 == 0 { 9000i16 } else { -9000 } } else { 0 }; [v, v] }).flat_map(i16::to_le_bytes).collect();
            assert_eq!(sound.len() as i64, audio::BLOCK * 1600);
            list.push(Event::Audio((Packet { pts, key: true, data: sound.into() }, None)));
        }
        list
    }
    fn begin() { unsafe { let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED); MFStartup(MF_VERSION, MFSTARTUP_FULL).unwrap(); } }

    #[test]
    fn a_pause_leaves_no_gap() {
        begin();
        let d = tempfile::tempdir().unwrap();
        let paused = AtomicBool::new(false);
        let (send, get) = mpsc::sync_channel(0);
        let files = std::thread::scope(|s| {
            // Each event waits until the one before it was taken, so however slow the PC is, a pause lands where it should.
            let w = s.spawn(|| { begin(); record(d.path(), "Recording", get, &paused) });
            for (n, e) in events().into_iter().enumerate() {
                // Paused from 3 seconds to 6.5, so it goes on at the next whole picture, at 7.
                if n == 1 + 90 * 2 || n == 1 + 195 * 2 { std::thread::sleep(std::time::Duration::from_millis(300)); paused.fetch_xor(true, Ordering::Relaxed); }
                send.send(e).unwrap();
            }
            drop(send);
            w.join().unwrap()
        });
        assert!(files.1.is_none(), "{:?}", files.1);
        let [file] = &files.0[..] else { panic!("{files:?}") };
        let i = crate::media::probe(file).unwrap();
        assert!((i.duration - 6.0).abs() < 0.15, "{i:?}");
        // The beeps still come on the second, before and after the pause.
        let sound = crate::proc::quiet(crate::proc::tool("ffmpeg.exe")).args(["-loglevel", "error", "-i"]).arg(file).args("-ac 1 -ar 8000 -f s16le -".split(' ')).output().unwrap().stdout;
        // Loud or not, for every thousandth of a second.
        let loud: Vec<bool> = sound.chunks_exact(16).map(|ms| ms.chunks_exact(2).any(|b| i16::from_le_bytes([b[0], b[1]]).abs() > 2000)).collect();
        for s in 0..6 {
            let hits = loud[s * 1000 + 10..s * 1000 + 90].iter().filter(|l| **l).count();
            assert!(hits > 50, "second {s}: {hits}");
            assert!(!loud[s * 1000 + 250..s * 1000 + 900].iter().any(|l| *l), "second {s}");
        }
        assert_eq!(std::fs::read_dir(d.path()).unwrap().count(), 1);
    }

    #[test]
    fn a_crash_loses_only_the_last_moments() {
        begin();
        let d = tempfile::tempdir().unwrap();
        let grown = d.path().join(format!("Recording{GROWING}"));
        let mut list = events().into_iter();
        let Some(Event::Format(f, _)) = list.next() else { panic!() };
        let mut w = Mp4Writer::new(&grown, &f, false, true).unwrap();
        for e in list { match e { Event::Video(p) => w.write_video(&p).unwrap(), Event::Audio(p) => w.write_audio(&p).unwrap(), _ => {} } }
        // Ten seconds arrive at once here, so a busy PC needs a moment to write them. Once the file stops growing, what's on the drive is what a crash would leave.
        let mut size = 0;
        for _ in 0..20 {
            std::thread::sleep(std::time::Duration::from_millis(500));
            let now = std::fs::read(&grown).map_or(0, |b| b.len());
            if now == size && now > 0 { break }
            size = now;
        }
        let left = tempfile::tempdir().unwrap();
        std::fs::copy(&grown, left.path().join(grown.file_name().unwrap())).unwrap();
        let _ = w.finish();
        let made = rescue(left.path());
        let [file] = &made[..] else { panic!("{made:?}") };
        let i = crate::media::probe(file).unwrap();
        println!("kept {} of 10 seconds", i.duration);
        assert!(i.duration > 6.0 && !i.audio.is_empty(), "{i:?}");
        assert_eq!(file.file_name().unwrap(), "Recording.mp4");
        assert_eq!(std::fs::read_dir(left.path()).unwrap().count(), 1);
    }

    /// The tracks Windows' own players choose by themselves: (sound or not, chosen).
    fn chosen(file: &Path) -> Vec<(bool, bool)> {
        use windows::core::Interface;
        unsafe {
            let (mut kind, mut found) = (MF_OBJECT_INVALID, None);
            MFCreateSourceResolver().unwrap().CreateObjectFromURL(&HSTRING::from(file), MF_RESOLUTION_MEDIASOURCE.0 as u32, None, &mut kind, &mut found).unwrap();
            let source: IMFMediaSource = found.unwrap().cast().unwrap();
            let about = source.CreatePresentationDescriptor().unwrap();
            let list = (0..about.GetStreamDescriptorCount().unwrap()).map(|i| {
                let (mut on, mut stream) = (Default::default(), None);
                about.GetStreamDescriptorByIndex(i, &mut on, &mut stream).unwrap();
                (stream.unwrap().GetMediaTypeHandler().unwrap().GetMajorType().unwrap() == MFMediaType_Audio, on.as_bool())
            }).collect();
            let _ = source.Shutdown();
            list
        }
    }

    #[test]
    fn the_microphone_gets_a_track_of_its_own() {
        begin();
        let d = tempfile::tempdir().unwrap();
        // The PC is silent and the microphone isn't.
        let list: Vec<Event> = events().into_iter().map(|e| match e {
            Event::Format(f, _) => Event::Format(f, true),
            Event::Audio((p, _)) => {
                let voice: Vec<u8> = (0..p.data.len() / 4).flat_map(|i| { let v = ((i as f32 * 0.06).sin() * 12_000.0) as i16; [v.to_le_bytes(), v.to_le_bytes()].concat() }).collect();
                Event::Audio((Packet { data: vec![0; p.data.len()].into(), ..p.clone() }, Some(Packet { data: voice.into(), ..p })))
            }
            e => e,
        }).collect();
        let (send, get) = std::sync::mpsc::channel();
        for e in list { send.send(e).unwrap(); }
        drop(send);
        let (made, trouble) = record(d.path(), "Recording", get, &AtomicBool::new(false));
        assert!(trouble.is_none() && made.len() == 1, "{trouble:?} {made:?}");
        let i = crate::media::probe(&made[0]).unwrap();
        assert_eq!(i.tracks, ["Mix", "PC audio", "Microphone"]);
        let loud = |track| crate::sound::wave(&made[0], track, i.duration, &crate::proc::Ctx::silent()).unwrap()[200..800].iter().copied().max().unwrap();
        assert!(loud(0) > 150 && loud(1) == 0 && loud(2) > 150, "{} {} {}", loud(0), loud(1), loud(2));
        assert_eq!(chosen(&made[0]).into_iter().filter(|c| c.0).map(|c| c.1).collect::<Vec<_>>(), [true, false, false]);
        assert_eq!(std::fs::read_dir(d.path()).unwrap().count(), 1, "the parts are gone");
    }

    #[test]
    fn a_full_drive_keeps_the_recording_as_it_is() {
        begin();
        let d = tempfile::tempdir().unwrap();
        let grown = d.path().join(format!("Recording{GROWING}"));
        let mut list = events().into_iter();
        let Some(Event::Format(f, _)) = list.next() else { panic!() };
        let mut w = Mp4Writer::new(&grown, &f, true, true).unwrap();
        for e in list { match e { Event::Video(p) => w.write_video(&p).unwrap(), Event::Audio((p, _)) => w.write_audio(&(p.clone(), Some(p))).unwrap(), _ => {} } }
        w.finish().unwrap();
        assert_eq!(std::fs::read_dir(d.path()).unwrap().count(), 3);
        let before = std::fs::read(&grown).unwrap();
        let made = settle_in(&grown, false).unwrap();
        assert_eq!(made.file_name().unwrap(), "Recording.mp4");
        assert!(std::fs::read(&made).unwrap() == before, "not touched");
        assert_eq!(std::fs::read_dir(d.path()).unwrap().count(), 1, "and nothing beside it");
    }

    #[test]
    fn a_clip_that_fails_leaves_nothing() {
        begin();
        let d = tempfile::tempdir().unwrap();
        let mut b = crate::record::buffer::Buffer::new(5, true);
        // No encoder makes a picture of no size, and no file takes one.
        b.set_format(VideoFormat { width: 0, height: 0, fps: 30, bitrate: 1, hevc: false, header: vec![] });
        b.push_video(Packet { pts: SECOND, key: true, data: vec![0; 64].into() });
        let sound = Packet { pts: SECOND, key: true, data: vec![0; 6400].into() };
        b.push_audio((sound.clone(), Some(sound)));
        assert!(save_replay(d.path(), "Clip", b.snapshot().unwrap()).is_err());
        assert_eq!(std::fs::read_dir(d.path()).unwrap().count(), 0);
    }
}
