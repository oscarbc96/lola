//! A network that goes quiet: nothing is closed, nothing arrives.

use std::{
    io::{Read, Write},
    net::{Shutdown, SocketAddr, TcpListener, TcpStream},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering::SeqCst},
        mpsc,
    },
    time::{Duration, Instant},
};

use client::{ActResult, Action, RequestError, views};
use client::{Connection, LinkState, TimedTls, Transport};
use domain::Role;
use protocol::{ClientMessage, PROTOCOL_VERSION, PairingCode, Secret, ServerMessage};

use crate::support::{ANNA, House, PIN, Phone, STEAK, T1, eventually, now, units_at};

/// Longer than the ping of the server, much shorter than the real limit.
const LIMITS: TimedTls = TimedTls {
    silence: Duration::from_secs(7),
    send: Duration::from_secs(2),
};

/// What the proxy does with the bytes of one direction.
#[derive(Default)]
struct Way {
    /// Connections open now stop forwarding, without closing.
    silenced: AtomicU64,
    /// New ones too.
    silent: AtomicBool,
}

impl Way {
    fn silence(&self) {
        self.silent.store(true, SeqCst);
        self.silenced.fetch_add(1, SeqCst);
    }
}

#[derive(Default)]
struct Ways {
    up: Way,
    down: Way,
    /// Bytes from the server come three at a time.
    trickle: AtomicBool,
}

/// A TCP proxy between a device and the server.
struct Proxy {
    addr: SocketAddr,
    ways: Arc<Ways>,
}

impl Proxy {
    fn new(server: String) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let ways = Arc::new(Ways::default());
        let shared = Arc::clone(&ways);
        std::thread::spawn(move || {
            for client in listener.incoming() {
                let client = client.unwrap();
                let Ok(upstream) = TcpStream::connect(&server) else {
                    continue;
                };
                let up = (
                    client.try_clone().unwrap(),
                    upstream.try_clone().unwrap(),
                    Arc::clone(&shared),
                );
                let down = (upstream, client, Arc::clone(&shared));
                std::thread::spawn(move || pump(up.0, up.1, &up.2, true));
                std::thread::spawn(move || pump(down.0, down.1, &down.2, false));
            }
        });
        Self { addr, ways }
    }

    fn silence(&self) {
        self.ways.up.silence();
        self.ways.down.silence();
    }

    fn speak(&self) {
        self.ways.up.silent.store(false, SeqCst);
        self.ways.down.silent.store(false, SeqCst);
    }

    /// The code of `admin`, but through this proxy.
    fn pairing(&self, admin: &Phone) -> PairingCode {
        let mut code = admin.pairing(Role::Waiter);
        code.server = self.addr.to_string();
        code
    }
}

fn pump(mut from: TcpStream, mut to: TcpStream, ways: &Ways, up: bool) {
    let way = if up { &ways.up } else { &ways.down };
    let born = way.silenced.load(SeqCst);
    let born_silent = way.silent.load(SeqCst);
    let mut buffer = [0; 4096];
    loop {
        let read = from.read(&mut buffer).unwrap_or(0);
        if born_silent || way.silenced.load(SeqCst) != born {
            // Holds both ends open and reads no more.
            loop {
                std::thread::park();
            }
        }
        if read == 0 {
            let _ = to.shutdown(Shutdown::Both);
            return;
        }
        let sent = if !up && ways.trickle.load(SeqCst) {
            buffer[..read].chunks(3).try_for_each(|chunk| {
                std::thread::sleep(Duration::from_millis(100));
                to.write_all(chunk)
            })
        } else {
            to.write_all(&buffer[..read])
        };
        if sent.is_err() {
            return;
        }
    }
}

/// A waiter with the shift started, linked through a proxy with short limits.
fn waiter_behind(admin: &Phone) -> (Phone, Proxy) {
    let server = admin.pairing(Role::Waiter).server;
    let proxy = Proxy::new(server);
    let waiter = Phone::new();
    waiter.gate.limits(LIMITS);
    waiter
        .client
        .pair_with(&proxy.pairing(admin), "Phone")
        .unwrap();
    waiter.idle();
    waiter.request(Action::StartShift {
        staff: ANNA,
        pin: Secret::new(PIN),
    });
    (waiter, proxy)
}

#[test]
fn a_silent_link_is_dropped_and_tried_again() {
    let house = House::new();
    let admin = house.admin();
    let (waiter, proxy) = waiter_behind(&admin);

    let start = Instant::now();
    proxy.silence();
    let before = waiter.gate.connects();
    eventually("offline", || waiter.link() != LinkState::Online);
    assert!(
        start.elapsed() < LIMITS.silence * 3,
        "{:?}",
        start.elapsed()
    );
    eventually("another try", || waiter.gate.connects() > before);

    proxy.speak();
    waiter.idle();
}

#[test]
fn the_real_limits_are_three_pings_and_ten_seconds() {
    let limits = TimedTls::default();
    assert_eq!(limits.silence, Duration::from_secs(15));
    assert_eq!(limits.send, Duration::from_secs(10));
}

#[test]
fn pings_alone_keep_the_link() {
    let house = House::new();
    let admin = house.admin();
    let (waiter, _proxy) = waiter_behind(&admin);
    let before = waiter.gate.connects();

    let start = Instant::now();
    while start.elapsed() < LIMITS.silence * 2 + Duration::from_secs(2) {
        assert_eq!(waiter.link(), LinkState::Online);
        std::thread::sleep(Duration::from_millis(50));
    }
    assert_eq!(waiter.gate.connects(), before);
}

/// The server has the command and the phone never hears it did.
#[test]
fn a_command_before_the_silence_is_applied_once() {
    let house = House::new();
    let admin = house.admin();
    let (waiter, proxy) = waiter_behind(&admin);

    proxy.ways.down.silence();
    waiter.order(T1, &[STEAK]);
    eventually("the server has it", || {
        units_at_admin(&admin) == 1 && waiter.client.queued() == 1
    });
    eventually("offline", || waiter.link() != LinkState::Online);

    proxy.speak();
    waiter.idle();
    let sent = waiter.gate.sent();
    assert!(sent.len() >= 2, "{sent:?}");
    assert_eq!(units_at_admin(&admin), 1);
    eventually("the same state", || waiter.state() == admin.state());
    assert_eq!(waiter.look(|look| units_at(look, T1)).len(), 1);
}

/// The answer to a PIN never arrives: the screen that waits for it hears so,
/// and the PIN can be given again.
#[test]
fn a_shift_asked_before_the_silence_ends_with_an_error() {
    let house = House::new();
    let admin = house.admin();
    let (waiter, proxy) = waiter_behind(&admin);
    let shift = || Action::StartShift {
        staff: ANNA,
        pin: Secret::new(PIN),
    };
    let answers = || waiter.look(|look| look.session.answers);

    proxy.ways.down.silence();
    let before = answers();
    assert_eq!(waiter.act(shift()), ActResult::Requested);
    eventually("the request ends", || answers() > before);
    assert_eq!(answers(), before + 1);
    assert_eq!(
        waiter.look(|look| look.session.last_error),
        Some(RequestError::Offline)
    );

    proxy.speak();
    waiter.request(shift());
}

fn units_at_admin(admin: &Phone) -> usize {
    admin.look(|look| views::table(look, T1).map_or(0, |_| units_at(look, T1).len()))
}

fn greet(app_version: String) -> ClientMessage {
    ClientMessage::Hello {
        protocol: PROTOCOL_VERSION,
        app_version,
        device_time: now(),
    }
}

fn connect(limits: TimedTls, server: &str, code: &PairingCode) -> Box<dyn Connection> {
    limits.connect(server, &code.fingerprint).unwrap()
}

#[test]
fn a_frame_still_arriving_is_not_silence() {
    let house = House::new();
    let code = house.admin_pairing();
    let proxy = Proxy::new(code.server.clone());
    let limits = TimedTls {
        silence: Duration::from_secs(1),
        ..LIMITS
    };
    let mut conn = connect(limits, &proxy.addr.to_string(), &code);

    proxy.ways.trickle.store(true, SeqCst);
    let start = Instant::now();
    conn.send(&greet("0.0.1".to_owned())).unwrap();
    let answer = loop {
        if let Some(answer) = conn.recv(Duration::from_millis(20)).unwrap() {
            break answer;
        }
        assert!(start.elapsed() < Duration::from_secs(30), "no answer");
    };
    assert!(matches!(answer, ServerMessage::Hello { .. }), "{answer:?}");
    assert!(start.elapsed() > limits.silence, "{:?}", start.elapsed());
}

#[test]
fn a_send_nobody_reads_fails_in_time() {
    let house = House::new();
    let code = house.admin_pairing();
    let proxy = Proxy::new(code.server.clone());
    let mut conn = connect(LIMITS, &proxy.addr.to_string(), &code);
    proxy.ways.up.silence();

    let (done, failed) = mpsc::channel();
    std::thread::spawn(move || {
        let big = greet("x".repeat(1024 * 1024));
        // More than any socket buffer holds.
        let failed = (0..256).any(|_| conn.send(&big).is_err());
        let _ = done.send(failed);
    });
    let failed = failed
        .recv_timeout(LIMITS.send * 10)
        .expect("the send still holds the link");
    assert!(failed, "every send went out");
}
