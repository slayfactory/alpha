//! The joined program on loopback: the time from the kernel's receive stamp of a trade's frame to the return of the order's write,
//! through the first thread as it runs (feed, core and hands on one thread), the figure beside the hands' alone
//! (`bot/hands/tests/loopback.rs`). `cargo test --release -p alpha-bot-live --test road -- --nocapture`; `ROAD_N=1000` for the
//! figures, `ROAD_SPIN=1` for the thread that never sleeps. `ROAD_BURST=k`: the trades come `k` at once in one write and the
//! order is made on the last of them (`ROAD_AT=j`: on the j-th). `ROAD_CONNS=2`: two feeds say the same prints at the same
//! moment, as the program runs. `ROAD_GAP_US`: the silence between lone trades (250), `ROAD_EVERY`: an order on every this many
//! of them (200). `ROAD_CPU`: the deciding thread's core (2). `ROAD_DUMP=file`: every order's time appended, ns. The last line says how long the deciding thread waited for
//! its core (a block where it did is not the program's). With `--features probe` the road is also printed stage by stage
//! (`bot/net/src/probe.rs`).

#![cfg(target_os = "linux")]

#[path = "../../wire/tests/made_key/mod.rs"]
mod made_key;

use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::mpsc::sync_channel;
use std::sync::{Arc, Barrier, OnceLock};
use std::time::{Duration, Instant};

use alpha_bot::coin::Rules;
use alpha_bot::main_loop::{Bot, Settings};
use alpha_bot::types::{
    Act, Coin, Event, Kind, Note, Ns, Order, OrderId, Out, Px, Side, Timed, E8, NS_IN_MS,
};
use alpha_bot_hands::pulse::NoGuard;
use alpha_bot_hands::real::{Hosts, Maker};
use alpha_bot_hands::Hands;
use alpha_bot_hands::Tick;
use alpha_bot_hands::Trouble;
use alpha_bot_live::blind::Blind;
use alpha_bot_live::conn::Conn;
use alpha_bot_live::core::{Core, LiveCore, Sink};
use alpha_bot_live::engine::{Cmd, Engine, Rec, Shared};
use alpha_bot_live::live::{Live, OnDisk};
use alpha_bot_live::parse::Symbols;
use alpha_bot_live::ring::ring;
use alpha_bot_net::clock::mono_ns;
use alpha_bot_net::probe;
use alpha_bot_wire::json::{self, Val};
use alpha_bot_wire::{Coins, Contract, Symbol};
use rustls::pki_types::{PrivateKeyDer, PrivatePkcs8KeyDer};
use rustls::{ClientConfig, RootCertStore, ServerConfig, ServerConnection, StreamOwned};

/// Orders the made exchange got.
static PLACED: AtomicU32 = AtomicU32::new(0);

/// A number from the environment, read once: a look at it on every print would be a part of the road.
fn env(at: &'static OnceLock<u64>, name: &str, or: u64) -> u64 {
    *at.get_or_init(|| {
        std::env::var(name)
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(or)
    })
}

/// An order on every this many lone trades: under the exchange's 1 200 a minute.
fn every() -> u64 {
    static AT: OnceLock<u64> = OnceLock::new();
    env(&AT, "ROAD_EVERY", 200)
}

/// The silence after a lone trade, us.
fn gap_us() -> u64 {
    static AT: OnceLock<u64> = OnceLock::new();
    env(&AT, "ROAD_GAP_US", 250)
}

/// Feeds that say the same prints.
fn conns() -> usize {
    static AT: OnceLock<u64> = OnceLock::new();
    env(&AT, "ROAD_CONNS", 1) as usize
}

/// Connections that say nothing, beside the feeds: the other groups' lines of `lines split N` (`ROAD_CONNS=2 ROAD_IDLE=2` is
/// split 2 with the prints of one group, `ROAD_IDLE=6` split 4; `ROAD_CONNS=3` with them, `+ours`).
fn idle() -> usize {
    static AT: OnceLock<u64> = OnceLock::new();
    env(&AT, "ROAD_IDLE", 0) as usize
}

/// The feeds write at the same moment.
fn together() {
    static AT: OnceLock<Barrier> = OnceLock::new();
    AT.get_or_init(|| Barrier::new(conns())).wait();
}
/// The first orders are not counted.
const WARM: u32 = 40;

/// The marks of one order's road, and the read's return of the first print of its burst.
type Marks = ([i64; probe::N], i64);

/// Trades of one burst; 1 = lone trades.
fn burst() -> u64 {
    static AT: OnceLock<u64> = OnceLock::new();
    env(&AT, "ROAD_BURST", 1)
}

/// The print that gets an order: every [`every`]th of the lone ones; of a burst the `ROAD_AT`th, else the last.
fn ordered(id: u64) -> bool {
    static AT: OnceLock<u64> = OnceLock::new();
    let k = burst();
    let at = env(&AT, "ROAD_AT", 0);
    match k {
        1 => id.is_multiple_of(every()),
        _ => id % k == at % k,
    }
}

type Tls = StreamOwned<ServerConnection, TcpStream>;

fn frame(tls: &mut Tls, opcode: u8, payload: &[u8]) -> io::Result<()> {
    let mut out = vec![0x80 | opcode];
    if payload.len() < 126 {
        out.push(payload.len() as u8);
    } else {
        out.push(126);
        out.extend_from_slice(&(payload.len() as u16).to_be_bytes());
    }
    out.extend_from_slice(payload);
    tls.write_all(&out)?;
    tls.flush()
}

/// One frame of the client: (opcode, payload).
fn read_frame(tls: &mut Tls) -> io::Result<(u8, Vec<u8>)> {
    let mut head = [0; 2];
    tls.read_exact(&mut head)?;
    let mut n = usize::from(head[1] & 0x7f);
    if n == 126 {
        let mut long = [0; 2];
        tls.read_exact(&mut long)?;
        n = usize::from(u16::from_be_bytes(long));
    }
    let mut mask = [0; 4];
    tls.read_exact(&mut mask)?;
    let mut body = vec![0; n];
    tls.read_exact(&mut body)?;
    for (i, b) in body.iter_mut().enumerate() {
        *b ^= mask[i % 4];
    }
    Ok((head[0] & 0x0f, body))
}

/// The head of an HTTP request.
fn request(tls: &mut Tls) -> io::Result<String> {
    let mut head = Vec::new();
    let mut one = [0];
    while !head.ends_with(b"\r\n\r\n") {
        tls.read_exact(&mut one)?;
        head.push(one[0]);
    }
    Ok(String::from_utf8_lossy(&head).into_owned())
}

fn wall_ms() -> i64 {
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    since.map_or(0, |d| d.as_millis() as i64)
}

/// The order road: logon, listen key, orders (each dies at once, so that the hands' tables never fill).
fn orders(mut tls: Tls) -> io::Result<()> {
    let mut logged = false;
    loop {
        let (opcode, body) = read_frame(&mut tls)?;
        if opcode == 9 {
            frame(&mut tls, 10, &body)?;
            continue;
        }
        let Some(v) = json::parse(&body) else {
            continue;
        };
        let get = |k: &[u8]| v.get(k).and_then(Val::text).unwrap_or(b"");
        let id = String::from_utf8_lossy(get(b"id")).into_owned();
        if let Err(code) = made_key::check_ws(&v, wall_ms(), logged) {
            let reply = format!(r#"{{"id":"{id}","status":401,"error":{{"code":{code}}}}}"#);
            frame(&mut tls, 1, reply.as_bytes())?;
            continue;
        }
        logged |= get(b"method") == b"session.logon";
        let result = match get(b"method") {
            b"order.place" => {
                PLACED.fetch_add(1, Relaxed);
                let client = v
                    .get(b"params")
                    .and_then(|p| p.get(b"newClientOrderId"))
                    .and_then(Val::text)
                    .unwrap_or(b"");
                format!(
                    r#"{{"orderId":1,"symbol":"BTCUSDT","status":"EXPIRED","clientOrderId":"{}","avgPrice":"0","origQty":"0.100","executedQty":"0","timeInForce":"GTC","updateTime":1}}"#,
                    String::from_utf8_lossy(client)
                )
            }
            b"userDataStream.start" => r#"{"listenKey":"made"}"#.into(),
            _ => "{}".into(),
        };
        let reply = format!(r#"{{"id":"{id}","status":200,"result":{result}}}"#);
        frame(&mut tls, 1, reply.as_bytes())?;
    }
}

/// Lone trades or bursts of them, in the combined stream's form.
fn feed(mut tls: Tls) -> io::Result<()> {
    std::thread::sleep(Duration::from_millis(300));
    let k = burst();
    tls.conn.set_buffer_limit(None);
    let mut wire = Vec::new();
    for id in 1_u64.. {
        let trade = format!(
            r#"{{"stream":"btcusdt@trade","data":{{"e":"trade","E":{id},"T":{id},"s":"BTCUSDT","t":{id},"p":"43187.00","q":"0.010","X":"MARKET","m":false}}}}"#
        );
        if k == 1 {
            together();
            frame(&mut tls, 1, trade.as_bytes())?;
            std::thread::sleep(Duration::from_micros(gap_us()));
            continue;
        }
        // one record a frame, as the lone ones, all of the burst in one write
        let mut out = vec![0x81, 126];
        out.extend_from_slice(&(trade.len() as u16).to_be_bytes());
        out.extend_from_slice(trade.as_bytes());
        tls.conn.writer().write_all(&out)?;
        while tls.conn.wants_write() {
            tls.conn.write_tls(&mut wire)?;
        }
        if id % k == 0 {
            together();
            tls.sock.write_all(&wire)?;
            wire.clear();
            // an order a burst, under the exchange's 1 200 a minute
            std::thread::sleep(Duration::from_millis(60));
        }
    }
    Ok(())
}

fn serve(sock: TcpStream, config: Arc<ServerConfig>) -> io::Result<()> {
    sock.set_nodelay(true)?;
    let tls = ServerConnection::new(config).map_err(io::Error::other)?;
    let mut tls = StreamOwned::new(tls, sock);
    let mut head = request(&mut tls)?;
    if !head.contains("Upgrade: websocket") {
        // the lists: nothing is open and nothing is held
        loop {
            let path = head.split_whitespace().nth(1).unwrap_or("");
            assert!(path.starts_with("/fapi/"), "{head}");
            if path == "/fapi/v1/time" {
                let body = format!(r#"{{"serverTime":{}}}"#, wall_ms());
                let len = body.len();
                let said = format!("HTTP/1.1 200 OK\r\nContent-Length: {len}\r\n\r\n{body}");
                tls.write_all(said.as_bytes())?;
                tls.flush()?;
                head = request(&mut tls)?;
                continue;
            }
            if head.starts_with("POST /fapi/v1/algoOrder?") && path.contains("clientAlgoId=dt") {
                TRIGGERS.fetch_add(1, Relaxed);
            }
            // a refused list keeps the hands from coming up: the test says «no start»
            let good = made_key::check_head(&head, path)
                .and_then(|()| made_key::check_rest(path, wall_ms()));
            tls.write_all(match good {
                Ok(()) => b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\n[]",
                Err(_) => b"HTTP/1.1 401 X\r\nContent-Length: 2\r\n\r\n{}",
            })?;
            tls.flush()?;
            head = request(&mut tls)?;
        }
    }
    tls.write_all(b"HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\n\r\n")?;
    tls.flush()?;
    if head.starts_with("GET /feed") {
        feed(tls)
    } else if head.starts_with("GET /ws-fapi") {
        orders(tls)
    } else {
        loop {
            let (opcode, body) = read_frame(&mut tls)?;
            if opcode == 9 {
                frame(&mut tls, 10, &body)?;
            }
        }
    }
}

fn exchange() -> (u16, Arc<ClientConfig>) {
    let made = rcgen::generate_simple_self_signed(vec!["127.0.0.1".into()]).unwrap();
    let cert = made.cert.der().clone();
    let key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(made.key_pair.serialize_der()));
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let server = ServerConfig::builder_with_provider(provider.clone())
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(vec![cert.clone()], key)
        .unwrap();
    let server = Arc::new(server);
    let mut roots = RootCertStore::empty();
    roots.add(cert).unwrap();
    let client = ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_root_certificates(roots)
        .with_no_client_auth();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for sock in listener.incoming().flatten() {
            let server = server.clone();
            std::thread::spawn(move || drop(serve(sock, server)));
        }
    });
    (port, Arc::new(client))
}

type Program = Live<Maker, NoGuard, OnDisk>;

/// Trigger dummies the made exchange has received.
static TRIGGERS: AtomicU32 = AtomicU32::new(0);

/// The joined program, and on every [`every`]th print an order of its own: a plain limit, which no limit of ours holds.
struct Driven {
    live: Program,
    sent: u32,
    roads: Vec<Marks>,
    first_at: i64,
}

impl Core for Driven {
    fn on(&mut self, t: Timed, out: &mut Out) {
        self.live.on(t, out);
        probe::mark(probe::CORE);
        let Event::Print(p) = t.ev else {
            return;
        };
        if burst() > 1 && p.id % burst() == 1 {
            self.first_at = t.at;
        }
        if !ordered(p.id) || !self.live.rig.hands.settled() {
            return;
        }
        self.sent += 1;
        let act = Act::Send(Order {
            id: OrderId(1_000 + self.sent),
            coin: Coin(0),
            side: Side::Long,
            kind: Kind::Take,
            px: p.px,
            qty: E8 / 10,
            sig_ms: t.at / NS_IN_MS,
            at_ms: t.at / NS_IN_MS,
        });
        let now = Tick {
            at: t.at,
            mono: mono_ns(),
        };
        self.live.rig.hands.act(&act, now);
        #[cfg(feature = "probe")]
        if self.roads.len() < self.roads.capacity() {
            self.roads.push((probe::marks(), self.first_at));
        }
    }

    fn deadline(&self) -> Option<Ns> {
        self.live.deadline()
    }

    fn hole(&mut self, coin: Coin, at: Ns) {
        self.live.hole(coin, at);
    }
}

impl LiveCore for Driven {
    fn rules(&mut self, coin: Coin, rules: Rules, old: bool) {
        self.live.rules(coin, rules, old);
    }
    fn gap(&mut self, coin: Coin, on: bool) {
        self.live.gap(coin, on);
    }
    fn past_closes(&mut self, coin: Coin, now_ms: i64, closes: &[(i64, Px)]) {
        self.live.past_closes(coin, now_ms, closes);
    }
    fn past_in(&mut self) {
        self.live.past_in();
    }
    fn settled(&self) -> bool {
        self.live.settled()
    }
    fn clock(&mut self, sound: bool, error_ns: Ns) {
        self.live.clock(sound, error_ns);
    }

    fn turn(&mut self, now: Ns, sink: &mut dyn Sink) -> bool {
        self.live.turn(now, sink)
    }
    fn waits(&self, fds: &mut Vec<libc::pollfd>) {
        self.live.waits(fds);
    }
}

/// Each stage of the road, and the sums that matter, us.
fn stages(roads: &[Marks]) {
    let roads = roads.get(WARM as usize..).unwrap_or(&[]);
    if roads.is_empty() {
        return;
    }
    let show = |name: &str, of: &dyn Fn(&Marks) -> i64| {
        let mut v: Vec<i64> = roads.iter().map(of).collect();
        v.sort_unstable();
        let at = |q: usize| v[(v.len() - 1) * q / 1000] as f64 / 1_000.0;
        println!(
            "stage {name:<28} p50 {:>8.2} p90 {:>8.2} p99 {:>8.2} max {:>8.2} (n {})",
            at(500),
            at(900),
            at(990),
            at(1000),
            v.len()
        );
    };
    use probe::{CORE, OPENED, PARSED, READ, SEALED, SENT, STAMP, TEXT};
    show("stamp -> read returns", &|r| r.0[READ] - r.0[STAMP]);
    show("records opened", &|r| r.0[OPENED] - r.0[READ]);
    show("websocket + json, queue", &|r| r.0[PARSED] - r.0[OPENED]);
    show("core", &|r| r.0[CORE] - r.0[PARSED]);
    show("hands' checks + order text", &|r| r.0[TEXT] - r.0[CORE]);
    show("frame + seal", &|r| r.0[SEALED] - r.0[TEXT]);
    show("write syscall", &|r| r.0[SENT] - r.0[SEALED]);
    show("whole: stamp -> written", &|r| r.0[SENT] - r.0[STAMP]);
    show("ours: read -> write asked", &|r| r.0[SEALED] - r.0[READ]);
    if burst() > 1 {
        show("burst: 1st read -> written", &|r| r.0[SENT] - r.1);
    }
}

#[test]
fn an_order_of_the_joined_program_leaves_on_the_thread_that_heard_the_print() {
    made_key::both(an_order_of_the_joined_program_leaves_on_the_thread_that_heard_the_print_with);
}

fn an_order_of_the_joined_program_leaves_on_the_thread_that_heard_the_print_with() {
    let n: usize = std::env::var("ROAD_N")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(100);
    let spin = std::env::var_os("ROAD_SPIN").is_some();
    let before = PLACED.load(Relaxed);
    let (port, tls) = exchange();
    let host = ("127.0.0.1".to_string(), port);
    let hosts = Hosts {
        api: host.clone(),
        stream: host.clone(),
        rest: host.clone(),
        tls: tls.clone(),
    };
    let coins = Coins::new(vec![Contract {
        symbol: Symbol::new(b"BTCUSDT").unwrap(),
        tick: 1_000_000,
        step: 100_000,
    }]);
    let account = made_key::account();
    let maker = Maker::start(hosts, made_key::api_key()).unwrap();
    let hands = Hands::new(7, account, coins.clone(), maker, NoGuard, None);
    let dir = std::env::temp_dir().join(format!("alpha-bot-road-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let keep = OnDisk::new(dir.clone(), coins).unwrap();
    let bot = Bot::new(Settings::default(), &[Rules::default()]);
    let core = Driven {
        live: Live::new(1, 1, bot, hands, None, keep),
        sent: 0,
        roads: Vec::with_capacity(n + WARM as usize),
        first_at: 0,
    };

    let mut sym = Symbols::default();
    sym.insert(b"BTCUSDT").unwrap();
    let shared = Arc::new(Shared::default());
    let (producer, mut log) = ring::<Rec>(1 << 17);
    let (cmds, rx) = sync_channel(16);
    let lines = conns() + idle();
    let mut engine = Engine::new(sym, core, producer, shared.clone(), rx, lines, spin);
    if idle() > 0 {
        engine = engine.with_split([(0, 0)]);
    }
    let rules = Rules::new(1_000_000, 100_000, 5 * E8, true, false, Some(1_000_000));
    // `ROAD_CONNS=3` beside idle lines is `split N+ours`: a group's pair first, the third feed after every group's lines
    let pair = if idle() > 0 { conns().min(2) } else { conns() };
    let feeds: Vec<Conn> = (0..pair)
        .map(|_| "/feed")
        .chain((0..idle()).map(|_| "/idle"))
        .chain((pair..conns()).map(|_| "/feed"))
        .map(|path| Conn::open("127.0.0.1", port, path, tls.clone(), true).unwrap())
        .collect();
    for cmd in [
        Cmd::Rules {
            coin: Coin(0),
            rules,
            old: false,
        },
        Cmd::PastIn,
    ] {
        assert!(cmds.send(cmd).is_ok());
    }
    for (slot, conn) in feeds.into_iter().enumerate() {
        let conn = Box::new(conn);
        assert!(cmds.send(Cmd::Link { slot, conn }).is_ok());
    }
    // cpu 0 takes the machine's interrupts
    let cpu = std::env::var("ROAD_CPU")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(2);
    let thread = std::thread::spawn(move || {
        let core = engine.run(Some(cpu));
        // on the cpu, waited for one (both ns), slices
        let sched = std::fs::read_to_string("/proc/thread-self/schedstat").unwrap_or_default();
        (core, sched)
    });

    let mut took: Vec<u32> = Vec::with_capacity(n);
    let (mut orders, started) = (0, Instant::now());
    while took.len() < n {
        match log.pop() {
            Some(Rec::Print(r)) if ordered(r.id) && shared.settled.load(Relaxed) => {
                orders += 1;
                if orders > WARM {
                    took.push(r.wait_ns);
                }
            }
            Some(_) => {}
            None => std::thread::sleep(Duration::from_millis(1)),
        }
        assert!(started.elapsed() < Duration::from_secs(300), "no prints");
    }
    shared.stop.store(true, Relaxed);
    let (core, sched) = thread.join().unwrap();
    // the last requests
    std::thread::sleep(Duration::from_millis(200));
    assert!(
        PLACED.load(Relaxed) - before >= WARM + n as u32,
        "{} orders arrived of {} sent",
        PLACED.load(Relaxed),
        core.sent
    );
    std::fs::remove_dir_all(dir).ok();
    if let Ok(file) = std::env::var("ROAD_DUMP") {
        let mut out = std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(file)
            .unwrap();
        for t in &took {
            writeln!(out, "{t}").unwrap();
        }
    }
    let waited: u64 = sched
        .split_whitespace()
        .nth(1)
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    println!("waited for the core, us: {}", waited / 1_000);
    took.sort_unstable();
    let at = |q: usize| f64::from(took[(took.len() - 1) * q / 100]) / 1_000.0;
    stages(&core.roads);
    println!(
        "joined, frame to the order's bytes written, us: p50 {:.1} p90 {:.0} p99 {:.0} max {:.0} (n {}, spin {spin}, HMAC {})",
        at(50),
        at(90),
        at(99),
        at(100),
        took.len(),
        made_key::hmac()
    );
}

/// Hears what the trigger dummies wrote, and the crowd dummies.
#[derive(Default)]
struct Unheard(
    Vec<(&'static str, &'static str)>,
    Vec<(&'static str, Option<u32>)>,
);

impl Sink for Unheard {
    fn dummy(&mut self, shot: alpha_bot_hands::dummy::Shot, _: Ns) {
        self.1.push((shot.why, shot.aggs_10ms));
    }
    fn trigger(&mut self, shot: alpha_bot_hands::trigger::TrigShot, _: Ns) {
        self.0.push((shot.why, shot.status));
    }
    fn note(&mut self, _: Note, _: Option<Blind>, _: Ns) {}
    fn alarm(&mut self, what: Trouble, _: Ns) {
        eprintln!("alarm: {what:?}");
    }
    fn listed(&mut self, _: Coin, _: i64, _: bool, _: Ns) {}
}

/// A fall of 4 % through the live program's own path, [`Core::on`] (TK-1129): how many trigger dummies the exchange received.
fn a_fall_with(most: u32, dir: &str) -> u32 {
    through_live(most, 0, dir).0
}

/// The same path with `crowd` crowd dummies and, after the fall, 295 prints of one millisecond, the taking side turning: what was written of them.
fn through_live(most: u32, crowd: u32, dir: &str) -> (u32, Vec<(&'static str, Option<u32>)>) {
    let before = TRIGGERS.load(Relaxed);
    let (port, tls) = exchange();
    let host = ("127.0.0.1".to_string(), port);
    let hosts = Hosts {
        api: host.clone(),
        stream: host.clone(),
        rest: host.clone(),
        tls,
    };
    let coins = Coins::new(vec![Contract {
        symbol: Symbol::new(b"BTCUSDT").unwrap(),
        tick: 1_000_000,
        step: 100_000,
    }]);
    let maker = Maker::start(hosts, made_key::api_key()).unwrap();
    let mut hands = Hands::new(7, made_key::account(), coins.clone(), maker, NoGuard, None);
    // the made exchange tells no margin list: no coin would be open with one asked for
    hands.leverage(None);
    if most > 0 {
        hands.trigger_dummies(most, 0);
    }
    hands.crowd_dummies(crowd, &[]);
    let dir = std::env::temp_dir().join(format!("alpha-bot-{dir}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let keep = OnDisk::new(dir.clone(), coins).unwrap();
    let bot = Bot::new(Settings::default(), &[Rules::default()]);
    let mut live: Program = Live::new(1, 1, bot, hands, None, keep);
    let rules = Rules::new(1_000_000, 100_000, 5 * E8, true, false, Some(1_000_000));
    live.rules(Coin(0), rules, false);
    live.past_in();

    let wall_ns = || wall_ms() * 1_000_000;
    let started = Instant::now();
    let mut heard = Unheard::default();
    loop {
        live.clock(true, 0);
        live.turn(wall_ns(), &mut heard);
        let tick = Tick {
            at: wall_ns(),
            mono: mono_ns(),
        };
        if live.rig.hands.open_for_entries(tick) {
            break;
        }
        assert!(started.elapsed() < Duration::from_secs(20), "no start");
        std::thread::sleep(Duration::from_millis(1));
    }
    // 1.2 s of prints at 100, then 95.9
    let (t0, mut out) = (wall_ms(), Out::default());
    let burst = if crowd > 0 { 295 } else { 0 };
    for i in 0..=12 + burst {
        let t_ms = t0 + i.min(13) * 100;
        let px = if i == 12 { 959 * E8 / 10 } else { 100 * E8 };
        let print = alpha_bot::types::Print {
            coin: Coin(0),
            px,
            qty: E8,
            t_ms,
            id: u64::try_from(i).unwrap() + 1,
            // the burst is not joined to one print
            taker_buy: i > 12 && i % 2 == 0,
        };
        let ev = Event::Print(print);
        live.on(
            Timed {
                at: t_ms * 1_000_000,
                ev,
            },
            &mut out,
        );
        out.clear();
    }
    let sent = Instant::now();
    // a sent dummy with no answer is written down after three seconds
    let wait = if crowd > 0 { 3_500 } else { 700 };
    while sent.elapsed() < Duration::from_millis(wait) {
        live.clock(true, 0);
        live.turn(wall_ns(), &mut heard);
        std::thread::sleep(Duration::from_millis(1));
    }
    let bot = &live.rig.core.bot;
    eprintln!(
        "heard {:?}, pooled {:?}, moved {:?}, open {}",
        heard.0,
        bot.pooled(Coin(0)),
        bot.blow_of(Coin(0), 4),
        live.rig.hands.open_for_entries(Tick {
            at: wall_ns(),
            mono: mono_ns(),
        })
    );
    std::fs::remove_dir_all(dir).ok();
    (TRIGGERS.load(Relaxed) - before, heard.1)
}

#[test]
fn a_crowd_of_prints_through_the_live_path_sends_one_crowd_dummy() {
    assert_eq!(through_live(0, 0, "no-crowd").1, []);
    assert_eq!(through_live(0, 24, "crowd").1, [("", Some(295))]);
}

#[test]
fn a_move_of_four_percent_through_the_live_path_sends_one_trigger_dummy() {
    assert_eq!(a_fall_with(0, "no-trigger"), 0, "sent with no setting");
    assert_eq!(a_fall_with(5, "trigger"), 1);
}
