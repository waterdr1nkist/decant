//! Translates captions and text on this PC, with one small model for each pair of languages (OPUS-MT, from the University of Helsinki).
//!
//! The models know one sentence at a time. Captions cut sentences up, so those are put together first, translated, and dealt out again over the same
//! captions. When each one shows, and its number, are never touched: everything but the words goes into the new file as it came.

use crate::addons;
use crate::ort::{Place, Session, Tensor, ODD};
use crate::proc::{ext, stem, Ctx, Gate, Res, Staging};
use serde::Deserialize;
use std::collections::HashMap;
use std::ops::Range;
use std::path::{Path, PathBuf};

/// The languages that English can be turned into, by their short code, and the add-on for each.
pub const PAIRS: &[(&str, &str)] = &[("es", "translate-en-es"), ("fr", "translate-en-fr"), ("de", "translate-en-de")];
/// Files it can read.
pub const KINDS: &[&str] = &["srt", "vtt", "txt"];
/// Each holds a few hundred MB while it works.
static ONE: Gate = Gate::new(1);

// ---------------------------------------------------------------- pieces of words

const SPACE: char = '\u{2581}';
/// Turns text into the numbers of pieces of words, and back. It reads the list that comes with the model.
struct Pieces { ids: HashMap<String, (i64, f32)>, names: Vec<String>, longest: usize, unknown: i64, worst: f32, end: i64, start: i64 }
impl Pieces {
    fn read(json: &[u8]) -> Res<Self> {
        #[derive(Deserialize)]
        struct File { model: Model }
        #[derive(Deserialize)]
        struct Model { vocab: Vec<(String, f32)> }
        let m = serde_json::from_slice::<File>(json).map_err(|_| ODD)?.model;
        let names: Vec<String> = m.vocab.iter().map(|v| v.0.clone()).collect();
        let find = |n: &str| names.iter().position(|x| x == n).map(|i| i as i64).ok_or(ODD);
        // The file says which one is unknown, too, but it's wrong about that: it means the comma.
        let (end, start, unknown) = (find("</s>")?, find("<pad>")?, find("<unk>")?);
        let longest = names.iter().map(|n| n.chars().count()).max().unwrap_or(1);
        // Words that are only there to steer the model can't be written by somebody.
        let ids = m.vocab.iter().enumerate().filter(|(i, v)| ![end, start, unknown].contains(&(*i as i64)) && !v.0.is_empty()).map(|(i, v)| (v.0.clone(), (i as i64, v.1))).collect();
        Ok(Pieces { ids, longest, unknown, worst: m.vocab.iter().map(|v| v.1).fold(0.0, f32::min) - 10.0, end, start, names })
    }
    /// The likeliest way to put a text together from the pieces there are, with the sign for its end.
    fn encode(&self, text: &str) -> Vec<i64> {
        let mut out = vec![];
        for word in text.split_whitespace() {
            let word: Vec<char> = std::iter::once(SPACE).chain(word.chars()).collect();
            // The best way to get as far as each letter: how good it is, where its last piece starts, and which that is.
            let mut best = vec![(f32::MIN, 0usize, 0i64); word.len() + 1];
            best[0].0 = 0.0;
            for from in 0..word.len() {
                let mut piece = String::new();
                for to in from + 1..=word.len().min(from + self.longest) {
                    piece.push(word[to - 1]);
                    let known = self.ids.get(&piece).copied();
                    let Some((id, score)) = known.or((to == from + 1).then_some((self.unknown, self.worst))) else { continue };
                    if best[from].0 + score > best[to].0 { best[to] = (best[from].0 + score, from, id); }
                }
            }
            let (mut at, mut ids) = (word.len(), vec![]);
            while at > 0 { ids.push(best[at].2); at = best[at].1; }
            out.extend(ids.into_iter().rev());
        }
        out.push(self.end);
        out
    }
    fn decode(&self, ids: &[i64]) -> String {
        let all: String = ids.iter().filter(|i| ![self.end, self.start, self.unknown].contains(i)).filter_map(|i| self.names.get(usize::try_from(*i).ok()?)).map(String::as_str).collect();
        all.replace(SPACE, " ").split_whitespace().collect::<Vec<_>>().join(" ")
    }
}

// ---------------------------------------------------------------- the model

/// How many ways of putting a sentence are followed at the same time.
const WAYS: usize = 4;
const LAYERS: usize = 6;
/// The most pieces one sentence may have. Longer ones are cut up.
const LONG: usize = 180;
struct Mind { pieces: Pieces, reads: Session, writes: Session, went: HashMap<String, String> }

/// Copies some rows of a tensor whose first side is how many there are.
fn rows(t: &Tensor, which: &[usize]) -> Res<Tensor> {
    let Tensor::Float(v, shape) = t else { return Err(ODD.into()) };
    let each = v.len() / (*shape.first().ok_or(ODD)?).max(1) as usize;
    let mut out = Vec::with_capacity(each * which.len());
    for w in which { out.extend_from_slice(v.get(w * each..(w + 1) * each).ok_or(ODD)?); }
    Ok(Tensor::Float(out, std::iter::once(which.len() as i64).chain(shape[1..].iter().copied()).collect()))
}
/// How likely each piece is to come next, as logarithms. Writing nothing isn't allowed.
fn odds(said: &[f32], never: usize) -> Vec<f32> {
    let top = said.iter().enumerate().filter(|(i, _)| *i != never).fold(f32::MIN, |m, (_, v)| m.max(*v));
    let all = said.iter().enumerate().filter(|(i, _)| *i != never).map(|(_, v)| (v - top).exp()).sum::<f32>().ln() + top;
    said.iter().enumerate().map(|(i, v)| if i == never { f32::NEG_INFINITY } else { v - all }).collect()
}
/// One way of putting it so far, and how likely it is.
#[derive(Clone, Debug, PartialEq)]
struct Way { ids: Vec<i64>, score: f32 }
/// Picks the best ways to go on. `after` has the odds for each way there is. What's finished goes to `done`, and back comes what isn't, with which way each came from.
fn go_on(ways: &[Way], after: &[Vec<f32>], end: i64, done: &mut Vec<Way>) -> Vec<(usize, Way)> {
    let mut best: Vec<(usize, usize, f32)> = vec![];
    for (w, odds) in after.iter().enumerate() {
        for (id, o) in odds.iter().enumerate() {
            let score = ways[w].score + o;
            if !score.is_finite() || (best.len() == WAYS * 2 && score <= best[WAYS * 2 - 1].2) { continue }
            let at = best.partition_point(|b| b.2 >= score);
            best.insert(at, (w, id, score));
            best.truncate(WAYS * 2);
        }
    }
    let mut on = vec![];
    for (rank, (w, id, score)) in best.into_iter().enumerate() {
        let ids: Vec<i64> = ways[w].ids.iter().copied().chain([id as i64]).collect();
        if id as i64 == end { if rank < WAYS { done.push(Way { score: score / ids.len() as f32, ids }); } } else if on.len() < WAYS { on.push((w, Way { ids, score })); }
    }
    on
}

impl Mind {
    fn open(id: &str) -> Res<Self> {
        let pieces = Pieces::read(&std::fs::read(addons::beside(id, "tokenizer.json")).map_err(|e| e.to_string())?)?;
        Ok(Mind { pieces, reads: Session::open(&addons::file(id), Place::Cores)?, writes: Session::open(&addons::beside(id, "decoder_model_merged_quantized.onnx"), Place::Cores)?, went: HashMap::new() })
    }
    /// One sentence, or a part of one.
    fn say(&mut self, text: &str, ctx: &Ctx) -> Res<String> {
        if let Some(had) = self.went.get(text) { return Ok(had.clone()) }
        let ids = self.pieces.encode(text);
        // In captions the same few words come back all the time.
        let said = if ids.len() > LONG { halves(text).map_or(Ok(text.to_string()), |(a, b)| Ok::<_, String>(format!("{} {}", self.say(a, ctx)?, self.say(b, ctx)?)))? } else { let out = self.write(ids, ctx)?; self.pieces.decode(&out) };
        // A model that's lost for words leaves them as they were.
        let said = if said.is_empty() { text.to_string() } else { said };
        self.went.insert(text.to_string(), said.clone());
        Ok(said)
    }
    fn write(&mut self, ids: Vec<i64>, ctx: &Ctx) -> Res<Vec<i64>> {
        let n = ids.len() as i64;
        let most = ids.len() * 2 + 20;
        let (end, start) = (self.pieces.end, self.pieces.start);
        let seen = |ways: usize| Tensor::Int(vec![1; n as usize * ways], vec![ways as i64, n]);
        let read = self.reads.run(&[("input_ids", &Tensor::Int(ids, vec![1, n])), ("attention_mask", &seen(1))], &["last_hidden_state"])?.remove(0);
        // What the model remembers of what it wrote, and of what it read. The second stays as it is after the first step.
        let name = |from: &str, whose: &str| (0..LAYERS).flat_map(|l| ["key", "value"].map(|k| format!("{from}.{l}.{whose}.{k}"))).collect::<Vec<_>>();
        let (past_own, past_read) = (name("past_key_values", "decoder"), name("past_key_values", "encoder"));
        let (now_own, now_read) = (name("present", "decoder"), name("present", "encoder"));
        let none = || (0..LAYERS * 2).map(|_| Tensor::Float(vec![], vec![1, 8, 0, 64])).collect::<Vec<_>>();
        let (mut own, mut from) = (none(), none());
        let (mut ways, mut done) = (vec![Way { ids: vec![], score: 0.0 }], vec![]);
        let mut hidden = read.clone();
        for step in 0..most {
            ctx.check()?;
            let last = Tensor::Int(ways.iter().map(|w| w.ids.last().copied().unwrap_or(start)).collect(), vec![ways.len() as i64, 1]);
            let (mask, later) = (seen(ways.len()), Tensor::Yes(step > 0));
            let mut give: Vec<(&str, &Tensor)> = vec![("encoder_attention_mask", &mask), ("input_ids", &last), ("encoder_hidden_states", &hidden), ("use_cache_branch", &later)];
            for i in 0..LAYERS * 2 { give.push((&past_own[i], &own[i])); give.push((&past_read[i], &from[i])); }
            let want: Vec<&str> = std::iter::once("logits").chain(now_own.iter().map(String::as_str)).chain(now_read.iter().filter(|_| step == 0).map(String::as_str)).collect();
            let mut got = self.writes.run(&give, &want)?;
            if step == 0 { from = got.split_off(1 + LAYERS * 2); }
            own = got.split_off(1);
            let said = got.remove(0).floats()?;
            let each = said.len() / ways.len();
            if each != self.pieces.names.len() || said.iter().any(|v| v.is_nan()) { return Err(ODD.into()) }
            let after: Vec<Vec<f32>> = said.chunks(each).map(|s| odds(s, start as usize)).collect();
            let on = go_on(&ways, &after, end, &mut done);
            done.sort_by(|a, b| b.score.total_cmp(&a.score));
            done.truncate(WAYS);
            // Nothing that's still being written can get better than what's finished.
            let hope = on.first().map_or(f32::MIN, |(_, w)| w.score / most as f32);
            if on.is_empty() || (done.len() == WAYS && done[WAYS - 1].score >= hope) { break }
            let came: Vec<usize> = on.iter().map(|o| o.0).collect();
            own = own.iter().map(|t| rows(t, &came)).collect::<Res<_>>()?;
            if came.len() != ways.len() { from = from.iter().map(|t| rows(t, &vec![0; came.len()])).collect::<Res<_>>()?; hidden = rows(&read, &vec![0; came.len()])?; }
            ways = on.into_iter().map(|o| o.1).collect();
        }
        Ok(done.into_iter().next().or_else(|| ways.into_iter().next()).map(|w| w.ids).unwrap_or_default())
    }
}
/// Cuts a sentence that's too long near its middle, after a comma if there is one.
fn halves(text: &str) -> Option<(&str, &str)> {
    let mid = text.len() / 2;
    let gaps = |after: &str| text.match_indices(' ').map(|g| g.0).filter(|g| text[..*g].ends_with(|c| after.is_empty() || after.contains(c))).min_by_key(|g| g.abs_diff(mid));
    let at = gaps(",;:").filter(|g| g.abs_diff(mid) < text.len() / 3).or_else(|| gaps(""))?;
    Some((text[..at].trim(), text[at..].trim())).filter(|(a, b)| !a.is_empty() && !b.is_empty())
}

// ---------------------------------------------------------------- sentences

/// The signs the models were taught with, for the ones that word processors like better.
fn plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\u{2018}' | '\u{2019}' | '\u{201a}' | '\u{201b}' | '\u{2032}' => out.push('\''),
            '\u{201c}' | '\u{201d}' | '\u{201e}' | '\u{201f}' | '\u{2033}' | '\u{ab}' | '\u{bb}' => out.push('"'),
            '\u{2026}' => out.push_str("..."),
            '\u{2013}' | '\u{2014}' | '\u{2212}' => out.push('-'),
            '\u{a0}' | '\u{2007}' | '\u{202f}' => out.push(' '),
            '\u{ff01}'..='\u{ff5e}' => out.push(char::from_u32(c as u32 - 0xfee0).unwrap_or(c)),
            '\u{200b}'..='\u{200f}' | '\u{feff}' | '\u{ad}' => {}
            c => out.push(c),
        }
    }
    out
}
/// Ends with a dot that doesn't end a sentence.
const SHORT: &[&str] = &["mr", "mrs", "ms", "dr", "prof", "st", "sr", "jr", "vs", "etc", "e.g", "i.e", "no", "fig", "inc", "ltd", "co", "gen", "sgt", "capt", "lt", "approx", "dept", "est", "a.m", "p.m", "u.s", "u.k"];
fn ends(text: &str) -> bool { text.trim_end_matches(['"', '\'', ')', ']', '\u{201d}', '\u{2019}', ' ']).ends_with(['.', '!', '?', '\u{2026}', '\u{3002}']) }
/// Where the sentences of a text are, without the spaces between them.
fn sentences(text: &str) -> Vec<Range<usize>> {
    let (mut out, mut from) = (vec![], 0);
    for (at, _) in text.match_indices(char::is_whitespace) {
        let (before, after) = (&text[from..at], text[at..].trim_start());
        if !ends(before) { continue }
        let word = before.rsplit(char::is_whitespace).next().unwrap_or("").trim_start_matches(|c: char| !c.is_alphanumeric());
        let only = word.strip_suffix('.').unwrap_or("!").to_lowercase();
        // A dot after a title, a single letter of a name, or in front of a small letter goes on.
        if SHORT.contains(&only.as_str()) || (only.chars().count() == 1 && only != "i" && only.chars().all(char::is_alphabetic)) { continue }
        if after.chars().find(|c| c.is_alphanumeric()).is_some_and(char::is_lowercase) { continue }
        out.push(from..at);
        from = at;
    }
    out.push(from..text.len());
    out.into_iter().map(|r| { let s = &text[r.clone()]; let from = r.start + s.len() - s.trim_start().len(); from..from + s.trim().len() }).filter(|r| !r.is_empty()).collect()
}
/// What's around the words and isn't for the model: notes, dashes and brackets. Nothing if there are no words in it at all.
fn bare(text: &str) -> Option<(&str, &str, &str)> {
    if !text.chars().any(char::is_alphabetic) || (!text.contains(char::is_whitespace) && (text.contains("://") || text.contains('@'))) { return None }
    let edge = |c: char| c.is_whitespace() || "\u{266a}\u{266b}#*\u{2022}>".contains(c);
    let inner = text.trim_start_matches(edge);
    let inner = inner.strip_prefix(['-', '\u{2013}', '\u{2014}']).filter(|r| !r.starts_with(|c: char| c.is_numeric())).map_or(inner, str::trim_start).trim_end_matches(edge);
    let inner = [('[', ']'), ('(', ')')].iter().find_map(|(a, b)| inner.strip_prefix(*a)?.strip_suffix(*b).filter(|i| !i.contains(*a))).unwrap_or(inner);
    let at = inner.as_ptr() as usize - text.as_ptr() as usize;
    Some((&text[..at], inner, &text[at + inner.len()..]))
}
/// One sentence with whatever is around it.
fn sentence(text: &str, say: &mut dyn FnMut(&str) -> Res<String>) -> Res<String> {
    let Some((before, inner, after)) = bare(text) else { return Ok(text.into()) };
    let loud = inner.chars().filter(|c| c.is_alphabetic()).count() > 3 && !inner.chars().any(char::is_lowercase);
    // The models have hardly seen anybody shout.
    let calm = if loud { let low = inner.to_lowercase(); let mut c = low.chars(); c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default() } else { inner.to_string() };
    let said = say(&plain(&calm))?;
    Ok(format!("{before}{}{after}", if loud { said.to_uppercase() } else { said }))
}
fn whole(text: &str, say: &mut dyn FnMut(&str) -> Res<String>) -> Res<String> {
    Ok(sentences(text).into_iter().map(|r| sentence(&text[r], say)).collect::<Res<Vec<_>>>()?.join(" "))
}

/// Deals the words out over as many parts as there are weights, each about as long as its share. Nothing if there are fewer words than parts.
fn deal(text: &str, shares: &[usize]) -> Option<Vec<String>> {
    let words: Vec<&str> = text.split_whitespace().collect();
    if words.len() < shares.len() { return None }
    let total = shares.iter().sum::<usize>().max(1) as f32;
    let long: Vec<usize> = words.iter().scan(0, |n, w| { *n += w.chars().count() + 1; Some(*n) }).collect();
    let all = *long.last()? as f32;
    let (mut out, mut from, mut so_far) = (vec![], 0, 0);
    for (i, share) in shares.iter().enumerate() {
        so_far += share;
        let want = all * so_far as f32 / total;
        let left = shares.len() - i - 1;
        let to = if left == 0 { words.len() } else {
            // A comma nearby is a better place to stop than the exact one.
            let cost = |n: usize| (long[n - 1] as f32 - want).abs() - if words[n - 1].ends_with([',', '.', ';', ':', '!', '?']) { 5.0 } else { 0.0 };
            (from + 1..=words.len() - left).min_by(|a, b| cost(*a).total_cmp(&cost(*b)))?
        };
        out.push(words[from..to].join(" "));
        from = to;
    }
    Some(out)
}

// ---------------------------------------------------------------- captions

/// What one caption says, and when.
#[derive(Deserialize, Clone, Debug, PartialEq)]
pub struct Line { pub start: f64, pub end: f64, pub text: String }

/// Signs for how it looks, such as <i>, are kept when they're round all of it. Others can't be: nobody knows which words they'd belong to.
fn undressed(text: &str) -> (String, String, String) {
    let tag = regex::Regex::new(r"<[^<>]{1,80}>|\{\\[^{}]{1,80}\}").unwrap();
    let (mut a, mut b) = (0, text.len());
    while let Some(m) = tag.find(&text[a..b]).filter(|m| m.start() == 0) { a += m.end(); }
    while let Some(m) = tag.find_iter(&text[a..b]).last().filter(|m| a + m.end() == b) { b = a + m.start(); }
    (text[..a].into(), tag.replace_all(&text[a..b], "").trim().into(), text[b..].into())
}
/// Two people talking in one caption.
fn talk(text: &str) -> bool { text.lines().filter(|l| !l.trim().is_empty()).count() > 1 && text.lines().filter(|l| !l.trim().is_empty()).all(|l| l.trim_start().starts_with(['-', '\u{2013}', '\u{2014}'])) }
/// How many captions one sentence may go on for.
const TOGETHER: usize = 6;

/// Translates what captions say. There are as many afterwards, in the same order.
fn captions(all: &[Line], say: &mut dyn FnMut(&str) -> Res<String>, mut far: impl FnMut(usize)) -> Res<Vec<String>> {
    let parts: Vec<(String, String, String)> = all.iter().map(|l| undressed(&l.text)).collect();
    let flat = |i: usize| parts[i].1.split_whitespace().collect::<Vec<_>>().join(" ");
    let alone = |i: usize| parts[i].1.trim().is_empty() || talk(&parts[i].1) || parts[i].1.starts_with(['[', '(', '\u{266a}', '\u{266b}']);
    let mut out = Vec::with_capacity(all.len());
    let mut i = 0;
    while i < all.len() {
        far(i);
        let mut to = i + 1;
        while to < all.len() && to - i < TOGETHER && !alone(to - 1) && !alone(to) && !ends(&parts[to - 1].1) && all[to].start - all[to - 1].end < 1.5 { to += 1; }
        let said = if talk(&parts[i].1) {
            vec![parts[i].1.lines().map(|l| if l.trim().is_empty() { Ok(String::new()) } else { whole(l.trim(), say) }).collect::<Res<Vec<_>>>()?.join("\n")]
        } else { together(&(i..to).map(flat).collect::<Vec<_>>(), say)? };
        for (k, text) in (i..to).zip(said) {
            let text = if talk(&parts[k].1) { text } else { lines(&text, parts[k].1.lines().filter(|l| !l.trim().is_empty()).count()) };
            out.push(format!("{}{text}{}", parts[k].0, parts[k].2));
        }
        i = to;
    }
    Ok(out)
}
/// Translates captions that follow each other as one text. Every sentence goes back to the captions it came from.
fn together(texts: &[String], say: &mut dyn FnMut(&str) -> Res<String>) -> Res<Vec<String>> {
    let joined = texts.join(" ");
    let spans: Vec<Range<usize>> = texts.iter().scan(0, |at, t| { let r = *at..*at + t.len(); *at = r.end + 1; Some(r) }).collect();
    let mut out = vec![String::new(); texts.len()];
    let mut put = |k: usize, t: &str| { if !out[k].is_empty() && !t.is_empty() { out[k].push(' '); } out[k] += t; };
    for s in sentences(&joined) {
        let share = |r: &Range<usize>| joined.get(s.start.max(r.start)..s.end.min(r.end)).map_or("", str::trim);
        let whose: Vec<(usize, &str)> = spans.iter().enumerate().filter(|(_, r)| r.start < s.end && s.start < r.end).map(|(k, r)| (k, share(r))).filter(|(_, t)| !t.is_empty()).collect();
        let said = sentence(&joined[s], say)?;
        match deal(&said, &whose.iter().map(|w| w.1.chars().count()).collect::<Vec<_>>()) {
            Some(dealt) => for ((k, _), t) in whose.iter().zip(dealt) { put(*k, &t); },
            // Too few words to go round, so each is translated for itself.
            None => for (k, t) in &whose { let said = sentence(t, say)?; put(*k, &said); },
        }
    }
    Ok(out)
}
/// As many lines as there were, about as long as each other.
fn lines(text: &str, n: usize) -> String { if n < 2 { text.into() } else { deal(text, &vec![1; n]).map_or_else(|| text.into(), |l| l.join("\n")) } }

// ---------------------------------------------------------------- files

fn seconds(t: &str) -> Option<f64> { t.trim().split(':').try_fold(0.0, |s, p| Some(s * 60.0 + p.replace(',', ".").parse::<f64>().ok()?)) }
/// Translates a subtitle file. Everything that isn't said, which is numbers, times and notes, comes out letter for letter.
fn subtitles(text: &str, web: bool, say: &mut dyn FnMut(&str) -> Res<String>, far: impl Fn(f32)) -> Res<String> {
    let all: Vec<&str> = text.split_inclusive('\n').collect();
    let times = |l: &str| -> Option<(f64, f64)> { let (a, b) = l.split_once("-->")?; Some((seconds(a)?, seconds(b.split_whitespace().next()?)?)) };
    let at: Vec<(usize, (f64, f64))> = all.iter().enumerate().filter_map(|(i, l)| Some((i, times(l)?))).collect();
    let mut spans: Vec<Range<usize>> = vec![];
    for (k, (i, _)) in at.iter().enumerate() {
        let next = at.get(k + 1).map_or(all.len(), |n| n.0);
        let blank = |l: &&str| l.trim().is_empty();
        // In WebVTT an empty line ends a caption. In the other kind people leave them in by mistake, so only the number before the next one does.
        let mut end = if web { (i + 1..next).find(|j| blank(&all[*j])).unwrap_or(next) } else { next };
        if !web && next < all.len() && end > i + 1 && all[end - 1].trim().trim_start_matches('\u{feff}').parse::<u64>().is_ok() { end -= 1; }
        while end > i + 1 && blank(&all[end - 1]) { end -= 1; }
        spans.push(i + 1..end);
    }
    let cues: Vec<Line> = spans.iter().zip(&at).map(|(s, (_, (start, end)))| Line { start: *start, end: *end, text: all[s.clone()].iter().map(|l| l.trim_end_matches(['\r', '\n'])).collect::<Vec<_>>().join("\n") }).collect();
    if cues.is_empty() { return Err("There are no captions in this file.".into()) }
    let n = cues.len() as f32;
    let said = captions(&cues, say, |i| far(i as f32 / n))?;
    let feed = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let (mut out, mut from) = (String::with_capacity(text.len() * 5 / 4), 0);
    for (s, t) in spans.iter().zip(said) {
        out.extend(all[from..s.start].iter().copied());
        if !s.is_empty() {
            // An empty line in the middle would end the caption there.
            out += &t.lines().filter(|l| !l.trim().is_empty()).collect::<Vec<_>>().join(feed);
            if all[s.end - 1].ends_with('\n') { out += feed; }
        }
        from = s.end;
    }
    out.extend(all[from..].iter().copied());
    Ok(out)
}
/// Translates a text, line by line. Lines that were only cut to fit a page are put together first, and cut again.
fn prose(text: &str, say: &mut dyn FnMut(&str) -> Res<String>, far: impl Fn(f32)) -> Res<String> {
    let all: Vec<&str> = text.split('\n').collect();
    let list = |l: &str| l.trim_start().starts_with(['-', '*', '\u{2022}', '#', '>']) || l.trim_start().split_once(['.', ')']).is_some_and(|(n, _)| n.parse::<u32>().is_ok());
    let long = |l: &str| l.trim_end().chars().count();
    let (mut out, mut i) = (vec![], 0);
    while i < all.len() {
        far(i as f32 / all.len() as f32);
        let mut to = i;
        while to + 1 < all.len() && (45..=100).contains(&long(all[to])) && !all[to + 1].trim().is_empty() && !list(all[to + 1]) { to += 1; }
        let (line, back) = (all[i].trim_end_matches('\r'), if all[i].ends_with('\r') { "\r" } else { "" });
        let indent = &line[..line.len() - line.trim_start().len()];
        // Every line ending a sentence isn't a paragraph, it's a list.
        if to > i && all[i..to].iter().any(|l| !ends(l)) {
            let wide = all[i..=to].iter().map(|l| long(l)).max().unwrap_or(72);
            let said = whole(&all[i..=to].iter().map(|l| l.trim()).collect::<Vec<_>>().join(" "), say)?;
            let mut row = String::from(indent);
            for w in said.split(' ') {
                if row.trim().is_empty() { row += w; } else if row.chars().count() + 1 + w.chars().count() > wide { out.push(format!("{row}{back}")); row = format!("{indent}{w}"); } else { row.push(' '); row += w; }
            }
            out.push(format!("{row}{}", if all[to].ends_with('\r') { "\r" } else { "" }));
            i = to + 1;
            continue;
        }
        out.push(if line.trim().is_empty() { all[i].to_string() } else { format!("{indent}{}{back}", whole(line.trim(), say)?) });
        i += 1;
    }
    Ok(out.join("\n"))
}

/// Text in whichever way it was saved: Unicode of any kind, or what Windows used before. And whether it said so with a mark at the start.
fn read(bytes: &[u8]) -> (String, bool) {
    let wide = |b: &[u8], f: fn([u8; 2]) -> u16| String::from_utf16_lossy(&b.chunks_exact(2).map(|p| f([p[0], p[1]])).collect::<Vec<_>>());
    if let Some(b) = bytes.strip_prefix(b"\xff\xfe") { return (wide(b, u16::from_le_bytes), true) }
    if let Some(b) = bytes.strip_prefix(b"\xfe\xff") { return (wide(b, u16::from_be_bytes), true) }
    let (b, mark) = bytes.strip_prefix(b"\xef\xbb\xbf").map_or((bytes, false), |b| (b, true));
    const OLD: [char; 32] = ['\u{20ac}', '\u{81}', '\u{201a}', '\u{192}', '\u{201e}', '\u{2026}', '\u{2020}', '\u{2021}', '\u{2c6}', '\u{2030}', '\u{160}', '\u{2039}', '\u{152}', '\u{8d}', '\u{17d}', '\u{8f}',
        '\u{90}', '\u{2018}', '\u{2019}', '\u{201c}', '\u{201d}', '\u{2022}', '\u{2013}', '\u{2014}', '\u{2dc}', '\u{2122}', '\u{161}', '\u{203a}', '\u{153}', '\u{9d}', '\u{17e}', '\u{178}'];
    (std::str::from_utf8(b).map(String::from).unwrap_or_else(|_| b.iter().map(|c| if (0x80..0xa0).contains(c) { OLD[*c as usize - 0x80] } else { *c as char }).collect()), mark)
}
/// Nobody's subtitles are this long, and a novel is a tenth of it.
const MOST: u64 = 16 << 20;

fn pair(to: &str) -> Res<&'static str> { PAIRS.iter().find(|p| p.0 == to).map(|p| p.1).ok_or_else(|| "Decant can't translate into this language.".into()) }
fn with_mind<T>(to: &str, ctx: &Ctx, work: impl FnOnce(&mut dyn FnMut(&str) -> Res<String>, &Ctx) -> Res<T>) -> Res<T> {
    let id = pair(to)?;
    addons::need(id, ctx)?;
    let _mine = ONE.enter(ctx)?;
    ctx.progress(None, "Translating");
    let mut mind = Mind::open(id)?;
    work(&mut |text| mind.say(text, ctx), ctx)
}
/// A translated copy of a subtitle or text file. Its name gets the language, the way video players look for it: film.es.srt.
pub fn file(src: &Path, to: &str, st: &Staging, ctx: &Ctx) -> Res<PathBuf> {
    pair(to)?;
    let kind = ext(src);
    if !KINDS.contains(&kind.as_str()) { return Err("Decant can translate SRT, VTT and TXT files.".into()) }
    if std::fs::metadata(src).map_err(|e| e.to_string())?.len() > MOST { return Err("This file is too long to translate.".into()) }
    let (text, mark) = read(&std::fs::read(src).map_err(|e| e.to_string())?);
    if !text.chars().any(char::is_alphabetic) { return Err("There's no text in this file.".into()) }
    let said = with_mind(to, ctx, |say, ctx| {
        let far = |f: f32| ctx.progress(f, "Translating");
        if kind == "txt" { prose(&text, say, far) } else { subtitles(&text, kind == "vtt", say, far) }
    })?;
    let name = stem(src);
    let out = st.path(format!("{}.{to}.{kind}", name.strip_suffix(".en").unwrap_or(&name)));
    std::fs::write(&out, format!("{}{said}", if mark { "\u{feff}" } else { "" })).map_err(|e| e.to_string())?;
    Ok(out)
}
/// The editor's captions. Back come as many texts.
pub fn lines_to(all: &[Line], to: &str, ctx: &Ctx) -> Res<Vec<String>> {
    let n = all.len().max(1) as f32;
    with_mind(to, ctx, |say, ctx| captions(all, say, |i| ctx.progress(i as f32 / n, "Translating")))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A list as the models have it, small enough to do by hand.
    fn small() -> Pieces {
        let vocab = [("</s>", 0.0), ("<unk>", 0.0), ("\u{2581}", -3.0), ("\u{2581}hello", -5.0), ("\u{2581}he", -4.0), ("llo", -4.5), ("\u{2581}world", -6.0), ("s", -2.0), (".", -2.5), ("l", -6.0), ("o", -6.0), ("\u{2581}Hola", -100.0), ("<pad>", 0.0)];
        Pieces::read(serde_json::json!({ "version": "1.0", "model": { "type": "Unigram", "unk_id": 7, "vocab": vocab } }).to_string().as_bytes()).unwrap()
    }
    #[test]
    fn text_becomes_pieces_and_comes_back() {
        let p = small();
        // The likeliest way, not the first or the longest: "▁hello" is better than "▁he" and "llo" together.
        assert_eq!(p.encode("hello  worlds."), [3, 6, 7, 8, 0]);
        assert_eq!(p.encode("hello"), [3, 0]);
        // A letter that isn't in the list is one unknown piece, and the rest is still read.
        assert_eq!(p.encode("sé"), [2, 7, 1, 0]);
        assert_eq!(p.encode(""), [0]);
        // What steers the model can't be typed.
        assert!(!p.encode("</s> <pad>").iter().rev().skip(1).any(|i| *i == 0 || *i == 12));
        assert_eq!(p.decode(&[12, 11, 6, 7, 8, 0]), "Hola worlds.");
        assert_eq!(p.decode(&[999, -4, 4, 5, 1, 0]), "hello");
        assert!(Pieces::read(b"{}").is_err() && Pieces::read(br#"{"model":{"unk_id":0,"vocab":[["a",0.0]]}}"#).is_err());
    }
    #[test]
    fn the_best_way_to_put_it_wins_in_the_end() {
        let o = odds(&[1.0, 1.0, 9.0], 2);
        assert!((o[0] - 0.5f32.ln()).abs() < 1e-5 && o[2] == f32::NEG_INFINITY);
        let ways = [Way { ids: vec![5], score: -1.0 }, Way { ids: vec![6], score: -2.0 }];
        let mut done = vec![];
        // 0 is the end. The second way goes on better than the first does with its second choice.
        let on = go_on(&ways, &[vec![-0.5, -3.0, -4.0], vec![-9.0, -0.1, -5.0]], 0, &mut done);
        assert_eq!(done, [Way { ids: vec![5, 0], score: -0.75 }]);
        assert_eq!(on.iter().map(|(w, n)| (*w, n.ids.clone())).collect::<Vec<_>>(), [(1, vec![6, 1]), (0, vec![5, 1]), (0, vec![5, 2]), (1, vec![6, 2])]);
        let t = Tensor::Float((0..8).map(|v| v as f32).collect(), vec![2, 1, 4]);
        assert_eq!(rows(&t, &[1, 1, 0]).unwrap(), Tensor::Float(vec![4.0, 5.0, 6.0, 7.0, 4.0, 5.0, 6.0, 7.0, 0.0, 1.0, 2.0, 3.0], vec![3, 1, 4]));
        assert!(rows(&t, &[2]).is_err());
    }
    #[test]
    fn sentences_end_where_they_should() {
        let cut = |t: &'static str| sentences(t).into_iter().map(|r| &t[r]).collect::<Vec<_>>();
        assert_eq!(cut("Dr. Smith left at 5 p.m. on Monday. \"Why?\" she asked.  Nobody knew... J. R. Tolkien did!"), ["Dr. Smith left at 5 p.m. on Monday.", "\"Why?\" she asked.", "Nobody knew...", "J. R. Tolkien did!"]);
        assert_eq!(cut("  It costs 3.50 today. "), ["It costs 3.50 today."]);
        assert!(cut("   ").is_empty());
        assert_eq!(plain("\u{201c}It\u{2019}s\u{a0}here\u{2026}\u{201d} \u{2014} \u{ff21}"), "\"It's here...\" - A");
        assert_eq!(halves("one two three, four five six").unwrap(), ("one two three,", "four five six"));
        assert!(halves("word").is_none());
    }
    #[test]
    fn what_isnt_words_is_left_alone() {
        let mut say = |t: &str| Ok(format!("<{t}>"));
        for (from, to) in [("[Music]", "[<Music>]"), ("\u{266a} La la \u{266a}", "\u{266a} <La la> \u{266a}"), ("- Hi there.", "- <Hi there.>"), ("42", "42"), ("...", "..."), ("https://example.com/a", "https://example.com/a"), ("(laughs) Stop.", "<(laughs) Stop.>"), ("STOP THAT", "<STOP THAT>")] {
            assert_eq!(sentence(from, &mut say).unwrap(), to);
        }
        let mut heard = vec![];
        sentence("STOP THAT", &mut |t| { heard.push(t.to_string()); Ok(t.into()) }).unwrap();
        assert_eq!(heard, ["Stop that"]);
    }
    #[test]
    fn words_are_dealt_out_fairly() {
        assert_eq!(deal("uno dos tres cuatro", &[1, 1]).unwrap(), ["uno dos", "tres cuatro"]);
        assert_eq!(deal("si, claro que voy contigo", &[4, 20]).unwrap(), ["si,", "claro que voy contigo"]);
        assert_eq!(deal("a b c", &[1, 100, 1]).unwrap(), ["a", "b", "c"]);
        assert!(deal("dos", &[3, 3]).is_none());
        assert_eq!(lines("uno dos tres cuatro", 2), "uno dos\ntres cuatro");
    }

    const SRT: &str = "\u{feff}7\r\n00:00:01,000 --> 00:00:02,500\r\n<i>I went to the</i>\r\n\r\n8\r\n00:00:02,600 --> 00:00:04,000 X1:40 X2:600\r\nold store yesterday.\r\nIt was closed.\r\n\r\n12\r\n00:01:00,000 --> 00:01:02,000\r\n- Who?\r\n- Me.\r\n\r\n13\r\n00:01:03,000 --> 00:01:04,000\r\n\r\n14\r\n00:01:05,000 --> 00:01:06,000\r\n1984\r\n";
    /// Everything but the words of a subtitle file.
    fn bones(t: &str) -> Vec<&str> { t.lines().filter(|l| l.contains("-->") || l.trim().is_empty() || l.trim_start_matches('\u{feff}').parse::<u32>().is_ok()).collect() }
    #[test]
    fn numbers_and_times_stay_exactly_as_they_were() {
        let mut heard = vec![];
        let out = subtitles(SRT, false, &mut |t| { heard.push(t.to_string()); Ok(t.to_uppercase()) }, |_| {}).unwrap();
        assert_eq!(bones(&out), bones(SRT));
        // Only the words differ, and even the ends of the lines are the same.
        assert_eq!(out.to_lowercase(), SRT.to_lowercase());
        // A sentence that goes on in the next caption was translated in one piece.
        assert_eq!(heard, ["I went to the old store yesterday.", "It was closed.", "Who?", "Me."]);
        assert!(out.contains("<i>I WENT TO THE</i>\r\n"));
        // Longer and shorter translations don't move anything either.
        for say in [(|_: &str| Ok("x".to_string())) as fn(&str) -> Res<String>, |t| Ok(format!("{t} {t} {t}")), |_| Ok("uno\n\ndos --> tres".to_string())] {
            let out = subtitles(SRT, false, &mut |t| say(t), |_| {}).unwrap();
            assert_eq!(out.lines().filter(|l| l.contains(",0") && l.contains("-->")).collect::<Vec<_>>(), SRT.lines().filter(|l| l.contains("-->")).collect::<Vec<_>>());
            assert_eq!(out.matches("\r\n").count(), out.matches('\n').count());
        }
        assert!(subtitles("nothing here", false, &mut |t| Ok(t.into()), |_| {}).is_err());
    }
    #[test]
    fn web_subtitles_keep_their_notes_and_names() {
        let vtt = "WEBVTT - About bees\n\nNOTE don't touch this\n\nintro\n00:01.000 --> 00:02.000 align:start\n<v Ann>Hello there.\n\nNOTE nor this\n\n01:00:00.000 --> 01:00:01.000\nBye.";
        let out = subtitles(vtt, true, &mut |t| Ok(t.to_uppercase()), |_| {}).unwrap();
        assert_eq!(out, vtt.replace("Hello there.", "HELLO THERE.").replace("Bye.", "BYE."));
    }
    #[test]
    fn a_text_keeps_its_shape() {
        let mut say = |t: &str| Ok(t.to_uppercase());
        let list = "Title\r\n\r\n  - First thing. Second thing.\r\n  1. Third\r\n\r\n";
        assert_eq!(prose(list, &mut say, |_| {}).unwrap(), list.to_uppercase());
        // Cut to fit a page: one sentence is asked about once, and no line gets longer.
        let page = "This is a long sentence that somebody's mail program cut\nafter a number of letters, in the middle of everything\nit said.\n\nNext.";
        let mut heard = vec![];
        let out = prose(page, &mut |t| { heard.push(t.to_string()); Ok(format!("{t} AND MORE")) }, |_| {}).unwrap();
        assert_eq!(heard.len(), 2);
        assert!(out.lines().all(|l| l.chars().count() <= 56) && out.ends_with("\n\nNext. AND MORE"), "{out}");
    }
    #[test]
    fn old_files_are_read_too() {
        assert_eq!(read(b"caf\xe9 \x93hi\x94"), ("caf\u{e9} \u{201c}hi\u{201d}".into(), false));
        assert_eq!(read("\u{feff}é".as_bytes()), ("é".into(), true));
        assert_eq!(read(b"\xff\xfeH\0i\0"), ("Hi".into(), true));
        assert_eq!(read(b"\xfe\xff\0H\0i"), ("Hi".into(), true));
        let d = tempfile::tempdir().unwrap();
        let st = Staging::new(d.path()).unwrap();
        let odd = d.path().join("a.docx");
        std::fs::write(&odd, "x").unwrap();
        assert!(file(&odd, "es", &st, &Ctx::silent()).unwrap_err().contains("SRT"));
        assert!(file(&odd, "xx", &st, &Ctx::silent()).unwrap_err().contains("language"));
        for (_, id) in PAIRS { assert!(addons::ADDONS.iter().any(|a| a.id == *id && a.requires.contains(&crate::ort::RUNTIME))); }
    }

    /// DECANT_ORT has the runtime, and DECANT_MT a folder for each language. DECANT_TEXT is a file to translate, if there is one.
    #[test]
    #[ignore = "needs the models"]
    fn the_models_translate() {
        let dir = |n: &str| PathBuf::from(std::env::var_os(n).unwrap());
        addons::stand_in("onnx-directml", dir("DECANT_ORT"));
        for (to, id) in PAIRS {
            if !dir("DECANT_MT").join(to).is_dir() { continue }
            addons::stand_in(id, dir("DECANT_MT").join(to));
            let start = std::time::Instant::now();
            let mut mind = Mind::open(id).unwrap();
            let opened = start.elapsed().as_secs_f64();
            for t in ["Hello, how are you today?", "I went to the old store yesterday, but it was closed.", "The quick brown fox jumps over the lazy dog.", "Don't forget to like and subscribe!", "We'll cut the video here and add some music in the background."] {
                println!("{to}: {}", mind.say(t, &Ctx::silent()).unwrap());
            }
            println!("{to}: opened in {opened:.2} s, five sentences in {:.2} s", start.elapsed().as_secs_f64() - opened);
            drop(mind);
            if let Some(f) = std::env::var_os("DECANT_TEXT").map(PathBuf::from) {
                let st = Staging::new(f.parent().unwrap()).unwrap();
                let start = std::time::Instant::now();
                let out = file(&f, to, &st, &Ctx::silent()).unwrap();
                println!("{} in {:.2} s\n{}", out.file_name().unwrap().to_string_lossy(), start.elapsed().as_secs_f64(), std::fs::read_to_string(&out).unwrap());
            }
        }
        assert!(crate::ort::let_go().is_ok());
    }
}
