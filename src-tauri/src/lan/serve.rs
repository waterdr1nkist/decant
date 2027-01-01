//! Receiving. `Desk` is everything that's open while somebody wants to receive: one port that answers, one that listens for who's there. Dropping out of
//! it closes both. Nothing is saved before somebody has said yes to it, and only devices on the same network are heard.

use super::secure::{fingerprint, hex, Me};
use super::wire::{self, safe_name, Asked, File, Info, Offer, Wire, Yes, GROUP, PORT};
use super::{introduce, near, Device};
use crate::net;
use crate::proc::{Res, Staging};
use rustls::{ServerConnection, StreamOwned};
use serde::Serialize;
use sha2::{Digest, Sha256};
use socket2::{Domain, Protocol, Socket, Type};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, SocketAddrV4, TcpListener, TcpStream, UdpSocket};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, AtomicUsize, Ordering::Relaxed};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// Somebody wants to send these. What their device says about itself can't be checked, so it's shown with where they are.
#[derive(Serialize, Clone, Debug)]
pub struct Ask { pub id: String, pub from: String, pub kind: String, pub ip: String, pub names: Vec<String>, pub count: usize, pub size: u64 }
#[derive(Serialize, Clone, Debug)]
#[serde(tag = "what", rename_all = "camelCase")]
pub enum Event {
    Ask(Ask),
    /// Nobody has to answer any more: they gave up, or it took too long.
    Gone { id: String },
    Going { id: String, done: u64, of: u64 },
    Over { id: String, from: String, files: Vec<PathBuf>, missing: usize, stopped: bool },
    Trouble { text: String },
}
pub type Tell = Arc<dyn Fn(Event) + Send + Sync>;

/// How long somebody has to say yes or no.
const PATIENCE: Duration = Duration::from_secs(120);
/// How long a sender can be silent before the rest isn't waited for.
const SILENCE: Duration = Duration::from_secs(30);
/// How often somebody may get the PIN wrong.
pub const TRIES: u8 = 3;
/// How many connections there are at once, at most.
const CROWD: usize = 24;
const MOST_FILES: usize = 2000;

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> { m.lock().unwrap_or_else(|p| p.into_inner()) }

#[derive(PartialEq, Debug)]
pub enum Pin { Right, Missing, Wrong, TooOften }
/// The PIN, and who got it wrong.
pub struct Lock { code: Option<String>, wrong: Mutex<HashMap<IpAddr, u8>> }
impl Lock {
    pub fn new(code: Option<String>) -> Self { Lock { code, wrong: Mutex::default() } }
    pub fn check(&self, who: IpAddr, said: Option<&str>) -> Pin {
        let Some(code) = &self.code else { return Pin::Right };
        let mut wrong = lock(&self.wrong);
        let n = wrong.entry(who).or_default();
        // Once it was wrong too often, even the right one doesn't help any more, or they'd know that they've found it.
        if *n >= TRIES { return Pin::TooOften }
        match said {
            None | Some("") => Pin::Missing,
            Some(s) if s == code => { *n = 0; Pin::Right }
            _ => { *n += 1; Pin::Wrong }
        }
    }
}

const WAITING: u8 = 0;
const COMING: u8 = 1;
const HERE: u8 = 2;
const FAILED: u8 = 3;
struct Coming { token: String, name: String, size: u64, sha256: Option<String>, n: usize, state: AtomicU8 }
/// One sender whose files were accepted.
struct Visit { id: String, ip: IpAddr, from: String, files: HashMap<String, Coming>, st: Staging, done: AtomicU64, heard: Mutex<Instant>, stop: AtomicBool, saved: Mutex<Vec<(usize, PathBuf)>> }
enum Now { Asking { id: String, ip: IpAddr, answer: Sender<bool> }, Visited(Arc<Visit>) }

pub struct Desk {
    me: Arc<Me>,
    info: Info,
    pub port: u16,
    pub code: Option<String>,
    lock: Lock,
    folder: PathBuf,
    tell: Tell,
    stop: AtomicBool,
    now: Mutex<Option<Now>>,
    /// The connections there are, so they can be cut off.
    lines: Mutex<HashMap<usize, TcpStream>>,
    seen: Mutex<HashMap<String, (Device, Instant)>>,
    threads: Mutex<Vec<JoinHandle<()>>>,
}

impl Desk {
    /// `at` is where it answers, and `heard` whether it takes part in finding each other.
    pub fn open(me: Arc<Me>, name: &str, at: Ipv4Addr, pin: bool, folder: PathBuf, heard: bool, tell: Tell) -> Res<Arc<Desk>> {
        std::fs::create_dir_all(&folder).map_err(|e| format!("Can't save to {}: {e}", folder.display()))?;
        let failed = |e: std::io::Error| format!("Couldn't start receiving: {e}");
        // Another one is fine too if this is taken, because Decant says which. Only older apps that look for themselves won't find it.
        let line = if heard { TcpListener::bind((at, PORT)).or_else(|_| TcpListener::bind((at, 0))) } else { TcpListener::bind((at, 0)) }.map_err(failed)?;
        let port = line.local_addr().map_err(failed)?.port();
        let code = pin.then(|| me.pin()).transpose()?;
        let desk = Arc::new(Desk { info: introduce(&me, name, Some(port)), me, port, lock: Lock::new(code.clone()), code, folder, tell, stop: AtomicBool::new(false), now: Mutex::default(), lines: Mutex::default(), seen: Mutex::default(), threads: Mutex::default() });
        let d = desk.clone();
        lock(&desk.threads).push(std::thread::spawn(move || d.listen(line)));
        if heard { let d = desk.clone(); lock(&desk.threads).push(std::thread::spawn(move || d.hear())); }
        Ok(desk)
    }
    fn stopped(&self) -> bool { self.stop.load(Relaxed) }
    /// Closes everything. When this is over, no port is open any more.
    pub fn close(&self) {
        self.stop.store(true, Relaxed);
        for l in lock(&self.lines).values() { let _ = l.shutdown(std::net::Shutdown::Both); }
        // It's waiting for somebody to call.
        let _ = TcpStream::connect_timeout(&SocketAddr::from((Ipv4Addr::LOCALHOST, self.port)), Duration::from_secs(1));
        let all: Vec<_> = lock(&self.threads).drain(..).collect();
        for t in all { let _ = t.join(); }
    }
    pub fn answer(&self, id: &str, yes: bool) { if let Some(Now::Asking { id: i, answer, .. }) = &*lock(&self.now) { if i == id { let _ = answer.send(yes); } } }
    pub fn refuse(&self, id: &str) { if let Some(Now::Visited(v)) = &*lock(&self.now) { if v.id == id { v.stop.store(true, Relaxed); } } }
    /// Who introduced themselves lately.
    pub fn seen(&self) -> Vec<Device> { lock(&self.seen).values().filter(|s| s.1.elapsed() < Duration::from_secs(60)).map(|s| s.0.clone()).collect() }
    fn remember(&self, d: Device) {
        let mut seen = lock(&self.seen);
        seen.retain(|_, s| s.1.elapsed() < Duration::from_secs(60));
        if seen.len() < 100 && d.id != self.me.fingerprint { seen.insert(d.id.clone(), (d, Instant::now())); }
    }

    // Who's there.

    /// Says hello to everybody, and answers those who do.
    fn hear(self: Arc<Self>) {
        let group = Ipv4Addr::from(GROUP);
        let open = || -> std::io::Result<Socket> {
            let s = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP))?;
            // LocalSend may be running on this PC too.
            s.set_reuse_address(true)?;
            s.bind(&SocketAddr::from((Ipv4Addr::UNSPECIFIED, PORT)).into())?;
            Ok(s)
        };
        let Ok(s) = open() else { return };
        let nets = super::nets();
        for n in &nets { let _ = s.join_multicast_v4(&group, &n.ip); }
        let s: UdpSocket = s.into();
        if s.set_read_timeout(Some(Duration::from_millis(200))).is_err() { return }
        let hello = serde_json::to_vec(&Info { announce: Some(true), ..self.info.clone() }).unwrap_or_default();
        // More than once, because nobody says when one of these gets lost.
        let (start, mut left) = (Instant::now(), vec![2000, 500, 100]);
        let mut last: HashMap<Ipv4Addr, Instant> = HashMap::new();
        let busy = Arc::new(AtomicUsize::new(0));
        let mut b = [0; 4096];
        while !self.stopped() {
            if left.last().is_some_and(|ms| start.elapsed() >= Duration::from_millis(*ms)) {
                left.pop();
                for n in &nets {
                    let s = socket2::SockRef::from(&s);
                    if s.set_multicast_if_v4(&n.ip).is_ok() { let _ = s.send_to(&hello, &SocketAddr::V4(SocketAddrV4::new(group, PORT)).into()); }
                }
            }
            let Ok((n, SocketAddr::V4(from))) = s.recv_from(&mut b) else { continue };
            let Ok(i) = wire::parse::<Info>(&b[..n]) else { continue };
            if !near(*from.ip()) || i.fingerprint.eq_ignore_ascii_case(&self.me.fingerprint) || i.protocol.as_deref() == Some("http") { continue }
            let Some(d) = Device::of(&i, *from.ip(), None) else { continue };
            self.remember(d.clone());
            // They asked who's there. Once every two seconds is enough, whoever keeps asking.
            last.retain(|_, t| t.elapsed() < Duration::from_secs(2));
            if i.announce != Some(true) || last.contains_key(from.ip()) || busy.load(Relaxed) >= 8 { continue }
            last.insert(*from.ip(), Instant::now());
            busy.fetch_add(1, Relaxed);
            let (me, info, busy) = (self.me.clone(), self.info.clone(), busy.clone());
            std::thread::spawn(move || { let _ = super::send::register(&me, &info, &d); busy.fetch_sub(1, Relaxed); });
        }
    }

    // What they want.

    fn listen(self: Arc<Self>, line: TcpListener) {
        let count = AtomicUsize::new(0);
        for s in line.incoming() {
            if self.stopped() { return }
            let Ok(s) = s else { std::thread::sleep(Duration::from_millis(50)); continue };
            let Ok(SocketAddr::V4(from)) = s.peer_addr() else { continue };
            if !near(*from.ip()) || lock(&self.lines).len() >= CROWD { continue }
            let (Ok(line), n) = (s.try_clone(), count.fetch_add(1, Relaxed)) else { continue };
            lock(&self.lines).insert(n, line);
            // Between putting it in and here, everything may have been closed.
            if self.stopped() { return }
            let d = self.clone();
            std::thread::spawn(move || {
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| d.serve(s, IpAddr::V4(*from.ip()))));
                lock(&d.lines).remove(&n);
            });
        }
    }
    fn serve(self: &Arc<Self>, s: TcpStream, ip: IpAddr) -> std::io::Result<()> {
        s.set_read_timeout(Some(Duration::from_secs(20)))?;
        s.set_write_timeout(Some(Duration::from_secs(20)))?;
        let _ = s.set_nodelay(true);
        let line = s.try_clone()?;
        let mut tls = StreamOwned::new(ServerConnection::new(self.me.server.clone()).map_err(std::io::Error::other)?, s);
        while tls.conn.is_handshaking() { tls.conn.complete_io(&mut tls.sock)?; }
        let who = tls.conn.peer_certificates().and_then(|c| c.first()).map(fingerprint);
        let mut w = Wire::new(tls);
        while let Some(a) = w.asked()? {
            if self.stopped() { break }
            if !self.handle(&mut w, &a, ip, who.as_deref(), &line)? { break }
        }
        w.s.conn.send_close_notify();
        w.s.flush()
    }
    /// Says whether they can go on.
    fn handle<S: Read + Write>(self: &Arc<Self>, w: &mut Wire<S>, a: &Asked, ip: IpAddr, who: Option<&str>, line: &TcpStream) -> std::io::Result<bool> {
        let what = a.path.strip_prefix("/api/localsend/v2/").unwrap_or("");
        if (a.method.as_str(), what) == ("POST", "upload") { return self.upload(w, a, ip) }
        // All of it is read before it's answered. Otherwise the answer could get lost.
        w.go_on(a)?;
        let Ok(body) = w.all(a.body, 4 << 20) else { w.answer(400, &message("Invalid body"), false)?; return Ok(false) };
        let (status, json) = match (a.method.as_str(), what) {
            ("GET", "info") => (200, serde_json::to_string(&self.short()).unwrap_or_default()),
            ("POST", "register") => match wire::parse::<Info>(&body) {
                Ok(i) if honest(&i, who) => {
                    if let (IpAddr::V4(ip), true) = (ip, i.protocol.as_deref() != Some("http")) { if let Some(d) = Device::of(&i, ip, who) { self.remember(d); } }
                    (200, serde_json::to_string(&self.short()).unwrap_or_default())
                }
                Ok(_) => (403, message("Invalid fingerprint")),
                Err(_) => (400, message("Invalid body")),
            },
            ("POST", "prepare-upload") => self.prepare(a, &body, ip, who, line)?,
            ("POST", "cancel") => { self.cancelled(a.get("sessionId"), ip); (200, "{}".into()) }
            _ => (404, message("Not found")),
        };
        w.answer(status, &json, a.stays)?;
        Ok(a.stays)
    }
    fn short(&self) -> Info { Info { port: None, protocol: None, announce: None, ..self.info.clone() } }

    fn prepare(self: &Arc<Self>, a: &Asked, body: &[u8], ip: IpAddr, who: Option<&str>, line: &TcpStream) -> std::io::Result<(u16, String)> {
        match self.lock.check(ip, a.get("pin")) {
            Pin::Right => {}
            Pin::Missing => return Ok((401, message("PIN required"))),
            Pin::Wrong => return Ok((401, message("Invalid PIN"))),
            Pin::TooOften => return Ok((429, message("Too many attempts"))),
        }
        let Ok(o) = wire::parse::<Offer>(body) else { return Ok((400, message("Invalid body"))) };
        if !honest(&o.info, who) { return Ok((403, message("Invalid fingerprint"))) }
        if o.files.is_empty() { return Ok((204, String::new())) }
        if o.files.len() > MOST_FILES { return Ok((400, message("Too many files"))) }
        let Some(size) = o.files.values().try_fold(0u64, |n, f| n.checked_add(f.size)) else { return Ok((400, message("Invalid body"))) };
        let id = self.me.token().map_err(std::io::Error::other)?;
        let (answer, answered) = mpsc::channel();
        {
            let mut now = lock(&self.now);
            if now.is_some() { return Ok((409, message("Blocked by another session"))) }
            *now = Some(Now::Asking { id: id.clone(), ip, answer });
        }
        // From here on, `now` is theirs until it's given back.
        let free = |this: &Self| { *lock(&this.now) = None };
        if let Err(text) = net::fits(&self.folder, size) { free(self); (self.tell)(Event::Trouble { text }); return Ok((500, message("Not enough space"))) }
        let from = called(&o.info.alias);
        let mut files: Vec<File> = o.files.into_iter().map(|(id, f)| File { id, file_name: safe_name(&f.file_name), ..f }).collect();
        files.sort_by(|a, b| a.file_name.to_lowercase().cmp(&b.file_name.to_lowercase()));
        (self.tell)(Event::Ask(Ask { id: id.clone(), from: from.clone(), kind: o.info.device_type.unwrap_or_default(), ip: ip.to_string(), names: files.iter().take(50).map(|f| f.file_name.clone()).collect(), count: files.len(), size }));
        let yes = self.wait(&answered, line);
        if yes != Some(true) { free(self); if yes.is_none() { (self.tell)(Event::Gone { id }); } return Ok((403, message("Rejected"))) }
        let st = match Staging::new(&self.folder) { Ok(st) => st, Err(text) => { free(self); (self.tell)(Event::Trouble { text }); return Ok((500, message("Can't save"))) } };
        let mut all = HashMap::new();
        for (n, f) in files.into_iter().enumerate() {
            all.insert(f.id, Coming { token: self.me.token().map_err(|e| { free(self); std::io::Error::other(e) })?, name: f.file_name, size: f.size, sha256: f.sha256, n, state: AtomicU8::new(WAITING) });
        }
        let yes = Yes { session_id: id.clone(), files: all.iter().map(|(id, f)| (id.clone(), f.token.clone())).collect() };
        let v = Arc::new(Visit { id, ip, from, files: all, st, done: AtomicU64::new(0), heard: Mutex::new(Instant::now()), stop: AtomicBool::new(false), saved: Mutex::default() });
        *lock(&self.now) = Some(Now::Visited(v.clone()));
        self.watch(v, size);
        Ok((200, serde_json::to_string(&yes).unwrap_or_default()))
    }
    /// Waits for a yes or a no. Nothing if they hung up, it took too long, or it's all being closed.
    fn wait(&self, answered: &mpsc::Receiver<bool>, line: &TcpStream) -> Option<bool> {
        let start = Instant::now();
        let usual = line.read_timeout().ok().flatten();
        let _ = line.set_read_timeout(Some(Duration::from_millis(1)));
        let yes = loop {
            match answered.recv_timeout(Duration::from_millis(150)) {
                Ok(yes) => break Some(yes),
                Err(RecvTimeoutError::Disconnected) => break None,
                Err(RecvTimeoutError::Timeout) => {}
            }
            if self.stopped() || start.elapsed() > PATIENCE { break None }
            match line.peek(&mut [0]) {
                Ok(0) => break None,
                Err(e) if !matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => break None,
                _ => {}
            }
        };
        let _ = line.set_read_timeout(usual);
        yes
    }
    /// The sender changed their mind. Before anybody has answered, they don't know a number to give yet.
    fn cancelled(&self, id: Option<&str>, ip: IpAddr) {
        match lock(&self.now).as_mut() {
            // With the old one gone, `wait` has nobody left to wait for.
            Some(Now::Asking { ip: i, answer, .. }) if *i == ip => *answer = mpsc::channel().0,
            Some(Now::Visited(v)) if v.ip == ip && id == Some(&v.id) => v.stop.store(true, Relaxed),
            _ => {}
        }
    }

    /// Says how far it is, and tidies up once everything is here or nothing more is coming.
    fn watch(self: &Arc<Self>, v: Arc<Visit>, of: u64) {
        let (tell, me) = (self.tell.clone(), self.clone());
        let t = std::thread::spawn(move || {
            let mut said = u64::MAX;
            let stopped = loop {
                let done = v.done.load(Relaxed);
                if done != said { said = done; tell(Event::Going { id: v.id.clone(), done, of }); }
                let states: Vec<u8> = v.files.values().map(|f| f.state.load(Relaxed)).collect();
                let stopped = v.stop.load(Relaxed) || me.stopped();
                if !states.contains(&COMING) && (stopped || !states.contains(&WAITING) || lock(&v.heard).elapsed() > SILENCE) { break stopped }
                std::thread::sleep(Duration::from_millis(100));
            };
            // Whoever is still saying something will find that the visit is over.
            *lock(&me.now) = None;
            let mut saved = std::mem::take(&mut *lock(&v.saved));
            saved.sort();
            // What didn't make it goes before anybody hears that it's over.
            let _ = std::fs::remove_dir_all(v.st.dir());
            let files: Vec<PathBuf> = saved.into_iter().map(|s| s.1).collect();
            tell(Event::Over { id: v.id.clone(), from: v.from.clone(), missing: v.files.len() - files.len(), files, stopped });
        });
        lock(&self.threads).push(t);
    }

    fn upload<S: Read + Write>(&self, w: &mut Wire<S>, a: &Asked, ip: IpAddr) -> std::io::Result<bool> {
        let no = |w: &mut Wire<S>, status: u16, text: &str| {
            // A small one is read first, so that the answer arrives.
            let _ = std::io::copy(&mut w.body(a.body).take(1 << 20), &mut std::io::sink());
            w.answer(status, &message(text), false).map(|()| false)
        };
        let (Some(id), Some(file), Some(token)) = (a.get("sessionId"), a.get("fileId"), a.get("token")) else { return no(w, 400, "Missing parameters") };
        let visit = match &*lock(&self.now) { Some(Now::Visited(v)) if v.id == id && v.ip == ip => Some(v.clone()), _ => None };
        let Some(v) = visit else { return no(w, 403, "Invalid session") };
        let Some(f) = v.files.get(file).filter(|f| f.token == token) else { return no(w, 403, "Invalid token") };
        // Each comes once. One that failed may be tried again for as long as others are coming.
        if f.state.compare_exchange(WAITING, COMING, Relaxed, Relaxed).or_else(|_| f.state.compare_exchange(FAILED, COMING, Relaxed, Relaxed)).is_err() { return no(w, 403, "Already sent") }
        let mut here = 0;
        let got = self.take(w, a, &v, f, &mut here);
        *lock(&v.heard) = Instant::now();
        let (status, text) = match got {
            Ok(path) => { lock(&v.saved).push((f.n, path)); f.state.store(HERE, Relaxed); (200, None) }
            Err((status, text)) => { v.done.fetch_sub(here, Relaxed); f.state.store(FAILED, Relaxed); (status, Some(text)) }
        };
        match text { None => { w.answer(200, "{}", a.stays)?; Ok(a.stays) } Some(t) => { w.answer(status, &message(t), false)?; Ok(false) } }
    }
    /// Saves one file, if it's as long as they said it would be.
    fn take<S: Read + Write>(&self, w: &mut Wire<S>, a: &Asked, v: &Visit, f: &Coming, here: &mut u64) -> Result<PathBuf, (u16, &'static str)> {
        let broken = |_| (500, "Can't save");
        // Every file has a folder of its own in there, because two may have the same name.
        let dir = v.st.path(f.n.to_string());
        std::fs::create_dir_all(&dir).map_err(broken)?;
        let at = dir.join(&f.name);
        let mut out = std::fs::File::create(&at).map_err(broken)?;
        let lost = |_| (400, "Incomplete");
        w.go_on(a).map_err(lost)?;
        let (mut body, mut sum, mut b) = (w.body(a.body), Sha256::new(), vec![0; 256 << 10]);
        loop {
            if v.stop.load(Relaxed) || self.stopped() { return Err((403, "Cancelled")) }
            let n = body.read(&mut b).map_err(lost)?;
            if n == 0 { break }
            if *here + n as u64 > f.size { return Err((400, "Longer than announced")) }
            out.write_all(&b[..n]).map_err(broken)?;
            sum.update(&b[..n]);
            *here += n as u64;
            v.done.fetch_add(n as u64, Relaxed);
            *lock(&v.heard) = Instant::now();
        }
        if *here != f.size { return Err((400, "Shorter than announced")) }
        if f.sha256.as_ref().is_some_and(|s| !s.is_empty() && !s.eq_ignore_ascii_case(&hex(&sum.finalize()))) { return Err((422, "Checksum mismatch")) }
        drop(out);
        // So that Windows treats it like anything else that came from somewhere else. Not every drive can keep this.
        let mut mark = at.clone().into_os_string();
        mark.push(":Zone.Identifier");
        let _ = std::fs::write(mark, "[ZoneTransfer]\r\nZoneId=3\r\n");
        v.st.commit(&at).map_err(|_| (500, "Can't save"))
    }
}

fn message(text: &str) -> String { serde_json::json!({ "message": text }).to_string() }
/// If they showed a certificate, it has to be the one they say they have.
fn honest(i: &Info, who: Option<&str>) -> bool { who.is_none_or(|w| i.fingerprint.is_empty() || w.eq_ignore_ascii_case(&i.fingerprint)) }
/// What a device calls itself, short enough to show and with nothing in it that could look like something else.
pub fn called(name: &str) -> String {
    let n: String = name.chars().filter(|c| !c.is_control() && !matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}')).take(40).collect();
    if n.trim().is_empty() { "?".into() } else { n.trim().into() }
}
