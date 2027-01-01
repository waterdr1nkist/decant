//! Sending. Every connection here goes out from this PC, so nothing has to be open for it.

use super::secure::{fingerprint, Me};
use super::wire::{self, File, Info, Offer, Wire, Yes, PORT};
use super::{near, Device};
use crate::proc::{ext, Ctx, Res};
use rustls::pki_types::ServerName;
use rustls::{ClientConnection, StreamOwned};
use serde::Serialize;
use std::io::{ErrorKind, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// What came of it.
#[derive(Serialize, Clone, Copy, Debug, PartialEq)]
#[serde(tag = "what", rename_all = "camelCase")]
pub enum Sent {
    Done { files: usize },
    /// The other side wants one, or another one.
    Pin { wrong: bool },
}

/// A connection that can be given up on at any time, however long it's quiet.
struct Patient<'a> { s: TcpStream, ctx: &'a Ctx, most: Duration }
impl Patient<'_> {
    fn again<T>(&mut self, mut go: impl FnMut(&mut TcpStream) -> std::io::Result<T>) -> std::io::Result<T> {
        let start = Instant::now();
        loop {
            match go(&mut self.s) {
                Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
                    if self.ctx.check().is_err() { return Err(ErrorKind::ConnectionAborted.into()) }
                    if start.elapsed() > self.most { return Err(ErrorKind::TimedOut.into()) }
                }
                r => return r,
            }
        }
    }
}
impl Read for Patient<'_> { fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> { self.again(|s| s.read(b)) } }
impl Write for Patient<'_> {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> { self.again(|s| s.write(b)) }
    fn flush(&mut self) -> std::io::Result<()> { self.s.flush() }
}

type Line<'a> = Wire<StreamOwned<ClientConnection, Patient<'a>>>;
/// Calls a device, and gives its fingerprint too. With `only`, nobody else can answer in its place.
fn call<'a>(me: &Me, ip: Ipv4Addr, port: u16, only: Option<&str>, soon: Duration, most: Duration, ctx: &'a Ctx) -> std::io::Result<(Line<'a>, String)> {
    let s = TcpStream::connect_timeout(&SocketAddr::from((ip, port)), soon)?;
    s.set_read_timeout(Some(Duration::from_millis(200)))?;
    s.set_write_timeout(Some(Duration::from_millis(200)))?;
    let _ = s.set_nodelay(true);
    let talk = ClientConnection::new(me.client(only).map_err(std::io::Error::other)?, ServerName::IpAddress(std::net::IpAddr::V4(ip).into())).map_err(std::io::Error::other)?;
    // Getting to know each other is quick, or it isn't a device like this.
    let mut tls = StreamOwned::new(talk, Patient { s, ctx, most: soon * 4 });
    while tls.conn.is_handshaking() { tls.conn.complete_io(&mut tls.sock)?; }
    let who = tls.conn.peer_certificates().and_then(|c| c.first()).map(fingerprint).ok_or(ErrorKind::InvalidData)?;
    tls.sock.most = most;
    Ok((Wire::new(tls), who))
}
fn host(d: &Device) -> String { format!("{}:{}", d.ip, d.port) }

/// Asks whoever is at an address who they are, without telling them anything about this PC.
pub fn meet(me: &Me, ip: Ipv4Addr, port: u16, soon: Duration, ctx: &Ctx) -> Res<Device> {
    let go = || -> std::io::Result<Option<Device>> {
        let (mut w, who) = call(me, ip, port, None, soon, Duration::from_secs(3), ctx)?;
        w.ask("GET", &format!("{ip}:{port}"), "/api/localsend/v2/info", &[], "application/json", 0)?;
        w.s.flush()?;
        let s = w.said()?;
        let b = w.all(s.body, 64 << 10)?;
        Ok((s.status == 200).then(|| wire::parse::<Info>(&b).ok()).flatten().and_then(|i| Device::of(&Info { port: Some(port), ..i }, ip, Some(&who))))
    };
    go().ok().flatten().ok_or_else(|| "No device answered there. Check that LocalSend is open on it, and that both are on the same network.".into())
}
/// Introduces this PC to somebody who asked who's there.
pub fn register(me: &Me, info: &Info, d: &Device) -> std::io::Result<()> {
    let ctx = Ctx::quiet();
    let (mut w, _) = call(me, d.ip, d.port, Some(&d.id), Duration::from_secs(1), Duration::from_secs(3), &ctx)?;
    let b = serde_json::to_vec(info)?;
    w.ask("POST", &host(d), "/api/localsend/v2/register", &[], "application/json", b.len() as u64)?;
    w.s.write_all(&b)?;
    w.s.flush()?;
    w.said().map(|_| ())
}

/// Knocks on every door of the networks this PC is in, and says who opens.
pub fn look(me: &Me, found: impl Fn(Device) + Sync, ctx: &Ctx) {
    let nets = super::nets();
    let all: Vec<Ipv4Addr> = nets.iter().take(3).flat_map(|n| n.doors()).filter(|ip| nets.iter().all(|n| n.ip != *ip)).collect();
    let next = AtomicUsize::new(0);
    std::thread::scope(|s| for _ in 0..64.min(all.len()) {
        s.spawn(|| while let Some(ip) = all.get(next.fetch_add(1, Relaxed)) {
            if ctx.check().is_err() { return }
            if let Ok(d) = meet(me, *ip, PORT, Duration::from_millis(500), ctx) { found(d); }
        });
    });
}

fn kind(p: &Path) -> &'static str {
    match ext(p).as_str() {
        "mp4" | "m4v" => "video/mp4", "mov" => "video/quicktime", "mkv" => "video/x-matroska", "webm" => "video/webm", "avi" => "video/x-msvideo", "gif" => "image/gif", "jpg" | "jpeg" => "image/jpeg", "png" => "image/png",
        "webp" => "image/webp", "avif" => "image/avif", "heic" => "image/heic", "mp3" => "audio/mpeg", "m4a" => "audio/mp4", "wav" => "audio/wav", "flac" => "audio/flac", "ogg" | "opus" => "audio/ogg", "pdf" => "application/pdf",
        "txt" | "srt" | "vtt" | "md" => "text/plain", "zip" => "application/zip", _ => "application/octet-stream",
    }
}

pub fn send(me: &Me, info: &Info, d: &Device, files: &[PathBuf], pin: &str, ctx: &Ctx) -> Res<Sent> {
    if !near(d.ip) { return Err(super::FAR.into()) }
    let mut all = vec![];
    for (n, p) in files.iter().enumerate() {
        let about = std::fs::metadata(p).ok().filter(|m| m.is_file()).ok_or("This file was moved or deleted.")?;
        all.push((p, File { id: n.to_string(), file_name: p.file_name().unwrap_or_default().to_string_lossy().into(), size: about.len(), file_type: kind(p).into(), sha256: None }));
    }
    if all.is_empty() { return Err("There's nothing to send.".into()) }
    let of: u64 = all.iter().map(|f| f.1.size).sum();
    let lost = |e: std::io::Error| match ctx.check() { Err(stopped) => stopped, _ => format!("The connection to this device was lost: {e}") };
    let connect = |most: u64| call(me, d.ip, d.port, Some(&d.id), Duration::from_secs(5), Duration::from_secs(most), ctx).map(|w| w.0);

    ctx.progress(None, "Waiting for the other device");
    // Somebody has to pick it up and say yes.
    let mut w = connect(600).map_err(|e| match ctx.check() { Err(stopped) => stopped, _ => format!("This device can't be reached: {e}") })?;
    let offer = serde_json::to_vec(&Offer { info: info.clone(), files: all.iter().map(|f| (f.1.id.clone(), f.1.clone())).collect() }).map_err(|e| e.to_string())?;
    let query = [("pin", pin)];
    let mut go = || -> std::io::Result<_> {
        w.ask("POST", &host(d), "/api/localsend/v2/prepare-upload", if pin.is_empty() { &[] } else { &query }, "application/json", offer.len() as u64)?;
        w.s.write_all(&offer)?;
        w.s.flush()?;
        let s = w.said()?;
        Ok((s.status, w.all(s.body, 8 << 20)?, s.stays))
    };
    // If it's stopped while they're still deciding, hanging up is what tells them, and this is for the ones that don't notice.
    let forget = |id: Option<&str>| {
        let quick = Ctx::quiet();
        let say = || -> std::io::Result<()> {
            let (mut w, _) = call(me, d.ip, d.port, Some(&d.id), Duration::from_secs(1), Duration::from_secs(2), &quick)?;
            w.ask("POST", &host(d), "/api/localsend/v2/cancel", &id.map(|i| ("sessionId", i)).into_iter().collect::<Vec<_>>(), "application/json", 0)?;
            w.s.flush()?;
            w.said().map(|_| ())
        };
        let _ = say();
    };
    let (status, said, stays) = go().map_err(|e| { let e = lost(e); if ctx.check().is_err() { forget(None); } e })?;
    let yes: Yes = match status {
        200 => wire::parse(&said).map_err(|_| "This device gave an answer that makes no sense.")?,
        204 => return Ok(Sent::Done { files: 0 }),
        401 => return Ok(Sent::Pin { wrong: !pin.is_empty() }),
        403 => return Err("The other device declined.".into()),
        409 => return Err("The other device is busy with another transfer. Try again once it's done.".into()),
        429 => return Err("The PIN was wrong too often. Turn receiving off and on again on the other device.".into()),
        n => return Err(format!("The other device couldn't receive this (error {n}).")),
    };

    let (mut done, mut sent, mut open) = (0u64, 0, stays.then_some(w));
    let mut push = || -> Res {
        for (p, f) in &all {
            // They may have left some out.
            let Some(token) = yes.files.get(&f.id) else { done += f.size; continue };
            ctx.check()?;
            let mut w = match open.take() { Some(w) => w, None => connect(60).map_err(lost)? };
            let mut from = std::fs::File::open(p).map_err(|e| format!("Couldn't read {}: {e}", p.display()))?;
            w.ask("POST", &host(d), "/api/localsend/v2/upload", &[("sessionId", &yes.session_id), ("fileId", &f.id), ("token", token)], &f.file_type, f.size).map_err(lost)?;
            let (mut left, mut b) = (f.size, vec![0; 256 << 10]);
            let mut broke = None;
            while left > 0 {
                ctx.check()?;
                let n = Read::take(&mut from, left).read(&mut b).map_err(|e| format!("Couldn't read {}: {e}", p.display()))?;
                if n == 0 { return Err(format!("{} changed while it was being sent.", f.file_name)) }
                // They may have said why before they hung up.
                if let Err(e) = w.s.write_all(&b[..n]) { broke = Some(e); break }
                left -= n as u64;
                done += n as u64;
                ctx.progress(done as f32 / of.max(1) as f32, "Sending");
            }
            if broke.is_none() { broke = w.s.flush().err(); }
            let s = match (w.said(), broke) { (Ok(s), _) => s, (Err(_), Some(e)) | (Err(e), None) => return Err(lost(e)) };
            w.all(s.body, 64 << 10).map_err(lost)?;
            if !(200..300).contains(&s.status) { return Err(if s.status == 403 { "The other device stopped the transfer.".into() } else { format!("The other device couldn't receive this (error {}).", s.status) }) }
            sent += 1;
            if s.stays { open = Some(w); }
        }
        Ok(())
    };
    match push() {
        Ok(()) => Ok(Sent::Done { files: sent }),
        Err(e) => { forget(Some(&yes.session_id)); Err(e) }
    }
}

/// Somebody typed it: `192.168.1.20`, perhaps with a port.
pub fn address(typed: &str) -> Option<(Ipv4Addr, u16)> {
    let t = typed.trim();
    let (ip, port) = t.split_once(':').map_or((t, Some(PORT)), |(a, b)| (a, b.parse().ok()));
    Some((ip.parse().ok()?, port.filter(|p| *p > 0)?))
}

/// The ones found so far, each once.
pub fn gather() -> (impl Fn(Device) -> bool + Sync, Arc<Mutex<Vec<Device>>>) {
    let all = Arc::new(Mutex::new(Vec::<Device>::new()));
    let a = all.clone();
    (move |d: Device| { let mut a = a.lock().unwrap_or_else(|p| p.into_inner()); let new = a.iter().all(|o| o.id != d.id); if new { a.push(d); } new }, all)
}
