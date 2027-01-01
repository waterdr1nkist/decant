//! Decant in the rest of Windows 11: the list you get by right-clicking its button on the taskbar, "Open with", and "Send to".
//! None of it needs administrator rights or a signed package. Everything belongs to this user, and goes when Decant does.

use crate::icon;
use crate::proc::Res;
use crate::words::say;
use crate::{formats, rename};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use windows::core::{Interface, GUID, HSTRING, PCWSTR};
use windows::Win32::Foundation::PROPERTYKEY;
use windows::Win32::System::Com::{CoCreateInstance, IPersistFile, CLSCTX_INPROC_SERVER};
use windows::Win32::UI::Shell::Common::{IObjectArray, IObjectCollection};
use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;
use windows::Win32::UI::Shell::{DestinationList, EnumerableObjectCollection, ICustomDestinationList, IShellLinkW, ShellLink};
use winreg::RegKey;

// ---- the list on the taskbar

/// What can be done from it. They start Decant with these words, and the one that's running hears of it.
pub const TASKS: [(&str, &str); 4] = [("Save clip", "--save-clip"), ("Start recording", "--record"), ("Open Clips", "--clips"), ("Convert files", "--convert")];
pub const RECENT: &str = "--recent";
const SHOWN: usize = 8;
/// The name of a link in the list, which is its own and not the program's.
const TITLE: PROPERTYKEY = PROPERTYKEY { fmtid: GUID::from_u128(0xF29F85E0_4FF9_1068_AB91_08002B27B3D9), pid: 2 };

struct Jumps { recent: Vec<PathBuf>, /** Where what somebody took out of the list is written down. */ home: PathBuf, icon: Option<PathBuf> }
static JUMPS: Mutex<Option<Jumps>> = Mutex::new(None);
pub fn set_home(home: PathBuf) { *JUMPS.lock().unwrap() = Some(Jumps { recent: vec![], home, icon: None }); }

/// What was made or saved last, the newest first. Empty while nobody wants a history kept.
pub fn remember(recent: Vec<PathBuf>) {
    if let Some(j) = JUMPS.lock().unwrap().as_mut() { j.recent = recent; }
    refresh();
}
/// Writes the list again: something new was made, the language changed, or the button goes by another name.
pub fn refresh() {
    static COMING: AtomicBool = AtomicBool::new(false);
    if COMING.swap(true, Ordering::Relaxed) { return }
    // Explorer can take its time over this, and nothing waits for it. Several reasons often come together, as when Decant opens.
    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_millis(700));
        COMING.store(false, Ordering::Relaxed);
        let jumps = JUMPS.lock().unwrap_or_else(|p| p.into_inner());
        let (Some(j), Ok(exe)) = (jumps.as_ref(), std::env::current_exe()) else { return };
        let _com = icon::Com::start();
        if let Err(e) = unsafe { write(&exe, icon::button().as_deref(), j) } { if cfg!(debug_assertions) { eprintln!("jump list: {e}"); } }
    });
}

fn link(exe: &Path, args: &str, title: &str, about: &str, picture: &Path) -> windows::core::Result<IShellLinkW> {
    unsafe {
        let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        l.SetPath(&HSTRING::from(exe))?;
        l.SetArguments(&HSTRING::from(args))?;
        l.SetDescription(&HSTRING::from(about.chars().take(250).collect::<String>()))?;
        l.SetIconLocation(&HSTRING::from(picture), 0)?;
        let store: IPropertyStore = l.cast()?;
        store.SetValue(&TITLE, &icon::value(title)?)?;
        store.Commit()?;
        Ok(l)
    }
}
fn bundle(links: &[IShellLinkW]) -> windows::core::Result<IObjectArray> {
    unsafe {
        let all: IObjectCollection = CoCreateInstance(&EnumerableObjectCollection, None, CLSCTX_INPROC_SERVER)?;
        for l in links { all.AddObject(l)?; }
        all.cast()
    }
}
/// What opens one of them. A name can't have a quotation mark in it, so it can't end early.
fn opens(path: &Path) -> String { format!("{RECENT} \"{}\"", path.display()) }

unsafe fn write(exe: &Path, name: Option<&str>, j: &Jumps) -> windows::core::Result<()> {
    unsafe {
        let list: ICustomDestinationList = CoCreateInstance(&DestinationList, None, CLSCTX_INPROC_SERVER)?;
        // The list belongs to a name, and it has to be the one the window goes by.
        if let Some(n) = name { list.SetAppID(&HSTRING::from(n))?; }
        let mut slots = 0;
        let taken: IObjectArray = list.BeginList(&mut slots)?;
        // Windows refuses a list with something in it that was just taken out, and only says so this once.
        let gone = (0..taken.GetCount()?).filter_map(|i| {
            let mut args = [0u16; 1024];
            taken.GetAt::<IShellLinkW>(i).ok()?.GetArguments(&mut args).ok()?;
            Some(icon::text(&args))
        }).collect::<Vec<_>>();
        let hidden = hide(&j.home.join("jump-list-removed.txt"), &gone);
        let picture = j.icon.as_deref().unwrap_or(exe);
        let recent = wanted(&j.recent, &hidden).into_iter().filter_map(|p| link(exe, &opens(&p), &p.file_name()?.to_string_lossy(), &p.to_string_lossy(), picture).ok()).collect::<Vec<_>>();
        // Somebody may have told Windows not to show recent files anywhere, and then this is refused. The rest still goes in.
        if !recent.is_empty() { let _ = list.AppendCategory(&HSTRING::from(say("Recent")), &bundle(&recent)?); }
        let tasks = TASKS.iter().map(|(title, args)| { let title = say(title); link(exe, args, &title, &title, picture) }).collect::<windows::core::Result<Vec<_>>>()?;
        list.AddUserTasks(&bundle(&tasks)?)?;
        list.CommitList()
    }
}
/// Adds to what somebody has taken out, and gives all of it. Only the last hundred are kept.
fn hide(file: &Path, more: &[String]) -> Vec<String> {
    let mut all: Vec<String> = std::fs::read_to_string(file).unwrap_or_default().lines().map(String::from).collect();
    let new: Vec<_> = more.iter().filter(|m| m.starts_with(RECENT) && !all.contains(m)).cloned().collect();
    if new.is_empty() { return all }
    all.extend(new);
    all.drain(..all.len().saturating_sub(100));
    let _ = std::fs::write(file, all.join("\n"));
    all
}
/// Files that are still there, each once, without the ones somebody took out.
fn wanted(recent: &[PathBuf], hidden: &[String]) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = vec![];
    for p in recent { if out.len() < SHOWN && !out.contains(p) && !hidden.contains(&opens(p)) && p.is_file() { out.push(p.clone()); } }
    out
}
/// The icon as it's now chosen, for what's in the list.
pub fn wear(icon: &Path) {
    if let Some(j) = JUMPS.lock().unwrap().as_mut() { if j.icon.as_deref() == Some(icon) { return } j.icon = Some(icon.into()); }
    refresh();
}
/// Takes the lists away, whichever name they went by.
pub fn forget_list(identifier: &str) {
    let _com = icon::Com::start();
    unsafe {
        let Ok(list) = CoCreateInstance::<_, ICustomDestinationList>(&DestinationList, None, CLSCTX_INPROC_SERVER) else { return };
        for name in [identifier.to_string(), format!("{identifier}.window")] { let _ = list.DeleteList(&HSTRING::from(name)); }
        let _ = list.DeleteList(PCWSTR::null());
    }
}

// ---- "Open with"

const APPS: &str = r"Software\Classes\Applications";
fn app_key(exe: &Path) -> String { format!(r"{APPS}\{}", exe.file_name().unwrap_or_default().to_string_lossy()) }
fn open_command(exe: &Path) -> String { format!("\"{}\" \"%1\"", exe.display()) }

/// Puts Decant among the programs Windows offers for a file it can work with. Which one opens it by default stays as it was.
pub fn offer(root: &RegKey, exe: &Path) -> io::Result<()> {
    withdraw(root, exe)?;
    let (key, _) = root.create_subkey(app_key(exe))?;
    key.set_value("FriendlyAppName", &"Decant")?;
    key.create_subkey("DefaultIcon")?.0.set_value("", &format!("\"{}\",0", exe.display()))?;
    key.create_subkey(r"shell\open\command")?.0.set_value("", &open_command(exe))?;
    let (types, _) = key.create_subkey("SupportedTypes")?;
    for e in formats::accepted().into_iter().chain(["decant"]) { types.set_value(format!(".{e}"), &"")?; }
    Ok(())
}
pub fn withdraw(root: &RegKey, exe: &Path) -> io::Result<()> {
    match root.delete_subkey_all(app_key(exe)) { Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e), _ => Ok(()) }
}
/// Whether it's there, opens this copy, and knows every type this Decant does.
pub fn offered(root: &RegKey, exe: &Path) -> bool {
    let Ok(key) = root.open_subkey(app_key(exe)) else { return false };
    let ours = key.open_subkey(r"shell\open\command").and_then(|k| k.get_value::<String, _>("")).is_ok_and(|c| c.eq_ignore_ascii_case(&open_command(exe)));
    ours && key.open_subkey("SupportedTypes").and_then(|k| k.query_info()).is_ok_and(|i| i.values as usize == formats::accepted().len() + 1)
}

// ---- "Send to"

fn send_to() -> PathBuf { icon::roaming().join(r"Microsoft\Windows\SendTo\Decant.lnk") }
fn is_ours(at: &Path, exe: &Path) -> bool { let _com = icon::Com::start(); unsafe { icon::ours(at, exe) }.is_some() }
pub fn sends() -> bool { std::env::current_exe().is_ok_and(|exe| is_ours(&send_to(), &exe)) }
pub fn set_sends(on: bool) -> Res {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    put_link(&send_to(), &exe, on).map_err(|e| format!("Windows didn't allow the menu to be changed: {e}"))
}
/// Something else by this name isn't ours to take away.
pub fn stop_sending() { if let Ok(exe) = std::env::current_exe() { let _ = put_link(&send_to(), &exe, false); } }
fn put_link(at: &Path, exe: &Path, on: bool) -> io::Result<()> {
    if !on { return if is_ours(at, exe) { rename::patient(|| std::fs::remove_file(at)) } else { Ok(()) } }
    if let Some(dir) = at.parent() { std::fs::create_dir_all(dir)?; }
    let _com = icon::Com::start();
    let make = || unsafe {
        let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        l.SetPath(&HSTRING::from(exe))?;
        l.SetIconLocation(&HSTRING::from(exe), 0)?;
        l.cast::<IPersistFile>()?.Save(&HSTRING::from(at), true)
    };
    make().map_err(io::Error::other)
}

#[cfg(test)]
mod tests {
    use super::*;
    use winreg::enums::HKEY_CURRENT_USER;

    #[test]
    fn open_with_lists_every_type_and_goes_again() {
        let name = format!(r"Software\DecantTest{}shell", std::process::id());
        let root = RegKey::predef(HKEY_CURRENT_USER).create_subkey(&name).unwrap().0;
        let (exe, other) = (Path::new(r"C:\My Apps\decant.exe"), Path::new(r"D:\Old\decant.exe"));
        root.create_subkey(format!(r"{APPS}\other.exe\shell")).unwrap();
        assert!(!offered(&root, exe));
        offer(&root, other).unwrap();
        assert!(offered(&root, other) && !offered(&root, exe), "another copy's doesn't count");
        offer(&root, exe).unwrap();
        assert!(offered(&root, exe));
        let key = root.open_subkey(format!(r"{APPS}\decant.exe")).unwrap();
        assert_eq!(key.open_subkey(r"shell\open\command").unwrap().get_value::<String, _>("").unwrap(), r#""C:\My Apps\decant.exe" "%1""#);
        for e in [".pdf", ".mp4", ".heic", ".docx", ".decant"] { assert!(key.open_subkey("SupportedTypes").unwrap().get_value::<String, _>(e).is_ok(), "{e}"); }
        withdraw(&root, exe).unwrap();
        withdraw(&root, exe).unwrap();
        assert_eq!(root.open_subkey(APPS).unwrap().enum_keys().flatten().collect::<Vec<_>>(), ["other.exe"]);
        RegKey::predef(HKEY_CURRENT_USER).delete_subkey_all(&name).unwrap();
    }

    #[test]
    fn a_shortcut_is_only_taken_away_if_it_is_ours() {
        let d = tempfile::tempdir().unwrap();
        let (at, exe) = (d.path().join("SendTo").join("Decant.lnk"), std::env::current_exe().unwrap());
        let other = PathBuf::from(std::env::var_os("WINDIR").unwrap()).join("notepad.exe");
        assert!(!is_ours(&at, &exe));
        put_link(&at, &exe, true).unwrap();
        assert!(is_ours(&at, &exe) && !is_ours(&at, &other));
        put_link(&at, &other, false).unwrap();
        assert!(at.exists());
        put_link(&at, &exe, false).unwrap();
        put_link(&at, &exe, false).unwrap();
        assert!(!at.exists());
    }

    #[test]
    fn recent_files_are_there_once_and_stay_away_when_taken_out() {
        let d = tempfile::tempdir().unwrap();
        let file = |n: &str| { let p = d.path().join(n); std::fs::write(&p, "x").unwrap(); p };
        let (a, b, gone) = (file("a.mp4"), file("b é.pdf"), d.path().join("gone.mp4"));
        let note = d.path().join("removed.txt");
        let recent = [a.clone(), gone, b.clone(), a.clone()];
        assert_eq!(wanted(&recent, &hide(&note, &[])), [a.clone(), b.clone()]);
        assert!(!note.exists());
        // A task can't be taken out, only a file can.
        hide(&note, &[opens(&b), "--record".into()]);
        assert_eq!(wanted(&recent, &hide(&note, &[])), [a]);
        assert_eq!(std::fs::read_to_string(&note).unwrap(), opens(&b));
        let many: Vec<_> = (0..20).map(|i| file(&format!("{i}.png"))).collect();
        assert_eq!(wanted(&many, &[]).len(), SHOWN);
    }

    /// Writes a real list for a name nobody uses, and takes it away again.
    #[test]
    fn windows_takes_the_list() {
        let _com = icon::Com::start();
        let d = tempfile::tempdir().unwrap();
        let made = d.path().join("made.mp4");
        std::fs::write(&made, "x").unwrap();
        let name = format!("io.github.decant.test{}", std::process::id());
        let j = Jumps { recent: vec![made], home: d.path().into(), icon: None };
        unsafe { write(&std::env::current_exe().unwrap(), Some(&name), &j) }.unwrap();
        forget_list(&name);
    }
}
