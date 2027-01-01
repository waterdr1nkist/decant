// From Crust, https://github.com/kleo6647/Crust, changed to fit Decant.
// MIT License, Copyright (c) 2026 kleo6647. The full licence is in THIRD_PARTY.md.

use super::buffer::{Packet, SECOND, Shared};
use super::Options;
use super::game::{self, Game};
use super::markers::{self, Loud};
use super::now;
use std::collections::VecDeque;
use std::mem::ManuallyDrop;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::Duration;
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;
use windows::Win32::System::Com::*;
use windows::Win32::System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_HIGHEST};
use windows::Win32::System::Variant::VT_BLOB;
use windows::Win32::Foundation::{ERROR_TIMEOUT, PROPERTYKEY};
use windows::core::{GUID, HRESULT, HSTRING, Interface, Ref, Result};

/// Sound is kept as 48 kHz stereo 16-bit.
pub const RATE: i64 = 48_000;
pub const BLOCK: i64 = 4;

/// Windows sends nothing while the PC is silent, so gaps are filled to keep sound and video in step.
struct Timeline {
    start: i64,
    frames: i64,
    /// The end of what's there: left and right.
    last: [i16; 2],
    /// Something was left out since then, so what comes next doesn't follow on from it.
    torn: bool,
}

/// More than this is a real gap, or sound that's there twice. It's put right at once.
const DRIFT: i64 = SECOND / 25;
/// Less than this is only how unevenly packets arrive. In between, two clocks don't run equally fast, and a frame is
/// added to or left out of each packet until they agree: too little to hear, and faster than any clock is wrong.
const SLIP: i64 = SECOND / 200;
/// Frames over which one sound becomes another, which takes 4 ms. A straight cut would click.
const FADE: usize = RATE as usize / 250;

/// Some sound devices stamp packets up to 200 ms in the future, which would put sound behind the
/// picture. A packet cannot end after it was read, so any excess is the device's offset.
///
/// Devices also get a single packet wrong now and then, and a replay can run for days. So it takes a few packets in a
/// row to believe a new offset, and what isn't seen any more wears off.
#[derive(Default)]
struct Offset {
    ahead: i64,
    /// When the last packet was read.
    at: i64,
    /// How many packets in a row were further ahead than that.
    odd: u32,
}

impl Offset {
    /// No device is further ahead than this.
    const MOST: i64 = SECOND / 4;
    /// How long it takes for all of that to wear off.
    const FADES: i64 = 10 * SECOND;
    /// How far a packet may be past the offset and still be right.
    const LOOSE: i64 = SECOND / 50;
    /// Packets in a row that have to agree.
    const SURE: u32 = 5;

    /// When a packet really began. None if its own time can't be right.
    fn fix(&mut self, t: i64, frames: i64, now: i64) -> Option<i64> {
        // A silent PC sends nothing, and that says nothing about the offset.
        let since = (now - self.at).clamp(0, SECOND / 5);
        self.at = now;
        self.ahead = (self.ahead - Self::MOST * since / Self::FADES).max(0);
        let over = t + frames * SECOND / RATE - now;
        self.odd = if over > self.ahead + Self::LOOSE { self.odd + 1 } else { 0 };
        if over > self.ahead && (self.odd == 0 || self.odd >= Self::SURE) {
            self.ahead = over.min(Self::MOST);
        }
        (over <= self.ahead + Self::LOOSE).then_some(t - self.ahead)
    }
}

/// The frames in some sound: left and right.
fn frames(data: &[u8]) -> impl ExactSizeIterator<Item = [i16; 2]> + '_ {
    data.chunks_exact(BLOCK as usize).map(|f| [i16::from_le_bytes([f[0], f[1]]), i16::from_le_bytes([f[2], f[3]])])
}
/// `n` of `of` on the way from one frame to another.
fn between(a: [i16; 2], b: [i16; 2], n: usize, of: usize) -> [u8; 4] {
    let at = |c: usize| (a[c] as i32 + (b[c] as i32 - a[c] as i32) * n as i32 / of as i32) as i16;
    let ([a, b], [c, d]) = (at(0).to_le_bytes(), at(1).to_le_bytes());
    [a, b, c, d]
}
/// Lets sound begin at `from`, where the sound before it ended.
fn ease(data: &mut [u8], from: [i16; 2]) {
    let n = FADE.min(data.len() / BLOCK as usize);
    for (i, f) in data.chunks_exact_mut(BLOCK as usize).take(n).enumerate() {
        let to = [i16::from_le_bytes([f[0], f[1]]), i16::from_le_bytes([f[2], f[3]])];
        f.copy_from_slice(&between(from, to, i + 1, n + 1));
    }
}
/// The same sound with one frame more, or one less. It moves over to its neighbour bit by bit, so there's no step.
fn slip(data: &[u8], longer: bool) -> Vec<u8> {
    let all: Vec<_> = frames(data).collect();
    if all.len() < 2 {
        return data.to_vec();
    }
    let n = FADE.min(all.len() - 1);
    let count = if longer { all.len() + 1 } else { all.len() - 1 };
    let other = |i: usize| if longer { all[i.max(1) - 1] } else { all[i + 1] };
    (0..count).flat_map(|i| between(all[i.min(all.len() - 1)], other(i), (i + 1).min(n), n)).collect()
}

impl Timeline {
    fn new(start: i64) -> Self {
        Timeline { start, frames: 0, last: [0; 2], torn: false }
    }

    fn next(&self) -> i64 {
        self.start + self.frames * SECOND / RATE
    }

    fn emit(&mut self, data: &[u8], out: &mut impl FnMut(Packet)) {
        if !data.is_empty() {
            out(Packet { pts: self.next(), key: false, data: data.into() });
            self.frames += data.len() as i64 / BLOCK;
            self.last = frames(&data[data.len() - BLOCK as usize..]).next().unwrap_or_default();
        }
    }

    fn silence_until(&mut self, t: i64, out: &mut impl FnMut(Packet)) {
        let gap = t - self.next();
        if gap > 5 * SECOND {
            // The PC was asleep. Start over instead of inventing hours of silence.
            *self = Timeline::new(t);
        } else if gap > 0 {
            let mut quiet = vec![0; (gap * RATE / SECOND * BLOCK) as usize];
            ease(&mut quiet, self.last);
            self.emit(&quiet, out);
        }
    }

    fn push(&mut self, t: i64, data: &[u8], out: &mut impl FnMut(Packet)) {
        let gap = t - self.next();
        if gap.abs() <= SLIP && !self.torn {
            return self.emit(data, out);
        }
        let mut rest = if gap.abs() <= SLIP {
            data.to_vec()
        } else if gap.abs() <= DRIFT {
            slip(data, gap > 0)
        } else {
            self.torn = true;
            self.silence_until(t, out);
            let overlap = (-gap).max(0) * RATE / SECOND * BLOCK;
            data[(overlap as usize).min(data.len())..].to_vec()
        };
        if rest.is_empty() {
            return;
        }
        if std::mem::take(&mut self.torn) {
            ease(&mut rest, self.last);
        }
        self.emit(&rest, out);
    }

    /// Real sound arrives within about 20 ms, so 200 ms without any means silence.
    fn idle(&mut self, now: i64, out: &mut impl FnMut(Packet)) {
        if now - self.next() > SECOND / 5 {
            self.silence_until(now - SECOND / 10, out);
        }
    }
}

/// What the page wants to see the level of.
#[derive(serde::Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Hear { sound: bool, #[serde(default)] game_only: bool, #[serde(default)] app: String, mic: bool, mic_device: String }
/// The loudest moment since the last time, in decibels: 0 is as loud as it gets, and -100 is silence. Nothing if it can't be heard at all.
#[derive(serde::Serialize, Clone, Copy, Debug, PartialEq)]
pub struct Levels { pub sound: Option<f32>, pub mic: Option<f32> }
fn loudest<'a>(packets: impl Iterator<Item = &'a Packet>) -> f32 {
    let top = packets.flat_map(|p| frames(&p.data)).flatten().map(|v| v.unsigned_abs()).max().unwrap_or(0);
    if top == 0 { -100.0 } else { 20.0 * (top as f32 / 32_768.0).log10() }
}

/// Listens without keeping anything, and says how loud it is about 15 times a second. It ends when `tell` says so, or `stop`.
pub fn meter(want: &Hear, stop: &AtomicBool, mut tell: impl FnMut(Levels) -> bool) {
    let mut sound = want.sound.then(|| Track::new(eRender, String::new()).only(want.game_only, &want.app));
    let mut mic = want.mic.then(|| Track::new(eCapture, want.mic_device.clone()));
    while !stop.load(Ordering::Relaxed) {
        for _ in 0..6 {
            std::thread::sleep(Duration::from_millis(11));
            if let Some(s) = sound.as_mut().filter(|s| s.game.is_some()) { let _ = s.collect(); }
        }
        let level = |t: &mut Option<Track>| t.as_mut().and_then(|t| { let _ = t.poll(); let l = loudest(t.packets.iter()); t.packets.clear(); t.device.is_some().then_some(l) });
        if !tell(Levels { sound: level(&mut sound), mic: level(&mut mic) }) { return }
    }
}

/// The programs that have something to play, or could.
pub fn speakers() -> Result<Vec<u32>> {
    unsafe {
        let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let sessions = devices.GetDefaultAudioEndpoint(eRender, eConsole)?.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None)?.GetSessionEnumerator()?;
        Ok((0..sessions.GetCount()?).filter_map(|n| sessions.GetSession(n).ok()?.cast::<IAudioSessionControl2>().ok()?.GetProcessId().ok()).filter(|p| *p != 0).collect())
    }
}

/// Collects what the PC plays and the microphone, mixed or apart.
pub fn run(shared: &Shared, config: &Options, stop: &AtomicBool, report: impl Fn(&str)) {
    let mut game = Track::new(eRender, String::new()).only(config.game_only, &config.app);
    let mut voice = config.mic.then(|| Track::new(eCapture, config.mic_device.clone()));
    let mut loud = config.auto_mark.then(Loud::new);
    if config.game_only || !config.app.is_empty() {
        // A busy game must not make this late, see `wait`.
        let _ = unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST) };
    }
    while !stop.load(Ordering::Relaxed) {
        game.wait();
        if let Some(e) = game.poll() {
            super::log(&format!("Sound: {e}"));
        }
        if let Some(e) = voice.as_mut().and_then(Track::poll) {
            report(&format!("Check that it is plugged in and that Windows lets apps use it. {e}"));
        }
        while let Some(p) = game.packets.front() {
            // The microphone may arrive a little later than the game's sound.
            if voice.as_ref().is_some_and(|v| end(p) > v.timeline.next()) {
                break;
            }
            let mut p = game.packets.pop_front().unwrap();
            if !config.sound {
                p.data = vec![0; p.data.len()].into();
            }
            let sound = match &mut voice {
                None => (p, None),
                // The microphone alone covers exactly the same time, on silence.
                Some(v) if config.separate => {
                    let quiet = Packet { data: vec![0; p.data.len()].into(), ..p.clone() };
                    (p, Some(mix(quiet, &mut v.packets, config.mic_volume)))
                }
                Some(v) => (mix(p, &mut v.packets, config.mic_volume), None),
            };
            if let Some(l) = &mut loud {
                // The microphone counts as much as the game does, wherever it's kept.
                let both = |(a, b): ([i16; 2], [i16; 2])| [a[0].saturating_add(b[0]), a[1].saturating_add(b[1])];
                let at = match &sound {
                    (p, None) => l.hear(frames(&p.data).flatten()),
                    (p, Some(m)) => l.hear(frames(&p.data).zip(frames(&m.data)).flat_map(both)),
                };
                if let Some(n) = at { markers::add(sound.0.pts + n as i64 / 2 * SECOND / RATE, true); }
            }
            shared.lock().unwrap().push_audio(sound);
        }
    }
}

fn end(p: &Packet) -> i64 {
    p.pts + p.data.len() as i64 / BLOCK * SECOND / RATE
}

/// Adds the microphone to a piece of game sound, and drops the microphone packets that are used up.
pub fn mix(game: Packet, mic: &mut VecDeque<Packet>, volume: u32) -> Packet {
    let mut data = game.data.to_vec();
    for m in mic.iter() {
        let late = ((m.pts - game.pts) * RATE + SECOND / 2).div_euclid(SECOND) * BLOCK;
        let (to, from) = (late.max(0) as usize, (-late).max(0) as usize);
        if to >= data.len() || from >= m.data.len() {
            continue;
        }
        for (a, b) in data[to..].chunks_exact_mut(2).zip(m.data[from..].chunks_exact(2)) {
            let voice = i16::from_le_bytes([b[0], b[1]]) as i32 * volume as i32 / 100;
            let sum = (i16::from_le_bytes([a[0], a[1]]) as i32 + voice).clamp(i16::MIN as i32, i16::MAX as i32);
            a.copy_from_slice(&(sum as i16).to_le_bytes());
        }
    }
    let done = end(&game);
    while mic.front().is_some_and(|m| end(m) <= done) {
        mic.pop_front();
    }
    Packet { data: data.into(), ..game }
}

/// The sound of one device, without holes, whatever happens to the device.
struct Track {
    kind: EDataFlow,
    /// The id of a device, or empty for the default one.
    wanted: String,
    /// Records only the game instead of the device, as long as one is running.
    game_only: bool,
    /// Records only this program, by its file name. Comes before the game.
    app: String,
    game: Option<Game>,
    timeline: Timeline,
    packets: VecDeque<Packet>,
    devices: Option<IMMDeviceEnumerator>,
    device: Option<Device>,
    polls: u32,
    last_error: String,
}

impl Track {
    fn new(kind: EDataFlow, wanted: String) -> Self {
        Track {
            kind,
            wanted,
            game_only: false,
            app: String::new(),
            game: None,
            timeline: Timeline::new(now()),
            packets: VecDeque::new(),
            devices: None,
            device: None,
            polls: 0,
            last_error: String::new(),
        }
    }

    fn only(mut self, game: bool, app: &str) -> Self {
        (self.game_only, self.app) = (game, app.into());
        self
    }

    /// Waits 100 ms. Windows keeps a second of sound, so collecting it rarely loses nothing and saves CPU,
    /// but of a single app it only keeps 30 ms.
    fn wait(&mut self) {
        if self.game.is_none() {
            return std::thread::sleep(Duration::from_millis(100));
        }
        for _ in 0..10 {
            std::thread::sleep(Duration::from_millis(10));
            // `poll` gets the same error and handles it.
            let _ = self.collect();
        }
    }

    /// Returns an error once, when it is a new one.
    fn poll(&mut self) -> Option<String> {
        let result = self.read();
        self.timeline.idle(now(), &mut |p| self.packets.push_back(p));
        // No device, or it was unplugged. The track goes on in silence, and it is tried again.
        let error = result.err()?.message();
        self.device = None;
        if error == self.last_error {
            return None;
        }
        self.last_error.clone_from(&error);
        Some(error)
    }

    fn read(&mut self) -> Result<()> {
        // Once a second, follow the user to another device.
        let check = self.polls % 10 == 0;
        self.polls += 1;
        if check {
            if self.devices.is_none() {
                self.devices = Some(unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)? });
            }
            if !self.app.is_empty() {
                self.game = self.game.take().filter(Game::is_running).or_else(|| game::running(&self.app));
            } else if self.game_only {
                self.game = game::heard().or(self.game.take().filter(Game::is_running));
            }
            if let Some(game) = self.game {
                let id = format!("game {}", game.process);
                if self.device.as_ref().is_none_or(|d| d.id != id) {
                    // Windows before 2020 can't do it. Then there's no sound, because someone may be on a call.
                    self.device = Some(Device::of_process(game.process, id)?);
                }
                return self.collect();
            }
            if self.game_only || !self.app.is_empty() {
                // Nobody's playing, and whatever is heard now isn't what was asked for.
                self.device = None;
                return Ok(());
            }
            let (device, id) = find_device(self.devices.as_ref().unwrap(), self.kind, &self.wanted)?;
            if self.device.as_ref().is_none_or(|d| d.id != id) {
                self.device = Some(Device::open(&device, id, self.kind)?);
            }
        }
        self.collect()
    }

    fn collect(&mut self) -> Result<()> {
        match &mut self.device {
            Some(d) => d.read(&mut self.timeline, &mut |p| self.packets.push_back(p)),
            None => Ok(()),
        }
    }
}

/// The wanted device, or the default one while that is not plugged in.
fn find_device(devices: &IMMDeviceEnumerator, kind: EDataFlow, wanted: &str) -> Result<(IMMDevice, String)> {
    unsafe {
        if let Some(Ok(device)) = (!wanted.is_empty()).then(|| devices.GetDevice(&HSTRING::from(wanted))) {
            if device.GetState()? == DEVICE_STATE_ACTIVE {
                return Ok((device, wanted.into()));
            }
        }
        let device = devices.GetDefaultAudioEndpoint(kind, eConsole)?;
        let id = id_of(&device)?;
        Ok((device, id))
    }
}

fn id_of(device: &IMMDevice) -> Result<String> {
    unsafe {
        let id = device.GetId()?;
        let text = id.to_string().unwrap_or_default();
        CoTaskMemFree(Some(id.0 as _));
        Ok(text)
    }
}

/// The id and name of every microphone that is plugged in.
pub fn microphones() -> Result<Vec<(String, String)>> {
    // PKEY_Device_FriendlyName
    const NAME: PROPERTYKEY = PROPERTYKEY { fmtid: GUID::from_u128(0xa45c254e_df1c_4efd_8020_67d146a850e0), pid: 14 };
    unsafe {
        let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let list = devices.EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE)?;
        (0..list.GetCount()?)
            .map(|n| {
                let device = list.Item(n)?;
                let name = device.OpenPropertyStore(STGM_READ)?.GetValue(&NAME)?.to_string();
                Ok((id_of(&device)?, short_name(&name).into()))
            })
            .collect()
    }
}

/// "Microphone (USB Audio)" is just "USB Audio" in a list of microphones.
fn short_name(name: &str) -> &str {
    name.strip_prefix("Microphone (").and_then(|n| n.strip_suffix(')')).unwrap_or(name)
}

struct Device {
    client: IAudioClient,
    source: IAudioCaptureClient,
    id: String,
    offset: Offset,
}

impl Device {
    fn open(device: &IMMDevice, id: String, kind: EDataFlow) -> Result<Self> {
        Self::start(unsafe { device.Activate(CLSCTX_ALL, None)? }, id, kind == eRender)
    }

    /// Records one app and everything it started. Windows does this itself, so the app is not touched.
    fn of_process(process: u32, id: String) -> Result<Self> {
        // Windows reads both of these on a thread of its own, maybe after we've stopped waiting. So they're never freed while it might.
        let wanted = Box::into_raw(Box::new(AUDIOCLIENT_ACTIVATION_PARAMS {
            ActivationType: AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK,
            Anonymous: AUDIOCLIENT_ACTIVATION_PARAMS_0 {
                ProcessLoopbackParams: AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS {
                    TargetProcessId: process,
                    ProcessLoopbackMode: PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE,
                },
            },
        }));
        let blob = Box::into_raw(Box::new(ManuallyDrop::new(PROPVARIANT::default())));
        let (done, answer) = mpsc::channel();
        unsafe {
            let inner = &mut *(&mut *blob).Anonymous.Anonymous;
            inner.vt = VT_BLOB;
            inner.Anonymous.blob = BLOB { cbSize: size_of::<AUDIOCLIENT_ACTIVATION_PARAMS>() as u32, pBlobData: wanted as _ };
            let handler: IActivateAudioInterfaceCompletionHandler = Activated(done).into();
            let work = ActivateAudioInterfaceAsync(VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK, &IAudioClient::IID, Some(&**blob), &handler)?;
            if answer.recv_timeout(Duration::from_secs(2)).is_err() {
                return Err(ERROR_TIMEOUT.into());
            }
            drop((Box::from_raw(blob), Box::from_raw(wanted)));
            let (mut result, mut client) = (HRESULT(0), None);
            work.GetActivateResult(&mut result, &mut client)?;
            result.ok()?;
            Self::start(client.ok_or(ERROR_TIMEOUT)?.cast()?, id, true)
        }
    }

    fn start(client: IAudioClient, id: String, loopback: bool) -> Result<Self> {
        unsafe {
            let format = WAVEFORMATEX {
                wFormatTag: 1, // PCM
                nChannels: 2,
                nSamplesPerSec: RATE as u32,
                nAvgBytesPerSec: (RATE * BLOCK) as u32,
                nBlockAlign: BLOCK as u16,
                wBitsPerSample: 16,
                cbSize: 0,
            };
            // Loopback records what a speaker plays. A microphone is recorded directly.
            let loopback = if loopback { AUDCLNT_STREAMFLAGS_LOOPBACK } else { 0 };
            let flags = loopback | AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY;
            client.Initialize(AUDCLNT_SHAREMODE_SHARED, flags, SECOND, 0, &format, None)?;
            let source = client.GetService()?;
            client.Start()?;
            Ok(Device { client, source, id, offset: Offset::default() })
        }
    }

    fn read(&mut self, timeline: &mut Timeline, out: &mut impl FnMut(Packet)) -> Result<()> {
        unsafe {
            while self.source.GetNextPacketSize()? > 0 {
                let (mut data, mut frames, mut flags, mut time) = (std::ptr::null_mut(), 0, 0, 0);
                self.source.GetBuffer(&mut data, &mut frames, &mut flags, None, Some(&mut time))?;
                let size = frames as usize * BLOCK as usize;
                let t = if flags & AUDCLNT_BUFFERFLAGS_TIMESTAMP_ERROR.0 as u32 != 0 {
                    timeline.next()
                } else {
                    self.offset.fix(time as i64, frames as i64, now()).unwrap_or_else(|| timeline.next())
                };
                if flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 {
                    timeline.push(t, &vec![0; size], out);
                } else {
                    timeline.push(t, std::slice::from_raw_parts(data, size), out);
                }
                self.source.ReleaseBuffer(frames)?;
            }
            Ok(())
        }
    }
}

/// Tells the waiting thread that Windows is done.
#[windows::core::implement(IActivateAudioInterfaceCompletionHandler)]
struct Activated(mpsc::Sender<()>);

impl IActivateAudioInterfaceCompletionHandler_Impl for Activated_Impl {
    fn ActivateCompleted(&self, _: Ref<IActivateAudioInterfaceAsyncOperation>) -> Result<()> {
        let _ = self.0.send(());
        Ok(())
    }
}

impl Drop for Device {
    fn drop(&mut self) {
        let _ = unsafe { self.client.Stop() };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const MS: i64 = SECOND / 1000;
    /// Packets are 10 ms long.
    const LONG: i64 = RATE / 100;

    /// Reads one packet that's `ahead` of its real time, and gives how far off it's then thought to be.
    fn read(o: &mut Offset, n: i64, ahead: i64) -> Option<i64> {
        let begins = SECOND + n * 10 * MS;
        // It's read 3 ms after it ended.
        o.fix(begins + ahead, LONG, begins + 13 * MS).map(|t| t - begins)
    }

    #[test]
    fn one_wrong_time_changes_nothing() {
        let mut o = Offset::default();
        for n in 0..1000 {
            match read(&mut o, n, if n == 300 { 200 * MS } else { 0 }) {
                None => assert_eq!(n, 300, "only the wrong one isn't believed"),
                Some(off) => assert_eq!(off, 0, "packet {n}"),
            }
        }
    }
    #[test]
    fn an_offset_is_learned_and_forgotten() {
        let mut o = Offset::default();
        let learn: Vec<_> = (0..200).map(|n| read(&mut o, n, 200 * MS)).collect();
        assert!(learn[..4].iter().all(Option::is_none));
        // All but the 3 ms it's read late, and what wears off between two packets.
        assert!(learn[4..].iter().all(|o| o.is_some_and(|o| (2 * MS..5 * MS).contains(&o))), "{:?}", &learn[4..9]);
        // A minute of silence doesn't count as the device getting better.
        assert!(read(&mut o, 6200, 200 * MS).is_some());
        // Then it's right again: everything would be 197 ms early, for good, if that stayed.
        let after: Vec<_> = (6201..7400).map(|n| read(&mut o, n, 0).unwrap()).collect();
        assert!(after[0] < -180 * MS && after.windows(2).all(|w| w[1] >= w[0]), "slowly, and never further off");
        assert_eq!(after[1000], 0, "within ten seconds");
        // Nonsense isn't believed however often it's said.
        for n in 7400..7500 { assert!(read(&mut o, n, 2 * SECOND).is_none()); }
        assert_eq!(o.ahead, Offset::MOST);
    }

    #[test]
    fn loudness_is_in_decibels() {
        let p = |v: i16| Packet { pts: 0, key: false, data: [v.to_le_bytes(), 0i16.to_le_bytes()].concat().into() };
        assert_eq!(loudest([].iter()), -100.0);
        assert_eq!(loudest([p(0)].iter()), -100.0);
        assert_eq!(loudest([p(3), p(i16::MIN)].iter()), 0.0);
        assert!((loudest([p(33)].iter()) + 60.0).abs() < 0.1);
    }

    /// Listens to this PC for a moment, so it only runs when asked.
    #[test]
    #[ignore]
    fn this_pc_is_heard() {
        super::super::com();
        println!("{:?}", speakers().map(|s| s.into_iter().filter_map(game::path).collect::<Vec<_>>()));
        let (start, mut all) = (std::time::Instant::now(), vec![]);
        meter(&Hear { sound: true, game_only: false, app: String::new(), mic: false, mic_device: String::new() }, &AtomicBool::new(false), |l| { all.push(l); all.len() < 30 });
        println!("{:.1} a second, {:?}", 30.0 / start.elapsed().as_secs_f64(), &all[..5]);
    }

    /// A tone as a device with a clock of its own would send it: packets come every `every` instead of 10 ms.
    fn tone(every: i64, packets: i64, mut at: impl FnMut(i64) -> i64) -> (Timeline, Vec<[i16; 2]>, i64) {
        let (mut line, mut out, mut worst) = (Timeline::new(SECOND), vec![], 0);
        for n in 0..packets {
            let data: Vec<u8> = (0..LONG).flat_map(|i| {
                let v = (((n * LONG + i) as f64 * std::f64::consts::TAU * 440.0 / RATE as f64).sin() * 12_000.0) as i16;
                [v.to_le_bytes(), v.to_le_bytes()].concat()
            }).collect();
            let t = SECOND + n * every + at(n);
            line.push(t, &data, &mut |p| out.extend(frames(&p.data)));
            worst = worst.max((line.next() - t - 10 * MS).abs());
        }
        (line, out, worst)
    }
    /// The largest step from one frame to the next. This tone alone has steps of up to 691.
    fn step(sound: &[[i16; 2]]) -> i32 { sound.windows(2).map(|w| (w[1][0] as i32 - w[0][0] as i32).abs()).max().unwrap() }

    #[test]
    fn a_clock_that_runs_differently_never_clicks() {
        // A thousandth fast or slow is far more than any microphone is off. This is two minutes of it.
        for every in [10 * MS - 10 * MS / 1000, 10 * MS + 10 * MS / 1000] {
            let (line, sound, worst) = tone(every, 12_000, |_| 0);
            assert!(worst <= SLIP + MS, "{} ms apart", worst / MS);
            assert!(step(&sound) < 760, "{}", step(&sound));
            assert_eq!(line.frames, sound.len() as i64);
        }
        // Packets that come a little early or late are left alone.
        assert_eq!(tone(10 * MS, 500, |n| n % 3 * 2 * MS).1, tone(10 * MS, 500, |_| 0).1);
    }
    #[test]
    fn a_gap_begins_and_ends_softly() {
        // 300 ms are missing, and later 100 ms come twice.
        let (_, sound, _) = tone(10 * MS, 300, |n| if n < 100 { 0 } else if n < 200 { 300 * MS } else { 200 * MS });
        // Whatever is left of it under 40 ms is taken out bit by bit.
        assert!((0..=DRIFT * RATE / SECOND).contains(&(sound.len() as i64 - 300 * LONG - RATE / 5)), "{}", sound.len());
        assert!(step(&sound) < 800, "{}", step(&sound));
        let quiet = &sound[(100 * LONG) as usize + FADE..(130 * LONG) as usize];
        assert!(quiet.iter().all(|f| *f == [0, 0]));
    }
    #[test]
    fn a_slip_is_one_frame() {
        let data: Vec<u8> = (0..480i16).flat_map(|i| [(i * 10).to_le_bytes(), (i * 10).to_le_bytes()].concat()).collect();
        for (longer, n) in [(true, 481), (false, 479)] {
            let made: Vec<_> = frames(&slip(&data, longer)).collect();
            assert_eq!((made.len(), made[n - 1]), (n, [4790; 2]));
            assert!(made.windows(2).all(|w| (9..=11).contains(&(w[1][0] - w[0][0]))), "{made:?}");
        }
        assert_eq!(slip(&data[..4], false), data[..4]);
        assert!(slip(&[], true).is_empty());
    }
}
