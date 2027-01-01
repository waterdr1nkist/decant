//! Decant's own icon, wherever Windows shows it: the window, the taskbar, by the clock, in messages and on its shortcuts.
//! The page draws it (src/look/tiles.ts) and sends it here in every size Windows asks for, so none of them is scaled.

use crate::proc::Res;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Manager};
use windows::core::{Interface, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::Graphics::Gdi::{CreateBitmap, DeleteObject};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, IPersistFile, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, STGM_READWRITE};
use windows::Win32::UI::HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi};
use windows::Win32::UI::Shell::{IShellLinkW, SHChangeNotify, ShellLink, SHCNE_UPDATEITEM, SHCNF_PATHW};
use windows::Win32::UI::WindowsAndMessaging::{CreateIconIndirect, DestroyIcon, SendMessageW, HICON, ICONINFO, ICON_BIG, ICON_SMALL, SM_CXICON, SM_CXSMICON, WM_SETICON};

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

/// A Windows icon. Windows wants blue first.
fn handle(all: &[u8], want: i32) -> Option<HICON> {
    let size = SIZES.into_iter().rev().find(|s| *s as i32 >= want).unwrap_or(64);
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

/// Gives a shortcut the icon, if it's one of ours.
fn relabel(link: &Path, exe: &Path, icon: &Path) -> windows::core::Result<bool> {
    unsafe {
        let shell: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        let disk: IPersistFile = shell.cast()?;
        let name = wide(link);
        disk.Load(PCWSTR(name.as_ptr()), STGM_READWRITE)?;
        let mut target = [0u16; 1024];
        shell.GetPath(&mut target, std::ptr::null_mut(), 0)?;
        let end = target.iter().position(|c| *c == 0).unwrap_or(0);
        if !String::from_utf16_lossy(&target[..end]).eq_ignore_ascii_case(&exe.to_string_lossy()) { return Ok(false) }
        shell.SetIconLocation(PCWSTR(wide(icon).as_ptr()), 0)?;
        disk.Save(PCWSTR(name.as_ptr()), true)?;
        SHChangeNotify(SHCNE_UPDATEITEM, SHCNF_PATHW, Some(name.as_ptr().cast()), None);
        Ok(true)
    }
}
/// Shortcuts to this copy of Decant: on the desktop, in the Start menu and pinned to the taskbar.
fn shortcuts(app: &AppHandle) -> Vec<PathBuf> {
    let roaming = std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_default();
    let places = [app.path().desktop_dir().unwrap_or_default(), roaming.join(r"Microsoft\Windows\Start Menu\Programs"), roaming.join(r"Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar")];
    let inside = |d: &Path| std::fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()).collect::<Vec<_>>();
    // The Start menu can have folders, and someone may have put Decant in one.
    places.iter().flat_map(|d| inside(d)).flat_map(|p| if p.is_dir() && p.ancestors().any(|a| a.ends_with("Start Menu")) { inside(&p) } else { vec![p] })
        .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("lnk"))).collect()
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
            let Some(icon) = handle(&pixels, GetSystemMetricsForDpi(metric, dpi)) else { continue };
            let old = SendMessageW(window, WM_SETICON, Some(WPARAM(which as usize)), Some(LPARAM(icon.0 as isize)));
            // The first one belongs to the program itself, and destroying that does nothing.
            if old.0 != 0 { let _ = DestroyIcon(HICON(old.0 as _)); }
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
    let (known, exe) = (icon.exists(), std::env::current_exe().map_err(|e| e.to_string())?);
    if !known {
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        std::fs::write(&icon, &bytes).map_err(|e| e.to_string())?;
    }
    // Nothing here is worth a message: at worst, a shortcut keeps its old picture.
    unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); }
    let links = shortcuts(&app);
    if !known { for l in &links { let _ = relabel(l, &exe, &icon); } }
    for old in std::fs::read_dir(&dir).into_iter().flatten().flatten().map(|e| e.path()) {
        let ours = old.file_name().is_some_and(|n| n.to_string_lossy().starts_with("icon-")) && old.extension().is_some_and(|x| x == "ico");
        if ours && old != icon && !known { let _ = std::fs::remove_file(old); }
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
}
