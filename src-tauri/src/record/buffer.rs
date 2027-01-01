// From Crust, https://github.com/kleo6647/Crust, changed to fit Decant.
// MIT License, Copyright (c) 2026 kleo6647. The full licence is in THIRD_PARTY.md.

use super::drive::Place;
use std::collections::VecDeque;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};

/// All times are in 100 ns units on the Windows performance counter clock.
pub const SECOND: i64 = 10_000_000;

#[derive(Clone)]
pub struct Packet {
    pub pts: i64,
    pub key: bool,
    pub data: Arc<[u8]>,
}

/// What the PC plays, and the microphone if it is kept apart. Both cover the same time.
pub type Sound = (Packet, Option<Packet>);

/// A frame of the replay.
#[derive(Clone)]
pub struct Frame {
    pub pts: i64,
    pub key: bool,
    data: Data,
}

#[derive(Clone)]
enum Data {
    Memory(Arc<[u8]>),
    Drive(Place),
}

impl Frame {
    pub fn load(&self) -> std::io::Result<Packet> {
        let data = match &self.data {
            Data::Memory(d) => d.clone(),
            Data::Drive(place) => place.read()?,
        };
        Ok(Packet { pts: self.pts, key: self.key, data })
    }
}

#[derive(Debug, PartialEq)]
pub struct VideoFormat {
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub bitrate: u32,
    pub hevc: bool,
    /// SPS and PPS (and VPS for HEVC), which the MP4 file needs up front.
    pub header: Vec<u8>,
}

pub enum Event {
    /// The second one tells whether the microphone is kept apart.
    Format(Arc<VideoFormat>, bool),
    Video(Packet),
    Audio(Sound),
}

#[derive(Default)]
pub struct Buffer {
    keep: i64,
    format: Option<Arc<VideoFormat>>,
    video: VecDeque<Frame>,
    audio: VecDeque<Sound>,
    /// Whether the microphone is kept apart.
    apart: bool,
    recorder: Option<Sender<Event>>,
}

pub type Shared = Arc<Mutex<Buffer>>;

pub struct Snapshot {
    pub format: Arc<VideoFormat>,
    pub video: Vec<Frame>,
    pub audio: Vec<Sound>,
    pub apart: bool,
}

impl Buffer {
    pub fn new(seconds: u32, apart: bool) -> Self {
        Buffer { keep: seconds as i64 * SECOND, apart, ..Default::default() }
    }

    /// A new encoder session started. Old frames cannot share a file with the new ones.
    pub fn set_format(&mut self, format: VideoFormat) {
        let format = Arc::new(format);
        self.video.clear();
        self.send(|| Event::Format(format.clone(), self.apart));
        self.format = Some(format);
    }

    pub fn push_video(&mut self, p: Packet) {
        self.send(|| Event::Video(p.clone()));
        let (key, oldest_wanted) = (p.key, p.pts - self.keep);
        self.video.push_back(Frame { pts: p.pts, key, data: Data::Memory(p.data) });
        if !key {
            return;
        }
        // Playback must start on a keyframe, so drop only whole groups of frames.
        while let Some(next) = self.video.iter().skip(1).position(|p| p.key) {
            if self.video[next + 1].pts > oldest_wanted {
                break;
            }
            self.video.drain(..=next);
        }
    }

    /// The newest frames, which are not on the drive yet.
    pub fn in_memory(&self) -> Vec<Packet> {
        let new = self.video.iter().rev().map_while(|f| match &f.data {
            Data::Memory(d) => Some(Packet { pts: f.pts, key: f.key, data: d.clone() }),
            Data::Drive(_) => None,
        });
        let mut list: Vec<_> = new.collect();
        list.reverse();
        list
    }

    /// Lets go of the memory of frames that are on the drive now.
    pub fn moved(&mut self, places: Vec<(i64, Place)>) {
        let mut places = places.into_iter().rev().peekable();
        for f in self.video.iter_mut().rev() {
            // Newer frames came in meanwhile, and some of the written ones may be gone already.
            while places.next_if(|p| p.0 > f.pts).is_some() {}
            match places.peek() {
                None => break,
                Some(p) if p.0 == f.pts => f.data = Data::Drive(places.next().unwrap().1),
                Some(_) => {}
            }
        }
    }

    pub fn push_audio(&mut self, s: Sound) {
        self.send(|| Event::Audio(s.clone()));
        let oldest_wanted = self.video.front().map_or(s.0.pts - self.keep, |v| v.pts) - SECOND;
        self.audio.push_back(s);
        while self.audio.front().is_some_and(|a| a.0.pts < oldest_wanted) {
            self.audio.pop_front();
        }
    }

    /// How many seconds are kept, how many bytes they take in memory, and how many on the drive.
    pub fn held(&self) -> (f64, u64, u64) {
        let (Some(first), Some(last)) = (self.video.front(), self.video.back()) else { return (0.0, 0, 0) };
        let sound: usize = self.audio.iter().map(|s| s.0.data.len() + s.1.as_ref().map_or(0, |m| m.data.len())).sum();
        let (memory, drive) = self.video.iter().fold((sound as u64, 0), |(m, d), f| match &f.data { Data::Memory(b) => (m + b.len() as u64, d), Data::Drive(p) => (m, d + p.length() as u64) });
        ((last.pts - first.pts) as f64 / SECOND as f64, memory, drive)
    }

    pub fn snapshot(&self) -> Option<Snapshot> {
        if self.video.is_empty() {
            return None;
        }
        Some(Snapshot {
            format: self.format.clone()?,
            video: self.video.iter().cloned().collect(),
            audio: self.audio.iter().cloned().collect(),
            apart: self.apart,
        })
    }

    pub fn start_recording(&mut self, sender: Sender<Event>) {
        self.recorder = Some(sender);
        if let Some(f) = self.format.clone() {
            self.send(|| Event::Format(f, self.apart));
        }
    }

    /// Dropping the sender tells the recording thread to finish its file.
    pub fn stop_recording(&mut self) {
        self.recorder = None;
    }

    fn send(&self, event: impl FnOnce() -> Event) {
        if let Some(r) = &self.recorder {
            // Fails only when the recording thread died, and that thread reports its own error.
            let _ = r.send(event());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn packet(pts: i64, key: bool) -> Packet {
        Packet { pts, key, data: Arc::from([0u8].as_slice()) }
    }

    #[test]
    fn keeps_requested_length_and_starts_on_keyframe() {
        let mut b = Buffer::new(5, false);
        b.set_format(VideoFormat { width: 2, height: 2, fps: 10, bitrate: 1, hevc: false, header: vec![] });
        for i in 0..200 {
            b.push_video(packet(i * SECOND / 10, i % 10 == 0));
            b.push_audio((packet(i * SECOND / 10, false), None));
            let s = b.snapshot().unwrap();
            assert!(s.video[0].key);
            let length = s.video.last().unwrap().pts - s.video[0].pts;
            assert!(length <= 6 * SECOND);
            assert!(i < 50 || length >= 5 * SECOND);
            assert!(s.audio[0].0.pts <= s.video[0].pts, "audio must cover the whole clip");
        }
        assert!(b.audio.len() <= 75);
    }

    #[test]
    fn says_how_much_is_kept() {
        let mut b = Buffer::new(5, false);
        assert_eq!(b.held(), (0.0, 0, 0));
        for i in 0..31 { b.push_video(packet(i * SECOND / 10, i % 10 == 0)); }
        b.push_audio((packet(0, false), Some(packet(0, false))));
        assert_eq!(b.held(), (3.0, 33, 0));
    }

    #[test]
    fn format_change_drops_old_video() {
        let mut b = Buffer::new(5, false);
        let f = |w| VideoFormat { width: w, height: 2, fps: 10, bitrate: 1, hevc: false, header: vec![] };
        b.set_format(f(2));
        b.push_video(packet(0, true));
        b.set_format(f(4));
        assert!(b.snapshot().is_none());
    }
}
