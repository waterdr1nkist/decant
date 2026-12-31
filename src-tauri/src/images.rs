//! Still images.

use crate::proc::{ext, stem, Ctx, Res, Staging};
use crate::{media, pdf};
use image::{DynamicImage, ImageDecoder, ImageEncoder, ImageFormat, ImageReader, RgbImage};
use std::io::BufWriter;
use std::path::{Path, PathBuf};

struct Picture { image: DynamicImage, icc: Option<Vec<u8>> }

fn load(src: &Path, st: &Staging, ctx: &Ctx) -> Res<Picture> {
    let e = ext(src);
    match e.as_str() {
        "svg" => return Ok(Picture { image: load_svg(src)?, icc: None }),
        "heic" | "heif" | "avif" | "psd" | "jxl" | "jp2" | "exr" => {
            let png = st.path("decoded.png");
            media::still(src, &png, "-frames:v 1", ctx)?;
            return read(&png);
        }
        _ => {}
    }
    read(src)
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
    Ok(Picture { image, icc })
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
    let mut map = tiny_skia::Pixmap::new(pw, ph).ok_or("This SVG is too large to draw.")?;
    resvg::render(&tree, tiny_skia::Transform::from_scale(zoom, zoom), &mut map.as_mut());
    let pixels: Vec<u8> = map.pixels().iter().flat_map(|p| { let c = p.demultiply(); [c.red(), c.green(), c.blue(), c.alpha()] }).collect();
    Ok(DynamicImage::ImageRgba8(image::RgbaImage::from_raw(pw, ph, pixels).unwrap()))
}

fn see_through(img: &DynamicImage) -> bool {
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
    let Picture { image: img, icc } = load(src, st, ctx)?;
    ctx.check()?;
    ctx.progress(None, "Writing image");
    let fail = |e: image::ImageError| format!("Couldn't write the {target} file: {e}");
    let file = || std::fs::File::create(&out).map(BufWriter::new).map_err(|e| e.to_string());
    match target {
        "jpg" => {
            let rgb = on_white(&img);
            let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(file()?, quality);
            if let Some(p) = icc { let _ = enc.set_icc_profile(p); }
            enc.write_image(&rgb, rgb.width(), rgb.height(), image::ExtendedColorType::Rgb8).map_err(fail)?;
        }
        "png" => {
            let mut enc = image::codecs::png::PngEncoder::new(file()?);
            if let Some(p) = icc { let _ = enc.set_icc_profile(p); }
            img.write_with_encoder(enc).map_err(fail)?;
        }
        "webp" | "avif" => {
            let alpha = see_through(&img);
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
            media::still(&png, &out, &args, ctx)?;
        }
        "ico" => {
            // Icons are square and at most 256 px, so fit the picture inside without stretching.
            let small = if img.width().max(img.height()) > 256 { img.resize(256, 256, image::imageops::FilterType::Lanczos3) } else { img };
            let side = small.width().max(small.height());
            let mut square = image::RgbaImage::new(side, side);
            image::imageops::overlay(&mut square, &small.to_rgba8(), ((side - small.width()) / 2) as i64, ((side - small.height()) / 2) as i64);
            square.save_with_format(&out, ImageFormat::Ico).map_err(fail)?;
        }
        "pdf" => pdf::from_image(&img, &out)?,
        "bmp" | "tga" | "gif" | "tiff" | "qoi" => {
            let format = ImageFormat::from_extension(target).unwrap();
            let eight_bit = if see_through(&img) && target != "bmp" { DynamicImage::ImageRgba8(img.to_rgba8()) } else { DynamicImage::ImageRgb8(on_white(&img)) };
            eight_bit.save_with_format(&out, format).map_err(fail)?;
        }
        _ => return Err(format!("Can't turn an image into {target}.")),
    }
    Ok(out)
}
