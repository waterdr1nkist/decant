//! The entries Decant adds to the menu you get by right-clicking a file.
//!
//! They live under the current user's own registry keys, one per file type, so nothing needs
//! administrator rights and no other app's settings are touched.

use crate::formats;
use crate::proc::Res;
use crate::shell;
use std::io;
use std::path::Path;
use winreg::{enums::HKEY_CURRENT_USER, RegKey};

const TYPES: &str = r"Software\Classes\SystemFileAssociations";
const FOLDERS: &str = r"Software\Classes\Directory\shell";
const OURS: &str = r"Software\Decant";
const CHOICE: &str = "RightClickMenu";
/// The one entry on a file, which opens onto the rest.
const GROUP: &str = "Decant";

struct Verb { key: &'static str, label: &'static str, flag: &'static str, many: bool }
const CONVERT: Verb = Verb { key: "Decant.1Convert", label: "Convert with Decant", flag: "--convert", many: true };
const COMPRESS: Verb = Verb { key: "Decant.2Compress", label: "Compress with Decant", flag: "--compress", many: true };
const TRIM: Verb = Verb { key: "Decant.3Video", label: "Edit video with Decant", flag: "--video", many: true };
const PHOTO: Verb = Verb { key: "Decant.3Photo", label: "Edit photo with Decant", flag: "--photo", many: true };
const SOUND: Verb = Verb { key: "Decant.3Sound", label: "Edit audio with Decant", flag: "--sound", many: true };
const EDIT: Verb = Verb { key: "Decant.3Edit", label: "Edit PDF with Decant", flag: "--pdf", many: false };
const CLEAN: Verb = Verb { key: "Decant.4Clean", label: "Remove metadata with Decant", flag: "--clean", many: true };
/// On folders, where it's the only one.
const RENAME: Verb = Verb { key: "Decant.Rename", label: "Rename files with Decant", flag: "--rename", many: true };
const ALL: [&Verb; 8] = [&CONVERT, &COMPRESS, &TRIM, &PHOTO, &SOUND, &EDIT, &CLEAN, &RENAME];

/// The entry names and file types they belong to.
fn entries() -> Vec<(&'static str, &'static Verb)> {
    let mut all: Vec<_> = formats::accepted().into_iter().map(|e| (e, &CONVERT)).collect();
    all.extend(formats::shrinkable().into_iter().map(|e| (e, &COMPRESS)));
    all.extend(formats::video_inputs().into_iter().map(|e| (e, &TRIM)));
    all.extend(formats::photos().into_iter().map(|e| (e, &PHOTO)));
    // Videos have an entry of their own already.
    all.extend(formats::sounds().into_iter().filter(|e| !formats::video_inputs().contains(e)).map(|e| (e, &SOUND)));
    all.push(("pdf", &EDIT));
    all.extend(crate::clean::accepted().into_iter().map(|e| (e, &CLEAN)));
    all
}
fn group(ext: &str) -> String { format!(r"{TYPES}\.{ext}\shell\{GROUP}") }
fn place(ext: &str, v: &Verb) -> String { format!(r"{}\shell\{}", group(ext), v.key) }
/// What Windows runs for an entry.
fn command(exe: &Path, v: &Verb) -> String { format!("\"{}\" {} \"%1\"", exe.display(), v.flag) }

fn add(root: &RegKey, exe: &Path) -> io::Result<()> {
    // Entries from an older Decant were laid out another way, and would stay beside the new ones.
    remove(root)?;
    let icon = format!("\"{}\",0", exe.display());
    let write = |at: String, v: &Verb| -> io::Result<()> {
        let (key, _) = root.create_subkey(at)?;
        key.set_value("MUIVerb", &label(root, v))?;
        key.set_value("Icon", &icon)?;
        // Without "Player", Windows hides the entry when more than 15 files are selected.
        key.set_value("MultiSelectModel", &if v.many { "Player" } else { "Single" })?;
        key.create_subkey("command")?.0.set_value("", &command(exe, v))
    };
    for (ext, v) in entries() {
        let (key, _) = root.create_subkey(group(ext))?;
        key.set_value("MUIVerb", &GROUP)?;
        key.set_value("Icon", &icon)?;
        key.set_value("MultiSelectModel", &"Player")?;
        // Empty, it means that what's inside is right here below it.
        key.set_value("SubCommands", &"")?;
        write(place(ext, v), v)?;
    }
    write(format!(r"{FOLDERS}\{}", RENAME.key), &RENAME)
}

/// What an entry says. The installer runs without a page to ask, so the words are also kept beside Decant's other setting.
fn label(root: &RegKey, v: &Verb) -> String {
    let said = crate::words::say(v.label);
    if said != v.label { return said; }
    root.open_subkey(format!(r"{OURS}\Words")).and_then(|k| k.get_value(v.key)).unwrap_or(said)
}

/// Puts the entries in the language Decant is now in, if they're this copy's own.
pub fn relabel() {
    let root = RegKey::predef(HKEY_CURRENT_USER);
    let Ok(exe) = std::env::current_exe() else { return };
    // An older Decant put itself in the menu, and not yet under "Open with".
    if shown(&root, &exe) && !shell::offered(&root, &exe) && shell::offer(&root, &exe).is_ok() { refresh(); }
    // Also while the menu is off: it may be switched on later, and then it has to know the language.
    let _ = remember(&root, crate::words::say);
    if shown(&root, &exe) { let _ = relabel_in(&root, crate::words::say); }
    else if older(&root, &exe) && add(&root, &exe).is_ok() { refresh(); }
}
/// Keeps the words for the installer. English needs none, and then any from before have to go.
fn remember(root: &RegKey, say: impl Fn(&str) -> String) -> io::Result<()> {
    if ALL.iter().all(|v| say(v.label) == v.label) {
        return match root.delete_subkey_all(format!(r"{OURS}\Words")) { Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e), _ => Ok(()) };
    }
    let keep = root.create_subkey(format!(r"{OURS}\Words"))?.0;
    ALL.iter().try_for_each(|v| keep.set_value(v.key, &say(v.label)))
}
fn relabel_in(root: &RegKey, say: impl Fn(&str) -> String) -> io::Result<()> {
    let all = || entries().into_iter().map(|(ext, v)| (place(ext, v), v)).chain([(format!(r"{FOLDERS}\{}", RENAME.key), &RENAME)]);
    let right = |at: &str, v: &Verb| root.open_subkey(at).and_then(|k| k.get_value::<String, _>("MUIVerb")).is_ok_and(|l| l == say(v.label));
    // Every start asks, and nearly always there's nothing to do.
    if [(place("pdf", &CONVERT), &CONVERT), (place("pdf", &CLEAN), &CLEAN)].iter().all(|(at, v)| right(at, v)) { return Ok(()); }
    for (at, v) in all() {
        if let Ok(key) = root.open_subkey_with_flags(at, winreg::enums::KEY_SET_VALUE) { key.set_value("MUIVerb", &say(v.label))?; }
    }
    Ok(())
}

/// Takes out everything of Decant's, the way any version laid it out.
fn remove(root: &RegKey) -> io::Result<()> {
    let clear = |at: &str| -> io::Result<()> {
        let Ok(shell) = root.open_subkey(at) else { return Ok(()) };
        for name in shell.enum_keys().flatten().filter(|n| n == GROUP || n.starts_with("Decant.")).collect::<Vec<_>>() {
            match root.delete_subkey_all(format!(r"{at}\{name}")) { Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e), _ => {} }
        }
        Ok(())
    };
    clear(FOLDERS)?;
    let Ok(types) = root.open_subkey(TYPES) else { return Ok(()) };
    for ext in types.enum_keys().flatten().filter(|n| n.starts_with('.')).collect::<Vec<_>>() {
        let shell = format!(r"{TYPES}\{ext}\shell");
        let had = root.open_subkey(&shell).is_ok_and(|k| k.enum_keys().flatten().any(|n| n == GROUP || n.starts_with("Decant.")));
        if !had { continue; }
        clear(&shell)?;
        // Only goes if it's empty, so other apps' entries for this type are safe.
        for left in [shell, format!(r"{TYPES}\{ext}")] {
            let empty = root.open_subkey(&left).and_then(|k| k.query_info()).is_ok_and(|i| i.sub_keys == 0 && i.values == 0);
            if empty { let _ = root.delete_subkey(&left); }
        }
    }
    Ok(())
}

/// Whether the entries are there, and open this copy of Decant. Ones left by a copy that was moved or deleted do nothing.
fn shown(root: &RegKey, exe: &Path) -> bool { runs(root, &place("pdf", &CONVERT), exe) }
/// The same for how they were laid out before they shared one entry.
fn older(root: &RegKey, exe: &Path) -> bool { runs(root, &format!(r"{TYPES}\.pdf\shell\{}", CONVERT.key), exe) }
fn runs(root: &RegKey, at: &str, exe: &Path) -> bool {
    root.open_subkey(format!(r"{at}\command")).and_then(|k| k.get_value::<String, _>("")).is_ok_and(|c| c.to_lowercase() == command(exe, &CONVERT).to_lowercase())
}

pub fn is_on() -> bool { std::env::current_exe().is_ok_and(|exe| shown(&RegKey::predef(HKEY_CURRENT_USER), &exe)) }

pub fn set(on: bool) -> Res {
    let root = RegKey::predef(HKEY_CURRENT_USER);
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let go = || -> io::Result<()> {
        if on { add(&root, &exe)?; shell::offer(&root, &exe)? } else { remove(&root)?; shell::withdraw(&root, &exe)? }
        root.create_subkey(OURS)?.0.set_value(CHOICE, &u32::from(on))
    };
    go().map_err(|e| format!("Windows didn't allow the menu to be changed: {e}"))?;
    refresh();
    Ok(())
}

/// The installer's half: on unless the person turned it off before.
pub fn install() -> io::Result<()> {
    let root = RegKey::predef(HKEY_CURRENT_USER);
    let off = root.open_subkey(OURS).and_then(|k| k.get_value::<u32, _>(CHOICE)).is_ok_and(|v| v == 0);
    if !off { let exe = std::env::current_exe()?; add(&root, &exe)?; shell::offer(&root, &exe)? }
    refresh();
    Ok(())
}

/// Takes everything out again. `forget` also drops the remembered choice.
pub fn uninstall(forget: bool) -> io::Result<()> {
    let root = RegKey::predef(HKEY_CURRENT_USER);
    remove(&root)?;
    if let Ok(exe) = std::env::current_exe() { shell::withdraw(&root, &exe)?; }
    if forget {
        let _ = root.delete_subkey_all(OURS);
        shell::stop_sending();
        shell::forget_list("io.github.decant.app");
    }
    refresh();
    Ok(())
}

/// Tells Explorer to read the menu again.
fn refresh() {
    #[link(name = "shell32")]
    extern "system" {
        fn SHChangeNotify(event: i32, flags: u32, a: *const std::ffi::c_void, b: *const std::ffi::c_void);
    }
    const ASSOCIATIONS_CHANGED: i32 = 0x0800_0000;
    // SAFETY: this event takes no items, so both pointers are meant to be null.
    unsafe { SHChangeNotify(ASSOCIATIONS_CHANGED, 0, std::ptr::null(), std::ptr::null()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A scratch corner of the registry stands in for the real one.
    struct Scratch(String, RegKey);
    impl Scratch {
        fn new(name: &str) -> Self {
            let name = format!(r"Software\DecantTest{}{name}", std::process::id());
            let root = RegKey::predef(HKEY_CURRENT_USER).create_subkey(&name).unwrap().0;
            Scratch(name, root)
        }
        fn read(&self, at: &str, value: &str) -> io::Result<String> { self.1.open_subkey(at)?.get_value(value) }
    }
    impl Drop for Scratch { fn drop(&mut self) { let _ = RegKey::predef(HKEY_CURRENT_USER).delete_subkey_all(&self.0); } }

    #[test]
    fn entries_come_and_go_without_touching_others() {
        let s = Scratch::new("a");
        let (root, exe) = (&s.1, Path::new(r"C:\My Apps\decant.exe"));
        let other = format!(r"{TYPES}\.mp4\shell\OtherApp");
        root.create_subkey(&other).unwrap();
        root.create_subkey(format!(r"{FOLDERS}\OtherApp")).unwrap();
        // Left by an older Decant, for a type it no longer takes as well.
        for old in [r".mp4\shell\Decant.2Compress\command", r".xyz\shell\Decant.1Convert\command"] { root.create_subkey(format!(r"{TYPES}\{old}")).unwrap(); }

        add(root, exe).unwrap();
        let read = |path: &str| s.read(&format!(r"{TYPES}\{path}"), "");
        assert_eq!(read(r".mp4\shell\Decant\shell\Decant.2Compress\command").unwrap(), r#""C:\My Apps\decant.exe" --compress "%1""#);
        assert_eq!(read(r".jpg\shell\Decant\shell\Decant.4Clean\command").unwrap(), r#""C:\My Apps\decant.exe" --clean "%1""#);
        assert_eq!(s.read(&format!(r"{FOLDERS}\Decant.Rename\command"), "").unwrap(), r#""C:\My Apps\decant.exe" --rename "%1""#);
        assert_eq!((s.read(&group("mp4"), "MUIVerb").unwrap(), s.read(&group("mp4"), "SubCommands").unwrap()), ("Decant".into(), "".into()));
        for yes in [r".jpg\shell\Decant\shell\Decant.1Convert", r".jpg\shell\Decant\shell\Decant.2Compress", r".mp4\shell\Decant\shell\Decant.3Video", r".pdf\shell\Decant\shell\Decant.3Edit"] { assert!(read(&format!(r"{yes}\command")).is_ok(), "{yes}"); }
        assert!(read(r".mp3\shell\Decant\shell\Decant.2Compress\command").is_err());
        assert!(root.open_subkey(format!(r"{TYPES}\.mp4\shell\Decant.2Compress")).is_err() && root.open_subkey(format!(r"{TYPES}\.xyz")).is_err(), "older entries stayed");

        remove(root).unwrap();
        remove(root).unwrap(); // doing it twice is fine
        let left: Vec<_> = root.open_subkey(TYPES).unwrap().enum_keys().flatten().collect();
        assert_eq!(left, [".mp4"]);
        assert!(root.open_subkey(&other).is_ok());
        assert_eq!(root.open_subkey(FOLDERS).unwrap().enum_keys().flatten().collect::<Vec<_>>(), ["OtherApp"]);
    }

    #[test]
    fn entries_only_count_when_they_open_this_copy() {
        let s = Scratch::new("b");
        let (here, gone) = (Path::new(r"C:\Apps\Decant\decant.exe"), Path::new(r"D:\Old\decant.exe"));
        assert!(!shown(&s.1, here));
        add(&s.1, gone).unwrap();
        assert!(!shown(&s.1, here) && shown(&s.1, gone));
        add(&s.1, here).unwrap();
        assert!(shown(&s.1, here) && shown(&s.1, Path::new(r"c:\apps\decant\DECANT.exe")) && !shown(&s.1, gone));
    }

    #[test]
    fn words_from_another_language_do_not_linger() {
        let s = Scratch::new("c");
        let german = |e: &str| format!("{e} (DE)");
        let words = format!(r"{OURS}\Words");
        // The menu is off all the while.
        remember(&s.1, german).unwrap();
        assert_eq!(s.read(&words, CLEAN.key).unwrap(), "Remove metadata with Decant (DE)");
        assert_eq!(label(&s.1, &CLEAN), "Remove metadata with Decant (DE)");
        remember(&s.1, str::to_string).unwrap();
        remember(&s.1, str::to_string).unwrap();
        assert!(s.1.open_subkey(&words).is_err());
        add(&s.1, Path::new(r"C:\decant.exe")).unwrap();
        assert_eq!(s.read(&place("pdf", &CONVERT), "MUIVerb").unwrap(), "Convert with Decant");
        relabel_in(&s.1, german).unwrap();
        assert_eq!(s.read(&place("png", &PHOTO), "MUIVerb").unwrap(), "Edit photo with Decant (DE)");
        assert_eq!(s.read(&format!(r"{FOLDERS}\{}", RENAME.key), "MUIVerb").unwrap(), "Rename files with Decant (DE)");
        assert_eq!(s.read(&group("png"), "MUIVerb").unwrap(), GROUP);
    }

    #[test]
    fn every_entry_opens_a_tool() {
        for v in ALL {
            let o = crate::opened([v.flag.to_string()].into_iter());
            assert!(o.tool.is_some(), "{} isn't understood", v.flag);
            assert!(v.key.starts_with("Decant.") && v.label.ends_with("with Decant"));
        }
        let all = entries();
        for (i, (ext, v)) in all.iter().enumerate() { assert!(!all[..i].iter().any(|(e, w)| e == ext && w.key == v.key), "{ext} {} twice", v.key); }
    }
}
