//! Decant's backend: commands the window can call, and the jobs it runs.

mod docs;
mod download;
mod formats;
mod images;
mod media;
mod menu;
mod pdf;
mod proc;
mod sheets;
#[cfg(test)]
mod tests;

use formats::Kind;
use proc::{Ctx, Res, Staging, CANCELLED};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_opener::OpenerExt;

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase", tag = "kind")]
enum Work {
    Convert { src: PathBuf, target: String, quality: u8 },
    Compress { src: PathBuf, options: media::Compress },
    Download { options: download::Download },
}

#[derive(Serialize, Clone, Default, Debug)]
struct Done { outputs: Vec<PathBuf>, note: String, before: Option<u64>, after: Option<u64> }

fn work(w: &Work, out_dir: Option<&Path>, ctx: &Ctx) -> Res<Done> {
    let beside = |src: &Path| -> Res<PathBuf> {
        out_dir.map(Into::into).or_else(|| src.parent().map(Into::into)).ok_or_else(|| "Choose a folder to save in.".into())
    };
    match w {
        Work::Convert { src, target, quality } => {
            if !src.exists() { return Err("This file was moved or deleted.".into()); }
            let kind = formats::kind_of(src).ok_or_else(|| formats::why_not(src))?;
            if !formats::targets(src).contains(&target.as_str()) {
                return Err(format!("Can't turn this file into {target}."));
            }
            let st = Staging::new(&beside(src)?)?;
            let made = match kind {
                Kind::Image => vec![images::convert(src, target, *quality, &st, ctx)?],
                Kind::Audio | Kind::Video => vec![media::convert(src, target, &st, ctx)?],
                Kind::Subtitle => vec![media::convert_subtitle(src, target, &st, ctx)?],
                Kind::Sheet => sheets::convert(src, target, &st, ctx)?,
                Kind::Pdf if target == "jpg" || target == "png" => pdf::to_images(src, target, *quality, st.dir(), &proc::stem(src), ctx)?,
                Kind::Document | Kind::Slides | Kind::Pdf => docs::convert(src, target, &st, ctx)?,
            };
            ctx.check()?;
            let outputs = made.iter().map(|m| st.commit(m)).collect::<Res<Vec<_>>>()?;
            let note = if outputs.len() > 1 { format!("{} files", outputs.len()) } else { String::new() };
            Ok(Done { outputs, note, ..Default::default() })
        }
        Work::Compress { src, options } => {
            if !src.exists() { return Err("This file was moved or deleted.".into()); }
            let r = media::compress(src, options, &Staging::new(&beside(src)?)?, ctx)?;
            Ok(Done { outputs: r.output.into_iter().collect(), note: r.note, before: Some(r.before), after: Some(r.after) })
        }
        Work::Download { options } => {
            let dir = out_dir.ok_or("Choose a folder to save in.")?;
            Ok(Done { outputs: download::download(options, &Staging::new(dir)?, ctx)?, ..Default::default() })
        }
    }
}

#[derive(Default)]
struct Jobs(Mutex<HashMap<String, Arc<AtomicBool>>>);

#[derive(Serialize, Clone)]
#[serde(rename_all = "lowercase", tag = "state")]
enum Update<'a> {
    Running { id: &'a str, progress: Option<f32>, text: &'a str },
    Done { id: &'a str, #[serde(flatten)] done: Done },
    Failed { id: &'a str, message: String },
    Cancelled { id: &'a str },
}

fn context(app: &AppHandle, id: &str, cancel: Arc<AtomicBool>) -> Ctx {
    let (app, id) = (app.clone(), id.to_string());
    let last = Mutex::new((std::time::Instant::now(), String::new()));
    Ctx::new(cancel, move |progress, text| {
        // Tools can report hundreds of times a second; the window needs about ten.
        let mut last = last.lock().unwrap();
        let label = text.split(" · ").next().unwrap_or("");
        if last.1 == label && last.0.elapsed().as_millis() < 100 { return; }
        *last = (std::time::Instant::now(), label.to_string());
        let _ = app.emit("job", Update::Running { id: &id, progress, text });
    })
}

#[tauri::command]
fn start_job(app: AppHandle, jobs: State<Jobs>, id: String, work: Work, out_dir: Option<PathBuf>) {
    let cancel = Arc::new(AtomicBool::new(false));
    jobs.0.lock().unwrap().insert(id.clone(), cancel.clone());
    std::thread::spawn(move || {
        let ctx = context(&app, &id, cancel);
        // A damaged file can make a decoder panic. That should fail one job, not the app.
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self::work(&work, out_dir.as_deref(), &ctx)))
            .unwrap_or_else(|_| Err("This file couldn't be processed. It may be damaged.".into()));
        app.state::<Jobs>().0.lock().unwrap().remove(&id);
        let _ = app.emit("job", match result {
            Ok(done) => Update::Done { id: &id, done },
            Err(e) if e == CANCELLED => Update::Cancelled { id: &id },
            Err(message) => Update::Failed { id: &id, message },
        });
    });
}

#[tauri::command]
fn cancel_job(jobs: State<Jobs>, id: String) {
    if let Some(c) = jobs.0.lock().unwrap().get(&id) { c.store(true, Ordering::Relaxed); }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FileInfo { path: PathBuf, name: String, size: u64, kind: Option<Kind>, targets: Vec<&'static str>, problem: Option<String> }

/// Describes dropped files. A folder stands for the files directly inside it.
#[tauri::command(async)]
fn inspect(paths: Vec<PathBuf>) -> Vec<FileInfo> {
    let files = paths.into_iter().flat_map(|p| {
        if !p.is_dir() { return vec![p]; }
        let mut inside: Vec<_> = std::fs::read_dir(&p).into_iter().flatten().flatten().map(|e| e.path())
            .filter(|f| f.is_file() && formats::kind_of(f).is_some()).collect();
        inside.sort();
        inside
    });
    files.map(|path| {
        let kind = formats::kind_of(&path);
        FileInfo {
            name: path.file_name().unwrap_or_default().to_string_lossy().into(),
            size: std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0),
            targets: formats::targets(&path),
            problem: kind.is_none().then(|| formats::why_not(&path)),
            kind, path,
        }
    }).collect()
}

#[tauri::command(async)]
fn probe_media(path: PathBuf) -> Res<media::Info> { media::probe(&path) }

#[tauri::command(async)]
fn look_up(app: AppHandle, jobs: State<Jobs>, id: String, url: String, whole_playlist: bool) -> Res<download::Found> {
    let cancel = Arc::new(AtomicBool::new(false));
    jobs.0.lock().unwrap().insert(id.clone(), cancel.clone());
    let found = download::lookup(&url, whole_playlist, &context(&app, &id, cancel));
    jobs.0.lock().unwrap().remove(&id);
    found
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct About { version: String, downloader: String, gpu: bool, downloads: Option<PathBuf>, inputs: Vec<&'static str>, videos: Vec<&'static str>, fonts: Vec<&'static str> }

#[tauri::command(async)]
fn about(app: AppHandle) -> About {
    About {
        version: app.package_info().version.to_string(),
        downloader: download::version().unwrap_or_default(),
        gpu: media::encoder_works("h264_nvenc"),
        downloads: app.path().download_dir().ok(),
        inputs: formats::accepted(), videos: formats::video_inputs(), fonts: pdf::font_names(),
    }
}

#[tauri::command(async)]
fn update_downloader() -> Res<String> { download::update(&Ctx::new(Arc::default(), |_, _| {})) }

/// Opens Explorer with the file selected.
#[tauri::command(async)]
fn reveal(app: AppHandle, path: PathBuf) -> Res {
    if !path.exists() { return Err("This file was moved or deleted.".into()); }
    app.opener().reveal_item_in_dir(path).map_err(|e| e.to_string())
}

#[tauri::command(async)]
fn pdf_open(path: PathBuf, password: Option<String>) -> Res<pdf::State> {
    let s = pdf::Session::open(&path, password)?;
    let state = s.state();
    *pdf::CURRENT.lock().unwrap_or_else(|p| p.into_inner()) = Some(s);
    state
}
#[tauri::command(async)]
fn pdf_close() { *pdf::CURRENT.lock().unwrap_or_else(|p| p.into_inner()) = None; }
#[tauri::command(async)]
fn pdf_render(page: u16, width: u32) -> Res<tauri::ipc::Response> { pdf::with(|s| s.render(page, width)).map(tauri::ipc::Response::new) }
#[tauri::command(async)]
fn pdf_items(page: u16) -> Res<Vec<pdf::Item>> { pdf::with(|s| s.items(page)) }
#[tauri::command(async)]
fn pdf_edit(edit: pdf::Edit) -> Res<pdf::State> { pdf::with(|s| { s.edit(edit)?; s.state() }) }
#[tauri::command(async)]
fn pdf_undo() -> Res<pdf::State> { pdf::with(|s| { s.undo()?; s.state() }) }
#[tauri::command(async)]
fn pdf_redo() -> Res<pdf::State> { pdf::with(|s| { s.redo()?; s.state() }) }
#[tauri::command(async)]
fn pdf_save(path: PathBuf) -> Res<pdf::State> { pdf::with(|s| { s.save(&path)?; s.state() }) }
#[tauri::command(async)]
fn pdf_extract(pages: Vec<u16>, path: PathBuf) -> Res { pdf::with(|s| s.extract(&pages, &path)) }
#[tauri::command(async)]
fn pdf_split(dir: PathBuf) -> Res<Vec<PathBuf>> { pdf::with(|s| s.split(&dir)) }

/// Files handed to Decant from outside, and the tool they're meant for if the person chose one.
#[derive(Serialize, Clone, Debug, PartialEq)]
struct Opened { tool: Option<&'static str>, paths: Vec<PathBuf> }

/// Reads a command line: "Open with > Decant", or an entry in the right-click menu.
fn opened(args: impl Iterator<Item = String>) -> Opened {
    let mut o = Opened { tool: None, paths: vec![] };
    for a in args {
        match a.as_str() {
            "--convert" => o.tool = Some("convert"),
            "--compress" => o.tool = Some("compress"),
            "--pdf" => o.tool = Some("pdf"),
            _ => o.paths.extend(Some(PathBuf::from(a)).filter(|p| p.is_file())),
        }
    }
    o
}

/// Right-clicking ten files starts Decant ten times at once. The first one collects the files here,
/// because its window may not be ready to hear about them yet.
#[derive(Default)]
struct Waiting(Mutex<Vec<Opened>>);

#[tauri::command]
fn take_opened(waiting: State<Waiting>) -> Vec<Opened> { std::mem::take(&mut waiting.0.lock().unwrap()) }

#[tauri::command(async)]
fn menu_shown() -> bool { menu::is_on() }
#[tauri::command(async)]
fn show_menu(on: bool) -> Res { menu::set(on) }

pub fn run() {
    // The installer runs these. They do one thing and leave, without opening a window.
    let done = match std::env::args().nth(1).as_deref() {
        Some("--menu-install") => Some(menu::install()),
        Some("--menu-remove") => Some(menu::uninstall(false)),
        Some("--menu-forget") => Some(menu::uninstall(true)),
        _ => None,
    };
    if let Some(r) = done { std::process::exit(r.is_err().into()) }

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, _| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.unminimize();
                let _ = w.set_focus();
            }
            app.state::<Waiting>().0.lock().unwrap().push(opened(args.into_iter().skip(1)));
            let _ = app.emit("open-files", ());
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(Jobs::default())
        .manage(Waiting(Mutex::new(vec![opened(std::env::args().skip(1))])))
        .setup(|app| {
            if !cfg!(debug_assertions) {
                proc::set_tools_dir(&app.path().resource_dir()?.join("tools"));
            }
            download::set_home(app.path().app_local_data_dir()?.join("downloader"));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            start_job, cancel_job, inspect, probe_media, look_up, about, update_downloader, reveal, take_opened, menu_shown, show_menu,
            pdf_open, pdf_close, pdf_render, pdf_items, pdf_edit, pdf_undo, pdf_redo, pdf_save, pdf_extract, pdf_split
        ])
        .run(tauri::generate_context!())
        .expect("Decant couldn't start");
}
