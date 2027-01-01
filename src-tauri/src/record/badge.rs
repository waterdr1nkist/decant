//! Each game's own icon, shown beside its name. It comes from the game's files on this PC, and nothing is fetched.
//! A copy is kept, so clips still have it after the game is uninstalled.

use super::game::{clean, epic_games, known, steam_games};
use image::DynamicImage;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};
use windows::core::{BOOL, HSTRING, PCWSTR};
use windows::Win32::Foundation::{FreeLibrary, HMODULE};
use windows::Win32::Storage::FileSystem::GetDriveTypeW;
use windows::Win32::System::LibraryLoader::*;
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
use winreg::RegKey;

const SIZE: u32 = 96;
/// A disk that stays in the PC.
const DRIVE_FIXED: u32 = 3;
static HOME: OnceLock<PathBuf> = OnceLock::new();
pub fn keep_in(folder: PathBuf) { let _ = HOME.set(folder); }
fn place(game: &str) -> Option<PathBuf> { Some(HOME.get()?.join(format!("{}.png", clean(game)?))) }

/// Games no icon was found for, and when. Looking goes through every game and program on the PC, so it isn't done again right away.
static MISSING: Mutex<Option<HashMap<PathBuf, Instant>>> = Mutex::new(None);
/// How long that stands. The game may have been installed since.
const MISSED: Duration = Duration::from_secs(600);
fn is_missing(at: &Path) -> bool { super::lock(&MISSING).as_ref().and_then(|m| m.get(at)).is_some_and(|t| t.elapsed() < MISSED) }
fn miss(at: &Path, yes: bool) {
    let mut all = super::lock(&MISSING);
    let all = all.get_or_insert_default();
    if yes { all.insert(at.into(), Instant::now()); } else { all.remove(at); }
}

/// Keeps the icon of a game that's running, unless there is one already.
pub fn remember(game: &str, exe: &Path) {
    let Some(to) = place(game).filter(|p| !p.exists()) else { return };
    let found = of_program(exe).or_else(|| if is_missing(&to) { None } else { find(game) });
    miss(&to, found.is_none());
    if let Some(i) = found { keep(&i, &to); }
}
/// The icon of a game by its name, as a PNG.
pub fn of(game: &str) -> Option<Vec<u8>> {
    let to = place(game)?;
    let had = std::fs::read(&to).ok();
    // 0.7 kept Unreal's logo as if it were the game's.
    if had.as_ref().is_some_and(|b| image::load_from_memory(b).is_ok_and(|i| !stock(&i))) { return had }
    if had.is_none() && is_missing(&to) { return None }
    let Some(found) = find(game) else { let _ = std::fs::remove_file(&to); miss(&to, true); return None };
    miss(&to, false);
    keep(&found, &to);
    std::fs::read(to).ok()
}
fn keep(icon: &DynamicImage, to: &Path) {
    let small = if icon.width().max(icon.height()) > SIZE { icon.resize(SIZE, SIZE, image::imageops::FilterType::Lanczos3) } else { icon.clone() };
    if let Some(folder) = to.parent() { let _ = std::fs::create_dir_all(folder); }
    // Written beside it and swapped in, so nobody ever reads half a picture.
    let part = to.with_extension("part");
    if small.to_rgba8().save_with_format(&part, image::ImageFormat::Png).is_ok() { let _ = std::fs::rename(&part, to); }
}

/// What a game made with Unreal shows until its makers give it an icon: the engine's logo. It says nothing about which game it is.
/// This is how bright each part of it is, in 8 rows of 8.
const UNREAL: [u8; 64] = [
    0, 10, 51, 49, 49, 51, 10, 0, 10, 41, 28, 25, 2, 24, 44, 10, 51, 28, 171, 84, 88, 108, 8, 51, 49, 32, 161, 124, 149, 102, 0, 49,
    49, 2, 124, 130, 154, 117, 15, 49, 51, 8, 135, 215, 204, 170, 31, 51, 10, 41, 33, 91, 51, 30, 41, 10, 0, 10, 51, 49, 49, 51, 10, 0,
];
fn stock(i: &DynamicImage) -> bool {
    let small = i.resize_exact(8, 8, image::imageops::FilterType::Triangle).to_rgba8();
    let light = |p: &image::Rgba<u8>| (p[0] as u32 * 299 + p[1] as u32 * 587 + p[2] as u32 * 114) / 1000 * p[3] as u32 / 255;
    small.pixels().zip(UNREAL).map(|(p, u)| light(p).abs_diff(u as u32)).sum::<u32>() / 64 < 6
}

/// Folders that hold many games, or anything at all. Looking through one could find another game's icon, and takes forever.
fn is_shelf(folder: &Path) -> bool {
    const SHELVES: &[&str] = &["common", "steamapps", "xboxgames", "games", "my games", "epic games", "epicgames", "gog games", "gog galaxy", "ea games", "origin games", "riot games", "ubisoft", "ubisoft game launcher",
        "program files", "program files (x86)", "programs", "windowsapps", "modifiablewindowsapps", "desktop", "downloads", "documents", "users"];
    folder.parent().is_none() || folder.file_name().is_none_or(|n| SHELVES.contains(&&*n.to_string_lossy().to_lowercase()))
}
/// The folder of an Unreal game, from its program. That's in Game\Binaries\Win64, or in Game\Project\Binaries\Win64 beside a small one that starts it.
fn unreal(exe: &Path) -> Option<&Path> {
    let (project, above) = (exe.ancestors().nth(3)?, exe.ancestors().nth(4));
    let Some(above) = above.filter(|a| !is_shelf(a)) else { return Some(project).filter(|p| !is_shelf(p)) };
    // On a shelf, every folder is one game. Anywhere else, what Unreal puts at the top of a game tells.
    let top = || above.join("Engine").is_dir() || std::fs::read_dir(above).into_iter().flatten().flatten().any(|f| f.path().extension().is_some_and(|e| e.eq_ignore_ascii_case("exe")));
    Some(if above.parent().is_some_and(is_shelf) || top() { above } else { project })
}

/// From the program that's running. Java's own icon says nothing about the game.
fn of_program(exe: &Path) -> Option<DynamicImage> {
    let name = exe.file_stem()?.to_string_lossy().to_lowercase();
    if ["java", "javaw"].contains(&&*name) { return None }
    // Unreal games run from a second program deep inside, which often has Unreal's own icon.
    let inner = name.ends_with("-shipping").then(|| unreal(exe)).flatten().and_then(|root| best(root, &name[..name.find('-').unwrap_or(0)]));
    inner.or_else(|| from_file(exe)).or_else(|| exe.ancestors().skip(1).take(3).find_map(package))
}

/// Looks for an installed game of this name.
fn find(game: &str) -> Option<DynamicImage> {
    let game = clean(game)?;
    let same = |name: &str| clean(name).is_some_and(|n| n.eq_ignore_ascii_case(&game));
    for (name, folder, id) in steam_games() {
        if same(&name) { return checked(&folder, &name, steam_art(&id)) }
    }
    for (name, folder, exe) in epic_games() {
        if same(&name) { return from_file(&folder.join(exe)).or_else(|| best(&folder, &name)) }
    }
    // Only drives in this PC. One on a network that isn't there can take half a minute to say so.
    for drive in ('C'..='Z').filter(|d| unsafe { GetDriveTypeW(&HSTRING::from(format!("{d}:\\"))) } == DRIVE_FIXED) {
        let folder = PathBuf::from(format!("{drive}:\\XboxGames\\{game}\\Content"));
        if folder.is_dir() { return package(&folder).or_else(|| best(&folder, &game)) }
    }
    uninstall(&game)
}

/// What Windows lists under installed apps. "Roblox Player for Sam" is Roblox too.
fn uninstall(game: &str) -> Option<DynamicImage> {
    let (game, longer) = (game.to_lowercase(), format!("{} ", game.to_lowercase()));
    let mut near = None;
    for (hive, key) in [(HKEY_CURRENT_USER, ""), (HKEY_LOCAL_MACHINE, ""), (HKEY_LOCAL_MACHINE, "WOW6432Node\\")] {
        let Ok(all) = RegKey::predef(hive).open_subkey(format!("Software\\{key}Microsoft\\Windows\\CurrentVersion\\Uninstall")) else { continue };
        for app in all.enum_keys().flatten().filter_map(|k| all.open_subkey(k).ok()) {
            let name = app.get_value::<String, _>("DisplayName").ok().and_then(|n| clean(&n)).unwrap_or_default().to_lowercase();
            if name != game && (near.is_some() || !name.starts_with(&longer)) { continue }
            let Ok(icon) = app.get_value::<String, _>("DisplayIcon") else { continue };
            // "C:\Game\game.exe",0
            let icon = icon.rsplit_once(',').filter(|(_, n)| n.trim().parse::<i32>().is_ok()).map_or(icon.as_str(), |(p, _)| p).trim().trim_matches('"').to_string();
            let Some(i) = from_file(Path::new(&icon)) else { continue };
            if name == game { return Some(i) }
            near = Some(i);
        }
    }
    near
}

/// The icon of whichever program in a game's folder is the game itself: named like it, near the top, and large.
fn best(folder: &Path, game: &str) -> Option<DynamicImage> { programs(folder, game)?.iter().find_map(|(_, p)| from_file(p)) }

/// The same, checked against a small picture that's known to be right. A program that isn't named like the game and doesn't look like
/// it either is some tool that came with it, and then the small one is better.
fn checked(folder: &Path, game: &str, art: Option<DynamicImage>) -> Option<DynamicImage> {
    let Some(art) = art else { return best(folder, game) };
    let mut all: Vec<_> = programs(folder, game)?.iter().filter_map(|(like, p)| from_file(p).map(|i| (apart(&i, &art), *like, i))).collect();
    let near = (0..all.len()).min_by_key(|n| all[*n].0).filter(|n| all[*n].0 < ALIKE).or_else(|| all.iter().position(|(_, like, _)| *like < 2));
    Some(near.map_or(art, |n| all.swap_remove(n).2))
}
const ALIKE: u32 = 45;
/// How different two pictures are, from 0 to 255, at the size of the smallest details that count. Steam puts what's see-through on black.
fn apart(a: &DynamicImage, b: &DynamicImage) -> u32 {
    let small = |i: &DynamicImage| i.resize_exact(12, 12, image::imageops::FilterType::Triangle).to_rgba8();
    let sum: u32 = small(a).pixels().zip(small(b).pixels()).map(|(p, q)| (0..3).map(|c| (p[c] as u32 * p[3] as u32 / 255).abs_diff(q[c] as u32 * q[3] as u32 / 255)).sum::<u32>()).sum();
    sum / (12 * 12 * 3)
}

/// Programs in a folder, the likeliest to be the game first. 0 is named like it, 1 nearly, and 2 not at all.
fn programs(folder: &Path, game: &str) -> Option<Vec<(u8, PathBuf)>> {
    let plain = |s: &str| s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect::<String>();
    let (game, own) = (plain(game), plain(&folder.file_name()?.to_string_lossy()));
    let (mut found, mut left, mut seen) = (vec![], vec![(folder.to_path_buf(), 0)], 0);
    while let Some((dir, deep)) = left.pop() {
        for f in std::fs::read_dir(&dir).ok().into_iter().flatten().flatten() {
            seen += 1;
            if seen > 20_000 { break }
            let (path, Ok(kind)) = (f.path(), f.file_type()) else { continue };
            if kind.is_dir() { if deep < 4 { left.push((path, deep + 1)); } continue }
            if path.extension().is_none_or(|e| !e.eq_ignore_ascii_case("exe")) { continue }
            let name = plain(&path.file_stem().unwrap_or_default().to_string_lossy());
            if ["crash", "setup", "redist", "unins", "install", "dotnet", "webhelper", "cefprocess", "anticheat", "battleye"].iter().any(|b| name.contains(b)) { continue }
            let like = if name == game || name == own || known(&path).is_some_and(|k| plain(k) == game) { 0 } else if !name.is_empty() && [&game, &own].iter().any(|g| !g.is_empty() && (name.contains(*g) || g.contains(&name))) { 1 } else { 2 };
            found.push(((like, deep, u64::MAX - f.metadata().map_or(0, |m| m.len())), path));
        }
    }
    found.sort();
    Some(found.into_iter().take(8).map(|((like, ..), p)| (like, p)).collect())
}

/// Steam's own small picture of a game, which is always right but never sharp.
fn steam_art(id: &str) -> Option<DynamicImage> {
    let cache = super::game::steam_home()?.join("appcache/librarycache");
    let hashed = |p: &PathBuf| p.extension().is_some_and(|e| e == "jpg") && p.file_stem().is_some_and(|s| s.len() == 40);
    let inside = std::fs::read_dir(cache.join(id)).into_iter().flatten().flatten().map(|f| f.path()).filter(hashed);
    inside.chain([cache.join(format!("{id}_icon.jpg"))]).find_map(|p| from_file(&p))
}

/// An app from the Microsoft Store has its icon as a picture, which its manifest names.
fn package(folder: &Path) -> Option<DynamicImage> {
    let text = ["MicrosoftGame.config", "AppxManifest.xml"].iter().find_map(|n| std::fs::read_to_string(folder.join(n)).ok())?;
    let named = ["Square150x150Logo=\"", "Square480x480Logo=\"", "Square44x44Logo=\"", "StoreLogo=\"", "<Logo>"].iter().filter_map(|k| text.split(k).nth(1)?.split(['"', '<']).next());
    named.map(|n| folder.join(n)).find_map(|logo| {
        // Logo.png is there as Logo.scale-200.png and so on.
        let (stem, dir) = (logo.file_stem()?.to_string_lossy().to_lowercase(), logo.parent()?);
        let mut all: Vec<_> = std::fs::read_dir(dir).ok()?.flatten().filter(|f| {
            let n = f.file_name().to_string_lossy().to_lowercase();
            n.ends_with(".png") && !n.contains("contrast") && n.strip_prefix(&stem).is_some_and(|r| r.starts_with('.'))
        }).map(|f| (f.metadata().map_or(0, |m| m.len()), f.path())).collect();
        all.sort();
        all.into_iter().rev().find_map(|(_, p)| image::open(p).ok())
    })
}

fn from_file(path: &Path) -> Option<DynamicImage> {
    match path.extension()?.to_string_lossy().to_lowercase().as_str() {
        "exe" | "dll" => unsafe { from_resources(path) }.filter(|i| !stock(i)),
        "ico" | "png" | "jpg" => image::load_from_memory(&std::fs::read(path).ok()?).ok(),
        _ => None,
    }
}

const ICON: PCWSTR = PCWSTR(3 as _);
const ICON_GROUP: PCWSTR = PCWSTR(14 as _);
/// The first icon in a program, which is the one Windows shows, at the largest size there is. The file is only read, never run.
unsafe fn from_resources(path: &Path) -> Option<DynamicImage> {
    unsafe extern "system" fn first(module: HMODULE, _: PCWSTR, name: PCWSTR, found: isize) -> BOOL {
        unsafe { *(found as *mut Option<DynamicImage>) = largest(module, name); }
        false.into()
    }
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    unsafe {
        let module = LoadLibraryExW(PCWSTR(wide.as_ptr()), None, LOAD_LIBRARY_AS_DATAFILE | LOAD_LIBRARY_AS_IMAGE_RESOURCE).ok()?;
        let mut found: Option<DynamicImage> = None;
        // Stopping after the first counts as a failure.
        let _ = EnumResourceNamesW(Some(module), ICON_GROUP, Some(first), &raw mut found as isize);
        let _ = FreeLibrary(module);
        found
    }
}
unsafe fn resource<'a>(module: HMODULE, name: PCWSTR, kind: PCWSTR) -> Option<&'a [u8]> {
    unsafe {
        let at = FindResourceW(Some(module), name, kind);
        if at.is_invalid() { return None }
        let (size, data) = (SizeofResource(Some(module), at), LockResource(LoadResource(Some(module), at).ok()?));
        (!data.is_null() && size > 0).then(|| std::slice::from_raw_parts(data as *const u8, size as usize))
    }
}
unsafe fn largest(module: HMODULE, group: PCWSTR) -> Option<DynamicImage> {
    let list = unsafe { resource(module, group, ICON_GROUP) }?;
    // Each is 14 bytes: width, height, colours, nothing, planes, bits, size and number. A width of 0 stands for 256.
    let mut sizes: Vec<&[u8]> = list.get(6..)?.chunks_exact(14).collect();
    sizes.sort_by_key(|e| std::cmp::Reverse((if e[0] == 0 { 256 } else { e[0] as u32 }, u16::from_le_bytes([e[6], e[7]]))));
    sizes.into_iter().find_map(|e| {
        let data = unsafe { resource(module, PCWSTR(u16::from_le_bytes([e[12], e[13]]) as usize as _), ICON) }?;
        if data.starts_with(b"\x89PNG") { return image::load_from_memory(data).ok() }
        // Put back in a file of its own, which is what it was made from.
        let file = [&[0, 0, 1, 0, 1, 0][..], &e[..8], &(data.len() as u32).to_le_bytes(), &22u32.to_le_bytes(), data].concat();
        image::load_from_memory_with_format(&file, image::ImageFormat::Ico).ok()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_has_an_icon() {
        // Every Windows has this one.
        let i = from_file(Path::new(r"C:\Windows\regedit.exe")).unwrap();
        assert!(i.width() >= 32 && i.width() == i.height());
        assert!(i.to_rgba8().pixels().any(|p| p[3] == 0) && i.to_rgba8().pixels().any(|p| p[3] == 255));
        assert!(from_file(Path::new(r"C:\Windows\nothing.exe")).is_none());
        assert!(of_program(Path::new(r"C:\jre\bin\javaw.exe")).is_none());
    }
    #[test]
    fn the_game_is_told_from_the_programs_around_it() {
        let d = tempfile::tempdir().unwrap();
        let root = d.path().join("Sea Game");
        std::fs::create_dir_all(root.join("bin/tools")).unwrap();
        let put = |from: &str, to: &str| std::fs::copy(from, root.join(to)).unwrap();
        put(r"C:\Windows\explorer.exe", "UnityCrashHandler64.exe");
        put(r"C:\Windows\explorer.exe", "bin/tools/editor.exe");
        put(r"C:\Windows\regedit.exe", "bin/seagame.exe");
        assert_eq!(best(&root, "Sea Game: Deluxe").unwrap().as_bytes(), from_file(Path::new(r"C:\Windows\regedit.exe")).unwrap().as_bytes());
    }
    #[test]
    fn an_unreal_game_ends_at_its_own_folder() {
        let of = |p: &str| unreal(Path::new(p)).map(|r| r.to_string_lossy().into_owned());
        for (exe, root) in [
            (r"C:\Games\MyGame\Binaries\Win64\MyGame-Win64-Shipping.exe", r"C:\Games\MyGame"),
            (r"C:\Games\MyGame\Proj\Binaries\Win64\Proj-Win64-Shipping.exe", r"C:\Games\MyGame"),
            (r"D:\SteamLibrary\steamapps\common\My Game\Binaries\Win64\a-Win64-Shipping.exe", r"D:\SteamLibrary\steamapps\common\My Game"),
            (r"D:\SteamLibrary\steamapps\common\My Game\Proj\Binaries\Win64\a-Win64-Shipping.exe", r"D:\SteamLibrary\steamapps\common\My Game"),
            (r"E:\MyGame\Binaries\Win64\MyGame-Win64-Shipping.exe", r"E:\MyGame"),
            (r"C:\XboxGames\MyGame\Binaries\WinGDK\a-WinGDK-Shipping.exe", r"C:\XboxGames\MyGame"),
            // Nothing there says which it is, so it's the smaller one.
            (r"E:\Stuff\Old\MyGame\Binaries\Win64\MyGame-Win64-Shipping.exe", r"E:\Stuff\Old\MyGame"),
        ] { assert_eq!(of(exe).as_deref(), Some(root), "{exe}"); }
        for none in [r"C:\Games\Binaries\Win64\a-Win64-Shipping.exe", r"C:\Binaries\Win64\a-Win64-Shipping.exe", r"C:\a-Win64-Shipping.exe"] { assert_eq!(of(none), None, "{none}"); }
        // Kept somewhere of one's own, it's told by what's at the top of it.
        let d = tempfile::tempdir().unwrap();
        let game = d.path().join("mine/My Game");
        std::fs::create_dir_all(game.join("Engine")).unwrap();
        assert_eq!(unreal(&game.join("Proj/Binaries/Win64/Proj-Win64-Shipping.exe")), Some(&*game));
    }
    #[test]
    fn a_game_without_an_icon_is_looked_for_once() {
        home();
        let at = place("Never Heard Of It").unwrap();
        assert!(of("Never Heard Of It").is_none() && is_missing(&at));
        let t = Instant::now();
        for _ in 0..100 { assert!(of("never heard of it").is_none()); }
        assert!(t.elapsed() < Duration::from_millis(500), "{:?}", t.elapsed());
        // Playing it is what brings one.
        remember("Never Heard Of It", Path::new(r"C:\Windows\regedit.exe"));
        assert!(!is_missing(&at) && of("Never Heard Of It").is_some());
        let _ = std::fs::remove_file(at);
    }
    fn home() { HOME.get_or_init(|| std::env::var_os("DECANT_ICONS").map_or_else(|| tempfile::tempdir().unwrap().keep(), PathBuf::from)); }
    #[test]
    fn an_icon_is_kept_for_when_the_game_is_gone() {
        home();
        assert!(of("Gone Game").is_none());
        remember("Gone Game", Path::new(r"C:\Windows\regedit.exe"));
        let first = of("Gone Game").unwrap();
        // The first one stays, whatever runs later under the same name.
        remember("Gone Game", Path::new(r"C:\Windows\explorer.exe"));
        assert_eq!(of("gone game:").unwrap(), first);
        assert!(image::load_from_memory(&first).unwrap().width() <= SIZE);
        let _ = std::fs::remove_file(place("Gone Game").unwrap());
    }
    /// Draws the icon of every game on this PC, to look at.
    #[test]
    #[ignore]
    fn every_game_here_has_an_icon() {
        home();
        let extra = ["Roblox", "VALORANT", "Minecraft", "League of Legends", "Fortnite", "Nothing Like This"].map(String::from);
        for game in steam_games().into_iter().map(|g| g.0).chain(epic_games().into_iter().map(|g| g.0)).chain(extra) {
            let t = std::time::Instant::now();
            let size = of(&game).and_then(|b| image::load_from_memory(&b).ok()).map(|i| i.width());
            let near = steam_games().into_iter().find(|g| g.0 == game).and_then(|(n, f, id)| { let art = steam_art(&id)?; programs(&f, &n)?.iter().filter_map(|(_, p)| Some((apart(&from_file(p)?, &art), p.file_name()?.to_owned()))).min() });
            println!("{game}: {size:?} in {:?}, {near:?}", t.elapsed());
        }
    }
    #[test]
    fn the_icon_every_unreal_game_starts_with_is_known() {
        // Its own signature as a picture, and then one that's a little brighter, and one that's different.
        let of = |k: f32| DynamicImage::from(image::RgbaImage::from_fn(8, 8, |x, y| { let v = (UNREAL[(y * 8 + x) as usize] as f32 * k) as u8; image::Rgba([v, v, v, 255]) }));
        assert!(stock(&of(1.0)) && stock(&of(1.04)));
        assert!(!stock(&of(1.6)) && !stock(&of(0.0)));
    }
}
