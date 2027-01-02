//! TK-1129, `lines split N` on the first thread: `2 N` connections of made servers, lines `2 g` and `2 g + 1` carry the coins of
//! group `g`. Every print is heard once; one line cut in a burst loses nothing; both lines of a group cut shut its coins alone,
//! and a line that stands again opens them.

#![cfg(target_os = "linux")]
#![allow(clippy::unwrap_used)]

use alpha_bot::types::{Coin, Event, Out, Timed};
use alpha_bot_live::conn::Conn;
use alpha_bot_live::core::{Core, LiveCore};
use alpha_bot_live::engine::{Cmd, Engine, LinkWhat, Rec, Shared};
use alpha_bot_live::parse::Symbols;
use alpha_bot_live::ring::{ring, Consumer};
use rustls::pki_types::{PrivateKeyDer, PrivatePkcs8KeyDer};
use rustls::{ClientConfig, RootCertStore, ServerConfig, ServerConnection};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::mpsc::{channel, sync_channel, Sender, SyncSender};
use std::sync::Arc;
use std::time::{Duration, Instant};

const COINS: usize = 8;
/// The overlap of a moved line here.
const MOVE: Duration = Duration::from_millis(300);

/// What the core was given: prints and words of gaps.
#[derive(Default)]
struct Ear {
    prints: Vec<(u16, u64)>,
    gaps: Vec<(u16, bool)>,
}

impl Core for Ear {
    fn on(&mut self, t: Timed, _: &mut Out) {
        if let Event::Print(p) = t.ev {
            self.prints.push((p.coin.0, p.id));
        }
    }
}

impl LiveCore for Ear {
    fn gap(&mut self, coin: Coin, on: bool) {
        self.gaps.push((coin.0, on));
    }
}

fn trade(coin: usize, id: u64) -> Vec<u8> {
    let text = format!(
        r#"{{"stream":"c{coin}usdt@trade","data":{{"e":"trade","E":{id},"T":{id},"s":"C{coin}USDT","t":{id},"p":"1.5","q":"1","X":"MARKET","m":false}}}}"#
    );
    let mut out = vec![0x81, 126];
    out.extend_from_slice(&(text.len() as u16).to_be_bytes());
    out.extend_from_slice(text.as_bytes());
    out
}

/// A line of the made exchange: what is said on it goes out at once; dropped, the exchange closes it.
fn line() -> (Box<Conn>, Sender<Vec<u8>>) {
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
    let mut roots = RootCertStore::empty();
    roots.add(cert).unwrap();
    let client = ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_root_certificates(roots)
        .with_no_client_auth();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let (says, said) = channel::<Vec<u8>>();
    std::thread::spawn(move || {
        let (mut sock, _) = listener.accept().unwrap();
        let mut tls = ServerConnection::new(Arc::new(server)).unwrap();
        // a burst is one write
        tls.set_buffer_limit(None);
        let mut request = Vec::new();
        while !request.ends_with(b"\r\n\r\n") {
            tls.complete_io(&mut sock).unwrap();
            let mut got = [0; 1024];
            if let Ok(n) = tls.reader().read(&mut got) {
                request.extend_from_slice(&got[..n]);
            }
        }
        let mut say = |bytes: &[u8]| {
            tls.writer().write_all(bytes).unwrap();
            let mut wire = Vec::new();
            while tls.wants_write() {
                tls.write_tls(&mut wire).unwrap();
            }
            sock.write_all(&wire).unwrap();
        };
        say(b"HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\n\r\n");
        for bytes in said {
            say(&bytes);
        }
    });
    let conn = Conn::open("127.0.0.1", port, "/stream", Arc::new(client), true).unwrap();
    (Box::new(conn), says)
}

struct World {
    groups: usize,
    /// `+ours`: the slot after the groups' lines hears every coin.
    ours: bool,
    engine: Engine<Ear>,
    says: Vec<Option<Sender<Vec<u8>>>>,
    cmds: SyncSender<Cmd>,
    log: Consumer<Rec>,
    shared: Arc<Shared>,
    /// The last id said of each coin.
    ids: [u64; COINS],
}

impl World {
    /// `groups` groups of [`COINS`] coins, coin `c` in group `c % groups`; every line stands.
    fn new(groups: usize) -> World {
        World::lines(groups, false)
    }

    fn lines(groups: usize, ours: bool) -> World {
        let conns = 2 * groups + usize::from(ours);
        let mut sym = Symbols::default();
        for c in 0..COINS {
            sym.insert(format!("C{c}USDT").as_bytes()).unwrap();
        }
        let shared = Arc::new(Shared::default());
        let (producer, log) = ring::<Rec>(1 << 15);
        let (cmds, rx) = sync_channel(16);
        let of = (0..COINS).map(|c| (c as u16, (c % groups) as u8));
        let engine = Engine::new(
            sym,
            Ear::default(),
            producer,
            shared.clone(),
            rx,
            conns,
            false,
        )
        .with_split(of)
        .with_move_ns(MOVE.as_nanos() as i64);
        let mut world = World {
            groups,
            ours,
            engine,
            says: (0..conns).map(|_| None).collect(),
            cmds,
            log,
            shared,
            ids: [0; COINS],
        };
        for slot in 0..conns {
            world.link(slot);
        }
        world.settle();
        world
    }

    fn link(&mut self, slot: usize) {
        let (conn, says) = line();
        self.says[slot] = Some(says);
        assert!(self.cmds.send(Cmd::Link { slot, conn }).is_ok());
    }

    /// `n` more prints of each coin of `coins`, each on both lines of its group (and on `ours`), in one write a line.
    fn say(&mut self, coins: &[usize], n: u64) {
        let mut bytes = vec![Vec::new(); self.says.len()];
        for _ in 0..n {
            for &c in coins {
                self.ids[c] += 1;
                for twin in 0..2 {
                    bytes[2 * (c % self.groups) + twin].extend(trade(c, self.ids[c]));
                }
                if self.ours {
                    bytes[2 * self.groups].extend(trade(c, self.ids[c]));
                }
            }
        }
        for (says, bytes) in self.says.iter().zip(bytes) {
            if let (Some(says), false) = (says, bytes.is_empty()) {
                says.send(bytes).unwrap();
            }
        }
    }

    /// Turns until nothing has come for a while.
    fn settle(&mut self) {
        let mut quiet = Instant::now();
        while quiet.elapsed() < Duration::from_millis(200) {
            if self.engine.step() {
                quiet = Instant::now();
            }
        }
    }

    /// A print that the line of `slot` alone brings.
    fn say_on(&mut self, slot: usize, coin: usize) {
        self.ids[coin] += 1;
        let says = self.says[slot].as_ref().unwrap();
        says.send(trade(coin, self.ids[coin])).unwrap();
    }

    /// The lines of `lines split` that the log has: `(group, shut)`.
    fn groups_said(&mut self) -> Vec<(u8, bool)> {
        std::iter::from_fn(|| self.log.pop())
            .filter_map(|r| match r {
                Rec::Group { group, shut, .. } => Some((group, shut)),
                _ => None,
            })
            .collect()
    }

    /// Every id said, of every coin, given to the core once.
    fn heard_once(&self) {
        let mut got = self.engine.core().prints.clone();
        got.sort_unstable();
        let want: Vec<(u16, u64)> = (0..COINS)
            .flat_map(|c| (1..=self.ids[c]).map(move |id| (c as u16, id)))
            .collect();
        assert_eq!(got, want);
    }
}

const ALL: [usize; COINS] = [0, 1, 2, 3, 4, 5, 6, 7];

#[test]
fn every_print_is_heard_once_with_two_and_with_four_groups() {
    for groups in [2, 4] {
        let mut w = World::new(groups);
        w.say(&ALL, 100);
        w.settle();
        w.heard_once();
        assert_eq!(w.shared.again.load(Relaxed), 800, "the twins' copies");
        assert_eq!(w.engine.core().gaps, []);
        assert_eq!(w.shared.want.load(Relaxed), 0);
    }
}

#[test]
fn one_line_cut_in_a_burst_loses_nothing() {
    for groups in [2, 4] {
        let mut w = World::new(groups);
        w.say(&ALL, 300);
        // the exchange closes it after what it has said; then its twin goes on alone
        w.says[0] = None;
        w.settle();
        w.say(&ALL, 100);
        w.settle();
        assert_eq!(
            w.shared.want.load(Relaxed),
            1,
            "that line alone is asked for"
        );
        w.link(0);
        w.say(&ALL, 100);
        w.settle();
        w.heard_once();
        assert_eq!(w.engine.core().gaps, []);
        assert_eq!(w.groups_said(), []);
    }
}

#[test]
fn both_lines_of_a_group_cut_shut_its_coins_alone_until_one_stands_again() {
    let mut w = World::new(2);
    w.say(&ALL, 10);
    w.settle();
    (w.says[0], w.says[1]) = (None, None);
    w.settle();
    let of_group = |on| [0, 2, 4, 6].map(|c| (c, on)).to_vec();
    assert_eq!(w.engine.core().gaps, of_group(true));
    assert_eq!(w.shared.want.load(Relaxed), 0b11);
    // the other group goes on, and nothing of it is shut
    w.say(&[1, 3, 5, 7], 10);
    w.settle();
    assert_eq!(w.engine.core().gaps, of_group(true));
    w.link(1);
    w.settle();
    assert_eq!(w.engine.core().gaps[4..], of_group(false)[..]);
    // coin 0 traded while no line stood: the jump of its ids shuts it again, by the gap's own rule
    w.ids[0] += 5;
    w.say(&[0, 2], 1);
    w.settle();
    assert_eq!(w.engine.core().gaps[8..], [(0, true)]);
    assert_eq!(w.groups_said(), [(0, true), (0, false)]);
}

/// The records of the groups: `(group, shut, spare)`.
fn groups_told(log: &[Rec]) -> Vec<(u8, bool, bool)> {
    log.iter()
        .filter_map(|r| match *r {
            Rec::Group {
                group, shut, spare, ..
            } => Some((group, shut, spare)),
            _ => None,
        })
        .collect()
}

fn drain(w: &mut World) -> Vec<Rec> {
    std::iter::from_fn(|| w.log.pop()).collect()
}

#[test]
fn with_ours_a_group_is_shut_only_when_ours_is_gone_too() {
    let mut w = World::lines(2, true);
    w.say(&ALL, 50);
    w.settle();
    // a print that only `ours` brings is taken once
    w.say_on(4, 2);
    w.settle();
    w.heard_once();
    assert_eq!(w.engine.core().gaps, []);
    assert_eq!(groups_told(&drain(&mut w)), []);
    // both lines of group 0 gone: its coins stay open and their prints come by `ours`
    (w.says[0], w.says[1]) = (None, None);
    w.settle();
    w.say(&ALL, 50);
    w.settle();
    w.heard_once();
    assert_eq!(w.engine.core().gaps, []);
    assert_eq!(w.shared.want.load(Relaxed), 0b11);
    assert_eq!(groups_told(&drain(&mut w)), [(0, false, true)]);
    // then `ours` too: group 0 alone is shut
    w.says[4] = None;
    w.settle();
    let of_group = |on| [0, 2, 4, 6].map(|c| (c, on)).to_vec();
    assert_eq!(w.engine.core().gaps, of_group(true));
    assert_eq!(groups_told(&drain(&mut w)), [(0, true, false)]);
    // `ours` back: open again, on it alone
    w.link(4);
    w.settle();
    assert_eq!(w.engine.core().gaps[4..], of_group(false)[..]);
    assert_eq!(groups_told(&drain(&mut w)), [(0, false, true)]);
    w.link(0);
    w.settle();
    assert_eq!(groups_told(&drain(&mut w)), [(0, false, false)]);
    w.say(&ALL, 10);
    w.settle();
    w.heard_once();
    assert_eq!(w.engine.core().gaps.len(), 8);
}

#[test]
fn with_ours_the_first_shares_of_the_three_add_up_to_one() {
    let mut w = World::lines(2, true);
    // into the next whole second, then three sorts of prints: by all lines of a group, and by one line alone
    w.say(&ALL, 20);
    for c in [0, 1, 3] {
        w.say_on(4, c);
    }
    w.say_on(0, 2);
    w.say_on(3, 5);
    w.settle();
    w.heard_once();
    std::thread::sleep(Duration::from_millis(1_100));
    w.engine.step();
    let seconds: Vec<_> = drain(&mut w)
        .into_iter()
        .filter_map(|r| match r {
            Rec::Line(l) => Some(l),
            _ => None,
        })
        .collect();
    let mut all = 0;
    let mut secs: Vec<i64> = seconds.iter().map(|l| l.sec).collect();
    secs.dedup();
    for sec in secs {
        let of = |slot: u8| seconds.iter().find(|l| l.sec == sec && l.slot == slot);
        let first = |slot| of(slot).map_or(0, |l| l.first);
        let total: u32 = (0..5).map(first).sum();
        all += total;
        let mut by_ours = 0;
        for g in 0..2u8 {
            let pair = first(2 * g) + first(2 * g + 1);
            let of_group = of(2 * g).or_else(|| of(2 * g + 1));
            let first_all = of_group.map_or(0, |l| l.first_all);
            for slot in [2 * g, 2 * g + 1] {
                assert!(of(slot).is_none_or(|l| l.first_all == first_all));
            }
            by_ours += first_all - pair;
        }
        assert_eq!(by_ours, first(4), "the three add up in second {sec}");
        assert!(of(4).is_none_or(|l| l.first_all == total));
    }
    assert_eq!(u64::from(all), w.ids.iter().sum::<u64>());
}

/// The slots the log says were replaced.
fn replaced(log: &[Rec]) -> Vec<u8> {
    log.iter()
        .filter_map(|r| match *r {
            Rec::Link {
                slot,
                what: LinkWhat::Replaced,
                ..
            } => Some(slot),
            _ => None,
        })
        .collect()
}

/// `lines_pick`: slot 0's line moved to another. Returns the old line's sender, the new one now standing in the world.
fn move_line_0(w: &mut World) -> Sender<Vec<u8>> {
    let (conn, says) = line();
    assert!(w.cmds.send(Cmd::Move { slot: 0, conn }).is_ok());
    w.says[0].replace(says).unwrap()
}

#[test]
fn a_moved_line_is_heard_beside_the_old_one_before_the_old_one_goes() {
    let mut w = World::lines(2, true);
    w.say(&ALL, 50);
    w.settle();
    let old = move_line_0(&mut w);
    // both say the print; and one that the old line alone brings is still taken
    w.say(&ALL, 50);
    w.ids[0] += 1;
    old.send(trade(0, w.ids[0])).unwrap();
    w.settle();
    assert_eq!(replaced(&drain(&mut w)), [0u8; 0], "the old line stands");
    std::thread::sleep(MOVE);
    w.say(&ALL, 50);
    w.settle();
    assert_eq!(replaced(&drain(&mut w)), [0]);
    // the old one is down; the new one alone brings a print
    w.say_on(0, 2);
    w.settle();
    w.heard_once();
    assert_eq!(w.engine.core().gaps, []);
    assert_eq!(w.shared.want.load(Relaxed), 0, "no line is asked for");
}

#[test]
fn a_new_line_that_dies_on_the_way_leaves_the_old_one_standing() {
    let mut w = World::new(2);
    w.say(&ALL, 50);
    w.settle();
    let old = move_line_0(&mut w);
    w.settle();
    w.says[0] = Some(old);
    w.say(&ALL, 50);
    std::thread::sleep(MOVE);
    w.settle();
    w.say(&ALL, 50);
    w.settle();
    w.heard_once();
    assert_eq!(replaced(&drain(&mut w)), [0u8; 0]);
    assert_eq!(w.shared.want.load(Relaxed), 0);
}

#[test]
fn an_old_line_that_dies_during_a_move_is_replaced_by_the_new_one_at_once() {
    let mut w = World::new(2);
    w.say(&ALL, 50);
    w.settle();
    let old = move_line_0(&mut w);
    w.say(&ALL, 50);
    w.settle();
    drop(old);
    w.settle();
    w.say(&ALL, 50);
    w.settle();
    w.heard_once();
    assert_eq!(w.engine.core().gaps, []);
    assert_eq!(w.shared.want.load(Relaxed), 0);
}
