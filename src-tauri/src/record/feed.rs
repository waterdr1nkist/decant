//! Pictures of a screen or a window as they change, captured in whichever way leaves no border around it.

use super::buffer::SECOND;
use super::desk::{Glance, View};
use super::video::{device_on, Source};
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, OnceLock};
use std::time::{Duration, Instant};
use windows::core::{h, Interface, Result};
use windows::Foundation::{Metadata::ApiInformation, TimeSpan, TypedEventHandler};
use windows::Graphics::Capture::*;
use windows::Graphics::DirectX::{Direct3D11::IDirect3DDevice, DirectXPixelFormat};
use windows::Graphics::SizeInt32;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::IDXGIDevice;
use windows::Win32::System::WinRT::Direct3D11::*;

/// Whether this Windows draws a yellow border around a window that's captured. Windows 10 does, and can't be asked not to.
/// `DECANT_CAPTURE=desktop` makes any Windows act like it, for tests.
pub fn has_border() -> bool {
    static IS: OnceLock<bool> = OnceLock::new();
    *IS.get_or_init(|| {
        std::env::var_os("DECANT_CAPTURE").is_some_and(|v| v == "desktop")
            || !ApiInformation::IsPropertyPresent(h!("Windows.Graphics.Capture.GraphicsCaptureSession"), h!("IsBorderRequired")).unwrap_or(false)
    })
}

pub enum Next { Nothing, Resized, Picture(ID3D11Texture2D) }
pub struct Feed { pub device: ID3D11Device, pub context: ID3D11DeviceContext, way: Way, /** How long to leave a display alone between looks. */ rest: Cell<Duration> }
/// How long anyone who's told to stop may take to notice.
const NOTICE: Duration = Duration::from_millis(12);
/// Sleeps, unless it's told to stop.
pub fn nap(long: Duration, stop: &AtomicBool) {
    let until = Instant::now() + long;
    while !stop.load(Ordering::Relaxed) {
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() { return }
        std::thread::sleep(left.min(NOTICE));
    }
}
/// Two looks for each picture that's wanted, so none comes late.
fn rest(fps: u32) -> Duration { Duration::from_millis((1000 / u64::from(fps.max(1)) / 2).clamp(5, 50)) }
enum Way { Desk(View), Capture(Capture) }

impl Feed {
    /// Nothing is captured until `begin`. `wake` is for those who'll call `wait`.
    pub fn open(source: &Source, cursor: bool, wake: bool) -> Result<Feed> {
        if has_border() && matches!(source, Source::Screen(_)) {
            // The one before may still be closing.
            for _ in 0..4 {
                match View::open(source.monitor(), cursor) {
                    Ok(v) => { let (device, context) = v.device(); return Ok(Feed { device, context, way: Way::Desk(v), rest: Cell::new(rest(60)) }) }
                    // It won't change its mind.
                    Err(e) if e.code() == windows::Win32::Graphics::Dxgi::DXGI_ERROR_UNSUPPORTED => break,
                    Err(_) => {}
                }
                std::thread::sleep(Duration::from_millis(80));
            }
            // Some laptops with two graphics cards refuse. A recording with a border is better than none.
        }
        let (device, context) = device_on(None)?;
        let capture = Capture::new(&device, source, cursor, wake)?;
        Ok(Feed { device, context, way: Way::Capture(capture), rest: Cell::new(rest(60)) })
    }
    pub fn begin(&self) -> Result<()> { if let Way::Capture(c) = &self.way { c.session.StartCapture()?; } Ok(()) }
    /// How many pictures a second are wanted.
    pub fn pace(&self, fps: u32) {
        self.rest.set(rest(fps));
        // Windows waits 16.7 ms between pictures unless asked, rounded up to a whole refresh of the screen: at
        // 144 Hz that is 48 a second. Half a frame never skips one, and costs nothing, because only one buffer
        // is free per video frame. Older versions can't be asked.
        if let Way::Capture(c) = &self.way { let _ = c.session.SetMinUpdateInterval(TimeSpan { Duration: SECOND / fps as i64 / 2 }); }
    }
    pub fn size(&self) -> (u32, u32) {
        match &self.way { Way::Desk(v) => v.size(), Way::Capture(c) => (c.size.Width.max(1) as u32, c.size.Height.max(1) as u32) }
    }
    pub fn has_picture(&self) -> bool { match &self.way { Way::Desk(v) => v.has_picture(), Way::Capture(c) => c.held.is_some() } }
    /// The newest picture, if there's a new one. It stays as it is until this is called again.
    pub fn next(&mut self) -> Result<Next> {
        match &mut self.way {
            Way::Desk(v) => Ok(match v.next()? { Glance::Same => Next::Nothing, Glance::Resized => Next::Resized, Glance::New(t) => Next::Picture(t) }),
            Way::Capture(c) => c.next(),
        }
    }
    /// Until there may be something new, or it's told to stop.
    pub fn wait(&self, most: Duration, stop: &AtomicBool) {
        let Way::Capture(Capture { arrived: Some(a), .. }) = &self.way else { return nap(most.min(self.rest.get()), stop) };
        let until = Instant::now() + most;
        while !stop.load(Ordering::Relaxed) {
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() || a.recv_timeout(left.min(NOTICE)) != Err(mpsc::RecvTimeoutError::Timeout) { return }
        }
    }
}

struct Capture {
    winrt: IDirect3DDevice,
    pool: Direct3D11CaptureFramePool,
    session: GraphicsCaptureSession,
    size: SizeInt32,
    /// Kept until the next one arrives. It fills one of the two buffers, so Windows copies the screen
    /// once per video frame instead of twice, which leaves more of the GPU to the game.
    held: Option<Direct3D11CaptureFrame>,
    arrived: Option<mpsc::Receiver<()>>,
}
const FORMAT: DirectXPixelFormat = DirectXPixelFormat::B8G8R8A8UIntNormalized;
impl Capture {
    fn new(device: &ID3D11Device, source: &Source, cursor: bool, wake: bool) -> Result<Capture> {
        let item = source.item()?;
        let size = item.Size()?;
        let winrt: IDirect3DDevice = unsafe { CreateDirect3D11DeviceFromDXGIDevice(&device.cast::<IDXGIDevice>()?) }?.cast()?;
        let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(&winrt, FORMAT, 2, size)?;
        let mut arrived = None;
        if wake {
            let (tell, heard) = mpsc::channel();
            pool.FrameArrived(&TypedEventHandler::new(move |_, _| { let _ = tell.send(()); Ok(()) }))?;
            arrived = Some(heard);
        }
        let session = pool.CreateCaptureSession(&item)?;
        let _ = session.SetIsBorderRequired(false);
        let _ = session.SetIsCursorCaptureEnabled(cursor);
        Ok(Capture { winrt, pool, session, size, held: None, arrived })
    }
    fn next(&mut self) -> Result<Next> {
        let mut newer = false;
        for _ in 0..3 {
            let Ok(f) = self.pool.TryGetNextFrame() else { break };
            let now = f.ContentSize()?;
            if now != self.size {
                f.Close()?;
                if let Some(old) = self.held.take() { old.Close()?; }
                self.size = now;
                self.pool.Recreate(&self.winrt, FORMAT, 2, SizeInt32 { Width: now.Width.max(1), Height: now.Height.max(1) })?;
                return Ok(Next::Resized);
            }
            if let Some(old) = self.held.replace(f) { old.Close()?; }
            newer = true;
        }
        match &self.held {
            Some(f) if newer => Ok(Next::Picture(unsafe { f.Surface()?.cast::<IDirect3DDxgiInterfaceAccess>()?.GetInterface()? })),
            _ => Ok(Next::Nothing),
        }
    }
}
impl Drop for Capture {
    fn drop(&mut self) {
        if let Some(f) = self.held.take() { let _ = f.Close(); }
        let _ = self.session.Close();
        let _ = self.pool.Close();
    }
}

#[cfg(test)]
mod tests {
    use super::super::desk::tests::read;
    use super::*;
    use std::time::Instant;
    use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};
    use windows::Win32::UI::HiDpi::{SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};

    #[test]
    fn a_nap_ends_when_it_has_to() {
        let (stop, t) = (AtomicBool::new(false), Instant::now());
        nap(Duration::from_millis(40), &stop);
        assert!(t.elapsed() >= Duration::from_millis(40));
        std::thread::scope(|s| {
            let sleeper = s.spawn(|| { nap(Duration::from_secs(30), &stop); Instant::now() });
            std::thread::sleep(Duration::from_millis(50));
            let told = Instant::now();
            stop.store(true, Ordering::Relaxed);
            assert!(sleeper.join().unwrap().saturating_duration_since(told) < Duration::from_millis(200), "not thirty seconds, even on a busy PC");
        });
        assert_eq!([1, 2, 10, 15, 30, 60, 240].map(|f| rest(f).as_millis()), [50, 50, 50, 33, 16, 8, 5]);
    }

    /// Looks at this PC's own screen both ways, so it only runs when asked.
    #[test]
    #[ignore]
    fn both_ways_show_the_same() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            // As the app is. Windows only hands out HDR to programs that are.
            let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        }
        for (n, s) in super::super::screens().iter().enumerate() {
            let source = Source::Screen(s.id.clone());
            for cursor in [false, true] {
                let desk = View::open(source.monitor(), cursor).unwrap();
                let (device, context) = desk.device();
                let mut a = Feed { device, context, way: Way::Desk(desk), rest: Cell::new(rest(60)) };
                let (device, context) = device_on(None).unwrap();
                let mut b = Feed { way: Way::Capture(Capture::new(&device, &source, cursor, true).unwrap()), device, context, rest: Cell::new(rest(60)) };
                let t = Instant::now();
                b.begin().unwrap();
                let (mut x, mut y, mut first) = (None, None, [None; 2]);
                while t.elapsed() < Duration::from_millis(900) {
                    if let Next::Picture(p) = a.next().unwrap() { x = Some(p); first[0].get_or_insert(t.elapsed()); }
                    if let Next::Picture(p) = b.next().unwrap() { y = Some(p); first[1].get_or_insert(t.elapsed()); }
                    std::thread::sleep(Duration::from_millis(4));
                }
                let (x, y) = (read(&a.device, &a.context, &x.unwrap()), read(&b.device, &b.context, &y.unwrap()));
                assert_eq!(a.size(), b.size());
                let all = (a.size().0 * a.size().1) as f32;
                let apart = |p: u32, q: u32| (0..3).map(|c| (p >> (c * 8) & 255).abs_diff(q >> (c * 8) & 255)).max().unwrap();
                let off = x.iter().flatten().zip(y.iter().flatten()).filter(|(p, q)| apart(**p, **q) > 6).count() as f32 / all;
                println!("{} {:?} pointer {cursor}: {:.3}% differs, first pictures after {first:?}", s.id, a.size(), off * 100.0);
                if let Way::Desk(v) = &a.way { println!("  {}", v.pointer()); }
                if let Some(d) = std::env::var_os("DECANT_WAYS") {
                    for (name, p) in [("desk", &x), ("capture", &y)] {
                        let i = image::RgbImage::from_fn(p[0].len() as u32, p.len() as u32, |u, v| { let c = p[v as usize][u as usize]; image::Rgb([(c >> 16) as u8, (c >> 8) as u8, c as u8]) });
                        i.save(std::path::Path::new(&d).join(format!("{n}-{cursor}-{name}.png"))).unwrap();
                    }
                }
                assert!(off < 0.03);
            }
        }
    }
    #[test]
    #[ignore]
    fn a_lost_display_comes_back() {
        unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); }
        let source = Source::Screen(super::super::screens()[0].id.clone());
        let mut two = [false, true].map(|cursor| View::open(source.monitor(), cursor).expect("one display can have two users"));
        let size = two[0].size();
        let until = |two: &mut [View; 2], what: fn(&Glance) -> bool| {
            let (t, mut seen) = (Instant::now(), [false; 2]);
            while !seen.iter().all(|s| *s) {
                assert!(t.elapsed() < Duration::from_secs(3), "nothing came");
                for (v, s) in two.iter_mut().zip(&mut seen) { *s |= what(&v.next().unwrap()); }
                std::thread::sleep(Duration::from_millis(8));
            }
            t.elapsed()
        };
        println!("first {:?}", until(&mut two, |g| matches!(g, Glance::New(_))));
        two[0].lose(None);
        println!("back after {:?}", until(&mut two, |g| matches!(g, Glance::New(_))));
        for v in &mut two { v.lose(Some((640, 480))); }
        println!("new size after {:?}", until(&mut two, |g| matches!(g, Glance::Resized)));
        println!("and its picture {:?}", until(&mut two, |g| matches!(g, Glance::New(_))));
        assert_eq!((two[0].size(), two[1].size()), (size, size));
    }
}
