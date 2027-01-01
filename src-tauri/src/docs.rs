//! Documents: Pandoc reads and writes them, and Edge (part of Windows) lays out PDFs.

use crate::proc::{ext, quiet, run, stem, Ctx, Res, Staging, CANCELLED};
use crate::pdf;
use std::path::{Path, PathBuf};

const STYLE: &str = "
@page { margin: 20mm 18mm }
body { font: 11pt/1.55 'Segoe UI', system-ui, sans-serif; color: #1a1a1a; max-width: 46em; margin: 2em auto; padding: 0 1em }
@media print { body { max-width: none; margin: 0; padding: 0 } }
h1, h2, h3, h4 { line-height: 1.25; break-after: avoid }
h1 { font-size: 1.9em } h2 { font-size: 1.45em } h3 { font-size: 1.2em }
img { max-width: 100%; height: auto } figure { margin: 1em 0 }
table { border-collapse: collapse; margin: 1em 0; font-size: .92em }
th, td { border: 1px solid #c9c9c9; padding: .3em .6em; text-align: left; vertical-align: top } th { background: #f1f1f1 } .n { text-align: right }
tr, img { break-inside: avoid } thead { display: table-header-group }
pre { background: #f5f5f5; padding: .8em; white-space: pre-wrap; overflow-wrap: anywhere } code { font-family: Consolas, monospace; font-size: .92em }
blockquote { margin: 1em 0; padding-left: 1em; border-left: 3px solid #ccc; color: #444 }";

pub fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

pub fn page(title: &str, body: &str) -> String {
    format!("<!doctype html><html><head><meta charset=\"utf-8\"><title>{}</title><style>{STYLE}</style></head><body>{body}</body></html>", escape(title))
}

fn edge() -> Res<PathBuf> {
    ["ProgramFiles(x86)", "ProgramFiles", "LOCALAPPDATA"].iter()
        .filter_map(|v| std::env::var_os(v))
        .map(|d| Path::new(&d).join(r"Microsoft\Edge\Application\msedge.exe"))
        .find(|p| p.exists())
        .ok_or_else(|| "Converting documents to PDF needs Microsoft Edge, which isn't installed.".into())
}

fn file_url(p: &Path) -> String {
    let mut url = String::from("file:///");
    for b in p.to_string_lossy().replace('\\', "/").bytes() {
        match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'/' | b':' | b'-' | b'_' | b'.' | b'~' => url.push(b as char),
            _ => url.push_str(&format!("%{b:02X}")),
        }
    }
    url
}

pub fn print(html: &str, out: &Path, st: &Staging, ctx: &Ctx) -> Res {
    let file = st.path("print.html");
    std::fs::write(&file, html).map_err(|e| e.to_string())?;
    print_file(&file, out, ctx)
}

/// Prints someone else's HTML. Its scripts and frames are blocked, because converting a page
/// shouldn't run what's in it, and its pictures are found relative to where it came from. Nothing is fetched from the internet.
fn print_foreign(src: &Path, out: &Path, st: &Staging, ctx: &Ctx) -> Res {
    let mut bytes = std::fs::read(src).map_err(|e| e.to_string())?;
    stay(&mut bytes);
    let folder = file_url(src.parent().unwrap_or(Path::new(".")));
    let guard = format!("<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; img-src data: file:; media-src data: file:; style-src 'unsafe-inline' data: file:; font-src data: file:; form-action 'none'\"><base href=\"{folder}/\">");
    // After any doctype, since moving that would change how the page is laid out.
    let at = after_doctype(&bytes);
    let file = st.path("print.html");
    std::fs::write(&file, [&bytes[..at], guard.as_bytes(), &bytes[at..]].concat()).map_err(|e| e.to_string())?;
    print_file(&file, out, ctx)
}

/// A page can send whoever opens it on to another one. The one that was chosen is the one to print.
fn stay(page: &mut [u8]) {
    let low = page.to_ascii_lowercase();
    let mut from = 0;
    while let Some(i) = low[from..].windows(10).position(|w| w == b"http-equiv") {
        from += i + 10;
        let gap = low[from..].iter().take_while(|c| c.is_ascii_whitespace() || b"=\"'".contains(c)).count();
        if low[from + gap..].starts_with(b"refresh") { page[from + gap..from + gap + 7].copy_from_slice(b"ignored"); }
    }
}

/// In bytes, because a page can be in any encoding.
fn after_doctype(page: &[u8]) -> usize {
    let start = page[..page.len().min(1024)].to_ascii_lowercase();
    let found = start.windows(9).position(|w| w == b"<!doctype");
    found.and_then(|d| Some(d + start[d..].iter().position(|c| *c == b'>')? + 1)).unwrap_or(0)
}

/// Nobody listens here. A document that's converted could ask for pictures on the internet, or for something on the home network, and
/// whoever made it would know that it was opened. Decant doesn't go online for that.
const NOWHERE: &str = "http://127.0.0.1:9";

fn print_file(html: &Path, out: &Path, ctx: &Ctx) -> Res {
    ctx.progress(None, "Creating PDF");
    let profile = tempfile::tempdir().map_err(|e| e.to_string())?;
    let arg = |k: &str, v: &Path| { let mut a = std::ffi::OsString::from(k); a.push(v); a };
    let mut cmd = quiet(edge()?);
    cmd.args(["--headless", "--disable-gpu", "--no-first-run", "--disable-extensions", "--disable-sync", "--no-pdf-header-footer"])
        // This PC too, which otherwise goes around a proxy.
        .args([&format!("--proxy-server={NOWHERE}"), "--proxy-bypass-list=<-loopback>", "--host-resolver-rules=MAP * ~NOTFOUND"])
        .arg(arg("--user-data-dir=", profile.path())).arg(arg("--print-to-pdf=", out)).arg(file_url(html));
    let result = run(&mut cmd, ctx, |_| {});
    match result {
        Err(e) if e == CANCELLED => Err(e),
        // Edge prints harmless warnings, so the file itself is the real test.
        _ if std::fs::metadata(out).is_ok_and(|m| m.len() > 0) => Ok(()),
        Err(e) => Err(format!("Couldn't create the PDF.\n{e}")),
        Ok(()) => Err("Couldn't create the PDF.".into()),
    }
}

fn reader(e: &str) -> &str {
    match e {
        "md" | "markdown" => "markdown-yaml_metadata_block+lists_without_preceding_blankline+autolink_bare_uris",
        "htm" | "html" => "html",
        "tex" => "latex",
        "typ" => "typst",
        other => other,
    }
}

fn pandoc(src: &Path, from: &str, target: &str, out: &Path, title: &str, near: &Path, st: &Staging, ctx: &Ctx) -> Res {
    let pandoc = crate::extras::PANDOC.get(ctx)?;
    ctx.progress(None, "Converting document");
    let to = match target { "md" => "gfm", "txt" => "plain", "epub" => "epub3", "html" => "html5", t => t };
    let mut cmd = quiet(pandoc);
    for k in ["http_proxy", "https_proxy", "HTTP_PROXY", "HTTPS_PROXY"] { cmd.env(k, NOWHERE); }
    cmd.env_remove("no_proxy").env_remove("NO_PROXY");
    cmd.current_dir(near).args(["-f", from, "-t", to, "-s", "--wrap=none", "--metadata"]).arg(format!("pagetitle={title}"));
    match target {
        "html" => {
            let css = st.path("style.html");
            std::fs::write(&css, format!("<style>{STYLE}</style>")).map_err(|e| e.to_string())?;
            cmd.args(["--embed-resources", "--mathml", "--variable", "document-css=false", "-H"]).arg(css);
        }
        // EPUB needs a title or readers show a blank entry in the library.
        "epub" => { cmd.arg("--metadata").arg(format!("title={title}")); }
        "md" => { cmd.arg(format!("--extract-media={}", media_dir(title))); }
        _ => {}
    }
    if target == "md" {
        // Pictures inside a document go in a folder next to the .md file.
        cmd.current_dir(st.dir());
    }
    cmd.arg("--resource-path").arg(near).arg("-o").arg(out).arg(src);
    run(&mut cmd, ctx, |_| {}).map_err(|e| if e == CANCELLED { e } else { format!("Couldn't convert this document.\n{e}") })
}

fn media_dir(name: &str) -> String {
    format!("{name} images")
}

fn paragraphs(text: &str) -> String {
    text.replace("\r\n", "\n").split("\n\n").filter(|p| !p.trim().is_empty())
        .map(|p| format!("<p>{}</p>", escape(p.trim_matches('\n')).replace('\n', "<br>"))).collect()
}

pub fn convert(src: &Path, target: &str, st: &Staging, ctx: &Ctx) -> Res<Vec<PathBuf>> {
    let name = stem(src);
    let e = ext(src);
    let out = st.path(format!("{name}.{target}"));
    let near = src.parent().unwrap_or(Path::new("."));
    let (mut input, mut from) = (src.to_path_buf(), reader(&e).to_string());
    let write_html = |body: &str| -> Res<PathBuf> {
        let f = st.path("source.html");
        std::fs::write(&f, page(&name, body)).map_err(|e| e.to_string())?;
        Ok(f)
    };
    if e == "txt" {
        let bytes = std::fs::read(src).map_err(|e| e.to_string())?;
        input = write_html(&paragraphs(&String::from_utf8_lossy(&bytes)))?;
        from = "html".into();
    } else if e == "pdf" {
        ctx.progress(None, "Reading PDF text");
        if target == "txt" {
            std::fs::write(&out, pdf::plain_text(src, ctx)?).map_err(|e| e.to_string())?;
            return Ok(vec![out]);
        }
        input = write_html(&pdf::to_html(src, ctx)?)?;
        from = "html".into();
    }
    match target {
        "pdf" => {
            let html = if from == "html" { input } else {
                let h = st.path("layout.html");
                pandoc(&input, &from, "html", &h, &name, near, st, ctx)?;
                h
            };
            print_foreign(&html, &out, st, ctx)?;
        }
        "html" if from == "html" => { std::fs::copy(&input, &out).map_err(|e| e.to_string())?; }
        _ => pandoc(&input, &from, target, &out, &name, near, st, ctx)?,
    }
    let mut made = vec![out];
    let media = st.path(media_dir(&name));
    if media.is_dir() {
        made.push(media);
    }
    Ok(made)
}
