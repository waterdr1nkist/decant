//! Handing finished files to other apps: dragging them out of the window, and copying them.
//! Only a copy is ever offered, so no app can take the file itself away.

use crate::proc::Res;
use serde::Serialize;
use std::cell::RefCell;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Sender};
use std::time::Duration;
use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Foundation::{GlobalFree, HANDLE, HGLOBAL, HWND, LPARAM, POINT, WPARAM};
use windows::Win32::System::Com::{CoInitializeEx, CoTaskMemFree, CoUninitialize, IDataObject, COINIT_APARTMENTTHREADED, DVASPECT_CONTENT, FORMATETC, STGMEDIUM, STGMEDIUM_0, TYMED_HGLOBAL};
use windows::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, RegisterClipboardFormatW, SetClipboardData};
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows::Win32::System::Ole::{CF_HDROP, DROPEFFECT_COPY, DROPEFFECT_LINK, DROPEFFECT_NONE};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_ESCAPE, VK_LBUTTON, VK_RBUTTON};
use windows::Win32::UI::Shell::{Common::ITEMIDLIST, BHID_DataObject, SHCreateShellItemArrayFromIDLists, SHDoDragDrop, SHParseDisplayName, StrCmpLogicalW, CFSTR_PREFERREDDROPEFFECT, DROPFILES};
use windows::Win32::UI::WindowsAndMessaging::*;

/// COM for as long as this lives, on a thread that's shared with other work.
pub struct Com(bool);
impl Com {
    pub fn start() -> Self { Self(unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok()) }
}
impl Drop for Com {
    fn drop(&mut self) { if self.0 { unsafe { CoUninitialize() } } }
}

/// A file the way the shell names it. It's plain memory, so one thread can make it and another use it.
pub struct Item(pub *mut ITEMIDLIST);
// SAFETY: nothing in it belongs to a thread.
unsafe impl Send for Item {}
impl Drop for Item {
    fn drop(&mut self) { unsafe { CoTaskMemFree(Some(self.0 as _)) } }
}

pub fn items(paths: &[PathBuf]) -> Res<Vec<Item>> {
    let _com = Com::start();
    paths.iter().map(|p| {
        let gone = || format!("{} was moved or deleted.", p.file_name().unwrap_or_default().to_string_lossy());
        if std::fs::symlink_metadata(p).is_err() { return Err(gone()); }
        let mut id = std::ptr::null_mut();
        // The shell only knows backslashes; this turns them round.
        let whole = std::path::absolute(p).map_err(|_| gone())?;
        unsafe { SHParseDisplayName(&HSTRING::from(whole.as_path()), None, &mut id, 0, None) }.map_err(|_| gone())?;
        Ok(Item(id))
    }).collect()
}

/// Memory of the kind the clipboard and drags pass around. Whoever is handed it frees it.
pub fn block(bytes: &[u8]) -> windows::core::Result<HGLOBAL> {
    unsafe {
        let mem = GlobalAlloc(GMEM_MOVEABLE, bytes.len())?;
        let to = GlobalLock(mem) as *mut u8;
        if to.is_null() { let _ = GlobalFree(Some(mem)); return Err(windows::core::Error::from_thread()); }
        // SAFETY: the block was just made this long.
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), to, bytes.len());
        let _ = GlobalUnlock(mem);
        Ok(mem)
    }
}

/// The list of files as every program reads it (CF_HDROP): a header, then each path, then an empty one.
pub fn list(paths: &[PathBuf]) -> Vec<u8> {
    let head = DROPFILES { pFiles: size_of::<DROPFILES>() as u32, fWide: true.into(), ..Default::default() };
    // SAFETY: the header is plain numbers without gaps.
    let mut out = unsafe { std::slice::from_raw_parts(&head as *const _ as *const u8, size_of::<DROPFILES>()) }.to_vec();
    for p in paths { out.extend(p.as_os_str().encode_wide().chain([0]).flat_map(u16::to_le_bytes)); }
    out.extend([0, 0]);
    out
}

/// What the files look like to the app they're dropped on: the same thing Explorer hands out.
pub fn data(items: &[Item], paths: &[PathBuf], force: bool) -> windows::core::Result<IDataObject> {
    let ids: Vec<*const ITEMIDLIST> = items.iter().map(|i| i.0 as _).collect();
    let files = FORMATETC { cfFormat: CF_HDROP.0, ptd: std::ptr::null_mut(), dwAspect: DVASPECT_CONTENT.0, lindex: -1, tymed: TYMED_HGLOBAL.0 as u32 };
    unsafe {
        let data: IDataObject = SHCreateShellItemArrayFromIDLists(&ids)?.BindToHandler(None, &BHID_DataObject)?;
        if force {
            let medium = STGMEDIUM { tymed: TYMED_HGLOBAL.0 as u32, u: STGMEDIUM_0 { hGlobal: block(&list(paths))? }, ..Default::default() };
            data.SetData(&files, &medium, true)?;
        }
        Ok(data)
    }
}

/// What became of a drag: another app took it, it was dropped back on Decant, or it was let go of.
#[derive(Serialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum Dropped { Taken, Home, Nowhere }

struct Drag { items: Vec<Item>, paths: Vec<PathBuf>, window: isize, tell: Sender<Res<Dropped>> }
thread_local! { static NEXT: RefCell<Option<Drag>> = const { RefCell::new(None) }; }

/// Lets the person drag these files into any other app. Comes back once they've let go.
pub fn drag(window: &tauri::WebviewWindow, paths: Vec<PathBuf>) -> Res<Dropped> {
    let (tell, told) = channel();
    let next = Drag { items: items(&paths)?, paths, window: window.hwnd().map_err(|e| e.to_string())?.0 as isize, tell };
    window.run_on_main_thread(move || {
        NEXT.with_borrow_mut(|n| *n = Some(next));
        // Windows runs a message loop of its own until the drag ends. Started right here, inside Tauri's,
        // it would hold up everything Tauri sends the page. The timer goes off once Tauri is idle again.
        unsafe { SetTimer(None, 0, 1, Some(begin)) };
    }).map_err(|e| e.to_string())?;
    let end = told.recv().unwrap_or(Ok(Dropped::Nowhere));
    // The page hears about a drop on our own window through Tauri's queue. One more trip through the
    // queue makes sure it hears that before it hears the drag is over.
    let (tell, told) = channel();
    let _ = window.run_on_main_thread(move || { let _ = tell.send(()); });
    let _ = told.recv_timeout(Duration::from_secs(2));
    end
}

unsafe extern "system" fn begin(_: HWND, _: u32, timer: usize, _: u32) {
    let _ = KillTimer(None, timer);
    let Some(d) = NEXT.with_borrow_mut(Option::take) else { return };
    // Let go already? Then the drag would drop at once, on whatever is under the pointer.
    let button = if GetSystemMetrics(SM_SWAPBUTTON) != 0 { VK_RBUTTON } else { VK_LBUTTON };
    let r = if GetAsyncKeyState(button.0.into()) < 0 { carry(&d.items, &d.paths, HWND(d.window as _)) } else { Ok(Dropped::Nowhere) };
    let _ = d.tell.send(r);
}

pub fn carry(items: &[Item], paths: &[PathBuf], window: HWND) -> Res<Dropped> {
    unsafe {
        // Keys go to the page, which is another process, so the drag never hears Esc by itself.
        let esc = SetTimer(None, 0, 30, Some(escape));
        // Without a source of our own, Windows adds its usual picture and the "Copy to" label.
        let end = data(items, paths, false).and_then(|f| SHDoDragDrop(Some(window), &f, None, DROPEFFECT_COPY));
        let _ = KillTimer(None, esc);
        match end {
            Ok(DROPEFFECT_NONE) => Ok(Dropped::Nowhere),
            Ok(_) => Ok(if over_us() { Dropped::Home } else { Dropped::Taken }),
            Err(_) => Err("Windows couldn't start dragging. Use Copy instead.".into()),
        }
    }
}

unsafe extern "system" fn escape(_: HWND, _: u32, _: usize, _: u32) {
    if GetAsyncKeyState(VK_ESCAPE.0.into()) < 0 {
        let _ = PostThreadMessageW(GetCurrentThreadId(), WM_KEYDOWN, WPARAM(VK_ESCAPE.0.into()), LPARAM(1));
    }
}

/// Whether the pointer is over one of Decant's own windows. The page inside belongs to another process, so this asks about the window around it.
fn over_us() -> bool {
    let (mut at, mut owner) = (POINT::default(), 0);
    unsafe {
        let _ = GetCursorPos(&mut at);
        GetWindowThreadProcessId(GetAncestor(WindowFromPoint(at), GA_ROOT), Some(&mut owner));
    }
    owner == std::process::id()
}

/// Copies files the way Explorer does, so Ctrl+V works in Explorer, chats and email. They stay copied after Decant closes.
pub fn copy(paths: &[PathBuf]) -> Res {
    if let Some(p) = paths.iter().find(|p| std::fs::symlink_metadata(p).is_err()) {
        return Err(format!("{} was moved or deleted.", p.file_name().unwrap_or_default().to_string_lossy()));
    }
    if paths.is_empty() { return Ok(()); }
    let put = || unsafe {
        // Everything goes in while the clipboard is open once, so no other app can catch it half done.
        let owner = CreateWindowExW(WINDOW_EX_STYLE(0), w!("STATIC"), PCWSTR::null(), WINDOW_STYLE(0), 0, 0, 0, 0, Some(HWND_MESSAGE), None, None, None)?;
        let r = OpenClipboard(Some(owner)).and_then(|()| {
            let put = |format: u32, bytes: &[u8]| {
                let mem = block(bytes)?;
                SetClipboardData(format, Some(HANDLE(mem.0))).map(drop).inspect_err(|_| { let _ = GlobalFree(Some(mem)); })
            };
            let r = EmptyClipboard()
                .and_then(|()| put(CF_HDROP.0.into(), &list(paths)))
                .and_then(|()| put(RegisterClipboardFormatW(CFSTR_PREFERREDDROPEFFECT), &(DROPEFFECT_COPY | DROPEFFECT_LINK).0.to_le_bytes()));
            let _ = CloseClipboard();
            r
        });
        let _ = DestroyWindow(owner);
        r
    };
    // Another app may have the clipboard open for a moment.
    for _ in 0..20 {
        if put().is_ok() { return Ok(()); }
        std::thread::sleep(Duration::from_millis(50));
    }
    Err("Another app is using the clipboard. Try again.".into())
}

/// The order Explorer shows names in, where "page 2" comes before "page 10".
pub fn by_name(a: &Path, b: &Path) -> std::cmp::Ordering {
    unsafe { StrCmpLogicalW(&HSTRING::from(a), &HSTRING::from(b)) }.cmp(&0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::UI::Shell::*;

    fn made(names: &[&str]) -> (tempfile::TempDir, Vec<PathBuf>) {
        let d = tempfile::tempdir().unwrap();
        // Windows answers with long names, and the temporary folder's can be a short one, such as RUNNER~1.
        let long = d.path().canonicalize().unwrap();
        let long = PathBuf::from(long.to_str().unwrap().trim_start_matches(r"\\?\"));
        let paths = names.iter().map(|n| {
            let p = long.join(n);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(&p, "x").unwrap();
            p
        }).collect();
        (d, paths)
    }

    /// The file names in what an app is handed, read the way an app would.
    fn listed(data: &IDataObject) -> Vec<PathBuf> {
        let files = FORMATETC { cfFormat: CF_HDROP.0, ptd: std::ptr::null_mut(), dwAspect: DVASPECT_CONTENT.0, lindex: -1, tymed: TYMED_HGLOBAL.0 as u32 };
        unsafe {
            let medium = data.GetData(&files).unwrap();
            let drop = HDROP(medium.u.hGlobal.0);
            (0..DragQueryFileW(drop, u32::MAX, None)).map(|i| {
                let mut name = vec![0u16; DragQueryFileW(drop, i, None) as usize + 1];
                let n = DragQueryFileW(drop, i, Some(&mut name)) as usize;
                PathBuf::from(<std::ffi::OsString as std::os::windows::ffi::OsStringExt>::from_wide(&name[..n]))
            }).collect()
        }
    }

    fn items_in(data: &IDataObject) -> Vec<PathBuf> {
        unsafe {
            let all: IShellItemArray = SHCreateShellItemArrayFromDataObject(data).unwrap();
            (0..all.GetCount().unwrap()).map(|i| {
                let name = all.GetItemAt(i).unwrap().GetDisplayName(SIGDN_FILESYSPATH).unwrap();
                let p = PathBuf::from(name.to_string().unwrap());
                CoTaskMemFree(Some(name.0 as _));
                p
            }).collect()
        }
    }

    #[test]
    fn dragged_files_arrive_whole_and_in_order() {
        let _com = Com::start();
        let (_d, paths) = made(&["two words.txt", "café 日本語 🎬.mp4", "other place/b.png"]);
        let data = data(&items(&paths).unwrap(), &paths, false).unwrap();
        assert_eq!(listed(&data), paths);
        assert_eq!(items_in(&data), paths);
        assert!(items(&[PathBuf::from("C:/not here.txt")]).is_err());
    }

    #[test]
    fn copied_files_read_back_as_they_were() {
        let paths = [PathBuf::from(r"C:\a b\café 🎬.mp4"), PathBuf::from(r"D:\two.txt")];
        let mem = block(&list(&paths)).unwrap();
        let drop = HDROP(mem.0);
        let back: Vec<PathBuf> = (0..unsafe { DragQueryFileW(drop, u32::MAX, None) }).map(|i| {
            let mut name = [0u16; 300];
            let n = unsafe { DragQueryFileW(drop, i, Some(&mut name)) } as usize;
            String::from_utf16_lossy(&name[..n]).into()
        }).collect();
        unsafe { let _ = GlobalFree(Some(mem)); }
        assert_eq!(back, paths);
    }

    #[test]
    fn names_sort_like_explorer() {
        let mut n: Vec<PathBuf> = ["page 10.png", "Page 2.png", "page 1.png"].iter().map(PathBuf::from).collect();
        n.sort_by(|a, b| by_name(a, b));
        assert_eq!(n, ["page 1.png", "Page 2.png", "page 10.png"].map(PathBuf::from));
    }
}
