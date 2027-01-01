use super::serve::{Ask, Lock, Pin, TRIES};
use super::*;
use std::io::{Read, Write};
use std::net::{IpAddr, TcpListener, TcpStream};
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::{channel, Receiver};

/// Somebody to send to, on this PC only.
struct Other { desk: Arc<Desk>, me: Arc<Me>, said: Mutex<Receiver<Event>>, folder: tempfile::TempDir }
impl Drop for Other { fn drop(&mut self) { self.desk.close(); } }
impl Other {
    fn new(pin: bool) -> Self {
        let (tell, said) = channel();
        let tell = Mutex::new(tell);
        let (me, folder) = (Arc::new(Me::new().unwrap()), tempfile::tempdir().unwrap());
        let desk = Desk::open(me.clone(), "Other", Ipv4Addr::LOCALHOST, pin, folder.path().to_path_buf(), false, Arc::new(move |e| { let _ = tell.lock().unwrap().send(e); })).unwrap();
        Other { desk, me, said: Mutex::new(said), folder }
    }
    fn device(&self) -> Device { Device { id: self.me.fingerprint.clone(), name: "Other".into(), kind: "mobile".into(), model: String::new(), ip: Ipv4Addr::LOCALHOST, port: self.desk.port } }
    fn next(&self) -> Event { self.said.lock().unwrap().recv_timeout(Duration::from_secs(10)).expect("nothing was said") }
    fn asked(&self) -> Ask { match self.next() { Event::Ask(a) => a, e => panic!("{e:?}") } }
    fn over(&self) -> (Vec<PathBuf>, usize, bool) { loop { match self.next() { Event::Over { files, missing, stopped, .. } => return (files, missing, stopped), Event::Going { .. } => {} e => panic!("{e:?}") } } }
    fn files(&self) -> Vec<String> { let mut f: Vec<String> = std::fs::read_dir(self.folder.path()).unwrap().map(|f| f.unwrap().file_name().into_string().unwrap()).collect(); f.sort(); f }
}
fn sender() -> (Me, Info) { let me = Me::new().unwrap(); let i = introduce(&me, "Sam\u{202e}s PC", None); (me, i) }
fn some(d: &std::path::Path, name: &str, n: usize) -> PathBuf { let p = d.join(name); std::fs::write(&p, (0..n).map(|i| (i * 7 % 251) as u8).collect::<Vec<_>>()).unwrap(); p }

#[test]
fn nothing_is_open_until_it_is_turned_on() {
    assert!(OPEN.lock().unwrap().is_none());
    let s = status();
    assert!(!s.on && s.pin.is_none() && s.addresses.is_empty());
    // Answering, stopping and leaving don't open anything either.
    answer("x", true);
    refuse("x");
    leave();
    assert!(!status().on);
    // And once it's closed, its port is anybody's again.
    let o = Other::new(true);
    let port = o.desk.port;
    assert!(TcpListener::bind((Ipv4Addr::LOCALHOST, port)).is_err());
    o.desk.close();
    assert!(TcpListener::bind((Ipv4Addr::LOCALHOST, port)).is_ok());
    assert!(send::meet(&Me::new().unwrap(), Ipv4Addr::LOCALHOST, port, Duration::from_millis(300), &Ctx::silent()).is_err());
}

#[test]
fn files_arrive_after_a_yes_and_replace_nothing() {
    let (o, d, (me, info)) = (Other::new(false), tempfile::tempdir().unwrap(), sender());
    std::fs::write(o.folder.path().join("clip.mp4"), "mine").unwrap();
    std::fs::create_dir(d.path().join("b")).unwrap();
    let files = [some(d.path(), "clip.mp4", 3_000_000), some(d.path(), "empty.txt", 0), some(&d.path().join("b"), "clip.mp4", 10)];
    assert_eq!(send::meet(&me, Ipv4Addr::LOCALHOST, o.desk.port, Duration::from_secs(2), &Ctx::silent()).unwrap(), Device { kind: "desktop".into(), model: "Windows".into(), ..o.device() });
    std::thread::scope(|s| {
        let sent = s.spawn(|| send::send(&me, &info, &o.device(), &files, "", &Ctx::silent()));
        let a = o.asked();
        assert!(a.from == "Sams PC" && a.count == 3 && a.size == 3_000_010 && a.ip == "127.0.0.1" && a.names == ["clip.mp4", "clip.mp4", "empty.txt"], "{a:?}");
        assert_eq!(o.files(), ["clip.mp4"], "nothing is saved before somebody has said yes");
        // Somebody else has to wait.
        let (other, i) = sender();
        assert!(send::send(&other, &i, &o.device(), &files[..1], "", &Ctx::silent()).unwrap_err().starts_with("The other device is busy"));
        o.desk.answer("not this one", true);
        o.desk.answer(&a.id, true);
        assert_eq!(sent.join().unwrap(), Ok(Sent::Done { files: 3 }));
    });
    let (saved, missing, stopped) = o.over();
    assert!(saved.len() == 3 && missing == 0 && !stopped);
    assert_eq!(o.files(), ["clip (1).mp4", "clip (2).mp4", "clip.mp4", "empty.txt"]);
    assert_eq!(std::fs::read(o.folder.path().join("clip.mp4")).unwrap(), b"mine");
    assert!(saved.iter().any(|p| std::fs::read(p).unwrap() == std::fs::read(&files[0]).unwrap()));
    // Windows knows that it came from somewhere else.
    assert!(std::fs::read_to_string(format!("{}:Zone.Identifier", saved[0].display())).is_ok_and(|t| t.contains("ZoneId=3")));
    // And now it's somebody else's turn.
    std::thread::scope(|s| {
        let sent = s.spawn(|| send::send(&me, &info, &o.device(), &files[..1], "", &Ctx::silent()));
        o.desk.answer(&o.asked().id, false);
        assert_eq!(sent.join().unwrap().unwrap_err(), "The other device declined.");
    });
    assert_eq!(o.files().len(), 4);
}

#[test]
fn the_pin_has_to_be_right() {
    let here = IpAddr::from([192, 168, 1, 5]);
    let l = Lock::new(Some("123456".into()));
    assert_eq!([l.check(here, None), l.check(here, Some("")), l.check(here, Some("123457")), l.check(here, Some("123456"))], [Pin::Missing, Pin::Missing, Pin::Wrong, Pin::Right]);
    // Starting over after the right one.
    for _ in 0..TRIES { assert_eq!(l.check(here, Some("000000")), Pin::Wrong); }
    assert_eq!([l.check(here, Some("123456")), l.check(here, None)], [Pin::TooOften, Pin::TooOften]);
    assert_eq!(l.check(IpAddr::from([192, 168, 1, 6]), Some("123456")), Pin::Right, "only they have to wait");
    assert_eq!(Lock::new(None).check(here, None), Pin::Right);

    // The same from one device to another.
    let (o, d, (me, info)) = (Other::new(true), tempfile::tempdir().unwrap(), sender());
    let files = [some(d.path(), "a.txt", 5)];
    let code = o.desk.code.clone().unwrap();
    let wrong = if code == "000000" { "111111" } else { "000000" };
    let send = |pin: &str| send::send(&me, &info, &o.device(), &files, pin, &Ctx::silent());
    assert_eq!(send(""), Ok(Sent::Pin { wrong: false }));
    assert_eq!(send(wrong), Ok(Sent::Pin { wrong: true }));
    assert!(o.said.lock().unwrap().try_recv().is_err(), "nobody is bothered before the PIN is right");
    std::thread::scope(|s| {
        let sent = s.spawn(|| send(&code));
        o.desk.answer(&o.asked().id, true);
        assert_eq!(sent.join().unwrap(), Ok(Sent::Done { files: 1 }));
    });
    o.over();
    for _ in 0..TRIES { send(wrong).unwrap(); }
    assert!(send(&code).unwrap_err().starts_with("The PIN was wrong too often."));
}

#[test]
fn either_side_can_stop() {
    let (o, d, (me, info)) = (Other::new(false), tempfile::tempdir().unwrap(), sender());
    let files = [some(d.path(), "a.bin", 20_000_000)];
    // The sender, before there's an answer.
    let cancel = Arc::new(AtomicBool::new(false));
    std::thread::scope(|s| {
        let c = Ctx::new(cancel.clone(), |_, _| {});
        let sent = { let (me, info, files, o) = (&me, &info, &files, &o); s.spawn(move || send::send(me, info, &o.device(), files, "", &c)) };
        let id = o.asked().id;
        cancel.store(true, std::sync::atomic::Ordering::Relaxed);
        assert_eq!(sent.join().unwrap().unwrap_err(), crate::proc::CANCELLED);
        assert!(matches!(o.next(), Event::Gone { id: i } if i == id));
    });
    // The sender, in the middle.
    let cancel = Arc::new(AtomicBool::new(false));
    std::thread::scope(|s| {
        let stop = cancel.clone();
        let c = Ctx::new(cancel.clone(), move |f, _| if f.is_some_and(|f| f > 0.2) { stop.store(true, std::sync::atomic::Ordering::Relaxed) });
        let sent = { let (me, info, files, o) = (&me, &info, &files, &o); s.spawn(move || send::send(me, info, &o.device(), files, "", &c)) };
        o.desk.answer(&o.asked().id, true);
        assert_eq!(sent.join().unwrap().unwrap_err(), crate::proc::CANCELLED);
        let (saved, missing, _) = o.over();
        assert!(saved.is_empty() && missing == 1);
    });
    assert!(o.files().is_empty(), "nothing is left of it: {:?}", o.files());
    // The receiver, once it's going.
    std::thread::scope(|s| {
        let sent = s.spawn(|| send::send(&me, &info, &o.device(), &files, "", &Ctx::new(Arc::default(), |f, _| if f.is_some() { std::thread::sleep(Duration::from_millis(20)) })));
        let id = o.asked().id;
        o.desk.answer(&id, true);
        while !matches!(o.next(), Event::Going { done, .. } if done > 0) {}
        o.desk.refuse(&id);
        assert!(sent.join().unwrap().is_err());
        assert!(o.over().2);
    });
    assert!(o.files().is_empty());
}

/// Says anything at all, as somebody who doesn't play by the rules would.
fn raw(o: &Other, me: &Me, head: &str, body: &[u8]) -> (u16, String) {
    let s = TcpStream::connect((Ipv4Addr::LOCALHOST, o.desk.port)).unwrap();
    let name = rustls::pki_types::ServerName::IpAddress(IpAddr::V4(Ipv4Addr::LOCALHOST).into());
    let mut w = wire::Wire::new(rustls::StreamOwned::new(rustls::ClientConnection::new(me.client(None).unwrap(), name).unwrap(), s));
    w.s.write_all(format!("{head} HTTP/1.1\r\nContent-Length: {}\r\n\r\n", body.len()).as_bytes()).unwrap();
    w.s.write_all(body).unwrap();
    w.s.flush().unwrap();
    let s = w.said().unwrap();
    let b = w.all(s.body, 1 << 20).unwrap();
    (s.status, String::from_utf8(b).unwrap())
}
#[test]
fn nobody_can_save_what_was_not_agreed() {
    let (o, (me, info)) = (Other::new(false), sender());
    let offer = |name: &str, size: u64, sum: Option<&str>| serde_json::to_vec(&serde_json::json!({ "info": info, "files": { "f": { "id": "f", "fileName": name, "size": size, "fileType": "", "sha256": sum } } })).unwrap();
    const PREPARE: &str = "POST /api/localsend/v2/prepare-upload";
    // Agrees to one file, and gives what it takes to send it.
    let agree = |name: &str, size: u64, sum: Option<&str>| std::thread::scope(|s| {
        let said = s.spawn(|| raw(&o, &me, PREPARE, &offer(name, size, sum)));
        o.desk.answer(&o.asked().id, true);
        let (status, json) = said.join().unwrap();
        assert_eq!(status, 200);
        let y: wire::Yes = wire::parse(json.as_bytes()).unwrap();
        (y.session_id, y.files["f"].clone())
    });
    let upload = |id: &str, token: &str, b: &[u8]| raw(&o, &me, &format!("POST /api/localsend/v2/upload?sessionId={id}&fileId=f&token={token}"), b).0;

    assert_eq!(upload("a", "b", b"hello"), 403, "nobody agreed to anything");
    let (id, token) = agree(r"..\..\evil.txt", 5, None);
    assert_eq!([upload(&id, "wrong", b"hello"), upload("wrong", &token, b"hello")], [403, 403]);
    assert_eq!(raw(&o, &me, &format!("POST /api/localsend/v2/upload?sessionId={id}"), b"").0, 400);
    assert_eq!(upload(&id, &token, b"hello"), 200);
    assert_eq!(o.over().0, [o.folder.path().join("evil.txt")]);
    assert_eq!(upload(&id, &token, b"hello"), 403, "only once");
    // Longer, shorter and something else than was announced.
    for (body, sum, status) in [(&b"hello!"[..], None, 400), (b"hell", None, 400), (b"hello", Some("00"), 422)] {
        let (id, token) = agree("b.txt", 5, sum);
        assert_eq!(upload(&id, &token, body), status);
        let (saved, missing, _) = o.over();
        assert!(saved.is_empty() && missing == 1);
    }
    let (id, token) = agree("c.txt", 5, Some("2CF24DBA5FB0A30E26E83B2AC5B9E29E1B161E5C1FA7425E73043362938B9824"));
    assert_eq!(upload(&id, &token, b"hello"), 200);
    o.over();
    assert_eq!(o.files(), ["c.txt", "evil.txt"]);

    // Somebody who says that they're somebody else, and things that aren't there.
    let liar = serde_json::to_vec(&Info { fingerprint: o.me.fingerprint.clone(), ..info.clone() }).unwrap();
    assert_eq!(raw(&o, &me, "POST /api/localsend/v2/register", &liar).0, 403);
    assert_eq!(raw(&o, &me, "POST /api/localsend/v2/register", &serde_json::to_vec(&info).unwrap()).0, 200);
    assert_eq!(o.desk.seen().iter().map(|d| d.id.as_str()).collect::<Vec<_>>(), [me.fingerprint.as_str()]);
    assert_eq!([raw(&o, &me, PREPARE, b"{").0, raw(&o, &me, "GET /../../secret", b"").0, raw(&o, &me, PREPARE, &serde_json::to_vec(&serde_json::json!({ "info": info, "files": {} })).unwrap()).0], [400, 404, 204]);
    // Without encryption there's no answer at all.
    let mut s = TcpStream::connect((Ipv4Addr::LOCALHOST, o.desk.port)).unwrap();
    s.write_all(b"GET /api/localsend/v2/info HTTP/1.1\r\n\r\n").unwrap();
    let mut b = vec![];
    let _ = s.read_to_end(&mut b);
    assert!(!String::from_utf8_lossy(&b).contains("Other"));
}

#[test]
fn a_device_cannot_be_replaced_by_another() {
    let (o, d, (me, info)) = (Other::new(false), tempfile::tempdir().unwrap(), sender());
    let e = send::send(&me, &info, &Device { id: "AB".repeat(32), ..o.device() }, &[some(d.path(), "a.txt", 5)], "", &Ctx::silent()).unwrap_err();
    assert!(e.starts_with("This device can't be reached"), "{e}");
    assert!(o.said.lock().unwrap().try_recv().is_err());
}

#[test]
fn only_the_same_network_counts() {
    for (ip, yes) in [([192, 168, 1, 5], true), ([10, 0, 0, 1], true), ([172, 16, 0, 1], true), ([169, 254, 3, 4], true), ([8, 8, 8, 8], false), ([172, 32, 0, 1], false), ([0, 0, 0, 0], false)] { assert_eq!(near(ip.into()), yes, "{ip:?}"); }
    let n = Net { ip: [192, 168, 1, 77].into(), bits: 24 };
    let all = n.doors();
    assert!(all.len() == 254 && all[0] == Ipv4Addr::new(192, 168, 1, 1) && all[253] == Ipv4Addr::new(192, 168, 1, 254));
    assert_eq!(Net { bits: 30, ..n.clone() }.doors().len(), 2);
    // A large one isn't gone through as a whole.
    assert_eq!(Net { bits: 16, ..n }.doors().len(), 254);
    for (typed, to) in [(" 192.168.1.20 ", Some(([192, 168, 1, 20], 53317))), ("192.168.1.20:8080", Some(([192, 168, 1, 20], 8080))), ("192.168.1", None), ("phone", None), ("1.2.3.4:0", None), ("1.2.3.4:99999", None), ("", None)] {
        assert_eq!(send::address(typed), to.map(|(ip, p)| (Ipv4Addr::from(ip), p)), "{typed}");
    }
    assert_eq!(meet("8.8.8.8").unwrap_err(), FAR);
}
