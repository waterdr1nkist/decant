//! Decant's backend: commands the window can call, and the jobs it runs.

mod addons;
mod clean;
mod clips;
mod denoise;
mod docs;
mod edit;
mod erase;
mod download;
mod extras;
mod faces;
mod formats;
mod frame;
mod frames;
mod grade;
mod icon;
mod images;
mod keep;
mod lan;
mod looks;
mod media;
mod menu;
mod mind;
mod narrate;
mod net;
mod ocr;
mod ort;
mod outside;
mod pdf;
mod phones;
mod photos;
mod proc;
mod rapid;
mod recipe;
mod record;
mod recorder;
mod rename;
mod sheets;
mod shell;
mod silence;
mod sound;
mod speech;
#[cfg(test)]
mod tests;
mod translate;
mod updates;
mod video;
mod stems;
mod vocals;
mod watch;
mod words;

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
    /// `enlarge` is for videos that become other videos, and `to` is the language that words are translated into.
    Convert { src: PathBuf, target: String, quality: u8, #[serde(default)] model: String, #[serde(default)] enlarge: Option<edit::Enlarge>, #[serde(default)] to: Option<String> },
    Compress { src: PathBuf, options: media::Compress },
    Download { options: download::Download },
    /// Several photos into one PDF.
    Album { srcs: Vec<PathBuf> },
    /// Everything the editor makes. `fit` shrinks the result, for sending it somewhere with a limit.
    Edit { edit: Box<edit::Edit>, fit: Option<media::Compress> },
    /// A quick cut from the Clips page.
    Clip { cut: clips::Cut, fit: Option<media::Compress> },
    Photo { src: PathBuf, edit: photos::Edit },
    /// Taking hidden details out.
    Clean { src: PathBuf },
    /// Up to three of the above, one after another.
    Recipe { src: PathBuf, name: String, steps: Vec<recipe::Step> },
    /// Fetching a newer Decant.
    Update,
}

/// A job the way the page sends it: what to do, and what the new files take over.
#[derive(Deserialize, Clone, Debug)]
struct Order { #[serde(flatten)] work: Work, #[serde(flatten)] keep: keep::Keep }

#[derive(Serialize, Clone, Default, Debug)]
struct Done { outputs: Vec<PathBuf>, note: String, before: Option<u64>, after: Option<u64> }

/// Hands over what an editor made, shrunk first if it's going somewhere with a limit.
fn fitted(made: PathBuf, fit: Option<&media::Compress>, st: &Staging, ctx: &Ctx) -> Res<Done> {
    let Some(fit) = fit else { return Ok(Done { outputs: vec![st.commit(&made)?], ..Default::default() }) };
    // The full-size edit is only a step on the way, so the small one takes its name and isn't compared with it.
    let (note, after, made) = match media::compress(&made, fit, st, ctx)? {
        media::Shrunk { output: Some(small), after, .. } => { let to = made.with_extension("mp4"); std::fs::rename(&small, &to).map_err(|e| e.to_string())?; (String::new(), after, to) }
        _ => ("Small enough already".into(), std::fs::metadata(&made).map_err(|e| e.to_string())?.len(), made),
    };
    Ok(Done { outputs: vec![st.commit(&made)?], note, before: None, after: Some(after) })
}

fn work(w: &Work, out_dir: Option<&Path>, ctx: &Ctx) -> Res<Done> {
    let done = make(w, out_dir, ctx)?;
    // Not for joined files: those have no one date to take.
    if let Work::Convert { src, .. } | Work::Compress { src, .. } | Work::Photo { src, .. } | Work::Clean { src } = w { keep::dates(src, &done.outputs, ctx.keep); }
    Ok(done)
}

fn make(w: &Work, out_dir: Option<&Path>, ctx: &Ctx) -> Res<Done> {
    let beside = |src: &Path| -> Res<PathBuf> {
        out_dir.map(Into::into).or_else(|| src.parent().map(Into::into)).ok_or_else(|| "Choose a folder to save in.".into())
    };
    match w {
        Work::Convert { src, target, model, to: Some(to), .. } => {
            if !src.exists() { return Err("This file was moved or deleted.".into()); }
            let st = Staging::new(&beside(src)?)?;
            let made = match formats::kind_of(src) {
                Some(Kind::Audio | Kind::Video) => {
                    let target = if target == "txt" { "txt" } else { "srt" };
                    if to == "en" { speech::write_down(src, target, model, true, &st, ctx)? } else {
                        let said = speech::write_down(src, target, model, true, &st, &ctx.stretch(0.0, 0.6))?;
                        translate::file(&said, to, &st, &ctx.stretch(0.6, 1.0))?
                    }
                }
                // It stays the kind of file it is.
                _ => translate::file(src, to, &st, ctx)?,
            };
            ctx.check()?;
            Ok(Done { outputs: vec![st.commit(&made)?], ..Default::default() })
        }
        Work::Convert { src, target, quality, model, enlarge, to: None } => {
            if !src.exists() { return Err("This file was moved or deleted.".into()); }
            let kind = formats::kind_of(src).ok_or_else(|| formats::why_not(src))?;
            if !formats::targets(src).contains(&target.as_str()) {
                return Err(format!("Can't convert this file to {}.", target.to_uppercase()));
            }
            let st = Staging::new(&beside(src)?)?;
            let made = match kind {
                Kind::Image => vec![images::convert(src, target, *quality, &st, ctx)?],
                Kind::Audio | Kind::Video if target == "srt" || target == "txt" => vec![speech::write_down(src, target, model, false, &st, ctx)?],
                // Nothing larger than 640 pixels goes into a GIF.
                Kind::Video if enlarge.is_some() && target != "gif" && media::audio_args(target).is_none() => {
                    let room = st.path("larger");
                    std::fs::create_dir_all(&room).map_err(|e| e.to_string())?;
                    let large = frames::whole(src, enlarge.unwrap(), &room, &ctx.stretch(0.0, 0.9))?;
                    vec![media::convert(&large, target, &st, &ctx.stretch(0.9, 1.0))?]
                }
                Kind::Audio | Kind::Video => vec![media::convert(src, target, &st, ctx)?],
                Kind::Subtitle => vec![media::convert_subtitle(src, target, &st, ctx)?],
                Kind::Sheet => sheets::convert(src, target, &st, ctx)?,
                Kind::Pdf if target == "jpg" || target == "png" => pdf::to_images(src, target, *quality, st.dir(), &proc::stem(src), ctx)?,
                Kind::Document | Kind::Slides | Kind::Pdf => docs::convert(src, target, &st, ctx)?,
            };
            ctx.check()?;
            let outputs = made.iter().map(|m| st.commit(m)).collect::<Res<Vec<_>>>()?;
            let note = if outputs.len() > 1 { format!("{} files", outputs.len()) }
                else if kind == Kind::Image && !matches!(target.as_str(), "mp4" | "webm" | "webp") && keep::moves(src) { "Animated. Only the first frame was kept".into() }
                else { String::new() };
            Ok(Done { outputs, note, ..Default::default() })
        }
        Work::Compress { src, options } => {
            if !src.exists() { return Err("This file was moved or deleted.".into()); }
            let st = Staging::new(&beside(src)?)?;
            let r = match formats::kind_of(src) {
                Some(Kind::Video) => media::compress(src, options, &st, ctx)?,
                Some(Kind::Image) if formats::shrinkable().contains(&proc::ext(src).as_str()) => images::compress(src, options, &st, ctx)?,
                Some(Kind::Pdf) => pdf::compress(src, options, &st, ctx)?,
                _ => return Err("Compress works on videos, photos and PDFs.".into()),
            };
            Ok(Done { outputs: r.output.into_iter().collect(), note: r.note, before: Some(r.before), after: Some(r.after) })
        }
        Work::Download { options } => {
            let dir = out_dir.ok_or("Choose a folder to save in.")?;
            Ok(Done { outputs: download::download(options, &Staging::new(dir)?, ctx)?, ..Default::default() })
        }
        Work::Album { srcs } => {
            let st = Staging::new(&beside(srcs.first().ok_or("Add some photos first.")?)?)?;
            let made = images::album(srcs, &st, ctx)?;
            Ok(Done { outputs: vec![st.commit(&made)?], ..Default::default() })
        }
        Work::Edit { edit, fit } => {
            let first = edit.from.as_ref().or(edit.clips.first().map(|c| &c.src)).or_else(|| edit.rows.iter().flat_map(|r| &r.pieces).map(|p| &p.src).next()).ok_or("Add a file first.")?;
            let st = Staging::new(&beside(first)?)?;
            let made = edit::make(edit, &st, ctx)?;
            fitted(made, fit.as_ref(), &st, ctx)
        }
        Work::Clip { cut, fit } => {
            if !cut.src.exists() { return Err("This clip was moved or deleted.".into()); }
            let st = Staging::new(&beside(&cut.src)?)?;
            let made = clips::cut(cut, &st, ctx)?;
            let done = fitted(made, fit.as_ref(), &st, ctx)?;
            // What was marked in this part is still marked in the copy.
            let mut marks = record::markers::part(&record::markers::of(&cut.src), cut.start.max(0.0), cut.end);
            if let Some(s) = cut.slow { for m in &mut marks { m.at /= s.speed.clamp(0.1, 1.0); } }
            if let Some(out) = done.outputs.first() { let _ = record::markers::write(out, &marks); }
            Ok(done)
        }
        Work::Photo { src, edit } => {
            if !src.exists() { return Err("This photo was moved or deleted.".into()); }
            let st = Staging::new(&beside(src)?)?;
            let made = photos::make(src, edit, &st, ctx)?;
            Ok(Done { outputs: vec![st.commit(&made)?], ..Default::default() })
        }
        Work::Clean { src } => {
            if !src.exists() { return Err("This file was moved or deleted.".into()); }
            let st = Staging::new(&beside(src)?)?;
            Ok(match clean::make(src, &st, ctx)? {
                Some((made, note)) => Done { outputs: vec![st.commit(&made)?], note, ..Default::default() },
                None => Done { note: "No metadata found, so no copy was needed".into(), ..Default::default() },
            })
        }
        Work::Recipe { src, name, steps } => recipe::run(src, name, steps, &beside(src)?, ctx),
        Work::Update => updates::fetch(ctx).map(|()| Done::default()),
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
fn start_job(app: AppHandle, jobs: State<Jobs>, id: String, work: Order, out_dir: Option<PathBuf>) {
    let cancel = Arc::new(AtomicBool::new(false));
    jobs.0.lock().unwrap().insert(id.clone(), cancel.clone());
    std::thread::spawn(move || {
        let Order { work, keep } = work;
        let mut ctx = context(&app, &id, cancel);
        ctx.keep = keep;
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
        inside.sort_by(|a, b| outside::by_name(a, b));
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

/// What new files take over from the old ones.
#[tauri::command]
fn keep_from_originals(notes: String, dates: bool) { keep::prefer(&notes, dates); }
#[tauri::command(async)]
fn lan_status() -> lan::Status { lan::status() }
/// Turns receiving from devices nearby on or off. `folder` is where files go, or Downloads.
#[tauri::command(async)]
fn lan_receive(app: AppHandle, on: bool, pin: bool, folder: Option<PathBuf>) -> Res<lan::Status> {
    let folder = match folder { Some(f) => f, None => app.path().download_dir().map_err(|e| e.to_string())? };
    let a = app.clone();
    lan::receive(on, pin, folder, move |e| {
        // Nobody would see the question if Decant isn't in front, and it only waits for two minutes.
        if let lan::Event::Ask(ask) = &e {
            let seen = a.get_webview_window("main").is_some_and(|w| w.is_visible().unwrap_or(false) && w.is_focused().unwrap_or(false));
            if !seen { record::tell(record::Kind::Live, &words::with("{} wants to send you files", &ask.from), &words::say("Open Decant to accept or decline."), None); }
        }
        let _ = a.emit("lan", e);
    })
}
#[tauri::command(async)]
fn lan_answer(id: String, yes: bool) { lan::answer(&id, yes); }
#[tauri::command(async)]
fn lan_refuse(id: String) { lan::refuse(&id); }
/// Looks for devices until `cancel_job` stops it. Each goes out as it's found.
#[tauri::command(async)]
fn lan_look(app: AppHandle, jobs: State<Jobs>, id: String) -> Res {
    let (a, i) = (app.clone(), id.clone());
    aside(&app, &jobs, id, |c| lan::look(|d| { let _ = a.emit("lan-found", (&i, d)); }, c))
}
#[tauri::command(async)]
fn lan_meet(address: String) -> Res<lan::Device> { lan::meet(&address) }
#[tauri::command(async)]
fn lan_send(app: AppHandle, jobs: State<Jobs>, id: String, to: lan::Device, files: Vec<PathBuf>, pin: String) -> Res<lan::Sent> { aside(&app, &jobs, id, |c| lan::send(&to, &files, &pin, c)) }

/// What reads the text in pictures.
#[tauri::command]
fn read_text_with(offline: bool) { ocr::prefer(offline); }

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
struct About { version: String, downloads: Option<PathBuf>, inputs: Vec<&'static str>, videos: Vec<&'static str>, shrinkable: Vec<&'static str>, photos: Vec<&'static str>, sounds: Vec<&'static str>, cleanable: Vec<&'static str>, fonts: Vec<&'static str> }

/// What the page needs to know from the start. Anything that takes a while to find out is asked for separately.
#[tauri::command(async)]
fn about(app: AppHandle) -> About {
    About {
        version: app.package_info().version.to_string(),
        downloads: app.path().download_dir().ok(),
        inputs: formats::accepted(), videos: formats::video_inputs(), shrinkable: formats::shrinkable(), photos: formats::photos(), sounds: formats::sounds(), cleanable: clean::accepted(), fonts: pdf::font_names(),
    }
}

/// Whether this PC's graphics card can compress video. Trying it takes a moment the first time.
#[tauri::command(async)]
fn gpu_ready() -> bool { media::card(false).is_some() }
/// Whether it can draw pictures larger, and the ones in between.
#[tauri::command(async)]
fn graphics_ready() -> bool { frames::graphics() }
/// What a look does to colours, for showing it: 33 steps of blue, green and red, in bytes.
#[tauri::command(async)]
fn colour_table(lut: String) -> Res<tauri::ipc::Response> { grade::bytes(&lut).map(tauri::ipc::Response::new) }
#[tauri::command(async)]
fn downloader_version() -> Res<String> { download::version() }
#[tauri::command(async)]
fn downloader_state() -> Res<download::State> { download::state() }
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
fn pdf_find(text: String, pattern: Option<String>) -> Res<Vec<pdf::Hit>> { pdf::with(|s| match &pattern { Some(kind) => s.find_pattern(kind, &text), None => s.find(&text) }) }
#[tauri::command(async)]
fn pdf_edit(edit: pdf::Edit) -> Res<pdf::State> { pdf::with(|s| { s.edit(edit)?; s.state() }) }
#[tauri::command(async)]
fn pdf_undo() -> Res<pdf::State> { pdf::with(|s| { s.undo()?; s.state() }) }
#[tauri::command(async)]
fn pdf_redo() -> Res<pdf::State> { pdf::with(|s| { s.redo()?; s.state() }) }
#[tauri::command(async)]
fn pdf_save(path: PathBuf) -> Res<pdf::State> { pdf::with(|s| { s.save(&path)?; s.state() }) }
/// None takes the password off.
#[tauri::command(async)]
fn pdf_lock(password: Option<String>) -> Res<pdf::State> { pdf::with(|s| { s.set_lock(password)?; s.state() }) }
#[tauri::command(async)]
fn pdf_read_scans(app: AppHandle, jobs: State<Jobs>, id: String) -> Res<pdf::State> {
    aside(&app, &jobs, id, |c| pdf::with(|s| { s.read_scans(c, |page, of| { let _ = app.emit("reading", (page, of)); })?; s.state() }))
}
#[tauri::command(async)]
fn pdf_extract(pages: Vec<u16>, path: PathBuf) -> Res { pdf::with(|s| s.extract(&pages, &path)) }
#[tauri::command(async)]
fn pdf_split(dir: PathBuf) -> Res<Vec<PathBuf>> { pdf::with(|s| s.split(&dir)) }

/// `id` is what progress is reported under, for the first time, when the background remover has to be fetched.
#[tauri::command(async)]
fn photo_preview(app: AppHandle, jobs: State<Jobs>, id: String, path: PathBuf, cut: Option<photos::Detail>) -> Res<tauri::ipc::Response> {
    aside(&app, &jobs, id, |c| photos::preview(&path, cut, c)).map(tauri::ipc::Response::new)
}
#[tauri::command(async)]
fn remover_ready() -> bool { addons::ready("bg-remover") }
#[tauri::command(async)]
fn vocals_ready() -> bool { addons::ready("vocals-ai") }
#[tauri::command(async)]
fn forget_vocals() -> Res { addons::remove("vocals-ai", false).map(drop) }
#[tauri::command(async)]
fn forget_remover() -> Res { addons::remove("bg-remover", false).map(drop) }

#[tauri::command(async)]
fn addons_list() -> Vec<addons::AddonStatus> { addons::list() }
#[tauri::command(async)]
fn addons_place() -> addons::Place { addons::place() }
/// Installs one with everything it needs, or repairs it. Progress is a job's, under "addon:" and its id, and `cancel_job` stops it.
#[tauri::command(async)]
fn addon_install(app: AppHandle, jobs: State<Jobs>, id: String) -> Res { aside(&app, &jobs, format!("addon:{id}"), |c| addons::install(&id, c)) }
/// `force` is for when other installed ones need it, and somebody said to go ahead.
#[tauri::command(async)]
fn addon_remove(id: String, force: Option<bool>) -> Res<addons::Removed> { addons::remove(&id, force.unwrap_or(false)) }
/// Whether its files are still exactly what was downloaded.
#[tauri::command(async)]
fn addon_verify(id: String) -> Res<bool> { addons::verify(&id) }
/// None goes back to Decant's own folder. Progress is under "addons-move".
#[tauri::command(async)]
fn addons_move_dir(app: AppHandle, jobs: State<Jobs>, new_dir: Option<PathBuf>) -> Res<addons::Moved> { aside(&app, &jobs, "addons-move".into(), |c| addons::move_dir(new_dir, c)) }
#[tauri::command(async)]
fn sound_wave(app: AppHandle, jobs: State<Jobs>, id: String, path: PathBuf, track: usize, seconds: f64) -> Res<tauri::ipc::Response> { aside(&app, &jobs, id, |c| sound::wave(&path, track, seconds, c)).map(tauri::ipc::Response::new) }
/// How many decibels bring a stretch of sound to the usual loudness.
#[tauri::command(async)]
fn sound_level(path: PathBuf, track: usize, start: f64, end: f64) -> f64 { sound::level(&path, track, start, end) }

/// Runs something the editor waits for. Progress goes out as a job's does, and `cancel_job` stops it.
fn aside<T>(app: &AppHandle, jobs: &State<Jobs>, id: String, run: impl FnOnce(&Ctx) -> Res<T>) -> Res<T> {
    let cancel = Arc::new(AtomicBool::new(false));
    jobs.0.lock().unwrap().insert(id.clone(), cancel.clone());
    let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(&context(app, &id, cancel)))).unwrap_or_else(|_| Err("This file couldn't be processed. It may be damaged.".into()));
    jobs.0.lock().unwrap().remove(&id);
    made
}
/// One audio track as a file the window can play.
#[tauri::command(async)]
fn sound_track(app: AppHandle, jobs: State<Jobs>, id: String, path: PathBuf, track: usize) -> Res<PathBuf> {
    let made = aside(&app, &jobs, id, |c| edit::track(&path, track, c))?;
    app.asset_protocol_scope().allow_file(&made).map_err(|e| e.to_string())?;
    Ok(made)
}
#[tauri::command(async)]
fn split_vocals(app: AppHandle, jobs: State<Jobs>, id: String, path: PathBuf, track: usize, voice: bool, learned: bool) -> Res<PathBuf> {
    let made = aside(&app, &jobs, id, |c| edit::vocals(&path, track, voice, learned, c))?;
    app.asset_protocol_scope().allow_file(&made).map_err(|e| e.to_string())?;
    Ok(made)
}
/// A track with a cleaner voice, as a file the window can play. `strength` goes from 0 to 100.
#[tauri::command(async)]
fn clean_voice(app: AppHandle, jobs: State<Jobs>, id: String, path: PathBuf, track: usize, strength: u8, learned: bool) -> Res<PathBuf> {
    let made = aside(&app, &jobs, id, |c| edit::cleaned(&path, track, strength, learned, c))?;
    app.asset_protocol_scope().allow_file(&made).map_err(|e| e.to_string())?;
    Ok(made)
}
/// Where somebody speaks, in seconds into the file.
#[tauri::command(async)]
fn find_speech(app: AppHandle, jobs: State<Jobs>, id: String, path: PathBuf, track: usize, learned: bool) -> Res<Vec<silence::Span>> { aside(&app, &jobs, id, |c| silence::speech(&path, track, learned, c)) }
/// Where the faces are in a photo, or the lines of text.
#[tauri::command(async)]
fn photo_find(app: AppHandle, jobs: State<Jobs>, id: String, path: PathBuf, text: bool) -> Res<Vec<pdf::Area>> { aside(&app, &jobs, id, |c| faces::find(&path, text, c)) }
/// Every word that's said, and when.
#[tauri::command(async)]
fn hear_words(app: AppHandle, jobs: State<Jobs>, id: String, path: PathBuf, track: usize, model: String, language: Option<String>, english: Option<bool>) -> Res<Vec<edit::Word>> { aside(&app, &jobs, id, |c| speech::words(&path, track, &model, language.as_deref().unwrap_or("auto"), english == Some(true), c)) }
/// What captions say, in another language. Back come as many texts, in the same order.
#[tauri::command(async)]
fn translate_lines(app: AppHandle, jobs: State<Jobs>, id: String, lines: Vec<translate::Line>, to: String) -> Res<Vec<String>> { aside(&app, &jobs, id, |c| translate::lines_to(&lines, &to, c)) }
/// The voices Windows has, for reading something aloud without a download.
#[tauri::command(async)]
fn windows_voices() -> Vec<narrate::Own> { narrate::windows_voices() }
/// Reads a text aloud into a sound file.
#[tauri::command(async)]
fn narrate_text(app: AppHandle, jobs: State<Jobs>, id: String, text: String, voice: String, speed: f32) -> Res<PathBuf> { aside(&app, &jobs, id, |c| narrate::make(&text, &voice, speed, c)) }
/// What a photo looks like where the last of these strokes erased something.
#[tauri::command(async)]
fn erase_look(app: AppHandle, jobs: State<Jobs>, id: String, path: PathBuf, strokes: Vec<photos::Stroke>) -> Res<tauri::ipc::Response> { aside(&app, &jobs, id, |c| erase::look(&path, &strokes, c)).map(tauri::ipc::Response::new) }
/// Says that an edit doesn't play these working copies any more.
#[tauri::command(async)]
fn let_go(paths: Vec<PathBuf>) { edit::let_go(&paths) }
/// How much room the editors' working copies take, in bytes.
#[tauri::command(async)]
fn edits_size() -> u64 { edit::kept_size() }
#[tauri::command(async)]
fn clear_edits() -> u64 { edit::clear_kept(); edit::kept_size() }

/// When a file last changed and how large it is. Nothing if it's gone.
#[tauri::command(async)]
fn file_stamp(path: PathBuf) -> Option<(u64, u64)> {
    let m = std::fs::metadata(path).ok()?;
    Some((m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |t| t.as_millis() as u64), m.len()))
}

/// The most a saved project may weigh. It's only a description: nobody's hour of captions comes near this.
const PROJECT: u64 = 64 << 20;
/// Subtitles and projects, where somebody chose to save them. Written beside it first, so a project that was there is never half gone.
#[tauri::command(async)]
fn write_text(path: PathBuf, text: String) -> Res {
    if !matches!(proc::ext(&path).as_str(), "srt" | "decant" | "decant-recipe") || !path.is_absolute() { return Err("Decant can't save this file type.".into()); }
    let dir = path.parent().filter(|d| d.is_dir()).ok_or("This folder was moved or deleted.")?;
    let blocked = |e: std::io::Error| format!("Can't save to {}: {e}", dir.display());
    let mut new = tempfile::Builder::new().prefix(".decant-").tempfile_in(dir).map_err(blocked)?;
    std::io::Write::write_all(&mut new, text.as_bytes()).and_then(|()| new.as_file().sync_all()).map_err(blocked)?;
    let new = new.into_temp_path();
    rename::patient(|| std::fs::rename(&new, &path)).map_err(blocked)
}
#[tauri::command(async)]
fn read_project(path: PathBuf) -> Res<String> { text_of(&path, "decant", PROJECT, "This isn't a Decant project.") }
/// Recipes somebody shared. They're a few hundred letters each.
#[tauri::command(async)]
fn read_recipes(path: PathBuf) -> Res<String> { text_of(&path, "decant-recipe", 256 << 10, "This isn't a Decant recipe.") }
/// A file of Decant's own, as long as it's the right kind and no larger than it could be.
fn text_of(path: &Path, kind: &str, most: u64, not: &str) -> Res<String> {
    if proc::ext(path) != kind { return Err(not.into()); }
    if std::fs::metadata(path).map_err(|_| "This file was moved or deleted.")?.len() > most { return Err(not.into()); }
    String::from_utf8(std::fs::read(path).map_err(|e| e.to_string())?).map_err(|_| not.into())
}
fn packs_in(app: &AppHandle) -> Res<PathBuf> { Ok(app.path().app_local_data_dir().map_err(|e| e.to_string())?.join("looks")) }
#[tauri::command(async)]
fn packs_list(app: AppHandle) -> Res<Vec<looks::Pack>> { Ok(looks::all(&packs_in(&app)?)) }
#[tauri::command(async)]
fn pack_peek(path: PathBuf) -> Res<looks::Pack> { looks::peek(&path) }
#[tauri::command(async)]
fn pack_install(app: AppHandle, id: Option<String>, path: Option<PathBuf>) -> Res<String> { looks::install(&packs_in(&app)?, id.as_deref(), path.as_deref()) }
#[tauri::command(async)]
fn pack_remove(app: AppHandle, id: String) -> Res { looks::remove(&packs_in(&app)?, &id) }
#[tauri::command(async)]
fn pack_font(app: AppHandle, id: String) -> Res<tauri::ipc::Response> { looks::font(&packs_in(&app)?, &id).map(tauri::ipc::Response::new) }
/// How many displays there are, and whether Decant moves away from a game.
#[tauri::command(async)]
fn beside_games(change: Option<bool>) -> (usize, bool) { frame::beside(change) }
#[tauri::command(async)]
fn hidden_details(path: PathBuf) -> Res<Vec<clean::Detail>> { clean::find(&path) }
#[tauri::command(async)]
fn plan_names(files: Vec<PathBuf>, rule: rename::Rule) -> Vec<rename::Row> { rename::plan(&files, &rule) }
#[tauri::command(async)]
fn rename_files(pairs: Vec<(PathBuf, PathBuf)>) -> Res { rename::apply(&pairs) }
#[tauri::command(async)]
fn sort_files(mut files: Vec<PathBuf>, by: String) -> Vec<PathBuf> { rename::sort(&mut files, &by); files }
/// Every file directly inside the folders, and the files themselves. Hidden ones stay out of it.
#[tauri::command(async)]
fn files_in(paths: Vec<PathBuf>) -> Vec<PathBuf> {
    use std::os::windows::fs::MetadataExt;
    paths.into_iter().flat_map(|p| {
        if !p.is_dir() { return vec![p]; }
        let mut inside: Vec<_> = std::fs::read_dir(&p).into_iter().flatten().flatten().map(|e| e.path())
            .filter(|f| std::fs::metadata(f).is_ok_and(|m| m.is_file() && m.file_attributes() & 6 == 0)).collect();
        inside.sort_by(|a, b| outside::by_name(a, b));
        inside
    }).collect()
}
#[tauri::command(async)]
fn clip_library(app: AppHandle, dir: Option<PathBuf>) -> Res<Vec<clips::Found>> { recorder::recordings_folder(app, dir).map(|d| clips::library(&d)) }
/// The icon of a game, by its name. Nothing if it isn't known.
#[tauri::command(async)]
fn game_icon(game: String) -> tauri::ipc::Response { tauri::ipc::Response::new(record::badge::of(&game).unwrap_or_default()) }
#[tauri::command(async)]
fn clip_look(path: PathBuf) -> Res<tauri::ipc::Response> { clips::card(&path).map(tauri::ipc::Response::new) }
/// Moments marked in these clips, for the editor.
#[tauri::command(async)]
fn clip_markers(path: PathBuf) -> Vec<record::markers::Marker> { record::markers::of(&path) }
#[tauri::command(async)]
fn recycle(paths: Vec<PathBuf>) -> Res { clips::recycle(&paths) }
#[tauri::command(async)]
fn still_there(paths: Vec<PathBuf>) -> Vec<bool> { paths.iter().map(|p| p.exists()).collect() }

/// The list of what Decant has made, kept in a file of its own. Nothing if there isn't one yet.
#[tauri::command(async)]
fn read_history(app: AppHandle) -> Res<Option<String>> { past_in(&app.path().app_local_data_dir().map_err(|e| e.to_string())?) }
#[tauri::command(async)]
fn write_history(app: AppHandle, list: String) -> Res { keep_past(&app.path().app_local_data_dir().map_err(|e| e.to_string())?, &list) }

fn past_in(dir: &Path) -> Res<Option<String>> {
    let file = dir.join("history.json");
    match rename::patient(|| std::fs::read(&file)) {
        Ok(b) => {
            let text = String::from_utf8_lossy(&b).into_owned();
            if serde_json::from_str::<Vec<serde_json::Value>>(&text).is_ok() { return Ok(Some(text)); }
            // Put aside instead of written over.
            std::fs::rename(&file, dir.join("history (damaged).json")).map_err(|e| e.to_string())?;
            Ok(None)
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}
/// Written beside it first, so a power cut leaves the old list or the new one, never half of one.
fn keep_past(dir: &Path, list: &str) -> Res {
    serde_json::from_str::<Vec<serde_json::Value>>(list).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let mut new = tempfile::Builder::new().prefix("history-").tempfile_in(dir).map_err(|e| e.to_string())?;
    std::io::Write::write_all(&mut new, list.as_bytes()).and_then(|()| new.as_file().sync_all()).map_err(|e| e.to_string())?;
    let new = new.into_temp_path();
    rename::patient(|| std::fs::rename(&new, dir.join("history.json"))).map_err(|e| e.to_string())
}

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
            "--video" => o.tool = Some("video"),
            "--pdf" => o.tool = Some("pdf"),
            "--photo" => o.tool = Some("photo"),
            "--sound" => o.tool = Some("sound"),
            "--clean" => o.tool = Some("clean"),
            "--rename" => o.tool = Some("rename"),
            // From the list on the taskbar.
            "--clips" => o.tool = Some("clips"),
            "--record" => o.tool = Some("record"),
            "--save-clip" => o.tool = Some("saveClip"),
            shell::RECENT => o.tool = Some("recent"),
            _ => o.paths.extend(Some(PathBuf::from(a)).filter(|p| p.is_file() || p.is_dir())),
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
fn speech_models() -> Vec<speech::ModelInfo> { speech::models() }
#[tauri::command(async)]
fn forget_speech_model(id: String) -> Res { speech::forget(&id) }

/// Lets the window play this one file.
#[tauri::command]
fn allow_preview(app: AppHandle, path: PathBuf) -> Res {
    if formats::kind_of(&path).is_none() { return Err("Decant can't open this file type.".into()); }
    app.asset_protocol_scope().allow_file(path).map_err(|e| e.to_string())
}
#[tauri::command(async)]
fn video_frame(path: PathBuf, at: f64) -> Res<tauri::ipc::Response> { video::frame(&path, at).map(tauri::ipc::Response::new) }
#[tauri::command(async)]
fn video_strip(app: AppHandle, jobs: State<Jobs>, id: String, path: PathBuf, seconds: f64) -> Res<tauri::ipc::Response> { aside(&app, &jobs, id, |c| video::strip(&path, seconds, c)).map(tauri::ipc::Response::new) }

#[tauri::command]
fn watch_folders(app: AppHandle, places: Vec<watch::Place>) {
    watch::folders(places, move |n| { let _ = match n { watch::News::File(rule, path) => app.emit("watched-file", (rule, path)), watch::News::Gone(rules) => app.emit("watch-gone", rules) }; })
}
#[tauri::command]
fn dress_window(window: tauri::WebviewWindow, line: Option<[u8; 3]>, back: [u8; 3], faces: [frame::Face; 2]) -> Res { frame::dress(&window, line, back, faces) }
/// Carries on out of sight, with an icon by the clock.
#[tauri::command]
fn hide_window(window: tauri::WebviewWindow) { frame::hide(&window) }
#[tauri::command]
fn cover_maximise(window: tauri::WebviewWindow, area: Option<[i32; 4]>) -> Res { frame::cover(&window, area) }

/// How wide and how tall a picture is.
#[tauri::command(async)]
fn picture_size(path: PathBuf) -> Res<(u32, u32)> { images::size(&path) }
/// A small picture of a file, for lists.
#[tauri::command(async)]
fn thumbnail(path: PathBuf) -> Res<tauri::ipc::Response> { images::thumb(&path).map(tauri::ipc::Response::new) }

/// The same for a video on a website. The page can't reach the internet itself.
#[tauri::command(async)]
fn remote_thumbnail(url: String) -> Res<tauri::ipc::Response> { net::picture(&url).map(tauri::ipc::Response::new) }

/// Opens a file in whatever Windows uses for it. Only for kinds Decant works with, so never a program.
#[tauri::command(async)]
fn open_file(app: AppHandle, path: PathBuf) -> Res {
    if !path.exists() { return Err("This file was moved or deleted.".into()); }
    if formats::kind_of(&path).is_none() { return Err("Decant can't open this file type.".into()); }
    app.opener().open_path(path.to_string_lossy(), None::<&str>).map_err(|e| e.to_string())
}

/// Lets finished files be dragged into other apps.
#[tauri::command(async)]
fn drag_out(window: tauri::WebviewWindow, paths: Vec<PathBuf>) -> Res<outside::Dropped> { outside::drag(&window, paths) }
#[tauri::command(async)]
fn copy_files(paths: Vec<PathBuf>) -> Res { outside::copy(&paths) }
#[tauri::command(async)]
fn copied_files() -> Vec<PathBuf> { watch::copied_files() }

#[tauri::command]
fn watch_clipboard(app: AppHandle, on: bool) { watch::clipboard(on, move |link| { let _ = app.emit("copied-link", link); }) }

#[tauri::command(async)]
fn check_update(app: AppHandle) -> Res<Option<updates::Update>> { updates::check(&app.package_info().version.to_string()) }
#[tauri::command(async)]
fn install_update(app: AppHandle) -> Res { updates::install()?; app.exit(0); Ok(()) }
#[tauri::command(async)]
fn open_page(app: AppHandle, path: &str) -> Res {
    // Only Decant's own pages, and where phones get what sends files here. The window can't ask for just any address.
    if path == "localsend" { return app.opener().open_url("https://localsend.org/download", None::<&str>).map_err(|e| e.to_string()); }
    if !["", "/releases", "/issues"].contains(&path) { return Err("Decant can't open this page.".into()); }
    app.opener().open_url(format!("https://github.com/waterdr1nkist/decant{path}"), None::<&str>).map_err(|e| e.to_string())
}

#[tauri::command(async)]
fn menu_shown() -> bool { menu::is_on() }
#[tauri::command(async)]
fn show_menu(on: bool) -> Res { menu::set(on) }
#[tauri::command(async)]
fn send_to_shown() -> bool { shell::sends() }
#[tauri::command(async)]
fn show_send_to(on: bool) -> Res { shell::set_sends(on) }
/// What to list under "Recent" on the taskbar.
#[tauri::command(async)]
fn recent_files(paths: Vec<PathBuf>) { shell::remember(paths) }
/// What's wrong with doing this to a file, if anything is.
#[tauri::command(async)]
fn recipe_trouble(src: PathBuf, steps: Vec<recipe::Step>) -> Option<String> { recipe::check(&src, &steps).err() }
/// The large tools this copy of Decant came without.
#[tauri::command(async)]
fn missing_tools() -> Vec<extras::Missing> { extras::missing() }
/// Few processor cores, little memory, no graphics chip, a remote session or battery saver: any of these, and the page draws less.
#[tauri::command(async)]
fn slow_pc() -> bool { proc::saving_power() || frame::weak() }
#[tauri::command(async)]
fn show_window(window: tauri::WebviewWindow) { frame::show(&window) }
/// The page has changed language.
#[tauri::command(async)]
fn speak(app: AppHandle, code: String, words: std::collections::HashMap<String, String>) {
    words::learn(code, words);
    menu::relabel();
    shell::refresh();
    recorder::retell(&app);
}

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
            let asked = opened(args.into_iter().skip(1));
            // Somebody in the middle of a game wants the clip, not the window.
            if recorder::from_taskbar(app, asked.tool) { return }
            recorder::open(app);
            app.state::<Waiting>().0.lock().unwrap().push(asked);
            let _ = app.emit("open-files", ());
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(Jobs::default())
        .manage(recorder::Chosen::default())
        .manage(Waiting(Mutex::new(vec![opened(std::env::args().skip(1))])))
        .setup(|app| {
            // First, so there's something to see while the rest gets ready.
            frame::open(app)?;
            if !cfg!(debug_assertions) {
                proc::set_tools_dir(&app.path().resource_dir()?.join("tools"));
            }
            if let Ok(d) = app.path().app_local_data_dir() { clips::keep_looks_in(d.join("clip-cache")); extras::set_home(d.join("tools")); shell::set_home(d); }
            download::set_home(app.path().app_local_data_dir()?.join("downloader"));
            addons::set_home(&app.path().app_local_data_dir()?);
            addons::on_change({ let app = app.handle().clone(); move || { let _ = app.emit("addons", ()); } });
            edit::set_home(app.path().app_local_data_dir()?.join("edits"));
            narrate::set_home(app.path().app_local_data_dir()?.join("voiceovers"));
            media::set_home(app.path().app_local_data_dir()?.join("colours"));
            recorder::listen(app.handle());
            if let Ok(d) = app.path().app_local_data_dir() { record::badge::keep_in(d.join("game-icons")); record::set_home(d.join("replay-buffer")); }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            start_job, cancel_job, picture_size, inspect, keep_from_originals, read_text_with, lan_status, lan_receive, lan_answer, lan_refuse, lan_look, lan_meet, lan_send, probe_media, look_up, about, update_downloader, reveal, take_opened, menu_shown, show_menu, speak, slow_pc, show_window, icon::wear_icon, speech_models, forget_speech_model, allow_preview, video_frame, video_strip, watch_folders, watch_clipboard, send_to_shown, show_send_to, recent_files, missing_tools, recipe_trouble, clip_markers,
            check_update, install_update, open_page, dress_window, hide_window, cover_maximise, gpu_ready, graphics_ready, colour_table, read_recipes, packs_list, pack_peek, pack_install, pack_remove, pack_font, downloader_version, thumbnail, remote_thumbnail, open_file, copied_files, copy_files, drag_out, pdf_lock, pdf_read_scans,
            photo_preview, erase_look, translate_lines, windows_voices, narrate_text, remover_ready, forget_remover, addons_list, addons_place, addon_install, addon_remove, addon_verify, addons_move_dir, downloader_state, sound_wave, sound_level, sound_track, split_vocals, clean_voice, find_speech, photo_find, vocals_ready, forget_vocals, hear_words, let_go, edits_size, clear_edits, file_stamp, write_text, read_project, beside_games, hidden_details, plan_names, rename_files, sort_files, read_history, write_history, files_in, still_there, clip_library, clip_look, game_icon, recycle,
            recorder::record_sources, recorder::record_preview, recorder::stop_preview, recorder::watch_levels, recorder::recorder_status, recorder::game_rules, recorder::recording_soon, recorder::hold_keys, recorder::recorder_now, recorder::recorder_look, recorder::start_recording, recorder::stop_recording, recorder::pause_recording, recorder::rescue_recordings, recorder::set_clips, recorder::save_clip, recorder::mark_moment, recorder::recordings_folder, recorder::open_folder,
            pdf_open, pdf_close, pdf_render, pdf_items, pdf_find, pdf_edit, pdf_undo, pdf_redo, pdf_save, pdf_extract, pdf_split
        ])
        .build(tauri::generate_context!())
        .expect("Decant couldn't start")
        .run(|_, e| if matches!(e, tauri::RunEvent::Exit) { lan::leave(); recorder::leave() });
}
