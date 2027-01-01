//! The large tools only some people need. The usual installer brings them all. The slim one leaves these out, and each is fetched
//! the first time it's needed: the same file the usual installer has in it, checked against the same sum.

use crate::net;
use crate::proc::{plain, tool, Ctx, Res};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

/// Sources and sums are the same as in scripts/fetch-tools.ps1, and there's a test that they stay so.
pub struct Extra { pub id: &'static str, exe: &'static str, pub files: &'static [&'static str], pub url: &'static str, pub size: u64, pub sha256: &'static str, label: &'static str }
pub const PANDOC: Extra = Extra {
    id: "documents", exe: "pandoc.exe", files: &["pandoc.exe"], size: 46_261_717, sha256: "e2a4ef90759932b574f4e4afcf624b7f8b9b14cbba8744e86266a9096d351247",
    url: "https://github.com/jgm/pandoc/releases/download/3.15/pandoc-3.15-windows-x86_64.zip", label: "Downloading the document converter (one time)",
};
pub const WHISPER: Extra = Extra {
    id: "speech", exe: "whisper-cli.exe", size: 8_194_445, sha256: "49dcc16de826f20bd53d44f947a1ae49dfa81f86cad67a64d80820cb192d674a",
    files: &["whisper-cli.exe", "whisper.dll", "ggml.dll", "ggml-base.dll", "ggml-cpu-x64.dll", "ggml-cpu-sse42.dll", "ggml-cpu-sandybridge.dll", "ggml-cpu-haswell.dll", "ggml-cpu-skylakex.dll", "ggml-cpu-cannonlake.dll", "ggml-cpu-cascadelake.dll", "ggml-cpu-icelake.dll", "ggml-cpu-alderlake.dll"],
    url: "https://github.com/ggml-org/whisper.cpp/releases/download/v1.9.2/whisper-bin-x64.zip", label: "Downloading the speech tool (one time)",
};
pub const DENO: Extra = Extra {
    id: "downloads", exe: "deno.exe", files: &["deno.exe"], size: 44_231_544, sha256: "a450f28de01bcad49005eb4a1963883e871c19a0a1f642292882e5d079f3482d",
    url: "https://github.com/denoland/deno/releases/download/v2.9.10/deno-x86_64-pc-windows-msvc.zip", label: "Downloading a part for video sites (one time)",
};
const ALL: [&Extra; 3] = [&PANDOC, &WHISPER, &DENO];
/// Microsoft's runtime comes with Decant and lies beside its own tools. A program only looks for it in its own folder.
const RUNTIME: [&str; 3] = ["msvcp140.dll", "vcruntime140.dll", "vcruntime140_1.dll"];

static HOME: OnceLock<PathBuf> = OnceLock::new();
pub fn set_home(dir: PathBuf) { let _ = HOME.set(plain(&dir)); }

impl Extra {
    /// Beside Decant, or fetched earlier. Another version has another sum, and so another folder.
    fn there(&self, home: Option<&Path>) -> Option<PathBuf> {
        Some(tool(self.exe)).into_iter().chain(home.map(|h| self.folder(h).join(self.exe))).find(|p| p.is_file())
    }
    fn folder(&self, home: &Path) -> PathBuf { home.join(format!("{}-{}", self.id, &self.sha256[..8])) }
    /// Where it is. Fetched first if it's nowhere, which shows as part of the job and can be cancelled like one.
    pub fn get(&self, ctx: &Ctx) -> Res<PathBuf> {
        if let Some(p) = self.there(HOME.get().map(PathBuf::as_path)) { return Ok(p) }
        let home = HOME.get().ok_or_else(|| format!("{} is missing. Install Decant again.", self.exe))?;
        // Two files started together shouldn't both fetch it.
        static ONE: Mutex<()> = Mutex::new(());
        let _one = ONE.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(p) = self.there(Some(home)) { return Ok(p) }
        ctx.check()?;
        let zip = home.join(format!("{}.zip", self.id));
        net::file(self.url, self.size, self.sha256, &zip, ctx, self.label)?;
        let made = self.unpack(&zip, home);
        let _ = std::fs::remove_file(&zip);
        made.map_err(|e| format!("Couldn't unpack {}: {e}", self.exe))
    }
    /// Only the files it needs, by name, wherever in the archive they are. The folder appears once it's complete.
    fn unpack(&self, zip: &Path, home: &Path) -> std::io::Result<PathBuf> {
        let mut all = zip::ZipArchive::new(std::fs::File::open(zip)?)?;
        let new = tempfile::Builder::new().prefix("new-").tempdir_in(home)?;
        for name in self.files {
            let at = (0..all.len()).find(|i| all.by_index(*i).is_ok_and(|f| f.is_file() && f.name().is_ok_and(|n| n.rsplit(['/', '\\']).next() == Some(name))));
            let mut from = all.by_index(at.ok_or_else(|| std::io::Error::other(format!("no {name} in it")))?)?;
            std::io::copy(&mut from, &mut std::fs::File::create(new.path().join(name))?)?;
        }
        for dll in RUNTIME { if tool(dll).is_file() { std::fs::copy(tool(dll), new.path().join(dll))?; } }
        let to = self.folder(home);
        let _ = std::fs::remove_dir_all(&to);
        // A virus scanner likes to look at a new program first.
        let from = new.keep();
        crate::rename::patient(|| std::fs::rename(&from, &to)).inspect_err(|_| { let _ = std::fs::remove_dir_all(&from); })?;
        Ok(to.join(self.exe))
    }
}

/// What still has to be fetched, and how large each is, so the page can say so beforehand. Nothing with the usual installer.
#[derive(Serialize)]
pub struct Missing { id: &'static str, mb: u64 }
pub fn missing() -> Vec<Missing> {
    ALL.iter().filter(|e| e.there(HOME.get().map(PathBuf::as_path)).is_none()).map(|e| Missing { id: e.id, mb: (e.size + 500_000) / 1_000_000 }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn they_are_the_ones_the_installer_has() {
        let script = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../scripts/fetch-tools.ps1")).unwrap();
        for e in ALL {
            for what in [e.url, e.sha256] { assert!(script.contains(what), "{} differs from fetch-tools.ps1: {what}", e.exe); }
            for f in e.files { assert!(script.contains(&format!("'{f}'")), "{f}"); }
        }
    }

    #[test]
    fn only_what_is_needed_comes_out_of_the_archive() {
        let d = tempfile::tempdir().unwrap();
        let e = Extra { id: "test", exe: "decant-test-tool.exe", files: &["decant-test-tool.exe", "part.dll"], url: "", size: 1, sha256: "0123456789abcdef", label: "" };
        let pack = |names: &[&str]| {
            let at = d.path().join("a.zip");
            let mut z = zip::ZipWriter::new(std::fs::File::create(&at).unwrap());
            for n in names { z.start_file(*n, zip::write::SimpleFileOptions::default()).unwrap(); z.write_all(n.as_bytes()).unwrap(); }
            z.finish().unwrap();
            at
        };
        assert!(e.there(Some(d.path())).is_none());
        assert!(e.unpack(&pack(&["tool-1.0/decant-test-tool.exe"]), d.path()).is_err());
        assert!(e.there(Some(d.path())).is_none(), "half of it is none of it");
        let got = e.unpack(&pack(&["tool-1.0/bin/part.dll", "tool-1.0/decant-test-tool.exe", "../../outside.exe", "README.md"]), d.path()).unwrap();
        assert_eq!(e.there(Some(d.path())), Some(got.clone()));
        assert_eq!(std::fs::read_to_string(&got).unwrap(), "tool-1.0/decant-test-tool.exe");
        let inside = std::fs::read_dir(got.parent().unwrap()).unwrap().flatten().map(|f| f.file_name().into_string().unwrap()).filter(|n| !RUNTIME.contains(&n.as_str())).count();
        assert_eq!(inside, 2);
        assert_eq!(std::fs::read_dir(d.path()).unwrap().flatten().filter(|f| f.path().is_dir()).count(), 1, "nothing half-finished is left");
    }

    #[test]
    fn whatever_is_bundled_is_used() {
        for e in ALL.iter().filter(|e| tool(e.exe).is_file()) { assert_eq!(e.get(&Ctx::silent()).unwrap(), tool(e.exe)); }
    }
    /// Fetches from the internet, so it only runs when asked.
    #[test]
    #[ignore]
    fn a_missing_tool_is_fetched_and_runs() {
        let d = tempfile::tempdir().unwrap();
        let zip = d.path().join("w.zip");
        net::file(WHISPER.url, WHISPER.size, WHISPER.sha256, &zip, &Ctx::silent(), "").unwrap();
        assert_eq!(std::fs::metadata(&zip).unwrap().len(), WHISPER.size);
        let exe = WHISPER.unpack(&zip, d.path()).unwrap();
        assert!(crate::proc::quiet(exe).arg("--help").status().unwrap().success());
    }
}
