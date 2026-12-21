//! TK-1125 the per-lot fill cap (turbo-critic design `docs/research/reviews/tk1125-turbo-critic-2026-12-21-liquidity-bar.md` § 4 and § 6; owner 21.12.2026: «пусть супер критик перепридумает порог по ликвидности чтобы у нас не было такой
//! ебанутой статистики и невозможной как по аке и лин», «ненене. есть монеты в которые в целом нелльзхя заливаться потому что есть риски огромных проскальзываний и неоткрытий и незакрытий по тем ценам по которым нам надо»).
//!
//! A resting order (a maker entry, a maker exit) is filled only by the $ that traded against its side at its price or better while it rested: the prints in `[t, t + 1 s)` (`t` = the print that touched it; the rung and the live centre are
//! re-placed every second, so a second is the life of the order at that price) whose aggressor can trade against it (our buy: a seller hit the bid, `bm` true; our sell: a buyer lifted the ask) at a price that is ours or better for us.
//! `M` = their notional. The orders that only the same prints can fill (the same side, our price or deeper, in one window) share them (Hall's condition, as `fillreal` counts it: the sum of our $ in the window <= the market $): the
//! fills are granted one by one in the engine's order (price priority at one print), each one `min(wanted, cap x M - what the earlier and the known later ones of the window already hold)`. `cap` 1.0 = P (nobody fills more than traded),
//! 0.25 = S1 (three quarters of the prints go to the queue ahead of us). The part not granted is cancelled (an entry) or stays in the position (a maker exit: it is walked on from the next second; the rest of a split exit that the live
//! centre meets already through at its re-placement leaves as a TAKER piece that is capped the same way, by the prints of its own aggressor side at its price or better, every following second until it is filled: critic F1 of
//! `docs/research/reviews/tk1125-critic-2026-12-21-fill-cap-reading.md`).
//! The predicate `matches_at` is the one `fillreal::matches` calls, so the measure and the engine cannot disagree. Nothing here reads the future: `M` only sets how much of an already-decided order the exchange gave.
//!
//! A taker exit is not capped (resting depth is not in the prints); with the cell key `fs` / `fc` it fills at the first print of its own aggressor side (`walk::exit_side_ok`), and a resting order is filled only when its own millisecond holds
//! a print that could trade against it (`ms_has_match`), else the scan goes on.

use crate::wickwalk::num::i64_from_f64;

/// The life of a resting order at one price after the touch, ms (the engine re-places the rung and the exit centre every grid second).
pub const LIFE_MS: i64 = 1_000;

/// The prints of a window with what the fill cap reads of them, aligned with `Scan::t`: the notional `price x quantity` of each, the buyer-was-maker flag, and the cap / the lot's $.
#[derive(Clone, Copy, Debug)]
pub struct FillView<'a> {
    pub v: &'a [f64],
    pub bm: &'a [bool],
    /// the cap in units of the matching $ (1.0 = P, 0.25 = S1); 0 = no cap: only the side rules (the side-aware touch and taker exits)
    pub cap: f64,
    /// the $ of one lot (the book's `LOT_USD`)
    pub lot_usd: f64,
}

/// The owned arrays of a window's tape (`TapeWin::fill`): loaded only when a cell of the pass uses the fill rules.
#[derive(Clone, Debug, Default)]
pub struct FillTape {
    pub v: Vec<f64>,
    pub bm: Vec<bool>,
}

/// A price as the tape's integer (x1e8, rounded): the unit `fillreal` compares in.
#[inline]
#[must_use]
pub fn e8(x: f64) -> i64 {
    i64_from_f64((x * 1e8).round())
}

/// Whether a print (price `p_e8`, `bm` = the buyer was the maker) could have traded against our order: a resting order (`maker`) is hit by the other aggressor, a taker order consumes its own side; and the price is ours or better for us
/// (a buy: `<=` our level, a sell: `>=`). `fillreal::matches` is this.
#[inline]
#[must_use]
pub fn matches_at(buy: bool, maker: bool, level_e8: i64, p_e8: i64, bm: bool) -> bool {
    let side = bm == (buy == maker);
    let price = if buy {
        p_e8 <= level_e8
    } else {
        p_e8 >= level_e8
    };
    side && price
}

/// The notional of the prints with `t0 <= t < t0 + width` that could trade against an order (`buy`, `maker`, at `level`); `t`, `p`, `fv.v`, `fv.bm` aligned, `t` sorted.
#[must_use]
pub fn matching_usd(
    fv: &FillView,
    t: &[i64],
    p: &[f64],
    t0: i64,
    width: i64,
    buy: bool,
    maker: bool,
    level: f64,
) -> f64 {
    let lv = e8(level);
    let a = t.partition_point(|&x| x < t0);
    let b = t.partition_point(|&x| x < t0.saturating_add(width));
    let mut s = 0.0;
    for k in a..b {
        let (Some(&pk), Some(&bk), Some(&vk)) = (p.get(k), fv.bm.get(k), fv.v.get(k)) else {
            break;
        };
        if matches_at(buy, maker, lv, e8(pk), bk) {
            s += vk;
        }
    }
    s
}

/// Whether the millisecond `t0` holds a print that could trade against the order (`fillreal`'s `valid` fill print): a resting order is not filled by a print of the other aggressor.
#[must_use]
pub fn ms_has_match(
    fv: &FillView,
    t: &[i64],
    p: &[f64],
    t0: i64,
    buy: bool,
    maker: bool,
    level: f64,
) -> bool {
    let lv = e8(level);
    let a = t.partition_point(|&x| x < t0);
    let b = t.partition_point(|&x| x < t0.saturating_add(1));
    (a..b).any(|k| match (p.get(k), fv.bm.get(k)) {
        (Some(&pk), Some(&bk)) => matches_at(buy, maker, lv, e8(pk), bk),
        _ => false,
    })
}

/// One fill the cap knows: its time, price (x1e8), side, role, the $ granted, the most its window may hold (`cap x M`) and what the window holds now.
#[derive(Clone, Copy, Debug)]
struct CapEv {
    t: i64,
    e8: i64,
    buy: bool,
    /// a resting order (an entry, a maker exit piece) or a taker piece of the rest of an exit: the two roles are filled by different prints, so they are different pools
    maker: bool,
    usd: f64,
    lim: f64,
    ours: f64,
}

/// Our price `a` is as deep as `b` or deeper: a buy at a lower or equal price, a sell at a higher or equal one.
#[inline]
fn deeper(buy: bool, a: i64, b: i64) -> bool {
    if buy {
        a <= b
    } else {
        a >= b
    }
}

/// The resting fills of one coin (entries and maker exits of every lot, both sides) for Hall's condition. Carried with the `Ledger`, so a coin's windows share it.
#[derive(Clone, Debug, Default)]
pub struct CapBook {
    evs: Vec<CapEv>,
}

impl CapBook {
    /// Forget the fills whose window ended at or before `now` (no later order can share their prints).
    pub fn prune(&mut self, now: i64) {
        self.evs.retain(|e| e.t.saturating_add(LIFE_MS) > now);
    }

    /// Grant a fill: `want` $ at `e8` / `buy` / `maker` at time `t`, whose own window may hold `lim` $ (`cap x M`). Returns the $ granted, `0 <= g <= want`: the window of this fill (the known fills of the same side and role, as deep or deeper,
    /// from `t` on) and the window of every earlier fill that the new one falls into (as deep or deeper than that fill) stay within their limits. The grant is booked. A resting order (`maker`) and a taker order of one side are
    /// different pools: the prints that fill the one are of the other aggressor than the prints that serve the other (`fillreal` groups them by side and role as well).
    pub fn grant(&mut self, t: i64, e8: i64, buy: bool, maker: bool, want: f64, lim: f64) -> f64 {
        let end = t.saturating_add(LIFE_MS);
        // the known fills in this fill's window, as deep or deeper than it
        let own: f64 = self
            .evs
            .iter()
            .filter(|e| {
                e.buy == buy && e.maker == maker && e.t >= t && e.t < end && deeper(buy, e.e8, e8)
            })
            .map(|e| e.usd)
            .sum();
        let mut g = want.min(lim - own);
        // the earlier fills whose window holds this one (this fill is as deep or deeper than theirs)
        let holds = |e: &CapEv| {
            e.buy == buy
                && e.maker == maker
                && e.t <= t
                && t < e.t.saturating_add(LIFE_MS)
                && deeper(buy, e8, e.e8)
        };
        for e in self.evs.iter().filter(|e| holds(e)) {
            g = g.min(e.lim - e.ours);
        }
        let g = g.max(0.0);
        for e in self.evs.iter_mut().filter(|e| holds(e)) {
            e.ours += g;
        }
        self.evs.push(CapEv {
            t,
            e8,
            buy,
            maker,
            usd: g,
            lim,
            ours: g + own,
        });
        g
    }

    /// The fills held (tests).
    #[must_use]
    pub fn len(&self) -> usize {
        self.evs.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.evs.is_empty()
    }
}
