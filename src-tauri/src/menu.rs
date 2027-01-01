//! The entries Decant adds to the menu you get by right-clicking a file.
//!
//! They live under the current user's own registry keys, one per file type, so nothing needs
//! administrator rights and no other app's settings are touched.

use crate::formats;
use crate::proc::Res;
use std::io;
use std::path::Path;
use winreg::{enums::HKEY_CURRENT_USER, RegKey};

const TYPES: &str = r"Software\Classes\SystemFileAssociations";
const OURS: &str = r"Software\Decant";
const CHOICE: &str = "RightClickMenu";

struct Verb { key: &'static str, label: &'static str, flag: &'static str, many: bool }
const CONVERT: Verb = Verb { key: "Decant.1Convert", label: "Convert with Decant", flag: "--convert", many: true };
const COMPRESS: Verb = Verb { key: "Decant.2Compress", label: "Compress with Decant", flag: "--compress", many: true };
const TRIM: Verb = Verb { key: "Decant.3Video", label: "Edit video with Decant", flag: "--video", many: true };
const PHOTO: Verb = Verb { key: "Decant.3Photo", label: "Edit photo with Decant", flag: "--photo", many: true };
const SOUND: Verb = Verb { key: "Decant.3Sound", label: "Edit audio with Decant", flag: "--sound", many: true };
const EDIT: Verb = Verb { key: "Decant.3Edit", label: "Edit PDF with Decant", flag: "--pdf", many: false };

/// The entry names and file types they belong to.
fn entries() -> Vec<(&'static str, &'static Verb)> {
    let mut all: Vec<_> = formats::accepted().into_iter().map(|e| (e, &CONVERT)).collect();
    all.extend(formats::shrinkable().into_iter().map(|e| (e, &COMPRESS)));
    all.extend(formats::video_inputs().into_iter().map(|e| (e, &TRIM)));
    all.extend(formats::photos().into_iter().map(|e| (e, &PHOTO)));
    // Videos have an entry of their own already.
    all.extend(formats::sounds().into_iter().filter(|e| !formats::video_inputs().contains(e)).map(|e| (e, &SOUND)));
    all.push(("pdf", &EDIT));
    all
}

fn add(root: &RegKey, exe: &Path) -> io::Result<()> {
    let exe = exe.display();
    for (ext, v) in entries() {
        let (key, _) = root.create_subkey(format!(r"{TYPES}\.{ext}\shell\{}", v.key))?;
        key.set_value("MUIVerb", &label(root, v))?;
        key.set_value("Icon", &format!("\"{exe}\",0"))?;
        // Without "Player", Windows hides the entry when more than 15 files are selected.
        key.set_value("MultiSelectModel", &if v.many { "Player" } else { "Single" })?;
        key.create_subkey("command")?.0.set_value("", &format!("\"{exe}\" {} \"%1\"", v.flag))?;
    }
    Ok(())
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
    let mine = root.open_subkey(format!(r"{TYPES}\.pdf\shell\{}\command", CONVERT.key)).and_then(|k| k.get_value::<String, _>("")).is_ok_and(|c| c.contains(&exe.display().to_string()));
    if mine { let _ = relabel_in(&root); }
}
fn relabel_in(root: &RegKey) -> io::Result<()> {
    let keep = root.create_subkey(format!(r"{OURS}\Words"))?.0;
    let mut changed = false;
    for v in [&CONVERT, &COMPRESS, &TRIM, &PHOTO, &SOUND, &EDIT] {
        let said = crate::words::say(v.label);
        changed |= keep.get_value::<String, _>(v.key).unwrap_or_else(|_| v.label.into()) != said;
        keep.set_value(v.key, &said)?;
    }
    if !changed { return Ok(()); }
    for (ext, v) in entries() {
        if let Ok(key) = root.open_subkey_with_flags(format!(r"{TYPES}\.{ext}\shell\{}", v.key), winreg::enums::KEY_SET_VALUE) { key.set_value("MUIVerb", &crate::words::say(v.label))?; }
    }
    Ok(())
}

fn remove(root: &RegKey) -> io::Result<()> {
    for (ext, v) in entries() {
        match root.delete_subkey_all(format!(r"{TYPES}\.{ext}\shell\{}", v.key)) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
            _ => {}
        }
        // Only goes if it's empty, so other apps' entries for this type are safe.
        for left in [format!(r"{TYPES}\.{ext}\shell"), format!(r"{TYPES}\.{ext}")] {
            let empty = root.open_subkey(&left).and_then(|k| k.query_info()).is_ok_and(|i| i.sub_keys == 0 && i.values == 0);
            if empty { let _ = root.delete_subkey(&left); }
        }
    }
    Ok(())
}

fn shown(root: &RegKey) -> bool {
    root.open_subkey(format!(r"{TYPES}\.pdf\shell\{}\command", CONVERT.key)).is_ok()
}

pub fn is_on() -> bool { shown(&RegKey::predef(HKEY_CURRENT_USER)) }

pub fn set(on: bool) -> Res {
    let root = RegKey::predef(HKEY_CURRENT_USER);
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let go = || -> io::Result<()> {
        if on { add(&root, &exe)? } else { remove(&root)? }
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
    if !off { add(&root, &std::env::current_exe()?)? }
    refresh();
    Ok(())
}

/// Takes everything out again. `forget` also drops the remembered choice.
pub fn uninstall(forget: bool) -> io::Result<()> {
    let root = RegKey::predef(HKEY_CURRENT_USER);
    remove(&root)?;
    if forget { let _ = root.delete_subkey_all(OURS); }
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

    #[test]
    fn entries_come_and_go_without_touching_others() {
        // A scratch corner of the registry stands in for the real one.
        let name = format!(r"Software\DecantTest{}", std::process::id());
        let (root, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(&name).unwrap();
        let other = format!(r"{TYPES}\.mp4\shell\OtherApp");
        root.create_subkey(&other).unwrap();

        add(&root, Path::new(r"C:\My Apps\decant.exe")).unwrap();
        assert!(shown(&root));
        let read = |path: &str| root.open_subkey(format!(r"{TYPES}\{path}")).and_then(|k| k.get_value::<String, _>(""));
        assert_eq!(read(r".mp4\shell\Decant.2Compress\command").unwrap(), r#""C:\My Apps\decant.exe" --compress "%1""#);
        assert!(read(r".jpg\shell\Decant.1Convert\command").is_ok());
        assert!(read(r".jpg\shell\Decant.2Compress\command").is_ok());
        assert!(read(r".mp3\shell\Decant.2Compress\command").is_err());
        assert!(read(r".mp4\shell\Decant.3Video\command").is_ok());
        assert!(read(r".pdf\shell\Decant.3Edit\command").is_ok());

        remove(&root).unwrap();
        remove(&root).unwrap(); // doing it twice is fine
        let left: Vec<_> = root.open_subkey(TYPES).unwrap().enum_keys().flatten().collect();
        let kept = root.open_subkey(&other).is_ok();
        RegKey::predef(HKEY_CURRENT_USER).delete_subkey_all(&name).unwrap();
        assert_eq!(left, [".mp4"]);
        assert!(kept);
    }
}
