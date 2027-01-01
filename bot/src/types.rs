//! M1: what every module speaks. Prices, coins and dollars are integers in 1e-8; a product goes through `i128`.
//!
//! Two times: `t_ms` / `sig_ms` is the exchange's own stamp (milliseconds since the epoch, UTC), [`Ns`] is when the bot saw the event, on the same
//! scale. On the stored tape the second is made from the first; a rule says which of the two it reads.

/// Nanoseconds since the epoch, UTC, at which the bot saw something.
pub type Ns = i64;
/// Price of one coin, 1e-8 $.
pub type Px = i64;
/// Coins, 1e-8 of a coin.
pub type Qty = i64;
/// Dollars, 1e-8 $.
pub type Usd = i64;

pub const E8: i64 = 100_000_000;
pub const NS_IN_MS: i64 = 1_000_000;

/// The index of a contract in the bot's table of coins.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Coin(pub u16);

/// The side of the position, not of the order: a close of a long is a sale and still `Long`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Side {
    Long,
    Short,
}

impl Side {
    /// +1 for a long, -1 for a short.
    pub const fn sign(self) -> i64 {
        match self {
            Side::Long => 1,
            Side::Short => -1,
        }
    }

    pub const fn other(self) -> Side {
        match self {
            Side::Long => Side::Short,
            Side::Short => Side::Long,
        }
    }

    /// Is `a` strictly worse than `b` for this position (lower for a long)?
    pub const fn worse(self, a: Px, b: Px) -> bool {
        match self {
            Side::Long => a < b,
            Side::Short => a > b,
        }
    }
}

/// One print of the raw trade stream, `X` = `MARKET` only, already deduplicated by `id`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Print {
    pub coin: Coin,
    pub px: Px,
    pub qty: Qty,
    pub t_ms: i64,
    pub id: u64,
    pub taker_buy: bool,
}

/// Our own order number. Unique for the life of the process; the text the exchange sees is made from it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OrderId(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    /// Opens: a post-only limit (spec 5, 6).
    Entry,
    /// Closes: a third at +2.5 %, a plain limit (spec 10).
    Take,
    /// Closes: a plain limit at the stop's level for 100 ms (spec 9A, 16A.12).
    StopLimit,
    /// Closes at once.
    Market,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Order {
    pub id: OrderId,
    pub coin: Coin,
    pub side: Side,
    pub kind: Kind,
    /// 0 for a market order.
    pub px: Px,
    pub qty: Qty,
    /// The exchange's millisecond this order rests on: the judged ms of a bounce, the print that crossed the stop, the bar's end, or the
    /// millisecond at which the news of a fill was heard. The simulator counts the road from here.
    pub sig_ms: i64,
    /// When the core decided it (`Timed::at`, whole ms), beside `sig_ms`: at a colour turn the bar's end may lie `bar_close_ms` behind.
    /// The entry's is its `sig_ms`; the time of its decision is that of `Note::Bounce`.
    pub at_ms: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Send(Order),
    Cancel {
        id: OrderId,
        coin: Coin,
        sig_ms: i64,
    },
    /// The exchange's own word about one order (query by our id). Answered by [`Said::State`] or [`Said::Unknown`].
    Ask {
        id: OrderId,
        coin: Coin,
        sig_ms: i64,
    },
    /// What the account holds of a coin and side (the exchange refused a close as over the position). Answered by [`Event::Position`].
    AskPosition {
        coin: Coin,
        side: Side,
        sig_ms: i64,
    },
}

/// What the exchange said about one of our orders.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Said {
    /// It rests in the book.
    Accepted,
    /// Post-only and it would have matched at once (-5022): the blow is over for us (spec 16A.8).
    Refused,
    /// Any other refusal, with the exchange's code.
    Rejected { code: i32 },
    /// A part or the whole of it is filled; `qty` is this fill's own.
    Filled { px: Px, qty: Qty, maker: bool },
    /// Gone with `left` coins unfilled. Only this, a refusal, or fills that add up to the whole order make an order dead (spec 16A.9).
    Cancelled { left: Qty },
    /// The answer to [`Act::Ask`]: `filled` coins in all, `px` the average price of all of them, `left` not filled; `open` = it still rests or
    /// flies.
    State {
        filled: Qty,
        left: Qty,
        px: Px,
        open: bool,
    },
    /// The exchange knows no such order (never had it, or not yet).
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Answer {
    pub id: OrderId,
    /// The exchange's stamp of what happened, not of the message.
    pub stamp_ms: i64,
    pub said: Said,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Print(Print),
    Answer(Answer),
    /// Nothing but time: sent when a deadline the core asked for has come.
    Clock,
    /// The account's own word: the coins of one side it holds. `stamp_ms` = the exchange's time of the row's last change (for the log);
    /// `asked` = our clock when the question was written, 0 for a word of the stream that nobody asked for.
    Position {
        coin: Coin,
        side: Side,
        qty: Qty,
        stamp_ms: i64,
        asked: Ns,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Timed {
    pub at: Ns,
    pub ev: Event,
}

/// The end of one bar of one MACD (spec 11.1). `hist` is `None` until the warm-up is whole.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BarEnd {
    pub end_ms: i64,
    pub hist: Option<f64>,
}

/// Why nothing was sent, or why an order left: one word for the log and for the comparison.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Why {
    /// Neither on the list nor a still coin's long (spec 1.3, 1.6).
    NotOurs,
    /// Not `TRADING`, or a settlement date is set (16A.4), or no whole previous day (16A.3).
    NotTraded,
    /// The 500 $ are taken by open lots and resting orders (16A.5).
    NoRoom,
    /// A lot or an order of this coin and side stands (16A.6).
    Busy,
    /// Under the exchange's smallest order (16A.10).
    TooSmall,
    /// The news was older than 16 ms (16A.13).
    Late,
    /// The bounce came after the end of the wave (spec 12.1).
    WaveOver,
    /// The connections were silent, or the warm-up is not whole (16A.13).
    Blind,
    /// An id of the coin's prints is missing: nothing is sent until it is in (`bot/live`).
    Gap,
    /// Not a perpetual on a crypto coin in USDT, or `LYNUSDT` (В-175, В-356).
    NotCrypto,
    /// The launch rule has switched the robot off (spec 15).
    Off,
}

/// The coin of an alarm about an order this process does not know.
pub const NO_COIN: Coin = Coin(u16::MAX);

/// Something a man must see.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Alarm {
    /// A cancel or a close of this order's kind refused for the third time.
    Refused { id: OrderId, code: i32 },
    /// Three questions about an order with no answer.
    Silent { id: OrderId },
    /// An answer about an order no lot holds that moves no coin: a late or doubled word.
    Stranger { id: OrderId },
    /// Coins of an order no lot holds.
    Orphan { id: OrderId },
    /// The account holds `qty` more of this side than our books: it is closed by market.
    Extra { side: Side, qty: Qty },
    /// The account holds `qty` less than our books: the lot is cut to it.
    Missing { side: Side, qty: Qty },
    /// The exchange's figures of an order are under what was heard filled.
    Mismatch { id: OrderId },
}

/// A line of the bot's own record. It leaves the core beside the orders and is written by another thread.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Note {
    /// A stick that turned back (spec 4): sent as `order`, or not, and why.
    Bounce {
        coin: Coin,
        side: Side,
        sig_ms: i64,
        reference: Px,
        extreme: Px,
        sent: Result<OrderId, Why>,
    },
    /// A 3 - 5 % stick that turned back (spec «C»): only written down, never sent.
    Stick {
        coin: Coin,
        side: Side,
        sig_ms: i64,
        reference: Px,
        extreme: Px,
    },
    /// Everything a man must see.
    Alarm { coin: Coin, what: Alarm },
    /// The size of an order and both factors of the border (spec 8.3).
    Sized {
        id: OrderId,
        full: Usd,
        sent: Usd,
        beside_book: Option<Usd>,
        brake: Share,
    },
    /// A closed piece of a lot, fees in.
    Closed {
        entry: OrderId,
        exit: OrderId,
        qty: Qty,
        px: Px,
        usd: Usd,
    },
}

/// The brake's share of the size (spec 14).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Share {
    Quarter,
    Half,
    Full,
}

impl Share {
    pub const fn of(self, usd: Usd) -> Usd {
        match self {
            Share::Quarter => usd / 4,
            Share::Half => usd / 2,
            Share::Full => usd,
        }
    }
}

/// How many orders or notes one event can make. One event touches one coin, so at most two sides of it: each of a lot's 8 order slots can ask,
/// cancel or be sent once. A silence of all connections is spread over clock events, one coin each.
pub const OUT_MAX: usize = 32;

/// Fixed room for what one event makes. The caller clears it before each event.
#[derive(Clone, Copy, Debug)]
pub struct Out {
    acts: [Option<Act>; OUT_MAX],
    notes: [Option<Note>; OUT_MAX],
    n_acts: usize,
    n_notes: usize,
    /// Set when something did not fit: a fault of the core, stopped loudly by the caller.
    pub spilt: bool,
}

impl Default for Out {
    fn default() -> Self {
        Out {
            acts: [None; OUT_MAX],
            notes: [None; OUT_MAX],
            n_acts: 0,
            n_notes: 0,
            spilt: false,
        }
    }
}

impl Out {
    pub fn clear(&mut self) {
        self.n_acts = 0;
        self.n_notes = 0;
    }

    pub fn act(&mut self, a: Act) {
        match self.acts.get_mut(self.n_acts) {
            Some(slot) => {
                *slot = Some(a);
                self.n_acts += 1;
            }
            None => self.spilt = true,
        }
    }

    pub fn note(&mut self, n: Note) {
        match self.notes.get_mut(self.n_notes) {
            Some(slot) => {
                *slot = Some(n);
                self.n_notes += 1;
            }
            None => self.spilt = true,
        }
    }

    pub fn acts(&self) -> impl Iterator<Item = &Act> {
        self.acts.iter().take(self.n_acts).flatten()
    }

    pub fn notes(&self) -> impl Iterator<Item = &Note> {
        self.notes.iter().take(self.n_notes).flatten()
    }
}

/// `px * qty` in dollars, rounded towards zero.
pub fn usd_of(px: Px, qty: Qty) -> Usd {
    let v = i128::from(px) * i128::from(qty) / i128::from(E8);
    i64::try_from(v).unwrap_or(i64::MAX)
}

/// Crypto perpetuals in USDT that are not traded: `LYNUSDT` (В-356), and those over 10 M$ a day that gave no trade in February -
/// December 2026 and no blow of 5 % but in the market's flash of 22 August, while they filled half of a burst (В-409).
/// The bot neither hears nor trades them; its comparison names a blow of theirs by the coin.
pub const LEFT_OUT: [&str; 34] = [
    "LYNUSDT",
    "BTCUSDT",
    "ETHUSDT",
    "SOLUSDT",
    "HYPEUSDT",
    "XRPUSDT",
    "BNBUSDT",
    "DOGEUSDT",
    "1000PEPEUSDT",
    "ADAUSDT",
    "SUIUSDT",
    "LINKUSDT",
    "AVAXUSDT",
    "ONDOUSDT",
    "LTCUSDT",
    "ARBUSDT",
    "BCHUSDT",
    "INJUSDT",
    "ALGOUSDT",
    "PROVEUSDT",
    "PAXGUSDT",
    "XLMUSDT",
    "DOTUSDT",
    "XMRUSDT",
    "1000SHIBUSDT",
    "HBARUSDT",
    "FETUSDT",
    "TRXUSDT",
    "OPUSDT",
    "APTUSDT",
    "ETCUSDT",
    "AVNTUSDT",
    "ZENUSDT",
    "JUPUSDT",
];

pub fn left_out(coin: &str) -> bool {
    LEFT_OUT.contains(&coin)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dollars_of_a_lot() {
        // 364.6 coins at 1.03479 (spec 17) = 377.284434 $.
        assert_eq!(usd_of(103_479_000, 36_460_000_000), 37_728_443_400);
    }

    #[test]
    fn worse_is_lower_for_a_long() {
        assert!(Side::Long.worse(1, 2) && !Side::Long.worse(2, 2) && Side::Short.worse(3, 2));
    }

    #[test]
    fn out_keeps_the_order_and_spills_loudly() {
        let mut out = Out::default();
        for n in 0..=OUT_MAX as u32 {
            out.act(Act::Cancel {
                id: OrderId(n),
                coin: Coin(0),
                sig_ms: 0,
            });
        }
        assert_eq!(out.acts().count(), OUT_MAX);
        assert!(out.spilt);
        out.clear();
        assert_eq!(out.acts().count(), 0);
    }
}
