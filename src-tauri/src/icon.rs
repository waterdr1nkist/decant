//! Decant's own icon, wherever Windows shows it: the window, the taskbar, by the clock, in messages and on its shortcuts.
//! The page draws it (src/look/tiles.ts) and sends it here in every size Windows asks for, so none of them is scaled.

use crate::proc::Res;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, TryLockError};
use std::time::SystemTime;
use tauri::{AppHandle, Manager};
use windows::core::{Interface, GUID, HSTRING, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, PROPERTYKEY, WPARAM};
use windows::Win32::Graphics::Gdi::{CreateBitmap, DeleteObject};
use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoUninitialize, IPersistFile, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, STGM_READWRITE};
use windows::Win32::System::Variant::VT_LPWSTR;
use windows::Win32::UI::HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi};
use windows::Win32::UI::Shell::PropertiesSystem::{IPropertyStore, SHGetPropertyStoreForWindow};
use windows::Win32::UI::Shell::{IShellLinkW, SHChangeNotify, SHStrDupW, ShellLink, SHCNE_UPDATEITEM, SHCNF_PATHW};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateIconIndirect, DestroyIcon, LoadImageW, SendMessageW, HICON, ICONINFO, ICON_BIG, ICON_SMALL, IMAGE_ICON, LR_LOADFROMFILE, SM_CXICON, SM_CXSMICON, WM_SETICON,
};

/// The sizes the page sends, in this order. Same list as in src/lib/frame.svelte.ts.
const SIZES: [u32; 8] = [256, 64, 48, 40, 32, 24, 20, 16];
type Pixels = Arc<Vec<u8>>;
static WORN: Mutex<Option<Pixels>> = Mutex::new(None);

fn of(all: &[u8], size: u32) -> &[u8] {
    let mut at = 0;
    for s in SIZES {
        let n = (s * s * 4) as usize;
        if s == size { return &all[at..at + n] }
        at += n;
    }
    &[]
}
/// The icon as red, green, blue and alpha, if the page has drawn it yet.
pub fn pixels(size: u32) -> Option<Vec<u8>> { WORN.lock().unwrap().as_ref().map(|all| of(all, size).to_vec()) }

/// For drawing tests, which have no page to draw it: every size from one picture.
#[cfg(test)]
pub fn wear_for_test(i: &image::DynamicImage) {
    *WORN.lock().unwrap() = Some(Arc::new(SIZES.iter().flat_map(|s| i.resize_exact(*s, *s, image::imageops::FilterType::Lanczos3).to_rgba8().into_raw()).collect()));
}

/// The size to use where Windows asks for `want` pixels: that one, or the next larger.
pub fn at_least(want: i32) -> u32 { SIZES.into_iter().rev().find(|s| *s as i32 >= want).unwrap_or(64) }

/// The parts of Windows that read shortcuts, for as long as this is held. A thread that already uses them in another way carries on with
/// that, and isn't ours to end.
pub struct Com(bool);
impl Com { pub fn start() -> Self { Com(unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok()) } }
impl Drop for Com { fn drop(&mut self) { if self.0 { unsafe { CoUninitialize() } } } }

/// A Windows icon. Windows wants blue first.
fn handle(all: &[u8], want: i32) -> Option<HICON> {
    let size = at_least(want);
    let mut px = of(all, size).to_vec();
    px.chunks_exact_mut(4).for_each(|p| p.swap(0, 2));
    let n = size as i32;
    unsafe {
        let (colour, mask) = (CreateBitmap(n, n, 1, 32, Some(px.as_ptr().cast())), CreateBitmap(n, n, 1, 1, None));
        let icon = CreateIconIndirect(&ICONINFO { fIcon: true.into(), xHotspot: 0, yHotspot: 0, hbmMask: mask, hbmColor: colour }).ok();
        let _ = (DeleteObject(colour.into()), DeleteObject(mask.into()));
        icon
    }
}

/// An .ico with every size in it. Each is stored the plain way, which everything that reads icons understands.
fn file(all: &[u8]) -> Vec<u8> {
    let sizes = &SIZES;
    let mut out = vec![0, 0, 1, 0, sizes.len() as u8, 0];
    let mut pictures = vec![];
    for &s in sizes {
        let row = s.div_ceil(32) * 4;
        let length = 40 + s * s * 4 + row * s;
        out.extend([s as u8, s as u8, 0, 0, 1, 0, 32, 0]); // 256 is written as 0
        out.extend(length.to_le_bytes());
        out.extend((6 + 16 * sizes.len() as u32 + pictures.len() as u32).to_le_bytes());
        for v in [40, s, s * 2] { pictures.extend(u32::to_le_bytes(v)); }
        pictures.extend([1, 0, 32, 0]);
        pictures.extend([0; 24]);
        for line in of(all, s).chunks_exact((s * 4) as usize).rev() { for p in line.chunks_exact(4) { pictures.extend([p[2], p[1], p[0], p[3]]); } }
        pictures.resize(pictures.len() + (row * s) as usize, 0);
    }
    out.extend(pictures);
    out
}

fn wide(p: &Path) -> Vec<u16> { p.as_os_str().encode_wide().chain([0]).collect() }

pub fn text(from: &[u16]) -> String { String::from_utf16_lossy(&from[..from.iter().position(|c| *c == 0).unwrap_or(0)]) }

/// Opens a shortcut, if it's one of ours.
pub unsafe fn ours(link: &Path, exe: &Path) -> Option<IShellLinkW> {
    unsafe {
        let shell: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        shell.cast::<IPersistFile>().ok()?.Load(PCWSTR(wide(link).as_ptr()), STGM_READWRITE).ok()?;
        let mut target = [0u16; 1024];
        shell.GetPath(&mut target, std::ptr::null_mut(), 0).ok()?;
        text(&target).eq_ignore_ascii_case(&exe.to_string_lossy()).then_some(shell)
    }
}
/// Gives a shortcut the icon, if it's ours and has another. Installing Decant again makes new ones, with the icon it comes with.
fn relabel(link: &Path, exe: &Path, icon: &Path) -> windows::core::Result<bool> {
    unsafe {
        let Some(shell) = ours(link, exe) else { return Ok(false) };
        let (mut has, mut n) = ([0u16; 1024], 0);
        if shell.GetIconLocation(&mut has, &mut n).is_ok() && text(&has).eq_ignore_ascii_case(&icon.to_string_lossy()) { return Ok(false) }
        let (disk, name): (IPersistFile, _) = (shell.cast()?, wide(link));
        shell.SetIconLocation(PCWSTR(wide(icon).as_ptr()), 0)?;
        disk.Save(PCWSTR(name.as_ptr()), true)?;
        SHChangeNotify(SHCNE_UPDATEITEM, SHCNF_PATHW, Some(name.as_ptr().cast()), None);
        Ok(true)
    }
}
pub fn roaming() -> PathBuf { std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_default() }
/// Where Windows keeps what's pinned to the taskbar.
fn pins() -> PathBuf { roaming().join(r"Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar") }
/// Shortcuts to this copy of Decant: on the desktop, in the Start menu and pinned to the taskbar.
fn shortcuts(app: &AppHandle) -> Vec<PathBuf> {
    let places = [app.path().desktop_dir().unwrap_or_default(), roaming().join(r"Microsoft\Windows\Start Menu\Programs"), pins()];
    let inside = |d: &Path| std::fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()).collect::<Vec<_>>();
    // The Start menu can have folders, and someone may have put Decant in one.
    places.iter().flat_map(|d| inside(d)).flat_map(|p| if p.is_dir() && p.ancestors().any(|a| a.ends_with("Start Menu")) { inside(&p) } else { vec![p] })
        .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("lnk"))).collect()
}

// ---- the button on the taskbar

const fn about(pid: u32) -> PROPERTYKEY { PROPERTYKEY { fmtid: GUID::from_u128(0x9f4c2855_9f79_4b39_a8d0_e1d42de1d5f3), pid } }
/// What opens the window again and what that's called, for when someone pins the button. Then the name the button goes by.
const COMMAND: PROPERTYKEY = about(2);
const TITLE: PROPERTYKEY = about(4);
const NAME: PROPERTYKEY = about(5);
pub fn value(s: &str) -> windows::core::Result<PROPVARIANT> {
    let mut v = PROPVARIANT::default();
    unsafe {
        let inside = &mut *v.Anonymous.Anonymous;
        inside.Anonymous.pwszVal = SHStrDupW(&HSTRING::from(s))?;
        inside.vt = VT_LPWSTR;
    }
    Ok(v)
}
/// The icon from the last time, which the page will only draw again in a moment.
fn kept(app: &AppHandle) -> Option<PathBuf> {
    let all = std::fs::read_dir(app.path().app_local_data_dir().ok()?).ok()?.flatten().filter(|f| is_icon(&f.path()));
    all.max_by_key(|f| f.metadata().and_then(|m| m.modified()).ok()).map(|f| f.path())
}
fn is_icon(p: &Path) -> bool { p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("icon-")) && p.extension().is_some_and(|x| x == "ico") }

/// The name the button goes by now. None before there's a window, or if it goes by its program.
pub fn button() -> Option<String> { BUTTON.lock().unwrap_or_else(|p| p.into_inner()).clone().filter(|n| !n.is_empty()) }
static BUTTON: Mutex<Option<String>> = Mutex::new(None);

/// Explorer shows the icon of the shortcut an app was installed with, and looks at it again only when the app is next opened. A window that
/// goes by a name of its own has its own icon, and that changes at once. But what's pinned only joins windows that go by the same name,
/// so if Decant is pinned, the window takes that one.
/// For the thread the window belongs to. Unless something was pinned since the last time, it only looks at one date.
pub fn settle(app: &AppHandle, window: HWND) {
    static LAST: Mutex<Option<Option<SystemTime>>> = Mutex::new(None);
    let changed = || std::fs::metadata(pins()).and_then(|m| m.modified()).ok();
    // Windows may hand this thread another message while it's in here, and that one has nothing to add.
    let mut last = match LAST.try_lock() { Ok(l) => l, Err(TryLockError::Poisoned(p)) => p.into_inner(), Err(TryLockError::WouldBlock) => return };
    if *last == Some(changed()) { return }
    let Ok(exe) = std::env::current_exe() else { return };
    let _com = Com::start();
    let set = || unsafe {
        // What was just pinned has the icon Decant comes with.
        if let Some(icon) = kept(app) { for f in std::fs::read_dir(pins()).into_iter().flatten().flatten() { let _ = relabel(&f.path(), &exe, &icon); } }
        let name = std::fs::read_dir(pins()).into_iter().flatten().flatten().find_map(|f| ours(&f.path(), &exe))
            .map_or_else(|| app.config().identifier.clone() + ".window", |l| l.cast::<IPropertyStore>().and_then(|s| s.GetValue(&NAME)).map(|v| v.to_string()).unwrap_or_default());
        let about: IPropertyStore = SHGetPropertyStoreForWindow(window)?;
        // A shortcut without a name goes by its program, and so do windows without one.
        let or_none = |s: String| if name.is_empty() { Ok(PROPVARIANT::default()) } else { value(&s) };
        about.SetValue(&COMMAND, &or_none(format!("\"{}\"", exe.display()))?)?;
        about.SetValue(&TITLE, &or_none(app.package_info().name.clone())?)?;
        about.SetValue(&NAME, &or_none(name.clone())?)?;
        about.Commit()?;
        // Its list belongs to the name, so it needs writing again for another one.
        let was = BUTTON.lock().unwrap_or_else(|p| p.into_inner()).replace(name.clone());
        if was.is_some_and(|w| w != name) { crate::shell::refresh(); }
        windows::core::Result::Ok(())
    };
    if set().is_ok() { *last = Some(changed()); }
}
/// Before the window shows: it opens with the icon it had.
pub fn at_start(app: &AppHandle, window: HWND) {
    settle(app, window);
    let Some(file) = kept(app).map(|f| wide(&f)) else { return };
    unsafe {
        let dpi = GetDpiForWindow(window);
        for (which, metric) in [(ICON_BIG, SM_CXICON), (ICON_SMALL, SM_CXSMICON)] {
            let size = GetSystemMetricsForDpi(metric, dpi);
            let Ok(icon) = LoadImageW(None, PCWSTR(file.as_ptr()), IMAGE_ICON, size, size, LR_LOADFROMFILE) else { continue };
            put(window, which, HICON(icon.0));
        }
    }
}
unsafe fn put(window: HWND, which: u32, icon: HICON) {
    unsafe {
        let old = SendMessageW(window, WM_SETICON, Some(WPARAM(which as usize)), Some(LPARAM(icon.0 as isize)));
        // The first one belongs to the program itself, and destroying that does nothing.
        if old.0 != 0 { let _ = DestroyIcon(HICON(old.0 as _)); }
    }
}

/// What's written down once every shortcut has this icon: which one it is, and which Decant gave it to them.
fn synced(sum: u64, exe: &Path) -> String {
    let made = std::fs::metadata(exe).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok()).map_or(0, |t| t.as_nanos());
    format!("{sum:016x} {made}")
}

/// The body is the pictures, one after another.
#[tauri::command(async)]
pub fn wear_icon(app: AppHandle, window: tauri::WebviewWindow, request: tauri::ipc::Request<'_>) -> Res {
    let tauri::ipc::InvokeBody::Raw(all) = request.body() else { return Err("No picture".into()) };
    if all.len() != SIZES.iter().map(|s| (s * s * 4) as usize).sum::<usize>() { return Err("Wrong size".into()) }
    let all: Pixels = Arc::new(all.clone());
    *WORN.lock().unwrap() = Some(all.clone());

    let at = window.hwnd().map_err(|e| e.to_string())?.0 as isize;
    let pixels = all.clone();
    app.run_on_main_thread(move || unsafe {
        let window = HWND(at as _);
        let dpi = GetDpiForWindow(window);
        for (which, metric) in [(ICON_BIG, SM_CXICON), (ICON_SMALL, SM_CXSMICON)] {
            if let Some(icon) = handle(&pixels, GetSystemMetricsForDpi(metric, dpi)) { put(window, which, icon) }
        }
    }).map_err(|e| e.to_string())?;
    crate::recorder::retell(&app);

    // Choosing quickly starts several of these at once. They take turns, and only the newest writes anything.
    static TURN: Mutex<()> = Mutex::new(());
    let _turn = TURN.lock().unwrap_or_else(|p| p.into_inner());
    if !WORN.lock().unwrap().as_ref().is_some_and(|w| Arc::ptr_eq(w, &all)) { return Ok(()) }

    // Explorer remembers icons by their file's name, so a new icon gets a new name.
    let bytes = file(&all);
    let sum = bytes.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x100_0000_01b3));
    let dir = app.path().app_local_data_dir().map_err(|e| e.to_string())?;
    let icon = dir.join(format!("icon-{sum:016x}.ico"));
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    if !icon.exists() {
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        std::fs::write(&icon, &bytes).map_err(|e| e.to_string())?;
    }
    crate::shell::wear(&icon);
    // Opening every shortcut there is takes a while, and most of the time they're all as they were left. Installing a newer Decant makes new ones.
    let (note, now) = (dir.join("icon-synced"), synced(sum, &exe));
    if std::fs::read_to_string(&note).is_ok_and(|was| was == now) { return Ok(()) }
    // Nothing here is worth a message: at worst, a shortcut keeps its old picture, and it's tried again the next time.
    let _com = Com::start();
    let fine = shortcuts(&app).iter().fold(true, |fine, l| relabel(l, &exe, &icon).is_ok() && fine);
    if fine { let _ = std::fs::write(&note, now); }
    for old in std::fs::read_dir(&dir).into_iter().flatten().flatten().map(|e| e.path()) {
        if is_icon(&old) && old != icon { let _ = std::fs::remove_file(old); }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_icon_file_holds_every_size() {
        let all: Vec<u8> = SIZES.iter().flat_map(|s| [*s as u8, 10, 20, 255].repeat((s * s) as usize)).collect();
        let made = file(&all);
        for s in SIZES {
            let want = image::codecs::ico::IcoDecoder::new(std::io::Cursor::new(&made));
            assert!(want.is_ok());
            assert_eq!(&of(&all, s)[..4], [s as u8, 10, 20, 255]);
        }
        // Decoders pick the largest.
        let got = image::load_from_memory_with_format(&made, image::ImageFormat::Ico).unwrap().to_rgba8();
        assert_eq!((got.dimensions(), got.get_pixel(9, 9).0), ((256, 256), [0, 10, 20, 255]));
    }
    #[test]
    fn shortcuts_are_opened_again_only_for_a_new_icon_or_a_new_decant() {
        let d = tempfile::tempdir().unwrap();
        let exe = d.path().join("decant.exe");
        let date = |s| std::fs::File::options().write(true).open(&exe).unwrap().set_modified(SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(s)).unwrap();
        std::fs::write(&exe, "one").unwrap();
        date(1_000);
        let first = synced(7, &exe);
        assert_eq!(synced(7, &exe), first);
        assert_ne!(synced(8, &exe), first, "another icon");
        date(2_000);
        assert_ne!(synced(7, &exe), first, "another Decant");
        // The note mustn't be taken for an icon, or it would be tidied away with the old ones.
        assert!(!is_icon(Path::new("icon-synced")) && is_icon(Path::new("icon-00ff.ico")));
    }
    #[test]
    fn windows_gets_the_size_it_asks_for_or_the_next() {
        assert_eq!([16, 20, 24, 28, 32, 40, 300].map(at_least), [16, 20, 24, 32, 32, 40, 64]);
    }
    /// How this thread uses those parts of Windows: an error if it doesn't.
    fn using() -> bool { let (mut kind, mut how) = (Default::default(), Default::default()); unsafe { windows::Win32::System::Com::CoGetApartmentType(&mut kind, &mut how) }.is_ok() && how == windows::Win32::System::Com::APTTYPEQUALIFIER_NONE }
    #[test]
    fn a_thread_is_left_the_way_it_was() {
        std::thread::spawn(|| {
            { let _a = Com::start(); let b = Com::start(); assert!(b.0 && using()); drop(b); assert!(using(), "the first still needs it"); }
            assert!(!using());
            unsafe { let _ = CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED); }
            assert!(!Com::start().0, "someone else's");
            assert!(using());
            unsafe { CoUninitialize(); }
        }).join().unwrap();
    }
}
