//! The margin label (TK-1125 run J). The owner: «я думаю что не нужно переписывать логику бектестера но нужно помечать сделки которые привели к маржин колу». A LABEL on the positions of a cell, read from the `--marks` series
//! of the run (the lots' marks at the worst print of each second); nothing is removed and the trading logic of the engine is not touched.
//!
//! Position = the engine's own unit (`driver::account`): the lots of one coin and one side from the first entry until all of them are closed. A lot is open at second `k` when `s_in <= k < s_out`.
//! Each calendar block restarts at 0 (the owner: «не мы пока считаем по месяцам. с обнулением»): the account starts at `D0`, the realised sum at 0.
//!
//! (A) Cross margin, mmr 1 % and 2.5 %: equity `E(k) = D0 + R(k) + W(k)` (`R` = the realised nets booked in the block up to `k`, `W` = the open lots' marks at the worst print, the entry maker fee in the mark), notional
//! `N(k) = open lots x POS`. A breach at `k` is `N(k) > 0 and E(k) < mmr x N(k)`. A position with an open lot at a breach second gets «margin call (cross)»; its result at liquidation = the stored net of its lots closed
//! before its FIRST such second + the marks `W` of its lots open then; its lots not yet entered are not traded.
//! (B) Isolated margin per position, L = 2, 3, 5, 10 at mmr 1 %: the position's adverse move `a(k) = -(the open lots' marks + their entry fees) / (the open lots x POS)` (price only). A position whose `a(k)` reaches
//! `1 / L - mmr` gets «liquidated at L x» at the first such second; its result = the stored net of its lots closed before + `-(1 / L - mmr) x` its open notional at that second; lots not yet entered are not traded.
//!
//! The month with the labelled positions at liquidation instead of their backtest exit: the block's realised net (the series) + `delta`: minus the stored net of every lot that no longer exists as it was (open or not yet
//! entered at the liquidation second), booked at its exit second in ITS block, plus the result of the lots liquidated, booked in the block of the liquidation second.

use crate::wickentry::marks::{Breaches, MarkRun, PortSeries};
use crate::wickwalk::kernel::POS;
use crate::wickwalk::mtm::MK_BPS;
use std::collections::BTreeMap;

/// The maintenance margin of the isolated labels, and of the first cross label.
pub const MMR: f64 = 0.01;
/// The cross labels: the maintenance margin as a share of the open notional.
pub const CROSS_MMR: [f64; 2] = [0.01, 0.025];
/// The isolated labels: the leverage L.
pub const ISO_L: [u32; 4] = [2, 3, 5, 10];
/// The labels in the order of the columns: cross 1 %, cross 2.5 %, isolated 2 x, 3 x, 5 x, 10 x.
pub const LAB: [&str; 6] = ["A1", "A2.5", "B2", "B3", "B5", "B10"];

/// The adverse move of the open notional at which an isolated position of leverage `l` is liquidated: `1 / l - mmr`.
pub fn theta(l: u32) -> f64 {
    1.0 / f64::from(l) - MMR
}

/// One label in one calendar block, the positions counted by their close block.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LabelBlock {
    pub n: usize,
    /// the stored net $ of the labelled positions (all their lots) and their result at liquidation
    pub net_usd: f64,
    pub liq_usd: f64,
    /// the change of the block's booked realised result (see the module doc)
    pub delta_usd: f64,
}

/// The account-level reading of one cross margin line in a block.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CrossBlock {
    pub breach_s: usize,
    /// the first breach second (unix seconds), -1 = none
    pub first_unix_s: i64,
    /// the deepest breach second: its equity, the account's marked loss `D0 - E` there, unix second; NaN / 0 / -1 = none
    pub worst_equity: f64,
    pub worst_loss_usd: f64,
    pub worst_unix_s: i64,
    pub lab: LabelBlock,
}

impl Default for CrossBlock {
    fn default() -> Self {
        CrossBlock {
            breach_s: 0,
            first_unix_s: -1,
            worst_equity: f64::NAN,
            worst_loss_usd: 0.0,
            worst_unix_s: -1,
            lab: LabelBlock::default(),
        }
    }
}

/// One (cell, phase, calendar block).
#[derive(Clone, Debug, PartialEq)]
pub struct MarginBlock {
    /// positions closed in the block and their stored net $
    pub n_pos: usize,
    pub net_usd: f64,
    /// positions whose worst move (the position-level `a(k)`) reached 50 % / 100 % of their open notional
    pub n_beyond: [usize; 2],
    /// the lowest equity of the block (from D0, the realised result and the open marks at the worst print), its unix second, and the lowest equity-to-notional ratio
    pub eq_min: f64,
    pub eq_min_unix_s: i64,
    pub ratio_min: f64,
    pub cross: [CrossBlock; 2],
    pub iso: [LabelBlock; 4],
}

impl Default for MarginBlock {
    fn default() -> Self {
        MarginBlock {
            n_pos: 0,
            net_usd: 0.0,
            n_beyond: [0; 2],
            eq_min: f64::NAN,
            eq_min_unix_s: -1,
            ratio_min: f64::NAN,
            cross: [CrossBlock::default(); 2],
            iso: [LabelBlock::default(); 4],
        }
    }
}

/// A position that carries at least one label.
#[derive(Clone, Debug, PartialEq)]
pub struct LabelledPos {
    pub coin: u16,
    /// the position's key inside its coin job: `(coin, job, pos)` is the key of `--dump-fills` (the job = the calendar block of the coin job, `pos` restarts at 1 in every coin job)
    pub job: usize,
    pub pos: u32,
    /// +1 long, -1 short
    pub side: f64,
    /// the calendar block of its close
    pub block: usize,
    pub t_open_ms: i64,
    pub t_close_ms: i64,
    pub lots: u32,
    /// the most lots open at one second, x POS
    pub notional_max: f64,
    /// the largest `a(k)` over its life as a share of the open notional (0.5 = 50 %), and its time
    pub worst_move: f64,
    pub t_worst_ms: i64,
    pub net_usd: f64,
    /// the stored net as a share of `lots x POS`, in %
    pub exit_pct: f64,
    /// the result at liquidation for each label of `LAB`; `None` = not labelled
    pub liq: [Option<f64>; 6],
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MarginOut {
    pub blocks: Vec<MarginBlock>,
    pub pos: Vec<LabelledPos>,
}

/// `YYYY-MM-DD HH:MM:SS` in GMT+4 of a unix time in ms (empty if out of range).
pub fn gmt4(ms: i64) -> String {
    let Some(tz) = chrono::FixedOffset::east_opt(4 * 3600) else {
        return String::new();
    };
    chrono::DateTime::from_timestamp_millis(ms).map_or_else(String::new, |d| {
        d.with_timezone(&tz).format("%Y-%m-%d %H:%M:%S").to_string()
    })
}

/// The label `j` of `LAB` in a block: 0, 1 = the cross lines, 2 .. 5 = the isolated leverages.
fn lab_mut(blk: &mut MarginBlock, j: usize) -> Option<&mut LabelBlock> {
    match j {
        0 | 1 => blk.cross.get_mut(j).map(|c| &mut c.lab),
        _ => blk.iso.get_mut(j - 2),
    }
}

fn sec_i64(k: usize) -> i64 {
    i64::try_from(k).unwrap_or(i64::MAX)
}

/// How a position ends at a liquidation second `k`: the result, and the change to the blocks (`(block, $)`).
struct Ending {
    liq: f64,
    delta: Vec<(usize, f64)>,
}

/// The stored net of the lots closed by `k` stays; the lots open at `k` end with `open_result`; the lots entered after `k` are not traded. `blk_of` = the block of a second.
fn ending(
    lots: &[&MarkRun],
    k: i64,
    open_result: f64,
    blk_of: &dyn Fn(i64) -> Option<usize>,
) -> Ending {
    let mut liq = open_result;
    let mut delta: Vec<(usize, f64)> = Vec::new();
    for r in lots {
        if r.s_out <= k {
            liq += r.net_usd;
        } else if let Some(b) = blk_of(r.s_out) {
            delta.push((b, -r.net_usd));
        }
    }
    if let Some(b) = blk_of(k) {
        delta.push((b, open_result));
    }
    Ending { liq, delta }
}

/// The margin label of one (cell, phase): `mk` = every lot's marks with its position (`MarkRun::pos` >= 1, numbered per coin), `ps` = their portfolio series, `ms0` = the series origin in ms, `spans` = the calendar blocks
/// as second ranges `[a, b)` of the series (adjacent), `d0` = the account at the start of each block.
pub fn label(
    mk: &[MarkRun],
    ps: &PortSeries,
    ms0: i64,
    spans: &[(usize, usize)],
    d0: f64,
) -> MarginOut {
    let unix0 = ms0.div_euclid(1000);
    let mut blocks: Vec<MarginBlock> = vec![MarginBlock::default(); spans.len()];
    // the account level: the breaches of each cross line in each block, merged in time order for the position scan
    let mut breach: [Vec<usize>; 2] = [Vec::new(), Vec::new()];
    for ((a, b), blk) in spans.iter().copied().zip(blocks.iter_mut()) {
        let (bs, low) = ps.breaches(a, b, d0, CROSS_MMR);
        blk.eq_min = low.eq_min;
        blk.eq_min_unix_s = unix0 + sec_i64(low.eq_min_s);
        blk.ratio_min = low.ratio_min;
        for ((br, c), all) in bs.iter().zip(blk.cross.iter_mut()).zip(breach.iter_mut()) {
            let Breaches { seconds, worst } = br;
            c.breach_s = seconds.len();
            c.first_unix_s = seconds.first().map_or(-1, |&k| unix0 + sec_i64(k));
            if let Some(&(k, e)) = worst.as_ref() {
                c.worst_equity = e;
                c.worst_loss_usd = d0 - e;
                c.worst_unix_s = unix0 + sec_i64(k);
            }
            all.extend_from_slice(seconds);
        }
    }
    let n_secs = sec_i64(ps.len());
    let blk_of = |k: i64| -> Option<usize> {
        let k = usize::try_from(k).ok()?;
        spans.iter().position(|&(a, b)| a <= k && k < b)
    };
    // a position is (coin, block of its coin job, pos): `pos` restarts at 1 in every coin job and there is one job per calendar block (TK-1125 F1: keyed by `(coin, pos)` the lots of different months merged)
    let mut by: BTreeMap<(u16, usize, u32), Vec<&MarkRun>> = BTreeMap::new();
    for r in mk.iter().filter(|r| r.pos > 0) {
        by.entry((r.coin, r.blk, r.pos)).or_default().push(r);
    }
    let fee = MK_BPS * 1e-4 * POS;
    let th: [f64; 4] = ISO_L.map(theta);
    let mut listed: Vec<LabelledPos> = Vec::new();
    for ((coin, job, pos), lots) in &by {
        let close = lots.iter().map(|r| r.s_out).max().unwrap_or(0);
        let Some(bc) = blk_of(close) else {
            continue; // the position closes outside the blocks: not in `positions.tsv` either
        };
        let net: f64 = lots.iter().map(|r| r.net_usd).sum();
        let n_lots = u32::try_from(lots.len()).unwrap_or(u32::MAX);
        // the seconds at which at least one lot is open, inside the series
        let lo = lots.iter().map(|r| r.s_in).min().unwrap_or(0).max(0);
        let hi = lots
            .iter()
            .map(|r| r.s_in.saturating_add(sec_i64(r.w.len())))
            .max()
            .unwrap_or(0)
            .min(n_secs);
        let len = usize::try_from(hi - lo).unwrap_or(0);
        let mut cnt = vec![0u32; len];
        let mut sum = vec![0.0f64; len];
        for r in lots {
            for (i, &w) in r.w.iter().enumerate() {
                let Ok(k) = usize::try_from(r.s_in.saturating_add(sec_i64(i)) - lo) else {
                    continue;
                };
                if let (Some(c), Some(s)) = (cnt.get_mut(k), sum.get_mut(k)) {
                    *c += 1;
                    *s += w;
                }
            }
        }
        // the position-level adverse move at the worst print, and the first second each isolated line is crossed
        let (mut worst, mut worst_i) = (f64::NEG_INFINITY, 0usize);
        let mut first_iso: [Option<usize>; 4] = [None; 4];
        let mut max_open = 0u32;
        for (i, (&c, &s)) in cnt.iter().zip(&sum).enumerate() {
            if c == 0 {
                continue;
            }
            max_open = max_open.max(c);
            let n = f64::from(c) * POS;
            let a = -(s + f64::from(c) * fee) / n;
            if a > worst {
                worst = a;
                worst_i = i;
            }
            for (f, &t) in first_iso.iter_mut().zip(&th) {
                if f.is_none() && a >= t {
                    *f = Some(i);
                }
            }
        }
        let worst_move = if worst.is_finite() { worst } else { 0.0 };
        // the first breach second of each cross line at which the position has an open lot
        let mut first_cross: [Option<usize>; 2] = [None; 2];
        for (f, br) in first_cross.iter_mut().zip(&breach) {
            let from = br.partition_point(|&t| sec_i64(t) < lo);
            *f = br
                .iter()
                .skip(from)
                .take_while(|&&t| sec_i64(t) < hi)
                .find(|&&t| {
                    usize::try_from(sec_i64(t) - lo)
                        .ok()
                        .and_then(|i| cnt.get(i))
                        .is_some_and(|&c| c > 0)
                })
                .map(|&t| usize::try_from(sec_i64(t) - lo).unwrap_or(0));
        }
        if let Some(b) = blocks.get_mut(bc) {
            b.n_pos += 1;
            b.net_usd += net;
            b.n_beyond[0] += usize::from(worst_move >= 0.5);
            b.n_beyond[1] += usize::from(worst_move >= 1.0);
        }
        let mut liq: [Option<f64>; 6] = [None; 6];
        let mut apply = |j: usize, i: usize, open_result: f64| {
            let e = ending(lots, lo + sec_i64(i), open_result, &blk_of);
            if let Some(x) = liq.get_mut(j) {
                *x = Some(e.liq);
            }
            for &(b, d) in &e.delta {
                if let Some(l) = blocks.get_mut(b).and_then(|blk| lab_mut(blk, j)) {
                    l.delta_usd += d;
                }
            }
            if let Some(l) = blocks.get_mut(bc).and_then(|blk| lab_mut(blk, j)) {
                l.n += 1;
                l.net_usd += net;
                l.liq_usd += e.liq;
            }
        };
        for (j, f) in first_cross.iter().enumerate() {
            if let Some(&i) = f.as_ref() {
                apply(j, i, sum.get(i).copied().unwrap_or(0.0));
            }
        }
        for (j, f) in first_iso.iter().enumerate() {
            if let Some(&i) = f.as_ref() {
                let open = cnt.get(i).copied().unwrap_or(0);
                apply(
                    j + 2,
                    i,
                    -th.get(j).copied().unwrap_or(0.0) * f64::from(open) * POS,
                );
            }
        }
        if liq.iter().any(Option::is_some) {
            let t_open = lots.iter().map(|r| r.s_in).min().unwrap_or(0);
            listed.push(LabelledPos {
                coin: *coin,
                job: *job,
                pos: *pos,
                side: lots.first().map_or(0.0, |r| r.sd),
                block: bc,
                t_open_ms: ms0 + t_open * 1000,
                t_close_ms: ms0 + close * 1000,
                lots: n_lots,
                notional_max: f64::from(max_open) * POS,
                worst_move,
                t_worst_ms: ms0 + (lo + sec_i64(worst_i)) * 1000,
                net_usd: net,
                exit_pct: 100.0 * net / (f64::from(n_lots) * POS),
                liq,
            });
        }
    }
    listed.sort_by(|a, b| (a.block, a.t_open_ms, a.coin).cmp(&(b.block, b.t_open_ms, b.coin)));
    MarginOut {
        blocks,
        pos: listed,
    }
}
