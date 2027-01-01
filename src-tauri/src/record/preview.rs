//! A live picture of what would be recorded.
//!
//! The page asks for one frame at a time and gets the newest. It's made the right size on the graphics card, so little is copied,
//! and the capture ends by itself soon after nobody asks any more.

use super::video::{create_device, Converter};
use super::{game, lock, Source};
use crate::proc::Res;
use std::sync::{mpsc, Mutex};
use std::time::{Duration, Instant};
use windows::core::{Interface, Result};
use windows::Foundation::{TimeSpan, TypedEventHandler};
use windows::Graphics::Capture::*;
use windows::Graphics::DirectX::{Direct3D11::IDirect3DDevice, DirectXPixelFormat};
use windows::Graphics::SizeInt32;
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_NV12, DXGI_SAMPLE_DESC};
use windows::Win32::Graphics::Dxgi::IDXGIDevice;
use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};
use windows::Win32::System::WinRT::Direct3D11::*;

const NONE: &str = "No preview. The window may be minimised or closed.";
const AWAY: &str = "The window is minimised. Restore it to see it here.";
/// How long it goes on without being asked.
const PATIENCE: Duration = Duration::from_secs(2);
/// While a game is in front it gets the graphics card, and the preview only what it takes to follow along.
const BEHIND_A_GAME: u32 = 10;

#[derive(serde::Deserialize, Clone, Debug)]
pub struct Want {
    pub source: Source,
    pub cursor: bool,
    /// The room there is for it, in pixels.
    pub w: u32,
    pub h: u32,
    pub fps: u32,
}
type Ask = (Want, mpsc::Sender<Res<Vec<u8>>>);
static LIVE: Mutex<Option<(Source, bool, mpsc::Sender<Ask>)>> = Mutex::new(None);

/// The newest frame: the size of the source and of the picture as four numbers, then the picture as NV12. Nothing if it hasn't changed.
pub fn next(want: Want) -> Res<Vec<u8>> {
    if want.source.is_away() { return Err(AWAY.into()) }
    let (reply, wait) = mpsc::channel();
    {
        let mut live = lock(&LIVE);
        let going = live.as_ref().is_some_and(|(s, c, to)| *s == want.source && *c == want.cursor && to.send((want.clone(), reply.clone())).is_ok());
        if !going {
            let (to, asked) = mpsc::channel();
            let _ = to.send((want.clone(), reply));
            *live = Some((want.source.clone(), want.cursor, to));
            std::thread::spawn(move || run(&want.source, want.cursor, &asked));
        }
    }
    wait.recv_timeout(Duration::from_secs(4)).unwrap_or_else(|_| Err(NONE.into()))
}

fn run(source: &Source, cursor: bool, asked: &mpsc::Receiver<Ask>) {
    unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); }
    let mut open = None;
    if session(source, cursor, asked, &mut open).is_err() {
        if let Some(reply) = open.take() { let _: std::result::Result<(), _> = mpsc::Sender::send(&reply, Err(NONE.into())); }
    }
}

/// The size it's shown at: the source's shape, never larger than it is, and even, as colour is stored in 2x2 blocks.
fn room(source: SizeInt32, want: &Want) -> (u32, u32) {
    let (w, h) = (source.Width.max(1) as f32, source.Height.max(1) as f32);
    let k = (want.w as f32 / w).min(want.h as f32 / h).min(1.0);
    let even = |v: f32| ((v * k).round() as u32 & !1).max(16);
    (even(w), even(h))
}

struct Close<'a>(&'a Direct3D11CaptureFramePool, &'a GraphicsCaptureSession);
impl Drop for Close<'_> { fn drop(&mut self) { let _ = self.1.Close(); let _ = self.0.Close(); } }

/// What turns a frame into one of a certain size that the processor can read.
struct Shrink { size: (u32, u32), converter: Converter, small: ID3D11Texture2D, copy: ID3D11Texture2D }
impl Shrink {
    fn new(device: &ID3D11Device, context: &ID3D11DeviceContext, from: SizeInt32, size: (u32, u32)) -> Result<Self> {
        let (w, h) = (from.Width.max(1), from.Height.max(1));
        let converter = Converter::new(device, context, w as u32, h as u32, RECT { left: 0, top: 0, right: w, bottom: h }, size.0, size.1)?;
        let make = |usage, bind: u32, access: u32| unsafe {
            let about = D3D11_TEXTURE2D_DESC {
                Width: size.0, Height: size.1, MipLevels: 1, ArraySize: 1, Format: DXGI_FORMAT_NV12, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                Usage: usage, BindFlags: bind, CPUAccessFlags: access, MiscFlags: 0,
            };
            let mut made = None;
            device.CreateTexture2D(&about, None, Some(&mut made)).map(|_| made.unwrap())
        };
        let small = make(D3D11_USAGE_DEFAULT, D3D11_BIND_RENDER_TARGET.0 as u32, 0)?;
        Ok(Shrink { size, converter, small, copy: make(D3D11_USAGE_STAGING, 0, D3D11_CPU_ACCESS_READ.0 as u32)? })
    }
    fn picture(&mut self, context: &ID3D11DeviceContext, from: SizeInt32, texture: &ID3D11Texture2D) -> Result<Vec<u8>> {
        let (w, h) = (self.size.0 as usize, self.size.1 as usize);
        self.converter.set_input(texture)?;
        self.converter.convert(&self.small, 0)?;
        let mut out = Vec::with_capacity(16 + w * h * 3 / 2);
        for n in [from.Width as u32, from.Height as u32, self.size.0, self.size.1] { out.extend_from_slice(&n.to_le_bytes()); }
        unsafe {
            context.CopyResource(&self.copy, &self.small);
            let mut m = D3D11_MAPPED_SUBRESOURCE::default();
            context.Map(&self.copy, 0, D3D11_MAP_READ, 0, Some(&mut m))?;
            // The colours follow the brightness, at half the height.
            for y in 0..h * 3 / 2 { out.extend_from_slice(std::slice::from_raw_parts((m.pData as *const u8).add(y * m.RowPitch as usize), w)); }
            context.Unmap(&self.copy, 0);
        }
        Ok(out)
    }
}

fn session(source: &Source, cursor: bool, asked: &mpsc::Receiver<Ask>, open: &mut Option<mpsc::Sender<Res<Vec<u8>>>>) -> Result<()> {
    let fail = || windows::core::Error::from(windows::Win32::Foundation::E_FAIL);
    let Ok((mut want, reply)) = asked.recv_timeout(PATIENCE) else { return Ok(()) };
    *open = Some(reply);
    let (device, context) = create_device()?;
    let item = source.item()?;
    let mut size = item.Size()?;
    let winrt: IDirect3DDevice = unsafe { CreateDirect3D11DeviceFromDXGIDevice(&device.cast::<IDXGIDevice>()?) }?.cast()?;
    let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(&winrt, DirectXPixelFormat::B8G8R8A8UIntNormalized, 2, size)?;
    let (tell, arrived) = mpsc::channel();
    pool.FrameArrived(&TypedEventHandler::new(move |_, _| { let _ = tell.send(()); Ok(()) }))?;
    let capture = pool.CreateCaptureSession(&item)?;
    let _ = capture.SetIsBorderRequired(false);
    let _ = capture.SetIsCursorCaptureEnabled(cursor);
    capture.StartCapture()?;
    let _close = Close(&pool, &capture);

    let mut shrink: Option<Shrink> = None;
    let (mut sent, mut looked, mut behind, mut pace) = (None::<Instant>, None::<Instant>, false, 0);
    loop {
        if looked.is_none_or(|t| t.elapsed().as_secs() >= 1) {
            (looked, behind) = (Some(Instant::now()), game::current().is_some());
            if !source.is_there() { return Err(fail()) }
        }
        let fps = want.fps.clamp(1, 120).min(if behind { BEHIND_A_GAME } else { 120 });
        if pace != fps {
            pace = fps;
            // Twice as often as it's needed, so a frame is never missed. Windows 10 decides for itself.
            let _ = capture.SetMinUpdateInterval(TimeSpan { Duration: super::buffer::SECOND / fps as i64 / 2 });
        }
        if let Some(t) = sent { std::thread::sleep((t + Duration::from_secs(1) / fps).saturating_duration_since(Instant::now())); }

        let until = Instant::now() + Duration::from_millis(if sent.is_some() { 500 } else { 1200 });
        let frame = loop {
            let mut newest: Option<Direct3D11CaptureFrame> = None;
            while let Ok(f) = pool.TryGetNextFrame() { if let Some(old) = newest.replace(f) { let _ = old.Close(); } }
            if let Some(f) = newest {
                let now = f.ContentSize()?;
                if now == size { break Some(f) }
                // The window changed size, or the display did.
                let _ = f.Close();
                (size, shrink) = (SizeInt32 { Width: now.Width.max(1), Height: now.Height.max(1) }, None);
                pool.Recreate(&winrt, DirectXPixelFormat::B8G8R8A8UIntNormalized, 2, size)?;
            }
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() { break None }
            let _ = arrived.recv_timeout(left);
        };
        let picture = match frame {
            None if sent.is_none() => return Err(fail()),
            None => vec![],
            Some(f) => {
                sent = Some(Instant::now());
                let to = room(size, &want);
                if shrink.as_ref().is_none_or(|s| s.size != to) { shrink = Some(Shrink::new(&device, &context, size, to)?); }
                let texture = unsafe { f.Surface()?.cast::<IDirect3DDxgiInterfaceAccess>()?.GetInterface::<ID3D11Texture2D>()? };
                let made = shrink.as_mut().unwrap().picture(&context, size, &texture)?;
                let _ = f.Close();
                made
            }
        };
        if let Some(reply) = open.take() { let _ = reply.send(Ok(picture)); }
        let Ok((next, reply)) = asked.recv_timeout(PATIENCE) else { return Ok(()) };
        (want, *open) = (next, Some(reply));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_fits_the_room_and_keeps_its_shape() {
        let want = |w, h| Want { source: Source::Screen(String::new()), cursor: true, w, h, fps: 60 };
        let size = |w, h| SizeInt32 { Width: w, Height: h };
        assert_eq!(room(size(2560, 1440), &want(800, 800)), (800, 450));
        assert_eq!(room(size(1080, 1920), &want(800, 450)), (252, 450));
        assert_eq!(room(size(301, 201), &want(800, 800)), (300, 200), "never larger");
        assert_eq!(room(size(0, 0), &want(0, 0)), (16, 16));
    }

    /// Watches this PC's own screen for a few seconds, so it only runs when asked. Nothing is kept.
    #[test]
    #[ignore]
    fn the_screen_is_shown_live() {
        let want = |fps| Want { source: Source::Screen(String::new()), cursor: true, w: 1280, h: 720, fps };
        // A still screen gives no new frames, so a small square in the corner pulses.
        let (over, done) = (std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)), std::sync::atomic::Ordering::Relaxed);
        let stop = over.clone();
        let pulse = std::thread::spawn(move || unsafe {
            use windows::Win32::UI::WindowsAndMessaging::*;
            let style = WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TRANSPARENT;
            let w = CreateWindowExW(style, windows::core::w!("STATIC"), None, WS_POPUP, 0, 0, 24, 24, None, None, None, None).unwrap();
            let _ = ShowWindow(w, SW_SHOWNOACTIVATE);
            for i in 0u32.. {
                if stop.load(done) { break }
                let _ = SetLayeredWindowAttributes(w, Default::default(), (60 + i % 2 * 90) as u8, LWA_ALPHA);
                std::thread::sleep(Duration::from_millis(4));
            }
            let _ = DestroyWindow(w);
        });
        for fps in [60, 15] {
            let (begun, mut frames, mut took) = (Instant::now(), 0, vec![]);
            while begun.elapsed().as_secs_f32() < 3.0 {
                let t = Instant::now();
                let b = next(want(fps)).unwrap();
                took.push(t.elapsed());
                if b.is_empty() { continue }
                frames += 1;
                let n = |i: usize| u32::from_le_bytes(b[i * 4..i * 4 + 4].try_into().unwrap());
                assert_eq!(b.len() as u32, 16 + n(2) * n(3) * 3 / 2);
                assert!(n(0) >= n(2) && n(2) <= 1280 && n(3) <= 720);
            }
            took.sort();
            println!("{fps} fps wanted: {frames} frames in 3 s, first after {:?}, usually {:?}", took.last(), took[took.len() / 2]);
            assert!((fps as usize * 2..=fps as usize * 3 + 3).contains(&frames));
        }
        over.store(true, done);
        pulse.join().unwrap();
        assert!(next(Want { source: Source::Window(1), ..want(60) }).is_err());
    }
}
