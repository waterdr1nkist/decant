//! What two devices say to each other: the parts of LocalSend's protocol (version 2.2) that Decant uses, and just enough HTTP to say it in.
//! https://github.com/localsend/protocol

use crate::proc::Res;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io::{Error, ErrorKind, Read, Write};
use tauri::Url;

pub const VERSION: &str = "2.2";
pub const PORT: u16 = 53317;
pub const GROUP: [u8; 4] = [224, 0, 0, 167];

/// How a device introduces itself. What isn't known here is left alone.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct Info {
    pub alias: String,
    #[serde(default)]
    pub version: String,
    pub device_model: Option<String>,
    pub device_type: Option<String>,
    #[serde(default)]
    pub fingerprint: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protocol: Option<String>,
    #[serde(default)]
    pub download: bool,
    /// Said to everybody at once. Whoever hears `true` answers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub announce: Option<bool>,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct File {
    pub id: String,
    pub file_name: String,
    pub size: u64,
    #[serde(default)]
    pub file_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
}
/// "May I send you these?"
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Offer { pub info: Info, pub files: HashMap<String, File> }
/// "Yes. Show these words with each file."
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Yes { pub session_id: String, pub files: HashMap<String, String> }

// HTTP.

/// Nobody has this much to say before the files.
const HEAD: usize = 16 << 10;
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Length { Of(u64), Chunks, /** Until they hang up. */ Open }
#[derive(Debug)]
pub struct Asked { pub method: String, pub path: String, query: Vec<(String, String)>, pub body: Length, pub stays: bool, waits: bool }
impl Asked { pub fn get(&self, name: &str) -> Option<&str> { self.query.iter().find(|q| q.0 == name).map(|q| q.1.as_str()) } }
pub struct Said { pub status: u16, pub body: Length, pub stays: bool }

fn bad(what: &str) -> Error { Error::new(ErrorKind::InvalidData, what) }

/// One side of a connection, and what came in but hasn't been looked at.
pub struct Wire<S> { pub s: S, kept: Vec<u8> }
impl<S: Read + Write> Wire<S> {
    pub fn new(s: S) -> Self { Wire { s, kept: vec![] } }
    fn more(&mut self) -> std::io::Result<usize> {
        let mut b = [0; 8192];
        let n = self.s.read(&mut b)?;
        self.kept.extend(&b[..n]);
        Ok(n)
    }
    /// Everything before the body. Nothing if they hung up first.
    fn head(&mut self) -> std::io::Result<Option<Vec<u8>>> {
        let mut from = 0;
        loop {
            if let Some(i) = self.kept[from..].windows(4).position(|w| w == b"\r\n\r\n") { return Ok(Some(self.kept.drain(..from + i + 4).collect())) }
            from = self.kept.len().saturating_sub(3);
            if self.kept.len() > HEAD { return Err(bad("too much")) }
            if self.more()? == 0 { return if self.kept.is_empty() { Ok(None) } else { Err(ErrorKind::UnexpectedEof.into()) } }
        }
    }
    pub fn asked(&mut self) -> std::io::Result<Option<Asked>> {
        let Some(head) = self.head()? else { return Ok(None) };
        let mut lines = [httparse::EMPTY_HEADER; 64];
        let mut r = httparse::Request::new(&mut lines);
        if !r.parse(&head).is_ok_and(|s| s.is_complete()) { return Err(bad("not a request")) }
        let to = Url::parse("http://decant").unwrap().join(r.path.unwrap_or("/")).map_err(|_| bad("not an address"))?;
        let (body, stays) = about(r.headers, r.version == Some(1))?;
        Ok(Some(Asked {
            method: r.method.unwrap_or_default().into(), path: to.path().into(), query: to.query_pairs().map(|(a, b)| (a.into(), b.into())).collect(),
            // A question without a length has no body.
            body: if body == Length::Open { Length::Of(0) } else { body }, stays, waits: find(r.headers, "expect").is_some_and(|v| v.eq_ignore_ascii_case("100-continue")),
        }))
    }
    pub fn said(&mut self) -> std::io::Result<Said> {
        loop {
            let head = self.head()?.ok_or(ErrorKind::UnexpectedEof)?;
            let mut lines = [httparse::EMPTY_HEADER; 64];
            let mut r = httparse::Response::new(&mut lines);
            if !r.parse(&head).is_ok_and(|s| s.is_complete()) { return Err(bad("not an answer")) }
            let status = r.code.unwrap_or(0);
            // "Go on", which is not the answer yet.
            if (100..200).contains(&status) { continue }
            let (body, stays) = about(r.headers, r.version == Some(1))?;
            return Ok(Said { status, body: if matches!(status, 204 | 304) { Length::Of(0) } else { body }, stays })
        }
    }
    /// The body of what was just asked or said.
    pub fn body(&mut self, length: Length) -> Body<'_, S> { let left = match length { Length::Of(n) => n, _ => 0 }; Body { wire: self, length, left, started: false, over: false } }
    /// All of it, if it isn't larger than it has any reason to be.
    pub fn all(&mut self, length: Length, most: u64) -> std::io::Result<Vec<u8>> {
        let mut b = vec![];
        self.body(length).take(most + 1).read_to_end(&mut b)?;
        if b.len() as u64 > most { Err(bad("too much")) } else { Ok(b) }
    }
    /// Some programs don't send a large body before they're told to.
    pub fn go_on(&mut self, a: &Asked) -> std::io::Result<()> { if a.waits { self.s.write_all(b"HTTP/1.1 100 Continue\r\n\r\n")?; self.s.flush() } else { Ok(()) } }
    pub fn answer(&mut self, status: u16, json: &str, stays: bool) -> std::io::Result<()> {
        let word = match status { 200 => "OK", 204 => "No Content", 400 => "Bad Request", 401 => "Unauthorized", 403 => "Forbidden", 404 => "Not Found", 409 => "Conflict", 422 => "Unprocessable Content", 429 => "Too Many Requests", _ => "Internal Server Error" };
        let about = if status == 204 { String::new() } else { format!("Content-Type: application/json\r\nContent-Length: {}\r\n", json.len()) };
        let end = if stays { "keep-alive" } else { "close" };
        self.s.write_all(format!("HTTP/1.1 {status} {word}\r\n{about}Connection: {end}\r\n\r\n{}", if status == 204 { "" } else { json }).as_bytes())?;
        self.s.flush()
    }
    /// Asks for something, with a body of this length to follow.
    pub fn ask(&mut self, method: &str, host: &str, path: &str, query: &[(&str, &str)], kind: &str, length: u64) -> std::io::Result<()> {
        let mut to = Url::parse("http://decant").unwrap();
        to.set_path(path);
        if !query.is_empty() { to.query_pairs_mut().extend_pairs(query); }
        let q = to.query().map(|q| format!("?{q}")).unwrap_or_default();
        self.s.write_all(format!("{method} {}{q} HTTP/1.1\r\nHost: {host}\r\nContent-Type: {kind}\r\nContent-Length: {length}\r\n\r\n", to.path()).as_bytes())
    }
}

fn find<'a>(lines: &'a [httparse::Header], name: &str) -> Option<&'a str> { lines.iter().find(|h| h.name.eq_ignore_ascii_case(name)).and_then(|h| std::str::from_utf8(h.value).ok()).map(str::trim) }
/// How long the body is, and whether they stay on the line afterwards.
fn about(lines: &[httparse::Header], newer: bool) -> std::io::Result<(Length, bool)> {
    let chunks = find(lines, "transfer-encoding").map(|v| v.eq_ignore_ascii_case("chunked"));
    let length = match (chunks, find(lines, "content-length")) {
        // Both at once is how one request is hidden in another.
        (Some(true), None) => Length::Chunks,
        (Some(_), _) => return Err(bad("an encoding nobody asked for")),
        (None, Some(n)) => Length::Of(n.parse().map_err(|_| bad("not a length"))?),
        (None, None) => Length::Open,
    };
    Ok((length, match find(lines, "connection") { Some(c) if c.eq_ignore_ascii_case("close") => false, Some(c) if c.eq_ignore_ascii_case("keep-alive") => true, _ => newer }))
}

pub struct Body<'a, S> { wire: &'a mut Wire<S>, length: Length, left: u64, started: bool, over: bool }
impl<S: Read + Write> Body<'_, S> {
    fn line(&mut self) -> std::io::Result<String> {
        loop {
            if let Some(i) = self.wire.kept.windows(2).position(|w| w == b"\r\n") { let l: Vec<u8> = self.wire.kept.drain(..i + 2).collect(); return Ok(String::from_utf8_lossy(&l[..i]).into()) }
            if self.wire.kept.len() > HEAD { return Err(bad("too much")) }
            if self.wire.more()? == 0 { return Err(ErrorKind::UnexpectedEof.into()) }
        }
    }
    /// How long the next piece is. The last one is nothing at all.
    fn next(&mut self) -> std::io::Result<()> {
        if self.started && !self.line()?.is_empty() { return Err(bad("a piece that's too long")) }
        self.started = true;
        self.left = u64::from_str_radix(self.line()?.split(';').next().unwrap_or("").trim(), 16).map_err(|_| bad("not a length"))?;
        if self.left == 0 { while !self.line()?.is_empty() {} self.over = true; }
        Ok(())
    }
}
impl<S: Read + Write> Read for Body<'_, S> {
    fn read(&mut self, to: &mut [u8]) -> std::io::Result<usize> {
        if self.length == Length::Chunks && self.left == 0 && !self.over { self.next()?; }
        if to.is_empty() || self.over || self.left == 0 && self.length != Length::Open { return Ok(0) }
        let most = if self.length == Length::Open { to.len() } else { to.len().min(self.left.min(usize::MAX as u64) as usize) };
        let n = if self.wire.kept.is_empty() { self.wire.s.read(&mut to[..most])? } else {
            let n = most.min(self.wire.kept.len());
            to[..n].copy_from_slice(&self.wire.kept[..n]);
            self.wire.kept.drain(..n);
            n
        };
        if self.length == Length::Open { return Ok(n) }
        // They hung up in the middle of it.
        if n == 0 { return Err(ErrorKind::UnexpectedEof.into()) }
        self.left -= n as u64;
        Ok(n)
    }
}

/// A name somebody else came up with, made into one that can only ever be a file in the folder it's put in, and looks like what it is.
pub fn safe_name(name: &str) -> String {
    // Only what comes after the last folder, whichever way the slashes lean.
    let name = name.rsplit(['/', '\\']).next().unwrap_or("");
    // Some characters turn the letters after them round, so that `exe.jpg` is really something else.
    let hidden = |c: char| c.is_control() || matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}');
    let name: String = name.chars().filter(|c| !hidden(*c)).map(|c| if r#":*?"<>|"#.contains(c) { '_' } else { c }).collect();
    // Windows leaves these out at the end, which would make it another name.
    let name = name.trim().trim_end_matches(['.', ' ']);
    if name.is_empty() { return "file".into() }
    let (stem, ext) = match name.rfind('.') { Some(i) if i > 0 && name.len() - i <= 16 => name.split_at(i), _ => (name, "") };
    let short = |s: &str, most: usize| s.chars().scan(0, |n, c| { *n += c.len_utf16(); (*n <= most).then_some(c) }).collect::<String>();
    let name = format!("{}{ext}", short(stem, 150).trim_end());
    if crate::rename::reserved(&name) { format!("_{name}") } else { name }
}

pub fn parse<'a, T: Deserialize<'a>>(b: &'a [u8]) -> Res<T> { serde_json::from_slice(b).map_err(|e| e.to_string()) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_says_what_localsend_says() {
        // From the protocol's own description.
        let i: Info = parse(br#"{"alias":"Nice Orange","version":"2.0","deviceModel":"Samsung","deviceType":"mobile","fingerprint":"random string","port":53317,"protocol":"https","download":true,"announce":true}"#).unwrap();
        assert!(i.alias == "Nice Orange" && i.device_model.as_deref() == Some("Samsung") && i.device_type.as_deref() == Some("mobile") && i.port == Some(53317) && i.announce == Some(true) && i.download);
        // An answer has less in it, and some leave out what they don't know.
        assert!(parse::<Info>(br#"{"alias":"A"}"#).is_ok_and(|i| i.device_model.is_none() && i.port.is_none()) && parse::<Info>(b"{}").is_err());
        let me = Info { alias: "PC".into(), version: VERSION.into(), device_model: Some("Windows".into()), device_type: Some("desktop".into()), fingerprint: "AB".into(), port: Some(PORT), protocol: Some("https".into()), download: false, announce: Some(true) };
        assert_eq!(serde_json::to_value(&me).unwrap(), serde_json::json!({ "alias": "PC", "version": "2.2", "deviceModel": "Windows", "deviceType": "desktop", "fingerprint": "AB", "port": 53317, "protocol": "https", "download": false, "announce": true }));
        assert_eq!(serde_json::to_string(&Info { announce: None, port: None, protocol: None, ..me.clone() }).unwrap().matches("null").count(), 0);

        let o: Offer = parse(br#"{"info":{"alias":"Nice Orange","version":"2.0","deviceModel":null,"deviceType":"mobile","fingerprint":"x","port":53317,"protocol":"https","download":true},
            "files":{"some file id":{"id":"some file id","fileName":"my image.png","size":324242,"fileType":"image/jpeg","sha256":"ab","preview":"*","metadata":{"modified":"2021-01-01T12:34:56Z"}},"b":{"id":"b","fileName":"b.jpg","size":1234,"fileType":"image/jpeg","sha256":null}}}"#).unwrap();
        assert!(o.files["some file id"] == File { id: "some file id".into(), file_name: "my image.png".into(), size: 324_242, file_type: "image/jpeg".into(), sha256: Some("ab".into()) } && o.files["b"].sha256.is_none());
        let said = serde_json::to_value(Offer { info: me, files: [("0".to_string(), File { id: "0".into(), file_name: "a.mp4".into(), size: 5, file_type: "video/mp4".into(), sha256: None })].into() }).unwrap();
        assert_eq!(said["files"]["0"], serde_json::json!({ "id": "0", "fileName": "a.mp4", "size": 5, "fileType": "video/mp4" }));
        let y = Yes { session_id: "s".into(), files: [("0".to_string(), "t".to_string())].into() };
        assert_eq!(serde_json::to_string(&y).unwrap(), r#"{"sessionId":"s","files":{"0":"t"}}"#);
        assert!(parse::<Offer>(br#"{"info":{"alias":"A"},"files":{"a":{"id":"a","fileName":"a","size":-1}}}"#).is_err());
    }

    #[test]
    fn a_name_stays_in_its_folder() {
        for (from, to) in [
            ("photo.jpg", "photo.jpg"), ("Größe é 写真.png", "Größe é 写真.png"), ("../../Windows/System32/evil.dll", "evil.dll"), (r"..\..\evil.bat", "evil.bat"), (r"C:\Users\me\a.txt", "a.txt"), ("/etc/passwd", "passwd"),
            ("a/b\\c.txt", "c.txt"), ("a:stream.txt", "a_stream.txt"), ("what?.txt", "what_.txt"), ("a\0b\n.txt", "ab.txt"), ("photo\u{202e}gpj.exe", "photogpj.exe"), ("trailing. . ", "trailing"), ("..", "file"), (".", "file"), ("", "file"),
            ("folder/", "file"), ("   ", "file"), ("CON", "_CON"), ("nul.txt", "_nul.txt"), ("com1.tar.gz", "_com1.tar.gz"), (".gitignore", ".gitignore"), ("\u{200b}", "file"),
        ] { assert_eq!(safe_name(from), to, "{from:?}"); }
        let long = safe_name(&format!("{}.jpeg", "é".repeat(400)));
        assert!(long.ends_with("é.jpeg") && long.chars().count() == 155);
        assert!(safe_name(&"😀".repeat(400)).encode_utf16().count() <= 166);
        // However long the ending.
        assert!(safe_name(&format!("a.{}", "b".repeat(900))).len() <= 166);
    }

    /// Both directions in one: what's read, and what was written.
    struct Both(std::io::Cursor<Vec<u8>>, Vec<u8>, usize);
    impl Read for Both { fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> { let n = b.len().min(self.2); self.0.read(&mut b[..n]) } }
    impl Write for Both { fn write(&mut self, b: &[u8]) -> std::io::Result<usize> { self.1.extend(b); Ok(b.len()) } fn flush(&mut self) -> std::io::Result<()> { Ok(()) } }
    fn wire(said: &str, at_once: usize) -> Wire<Both> { Wire::new(Both(std::io::Cursor::new(said.as_bytes().to_vec()), vec![], at_once)) }

    #[test]
    fn requests_are_read_however_they_arrive() {
        let said = "POST /api/localsend/v2/upload?sessionId=a%20b&fileId=1&token=t%26 HTTP/1.1\r\nHost: x\r\ncontent-length: 5\r\n\r\nhelloPOST /x HTTP/1.1\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n3\r\nabc\r\nA;x=1\r\n0123456789\r\n0\r\n\r\nGET /info HTTP/1.0\r\n\r\n";
        for at_once in [1, 7, 4096] {
            let mut w = wire(said, at_once);
            let a = w.asked().unwrap().unwrap();
            assert!(a.method == "POST" && a.path == "/api/localsend/v2/upload" && a.get("sessionId") == Some("a b") && a.get("token") == Some("t&") && a.get("pin").is_none() && a.stays);
            assert_eq!(w.all(a.body, 5).unwrap(), b"hello");
            let a = w.asked().unwrap().unwrap();
            assert!(a.path == "/x" && !a.stays && a.body == Length::Chunks);
            assert_eq!(w.all(a.body, 13).unwrap(), b"abc0123456789");
            let a = w.asked().unwrap().unwrap();
            assert!(a.method == "GET" && !a.stays && w.all(a.body, 0).unwrap().is_empty());
            assert!(w.asked().unwrap().is_none(), "they hung up");
        }
    }
    #[test]
    fn nonsense_is_refused() {
        for bad in ["GET / HTTP/1.1\r\nContent-Length: 5\r\nTransfer-Encoding: chunked\r\n\r\n", "GET / HTTP/1.1\r\nContent-Length: -5\r\n\r\n", "GET / HTTP/1.1\r\nTransfer-Encoding: gzip\r\n\r\n", "\u{16}\u{3}\u{1}\r\n\r\n", "GET / HTTP/1.1\r\nHalf: "] {
            assert!(wire(bad, 4096).asked().is_err(), "{bad:?}");
        }
        assert!(wire(&format!("GET / HTTP/1.1\r\nA: {}\r\n\r\n", "x".repeat(40_000)), 4096).asked().is_err());
        // Less than was promised, more than is allowed, and pieces that don't add up.
        assert!(wire("abc", 4096).all(Length::Of(5), 10).is_err() && wire("abcdef", 4096).all(Length::Of(6), 5).is_err());
        assert!(wire("3\r\nabcdef\r\n0\r\n\r\n", 4096).all(Length::Chunks, 50).is_err() && wire("zz\r\n", 4096).all(Length::Chunks, 50).is_err());
    }
    #[test]
    fn answers_are_read_too() {
        let mut w = wire("HTTP/1.1 100 Continue\r\n\r\nHTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nokHTTP/1.1 204 No Content\r\n\r\nHTTP/1.1 403 Forbidden\r\nConnection: close\r\n\r\nno", 4096);
        let s = w.said().unwrap();
        assert!(s.status == 200 && s.stays && w.all(s.body, 9).unwrap() == b"ok");
        let s = w.said().unwrap();
        assert!(s.status == 204 && w.all(s.body, 9).unwrap().is_empty());
        let s = w.said().unwrap();
        assert!(s.status == 403 && !s.stays && w.all(s.body, 9).unwrap() == b"no");
        w.ask("POST", "1.2.3.4:5", "/a", &[("pin", "12 &")], "application/json", 7).unwrap();
        w.answer(204, "never", true).unwrap();
        assert_eq!(String::from_utf8(w.s.1).unwrap(), "POST /a?pin=12+%26 HTTP/1.1\r\nHost: 1.2.3.4:5\r\nContent-Type: application/json\r\nContent-Length: 7\r\n\r\nHTTP/1.1 204 No Content\r\nConnection: keep-alive\r\n\r\n");
    }
}
