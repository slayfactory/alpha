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

/// The ledger of the fills that share prints (`looks/sitecount`: the counter and the site's page run the same code).
pub use sitecount::cap::{e8, CapBook, LIFE_MS};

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
