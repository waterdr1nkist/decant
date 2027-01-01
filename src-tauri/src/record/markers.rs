//! Moments worth finding again in a clip: ones somebody marked with a key, and loud ones noticed by themselves.
//!
//! They're kept beside the clip, in a small file called `<clip>.markers.json`. So the folder is still the whole library, and a clip
//! without one is simply a clip without markers.

use super::buffer::SECOND;
use super::lock;
use crate::proc::Res;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// `at` is seconds into the clip. `auto` is one nobody made: it was loud there.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub struct Marker { pub at: f64, #[serde(default, skip_serializing_if = "std::ops::Not::not")] pub auto: bool }
#[derive(Serialize, Deserialize)]
struct Kept { version: u32, markers: Vec<Marker> }

/// A stretch of recorded time: from and to on the recorder's clock, and the moment that would be 0 in the file.
pub type Span = (i64, i64, i64);

/// What was marked while anything records, on the recorder's own clock. Which file it ends up in is only known once one is saved.
static MARKED: Mutex<VecDeque<(i64, bool)>> = Mutex::new(VecDeque::new());
/// Plenty for a day of play, and nothing to speak of in memory.
const MOST: usize = 4000;
/// Two presses this close together were meant as one. And what's loud stays loud for a while.
const SAME: i64 = SECOND / 2;
const SAME_LOUD: i64 = 5 * SECOND;

/// False if this moment had been marked already.
pub fn add(at: i64, auto: bool) -> bool { add_to(&mut lock(&MARKED), at, auto) }
fn add_to(all: &mut VecDeque<(i64, bool)>, at: i64, auto: bool) -> bool {
    // The replay and a recording can run together, and both hear the same thing.
    let near = if auto { SAME_LOUD } else { SAME };
    if all.iter().rev().take(50).any(|(t, a)| *a == auto && (at - t).abs() < near) { return false }
    if all.len() >= MOST { all.pop_front(); }
    all.push_back((at, auto));
    true
}
pub fn forget() { lock(&MARKED).clear(); }

/// The markers that fall inside a file made of these stretches, where they are in that file.
pub fn within(spans: &[Span]) -> Vec<Marker> { place(&lock(&MARKED).iter().copied().collect::<Vec<_>>(), spans) }
fn place(all: &[(i64, bool)], spans: &[Span]) -> Vec<Marker> {
    let mut out: Vec<Marker> = all.iter().filter_map(|(t, auto)| {
        let (_, _, base) = spans.iter().find(|(from, to, _)| (*from..=*to).contains(t))?;
        Some(Marker { at: round((t - base) as f64 / SECOND as f64), auto: *auto })
    }).collect();
    out.sort_by(|a, b| a.at.total_cmp(&b.at));
    out
}
fn round(s: f64) -> f64 { (s * 1000.0).round() / 1000.0 }

/// `Clip.mp4` has its markers in `Clip.mp4.markers.json`, so a clip of the same name in another format has its own.
pub fn beside(clip: &Path) -> PathBuf {
    let mut name = clip.file_name().unwrap_or_default().to_os_string();
    name.push(".markers.json");
    clip.with_file_name(name)
}
/// Nothing if there are none, or if what's there can't be read.
pub fn of(clip: &Path) -> Vec<Marker> {
    let file = beside(clip);
    // Anyone could have put a file there, and nobody marks this much.
    if std::fs::metadata(&file).map_or(true, |m| m.len() > 1 << 20) { return vec![] }
    let kept = std::fs::read(&file).ok().and_then(|b| serde_json::from_slice::<Kept>(&b).ok());
    let mut all = kept.map(|k| k.markers).unwrap_or_default();
    all.retain(|m| m.at.is_finite() && m.at >= 0.0);
    all.sort_by(|a, b| a.at.total_cmp(&b.at));
    all
}
/// Without any, there's no file either.
pub fn write(clip: &Path, markers: &[Marker]) -> Res {
    if markers.is_empty() { return Ok(()) }
    let text = serde_json::to_vec(&Kept { version: 1, markers: markers.to_vec() }).map_err(|e| e.to_string())?;
    std::fs::write(beside(clip), text).map_err(|e| e.to_string())
}
/// The markers of a part of a clip, for the copy with only that part.
pub fn part(all: &[Marker], start: f64, end: f64) -> Vec<Marker> {
    all.iter().filter(|m| (start..=end).contains(&m.at)).map(|m| Marker { at: round(m.at - start), ..*m }).collect()
}

/// A file's markers go where the file goes: these are the extra pairs to rename along with it.
pub fn along(pairs: &[(PathBuf, PathBuf)]) -> Vec<(PathBuf, PathBuf)> {
    let same = |a: &Path, b: &Path| a.to_string_lossy().to_lowercase() == b.to_string_lossy().to_lowercase();
    pairs.iter().filter_map(|(a, b)| {
        let (from, to) = (beside(a), beside(b));
        (from.is_file() && !pairs.iter().any(|(x, y)| same(x, &from) || same(y, &to))).then_some((from, to))
    }).collect()
}
/// The markers that are there, for files about to be thrown away.
pub fn with(paths: &[PathBuf]) -> Vec<PathBuf> {
    let more: Vec<PathBuf> = paths.iter().map(|p| beside(p)).filter(|m| m.is_file() && !paths.contains(m)).collect();
    [paths, &more].concat()
}

/// Notices when it's suddenly much louder than it has been. It only hears the sound that's being recorded anyway.
pub struct Loud {
    /// How strong each of the last tenths of a second was.
    lately: VecDeque<f32>,
    /// The tenth of a second being heard: the sum of its samples, squared, and how many there are.
    sum: f64,
    count: usize,
    /// Tenths until it listens again.
    rest: u32,
}
impl Loud {
    /// Half a minute, so a busy stretch becomes the new normal and doesn't go on setting it off.
    const LONG: usize = 300;
    /// It has to know what's normal first.
    const LEAST: usize = 30;
    /// Four times as loud as usual, in decibels.
    pub const OVER: f32 = 12.0;
    /// A rustle in a silent room is far above silence too, and nobody wants that marked.
    const FLOOR: f32 = -48.0;
    const REST: u32 = 50;
    const PIECE: usize = super::audio::RATE as usize / 10 * 2;

    pub fn new() -> Self { Loud { lately: VecDeque::new(), sum: 0.0, count: 0, rest: 0 } }
    /// Takes the next samples, left and right in turn, and says how many samples in it got loud.
    pub fn hear(&mut self, samples: impl Iterator<Item = i16>) -> Option<usize> {
        let mut found = None;
        for (n, s) in samples.enumerate() {
            self.sum += (s as f64 / 32_768.0).powi(2);
            self.count += 1;
            if self.count == Self::PIECE {
                let strong = (self.sum / self.count as f64) as f32;
                (self.sum, self.count) = (0.0, 0);
                if self.piece(strong) { found.get_or_insert(n + 1); }
            }
        }
        found
    }
    fn piece(&mut self, strong: f32) -> bool {
        let level = |p: f32| 10.0 * p.max(1e-10).log10();
        let usual = level(self.lately.iter().sum::<f32>() / self.lately.len().max(1) as f32).max(Self::FLOOR);
        self.rest = self.rest.saturating_sub(1);
        let over = self.lately.len() >= Self::LEAST && self.rest == 0 && level(strong) >= usual + Self::OVER;
        if over { self.rest = Self::REST; }
        if self.lately.len() == Self::LONG { self.lately.pop_front(); }
        self.lately.push_back(strong);
        over
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tone this loud, for this many tenths of a second.
    fn tone(db: f32, tenths: usize) -> impl Iterator<Item = i16> {
        let top = 32_767.0 * 2f32.sqrt() * 10f32.powf(db / 20.0);
        (0..Loud::PIECE / 2 * tenths).flat_map(move |i| [((i as f32 * 0.06).sin() * top) as i16; 2])
    }

    #[test]
    fn only_sudden_loudness_counts() {
        let mut l = Loud::new();
        assert_eq!(l.hear(tone(-3.0, 5)), None, "it doesn't know what's normal yet");
        let mut l = Loud::new();
        assert_eq!(l.hear(tone(-30.0, 60)), None);
        assert_eq!(l.hear(tone(-21.0, 10)), None, "9 dB louder isn't enough");
        let at = l.hear(tone(-12.0, 10)).expect("much louder");
        assert!(at <= Loud::PIECE * 2, "noticed at once: {at}");
        assert_eq!(l.hear(tone(-12.0, 30)), None, "once for each time");
        // It stays this loud, so it's what's normal now.
        assert_eq!(l.hear(tone(-12.0, 400)), None);
        assert_eq!(l.hear(tone(-30.0, 400)), None, "getting quieter is nothing");
        assert!(l.hear(tone(-12.0, 3)).is_some(), "and then it counts again");
        // From nothing at all to hardly anything.
        let mut l = Loud::new();
        assert_eq!(l.hear(tone(-100.0, 100).chain(tone(-45.0, 10))), None);
        assert!(l.hear(tone(-20.0, 2)).is_some());
    }

    #[test]
    fn markers_land_where_they_are_in_the_file() {
        let s = |n: f64| (n * SECOND as f64) as i64;
        // Recorded from 10 to 20, paused, and on from 50 to 60, which follows straight on.
        let spans = [(s(10.0), s(20.0), s(10.0)), (s(50.0), s(60.0), s(40.0))];
        let all = [(s(5.0), false), (s(12.5), false), (s(30.0), false), (s(51.0), true), (s(61.0), false)];
        assert_eq!(place(&all, &spans), [Marker { at: 2.5, auto: false }, Marker { at: 11.0, auto: true }]);
        let mut ring = VecDeque::new();
        assert!(add_to(&mut ring, s(1.0), false) && !add_to(&mut ring, s(1.2), false) && add_to(&mut ring, s(1.3), true) && !add_to(&mut ring, s(4.0), true) && add_to(&mut ring, s(4.0), false));
        for n in 0..MOST + 5 { add_to(&mut ring, s(100.0 + n as f64), false); }
        assert_eq!(ring.len(), MOST);
    }

    #[test]
    fn they_are_kept_beside_the_clip_and_go_where_it_goes() {
        let d = tempfile::tempdir().unwrap();
        let clip = d.path().join("My clip.mp4");
        std::fs::write(&clip, "x").unwrap();
        write(&clip, &[]).unwrap();
        assert!(!beside(&clip).exists() && of(&clip).is_empty());
        let marks = [Marker { at: 1.5, auto: false }, Marker { at: 4.0, auto: true }];
        write(&clip, &marks).unwrap();
        assert_eq!(beside(&clip).file_name().unwrap(), "My clip.mp4.markers.json");
        assert_eq!(std::fs::read_to_string(beside(&clip)).unwrap(), r#"{"version":1,"markers":[{"at":1.5},{"at":4.0,"auto":true}]}"#);
        assert_eq!(of(&clip), marks);
        assert_eq!(part(&marks, 1.0, 2.0), [Marker { at: 0.5, auto: false }]);

        // Renamed, and one left by a clip that's long gone doesn't get in the way.
        let to = d.path().join("Better name.mp4");
        std::fs::write(beside(&to), "{}").unwrap();
        crate::rename::apply(&[(clip.clone(), to.clone())]).unwrap();
        assert_eq!(of(&to), marks);
        assert!(!beside(&clip).exists());
        // Chosen by hand as well, it's only renamed once.
        let back = [(to.clone(), clip.clone()), (beside(&to), beside(&clip))];
        assert!(along(&back).is_empty());
        crate::rename::apply(&back).unwrap();
        assert_eq!(of(&clip), marks);
        assert_eq!(with(std::slice::from_ref(&clip)), [clip.clone(), beside(&clip)]);
        assert_eq!(with(&[clip.clone(), beside(&clip)]).len(), 2);

        // Two swap names, and each keeps its own.
        let other = d.path().join("Other.mp4");
        std::fs::write(&other, "y").unwrap();
        write(&other, &[Marker { at: 9.0, auto: false }]).unwrap();
        crate::rename::apply(&[(clip.clone(), other.clone()), (other.clone(), clip.clone())]).unwrap();
        assert_eq!((of(&clip)[0].at, of(&other).len()), (9.0, 2));
        std::fs::write(beside(&clip), "not what it should be").unwrap();
        assert!(of(&clip).is_empty());
    }
}
