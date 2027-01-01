// From Crust, https://github.com/kleo6647/Crust, changed to fit Decant.
// MIT License, Copyright (c) 2026 kleo6647. The full licence is in THIRD_PARTY.md.

use super::buffer::{SECOND, Shared, VideoFormat};
use super::Options;
use super::encoder::{Encoder, Settings};
use super::now;
use std::cell::RefCell;
use std::mem::ManuallyDrop;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use windows::Foundation::TimeSpan;
use windows::Graphics::Capture::*;
use windows::Graphics::DirectX::Direct3D11::IDirect3DDevice;
use windows::Graphics::DirectX::DirectXPixelFormat;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_HARDWARE;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::IDXGIDevice;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Threading::*;
use windows::Win32::System::WinRT::Direct3D11::*;
use windows::Win32::System::WinRT::Graphics::Capture::IGraphicsCaptureItemInterop;
use windows::core::{Interface, Result, factory};

/// What to capture. A screen goes by its Windows name, and "" is the main one.
#[derive(serde::Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "lowercase", tag = "kind", content = "id")]
pub enum Source {
    Screen(String),
    Window(isize),
}

impl Source {
    pub fn monitor(&self) -> HMONITOR {
        let Source::Screen(name) = self else { return HMONITOR::default() };
        super::screens().iter().find(|s| !name.is_empty() && s.id == *name).map_or_else(primary_monitor, |s| s.handle())
    }
    /// False once a window has been closed.
    pub fn is_there(&self) -> bool {
        match self {
            Source::Screen(_) => true,
            Source::Window(w) => unsafe { windows::Win32::UI::WindowsAndMessaging::IsWindow(Some(HWND(*w as _))).as_bool() },
        }
    }
    /// Windows draws nothing of a minimised window.
    pub fn is_away(&self) -> bool {
        matches!(self, Source::Window(w) if unsafe { windows::Win32::UI::WindowsAndMessaging::IsIconic(HWND(*w as _)) }.as_bool())
    }
    pub fn item(&self) -> Result<GraphicsCaptureItem> {
        let make = factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>()?;
        unsafe {
            match self {
                Source::Screen(_) => make.CreateForMonitor(self.monitor()),
                Source::Window(w) => make.CreateForWindow(HWND(*w as _)),
            }
        }
    }
}

/// The pixels to take out of a picture of this size, and the size of the video made from them.
pub fn plan(config: &Options, width: u32, height: u32) -> (RECT, u32, u32) {
    let at = |v: f32, room: u32| ((v.clamp(0.0, 1.0) * room as f32).round() as u32).min(room);
    let (mut x, mut y, mut w, mut h) = (0, 0, width, height);
    if let Some(a) = config.area {
        // Encoders refuse anything tiny.
        (w, h) = (at(a.w, width).max(160.min(width)), at(a.h, height).max(120.min(height)));
        (x, y) = (at(a.x, width).min(width - w), at(a.y, height).min(height - h));
    }
    // 4096 is the widest that every H.264 encoder takes.
    let most = if config.max_height > 0 { config.max_height } else { 4096 };
    let k = (most as f32 / h.min(w) as f32).min(4096.0 / w.max(h) as f32).min(1.0);
    // H.264 needs even sizes.
    let even = |v: u32| ((v as f32 * k).round() as u32 & !1).max(128);
    (RECT { left: x as i32, top: y as i32, right: (x + w) as i32, bottom: (y + h) as i32 }, even(w), even(h))
}

/// Bits a second that suit this many pixels. Fast video needs less for each frame, as less changes between them.
pub fn bitrate(config: &Options, width: u32, height: u32) -> u32 {
    let each = [0.055, 0.1, 0.18][config.quality.min(2) as usize];
    let frames = 30.0 * (config.fps as f32 / 30.0).powf(0.75);
    ((width * height) as f32 * frames * each).clamp(1_000_000.0, 120_000_000.0) as u32
}

pub fn run(shared: &Shared, config: &Options, stop: &AtomicBool, report: impl Fn(&str)) {
    unsafe {
        let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST);
    }
    let mut last_error = String::new();
    while !stop.load(Ordering::Relaxed) {
        if !config.source.is_there() {
            return report(super::GONE);
        }
        // Ends normally when the display changes, then starts again with the new size.
        if let Err(e) = session(shared, config, stop) {
            let text = format!("{} ({:#010x})", e.message(), e.code().0);
            if text != last_error {
                report(&text);
                last_error = text;
            }
            std::thread::sleep(Duration::from_secs(1));
        }
    }
}

fn primary_monitor() -> HMONITOR {
    unsafe { MonitorFromPoint(POINT::default(), MONITOR_DEFAULTTOPRIMARY) }
}

fn session(shared: &Shared, config: &Options, stop: &AtomicBool) -> Result<()> {
    unsafe {
        let (device, context) = create_device()?;
        let monitor = config.source.monitor();
        let item = config.source.item()?;
        let mut size = item.Size()?;
        let (area, width, height) = plan(config, size.Width.max(1) as u32, size.Height.max(1) as u32);
        let (fps, bitrate) = (config.fps, bitrate(config, width, height));

        let winrt: IDirect3DDevice =
            CreateDirect3D11DeviceFromDXGIDevice(&device.cast::<IDXGIDevice>()?)?.cast()?;
        let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(
            &winrt,
            DirectXPixelFormat::B8G8R8A8UIntNormalized,
            2,
            size,
        )?;
        let capture = pool.CreateCaptureSession(&item)?;
        // Hides the yellow border. Older Windows versions do not have this switch.
        let _ = capture.SetIsBorderRequired(false);
        let _ = capture.SetIsCursorCaptureEnabled(config.cursor);
        // Windows waits 16.7 ms between pictures unless asked, rounded up to a whole refresh of the screen: at
        // 144 Hz that is 48 a second. Half a frame never skips one, and costs nothing, because only one buffer
        // is free per video frame. Older versions can't be asked.
        let _ = capture.SetMinUpdateInterval(TimeSpan { Duration: SECOND / fps as i64 / 2 });
        let _guard = CaptureGuard(&pool, &capture);

        let mut converter = Converter::new(&device, &context, size.Width as u32, size.Height as u32, area, width, height)?;
        let mut encoder = Encoder::new(&device, Settings { width, height, fps, bitrate, hevc: config.hevc })?;
        let (encoder_hevc, bitrate) = (encoder.hevc, encoder.bitrate);
        capture.StartCapture()?;

        let timer = Timer::new()?;
        let start = now();
        let mut frame = 0i64;
        // Kept until the next one arrives. It fills one of the two buffers, so Windows copies the screen
        // once per video frame instead of twice, which leaves more of the GPU to the game.
        let mut picture: Option<Direct3D11CaptureFrame> = None;
        let mut have_format = false;
        let _ = SetPriorityClass(GetCurrentProcess(), NORMAL_PRIORITY_CLASS);
        let mut help = Help::default();

        while !stop.load(Ordering::Relaxed) {
            // If the PC fell behind, skip to the current frame instead of rushing through old ones.
            let next = (frame + 1).max((now() - start) * fps as i64 / SECOND);
            help.lost += next - frame - 1;
            help.frames += next - frame;
            frame = next;
            let pts = start + frame * SECOND / fps as i64;
            timer.wait_until(pts)?;

            for _ in 0..3 {
                let Ok(f) = pool.TryGetNextFrame() else { break };
                let now = f.ContentSize()?;
                if now != size {
                    if matches!(config.source, Source::Screen(_)) {
                        return Ok(());
                    }
                    // A window that changes size stays in the same video, with black around it if it has to.
                    size = now;
                    let (wide, high) = (size.Width.max(1), size.Height.max(1));
                    if let Some(old) = picture.take() {
                        old.Close()?;
                    }
                    pool.Recreate(&winrt, DirectXPixelFormat::B8G8R8A8UIntNormalized, 2, windows::Graphics::SizeInt32 { Width: wide, Height: high })?;
                    converter = Converter::new(&device, &context, wide as u32, high as u32, plan(config, wide as u32, high as u32).0, width, height)?;
                    break;
                }
                let access: IDirect3DDxgiInterfaceAccess = f.Surface()?.cast()?;
                converter.set_input(&access.GetInterface::<ID3D11Texture2D>()?)?;
                if let Some(old) = picture.replace(f) {
                    old.Close()?;
                }
            }

            encoder.poll(|p| {
                let mut buffer = shared.lock().unwrap();
                if !have_format {
                    let header = parameter_sets(&p.data, encoder_hevc);
                    if !p.key || header.is_empty() {
                        return;
                    }
                    buffer.set_format(VideoFormat { width, height, fps, bitrate, hevc: encoder_hevc, header });
                    have_format = true;
                }
                buffer.push_video(p);
            })?;

            // A still screen is encoded again, so the video keeps a constant frame rate for editors.
            if picture.is_some() {
                // Windows hands over a picture taken right after the previous one was collected.
                let dropped = !encoder.encode(&converter, pts - SECOND / fps as i64)? as i64;
                help.lost += dropped;
            }
            if encoder.is_chip() && help.is_needed(fps) {
                let _ = SetPriorityClass(GetCurrentProcess(), ABOVE_NORMAL_PRIORITY_CLASS);
            }

            if frame % fps as i64 == 0 {
                device.GetDeviceRemovedReason()?;
                if config.source.monitor() != monitor || !config.source.is_there() {
                    return Ok(());
                }
            }
        }
        Ok(())
    }
}

/// Decides when Decant must run before other programs. On a full CPU the driver feeds the video chip too late
/// without it. But it took 3% of the FPS in VALORANT and 10% of the slowest ones, so only when frames get lost.
#[derive(Default)]
struct Help {
    frames: i64,
    lost: i64,
    given: bool,
}

impl Help {
    /// True once, after 5 seconds in which one frame in ten was lost.
    fn is_needed(&mut self, fps: u32) -> bool {
        if self.given || self.frames < 5 * fps as i64 {
            return false;
        }
        self.given = self.lost * 10 >= self.frames;
        (self.frames, self.lost) = (0, 0);
        self.given
    }
}

struct CaptureGuard<'a>(&'a Direct3D11CaptureFramePool, &'a GraphicsCaptureSession);

impl Drop for CaptureGuard<'_> {
    fn drop(&mut self) {
        let _ = self.1.Close();
        let _ = self.0.Close();
    }
}

pub fn create_device() -> Result<(ID3D11Device, ID3D11DeviceContext)> {
    unsafe {
        let (mut device, mut context) = (None, None);
        D3D11CreateDevice(
            None,
            D3D_DRIVER_TYPE_HARDWARE,
            HMODULE::default(),
            // The driver's helper thread costs more CPU than this little work is worth.
            D3D11_CREATE_DEVICE_PREVENT_INTERNAL_THREADING_OPTIMIZATIONS
                | D3D11_CREATE_DEVICE_BGRA_SUPPORT
                | D3D11_CREATE_DEVICE_VIDEO_SUPPORT,
            None,
            D3D11_SDK_VERSION,
            Some(&mut device),
            None,
            Some(&mut context),
        )?;
        let (device, context) = (device.unwrap(), context.unwrap());
        // The encoder uses the device from its own threads.
        let _ = device.cast::<ID3D11Multithread>()?.SetMultithreadProtected(true);
        // The GPU priority stays normal: raising it cost the game FPS and saved no video frames.
        Ok((device, context))
    }
}

/// Scales the BGRA screen to the video size and makes the NV12 the encoder wants, on the GPU.
pub struct Converter {
    context: ID3D11VideoContext1,
    device: ID3D11VideoDevice,
    list: ID3D11VideoProcessorEnumerator,
    processor: ID3D11VideoProcessor,
    input: Option<ID3D11VideoProcessorInputView>,
    /// Windows reuses a few textures, so their views are made once and kept.
    inputs: Vec<(ID3D11Texture2D, ID3D11VideoProcessorInputView)>,
    outputs: RefCell<Vec<(ID3D11Texture2D, u32, ID3D11VideoProcessorOutputView)>>,
}

/// More textures than Windows should ever rotate through. Past this the old views are let go.
const MAX_VIEWS: usize = 16;

impl Converter {
    pub fn new(
        device: &ID3D11Device,
        context: &ID3D11DeviceContext,
        screen_width: u32,
        screen_height: u32,
        area: RECT,
        width: u32,
        height: u32,
    ) -> Result<Self> {
        unsafe {
            let video: ID3D11VideoDevice = device.cast()?;
            let context: ID3D11VideoContext1 = context.cast()?;
            let rate = DXGI_RATIONAL { Numerator: 60, Denominator: 1 };
            let list = video.CreateVideoProcessorEnumerator(&D3D11_VIDEO_PROCESSOR_CONTENT_DESC {
                InputFrameFormat: D3D11_VIDEO_FRAME_FORMAT_PROGRESSIVE,
                InputFrameRate: rate,
                InputWidth: screen_width,
                InputHeight: screen_height,
                OutputFrameRate: rate,
                OutputWidth: width,
                OutputHeight: height,
                Usage: D3D11_VIDEO_USAGE_OPTIMAL_SPEED,
            })?;
            let processor = video.CreateVideoProcessor(&list, 0)?;
            context.VideoProcessorSetStreamAutoProcessingMode(&processor, 0, false);
            context.VideoProcessorSetStreamSourceRect(&processor, 0, true, Some(&area));
            // Two sizes that are the same but for rounding fill the video. Others keep their shape, on black.
            let (wide, high) = ((area.right - area.left) as u32, (area.bottom - area.top) as u32);
            let mut place = fit(wide, high, width, height);
            if width as i32 - (place.right - place.left) <= 4 && height as i32 - (place.bottom - place.top) <= 4 {
                place = RECT { left: 0, top: 0, right: width as i32, bottom: height as i32 };
            }
            context.VideoProcessorSetStreamDestRect(&processor, 0, true, Some(&place));
            let black = D3D11_VIDEO_COLOR {
                Anonymous: D3D11_VIDEO_COLOR_0 { RGBA: D3D11_VIDEO_COLOR_RGBA { R: 0.0, G: 0.0, B: 0.0, A: 1.0 } },
            };
            context.VideoProcessorSetOutputBackgroundColor(&processor, false, &black);
            context.VideoProcessorSetStreamColorSpace1(&processor, 0, DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709);
            context.VideoProcessorSetOutputColorSpace1(&processor, DXGI_COLOR_SPACE_YCBCR_STUDIO_G22_LEFT_P709);
            Ok(Converter { context, device: video, list, processor, input: None, inputs: Vec::new(), outputs: RefCell::default() })
        }
    }

    pub fn set_input(&mut self, texture: &ID3D11Texture2D) -> Result<()> {
        if let Some((_, view)) = self.inputs.iter().find(|(t, _)| t == texture) {
            self.input = Some(view.clone());
            return Ok(());
        }
        let desc = D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC {
            ViewDimension: D3D11_VPIV_DIMENSION_TEXTURE2D,
            ..Default::default()
        };
        let mut view = None;
        unsafe { self.device.CreateVideoProcessorInputView(texture, &self.list, &desc, Some(&mut view))? };
        if self.inputs.len() == MAX_VIEWS {
            self.inputs.clear();
        }
        self.inputs.extend(view.clone().map(|v| (texture.clone(), v)));
        self.input = view;
        Ok(())
    }

    fn output(&self, texture: &ID3D11Texture2D, slice: u32) -> Result<ID3D11VideoProcessorOutputView> {
        let mut outputs = self.outputs.borrow_mut();
        if let Some((.., view)) = outputs.iter().find(|(t, s, _)| t == texture && *s == slice) {
            return Ok(view.clone());
        }
        unsafe {
            let mut desc = D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC {
                ViewDimension: D3D11_VPOV_DIMENSION_TEXTURE2D,
                ..Default::default()
            };
            if slice > 0 {
                desc.ViewDimension = D3D11_VPOV_DIMENSION_TEXTURE2DARRAY;
                desc.Anonymous.Texture2DArray =
                    D3D11_TEX2D_ARRAY_VPOV { MipSlice: 0, FirstArraySlice: slice, ArraySize: 1 };
            }
            let mut output = None;
            self.device.CreateVideoProcessorOutputView(texture, &self.list, &desc, Some(&mut output))?;
            let output = output.unwrap();
            if outputs.len() == MAX_VIEWS {
                outputs.clear();
            }
            outputs.push((texture.clone(), slice, output.clone()));
            Ok(output)
        }
    }

    pub fn convert(&self, texture: &ID3D11Texture2D, slice: u32) -> Result<()> {
        let output = self.output(texture, slice)?;
        unsafe {
            let mut stream = D3D11_VIDEO_PROCESSOR_STREAM {
                Enable: true.into(),
                pInputSurface: ManuallyDrop::new(self.input.clone()),
                ..Default::default()
            };
            let result =
                self.context.VideoProcessorBlt(&self.processor, &output, 0, std::slice::from_ref(&stream));
            ManuallyDrop::drop(&mut stream.pInputSurface);
            result
        }
    }
}

/// The largest centred area with the screen's shape. Even numbers, because colour is stored in 2x2 blocks.
fn fit(screen_width: u32, screen_height: u32, width: u32, height: u32) -> RECT {
    let w = (height * screen_width / screen_height).min(width) & !1;
    let h = (width * screen_height / screen_width).min(height) & !1;
    let (left, top) = (((width - w) / 2 & !1) as i32, ((height - h) / 2 & !1) as i32);
    RECT { left, top, right: left + w as i32, bottom: top + h as i32 }
}

/// Copies the SPS and PPS units (and the VPS of HEVC) out of a frame.
fn parameter_sets(data: &[u8], hevc: bool) -> Vec<u8> {
    let starts: Vec<usize> = (0..data.len().saturating_sub(3)).filter(|&i| data[i..i + 3] == [0, 0, 1]).collect();
    let mut header = Vec::new();
    for (n, &start) in starts.iter().enumerate() {
        let first = data[start + 3];
        if if hevc { matches!(first >> 1 & 63, 32..=34) } else { matches!(first & 31, 7 | 8) } {
            let mut end = starts.get(n + 1).copied().unwrap_or(data.len());
            // The next start code may be the 4-byte form.
            while end > start + 4 && data[end - 1] == 0 {
                end -= 1;
            }
            header.push(0);
            header.extend_from_slice(&data[start..end]);
        }
    }
    header
}

/// Precise timer that does not raise the timer speed of the whole PC.
struct Timer(HANDLE);

impl Timer {
    fn new() -> Result<Self> {
        let access = TIMER_ALL_ACCESS.0;
        unsafe { CreateWaitableTimerExW(None, None, CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, access).map(Timer) }
    }

    fn wait_until(&self, time: i64) -> Result<()> {
        let left = time - now();
        if left > 0 {
            unsafe {
                SetWaitableTimer(self.0, &-left, 0, None, None, false)?;
                WaitForSingleObject(self.0, 1000);
            }
        }
        Ok(())
    }
}

impl Drop for Timer {
    fn drop(&mut self) {
        let _ = unsafe { CloseHandle(self.0) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Media::MediaFoundation::{MF_VERSION, MFSTARTUP_FULL, MFShutdown, MFStartup};
    use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};

    /// Closing an encoder that was still working crashed the app. Needs a graphics card, so run it with
    /// `cargo test -- --ignored`.
    #[test]
    #[ignore]
    fn encoder_can_be_closed_while_busy() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            for round in 0..60 {
                MFStartup(MF_VERSION, MFSTARTUP_FULL).unwrap();
                {
                    let (device, context) = create_device().unwrap();
                    let mut converter = Converter::new(&device, &context, 1280, 720, RECT { left: 0, top: 0, right: 1280, bottom: 720 }, 1920, 1080).unwrap();
                    let desc = D3D11_TEXTURE2D_DESC {
                        Width: 1280,
                        Height: 720,
                        MipLevels: 1,
                        ArraySize: 1,
                        Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                        BindFlags: (D3D11_BIND_RENDER_TARGET.0 | D3D11_BIND_SHADER_RESOURCE.0) as u32,
                        ..Default::default()
                    };
                    let mut texture = None;
                    device.CreateTexture2D(&desc, None, Some(&mut texture)).unwrap();
                    converter.set_input(&texture.unwrap()).unwrap();
                    let settings = Settings { width: 1920, height: 1080, fps: 60, bitrate: 20_000_000, hevc: round % 2 == 1 };
                    let mut encoder = Encoder::new(&device, settings).unwrap();
                    for i in 0..40 {
                        encoder.poll(|_| {}).unwrap();
                        encoder.encode(&converter, i * SECOND / 60).unwrap();
                        // A different moment to close at every round.
                        std::thread::sleep(Duration::from_micros(500 + round * 37));
                    }
                }
                MFShutdown().unwrap();
            }
        }
    }

    /// Calm menus must not let the match after them go over the chosen bit rate. Needs a graphics card.
    #[test]
    #[ignore]
    fn busy_scenes_stay_at_the_bit_rate() {
        const SIZE: (u32, u32) = (2560, 1440);
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            MFStartup(MF_VERSION, MFSTARTUP_FULL).unwrap();
            for hevc in [false, true] {
                let (device, context) = create_device().unwrap();
                let mut converter = Converter::new(&device, &context, SIZE.0, SIZE.1, RECT { left: 0, top: 0, right: SIZE.0 as i32, bottom: SIZE.1 as i32 }, SIZE.0, SIZE.1).unwrap();
                let desc = D3D11_TEXTURE2D_DESC {
                    Width: SIZE.0,
                    Height: SIZE.1,
                    MipLevels: 1,
                    ArraySize: 1,
                    Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                    BindFlags: (D3D11_BIND_RENDER_TARGET.0 | D3D11_BIND_SHADER_RESOURCE.0) as u32,
                    ..Default::default()
                };
                let mut texture = None;
                device.CreateTexture2D(&desc, None, Some(&mut texture)).unwrap();
                let texture = texture.unwrap();
                converter.set_input(&texture).unwrap();
                // Noise that starts at another place in every busy frame, so nothing can be reused.
                let mut seed = 1u32;
                let noise: Vec<u32> = (0..SIZE.0 * (SIZE.1 + 64))
                    .map(|_| {
                        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                        0xFF606060 + (seed >> 27) * 0x010101
                    })
                    .collect();
                let mut encoder = Encoder::new(&device, Settings { width: SIZE.0, height: SIZE.1, fps: 60, bitrate: 28_000_000, hevc }).unwrap();
                let wanted = encoder.bitrate as f64 / 1e6;
                let (calm, busy) = (40, 15);
                let mut seconds = vec![0; calm + busy + 1];
                for i in 0..(calm + busy) as i64 * 60 {
                    if i >= calm as i64 * 60 {
                        let from = &noise[(i * 7919 % (SIZE.0 as i64 * 64)) as usize..];
                        context.UpdateSubresource(&texture, 0, None, from.as_ptr() as _, SIZE.0 * 4, 0);
                    }
                    loop {
                        encoder.poll(|p| seconds[(p.pts / SECOND) as usize] += p.data.len() * 8).unwrap();
                        if encoder.encode(&converter, i * SECOND / 60).unwrap() {
                            break;
                        }
                        std::thread::sleep(Duration::from_micros(500));
                    }
                }
                let rates: Vec<_> = seconds.iter().map(|b| (*b as f64 / 1e6).round()).collect();
                println!("hevc {hevc}, wanted {wanted} Mbps, each second: {:?}", &rates[calm - 2..]);
                let average = seconds[calm..calm + busy - 1].iter().sum::<usize>() as f64 / 1e6 / (busy - 1) as f64;
                println!("average {average:.1}");
                assert!(average < wanted * 1.1, "{average} instead of {wanted} Mbps");
            }
        }
    }

    #[test]
    fn runs_before_others_only_when_frames_get_lost() {
        let mut help = Help::default();
        let mut five_seconds = |lost| {
            help.frames += 300;
            help.lost += lost;
            help.is_needed(60)
        };
        assert!(!five_seconds(0));
        assert!(!five_seconds(29), "a short hiccup is not enough");
        assert!(!five_seconds(29), "every 5 seconds count alone");
        assert!(five_seconds(30));
        assert!(!five_seconds(300), "only once");
    }

    #[test]
    fn keeps_the_shape_when_not_stretched() {
        let area = |r: super::RECT| (r.left, r.top, r.right, r.bottom);
        assert_eq!(area(fit(1568, 1080, 3840, 2160)), (352, 0, 3488, 2160)); // bars left and right
        assert_eq!(area(fit(2560, 1080, 1920, 1080)), (0, 134, 1920, 944)); // bars above and below
        assert_eq!(area(fit(1920, 1080, 1280, 720)), (0, 0, 1280, 720)); // same shape, no bars
    }

    #[test]
    fn finds_sps_and_pps() {
        let frame = [
            0, 0, 0, 1, 9, 16, // access unit delimiter
            0, 0, 0, 1, 0x67, 1, 2, // SPS
            0, 0, 0, 1, 0x68, 3, // PPS
            0, 0, 1, 0x65, 9, 9, // picture
        ];
        assert_eq!(parameter_sets(&frame, false), [0, 0, 0, 1, 0x67, 1, 2, 0, 0, 0, 1, 0x68, 3]);
        assert!(parameter_sets(&[0, 0, 1], false).is_empty());
        let hevc = [0, 0, 0, 1, 0x40, 1, 5, 0, 0, 0, 1, 0x42, 1, 6, 0, 0, 0, 1, 0x44, 1, 7, 0, 0, 1, 0x26, 1, 9];
        assert_eq!(parameter_sets(&hevc, true), hevc[..21]); // VPS, SPS and PPS, not the picture
    }
}
