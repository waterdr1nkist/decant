//! Reading text in pictures, with the text recognition built into Windows or with the add-on in rapid.rs. Nothing is uploaded.

use crate::proc::Res;
use crate::{addons, rapid};
use image::DynamicImage;
use std::sync::atomic::{AtomicBool, Ordering};
use windows::Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap};
use windows::Media::Ocr::OcrEngine;
use windows::Storage::Streams::DataWriter;

/// A line of text and where it is, as fractions of the picture.
pub struct Line { pub text: String, pub x: f32, pub y: f32, pub w: f32, pub h: f32 }

/// The pages look for how this starts, and offer to install the add-on.
const MISSING: &str = "Windows has no text recognition for your language. Add a language with \"Optical character recognition\" in Windows Settings, or install Offline OCR, which reads English and Chinese.";
/// Whether somebody chose the add-on. Windows is the one that's used otherwise.
static OFFLINE: AtomicBool = AtomicBool::new(false);
pub fn prefer(offline: bool) { OFFLINE.store(offline, Ordering::Relaxed); }

#[derive(PartialEq, Debug)]
enum Reader { Windows, Offline }
/// Neither is any use if it isn't there, whatever was chosen.
fn reader(chosen: bool, offline: bool, windows: bool) -> Res<Reader> {
    match (chosen, offline, windows) {
        (true, true, _) | (_, true, false) => Ok(Reader::Offline),
        (_, _, true) => Ok(Reader::Windows),
        (_, false, false) => Err(MISSING.into()),
    }
}

pub fn read(img: &DynamicImage) -> Res<Vec<Line>> {
    let windows = OcrEngine::TryCreateFromUserProfileLanguages().ok();
    match (reader(OFFLINE.load(Ordering::Relaxed), addons::ready(rapid::PACK), windows.is_some())?, windows) {
        (Reader::Windows, Some(engine)) => with_windows(&engine, img),
        _ => rapid::read(img),
    }
}

fn with_windows(engine: &OcrEngine, img: &DynamicImage) -> Res<Vec<Line>> {
    let max = OcrEngine::MaxImageDimension().unwrap_or(4096).min(8000);
    // Small print is read much better when enlarged.
    let side = img.width().max(img.height());
    let k = if side > max { max as f32 / side as f32 } else if side < 1400 { (2800.0 / side as f32).min(3.0) } else { 1.0 };
    let (w, h) = (((img.width() as f32 * k) as u32).max(40), ((img.height() as f32 * k) as u32).max(40));
    let mut rgba = if k == 1.0 && (w, h) == (img.width(), img.height()) { img.to_rgba8() } else { img.resize_exact(w, h, image::imageops::FilterType::CatmullRom).to_rgba8() };
    for p in rgba.pixels_mut() { p.0.swap(0, 2); p.0[3] = 255; }

    let go = || -> windows::core::Result<Vec<Line>> {
        let writer = DataWriter::new()?;
        writer.WriteBytes(rgba.as_raw())?;
        let bitmap = SoftwareBitmap::CreateCopyFromBuffer(&writer.DetachBuffer()?, BitmapPixelFormat::Bgra8, w as i32, h as i32)?;
        let mut out = vec![];
        for line in engine.RecognizeAsync(&bitmap)?.join()?.Lines()? {
            let (mut l, mut t, mut r, mut b) = (f32::MAX, f32::MAX, 0f32, 0f32);
            for word in line.Words()? {
                let q = word.BoundingRect()?;
                (l, t, r, b) = (l.min(q.X), t.min(q.Y), r.max(q.X + q.Width), b.max(q.Y + q.Height));
            }
            if r > l { out.push(Line { text: line.Text()?.to_string(), x: l / w as f32, y: t / h as f32, w: (r - l) / w as f32, h: (b - t) / h as f32 }); }
        }
        Ok(out)
    };
    go().map_err(|e| format!("Windows couldn't read text in this image: {}", e.message()))
}

pub fn text(img: &DynamicImage) -> Res<String> {
    let lines = read(img)?;
    if lines.is_empty() { return Err("No text found in this image.".into()); }
    Ok(lines.into_iter().map(|l| l.text + "\r\n").collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_reads_unless_it_cannot_or_somebody_chose_otherwise() {
        for (chosen, offline, windows, who) in [
            (false, false, true, Some(Reader::Windows)), (false, true, true, Some(Reader::Windows)), (true, true, true, Some(Reader::Offline)),
            // Chosen and then removed.
            (true, false, true, Some(Reader::Windows)),
            (false, true, false, Some(Reader::Offline)), (false, false, false, None), (true, false, false, None),
        ] { assert_eq!(reader(chosen, offline, windows).ok(), who, "{chosen} {offline} {windows}"); }
        // What the pages look for.
        assert!(reader(false, false, false).unwrap_err().starts_with("Windows has no text recognition for your language."));
    }
}
