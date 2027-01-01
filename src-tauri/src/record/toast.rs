//! A small card in the top right corner of the screen, which goes away by itself. It's on the display that's being played or worked on.

// From Crust, https://github.com/kleo6647/Crust, changed to fit Decant.
// MIT License, Copyright (c) 2026 kleo6647. The full licence is in THIRD_PARTY.md.

use std::path::PathBuf;
use std::sync::mpsc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::DwmFlush;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Graphics::GdiPlus::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{w, HSTRING, PCWSTR};
// Windows has an Ok of its own here.
use std::result::Result::Ok;

type Result<T> = windows::core::Result<T>;

/// What a card is about. It decides the mark on the picture.
#[derive(Clone, Copy, PartialEq)]
pub enum Kind { Done, Bad, Live }

// Sizes are for a 96 DPI screen and scaled when used.
const HEIGHT: f32 = 82.0;
const ROUND: f32 = 16.0;
const PAD: f32 = 12.0;
/// Between the card and the edges of the screen.
const EDGE: f32 = 16.0;
/// Room for the shadow.
const SHADOW: f32 = 22.0;
const THUMB: (f32, f32) = (103.0, 58.0);
const ICON: f32 = 46.0;
const TEXT: (f32, f32) = (120.0, 250.0);
const SLIDE: f32 = 46.0;

// In seconds.
const IN: f32 = 0.6;
const HOLD: f32 = 2.4;
/// Time enough to click it.
const HOLD_CLICKABLE: f32 = 4.5;
const OUT: f32 = 0.26;

/// Shows it on its own thread. A click on it shows the file `click` in its folder.
pub fn show(kind: Kind, title: String, detail: String, colour: u32, click: Option<PathBuf>) -> JoinHandle<()> {
    std::thread::spawn(move || {
        if let Err(e) = unsafe { run(kind, &title, &detail, colour, click) } {
            super::log(&format!("Notification: {}", e.message()));
        }
    })
}

/// How visible it is (0 to 1) at a time.
fn visible(t: f32, hold: f32) -> f32 {
    let gone = ((t - IN - hold) / OUT).clamp(0.0, 1.0);
    (t / 0.16).clamp(0.0, 1.0) * (1.0 - gone * gone)
}
/// How far a movement is (0 to 1) that begins at `from`, fast at first and slower at its end.
fn part(t: f32, from: f32, seconds: f32) -> f32 {
    let left = 1.0 - ((t - from) / seconds).clamp(0.0, 1.0);
    1.0 - left * left * left
}
/// The same, but it goes a little too far and comes back.
fn spring(t: f32, from: f32, seconds: f32) -> f32 {
    let x = ((t - from) / seconds).clamp(0.0, 1.0);
    if x >= 1.0 { return 1.0 }
    1.0 - (-6.5 * x).exp() * (1.9 * std::f32::consts::PI * x).cos()
}

/// The display that's being looked at: the game's, or the one with the window in front. Gives the part that may be used and its scale.
fn place() -> (RECT, f32) {
    unsafe {
        let game = super::game::display();
        let monitor = game.unwrap_or_else(|| MonitorFromWindow(GetForegroundWindow(), MONITOR_DEFAULTTOPRIMARY));
        let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        let _ = GetMonitorInfoW(monitor, &mut info);
        let (mut x, mut y) = (96, 96);
        let _ = GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut x, &mut y);
        (if game.is_some() { info.rcMonitor } else { info.rcWork }, x as f32 / 96.0)
    }
}

unsafe extern "system" fn on_message(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}

/// A look at the clip itself says more than its name. But reading one takes a second while a game keeps the PC busy, so the card doesn't
/// wait for it: this wakes the card up when it's there.
fn look(clip: PathBuf, scale: f32) -> mpsc::Receiver<image::RgbaImage> {
    let (tell, seen) = mpsc::channel();
    let card = unsafe { GetCurrentThreadId() };
    std::thread::spawn(move || {
        let Some(i) = crate::video::frame(&clip, 0.5).ok().and_then(|b| image::load_from_memory(&b).ok()) else { return };
        if tell.send(thumb(&i, scale)).is_ok() { let _ = unsafe { PostThreadMessageW(card, WM_NULL, WPARAM(0), LPARAM(0)) }; }
    });
    seen
}
fn thumb(i: &image::DynamicImage, scale: f32) -> image::RgbaImage {
    let fit = |size: f32| (size * scale).round() as u32;
    i.resize_to_fill(fit(THUMB.0), fit(THUMB.1), image::imageops::FilterType::Triangle).to_rgba8()
}

unsafe fn run(kind: Kind, title: &str, detail: &str, colour: u32, click: Option<PathBuf>) -> Result<()> {
    unsafe {
        let mut gdi_plus = 0;
        let input = GdiplusStartupInput { GdiplusVersion: 1, ..Default::default() };
        GdiplusStartup(&mut gdi_plus, &input, std::ptr::null_mut());
        let dc = CreateCompatibleDC(None);
        let (area, scale) = place();
        let result = Card::new(dc, scale, kind, title, detail, colour, click.is_some()).and_then(|mut card| {
            let old = SelectObject(dc, card.bitmap.into());
            let picture = click.clone().map(|p| look(p, scale));
            let result = animate(dc, &mut card, area, click, picture);
            SelectObject(dc, old);
            result
        });
        let _ = DeleteDC(dc);
        GdiplusShutdown(gdi_plus);
        result
    }
}

/// A picture for GDI+, which keeps hold of the pixels it's made of.
struct Art { image: *mut GpBitmap, _px: Vec<u8>, w: f32, h: f32 }
impl Art {
    unsafe fn new(mut px: image::RgbaImage) -> Self {
        const STRAIGHT: i32 = 0x26200A;
        px.pixels_mut().for_each(|p| p.0.swap(0, 2));
        let (w, h) = px.dimensions();
        let (data, mut image) = (px.into_raw(), std::ptr::null_mut());
        unsafe { GdipCreateBitmapFromScan0(w as i32, h as i32, w as i32 * 4, STRAIGHT, Some(data.as_ptr()), &mut image); }
        Art { image, _px: data, w: w as f32, h: h as f32 }
    }
}
impl Drop for Art { fn drop(&mut self) { unsafe { GdipDisposeImage(self.image as _); } } }

/// The card and everything needed to draw it again while it moves.
struct Card {
    bitmap: HBITMAP,
    size: SIZE,
    image: *mut GpBitmap,
    graphics: *mut GpGraphics,
    /// Each line of the text with its font, colour and height.
    texts: [(HSTRING, *mut GpFont, u32, f32); 2],
    format: *mut GpStringFormat,
    icon: Option<Art>,
    /// It's about a clip, so there's room for a picture of it, which comes a little later.
    wide: bool,
    thumb: Option<Art>,
    kind: Kind,
    colour: u32,
    text: f32,
    scale: f32,
}

type Path = *mut GpPath;
unsafe fn rounded(x: f32, y: f32, w: f32, h: f32, r: f32) -> Path {
    unsafe {
        let (mut path, d) = (std::ptr::null_mut(), (r * 2.0).min(w).min(h));
        GdipCreatePath(FillModeAlternate, &mut path);
        for (x, y, from) in [(x, y, 180.0), (x + w - d, y, 270.0), (x + w - d, y + h - d, 0.0), (x, y + h - d, 90.0)] { GdipAddPathArc(path, x, y, d, d, from, 90.0); }
        GdipClosePathFigure(path);
        path
    }
}

/// The first of these fonts that's on this PC. Some people take Windows' own away, and a card without words says nothing.
unsafe fn family(names: &[PCWSTR]) -> *mut GpFontFamily {
    unsafe {
        let mut found = std::ptr::null_mut();
        if !names.iter().any(|n| GdipCreateFontFamilyFromName(*n, std::ptr::null_mut(), &mut found).0 == 0 && !found.is_null()) {
            found = std::ptr::null_mut();
            GdipGetGenericFontFamilySansSerif(&mut found);
        }
        found
    }
}

impl Card {
    unsafe fn new(dc: HDC, scale: f32, kind: Kind, title: &str, detail: &str, colour: u32, wide: bool) -> Result<Self> {
        unsafe {
            let fit = |size: f32| (size * scale).round() as u32;
            // Beside a picture of the clip the icon only says who's talking.
            let side = if wide { 17.0 } else { ICON };
            let icon = crate::icon::pixels(64).and_then(|p| image::RgbaImage::from_raw(64, 64, p))
                .map(|i| Art::new(image::imageops::resize(&i, fit(side), fit(side), image::imageops::FilterType::Lanczos3)));

            let mut graphics = std::ptr::null_mut();
            GdipCreateFromHDC(dc, &mut graphics);
            let mut long = 0f32;
            let plain = w!("Segoe UI");
            let texts = [(title, &[w!("Segoe UI Semibold"), plain][..], 0xFFFFFF, 15.5), (detail, &[plain][..], 0xC4C6CC, 13.0)].map(|(text, names, color, size)| {
                let (family, mut font, mut bounds) = (family(names), std::ptr::null_mut(), RectF::default());
                GdipCreateFont(family, (size * scale).round(), FontStyleRegular.0, UnitPixel, &mut font);
                GdipDeleteFontFamily(family);
                let (text, room) = (HSTRING::from(text), RectF { X: 0.0, Y: 0.0, Width: 4000.0, Height: 200.0 });
                GdipMeasureString(graphics, &text, -1, font, &room, std::ptr::null(), &mut bounds, &mut 0, &mut 0);
                long = long.max(bounds.Width + if names.len() > 1 && wide { 22.0 * scale } else { 0.0 });
                (text, font, color, bounds.Height)
            });
            GdipDeleteGraphics(graphics);
            // Names that are too long end in dots.
            let mut format = std::ptr::null_mut();
            GdipCreateStringFormat(StringFormatFlagsNoWrap.0, 0, &mut format);
            GdipSetStringFormatTrimming(format, StringTrimmingEllipsisCharacter);

            let text = (long + 4.0 * scale).clamp(TEXT.0 * scale, TEXT.1 * scale);
            let art = if wide { THUMB.0 } else { ICON };
            let size = SIZE { cx: ((SHADOW + PAD + art + 14.0 + 16.0 + EDGE) * scale + text).ceil() as i32, cy: ((EDGE + HEIGHT + SHADOW) * scale).ceil() as i32 };
            let info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: size.cx, biHeight: -size.cy, biPlanes: 1, biBitCount: 32, ..Default::default() },
                ..Default::default()
            };
            let mut pixels = std::ptr::null_mut();
            let bitmap = CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut pixels, None, 0)?;
            const PREMULTIPLIED: i32 = 0xE200B;
            let mut image = std::ptr::null_mut();
            GdipCreateBitmapFromScan0(size.cx, size.cy, size.cx * 4, PREMULTIPLIED, Some(pixels as _), &mut image);
            GdipGetImageGraphicsContext(image as _, &mut graphics);
            GdipSetSmoothingMode(graphics, SmoothingModeAntiAlias);
            GdipSetPixelOffsetMode(graphics, PixelOffsetModeHalf);
            GdipSetInterpolationMode(graphics, InterpolationModeHighQualityBicubic);
            GdipSetTextRenderingHint(graphics, TextRenderingHintAntiAlias);
            Ok(Self { bitmap, size, image, graphics, texts, format, icon, wide, thumb: None, kind, colour, text, scale })
        }
    }

    unsafe fn fill(&self, path: Path, argb: u32) {
        unsafe {
            let mut brush = std::ptr::null_mut();
            GdipCreateSolidFill(argb, &mut brush);
            GdipFillPath(self.graphics, brush as _, path);
            GdipDeleteBrush(brush as _);
            GdipDeletePath(path);
        }
    }
    unsafe fn stroke(&self, path: Path, argb: u32, wide: f32) {
        unsafe {
            let mut pen = std::ptr::null_mut();
            GdipCreatePen1(argb, wide, UnitPixel, &mut pen);
            GdipSetPenLineCap197819(pen, LineCapRound, LineCapRound, DashCapRound);
            GdipSetPenLineJoin(pen, LineJoinRound);
            GdipDrawPath(self.graphics, pen, path);
            GdipDeletePen(pen);
            GdipDeletePath(path);
        }
    }

    /// Draws how it looks a number of seconds after it appeared.
    unsafe fn draw(&self, t: f32) {
        unsafe {
            let k = self.scale;
            GdipGraphicsClear(self.graphics, 0);
            // It slides inside its own window, so nothing of it is ever seen on the next display.
            let (x, y) = ((SHADOW + (1.0 - spring(t, 0.0, 0.55)) * SLIDE) * k, EDGE * k);
            let (w, h) = (self.size.cx as f32 - (SHADOW + EDGE) * k, HEIGHT * k);
            for n in (1..=7).rev() {
                let out = n as f32 * 2.4 * k;
                self.fill(rounded(x - out, y - out + 5.0 * k, w + out * 2.0, h + out * 2.0, ROUND * k + out), 0x0B00_0000);
            }
            self.fill(rounded(x, y, w, h, ROUND * k), 0xF51A_1B1F);
            self.stroke(rounded(x + 0.5 * k, y + 0.5 * k, w - k, h - k, (ROUND - 0.5) * k), 0x30FF_FFFF, k);

            // The picture, and a mark that says how it went.
            let pop = 0.86 + 0.14 * spring(t, 0.06, 0.5);
            let (aw, ah) = if self.wide { ((THUMB.0 * k).round(), (THUMB.1 * k).round()) } else { self.icon.as_ref().map_or((ICON * k, ICON * k), |a| (a.w, a.h)) };
            let (ax, ay) = (x + PAD * k, y + (h - ah) / 2.0);
            let (pw, ph) = (aw * pop, ah * pop);
            let (px, py) = (ax + (aw - pw) / 2.0, ay + (ah - ph) / 2.0);
            if let Some(a) = &self.thumb {
                let mut brush = std::ptr::null_mut();
                GdipCreateTexture(a.image as _, WrapModeClamp, &mut brush);
                GdipTranslateTextureTransform(brush, px, py, MatrixOrderPrepend);
                GdipScaleTextureTransform(brush, pop, pop, MatrixOrderPrepend);
                let path = rounded(px, py, pw, ph, 8.0 * k);
                GdipFillPath(self.graphics, brush as _, path);
                GdipDeleteBrush(brush as _);
                GdipDeletePath(path);
                self.stroke(rounded(px + 0.5, py + 0.5, pw - 1.0, ph - 1.0, 8.0 * k), 0x38FF_FFFF, k);
            } else if self.wide {
                self.fill(rounded(px, py, pw, ph, 8.0 * k), 0xFF2A_2C33);
                self.stroke(rounded(px + 0.5, py + 0.5, pw - 1.0, ph - 1.0, 8.0 * k), 0x38FF_FFFF, k);
            } else if let Some(a) = &self.icon { GdipDrawImageRect(self.graphics, a.image as _, px, py, pw, ph); }

            let there = spring(t, 0.16, 0.46).max(0.0);
            let (r, cx, cy) = (11.0 * k * there, ax + aw - 3.0 * k, ay + ah - 3.0 * k);
            if r > 0.5 {
                let (face, ink) = match self.kind { Kind::Done => (self.colour, if light(self.colour) { 0xFF17_120A } else { 0xFFFF_FFFF }), _ => (0xE5_3E36, 0xFFFF_FFFF) };
                let ring = r + 3.0 * k;
                self.fill(rounded(cx - ring, cy - ring, ring * 2.0, ring * 2.0, ring), 0xFF1A_1B1F);
                self.fill(rounded(cx - r, cy - r, r * 2.0, r * 2.0, r), 0xFF00_0000 | face);
                let drawn = part(t, 0.3, 0.26);
                let mut path = std::ptr::null_mut();
                GdipCreatePath(FillModeAlternate, &mut path);
                match self.kind {
                    // The tick is written, short stroke first.
                    Kind::Done if drawn > 0.02 => {
                        let (a, b, c) = ((-4.6, 0.3), (-1.5, 3.4), (4.7, -3.2));
                        let (one, two) = ((drawn / 0.35).min(1.0), ((drawn - 0.35) / 0.65).max(0.0));
                        let on = |p: (f32, f32), q: (f32, f32), s: f32| (cx + (p.0 + (q.0 - p.0) * s) * k, cy + (p.1 + (q.1 - p.1) * s) * k);
                        let (p, q, z) = (on(a, b, 0.0), on(a, b, one), on(b, c, two));
                        GdipAddPathLine(path, p.0, p.1, q.0, q.1);
                        if two > 0.0 { GdipAddPathLine(path, q.0, q.1, z.0, z.1); }
                        self.stroke(path, ink, 2.3 * k);
                    }
                    Kind::Bad => {
                        GdipAddPathLine(path, cx, cy - 4.6 * k, cx, cy + 0.9 * k);
                        self.stroke(path, ink, 2.3 * k);
                        self.fill(rounded(cx - 1.3 * k, cy + 3.3 * k, 2.6 * k, 2.6 * k, 1.3 * k), ink);
                    }
                    Kind::Live => { GdipDeletePath(path); self.fill(rounded(cx - 4.0 * k, cy - 4.0 * k, 8.0 * k, 8.0 * k, 4.0 * k), ink); }
                    _ => { GdipDeletePath(path); }
                }
            }

            // The words follow a moment later.
            let left = x + PAD * k + aw + 14.0 * k;
            let tall = self.texts[0].3 + if self.texts[1].0.is_empty() { 0.0 } else { self.texts[1].3 };
            let mut top = y + (h - tall) / 2.0;
            for (n, (text, font, color, height)) in self.texts.iter().enumerate() {
                let shown = part(t, 0.12 + n as f32 * 0.06, 0.34);
                let mut from = left + (1.0 - shown) * 14.0 * k;
                if let (0, true, Some(a)) = (n, self.wide, &self.icon) {
                    GdipDrawImageRect(self.graphics, a.image as _, from + 2.0 * k, top + (height - a.h) / 2.0, a.w, a.h);
                    from += a.w + 4.0 * k;
                }
                let mut front = std::ptr::null_mut();
                GdipCreateSolidFill(((shown * 255.0) as u32) << 24 | color, &mut front);
                let place = RectF { X: from, Y: top, Width: left + self.text - from + (1.0 - shown) * 14.0 * k, Height: height + 2.0 };
                GdipDrawString(self.graphics, text, -1, *font, &place, self.format, front as _);
                GdipDeleteBrush(front as _);
                top += height;
            }
            GdipFlush(self.graphics, FlushIntentionSync);
        }
    }
}
fn light(c: u32) -> bool { let [b, g, r, _] = c.to_le_bytes().map(f32::from); r * 0.299 + g * 0.587 + b * 0.114 > 140.0 }

impl Drop for Card {
    fn drop(&mut self) {
        unsafe {
            for (_, font, ..) in &self.texts { GdipDeleteFont(*font); }
            GdipDeleteStringFormat(self.format);
            GdipDeleteGraphics(self.graphics);
            GdipDisposeImage(self.image as _);
            let _ = DeleteObject(self.bitmap.into());
        }
    }
}

unsafe fn animate(dc: HDC, card: &mut Card, area: RECT, click: Option<PathBuf>, picture: Option<mpsc::Receiver<image::RgbaImage>>) -> Result<()> {
    unsafe {
        let (class, size) = (w!("DecantNotification"), card.size);
        let instance: HINSTANCE = GetModuleHandleW(None)?.into();
        RegisterClassW(&WNDCLASSW {
            lpfnWndProc: Some(on_message),
            hInstance: instance,
            hCursor: LoadCursorW(None, IDC_HAND)?,
            lpszClassName: class,
            ..Default::default()
        });
        // A new one takes the place of the last one, also one from an earlier Decant.
        let replaced = FindWindowW(class, PCWSTR::null()).ok();
        // It never takes the keyboard away from the game.
        let mut style = WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
        // Clicks go through it to a game, so shooting can't open a folder.
        let click = click.filter(|_| super::game::current().is_none());
        if click.is_none() {
            style |= WS_EX_TRANSPARENT;
        }
        let hold = if click.is_some() { HOLD_CLICKABLE } else { HOLD };
        let window = CreateWindowExW(style, class, w!("Decant"), WS_POPUP, 0, 0, size.cx, size.cy, None, None, Some(instance), None)?;

        // Seen on the monitor, but not in clips. Windows before 10 version 2004 can't, and then it is in them.
        let _ = SetWindowDisplayAffinity(window, WDA_EXCLUDEFROMCAPTURE);

        let to = POINT { x: area.right - size.cx, y: area.top };
        let start = Instant::now();
        // It does not come in again when one is there already.
        let begin = if replaced.is_some() { IN } else { 0.0 };
        let (mut last, mut finished) = (None, false);
        loop {
            let mut message = MSG::default();
            while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
                DispatchMessageW(&message);
                if let (WM_LBUTTONUP, Some(clip)) = (message.message, &click) {
                    // Explorer may take a moment to answer, and the card goes at once.
                    let clip = clip.clone();
                    std::thread::spawn(move || if let Err(e) = tauri_plugin_opener::reveal_item_in_dir(&clip) { super::log(&format!("Notification: {e}")) });
                    let _ = DestroyWindow(window);
                }
            }
            let t = begin + start.elapsed().as_secs_f32();
            if t >= IN + hold + OUT || !IsWindow(Some(window)).as_bool() {
                break;
            }
            let now = (visible(t, hold) * 255.0) as u8;
            let arrived = picture.as_ref().and_then(|p| p.try_recv().ok()).map(|i| card.thumb = Some(Art::new(i))).is_some();
            if last != Some(now) || !finished || arrived {
                // Leaving only fades what is there.
                if !finished || arrived {
                    card.draw(t);
                    finished = t >= IN;
                }
                let blend = BLENDFUNCTION {
                    BlendOp: AC_SRC_OVER as u8,
                    SourceConstantAlpha: now,
                    AlphaFormat: AC_SRC_ALPHA as u8,
                    ..Default::default()
                };
                let from = POINT::default();
                UpdateLayeredWindow(window, None, Some(&to), Some(&size), Some(dc), Some(&from), COLORREF(0), Some(&blend), ULW_ALPHA)?;
                if last.is_none() {
                    let _ = ShowWindow(window, SW_SHOWNOACTIVATE);
                    if let Some(old) = replaced {
                        let _ = PostMessageW(Some(old), WM_CLOSE, WPARAM(0), LPARAM(0));
                    }
                }
                last = Some(now);
            }
            if finished && t < IN + hold {
                // Asleep while it stands still. A message wakes it when a new one replaces it.
                let left = ((IN + hold - t) * 1000.0) as u32 + 1;
                MsgWaitForMultipleObjects(None, false, left, QS_ALLINPUT);
            } else {
                // In step with the monitor while it moves, but at most about 120 times a second.
                std::thread::sleep(Duration::from_millis(6));
                let _ = DwmFlush();
            }
        }
        let _ = DestroyWindow(window);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_is_always_a_font() {
        unsafe {
            let (mut gdi_plus, input) = (0, GdiplusStartupInput { GdiplusVersion: 1, ..Default::default() });
            GdiplusStartup(&mut gdi_plus, &input, std::ptr::null_mut());
            for names in [&[w!("Segoe UI Semibold")][..], &[w!("No Such Font 123")], &[]] {
                let (found, mut font) = (family(names), std::ptr::null_mut());
                assert!(!found.is_null());
                assert_eq!(GdipCreateFont(found, 15.0, FontStyleRegular.0, UnitPixel, &mut font).0, 0);
                GdipDeleteFont(font);
                GdipDeleteFontFamily(found);
            }
            GdiplusShutdown(gdi_plus);
        }
    }
    /// The card is measured and drawn before there's a picture, and doesn't change size when one comes.
    #[test]
    fn a_picture_can_come_later() {
        unsafe {
            let (mut gdi_plus, input) = (0, GdiplusStartupInput { GdiplusVersion: 1, ..Default::default() });
            GdiplusStartup(&mut gdi_plus, &input, std::ptr::null_mut());
            let dc = CreateCompatibleDC(None);
            {
                let mut card = Card::new(dc, 1.5, Kind::Done, "Clip saved", "Clip", 0xf0a81e, true).unwrap();
                card.draw(2.0);
                let i = thumb(&image::DynamicImage::new_rgb8(1280, 720), card.scale);
                assert_eq!(i.dimensions(), ((THUMB.0 * 1.5_f32).round() as u32, (THUMB.1 * 1.5_f32).round() as u32));
                card.thumb = Some(Art::new(i));
                card.draw(2.0);
                let plain = Card::new(dc, 1.5, Kind::Done, "Clip saved", "Clip", 0xf0a81e, false).unwrap();
                assert!(card.size.cx > plain.size.cx && card.size.cy == plain.size.cy);
            }
            let _ = DeleteDC(dc);
            GdiplusShutdown(gdi_plus);
        }
    }
    /// Draws the card into files, since it's kept out of screenshots on purpose: DECANT_DRAW=a folder, DECANT_CLIP=a video
    #[test]
    #[ignore]
    fn it_can_be_looked_at() {
        unsafe {
            let (mut gdi_plus, input) = (0, GdiplusStartupInput { GdiplusVersion: 1, ..Default::default() });
            GdiplusStartup(&mut gdi_plus, &input, std::ptr::null_mut());
            let to = PathBuf::from(std::env::var("DECANT_DRAW").unwrap());
            crate::icon::wear_for_test(&image::open("icons/icon.png").unwrap());
            let dc = CreateCompatibleDC(None);
            let seen = crate::video::frame(std::path::Path::new(&std::env::var("DECANT_CLIP").unwrap()), 0.5).ok().and_then(|b| image::load_from_memory(&b).ok());
            for (name, kind, title, detail, wide, seen, t) in [
                ("done", Kind::Done, "Clip saved", "Clip 2027-01-01 16.40.12 with a long name that goes on", true, seen.clone(), 2.0), ("arriving", Kind::Done, "Clip saved", "Clip 2027-01-01 16.40.12", true, seen, 0.2),
                ("waiting", Kind::Done, "Clip saved", "Clip 2027-01-01 16.40.12", true, None, 2.0),
                ("bad", Kind::Bad, "Clip not saved", "There's nothing to save yet.", false, None, 2.0), ("live", Kind::Live, "Recording", "Press Ctrl+F9 to stop", false, None, 2.0),
            ] {
                let mut card = Card::new(dc, 2.0, kind, title, detail, 0xf0a81e, wide).unwrap();
                card.thumb = seen.map(|i| Art::new(thumb(&i, 2.0)));
                card.draw(t);
                let (w, h) = (card.size.cx as u32, card.size.cy as u32);
                let mut data = BitmapData::default();
                GdipBitmapLockBits(card.image, &Rect { X: 0, Y: 0, Width: w as i32, Height: h as i32 }, 1, 0xE200B, &mut data);
                let pixels = std::slice::from_raw_parts(data.Scan0 as *const u32, (w * h) as usize);
                // Over the kind of bright picture that would hide it.
                let shown = image::RgbImage::from_fn(w, h, |x, y| {
                    let [b, g, r, a] = pixels[(y * w + x) as usize].to_le_bytes();
                    let back = if (x / 24 + y / 24) % 2 == 0 { 225 } else { 150 };
                    image::Rgb([r, g, b].map(|v| (v as u32 + back * (255 - a as u32) / 255).min(255) as u8))
                });
                GdipBitmapUnlockBits(card.image, &mut data);
                shown.save(to.join(format!("toast-{name}.png"))).unwrap();
            }
        }
    }
}
