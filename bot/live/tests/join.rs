//! The joined program whole, the feed included: frames over TLS on loopback into the first thread, the core, the hands, a made
//! exchange and the safety program, in made time (the engine's clock is moved through its offset to the exchange). The exchange's
//! own count of orders and positions judges. Spec 17's trade goes from the frame to flat; a cut of the feed, a cut of the orders'
//! connections and a kill, each with a lot open, end flat; `dry` and `live` over the same tape send the same orders.

#![cfg(target_os = "linux")]

#[path = "../../guard/tests/fake/mod.rs"]
mod fake;
#[path = "../../wire/tests/made_key/mod.rs"]
mod made_key;

use alpha_bot::coin::Rules;
use alpha_bot::main_loop::{Bot, Settings};
use alpha_bot::size::Risk;
use alpha_bot::types::{Act, Coin, Kind, Note, Out, OwnStop, Px, Qty, Side, Timed, E8, NS_IN_MS};
use alpha_bot_guard::{Answer, Guard, Lane, Rest, Said};
use alpha_bot_hands::link::{Got, Link, Maker, Want};
use alpha_bot_hands::pulse::{Beat, Pulse, Reply};
use alpha_bot_hands::state::State;
use alpha_bot_hands::Tick;
use alpha_bot_hands::{Hands, Trouble};
use alpha_bot_live::clock::now_ns;
use alpha_bot_live::conn::Conn;
use alpha_bot_live::core::{Core, Dry, LiveCore};
use alpha_bot_live::engine::{Cmd, Engine, LinkWhat, Rec, Shared};
use alpha_bot_live::live::{Keep, Live, OnDisk, Waited};
use alpha_bot_live::parse::Symbols;
use alpha_bot_live::ring::{ring, Consumer};
use alpha_bot_live::trades::{Row, What};
use alpha_bot_wire::{recover, Account, Coins, Contract, Symbol};
use fake::Exchange;
use rustls::pki_types::{PrivateKeyDer, PrivatePkcs8KeyDer};
use rustls::{ClientConfig, RootCertStore, ServerConfig, ServerConnection, StreamOwned};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::collections::VecDeque;
use std::io::{self, Read, Write};
use std::net::TcpListener;
use std::path::Path;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::mpsc::{channel, sync_channel, RecvTimeoutError, Sender, SyncSender};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

struct Counting;

thread_local! {
    static COUNTING: Cell<bool> = const { Cell::new(false) };
    static ASKED: Cell<u64> = const { Cell::new(0) };
}

fn note_alloc() {
    let _ = COUNTING.try_with(|c| {
        if c.get() {
            ASKED.with(|a| a.set(a.get() + 1));
        }
    });
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        note_alloc();
        System.alloc(l)
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        System.dealloc(p, l)
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        note_alloc();
        System.realloc(p, l, n)
    }
}

#[global_allocator]
static A: Counting = Counting;

/// What the made side allocates is not the program's.
struct Off(bool);

impl Off {
    fn new() -> Off {
        Off(COUNTING.replace(false))
    }
}

impl Drop for Off {
    fn drop(&mut self) {
        COUNTING.set(self.0);
    }
}

type World0 = Arc<Mutex<Exchange>>;

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap()
}

struct FakeLink {
    x: World0,
    /// `None` = the account's stream.
    conn: Option<usize>,
}

impl Waited for FakeLink {
    fn waited(&self) -> Option<std::os::fd::RawFd> {
        None
    }
}

impl Link for FakeLink {
    fn send(&mut self, text: &[u8]) -> io::Result<()> {
        let _off = Off::new();
        let mut x = lock(&self.x);
        let conn = self.conn.expect("nothing is sent on the stream");
        if x.conns[conn].cut {
            return Err(io::ErrorKind::BrokenPipe.into());
        }
        x.send(conn, std::str::from_utf8(text).unwrap());
        Ok(())
    }

    fn ping(&mut self) -> io::Result<()> {
        let _off = Off::new();
        if let Some(conn) = self.conn {
            lock(&self.x).ping(conn);
        }
        Ok(())
    }

    fn poll(&mut self, mut on: impl FnMut(&[u8])) -> io::Result<bool> {
        let got = {
            let _off = Off::new();
            let mut x = lock(&self.x);
            match self.conn {
                Some(c) => x.receive(c),
                None => {
                    let now = x.now;
                    x.events().map(|mut e| {
                        if now % 500 == 0 {
                            e.push("{\"e\":\"pong\"}".into());
                        }
                        e
                    })
                }
            }
        };
        let got = got.ok_or(io::ErrorKind::ConnectionReset)?;
        for text in &got {
            on(text.as_bytes());
        }
        Ok(!got.is_empty())
    }
}

/// Connections take 20 ms to make, lists 10 ms to come.
struct FakeMaker {
    signer: Option<&'static Account>,
    x: World0,
    asked: VecDeque<(i64, Want)>,
}

impl Maker for FakeMaker {
    type Link = FakeLink;

    fn signer(&mut self, account: &'static Account) {
        self.signer = Some(account);
    }

    fn want(&mut self, what: Want) -> bool {
        let _off = Off::new();
        let wait = if matches!(what, Want::Get(..) | Want::Rest { .. }) {
            10
        } else {
            20
        };
        let due = lock(&self.x).now + wait;
        self.asked.push_back((due, what));
        true
    }

    fn got(&mut self) -> Option<Got<FakeLink>> {
        let _off = Off::new();
        let now = lock(&self.x).now;
        let at = self.asked.iter().position(|a| a.0 <= now)?;
        let (_, want) = self.asked.remove(at)?;
        let link = |conn| FakeLink {
            x: self.x.clone(),
            conn,
        };
        Some(match want {
            Want::Api(i) => {
                let c = lock(&self.x).connect();
                Got::Api(i, link(Some(c)))
            }
            Want::Stream(_) => {
                lock(&self.x).open_stream();
                Got::Stream(link(None))
            }
            Want::Get(list, path, round) => {
                let path = std::str::from_utf8(path.as_bytes()).unwrap().to_string();
                let (status, body) = lock(&self.x).rest("GET", &path);
                assert_eq!(status, 200);
                Got::List(list, round, body.into_bytes())
            }
            Want::Rest {
                post,
                path,
                key,
                at_ms,
                ..
            } => {
                let path = std::str::from_utf8(path.as_bytes()).unwrap().to_string();
                let method = if post { "POST" } else { "DELETE" };
                // the exchange's time is asked unsigned, its answer comes as the code
                let (status, code) = if path == alpha_bot_net::skew::PATH {
                    (200, lock(&self.x).now)
                } else {
                    // the real maker stamps and signs as it sends
                    let mut signed = path.clone().into_bytes();
                    let at = u64::try_from(at_ms).unwrap();
                    recover::stamp(self.signer.unwrap(), at, &mut signed);
                    let signed = String::from_utf8(signed).unwrap();
                    let status = lock(&self.x).rest(method, &signed).0;
                    (status, if status == 200 { 0 } else { -1 })
                };
                Got::Rest {
                    key,
                    post,
                    status,
                    code,
                }
            }
        })
    }
}

#[derive(Default)]
struct Wire {
    beats: VecDeque<Vec<u8>>,
    replies: VecDeque<Reply>,
}

struct FakePulse(Arc<Mutex<Wire>>);

impl Pulse for FakePulse {
    fn beat(&mut self, beat: &[u8]) -> Beat {
        let _off = Off::new();
        lock(&self.0).beats.push_back(beat.to_vec());
        Beat::Sent
    }

    fn reply(&mut self) -> Option<Reply> {
        lock(&self.0).replies.pop_front()
    }
}

struct GuardRest(World0, VecDeque<(Lane, io::Result<Answer>)>);

impl Rest for GuardRest {
    fn start(&mut self, lane: Lane, method: &'static str, path: String) {
        let (status, body) = lock(&self.0).rest(method, &path);
        let answer = Answer {
            status,
            body: body.into_bytes(),
            ..Answer::default()
        };
        self.1.push_back((lane, Ok(answer)));
    }

    fn done(&mut self) -> Option<(Lane, io::Result<Answer>)> {
        self.1.pop_front()
    }
}

/// The state file in memory: what a killed run leaves.
#[derive(Clone, Default)]
struct Saved(Arc<Mutex<Option<State>>>);

impl Keep for Saved {
    fn offer(&mut self, state: &State) -> bool {
        *lock(&self.0) = Some(*state);
        true
    }

    fn last(&mut self, state: &State) -> io::Result<()> {
        *lock(&self.0) = Some(*state);
        Ok(())
    }
}

const TICK: Px = 1_000;
const NAME: &str = "C000USDT";
const START_MS: i64 = 1_800_000_000_000;

/// A feed over TLS on loopback: each connection serves what its sender gives, and dies with its sender.
struct Feed {
    listener: TcpListener,
    server: Arc<ServerConfig>,
    client: Arc<ClientConfig>,
}

impl Feed {
    fn new() -> Feed {
        let cert = rcgen::generate_simple_self_signed(vec!["localhost".to_string()]).unwrap();
        let der = cert.cert.der().clone();
        let key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(cert.key_pair.serialize_der()));
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let server = ServerConfig::builder_with_provider(provider.clone())
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(vec![der.clone()], key)
            .unwrap();
        let mut roots = RootCertStore::empty();
        roots.add(der).unwrap();
        let client = ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_root_certificates(roots)
            .with_no_client_auth();
        Feed {
            listener: TcpListener::bind("localhost:0").unwrap(),
            server: Arc::new(server),
            client: Arc::new(client),
        }
    }

    fn connect(&self) -> (Conn, Sender<Vec<u8>>) {
        let port = self.listener.local_addr().unwrap().port();
        let listener = self.listener.try_clone().unwrap();
        let server = self.server.clone();
        let (send, batches) = channel::<Vec<u8>>();
        std::thread::spawn(move || {
            let (sock, _) = listener.accept().unwrap();
            sock.set_nodelay(true).unwrap();
            let tls = ServerConnection::new(server).unwrap();
            let mut s = StreamOwned::new(tls, sock);
            let mut request = Vec::new();
            let mut byte = [0u8; 1];
            while !request.ends_with(b"\r\n\r\n") {
                s.read_exact(&mut byte).unwrap();
                request.push(byte[0]);
            }
            s.write_all(b"HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\n\r\n")
                .unwrap();
            for b in batches {
                if s.write_all(&b).and_then(|()| s.flush()).is_err() {
                    return;
                }
            }
        });
        let conn = Conn::open("localhost", port, "/stream", self.client.clone(), true).unwrap();
        (conn, send)
    }
}

/// The coin of `lines split`'s other group: heard, and never given rules.
const OTHER: &str = "C001USDT";

/// One trade in a server's text frame.
fn frame(id: u64, t: i64, px: Px, taker_buy: bool) -> Vec<u8> {
    frame_of(NAME, id, t, px, taker_buy)
}

fn frame_of(name: &str, id: u64, t: i64, px: Px, taker_buy: bool) -> Vec<u8> {
    let text = format!(
        r#"{{"stream":"x@trade","data":{{"e":"trade","E":{t},"T":{t},"s":"{name}","t":{id},"p":"{}.{:08}","q":"1000","X":"MARKET","m":{}}}}}"#,
        px / E8,
        px % E8,
        !taker_buy
    );
    let mut out = vec![0x81];
    if text.len() < 126 {
        out.push(text.len() as u8);
    } else {
        out.push(126);
        out.extend_from_slice(&(text.len() as u16).to_be_bytes());
    }
    out.extend_from_slice(text.as_bytes());
    out
}

/// What the thread's log told.
#[derive(Default)]
struct Told {
    /// Lines replaced or moved.
    replaced: u32,
    prints: u64,
    closed: u64,
    alarms: Vec<Trouble>,
    /// Rows of the record that say a lot of the run before was sold.
    restart_rows: Vec<(What, Qty)>,
    rows: Vec<Row>,
    /// How each own stop ended.
    own_ends: Vec<&'static str>,
    /// `lines split`: `(group, shut)`.
    groups: Vec<(u8, bool)>,
}

/// The program's first thread with `C` in it, its feed, the exchange and the safety program, one millisecond at a time.
struct World<C: LiveCore> {
    x: World0,
    engine: Engine<C>,
    log: Consumer<Rec>,
    cmds: SyncSender<Cmd>,
    shared: Arc<Shared>,
    server: Feed,
    feed: Option<Sender<Vec<u8>>>,
    /// `lines split 2`: the second line of the coin's group, and the two lines of the other group.
    twin: Option<Sender<Vec<u8>>>,
    others: Vec<Sender<Vec<u8>>>,
    other_id: u64,
    wire: Arc<Mutex<Wire>>,
    guard: Guard<GuardRest>,
    fired: u32,
    told: Told,
    now: i64,
    id: u64,
}

impl<C: LiveCore> World<C> {
    fn new(x: World0, wire: Arc<Mutex<Wire>>, core: C, now: i64, id: u64) -> World<C> {
        World::with_past(x, wire, core, now, id, true)
    }

    /// `past` = the past of the coins is given at the start.
    fn with_past(
        x: World0,
        wire: Arc<Mutex<Wire>>,
        core: C,
        now: i64,
        id: u64,
        past: bool,
    ) -> World<C> {
        World::on_lines(x, wire, core, now, id, past, false)
    }

    /// `split` = as `lines split 2` stands: the coin on lines 0 and 1, [`OTHER`] on lines 2 and 3.
    fn on_lines(
        x: World0,
        wire: Arc<Mutex<Wire>>,
        core: C,
        now: i64,
        id: u64,
        past: bool,
        split: bool,
    ) -> World<C> {
        let mut sym = Symbols::default();
        sym.insert(NAME.as_bytes()).unwrap();
        let lines = if split {
            sym.insert(OTHER.as_bytes()).unwrap();
            4
        } else {
            1
        };
        let shared = Arc::new(Shared::default());
        let (producer, log) = ring::<Rec>(1 << 12);
        let (cmds, rx) = sync_channel(8);
        let mut engine = Engine::new(sym, core, producer, shared.clone(), rx, lines, false);
        // a moved line takes its place at its first print (`lines_pick`)
        engine = engine.with_move_ns(0);
        if split {
            engine = engine.with_split([(0, 0), (1, 1)]);
        }
        let server = Feed::new();
        let mut world = World {
            guard: Guard::new(
                GuardRest(x.clone(), VecDeque::new()),
                made_key::account(),
                500 * E8,
            ),
            x,
            engine,
            log,
            cmds,
            shared,
            server,
            feed: None,
            twin: None,
            others: Vec::new(),
            other_id: 0,
            wire,
            fired: 0,
            told: Told::default(),
            now,
            id,
        };
        let rules = Rules::new(TICK, E8 / 10, 5 * E8, true, false, Some(TICK));
        let given = world.cmds.send(Cmd::Rules {
            coin: Coin(0),
            rules,
            old: false,
        });
        assert!(given.is_ok());
        if past {
            assert!(world.cmds.send(Cmd::PastIn).is_ok());
        }
        world.connect();
        if split {
            world.twin = Some(world.line(1));
            world.others = vec![world.line(2), world.line(3)];
        }
        world
    }

    fn connect(&mut self) {
        self.feed = Some(self.line(0));
    }

    fn line(&mut self, slot: usize) -> Sender<Vec<u8>> {
        let (conn, send) = self.server.connect();
        let given = self.cmds.send(Cmd::Link {
            slot,
            conn: Box::new(conn),
        });
        assert!(given.is_ok());
        send
    }

    /// One print of [`OTHER`] on both lines of its group, heard before this returns.
    fn other(&mut self) {
        self.other_id += 1;
        let heard = self.told.prints;
        for line in &self.others {
            line.send(frame_of(OTHER, self.other_id, self.now, p(100_000), true))
                .unwrap();
        }
        let started = Instant::now();
        while self.told.prints == heard {
            self.step(0);
            assert!(started.elapsed() < Duration::from_secs(10), "a print lost");
        }
    }

    /// One turn of the first thread, its clock reading `past` ns after the made millisecond.
    fn step(&mut self, past: i64) {
        self.shared
            .offset_ns
            .store(self.now * NS_IN_MS + past - now_ns(), Relaxed);
        COUNTING.set(true);
        self.engine.step();
        COUNTING.set(false);
        while let Some(r) = self.log.pop() {
            if std::env::var_os("DBG").is_some() && !matches!(r, Rec::Print(_)) {
                eprintln!("{} {r:?}", self.now - START_MS);
            }
            match r {
                Rec::Print(_) => self.told.prints += 1,
                Rec::Note {
                    note: Note::Closed { .. },
                    ..
                } => self.told.closed += 1,
                Rec::Alarm { what, .. } => self.told.alarms.push(what),
                Rec::Own { shot, .. } => self.told.own_ends.push(shot.status),
                Rec::Group { group, shut, .. } => self.told.groups.push((group, shut)),
                Rec::Link {
                    what: LinkWhat::Replaced,
                    ..
                } => self.told.replaced += 1,
                Rec::Row(r) => {
                    if r.flags == "market restart" {
                        self.told.restart_rows.push((r.what, r.qty));
                    }
                    self.told.rows.push(r);
                }
                _ => {}
            }
        }
    }

    fn guard_turn(&mut self) {
        let at = self.now * NS_IN_MS;
        let beats: Vec<Vec<u8>> = lock(&self.wire).beats.drain(..).collect();
        for beat in beats {
            if let Some(reply) = self.guard.beat(&beat, at) {
                lock(&self.wire).replies.push_back(reply);
            }
        }
        let fired = &mut self.fired;
        let now = Tick { at, mono: at };
        self.guard.tick(now, &mut |said| match said {
            Said::Fired(_) => *fired += 1,
            Said::Flat => {}
            Said::Failing(what) => panic!("the guard: {what}"),
        });
    }

    /// One ms: the exchange and its prints, the program, the safety program. With the feed cut the exchange trades on unheard.
    fn ms(&mut self, prints: &[(Px, bool)]) {
        self.now += 1;
        {
            let mut x = lock(&self.x);
            x.advance(self.now);
            for &(px, _) in prints {
                x.print(0, px);
            }
        }
        // What is due by the clock goes first, later within the millisecond than any print of an earlier one was heard.
        self.step(NS_IN_MS / 2);
        let heard = self.told.prints;
        let mut sent = 0;
        if let Some(feed) = &self.feed {
            for &(px, taker_buy) in prints {
                self.id += 1;
                let bytes = frame(self.id, self.now, px, taker_buy);
                if let Some(twin) = &self.twin {
                    twin.send(bytes.clone()).unwrap();
                }
                feed.send(bytes).unwrap();
                sent += 1;
            }
        }
        let started = Instant::now();
        while self.told.prints < heard + sent {
            self.step(0);
            assert!(started.elapsed() < Duration::from_secs(10), "a print lost");
        }
        self.guard_turn();
        // often enough that its lines are never silent for the 15 s of real time
        if self.now % 250 == 0 && !self.others.is_empty() {
            self.other();
        }
    }

    fn run_ms(&mut self, n: i64) {
        for _ in 0..n {
            self.ms(&[]);
        }
    }

    /// One print of the tape at the millisecond `to`.
    fn at(&mut self, to: i64, px: Px) {
        self.print_at(to, px, true);
    }

    /// The same with the taker's side: the simulator fills a resting buy by a taker's sell only.
    fn print_at(&mut self, to: i64, px: Px, taker_buy: bool) {
        while self.now < to - 1 {
            self.ms(&[]);
        }
        self.ms(&[(px, taker_buy)]);
    }

    /// Spec 17's trade up to the fall that fills its take, told as `bot/guard/tests/whole.rs` tells it: the lot is open.
    fn open_the_lot(&mut self) -> i64 {
        self.open_at(START_MS + 1_200_000 - 52_196)
    }

    /// The same trade with its rise from `h`.
    fn open_at(&mut self, h: i64) -> i64 {
        // the tape was told with no road: with one the post-only entry arrives after the price is back above it
        lock(&self.x).road = 0;
        let mut t = self.now + 250;
        while t < h + 52_196 {
            self.at(t, p(98_501));
            t += 250;
        }
        // from here on the start is long done: no turn of the program may allocate
        ASKED.set(0);
        for (ms, px) in [
            (52_196, 98_501),
            (53_182, 99_000),
            (53_195, 102_350),
            (53_196, 103_510),
        ] {
            self.at(h + ms, p(px));
        }
        self.ms(&[(p(103_530), true), (p(96_600), false)]);
        for (ms, px) in [
            (53_199, 104_000),
            (53_200, 104_060),
            (53_201, 104_130),
            (53_204, 104_338),
        ] {
            self.at(h + ms, p(px));
        }
        h
    }

    fn end_the_trade(&mut self, h: i64) {
        for (ms, px, taker_buy) in [
            (53_206, 104_487, true),
            (53_212, 100_187, false),
            (53_216, 100_100, false),
            (53_230, 100_100, false),
        ] {
            self.print_at(h + ms, p(px), taker_buy);
        }
        let mut px = p(100_000);
        let mut t = h + 53_250;
        while t < h + 70_000 {
            self.print_at(t, px, t % 500 == 0);
            px = if t < h + 56_600 {
                px - p(380)
            } else {
                (px + p(150)).min(p(96_600))
            };
            t += 250;
        }
    }

    fn held(&self) -> bool {
        lock(&self.x)
            .positions
            .iter()
            .any(|p| p[0].qty != 0 || p[1].qty != 0)
    }

    /// (market, buy, price, quantity) of every order the exchange got.
    fn orders(&self) -> Vec<(bool, bool, Px, Qty)> {
        lock(&self.x)
            .orders
            .iter()
            .map(|o| (o.market, o.buy, o.px, o.qty))
            .collect()
    }

    fn assert_flat_and_unfired(&self) {
        let x = lock(&self.x);
        let kinds: Vec<_> = x
            .orders
            .iter()
            .map(|o| (o.market, o.buy, o.status))
            .collect();
        assert!(x.flat(), "{kinds:?} {:?}", self.told.alarms);
        assert!(self.fired == 0 && x.guard_orders == 0, "the guard sold");
        drop(x);
        self.assert_every_order_in_one_row();
    }

    /// Each order the core gave has its last row, and one only: filled, not filled, refused or held back.
    fn assert_every_order_in_one_row(&self) {
        let rows = &self.told.rows;
        let tally = self.engine.core().tally();
        assert_eq!(tally.acts, tally.ends, "{rows:?}");
        for send in rows.iter().filter(|r| r.what == What::Send) {
            let of = |what: What| {
                rows.iter()
                    .filter(move |r| r.id == send.id && r.what == what)
            };
            let filled: Qty = of(What::Fill).map(|r| r.qty).sum();
            let last = of(What::Held).count()
                + of(What::Refused).count()
                + of(What::Unfilled).count()
                + usize::from(filled >= send.qty);
            assert_eq!(last, 1, "order {}: {rows:?}", send.id);
        }
    }
}

const fn p(steps: i64) -> Px {
    steps * TICK
}

type Program = Live<FakeMaker, FakePulse, Saved>;

fn program(x: &World0, wire: &Arc<Mutex<Wire>>, start: u64, saved: &Saved) -> Program {
    program_with(x, wire, start, saved, None)
}

/// [`program`] with the setting `own_stop`, given to the hands and to the core as `main` gives it.
fn program_with(
    x: &World0,
    wire: &Arc<Mutex<Wire>>,
    start: u64,
    saved: &Saved,
    own_stop: Option<OwnStop>,
) -> Program {
    program_of(x, wire, start, saved, own_stop, &[NAME])
}

/// [`program_with`] over these coins.
fn program_of(
    x: &World0,
    wire: &Arc<Mutex<Wire>>,
    start: u64,
    saved: &Saved,
    own_stop: Option<OwnStop>,
    names: &[&str],
) -> Program {
    let contract = |name: &&str| Contract {
        symbol: Symbol::new(name.as_bytes()).unwrap(),
        tick: TICK,
        step: E8 / 10,
    };
    let coins = Coins::new(names.iter().map(contract).collect());
    let maker = FakeMaker {
        signer: None,
        x: x.clone(),
        asked: VecDeque::new(),
    };
    let was = *lock(&saved.0);
    let pulse = FakePulse(wire.clone());
    let mut hands = Hands::new(start, made_key::account(), coins, maker, pulse, was);
    hands.own_stop(own_stop);
    let set = Settings {
        own_stop,
        ..Settings::default()
    };
    let bot = Bot::new(set, &vec![Rules::default(); names.len()]);
    let mut live = Live::new(names.len(), names.len(), bot, hands, was, saved.clone());
    live.one_clock();
    live
}

fn exchange() -> World0 {
    exchange_of(&[NAME])
}

fn exchange_of(names: &[&str]) -> World0 {
    let mut x = Exchange::new(names.iter().map(|n| n.to_string()).collect(), 1);
    x.now = START_MS;
    Arc::new(Mutex::new(x))
}

fn live() -> (World<Program>, Saved) {
    let (x, wire, saved) = (exchange(), Arc::default(), Saved::default());
    let core = program(&x, &wire, 7, &saved);
    (World::new(x, wire, core, START_MS, 0), saved)
}

#[test]
fn the_told_trade_of_spec_17_goes_from_frame_to_flat_without_an_allocation() {
    made_key::both(the_told_trade_of_spec_17_goes_from_frame_to_flat_without_an_allocation_with);
}

fn the_told_trade_of_spec_17_goes_from_frame_to_flat_without_an_allocation_with() {
    let (mut w, _) = live();
    let h = w.open_the_lot();
    assert!(w.held(), "{:?}", w.orders());
    w.end_the_trade(h);
    assert_eq!(ASKED.get(), 0, "allocations on the first thread");
    w.assert_flat_and_unfired();
    // the entry sold, the take bought, the rest bought at a bar's end
    let kinds: Vec<_> = w.orders().iter().map(|o| (o.0, o.1)).collect();
    assert_eq!(
        kinds,
        [(false, false), (false, true), (true, true)],
        "{:?}",
        w.told.alarms
    );
    assert_eq!(
        (w.orders()[0].2, w.orders()[0].3),
        (p(103_479), 36_450_000_000)
    );
    assert_eq!(w.told.closed, 2);
}

/// `own_stop` on the live program's own path (TK-1129, В-410): the core's two stops reach the exchange behind the entry, it says
/// `NEW`, and they come off as the third is sold and the rest is closed.
#[test]
fn own_stops_lie_on_the_exchange_and_come_off_with_the_trade() {
    made_key::both(own_stops_lie_on_the_exchange_and_come_off_with_the_trade_with);
}

fn own_stops_lie_on_the_exchange_and_come_off_with_the_trade_with() {
    let (x, wire, saved) = (exchange(), Arc::default(), Saved::default());
    let core = program_with(&x, &wire, 7, &saved, Some(OwnStop::Market));
    let mut w: World<Program> = World::new(x, wire, core, START_MS, 0);
    let h = w.open_the_lot();
    assert!(w.held(), "{:?}", w.orders());
    w.end_the_trade(h);
    assert_eq!(ASKED.get(), 0, "allocations on the first thread");
    w.assert_flat_and_unfired();
    {
        let x = lock(&w.x);
        assert_eq!(x.own_rest[0], 2, "{:?}", w.told.alarms);
        assert!(x.owns.is_empty(), "a stop left on the exchange");
    }
    assert_eq!(w.orders().len(), 3, "{:?}", w.orders());
    assert_eq!(w.told.own_ends, ["canceled", "canceled"]);
}

/// A test that waits for ever is ended after `secs`, unless the guard given back is dropped first.
fn limit(secs: u64) -> Sender<()> {
    let (done, wait) = channel::<()>();
    std::thread::spawn(move || {
        if wait.recv_timeout(Duration::from_secs(secs)) == Err(RecvTimeoutError::Timeout) {
            eprintln!("the test did not end in {secs} s");
            std::process::abort();
        }
    });
    done
}

/// `lines_pick`: the line is moved to another with a lot open. No print is lost, the lot is led to its end on the new line with
/// the same orders, and the first thread allocates nothing.
#[test]
fn a_line_moved_with_a_lot_open_loses_no_print_and_the_trade_ends_the_same() {
    made_key::both(a_line_moved_with_a_lot_open_loses_no_print_and_the_trade_ends_the_same_with);
}

fn a_line_moved_with_a_lot_open_loses_no_print_and_the_trade_ends_the_same_with() {
    let (mut w, _) = live();
    let h = w.open_the_lot();
    assert!(w.held(), "{:?}", w.orders());
    let (conn, says) = w.server.connect();
    let given = w.cmds.send(Cmd::Move {
        slot: 0,
        conn: Box::new(conn),
    });
    assert!(given.is_ok());
    // both lines say every print until the old one is down
    w.twin = Some(says);
    for _ in 0..3 {
        if w.told.replaced == 0 {
            w.ms(&[(p(104_338), true)]);
        }
    }
    assert_eq!(w.told.replaced, 1);
    w.feed = w.twin.take();
    w.end_the_trade(h);
    assert_eq!(ASKED.get(), 0, "allocations on the first thread");
    w.assert_flat_and_unfired();
    let kinds: Vec<_> = w.orders().iter().map(|o| (o.0, o.1)).collect();
    assert_eq!(kinds, [(false, false), (false, true), (true, true)]);
    assert_eq!(w.shared.want.load(Relaxed), 0);
}

/// `own_stop` with `lines split 2`: both lines of the held coin's group die. Its stops stay on the exchange and nothing is sold,
/// its group is shut while the other goes on, and after the lines return the lot is led to its end.
#[test]
fn a_dead_group_keeps_its_stops_on_the_exchange_and_its_lot_is_led_on_after() {
    made_key::in_use(a_dead_group_keeps_its_stops_on_the_exchange_and_its_lot_is_led_on_after_with);
}

fn a_dead_group_keeps_its_stops_on_the_exchange_and_its_lot_is_led_on_after_with() {
    let _limit = limit(900);
    let (x, wire, saved) = (
        exchange_of(&[NAME, OTHER]),
        Arc::default(),
        Saved::default(),
    );
    let core = program_of(&x, &wire, 7, &saved, Some(OwnStop::Market), &[NAME, OTHER]);
    let mut w: World<Program> = World::on_lines(x, wire, core, START_MS, 0, true, true);
    let h = w.open_the_lot();
    assert!(w.held(), "{:?}", w.orders());
    // the stops' requests are on their way
    w.run_ms(100);
    let standing = lock(&w.x).owns.len();
    assert_eq!(standing, 2, "{:?}", w.told.alarms);
    let sent = w.orders().len();

    (w.feed, w.twin) = (None, None);
    // three seconds: a silence of every coin would sell all after one; the other group goes on printing
    let before = w.other_id;
    w.run_ms(3_000);
    assert_eq!(w.other_id, before + 12, "the other group is heard");
    assert_eq!(w.told.groups, [(0, true)]);
    assert!(w.held(), "sold: {:?}", w.orders());
    // one lock a statement: `orders` takes the exchange's too
    let left = lock(&w.x).owns.len();
    assert_eq!((left, w.orders().len()), (standing, sent));

    // the coin traded while no line stood
    w.id += 5;
    w.connect();
    w.twin = Some(w.line(1));
    w.run_ms(1);
    assert_eq!(w.told.groups, [(0, true), (0, false)]);
    w.end_the_trade(h);
    w.assert_flat_and_unfired();
    assert!(lock(&w.x).owns.is_empty(), "a stop left on the exchange");
    assert_eq!(w.told.own_ends, ["canceled", "canceled"]);
}

#[test]
fn at_3_ms_of_clock_error_an_entry_is_held_back_and_a_close_is_not() {
    made_key::both(at_3_ms_of_clock_error_an_entry_is_held_back_and_a_close_is_not_with);
}

fn at_3_ms_of_clock_error_an_entry_is_held_back_and_a_close_is_not_with() {
    let (mut w, _) = live();
    w.shared.clock_error_ns.store(3 * NS_IN_MS, Relaxed);
    w.open_the_lot();
    assert!(w.orders().is_empty() && !w.held(), "{:?}", w.orders());
    // the send that never left says why
    let held: Vec<_> = w
        .told
        .rows
        .iter()
        .filter(|r| r.what == What::Held)
        .collect();
    assert!(
        !held.is_empty() && held.iter().all(|r| r.flags == "clock"),
        "{:?}",
        w.told.rows
    );
    w.assert_every_order_in_one_row();

    let (mut w, _) = live();
    let h = w.open_the_lot();
    assert!(w.held(), "{:?}", w.orders());
    w.shared.clock_error_ns.store(3 * NS_IN_MS, Relaxed);
    w.end_the_trade(h);
    w.assert_flat_and_unfired();
    assert_eq!(w.orders().len(), 3, "the take and the rest's buy went out");
}

#[test]
fn a_new_tick_waits_for_the_lot_and_a_new_contract_is_taken_while_running() {
    made_key::in_use(a_new_tick_waits_for_the_lot_and_a_new_contract_is_taken_while_running_with);
}

fn a_new_tick_waits_for_the_lot_and_a_new_contract_is_taken_while_running_with() {
    let (x, wire, saved) = (exchange(), Arc::default(), Saved::default());
    let coins = Coins::new(vec![Contract {
        symbol: Symbol::new(NAME.as_bytes()).unwrap(),
        tick: TICK,
        step: E8 / 10,
    }]);
    let maker = FakeMaker {
        signer: None,
        x: x.clone(),
        asked: VecDeque::new(),
    };
    let pulse = FakePulse(Arc::clone(&wire));
    let hands = Hands::new(7, made_key::account(), coins, maker, pulse, None);
    // room for one coin more than the start's list
    let bot = Bot::new(Settings::default(), &[Rules::default(); 2]);
    let mut core = Live::new(2, 1, bot, hands, None, saved);
    core.one_clock();
    let mut w = World::new(x, wire, core, START_MS, 0);
    let written_by = |w: &World<Program>, coin: u16| {
        let c = w.engine.core().rig.hands.coins().get(Coin(coin));
        c.map(|c| (c.symbol, c.tick))
    };
    let rules = |tick| Rules::new(tick, E8 / 10, 5 * E8, true, false, Some(TICK));
    let give = |w: &World<Program>, coin, tick| {
        let cmd = Cmd::Rules {
            coin: Coin(coin),
            rules: rules(tick),
            old: false,
        };
        assert!(w.cmds.send(cmd).is_ok());
    };

    let h = w.open_the_lot();
    assert!(w.held(), "{:?}", w.orders());
    give(&w, 0, 10 * TICK);
    w.at(h + 53_205, p(104_338));
    assert_eq!(written_by(&w, 0).unwrap().1, TICK, "a lot is open");
    w.end_the_trade(h);
    w.assert_flat_and_unfired();
    assert_eq!(written_by(&w, 0).unwrap().1, 10 * TICK);

    assert!(w.cmds.send(Cmd::Coin(b"NEWUSDT".to_vec())).is_ok());
    give(&w, 1, 3 * TICK);
    w.run_ms(100);
    let new = written_by(&w, 1).expect("the new contract is in the hands' table");
    assert_eq!((new.0, new.1), (Symbol::new(b"NEWUSDT").unwrap(), 3 * TICK));
}

#[test]
fn a_cut_of_the_feed_with_a_lot_open_ends_flat() {
    made_key::in_use(a_cut_of_the_feed_with_a_lot_open_ends_flat_with);
}

fn a_cut_of_the_feed_with_a_lot_open_ends_flat_with() {
    let (mut w, _) = live();
    w.open_the_lot();
    assert!(w.held(), "{:?}", w.orders());
    w.feed = None;
    // a second of silence and the core sells what it holds
    w.run_ms(3_000);
    w.assert_flat_and_unfired();
    w.connect();
    let heard = w.told.prints;
    for _ in 0..20 {
        w.run_ms(100);
        w.ms(&[(p(100_000), true)]);
    }
    assert_eq!(w.told.prints, heard + 20, "the new connection is heard");
    w.assert_flat_and_unfired();
}

#[test]
fn a_cut_of_the_orders_connections_with_a_lot_open_ends_flat() {
    made_key::in_use(a_cut_of_the_orders_connections_with_a_lot_open_ends_flat_with);
}

fn a_cut_of_the_orders_connections_with_a_lot_open_ends_flat_with() {
    let (mut w, _) = live();
    let h = w.open_the_lot();
    assert!(w.held(), "{:?}", w.orders());
    let before = {
        let mut x = lock(&w.x);
        x.conns.iter_mut().for_each(|c| c.cut = true);
        x.stream = None;
        x.conns.len()
    };
    w.end_the_trade(h);
    w.run_ms(5_000);
    assert!(lock(&w.x).conns.len() > before, "no new connection");
    w.assert_flat_and_unfired();
}

#[test]
fn a_kill_and_a_restart_with_a_lot_open_end_flat() {
    made_key::in_use(a_kill_and_a_restart_with_a_lot_open_end_flat_with);
}

fn a_kill_and_a_restart_with_a_lot_open_end_flat_with() {
    let (mut w, saved) = live();
    w.open_the_lot();
    assert!(w.held(), "{:?}", w.orders());
    assert!(!lock(&saved.0).expect("a state").ledger.flat());
    let (x, wire, now, id) = (w.x.clone(), w.wire.clone(), w.now, w.id);
    drop(w);
    let core = program(&x, &wire, 8, &saved);
    let mut w = World::new(x, wire, core, now, id);
    for _ in 0..50 {
        w.run_ms(100);
        w.ms(&[(p(104_338), true)]);
    }
    w.assert_flat_and_unfired();
    assert!(lock(&saved.0).expect("a state").ledger.flat());
    // the sale of the run before's lot is in the record
    let sold: Qty = w
        .told
        .restart_rows
        .iter()
        .filter(|r| r.0 == What::Exit)
        .map(|r| r.1)
        .sum();
    assert!(sold > 0, "{:?}", w.told.restart_rows);
}

#[test]
fn a_refused_start_leaves_the_state_file_as_it_was() {
    made_key::in_use(a_refused_start_leaves_the_state_file_as_it_was_with);
}

fn a_refused_start_leaves_the_state_file_as_it_was_with() {
    let before = State {
        run: 3,
        written_ms: START_MS - 1_000,
        ..State::default()
    };
    // refused for a stranger's trade, and ended before anything was heard
    for stranger in [true, false] {
        let (x, wire, saved) = (exchange(), Arc::default(), Saved::default());
        *lock(&saved.0) = Some(before);
        if stranger {
            lock(&x).income = format!(r#"[{{"symbol":"{NAME}","time":{START_MS}}}]"#);
        }
        let core = program(&x, &wire, 8, &saved);
        let mut w = World::new(x, wire, core, START_MS, 0);
        if stranger {
            w.run_ms(500);
            assert!(w.engine.core().refused(), "{:?}", w.told.alarms);
        }
        let World { engine, shared, .. } = w;
        shared.stop.store(true, Relaxed);
        engine.run(None).finish().expect("finished");
        let after = lock(&saved.0).expect("a state");
        let kept = (after.run, after.written_ms, after.mark_ms);
        assert_eq!(kept, (3, before.written_ms, 0), "stranger {stranger}");
    }
}

/// (market, buy, price, quantity) of an order, in the order sent.
type Sent = Arc<Mutex<Vec<(bool, bool, Px, Qty)>>>;

/// `dry` with its acts written down.
struct Written {
    dry: Dry,
    sent: Sent,
}

impl Core for Written {
    fn on(&mut self, t: Timed, out: &mut Out) {
        self.dry.on(t, out);
        for act in out.acts() {
            if let Act::Send(o) = act {
                let market = o.kind == Kind::Market;
                // the entry opens its side, everything else closes it
                let buy = (o.side == Side::Long) == (o.kind == Kind::Entry);
                lock(&self.sent).push((market, buy, o.px, o.qty));
            }
        }
    }

    fn deadline(&self) -> Option<i64> {
        self.dry.deadline()
    }

    fn hole(&mut self, coin: Coin, at: i64) {
        self.dry.hole(coin, at);
    }
}

impl LiveCore for Written {
    fn rules(&mut self, coin: Coin, rules: Rules, old: bool) {
        self.dry.rules(coin, rules, old);
    }

    fn stamp(&mut self, t_ms: i64) {
        self.dry.stamp(t_ms);
    }
}

#[test]
fn dry_and_live_over_the_same_tape_send_the_same_orders() {
    made_key::both(dry_and_live_over_the_same_tape_send_the_same_orders_with);
}

fn dry_and_live_over_the_same_tape_send_the_same_orders_with() {
    let (mut live, _) = live();
    let h = live.open_the_lot();
    live.end_the_trade(h);

    let sent = Arc::new(Mutex::new(Vec::new()));
    let core = Written {
        dry: Dry::new(1, Default::default(), Some(16)),
        sent: sent.clone(),
    };
    let mut dry = World::new(exchange(), Arc::default(), core, START_MS, 0);
    let h = dry.open_the_lot();
    dry.end_the_trade(h);
    assert!(dry.orders().is_empty(), "a dry run sends nothing");
    assert_eq!(*lock(&sent), live.orders());
}

/// An entry the program itself holds back says which of its reasons held it.
#[test]
fn a_held_entry_says_why_the_program_held_it() {
    made_key::both(a_held_entry_says_why_the_program_held_it_with);
}

fn a_held_entry_says_why_the_program_held_it_with() {
    for (past, stop, unsound, why) in [
        (false, false, false, "the past is not in yet"),
        (true, true, false, "the program is stopping"),
        (true, false, true, "clock"),
    ] {
        let (x, wire, saved) = (exchange(), Arc::default(), Saved::default());
        let core = program(&x, &wire, 7, &saved);
        let mut w = World::with_past(x, wire, core, START_MS, 0, past);
        w.shared.closing.store(stop, Relaxed);
        // a limit and no offset read: the gate is shut
        w.shared.rtt_limit_ns.store(i64::from(unsound), Relaxed);
        w.open_the_lot();
        assert!(w.orders().is_empty(), "{why}: {:?}", w.orders());
        let held: Vec<_> = w
            .told
            .rows
            .iter()
            .filter(|r| r.what == What::Held)
            .map(|r| r.flags)
            .collect();
        assert!(
            !held.is_empty() && held.iter().all(|f| *f == why),
            "{why}: {held:?}"
        );
    }
}

/// 14, from the signal to the order's text: the closed results summed cut the order to a half from a fall of 4 % of the deposit
/// and to a quarter from 7 %; the half is left under 2 %, the quarter under 3.5 %.
#[test]
fn the_brake_in_force_cuts_the_order_the_exchange_gets() {
    made_key::both(the_brake_in_force_cuts_the_order_the_exchange_gets_with);
}

fn the_brake_in_force_cuts_the_order_the_exchange_gets_with() {
    // (the next closed result, cents of $; the divisor of the full order then)
    let walk = [
        (0, 1),
        (-1_999, 1),
        (-1, 2),
        (999, 2),
        (2, 1),
        (-2_500, 2),
        (-1, 4),
        (1_750, 4),
        (1, 2),
        (749, 2),
        (1, 1),
    ];
    let deposit = Settings::default().size.deposit;
    let mut risk = Risk::default();
    let mut full = 0;
    for (cents, part) in walk {
        risk.brake.closed(cents * E8 / 100, deposit);
        let (x, wire, saved) = (exchange(), Arc::default(), Saved::default());
        *lock(&saved.0) = Some(State {
            risk,
            ..State::default()
        });
        let core = program(&x, &wire, 7, &saved);
        let mut w = World::new(x, wire, core, START_MS, 0);
        w.open_the_lot();
        let orders = w.orders();
        let (market, buy, _, qty) = *orders.first().expect("an entry");
        assert!(!market && !buy);
        if full == 0 {
            full = qty;
        }
        // to the quantity step
        assert!(
            (qty - full / part).abs() < E8 / 10,
            "fall {}: {qty} for a {part}th of {full}",
            risk.brake.fall()
        );
    }
    assert_eq!(full, 36_450_000_000);
}

fn on_disk(x: &World0, wire: &Arc<Mutex<Wire>>, dir: &Path) -> Live<FakeMaker, FakePulse, OnDisk> {
    let coins = Coins::new(vec![Contract {
        symbol: Symbol::new(NAME.as_bytes()).unwrap(),
        tick: TICK,
        step: E8 / 10,
    }]);
    let maker = FakeMaker {
        signer: None,
        x: x.clone(),
        asked: VecDeque::new(),
    };
    let pulse = FakePulse(wire.clone());
    let hands = Hands::new(7, made_key::account(), coins.clone(), maker, pulse, None);
    let bot = Bot::new(Settings::default(), &[Rules::default()]);
    let keep = OnDisk::new(dir.to_path_buf(), coins).unwrap();
    let mut live = Live::new(1, 1, bot, hands, None, keep);
    live.one_clock();
    live
}

/// The disk's thread has done what it was given, and the program has seen how it went.
fn disk_turns<C: LiveCore>(w: &mut World<C>) {
    std::thread::sleep(Duration::from_millis(200));
    w.run_ms(5);
}

type OnDiskWorld = World<Live<FakeMaker, FakePulse, OnDisk>>;

fn held_for_the_disk(w: &OnDiskWorld) -> usize {
    let disk = |r: &&Row| r.what == What::Held && r.flags == "the state is not on disk";
    w.told.rows.iter().filter(disk).count()
}

/// The joined program with the state file of a directory of its own: the disk fills with spec 17's lot open (the state's new
/// file is the system's `/dev/full`, every write of it ends in `ENOSPC`), the trade ends, the next signal comes. Its rise's `h`.
fn a_disk_filled_with_a_lot_open(name: &str) -> (OnDiskWorld, std::path::PathBuf, i64) {
    let dir = std::env::temp_dir().join(format!("join-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let (x, wire) = (exchange(), Arc::default());
    let core = on_disk(&x, &wire, &dir);
    let mut w = World::new(x, wire, core, START_MS, 0);
    let h = w.open_the_lot();
    assert!(w.held(), "{:?}", w.orders());
    disk_turns(&mut w);
    // the disk's thread may be between the file's making and its renaming this instant: tried until the name is free
    let full = dir.join("state.tmp");
    let linked = (0..1_000).any(|_| {
        std::thread::sleep(Duration::from_millis(1));
        std::os::unix::fs::symlink("/dev/full", &full).is_ok()
    });
    assert!(linked, "the state's new file never free");
    w.end_the_trade(h);
    disk_turns(&mut w);
    assert!(!w.held(), "the lot is closed");
    let told = &w.told.alarms;
    assert!(told.contains(&Trouble::Disk), "{told:?}");
    assert_eq!(held_for_the_disk(&w), 0);
    let sent = w.orders().len();
    let h = w.open_at(h + 1_200_000);
    assert_eq!(w.orders().len(), sent, "no entry on a full disk");
    assert_eq!(held_for_the_disk(&w), 1, "{:?}", w.told.rows);
    (w, dir, h)
}

#[test]
fn with_a_full_disk_no_entry_goes_out_and_the_held_lot_is_closed() {
    made_key::in_use(with_a_full_disk_no_entry_goes_out_and_the_held_lot_is_closed_with);
}

fn with_a_full_disk_no_entry_goes_out_and_the_held_lot_is_closed_with() {
    let (_, dir, _) = a_disk_filled_with_a_lot_open("full-disk");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn entries_open_again_when_the_disk_has_room() {
    made_key::in_use(entries_open_again_when_the_disk_has_room_with);
}

fn entries_open_again_when_the_disk_has_room_with() {
    let (mut w, dir, h) = a_disk_filled_with_a_lot_open("room-again");
    let sent = w.orders().len();
    std::fs::remove_file(dir.join("state.tmp")).unwrap();
    disk_turns(&mut w);
    w.end_the_trade(h);
    let _ = w.open_at(h + 1_200_000);
    assert!(w.orders().len() > sent, "{:?}", w.told.rows);
    let _ = std::fs::remove_dir_all(&dir);
}
