//! Looks for the colours of a video, as tables (.cube files): four of Decant's own, and any that somebody has. ffmpeg puts them on.
//! Decant's own are sums, worked out when they're needed. They're free for anybody to use for anything (CC0).

use crate::proc::{ext, Res};
use std::fmt::Write;
use std::path::{Path, PathBuf};

/// Steps of each colour in the tables made here. ffmpeg works out what's between.
const N: usize = 33;
/// The most somebody's file may weigh. The largest tables have 129 steps, at about thirty letters for each colour.
const MOST: u64 = 80 << 20;

/// What each of Decant's own does. `low` and `high` tint the dark and the bright parts.
struct Film { id: &'static str, title: &'static str, black: f32, white: f32, curve: f32, colour: f32, low: [f32; 3], high: [f32; 3] }
const FILMS: [Film; 4] = [
    Film { id: "warm", title: "Warm Film", black: 0.02, white: 0.985, curve: 0.3, colour: 0.96, low: [0.018, 0.004, -0.006], high: [0.045, 0.012, -0.06] },
    Film { id: "cool", title: "Cool Cinema", black: 0.012, white: 0.98, curve: 0.38, colour: 0.9, low: [-0.03, 0.006, 0.045], high: [0.012, 0.004, -0.012] },
    Film { id: "crisp", title: "Crisp Contrast", black: 0.0, white: 1.0, curve: 0.62, colour: 1.1, low: [0.0; 3], high: [0.0; 3] },
    Film { id: "fade", title: "Fade Matte", black: 0.085, white: 0.93, curve: 0.12, colour: 0.82, low: [0.004, 0.004, 0.014], high: [0.012, 0.006, -0.01] },
];
impl Film {
    fn turn(&self, rgb: [f32; 3]) -> [f32; 3] {
        let light = |c: [f32; 3]| 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
        // An S: dark gets darker and bright gets brighter, and the ends stay where they are.
        let toned = rgb.map(|v| { let s = v * v * (3.0 - 2.0 * v); self.black + (self.white - self.black) * (v + (s - v) * self.curve) });
        let y = light(toned);
        let (dark, bright) = ((1.0 - y) * (1.0 - y), y * y);
        // No tint at the very ends, or black and white would have a colour.
        let middle = (4.0 * y * (1.0 - y)).clamp(0.0, 1.0).sqrt();
        [0, 1, 2].map(|i| (y + (toned[i] - y) * self.colour + (self.low[i] * dark + self.high[i] * bright) * middle).clamp(0.0, 1.0))
    }
}

/// A table of colours: for each step of red, green and blue, what it becomes. Red changes quickest.
#[derive(Debug)]
pub struct Table { n: usize, low: [f32; 3], high: [f32; 3], all: Vec<[f32; 3]> }
impl Table {
    fn made(f: impl Fn([f32; 3]) -> [f32; 3]) -> Self {
        let at = |i: usize| i as f32 / (N - 1) as f32;
        Table { n: N, low: [0.0; 3], high: [1.0; 3], all: (0..N * N * N).map(|i| f([at(i % N), at(i / N % N), at(i / N / N)])).collect() }
    }
    /// Reads a .cube file. Only what the format has is allowed in it, and every colour has to be there.
    fn read(text: &str) -> Res<Self> {
        const ODD: &str = "This isn't a LUT that Decant can read. It needs a 3D .cube file.";
        let (mut n, mut low, mut high, mut all) = (0usize, [0.0f32; 3], [1.0f32; 3], vec![]);
        let three = |it: &mut dyn Iterator<Item = &str>| -> Option<[f32; 3]> {
            let mut v = [0.0; 3];
            for c in &mut v { *c = it.next()?.parse::<f32>().ok().filter(|v| v.is_finite() && v.abs() < 1000.0)?; }
            it.next().is_none().then_some(v)
        };
        for line in text.trim_start_matches('\u{feff}').lines().map(str::trim) {
            if line.is_empty() || line.starts_with('#') { continue }
            let mut words = line.split_whitespace();
            let known = match words.next().unwrap_or_default() {
                "TITLE" => true,
                "LUT_3D_SIZE" => { n = words.next().and_then(|v| v.parse().ok()).filter(|v| (2..=129).contains(v)).ok_or(ODD)?; all.is_empty() }
                "DOMAIN_MIN" => three(&mut words).map(|v| low = v).is_some(),
                "DOMAIN_MAX" => three(&mut words).map(|v| high = v).is_some(),
                "LUT_3D_INPUT_RANGE" => match [words.next(), words.next()].map(|w| w.and_then(|v| v.parse::<f32>().ok()).filter(|v| v.is_finite())) { [Some(a), Some(b)] => { (low, high) = ([a; 3], [b; 3]); true } _ => false },
                _ => match three(&mut line.split_whitespace()) { Some(v) if n > 0 && all.len() < n * n * n => { all.push(v); true } _ => false },
            };
            if !known { return Err(ODD.into()) }
        }
        if n == 0 || all.len() != n * n * n || (0..3).any(|i| high[i] - low[i] < 1e-3) { return Err(ODD.into()) }
        Ok(Table { n, low, high, all })
    }
    fn write(&self, title: &str) -> String {
        let mut out = format!("TITLE \"{title}\"\nLUT_3D_SIZE {}\n", self.n);
        let line = |v: [f32; 3]| format!("{:.6} {:.6} {:.6}\n", v[0], v[1], v[2]);
        if self.low != [0.0; 3] || self.high != [1.0; 3] { let _ = write!(out, "DOMAIN_MIN {}DOMAIN_MAX {}", line(self.low), line(self.high)); }
        for v in &self.all { out += &line(*v); }
        out
    }
    /// What a colour becomes, worked out between the eight nearest.
    fn at(&self, rgb: [f32; 3]) -> [f32; 3] {
        let p = [0, 1, 2].map(|i| ((rgb[i] - self.low[i]) / (self.high[i] - self.low[i])).clamp(0.0, 1.0) * (self.n - 1) as f32);
        let (a, f) = (p.map(|v| (v as usize).min(self.n - 2)), [0, 1, 2].map(|i| p[i] - (p[i] as usize).min(self.n - 2) as f32));
        let mut out = [0.0; 3];
        for corner in 0..8usize {
            let on = [corner & 1, corner >> 1 & 1, corner >> 2];
            let k: f32 = (0..3).map(|i| if on[i] == 1 { f[i] } else { 1.0 - f[i] }).product();
            let c = self.all[a[0] + on[0] + (a[1] + on[1] + (a[2] + on[2]) * self.n) * self.n];
            for i in 0..3 { out[i] += c[i] * k; }
        }
        out
    }
}

/// One of Decant's own by its name, or a file.
fn table(which: &str) -> Res<(Table, String)> {
    if let Some(f) = FILMS.iter().find(|f| f.id == which) { return Ok((Table::made(|c| f.turn(c)), f.title.into())) }
    let p = Path::new(which);
    if ext(p) != "cube" || !p.is_absolute() { return Err("Choose a .cube file.".into()) }
    if std::fs::metadata(p).map_err(|_| "The LUT this video uses was moved or deleted. Choose it again under Colour.")?.len() > MOST { return Err("This LUT is too large. Use one with 129 steps at most.".into()) }
    let text = std::fs::read(p).map_err(|e| e.to_string())?;
    Ok((Table::read(&String::from_utf8_lossy(&text))?, "LUT".into()))
}
/// Writes it into a folder, for ffmpeg. Somebody's own is written anew, so nothing but numbers from it gets any further.
pub fn file(which: &str, dir: &Path) -> Res<PathBuf> {
    let (t, title) = table(which)?;
    let to = dir.join("colours.cube");
    std::fs::write(&to, t.write(&title)).map_err(|e| e.to_string())?;
    Ok(to)
}
/// For showing it while somebody edits: 33 steps, three bytes for each colour.
pub fn bytes(which: &str) -> Res<Vec<u8>> {
    let (t, _) = table(which)?;
    Ok(Table::made(|c| t.at(c)).all.iter().flatten().map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8).collect())
}
/// The part of an ffmpeg graph that puts it on. `hd` is how the picture's colours are measured.
pub fn filter(file: &Path, hd: bool) -> String {
    let m = if hd { "bt709" } else { "bt601" };
    format!("scale=in_color_matrix={m},format=gbrp,lut3d=file={}:interp=tetrahedral,scale=out_color_matrix={m}:out_range=tv,format=yuv420p", crate::edit::quoted(file))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::proc::{quiet, tool};

    #[test]
    fn decants_own_are_proper_tables_that_keep_greys_calm_and_never_turn_back() {
        for f in &FILMS {
            let (t, title) = table(f.id).unwrap();
            let text = t.write(&title);
            let mut lines = text.lines();
            assert_eq!(lines.next().unwrap(), format!("TITLE \"{title}\""));
            assert_eq!(lines.next().unwrap(), "LUT_3D_SIZE 33");
            let rows: Vec<Vec<f32>> = lines.map(|l| l.split(' ').map(|v| v.parse().unwrap()).collect()).collect();
            assert_eq!(rows.len(), 33 * 33 * 33, "{}", f.id);
            assert!(rows.iter().all(|r| r.len() == 3 && r.iter().all(|v| (0.0..=1.0).contains(v))), "{}", f.id);
            // Along the greys it only gets brighter, or a sky would show rings.
            let greys: Vec<[f32; 3]> = (0..33).map(|i| t.at([i as f32 / 32.0; 3])).collect();
            assert!(greys.windows(2).all(|w| (0..3).all(|c| w[1][c] >= w[0][c] - 1e-4)), "{}", f.id);
            for end in [greys[0], greys[32]] { assert!(end.iter().all(|v| (v - end[0]).abs() < 0.03), "{}: black and white have no colour: {end:?}", f.id); }
            assert!(t.at([0.5, 0.4, 0.3]) != [0.5, 0.4, 0.3], "{} does something", f.id);
        }
        let middle = |id: &str| table(id).unwrap().0.at([0.6; 3]);
        assert!(middle("warm")[0] > middle("warm")[2] + 0.02 && table("cool").unwrap().0.at([0.25; 3])[2] > table("cool").unwrap().0.at([0.25; 3])[0] + 0.02);
        assert!(table("fade").unwrap().0.at([0.0; 3])[0] > 0.06);
    }
    #[test]
    fn somebodys_own_is_read_or_turned_away() {
        let plain = "\u{feff}# a comment\r\nTITLE \"It's; [mine], isn't it\"\r\nLUT_3D_SIZE 2\r\n0 0 0\r\n1 0 0\r\n0 1 0\r\n1 1 0\r\n0 0 1\r\n1 0 1\r\n0 1 1\r\n1 1 1\r\n";
        let t = Table::read(plain).unwrap();
        assert!(t.at([0.25, 0.5, 0.75]).iter().zip([0.25, 0.5, 0.75]).all(|(a, b)| (a - b).abs() < 1e-5));
        assert_eq!(Table::read(&t.write("x")).unwrap().all, t.all);
        // A table for a wider range only uses the middle of it.
        let wide = Table::read(&plain.replace("TITLE", "DOMAIN_MIN -1 -1 -1\nDOMAIN_MAX 1 1 1\nTITLE")).unwrap();
        assert!((wide.at([0.0; 3])[0] - 0.5).abs() < 1e-5 && wide.write("x").contains("DOMAIN_MIN -1.000000"));
        for bad in ["", "LUT_3D_SIZE 2\n0 0 0\n", "LUT_1D_SIZE 2\n0 0 0\n1 1 1\n", "LUT_3D_SIZE 400\n", "<script>", &plain.replace("1 1 1", "1 1 nan"), &plain.replace("1 1 1", "1 1"), &plain.replace("1 1 1", "1 1 1\n2 2 2"), &plain.replace("1 1 1", "1 1 1; rm")] {
            assert!(Table::read(bad).is_err(), "{bad}");
        }
        assert!(table("nowhere").is_err() && table("a.cube").is_err() && table(r"C:\nowhere\a.cube").unwrap_err().contains("moved or deleted"));
        assert_eq!(bytes("crisp").unwrap().len(), 33 * 33 * 33 * 3);
    }
    /// The folder a video is saved in can have any name, and ffmpeg's own language uses half of these letters.
    #[test]
    fn ffmpeg_finds_the_table_whatever_its_folder_is_called() {
        let d = tempfile::tempdir().unwrap();
        let odd = d.path().join("a, b; [c] it's 100% é=x");
        std::fs::create_dir(&odd).unwrap();
        let f = file("warm", &odd).unwrap();
        let line = filter(&f, true);
        assert!(line.contains(r"a\, b\; \[c\] it\\\'s"), "{line}");
        let grey = |vf: &str| {
            let graph = odd.join("graph.txt");
            std::fs::write(&graph, format!("color=0x999999:s=64x64:d=0.1,format=yuv420p,{vf},format=rgb24[v]")).unwrap();
            let o = quiet(tool("ffmpeg.exe")).args(["-v", "error", "-/filter_complex"]).arg(&graph).args("-map [v] -frames:v 1 -f rawvideo -".split(' ')).output().unwrap();
            assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
            [o.stdout[0], o.stdout[1], o.stdout[2]]
        };
        let (was, now, want) = (grey("null"), grey(&line), table("warm").unwrap().0.at([0.6; 3]));
        assert!(was[0].abs_diff(was[2]) < 3 && now[0] > now[2] + 5, "{was:?} {now:?}");
        assert!((0..3).all(|i| (f32::from(now[i]) - want[i] * 255.0).abs() < 4.0), "{now:?} {want:?}");
    }
}
