//! Trade -> decision: a lean state per coin, integers only, nothing allocated after `new`.
//! Kept (spec-v10 2.1 - 4.2): the print 1 000 ms back, a 5 % blow, one a coin and side a minute, the extreme from the
//! reference print on, the 2 % bounce judged over the whole ms at the first print of a later ms, MACD 6/52/21 and 12/104/42
//! on 0.25-s bars. Left out: the coin list, the price step, size and cap, the book, the refusal, the order's life by MACD
//! (here 60 s), the 1-ms silence timer, the stop, the take, the exit.

use crate::parse::Trade;

const RING: usize = 1024;
const WARM: i64 = 4160;

/// One ms of prints.
#[derive(Clone, Copy, Default)]
struct Slot {
    t: i64,
    last: i64,
    lo: i64,
    hi: i64,
}

#[derive(Clone, Copy, Default)]
struct Macd {
    k: [i64; 3],
    fast: i64,
    slow: i64,
    sig: i64,
    hist: i64,
}

impl Macd {
    fn new(n: [i64; 3]) -> Macd {
        Macd {
            k: n.map(|n| (2 << 16) / (n + 1)),
            ..Macd::default()
        }
    }
    /// `x` = the bar's close in 1e-8, held with 16 more bits.
    #[inline]
    fn bar(&mut self, x: i64) {
        let step = |e: i64, x: i64, k: i64| e + ((i128::from(x - e) * i128::from(k)) >> 16) as i64;
        self.fast = step(self.fast, x, self.k[0]);
        self.slow = step(self.slow, x, self.k[1]);
        let m = self.fast - self.slow;
        self.sig = step(self.sig, m, self.k[2]);
        self.hist = m - self.sig;
    }
}

#[derive(Clone, Copy, Default)]
struct Side {
    blow_t: i64,
    armed: bool,
    ext: i64,
    /// The ms whose prints are being judged, and whether it has bounced with no new extreme since.
    ms: i64,
    bounced: bool,
}

#[derive(Clone)]
struct Coin {
    ring: [Slot; RING],
    head: usize,
    tail: usize,
    bar: i64,
    close: i64,
    macd: [Macd; 2],
    side: [Side; 2],
}

#[derive(Clone, Copy, Debug)]
pub struct Decision {
    pub side: usize,
    /// The extreme the order is priced from.
    pub ext: i64,
}

pub struct State {
    coins: Vec<Coin>,
    pub blows: u64,
    pub sends: u64,
}

/// A price `per cent` further on the `side`'s bounce: long (0) up, short (1) down.
#[inline]
fn back(side: usize, px: i64, ext: i64) -> bool {
    if side == 0 {
        px * 100 >= ext * 102
    } else {
        px * 100 <= ext * 98
    }
}

impl State {
    pub fn new(n: usize) -> State {
        let c = Coin {
            ring: [Slot::default(); RING],
            head: 0,
            tail: 0,
            bar: 0,
            close: 0,
            macd: [Macd::new([6, 52, 21]), Macd::new([12, 104, 42])],
            side: [Side::default(); 2],
        };
        State {
            coins: vec![c; n],
            blows: 0,
            sends: 0,
        }
    }

    /// The histograms of a coin, so the work is not thrown away by the compiler.
    pub fn hist(&self, coin: u16) -> i64 {
        let m = &self.coins[coin as usize].macd;
        m[0].hist ^ m[1].hist
    }

    #[inline]
    pub fn on(&mut self, tr: &Trade) -> Option<Decision> {
        if !tr.market {
            return None;
        }
        let c = &mut self.coins[tr.coin as usize];
        let (t, px) = (tr.t, tr.px);

        let bar = t / 250;
        if bar != c.bar {
            if c.bar == 0 {
                for m in &mut c.macd {
                    (m.fast, m.slow) = (px << 16, px << 16);
                }
            } else {
                for _ in 0..(bar - c.bar).min(WARM) {
                    for m in &mut c.macd {
                        m.bar(c.close << 16);
                    }
                }
            }
            c.bar = bar;
        }
        c.close = px;

        // The ms before this print is over: judge it.
        let mut out = None;
        for (i, s) in c.side.iter_mut().enumerate() {
            if s.armed && t > s.ms {
                if s.bounced && back(i, c.ring[c.head % RING].last, s.ext) {
                    out = Some(Decision {
                        side: i,
                        ext: s.ext,
                    });
                    s.armed = false;
                    self.sends += 1;
                }
                s.bounced = false;
                s.ms = t;
                if t - s.blow_t > 60_000 {
                    s.armed = false;
                }
            }
        }

        let h = &mut c.ring[c.head % RING];
        if h.t == t {
            h.last = px;
            h.lo = h.lo.min(px);
            h.hi = h.hi.max(px);
        } else {
            c.head += usize::from(h.t != 0);
            c.ring[c.head % RING] = Slot {
                t,
                last: px,
                lo: px,
                hi: px,
            };
        }
        // The tail is the last ms at or before t - 1000.
        while c.tail < c.head
            && (c.ring[(c.tail + 1) % RING].t <= t - 1000 || c.head - c.tail >= RING)
        {
            c.tail += 1;
        }
        let r = c.ring[c.tail % RING];
        let blow = if r.t <= t - 1000 {
            [px * 100 <= r.last * 95, px * 100 >= r.last * 105]
        } else {
            [false; 2]
        };

        for (i, s) in c.side.iter_mut().enumerate() {
            if blow[i] && t - s.blow_t > 60_000 {
                let mut ext = r.last;
                for k in c.tail + 1..=c.head {
                    let q = c.ring[k % RING];
                    ext = if i == 0 { ext.min(q.lo) } else { ext.max(q.hi) };
                }
                *s = Side {
                    blow_t: t,
                    armed: true,
                    ext,
                    ms: t,
                    bounced: false,
                };
                self.blows += 1;
            } else if s.armed {
                let further = if i == 0 { px < s.ext } else { px > s.ext };
                if further {
                    s.ext = px;
                    s.bounced = false;
                } else if back(i, px, s.ext) {
                    s.bounced = true;
                }
            }
        }
        out
    }
}
