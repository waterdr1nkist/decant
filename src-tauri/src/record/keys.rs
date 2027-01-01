//! Keys that work while another program is in front. Held only while they have something to do.
//!
//! There are two ways to hear them. Most are claimed from Windows, which keeps them from every other program. That's wrong for a key
//! with another job, such as ` in a game's console or a chat, so those are only listened for, and carry on working everywhere else.
//! Nothing that's typed is kept: each key is compared with the chosen ones and forgotten.

use crate::proc::Res;
use std::sync::mpsc;
use std::sync::{Mutex, OnceLock};
use windows::core::w;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Input::{GetRawInputData, RegisterRawInputDevices, HRAWINPUT, RAWINPUT, RAWINPUTDEVICE, RAWINPUTHEADER, RAWKEYBOARD, RIDEV_INPUTSINK, RIDEV_REMOVE, RID_INPUT, RIM_TYPEKEYBOARD};
use windows::Win32::UI::WindowsAndMessaging::*;

/// The keys beside the numpad share its codes, and have this added.
const EXTRA: u16 = 0xE000;

#[derive(Clone, Copy, PartialEq, Debug)]
struct Key {
    held: HOT_KEY_MODIFIERS,
    /// What Windows calls it.
    code: u32,
    /// Its place on the keyboard. 0 where it doesn't matter, as it's only ever claimed.
    place: u16,
    /// It's listened for, and not kept from other programs.
    shared: bool,
}

/// The key that types this character on one of the keyboard layouts in use, and its place.
fn typed(c: char) -> Option<(u32, u16)> {
    let mut wide = [0; 2];
    let [c] = c.encode_utf16(&mut wide) else { return None };
    let mut layouts = [HKL::default(); 32];
    let n = unsafe { GetKeyboardLayoutList(Some(&mut layouts)) }.clamp(0, 32) as usize;
    // The one in use comes first.
    std::iter::once(unsafe { GetKeyboardLayout(0) }).chain(layouts[..n].iter().copied()).find_map(|l| {
        let found = unsafe { VkKeyScanExW(*c, l) };
        // -1 is not there at all. Anything above 255 needs Shift or AltGr as well.
        if !(0..=255).contains(&found) { return None }
        let place = unsafe { MapVirtualKeyExW(found as u32, MAPVK_VK_TO_VSC, Some(l)) };
        (place != 0).then_some((found as u32, place as u16))
    })
}

/// "Ctrl+Shift+F10" as Windows wants it. `keynames.ts` writes these names.
fn parse(text: &str) -> Option<Key> {
    let mut held = HOT_KEY_MODIFIERS(0);
    let (mods, name) = text.rsplit_once('+').unwrap_or(("", text));
    for m in mods.split('+').filter(|m| !m.is_empty()) {
        held |= match m { "Ctrl" => MOD_CONTROL, "Alt" => MOD_ALT, "Shift" => MOD_SHIFT, _ => return None };
    }
    let company = held.contains(MOD_CONTROL) || held.contains(MOD_ALT);
    let claimed = |code: VIRTUAL_KEY| Some(Key { held, code: code.0 as u32, place: 0, shared: false });
    let either = |code: VIRTUAL_KEY, place: u16| Some(Key { held, code: code.0 as u32, place: EXTRA + place, shared: !company });
    // With Num Lock off or Shift held, Windows gives these other names. Their places stay put.
    let numpad = |code: VIRTUAL_KEY, place: u16| Some(Key { held, code: code.0 as u32, place, shared: true });
    match name {
        // Pressed all the time, so never on their own.
        "Space" | "Enter" | "Backspace" | "Up" | "Down" | "Left" | "Right" if !company => None,
        "Space" => claimed(VK_SPACE), "Enter" => claimed(VK_RETURN), "Backspace" => claimed(VK_BACK),
        "Up" => claimed(VK_UP), "Down" => claimed(VK_DOWN), "Left" => claimed(VK_LEFT), "Right" => claimed(VK_RIGHT),
        // With Ctrl, this is a different key to Windows.
        "Pause" if held.contains(MOD_CONTROL) => None,
        "Pause" => claimed(VK_PAUSE), "ScrLk" => claimed(VK_SCROLL),
        "Ins" => either(VK_INSERT, 0x52), "Del" => either(VK_DELETE, 0x53), "Home" => either(VK_HOME, 0x47), "End" => either(VK_END, 0x4F),
        "PgUp" => either(VK_PRIOR, 0x49), "PgDn" => either(VK_NEXT, 0x51),
        "Num Plus" => numpad(VK_ADD, 0x4E), "Num -" => numpad(VK_SUBTRACT, 0x4A), "Num *" => numpad(VK_MULTIPLY, 0x37),
        "Num /" => numpad(VK_DIVIDE, EXTRA + 0x35), "Num ." => numpad(VK_DECIMAL, 0x53),
        _ => match name.as_bytes() {
            [c @ (b'A'..=b'Z' | b'0'..=b'9')] => company.then_some(Key { held, code: *c as u32, place: 0, shared: false }),
            [b'F', b'1'..=b'9', ..] => claimed(VIRTUAL_KEY(0x6F + name[1..].parse::<u16>().ok().filter(|n| (1..=24).contains(n))?)),
            [b'N', b'u', b'm', b' ', n @ b'0'..=b'9'] => {
                let n = (n - b'0') as usize;
                numpad(VIRTUAL_KEY(VK_NUMPAD0.0 + n as u16), [0x52, 0x4F, 0x50, 0x51, 0x4B, 0x4C, 0x4D, 0x47, 0x48, 0x49][n])
            }
            _ => {
                let mut all = if name == "Plus" { "+" } else { name }.chars();
                let (c, None) = (all.next()?, all.next()) else { return None };
                let (code, place) = typed(c)?;
                Some(Key { held, code, place, shared: !company })
            }
        },
    }
}

/// Which chosen key this press belongs to, if it's for us to act on. The one that asks for the most wins, so Ctrl+` isn't also taken for `.
/// Someone in a game is often running or crouching, so there other keys may be held too. Elsewhere that would be another shortcut.
fn whose(keys: &[(i32, Key)], place: u16, held: HOT_KEY_MODIFIERS, in_game: bool) -> Option<i32> {
    keys.iter().filter(|(_, k)| k.place == place && held.contains(k.held)).max_by_key(|(_, k)| k.held.0.count_ones())
        .filter(|(_, k)| k.shared && (in_game || held.0 & !(k.held | MOD_SHIFT).0 == 0)).map(|(id, _)| *id)
}

fn is_down(key: VIRTUAL_KEY) -> bool { unsafe { GetAsyncKeyState(key.0 as i32) < 0 } }
fn held_now() -> HOT_KEY_MODIFIERS {
    [(VK_CONTROL, MOD_CONTROL), (VK_MENU, MOD_ALT), (VK_SHIFT, MOD_SHIFT)].into_iter().filter(|(k, _)| is_down(*k)).fold(HOT_KEY_MODIFIERS(0), |all, (_, m)| all | m)
}

/// The key in a message about the keyboard: its place, and whether it went down.
unsafe fn read(message: LPARAM) -> Option<(u16, bool)> {
    let (mut raw, mut size) = (RAWINPUT::default(), size_of::<RAWINPUT>() as u32);
    let got = GetRawInputData(HRAWINPUT(message.0 as _), RID_INPUT, Some(&mut raw as *mut _ as _), &mut size, size_of::<RAWINPUTHEADER>() as u32);
    (got != u32::MAX && got != 0 && raw.header.dwType == RIM_TYPEKEYBOARD.0).then(|| place_of(&raw.data.keyboard))
}
fn place_of(k: &RAWKEYBOARD) -> (u16, bool) {
    let flags = k.Flags as u32;
    // Programs that press keys for someone sometimes leave the place out.
    let place = if k.MakeCode != 0 { k.MakeCode } else { unsafe { MapVirtualKeyW(k.VKey as u32, MAPVK_VK_TO_VSC) as u16 } };
    (if flags & RI_KEY_E0 != 0 { EXTRA + place } else { place }, flags & RI_KEY_BREAK == 0)
}

/// Asks Windows to pass on key presses made in any program, or stops it.
unsafe fn listen_in(window: HWND, on: bool) -> bool {
    let keyboard = RAWINPUTDEVICE { usUsagePage: 1, usUsage: 6, dwFlags: if on { RIDEV_INPUTSINK } else { RIDEV_REMOVE }, hwndTarget: if on { window } else { HWND::default() } };
    RegisterRawInputDevices(&[keyboard], size_of::<RAWINPUTDEVICE>() as u32).is_ok()
}

type Wish = (i32, Option<Key>, mpsc::Sender<bool>);
static WISHES: Mutex<Vec<Wish>> = Mutex::new(vec![]);
static THREAD: OnceLock<u32> = OnceLock::new();
const HOLD: u32 = WM_APP + 1;

/// Calls `pressed` with the number of whichever key is pressed.
pub fn listen(pressed: impl Fn(i32) + Send + 'static) {
    let (ready, wait) = mpsc::channel();
    std::thread::spawn(move || unsafe {
        let mut m = MSG::default();
        // The thread can't be sent anything until it has looked once.
        let _ = PeekMessageW(&mut m, None, 0, 0, PM_NOREMOVE);
        let _ = ready.send(GetCurrentThreadId());
        // Never shown. Windows needs somewhere to send the keys to.
        let mut window = None;
        let (mut keys, mut down, mut waiting): (Vec<(i32, Key)>, Vec<u16>, bool) = (vec![], vec![], false);
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            match m.message {
                WM_HOTKEY => if !waiting { pressed(m.wParam.0 as i32) },
                // A key that's claimed never reaches the page, so the page couldn't be given the same one again.
                HOLD => {
                    waiting = m.wParam.0 != 0;
                    for (id, k) in keys.iter().filter(|(_, k)| !k.shared) { let _ = if waiting { UnregisterHotKey(None, *id) } else { RegisterHotKey(None, *id, k.held | MOD_NOREPEAT, k.code) }; }
                }
                WM_INPUT => {
                    if let Some((place, went_down)) = read(m.lParam).filter(|(p, _)| keys.iter().any(|(_, k)| k.place == *p)) {
                        // A key that's kept down repeats. Only the first counts.
                        let first = !down.contains(&place);
                        if !went_down { down.retain(|p| *p != place) } else if first {
                            down.push(place);
                            if let Some(id) = whose(&keys, place, held_now(), super::game::in_front()).filter(|_| !waiting) { pressed(id) }
                        }
                    }
                    DispatchMessageW(&m);
                }
                WM_APP => for (id, key, answer) in WISHES.lock().unwrap().drain(..) {
                    let _ = UnregisterHotKey(None, id);
                    keys.retain(|(i, _)| *i != id);
                    let mut fine = true;
                    if let Some(k) = key {
                        fine = if k.shared {
                            if window.is_none() { window = CreateWindowExW(WINDOW_EX_STYLE(0), w!("STATIC"), None, WINDOW_STYLE(0), 0, 0, 0, 0, Some(HWND_MESSAGE), None, None, None).ok(); }
                            // A key that another program has claimed never gets this far. Claiming it for a moment shows whether one has.
                            let free = waiting || RegisterHotKey(None, id, k.held, k.code).is_ok();
                            if !waiting { let _ = UnregisterHotKey(None, id); }
                            free && !keys.iter().any(|(_, o)| *o == k) && window.is_some_and(|w| listen_in(w, true))
                        // While someone's choosing a shortcut nothing is claimed, or the page would never hear it. HOLD claims this one when they're done.
                        } else { waiting || RegisterHotKey(None, id, k.held | MOD_NOREPEAT, k.code).is_ok() };
                        // It may still be down from being chosen.
                        if fine && k.shared && is_down(VIRTUAL_KEY(k.code as u16)) && !down.contains(&k.place) { down.push(k.place) }
                        if fine { keys.push((id, k)) }
                    }
                    if !keys.iter().any(|(_, k)| k.shared) { if let Some(w) = window { listen_in(w, false); } down.clear(); }
                    let _ = answer.send(fine);
                },
                _ => { DispatchMessageW(&m); }
            }
        }
    });
    if let Ok(id) = wait.recv() { let _ = THREAD.set(id); }
}

/// While somebody chooses a shortcut, pressing one does nothing else.
pub fn hold(on: bool) { if let Some(thread) = THREAD.get() { unsafe { let _ = PostThreadMessageW(*thread, HOLD, WPARAM(on as usize), LPARAM(0)); } } }

fn taken(text: &str) -> String { format!("Another program already uses {text}. Choose a different shortcut.") }
/// Whether a key could be listened for, without doing it.
pub fn free(text: &str) -> Res {
    let k = parse(text).ok_or_else(|| format!("{text} can't be used as a shortcut."))?;
    unsafe {
        // Claimed for a moment, and only on this thread.
        if RegisterHotKey(None, 1, k.held, k.code).is_err() { return Err(taken(text)) }
        let _ = UnregisterHotKey(None, 1);
    }
    Ok(())
}

/// Starts or stops listening for a key. "" stops.
pub fn set(id: i32, text: &str) -> Res {
    let key = if text.is_empty() { None } else { Some(parse(text).ok_or_else(|| format!("{text} can't be used as a shortcut."))?) };
    let Some(thread) = THREAD.get() else { return Ok(()) };
    let (answer, wait) = mpsc::channel();
    WISHES.lock().unwrap().push((id, key, answer));
    unsafe { let _ = PostThreadMessageW(*thread, WM_APP, WPARAM(0), LPARAM(0)); }
    if wait.recv_timeout(std::time::Duration::from_secs(2)) == Ok(false) { return Err(taken(text)); }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    const NONE: HOT_KEY_MODIFIERS = HOT_KEY_MODIFIERS(0);
    fn claimed(text: &str) -> Option<(HOT_KEY_MODIFIERS, u32)> { parse(text).filter(|k| !k.shared).map(|k| (k.held, k.code)) }
    fn shared(text: &str) -> Option<(HOT_KEY_MODIFIERS, u16)> { parse(text).filter(|k| k.shared).map(|k| (k.held, k.place)) }

    #[test]
    fn shortcuts_are_read() {
        assert_eq!(claimed("Ctrl+F10"), Some((MOD_CONTROL, 0x79)));
        assert_eq!(claimed("Ctrl+Shift+S"), Some((MOD_CONTROL | MOD_SHIFT, 0x53)));
        assert_eq!(claimed("F9"), Some((NONE, 0x78)));
        assert_eq!(claimed("Ctrl+Space"), Some((MOD_CONTROL, 0x20)));
        assert_eq!(claimed("Alt+PgDn"), Some((MOD_ALT, 0x22)));
        for no in ["", "S", "Shift+S", "4", "Space", "Up", "Ctrl", "Ctrl+", "+", "F25", "F0", "Hyper+F9", "Ctrl+Pause", "CapsLock"] { assert_eq!(parse(no), None, "{no}"); }
    }
    #[test]
    fn keys_with_another_job_are_only_listened_for() {
        assert_eq!(shared("Ins"), Some((NONE, 0xE052)));
        assert_eq!(shared("Num 0"), Some((NONE, 0x52)));
        assert_eq!(shared("Ctrl+Num Plus"), Some((MOD_CONTROL, 0x4E)));
        // Every layout has a comma without Shift, though not always in the same place.
        let (held, place) = shared("Shift+,").unwrap();
        assert!(held == MOD_SHIFT && (1..0x60).contains(&place), "{place:#x}");
        assert!(claimed("Ctrl+,").is_some());
    }
    #[test]
    fn outside_games_a_key_is_only_itself() {
        let keys = [(1, Key { held: NONE, code: 0xC0, place: 0x29, shared: true })];
        assert_eq!(super::whose(&keys, 0x29, NONE, false), Some(1));
        assert_eq!(super::whose(&keys, 0x29, MOD_SHIFT, false), Some(1), "a game that isn't known to be one");
        for other in [MOD_CONTROL, MOD_ALT, MOD_CONTROL | MOD_SHIFT] {
            assert_eq!(super::whose(&keys, 0x29, other, false), None, "another program's shortcut");
            assert_eq!(super::whose(&keys, 0x29, other, true), Some(1), "crouching");
        }
    }
    #[test]
    fn the_key_above_tab_is_found() {
        // Only where it types `, as it does on US and UK keyboards.
        let Some((_, place)) = typed('`') else { return };
        assert_eq!(shared("`"), Some((NONE, place)));
        if unsafe { GetKeyboardLayout(0) }.0 as usize & 0xFFFF == 0x409 { assert_eq!(place, 0x29); }
    }
    #[test]
    fn a_press_goes_to_the_shortcut_that_asks_for_most() {
        let key = |held, shared| Key { held, code: 0xC0, place: 0x29, shared };
        let keys = [(1, key(NONE, true)), (2, key(MOD_CONTROL, false))];
        let whose = |keys: &[(i32, Key)], place, held| super::whose(keys, place, held, true);
        assert_eq!(whose(&keys, 0x29, NONE), Some(1));
        assert_eq!(whose(&keys, 0x29, MOD_SHIFT), Some(1), "running in a game");
        // Windows passes this one on by itself.
        assert_eq!(whose(&keys, 0x29, MOD_CONTROL), None);
        assert_eq!(whose(&keys, 0x28, NONE), None);
        assert_eq!(whose(&[(1, key(MOD_SHIFT, true))], 0x29, NONE), None);
    }
    /// Claims a key no keyboard has, with everything held, so nothing else on the PC minds.
    #[test]
    fn nothing_is_claimed_while_someone_chooses() {
        listen(|_| {});
        let held = MOD_CONTROL | MOD_ALT | MOD_SHIFT;
        // Only one thread in the whole PC can have it.
        let free = || unsafe { let free = RegisterHotKey(None, 5, held, VK_F24.0 as u32).is_ok(); if free { UnregisterHotKey(None, 5).unwrap(); } free };
        if !free() { return }
        hold(true);
        set(40, "Ctrl+Alt+Shift+F24").unwrap();
        assert!(free(), "left alone");
        hold(false);
        // `set` is answered in turn, so by then the one before it is done.
        set(41, "").unwrap();
        assert!(!free(), "claimed once they're done");
        set(40, "").unwrap();
        assert!(free());
    }
    /// Presses a key no keyboard has, so nothing else on the PC minds.
    #[test]
    #[ignore = "presses a key for real"]
    fn a_shared_key_is_heard_once_per_press() {
        use std::time::Duration;
        let place = unsafe { MapVirtualKeyW(VK_F24.0 as u32, MAPVK_VK_TO_VSC) } as u16;
        let send = |up: bool| unsafe {
            let ki = KEYBDINPUT { wVk: VK_F24, wScan: place, dwFlags: if up { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) }, ..Default::default() };
            SendInput(&[INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki } }], size_of::<INPUT>() as i32);
            std::thread::sleep(Duration::from_millis(40));
        };
        let (tell, heard) = mpsc::channel();
        listen(move |id| { let _ = tell.send(id); });
        let wish = |id, key| {
            let (answer, wait) = mpsc::channel();
            WISHES.lock().unwrap().push((id, key, answer));
            unsafe { PostThreadMessageW(*THREAD.get().unwrap(), WM_APP, WPARAM(0), LPARAM(0)).unwrap(); }
            wait.recv_timeout(Duration::from_secs(2)).unwrap()
        };
        let key = Key { held: NONE, code: VK_F24.0 as u32, place, shared: true };
        assert!(wish(7, Some(key)));
        assert!(!wish(8, Some(key)), "one key, one job");
        // Held down, it repeats.
        for up in [false, false, false, true, false, true] { send(up); }
        assert_eq!(heard.try_iter().collect::<Vec<_>>(), [7, 7]);
        // Chosen while it's still down: nothing until it's pressed again.
        assert!(wish(7, None));
        send(false);
        assert!(wish(7, Some(key)));
        for up in [false, true] { send(up); }
        assert_eq!(heard.try_iter().count(), 0);
        for up in [false, true] { send(up); }
        assert_eq!(heard.try_iter().count(), 1);
        assert!(wish(7, None));
        for up in [false, true] { send(up); }
        assert_eq!(heard.try_iter().count(), 0);
        // Claimed by another program: it would never be heard, so it isn't accepted.
        unsafe { RegisterHotKey(None, 9, NONE, VK_F24.0 as u32).unwrap(); }
        assert!(!wish(7, Some(key)));
        unsafe { UnregisterHotKey(None, 9).unwrap(); }
        assert!(wish(7, Some(key)));
        assert!(wish(7, None));
    }
    #[test]
    fn presses_are_read_by_their_place() {
        let k = |place, flags: u32, code: VIRTUAL_KEY| place_of(&RAWKEYBOARD { MakeCode: place, Flags: flags as u16, VKey: code.0, ..Default::default() });
        assert_eq!(k(0x29, 0, VK_OEM_3), (0x29, true));
        assert_eq!(k(0x52, RI_KEY_E0, VK_INSERT), (0xE052, true));
        assert_eq!(k(0x52, RI_KEY_BREAK, VK_NUMPAD0), (0x52, false));
        assert_eq!(k(0, 0, VK_F24), (unsafe { MapVirtualKeyW(VK_F24.0 as u32, MAPVK_VK_TO_VSC) } as u16, true));
    }
}
