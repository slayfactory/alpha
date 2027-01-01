//! The bot's mouth (TK-1129): [`types::Act`] to Binance's USD-M messages, Binance's messages to [`types::Answer`]. No socket, no thread, no
//! clock: the caller owns the connections and gives the time. After the start nothing here allocates. The exchange's rules this rests on, each
//! with its link, and what only a first live send can settle: `kb/task/TK-1129/wire.md`.
//!
//! - [`Writer`]: an act as a WebSocket API request (a logged-on session, or signed one by one); [`Writer::opening`], the listen key, positions.
//! - [`Hearer`]: a reply or an event of the account's stream as [`Heard`].
//! - [`recover`]: what is asked over REST after a lost stream or a restart, and its replies.
//! - [`Limits`]: our own count of orders; an exit always passes.
//! - [`codes`]: what each error code means to the bot.

use alpha_bot::types::{Coin, OrderId, Px, Qty};

pub mod codes;
pub mod hear;
pub mod json;
pub mod limits;
pub mod num;
pub mod recover;
pub mod say;
pub mod send;
pub mod sign;

pub use hear::{AlgoState, DummyWord, Heard, Hearer, Position, Setup, TrigWord};
pub use limits::Limits;
pub use send::{Unsendable, Windows, Writer};
pub use sign::{Account, Key};

/// The longest symbol carried (the exchange's longest are under 20 bytes).
pub const SYMBOL_MAX: usize = 24;

/// A contract's name as bytes of fixed length.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Symbol {
    bytes: [u8; SYMBOL_MAX],
    len: u8,
}

impl Symbol {
    /// `None` for an empty or a too long name, and for one with a byte that a JSON string or a query would not carry as it is.
    pub fn new(name: &[u8]) -> Option<Symbol> {
        let plain = name
            .iter()
            .all(|&b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_');
        let mut bytes = [0; SYMBOL_MAX];
        bytes.get_mut(..name.len())?.copy_from_slice(name);
        let len = u8::try_from(name.len()).ok()?;
        (plain && len > 0).then_some(Symbol { bytes, len })
    }

    pub fn as_bytes(&self) -> &[u8] {
        self.bytes.get(..usize::from(self.len)).unwrap_or(&[])
    }
}

/// What the mouth knows of a contract.
#[derive(Clone, Copy, Debug)]
pub struct Contract {
    pub symbol: Symbol,
    /// `tickSize` and `stepSize`, 1e-8.
    pub tick: Px,
    pub step: Qty,
}

/// The bot's table of coins: the core's [`Coin`] is an index into it. Made once at the start.
#[derive(Clone, Debug, Default)]
pub struct Coins {
    /// `None` = not traded.
    list: Vec<Option<Contract>>,
    not_traded: Vec<(Coin, String)>,
    /// Indices in the order of the symbols.
    by_name: Vec<u16>,
}

impl Coins {
    /// `list[i]` is `Coin(i)`.
    pub fn new(list: Vec<Contract>) -> Coins {
        Coins::of(list.into_iter().map(Some).collect())
    }

    /// The same from the exchange's names, `(symbol, tickSize, stepSize)`; row `i` is `Coin(i)`. A name that is not `A-Z`, `0-9`, `_`
    /// (the exchange has Chinese ones) is **not traded**: it keeps its row, so no other coin moves, it is said on stderr, and it is in
    /// [`Coins::not_traded`]. The exchange's pages ask for percent-coding in a REST query and say nothing of the WebSocket API.
    pub fn listed(rows: &[(&str, Px, Qty)]) -> Coins {
        let list: Vec<Option<Contract>> = rows
            .iter()
            .map(|&(name, tick, step)| {
                Symbol::new(name.as_bytes()).map(|symbol| Contract { symbol, tick, step })
            })
            .collect();
        let not_traded: Vec<(Coin, String)> = (0..=u16::MAX)
            .zip(rows.iter().zip(&list))
            .filter(|(_, (_, c))| c.is_none())
            .map(|(i, (row, _))| (Coin(i), row.0.to_string()))
            .collect();
        if !not_traded.is_empty() {
            let names: Vec<&str> = not_traded.iter().map(|(_, n)| n.as_str()).collect();
            say!(
                "wire: NOT TRADED, {} of {} contracts, a name the requests cannot carry: {}",
                names.len(),
                rows.len(),
                names.join(" ")
            );
        }
        Coins {
            not_traded,
            ..Coins::of(list)
        }
    }

    fn of(list: Vec<Option<Contract>>) -> Coins {
        let n = u16::try_from(list.len()).unwrap_or(u16::MAX);
        let mut by_name: Vec<u16> = (0..n).collect();
        by_name.sort_by_key(|&i| {
            list.get(usize::from(i))
                .copied()
                .flatten()
                .map(|c| c.symbol)
        });
        Coins {
            list,
            not_traded: Vec::new(),
            by_name,
        }
    }

    /// The exchange's list has changed: row `coin` is `name` with these steps; a new listing takes the next row. `false` = no
    /// such row can be made: a name the requests cannot carry, a row that is another coin's, a row beyond the next.
    pub fn set(&mut self, coin: Coin, name: &[u8], tick: Px, step: Qty) -> bool {
        let Some(symbol) = Symbol::new(name) else {
            return false;
        };
        let contract = Contract { symbol, tick, step };
        let i = usize::from(coin.0);
        if i == self.list.len() && i < usize::from(u16::MAX) {
            self.list.push(Some(contract));
            let at = self
                .by_name
                .partition_point(|&k| self.get(Coin(k)).map(|c| c.symbol) < Some(symbol));
            self.by_name.insert(at, coin.0);
            return true;
        }
        match self.list.get_mut(i) {
            Some(Some(c)) if c.symbol == symbol => {
                *c = contract;
                true
            }
            _ => false,
        }
    }

    /// Rows of the table, traded or not: every [`Coin`] is under it.
    pub fn len(&self) -> usize {
        self.list.len()
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    /// The coins the caller keeps out of the core's feed.
    pub fn not_traded(&self) -> &[(Coin, String)] {
        &self.not_traded
    }

    /// `None` for a coin out of the table and for one not traded.
    pub fn get(&self, coin: Coin) -> Option<&Contract> {
        self.list.get(usize::from(coin.0))?.as_ref()
    }

    pub fn find(&self, name: &[u8]) -> Option<Coin> {
        let name = Symbol::new(name)?;
        let at = self
            .by_name
            .binary_search_by_key(&Some(name), |&i| self.get(Coin(i)).map(|c| c.symbol))
            .ok()?;
        self.by_name.get(at).map(|&i| Coin(i))
    }
}

/// Our id as the exchange sees it: `r<start>-<n>`. `start` is the number of this run (seconds of its start), so that ids never repeat after a
/// restart; `n` is the core's [`OrderId`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClientId {
    pub start: u64,
    pub n: u32,
}

impl ClientId {
    pub fn of(start: u64, id: OrderId) -> ClientId {
        ClientId { start, n: id.0 }
    }

    pub fn put(self, out: &mut impl num::Sink) {
        out.put(b"r");
        num::put_int(out, self.start);
        out.put(b"-");
        num::put_int(out, u64::from(self.n));
    }

    /// The id of a dummy (`d<start>-<n>`): no order of the core's, of no lot.
    pub fn put_dummy(self, out: &mut impl num::Sink) {
        out.put(b"d");
        num::put_int(out, self.start);
        out.put(b"-");
        num::put_int(out, u64::from(self.n));
    }

    /// The id of the market sale of a dummy that filled (`dc<start>-<n>`).
    pub fn put_dummy_close(self, out: &mut impl num::Sink) {
        out.put(b"dc");
        num::put_int(out, self.start);
        out.put(b"-");
        num::put_int(out, u64::from(self.n));
    }

    /// The id of a trigger dummy (`dt<start>-<n>`): it begins with `d`, so the readers of the account's lists leave it out.
    pub fn put_trigger(self, out: &mut impl num::Sink) {
        out.put(b"dt");
        num::put_int(out, self.start);
        out.put(b"-");
        num::put_int(out, u64::from(self.n));
    }

    pub fn read_trigger(text: &[u8]) -> Option<ClientId> {
        ClientId::after(text, b"dt")
    }

    pub fn read_dummy(text: &[u8]) -> Option<ClientId> {
        ClientId::after(text, b"d")
    }

    pub fn read_dummy_close(text: &[u8]) -> Option<ClientId> {
        ClientId::after(text, b"dc")
    }

    /// `None` = not one of the bot's ids.
    pub fn read(text: &[u8]) -> Option<ClientId> {
        ClientId::after(text, b"r")
    }

    /// The id of one of the bot's resting stops ([`recover::resting_stop`]).
    pub fn read_stop(text: &[u8]) -> Option<ClientId> {
        ClientId::after(text, b"s")
    }

    fn after(text: &[u8], head: &[u8]) -> Option<ClientId> {
        let rest = text.strip_prefix(head)?;
        let dash = rest.iter().position(|&b| b == b'-')?;
        let start = num::parse_uint(rest.get(..dash)?)?;
        let n = u32::try_from(num::parse_uint(rest.get(dash + 1..)?)?).ok()?;
        Some(ClientId { start, n })
    }
}

/// Orders taken over by their id's text: left by an earlier run, on the exchange or in a lot that survived on disk.
#[derive(Debug)]
pub(crate) struct Adopted(Vec<(OrderId, ClientId)>);

/// Orders taken over, at most.
pub const ADOPTED: usize = 1024;

impl Adopted {
    pub(crate) fn new() -> Adopted {
        Adopted(Vec::with_capacity(ADOPTED))
    }

    pub(crate) fn add(&mut self, id: OrderId, client: ClientId) -> bool {
        if let Some(row) = self.0.iter_mut().find(|r| r.0 == id) {
            row.1 = client;
        } else if id.0 == 0 || self.0.len() >= ADOPTED {
            return false;
        } else {
            self.0.push((id, client));
        }
        true
    }

    /// The text of order `id` of the run `start`.
    pub(crate) fn text(&self, start: u64, id: OrderId) -> ClientId {
        let found = self.0.iter().find(|r| r.0 == id);
        found.map_or(ClientId::of(start, id), |r| r.1)
    }

    /// Our order behind this text, if it is one.
    pub(crate) fn order(&self, start: u64, client: ClientId) -> Option<OrderId> {
        let found = self.0.iter().find(|r| r.1 == client).map(|r| r.0);
        found.or_else(|| (client.start == start && client.n != 0).then_some(OrderId(client.n)))
    }
}
