//! Which files Decant accepts, and what each can become.

use crate::proc::ext;
use serde::Serialize;
use std::path::Path;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind { Image, Audio, Video, Sheet, Subtitle, Document, Slides, Pdf }

const IMAGE: &[&str] = &["jpg", "jpeg", "jfif", "png", "webp", "avif", "heic", "heif", "gif", "bmp", "tif", "tiff", "ico", "tga", "psd", "svg", "jxl", "jp2", "exr", "qoi", "ppm"];
const AUDIO: &[&str] = &["mp3", "wav", "flac", "m4a", "aac", "ogg", "oga", "opus", "wma", "aiff", "aif", "ac3", "amr", "mka", "m4b"];
const VIDEO: &[&str] = &["mp4", "mkv", "mov", "avi", "webm", "wmv", "flv", "m4v", "mpg", "mpeg", "ts", "mts", "m2ts", "3gp", "ogv", "vob"];
const SHEET: &[&str] = &["xlsx", "xlsm", "xlsb", "xls", "ods", "csv", "tsv", "json"];
const SUBTITLE: &[&str] = &["srt", "vtt", "ass", "ssa"];
const DOCUMENT: &[&str] = &["docx", "odt", "rtf", "md", "markdown", "html", "htm", "txt", "epub", "fb2", "tex", "rst", "org", "ipynb", "typ"];

const TO_IMAGE: &[&str] = &["jpg", "png", "webp", "avif", "gif", "bmp", "tiff", "ico", "tga", "qoi", "pdf", "txt"];
const TO_AUDIO: &[&str] = &["mp3", "m4a", "wav", "flac", "ogg", "opus", "aac", "wma", "aiff"];
/// Speech, written down.
const TO_WORDS: &[&str] = &["srt", "txt"];
const TO_VIDEO: &[&str] = &["mp4", "mkv", "mov", "webm", "avi", "wmv", "mpg", "gif"];
const TO_SHEET: &[&str] = &["xlsx", "csv", "tsv", "json", "html", "pdf"];
const TO_SUBTITLE: &[&str] = &["srt", "vtt", "ass", "txt"];
const TO_DOCUMENT: &[&str] = &["pdf", "docx", "odt", "rtf", "html", "md", "txt", "epub"];
const TO_SLIDES: &[&str] = &["docx", "html", "md", "txt"];
const TO_PDF: &[&str] = &["docx", "jpg", "png", "txt", "html", "md"];

fn canonical(e: &str) -> &str {
    match e {
        "jpeg" | "jfif" => "jpg",
        "tif" => "tiff",
        "htm" => "html",
        "markdown" => "md",
        "aif" => "aiff",
        "oga" => "ogg",
        "mpeg" => "mpg",
        other => other,
    }
}

pub fn kind_of(path: &Path) -> Option<Kind> {
    let e = ext(path);
    let e = e.as_str();
    [
        (IMAGE, Kind::Image), (AUDIO, Kind::Audio), (VIDEO, Kind::Video), (SHEET, Kind::Sheet),
        (SUBTITLE, Kind::Subtitle), (DOCUMENT, Kind::Document), (&["pptx"][..], Kind::Slides),
        (&["pdf"][..], Kind::Pdf),
    ]
    .into_iter()
    .find(|(list, _)| list.contains(&e))
    .map(|(_, kind)| kind)
}

pub fn targets(path: &Path) -> Vec<&'static str> {
    let e = ext(path);
    let own = canonical(&e);
    let mut out: Vec<&'static str> = match kind_of(path) {
        None => return vec![],
        Some(Kind::Image) if own == "gif" => [&["mp4", "webm"][..], TO_IMAGE].concat(),
        Some(Kind::Image) => TO_IMAGE.to_vec(),
        Some(Kind::Audio) => [TO_AUDIO, TO_WORDS].concat(),
        Some(Kind::Video) => [TO_VIDEO, TO_AUDIO, TO_WORDS].concat(),
        Some(Kind::Sheet) => TO_SHEET.to_vec(),
        Some(Kind::Subtitle) => TO_SUBTITLE.to_vec(),
        Some(Kind::Document) => TO_DOCUMENT.to_vec(),
        Some(Kind::Slides) => TO_SLIDES.to_vec(),
        Some(Kind::Pdf) => TO_PDF.to_vec(),
    };
    out.retain(|t| *t != own);
    out
}

/// A better explanation than "unsupported" for formats people are likely to try.
pub fn why_not(path: &Path) -> String {
    match ext(path).as_str() {
        "doc" | "ppt" => "Old Office format. Save it as .docx or .pptx first.".into(),
        "pages" | "numbers" | "key" => "Apple iWork files can't be opened here. Export it from iCloud first.".into(),
        "zip" | "rar" | "7z" => "Unpack the archive first, then drop the files in.".into(),
        "" => "This file has no extension, so its type is unclear.".into(),
        e => format!(".{e} files aren't supported yet."),
    }
}

pub fn accepted() -> Vec<&'static str> {
    [IMAGE, AUDIO, VIDEO, SHEET, SUBTITLE, DOCUMENT, &["pptx", "pdf"]].concat()
}
/// What Compress takes: videos, photos and PDFs.
pub fn shrinkable() -> Vec<&'static str> {
    let photos = IMAGE.iter().filter(|e| !["svg", "gif", "ico"].contains(e)).copied();
    VIDEO.iter().copied().chain(photos).chain(["pdf"]).collect()
}
pub fn photos() -> Vec<&'static str> { IMAGE.to_vec() }
/// What Edit sound takes: sound, and the sound of videos.
pub fn sounds() -> Vec<&'static str> { [AUDIO, VIDEO].concat() }
pub fn video_inputs() -> Vec<&'static str> {
    VIDEO.to_vec()
}
