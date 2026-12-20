//! The account book of the retune driver (SPEC § 4.4 item 3, § 5): per cell and phase the positions, the lots and the event stream of the open notional, reduced to one row per calendar block (`kb/task/TK-1125/retune/book-schema.md`).
//!
//! The definitions are those of `wickwalk::calmonth::span_row` (the calendar table of the one-position walks), written for streaming: a position belongs to the block of its EXIT (`t_close`); the realised equity runs over the block's
//! positions in exit order with exits of one second together; the open notional is the sum of the lots (500 $ each, from the entry print to the exit print, exits before entries at one ms) at an instant over every coin. A test
//! compares `block_row` with `span_row` on random positions and lots.

use crate::wickentry::drops::{Drops, DROP_COLUMNS};
use crate::wickwalk::num::{f64_from_i64, f64_from_usize};
use std::collections::BTreeMap;

pub const LOT_USD: f64 = 500.0;
pub const DAY_MS: i64 = 86_400_000;

/// One closed position: its last exit, its net $, its coin (an index into the run's coin table).
#[derive(Clone, Copy, Debug)]
pub struct PosRec {
    pub t_close: i64,
    pub usd: f64,
    pub coin: u16,
}

/// What the lots of one block add up to (summed by their exit print).
#[derive(Clone, Debug, Default)]
pub struct LotAgg {
    pub n: u64,
    pub n_end: u64,
    pub end_net: f64,
    pub n_net: u64,
    pub netted_net: f64,
    pub n_ov: u64,
    /// the lots whose exit print equals the next fill's print (counted as open, § 5 of the SPEC: ties counted)
    pub n_tie: u64,
    pub sum_net: f64,
    pub fp_in: u64,
    pub fp_all: u64,
    /// v3: the refusal counters of the windows run in this block's context (`wickentry::drops`), not of the lots booked here
    pub drops: Drops,
}

impl LotAgg {
    pub fn add(&mut self, o: &LotAgg) {
        self.n += o.n;
        self.n_end += o.n_end;
        self.end_net += o.end_net;
        self.n_net += o.n_net;
        self.netted_net += o.netted_net;
        self.n_ov += o.n_ov;
        self.n_tie += o.n_tie;
        self.sum_net += o.sum_net;
        self.fp_in = self.fp_in.wrapping_add(o.fp_in);
        self.fp_all = self.fp_all.wrapping_add(o.fp_all);
        self.drops.add(&o.drops);
    }
}

/// A calendar block: the epoch days `[lo, hi)`.
#[derive(Clone, Debug)]
pub struct Block {
    pub key: String,
    pub lo: i64,
    pub hi: i64,
}

impl Block {
    pub fn t_lo(&self) -> i64 {
        self.lo * DAY_MS
    }
    pub fn t_hi(&self) -> i64 {
        self.hi * DAY_MS
    }
    pub fn days(&self) -> i64 {
        self.hi - self.lo
    }
}

/// The index of the block an instant lies in (`t_lo <= t < t_hi`), if any. The blocks are sorted and do not overlap.
pub fn block_of(blocks: &[Block], t: i64) -> Option<usize> {
    let k = blocks.partition_point(|b| b.t_hi() <= t);
    blocks.get(k).filter(|b| t >= b.t_lo()).map(|_| k)
}

/// An open / close event of a lot packed in one `u64`: `(t << 1) | open`, so at one ms the closes sort before the opens.
#[inline]
pub fn pack_ev(t: i64, open: bool) -> u64 {
    (u64::try_from(t).unwrap_or(0) << 1) | u64::from(open)
}

#[inline]
fn unpack_ev(e: u64) -> (i64, i64) {
    (
        i64::try_from(e >> 1).unwrap_or(0),
        if e & 1 == 1 { 1 } else { -1 },
    )
}

/// The peak level of an event stream inside every block (sorted events): the level at the block's start (lots with `t_in <= lo < t_out`) and after every event with `lo < t < hi`.
pub fn block_peaks(ev: &[u64], blocks: &[Block]) -> Vec<i64> {
    let mut out = Vec::with_capacity(blocks.len());
    let (mut i, mut level) = (0usize, 0i64);
    for b in blocks {
        let (lo, hi) = (b.t_lo(), b.t_hi());
        while let Some(&e) = ev.get(i) {
            let (t, d) = unpack_ev(e);
            if t > lo {
                break;
            }
            level += d;
            i += 1;
        }
        let mut peak = level;
        while let Some(&e) = ev.get(i) {
            let (t, d) = unpack_ev(e);
            if t >= hi {
                break;
            }
            level += d;
            peak = peak.max(level);
            i += 1;
        }
        out.push(peak);
    }
    out
}

/// The open notional over one block, in lots.
#[derive(Clone, Debug, Default)]
pub struct Levels {
    pub peak: i64,
    /// Σ level · duration, lot-ms
    pub area: f64,
    pub p99: i64,
    pub p99_in: i64,
    /// ms with at least one lot open
    pub inmkt_ms: i64,
}

/// The time profile of the open lots over `[lo, hi)` (sorted events).
pub fn block_levels(ev: &[u64], lo: i64, hi: i64) -> Levels {
    let start = ev.partition_point(|&e| unpack_ev(e).0 <= lo);
    let mut level: i64 = ev.iter().take(start).map(|&e| unpack_ev(e).1).sum();
    let mut dur: Vec<i64> = vec![0; usize::try_from(level.max(0)).unwrap_or(0) + 2];
    let mut peak = level;
    let mut prev = lo;
    let add = |lvl: i64, d: i64, dur: &mut Vec<i64>| {
        if d <= 0 {
            return;
        }
        let k = usize::try_from(lvl.max(0)).unwrap_or(0);
        if k >= dur.len() {
            dur.resize(k + 1, 0);
        }
        if let Some(s) = dur.get_mut(k) {
            *s += d;
        }
    };
    for &e in ev.iter().skip(start) {
        let (t, d) = unpack_ev(e);
        if t >= hi {
            break;
        }
        add(level, t - prev, &mut dur);
        level += d;
        peak = peak.max(level);
        prev = t;
    }
    add(level, hi - prev, &mut dur);
    let total: i64 = dur.iter().sum();
    let inmkt: i64 = dur.iter().skip(1).sum();
    let area = dur
        .iter()
        .enumerate()
        .map(|(k, &d)| f64_from_usize(k) * f64_from_i64(d))
        .sum();
    let pct = |tot: i64, from: usize| -> i64 {
        if tot <= 0 {
            return 0;
        }
        let need = 0.99 * f64_from_i64(tot);
        let mut cum = 0.0f64;
        for (k, &d) in dur.iter().enumerate().skip(from) {
            cum += f64_from_i64(d);
            if cum >= need {
                return i64::try_from(k).unwrap_or(0);
            }
        }
        i64::try_from(dur.len().saturating_sub(1)).unwrap_or(0)
    };
    Levels {
        peak,
        area,
        p99: pct(total, 0),
        p99_in: pct(inmkt, 1),
        inmkt_ms: inmkt,
    }
}

/// One row of the book (`book-schema.md`).
#[derive(Clone, Debug)]
pub struct Row {
    pub days: i64,
    pub n_pos: usize,
    pub n_fills: u64,
    pub coins: usize,
    pub net: f64,
    pub net_pct30: f64,
    pub dd: f64,
    pub dd_pct: f64,
    pub n_win: usize,
    pub usd_win: f64,
    pub n_loss: usize,
    pub usd_loss: f64,
    pub avg_win: f64,
    pub avg_loss: f64,
    pub rr: f64,
    pub wr: f64,
    pub best: f64,
    pub worst: f64,
    pub loss_run: usize,
    /// the realised equity of the block relative to its start (steps of one second, the start 0 included): the highest and the lowest value
    pub eq_hi: f64,
    pub eq_lo: f64,
    /// the losing positions in a row at the block's start and at its end
    pub lr_head: usize,
    pub lr_tail: usize,
    pub sharpe: f64,
    pub perehai: i64,
    pub perehai_open: bool,
    pub recov: i64,
    pub recov_open: bool,
    pub best_coin: String,
    pub no_best: f64,
    pub no_top3: f64,
    pub best_day: f64,
    pub no_best_day: f64,
    pub peak_open: f64,
    pub mean_open: f64,
    pub p99_open: f64,
    pub p99_inmkt: f64,
    pub inmkt: f64,
    pub net_per_k: f64,
    pub net_bps_fill: f64,
    pub max_lots: i64,
    pub max_lots_coin: String,
    pub agg: LotAgg,
    pub daily: Vec<f64>,
}

/// Everything one (cell, phase) holds for one block.
pub struct BlockIn<'a> {
    pub blk: &'a Block,
    /// the cell-part's positions sorted by `(t_close, coin)`; the function takes those in the block
    pub pos: &'a [PosRec],
    /// the cell-part's open / close events, sorted
    pub ev: &'a [u64],
    pub agg: &'a LotAgg,
    /// the best (lots, coin) of one coin over the block
    pub max_lots: (i64, u16),
    pub syms: &'a [String],
    pub d0: f64,
}

fn sym_of(syms: &[String], c: u16) -> String {
    syms.get(usize::from(c)).cloned().unwrap_or_default()
}

/// The numbers of one block: `span_row` of the calendar table for the positions and lots, plus the book's own columns.
pub fn block_row(inp: &BlockIn) -> Row {
    let b = inp.blk;
    let (t_lo, t_hi) = (b.t_lo(), b.t_hi());
    let n_days = usize::try_from(b.days()).unwrap_or(0);
    let i0 = inp.pos.partition_point(|p| p.t_close < t_lo);
    let i1 = inp.pos.partition_point(|p| p.t_close < t_hi);
    let mine = inp.pos.get(i0..i1).unwrap_or(&[]);
    let mut daily = vec![0.0f64; n_days];
    let mut by_coin: BTreeMap<u16, f64> = BTreeMap::new();
    let (mut usd, mut usd_win, mut usd_loss) = (0.0f64, 0.0f64, 0.0f64);
    let (mut n_win, mut n_loss, mut run, mut loss_run) = (0usize, 0usize, 0usize, 0usize);
    let (mut best, mut worst) = (0.0f64, 0.0f64);
    let (mut eq, mut peak_eq, mut dd, mut eq_lo) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
    // the deepest fall: the index of the position that set it and the high it fell from
    let (mut trough_i, mut trough_hi) = (0usize, 0.0f64);
    let mut eqs: Vec<f64> = Vec::with_capacity(mine.len());
    for (i, p) in mine.iter().enumerate() {
        usd += p.usd;
        *by_coin.entry(p.coin).or_insert(0.0) += p.usd;
        best = if i == 0 { p.usd } else { best.max(p.usd) };
        worst = if i == 0 { p.usd } else { worst.min(p.usd) };
        if p.usd > 0.0 {
            n_win += 1;
            usd_win += p.usd;
        }
        if p.usd < 0.0 {
            n_loss += 1;
            usd_loss += p.usd;
            run += 1;
            loss_run = loss_run.max(run);
        } else {
            run = 0;
        }
        if let Some(slot) = usize::try_from(p.t_close.div_euclid(DAY_MS) - b.lo)
            .ok()
            .and_then(|k| daily.get_mut(k))
        {
            *slot += p.usd;
        }
        eq += p.usd;
        eqs.push(eq);
        let same_second = mine
            .get(i + 1)
            .is_some_and(|q| q.t_close.div_euclid(1000) == p.t_close.div_euclid(1000));
        if !same_second {
            peak_eq = peak_eq.max(eq);
            eq_lo = eq_lo.min(eq);
            if peak_eq - eq > dd {
                dd = peak_eq - eq;
                trough_i = i;
                trough_hi = peak_eq;
            }
        }
    }
    let n_pos = mine.len();
    let lr_head = mine.iter().take_while(|p| p.usd < 0.0).count();
    let lr_tail = mine.iter().rev().take_while(|p| p.usd < 0.0).count();
    let avg_win = if n_win > 0 {
        usd_win / f64_from_usize(n_win)
    } else {
        0.0
    };
    let avg_loss = if n_loss > 0 {
        usd_loss / f64_from_usize(n_loss)
    } else {
        0.0
    };
    let rr = if avg_loss < 0.0 {
        avg_win / -avg_loss
    } else {
        f64::NAN
    };
    let mut nets: Vec<(u16, f64)> = by_coin.into_iter().collect();
    nets.sort_by(|a, c| {
        c.1.total_cmp(&a.1)
            .then_with(|| sym_of(inp.syms, a.0).cmp(&sym_of(inp.syms, c.0)))
    });
    let best_coin = nets
        .first()
        .map_or(String::new(), |c| sym_of(inp.syms, c.0));
    let no_best = usd - nets.first().map_or(0.0, |c| c.1);
    let no_top3 = usd - nets.iter().take(3).map(|c| c.1).sum::<f64>();
    let wr = if n_pos > 0 {
        100.0 * f64_from_usize(n_win) / f64_from_usize(n_pos)
    } else {
        0.0
    };
    // Sharpe of the daily $, zero days included
    let mut sharpe = f64::NAN;
    if n_days > 1 {
        let n = f64_from_usize(n_days);
        let mean = daily.iter().sum::<f64>() / n;
        let var = daily.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / (n - 1.0);
        if var > 0.0 {
            sharpe = mean / var.sqrt() * 365.0f64.sqrt();
        }
    }
    // перехай: the longest stretch of days from a daily-close high to the next one, the start is the high 0 at day -1
    let (mut cum, mut high, mut at, mut longest) = (0.0f64, 0.0f64, -1i64, 0i64);
    for (i, d) in daily.iter().enumerate() {
        cum += d;
        let day = i64::try_from(i).unwrap_or(0);
        if cum > high {
            longest = longest.max(day - at);
            high = cum;
            at = day;
        }
    }
    let tail = b.days() - 1 - at;
    let (perehai_open, perehai) = (tail > longest, longest.max(tail));
    // recovery: from the day of the deepest fall's trough to the day of the first later position that stands above the high it fell from
    let (mut recov, mut recov_open) = (0i64, false);
    if dd > 0.0 {
        let t_day = |i: usize| {
            mine.get(i)
                .map_or(0, |p| p.t_close.div_euclid(DAY_MS) - b.lo)
        };
        let d_tr = t_day(trough_i);
        let up = eqs
            .iter()
            .enumerate()
            .skip(trough_i + 1)
            .find(|(_, &e)| e > trough_hi)
            .map(|(j, _)| j);
        match up {
            Some(j) => recov = t_day(j) - d_tr,
            None => {
                recov_open = true;
                recov = b.days() - d_tr;
            }
        }
    }
    let best_day = daily.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let best_day = if best_day.is_finite() { best_day } else { 0.0 };
    // the open notional
    let lv = block_levels(inp.ev, t_lo, t_hi);
    let span_ms = f64_from_i64(t_hi - t_lo);
    let mean_open = if span_ms > 0.0 {
        LOT_USD * lv.area / span_ms
    } else {
        0.0
    };
    let net_per_k = if mean_open > 0.0 {
        usd / (mean_open / 1000.0)
    } else {
        f64::NAN
    };
    let net_bps_fill = if inp.agg.n > 0 {
        1e4 * inp.agg.sum_net / (LOT_USD * f64_from_usize(usize::try_from(inp.agg.n).unwrap_or(0)))
    } else {
        f64::NAN
    };
    Row {
        days: b.days(),
        n_pos,
        n_fills: inp.agg.n,
        coins: nets.len(),
        net: usd,
        net_pct30: if inp.d0 > 0.0 && b.days() > 0 {
            100.0 * usd * 30.0 / f64_from_i64(b.days()) / inp.d0
        } else {
            f64::NAN
        },
        dd,
        dd_pct: if inp.d0 > 0.0 {
            100.0 * dd / inp.d0
        } else {
            f64::NAN
        },
        n_win,
        usd_win,
        n_loss,
        usd_loss,
        avg_win,
        avg_loss,
        rr,
        wr,
        best,
        worst,
        loss_run,
        eq_hi: peak_eq,
        eq_lo,
        lr_head,
        lr_tail,
        sharpe,
        perehai,
        perehai_open,
        recov,
        recov_open,
        best_coin,
        no_best,
        no_top3,
        best_day,
        no_best_day: usd - best_day,
        peak_open: LOT_USD * f64_from_i64(lv.peak),
        mean_open,
        p99_open: LOT_USD * f64_from_i64(lv.p99),
        p99_inmkt: LOT_USD * f64_from_i64(lv.p99_in),
        inmkt: if span_ms > 0.0 {
            f64_from_i64(lv.inmkt_ms) / span_ms
        } else {
            0.0
        },
        net_per_k,
        net_bps_fill,
        max_lots: inp.max_lots.0,
        max_lots_coin: if inp.max_lots.0 > 0 {
            sym_of(inp.syms, inp.max_lots.1)
        } else {
            String::new()
        },
        agg: inp.agg.clone(),
        daily,
    }
}

fn nan(x: f64) -> String {
    if x.is_nan() {
        "nan".to_string()
    } else {
        format!("{x}")
    }
}

/// The column names of `book.tsv`, in order.
pub const COLUMNS: [&str; 54] = [
    "cell",
    "part",
    "block",
    "days",
    "n_pos",
    "n_fills",
    "coins",
    "net",
    "net_pct30",
    "dd",
    "dd_pct",
    "n_win",
    "usd_win",
    "n_loss",
    "usd_loss",
    "avg_win",
    "avg_loss",
    "rr",
    "wr",
    "best",
    "worst",
    "loss_run",
    "sharpe",
    "perehai",
    "perehai_open",
    "recov",
    "recov_open",
    "best_coin",
    "no_best",
    "no_top3",
    "best_day",
    "no_best_day",
    "peak_open",
    "mean_open",
    "p99_open",
    "p99_inmkt",
    "inmkt",
    "net_per_k",
    "net_bps_fill",
    "max_lots",
    "max_lots_coin",
    "n_end",
    "end_net",
    "n_netted",
    "netted_net",
    "n_ov",
    "fp_in",
    "fp_all",
    "ties",
    "eq_hi",
    "eq_lo",
    "lr_head",
    "lr_tail",
    "daily",
];

/// One TSV line of a row, the columns of `COLUMNS` in order.
pub fn row_line(cell: u32, part: i64, key: &str, r: &Row) -> String {
    let daily: Vec<String> = r.daily.iter().map(|d| format!("{d:.4}")).collect();
    let mut v: Vec<String> = vec![
        cell.to_string(),
        part.to_string(),
        key.to_string(),
        r.days.to_string(),
        r.n_pos.to_string(),
        r.n_fills.to_string(),
        r.coins.to_string(),
        nan(r.net),
        nan(r.net_pct30),
        nan(r.dd),
        nan(r.dd_pct),
        r.n_win.to_string(),
        nan(r.usd_win),
        r.n_loss.to_string(),
        nan(r.usd_loss),
        nan(r.avg_win),
        nan(r.avg_loss),
        nan(r.rr),
        nan(r.wr),
        nan(r.best),
        nan(r.worst),
        r.loss_run.to_string(),
        nan(r.sharpe),
        r.perehai.to_string(),
        u8::from(r.perehai_open).to_string(),
        r.recov.to_string(),
        u8::from(r.recov_open).to_string(),
        r.best_coin.clone(),
        nan(r.no_best),
        nan(r.no_top3),
        nan(r.best_day),
        nan(r.no_best_day),
        nan(r.peak_open),
        nan(r.mean_open),
        nan(r.p99_open),
        nan(r.p99_inmkt),
        nan(r.inmkt),
        nan(r.net_per_k),
        nan(r.net_bps_fill),
        r.max_lots.to_string(),
        r.max_lots_coin.clone(),
        r.agg.n_end.to_string(),
        nan(r.agg.end_net),
        r.agg.n_net.to_string(),
        nan(r.agg.netted_net),
        r.agg.n_ov.to_string(),
        format!("{:016x}", r.agg.fp_in),
        format!("{:016x}", r.agg.fp_all),
        r.agg.n_tie.to_string(),
        nan(r.eq_hi),
        nan(r.eq_lo),
        r.lr_head.to_string(),
        r.lr_tail.to_string(),
        daily.join(","),
    ];
    // v3: the refusal counters follow the v2 columns, which keep their places and bytes
    r.agg.drops.push_strings(&mut v);
    v.join("\t")
}

/// The header line of `book.tsv`.
pub fn header_line() -> String {
    COLUMNS
        .iter()
        .chain(DROP_COLUMNS.iter())
        .copied()
        .collect::<Vec<_>>()
        .join("\t")
}

/// A hash of one lot's entry side and of its whole book line (order-free fingerprints are sums of these).
pub fn mix(a: u64, b: u64) -> u64 {
    let mut z = a ^ b.wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(23);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// The coins of one span of a cell-part: how many traded and the three best by net (ties: the lower symbol), for `coin3.tsv`.
pub struct Coin3 {
    pub coins: usize,
    pub top: Vec<(String, f64)>,
}

/// `pos` = the cell-part's positions; `keep` picks the ones whose exit instant lies in the span.
pub fn coin3(pos: &[PosRec], keep: impl Fn(i64) -> bool, syms: &[String]) -> Coin3 {
    let mut by_coin: BTreeMap<u16, f64> = BTreeMap::new();
    for p in pos.iter().filter(|p| keep(p.t_close)) {
        *by_coin.entry(p.coin).or_insert(0.0) += p.usd;
    }
    let coins = by_coin.len();
    let mut nets: Vec<(u16, f64)> = by_coin.into_iter().collect();
    nets.sort_by(|a, c| {
        c.1.total_cmp(&a.1)
            .then_with(|| sym_of(syms, a.0).cmp(&sym_of(syms, c.0)))
    });
    Coin3 {
        coins,
        top: nets
            .into_iter()
            .take(3)
            .map(|(c, n)| (sym_of(syms, c), n))
            .collect(),
    }
}

/// The header of `coin3.tsv`.
pub const COIN3_HEAD: &str =
    "cell\tphase\tspan\tcoins\tc1_sym\tc1_net\tc2_sym\tc2_net\tc3_sym\tc3_net";

/// One line of `coin3.tsv`; a missing 2nd / 3rd coin is `-` with net 0.
pub fn coin3_line(cell: u32, part: i64, span: &str, c: &Coin3) -> String {
    let mut v = vec![
        cell.to_string(),
        part.to_string(),
        span.to_string(),
        c.coins.to_string(),
    ];
    for k in 0..3 {
        match c.top.get(k) {
            Some((s, n)) => {
                v.push(s.clone());
                v.push(nan(*n));
            }
            None => {
                v.push("-".to_string());
                v.push("0".to_string());
            }
        }
    }
    v.join("\t")
}
