//! Finds the game being played: the window in front, when it covers its whole screen.
//! It only asks Windows about windows, never the game itself, so anti-cheat has nothing to see.

// From Crust, https://github.com/kleo6647/Crust, changed to fit Decant.
// MIT License, Copyright (c) 2026 kleo6647. The full licence is in THIRD_PARTY.md.

use std::path::{Path, PathBuf};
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

/// What's being played, for naming clips: the game in front, also in a window if it's known to be one, or else one behind Decant.
pub fn playing() -> Option<String> {
    if let Some(name) = current().and_then(|g| g.name()) { return Some(name); }
    let window = unsafe { GetForegroundWindow() };
    let mut process = 0;
    unsafe { GetWindowThreadProcessId(window, Some(&mut process)) };
    let front = (!window.is_invalid()).then(|| Game { window, process });
    front.and_then(|g| listed(&path(g.process)?, &g.title())).or_else(|| covering()?.0.name()).and_then(|n| clean(&n))
}

/// The display a game covers, also while another window is in front. The topmost window of every display counts.
pub fn display() -> Option<HMONITOR> { covering().map(|(_, at)| at) }
fn covering() -> Option<(Game, HMONITOR)> {
    unsafe extern "system" fn look(window: HWND, found: LPARAM) -> BOOL {
        unsafe {
            let extra = GetWindowLongW(window, GWL_EXSTYLE) as u32;
            // Overlays lie over games without being one.
            if !IsWindowVisible(window).as_bool() || IsIconic(window).as_bool() || extra & (WS_EX_TOOLWINDOW.0 | WS_EX_TRANSPARENT.0 | WS_EX_NOACTIVATE.0) != 0 || !covers_screen(window) { return true.into() }
            let mut process = 0;
            GetWindowThreadProcessId(window, Some(&mut process));
            if process == GetCurrentProcessId() || file_name(process).is_none_or(|n| NOT_GAMES.contains(&n.as_str())) { return true.into() }
            *(found.0 as *mut Option<(Game, HMONITOR)>) = Some((Game { window, process }, MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST)));
            false.into()
        }
    }
    let mut found: Option<(Game, HMONITOR)> = None;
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
pub unsafe fn file_name(process: u32) -> Option<String> { Some(path(process)?.file_stem()?.to_string_lossy().to_lowercase()) }
fn path(process: u32) -> Option<PathBuf> {
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process).ok()?;
        let (mut text, mut length) = ([0u16; 1024], 1024);
        let found = QueryFullProcessImageNameW(handle, PROCESS_NAME_WIN32, PWSTR(text.as_mut_ptr()), &mut length);
        let _ = CloseHandle(handle);
        found.ok()?;
        Some(String::from_utf16_lossy(&text[..length as usize]).into())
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

    fn title(&self) -> String {
        let mut text = [0u16; 256];
        let length = unsafe { GetWindowTextW(self.window, &mut text) };
        String::from_utf16_lossy(&text[..length.max(0) as usize])
    }
    /// What it's called, made safe for a file name. Its window title is only used if it isn't known any other way.
    pub fn name(&self) -> Option<String> {
        let title = self.title();
        path(self.process).and_then(|p| listed(&p, &title)).and_then(|n| clean(&n)).or_else(|| clean(&title))
    }
}

/// Games whose window title isn't their name, or changes, by file name.
const KNOWN: &[(&str, &str)] = &[
    ("robloxplayerbeta", "Roblox"), ("valorant-win64-shipping", "VALORANT"), ("league of legends", "League of Legends"), ("fortniteclient-win64-shipping", "Fortnite"),
    ("minecraft.windows", "Minecraft"), ("cs2", "Counter-Strike 2"), ("r5apex", "Apex Legends"), ("r5apex_dx12", "Apex Legends"), ("overwatch", "Overwatch"),
    ("cod", "Call of Duty"), ("gta5", "Grand Theft Auto V"), ("gta5_enhanced", "Grand Theft Auto V"), ("fivem_gtaprocess", "FiveM"), ("rocketleague", "Rocket League"),
    ("rainbowsix", "Rainbow Six Siege"), ("escapefromtarkov", "Escape from Tarkov"), ("genshinimpact", "Genshin Impact"), ("starrail", "Honkai Star Rail"),
    ("zenlesszonezero", "Zenless Zone Zero"), ("osu!", "osu!"), ("wow", "World of Warcraft"), ("diablo iv", "Diablo IV"), ("marvel-win64-shipping", "Marvel Rivals"),
    ("eldenring", "ELDEN RING"), ("dota2", "Dota 2"), ("destiny2", "Destiny 2"),
];

/// A game's own name, if it's in a game shop's folder or a well-known one. None for anything that may not be a game.
fn listed(exe: &Path, title: &str) -> Option<String> {
    let parts: Vec<String> = exe.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect();
    let at = |name: &str| parts.iter().position(|p| p.eq_ignore_ascii_case(name));
    if let Some(i) = at("steamapps").filter(|i| parts.len() > i + 3 && parts[i + 1].eq_ignore_ascii_case("common")) {
        let folder: PathBuf = exe.components().take(i + 1).collect();
        // Steam's own tools live there too, but each has a name as well.
        return Some(steam(&folder, &parts[i + 2]).unwrap_or_else(|| parts[i + 2].clone()));
    }
    if let Some(i) = at("XboxGames").filter(|i| parts.len() > i + 2) { return Some(parts[i + 1].clone()); }
    let file = exe.file_stem()?.to_string_lossy().to_lowercase();
    if let Some((_, name)) = KNOWN.iter().find(|(f, _)| *f == file) { return Some((*name).into()); }
    // The Java version runs in Java itself.
    if ["javaw", "java"].contains(&&*file) && title.starts_with("Minecraft") { return Some("Minecraft".into()); }
    epic(&PathBuf::from(std::env::var_os("ProgramData")?).join("Epic/EpicGamesLauncher/Data/Manifests"), exe)
}
/// Steam keeps a small file about every installed game, with its folder and its name.
fn steam(folder: &Path, game: &str) -> Option<String> {
    std::fs::read_dir(folder).ok()?.flatten().filter(|f| f.path().extension().is_some_and(|e| e == "acf")).find_map(|f| {
        let text = std::fs::read_to_string(f.path()).ok()?;
        let value = |key: &str| text.lines().find_map(|l| { let mut q = l.split('"'); (q.nth(1)? == key).then(|| q.nth(1).map(String::from))? });
        value("installdir").filter(|d| d.eq_ignore_ascii_case(game)).and_then(|_| value("name"))
    })
}
fn epic(folder: &Path, exe: &Path) -> Option<String> {
    let exe = exe.to_string_lossy().replace('/', "\\").to_lowercase();
    std::fs::read_dir(folder).ok()?.flatten().filter(|f| f.path().extension().is_some_and(|e| e == "item")).find_map(|f| {
        let about: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(f.path()).ok()?).ok()?;
        let place = about["InstallLocation"].as_str()?.replace('/', "\\").to_lowercase();
        (place.len() > 3 && exe.starts_with(&format!("{}\\", place.trim_end_matches('\\')))).then(|| about["DisplayName"].as_str().map(String::from))?
    })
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
    fn games_are_known_by_their_shop_or_file_name() {
        let d = tempfile::tempdir().unwrap();
        let apps = d.path().join("SteamLibrary/steamapps");
        std::fs::create_dir_all(&apps).unwrap();
        std::fs::write(apps.join("appmanifest_1.acf"), "\"AppState\"\n{\n\t\"appid\"\t\t\"1\"\n\t\"name\"\t\t\"Half-Life: Two\u{2122}\"\n\t\"installdir\"\t\t\"HL Two\"\n}\n").unwrap();
        let name = |p: PathBuf, title: &str| listed(&p, title).and_then(|n| clean(&n));
        assert_eq!(name(apps.join("common/hl two/bin/hl2.exe"), "x").as_deref(), Some("Half-Life Two"));
        assert_eq!(name(apps.join("common/Unlisted Game/a.exe"), "x").as_deref(), Some("Unlisted Game"));
        assert_eq!(name("C:/XboxGames/Sea of Things/Content/sot.exe".into(), "x").as_deref(), Some("Sea of Things"));
        assert_eq!(name("C:/Riot/VALORANT-Win64-Shipping.exe".into(), "VALORANT  ").as_deref(), Some("VALORANT"));
        assert_eq!(name("C:/jre/javaw.exe".into(), "Minecraft 1.21.4 - Singleplayer").as_deref(), Some("Minecraft"));
        assert_eq!(name("C:/jre/javaw.exe".into(), "Some editor"), None);
        assert_eq!(name("C:/Windows/notepad.exe".into(), "notes"), None);
        std::fs::write(d.path().join("a.item"), r#"{"DisplayName":"Rocket Cars","InstallLocation":"C:/Epic/cars"}"#).unwrap();
        assert_eq!(epic(d.path(), Path::new("C:\\Epic\\cars\\bin\\r.exe")).as_deref(), Some("Rocket Cars"));
        assert_eq!(epic(d.path(), Path::new("C:\\Epic\\carsales\\r.exe")), None);
    }

    #[test]
    fn knows_when_a_process_ended() {
        assert!(Game::of(std::process::id()).is_running());
        let mut child = std::process::Command::new("cmd").args(["/c", "exit"]).spawn().unwrap();
        child.wait().unwrap();
        assert!(!Game::of(child.id()).is_running());
    }
}
