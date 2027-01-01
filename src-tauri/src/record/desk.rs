//! What's on a display, by the older of Windows' two ways to capture it. Windows 10 draws a yellow border around anything captured the
//! newer way and has no switch for it. This way never has one, but it only does whole displays, and the mouse pointer has to be drawn in.
//!
//! Windows allows one of these for each display in a program, so a recording, instant replay and the preview share it. They share its
//! graphics device too, which puts everything they do to the picture in order: nobody ever reads one that's half drawn.

use super::lock;
use super::video::device_on;
use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, Instant};
use windows::core::{s, Error, Interface, Result, PCSTR};
use windows::Win32::Devices::Display::*;
use windows::Win32::Foundation::{E_ACCESSDENIED, E_FAIL};
use windows::Win32::Graphics::Direct3D::Fxc::D3DCompile;
use windows::Win32::Graphics::Direct3D::{ID3DBlob, D3D11_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP};
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::Graphics::Gdi::HMONITOR;

static OPEN: Mutex<Vec<(isize, Weak<Mutex<Desk>>)>> = Mutex::new(vec![]);
/// What Windows says when a copy of the display has stopped working.
const GONE: [windows::core::HRESULT; 2] = [DXGI_ERROR_ACCESS_LOST, DXGI_ERROR_INVALID_CALL];
/// How long a display may refuse before it's taken as gone. Games that take over the whole screen interrupt it for a moment.
const PATIENCE: Duration = Duration::from_secs(5);

/// One user's view of a display.
pub struct View { desk: Arc<Mutex<Desk>>, cursor: bool, size: (u32, u32), seen: (u64, u64) }
pub enum Glance { Same, Resized, New(ID3D11Texture2D) }

impl View {
    pub fn open(monitor: HMONITOR, cursor: bool) -> Result<View> {
        let mut all = lock(&OPEN);
        all.retain(|(_, d)| d.strong_count() > 0);
        let there = all.iter().find(|(m, _)| *m == monitor.0 as isize).and_then(|(_, d)| d.upgrade()).filter(|d| unsafe { lock(d).device.GetDeviceRemovedReason() }.is_ok());
        let desk = match there {
            Some(d) => d,
            None => {
                let d = Arc::new(Mutex::new(Desk::open(monitor)?));
                all.push((monitor.0 as isize, Arc::downgrade(&d)));
                d
            }
        };
        let size = lock(&desk).size;
        Ok(View { desk, cursor, size, seen: (0, 0) })
    }
    pub fn device(&self) -> (ID3D11Device, ID3D11DeviceContext) { let d = lock(&self.desk); (d.device.clone(), d.context.clone()) }
    pub fn size(&self) -> (u32, u32) { self.size }
    /// As if Windows took the display away. With a size, as if that's how large it was until then.
    #[cfg(test)]
    pub fn lose(&mut self, size: Option<(u32, u32)>) { let mut d = lock(&self.desk); (d.copy, d.lost) = (None, Some(Instant::now())); if let Some(s) = size { (d.size, self.size) = (s, s); } }
    #[cfg(test)]
    pub fn pointer(&self) -> String { let d = lock(&self.desk); let p = &d.pointer; format!("pointer shown {} at {:?}, {:?}, drawn {}, inverting {}", p.shown, p.at, p.size, p.over.is_some(), p.invert.is_some()) }
    pub fn has_picture(&self) -> bool { self.seen.0 > 0 }
    /// The picture as it is now, if it changed since this was last asked.
    pub fn next(&mut self) -> Result<Glance> {
        let mut d = lock(&self.desk);
        d.refresh()?;
        if d.size != self.size { (self.size, self.seen) = (d.size, (0, 0)); return Ok(Glance::Resized) }
        let now = (d.drawn, if self.cursor { d.moved } else { 0 });
        if d.drawn == 0 || now == self.seen { return Ok(Glance::Same) }
        self.seen = now;
        Ok(Glance::New(if self.cursor { d.with_pointer()? } else { d.plain.texture.clone() }))
    }
}

/// A picture that can be drawn on.
struct Sheet { texture: ID3D11Texture2D, onto: ID3D11RenderTargetView }
impl Sheet {
    fn new(device: &ID3D11Device, (w, h): (u32, u32)) -> Result<Sheet> {
        let (texture, _) = picture(device, w, h, None)?;
        let mut onto = None;
        unsafe { device.CreateRenderTargetView(&texture, None, Some(&mut onto))? };
        Ok(Sheet { texture, onto: onto.ok_or(E_FAIL)? })
    }
}
fn picture(device: &ID3D11Device, w: u32, h: u32, pixels: Option<&[u32]>) -> Result<(ID3D11Texture2D, ID3D11ShaderResourceView)> {
    let about = D3D11_TEXTURE2D_DESC {
        Width: w, Height: h, MipLevels: 1, ArraySize: 1, Format: DXGI_FORMAT_B8G8R8A8_UNORM, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        BindFlags: (D3D11_BIND_SHADER_RESOURCE.0 | D3D11_BIND_RENDER_TARGET.0) as u32, ..Default::default()
    };
    let data = pixels.map(|p| D3D11_SUBRESOURCE_DATA { pSysMem: p.as_ptr().cast(), SysMemPitch: w * 4, SysMemSlicePitch: 0 });
    let (mut texture, mut view) = (None, None);
    unsafe {
        device.CreateTexture2D(&about, data.as_ref().map(|d| d as *const _), Some(&mut texture))?;
        device.CreateShaderResourceView(texture.as_ref().ok_or(E_FAIL)?, None, Some(&mut view))?;
    }
    Ok((texture.ok_or(E_FAIL)?, view.ok_or(E_FAIL)?))
}

#[derive(Default)]
struct Pointer { shown: bool, at: (i32, i32), size: (u32, u32), over: Option<ID3D11ShaderResourceView>, invert: Option<ID3D11ShaderResourceView> }

struct Desk {
    device: ID3D11Device,
    context: ID3D11DeviceContext,
    adapter: IDXGIAdapter1,
    name: [u16; 32],
    copy: Option<IDXGIOutputDuplication>,
    shown: Shown,
    size: (u32, u32),
    plain: Sheet,
    /// The same with the pointer on it, and the picture and pointer it was made from.
    pointed: Option<(Sheet, (u64, u64))>,
    pointer: Pointer,
    brush: Brush,
    /// These rise with each new picture, and each time the pointer moves or changes.
    drawn: u64,
    moved: u64,
    tried: Instant,
    lost: Option<Instant>,
}

impl Desk {
    fn open(monitor: HMONITOR) -> Result<Desk> {
        unsafe {
            let factory: IDXGIFactory1 = CreateDXGIFactory1()?;
            let (adapter, name) = (0..).map_while(|i| factory.EnumAdapters1(i).ok())
                .find_map(|a| (0..).map_while(|i| a.EnumOutputs(i).ok()).filter_map(|o| o.GetDesc().ok()).find(|d| d.Monitor == monitor).map(|d| (a.clone(), d.DeviceName)))
                .ok_or(E_FAIL)?;
            // It has to be the graphics card that the display is plugged into.
            let (device, context) = device_on(Some(&adapter.cast()?))?;
            let (copy, shown, size) = duplicate(&adapter, &name, &device)?;
            let (plain, brush) = (Sheet::new(&device, size)?, Brush::new(&device)?);
            Ok(Desk { device, context, adapter, name, copy: Some(copy), shown, size, plain, pointed: None, pointer: Pointer::default(), brush, drawn: 0, moved: 0, tried: Instant::now(), lost: None })
        }
    }

    /// Takes in what changed since the last time, if anything did.
    fn refresh(&mut self) -> Result<()> {
        let Some(copy) = self.copy.clone() else { return self.again() };
        let (mut about, mut frame) = (DXGI_OUTDUPL_FRAME_INFO::default(), None);
        unsafe {
            match copy.AcquireNextFrame(0, &mut about, &mut frame) {
                Ok(()) => {}
                Err(e) if e.code() == DXGI_ERROR_WAIT_TIMEOUT => return Ok(()),
                // The display changed, or something took it over. The last picture stands until it's back. This copy has to be
                // let go of before there can be another, so that waits for the next time.
                Err(e) if GONE.contains(&e.code()) => {
                    (self.copy, self.lost) = (None, Some(Instant::now()));
                    return Ok(());
                }
                Err(e) => return Err(e),
            }
            let done = self.take(&copy, &about, frame);
            let _ = copy.ReleaseFrame();
            match done {
                // It can be lost in the middle of this too.
                Err(e) if GONE.contains(&e.code()) => { (self.copy, self.lost) = (None, Some(Instant::now())); Ok(()) }
                done => done,
            }
        }
    }
    fn again(&mut self) -> Result<()> {
        if self.tried.elapsed() < Duration::from_millis(100) { return Ok(()) }
        self.tried = Instant::now();
        match duplicate(&self.adapter, &self.name, &self.device) {
            Ok((copy, shown, size)) => {
                (self.copy, self.shown, self.lost) = (Some(copy), shown, None);
                if size != self.size { (self.plain, self.pointed, self.size, self.drawn) = (Sheet::new(&self.device, size)?, None, size, 0); }
                Ok(())
            }
            // While Windows asks for permission for something, no program may look.
            Err(e) if e.code() != E_ACCESSDENIED && self.lost.is_some_and(|t| t.elapsed() > PATIENCE) => Err(e),
            Err(_) => Ok(()),
        }
    }
    unsafe fn take(&mut self, copy: &IDXGIOutputDuplication, about: &DXGI_OUTDUPL_FRAME_INFO, frame: Option<IDXGIResource>) -> Result<()> {
        unsafe {
            // Otherwise only the pointer changed, and the picture may not even be there.
            if about.LastPresentTime != 0 {
                let texture: ID3D11Texture2D = frame.ok_or(E_FAIL)?.cast()?;
                let mut is = D3D11_TEXTURE2D_DESC::default();
                texture.GetDesc(&mut is);
                if (is.Width, is.Height, is.Format) == (self.size.0, self.size.1, DXGI_FORMAT_B8G8R8A8_UNORM) && self.shown.turned.0 <= DXGI_MODE_ROTATION_IDENTITY.0 {
                    self.context.CopyResource(&self.plain.texture, &texture);
                } else {
                    let mut from = None;
                    self.device.CreateShaderResourceView(&texture, None, Some(&mut from))?;
                    let how = Shown { white: if is.Format == DXGI_FORMAT_R16G16B16A16_FLOAT { self.shown.white } else { 0.0 }, ..self.shown };
                    self.brush.paint(&self.context, &self.plain, &from.ok_or(E_FAIL)?, (0, 0), self.size, how, None);
                }
                self.drawn += 1;
            }
            if about.PointerShapeBufferSize > 0 {
                let (mut bytes, mut used, mut shape) = (vec![0u8; about.PointerShapeBufferSize as usize], 0, DXGI_OUTDUPL_POINTER_SHAPE_INFO::default());
                copy.GetFramePointerShape(bytes.len() as u32, bytes.as_mut_ptr().cast(), &mut used, &mut shape)?;
                let (w, h, over, invert) = pointer(&shape, &bytes);
                let make = |p: Option<Vec<u32>>| p.and_then(|p| picture(&self.device, w, h, Some(&p)).ok()).map(|p| p.1);
                (self.pointer.size, self.pointer.over, self.pointer.invert) = ((w, h), make(over), make(invert));
                self.moved += 1;
            }
            if about.LastMouseUpdateTime != 0 {
                let p = about.PointerPosition;
                (self.pointer.shown, self.pointer.at) = (p.Visible.as_bool(), (p.Position.x, p.Position.y));
                self.moved += 1;
            }
        }
        Ok(())
    }
    fn with_pointer(&mut self) -> Result<ID3D11Texture2D> {
        let now = (self.drawn, self.moved);
        if self.pointed.is_none() { self.pointed = Some((Sheet::new(&self.device, self.size)?, (0, 0))); }
        let (sheet, made) = self.pointed.as_mut().unwrap();
        if *made != now {
            *made = now;
            // Nobody may use the picture between these steps, or the pointer would flicker.
            let hold: ID3D11Multithread = self.device.cast()?;
            unsafe {
                hold.Enter();
                self.context.CopyResource(&sheet.texture, &self.plain.texture);
                let p = &self.pointer;
                if p.shown {
                    if let Some(from) = &p.over { self.brush.paint(&self.context, sheet, from, p.at, p.size, Shown::default(), Some(&self.brush.over)); }
                    if let Some(from) = &p.invert { self.brush.paint(&self.context, sheet, from, p.at, p.size, Shown::default(), Some(&self.brush.invert)); }
                }
                hold.Leave();
            }
        }
        Ok(sheet.texture.clone())
    }
}

/// How a display shows its picture: turned or not, and in HDR how bright ordinary white is, next to what HDR calls 1. Otherwise 0.
#[derive(Clone, Copy, Default)]
struct Shown { turned: DXGI_MODE_ROTATION, white: f32 }

/// Starts copying a display, and says how large it is the way people see it.
fn duplicate(adapter: &IDXGIAdapter1, name: &[u16; 32], device: &ID3D11Device) -> Result<(IDXGIOutputDuplication, Shown, (u32, u32))> {
    unsafe {
        let output = (0..).map_while(|i| adapter.EnumOutputs(i).ok()).find(|o| o.GetDesc().is_ok_and(|d| d.DeviceName == *name)).ok_or(E_FAIL)?;
        // In HDR the simple picture comes out far too bright, so it's asked for with all its light.
        let hdr = output.cast::<IDXGIOutput6>().and_then(|o| o.GetDesc1()).is_ok_and(|d| d.ColorSpace == DXGI_COLOR_SPACE_RGB_FULL_G2084_NONE_P2020);
        let full = if hdr { output.cast::<IDXGIOutput5>().and_then(|o| o.DuplicateOutput1(device, 0, &[DXGI_FORMAT_R16G16B16A16_FLOAT, DXGI_FORMAT_B8G8R8A8_UNORM])).ok() } else { None };
        let copy = match full { Some(c) => c, None => output.cast::<IDXGIOutput1>()?.DuplicateOutput(device)? };
        let (about, place) = (copy.GetDesc(), output.GetDesc()?.DesktopCoordinates);
        let (a, b) = (about.ModeDesc.Width, about.ModeDesc.Height);
        let tall = place.bottom - place.top > place.right - place.left;
        Ok((copy, Shown { turned: about.Rotation, white: if hdr { white(name).unwrap_or(2.5) } else { 0.0 } }, if tall { (a.min(b), a.max(b)) } else { (a.max(b), a.min(b)) }))
    }
}

/// How bright Windows shows ordinary white on an HDR display, which is a slider in Settings.
fn white(name: &[u16; 32]) -> Option<f32> {
    unsafe {
        let (mut n, mut m) = (0, 0);
        GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut n, &mut m).ok().ok()?;
        let (mut paths, mut modes) = (vec![DISPLAYCONFIG_PATH_INFO::default(); n as usize], vec![DISPLAYCONFIG_MODE_INFO::default(); m as usize]);
        QueryDisplayConfig(QDC_ONLY_ACTIVE_PATHS, &mut n, paths.as_mut_ptr(), &mut m, modes.as_mut_ptr(), None).ok().ok()?;
        paths.iter().take(n as usize).find_map(|p| {
            let mut source = DISPLAYCONFIG_SOURCE_DEVICE_NAME::default();
            source.header = DISPLAYCONFIG_DEVICE_INFO_HEADER { r#type: DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME, size: size_of_val(&source) as u32, adapterId: p.sourceInfo.adapterId, id: p.sourceInfo.id };
            if DisplayConfigGetDeviceInfo(&mut source.header) != 0 || source.viewGdiDeviceName != *name { return None }
            let mut level = DISPLAYCONFIG_SDR_WHITE_LEVEL::default();
            level.header = DISPLAYCONFIG_DEVICE_INFO_HEADER { r#type: DISPLAYCONFIG_DEVICE_INFO_GET_SDR_WHITE_LEVEL, size: size_of_val(&level) as u32, adapterId: p.targetInfo.adapterId, id: p.targetInfo.id };
            (DisplayConfigGetDeviceInfo(&mut level.header) == 0 && level.SDRWhiteLevel > 0).then_some(level.SDRWhiteLevel as f32 / 1000.0)
        })
    }
}

/// A pointer as pictures: what's drawn over the screen, and where the screen is inverted, as the text pointer does to be seen on anything.
fn pointer(shape: &DXGI_OUTDUPL_POINTER_SHAPE_INFO, bytes: &[u8]) -> (u32, u32, Option<Vec<u32>>, Option<Vec<u32>>) {
    const BLACK: u32 = 0xFF00_0000;
    const WHITE: u32 = 0xFFFF_FFFF;
    let one_bit = shape.Type == DXGI_OUTDUPL_POINTER_SHAPE_TYPE_MONOCHROME.0 as u32;
    // The two halves of a black and white pointer are below each other.
    let (w, h, pitch) = (shape.Width as usize, shape.Height as usize / if one_bit { 2 } else { 1 }, shape.Pitch as usize);
    let (mut over, mut invert) = (vec![0u32; w * h], vec![0u32; w * h]);
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            if one_bit {
                let bit = |row: usize| bytes.get(row * pitch + x / 8).is_some_and(|b| b & (0x80 >> (x % 8)) != 0);
                match (bit(y), bit(y + h)) { (false, false) => over[i] = BLACK, (false, true) => over[i] = WHITE, (true, true) => invert[i] = WHITE, _ => {} }
                continue;
            }
            let Some(p) = bytes.get(y * pitch + x * 4..y * pitch + x * 4 + 4) else { continue };
            let (colour, a) = (u32::from_le_bytes([p[0], p[1], p[2], 0]), p[3] as u32);
            if shape.Type == DXGI_OUTDUPL_POINTER_SHAPE_TYPE_MASKED_COLOR.0 as u32 {
                if a == 0 { over[i] = BLACK | colour } else if colour != 0 { invert[i] = BLACK | colour }
            } else {
                let of = |c: u8| (c as u32 * a + 127) / 255;
                over[i] = a << 24 | of(p[2]) << 16 | of(p[1]) << 8 | of(p[0]);
            }
        }
    }
    let any = |p: Vec<u32>| p.iter().any(|c| *c != 0).then_some(p);
    (w as u32, h as u32, any(over), any(invert))
}

/// Draws one picture onto another.
struct Brush { corners: ID3D11VertexShader, fill: ID3D11PixelShader, calm: ID3D11PixelShader, turn: ID3D11Buffer, over: ID3D11BlendState, invert: ID3D11BlendState }
const SHADERS: &str = "
cbuffer Turn : register(b0) { float4 across, down; };
struct Spot { float4 at : SV_Position; float2 from : TEXCOORD; };
Spot corners(uint i : SV_VertexID) {
    float3 p = float3(i & 1, i >> 1, 1);
    Spot s;
    s.at = float4(p.x * 2 - 1, 1 - p.y * 2, 0, 1);
    s.from = float2(dot(p, across.xyz), dot(p, down.xyz));
    return s;
}
Texture2D picture : register(t0);
SamplerState exact : register(s0);
float4 fill(Spot s) : SV_Target { return picture.Sample(exact, s.from); }
// HDR light to ordinary colours. What's brighter than white becomes white, as Windows does it.
float4 calm(Spot s) : SV_Target {
    float3 c = saturate(picture.Sample(exact, s.from).rgb / across.w);
    return float4(c <= 0.0031308 ? c * 12.92 : 1.055 * pow(c, 1 / 2.4) - 0.055, 1);
}
";
impl Brush {
    fn new(device: &ID3D11Device) -> Result<Brush> {
        unsafe {
            let compile = |name: PCSTR, kind: PCSTR| -> Result<Vec<u8>> {
                let mut code: Option<ID3DBlob> = None;
                D3DCompile(SHADERS.as_ptr().cast(), SHADERS.len(), None, None, None, name, kind, 0, 0, &mut code, None)?;
                let code = code.ok_or(E_FAIL)?;
                Ok(std::slice::from_raw_parts(code.GetBufferPointer() as *const u8, code.GetBufferSize()).to_vec())
            };
            let (mut corners, mut fill, mut calm, mut turn) = (None, None, None, None);
            device.CreateVertexShader(&compile(s!("corners"), s!("vs_4_0"))?, None, Some(&mut corners))?;
            device.CreatePixelShader(&compile(s!("fill"), s!("ps_4_0"))?, None, Some(&mut fill))?;
            device.CreatePixelShader(&compile(s!("calm"), s!("ps_4_0"))?, None, Some(&mut calm))?;
            device.CreateBuffer(&D3D11_BUFFER_DESC { ByteWidth: 32, BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32, ..Default::default() }, None, Some(&mut turn))?;
            let blend = |from, to| -> Result<ID3D11BlendState> {
                let mut about = D3D11_BLEND_DESC::default();
                about.RenderTarget[0] = D3D11_RENDER_TARGET_BLEND_DESC {
                    BlendEnable: true.into(), SrcBlend: from, DestBlend: to, BlendOp: D3D11_BLEND_OP_ADD,
                    SrcBlendAlpha: D3D11_BLEND_ZERO, DestBlendAlpha: D3D11_BLEND_ONE, BlendOpAlpha: D3D11_BLEND_OP_ADD, RenderTargetWriteMask: D3D11_COLOR_WRITE_ENABLE_ALL.0 as u8,
                };
                let mut made = None;
                device.CreateBlendState(&about, Some(&mut made))?;
                made.ok_or_else(|| Error::from(E_FAIL))
            };
            let (over, invert) = (blend(D3D11_BLEND_ONE, D3D11_BLEND_INV_SRC_ALPHA)?, blend(D3D11_BLEND_INV_DEST_COLOR, D3D11_BLEND_INV_SRC_COLOR)?);
            Ok(Brush { corners: corners.ok_or(E_FAIL)?, fill: fill.ok_or(E_FAIL)?, calm: calm.ok_or(E_FAIL)?, turn: turn.ok_or(E_FAIL)?, over, invert })
        }
    }
    /// A turned display hands over its picture the way the panel is built, lying on its side.
    #[allow(clippy::too_many_arguments)]
    unsafe fn paint(&self, c: &ID3D11DeviceContext, onto: &Sheet, from: &ID3D11ShaderResourceView, at: (i32, i32), size: (u32, u32), how: Shown, blend: Option<&ID3D11BlendState>) {
        let mut turn: [[f32; 4]; 2] = match how.turned {
            DXGI_MODE_ROTATION_ROTATE90 => [[0.0, 1.0, 0.0, 0.0], [-1.0, 0.0, 1.0, 0.0]],
            DXGI_MODE_ROTATION_ROTATE180 => [[-1.0, 0.0, 1.0, 0.0], [0.0, -1.0, 1.0, 0.0]],
            DXGI_MODE_ROTATION_ROTATE270 => [[0.0, -1.0, 1.0, 0.0], [1.0, 0.0, 0.0, 0.0]],
            _ => [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0]],
        };
        turn[0][3] = how.white;
        unsafe {
            let hold = c.cast::<ID3D11Multithread>();
            if let Ok(h) = &hold { h.Enter(); }
            c.UpdateSubresource(&self.turn, 0, None, turn.as_ptr().cast(), 0, 0);
            c.IASetInputLayout(None);
            c.IASetPrimitiveTopology(D3D11_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP);
            c.VSSetShader(&self.corners, None);
            c.VSSetConstantBuffers(0, Some(&[Some(self.turn.clone())]));
            c.PSSetShader(if how.white > 0.0 { &self.calm } else { &self.fill }, None);
            c.PSSetConstantBuffers(0, Some(&[Some(self.turn.clone())]));
            c.PSSetShaderResources(0, Some(&[Some(from.clone())]));
            c.PSSetSamplers(0, Some(&[None]));
            c.RSSetState(None);
            c.RSSetViewports(Some(&[D3D11_VIEWPORT { TopLeftX: at.0 as f32, TopLeftY: at.1 as f32, Width: size.0 as f32, Height: size.1 as f32, MinDepth: 0.0, MaxDepth: 1.0 }]));
            c.OMSetRenderTargets(Some(&[Some(onto.onto.clone())]), None);
            c.OMSetBlendState(blend, None, u32::MAX);
            c.Draw(4, 0);
            // Left bound, it couldn't be read from.
            c.OMSetRenderTargets(Some(&[None]), None);
            c.PSSetShaderResources(0, Some(&[None]));
            if let Ok(h) = &hold { h.Leave(); }
        }
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_WARP;

    /// Windows' own graphics card made of software, which every PC has.
    fn card() -> (ID3D11Device, ID3D11DeviceContext) {
        let (mut d, mut c) = (None, None);
        unsafe { D3D11CreateDevice(None, D3D_DRIVER_TYPE_WARP, Default::default(), D3D11_CREATE_DEVICE_BGRA_SUPPORT, None, D3D11_SDK_VERSION, Some(&mut d), None, Some(&mut c)).unwrap() };
        let c = c.unwrap();
        unsafe { let _ = c.cast::<ID3D11Multithread>().unwrap().SetMultithreadProtected(true); }
        (d.unwrap(), c)
    }
    pub fn read(d: &ID3D11Device, c: &ID3D11DeviceContext, from: &ID3D11Texture2D) -> Vec<Vec<u32>> {
        unsafe {
            let mut about = D3D11_TEXTURE2D_DESC::default();
            from.GetDesc(&mut about);
            (about.Usage, about.BindFlags, about.CPUAccessFlags, about.MiscFlags) = (D3D11_USAGE_STAGING, 0, D3D11_CPU_ACCESS_READ.0 as u32, 0);
            let mut copy = None;
            d.CreateTexture2D(&about, None, Some(&mut copy)).unwrap();
            let copy = copy.unwrap();
            c.CopyResource(&copy, from);
            let mut m = D3D11_MAPPED_SUBRESOURCE::default();
            c.Map(&copy, 0, D3D11_MAP_READ, 0, Some(&mut m)).unwrap();
            (0..about.Height as usize).map(|y| std::slice::from_raw_parts((m.pData as *const u8).add(y * m.RowPitch as usize).cast::<u32>(), about.Width as usize).iter().map(|p| p & 0xFF_FFFF).collect()).collect()
        }
    }
    fn shape(kind: DXGI_OUTDUPL_POINTER_SHAPE_TYPE, width: u32, height: u32, pitch: u32) -> DXGI_OUTDUPL_POINTER_SHAPE_INFO {
        DXGI_OUTDUPL_POINTER_SHAPE_INFO { Type: kind.0 as u32, Width: width, Height: height, Pitch: pitch, ..Default::default() }
    }

    #[test]
    fn every_kind_of_pointer_becomes_a_picture() {
        // Black, white, see-through and inverted, side by side.
        let (w, h, over, invert) = pointer(&shape(DXGI_OUTDUPL_POINTER_SHAPE_TYPE_MONOCHROME, 4, 2, 1), &[0b0011_0000, 0b0101_0000]);
        assert_eq!((w, h), (4, 1));
        assert_eq!((over.unwrap(), invert.unwrap()), (vec![0xFF00_0000, 0xFFFF_FFFF, 0, 0], vec![0, 0, 0, 0xFFFF_FFFF]));
        let (.., over, invert) = pointer(&shape(DXGI_OUTDUPL_POINTER_SHAPE_TYPE_COLOR, 2, 1, 8), &[255, 0, 0, 128, 9, 9, 9, 0]);
        assert_eq!((over.unwrap(), invert), (vec![0x8000_0080, 0], None));
        let (.., over, invert) = pointer(&shape(DXGI_OUTDUPL_POINTER_SHAPE_TYPE_MASKED_COLOR, 3, 1, 12), &[1, 2, 3, 0, 255, 255, 255, 255, 0, 0, 0, 255]);
        assert_eq!((over.unwrap(), invert.unwrap()), (vec![0xFF03_0201, 0, 0], vec![0, 0xFFFF_FFFF, 0]));
        // Cut short, it's drawn as far as it goes.
        assert!(pointer(&shape(DXGI_OUTDUPL_POINTER_SHAPE_TYPE_COLOR, 2, 2, 8), &[0, 0, 0]).2.is_none());
    }
    #[test]
    fn the_pointer_is_drawn_on_the_picture() {
        let (d, c) = card();
        let (brush, sheet) = (Brush::new(&d).unwrap(), Sheet::new(&d, (4, 3)).unwrap());
        let still = Shown::default();
        let of = |w, h, p: &[u32]| picture(&d, w, h, Some(p)).unwrap().1;
        unsafe {
            brush.paint(&c, &sheet, &of(1, 1, &[0xFF20_4060]), (0, 0), (4, 3), still, None);
            brush.paint(&c, &sheet, &of(2, 1, &[0xFFFF_0000, 0]), (1, 1), (2, 1), still, Some(&brush.over));
            brush.paint(&c, &sheet, &of(1, 1, &[0xFFFF_FFFF]), (3, 2), (1, 1), still, Some(&brush.invert));
            // Half off the corner, as it is at the edges of a screen.
            brush.paint(&c, &sheet, &of(2, 2, &[1, 2, 3, 0xFF00_FF00]), (-1, -1), (2, 2), still, Some(&brush.over));
        }
        let b = 0x20_4060;
        assert_eq!(read(&d, &c, &sheet.texture), [[0x00_FF00, b, b, b], [b, 0xFF_0000, b, b], [b, b, b, 0xDF_BF9F]]);
    }
    #[test]
    fn a_turned_display_is_put_upright() {
        let (d, c) = card();
        let brush = Brush::new(&d).unwrap();
        // What the panel shows, 3 wide and 2 high.
        let from = picture(&d, 3, 2, Some(&[1, 2, 3, 4, 5, 6])).unwrap().1;
        let turn = |r, w, h| { let s = Sheet::new(&d, (w, h)).unwrap(); unsafe { brush.paint(&c, &s, &from, (0, 0), (w, h), Shown { turned: r, white: 0.0 }, None) }; read(&d, &c, &s.texture) };
        assert_eq!(turn(DXGI_MODE_ROTATION_IDENTITY, 3, 2), [[1, 2, 3], [4, 5, 6]]);
        assert_eq!(turn(DXGI_MODE_ROTATION_ROTATE90, 2, 3), [[4, 1], [5, 2], [6, 3]]);
        assert_eq!(turn(DXGI_MODE_ROTATION_ROTATE180, 3, 2), [[6, 5, 4], [3, 2, 1]]);
        assert_eq!(turn(DXGI_MODE_ROTATION_ROTATE270, 2, 3), [[3, 6], [2, 5], [1, 4]]);
    }
}
