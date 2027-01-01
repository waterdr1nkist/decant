//! Finds the game being played: the window in front, when it covers its whole screen.
//! It only asks Windows about windows, never the game itself, so anti-cheat has nothing to see.

// From Crust, https://github.com/kleo6647/Crust, changed to fit Decant.
// MIT License, Copyright (c) 2026 kleo6647. The full licence is in THIRD_PARTY.md.

use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, HMONITOR, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow};
use windows::Win32::System::Threading::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, PWSTR};

/// Apps that can cover the whole screen without being a game, by file name.
const NOT_GAMES: &[&str] = &[
    "applicationframehost", "brave", "capcut", "chrome", "claude", "code", "discord", "explorer", "firefox", "lockapp",
    "mpc-hc64", "msedge", "mstsc", "nvidia app", "nvidia overlay", "obs64", "opera", "photos", "powerpnt", "searchhost",
    "shellexperiencehost", "snippingtool", "spotify", "startmenuexperiencehost", "textinputhost", "vivaldi", "vlc", "zen",
];

#[derive(Clone, Copy)]
pub struct Game {
    window: HWND,
    pub process: u32,
}

/// The game in front, if there is one.
pub fn current() -> Option<Game> {
    unsafe {
        let window = GetForegroundWindow();
        if window.is_invalid() || !covers_screen(window) {
            return None;
        }
        let mut process = 0;
        GetWindowThreadProcessId(window, Some(&mut process));
        // Without a file name it can't be told apart from an app of Windows itself.
        let name = file_name(process)?;
        (process != GetCurrentProcessId() && !NOT_GAMES.contains(&name.as_str())).then_some(Game { window, process })
    }
}

/// The display a game covers, also while another window is in front. The topmost window of every display counts.
pub fn display() -> Option<HMONITOR> {
    unsafe extern "system" fn look(window: HWND, found: LPARAM) -> BOOL {
        unsafe {
            let extra = GetWindowLongW(window, GWL_EXSTYLE) as u32;
            // Overlays lie over games without being one.
            if !IsWindowVisible(window).as_bool() || IsIconic(window).as_bool() || extra & (WS_EX_TOOLWINDOW.0 | WS_EX_TRANSPARENT.0 | WS_EX_NOACTIVATE.0) != 0 || !covers_screen(window) { return true.into() }
            let mut process = 0;
            GetWindowThreadProcessId(window, Some(&mut process));
            if process == GetCurrentProcessId() || file_name(process).is_none_or(|n| NOT_GAMES.contains(&n.as_str())) { return true.into() }
            *(found.0 as *mut Option<HMONITOR>) = Some(MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST));
            false.into()
        }
    }
    let mut found = None;
    let _ = unsafe { EnumWindows(Some(look), LPARAM(&raw mut found as isize)) };
    found
}

unsafe fn covers_screen(window: HWND) -> bool {
    unsafe {
        // A maximized app has a title bar. The desktop belongs to explorer, which is on the list.
        if GetWindowLongW(window, GWL_STYLE) as u32 & WS_CAPTION.0 == WS_CAPTION.0 {
            return false;
        }
        let (mut r, mut screen) = (RECT::default(), MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() });
        if GetWindowRect(window, &mut r).is_err()
            || !GetMonitorInfoW(MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST), &mut screen).as_bool()
        {
            return false;
        }
        let s = screen.rcMonitor;
        r.left <= s.left && r.top <= s.top && r.right >= s.right && r.bottom >= s.bottom
    }
}

/// Lowercase, without the folder and `.exe`.
pub unsafe fn file_name(process: u32) -> Option<String> {
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process).ok()?;
        let (mut text, mut length) = ([0u16; 1024], 1024);
        let found = QueryFullProcessImageNameW(handle, PROCESS_NAME_WIN32, PWSTR(text.as_mut_ptr()), &mut length);
        let _ = CloseHandle(handle);
        found.ok()?;
        let path = String::from_utf16_lossy(&text[..length as usize]);
        Some(std::path::Path::new(&path).file_stem()?.to_string_lossy().to_lowercase())
    }
}

impl Game {
    #[cfg(test)]
    pub fn of(process: u32) -> Self {
        Game { window: HWND::default(), process }
    }

    pub fn is_running(&self) -> bool {
        unsafe {
            match OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, self.process) {
                Ok(handle) => {
                    let mut code = 0;
                    let known = GetExitCodeProcess(handle, &mut code);
                    let _ = CloseHandle(handle);
                    known.is_err() || code == STILL_ACTIVE.0 as u32
                }
                // Any other error means that it is there, but may not be opened.
                Err(e) => e.code() != ERROR_INVALID_PARAMETER.to_hresult(),
            }
        }
    }

    /// Its window title, made safe for a file name.
    pub fn name(&self) -> Option<String> {
        let mut text = [0u16; 256];
        let length = unsafe { GetWindowTextW(self.window, &mut text) };
        clean(&String::from_utf16_lossy(&text[..length.max(0) as usize]))
    }
}

fn clean(title: &str) -> Option<String> {
    // "Minecraft 1.21 - Multiplayer" would make a folder for each part of the game.
    let title = title.split(" - ").next().unwrap_or_default();
    let safe: String = title.chars().filter(|c| c.is_alphanumeric() || " .,'&()!+-_".contains(*c)).take(60).collect();
    // Windows does not allow a dot or space at the end.
    let name = safe.split_whitespace().collect::<Vec<_>>().join(" ").trim_end_matches(['.', ' ']).to_string();
    let first = name.split('.').next().unwrap_or_default().to_uppercase();
    let reserved = matches!(first.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || first.len() == 4 && (first.starts_with("COM") || first.starts_with("LPT")) && first.ends_with(|c: char| c.is_ascii_digit());
    name.contains(char::is_alphanumeric).then(|| if reserved { format!("{name}_") } else { name })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles_become_safe_folder_names() {
        for (title, name) in [
            ("VALORANT  ", Some("VALORANT")),
            ("Counter-Strike 2", Some("Counter-Strike 2")),
            ("Minecraft* 1.21 - Multiplayer", Some("Minecraft 1.21")),
            ("Tom Clancy's: Siege\u{2122}", Some("Tom Clancy's Siege")),
            ("..\\..\\Windows", Some("....Windows")),
            ("What?...", Some("What")),
            ("NUL", Some("NUL_")),
            ("com1.exe", Some("com1.exe_")),
            ("", None),
            ("..", None),
        ] {
            assert_eq!(clean(title).as_deref(), name, "{title}");
        }
    }

    #[test]
    fn knows_when_a_process_ended() {
        assert!(Game::of(std::process::id()).is_running());
        let mut child = std::process::Command::new("cmd").args(["/c", "exit"]).spawn().unwrap();
        child.wait().unwrap();
        assert!(!Game::of(child.id()).is_running());
    }
}
