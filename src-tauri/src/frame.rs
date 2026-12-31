//! The native half of the page's own maximise button.
//!
//! Windows 11 shows its snap layouts over whatever answers "maximise button" when asked what's under the mouse.
//! The page can't answer that, so a small see-through window sits over the button, answers, and passes the mouse on.

use crate::proc::Res;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::OnceLock;
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};
use windows::core::w;
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_COLOR_DEFAULT, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{TrackMouseEvent, TME_LEAVE, TME_NONCLIENT, TRACKMOUSEEVENT};
use windows::Win32::UI::WindowsAndMessaging::*;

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

/// Puts the cover over the button, in real pixels from the window's top left. None takes it away.
pub fn cover(window: &WebviewWindow, area: Option<[i32; 4]>) -> Res {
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

/// Rounds the window like any other on Windows 11, and gives its hairline edge a colour. Windows 10 ignores both.
pub fn edge(window: &WebviewWindow, colour: Option<[u8; 3]>) -> Res {
    let hwnd = HWND(window.hwnd().map_err(|e| e.to_string())?.0);
    let line = colour.map_or(DWMWA_COLOR_DEFAULT, |[r, g, b]| u32::from_le_bytes([r, g, b, 0]));
    let round = DWMWCP_ROUND;
    unsafe {
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_BORDER_COLOR, (&raw const line).cast(), 4);
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, (&raw const round).cast(), 4);
    }
    Ok(())
}
