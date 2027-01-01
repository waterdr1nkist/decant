//! Recording the screen, and keeping the last moments ready so they can be saved after they happened.
//!
//! The parts that capture, encode and write come from Crust by kleo6647 (MIT). This file puts them to work in
//! Decant. Clips stay in memory or in temporary files Windows deletes by itself, until someone saves one.

mod audio;
pub mod badge;
mod buffer;
mod desk;
mod drive;
mod encoder;
mod feed;
pub mod game;
pub mod keys;
pub mod markers;
pub(crate) mod mp4;
pub mod preview;
mod toast;
mod video;

use crate::pdf::Area;
use crate::proc::Res;
use crate::words::say;
use buffer::{Buffer, Shared};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{mpsc, Arc, Mutex, OnceLock};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
pub use video::Source;
use windows::core::BOOL;
use windows::Win32::Foundation::{HWND, LPARAM, RECT};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
use windows::Win32::Graphics::Gdi::{EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO, MONITORINFOEXW};
use windows::Win32::Media::MediaFoundation::{MFShutdown, MFStartup, MFSTARTUP_FULL, MF_VERSION};
use windows::Win32::System::Com::{CoIncrementMTAUsage, CoInitializeEx, COINIT_MULTITHREADED};
use windows::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};
use windows::Win32::UI::WindowsAndMessaging::*;

/// Said by the capture when the window it was watching has been closed.
pub const GONE: &str = "gone";

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Options {
    pub source: Source,
    /// The part to record, as fractions of the source.
    pub area: Option<Area>,
    pub fps: u32,
    /// 0 keeps the source's own size.
    pub max_height: u32,
    /// 0 is small, 1 is good and 2 is best.
    pub quality: u8,
    pub hevc: bool,
    pub cursor: bool,
    /// What the PC plays.
    pub sound: bool,
    /// Leaves other programs out while a game is running.
    pub game_only: bool,
    pub mic: bool,
    pub mic_device: String,
    pub mic_volume: u32,
    /// Also keeps the PC and the microphone on audio tracks of their own.
    #[serde(default)]
    pub separate: bool,
    /// Records only what this program plays, by its file name.
    #[serde(default)]
    pub app: String,
    /// Marks moments that are suddenly much louder.
    #[serde(default)]
    pub auto_mark: bool,
}

/// Performance counter time in 100 ns.
fn now() -> i64 {
    static FREQUENCY: OnceLock<i64> = OnceLock::new();
    unsafe {
        let f = *FREQUENCY.get_or_init(|| { let mut f = 0; let _ = QueryPerformanceFrequency(&mut f); f.max(1) });
        let mut t = 0;
        let _ = QueryPerformanceCounter(&mut t);
        (t as i128 * buffer::SECOND as i128 / f as i128) as i64
    }
}
fn log(text: &str) { if cfg!(debug_assertions) { eprintln!("record: {text}"); } }

/// Media Foundation, for as long as a thread needs it.
struct Media;
impl Media {
    fn start() -> Self {
        com();
        unsafe { let _ = MFStartup(MF_VERSION, MFSTARTUP_FULL); }
        Media
    }
}
impl Drop for Media { fn drop(&mut self) { unsafe { let _ = MFShutdown(); } } }

// ---------------------------------------------------------------- what there is to record

#[derive(Serialize, Clone, Debug)]
pub struct Screen { pub id: String, pub name: String, pub w: i32, pub h: i32, pub main: bool, #[serde(skip)] monitor: isize }
impl Screen { fn handle(&self) -> HMONITOR { HMONITOR(self.monitor as _) } }
#[derive(Serialize, Clone, Debug)]
pub struct Window { pub id: isize, pub title: String, pub app: String, /** Minimised. */ away: bool, #[serde(skip)] process: u32 }
#[derive(Serialize)]
pub struct Sources { screens: Vec<Screen>, windows: Vec<Window>, mics: Vec<(String, String)>, /** Programs that may play something: their file name, and what they're called. */ apps: Vec<(String, String)>, /** Windows draws a border around a window that's recorded. */ border: bool }

pub fn screens() -> Vec<Screen> {
    unsafe extern "system" fn each(m: HMONITOR, _: HDC, _: *mut RECT, list: LPARAM) -> BOOL {
        let list = unsafe { &mut *(list.0 as *mut Vec<Screen>) };
        let mut i = MONITORINFOEXW::default();
        i.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
        if unsafe { GetMonitorInfoW(m, (&raw mut i).cast::<MONITORINFO>()) }.as_bool() {
            let r = i.monitorInfo.rcMonitor;
            let end = i.szDevice.iter().position(|c| *c == 0).unwrap_or(32);
            list.push(Screen { id: String::from_utf16_lossy(&i.szDevice[..end]), name: String::new(), w: r.right - r.left, h: r.bottom - r.top, main: i.monitorInfo.dwFlags & 1 == 1, monitor: m.0 as isize });
        }
        true.into()
    }
    let mut list: Vec<Screen> = vec![];
    unsafe { let _ = EnumDisplayMonitors(None, None, Some(each), LPARAM(&raw mut list as isize)); }
    list.sort_by_key(|s| !s.main);
    let n = list.len();
    for (i, s) in list.iter_mut().enumerate() { s.name = if n == 1 { "Entire screen".into() } else if s.main { "Main display".into() } else { format!("Display {}", i + 1) }; }
    list
}

fn windows() -> Vec<Window> {
    unsafe extern "system" fn each(w: HWND, list: LPARAM) -> BOOL {
        unsafe {
            let list = &mut *(list.0 as *mut Vec<Window>);
            let style = GetWindowLongW(w, GWL_EXSTYLE) as u32;
            let mut hidden = 0u32;
            let _ = DwmGetWindowAttribute(w, DWMWA_CLOAKED, (&raw mut hidden).cast(), 4);
            let mut process = 0;
            GetWindowThreadProcessId(w, Some(&mut process));
            if !IsWindowVisible(w).as_bool() || hidden != 0 || style & WS_EX_TOOLWINDOW.0 != 0 || process == std::process::id() { return true.into(); }
            let away = IsIconic(w).as_bool();
            let mut text = [0u16; 256];
            let n = GetWindowTextW(w, &mut text).max(0) as usize;
            let mut r = RECT::default();
            let _ = GetWindowRect(w, &mut r);
            let app = game::file_name(process).unwrap_or_default();
            // "Program Manager" is the desktop.
            if n == 0 || (!away && (r.right - r.left < 120 || r.bottom - r.top < 90)) || (app == "explorer" && String::from_utf16_lossy(&text[..n]) == "Program Manager") { return true.into(); }
            list.push(Window { id: w.0 as isize, title: String::from_utf16_lossy(&text[..n]), app, away, process });
        }
        true.into()
    }
    let mut list: Vec<Window> = vec![];
    unsafe { let _ = EnumWindows(Some(each), LPARAM(&raw mut list as isize)); }
    list
}

/// What's open or has used the speakers, without what belongs to Windows.
fn apps(windows: &[Window]) -> Vec<(String, String)> {
    const NOT: [&str; 7] = ["explorer", "applicationframehost", "svchost", "audiodg", "msedgewebview2", "textinputhost", "shellexperiencehost"];
    let own = std::process::id();
    let mut all: Vec<(String, String)> = vec![];
    for p in audio::speakers().unwrap_or_default().into_iter().chain(windows.iter().map(|w| w.process)).filter(|p| *p != own) {
        let Some(exe) = game::path(p) else { continue };
        let file = exe.file_stem().unwrap_or_default().to_string_lossy().to_string();
        let id = file.to_lowercase();
        if NOT.contains(&&*id) || all.iter().any(|a| a.0 == id) { continue }
        all.push((id, game::friendly(&exe).unwrap_or(file)));
    }
    all.sort_by_key(|a| a.1.to_lowercase());
    all
}

/// What the page shows while the replay is on.
#[derive(Serialize, Clone, Debug)]
pub struct Kept { seconds: f64, bytes: u64, disk: bool }
#[derive(Serialize, Clone, Debug)]
pub struct Status { game: Option<String>, /** Nothing while it waits for a game. */ kept: Option<Kept> }
pub fn status() -> Status {
    let game = game::around().map(|(name, exe)| { if let Some(exe) = exe { badge::remember(&name, &exe); } name });
    // While it's starting or ending there's nothing to say yet, and nobody should wait for it.
    let shared = lock(&CLIPS).as_ref().and_then(|c| c.engine.try_lock().ok()?.as_ref().map(|e| e.shared.clone()));
    let kept = shared.map(|s| { let (seconds, memory, drive) = lock(&s).held(); Kept { seconds, bytes: memory + drive, disk: drive > 0 } });
    Status { game, kept }
}

static METER: Mutex<Option<Arc<AtomicBool>>> = Mutex::new(None);
pub use audio::{Hear, Levels};
/// Says how loud it is until the next time this is called, or until `tell` has had enough.
pub fn watch_levels(want: Option<Hear>, tell: impl FnMut(Levels) -> bool + Send + 'static) {
    let mut now = lock(&METER);
    if let Some(old) = now.take() { old.store(true, Ordering::Relaxed); }
    let Some(want) = want else { return };
    let stop = Arc::new(AtomicBool::new(false));
    *now = Some(stop.clone());
    std::thread::spawn(move || { com(); audio::meter(&want, &stop, tell); });
}

pub fn sources() -> Sources {
    com();
    let windows = windows();
    Sources { screens: screens(), apps: apps(&windows), windows, mics: audio::microphones().unwrap_or_default(), border: feed::has_border() }
}

// ---------------------------------------------------------------- the two machines

/// Capture and sound, running into a shared buffer until it's stopped.
struct Engine { shared: Shared, stop: Arc<AtomicBool>, threads: Vec<JoinHandle<()>> }

impl Engine {
    fn start(shared: Shared, o: Options, drive: Option<PathBuf>, report: impl Fn(&str, &str) + Send + Sync + Clone + 'static) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let o = Arc::new(o);
        let mut threads = vec![];
        let mut spawn = |name: &'static str, work: fn(&Shared, &Options, &AtomicBool, &dyn Fn(&str))| {
            let (shared, o, stop, report) = (shared.clone(), o.clone(), stop.clone(), report.clone());
            threads.push(std::thread::spawn(move || { let _media = Media::start(); work(&shared, &o, &stop, &|e| report(name, e)); }));
        };
        spawn("picture", |a, b, c, d| video::run(a, b, c, d));
        spawn("microphone", |a, b, c, d| audio::run(a, b, c, d));
        if let Some(dir) = drive {
            let (shared, stop, report) = (shared.clone(), stop.clone(), report);
            threads.push(std::thread::spawn(move || drive::run(&shared, &dir, &stop, |e| report("disk", e))));
        }
        Engine { shared, stop, threads }
    }
    fn end(mut self) {
        self.stop.store(true, Ordering::Relaxed);
        for t in self.threads.drain(..) { let _ = t.join(); }
        // Whoever is writing a file learns from this that nothing more is coming.
        self.shared.lock().unwrap().stop_recording();
    }
}

struct Tape { engine: Engine, writer: JoinHandle<Vec<PathBuf>>, since: Instant, paused: Arc<AtomicBool>, rest: Duration, resting: Option<Instant> }
impl Tape {
    /// How much has been recorded, without the time it was paused.
    fn long(&self) -> Duration { self.resting.unwrap_or_else(Instant::now).duration_since(self.since).saturating_sub(self.rest) }
}
static TAPE: Mutex<Option<Tape>> = Mutex::new(None);
/// The engine is missing while it waits for a game.
struct Clips { engine: Arc<Mutex<Option<Engine>>>, stop: Arc<AtomicBool>, folder: PathBuf, seconds: u32 }
static CLIPS: Mutex<Option<Clips>> = Mutex::new(None);
/// Of the drop in messages on the screen.
static COLOUR: AtomicU32 = AtomicU32::new(0xF0A81E);
pub fn set_colour(c: u32) { COLOUR.store(c & 0xFF_FFFF, Ordering::Relaxed); }

/// Every thread that captures or records starts with this. Windows unloads the parts behind it when the last such thread ends, even while
/// something still points into them, and the next use crashes. So they stay until Decant closes.
pub fn com() {
    static KEPT: std::sync::Once = std::sync::Once::new();
    KEPT.call_once(|| unsafe { let _ = CoIncrementMTAUsage(); });
    unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); }
}
fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> { m.lock().unwrap_or_else(|p| p.into_inner()) }

pub use drive::set_home;
pub use toast::Kind;
/// Shows a card on the screen, over any program. Never part of a recording.
pub fn tell(kind: Kind, title: &str, detail: &str, click: Option<PathBuf>) { toast::show(kind, title.to_string(), detail.to_string(), COLOUR.load(Ordering::Relaxed), click); }

pub fn recording() -> Option<f64> { lock(&TAPE).as_ref().map(|t| t.long().as_secs_f64()) }
pub fn paused() -> bool { lock(&TAPE).as_ref().is_some_and(|t| t.resting.is_some()) }
pub fn pause(on: bool) {
    let mut tape = lock(&TAPE);
    let Some(t) = tape.as_mut() else { return };
    t.paused.store(on, Ordering::Relaxed);
    match (on, t.resting) { (true, None) => t.resting = Some(Instant::now()), (false, Some(r)) => { t.rest += r.elapsed(); t.resting = None } _ => {} }
}
/// Recordings that were cut off last time.
pub fn rescue(folder: &Path) -> Vec<PathBuf> { let tape = lock(&TAPE); if tape.is_some() { vec![] } else { mp4::rescue(folder) } }

pub fn start(o: Options, folder: &Path, report: impl Fn(&str, &str) + Send + Sync + Clone + 'static) -> Res {
    let mut tape = lock(&TAPE);
    if tape.is_some() { return Err("A recording is already running.".into()); }
    if !o.source.is_there() { return Err("That window has been closed. Choose another one.".into()); }
    if o.source.is_away() { return Err("The window is minimised. Restore it, then start recording.".into()); }
    std::fs::create_dir_all(folder).map_err(|e| format!("Can't save to {}: {e}", folder.display()))?;
    if clips_on().is_none() { markers::forget(); }
    // Recording goes straight to the file. Only a moment is held in memory.
    let mut buffer = Buffer::new(1, o.mic && o.separate);
    let (send, events) = mpsc::channel();
    buffer.start_recording(send);
    let folder = folder.to_path_buf();
    let tell = report.clone();
    let paused = Arc::new(AtomicBool::new(false));
    let rest = paused.clone();
    // The Clips page sorts by game, and a recording can be told from a clip by this.
    let playing = game::playing();
    let name = playing.as_ref().map_or("Recording".into(), |(g, _)| format!("{g} recording"));
    let writer = std::thread::spawn(move || {
        let _media = Media::start();
        let (made, trouble) = mp4::record(&folder, &name, events, &rest);
        if let Some(e) = trouble { tell(if e == mp4::FULL { "full" } else { "file" }, &e); }
        if let Some((game, Some(exe))) = playing { badge::remember(&game, &exe); }
        made
    });
    let engine = Engine::start(Arc::new(Mutex::new(buffer)), o, None, report);
    *tape = Some(Tape { engine, writer, since: Instant::now(), paused, rest: Duration::ZERO, resting: None });
    Ok(())
}

/// Finishes the file, or files if the screen changed size on the way.
pub fn stop() -> Res<Vec<PathBuf>> {
    let Some(t) = lock(&TAPE).take() else { return Ok(vec![]) };
    t.engine.end();
    let files = t.writer.join().map_err(|_| "Couldn't finish saving the recording.")?;
    if files.is_empty() { return Err("Nothing was recorded. Windows didn't provide any video.".into()); }
    Ok(files)
}

pub fn clips_on() -> Option<u32> { lock(&CLIPS).as_ref().map(|c| c.seconds) }

pub fn start_clips(o: Options, seconds: u32, folder: PathBuf, on_disk: bool, games_only: bool, report: impl Fn(&str, &str) + Send + Sync + Clone + 'static) -> Res {
    stop_clips();
    if recording().is_none() { markers::forget(); }
    std::fs::create_dir_all(&folder).map_err(|e| format!("Can't save to {}: {e}", folder.display()))?;
    let seconds = seconds.clamp(5, 1200);
    // Decant 0.8.0 and older kept the replay here, and a power cut could leave some of it behind.
    drive::sweep(&folder);
    let drive = on_disk.then(drive::home);
    let begin = move || Engine::start(Arc::new(Mutex::new(Buffer::new(seconds, o.mic && o.separate))), o.clone(), drive.clone(), report.clone());
    let (engine, stop) = (Arc::new(Mutex::new((!games_only).then(&begin))), Arc::new(AtomicBool::new(false)));
    if games_only {
        // Nothing is captured, and no graphics card is kept busy, until there's a game to capture.
        let (engine, stop) = (engine.clone(), stop.clone());
        std::thread::spawn(move || {
            let mut playing: Option<game::Game> = None;
            while !stop.load(Ordering::Relaxed) {
                playing = playing.filter(|g| g.is_running()).or_else(game::current);
                let mut e = lock(&engine);
                if stop.load(Ordering::Relaxed) { break }
                if playing.is_some() != e.is_some() {
                    if let Some(old) = e.take() { old.end(); } else { *e = Some(begin()); }
                }
                drop(e);
                for _ in 0..20 { if !stop.load(Ordering::Relaxed) { std::thread::sleep(std::time::Duration::from_millis(100)); } }
            }
        });
    }
    *lock(&CLIPS) = Some(Clips { engine, stop, folder, seconds });
    Ok(())
}
pub fn stop_clips() {
    let old = lock(&CLIPS).take();
    let Some(c) = old else { return };
    c.stop.store(true, Ordering::Relaxed);
    let engine = lock(&c.engine).take();
    if let Some(e) = engine { e.end(); }
}

/// Marks this moment in whatever is being recorded, and says so on the screen. What's saved later has it in the right place.
pub fn mark() -> Res {
    let replay = lock(&CLIPS).as_ref().is_some_and(|c| lock(&c.engine).is_some());
    let taping = recording().is_some();
    if !replay && !taping { return Err("Nothing is being recorded, so there's nothing to mark.".into()) }
    if !replay && paused() { return Err("The recording is paused, so there's nothing to mark.".into()) }
    if markers::add(now(), false) {
        // How far in it is says more than what time it is, if there's only the one recording.
        let at = recording().map(|s| format!("{}:{:02}", s as u64 / 60, s as u64 % 60)).unwrap_or_default();
        tell(Kind::Done, &say("Moment marked"), &at, None);
    }
    Ok(())
}

/// Saves what just happened, and says so on the screen.
pub fn save_clip() -> Res<PathBuf> {
    let (shot, folder) = {
        let clips = lock(&CLIPS);
        let c = clips.as_ref().ok_or("Instant replay is off.")?;
        let engine = lock(&c.engine);
        let shot = engine.as_ref().ok_or("No game is running, so there's no replay to save.")?.shared.lock().unwrap().snapshot();
        (shot.ok_or("Nothing to save yet. Try again in a few seconds."), c.folder.clone())
    };
    let (name, exe) = game::playing().unwrap_or_else(|| ("Clip".into(), None));
    let made = shot.map_err(String::from).and_then(|s| {
        let long = s.video.last().map_or(0, |l| (l.pts - s.video[0].pts) / buffer::SECOND);
        let _media = Media::start();
        mp4::save_replay(&folder, &name, s).map(|p| (p, long))
    });
    match made {
        Ok((path, _)) => { tell(Kind::Done, &say("Clip saved"), &path.file_stem().unwrap_or_default().to_string_lossy(), Some(path.clone())); if let Some(exe) = exe { badge::remember(&name, &exe); } Ok(path) }
        Err(e) => { tell(Kind::Bad, &say("Clip not saved"), &say(&e), None); Err(e) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn options(source: Source) -> Options {
        Options { source, area: None, fps: 30, max_height: 0, quality: 1, hevc: false, cursor: true, sound: true, game_only: false, separate: false, mic: false, mic_device: String::new(), mic_volume: 100, app: String::new(), auto_mark: false }
    }

    #[test]
    fn the_video_fits_what_encoders_take() {
        let mut o = options(Source::Screen(String::new()));
        let size = |o: &Options, w, h| { let (r, a, b) = video::plan(o, w, h); (r.left, r.top, r.right - r.left, r.bottom - r.top, a, b) };
        assert_eq!(size(&o, 1920, 1080), (0, 0, 1920, 1080, 1920, 1080));
        assert_eq!(size(&o, 5120, 1440), (0, 0, 5120, 1440, 4096, 1152));
        o.max_height = 720;
        assert_eq!(size(&o, 2560, 1440), (0, 0, 2560, 1440, 1280, 720));
        o.max_height = 0;
        o.area = Some(Area { x: 0.5, y: 0.5, w: 0.2503, h: 0.25 });
        assert_eq!(size(&o, 1920, 1080), (960, 540, 481, 270, 480, 270));
        o.area = Some(Area { x: 0.99, y: 0.99, w: 0.001, h: 0.001 });
        assert_eq!(size(&o, 1920, 1080), (1760, 960, 160, 120, 160, 128));
    }

    /// Settings saved before there was a choice of program.
    #[test]
    fn older_options_still_open() {
        let o: Options = serde_json::from_str(r#"{"source":{"kind":"screen","id":""},"area":null,"fps":60,"maxHeight":0,"quality":1,"hevc":false,"cursor":true,"sound":true,"gameOnly":false,"mic":false,"micDevice":"","micVolume":100}"#).unwrap();
        assert!(o.app.is_empty() && !o.separate && !o.auto_mark);
    }

    /// Records this PC's own screen for a few seconds, so it only runs when asked. Nothing is kept.
    #[test]
    #[ignore]
    fn the_screen_is_recorded_and_clipped() {
        let d = tempfile::tempdir().unwrap();
        let report = |a: &str, b: &str| panic!("{a}: {b}");
        println!("{:?}\n{:?}", screens(), windows());
        for on_disk in [false, true] {
            start_clips(options(Source::Screen(String::new())), 5, d.path().join("clips"), on_disk, false, report).unwrap();
            // Both at once: clips keep going while something is recorded.
            let mut o = options(Source::Screen(String::new()));
            o.area = Some(Area { x: 0.25, y: 0.25, w: 0.5, h: 0.5 });
            o.max_height = 480;
            start(o, d.path(), report).unwrap();
            assert!(recording().is_some());
            std::thread::sleep(std::time::Duration::from_secs(8));
            let clip = save_clip().unwrap();
            let files = stop().unwrap();
            stop_clips();
            let (c, r) = (crate::media::probe(&clip).unwrap(), crate::media::probe(&files[0]).unwrap());
            println!("clip {c:?}\nrecording {r:?} {files:?}");
            assert!((4.5..7.0).contains(&c.duration), "about the last five seconds: {}", c.duration);
            assert!((6.5..8.6).contains(&r.duration) && r.height == 480 && !r.audio.is_empty());
        }
        assert_eq!(std::fs::read_dir(d.path().join("clips")).unwrap().count(), 2, "only the clips are left");
        std::thread::sleep(std::time::Duration::from_secs(6)); // the message on the screen goes away
    }
}
