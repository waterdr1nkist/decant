// From Crust, https://github.com/kleo6647/Crust, changed to fit Decant.
// MIT License, Copyright (c) 2026 kleo6647. The full licence is in THIRD_PARTY.md.

use super::buffer::{Packet, SECOND, Shared};
use super::Options;
use super::game::{self, Game};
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
}

const DRIFT: i64 = SECOND / 25;

/// Some sound devices stamp packets up to 200 ms in the future, which would put sound behind the
/// picture. A packet cannot end after it was read, so any excess is the device's offset.
#[derive(Default)]
struct Offset(i64);

impl Offset {
    fn fix(&mut self, t: i64, frames: i64, now: i64) -> i64 {
        self.0 = self.0.max(t + frames * SECOND / RATE - now);
        t - self.0
    }
}

impl Timeline {
    fn next(&self) -> i64 {
        self.start + self.frames * SECOND / RATE
    }

    fn emit(&mut self, data: &[u8], out: &mut impl FnMut(Packet)) {
        if !data.is_empty() {
            out(Packet { pts: self.next(), key: false, data: data.into() });
            self.frames += data.len() as i64 / BLOCK;
        }
    }

    fn silence_until(&mut self, t: i64, out: &mut impl FnMut(Packet)) {
        let gap = t - self.next();
        if gap > 5 * SECOND {
            // The PC was asleep. Start over instead of inventing hours of silence.
            *self = Timeline { start: t, frames: 0 };
        } else if gap > 0 {
            self.emit(&vec![0; (gap * RATE / SECOND * BLOCK) as usize], out);
        }
    }

    fn push(&mut self, t: i64, data: &[u8], out: &mut impl FnMut(Packet)) {
        let gap = t - self.next();
        if gap > DRIFT {
            self.silence_until(t, out);
        }
        let overlap = if gap < -DRIFT { (-gap * RATE / SECOND * BLOCK) as usize } else { 0 };
        self.emit(&data[overlap.min(data.len())..], out);
    }

    /// Real sound arrives within about 20 ms, so 200 ms without any means silence.
    fn idle(&mut self, now: i64, out: &mut impl FnMut(Packet)) {
        if now - self.next() > SECOND / 5 {
            self.silence_until(now - SECOND / 10, out);
        }
    }
}

/// Collects what the PC plays and the microphone, mixed or apart.
pub fn run(shared: &Shared, config: &Options, stop: &AtomicBool, report: impl Fn(&str)) {
    let mut game = Track::new(eRender, String::new());
    game.game_only = config.game_only;
    let mut voice = config.mic.then(|| Track::new(eCapture, config.mic_device.clone()));
    if config.game_only {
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
            game: None,
            timeline: Timeline { start: now(), frames: 0 },
            packets: VecDeque::new(),
            devices: None,
            device: None,
            polls: 0,
            last_error: String::new(),
        }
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
            if self.game_only {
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
            if self.game_only {
                // Nobody's playing, and whatever is heard now isn't a game's.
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
                    self.offset.fix(time as i64, frames as i64, now())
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
