//! The window itself: opening it, remembering it, and the native half of the page's own maximise button.

use crate::proc::Res;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};
use tauri::window::Color;
use tauri::{App, AppHandle, Emitter, Manager, WebviewWindow, WebviewWindowBuilder, WindowEvent};
use webview2_com::Microsoft::Web::WebView2::Win32::{ICoreWebView2_19, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL};
use windows::core::Interface;
use windows::core::w;
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{EnumDisplayMonitors, GetMonitorInfoW, MonitorFromWindow, HDC, HMONITOR, MONITORINFO, MONITOR_DEFAULTTONEAREST};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_COLOR_DEFAULT, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{TrackMouseEvent, TME_LEAVE, TME_NONCLIENT, TRACKMOUSEEVENT};
use windows::Win32::UI::WindowsAndMessaging::*;

// ---------------------------------------------------------------- opening it

type Rgb = [u8; 3];

/// What's needed before the page exists: where the window was, and how the page looks from a distance.
/// With these it can open at once, in place and in the right colours, while Edge's engine takes half a second to start.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
struct Kept { place: Option<Place>, /** The same to the pixel. Decant 0.8.0 and older leave it out. */ spot: Option<Spot>, big: bool, light: Option<Face>, dark: Option<Face>, /** Stays where it is, even over a game. */ stay: bool }

/// The colour behind the page, and the panel its tools sit on.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Face { back: Rgb, panel: Option<Panel> }
/// As the page measures it. It ends `gap` above the bottom of the window.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Panel { x: f32, y: f32, w: f32, gap: f32, round: f32, colour: Rgb }

/// In pixels as Windows' scaling counts them, so it's the same size on a screen with a different scale.
/// While it's maximised, this is still where it goes back to.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
struct Place { x: f64, y: f64, w: f64, h: f64 }

/// Real pixels, and the whole display they're on. Where displays have different scales, a `Place` can mean a spot on either of them.
/// It only counts while there's a display just like that one in the same place.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
struct Spot { x: i32, y: i32, w: i32, h: i32, screen: [i32; 4], dpi: u32 }
impl Spot {
    fn new(r: RECT, on: &Display) -> Self { Spot { x: r.left, y: r.top, w: r.right - r.left, h: r.bottom - r.top, screen: on.whole(), dpi: on.dpi } }
    /// Where the window goes, if its display is there.
    fn find(&self, all: &[Display]) -> Option<RECT> {
        all.iter().find(|d| d.whole() == self.screen && d.dpi == self.dpi && self.w > 0 && self.h > 0)?;
        Some(RECT { left: self.x, top: self.y, right: self.x.checked_add(self.w)?, bottom: self.y.checked_add(self.h)? })
    }
}

/// The default look, for the first time it's opened. Afterwards the page says how it looks.
const LIGHT: Face = Face { back: [31, 52, 99], panel: None };
const DARK: Face = Face { back: [20, 36, 72], panel: None };

static KEPT: Mutex<(Option<Kept>, Option<PathBuf>)> = Mutex::new((None, None));

fn change(f: impl FnOnce(&mut Kept)) { f(KEPT.lock().unwrap().0.get_or_insert_default()) }
fn write() {
    let k = KEPT.lock().unwrap();
    if let (Some(kept), Some(file)) = &*k {
        // Written beside it and swapped in, so a power cut can't leave half a file.
        let new = file.with_extension("new");
        if std::fs::write(&new, serde_json::to_vec(kept).unwrap_or_default()).is_ok() { let _ = std::fs::rename(&new, file); }
    }
}
fn windows_is_light() -> bool {
    winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER)
        .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize")
        .and_then(|k| k.get_value::<u32, _>("AppsUseLightTheme")).map_or(true, |v| v != 0)
}

pub fn open(app: &App) -> Result<(), Box<dyn std::error::Error>> {
    let file = app.path().app_local_data_dir()?.join("window.json");
    let kept: Kept = std::fs::read(&file).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    let face = if windows_is_light() { kept.light.unwrap_or(LIGHT) } else { kept.dark.unwrap_or(DARK) };
    let [r, g, b] = face.back;
    // The page starts out see-through (that's the 0), so what launch paints on the window shows until the page has something to show.
    let mut window = WebviewWindowBuilder::from_config(app.handle(), &app.config().app.windows[0])?.background_color(Color(r, g, b, 0)).maximized(kept.big);
    // If that screen is gone, the library finds no display for the place, and Windows picks one that's there.
    window = match kept.place {
        Some(p) => window.inner_size(p.w, p.h).position(p.x, p.y),
        None => window.center(),
    };
    launch::begin(face, kept.big, kept.spot.and_then(|s| s.find(&displays())));
    *KEPT.lock().unwrap() = (Some(kept), Some(file));
    let window = window.build()?;
    if let Ok(h) = window.hwnd() { MAIN.store(h.0 as isize, Ordering::Relaxed); crate::icon::at_start(app.handle(), HWND(h.0)); }
    beside_game(&window);
    launch::uncover();
    let w = window.clone();
    window.on_window_event(move |e| match e {
        WindowEvent::Moved(_) => note(&w),
        WindowEvent::Resized(_) => { note(&w); rest(&w, minimised(&w)) }
        // Decant may have been pinned to the taskbar in the meantime.
        WindowEvent::Focused(true) => crate::icon::settle(w.app_handle(), HWND(MAIN.load(Ordering::Relaxed) as _)),
        WindowEvent::Focused(false) | WindowEvent::CloseRequested { .. } | WindowEvent::Destroyed => write(),
        _ => {}
    });
    Ok(())
}

/// While a game covers one display, Decant goes to another, so the game stays in view. It keeps its size if that fits.
fn beside_game(w: &WebviewWindow) {
    if KEPT.lock().unwrap().0.as_ref().is_some_and(|k| k.stay) { return }
    let (Some(game), Ok(hwnd)) = (crate::record::game::display(), w.hwnd()) else { return };
    unsafe {
        let hwnd = HWND(hwnd.0);
        if MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) != game { return }
        let all = displays();
        let (Some(from), Some(to)) = (all.iter().find(|d| d.at == game), all.iter().find(|d| d.at != game)) else { return };
        let mut now = RECT::default();
        if GetWindowRect(hwnd, &mut now).is_err() { return }
        let r = middle(to.room, now, f64::from(to.dpi) / f64::from(from.dpi));
        let big = IsZoomed(hwnd).as_bool();
        if big { let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE); }
        // Twice: crossing to a display with another scale makes Windows resize it in between.
        for _ in 0..2 { let _ = SetWindowPos(hwnd, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOACTIVATE | SWP_NOZORDER); }
        if big { let _ = ShowWindow(hwnd, SW_MAXIMIZE); }
    }
}
/// A display, and the part of it that isn't taskbar.
struct Display { at: HMONITOR, all: RECT, room: RECT, dpi: u32 }
impl Display { fn whole(&self) -> [i32; 4] { [self.all.left, self.all.top, self.all.right, self.all.bottom] } }
fn displays() -> Vec<Display> {
    unsafe extern "system" fn add(m: HMONITOR, _: HDC, _: *mut RECT, all: LPARAM) -> windows::core::BOOL {
        let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        let (mut x, mut y) = (96, 96);
        unsafe {
            let _ = GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut x, &mut y);
            if GetMonitorInfoW(m, &mut i).as_bool() { (*(all.0 as *mut Vec<Display>)).push(Display { at: m, all: i.rcMonitor, room: i.rcWork, dpi: x }); }
        }
        true.into()
    }
    let mut all: Vec<Display> = vec![];
    let _ = unsafe { EnumDisplayMonitors(None, None, Some(add), LPARAM(&raw mut all as isize)) };
    all
}
/// The middle of `room`, for a window like `now` after its scale changes by `k`.
fn middle(room: RECT, now: RECT, k: f64) -> RECT {
    let fit = |size: i32, most: i32| ((f64::from(size) * k) as i32).min(most);
    let (w, h) = (fit(now.right - now.left, room.right - room.left), fit(now.bottom - now.top, room.bottom - room.top));
    let (x, y) = (room.left + (room.right - room.left - w) / 2, room.top + (room.bottom - room.top - h) / 2);
    RECT { left: x, top: y, right: x + w, bottom: y + h }
}
/// How many displays there are, and whether Decant moves away from games.
pub fn beside(change: Option<bool>) -> (usize, bool) {
    if let Some(yes) = change { self::change(|k| k.stay = !yes); write(); }
    (displays().len(), !KEPT.lock().unwrap().0.as_ref().is_some_and(|k| k.stay))
}

static MAIN: AtomicIsize = AtomicIsize::new(0);
/// Whether other windows hide all of Decant. Windows only says so for minimised ones.
pub fn covered() -> bool {
    let window = HWND(MAIN.load(Ordering::Relaxed) as _);
    let mut r = RECT::default();
    unsafe {
        if window.is_invalid() || GetWindowRect(window, &mut r).is_err() { return false }
        let at = |from: i32, to: i32, n: i32, of: i32| from + 12 + (to - from - 24) * n / of;
        !(0..=4).any(|y| (0..=6).any(|x| GetAncestor(WindowFromPoint(POINT { x: at(r.left, r.right, x, 6), y: at(r.top, r.bottom, y, 4) }), GA_ROOT) == window))
    }
}

fn minimised(w: &WebviewWindow) -> bool { w.hwnd().is_ok_and(|h| unsafe { IsIconic(HWND(h.0)) }.as_bool()) }

fn note(w: &WebviewWindow) {
    let Ok(hwnd) = w.hwnd() else { return };
    if minimised(w) || w.is_fullscreen().unwrap_or(false) { return }
    // Windows is asked directly: while it's being maximised, the library still says it isn't.
    let hwnd = HWND(hwnd.0);
    let big = unsafe { IsZoomed(hwnd) }.as_bool();
    let spot = spot(hwnd, big);
    if big { return change(|k| { k.big = true; k.spot = spot.or(k.spot) }) }
    let (Ok(scale), Ok(at), Ok(size)) = (w.scale_factor(), w.outer_position(), w.inner_size()) else { return };
    let (at, size) = (at.to_logical::<f64>(scale), size.to_logical::<f64>(scale));
    change(|k| (k.place, k.spot, k.big) = (Some(Place { x: at.x, y: at.y, w: size.width, h: size.height }), spot, false));
}
/// Where the window is now, or while it's maximised, where it goes back to on the display it fills.
fn spot(window: HWND, big: bool) -> Option<Spot> {
    let at = unsafe { MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST) };
    let all = displays();
    let on = all.iter().find(|d| d.at == at)?;
    let mut r = RECT::default();
    if !big { unsafe { GetWindowRect(window, &mut r) }.ok()?; return Some(Spot::new(r, on)) }
    let mut p = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
    unsafe { GetWindowPlacement(window, &mut p) }.ok()?;
    Some(Spot::new(within(p.rcNormalPosition, on), on))
}
/// What Windows keeps of a maximised window, as real pixels. It counts from the corner of the room beside the taskbar, and can be left over
/// from another display, which would be the one the window opened on.
fn within(r: RECT, on: &Display) -> RECT {
    let (x, y) = (on.room.left - on.all.left, on.room.top - on.all.top);
    let r = RECT { left: r.left + x, top: r.top + y, right: r.right + x, bottom: r.bottom + y };
    let (mx, my) = (r.left + (r.right - r.left) / 2, r.top + (r.bottom - r.top) / 2);
    if (on.all.left..on.all.right).contains(&mx) && (on.all.top..on.all.bottom).contains(&my) { r } else { middle(on.room, r, 1.0) }
}

/// The window before its page is there. It's a white sheet until its first coat of paint, which shows as a flash on a dark
/// screen, so it's kept out of sight from the moment it exists until it's painted, a few milliseconds later.
mod launch {
    use super::*;
    use windows::Win32::Graphics::Dwm::{DwmFlush, DWMWA_CLOAK};
    use windows::Win32::Graphics::Gdi::{GetDC, RedrawWindow, ReleaseDC, GdiFlush, RDW_ERASE, RDW_ERASENOW, RDW_INVALIDATE};
    use windows::Win32::Graphics::GdiPlus::{
        FillModeAlternate, GdipAddPathArc, GdipClosePathFigure, GdipCreateFromHDC, GdipCreatePath, GdipCreateSolidFill, GdipDeleteBrush, GdipDeleteGraphics, GdipDeletePath,
        GdipFillPath, GdipSetPixelOffsetMode, GdipSetSmoothingMode, GdiplusShutdown, GdiplusStartup, GdiplusStartupInput, PixelOffsetModeHalf, SmoothingModeAntiAlias,
    };
    use windows::Win32::System::Threading::GetCurrentThreadId;
    use windows::Win32::UI::HiDpi::GetDpiForWindow;

    static WINDOW: AtomicIsize = AtomicIsize::new(0);
    static HOOK: AtomicIsize = AtomicIsize::new(0);
    static COVERED: AtomicBool = AtomicBool::new(false);
    static BIG: AtomicBool = AtomicBool::new(false);
    static PANEL: Mutex<Option<Panel>> = Mutex::new(None);
    static SPOT: Mutex<Option<RECT>> = Mutex::new(None);
    static MOVER: AtomicIsize = AtomicIsize::new(0);
    /// What draws the panel, which takes longer to start than to draw with. 0 until it's needed.
    static PAINTER: AtomicUsize = AtomicUsize::new(0);

    /// `big`: it opens at one size and is then maximised, so it isn't ready until that has happened too.
    /// `spot`: where it goes, in real pixels, which the library can't be told.
    pub fn begin(face: Face, big: bool, spot: Option<RECT>) {
        BIG.store(big, Ordering::Relaxed);
        *PANEL.lock().unwrap() = face.panel;
        *SPOT.lock().unwrap() = spot;
        if spot.is_some() {
            if let Ok(h) = unsafe { SetWindowsHookExW(WH_CBT, Some(place), None, GetCurrentThreadId()) } { MOVER.store(h.0 as isize, Ordering::Relaxed) }
        }
        if let Ok(h) = unsafe { SetWindowsHookExW(WH_CALLWNDPROCRET, Some(watch), None, GetCurrentThreadId()) } { HOOK.store(h.0 as isize, Ordering::Relaxed) }
    }
    pub fn uncover() {
        if COVERED.swap(false, Ordering::Relaxed) { cloak(HWND(WINDOW.load(Ordering::Relaxed) as _), false) }
    }
    fn unhook(which: &AtomicIsize) {
        let hook = which.swap(0, Ordering::Relaxed);
        if hook != 0 { let _ = unsafe { UnhookWindowsHookEx(HHOOK(hook as _)) }; }
    }
    /// The page is on screen and takes over.
    pub fn end() {
        unhook(&HOOK);
        unhook(&MOVER);
        let painter = PAINTER.swap(0, Ordering::Relaxed);
        if painter != 0 { unsafe { GdiplusShutdown(painter) } }
    }
    fn is_ours(window: HWND) -> bool {
        let mut name = [0u16; 32];
        let n = unsafe { GetClassNameW(window, &mut name) } as usize;
        String::from_utf16_lossy(&name[..n]) == "Tauri Window"
    }
    /// Asked before a window is made, while where it goes can still be changed. So it starts out on the right display, at that one's scale.
    unsafe extern "system" fn place(code: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
        if code == HCBT_CREATEWND as i32 && is_ours(HWND(wp.0 as _)) {
            if let Some(r) = SPOT.lock().unwrap().take() {
                let about = unsafe { &mut *(*(lp.0 as *const CBT_CREATEWNDW)).lpcs };
                (about.x, about.y, about.cx, about.cy) = (r.left, r.top, r.right - r.left, r.bottom - r.top);
            }
        }
        unsafe { CallNextHookEx(None, code, wp, lp) }
    }
    pub fn cloak(window: HWND, hidden: bool) {
        let v = windows::core::BOOL::from(hidden);
        let _ = unsafe { DwmSetWindowAttribute(window, DWMWA_CLOAK, (&raw const v).cast(), 4) };
    }
    /// Sees every message just after the window has dealt with it.
    unsafe extern "system" fn watch(code: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
        if code >= 0 {
            let m = unsafe { &*(lp.0 as *const CWPRETSTRUCT) };
            let ours = WINDOW.load(Ordering::Relaxed);
            if ours == 0 && m.message == WM_NCCREATE {
                if is_ours(m.hwnd) {
                    unhook(&MOVER);
                    WINDOW.store(m.hwnd.0 as isize, Ordering::Relaxed);
                    COVERED.store(true, Ordering::Relaxed);
                    cloak(m.hwnd, true);
                }
            } else if ours != 0 && ours == m.hwnd.0 as isize {
                let big = BIG.load(Ordering::Relaxed);
                if m.message == WM_ERASEBKGND {
                    unsafe { paint(m.hwnd) }
                    if !big { uncover() }
                } else if big && m.message == WM_SIZE && m.wParam.0 == SIZE_MAXIMIZED as usize {
                    // This paints it at its new size, which comes back through here.
                    let _ = unsafe { RedrawWindow(Some(m.hwnd), None, None, RDW_INVALIDATE | RDW_ERASE | RDW_ERASENOW) };
                    // A big window takes longer to reach the screen than it does to paint.
                    let _ = unsafe { DwmFlush() };
                    uncover();
                }
            }
        }
        unsafe { CallNextHookEx(None, code, wp, lp) }
    }
    /// The panel, with smooth corners. The colour behind it is already there.
    unsafe fn paint(window: HWND) {
        let Some(p) = *PANEL.lock().unwrap() else { return };
        let mut area = Default::default();
        unsafe {
            if GetClientRect(window, &mut area).is_err() { return }
            let k = GetDpiForWindow(window) as f32 / 96.0;
            let (x, y, w, h) = (p.x * k, p.y * k, p.w * k, area.bottom as f32 - (p.y + p.gap) * k);
            if h < 40.0 { return }
            let d = (p.round * 2.0 * k).clamp(0.1, w.min(h));
            if PAINTER.load(Ordering::Relaxed) == 0 {
                let mut token = 0;
                if GdiplusStartup(&mut token, &GdiplusStartupInput { GdiplusVersion: 1, ..Default::default() }, std::ptr::null_mut()).0 != 0 { return }
                PAINTER.store(token, Ordering::Relaxed);
            }
            let dc = GetDC(Some(window));
            let (mut g, mut path, mut brush) = (std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut());
            GdipCreateFromHDC(dc, &mut g);
            GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
            GdipSetPixelOffsetMode(g, PixelOffsetModeHalf);
            GdipCreatePath(FillModeAlternate, &mut path);
            for (cx, cy, from) in [(x, y, 180.0), (x + w - d, y, 270.0), (x + w - d, y + h - d, 0.0), (x, y + h - d, 90.0)] { GdipAddPathArc(path, cx, cy, d, d, from, 90.0); }
            GdipClosePathFigure(path);
            GdipCreateSolidFill(u32::from_be_bytes([255, p.colour[0], p.colour[1], p.colour[2]]), &mut brush);
            GdipFillPath(g, brush.cast(), path);
            GdipDeleteBrush(brush.cast());
            GdipDeletePath(path);
            GdipDeleteGraphics(g);
            ReleaseDC(Some(window), dc);
            let _ = GdiFlush();
        }
    }
}

/// While nobody can see it, the page stops drawing and lives on as little memory as it can. Everything else in it keeps working.
/// Nothing tells it by itself: without this, a minimised window goes on drawing every frame behind the game being recorded.
fn rest(w: &WebviewWindow, out_of_sight: bool) {
    static RESTING: AtomicBool = AtomicBool::new(false);
    if RESTING.swap(out_of_sight, Ordering::Relaxed) == out_of_sight { return }
    let level = if out_of_sight { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW } else { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL };
    let _ = w.with_webview(move |v| unsafe {
        let _ = v.controller().SetIsVisible(!out_of_sight);
        // Older versions of Edge's engine don't know this, and that's fine.
        if let Ok(v) = v.controller().CoreWebView2().and_then(|v| v.cast::<ICoreWebView2_19>()) { let _ = v.SetMemoryUsageTargetLevel(level); }
    });
}
/// What this PC has to draw with. Battery saver is asked about separately, because it comes and goes.
pub fn weak() -> bool {
    use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIFactory1};
    use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    static WEAK: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    // Changes when somebody connects from another PC.
    (unsafe { GetSystemMetrics(SM_REMOTESESSION) } != 0) || *WEAK.get_or_init(|| unsafe {
        let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
        let small = GlobalMemoryStatusEx(&mut m).is_ok() && m.ullTotalPhys < 5 << 30;
        let few = std::thread::available_parallelism().is_ok_and(|n| n.get() <= 2);
        // Windows draws with the processor if the first adapter is its own stand-in for a graphics chip.
        let none = CreateDXGIFactory1::<IDXGIFactory1>().and_then(|f| f.EnumAdapters1(0)).and_then(|a| a.GetDesc1()).is_ok_and(|d| d.VendorId == 0x1414);
        small || few || none
    })
}

pub fn hide(w: &WebviewWindow) { let _ = w.hide(); rest(w, true); write(); }
pub fn show(w: &WebviewWindow) {
    rest(w, false);
    // With a game on, it stays out of sight until it's on the right display, so it never flashes over the game.
    let window = crate::record::game::display().and_then(|_| w.hwnd().ok()).map(|h| HWND(h.0));
    if let Some(h) = window { launch::cloak(h, true); }
    let _ = w.show();
    let _ = w.unminimize();
    beside_game(w);
    if let Some(h) = window { launch::cloak(h, false); }
    let _ = w.set_focus();
}

/// Rounds the window like any other on Windows 11, and gives its hairline edge a colour. Windows 10 ignores both.
/// `faces` is how the page looks while Windows is light and while it's dark, for the next time it opens.
pub fn dress(window: &WebviewWindow, line: Option<Rgb>, back: Rgb, faces: [Face; 2]) -> Res {
    launch::end();
    let hwnd = HWND(window.hwnd().map_err(|e| e.to_string())?.0);
    let edge = line.map_or(DWMWA_COLOR_DEFAULT, |[r, g, b]| u32::from_le_bytes([r, g, b, 0]));
    let round = DWMWCP_ROUND;
    unsafe {
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_BORDER_COLOR, (&raw const edge).cast(), 4);
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, (&raw const round).cast(), 4);
    }
    let [r, g, b] = back;
    let _ = window.set_background_color(Some(Color(r, g, b, 255)));
    change(|k| (k.light, k.dark) = (Some(faces[0]), Some(faces[1])));
    write();
    Ok(())
}

// ---------------------------------------------------------------- its maximise button
//
// Windows 11 shows its snap layouts over whatever answers "maximise button" when asked what's under the mouse.
// The page can't answer that, so a small see-through window sits over the button, answers, and passes the mouse on.

static APP: OnceLock<AppHandle> = OnceLock::new();
static COVER: AtomicIsize = AtomicIsize::new(0);
static OVER: AtomicBool = AtomicBool::new(false);
const WM_NCMOUSELEAVE: u32 = 0x02A2;

fn tell(what: &str) {
    if let Some(app) = APP.get() { let _ = app.emit("maximise", what); }
}

unsafe extern "system" fn answer(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_NCHITTEST => return LRESULT(HTMAXBUTTON as isize),
        WM_NCMOUSEMOVE => {
            if !OVER.swap(true, Ordering::Relaxed) {
                tell("over");
                let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE | TME_NONCLIENT, hwndTrack: hwnd, dwHoverTime: 0 };
                let _ = unsafe { TrackMouseEvent(&mut t) };
            }
        }
        WM_NCMOUSELEAVE => {
            OVER.store(false, Ordering::Relaxed);
            tell("out");
        }
        // Not passed on: Windows would draw an old-fashioned button and wait for it.
        WM_NCLBUTTONDOWN | WM_NCLBUTTONDBLCLK => { tell("down"); return LRESULT(0) }
        // The button is about to move away, so the next movement over it counts as a new visit.
        WM_NCLBUTTONUP => { OVER.store(false, Ordering::Relaxed); tell("click"); return LRESULT(0) }
        _ => {}
    }
    unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
}

/// Windows 10 has no snap layouts to show, so there the page's own button does everything.
fn has_layouts() -> bool {
    static HAS: OnceLock<bool> = OnceLock::new();
    *HAS.get_or_init(|| {
        let build = winreg::RegKey::predef(winreg::enums::HKEY_LOCAL_MACHINE).open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion").and_then(|k| k.get_value::<String, _>("CurrentBuildNumber"));
        build.ok().and_then(|b| b.parse::<u32>().ok()).is_none_or(|b| b >= 22000)
    })
}
/// Puts the cover over the button, in real pixels from the window's top left. None takes it away.
pub fn cover(window: &WebviewWindow, area: Option<[i32; 4]>) -> Res {
    if !has_layouts() { return Ok(()) }
    let _ = APP.set(window.app_handle().clone());
    let parent = window.hwnd().map_err(|e| e.to_string())?.0 as isize;
    window.run_on_main_thread(move || unsafe {
        let mut hwnd = HWND(COVER.load(Ordering::Relaxed) as _);
        let Some([x, y, wide, tall]) = area else {
            if !hwnd.is_invalid() { let _ = ShowWindow(hwnd, SW_HIDE); }
            return;
        };
        if hwnd.is_invalid() {
            let module = GetModuleHandleW(None).ok().map(|m| HINSTANCE(m.0));
            let class = WNDCLASSEXW {
                cbSize: size_of::<WNDCLASSEXW>() as u32, lpfnWndProc: Some(answer), hInstance: module.unwrap_or_default(),
                lpszClassName: w!("DECANT_MAXIMISE"), ..Default::default()
            };
            RegisterClassExW(&class);
            let made = CreateWindowExW(WINDOW_EX_STYLE::default(), class.lpszClassName, w!(""), WS_CHILD | WS_VISIBLE | WS_CLIPSIBLINGS, x, y, wide, tall, Some(HWND(parent as _)), None, module, None);
            let Ok(made) = made else { return };
            hwnd = made;
            COVER.store(hwnd.0 as isize, Ordering::Relaxed);
        }
        let _ = SetWindowPos(hwnd, Some(HWND_TOP), x, y, wide, tall, SWP_NOACTIVATE | SWP_SHOWWINDOW);
    }).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn what_is_kept_survives_older_and_newer_files() {
        let read = |s: &str| serde_json::from_str::<Kept>(s).unwrap();
        assert_eq!(read("{}"), Kept::default());
        assert_eq!(read(r#"{"light":{"back":[1,2,3],"panel":null},"something_new":true}"#).light, Some(Face { back: [1, 2, 3], panel: None }));
        let kept = Kept { place: Some(Place { x: -1200.5, y: 40.0, w: 1180.0, h: 780.0 }), big: true, light: Some(LIGHT), dark: Some(DARK), stay: true,
            spot: Some(Spot { x: -1800, y: 60, w: 1770, h: 1170, screen: [-2560, -84, 0, 1356], dpi: 144 }) };
        // A window moves to the middle of the other display, at that display's scale, and never grows past it.
        let rect = |l, t, r, b| RECT { left: l, top: t, right: r, bottom: b };
        assert_eq!(middle(rect(-2560, -84, 0, 1308), rect(100, 100, 1300, 900), 1.0), rect(-1880, 212, -680, 1012));
        assert_eq!(middle(rect(0, 0, 1000, 700), rect(0, 0, 900, 600), 1.5), rect(0, 0, 1000, 700));
        assert_eq!(read(&serde_json::to_string(&kept).unwrap()), kept);
        // What 0.8.0 left behind.
        let old = read(r#"{"place":{"x":454.0,"y":250.0,"w":1180.0,"h":780.0},"big":true,"light":null,"dark":null,"stay":false}"#);
        assert_eq!((old.place, old.spot, old.big), (Some(Place { x: 454.0, y: 250.0, w: 1180.0, h: 780.0 }), None, true));
    }
    #[test]
    fn it_opens_on_the_display_it_was_on() {
        let rect = |l, t, r, b| RECT { left: l, top: t, right: r, bottom: b };
        let display = |all: RECT, room, dpi| Display { at: HMONITOR::default(), all, room, dpi };
        // A sharp one on the left with its taskbar at the top, and an ordinary one.
        let two = [display(rect(0, 0, 1920, 1080), rect(0, 0, 1920, 1032), 96), display(rect(-3840, 0, 0, 2160), rect(-3840, 72, 0, 2160), 144)];
        let was = rect(-1900, 300, -130, 1470);
        let spot = Spot::new(was, &two[1]);
        assert_eq!(spot.find(&two), Some(was));
        assert_eq!(spot.find(&two[..1]), None, "it's gone");
        assert_eq!(spot.find(&[display(two[1].all, two[1].room, 192)]), None, "its scale changed");
        // Maximised: counted from under the taskbar, and brought along when it was last its own size on the other display.
        assert_eq!(within(rect(-1900, 228, -130, 1398), &two[1]), was);
        assert_eq!(within(rect(100, 100, 1300, 900), &two[1]), rect(-2520, 716, -1320, 1516));
        assert!(displays().iter().all(|d| d.dpi >= 96 && d.all.right > d.all.left));
    }
}
