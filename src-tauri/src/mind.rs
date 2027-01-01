//! Runs a learned model in the machine learning that's part of Windows: on the graphics card when that's quicker, otherwise on the processor.

use crate::proc::Res;
use std::sync::Mutex;
use std::time::Instant;
use windows::core::{Error, Interface, Result, HSTRING};
use windows::AI::MachineLearning::{LearningModel, LearningModelBinding, LearningModelDevice, LearningModelDeviceKind, LearningModelSession, LearningModelSessionOptions, TensorFloat};

/// A model, and what there is to know about it.
pub struct About {
    pub open: fn() -> Res<LearningModel>,
    /// What goes in, and how many numbers are wanted. A model with several answers gives them one after another, in its own order, and the ones after that aren't read.
    pub shape: &'static [i64],
    pub out: usize,
    /// How long the graphics card may take before the processor gets a go too, in seconds.
    pub slow: f64,
    pub say: fn(Error) -> String,
    /// For when what comes out makes no sense.
    pub bad: &'static str,
    /// What was quicker the last time, and on which graphics card, so it isn't tried out again.
    pub best: Mutex<Option<(String, bool)>>,
}

struct Runner { session: LearningModelSession, input: HSTRING, outputs: Vec<HSTRING>, about: &'static About }
impl Drop for Runner { fn drop(&mut self) { let _ = self.session.Close(); } }
impl Runner {
    fn new(about: &'static About, card: bool) -> Res<Self> {
        let model = (about.open)()?;
        let make = || {
            let device = LearningModelDevice::Create(if card { LearningModelDeviceKind::DirectXHighPerformance } else { LearningModelDeviceKind::Cpu })?;
            let options = LearningModelSessionOptions::new()?;
            options.SetBatchSizeOverride(1)?;
            options.SetCloseModelOnSessionCreation(true)?;
            let (input, outputs) = (model.InputFeatures()?.GetAt(0)?.Name()?, model.OutputFeatures()?.into_iter().map(|o| o.Name()).collect::<Result<_>>()?);
            Ok(Runner { session: LearningModelSession::CreateFromModelOnDeviceWithSessionOptions(&model, &device, &options)?, input, outputs, about })
        };
        make().map_err(about.say)
    }
    fn run(&self, data: &[f32]) -> Res<Vec<f32>> {
        let think = || -> Result<Vec<f32>> {
            let bind = LearningModelBinding::CreateFromSession(&self.session)?;
            bind.Bind(&self.input, &TensorFloat::CreateFromShapeArrayAndDataArray(self.about.shape, data)?)?;
            let said = self.session.Evaluate(&bind, &HSTRING::new())?.Outputs()?;
            let mut all = vec![];
            for o in &self.outputs {
                if all.len() >= self.about.out { break }
                let view = said.Lookup(o)?.cast::<TensorFloat>()?.GetAsVectorView()?;
                let from = all.len();
                all.resize(from + view.Size()? as usize, 0.0);
                view.GetMany(0, &mut all[from..])?;
            }
            Ok(all)
        };
        let all = think().map_err(self.about.say)?;
        if all.len() != self.about.out || !all.iter().all(|v| v.is_finite()) { return Err(self.about.bad.into()); }
        Ok(all)
    }
}

/// Runs the model wherever it's quicker. The graphics card gets one go to warm up. If it's still slow, the processor gets a go.
/// Let go of it when the work is done, because it holds on to memory that a game may want.
pub struct Mind { about: &'static About, cards: String, card: Option<Runner>, processor: Option<Runner>, goes: u32, took: f64 }
impl Mind {
    pub fn new(about: &'static About) -> Self {
        let cards = cards();
        let best = about.best.lock().unwrap_or_else(|p| p.into_inner()).as_ref().filter(|b| b.0 == cards).map(|b| b.1);
        // A card that won before has nothing left to prove.
        let mut mind = Mind { about, cards, card: None, processor: None, goes: if best == Some(true) { 9 } else { 0 }, took: 0.0 };
        if best != Some(false) { mind.card = Runner::new(about, true).ok(); }
        mind
    }
    /// For a model so small that getting a graphics card ready would take longer.
    pub fn on_processor(about: &'static About) -> Self { Mind { about, cards: String::new(), card: None, processor: None, goes: 0, took: 0.0 } }
    fn settle(&self, card: bool) { *self.about.best.lock().unwrap_or_else(|p| p.into_inner()) = Some((self.cards.clone(), card)); }
    pub fn run(&mut self, data: &[f32]) -> Res<Vec<f32>> {
        self.goes += 1;
        if let (Some(card), None) = (&self.card, &self.processor) {
            let start = Instant::now();
            match card.run(data) {
                Ok(out) => {
                    self.took = start.elapsed().as_secs_f64();
                    if self.goes == 2 {
                        if self.took > self.about.slow { self.processor = Runner::new(self.about, false).ok(); } else { self.settle(true); }
                    }
                    return Ok(out);
                }
                // An old card, or one that ran out of memory. That may pass, so it isn't remembered.
                Err(_) => self.card = None,
            }
        }
        if self.processor.is_none() { self.processor = Some(Runner::new(self.about, false)?); }
        let start = Instant::now();
        let out = self.processor.as_ref().unwrap().run(data)?;
        if self.card.is_some() {
            let card = start.elapsed().as_secs_f64() > self.took;
            if card { self.processor = None; self.goes = 9 } else { self.card = None }
            self.settle(card);
        }
        Ok(out)
    }
    #[cfg(test)]
    pub fn time(about: &'static About, data: &[f32]) {
        for card in [true, false, true] {
            let start = Instant::now();
            match Runner::new(about, card) { Err(e) => println!("card {card}: {e}"), Ok(r) => { print!("card {card}: open {:.2} s", start.elapsed().as_secs_f64()); for _ in 0..3 { let t = Instant::now(); let e = r.run(data).err(); print!(", {:.3} s {}", t.elapsed().as_secs_f64(), e.unwrap_or_default()); } println!(); } }
        }
    }
}

/// The graphics cards in this PC and their drivers. What's quicker can change along with them.
fn cards() -> String {
    use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIDevice, IDXGIFactory1};
    let Ok(all) = (unsafe { CreateDXGIFactory1::<IDXGIFactory1>() }) else { return String::new() };
    (0..).map_while(|n| unsafe { all.EnumAdapters1(n) }.ok()).filter_map(|a| unsafe {
        let d = a.GetDesc1().ok()?;
        Some(format!("{:x}:{:x}:{:x};", d.VendorId, d.DeviceId, a.CheckInterfaceSupport(&IDXGIDevice::IID).unwrap_or(0)))
    }).collect()
}

#[cfg(test)]
mod tests {
    /// Otherwise it would be tried out again every time.
    #[test]
    fn the_same_cards_have_the_same_name() { assert_eq!(super::cards(), super::cards()); }
}
