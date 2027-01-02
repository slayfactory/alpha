//! The third thread: makes and replaces connections, reads `exchangeInfo`, measures the clock against the exchange.
//!
//! A connection is replaced before it must be: a new one is subscribed while the old one reads, and the first thread drops the
//! old one when the new one has shown a print. The exchange cuts a connection at 24 hours; ours are renewed a little before,
//! each at its own hour.

use crate::address::Address;
use crate::clock::date_of_day;
use crate::clock::now_ns;
use crate::clock::DAY_MS;
use crate::conn::Conn;
use crate::disk::Word;
use crate::engine::{Cmd, Shared};
use crate::groups::Groups;
use crate::http::Client;
use crate::lines::Socket;
use crate::pack;
use crate::parse::fixed;
use crate::pick::{self, Ask, Flags, Move, Outcome, Place};
use crate::pool::{Pool, Took, READ_EVERY_MS};
use crate::sound::{keep, Trip};
use alpha_bot::types::{left_out, usd_of, Px, Qty, Usd, E8};
use std::cell::Cell;
use std::collections::{BTreeSet, HashMap, VecDeque};
use std::io;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::mpsc::{Receiver, Sender, SyncSender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Streams in one `SUBSCRIBE` message; the pause after it keeps under 10 messages a second.
const BATCH: usize = 200;
const BATCH_PAUSE: Duration = Duration::from_millis(250);
/// Streams one connection may carry.
pub const MAX_STREAMS: usize = 1024;
/// A connection is renewed at this age, the next slot half an hour earlier.
const RENEW: Duration = Duration::from_secs(23 * 3600);
const STAGGER: Duration = Duration::from_secs(1800);

/// Perpetual contracts have their delivery date far in the future; a real one is a settlement date (spec 16A.4).
const NO_SETTLEMENT_MS: i64 = 4_000_000_000_000;
/// `exchangeInfo` is read again this often.
const LIST_EVERY: Duration = Duration::from_secs(600);

/// A contract as `exchangeInfo` describes it, in 1e-8.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Contract {
    pub name: String,
    pub tick: Px,
    pub lot: Qty,
    pub min_usd: Usd,
    /// The most coins one market order may carry (`MARKET_LOT_SIZE`).
    pub market_max: Qty,
    /// The price is in dollars (a dollar stablecoin). The core counts its sizes in dollars, so no other quote is traded.
    pub dollar: bool,
    pub quote: String,
    /// The first trade's time (`onboardDate`).
    pub onboard_ms: i64,
    /// `TRADING` with no settlement date, at the last reading.
    pub trading: bool,
    /// A perpetual on a crypto coin, quoted in USDT, and not left out by the program itself (`alpha_bot::types::LEFT_OUT`): the
    /// only ones ever traded (В-175, В-356).
    pub crypto: bool,
    /// Left out by the living list (В-409) and holding nothing of ours: neither listened to nor traded.
    pub out: bool,
}

const DOLLARS: [&str; 4] = ["USDT", "USDC", "USD1", "U"];

/// One number of the filter of this type, 0 when there is none.
fn filter(symbol: &serde_json::Value, kind: &str, field: &str) -> i64 {
    symbol["filters"]
        .as_array()
        .and_then(|f| f.iter().find(|f| f["filterType"] == kind))
        .and_then(|f| f[field].as_str())
        .and_then(|v| fixed(v.as_bytes(), &mut 0))
        .unwrap_or(0)
}

/// The contracts of `exchangeInfo` that are `TRADING` with no settlement date.
pub fn trading(body: &[u8]) -> io::Result<Vec<Contract>> {
    let v: serde_json::Value = serde_json::from_slice(body)?;
    let list = v["symbols"]
        .as_array()
        .ok_or_else(|| io::Error::other("exchangeInfo without symbols"))?;
    Ok(list
        .iter()
        .filter(|s| {
            s["status"] == "TRADING"
                && s["deliveryDate"]
                    .as_i64()
                    .is_some_and(|d| d >= NO_SETTLEMENT_MS)
        })
        .filter_map(|s| {
            Some(Contract {
                name: s["symbol"].as_str()?.to_string(),
                tick: filter(s, "PRICE_FILTER", "tickSize"),
                lot: filter(s, "LOT_SIZE", "stepSize"),
                min_usd: filter(s, "MIN_NOTIONAL", "notional"),
                market_max: filter(s, "MARKET_LOT_SIZE", "maxQty"),
                dollar: DOLLARS.contains(&s["quoteAsset"].as_str().unwrap_or("")),
                quote: s["quoteAsset"].as_str().unwrap_or("").to_string(),
                onboard_ms: s["onboardDate"].as_i64().unwrap_or(0),
                trading: true,
                crypto: s["contractType"] == "PERPETUAL"
                    && s["underlyingType"] == "COIN"
                    && s["quoteAsset"] == "USDT"
                    && !s["symbol"].as_str().is_some_and(left_out),
                out: false,
            })
        })
        .collect())
}

pub fn list(address: &Address) -> io::Result<Vec<Contract>> {
    trading(&address.rest()?.ok("/fapi/v1/exchangeInfo")?)
}

/// Contracts whose largest market order is under `usd` at the last price: (name, the dollars it can carry).
pub fn small_market_lot(address: &Address, usd: Usd) -> io::Result<(usize, Vec<(String, Usd)>)> {
    let mut c = address.rest()?;
    let contracts = trading(&c.ok("/fapi/v1/exchangeInfo")?)?;
    let v: serde_json::Value = serde_json::from_slice(&c.ok("/fapi/v1/ticker/price")?)?;
    let prices: HashMap<&str, Px> = v
        .as_array()
        .ok_or_else(|| io::Error::other("prices are not a list"))?
        .iter()
        .filter_map(|p| {
            let px = fixed(p["price"].as_str()?.as_bytes(), &mut 0)?;
            Some((p["symbol"].as_str()?, px))
        })
        .collect();
    let small = contracts
        .iter()
        .filter_map(|k| {
            let mut px = *prices.get(k.name.as_str())?;
            if !k.dollar {
                let rate = *prices.get(format!("{}USDT", k.quote).as_str())?;
                px = (i128::from(px) * i128::from(rate) / i128::from(E8)) as Px;
            }
            let most = usd_of(px, k.market_max);
            (most < usd).then(|| (k.name.clone(), most))
        })
        .collect();
    Ok((contracts.len(), small))
}

/// Lays a new reading beside the table: a coin keeps its index, one no longer in the reading stops trading. The new names,
/// and did anything change.
pub fn relist(table: &mut Vec<Contract>, now: Vec<Contract>) -> (Vec<String>, bool) {
    let mut now: HashMap<String, Contract> = now.into_iter().map(|c| (c.name.clone(), c)).collect();
    let mut changed = false;
    for c in table.iter_mut() {
        let mut new = now.remove(&c.name).unwrap_or_else(|| Contract {
            trading: false,
            ..c.clone()
        });
        // the exchange's reading says nothing of the living list
        new.out = c.out;
        changed |= new != *c;
        *c = new;
    }
    let mut added: Vec<Contract> = now.into_values().collect();
    added.sort_by(|a, b| a.name.cmp(&b.name));
    let names: Vec<String> = added.iter().map(|c| c.name.clone()).collect();
    changed |= !added.is_empty();
    table.extend(added);
    (names, changed)
}

/// (exchange's clock minus ours, the round trip it was read on), ns: the best of five requests on one connection.
pub fn offset(address: &Address) -> io::Result<(i64, i64)> {
    let mut c = address.rest()?;
    c.ok("/fapi/v1/time")?;
    let mut best = (0, i64::MAX);
    for _ in 0..5 {
        let t0 = now_ns();
        let body = c.ok("/fapi/v1/time")?;
        let t1 = now_ns();
        let v: serde_json::Value = serde_json::from_slice(&body)?;
        let server = v["serverTime"]
            .as_i64()
            .ok_or_else(|| io::Error::other("no serverTime"))?;
        if t1 - t0 < best.1 {
            // The server cuts its clock to the millisecond: the middle of it is half a ms later.
            best = (server * 1_000_000 + 500_000 - (t0 + t1) / 2, t1 - t0);
        }
    }
    Ok(best)
}

/// The names the feed asks for: a contract our rules never trade (`crypto`, В-175, В-356) or one left out now (`out`, В-409) is
/// not listened to. The coin table, and with it each coin's index, holds every contract.
pub fn heard(table: &[Contract]) -> Vec<String> {
    let traded = table.iter().filter(|c| c.crypto && !c.out);
    traded.map(|c| c.name.clone()).collect()
}

/// What the full line asks for: every contract of the table.
pub fn every(table: &[Contract]) -> Vec<String> {
    table.iter().map(|c| c.name.clone()).collect()
}

/// The trades of each symbol in the exchange's last 24 h: one request.
pub fn day_trades(address: &Address) -> io::Result<HashMap<String, u64>> {
    trades_of(&address.rest()?.ok("/fapi/v1/ticker/24hr")?)
}

fn trades_of(body: &[u8]) -> io::Result<HashMap<String, u64>> {
    let v: serde_json::Value = serde_json::from_slice(body)?;
    Ok(v.as_array()
        .ok_or_else(|| io::Error::other("the day's counts are not a list"))?
        .iter()
        .filter_map(|p| Some((p["symbol"].as_str()?.to_string(), p["count"].as_u64()?)))
        .collect())
}

/// A connection with the raw-trade stream of every name, ready to be read; not to the address `not` while there is another.
pub fn link(address: &Address, names: &[String], not: Option<SocketAddr>) -> io::Result<Box<Conn>> {
    link_avoiding(address, names, not.as_slice())
}

/// [`link`], to none of the addresses `not` while there is another.
pub fn link_avoiding(
    address: &Address,
    names: &[String],
    not: &[SocketAddr],
) -> io::Result<Box<Conn>> {
    if names.len() > MAX_STREAMS {
        return Err(io::Error::other(format!(
            "{} coins do not fit one connection of {MAX_STREAMS} streams: split them",
            names.len()
        )));
    }
    let mut conn = Box::new(Conn::open_avoiding(
        &address.stream.0,
        address.stream.1,
        "/public/stream",
        address.tls.clone(),
        true,
        not,
    )?);
    subscribe(&mut conn, names)?;
    Ok(conn)
}

/// Asks for the raw-trade stream of every name on an open connection to `/public/stream`.
pub fn subscribe(conn: &mut Conn, names: &[String]) -> io::Result<()> {
    streams(conn, "SUBSCRIBE", names)
}

fn streams(conn: &mut Conn, method: &str, names: &[String]) -> io::Result<()> {
    for (i, chunk) in names.chunks(BATCH).enumerate() {
        let params: Vec<String> = chunk
            .iter()
            .map(|s| format!("{}@trade", s.to_lowercase()))
            .collect();
        let message = serde_json::json!({"method": method, "params": params, "id": i + 1});
        conn.send_text(&message.to_string())?;
        // Prints of the batches already asked for come meanwhile: read and dropped, the other connection carries them.
        let until = Instant::now() + BATCH_PAUSE;
        let mut refused = None;
        while Instant::now() < until {
            let came = conn.poll(|text, _| {
                if text.starts_with(b"{\"error\"") {
                    refused = Some(String::from_utf8_lossy(text).into_owned());
                }
            })?;
            if !came {
                std::thread::sleep(Duration::from_millis(1));
            }
        }
        if let Some(e) = refused {
            return Err(io::Error::other(e));
        }
    }
    Ok(())
}

/// `lines_pick`, the slow thread's side: when to compare, and the lines the chooser gave, moved one a turn.
pub struct Picking {
    candidates: usize,
    flags: Arc<Flags>,
    asks: Sender<Ask>,
    outcomes: Receiver<Outcome>,
    /// A bit for each slot whose line was made anew since the last comparison: a new line is one taken as it comes, whatever
    /// made it (the start, a loss, another list of names, its age).
    wanted: u32,
    busy: bool,
    asked_at: Option<Instant>,
    waiting: VecDeque<Move>,
    /// The address each slot's newest opened connection stands on, moved lines too.
    newest: [Option<SocketAddr>; 16],
}

impl Picking {
    pub fn new(
        candidates: usize,
        flags: Arc<Flags>,
        asks: Sender<Ask>,
        outcomes: Receiver<Outcome>,
    ) -> Picking {
        Picking {
            candidates,
            flags,
            asks,
            outcomes,
            wanted: 0,
            busy: false,
            asked_at: None,
            waiting: VecDeque::new(),
            newest: [None; 16],
        }
    }
}

/// The living list and what the first thread has been told of it.
pub struct Quiet {
    pub pool: Pool,
    /// Coins the core is told are left out.
    told: BTreeSet<u16>,
    /// Of them those that hold nothing of ours: they may leave the feed.
    freed: BTreeSet<u16>,
    /// The kept connection the prices are read on.
    client: Option<Client>,
    read_at: Instant,
}

impl Quiet {
    /// The list as the start found it, with `held` = the coins the state file holds something of: they are heard until the
    /// first thread says otherwise. The contracts of the others are marked.
    pub fn new(pool: Pool, contracts: &mut [Contract], held: &BTreeSet<u16>) -> Quiet {
        let mut freed = BTreeSet::new();
        for (i, c) in (0u16..).zip(contracts.iter_mut()) {
            c.out = c.crypto && pool.out(&c.name) && !held.contains(&i);
            if c.out {
                freed.insert(i);
            }
        }
        Quiet {
            pool,
            told: BTreeSet::new(),
            freed,
            client: None,
            read_at: Instant::now(),
        }
    }
}

/// A reading of the prices that took longer is not believed.
const PRICES_WITHIN: Duration = Duration::from_secs(2);

/// The prices of `/fapi/v1/ticker/price`, every symbol.
pub fn prices(body: &[u8]) -> io::Result<HashMap<String, Px>> {
    let v: serde_json::Value = serde_json::from_slice(body)?;
    Ok(v.as_array()
        .ok_or_else(|| io::Error::other("prices are not a list"))?
        .iter()
        .filter_map(|p| {
            let px = fixed(p["price"].as_str()?.as_bytes(), &mut 0)?;
            Some((p["symbol"].as_str()?.to_string(), px))
        })
        .collect())
}

pub struct Slow {
    pub address: Address,
    /// The coin table, in the order of the indexes; the past's thread reads it.
    pub contracts: Arc<Mutex<Vec<Contract>>>,
    /// What the connections ask for ([`heard`]).
    pub names: Vec<String>,
    /// `lines full+ours`: what the first connection asks for instead ([`every`]).
    pub full: Option<Vec<String>>,
    /// `lines split N`: each coin's group; connections `2 g` and `2 g + 1` ask for the names of group `g`. A connection
    /// after them (`+ours`) asks for all of ours.
    pub split: Option<Groups>,
    pub conns: usize,
    /// The address each slot's newest connection stands on.
    pub peers: Vec<Option<SocketAddr>>,
    pub shared: Arc<Shared>,
    pub cmds: SyncSender<Cmd>,
    pub disk_names: Sender<Word>,
    /// The living list of left-out coins; `None` = the settings name none.
    pub quiet: Option<Quiet>,
    /// `lines_pick`; `None` = lines as they come.
    pub picking: Option<Picking>,
    /// The offset in use, by the round trip it was read on.
    pub best: Cell<Option<Trip>>,
    /// The record's directory.
    pub record: PathBuf,
}

impl Slow {
    /// The slots that ask for ours: all, but the full line's.
    fn ours_slots(&self) -> u32 {
        let all = (1 << self.conns) - 1;
        all & !u32::from(self.full.is_some())
    }

    /// The slots to make anew when ours change from `old` to `new`: of a split only the groups that differ.
    fn changed(&self, old: &[String], new: &[String]) -> u32 {
        let Some(groups) = &self.split else {
            return if old == new { 0 } else { self.ours_slots() };
        };
        // `+ours`: the connection after the groups' hears every change
        let spare = if old == new || self.conns.is_multiple_of(2) {
            0
        } else {
            1 << (self.conns - 1)
        };
        (0..self.conns / 2).fold(spare, |slots, g| {
            let group = g as u8;
            if groups.pick(old, group) == groups.pick(new, group) {
                slots
            } else {
                slots | 0b11 << (2 * g)
            }
        })
    }

    /// The group a slot carries, of a split.
    fn group_of_slot(&self, slot: usize) -> Option<u8> {
        self.split.as_ref()?;
        (slot / 2 < self.conns / 2).then_some((slot / 2) as u8)
    }

    /// What the line of a slot asks for.
    fn names_of(&self, slot: usize) -> Vec<String> {
        if let (Some(groups), Some(g)) = (self.split.as_ref(), self.group_of_slot(slot)) {
            return groups.pick(&self.names, g);
        }
        let full = self.full.as_ref().filter(|_| slot == 0);
        full.unwrap_or(&self.names).clone()
    }

    /// `lines_pick`: the addresses a new line of the slot keeps off, those of the lines that carry the same coins: where
    /// they stand now, and where their newest connection went.
    fn held_apart(&self, slot: usize) -> Vec<SocketAddr> {
        let Some(p) = &self.picking else {
            return Vec::new();
        };
        let group = self.group_of_slot(slot);
        if self.split.is_some() && group.is_none() {
            return Vec::new();
        }
        let mates =
            (0..self.conns).filter(|&other| other != slot && self.group_of_slot(other) == group);
        mates
            .flat_map(|other| {
                let newest = p.newest.get(other).copied().flatten();
                [p.flags.stands(other), newest]
            })
            .flatten()
            .collect()
    }

    /// The socket of a new line, for the disk thread: before the first thread has the line, which it knows by the first second
    /// written of it.
    fn tell_socket(&mut self, slot: usize, conn: &Conn) {
        if let Some(peer) = self.peers.get_mut(slot) {
            *peer = Some(conn.peer());
        }
        if let Some(newest) = self.picking.as_mut().and_then(|p| p.newest.get_mut(slot)) {
            *newest = Some(conn.peer());
        }
        match conn.second() {
            Ok(sock) => {
                let _ = self.disk_names.send(Word::Socket(Socket {
                    slot: u8::try_from(slot).unwrap_or(u8::MAX),
                    port: conn.port(),
                    address: conn.peer(),
                    sock,
                }));
            }
            Err(e) => eprintln!("connection {slot}: no second handle: {e}"),
        }
    }

    fn open(&mut self, slot: usize) -> bool {
        let names = self.names_of(slot);
        // a group's two lines on two addresses
        let twin = self.group_of_slot(slot).and_then(|_| {
            let peer = self.peers.get(slot ^ 1)?;
            *peer
        });
        let apart = match self.picking {
            Some(_) => self.held_apart(slot),
            None => twin.into_iter().collect(),
        };
        match link_avoiding(&self.address, &names, &apart) {
            Ok(conn) => {
                self.tell_socket(slot, &conn);
                self.cmds.send(Cmd::Link { slot, conn }).is_ok()
            }
            Err(e) => {
                eprintln!("connection {slot}: {e}");
                false
            }
        }
    }

    /// The places as a comparison fills them: of a split the line that carries all, then each group's first line, then the
    /// second; else the slots in their order. A bit of a place's `coins` = it carries that compared coin.
    fn places(&self, coins: &[(u16, String)], wanted: u32) -> Vec<Place> {
        let mut slots: Vec<usize> = (0..self.conns).collect();
        if self.split.is_some() {
            slots.sort_by_key(|&s| (self.group_of_slot(s).is_some(), s % 2, s));
        }
        slots
            .into_iter()
            .map(|slot| {
                let names = self.names_of(slot);
                let bits = coins.iter().enumerate().fold(0u16, |bits, (i, c)| {
                    bits | u16::from(names.contains(&c.1)) << i
                });
                Place {
                    slot: slot as u8,
                    coins: bits,
                    wanted: wanted & (1 << slot) != 0,
                }
            })
            .collect()
    }

    /// The compared coins that are in the pool now.
    fn compared(&self) -> Vec<(u16, String)> {
        let Ok(table) = self.contracts.lock() else {
            return Vec::new();
        };
        let names = pick::COINS
            .iter()
            .filter(|n| self.names.iter().any(|m| m == *n));
        names
            .filter_map(|&n| {
                let at = table.iter().position(|c| c.name == n)?;
                Some((u16::try_from(at).ok()?, n.to_string()))
            })
            .collect()
    }

    /// `lines_pick`, once a turn: ask for a comparison when lines are new and one is due, take its outcome, move one line.
    fn picking(&mut self, born: &mut [Option<Instant>]) {
        let Some(p) = self.picking.as_mut() else {
            return;
        };
        let mut words = Vec::new();
        if let Ok(outcome) = p.outcomes.try_recv() {
            p.busy = false;
            words = outcome.words;
            p.waiting.extend(outcome.moves);
        }
        // every line stands: the comparison is of lines beside each other
        let stand = born.iter().all(Option::is_some);
        let due = p.asked_at.is_none_or(|at| at.elapsed() >= pick::EVERY);
        let ask = (p.wanted != 0 && stand && due && !p.busy && p.waiting.is_empty()).then(|| {
            let few = match p.asked_at {
                None => p.candidates,
                Some(_) => p.candidates.min(pick::AFTER_LOSS),
            };
            (p.wanted, few)
        });
        let next = p.waiting.pop_front();
        for w in words {
            self.say("pick", w);
        }
        if let Some((wanted, candidates)) = ask {
            let coins = self.compared();
            let places = self.places(&coins, wanted);
            if let Some(p) = self.picking.as_mut() {
                (p.wanted, p.busy, p.asked_at) = (0, true, Some(Instant::now()));
                let _ = p.asks.send(Ask {
                    places,
                    coins,
                    candidates,
                });
            }
        }
        if let Some(m) = next {
            self.move_line(m, born);
        }
    }

    /// A compared line is asked for its place's coins and handed to the first thread, which reads it beside the old one before
    /// the old one goes. The clock and the other connections wait while it is asked.
    fn move_line(&mut self, mut m: Move, born: &mut [Option<Instant>]) {
        let slot = m.slot;
        // a line of the slot is being made anew: it goes first
        if self.shared.want.load(Relaxed) & (1 << slot) != 0 {
            return;
        }
        if self.held_apart(slot).contains(&m.conn.peer()) {
            self.say(
                "pick",
                format!("line {slot} stays: a twin has the address meanwhile"),
            );
            return;
        }
        let names = self.names_of(slot);
        let more: Vec<String> = names
            .iter()
            .filter(|n| !m.have.contains(n))
            .cloned()
            .collect();
        m.have.retain(|n| !names.contains(n));
        let asked = subscribe(&mut m.conn, &more)
            .and_then(|()| streams(&mut m.conn, "UNSUBSCRIBE", &m.have));
        if let Err(e) = asked {
            self.say(
                "pick",
                format!("line {slot} stays: the new one failed: {e}"),
            );
            return;
        }
        self.tell_socket(slot, &m.conn);
        let sent = self.cmds.send(Cmd::Move { slot, conn: m.conn });
        if let (Ok(()), Some(born)) = (sent, born.get_mut(slot)) {
            *born = Some(Instant::now());
        }
    }

    fn clock(&self) {
        match offset(&self.address) {
            Ok((o, rtt)) => {
                let limit = self.shared.rtt_limit_ns.load(Relaxed);
                // the dry form judges the gate and holds nothing: it keeps its own offset whatever the trip
                let judged_only = self.shared.judged_only.load(Relaxed);
                if judged_only {
                    self.shared.offset_ns.store(o, Relaxed);
                }
                if limit > 0 && rtt >= limit {
                    // the last one from a short round trip stays
                    eprintln!("clock: round trip {:.2} ms, not taken", rtt as f64 / 1e6);
                    return;
                }
                let new = Trip {
                    offset_ns: o,
                    rtt_ns: rtt,
                    at_ns: now_ns(),
                };
                let (used, read_now) = keep(self.best.get(), new);
                self.best.set(Some(used));
                if !judged_only {
                    self.shared.offset_ns.store(used.offset_ns, Relaxed);
                }
                self.shared.clock_error_ns.store(used.rtt_ns / 2, Relaxed);
                if read_now {
                    self.shared.offset_at_ns.store(new.at_ns, Relaxed);
                }
                eprintln!(
                    "clock offset {:.2} ms (round trip {:.2} ms){}",
                    used.offset_ns as f64 / 1e6,
                    used.rtt_ns as f64 / 1e6,
                    if used == new { "" } else { ", kept" }
                );
            }
            Err(e) => eprintln!("clock: {e}"),
        }
    }

    /// Reads `exchangeInfo` again; a bit for each slot that has a new name to ask for.
    fn listings(&mut self) -> u32 {
        let new = match list(&self.address) {
            Ok(now) => now,
            Err(e) => {
                eprintln!("exchangeInfo: {e}");
                return 0;
            }
        };
        let (added, changed, names, all, (foreign, dealt)) = match self.contracts.lock() {
            Ok(mut table) => {
                let (added, changed) = relist(&mut table, new);
                let first_new = table.len() - added.len();
                let foreign: Vec<u16> = (0u16..)
                    .zip(table.iter())
                    .skip(first_new)
                    .filter(|(_, c)| !c.crypto)
                    .map(|(i, _)| i)
                    .collect();
                let all = self.full.as_ref().map(|_| every(&table));
                let dealt: Vec<(u16, u8)> = match self.split.as_mut() {
                    // not in the day's counts yet: to the lightest group
                    Some(g) => (0u16..)
                        .zip(table.iter())
                        .skip(first_new)
                        .map(|(i, c)| (i, g.add(&c.name, 0)))
                        .collect(),
                    None => Vec::new(),
                };
                (added, changed, heard(&table), all, (foreign, dealt))
            }
            Err(_) => return 0,
        };
        for name in &added {
            eprintln!("new listing {name}");
            let _ = self.cmds.send(Cmd::Coin(name.as_bytes().to_vec()));
            let _ = self.disk_names.send(Word::Coin(name.clone()));
        }
        // after the new coins have their places
        if self.full.is_some() {
            for coin in foreign {
                let _ = self.cmds.send(Cmd::Foreign(alpha_bot::types::Coin(coin)));
            }
        }
        for (coin, group) in dealt {
            let coin = alpha_bot::types::Coin(coin);
            let _ = self.cmds.send(Cmd::Group { coin, group });
        }
        if changed {
            // after the new coins have their places
            self.shared.listed.fetch_add(1, Relaxed);
        }
        let mut renew = self.changed(&self.names, &names);
        self.names = names;
        if all != self.full {
            renew |= 1;
        }
        self.full = all;
        renew
    }

    /// The exchange's time, ns.
    fn exchange_ns(&self) -> i64 {
        now_ns() + self.shared.offset_ns.load(Relaxed)
    }

    fn say(&self, kind: &'static str, words: String) {
        eprintln!("{kind}: {words}");
        let at_ns = self.exchange_ns();
        let _ = self.disk_names.send(Word::Line { at_ns, kind, words });
    }

    /// Reads the list's file again.
    fn take_list(&mut self) {
        let today = self.exchange_ns().div_euclid(DAY_MS * 1_000_000);
        let Some(q) = self.quiet.as_mut() else {
            return;
        };
        match q.pool.take(today) {
            (Took::New, Some(words)) => self.say("left out", words),
            (Took::Bad(words), _) => self.say("alarm", words),
            _ => {}
        }
    }

    /// Lays the list beside the coin table: the first thread is told of each coin that changed, and a coin that holds nothing
    /// of ours leaves the feed or comes back to it. Gives the slots that have other names to ask for.
    fn settle(&mut self) -> u32 {
        let Some(q) = self.quiet.as_mut() else {
            return 0;
        };
        let freed = self
            .shared
            .freed
            .lock()
            .map(|mut f| f.drain(..).collect::<Vec<u16>>())
            .unwrap_or_default();
        q.freed
            .extend(freed.into_iter().filter(|c| q.told.contains(c)));
        let (mut tell, mut moved) = (Vec::new(), Vec::new());
        let names = match self.contracts.lock() {
            Ok(mut table) => {
                for (i, c) in (0u16..).zip(table.iter_mut()) {
                    let left = c.crypto && q.pool.out(&c.name);
                    if left && q.told.insert(i) {
                        tell.push((i, true));
                    }
                    if !left {
                        q.freed.remove(&i);
                        if q.told.remove(&i) || c.out {
                            tell.push((i, false));
                        }
                    }
                    let out = left && q.freed.contains(&i);
                    if c.out != out {
                        c.out = out;
                        moved.push(i);
                    }
                }
                heard(&table)
            }
            Err(_) => return 0,
        };
        for (coin, out) in tell {
            let coin = alpha_bot::types::Coin(coin);
            let _ = self.cmds.send(Cmd::Out { coin, out });
        }
        if moved.is_empty() {
            return 0;
        }
        // a day's count of a coin heard only in part is not whole; the words stand at the head of each new day's file
        let _ = self.disk_names.send(Word::Pool {
            standing: q.pool.standing(),
            broken: moved,
        });
        // the past's thread gives the rules anew
        self.shared.listed.fetch_add(1, Relaxed);
        let renew = self.changed(&self.names, &names);
        self.names = names;
        renew
    }

    /// A coin that wakes comes back at once: the left-out coins' prices, every 10 s.
    fn wake(&mut self) {
        let Some(q) = self.quiet.as_mut() else {
            return;
        };
        if q.read_at.elapsed() < Duration::from_millis(READ_EVERY_MS.unsigned_abs())
            || q.pool.asleep().next().is_none()
        {
            return;
        }
        q.read_at = Instant::now();
        let read = (|| -> io::Result<HashMap<String, Px>> {
            if q.client.is_none() {
                let (host, port) = &self.address.rest;
                // no wait of it is long: the clock and the connections are on this thread
                let tls = self.address.tls.clone();
                q.client = Some(Client::connect_within(host, *port, tls, PRICES_WITHIN)?);
            }
            let Some(c) = q.client.as_mut() else {
                return Err(io::Error::other("no connection"));
            };
            c.whole = Some(PRICES_WITHIN);
            prices(&c.ok("/fapi/v1/ticker/price")?)
        })();
        let read = read.and_then(|p| {
            (q.read_at.elapsed() <= PRICES_WITHIN)
                .then_some(p)
                .ok_or_else(|| io::Error::other("the answer came late"))
        });
        let now_ms = self.exchange_ns() / 1_000_000;
        let Some(q) = self.quiet.as_mut() else {
            return;
        };
        match read {
            Ok(prices) => {
                let woke = q.pool.reading(now_ms, &prices);
                for (name, was, px) in woke {
                    let e8 = E8 as f64;
                    let why = format!(
                        "{name}\t2 % within 60 s: {} to {}",
                        was as f64 / e8,
                        px as f64 / e8
                    );
                    self.say("wake", why);
                }
            }
            Err(e) => {
                q.client = None;
                q.pool.failed += 1;
                let words = format!("{e}; {} readings failed since the start", q.pool.failed);
                self.say("wake reading failed", words);
            }
        }
    }

    /// Once a day, the exchange's public tick of each coin, for the comparison to hold its names to.
    fn ticks(&self) {
        let today = now_ns().div_euclid(DAY_MS * 1_000_000);
        let file = self
            .record
            .join(format!("ticks-{}.tsv", date_of_day(today)));
        if file.exists() {
            return;
        }
        let saved = list(&self.address).and_then(|contracts| {
            let rows: String = contracts
                .iter()
                .map(|c| format!("{}\t{}\n", c.name, c.tick))
                .collect();
            let tmp = self.record.join("ticks.tmp");
            std::fs::write(&tmp, rows)?;
            std::fs::rename(&tmp, &file)
        });
        if let Err(e) = saved {
            eprintln!("the day's ticks not saved: {e}");
        }
    }

    /// The oldest day of sends that is due, packed on a thread of its own: it takes seconds, and the clock and the connections
    /// wait for none of them.
    fn pack(&self) {
        let today = now_ns().div_euclid(DAY_MS * 1_000_000);
        pack::in_background(self.record.clone(), today);
    }

    /// Until `shared.stop` or `until`.
    pub fn run(mut self, until: Option<Instant>) {
        self.clock();
        let mut born: Vec<Option<Instant>> = vec![None; self.conns];
        self.shared.want.fetch_or((1 << self.conns) - 1, Relaxed);
        // the start's list into the record, and the first thread told of it
        if let Some(q) = self.quiet.as_ref() {
            let standing = q.pool.standing();
            self.say("left out", standing.clone());
            let _ = self.disk_names.send(Word::Pool {
                standing,
                broken: Vec::new(),
            });
        }
        self.settle();
        let (mut clock_at, mut list_at) = (Instant::now(), Instant::now());
        while !self.shared.stop.load(Relaxed) && until.is_none_or(|u| Instant::now() < u) {
            let want = self.shared.want.swap(0, Relaxed);
            for (slot, born) in born.iter_mut().enumerate() {
                let age = RENEW.saturating_sub(STAGGER * slot as u32);
                if want & (1 << slot) != 0 || born.is_some_and(|b| b.elapsed() > age) {
                    if self.open(slot) {
                        *born = Some(Instant::now());
                        if let Some(p) = self.picking.as_mut() {
                            p.wanted |= 1 << slot;
                        }
                    } else {
                        self.shared.want.fetch_or(1 << slot, Relaxed);
                        std::thread::sleep(Duration::from_secs(1));
                    }
                }
            }
            if clock_at.elapsed() > Duration::from_secs(60) {
                clock_at = Instant::now();
                self.clock();
                self.pack();
                self.ticks();
            }
            let mut anew = 0;
            if list_at.elapsed() > LIST_EVERY {
                list_at = Instant::now();
                anew = self.listings();
                self.take_list();
            }
            self.wake();
            // the living list changes what is ours: the full line's list stands
            anew |= self.settle();
            if anew != 0 {
                self.shared.want.fetch_or(anew, Relaxed);
            }
            self.picking(&mut born);
            std::thread::sleep(Duration::from_millis(100));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::{channel, sync_channel, Receiver};

    #[test]
    fn only_what_our_rules_trade_is_listened_to() {
        let body = br#"{"symbols":[
            {"symbol":"AUSDT","status":"TRADING","deliveryDate":4133404800000,"contractType":"PERPETUAL","underlyingType":"COIN","quoteAsset":"USDT","filters":[]},
            {"symbol":"AUSDC","status":"TRADING","deliveryDate":4133404800000,"contractType":"PERPETUAL","underlyingType":"COIN","quoteAsset":"USDC","filters":[]},
            {"symbol":"MSTRUSDT","status":"TRADING","deliveryDate":4133404800000,"contractType":"TRADIFI_PERPETUAL","underlyingType":"EQUITY","quoteAsset":"USDT","filters":[]},
            {"symbol":"BUSDT","status":"TRADING","deliveryDate":4133404800000,"contractType":"PERPETUAL","underlyingType":"COIN","quoteAsset":"USDT","filters":[]}]}"#;
        let table = trading(body).unwrap();
        assert_eq!(heard(&table), ["AUSDT", "BUSDT"]);
        assert_eq!(table.len(), 4, "every contract keeps its place");
    }

    #[test]
    fn a_new_reading_keeps_the_places() {
        let coin = |name: &str, tick| Contract {
            name: name.into(),
            tick,
            lot: 1,
            min_usd: 1,
            market_max: 1,
            dollar: true,
            quote: "USDT".into(),
            onboard_ms: 0,
            trading: true,
            crypto: true,
            out: false,
        };
        let mut table = vec![coin("AUSDT", 10), coin("BUSDT", 10)];
        let same = table.clone();
        assert_eq!(relist(&mut table, same), (Vec::new(), false));
        let (added, changed) = relist(&mut table, vec![coin("CUSDT", 1), coin("BUSDT", 100)]);
        assert_eq!((added, changed), (vec!["CUSDT".to_string()], true));
        let got: Vec<_> = table
            .iter()
            .map(|c| (&*c.name, c.tick, c.trading))
            .collect();
        assert_eq!(
            got,
            [
                ("AUSDT", 10, false),
                ("BUSDT", 100, true),
                ("CUSDT", 1, true)
            ]
        );
    }

    #[test]
    fn only_a_crypto_perpetual_in_usdt_is_traded() {
        let one = |name: &str, kind: &str, under: &str, quote: &str| {
            format!(
                r#"{{"symbol":"{name}","contractType":"{kind}","underlyingType":"{under}","quoteAsset":"{quote}","status":"TRADING","deliveryDate":4133404800000}}"#
            )
        };
        let body = format!(
            r#"{{"symbols":[{},{},{},{},{},{}]}}"#,
            one("AUSDT", "PERPETUAL", "COIN", "USDT"),
            one("BUSDT", "PERPETUAL", "COIN", "EUR"),
            one("LYNUSDT", "PERPETUAL", "COIN", "USDT"),
            one("AUSDC", "PERPETUAL", "COIN", "USDC"),
            one("BTCDOMUSDT", "PERPETUAL", "INDEX", "USDT"),
            one("TSLAUSDT", "TRADIFI_PERPETUAL", "EQUITY", "USDT"),
        );
        let got: Vec<_> = trading(body.as_bytes())
            .unwrap()
            .into_iter()
            .map(|c| (c.name, c.crypto))
            .collect();
        assert_eq!(got.len(), 6, "all have a place in the table");
        assert!(got
            .iter()
            .all(|(name, crypto)| *crypto == (name == "AUSDT")));
    }

    #[test]
    fn trading_without_a_settlement_date() {
        let body = br#"{"symbols":[
            {"symbol":"AUSDT","quoteAsset":"USDT","status":"TRADING","deliveryDate":4133404800000,"filters":[
                {"filterType":"PRICE_FILTER","tickSize":"0.10"},{"filterType":"LOT_SIZE","stepSize":"0.001"},
                {"filterType":"MIN_NOTIONAL","notional":"5"},{"filterType":"MARKET_LOT_SIZE","maxQty":"120"}]},
            {"symbol":"BUSDT","status":"SETTLING","deliveryDate":4133404800000},
            {"symbol":"CUSDT","status":"TRADING","deliveryDate":1813910400000}]}"#;
        let got = trading(body).unwrap();
        assert_eq!(
            got,
            [Contract {
                name: "AUSDT".into(),
                tick: 10_000_000,
                lot: 100_000,
                min_usd: 500_000_000,
                market_max: 12_000_000_000,
                dollar: true,
                quote: "USDT".into(),
                onboard_ms: 0,
                trading: true,
                crypto: false,
                out: false
            }]
        );
    }

    /// The thread with no exchange behind it: the list's file, two coins and what it tells the others.
    fn with_list(name: &str, held: &[u16], out: &[&str]) -> (Slow, Receiver<Cmd>, PathBuf) {
        let dir = std::env::temp_dir().join(format!("tk1129-slow-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("quiet.txt");
        write_list(&file, 0, out);
        let body = br#"{"symbols":[
            {"symbol":"AUSDT","status":"TRADING","deliveryDate":4133404800000,"contractType":"PERPETUAL","underlyingType":"COIN","quoteAsset":"USDT","filters":[]},
            {"symbol":"BUSDT","status":"TRADING","deliveryDate":4133404800000,"contractType":"PERPETUAL","underlyingType":"COIN","quoteAsset":"USDT","filters":[]}]}"#;
        let mut contracts = trading(body).unwrap();
        let shared = Arc::new(Shared::default());
        let mut pool = Pool::new(file.clone());
        let today = now_ns().div_euclid(DAY_MS * 1_000_000);
        assert_eq!(pool.take(today).0, Took::New);
        let quiet = Quiet::new(pool, &mut contracts, &held.iter().copied().collect());
        let (cmds, heard_by_the_first) = sync_channel(16);
        let (disk_names, _disk) = channel();
        // a port nothing listens on
        let closed = ("127.0.0.1".to_string(), 1);
        let address = Address {
            rest: closed.clone(),
            stream: closed.clone(),
            archive: closed,
            tls: crate::http::tls_config().unwrap(),
        };
        let slow = Slow {
            address,
            names: super::heard(&contracts),
            full: None,
            split: None,
            peers: vec![None; 2],
            contracts: Arc::new(Mutex::new(contracts)),
            conns: 2,
            shared,
            cmds,
            disk_names,
            quiet: Some(quiet),
            picking: None,
            best: Default::default(),
            record: dir,
        };
        (slow, heard_by_the_first, file)
    }

    /// A list counted on the day `back` days before today.
    fn write_list(file: &PathBuf, back: i64, out: &[&str]) {
        let day = now_ns().div_euclid(DAY_MS * 1_000_000) - back;
        let names = out.iter().map(|n| n.to_string()).collect();
        let text = alpha_bot::quiet::write(&date_of_day(day), "x=1", &names);
        std::fs::write(file, text).unwrap();
    }

    fn told(rx: &Receiver<Cmd>) -> Vec<(u16, bool)> {
        std::iter::from_fn(|| rx.try_recv().ok())
            .filter_map(|c| match c {
                Cmd::Out { coin, out } => Some((coin.0, out)),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn a_coin_with_a_lot_stays_in_the_feed_until_it_holds_nothing() {
        let (mut slow, rx, _) = with_list("held", &[0], &["AUSDT"]);
        assert_eq!(slow.names, ["AUSDT", "BUSDT"]);
        assert_eq!(slow.settle(), 0);
        assert_eq!(told(&rx), [(0, true)], "no new entry from now on");
        assert!(slow.settle() == 0 && slow.names.len() == 2);
        slow.shared.freed.lock().unwrap().push(0);
        assert_eq!(slow.settle(), 0b11);
        assert_eq!(slow.names, ["BUSDT"]);
    }

    #[test]
    fn a_coin_the_next_list_lacks_comes_back() {
        let (mut slow, rx, file) = with_list("back", &[], &["AUSDT"]);
        assert_eq!(slow.names, ["BUSDT"]);
        slow.settle();
        assert_eq!(told(&rx), [(0, true)]);
        write_list(&file, 0, &[]);
        slow.take_list();
        assert_eq!(slow.settle(), 0b11);
        assert_eq!((slow.names.len(), told(&rx)), (2, vec![(0, false)]));
        assert!(!slow.contracts.lock().unwrap()[0].out);
    }

    #[test]
    fn a_failed_reading_of_the_prices_changes_nothing_and_is_counted() {
        let (mut slow, _rx, _) = with_list("fail", &[], &["AUSDT"]);
        slow.settle();
        if let Some(q) = slow.quiet.as_mut() {
            q.read_at = Instant::now() - Duration::from_millis(READ_EVERY_MS.unsigned_abs());
        }
        slow.wake();
        let q = slow.quiet.as_ref().unwrap();
        assert!(q.pool.failed == 1 && q.pool.out("AUSDT"));
        assert!(slow.settle() == 0 && slow.names == ["BUSDT"]);
    }

    #[test]
    fn of_a_split_only_the_group_that_changed_is_made_anew() {
        let (mut slow, _rx, _) = with_list("split", &[], &[]);
        slow.conns = 4;
        slow.split = Some(Groups::deal(
            2,
            vec![("AUSDT".into(), 2), ("BUSDT".into(), 1)],
        ));
        let names = |n: &[&str]| n.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let both = names(&["AUSDT", "BUSDT"]);
        assert_eq!(slow.changed(&both, &both), 0);
        assert_eq!(slow.changed(&both, &names(&["BUSDT"])), 0b0011);
        assert_eq!(slow.changed(&both, &names(&["AUSDT"])), 0b1100);
        // `+ours`: a fifth connection, renewed with any change
        slow.conns = 5;
        assert_eq!(slow.changed(&both, &both), 0);
        assert_eq!(slow.changed(&both, &names(&["BUSDT"])), 0b10011);
    }

    #[test]
    fn the_days_counts() {
        let body = br#"[{"symbol":"AUSDT","count":7,"volume":"1"}]"#;
        assert_eq!(trades_of(body).unwrap().get("AUSDT"), Some(&7));
    }

    #[test]
    fn the_exchanges_prices() {
        let body = br#"[{"symbol":"AUSDT","price":"1.02","time":1}]"#;
        assert_eq!(prices(body).unwrap().get("AUSDT"), Some(&102_000_000));
    }
}
