//! Sending files to devices nearby and getting files from them, in the way LocalSend does (https://localsend.org), so a phone only needs that app.
//!
//! It's off until somebody turns it on, and off again the next time Decant is started. While it's off there's no open port, no socket and no thread.
//! Receiving (serve.rs) opens one port and listens for devices that ask who's there. Sending (send.rs) only calls out, and opens none.

mod secure;
mod send;
mod serve;
mod wire;

use crate::proc::{Ctx, Res};
use secure::Me;
pub use send::Sent;
pub use serve::Event;
use serde::{Deserialize, Serialize};
use serve::{Desk, Tell};
use std::net::Ipv4Addr;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;
use wire::{Info, PORT, VERSION};

const FAR: &str = "This address isn't on your own network.";

/// Somebody to send to. `id` is the fingerprint of their certificate, and nobody else can take their place.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Device { id: String, name: String, kind: String, model: String, ip: Ipv4Addr, port: u16 }
impl Device {
    /// `who` is what their certificate says. Without it there's only what they say.
    fn of(i: &Info, ip: Ipv4Addr, who: Option<&str>) -> Option<Self> {
        let id = who.unwrap_or(&i.fingerprint).to_uppercase();
        (id.len() == 64 && id.bytes().all(|b| b.is_ascii_hexdigit())).then(|| Device {
            id, name: serve::called(&i.alias), kind: i.device_type.clone().unwrap_or_default().chars().take(20).collect(), model: serve::called(i.device_model.as_deref().unwrap_or("")).replace('?', ""), ip, port: i.port.unwrap_or(PORT),
        })
    }
}
fn introduce(me: &Me, name: &str, port: Option<u16>) -> Info {
    Info { alias: name.into(), version: VERSION.into(), device_model: Some("Windows".into()), device_type: Some("desktop".into()), fingerprint: me.fingerprint.clone(), port: Some(port.unwrap_or(PORT)), protocol: Some("https".into()), download: false, announce: None }
}
/// What this PC is called, which is what the others see.
fn name() -> String { std::env::var("COMPUTERNAME").ok().filter(|n| !n.is_empty()).unwrap_or_else(|| "PC".into()) }

/// A network this PC is in.
#[derive(Clone, Debug, PartialEq)]
struct Net { ip: Ipv4Addr, bits: u8 }
impl Net {
    fn mask(&self) -> u32 { u32::MAX.checked_shl(32 - self.bits.min(32) as u32).unwrap_or(0) }

    /// Every address in it. In a large one, only the 254 around this PC.
    fn doors(&self) -> Vec<Ipv4Addr> {
        let m = self.mask() | 0xffff_ff00;
        let first = self.ip.to_bits() & m;
        (first + 1..first | !m).map(Ipv4Addr::from_bits).collect()
    }
}
/// Real networks first, which have a way out. The ones virtual machines make only count if there's nothing else.
fn nets() -> Vec<Net> {
    use windows::Win32::NetworkManagement::IpHelper::{GetAdaptersAddresses, GAA_FLAG_INCLUDE_GATEWAYS, GAA_FLAG_SKIP_ANYCAST, GAA_FLAG_SKIP_DNS_SERVER, GAA_FLAG_SKIP_MULTICAST, IF_TYPE_SOFTWARE_LOOPBACK, IF_TYPE_TUNNEL, IP_ADAPTER_ADDRESSES_LH};
    use windows::Win32::NetworkManagement::Ndis::IfOperStatusUp;
    use windows::Win32::Networking::WinSock::{AF_INET, SOCKADDR_IN};
    let mut all = vec![];
    unsafe {
        let mut size = 32u32 << 10;
        for _ in 0..3 {
            // Made of large pieces, because what goes in it has to be lined up.
            let mut room = vec![0u64; size.div_ceil(8) as usize];
            let first = room.as_mut_ptr() as *mut IP_ADAPTER_ADDRESSES_LH;
            let r = GetAdaptersAddresses(AF_INET.0 as u32, GAA_FLAG_INCLUDE_GATEWAYS | GAA_FLAG_SKIP_ANYCAST | GAA_FLAG_SKIP_MULTICAST | GAA_FLAG_SKIP_DNS_SERVER, None, Some(first), &mut size);
            // It says how much it needs.
            if r == 111 { continue }
            if r != 0 { break }
            let mut at = first as *const IP_ADAPTER_ADDRESSES_LH;
            while let Some(a) = at.as_ref() {
                at = a.Next;
                if a.OperStatus != IfOperStatusUp || a.IfType == IF_TYPE_SOFTWARE_LOOPBACK || a.IfType == IF_TYPE_TUNNEL { continue }
                let mut u = a.FirstUnicastAddress as *const windows::Win32::NetworkManagement::IpHelper::IP_ADAPTER_UNICAST_ADDRESS_LH;
                while let Some(one) = u.as_ref() {
                    u = one.Next;
                    let s = one.Address.lpSockaddr as *const SOCKADDR_IN;
                    if s.is_null() || (*s).sin_family != AF_INET { continue }
                    let ip = Ipv4Addr::from((*s).sin_addr.S_un.S_addr.to_ne_bytes());
                    if ip.is_private() || ip.is_link_local() { all.push((a.FirstGatewayAddress.is_null(), Net { ip, bits: one.OnLinkPrefixLength })); }
                }
            }
            break
        }
    }
    if all.iter().any(|n| !n.0) { all.retain(|n| !n.0); }
    all.into_iter().map(|n| n.1).collect()
}
/// Whether an address can only be somebody on the same network.
fn near(ip: Ipv4Addr) -> bool { ip.is_private() || ip.is_link_local() || ip.is_loopback() }

static OPEN: Mutex<Option<Arc<Desk>>> = Mutex::new(None);
fn open() -> MutexGuard<'static, Option<Arc<Desk>>> { OPEN.lock().unwrap_or_else(|p| p.into_inner()) }

/// Whether this PC can be sent to, and what somebody who wants to has to know.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Status { on: bool, name: String, pin: Option<String>, addresses: Vec<String> }
pub fn status() -> Status {
    let desk = open().clone();
    let addresses = desk.as_ref().map_or(vec![], |d| nets().into_iter().map(|n| if d.port == PORT { n.ip.to_string() } else { format!("{}:{}", n.ip, d.port) }).collect());
    Status { on: desk.is_some(), name: name(), pin: desk.and_then(|d| d.code.clone()), addresses }
}
/// Turns receiving on or off. On again while it's on starts over, with another PIN.
pub fn receive(on: bool, pin: bool, folder: PathBuf, tell: impl Fn(Event) + Send + Sync + 'static) -> Res<Status> {
    {
        let mut open = open();
        if let Some(d) = open.take() { d.close(); }
        if on { *open = Some(Desk::open(Me::get()?, &name(), Ipv4Addr::UNSPECIFIED, pin, folder, true, Arc::new(tell) as Tell)?); }
    }
    Ok(status())
}
/// Nothing stays open once Decant is closed.
pub fn leave() { if let Some(d) = open().take() { d.close(); } }
pub fn answer(id: &str, yes: bool) { if let Some(d) = &*open() { d.answer(id, yes); } }
pub fn refuse(id: &str) { if let Some(d) = &*open() { d.refuse(id); } }

/// Looks for devices until it's told to stop, and says so each time there's another.
pub fn look(found: impl Fn(&Device) + Sync, ctx: &Ctx) -> Res {
    let me = Me::get()?;
    let (new, _all) = send::gather();
    let tell = |d: Device| if d.id != me.fingerprint && new(d.clone()) { found(&d) };
    loop {
        if let Some(d) = &*open() { d.seen().into_iter().for_each(tell); }
        send::look(&me, tell, ctx);
        // A phone that has only just been picked up.
        for _ in 0..40 { ctx.check()?; std::thread::sleep(Duration::from_millis(100)); }
    }
}
pub fn meet(typed: &str) -> Res<Device> {
    let (ip, port) = send::address(typed).ok_or("This isn't an address. It looks like 192.168.1.20.")?;
    if !near(ip) { return Err(FAR.into()) }
    send::meet(&*Me::get()?, ip, port, Duration::from_secs(3), &Ctx::quiet())
}
pub fn send(to: &Device, files: &[PathBuf], pin: &str, ctx: &Ctx) -> Res<Sent> {
    let me = Me::get()?;
    send::send(&me, &introduce(&me, &name(), None), to, files, pin, ctx)
}

#[cfg(test)]
mod tests;
