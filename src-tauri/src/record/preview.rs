//! A live picture of what would be recorded.
//!
//! The page asks for one frame at a time and gets the newest. It's made the right size on the graphics card, so little is copied,
//! and the capture ends by itself soon after nobody asks any more.

use super::feed::{nap, Feed, Next};
use super::video::Converter;
use super::{game, lock, Source};
use crate::proc::Res;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};
use windows::core::Result;
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_NV12, DXGI_SAMPLE_DESC};
use windows::Win32::Graphics::Dxgi::DXGI_ERROR_WAS_STILL_DRAWING;

const NONE: &str = "No preview. The window may be minimised or closed.";
const AWAY: &str = "The window is minimised. Restore it to see it here.";
/// How long it goes on without being asked, if nobody says to stop.
const PATIENCE: Duration = Duration::from_secs(2);
/// While a game is in front it gets the graphics card, and the preview only what it takes to follow along.
const BEHIND_A_GAME: u32 = 10;
/// While other windows hide it completely.
const COVERED: u32 = 2;

#[derive(serde::Deserialize, Clone, Debug)]
pub struct Want {
    /// Who's asking. The page takes a new number each time it starts watching something.
    pub run: u32,
    pub source: Source,
    pub cursor: bool,
    /// The room there is for it, in pixels.
    pub w: u32,
    pub h: u32,
    pub fps: u32,
}
type Ask = (Want, mpsc::Sender<Res<Vec<u8>>>);
/// Who's watching. The capture ends as soon as this is let go of, whatever it's waiting for.
struct Live { run: u32, to: mpsc::Sender<Ask>, stop: Arc<AtomicBool> }
impl Drop for Live { fn drop(&mut self) { self.stop.store(true, Ordering::Relaxed); } }
static LIVE: Mutex<Option<Live>> = Mutex::new(None);

/// Ends the capture at once. 0 is whoever's watching.
pub fn stop(run: u32) {
    let mut live = lock(&LIVE);
    if live.as_ref().is_some_and(|l| run == 0 || l.run == run) { *live = None; }
}

/// The newest frame: the size of the source and of the picture as four numbers, then the picture as NV12. Nothing if it hasn't changed.
pub fn next(want: Want) -> Res<Vec<u8>> {
    if want.source.is_away() { return Err(AWAY.into()) }
    let (reply, wait) = mpsc::channel();
    {
        let mut live = lock(&LIVE);
        let going = live.as_ref().is_some_and(|l| l.run == want.run && l.to.send((want.clone(), reply.clone())).is_ok());
        if !going {
            let (to, asked) = mpsc::channel();
            let _ = to.send((want.clone(), reply));
            let stop = Arc::new(AtomicBool::new(false));
            *live = Some(Live { run: want.run, to, stop: stop.clone() });
            std::thread::spawn(move || run(&want.source, want.cursor, &asked, &stop));
        }
    }
    wait.recv_timeout(Duration::from_secs(4)).unwrap_or_else(|_| Err(NONE.into()))
}

fn run(source: &Source, cursor: bool, asked: &mpsc::Receiver<Ask>, stop: &AtomicBool) {
    super::com();
    let mut open = None;
    let ended = session(source, cursor, asked, stop, &mut open);
    // Being told to stop in the middle of a picture isn't trouble: there just isn't a new one.
    if let Some(reply) = open.take() { let _ = reply.send(ended.map(|()| vec![]).map_err(|_| NONE.into())); }
}

/// The size it's shown at: the source's shape, never larger than it is, and even, as colour is stored in 2x2 blocks.
fn room(source: (u32, u32), want: &Want) -> (u32, u32) {
    let (w, h) = (source.0.max(1) as f32, source.1.max(1) as f32);
    let k = (want.w as f32 / w).min(want.h as f32 / h).min(1.0);
    let even = |v: f32| ((v * k).round() as u32 & !1).max(16);
    (even(w), even(h))
}

/// What turns a frame into one of a certain size that the processor can read.
///
/// There are two copies to read from, so one can be on its way while the other's read. Nothing here ever waits for the graphics card: on
/// Windows 10 a replay may be using the same one, and waiting would hold that up too.
struct Shrink { size: (u32, u32), from: (u32, u32), converter: Converter, small: ID3D11Texture2D, copies: [ID3D11Texture2D; 2], due: [bool; 2], turn: usize }
impl Shrink {
    fn new(device: &ID3D11Device, context: &ID3D11DeviceContext, from: (u32, u32), size: (u32, u32)) -> Result<Self> {
        let converter = Converter::new(device, context, from.0, from.1, RECT { left: 0, top: 0, right: from.0 as i32, bottom: from.1 as i32 }, size.0, size.1)?;
        let make = |usage, bind: u32, access: u32| unsafe {
            let about = D3D11_TEXTURE2D_DESC {
                Width: size.0, Height: size.1, MipLevels: 1, ArraySize: 1, Format: DXGI_FORMAT_NV12, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                Usage: usage, BindFlags: bind, CPUAccessFlags: access, MiscFlags: 0,
            };
            let mut made = None;
            device.CreateTexture2D(&about, None, Some(&mut made)).map(|_| made.unwrap())
        };
        let small = make(D3D11_USAGE_DEFAULT, D3D11_BIND_RENDER_TARGET.0 as u32, 0)?;
        let copy = || make(D3D11_USAGE_STAGING, 0, D3D11_CPU_ACCESS_READ.0 as u32);
        Ok(Shrink { size, from, converter, small, copies: [copy()?, copy()?], due: [false; 2], turn: 0 })
    }
    /// Whether a picture is on its way.
    fn is_due(&self) -> bool { self.due != [false; 2] }
    /// Sends a picture on its way.
    fn put(&mut self, context: &ID3D11DeviceContext, texture: &ID3D11Texture2D) -> Result<()> {
        self.converter.set_input(texture)?;
        self.converter.convert(&self.small, 0)?;
        unsafe {
            context.CopyResource(&self.copies[self.turn], &self.small);
            // Otherwise it might only set off once there's more to do.
            context.Flush();
        }
        self.due[self.turn] = true;
        self.turn ^= 1;
        Ok(())
    }
    /// The newest picture that has arrived, if there is one.
    fn take(&mut self, context: &ID3D11DeviceContext) -> Result<Option<Vec<u8>>> {
        let (w, h) = (self.size.0 as usize, self.size.1 as usize);
        for (n, older) in [(self.turn ^ 1, self.turn), (self.turn, self.turn)] {
            if !self.due[n] { continue }
            let mut m = D3D11_MAPPED_SUBRESOURCE::default();
            match unsafe { context.Map(&self.copies[n], 0, D3D11_MAP_READ, D3D11_MAP_FLAG_DO_NOT_WAIT.0 as u32, Some(&mut m)) } {
                Ok(()) => {}
                Err(e) if e.code() == DXGI_ERROR_WAS_STILL_DRAWING => continue,
                Err(e) => return Err(e),
            }
            (self.due[n], self.due[older]) = (false, false);
            let mut out = Vec::with_capacity(16 + w * h * 3 / 2);
            for n in [self.from.0, self.from.1, self.size.0, self.size.1] { out.extend_from_slice(&n.to_le_bytes()); }
            unsafe {
                // The colours follow the brightness, at half the height.
                for y in 0..h * 3 / 2 { out.extend_from_slice(std::slice::from_raw_parts((m.pData as *const u8).add(y * m.RowPitch as usize), w)); }
                context.Unmap(&self.copies[n], 0);
            }
            return Ok(Some(out));
        }
        Ok(None)
    }
}

fn session(source: &Source, cursor: bool, asked: &mpsc::Receiver<Ask>, stop: &AtomicBool, open: &mut Option<mpsc::Sender<Res<Vec<u8>>>>) -> Result<()> {
    let fail = || windows::core::Error::from(windows::Win32::Foundation::E_FAIL);
    let Ok((mut want, reply)) = asked.recv_timeout(PATIENCE) else { return Ok(()) };
    *open = Some(reply);
    let mut feed = Feed::open(source, cursor, true)?;
    let (device, context) = (feed.device.clone(), feed.context.clone());
    feed.begin()?;

    let mut shrink: Option<Shrink> = None;
    let (mut sent, mut looked, mut most, mut pace) = (None::<Instant>, None::<Instant>, 120, 0);
    loop {
        if looked.is_none_or(|t| t.elapsed() >= Duration::from_millis(500)) {
            looked = Some(Instant::now());
            most = if crate::frame::covered() { COVERED } else if game::current().is_some() { BEHIND_A_GAME } else { 120 };
            if !source.is_there() { return Err(fail()) }
        }
        let fps = want.fps.clamp(1, 120).min(most);
        if pace != fps {
            pace = fps;
            // Twice as often as it's needed, so a frame is never missed. Windows 10 decides for itself.
            feed.pace(fps);
        }
        if let Some(t) = sent { nap((t + Duration::from_secs(1) / fps).saturating_duration_since(Instant::now()), stop); }

        let until = Instant::now() + Duration::from_millis(if sent.is_some() { 500 } else { 1200 });
        // One new picture for each that's asked for.
        let mut looking = true;
        let picture = loop {
            if stop.load(Ordering::Relaxed) { return Ok(()) }
            if looking {
                match feed.next()? {
                    Next::Picture(texture) => {
                        (sent, looking) = (Some(Instant::now()), false);
                        let to = room(feed.size(), &want);
                        if shrink.as_ref().is_none_or(|s| s.size != to) { shrink = Some(Shrink::new(&device, &context, feed.size(), to)?); }
                        shrink.as_mut().unwrap().put(&context, &texture)?;
                    }
                    // The window changed size, or the display did.
                    Next::Resized => shrink = None,
                    Next::Nothing => {}
                }
            }
            if let Some(p) = shrink.as_mut().map(|s| s.take(&context)).transpose()?.flatten() { break p }
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() { if sent.is_none() { return Err(fail()) } break vec![] }
            if shrink.as_ref().is_some_and(Shrink::is_due) { nap(Duration::from_millis(1), stop) } else { feed.wait(left, stop) }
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
        let want = |w, h| Want { run: 1, source: Source::Screen(String::new()), cursor: true, w, h, fps: 60 };
        let size = |w, h| (w, h);
        assert_eq!(room(size(2560, 1440), &want(800, 800)), (800, 450));
        assert_eq!(room(size(1080, 1920), &want(800, 450)), (252, 450));
        assert_eq!(room(size(301, 201), &want(800, 800)), (300, 200), "never larger");
        assert_eq!(room(size(0, 0), &want(0, 0)), (16, 16));
    }

    #[test]
    fn a_window_that_is_gone_has_no_preview() {
        assert!(next(Want { run: 1, source: Source::Window(1), cursor: true, w: 640, h: 360, fps: 30 }).is_err());
    }
    /// Watches this PC's own screen for a few seconds, so it only runs when asked. Nothing is kept.
    #[test]
    #[ignore]
    fn the_screen_is_shown_live() {
        let want = |fps| Want { run: 1, source: Source::Screen(String::new()), cursor: true, w: 1280, h: 720, fps };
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
    }
    /// Looks at this PC's own screen, so it only runs when asked.
    #[test]
    #[ignore]
    fn it_stops_when_told() {
        let want = |run| Want { run, source: Source::Screen(String::new()), cursor: true, w: 640, h: 360, fps: 60 };
        assert!(next(want(1)).is_ok());
        stop(2);
        assert!(lock(&LIVE).is_some(), "someone else's");
        // The thread that captures holds the other end for as long as it lives.
        let to = lock(&LIVE).as_ref().unwrap().to.clone();
        // It's in the middle of waiting for something to change on the screen.
        let waiting = std::thread::spawn(move || next(want(1)));
        std::thread::sleep(Duration::from_millis(60));
        let told = Instant::now();
        stop(1);
        assert!(lock(&LIVE).is_none());
        while to.send((want(1), mpsc::channel().0)).is_ok() { assert!(told.elapsed() < Duration::from_secs(1)); std::thread::sleep(Duration::from_millis(1)); }
        println!("ended after {:?}", told.elapsed());
        assert!(told.elapsed() < Duration::from_millis(100));
        assert!(waiting.join().unwrap().is_ok(), "and that isn't trouble");
        for n in 3..25 {
            assert!(next(want(n)).is_ok(), "and it can start again");
            stop(if n % 2 == 0 { 0 } else { n });
            assert!(lock(&LIVE).is_none());
        }
        // The last one is still closing, and ending the program under it would crash.
        std::thread::sleep(Duration::from_secs(1));
    }
}
