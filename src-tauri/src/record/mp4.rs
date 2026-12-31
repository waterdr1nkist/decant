// From Crust, https://github.com/kleo6647/Crust, changed to fit Decant.
// MIT License, Copyright (c) 2026 kleo6647. The full licence is in THIRD_PARTY.md.

use super::audio::{BLOCK, RATE, mix};
use super::buffer::{Event, Packet, SECOND, Snapshot, Sound, VideoFormat};
use std::path::{Path, PathBuf};
use std::sync::mpsc::Receiver;
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::core::{HSTRING, Result};

pub struct Mp4Writer {
    writer: IMFSinkWriter,
    video: u32,
    audio: u32,
    /// If the microphone is kept apart: files with only the sound of the PC and only the microphone.
    /// They are not tracks of the video, because Windows plays only the last one and CapCut may show only the first.
    parts: Vec<(IMFSinkWriter, u32)>,
    frame: i64,
    /// Time of the first keyframe, which becomes 0 in the file.
    base: Option<i64>,
    /// Sound that arrived before the first keyframe did.
    early_audio: Vec<Sound>,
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
    pub fn new(path: &Path, f: &VideoFormat, apart: bool) -> Result<Self> {
        unsafe {
            let mut attributes = None;
            MFCreateAttributes(&mut attributes, 1)?;
            let attributes = attributes.unwrap();
            attributes.SetUINT32(&MF_SINK_WRITER_DISABLE_THROTTLING, 1)?;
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
            Ok(Mp4Writer { writer, video, audio, parts, frame: SECOND / f.fps as i64, base: None, early_audio: Vec::new() })
        }
    }

    fn write(&self, stream: u32, time: i64, duration: i64, key: bool, data: &[u8]) -> Result<()> {
        unsafe { self.writer.WriteSample(stream, &sample(time, duration, key, data)?) }
    }

    pub fn write_video(&mut self, p: &Packet) -> Result<()> {
        if self.base.is_none() && !p.key {
            return Ok(());
        }
        let base = *self.base.get_or_insert(p.pts);
        for a in std::mem::take(&mut self.early_audio) {
            self.write_audio(&a)?;
        }
        self.write(self.video, p.pts - base, self.frame, p.key, &p.data)
    }

    pub fn write_audio(&mut self, s: &Sound) -> Result<()> {
        let Some(base) = self.base else {
            self.early_audio.push(s.clone());
            return Ok(());
        };
        let (pc, Some(mic)) = s else { return write_sound(&self.writer, self.audio, base, &s.0) };
        write_sound(&self.writer, self.audio, base, &mix(pc.clone(), &mut [mic.clone()].into(), 100))?;
        for ((writer, track), p) in self.parts.iter().zip([pc, mic]) {
            write_sound(writer, *track, base, p)?;
        }
        Ok(())
    }

    pub fn finish(self) -> Result<()> {
        for (writer, _) in &self.parts {
            // The clip itself matters more.
            if let Err(e) = unsafe { writer.Finalize() } {
                super::log(&format!("Sound file: {}", e.message()));
            }
        }
        unsafe { self.writer.Finalize() }
    }
}

fn write_sound(writer: &IMFSinkWriter, track: u32, base: i64, p: &Packet) -> Result<()> {
    // Cut off sound from before the first frame.
    let early = ((base - p.pts).max(0) * RATE / SECOND * BLOCK) as usize;
    if early >= p.data.len() {
        return Ok(());
    }
    let data = &p.data[early..];
    let duration = data.len() as i64 / BLOCK * SECOND / RATE;
    unsafe { writer.WriteSample(track, &sample((p.pts - base).max(0), duration, false, data)?) }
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
    let write = || -> Result<()> {
        let mut w = Mp4Writer::new(&path, &s.format, s.apart)?;
        let mut audio = s.audio.iter().peekable();
        for v in &s.video {
            w.write_video(&v.load()?)?;
            while let Some(a) = audio.next_if(|a| a.0.pts <= v.pts) {
                w.write_audio(a)?;
            }
        }
        w.finish()
    };
    write().map_err(|e| e.message().to_string())?;
    Ok(path)
}

/// Writes events until the sender is dropped. A display change starts a new file.
pub fn record(folder: &Path, kind: &str, events: Receiver<Event>) -> std::result::Result<Vec<PathBuf>, String> {
    let mut files = Vec::new();
    let mut writer: Option<Mp4Writer> = None;
    let text = |e: windows::core::Error| e.message().to_string();
    for event in events {
        match event {
            Event::Format(f, apart) => {
                if let Some(w) = writer.take() {
                    w.finish().map_err(text)?;
                }
                let path = new_path(folder, kind).map_err(|e| e.to_string())?;
                writer = Some(Mp4Writer::new(&path, &f, apart).map_err(text)?);
                files.push(path);
            }
            Event::Video(p) => {
                if let Some(w) = &mut writer {
                    w.write_video(&p).map_err(text)?;
                }
            }
            Event::Audio(p) => {
                if let Some(w) = &mut writer {
                    w.write_audio(&p).map_err(text)?;
                }
            }
        }
    }
    if let Some(w) = writer {
        w.finish().map_err(text)?;
    }
    Ok(files)
}
