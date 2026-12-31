//! TK-1129: the safety program. It hears the bot's pulse ([`alpha_bot_hands::pulse`]) and reads the exchange's positions over a
//! connection of its own. It cancels everything and sells everything, then says so, when the pulse is silent for 1 s, when the
//! positions cost more than 500 $, or when one stands in a coin the bot did not name. **It never opens**: the one order it can write
//! closes a side of a position with the very quantity the exchange told.

use std::io;

use alpha_bot::types::{Ns, E8, NS_IN_MS};
use alpha_bot_hands::pulse::{self, Reply};
use alpha_bot_hands::Tick;
use alpha_bot_wire::json::{self, Val};
use alpha_bot_wire::num::parse_dec_cut;
use alpha_bot_wire::Account;

/// Between two reads of the positions while all is well (5 of the minute's 2 400 weight a read).
const LOOK_NS: Ns = 1_000 * NS_IN_MS;
/// Between two rounds of cancelling and selling.
const AGAIN_NS: Ns = 500 * NS_IN_MS;
/// A coin named in a pulse is known for this long.
const KNOWN_NS: Ns = 5_000 * NS_IN_MS;
/// The guard says `Well` only while its own reads work.
const ABLE_NS: Ns = 5_000 * NS_IN_MS;
/// The `recvWindow` of every request: a close that reaches the exchange later than this is refused, not done.
const WINDOW_MS: u32 = 1_000;
/// The border of spec 16A.5, with one part in a hundred for rounding.
pub const LIMIT_USD: i64 = 505 * E8;

/// One signed request over the guard's own connection: status and body.
pub trait Rest {
    fn call(&mut self, method: &str, path: &str) -> io::Result<(u16, Vec<u8>)>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    Silence,
    Over,
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Said {
    Fired(Why),
    /// After firing: no order and no position is left.
    Flat,
    /// A request failed; it is tried again.
    Failing(String),
}

struct Position {
    symbol: Vec<u8>,
    long: bool,
    /// As the exchange wrote it, without the sign.
    qty: String,
    cost: i64,
}

pub struct Guard<R: Rest> {
    rest: R,
    account: Account,
    last_beat: Option<Ns>,
    /// Names of pulses, each with the last time it was named.
    known: Vec<(Vec<u8>, Ns)>,
    next: Ns,
    looked: Ns,
    /// Coins that stood unnamed at the last read.
    strange: Vec<Vec<u8>>,
    fired: bool,
    flat: bool,
    closes: u64,
}

impl<R: Rest> Guard<R> {
    pub fn new(rest: R, account: Account) -> Guard<R> {
        Guard {
            rest,
            account,
            last_beat: None,
            known: Vec::new(),
            next: Ns::MIN,
            looked: Ns::MIN / 2,
            strange: Vec::new(),
            fired: false,
            flat: false,
            closes: 0,
        }
    }

    pub fn fired(&self) -> bool {
        self.fired
    }

    /// One pulse, at `now` of the monotonic clock; the answer to send back, or none while the guard's own reads do not work.
    pub fn beat(&mut self, beat: &[u8], now: Ns) -> Option<Reply> {
        let (_, names) = pulse::read(beat)?;
        self.known.retain(|k| now - k.1 < KNOWN_NS);
        for name in names {
            match self.known.iter_mut().find(|k| k.0 == name) {
                Some(k) => k.1 = now,
                None => self.known.push((name.to_vec(), now)),
            }
        }
        self.last_beat = Some(now);
        if self.fired {
            return Some(Reply::Fired);
        }
        (now - self.looked < ABLE_NS).then_some(Reply::Well)
    }

    /// The guard's turn; it arms with the first pulse. Silence and the pauses are on the monotonic clock.
    pub fn tick(&mut self, at: Tick, say: &mut impl FnMut(Said)) {
        let now = at.mono;
        if !self.fired && self.last_beat.is_some_and(|b| now - b > pulse::SILENCE_NS) {
            self.fire(Why::Silence, now, say);
        }
        if now < self.next {
            return;
        }
        if self.fired {
            self.next = now + AGAIN_NS;
            if let Err(e) = self.sell(at.at, say) {
                say(Said::Failing(e.to_string()));
            }
            return;
        }
        self.next = now + LOOK_NS;
        match self.positions(at.at) {
            Ok(positions) => {
                self.looked = now;
                if self.last_beat.is_some() {
                    self.judge(&positions, now, say);
                }
            }
            Err(e) => say(Said::Failing(e.to_string())),
        }
    }

    fn judge(&mut self, positions: &[Position], now: Ns, say: &mut impl FnMut(Said)) {
        let cost = positions
            .iter()
            .fold(0_i64, |s, p| s.saturating_add(p.cost));
        if cost > LIMIT_USD {
            return self.fire(Why::Over, now, say);
        }
        // twice in a row: a fill may be read before the pulse that names its coin
        let strange: Vec<Vec<u8>> = positions
            .iter()
            .filter(|p| !self.known.iter().any(|k| k.0 == p.symbol))
            .map(|p| p.symbol.clone())
            .collect();
        if strange.iter().any(|s| self.strange.contains(s)) {
            return self.fire(Why::Unknown, now, say);
        }
        self.strange = strange;
    }

    fn fire(&mut self, why: Why, now: Ns, say: &mut impl FnMut(Said)) {
        self.fired = true;
        self.next = now;
        say(Said::Fired(why));
    }

    fn signed(&self, path: &str, params: &str, now: Ns) -> String {
        let query = format!(
            "{params}recvWindow={WINDOW_MS}&timestamp={}",
            now.div_euclid(NS_IN_MS)
        );
        let mut signature = Vec::new();
        self.account.sign(query.as_bytes(), true, &mut signature);
        format!(
            "{path}?{query}&signature={}",
            String::from_utf8_lossy(&signature)
        )
    }

    fn ask(&mut self, method: &str, path: &str, params: &str, now: Ns) -> io::Result<Vec<u8>> {
        let signed = self.signed(path, params, now);
        let (status, body) = self.rest.call(method, &signed)?;
        if status != 200 {
            let what = format!("{method} {path}: {status}");
            return Err(io::Error::other(what));
        }
        Ok(body)
    }

    fn positions(&mut self, now: Ns) -> io::Result<Vec<Position>> {
        let body = self.ask("GET", "/fapi/v3/positionRisk", "", now)?;
        read_positions(&body).ok_or_else(|| io::Error::other("positions unreadable"))
    }

    /// One round: every open order cancelled first, then every position closed by market.
    fn sell(&mut self, now: Ns, say: &mut impl FnMut(Said)) -> io::Result<()> {
        let body = self.ask("GET", "/fapi/v1/openOrders", "", now)?;
        let orders = read_symbols(&body).ok_or_else(|| io::Error::other("orders unreadable"))?;
        for symbol in &orders {
            let params = format!("symbol={}&", String::from_utf8_lossy(symbol));
            if let Err(e) = self.ask("DELETE", "/fapi/v1/allOpenOrders", &params, now) {
                say(Said::Failing(e.to_string()));
            }
        }
        let positions = self.positions(now)?;
        if orders.is_empty() && positions.is_empty() {
            if !self.flat {
                self.flat = true;
                say(Said::Flat);
            }
            return Ok(());
        }
        self.flat = false;
        for p in &positions {
            self.closes += 1;
            let (side, position) = if p.long {
                ("SELL", "LONG")
            } else {
                ("BUY", "SHORT")
            };
            let params = format!(
                "newClientOrderId=g{}-{}&positionSide={position}&quantity={}&side={side}&symbol={}&type=MARKET&",
                now.div_euclid(NS_IN_MS),
                self.closes,
                p.qty,
                String::from_utf8_lossy(&p.symbol)
            );
            if let Err(e) = self.ask("POST", "/fapi/v1/order", &params, now) {
                say(Said::Failing(e.to_string()));
            }
        }
        Ok(())
    }
}

fn read_positions(body: &[u8]) -> Option<Vec<Position>> {
    let rows = json::parse(body)?;
    if !body.trim_ascii_start().starts_with(b"[") {
        return None;
    }
    let mut out = Vec::new();
    for (_, row) in rows.items() {
        let text = |key: &[u8]| row.get(key).and_then(Val::text);
        let amount = std::str::from_utf8(text(b"positionAmt")?).ok()?;
        let qty = amount.trim_start_matches('-');
        let coins = parse_dec_cut(qty.as_bytes())?;
        if coins == 0 {
            continue;
        }
        let price = parse_dec_cut(text(b"entryPrice")?)?;
        let cost = i64::try_from(i128::from(coins) * i128::from(price) / i128::from(E8)).ok()?;
        out.push(Position {
            symbol: text(b"symbol")?.to_vec(),
            // one-way mode has the sign only
            long: match text(b"positionSide")? {
                b"LONG" => true,
                b"SHORT" => false,
                _ => !amount.starts_with('-'),
            },
            qty: qty.to_string(),
            cost,
        });
    }
    Some(out)
}

/// The symbols that have open orders, each once.
fn read_symbols(body: &[u8]) -> Option<Vec<Vec<u8>>> {
    let rows = json::parse(body)?;
    if !body.trim_ascii_start().starts_with(b"[") {
        return None;
    }
    let mut out: Vec<Vec<u8>> = Vec::new();
    for (_, row) in rows.items() {
        let symbol = row.get(b"symbol")?.text()?.to_vec();
        if !out.contains(&symbol) {
            out.push(symbol);
        }
    }
    Some(out)
}
