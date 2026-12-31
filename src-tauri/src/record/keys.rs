//! Keys that work while another program is in front. Held only while they have something to do.

use crate::proc::Res;
use std::sync::mpsc;
use std::sync::{Mutex, OnceLock};
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::{RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT};
use windows::Win32::UI::WindowsAndMessaging::{GetMessageW, PeekMessageW, PostThreadMessageW, MSG, PM_NOREMOVE, WM_APP, WM_HOTKEY};

/// "Ctrl+Shift+F10" as Windows wants it.
fn parse(text: &str) -> Option<(HOT_KEY_MODIFIERS, u32)> {
    let (mut held, mut key) = (MOD_NOREPEAT, None);
    for part in text.split('+') {
        match part {
            "Ctrl" => held |= MOD_CONTROL,
            "Alt" => held |= MOD_ALT,
            "Shift" => held |= MOD_SHIFT,
            p => key = Some(match p.as_bytes() {
                [c @ (b'A'..=b'Z' | b'0'..=b'9')] => *c as u32,
                [b'F', ..] => 0x6F + p[1..].parse::<u32>().ok().filter(|n| (1..=24).contains(n))?,
                _ => return None,
            }),
        }
    }
    let key = key?;
    // A plain letter would stop it from being typed anywhere.
    (held != MOD_NOREPEAT || key >= 0x70).then_some((held, key))
}

type Wish = (i32, Option<(HOT_KEY_MODIFIERS, u32)>, mpsc::Sender<bool>);
static WISHES: Mutex<Vec<Wish>> = Mutex::new(vec![]);
static THREAD: OnceLock<u32> = OnceLock::new();

/// Calls `pressed` with the number of whichever key is pressed.
pub fn listen(pressed: impl Fn(i32) + Send + 'static) {
    let (ready, wait) = mpsc::channel();
    std::thread::spawn(move || unsafe {
        let mut m = MSG::default();
        // The thread can't be sent anything until it has looked once.
        let _ = PeekMessageW(&mut m, None, 0, 0, PM_NOREMOVE);
        let _ = ready.send(GetCurrentThreadId());
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            if m.message == WM_HOTKEY { pressed(m.wParam.0 as i32); }
            if m.message != WM_APP { continue }
            for (id, key, answer) in WISHES.lock().unwrap().drain(..) {
                let _ = UnregisterHotKey(None, id);
                let _ = answer.send(key.is_none_or(|(held, k)| RegisterHotKey(None, id, held, k).is_ok()));
            }
        }
    });
    if let Ok(id) = wait.recv() { let _ = THREAD.set(id); }
}

/// Starts or stops listening for a key. "" stops.
pub fn set(id: i32, text: &str) -> Res {
    let key = if text.is_empty() { None } else { Some(parse(text).ok_or_else(|| format!("{text} can't be used as a shortcut."))?) };
    let Some(thread) = THREAD.get() else { return Ok(()) };
    let (answer, wait) = mpsc::channel();
    WISHES.lock().unwrap().push((id, key, answer));
    unsafe { let _ = PostThreadMessageW(*thread, WM_APP, WPARAM(0), LPARAM(0)); }
    if wait.recv_timeout(std::time::Duration::from_secs(2)) == Ok(false) { return Err(format!("Another program already uses {text}. Choose a different shortcut.")); }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shortcuts_are_read() {
        assert_eq!(parse("Ctrl+F10"), Some((MOD_NOREPEAT | MOD_CONTROL, 0x79)));
        assert_eq!(parse("Ctrl+Shift+S"), Some((MOD_NOREPEAT | MOD_CONTROL | MOD_SHIFT, 0x53)));
        assert_eq!(parse("F9"), Some((MOD_NOREPEAT, 0x78)));
        for no in ["S", "Ctrl", "Ctrl+", "F25", "Ctrl+Space"] { assert_eq!(parse(no), None, "{no}"); }
    }
}
