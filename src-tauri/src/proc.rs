//! Running the bundled command-line tools: progress, cancelling and clean-up.

use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Read};
use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

/// Errors are sentences meant for the person using the app.
pub type Res<T = ()> = Result<T, String>;
pub const CANCELLED: &str = "cancelled";
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const BELOW_NORMAL_PRIORITY: u32 = 0x0000_4000;

static TOOLS: OnceLock<PathBuf> = OnceLock::new();

/// Strips the `\\?\` prefix, which ffmpeg and Edge don't understand.
pub fn plain(path: &Path) -> PathBuf {
    let s = path.to_string_lossy();
    match s.strip_prefix(r"\\?\") {
        Some(rest) if !rest.starts_with("UNC") => PathBuf::from(rest),
        _ => path.to_path_buf(),
    }
}

pub fn set_tools_dir(dir: &Path) {
    let _ = TOOLS.set(plain(dir));
}

pub fn tool(name: &str) -> PathBuf {
    TOOLS
        .get_or_init(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("tools"))
        .join(name)
}

pub fn quiet(program: impl AsRef<std::ffi::OsStr>) -> Command {
    let mut c = Command::new(program);
    c.creation_flags(CREATE_NO_WINDOW).stdin(Stdio::null());
    c
}

type Report = Arc<dyn Fn(Option<f32>, &str) + Send + Sync>;

/// What a running job needs: a way to report progress and to learn it was cancelled.
#[derive(Clone)]
pub struct Ctx {
    pub cancel: Arc<AtomicBool>,
    /// What the new files take over from the old ones.
    pub keep: crate::keep::Keep,
    report: Report,
}

impl Ctx {
    pub fn new(cancel: Arc<AtomicBool>, report: impl Fn(Option<f32>, &str) + Send + Sync + 'static) -> Self {
        Self { cancel, keep: Default::default(), report: Arc::new(report) }
    }
    /// For work nobody is watching.
    pub fn quiet() -> Self {
        Self::new(Arc::default(), |_, _| {})
    }
    #[cfg(test)]
    pub fn silent() -> Self {
        Self::new(Arc::default(), |_, _| {})
    }
    pub fn progress(&self, fraction: impl Into<Option<f32>>, text: &str) {
        (self.report)(fraction.into().map(|f| f.clamp(0.0, 1.0)), text)
    }
    pub fn check(&self) -> Res {
        if self.cancel.load(Ordering::Relaxed) { Err(CANCELLED.into()) } else { Ok(()) }
    }
}

/// Runs a tool to completion, feeding each stdout line to `on_line`.
/// On failure the error is the last few lines the tool printed.
/// It gives way to whatever else the PC is doing, so a long job never makes a game or a call stutter.
pub fn run(cmd: &mut Command, ctx: &Ctx, on_line: impl FnMut(&str)) -> Res { run_with(cmd, None, ctx, on_line) }

/// The same, for a tool that's told something through its input.
pub fn run_with(cmd: &mut Command, say: Option<&str>, ctx: &Ctx, mut on_line: impl FnMut(&str)) -> Res {
    ctx.check()?;
    cmd.creation_flags(CREATE_NO_WINDOW | BELOW_NORMAL_PRIORITY);
    if say.is_some() { cmd.stdin(Stdio::piped()); }
    let name = Path::new(cmd.get_program()).file_stem().unwrap_or_default().to_string_lossy().into_owned();
    let mut child = cmd
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Couldn't start {name}: {e}"))?;

    full_speed(child.as_raw_handle());

    // The tool and anything it starts live in one Windows job. Closing it ends them all,
    // which also happens by itself if Decant crashes.
    let mut limits = win32job::ExtendedLimitInfo::new();
    limits.limit_kill_on_job_close();
    let job = win32job::Job::create_with_limit_info(&limits)
        .ok()
        .filter(|j| j.assign_process(child.as_raw_handle() as isize).is_ok());

    let finished = Arc::new(AtomicBool::new(false));
    let watcher = std::thread::spawn({
        let (cancel, finished) = (ctx.cancel.clone(), finished.clone());
        move || {
            while !finished.load(Ordering::Relaxed) && !cancel.load(Ordering::Relaxed) {
                std::thread::sleep(Duration::from_millis(80));
            }
            drop(job);
        }
    });

    // If it stops listening, what it prints says why.
    if let (Some(text), Some(mut input)) = (say, child.stdin.take()) { let _ = std::io::Write::write_all(&mut input, text.as_bytes()); }
    let stderr = child.stderr.take().unwrap();
    let errors = std::thread::spawn(move || {
        let mut tail: VecDeque<String> = VecDeque::new();
        each_line(stderr, |l| {
            if !l.trim().is_empty() {
                tail.push_back(l.trim().to_string());
                if tail.len() > 6 { tail.pop_front(); }
            }
        });
        Vec::from(tail).join("\n")
    });

    each_line(child.stdout.take().unwrap(), |l| on_line(l));
    let status = child.wait();
    finished.store(true, Ordering::Relaxed);
    let _ = watcher.join();
    let tail = errors.join().unwrap_or_default();
    ctx.check()?;
    match status {
        Ok(s) if s.success() => Ok(()),
        _ if tail.is_empty() => Err(format!("{name} stopped unexpectedly.")),
        _ => Err(tail),
    }
}

/// Battery saver, or energy saver on Windows 11.
pub fn saving_power() -> bool {
    use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    let mut s = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut s) }.is_ok() && s.SystemStatusFlag == 1
}

/// Windows slows down tools whose window is minimised or covered, and on laptops moves them to the slowest cores. Somebody
/// who started a job and went to do something else still wants it done. Unless the PC is saving power: then it's Windows' call.
fn full_speed(tool: std::os::windows::io::RawHandle) {
    use windows::Win32::{Foundation::HANDLE, System::Threading::*};
    if saving_power() { return }
    let never = PROCESS_POWER_THROTTLING_STATE { Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION, ControlMask: PROCESS_POWER_THROTTLING_EXECUTION_SPEED, StateMask: 0 };
    let _ = unsafe { SetProcessInformation(HANDLE(tool), ProcessPowerThrottling, std::ptr::from_ref(&never).cast(), size_of_val(&never) as u32) };
}

/// Lines may end in \r (progress bars) and may not be valid UTF-8.
fn each_line(stream: impl Read, mut f: impl FnMut(&str)) {
    let mut reader = BufReader::new(stream);
    let mut buf = Vec::new();
    while matches!(reader.read_until(b'\n', &mut buf), Ok(n) if n > 0) {
        for part in String::from_utf8_lossy(&buf).split(['\r', '\n']).filter(|p| !p.is_empty()) {
            f(part);
        }
        buf.clear();
    }
}

/// A hidden folder beside the destination. Work happens there and finished files are moved
/// out, so a cancelled or failed job never leaves something that looks complete.
pub struct Staging {
    out: PathBuf,
    dir: tempfile::TempDir,
}

static COMMIT: Mutex<()> = Mutex::new(());

impl Staging {
    pub fn new(out: &Path) -> Res<Self> {
        let blocked = |e: std::io::Error| format!("Can't save to {}: {e}", out.display());
        std::fs::create_dir_all(out).map_err(blocked)?;
        let dir = tempfile::Builder::new().prefix(".decant-").tempdir_in(out).map_err(blocked)?;
        Ok(Self { out: out.to_path_buf(), dir })
    }
    pub fn path(&self, name: impl AsRef<Path>) -> PathBuf {
        self.dir.path().join(name)
    }
    pub fn dir(&self) -> &Path {
        self.dir.path()
    }
    /// Moves a finished file out, never replacing one that's already there.
    pub fn commit(&self, staged: &Path) -> Res<PathBuf> {
        let _one_at_a_time = COMMIT.lock().unwrap();
        let target = unique(&self.out.join(staged.file_name().unwrap()));
        std::fs::rename(staged, &target).map_err(|e| format!("Couldn't save {}: {e}", target.display()))?;
        Ok(target)
    }
}

pub fn unique(path: &Path) -> PathBuf {
    if !path.exists() {
        return path.to_path_buf();
    }
    let ext = path.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    (1..)
        .map(|n| path.with_file_name(format!("{} ({n}){ext}", stem(path))))
        .find(|p| !p.exists())
        .unwrap()
}

pub fn stem(path: &Path) -> String {
    path.file_stem().unwrap_or_default().to_string_lossy().into_owned()
}

pub fn ext(path: &Path) -> String {
    path.extension().unwrap_or_default().to_string_lossy().to_lowercase()
}
