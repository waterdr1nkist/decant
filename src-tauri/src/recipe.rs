//! Recipes: up to three steps, one after another, as a single job.
//!
//! Each step works in a folder inside the one hidden staging folder, so nobody ever sees what's made on the way. Cancelled or
//! failed, all of it goes at once and the folder is as it was.

use crate::proc::{ext, stem, Ctx, Res, Staging};
use crate::{clean, formats, keep, make, media, Done, Work};
use serde::Deserialize;
use std::path::{Path, PathBuf};

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase", tag = "do")]
pub enum Step {
    Convert { target: String, quality: u8, #[serde(default)] model: String },
    Compress { options: media::Compress },
    Clean,
}
pub const MOST: usize = 3;

impl Step {
    fn work(&self, src: PathBuf) -> Work {
        match self {
            Step::Convert { target, quality, model } => Work::Convert { src, target: target.clone(), quality: *quality, model: model.clone(), enlarge: None, to: None },
            Step::Compress { options } => Work::Compress { src, options: options.clone() },
            Step::Clean => Work::Clean { src },
        }
    }
    /// Whether it can do anything with a file, and what comes out. Converting to what it already is changes nothing.
    fn takes(&self, path: &Path) -> Option<PathBuf> {
        let has = |list: Vec<&str>| list.contains(&ext(path).as_str());
        match self {
            Step::Convert { target, .. } if already(path, target) => Some(path.into()),
            Step::Convert { target, .. } => formats::targets(path).contains(&target.as_str()).then(|| path.with_extension(target)),
            Step::Compress { .. } => has(formats::shrinkable()).then(|| match formats::kind_of(path) {
                Some(formats::Kind::Video) => path.with_extension("mp4"),
                Some(formats::Kind::Image) if ext(path) != "webp" => path.with_extension("jpg"),
                _ => path.into(),
            }),
            Step::Clean => has(clean::accepted()).then(|| path.into()),
        }
    }
    fn says(&self) -> String {
        match self { Step::Convert { target, .. } => format!("Convert to {}", target.to_uppercase()), Step::Compress { .. } => "Compress".into(), Step::Clean => "Remove metadata".into() }
    }
}
/// `.jpeg` is a JPG.
fn already(path: &Path, target: &str) -> bool { formats::kind_of(path).is_some() && !formats::targets(path).contains(&target) && { let other = path.with_extension(target); formats::targets(path) == formats::targets(&other) } }

/// Says what's wrong before anything is made, not two steps in.
pub fn check(src: &Path, steps: &[Step]) -> Res {
    if steps.is_empty() { return Err("This recipe has no steps.".into()) }
    if steps.len() > MOST { return Err(format!("A recipe has {MOST} steps at most.")) }
    formats::kind_of(src).ok_or_else(|| formats::why_not(src))?;
    steps.iter().try_fold(src.to_path_buf(), |at, s| s.takes(&at).ok_or_else(|| format!("This recipe doesn't work on this file. Step that can't be done: {}.", s.says()))).map(|_| ())
}

/// A recipe's name as part of a file's name.
fn named(name: &str) -> String {
    let kept: String = name.chars().filter(|c| !c.is_control() && !r#"<>:"/\|?*"#.contains(*c)).take(50).collect();
    kept.trim().trim_end_matches('.').trim().to_string()
}

pub fn run(src: &Path, name: &str, steps: &[Step], out_dir: &Path, ctx: &Ctx) -> Res<Done> {
    if !src.exists() { return Err("This file was moved or deleted.".into()) }
    check(src, steps)?;
    let st = Staging::new(out_dir)?;
    let size = |p: &Path| std::fs::metadata(p).map_or(0, |m| m.len());
    let (mut now, mut notes) = (vec![src.to_path_buf()], vec![]);
    for (n, step) in steps.iter().enumerate() {
        let room = st.path(n.to_string());
        let (mut next, count) = (vec![], now.len());
        for (i, file) in now.into_iter().enumerate() {
            ctx.check()?;
            let at = |i: usize| (n as f32 + i as f32 / count as f32) / steps.len() as f32;
            let part = ctx.part(at(i), at(i + 1), format!("Step {} of {}", n + 1, steps.len()));
            // Pictures that belong to a document come along as a folder, and go on as they are. So does what's right already.
            if file.is_dir() || matches!(step, Step::Convert { target, .. } if already(&file, target)) { next.push(file); continue }
            let done = make(&step.work(file.clone()), Some(&room), &part)?;
            // A step with nothing to do hands on what it got.
            if done.outputs.is_empty() { next.push(file) } else {
                // Not for what's been converted: the next step starts from the new file, and its notes went along already.
                if !done.note.is_empty() && done.after.is_some() { notes.push(done.note); }
                next.extend(done.outputs);
            }
        }
        now = next;
    }
    ctx.check()?;
    now.retain(|p| p != src);
    if now.is_empty() { return Ok(Done { note: "Nothing needed changing, so no copy was made".into(), ..Default::default() }) }
    let after = now.iter().map(|p| size(p)).sum();
    // Just one file is called after the recipe. Several have names that tell them apart.
    let label = named(name);
    if let ([one], false) = (&mut now[..], label.is_empty()) {
        let to = one.with_file_name(format!("{} ({label}).{}", stem(src), ext(one)));
        if *one != to { std::fs::rename(&*one, &to).map_err(|e| e.to_string())?; }
        *one = to;
    }
    let made: Res<Vec<PathBuf>> = now.iter().map(|p| st.commit(p)).collect();
    let outputs = made?;
    keep::dates(src, &outputs, ctx.keep);
    let note = if outputs.len() > 1 { format!("{} files", outputs.len()) } else { notes.pop().unwrap_or_default() };
    let shrunk = steps.iter().any(|s| matches!(s, Step::Compress { .. }));
    Ok(Done { outputs, note, before: shrunk.then(|| size(src)), after: shrunk.then_some(after) })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::proc::CANCELLED;
    use std::sync::{atomic::Ordering, Arc, Mutex};

    fn steps(json: &str) -> Vec<Step> { serde_json::from_str(json).unwrap() }
    const SMALL: &str = r#"{"do":"compress","options":{"targetMb":null,"quality":20,"hevc":false,"maxHeight":200,"gpu":false}}"#;

    #[test]
    fn a_recipe_is_checked_before_it_starts() {
        let can = |file: &str, json: &str| check(Path::new(file), &steps(json));
        let to = |t: &str| format!(r#"{{"do":"convert","target":"{t}","quality":80}}"#);
        assert!(can("a.mov", &format!("[{},{SMALL},{{\"do\":\"clean\"}}]", to("mp4"))).is_ok());
        assert!(can("a.mp4", &format!("[{},{SMALL}]", to("mp4"))).is_ok(), "it's an MP4 already");
        assert!(can("a.jpeg", &format!("[{}]", to("jpg"))).is_ok());
        assert!(can("a.docx", &format!("[{},{SMALL}]", to("pdf"))).is_ok());
        for (file, json) in [("a.mp4", format!("[{},{SMALL}]", to("mp3"))), ("a.docx", format!("[{SMALL}]")), ("a.mp3", format!("[{}]", to("png"))), ("a.xyz", format!("[{}]", to("png")))] {
            assert!(can(file, &json).is_err(), "{file} {json}");
        }
        assert!(can("a.jpg", "[]").unwrap_err().contains("no steps"));
        assert!(can("a.jpg", r#"[{"do":"clean"},{"do":"clean"},{"do":"clean"},{"do":"clean"}]"#).unwrap_err().contains("3 steps"));
        assert_eq!(named(" For: Discord?/. "), "For Discord");
    }

    #[test]
    fn steps_follow_one_another_and_only_the_last_file_is_left() {
        let d = tempfile::tempdir().unwrap();
        let src = d.path().join("My photo.png");
        image::RgbImage::from_fn(900, 600, |x, y| image::Rgb([(x * 7 % 256) as u8, (y * 5 % 256) as u8, (x * y % 251) as u8])).save(&src).unwrap();
        let seen: Arc<Mutex<Vec<(f32, String)>>> = Arc::default();
        let (tell, out) = (seen.clone(), d.path().join("out"));
        let ctx = Ctx::new(Arc::default(), move |p, t| tell.lock().unwrap().push((p.expect("the jar always knows how full it is"), t.into())));
        let all = steps(&format!(r#"[{{"do":"convert","target":"tiff","quality":80}},{SMALL},{{"do":"clean"}}]"#));
        let done = run(&src, "For the web", &all, &out, &ctx).unwrap();
        assert_eq!(done.outputs, [out.join("My photo (For the web).jpg")]);
        assert_eq!(std::fs::read_dir(&out).unwrap().count(), 1, "nothing from on the way is left");
        assert_eq!(image::open(&done.outputs[0]).unwrap().height(), 200);
        assert!(done.before > done.after && done.note.contains("smaller"), "{done:?}");
        let seen = seen.lock().unwrap();
        assert!(seen.windows(2).all(|w| w[0].0 <= w[1].0), "it only fills up: {seen:?}");
        assert!(seen.first().unwrap().1.starts_with("Step 1 of 3 · ") && seen.last().unwrap().1.starts_with("Step 3 of 3 · "));

        // Again, and the one that's there stays.
        assert_eq!(run(&src, "For the web", &all, &out, &Ctx::silent()).unwrap().outputs, [out.join("My photo (For the web) (1).jpg")]);
        let nothing = run(&src, "x", &steps(r#"[{"do":"clean"},{"do":"convert","target":"png","quality":80}]"#), &out, &Ctx::silent()).unwrap();
        assert!(nothing.outputs.is_empty() && !nothing.note.is_empty());
    }

    #[test]
    fn a_cancelled_or_failed_recipe_leaves_nothing() {
        let d = tempfile::tempdir().unwrap();
        let src = d.path().join("a.png");
        image::RgbImage::new(400, 300).save(&src).unwrap();
        let (out, cancel) = (d.path().join("out"), Arc::new(std::sync::atomic::AtomicBool::new(false)));
        let stop = cancel.clone();
        // Stopped once the second step has begun.
        let ctx = Ctx::new(cancel, move |_, t| if t.starts_with("Step 2") { stop.store(true, Ordering::Relaxed) });
        let all = steps(&format!(r#"[{{"do":"convert","target":"bmp","quality":80}},{SMALL},{{"do":"clean"}}]"#));
        assert_eq!(run(&src, "x", &all, &out, &ctx).unwrap_err(), CANCELLED);
        assert_eq!(std::fs::read_dir(&out).unwrap().count(), 0);
        std::fs::write(&src, "not a picture").unwrap();
        assert!(run(&src, "x", &all, &out, &Ctx::silent()).is_err());
        assert_eq!(std::fs::read_dir(&out).unwrap().count(), 0);
        assert!(src.exists());
    }
}
