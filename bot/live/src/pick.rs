//! `lines_pick N` (`kb/task/TK-1129/lines.md` § 6): a connection's place in the exchange's queue is a lottery
//! (`addresses.md`), so the quickest of several is kept. The lines are made as without it, with every coin from the start. Then,
//! on a thread of its own, `N` candidates are opened with a few busy coins, and for two minutes every copy of those coins' prints
//! is timed by the kernel's receive stamp: the candidates' here, the standing lines' by the first thread, which only writes them
//! down ([`Tap`]). A place moves to a candidate that beats its standing line ([`choose`]); the move is the slow thread's and the
//! first thread's: the new line is subscribed, heard beside the old one, and only then is the old one dropped.

use crate::address::Address;
use crate::clock::now_ns;
use crate::conn::Conn;
use crate::engine::Shared;
use crate::parse::{self, Parsed, Symbols};
use crate::ring::{ring, Consumer, Producer};
use std::collections::HashMap;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// The busy coins the candidates are asked for (`addresses.md`); those not in the pool are passed over.
pub const COINS: [&str; 10] = [
    "TURBOUSDT",
    "SKYAIUSDT",
    "RIVERUSDT",
    "VVVUSDT",
    "ENAUSDT",
    "SOLUSDT",
    "FARTCOINUSDT",
    "TAOUSDT",
    "1000PEPEUSDT",
    "NEARUSDT",
];
/// `lines_pick` at most.
pub const MOST: u8 = 24;
/// Candidates of a choice made for a lost line.
pub const AFTER_LOSS: usize = 4;
/// How long the lines are compared.
pub const MEASURE: Duration = Duration::from_secs(120);
/// From one choice to the next at least: with [`MOST`] candidates, far under the exchange's 300 connections an address in 5 min.
pub const EVERY: Duration = Duration::from_secs(300);
/// A standing line gives its place only to one that is quicker by more than this, µs of the mean.
pub const MARGIN_US: u32 = 50;
/// A candidate that missed more of the prints than this does not take a place.
const HEARD_PCT: usize = 95;
/// Prints of a place's coins below which nothing is said of it.
const LEAST_PRINTS: usize = 200;
/// Prints kept of one comparison.
const MOST_PRINTS: usize = 100_000;
/// The lag of a print a line did not bring, µs.
pub const MISSED_US: u32 = 1_000_000;
/// Records of the standing lines that may wait for the chooser.
const TAPPED: usize = 1 << 16;
/// Lines of the bot at most (`--conns` 8, `split 4+ours` 9).
const SLOTS: usize = 9;

/// What the first thread, the slow one and the chooser share.
pub struct Flags {
    on: AtomicBool,
    /// By the coin's index in the table: its prints are written down.
    coins: Box<[AtomicBool]>,
    /// The address each slot's line stands on ([`code`]).
    stands: [AtomicU64; SLOTS],
}

fn code(a: Option<SocketAddr>) -> u64 {
    match a {
        Some(SocketAddr::V4(a)) => {
            1 << 48 | u64::from(u32::from(*a.ip())) << 16 | u64::from(a.port())
        }
        _ => 0,
    }
}

fn decode(c: u64) -> Option<SocketAddr> {
    let ip = Ipv4Addr::from(u32::try_from((c >> 16) & 0xffff_ffff).unwrap_or(0));
    let port = u16::try_from(c & 0xffff).unwrap_or(0);
    (c != 0).then(|| SocketAddr::from((ip, port)))
}

impl Flags {
    pub fn stands(&self, slot: usize) -> Option<SocketAddr> {
        self.stands.get(slot).and_then(|a| decode(a.load(Relaxed)))
    }

    /// Writes down the prints of these coins; none of any other.
    pub fn listen(&self, coins: &[u16]) {
        for (i, on) in self.coins.iter().enumerate() {
            on.store(coins.iter().any(|&c| usize::from(c) == i), Relaxed);
        }
        self.on.store(!coins.is_empty(), Relaxed);
    }
}

/// One copy of a print, as a standing line brought it.
#[derive(Clone, Copy, Debug)]
pub struct Tapped {
    pub slot: u8,
    pub coin: u16,
    pub id: u64,
    pub rx_ns: i64,
}

/// The first thread's end: it writes down and allocates nothing.
pub struct Tap {
    flags: Arc<Flags>,
    ring: Producer<Tapped>,
}

impl Tap {
    pub fn print(&mut self, slot: u8, coin: u16, id: u64, rx_ns: i64) {
        let on = |f: &AtomicBool| f.load(Relaxed);
        if on(&self.flags.on) && self.flags.coins.get(usize::from(coin)).is_some_and(on) {
            // a full ring loses a sample, nothing else
            self.ring.push(Tapped {
                slot,
                coin,
                id,
                rx_ns,
            });
        }
    }

    pub fn stands(&self, slot: usize, address: Option<SocketAddr>) {
        if let Some(a) = self.flags.stands.get(slot) {
            a.store(code(address), Relaxed);
        }
    }
}

pub fn tap() -> (Tap, Arc<Flags>, Consumer<Tapped>) {
    let (producer, consumer) = ring::<Tapped>(TAPPED);
    let flags = Arc::new(Flags {
        on: AtomicBool::new(false),
        coins: (0..parse::MAX_COINS)
            .map(|_| AtomicBool::new(false))
            .collect(),
        stands: Default::default(),
    });
    let tap = Tap {
        flags: flags.clone(),
        ring: producer,
    };
    (tap, flags, consumer)
}

/// A line's place in the bot, in the order the places are filled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    pub slot: u8,
    /// A bit for each of the compared coins the line carries; two places with the same bits carry the same coins.
    pub coins: u16,
    /// May it be moved now? Otherwise its standing line stays.
    pub wanted: bool,
}

/// The prints of a comparison: for each the coin and every line's lag behind the first copy, µs ([`MISSED_US`] = none).
pub struct Heard {
    pub lines: usize,
    pub coin: Vec<u8>,
    pub lag: Vec<u32>,
}

/// Arrivals as they come: `lines` stamps a print, `i64::MAX` = none.
struct Meter {
    lines: usize,
    at: HashMap<(u8, u64), usize>,
    coin: Vec<u8>,
    rx: Vec<i64>,
}

impl Meter {
    fn new(lines: usize) -> Meter {
        Meter {
            lines,
            at: HashMap::new(),
            coin: Vec::new(),
            rx: Vec::new(),
        }
    }

    fn print(&mut self, line: usize, coin: u8, id: u64, rx_ns: i64) {
        let next = self.coin.len();
        let row = match self.at.get(&(coin, id)) {
            Some(&row) => row,
            None if next < MOST_PRINTS => {
                self.at.insert((coin, id), next);
                self.coin.push(coin);
                self.rx.resize(self.rx.len() + self.lines, i64::MAX);
                next
            }
            None => return,
        };
        if let Some(v) = self.rx.get_mut(row * self.lines + line) {
            *v = (*v).min(rx_ns);
        }
    }

    /// The prints whose first copy came in `from..to`.
    fn heard(&self, from: i64, to: i64) -> Heard {
        let mut heard = Heard {
            lines: self.lines,
            coin: Vec::new(),
            lag: Vec::new(),
        };
        for (row, &coin) in self.rx.chunks(self.lines.max(1)).zip(&self.coin) {
            let first = row.iter().copied().min().unwrap_or(i64::MAX);
            if first < from || first >= to {
                continue;
            }
            heard.coin.push(coin);
            heard.lag.extend(row.iter().map(|&v| {
                if v == i64::MAX {
                    MISSED_US
                } else {
                    u32::try_from((v - first) / 1_000).map_or(MISSED_US, |us| us.min(MISSED_US))
                }
            }));
        }
        heard
    }
}

impl Heard {
    fn rows(&self) -> impl Iterator<Item = (u8, &[u32])> {
        let rows = self.lag.chunks(self.lines.max(1));
        self.coin.iter().copied().zip(rows)
    }

    /// `(mean lag ms of what it brought, share of prints it was first with, %, prints brought)` of a line, over its coins.
    pub fn line(&self, line: usize, coins: u16) -> (f64, f64, usize) {
        let (mut sum, mut first, mut n, mut all) = (0u64, 0usize, 0usize, 0usize);
        for (coin, row) in self.rows() {
            if coins & (1 << coin) == 0 {
                continue;
            }
            all += 1;
            let lag = row.get(line).copied().unwrap_or(MISSED_US);
            if lag < MISSED_US {
                n += 1;
                sum += u64::from(lag);
                first += usize::from(lag == 0);
            }
        }
        let mean = sum as f64 / n.max(1) as f64 / 1_000.0;
        (mean, 100.0 * first as f64 / all.max(1) as f64, n)
    }
}

/// Which line each place is to take. Lines `0..places.len()` of `heard` are the places' standing lines, the rest candidates;
/// `addresses` says where each stands. The places are filled in their order, each with the line that most lowers the mean lag of
/// the first copy over its coins, beside the lines already chosen for those coins (`addresses.md`: the best pair is not the two
/// best means). A standing line's lag counts less by `margin_us`, and equals keep it: equal lines move nothing. No two places of
/// the same coins are given one address. The answer for each place: `Some(candidate)` = it moves.
pub fn choose(
    heard: &Heard,
    places: &[Place],
    addresses: &[Option<SocketAddr>],
    margin_us: u32,
) -> Vec<Option<usize>> {
    let standing = places.len();
    let mut chosen: Vec<Option<usize>> = places
        .iter()
        .enumerate()
        .map(|(i, p)| (!p.wanted).then_some(i))
        .collect();
    let cost = |line: usize, row: &[u32]| {
        let lag = row.get(line).copied().unwrap_or(MISSED_US);
        if line < standing {
            lag.saturating_sub(margin_us)
        } else {
            lag
        }
    };
    let address = |line: usize| addresses.get(line).copied().flatten();
    for (i, place) in places.iter().enumerate() {
        if !place.wanted {
            continue;
        }
        let mine = |coin: u8| place.coins & (1 << coin) != 0;
        let prints = heard.coin.iter().filter(|&&c| mine(c)).count();
        let mut best = i;
        if prints >= LEAST_PRINTS {
            let taken: Vec<Option<SocketAddr>> = places
                .iter()
                .enumerate()
                .filter(|&(j, p)| j != i && p.coins == place.coins)
                .map(|(j, _)| address(chosen.get(j).copied().flatten().unwrap_or(j)))
                .collect();
            let candidates = (standing..heard.lines).filter(|&c| {
                let brought = heard.line(c, place.coins).2;
                let used = chosen.contains(&Some(c));
                let apart = address(c).is_none_or(|a| !taken.contains(&Some(a)));
                !used && apart && brought * 100 >= prints * HEARD_PCT
            });
            let mut least = u64::MAX;
            for line in std::iter::once(i).chain(candidates) {
                let mut sum = 0u64;
                for (coin, row) in heard.rows().filter(|r| mine(r.0)) {
                    let mates = places.iter().zip(&chosen).filter_map(|(p, &c)| {
                        c.filter(|_| p.coins & (1 << coin) != 0)
                            .map(|c| cost(c, row))
                    });
                    sum += u64::from(mates.fold(cost(line, row), u32::min));
                }
                if sum < least {
                    (best, least) = (line, sum);
                }
            }
        }
        if let Some(c) = chosen.get_mut(i) {
            *c = Some(best);
        }
    }
    chosen
        .iter()
        .enumerate()
        .map(|(i, &c)| c.filter(|&c| c != i))
        .collect()
}

/// The slow thread's word to the chooser.
pub struct Ask {
    pub places: Vec<Place>,
    /// The compared coins, in the order of the places' bits: the index in the table and the name.
    pub coins: Vec<(u16, String)>,
    pub candidates: usize,
}

/// A place's new line: connected, and asked for `have` alone.
pub struct Move {
    pub slot: usize,
    pub conn: Box<Conn>,
    pub have: Vec<String>,
}

pub struct Outcome {
    pub moves: Vec<Move>,
    /// For the record of events.
    pub words: Vec<String>,
}

pub struct Chooser {
    pub address: Address,
    pub flags: Arc<Flags>,
    pub tapped: Consumer<Tapped>,
    pub shared: Arc<Shared>,
    /// [`MEASURE`]; the tests shorten it.
    pub measure: Duration,
}

impl Chooser {
    /// Until the slow thread is gone.
    pub fn run(mut self, asks: Receiver<Ask>, outcomes: Sender<Outcome>) {
        // SAFETY: the call takes three numbers; on Linux it lowers this thread alone.
        unsafe { libc::setpriority(libc::PRIO_PROCESS, 0, 10) };
        for ask in asks {
            if outcomes.send(self.compare(&ask)).is_err() {
                return;
            }
        }
    }

    /// One comparison: the candidates opened, every copy timed, the places given.
    pub fn compare(&mut self, ask: &Ask) -> Outcome {
        let mut words = Vec::new();
        let names: Vec<String> = ask.coins.iter().map(|c| c.1.clone()).collect();
        let mut sym = Symbols::default();
        for n in &names {
            sym.insert(n.as_bytes());
        }
        let mut conns: Vec<Option<Box<Conn>>> = Vec::new();
        for _ in 0..ask.candidates {
            if names.is_empty() || self.shared.stop.load(Relaxed) {
                break;
            }
            match crate::slow::link(&self.address, &names, None) {
                Ok(c) => conns.push(Some(c)),
                Err(e) => words.push(format!("a candidate did not open: {e}")),
            }
        }
        let standing = ask.places.len();
        let lines = standing + conns.len();
        let mut meter = Meter::new(lines);
        let mut addresses: Vec<Option<SocketAddr>> = ask
            .places
            .iter()
            .map(|p| self.flags.stands(usize::from(p.slot)))
            .collect();
        addresses.extend(conns.iter().map(|c| c.as_ref().map(|c| c.peer())));
        while self.tapped.pop().is_some() {}
        let coins: Vec<u16> = ask.coins.iter().map(|c| c.0).collect();
        self.flags.listen(&coins);
        // the lines were opened one after another: what came meanwhile is not compared
        let from = now_ns() + 500_000_000;
        let to = from + i64::try_from(self.measure.as_nanos()).unwrap_or(i64::MAX / 2);
        let until = Instant::now() + self.measure + Duration::from_millis(1_000);
        let mut fds = Vec::with_capacity(conns.len());
        while !conns.is_empty() && Instant::now() < until && !self.shared.stop.load(Relaxed) {
            while let Some(t) = self.tapped.pop() {
                let place = ask.places.iter().position(|p| p.slot == t.slot);
                let coin = coins.iter().position(|&c| c == t.coin);
                if let (Some(line), Some(coin)) = (place, coin) {
                    meter.print(line, coin as u8, t.id, t.rx_ns);
                }
            }
            fds.clear();
            for (i, slot) in conns.iter_mut().enumerate() {
                let Some(conn) = slot else { continue };
                let mut lost = None;
                for _ in 0..64 {
                    let came = conn.poll(|p, s| {
                        if let Parsed::Trade(t) = parse::frame(p, &sym) {
                            meter.print(standing + i, t.coin as u8, t.id, s.rx_ns);
                        }
                    });
                    match came {
                        Ok(true) => {}
                        Ok(false) => break,
                        Err(e) => {
                            lost = Some(e);
                            break;
                        }
                    }
                }
                if let Some(e) = lost {
                    words.push(format!("candidate {i} lost: {e}"));
                    *slot = None;
                } else {
                    fds.push(libc::pollfd {
                        fd: conn.fd(),
                        events: libc::POLLIN,
                        revents: 0,
                    });
                }
            }
            // SAFETY: the array is live and as long as said.
            unsafe { libc::poll(fds.as_mut_ptr(), fds.len() as libc::nfds_t, 5) };
        }
        self.flags.listen(&[]);

        let heard = meter.heard(from, to);
        let all = u16::MAX;
        words.push(format!(
            "compared {} prints of {} coins, {} candidates",
            heard.coin.len(),
            names.len(),
            conns.len()
        ));
        let mut means = Vec::new();
        for line in 0..lines {
            let coins = ask.places.get(line).map_or(all, |p| p.coins);
            let (mean, first, brought) = heard.line(line, coins);
            let who = ask.places.get(line).map_or_else(
                || format!("candidate {}", line - standing),
                |p| format!("line {}", p.slot),
            );
            let address = addresses.get(line).copied().flatten();
            let address = address.map_or_else(|| "-".to_string(), |a| a.to_string());
            words.push(format!(
                "{who} {address} mean_ms={mean:.3} first_pct={first:.1} prints={brought}"
            ));
            if line >= standing && brought > 0 {
                means.push(mean);
            }
        }
        means.sort_unstable_by(f64::total_cmp);
        let middle = means.get(means.len() / 2).copied().unwrap_or(0.0);

        // a candidate lost meanwhile takes no place
        let mut lags = heard;
        for (i, c) in conns.iter().enumerate() {
            if c.is_none() {
                for row in lags.lag.chunks_mut(lines.max(1)) {
                    if let Some(v) = row.get_mut(standing + i) {
                        *v = MISSED_US;
                    }
                }
            }
        }
        let given = choose(&lags, &ask.places, &addresses, MARGIN_US);
        let mut moves = Vec::new();
        for (place, line) in ask.places.iter().zip(given) {
            let Some(line) = line else { continue };
            let Some(conn) = conns.get_mut(line - standing).and_then(Option::take) else {
                continue;
            };
            let mean = lags.line(line, place.coins).0;
            words.push(format!(
                "line {} moves to candidate {} {}: mean_ms={mean:.3}, the middle candidate {middle:.3}",
                place.slot,
                line - standing,
                conn.peer()
            ));
            moves.push(Move {
                slot: usize::from(place.slot),
                conn,
                have: names.clone(),
            });
        }
        words.push(format!("{} lines move", moves.len()));
        Outcome { moves, words }
    }
}

#[cfg(test)]
mod tests;
