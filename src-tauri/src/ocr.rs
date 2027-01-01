//! Reading text in pictures, with the text recognition built into Windows. Nothing is uploaded.

use crate::proc::Res;
use image::DynamicImage;
use windows::Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap};
use windows::Media::Ocr::OcrEngine;
use windows::Storage::Streams::DataWriter;

/// A line of text and where it is, as fractions of the picture.
pub struct Line { pub text: String, pub x: f32, pub y: f32, pub w: f32, pub h: f32 }

pub fn read(img: &DynamicImage) -> Res<Vec<Line>> {
    let engine = OcrEngine::TryCreateFromUserProfileLanguages()
        .map_err(|_| "Windows has no text recognition for your language. Add a language with \"Optical character recognition\" in Windows Settings.")?;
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
