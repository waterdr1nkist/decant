//! What the window, the tray icon and the shortcuts can do with the recorder.

use crate::proc::Res;
use crate::words::{say, with};
use crate::record::{self, keys, Options};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager};

const SAVE: i32 = 1;
const RECORD: i32 = 2;
const MARK: i32 = 3;
const TRAY: &str = "decant";

/// The shortcuts as last chosen, and whether the window went out of the way for a recording.
#[derive(Default, Clone)]
struct Choice { save: String, record: String, /** Empty until somebody wants it. */ mark: String, hid: bool }
#[derive(Default)]
pub struct Chosen(Mutex<Choice>);
impl Chosen {
    fn read(&self) -> Choice { self.0.lock().unwrap().clone() }
}

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Plan { options: Options, seconds: u32, on_disk: bool, games_only: bool }

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Now { recording: Option<f64>, paused: bool, clips: Option<u32> }

fn now() -> Now { Now { recording: record::recording(), paused: record::paused(), clips: record::clips_on() } }

/// Where recordings go unless another folder was chosen.
fn folder(app: &AppHandle, dir: Option<PathBuf>) -> Res<PathBuf> {
    dir.or_else(|| app.path().video_dir().ok().map(|v| v.join("Decant"))).ok_or_else(|| "Choose a folder to save in.".into())
}

pub fn open(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") { crate::frame::show(&w); }
}

/// After anything starts or stops: the shortcuts, the tray icon and the window all follow.
fn changed(app: &AppHandle) {
    let (n, keys) = (now(), app.state::<Chosen>().read());
    let on = n.recording.is_some() || n.clips.is_some();
    for (id, key) in [(RECORD, &keys.record), (MARK, &keys.mark)] { if let Err(e) = keys::set(id, if on { key } else { "" }) { trouble(app, &e); } }
    let _ = app.emit("recorder", &n);
    let a = app.clone();
    let _ = app.run_on_main_thread(move || { let _ = tray(&a, &n); });
}
fn trouble(app: &AppHandle, text: &str) { let _ = app.emit("recorder-problem", text); }

/// Problems found while it's running. A window that was closed simply ends its recording.
fn reporter(app: &AppHandle, taping: bool) -> impl Fn(&str, &str) + Send + Sync + Clone + 'static {
    let app = app.clone();
    move |part, text| {
        let ends = taping && (text == record::GONE || part == "file" || part == "full");
        if text != record::GONE {
            trouble(&app, &match part {
                "picture" => format!("Screen capture isn't working. {text}"),
                "microphone" => format!("The microphone isn't working. {text}"),
                "file" => format!("The recording stopped because it couldn't be saved. {text}"),
                _ => text.to_string(),
            });
        }
        if ends { let app = app.clone(); std::thread::spawn(move || finish(&app)); }
    }
}

fn finish(app: &AppHandle) {
    if record::recording().is_none() { return }
    let made = record::stop();
    let hid = std::mem::take(&mut app.state::<Chosen>().0.lock().unwrap().hid);
    if hid { open(app); }
    changed(app);
    match made {
        Ok(files) if files.is_empty() => {}
        Ok(files) => {
            if !hid { record::tell(record::Kind::Done, &say("Recording saved"), &files[0].file_stem().unwrap_or_default().to_string_lossy(), Some(files[0].clone())); }
            let _ = app.emit("recorded", files);
        }
        Err(e) => trouble(app, &e),
    }
}
fn save(app: &AppHandle) {
    match record::save_clip() {
        Ok(p) => { let _ = app.emit("clipped", p); }
        Err(e) => trouble(app, &e),
    }
}

/// 0:30 reads the same in every language.
fn clock(s: u32) -> String { format!("{}:{:02}", s / 60, s % 60) }
/// Says it all again, in another language.
pub fn retell(app: &AppHandle) { let (a, n) = (app.clone(), now()); let _ = app.run_on_main_thread(move || { let _ = tray(&a, &n); }); }

fn tray(app: &AppHandle, n: &Now) -> tauri::Result<()> {
    if n.recording.is_none() && n.clips.is_none() {
        app.remove_tray_by_id(TRAY);
        // Never leave it running with nothing to show for it.
        if app.get_webview_window("main").is_some_and(|w| !w.is_visible().unwrap_or(true)) { open(app); }
        return Ok(());
    }
    let Choice { save, record, mark, .. } = app.state::<Chosen>().read();
    let menu = Menu::new(app)?;
    let item = |id: &str, text: String| MenuItem::with_id(app, id, text, true, None::<&str>);
    menu.append(&item("open", say("Open Decant"))?)?;
    menu.append(&PredefinedMenuItem::separator(app)?)?;
    if let Some(s) = n.clips { menu.append(&item("save", format!("{}\t{save}", with("Save clip (last {})", &clock(s))))?)?; }
    menu.append(&item("record", format!("{}\t{record}", say(if n.recording.is_some() { "Stop recording" } else { "Start recording" })))?)?;
    if !n.paused || n.clips.is_some() { menu.append(&item("mark", if mark.is_empty() { say("Mark moment") } else { format!("{}\t{mark}", say("Mark moment")) })?)?; }
    if n.recording.is_some() { menu.append(&item("pause", say(if n.paused { "Resume recording" } else { "Pause recording" }))?)?; }
    if n.clips.is_some() { menu.append(&item("off", say("Turn off instant replay"))?)?; }
    menu.append(&PredefinedMenuItem::separator(app)?)?;
    menu.append(&item("quit", say("Quit Decant"))?)?;
    let Some(icon) = clock_icon(n.recording.is_some()).or_else(|| app.default_window_icon().cloned().map(Image::to_owned)) else { return Ok(()) };
    let tip = say(if n.paused { "Recording paused" } else if n.recording.is_some() { "Decant is recording" } else { "Decant: instant replay is on" });
    if let Some(t) = app.tray_by_id(TRAY) {
        t.set_menu(Some(menu))?;
        t.set_icon(Some(icon))?;
        return t.set_tooltip(Some(tip));
    }
    TrayIconBuilder::with_id(TRAY).icon(icon).tooltip(tip).menu(&menu).show_menu_on_left_click(false)
        .on_tray_icon_event(|t, e| if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e { open(t.app_handle()) })
        .on_menu_event(|app, e| {
            let (app, id) = (app.clone(), e.id().0.clone());
            // Saving takes a moment, and this is the thread that draws.
            std::thread::spawn(move || match id.as_str() {
                "open" => open(&app),
                "save" => self::save(&app),
                "record" => pressed(&app, RECORD),
                "mark" => pressed(&app, MARK),
                "pause" => pause_recording(app.clone(), !record::paused()),
                "off" => { let _ = app.emit("clips-off", ()); }
                "quit" => { let _ = app.emit("quit", ()); }
                _ => {}
            });
        })
        .build(app)?;
    Ok(())
}

/// How large an icon by the clock is, on the display with the clock.
fn clock_size() -> u32 {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::Graphics::Gdi::{MonitorFromPoint, MONITOR_DEFAULTTOPRIMARY};
    use windows::Win32::UI::HiDpi::{GetDpiForMonitor, GetSystemMetricsForDpi, MDT_EFFECTIVE_DPI};
    let (mut x, mut y) = (0, 0);
    let size = unsafe {
        match GetDpiForMonitor(MonitorFromPoint(POINT::default(), MONITOR_DEFAULTTOPRIMARY), MDT_EFFECTIVE_DPI, &mut x, &mut y) { Ok(()) => GetSystemMetricsForDpi(windows::Win32::UI::WindowsAndMessaging::SM_CXSMICON, x), Err(_) => 0 }
    };
    if size > 0 { crate::icon::at_least(size) } else { 32 }
}
/// Decant's own icon, the one on the taskbar. While it records, there's a red light in the corner.
fn clock_icon(recording: bool) -> Option<Image<'static>> {
    let n = clock_size();
    let mut px = crate::icon::pixels(n)?;
    if recording { light(&mut px, n); }
    Some(Image::new_owned(px, n, n))
}
fn light(px: &mut [u8], n: u32) {
    // Drawn for 32 pixels.
    let k = n as f32 / 32.0;
    for (i, p) in px.chunks_exact_mut(4).enumerate() {
        let (x, y) = ((i as u32 % n) as f32 + 0.5, (i as u32 / n) as f32 + 0.5);
        let far = (x - 23.5 * k).hypot(y - 23.5 * k);
        let (ring, light) = ((9.0 * k - far).clamp(0.0, 1.0), (7.0 * k - far).clamp(0.0, 1.0));
        // A gap around the light keeps it apart from the icon, whatever colour that is.
        let keep = 1.0 - ring;
        let was = p[3] as f32 / 255.0 * keep;
        let all = was + light * (1.0 - was);
        for (c, red) in p[..3].iter_mut().zip([0xFF, 0x3B, 0x30]) { *c = if all > 0.0 { ((*c as f32 * was + red as f32 * light * (1.0 - was)) / all) as u8 } else { 0 }; }
        p[3] = (all * 255.0) as u8;
    }
}

fn pressed(app: &AppHandle, key: i32) {
    if key == SAVE { save(app) }
    else if key == MARK { if let Err(e) = record::mark() { trouble(app, &e); } }
    else if record::recording().is_some() { finish(app) }
    else { let _ = app.emit("record-key", ()); }
}
/// Something chosen from the list on the taskbar that needs no window. False if it does.
pub fn from_taskbar(app: &AppHandle, what: Option<&str>) -> bool {
    let app = app.clone();
    match what {
        Some("saveClip") if record::clips_on().is_some() => { std::thread::spawn(move || save(&app)); true }
        Some("record") if record::recording().is_none() => { let _ = app.emit("record-key", ()); true }
        _ => false,
    }
}
pub fn listen(app: &AppHandle) {
    let app = app.clone();
    keys::listen(move |key| { let app = app.clone(); std::thread::spawn(move || pressed(&app, key)); });
}
/// Finishes the file when Decant closes for whatever reason.
pub fn leave() { let _ = record::stop(); record::stop_clips(); }

#[tauri::command(async)]
pub fn record_sources() -> record::Sources { record::sources() }
#[tauri::command(async)]
pub fn record_preview(want: record::preview::Want) -> Res<tauri::ipc::Response> { record::preview::next(want).map(tauri::ipc::Response::new) }
/// How loud it is, for as long as somebody is looking. It ends by itself once the window is out of sight.
#[tauri::command(async)]
pub fn watch_levels(app: AppHandle, want: Option<record::Hear>) {
    record::watch_levels(want, move |l| {
        let seen = app.get_webview_window("main").is_some_and(|w| w.is_visible().unwrap_or(false) && !w.is_minimized().unwrap_or(true));
        seen && app.emit("levels", l).is_ok()
    });
}
#[tauri::command(async)]
pub fn recorder_status() -> record::Status { record::status() }
/// Programs that count as games, and ones that never do.
#[tauri::command(async)]
pub fn game_rules(allow: Vec<String>, ignore: Vec<String>) { record::game::set_rules(&allow, &ignore) }
/// Said before a recording that starts in a moment. It's gone by then.
#[tauri::command(async)]
pub fn recording_soon(app: AppHandle) { record::tell(record::Kind::Live, &say("Recording in 3 seconds"), &with("Press {} to stop", &app.state::<Chosen>().read().record), None); }
#[tauri::command(async)]
pub fn stop_preview(run: u32) { record::preview::stop(run) }
#[tauri::command(async)]
pub fn hold_keys(on: bool) { keys::hold(on) }
#[tauri::command(async)]
pub fn recorder_now() -> Now { now() }
/// The shortcuts and the colour of messages on the screen.
#[tauri::command(async)]
pub fn recorder_look(app: AppHandle, save: String, record: String, mark: String, colour: u32) -> Res {
    record::set_colour(colour);
    let old = {
        let state = app.state::<Chosen>();
        let mut c = state.0.lock().unwrap();
        let hid = c.hid;
        std::mem::replace(&mut *c, Choice { save: save.clone(), record: record.clone(), mark: mark.clone(), hid })
    };
    let n = now();
    // Nothing listens for a shortcut that isn't needed yet. But someone who has just chosen one should hear now if it's taken.
    let check = |on: bool, id, old: &str, new: &str| if old == new { Ok(()) } else if on { keys::set(id, new) } else if old.is_empty() || new.is_empty() { Ok(()) } else { keys::free(new) };
    let (taping, clips) = (n.recording.is_some(), n.clips.is_some());
    check(clips, SAVE, &old.save, &save)?;
    check(taping || clips, RECORD, &old.record, &record)?;
    check(taping || clips, MARK, &old.mark, &mark)?;
    if !taping && !clips { return Ok(()) }
    let a = app.clone();
    let _ = app.run_on_main_thread(move || { let _ = tray(&a, &n); });
    Ok(())
}
#[tauri::command(async)]
pub fn start_recording(app: AppHandle, options: Options, dir: Option<PathBuf>, hide: bool) -> Res {
    let to: PathBuf = folder(&app, dir)?;
    record::preview::stop(0);
    // Out of the way first, so it isn't the first thing you see.
    let w = app.get_webview_window("main").filter(|w| hide && w.is_visible().unwrap_or(false) && !w.is_minimized().unwrap_or(true));
    if let Some(w) = &w { let _ = w.minimize(); std::thread::sleep(std::time::Duration::from_millis(260)); }
    if let Err(e) = record::start(options, &to, reporter(&app, true)) {
        if w.is_some() { open(&app); }
        return Err(e);
    }
    let state = app.state::<Chosen>();
    state.0.lock().unwrap().hid = w.is_some();
    changed(&app);
    let key = state.read().record;
    record::tell(record::Kind::Live, &say("Recording"), &with("Press {} to stop", &key), None);
    Ok(())
}
#[tauri::command(async)]
pub fn stop_recording(app: AppHandle) { finish(&app) }
#[tauri::command(async)]
pub fn pause_recording(app: AppHandle, on: bool) { record::pause(on); changed(&app); }
/// Finishes recordings that were cut off by a crash or a power cut, and says which.
#[tauri::command(async)]
pub fn rescue_recordings(app: AppHandle, dir: Option<PathBuf>) -> Vec<PathBuf> {
    let Ok(to) = folder(&app, dir) else { return vec![] };
    record::rescue(&to)
}
/// None switches clips off.
#[tauri::command(async)]
pub fn set_clips(app: AppHandle, plan: Option<Plan>, dir: Option<PathBuf>) -> Res {
    let was = record::clips_on().is_some();
    let Some(p) = plan else {
        record::stop_clips();
        let _ = keys::set(SAVE, "");
        if was { changed(&app); }
        return Ok(());
    };
    // A clip nobody can save is no use, so the shortcut comes first.
    if let Err(e) = keys::set(SAVE, &app.state::<Chosen>().read().save) { record::stop_clips(); changed(&app); return Err(e); }
    let made = folder(&app, dir).and_then(|to| record::start_clips(p.options, p.seconds, to, p.on_disk, p.games_only, reporter(&app, false)));
    changed(&app);
    made
}
#[tauri::command(async)]
pub fn save_clip(app: AppHandle) { save(&app) }
#[tauri::command(async)]
pub fn mark_moment() -> Res { record::mark() }
#[tauri::command(async)]
pub fn recordings_folder(app: AppHandle, dir: Option<PathBuf>) -> Res<PathBuf> {
    let to = folder(&app, dir)?;
    std::fs::create_dir_all(&to).map_err(|e| e.to_string())?;
    Ok(to)
}
#[tauri::command(async)]
pub fn open_folder(app: AppHandle, dir: PathBuf) -> Res {
    use tauri_plugin_opener::OpenerExt;
    let dir: &Path = &dir;
    if !dir.is_dir() { return Err("This folder was moved or deleted.".into()); }
    app.opener().open_path(dir.to_string_lossy(), None::<&str>).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_red_light_fits_every_size() {
        for n in [16, 20, 24, 32, 40, 48, 64] {
            let mut px = [0, 0, 255, 255].repeat((n * n) as usize);
            light(&mut px, n);
            let at = |x: u32, y: u32| { let i = ((y * n + x) * 4) as usize; [px[i], px[i + 1], px[i + 2], px[i + 3]] };
            let c = (23.5 * n as f32 / 32.0) as u32;
            assert_eq!(at(c, c), [0xFF, 0x3B, 0x30, 255], "{n}");
            assert_eq!(at(1, 1), [0, 0, 255, 255], "{n}");
            assert!((0..n).any(|x| at(x, c)[3] < 128), "a gap around it at {n}");
        }
        assert!((16..=256).contains(&clock_size()));
    }
}
