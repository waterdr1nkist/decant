//! Runs learned models in ONNX Runtime, for the ones Windows' own machine learning (mind.rs) can't read. The runtime is an add-on. Its library is
//! opened while somebody has a session, and closed with the last one, so that it holds on to no memory a game may want and can be deleted or moved.
//!
//! It's spoken to through its C API: one long table of functions, where each keeps its place in every later version.

use crate::addons;
use crate::proc::Res;
use libloading::os::windows::{Library, Symbol, LOAD_LIBRARY_SEARCH_DEFAULT_DIRS, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR};
use std::any::Any;
use std::ffi::{c_char, c_void, CStr, CString};
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::ptr::{null, null_mut};
use std::sync::{Arc, Mutex, MutexGuard, Weak};

pub const RUNTIME: &str = "onnx-directml";
const MISSING: &str = "This needs the Modern AI Runtime. Install it in Settings, under Add-ons.";
const BUSY: &str = "The AI runtime is in use. Try again once it's done.";

/// The version of the table that's asked for. Everything used here is in it, and newer runtimes still give it out.
const VERSION: u32 = 17;
/// Where each function is in the table, counted in onnxruntime_c_api.h of 1.24.4.
mod at {
    pub const MESSAGE: usize = 2;
    pub const NEW_ENV: usize = 3;
    pub const NO_TELEMETRY: usize = 6;
    pub const NEW_SESSION: usize = 7;
    pub const RUN: usize = 9;
    pub const NEW_OPTIONS: usize = 10;
    pub const EXECUTION_MODE: usize = 13;
    pub const NO_MEMORY_PATTERN: usize = 17;
    pub const THREADS: usize = 24;
    pub const NEW_TENSOR: usize = 49;
    pub const DATA: usize = 51;
    pub const KIND: usize = 60;
    pub const DIMENSIONS: usize = 61;
    pub const SHAPE: usize = 62;
    pub const COUNT: usize = 64;
    pub const ABOUT: usize = 65;
    pub const NEW_MEMORY: usize = 69;
    pub const FREE_ENV: usize = 92;
    pub const FREE_STATUS: usize = 93;
    pub const FREE_MEMORY: usize = 94;
    pub const FREE_SESSION: usize = 95;
    pub const FREE_VALUE: usize = 96;
    pub const FREE_ABOUT: usize = 99;
    pub const FREE_OPTIONS: usize = 100;
    pub const SETTING: usize = 130;
    pub const PROVIDER: usize = 195;
}
const FLOAT: i32 = 1;
const INT64: i32 = 7;
const BOOL: i32 = 9;

/// Anything of the runtime's own. What's inside is its business.
type Thing = *mut c_void;
/// Nothing when it went well, otherwise what went wrong.
type Status = *mut c_void;
/// A function from the table, as what it really is.
macro_rules! call { ($api:expr, $at:expr, ($($kind:ty),*) $(-> $out:ty)?, $($v:expr),*) => { std::mem::transmute::<*const c_void, unsafe extern "system" fn($($kind),*) $(-> $out)?>(*$api.0.add($at))($($v),*) } }

#[derive(Clone, Copy)]
struct Api(*const *const c_void);
impl Api {
    /// What the runtime says went wrong, if something did.
    unsafe fn ok(self, s: Status) -> Res {
        if s.is_null() { return Ok(()) }
        let text = CStr::from_ptr(call!(self, at::MESSAGE, (Status) -> *const c_char, s)).to_string_lossy().lines().next().unwrap_or_default().to_string();
        call!(self, at::FREE_STATUS, (Status), s);
        Err(format!("The AI runtime couldn't do this: {text}"))
    }
    unsafe fn free(self, how: usize, what: Thing) { if !what.is_null() { call!(self, how, (Thing), what) } }
}
/// Given back to the runtime when it's let go of, whatever happens in between.
struct Own(Api, usize, Thing);
impl Drop for Own { fn drop(&mut self) { unsafe { self.0.free(self.1, self.2) } } }

/// The library, while it's open. `env` goes first and the library last, which is the order they're in here.
struct Runtime { env: Own, api: Api, _dll: Library }
// The table never changes, and the runtime lets any thread use its environment.
unsafe impl Send for Runtime {}
unsafe impl Sync for Runtime {}

static OPEN: Mutex<Weak<Runtime>> = Mutex::new(Weak::new());
fn opened() -> MutexGuard<'static, Weak<Runtime>> { OPEN.lock().unwrap_or_else(|p| p.into_inner()) }

impl Runtime {
    fn get() -> Res<Arc<Self>> {
        let mut open = opened();
        if let Some(r) = open.upgrade() { return Ok(r) }
        let r = Arc::new(Self::load(&addons::file(RUNTIME))?);
        *open = Arc::downgrade(&r);
        Ok(r)
    }
    fn load(dll: &Path) -> Res<Self> {
        if !dll.is_file() { return Err(MISSING.into()) }
        let broken = |e: &dyn std::fmt::Display| format!("The AI runtime couldn't be started: {e}");
        unsafe {
            // By its full path, because Windows has an older one of the same name. What it needs is looked for beside it and in Windows, and nowhere else.
            let lib = Library::load_with_flags(dll, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_DEFAULT_DIRS).map_err(|e| broken(&e))?;
            let base: Symbol<unsafe extern "system" fn() -> *const [*const c_void; 2]> = lib.get(b"OrtGetApiBase\0").map_err(|e| broken(&e))?;
            let base = base();
            if base.is_null() { return Err(broken(&"it has no functions")) }
            let table = std::mem::transmute::<*const c_void, unsafe extern "system" fn(u32) -> *const *const c_void>((*base)[0])(VERSION);
            if table.is_null() { return Err(broken(&"it's too old")) }
            let api = Api(table);
            let mut env = null_mut();
            // Only errors. Everything else would go to a console nobody sees.
            api.ok(call!(api, at::NEW_ENV, (i32, *const c_char, *mut Thing) -> Status, 3, c"decant".as_ptr(), &mut env))?;
            let env = Own(api, at::FREE_ENV, env);
            api.ok(call!(api, at::NO_TELEMETRY, (Thing) -> Status, env.2))?;
            Ok(Runtime { env, api, _dll: lib })
        }
    }
}

/// Whether the runtime is on this PC.
pub fn ready() -> bool { addons::ready(RUNTIME) }
/// Keeps the library closed for as long as what this gives is kept, so its files can be deleted or moved.
pub fn let_go() -> Res<Box<dyn Any>> {
    let open = opened();
    if open.strong_count() > 0 { return Err(BUSY.into()) }
    Ok(Box::new(open))
}

/// Numbers in a shape, which is what goes into a model and what comes out.
#[derive(Clone, Debug, PartialEq)]
pub enum Tensor {
    Float(Vec<f32>, Vec<i64>),
    Int(Vec<i64>, Vec<i64>),
    /// One yes or no, for a model that has two ways through it.
    Yes(bool),
}
impl Tensor {
    fn shape(&self) -> &[i64] { match self { Tensor::Float(_, s) | Tensor::Int(_, s) => s, Tensor::Yes(_) => &[1] } }
    fn len(&self) -> usize { match self { Tensor::Float(v, _) => v.len(), Tensor::Int(v, _) => v.len(), Tensor::Yes(_) => 1 } }
    /// The runtime reads as many numbers as the shape says, so that has to be as many as there are.
    fn fits(&self) -> bool { self.shape().iter().try_fold(1usize, |n, d| n.checked_mul(usize::try_from(*d).ok()?)) == Some(self.len()) }
    pub fn floats(self) -> Res<Vec<f32>> { match self { Tensor::Float(v, _) => Ok(v), _ => Err(ODD.into()) } }
}
pub const ODD: &str = "The AI model gave an answer that makes no sense. Repair it in Settings, under Add-ons.";

/// Where a model should run. `Card` still falls back to the processor by itself.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Place {
    Card,
    /// One thread, for a model so small that more would only get in each other's way.
    Processor,
    /// Half of the processor, for a large one.
    Cores,
}
/// How much of the main graphics card's memory is free, in bytes. Windows lets a program have more, but takes it from the others to do so.
pub fn room() -> u64 {
    use windows::core::Interface;
    use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIAdapter3, IDXGIFactory1, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, DXGI_QUERY_VIDEO_MEMORY_INFO};
    let look = || unsafe {
        let card: IDXGIAdapter3 = CreateDXGIFactory1::<IDXGIFactory1>()?.EnumAdapters1(0)?.cast()?;
        let mut m = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
        card.QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, &mut m)?;
        windows::core::Result::Ok(m.Budget.saturating_sub(m.CurrentUsage))
    };
    look().unwrap_or(0)
}
/// Leaves the other half to whatever else is going on.
fn cores() -> i32 { (std::thread::available_parallelism().map_or(2, |n| n.get()) / 2).clamp(1, 8) as i32 }

/// A model that's ready to be asked. Closing it gives back everything it had, on the graphics card too.
pub struct Session { session: Own, place: Place, runtime: Arc<Runtime> }
// One thread at a time uses it, which `&mut self` sees to. It needn't always be the same one.
unsafe impl Send for Session {}
impl Session {
    pub fn open(model: &Path, place: Place) -> Res<Self> {
        let runtime = Runtime::get()?;
        if !model.is_file() { return Err("The AI model isn't there. Install it in Settings, under Add-ons.".into()) }
        // No card, an old one, or one that's out of memory: the processor can do it too.
        if place == Place::Card { if let Ok(s) = Self::on(&runtime, model, place) { return Ok(s) } }
        Self::on(&runtime, model, if place == Place::Card { Place::Cores } else { place })
    }
    fn on(runtime: &Arc<Runtime>, model: &Path, place: Place) -> Res<Self> {
        let api = runtime.api;
        unsafe {
            let mut options = null_mut();
            api.ok(call!(api, at::NEW_OPTIONS, (*mut Thing) -> Status, &mut options))?;
            let options = Own(api, at::FREE_OPTIONS, options);
            if place == Place::Card {
                // DirectML works through a model in order, and looks after its own memory.
                api.ok(call!(api, at::NO_MEMORY_PATTERN, (Thing) -> Status, options.2))?;
                api.ok(call!(api, at::EXECUTION_MODE, (Thing, i32) -> Status, options.2, 0))?;
                // Otherwise it makes one piece of work of a whole model and wants the memory for all of it at once, which for a large one is more than any card has.
                api.ok(call!(api, at::SETTING, (Thing, *const c_char, *const c_char) -> Status, options.2, c"ep.dml.disable_graph_fusion".as_ptr(), c"1".as_ptr()))?;
                let mut directml: *const *const c_void = null();
                api.ok(call!(api, at::PROVIDER, (*const c_char, u32, *mut *const *const c_void) -> Status, c"DML".as_ptr(), VERSION, &mut directml))?;
                if directml.is_null() { return Err(ODD.into()) }
                // The first function in its own table takes the number of a card. 0 is the main one.
                api.ok(call!(Api(directml), 0, (Thing, i32) -> Status, options.2, 0))?;
            } else {
                api.ok(call!(api, at::THREADS, (Thing, i32) -> Status, options.2, if place == Place::Cores { cores() } else { 1 }))?;
            }
            let path: Vec<u16> = model.as_os_str().encode_wide().chain([0]).collect();
            let mut session = null_mut();
            api.ok(call!(api, at::NEW_SESSION, (Thing, *const u16, Thing, *mut Thing) -> Status, runtime.env.2, path.as_ptr(), options.2, &mut session))?;
            Ok(Session { session: Own(api, at::FREE_SESSION, session), place, runtime: runtime.clone() })
        }
    }
    /// Where it ended up running.
    #[allow(dead_code)]
    pub fn place(&self) -> Place { self.place }

    /// Asks once. Everything has the name it has in the model, and the answers come in the order they're asked for.
    pub fn run(&mut self, give: &[(&str, &Tensor)], want: &[&str]) -> Res<Vec<Tensor>> {
        let api = self.runtime.api;
        let names = |all: Vec<&str>| all.into_iter().map(|n| CString::new(n).map_err(|e| e.to_string())).collect::<Res<Vec<_>>>();
        let (ins, outs) = (names(give.iter().map(|g| g.0).collect())?, names(want.to_vec())?);
        let pointers = |all: &[CString]| all.iter().map(|n| n.as_ptr()).collect::<Vec<_>>();
        unsafe {
            let mut memory = null_mut();
            api.ok(call!(api, at::NEW_MEMORY, (i32, i32, *mut Thing) -> Status, 1, 0, &mut memory))?;
            let memory = Own(api, at::FREE_MEMORY, memory);
            let mut values = vec![];
            for (_, t) in give {
                if !t.fits() { return Err("This doesn't fit the AI model.".into()) }
                // The runtime only looks at these, although the type says it could write.
                let (data, bytes, kind) = match t { Tensor::Float(v, _) => (v.as_ptr() as Thing, size_of_val(&v[..]), FLOAT), Tensor::Int(v, _) => (v.as_ptr() as Thing, size_of_val(&v[..]), INT64), Tensor::Yes(b) => (b as *const bool as Thing, 1, BOOL) };
                let mut value = null_mut();
                api.ok(call!(api, at::NEW_TENSOR, (Thing, Thing, usize, *const i64, usize, i32, *mut Thing) -> Status, memory.2, data, bytes, t.shape().as_ptr(), t.shape().len(), kind, &mut value))?;
                values.push(Own(api, at::FREE_VALUE, value));
            }
            let inputs: Vec<Thing> = values.iter().map(|v| v.2).collect();
            let mut got = vec![null_mut(); want.len()];
            let went = api.ok(call!(api, at::RUN, (Thing, Thing, *const *const c_char, *const Thing, usize, *const *const c_char, usize, *mut Thing) -> Status,
                self.session.2, null_mut(), pointers(&ins).as_ptr(), inputs.as_ptr(), inputs.len(), pointers(&outs).as_ptr(), want.len(), got.as_mut_ptr()));
            let got: Vec<Own> = got.into_iter().map(|v| Own(api, at::FREE_VALUE, v)).collect();
            went?;
            got.iter().map(|v| read(api, v.2)).collect()
        }
    }
}

/// Copies an answer out of the runtime's own memory.
unsafe fn read(api: Api, value: Thing) -> Res<Tensor> {
    let mut about = null_mut();
    api.ok(call!(api, at::ABOUT, (Thing, *mut Thing) -> Status, value, &mut about))?;
    let about = Own(api, at::FREE_ABOUT, about);
    let (mut kind, mut count, mut sides) = (0i32, 0usize, 0usize);
    api.ok(call!(api, at::KIND, (Thing, *mut i32) -> Status, about.2, &mut kind))?;
    api.ok(call!(api, at::COUNT, (Thing, *mut usize) -> Status, about.2, &mut count))?;
    api.ok(call!(api, at::DIMENSIONS, (Thing, *mut usize) -> Status, about.2, &mut sides))?;
    let mut shape = vec![0i64; sides];
    api.ok(call!(api, at::SHAPE, (Thing, *mut i64, usize) -> Status, about.2, shape.as_mut_ptr(), sides))?;
    let mut data: Thing = null_mut();
    api.ok(call!(api, at::DATA, (Thing, *mut Thing) -> Status, value, &mut data))?;
    if data.is_null() && count > 0 { return Err(ODD.into()) }
    match kind {
        _ if count == 0 => Ok(Tensor::Float(vec![], shape)),
        FLOAT => Ok(Tensor::Float(std::slice::from_raw_parts(data as *const f32, count).to_vec(), shape)),
        INT64 => Ok(Tensor::Int(std::slice::from_raw_parts(data as *const i64, count).to_vec(), shape)),
        _ => Err(ODD.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn without_the_runtime_it_says_what_to_do() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(Runtime::load(&d.path().join("onnxruntime.dll")).err().unwrap(), MISSING);
        // Something else by that name isn't a runtime either, and doesn't take Decant down with it.
        std::fs::write(d.path().join("onnxruntime.dll"), b"MZ, but nothing else").unwrap();
        assert!(Runtime::load(&d.path().join("onnxruntime.dll")).err().unwrap().starts_with("The AI runtime couldn't be started: "));
        // A real library without the function it should have.
        let other = PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join(r"System32\version.dll");
        assert!(Runtime::load(&other).is_err());
    }
    #[test]
    fn numbers_have_to_fill_their_shape() {
        for (n, shape, fits) in [(6, vec![2, 3], true), (1, vec![], true), (6, vec![2, 4], false), (6, vec![-2, -3], false), (0, vec![0, 5], true), (1, vec![i64::MAX, i64::MAX], false)] {
            assert_eq!(Tensor::Float(vec![0.0; n], shape.clone()).fits(), fits, "{n} {shape:?}");
        }
        assert!(Tensor::Int(vec![1], vec![]).floats().is_err());
        assert!(Tensor::Yes(true).fits() && Tensor::Yes(false).shape() == [1] && Tensor::Yes(true).floats().is_err());
    }

    /// What this program has on the main graphics card, in bytes.
    fn on_card() -> u64 {
        use windows::core::Interface;
        use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIAdapter3, IDXGIFactory1, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, DXGI_QUERY_VIDEO_MEMORY_INFO};
        unsafe {
            let card: IDXGIAdapter3 = CreateDXGIFactory1::<IDXGIFactory1>().unwrap().EnumAdapters1(0).unwrap().cast().unwrap();
            let mut m = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
            card.QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, &mut m).unwrap();
            m.CurrentUsage
        }
    }
    /// DECANT_ORT is a folder with a copy of the runtime, and DECANT_FACES one with the face finder, which is small and has one plain input.
    #[test]
    #[ignore = "needs the runtime"]
    fn a_session_opens_answers_and_leaves_nothing_behind() {
        let dir = PathBuf::from(std::env::var_os("DECANT_ORT").unwrap());
        let model = PathBuf::from(std::env::var_os("DECANT_FACES").unwrap()).join("face_detection_yunet_2023mar.onnx");
        addons::stand_in(RUNTIME, dir.clone());
        assert!(ready());
        let picture = Tensor::Float(vec![100.0; 3 * 640 * 640], vec![1, 3, 640, 640]);
        let (mut said, before) = (vec![], on_card());
        for place in [Place::Processor, Place::Card, Place::Card] {
            let start = std::time::Instant::now();
            let mut s = Session::open(&model, place).unwrap();
            let out = s.run(&[("input", &picture)], &["cls_8", "bbox_32"]).unwrap();
            println!("asked for {place:?}, got {:?}: {:.2} s, {} MB on the card", s.place(), start.elapsed().as_secs_f64(), (on_card().saturating_sub(before)) >> 20);
            assert!(matches!(&out[..], [Tensor::Float(a, x), Tensor::Float(b, y)] if a.len() == 6400 && x == &[1, 6400, 1] && b.len() == 1600 && y == &[1, 400, 4]));
            assert!(s.run(&[("input", &picture)], &["nothing"]).unwrap_err().starts_with("The AI runtime couldn't do this: "));
            assert_eq!(let_go().err().unwrap(), BUSY);
            said.push(out[0].clone().floats().unwrap());
            drop(s);
            assert!(let_go().is_ok());
            // Nobody has the library open, or Windows wouldn't allow this.
            let (a, b) = (dir.join("onnxruntime.dll"), dir.join("moved.dll"));
            std::fs::OpenOptions::new().write(true).open(&a).expect("still in use");
            std::fs::rename(&a, &b).and_then(|()| std::fs::rename(&b, &a)).unwrap();
        }
        let apart = said[0].iter().zip(&said[1]).fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
        println!("processor and card differ by {apart}");
        assert!(apart < 0.01);
        std::thread::sleep(std::time::Duration::from_millis(300));
        let left = on_card().saturating_sub(before) >> 20;
        println!("{left} MB left on the card");
        assert!(left < 8, "{left} MB");
    }
}
