//! Still images.

use crate::proc::{ext, stem, Ctx, Res, Staging};
use crate::media::{Compress, Shrunk};
use crate::formats::{kind_of, Kind};
use crate::{keep, media, ocr, pdf, video};
use image::{DynamicImage, ImageDecoder, ImageEncoder, ImageFormat, ImageReader, RgbImage};
use jpeg_encoder::{ColorType, SamplingFactor};
use std::io::BufWriter;
use std::path::{Path, PathBuf};

pub struct Picture { pub image: DynamicImage, pub about: About }
/// What belongs to a picture besides its pixels: which colours it uses, and when and how it was taken.
#[derive(Default, Clone)]
pub struct About { pub icc: Option<Vec<u8>>, pub exif: Option<Vec<u8>> }

impl Picture {
    /// In the colours every program assumes.
    pub fn plain(self) -> DynamicImage { keep::plain_colours(&self.image, self.about.icc.as_deref()).unwrap_or(self.image) }
}

pub fn load(src: &Path, st: &Staging, ctx: &Ctx) -> Res<Picture> {
    let e = ext(src);
    match e.as_str() {
        "svg" => return Ok(Picture { image: load_svg(src)?, about: About::default() }),
        "heic" | "heif" | "avif" | "psd" | "jxl" | "jp2" | "exr" => {
            let png = st.path("decoded.png");
            media::still(src, &png, "-frames:v 1", ctx)?;
            let mut p = read(&png)?;
            p.about.exif = keep::notes(src, ctx.keep);
            return Ok(p);
        }
        _ => {}
    }
    let mut p = read(src)?;
    p.about.exif = keep::notes(src, ctx.keep);
    Ok(p)
}

/// A picture the right way up.
pub fn upright(src: &Path) -> Res<DynamicImage> { Ok(read(src)?.image) }
/// How large it is that way, without reading all of it.
pub fn size(src: &Path) -> Res<(u32, u32)> {
    let bad = |e: image::ImageError| format!("Couldn't read this image: {e}");
    let mut d = ImageReader::open(src).and_then(|r| r.with_guessed_format()).map_err(|e| e.to_string())?.into_decoder().map_err(bad)?;
    use image::metadata::Orientation::*;
    let ((w, h), turned) = (d.dimensions(), matches!(d.orientation().map_err(bad)?, Rotate90 | Rotate270 | Rotate90FlipH | Rotate270FlipH));
    Ok(if turned { (h, w) } else { (w, h) })
}

fn read(src: &Path) -> Res<Picture> {
    let bad = |e: image::ImageError| format!("Couldn't read this image: {e}");
    let mut reader = ImageReader::open(src).map_err(|e| e.to_string())?
        .with_guessed_format().map_err(|e| e.to_string())?; // trust the content over the name
    reader.no_limits();
    let mut decoder = reader.into_decoder().map_err(bad)?;
    let turn = decoder.orientation().map_err(bad)?;
    let icc = decoder.icc_profile().ok().flatten();
    let mut image = DynamicImage::from_decoder(decoder).map_err(bad)?;
    image.apply_orientation(turn);
    Ok(Picture { image, about: About { icc, exif: None } })
}

fn load_svg(src: &Path) -> Res<DynamicImage> {
    use resvg::{tiny_skia, usvg};
    let opt = usvg::Options { resources_dir: src.parent().map(Into::into), ..Default::default() };
    let fonts = usvg::FontdbResolver::system();
    let resolvers = usvg::Resolvers { font: &fonts, ..Default::default() };
    let data = std::fs::read(src).map_err(|e| e.to_string())?;
    let tree = usvg::Tree::from_data(&data, &opt, &resolvers).map_err(|e| format!("Couldn't read this SVG: {e}"))?;
    let (w, h) = (tree.size().width(), tree.size().height());
    // SVGs have no real pixel size; small icons get enlarged so they stay crisp.
    let zoom = (1024.0 / w.max(h)).max(1.0);
    let (pw, ph) = ((w * zoom).ceil() as u32, (h * zoom).ceil() as u32);
    let mut map = tiny_skia::Pixmap::new(pw, ph).ok_or("This SVG is too large to convert.")?;
    resvg::render(&tree, tiny_skia::Transform::from_scale(zoom, zoom), &mut map.as_mut());
    let pixels: Vec<u8> = map.pixels().iter().flat_map(|p| { let c = p.demultiply(); [c.red(), c.green(), c.blue(), c.alpha()] }).collect();
    Ok(DynamicImage::ImageRgba8(image::RgbaImage::from_raw(pw, ph, pixels).unwrap()))
}

/// A small JPEG that shows what a file is: the picture, a moment from the video, the first page, or an album's cover.
pub fn thumb(src: &Path) -> Res<Vec<u8>> {
    let small = match kind_of(src) {
        Some(Kind::Image) => load(src, &Staging::new(&std::env::temp_dir())?, &Ctx::quiet())?.plain(),
        Some(Kind::Pdf) => pdf::first_page(src, 200)?,
        // A second in, because many videos start black. Shorter ones have nothing there.
        Some(Kind::Video) => image::load_from_memory(&video::frame(src, 1.0).or_else(|_| video::frame(src, 0.0))?).map_err(|e| e.to_string())?,
        Some(Kind::Audio) => image::load_from_memory(&video::frame(src, 0.0)?).map_err(|e| e.to_string())?,
        _ => return Err("No preview for this file type.".into()),
    }.thumbnail(180, 180);
    let mut out = vec![];
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 82).encode_image(&on_white(&small)).map_err(|e| e.to_string())?;
    Ok(out)
}

pub fn see_through(img: &DynamicImage) -> bool {
    img.color().has_alpha() && img.to_rgba8().pixels().any(|p| p[3] < 255)
}

/// JPEG has no transparency, so it goes onto white rather than turning black.
pub fn on_white(img: &DynamicImage) -> RgbImage {
    if !img.color().has_alpha() {
        return img.to_rgb8();
    }
    let rgba = img.to_rgba8();
    RgbImage::from_fn(rgba.width(), rgba.height(), |x, y| {
        let p = rgba.get_pixel(x, y);
        let a = p[3] as u32;
        image::Rgb([0, 1, 2].map(|i| ((p[i] as u32 * a + 255 * (255 - a) + 127) / 255) as u8))
    })
}

/// `quality` is 1 to 100 and only matters for JPG, WebP and AVIF.
pub fn convert(src: &Path, target: &str, quality: u8, st: &Staging, ctx: &Ctx) -> Res<PathBuf> {
    let out = st.path(format!("{}.{target}", stem(src)));
    let quality = quality.clamp(1, 100);
    if ext(src) == "gif" && matches!(target, "mp4" | "webm") {
        return media::convert(src, target, st, ctx);
    }
    if ext(src) == "gif" && target == "webp" {
        media::still(src, &out, &format!("-c:v libwebp_anim -quality {quality} -loop 0"), ctx)?;
        return Ok(out);
    }
    ctx.progress(None, "Reading image");
    let Picture { image, about } = load(src, st, ctx)?;
    ctx.check()?;
    ctx.progress(None, "Writing image");
    write(&image, &about, target, quality, &out, st, ctx)?;
    Ok(out)
}

/// Half-size colour and optimised tables, the way every good JPG is made. At high quality the colour stays full size.
fn jpeg(img: &DynamicImage, about: &About, quality: u8, out: &Path) -> Res {
    let rgb = on_white(img);
    let fail = |e: jpeg_encoder::EncodingError| format!("Couldn't write the jpg file: {e}");
    let (Ok(w), Ok(h)) = (u16::try_from(rgb.width()), u16::try_from(rgb.height())) else { return Err("JPG can't hold a picture this large. Choose PNG instead.".into()) };
    let mut enc = jpeg_encoder::Encoder::new_file(out, quality).map_err(fail)?;
    enc.set_sampling_factor(if quality < 90 { SamplingFactor::F_2_2 } else { SamplingFactor::F_1_1 });
    enc.set_progressive(true);
    enc.set_optimized_huffman_tables(true);
    if let Some(n) = &about.exif { enc.add_app_segment(1, [b"Exif\0\0", &n[..]].concat()).map_err(fail)?; }
    if let Some(p) = about.icc.as_ref().filter(|p| keep::fits(p, false)) { enc.add_icc_profile(p).map_err(fail)?; }
    enc.encode(rgb.as_raw(), w, h, ColorType::Rgb).map_err(fail)
}

pub fn write(img: &DynamicImage, about: &About, target: &str, quality: u8, out: &Path, st: &Staging, ctx: &Ctx) -> Res {
    let quality = quality.clamp(1, 100);
    let fail = |e: image::ImageError| format!("Couldn't write the {target} file: {e}");
    let file = || std::fs::File::create(out).map(BufWriter::new).map_err(|e| e.to_string());
    // These can't say which colours they use, so they get the ones everything assumes.
    let plain = if matches!(target, "jpg" | "png" | "webp" | "txt") { None } else { keep::plain_colours(img, about.icc.as_deref()) };
    let img = plain.as_ref().unwrap_or(img);
    match target {
        "jpg" => jpeg(img, about, quality, out)?,
        "png" => {
            let mut enc = image::codecs::png::PngEncoder::new(file()?);
            if let Some(p) = about.icc.clone().filter(|p| keep::fits(p, !img.color().has_color())) { let _ = enc.set_icc_profile(p); }
            if let Some(n) = about.exif.clone() { let _ = enc.set_exif_metadata(n); }
            img.write_with_encoder(enc).map_err(fail)?;
        }
        "webp" | "avif" => {
            let alpha = see_through(img);
            let png = st.path("source.png");
            img.save_with_format(&png, ImageFormat::Png).map_err(fail)?;
            let args = if target == "webp" {
                format!("-c:v libwebp -quality {quality}")
            } else {
                let crf = 50 - quality as u32 * 40 / 100;
                let still = format!("-c:v libaom-av1 -still-picture 1 -cpu-used 6 -crf {crf}");
                // Tag the colours as BT.709, or the RGB source's own tag makes the encoder refuse.
                let yuv = "scale=out_color_matrix=bt709:out_range=tv,format=yuv420p,setparams=colorspace=bt709";
                // AVIF keeps transparency as a second, greyscale picture.
                if alpha {
                    format!("-filter_complex [0:v]format=rgba,split[c][t];[c]{yuv}[p];[t]alphaextract,format=gray,setparams=colorspace=bt709[a] -map [p] -map [a] {still}")
                } else {
                    format!("-vf {yuv} {still}")
                }
            };
            media::still(&png, out, &args, ctx)?;
            if target == "webp" {
                let icc = about.icc.as_deref().filter(|p| keep::fits(p, false));
                let made = std::fs::read(out).map_err(|e| e.to_string())?;
                if let Some(all) = keep::into_webp(&made, img.width(), img.height(), icc, about.exif.as_deref()) { std::fs::write(out, all).map_err(|e| e.to_string())?; }
            }
        }
        "ico" => {
            // Icons are square and at most 256 px, so fit the picture inside without stretching.
            let small = if img.width().max(img.height()) > 256 { img.resize(256, 256, image::imageops::FilterType::Lanczos3) } else { img.clone() };
            let side = small.width().max(small.height());
            let mut square = image::RgbaImage::new(side, side);
            image::imageops::overlay(&mut square, &small.to_rgba8(), ((side - small.width()) / 2) as i64, ((side - small.height()) / 2) as i64);
            square.save_with_format(out, ImageFormat::Ico).map_err(fail)?;
        }
        "pdf" => pdf::from_images([Ok(img.clone())], out)?,
        "txt" => {
            ctx.progress(None, "Recognising text (OCR)");
            std::fs::write(out, ocr::text(img)?).map_err(|e| e.to_string())?;
        }
        "bmp" | "tga" | "gif" | "tiff" | "qoi" => {
            let format = ImageFormat::from_extension(target).unwrap();
            let eight_bit = if see_through(img) && target != "bmp" { DynamicImage::ImageRgba8(img.to_rgba8()) } else { DynamicImage::ImageRgb8(on_white(img)) };
            eight_bit.save_with_format(out, format).map_err(fail)?;
        }
        _ => return Err(format!("Can't convert an image to {}.", target.to_uppercase())),
    }
    Ok(())
}

/// Several photos as one PDF, a page each, in the order given.
pub fn album(srcs: &[PathBuf], st: &Staging, ctx: &Ctx) -> Res<PathBuf> {
    let first = srcs.first().ok_or("Add some photos first.")?;
    let out = st.path(format!("{} and {} more.pdf", stem(first), srcs.len() - 1));
    pdf::from_images(srcs.iter().enumerate().map(|(i, src)| {
        ctx.check()?;
        ctx.progress(i as f32 / srcs.len() as f32, &format!("Photo {} of {}", i + 1, srcs.len()));
        load(src, st, ctx).map(Picture::plain).map_err(|e| format!("{}: {e}", src.file_name().unwrap_or_default().to_string_lossy()))
    }), &out)?;
    Ok(out)
}

/// Makes a photo smaller. JPG and WebP stay what they are. Others become JPG, or WebP when they
/// have see-through parts.
pub fn compress(src: &Path, opt: &Compress, st: &Staging, ctx: &Ctx) -> Res<Shrunk> {
    let before = std::fs::metadata(src).map_err(|e| e.to_string())?.len();
    let kept = |note: String| Ok(Shrunk { output: None, before, after: before, note });
    let limit = opt.target_mb.map(|mb| (mb * 1_048_576.0) as u64);
    if limit.is_some_and(|l| before <= l) {
        return kept(format!("Already under {} MB, so nothing was changed", opt.target_mb.unwrap()));
    }
    ctx.progress(None, "Reading image");
    let Picture { image: mut img, about } = load(src, st, ctx)?;
    if let Some(cap) = opt.max_height {
        let short = img.width().min(img.height());
        if short > cap {
            let k = cap as f64 / short as f64;
            img = img.resize_exact((img.width() as f64 * k).round() as u32, (img.height() as f64 * k).round() as u32, image::imageops::FilterType::Lanczos3);
        }
    }
    let webp = ext(src) == "webp" || see_through(&img);
    let out = st.path(format!("{} (smaller).{}", stem(src), if webp { "webp" } else { "jpg" }));
    let write = |img: &DynamicImage, quality: u8| -> Res<u64> {
        ctx.check()?;
        write(img, &about, if webp { "webp" } else { "jpg" }, quality, &out, st, ctx)?;
        std::fs::metadata(&out).map(|m| m.len()).map_err(|e| e.to_string())
    };
    ctx.progress(None, "Compressing");
    let after = match limit {
        None => write(&img, 40 + (opt.quality.min(100) / 2) as u8)?,
        Some(limit) => loop {
            // The best quality that fits. If even a rough picture is too big, use fewer pixels.
            let rough = write(&img, 45)?;
            if rough <= limit {
                let (mut low, mut high) = (45u8, 93u8);
                while high - low > 2 {
                    let mid = (low + high) / 2;
                    if write(&img, mid)? <= limit { low = mid } else { high = mid }
                }
                break write(&img, low)?;
            }
            let k = ((limit as f64 / rough as f64).sqrt() * 1.05).clamp(0.3, 0.85);
            if img.width().min(img.height()) < 80 { return Err("Couldn't make this photo that small. Try a larger size.".into()); }
            img = img.resize((img.width() as f64 * k) as u32, (img.height() as f64 * k) as u32, image::imageops::FilterType::Lanczos3);
        },
    };
    if after >= before { return kept("Already well compressed. The new copy was bigger, so it wasn't kept".into()); }
    let note = format!("{}% smaller", (100.0 * (1.0 - after as f64 / before as f64)).round());
    Ok(Shrunk { output: Some(st.commit(&out)?), before, after, note })
}
