//! Finds the game being played: the window in front, when it covers its whole screen.
//! It only asks Windows about windows, never the game itself, so anti-cheat has nothing to see.

// From Crust, https://github.com/kleo6647/Crust, changed to fit Decant.
// MIT License, Copyright (c) 2026 kleo6647. The full licence is in THIRD_PARTY.md.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant, SystemTime};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, HMONITOR, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow};
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, PWSTR};

/// Apps that can cover the whole screen without being a game, by file name.
const NOT_GAMES: &[&str] = &[
    "applicationframehost", "brave", "capcut", "chrome", "claude", "code", "discord", "explorer", "firefox", "lockapp",
    "mpc-hc64", "msedge", "mstsc", "nvidia app", "nvidia overlay", "obs64", "opera", "photos", "powerpnt", "searchhost",
    "shellexperiencehost", "snippingtool", "spotify", "startmenuexperiencehost", "textinputhost", "vivaldi", "vlc", "zen",
];

/// What somebody said themselves about a program: it is a game, or it isn't. That counts for more than anything worked out here.
#[derive(Default)]
struct Rules { allow: Vec<String>, ignore: Vec<String> }
static RULES: RwLock<Rules> = RwLock::new(Rules { allow: vec![], ignore: vec![] });
/// The same way `file_name` says it: lowercase, without the folder and `.exe`.
fn plain(name: &str) -> String { let n = name.trim().rsplit(['\\', '/']).next().unwrap_or_default().to_lowercase(); n.strip_suffix(".exe").map(String::from).unwrap_or(n) }
pub fn set_rules(allow: &[String], ignore: &[String]) {
    let clean = |l: &[String]| l.iter().map(|n| plain(n)).filter(|n| !n.is_empty()).collect();
    *RULES.write().unwrap_or_else(|p| p.into_inner()) = Rules { allow: clean(allow), ignore: clean(ignore) };
}
/// Whether it's a game, if somebody said so.
fn told(name: &str) -> Option<bool> { RULES.read().unwrap_or_else(|p| p.into_inner()).told(name) }
impl Rules { fn told(&self, name: &str) -> Option<bool> { if self.ignore.iter().any(|n| n == name) { Some(false) } else { self.allow.iter().any(|n| n == name).then_some(true) } } }
/// Whether a program that covers the screen is a game.
fn is_game(name: &str) -> bool { told(name).unwrap_or_else(|| !NOT_GAMES.contains(&name)) }

#[derive(Clone, Copy)]
pub struct Game {
    window: HWND,
    pub process: u32,
}

/// The game in front, if there is one.
pub fn current() -> Option<Game> {
    unsafe {
        let window = GetForegroundWindow();
        if window.is_invalid() {
            return None;
        }
        let covers = covers_screen(window);
        if !covers && RULES.read().unwrap_or_else(|p| p.into_inner()).allow.is_empty() {
            return None;
        }
        let mut process = 0;
        GetWindowThreadProcessId(window, Some(&mut process));
        // Without a file name it can't be told apart from an app of Windows itself.
        let name = file_name(process)?;
        (process != GetCurrentProcessId() && if covers { is_game(&name) } else { told(&name) == Some(true) }).then_some(Game { window, process })
    }
}

/// What's being played, for naming clips: the game in front, also in a window if it's known to be one, or else one behind Decant.
/// With it comes its program, if that may be known.
pub fn playing() -> Option<(String, Option<PathBuf>)> { front().or_else(|| { let g = covering()?.0; Some((g.name()?, path(g.process))) }) }
/// Whether the keyboard is a game's now.
pub fn in_front() -> bool { current().is_some() || front().is_some() }
fn front() -> Option<(String, Option<PathBuf>)> {
    if let Some(found) = current().and_then(|g| Some((g.name()?, path(g.process)))) { return Some(found); }
    let window = unsafe { GetForegroundWindow() };
    let mut process = 0;
    unsafe { GetWindowThreadProcessId(window, Some(&mut process)) };
    let front = (!window.is_invalid()).then(|| Game { window, process });
    front.and_then(|g| { let exe = path(g.process)?; Some((clean(&chosen(&exe, &g.title())?)?, Some(exe))) })
}

/// The game someone's playing now, also in a window if it's known to be one.
pub fn heard() -> Option<Game> {
    current().or_else(|| {
        let window = unsafe { GetForegroundWindow() };
        let mut process = 0;
        unsafe { GetWindowThreadProcessId(window, Some(&mut process)) };
        Some(Game { window, process }).filter(|g| !window.is_invalid() && path(g.process).is_some_and(|exe| chosen(&exe, &g.title()).is_some()))
    })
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
            if process == GetCurrentProcessId() || file_name(process).is_none_or(|n| !is_game(&n)) { return true.into() }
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

/// The game somebody has open, also while another window is in front. For showing, not for deciding what's recorded.
pub fn around() -> Option<(String, Option<PathBuf>)> {
    playing().or_else(|| super::windows().iter().find_map(|w| { let exe = path(w.process)?; Some((clean(&chosen(&exe, &w.title)?)?, Some(exe))) }))
}

/// A program by its file name. Of several with the same one, it's the one that started the others: what a browser plays comes from
/// one of its helpers, and Windows gives the sound of a program together with everything it started.
pub fn running(name: &str) -> Option<Game> {
    let name = plain(name);
    let all = unsafe {
        let list = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).ok()?;
        let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let (mut all, mut more) = (vec![], Process32FirstW(list, &mut e).is_ok());
        while more {
            let end = e.szExeFile.iter().position(|c| *c == 0).unwrap_or(e.szExeFile.len());
            if plain(&String::from_utf16_lossy(&e.szExeFile[..end])) == name { all.push((e.th32ProcessID, e.th32ParentProcessID)); }
            more = Process32NextW(list, &mut e).is_ok();
        }
        let _ = CloseHandle(list);
        all
    };
    let first: Vec<u32> = all.iter().filter(|(_, parent)| !all.iter().any(|(id, _)| id == parent)).map(|(id, _)| *id).collect();
    let process = if first.len() > 1 { super::windows().iter().map(|w| w.process).find(|p| first.contains(p)) } else { None }.or(first.first().copied())?;
    Some(Game { window: HWND::default(), process })
}
/// What a program calls itself, such as "Google Chrome".
pub fn friendly(exe: &Path) -> Option<String> {
    use windows::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW};
    use windows::core::{w, HSTRING};
    let file = HSTRING::from(exe.as_os_str());
    unsafe {
        let mut data = vec![0u8; GetFileVersionInfoSizeW(&file, None) as usize];
        if data.is_empty() { return None }
        GetFileVersionInfoW(&file, None, data.len() as u32, data.as_mut_ptr().cast()).ok()?;
        let (mut at, mut long) = (std::ptr::null_mut(), 0);
        if !VerQueryValueW(data.as_ptr().cast(), w!("\\VarFileInfo\\Translation"), &mut at, &mut long).as_bool() || long < 4 { return None }
        let tongue = std::ptr::read_unaligned(at.cast::<[u16; 2]>());
        let key = HSTRING::from(format!("\\StringFileInfo\\{:04x}{:04x}\\FileDescription", tongue[0], tongue[1]));
        if !VerQueryValueW(data.as_ptr().cast(), &key, &mut at, &mut long).as_bool() || long < 2 { return None }
        let text = String::from_utf16_lossy(std::slice::from_raw_parts(at.cast::<u16>(), long as usize));
        let text = text.trim_end_matches('\0').trim().to_string();
        (!text.is_empty() && text.chars().count() <= 60).then_some(text)
    }
}

/// Lowercase, without the folder and `.exe`.
pub unsafe fn file_name(process: u32) -> Option<String> { Some(path(process)?.file_stem()?.to_string_lossy().to_lowercase()) }
pub fn path(process: u32) -> Option<PathBuf> {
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

pub fn known(exe: &Path) -> Option<&'static str> {
    let file = exe.file_stem()?.to_string_lossy().to_lowercase();
    KNOWN.iter().find(|(f, _)| *f == file).map(|k| k.1)
}

/// The name of a game in a window: one somebody chose, or one that's known to be a game.
fn chosen(exe: &Path, title: &str) -> Option<String> {
    let file = exe.file_stem()?.to_string_lossy().to_lowercase();
    match told(&file) { Some(false) => None, Some(true) => listed(exe, title).or_else(|| friendly(exe)).or_else(|| Some(title.to_string())), None => listed(exe, title) }
}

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
    if let Some(name) = known(exe) { return Some(name.into()); }
    // The Java version runs in Java itself.
    if ["javaw", "java"].contains(&&*file) && title.starts_with("Minecraft") { return Some("Minecraft".into()); }
    epic(&epic_folder()?, exe)
}
/// Steam keeps a small file about every installed game, with its name, its folder and its number.
fn steam_list(library: &Path) -> impl Iterator<Item = (String, String, String)> {
    std::fs::read_dir(library).into_iter().flatten().flatten().filter(|f| f.path().extension().is_some_and(|e| e == "acf")).filter_map(|f| {
        let text = std::fs::read_to_string(f.path()).ok()?;
        let value = |key: &str| text.lines().find_map(|l| quoted(l, key));
        Some((value("name")?, value("installdir")?, value("appid").unwrap_or_default()))
    })
}
/// Names and folders from a shop's own files. They're asked for at every press of a shortcut, so they're kept in memory.
type List = Arc<Vec<(String, String)>>;
struct Listed { looked: Instant, changed: Option<SystemTime>, list: List }
/// For this long the drive isn't touched at all. After that, one look at the folder's date says whether there's anything new in it.
const FRESH: Duration = Duration::from_secs(60);
fn kept(folder: &Path, fresh: Duration, read: impl FnOnce() -> Vec<(String, String)>) -> List {
    static LISTS: Mutex<Option<HashMap<PathBuf, Listed>>> = Mutex::new(None);
    let mut all = super::lock(&LISTS);
    let all = all.get_or_insert_default();
    if let Some(l) = all.get(folder).filter(|l| l.looked.elapsed() < fresh) { return l.list.clone() }
    let changed = std::fs::metadata(folder).and_then(|m| m.modified()).ok();
    let list = match all.get(folder) { Some(l) if l.changed == changed => l.list.clone(), _ => Arc::new(read()) };
    all.insert(folder.into(), Listed { looked: Instant::now(), changed, list: list.clone() });
    list
}
/// The value in a line such as `"name"  "Terraria"`.
fn quoted(line: &str, key: &str) -> Option<String> { let mut q = line.split('"'); (q.nth(1)? == key).then(|| q.nth(1).map(String::from))? }
fn steam(library: &Path, game: &str) -> Option<String> {
    let all = kept(library, FRESH, || steam_list(library).map(|(name, folder, _)| (name, folder)).collect());
    all.iter().find(|(_, folder)| folder.eq_ignore_ascii_case(game)).map(|g| g.0.clone())
}
pub fn steam_home() -> Option<PathBuf> {
    winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER).open_subkey("Software\\Valve\\Steam").ok()?.get_value::<String, _>("SteamPath").ok().map(PathBuf::from)
}
/// Every game Steam has installed on any drive: its name, folder and number.
pub fn steam_games() -> Vec<(String, PathBuf, String)> {
    let Some(home) = steam_home() else { return vec![] };
    let text = std::fs::read_to_string(home.join("steamapps/libraryfolders.vdf")).unwrap_or_default();
    let mut libraries: Vec<PathBuf> = text.lines().filter_map(|l| quoted(l, "path")).map(|p| p.replace("\\\\", "\\").into()).collect();
    if libraries.is_empty() { libraries.push(home); }
    libraries.iter().map(|l| l.join("steamapps")).flat_map(|l| steam_list(&l).map(|(name, folder, id)| (name, l.join("common").join(folder), id)).collect::<Vec<_>>()).collect()
}

fn epic_folder() -> Option<PathBuf> { Some(PathBuf::from(std::env::var_os("ProgramData")?).join("Epic/EpicGamesLauncher/Data/Manifests")) }
/// Every game from Epic: its name, its folder and the program in it that starts it.
pub fn epic_games() -> Vec<(String, PathBuf, String)> { epic_folder().map(|f| epic_list(&f).collect()).unwrap_or_default() }
fn epic_list(folder: &Path) -> impl Iterator<Item = (String, PathBuf, String)> {
    std::fs::read_dir(folder).into_iter().flatten().flatten().filter(|f| f.path().extension().is_some_and(|e| e == "item")).filter_map(|f| {
        let about: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(f.path()).ok()?).ok()?;
        let text = |key: &str| about[key].as_str().map(String::from);
        Some((text("DisplayName")?, text("InstallLocation")?.replace('/', "\\").into(), text("LaunchExecutable").unwrap_or_default()))
    })
}
fn epic(folder: &Path, exe: &Path) -> Option<String> {
    let exe = exe.to_string_lossy().replace('/', "\\").to_lowercase();
    let all = kept(folder, FRESH, || epic_list(folder).map(|(name, place, _)| (name, place.to_string_lossy().to_lowercase())).collect());
    all.iter().find(|(_, place)| place.len() > 3 && exe.starts_with(&format!("{}\\", place.trim_end_matches('\\')))).map(|g| g.0.clone())
}

pub fn clean(title: &str) -> Option<String> {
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
    fn a_shops_list_is_read_again_only_when_it_changed() {
        let d = tempfile::tempdir().unwrap();
        let reads = std::cell::Cell::new(0);
        let ask = |fresh| kept(d.path(), fresh, || { reads.set(reads.get() + 1); vec![("Game".into(), reads.get().to_string())] })[0].1.clone();
        let date = |s| std::fs::File::options().write(true).custom_flags(0x0200_0000).open(d.path()).unwrap().set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(s)).unwrap();
        use std::os::windows::fs::OpenOptionsExt;
        date(1_000_000);
        for _ in 0..50 { assert_eq!(ask(FRESH), "1"); }
        date(2_000_000);
        assert_eq!(ask(FRESH), "1", "not looked at yet");
        assert_eq!(ask(Duration::ZERO), "2");
        assert_eq!(ask(Duration::ZERO), "2", "looked at, but nothing's new");
    }

    #[test]
    fn what_somebody_says_counts_more() {
        let r = Rules { allow: vec!["vlc".into(), "both".into()], ignore: vec![plain(" C:\\Games\\Launcher.EXE "), "both".into()] };
        assert_eq!(["vlc", "launcher", "both", "chrome"].map(|n| r.told(n)), [Some(true), Some(false), Some(false), None]);
        assert!(!is_game("chrome") && is_game("some game"));
    }

    #[test]
    fn a_program_is_found_by_its_name() {
        let own = std::env::current_exe().unwrap();
        let found = running(&own.file_name().unwrap().to_string_lossy()).unwrap();
        assert!(found.is_running());
        assert!(running("no such program").is_none());
        assert!(friendly(Path::new(r"C:\Windows\explorer.exe")).is_some_and(|n| !n.contains('\0')) && friendly(Path::new("nowhere.exe")).is_none());
    }

    #[test]
    fn knows_when_a_process_ended() {
        assert!(Game::of(std::process::id()).is_running());
        let mut child = std::process::Command::new("cmd").args(["/c", "exit"]).spawn().unwrap();
        child.wait().unwrap();
        assert!(!Game::of(child.id()).is_running());
    }
}
