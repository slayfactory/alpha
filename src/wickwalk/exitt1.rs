//! TK-1125 T1 runner (`alpha-wick exitt1`, decision В-345, `exit-and-coin/SPEC.md` rev 3 T1): reads the stored rows of the BASE cell and of the T1 cells `<cell>-t1m<m>` (the walker with the floor,
//! `position_walk_with`) of one part (month), carries every position the walker closed at the end of its window over the coin's later windows (`exitcarry.rs`, N2: no exit time-out, В-333), and writes per
//! month and margin: the money of the T1 positions with the carried end against the base, the open report (open `$`, worst mark-to-market, capital-hours locked, unobserved gap seconds), the joining fills of
//! the coin, the money change without the windows that hold a forced position (N3: that arm only flags «not decided»), and the R1′ control (the same touched positions, centre exit delayed by T1's own
//! extensions, 500 draws, best-of-N bar over the margins).
//!
//! Per window money (key = coin × window `D`): a lot closed by the walker at the end of the tape (`how` 3) is replaced by its carried `$`; the later windows' own fills stay their own positions (a carried
//! position does NOT absorb them: counted as joins). Not run on real data before the critic's reading of the spec.

use super::cache::{read_all, WinCache};
use super::capital::max_open;
use super::exitarith::T1_M;
use super::exitaudit::{build_part, parse_eps, parse_fills, EpRow, FlRow, Pos, Tsv};
use super::exitcarry::{
    carry, delayed_centre_exit, r1p_draw, r1p_prepare, splitmix, window_mae, Carry, Start, Tape,
    Touched,
};
use super::io::read_fills;
use super::kernel::{MK, POS, TK};
use super::num::{f64_from_i64, f64_from_usize, usize_from_f64};
use anyhow::{anyhow, bail, Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

/// The walker's exit code of a lot closed at the end of the tape (`position.rs`, `g.exh = 3`).
pub const HOW_END: i64 = 3;
/// R1′ draws per margin.
pub const N_DRAWS: usize = 500;
/// Seed base of the draws.
pub const SEED: u64 = 0x1125_0000_71E1;

/// The key of a window: coin symbol and the window date `D` of the fills file.
pub type WKey = (String, i64);

/// A position the walker closed at the end of its window, with what the carry found.
#[derive(Clone, Debug)]
pub struct Forced {
    pub sym: String,
    pub d: i64,
    pub sd: f64,
    pub t_close: i64,
    pub n_open: usize,
    pub avg_open: f64,
    /// the walker's taker `$` of the open lots (replaced by `cr.usd`)
    pub walker_usd: f64,
    pub cr: Carry,
    /// fills of the coin in later windows on the same side, filled before the carry ends: count and their stored `$`
    pub joins_n: usize,
    pub joins_usd: f64,
}

/// The positions with a lot at `how` 3: (episode index, fill indices of the open lots).
pub fn forced_of(eps: &[EpRow], fl: &[FlRow]) -> Vec<(usize, Vec<usize>)> {
    let mut by: HashMap<i64, Vec<usize>> = HashMap::new();
    for (i, f) in fl.iter().enumerate() {
        if f.how == HOW_END {
            by.entry(f.ep).or_default().push(i);
        }
    }
    eps.iter()
        .enumerate()
        .filter_map(|(k, e)| by.remove(&e.ep).map(|v| (k, v)))
        .collect()
}

/// The average entry of the open lots (equal `$` lots: the harmonic mean of their prices, as the walker's `cost / q`).
pub fn avg_open_of(prices: &[f64]) -> f64 {
    let inv: f64 = prices.iter().map(|p| 1.0 / p).sum();
    if inv > 0.0 {
        f64_from_usize(prices.len()) / inv
    } else {
        f64::NAN
    }
}

/// `$` per window of a cell's fills, with the end-of-tape lots of the forced positions replaced by their carried `$`.
pub fn window_sums(fl: &[FlRow], forced: &[Forced]) -> HashMap<WKey, f64> {
    let mut m: HashMap<WKey, f64> = HashMap::new();
    for f in fl {
        *m.entry((f.sym.clone(), f.d)).or_insert(0.0) += f.usd;
    }
    for x in forced {
        *m.entry((x.sym.clone(), x.d)).or_insert(0.0) += x.cr.usd - x.walker_usd;
    }
    m
}

/// Money change T1 − base over the kept windows, with the coin sign counts.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Delta {
    pub base: f64,
    pub t1: f64,
    pub windows: usize,
    pub coins_up: usize,
    pub coins_down: usize,
}

impl Delta {
    pub fn change(&self) -> f64 {
        self.t1 - self.base
    }
}

pub fn delta(
    base: &HashMap<WKey, f64>,
    t1: &HashMap<WKey, f64>,
    keep: impl Fn(&WKey) -> bool,
) -> Delta {
    let keys: BTreeSet<&WKey> = base.keys().chain(t1.keys()).filter(|k| keep(k)).collect();
    let mut d = Delta::default();
    let mut per: BTreeMap<&str, f64> = BTreeMap::new();
    for k in keys {
        let (b, t) = (
            base.get(k).copied().unwrap_or(0.0),
            t1.get(k).copied().unwrap_or(0.0),
        );
        d.base += b;
        d.t1 += t;
        d.windows += 1;
        *per.entry(k.0.as_str()).or_insert(0.0) += t - b;
    }
    d.coins_up = per.values().filter(|&&v| v > 1e-9).count();
    d.coins_down = per.values().filter(|&&v| v < -1e-9).count();
    d
}

/// Mean, sd, 5th and 95th percentile of draws.
pub fn dist(v: &[f64]) -> (f64, f64, f64, f64) {
    let n = f64_from_usize(v.len().max(1));
    let m = v.iter().sum::<f64>() / n;
    let sd = (v.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / n).sqrt();
    let mut s = v.to_vec();
    s.sort_by(f64::total_cmp);
    let q = |p: f64| {
        s.get(usize_from_f64(
            p * f64_from_usize(s.len().saturating_sub(1)),
        ))
        .copied()
        .unwrap_or(f64::NAN)
    };
    (m, sd, q(0.05), q(0.95))
}

/// `z` of T1's money change against each margin's R1′ draws, the best-of-N bar (95th percentile over draws of the best `z`) and the low bar (5th percentile over draws of the worst `z`).
pub fn z_and_bar(real: &[f64], draws: &[Vec<f64>]) -> (Vec<f64>, f64, f64) {
    let st: Vec<(f64, f64)> = draws
        .iter()
        .map(|d| {
            let (m, sd, _, _) = dist(d);
            (m, sd)
        })
        .collect();
    let z: Vec<f64> = real
        .iter()
        .zip(&st)
        .map(|(r, (m, sd))| if *sd > 0.0 { (r - m) / sd } else { f64::NAN })
        .collect();
    let n = draws.iter().map(Vec::len).min().unwrap_or(0);
    let col = |i: usize| -> Vec<f64> {
        draws
            .iter()
            .zip(&st)
            .filter(|(_, (_, sd))| *sd > 0.0)
            .filter_map(|(d, (m, sd))| d.get(i).map(|x| (x - m) / sd))
            .collect()
    };
    let mut hi: Vec<f64> = (0..n)
        .map(|i| col(i).into_iter().fold(f64::NEG_INFINITY, f64::max))
        .filter(|x| x.is_finite())
        .collect();
    let mut lo: Vec<f64> = (0..n)
        .map(|i| col(i).into_iter().fold(f64::INFINITY, f64::min))
        .filter(|x| x.is_finite())
        .collect();
    hi.sort_by(f64::total_cmp);
    lo.sort_by(f64::total_cmp);
    let q = |v: &[f64], p: f64| {
        v.get(usize_from_f64(
            p * f64_from_usize(v.len().saturating_sub(1)),
        ))
        .copied()
        .unwrap_or(f64::NAN)
    };
    (z, q(&hi, 0.95), q(&lo, 0.05))
}

/// The windows of the part: by (coin, `D`) and per coin ordered by their start.
pub(super) struct WinIx<'a> {
    wins: &'a [WinCache],
    by_key: HashMap<(u32, i64), usize>,
    per_coin: HashMap<u32, Vec<usize>>,
}

impl<'a> WinIx<'a> {
    pub(super) fn new(wins: &'a [WinCache]) -> WinIx<'a> {
        let mut by_key = HashMap::new();
        let mut per_coin: HashMap<u32, Vec<usize>> = HashMap::new();
        for (i, w) in wins.iter().enumerate() {
            by_key.insert((w.coin, super::num::i64_from_f64(w.d)), i);
            per_coin.entry(w.coin).or_default().push(i);
        }
        for v in per_coin.values_mut() {
            v.sort_by_key(|&i| wins.get(i).map_or(0, |w| w.w0));
        }
        WinIx {
            wins,
            by_key,
            per_coin,
        }
    }

    pub(super) fn get(&self, coin: u32, d: i64) -> Option<&'a WinCache> {
        self.by_key.get(&(coin, d)).and_then(|&i| self.wins.get(i))
    }

    /// The coin's windows that start after the window `w0`.
    pub(super) fn later(&self, coin: u32, w0: i64) -> Vec<&'a WinCache> {
        self.per_coin
            .get(&coin)
            .map(|v| {
                v.iter()
                    .filter_map(|&i| self.wins.get(i))
                    .filter(|w| w.w0 > w0)
                    .collect()
            })
            .unwrap_or_default()
    }
}

/// Carry the forced positions of one T1 cell.
pub(super) fn carry_all(
    eps: &[EpRow],
    fl: &[FlRow],
    m: f64,
    ix: &WinIx,
    coin_of: &HashMap<String, u32>,
) -> Result<Vec<Forced>> {
    let mut out = Vec::new();
    for (k, lots) in forced_of(eps, fl) {
        let e = eps.get(k).ok_or_else(|| anyhow!("episode index {k}"))?;
        let lf: Vec<&FlRow> = lots.iter().filter_map(|&i| fl.get(i)).collect();
        let first = lf
            .first()
            .ok_or_else(|| anyhow!("forced episode {} has no lot", e.ep))?;
        let coin = *coin_of
            .get(&first.sym)
            .ok_or_else(|| anyhow!("{} is not in the fills file", first.sym))?;
        let w = ix
            .get(coin, first.d)
            .ok_or_else(|| anyhow!("no cache window for {} D {}", first.sym, first.d))?;
        let later = ix.later(coin, w.w0);
        let tapes: Vec<Tape> = later.iter().map(|x| Tape::of(x)).collect();
        let prices: Vec<f64> = lf.iter().map(|f| f.p_in).collect();
        let avg_open = avg_open_of(&prices);
        // C1: the carry starts from the base window's last print and the worst mark inside it since the first open lot
        let t_first = lf.iter().map(|f| f.t_in).min().unwrap_or(e.t_open);
        let cost = f64_from_usize(lf.len()) * POS;
        let start = Start {
            last_price: w.p.last().copied().unwrap_or(avg_open),
            mae_usd: window_mae(e.sd, avg_open, cost, w, t_first),
        };
        let cr = carry(
            e.sd,
            avg_open,
            lf.len(),
            m,
            w.tick,
            e.t_close,
            start,
            &tapes,
        );
        let (mut jn, mut ju) = (0usize, 0.0f64);
        for f in fl {
            if f.sym == first.sym
                && f.d != first.d
                && f.sd.to_bits() == e.sd.to_bits()
                && f.t_in > e.t_close
                && f.t_in <= cr.t_end
            {
                jn += 1;
                ju += f.usd;
            }
        }
        out.push(Forced {
            sym: first.sym.clone(),
            d: first.d,
            sd: e.sd,
            t_close: e.t_close,
            n_open: lf.len(),
            avg_open,
            walker_usd: lf.iter().map(|f| f.usd).sum(),
            cr,
            joins_n: jn,
            joins_usd: ju,
        });
    }
    Ok(out)
}

/// A6 (critic 3): the lots a T1 cell closed as a taker on arrival (`how` 1) and how many of them sit below the floor of their position's final average entry (price rebuilt from the stored `$`).
pub fn arrival_below_floor(eps: &[EpRow], fl: &[FlRow], m: f64) -> (usize, usize) {
    let avg: HashMap<i64, f64> = eps.iter().map(|e| (e.ep, e.avg_in)).collect();
    let (mut n, mut below) = (0usize, 0usize);
    for f in fl.iter().filter(|f| f.how == 1) {
        n += 1;
        let net_bps = f.usd / POS * 1e4;
        let x = f.p_in * (1.0 + f.sd * (net_bps + MK + TK) / 1e4);
        if let Some(a) = avg.get(&f.ep) {
            let floor = a * (1.0 + f.sd * (2.0 * MK + m) / 1e4);
            if f.sd * (x - floor) < -1e-9 * a {
                below += 1;
            }
        }
    }
    (n, below)
}

/// One part (month) of the run.
struct PartIn {
    label: String,
    month: String,
    choice: String,
    pos: Vec<Pos>,
    base_fl: Vec<FlRow>,
    t1: Vec<(Vec<EpRow>, Vec<FlRow>)>,
    wins: Vec<WinCache>,
    coin_of: HashMap<String, u32>,
}

/// What one (part, margin) gives to the label step.
struct MRes {
    choice: String,
    month: String,
    mi: usize,
    change: f64,
    capsum: f64,
    draws: Vec<f64>,
}

/// The label of one margin over the choices (SPEC § 5): `k` choices, those above the R1′ bar with the same positive sign in both months, those below the low bar.
pub fn label_of(k: usize, above_same: usize, below: usize) -> &'static str {
    let need = |n: usize| f64_from_usize(n) >= 0.75 * f64_from_usize(k);
    if k < 4 {
        "VU"
    } else if need(above_same) {
        "V1"
    } else if need(below) {
        "VC"
    } else {
        "V0"
    }
}

const MD_HEAD: &str = "| part | m | base positions | T1 positions | touched positions | touched coins | forced by the walker | carried: at the order / open | open `$` | bound (floor `$` − open `$`) | worst mark ≥ (gross `$`) | worst mark ≥, % of the coin's capital | capital·hours locked | gap (h) | joins (n / `$`) | base `$` (touched coins) | T1 `$` with the carry | money change `$` | % of the touched coins' capital | coins up / down | change without the windows holding a forced position | R1′ mean / p5 / p95 | z (bar) | above | N3 flag |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|\n";
const CNT_HEAD: &str = "| part | m | carried with no later window (marked at its entry before C1) | their hidden loss at the entry mark `$` | exits crossed inside a gap (first print of a window) | exits lifted by the centre (above the floor) | touched coins with an own pool of 1 / below 5 | their share of the touched positions | touched positions with no centre exit in their window under the delay (R1′ forced close before C3) | taker arrival exits (n / below the floor) | pool fallbacks (no forced position of the window) |\n|---|---|---|---|---|---|---|---|---|---|---|\n";

/// Run the T1 runner over the parts (labels `<month>-<choice>`, e.g. `A-r0-ph0`, `B-r0-ph0`).
pub fn run_exitt1(
    parts: &[(String, String, String, String)],
    cell: &str,
    ms: &[i64],
    out: &Path,
) -> Result<()> {
    fs::create_dir_all(out)?;
    let mut ks: Vec<usize> = Vec::new();
    for m in ms {
        let k = T1_M
            .iter()
            .position(|x| x.to_bits() == f64_from_i64(*m).to_bits())
            .ok_or_else(|| anyhow!("margin {m}: only {T1_M:?} are in the spec"))?;
        ks.push(k);
    }
    let mut ins: Vec<PartIn> = Vec::new();
    for (label, fills, cache, eq) in parts {
        let (month, choice) = label
            .split_once('-')
            .ok_or_else(|| anyhow!("part label {label}: <month>-<choice>"))?;
        let ff = read_fills(Path::new(fills))?;
        let coin_of: HashMap<String, u32> = ff.syms.iter().map(|(c, s)| (s.clone(), *c)).collect();
        let eqd = Path::new(eq);
        let rd = |name: &str| -> Result<(Vec<EpRow>, Vec<FlRow>)> {
            let eps = parse_eps(&Tsv::parse(&fs::read_to_string(
                eqd.join(format!("episodes-{name}.tsv")),
            )?)?)?;
            let fl = parse_fills(&Tsv::parse(&fs::read_to_string(
                eqd.join(format!("fills-{name}.tsv")),
            )?)?)?;
            Ok((eps, fl))
        };
        let (eps, base_fl) = rd(cell)?;
        let mut f = fs::File::open(cache).with_context(|| format!("open {cache}"))?;
        let wins = read_all(&mut f)?;
        let pos = build_part(label, &eps, &base_fl, &wins, &coin_of)?.pos;
        let mut t1 = Vec::new();
        for m in ms {
            t1.push(rd(&format!("{cell}-t1m{m}"))?);
        }
        ins.push(PartIn {
            label: label.clone(),
            month: month.to_string(),
            choice: choice.to_string(),
            pos,
            base_fl,
            t1,
            wins,
            coin_of,
        });
    }
    let mut md = String::from("# TK-1125 T1 runner (`alpha-wick exitt1`)\n\nSpec `exit-and-coin/SPEC.md` rev 3 + critic C1 – C4 + A5 / A6. A position the walker closes at the end of its window is carried on the coin's LATER cached windows of the same month: the order rests at `max(centre of that window, floor)` and fills at the first print through it; none → OPEN at the last cached print (marked to market, entry fee paid, no exit fee); no carry across the month boundary. **Money is biased against T1 on the open positions (a floor print inside a gap is missed) and FOR T1 on carried exits lifted above the floor by a later window's centre (the cache books the whole move across a gap at the new window's price: critic F1); MAE and the hold are bounds (≥).** The `bound` column is Σ (floor `$` − open `$`) over the open positions. Later fills of the coin are not merged into a carried position (joins, counted). Money = stored per-lot `$` after fees, per window; % = of the touched coins' capital (max positions open at once × 500 $, base rows).\n\n");
    md.push_str(MD_HEAD);
    let mut cnt = String::from(CNT_HEAD);
    let mut csv = String::from("part,m,base_pos,t1_pos,touched_pos,touched_coins,forced,carried_at_order/open,open_usd,bound_usd,worst_mark_usd,worst_mark_pct_capital,locked_usd_h,gap_h,joins_n/usd,base_usd,t1_usd,change_usd,change_pct_capital,coins_up/down,change_without_usd,r1p_mean,r1p_p5,r1p_p95,z,bar,above,part_bound_usd\n");
    let mut coins =
        String::from("part\tm\tcoin\tbase_usd\tt1_usd\tchange_usd\ttouched_pos\tforced\topen\n");
    let mut tsv = String::from("part\tm\tsym\td\tside\tt_close\tn_open\tavg_open\tat_order\tt_end\tend_price\tusd\tworst_mark_usd\tlocked_usd_h\tgap_s\tn_windows\tgap_exit\tat_centre\tbound_usd\tjoins_n\tjoins_usd\n");
    let mut res: Vec<MRes> = Vec::new();
    // pending rows: (md row, csv row, index into res, bound, wo) written after the z of the choice is known
    struct Row {
        line: String,
        ri: usize,
        bound: f64,
        wo: f64,
    }
    let mut rows: Vec<Row> = Vec::new();
    for pin in &ins {
        let ix = WinIx::new(&pin.wins);
        let base_w = window_sums(&pin.base_fl, &[]);
        let mut iv: HashMap<&str, Vec<(i64, i64)>> = HashMap::new();
        for p in &pin.pos {
            iv.entry(p.sym.as_str())
                .or_default()
                .push((p.t_open, p.t_close));
        }
        let cap: HashMap<&str, f64> = iv
            .iter()
            .map(|(s, v)| (*s, f64_from_usize(max_open(v).max(1)) * POS))
            .collect();
        for (j, (m, k)) in ms.iter().zip(&ks).enumerate() {
            let mf = f64_from_i64(*m);
            let Some((eps1, fl1)) = pin.t1.get(j) else {
                bail!("{}: no T1 rows for m {m}", pin.label);
            };
            let forced = carry_all(eps1, fl1, mf, &ix, &pin.coin_of)?;
            let t1_w = window_sums(fl1, &forced);
            let touched: Vec<&Pos> = pin
                .pos
                .iter()
                .filter(|p| p.t1.get(*k).is_some_and(|r| r.touched))
                .collect();
            let tcoins: BTreeSet<&str> = touched.iter().map(|p| p.sym.as_str()).collect();
            let dl = delta(&base_w, &t1_w, |kw| tcoins.contains(kw.0.as_str()));
            let fwin: BTreeSet<WKey> = forced.iter().map(|x| (x.sym.clone(), x.d)).collect();
            let dl_wo = delta(&base_w, &t1_w, |kw| {
                tcoins.contains(kw.0.as_str()) && !fwin.contains(kw)
            });
            let capsum: f64 = tcoins.iter().filter_map(|s| cap.get(s)).sum();
            let (mut back, mut open) = (0usize, 0usize);
            let (mut open_usd, mut bound, mut worst, mut worst_pct, mut locked, mut gap) =
                (0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64);
            let (mut jn, mut ju) = (0usize, 0.0f64);
            let (mut nowin, mut nowin_loss, mut gap_exit, mut at_centre) =
                (0usize, 0.0f64, 0usize, 0usize);
            for x in &forced {
                if x.cr.reached {
                    back += 1;
                } else {
                    open += 1;
                    open_usd += x.cr.usd;
                    bound += x.cr.bound_usd;
                }
                if x.cr.n_windows == 0 {
                    nowin += 1;
                    // before C1 the open mark sat at the entry: −MK on the cost, the loss against the last print was hidden
                    let cost = f64_from_usize(x.n_open) * POS;
                    nowin_loss += x.cr.usd - cost * (-MK) / 1e4;
                }
                gap_exit += usize::from(x.cr.gap_exit);
                at_centre += usize::from(x.cr.at_centre);
                worst = worst.min(x.cr.mae_usd);
                if let Some(c) = cap.get(x.sym.as_str()).filter(|c| **c > 0.0) {
                    worst_pct = worst_pct.min(100.0 * x.cr.mae_usd / c);
                }
                locked += x.cr.locked_usd_h;
                gap += x.cr.gap_s / 3600.0;
                jn += x.joins_n;
                ju += x.joins_usd;
                let _ = writeln!(
                    tsv,
                    "{}\t{m}\t{}\t{}\t{}\t{}\t{}\t{:.6}\t{}\t{}\t{:.6}\t{:.4}\t{:.4}\t{:.4}\t{:.1}\t{}\t{}\t{}\t{:.4}\t{}\t{:.4}",
                    pin.label, x.sym, x.d, x.sd, x.t_close, x.n_open, x.avg_open,
                    x.cr.reached, x.cr.t_end, x.cr.end_price, x.cr.usd, x.cr.mae_usd,
                    x.cr.locked_usd_h, x.cr.gap_s, x.cr.n_windows, x.cr.gap_exit,
                    x.cr.at_centre, x.cr.bound_usd, x.joins_n, x.joins_usd
                );
            }
            // per coin: money of the touched coins' windows, base against T1 with the carry
            let mut per: BTreeMap<&str, (f64, f64, usize, usize, usize)> = BTreeMap::new();
            for key in base_w.keys().chain(t1_w.keys()) {
                if tcoins.contains(key.0.as_str()) {
                    let e = per.entry(key.0.as_str()).or_insert((0.0, 0.0, 0, 0, 0));
                    e.0 = 0.0;
                    e.1 = 0.0;
                }
            }
            for (key, v) in &base_w {
                if let Some(e) = per.get_mut(key.0.as_str()) {
                    e.0 += v;
                }
            }
            for (key, v) in &t1_w {
                if let Some(e) = per.get_mut(key.0.as_str()) {
                    e.1 += v;
                }
            }
            for p in &touched {
                if let Some(e) = per.get_mut(p.sym.as_str()) {
                    e.2 += 1;
                }
            }
            for x in &forced {
                if let Some(e) = per.get_mut(x.sym.as_str()) {
                    e.3 += 1;
                    e.4 += usize::from(!x.cr.reached);
                }
            }
            for (s, e) in &per {
                let _ = writeln!(
                    coins,
                    "{}\t{m}\t{s}\t{:.4}\t{:.4}\t{:+.4}\t{}\t{}\t{}",
                    pin.label,
                    e.0,
                    e.1,
                    e.1 - e.0,
                    e.2,
                    e.3,
                    e.4
                );
            }
            // R1′ (C3, C3b): T1's own extensions pooled over the whole part; a never position's extension is its T1 carry length
            let fmap: HashMap<(&str, i64), &Forced> =
                forced.iter().map(|x| ((x.sym.as_str(), x.d), x)).collect();
            let (mut pool, mut fallback) = (Vec::<i64>::new(), 0usize);
            for p in &touched {
                let Some(r) = p.t1.get(*k) else { continue };
                pool.push(match r.ret_ms {
                    Some(v) => v,
                    None => match fmap.get(&(p.sym.as_str(), p.d)) {
                        Some(x) => (x.cr.t_end - p.t_close).max(0),
                        None => {
                            fallback += 1;
                            r.forced_ms
                        }
                    },
                });
            }
            let mut by_coin: BTreeMap<&str, Vec<&Pos>> = BTreeMap::new();
            for p in &touched {
                by_coin.entry(p.sym.as_str()).or_default().push(p);
            }
            let (mut pool1, mut pool5, mut pool1_pos, mut pool5_pos) =
                (0usize, 0usize, 0usize, 0usize);
            for ps in by_coin.values() {
                if ps.len() == 1 {
                    pool1 += 1;
                    pool1_pos += ps.len();
                }
                if ps.len() < 5 {
                    pool5 += 1;
                    pool5_pos += ps.len();
                }
            }
            let mut r1p_forced = 0usize;
            let mut dr: Vec<f64> = vec![0.0; N_DRAWS];
            for (ci, (sym, ps)) in by_coin.iter().enumerate() {
                let Some(&coin) = pin.coin_of.get(*sym) else {
                    continue;
                };
                let mut ts: Vec<Touched> = Vec::new();
                for p in ps {
                    let Some(w) = ix.get(coin, p.d) else {
                        continue;
                    };
                    let later: Vec<Tape> =
                        ix.later(coin, w.w0).iter().map(|x| Tape::of(x)).collect();
                    if let Some(r) = p.t1.get(*k) {
                        let ext = r.ret_ms.unwrap_or(r.forced_ms);
                        if delayed_centre_exit(w, p.sd, p.t_close + ext).is_none() {
                            r1p_forced += 1;
                        }
                    }
                    ts.push(Touched {
                        sd: p.sd,
                        avg_in: p.avg_in,
                        n_fills: p.n_fills,
                        t_close: p.t_close,
                        base_usd: p.usd,
                        win: w,
                        later,
                    });
                }
                let mut rng = SEED
                    ^ (u64::try_from(j).unwrap_or(0) + 1).wrapping_mul(0xD1B5_4A32_D192_ED03)
                    ^ (u64::try_from(ci).unwrap_or(0) + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
                for b in pin.label.bytes() {
                    rng = rng.wrapping_mul(31).wrapping_add(u64::from(b));
                }
                let _ = splitmix(&mut rng);
                let pre = r1p_prepare(&ts, &pool);
                for slot in dr.iter_mut() {
                    *slot += r1p_draw(&ts, &pre, &mut rng);
                }
            }
            let (an, ab) = arrival_below_floor(eps1, fl1, mf);
            let ch = dl.change();
            let share = |n: usize| {
                if touched.is_empty() {
                    f64::NAN
                } else {
                    100.0 * f64_from_usize(n) / f64_from_usize(touched.len())
                }
            };
            let _ = writeln!(
                cnt,
                "| {} | {m} | {nowin} | {nowin_loss:.2} | {gap_exit} | {at_centre} | {pool1} / {pool5} | {:.1} % / {:.1} % | {r1p_forced} | {an} / {ab} | {fallback} |",
                pin.label,
                share(pool1_pos),
                share(pool5_pos)
            );
            let line = format!(
                "{}|{m}|{}|{}|{}|{}|{}|{back}/{open}|{open_usd:.2}|{bound:.2}|{worst:.2}|{worst_pct:.2}|{locked:.1}|{gap:.1}|{jn}/{ju:.2}|{:.2}|{:.2}|{ch:+.2}|{:+.2}|{}/{}|{:+.2}",
                pin.label,
                pin.pos.len(),
                eps1.len(),
                touched.len(),
                tcoins.len(),
                forced.len(),
                dl.base,
                dl.t1,
                if capsum > 0.0 { 100.0 * ch / capsum } else { f64::NAN },
                dl.coins_up,
                dl.coins_down,
                dl_wo.change()
            );
            rows.push(Row {
                line,
                ri: res.len(),
                bound,
                wo: dl_wo.change(),
            });
            res.push(MRes {
                choice: pin.choice.clone(),
                month: pin.month.clone(),
                mi: j,
                change: ch,
                capsum,
                draws: dr,
            });
        }
    }
    // the bars per (choice, margin): the draws of the two months of a choice are added draw by draw
    let choices: BTreeSet<&str> = res.iter().map(|r| r.choice.as_str()).collect();
    let mut zmap: HashMap<(String, String, usize), (f64, f64)> = HashMap::new();
    let mut pooled: HashMap<(String, usize), (f64, f64)> = HashMap::new();
    let mut label_md = String::from("\n## Label per margin (SPEC § 5; money pooled over the two months of a choice, R1′ draws added draw by draw; the label is a count, not a verdict)\n\n| m | k choices | choices above the R1′ bar | … with a positive change in BOTH months | choices below the low bar | label | note |\n|---|---|---|---|---|---|---|\n");
    let mut per_choice: BTreeMap<(String, usize), (f64, f64, f64, bool)> = BTreeMap::new();
    for ch in &choices {
        let mine: Vec<&MRes> = res.iter().filter(|r| r.choice == *ch).collect();
        let reals: Vec<f64> = (0..ms.len())
            .map(|mi| mine.iter().filter(|r| r.mi == mi).map(|r| r.change).sum())
            .collect();
        let draws: Vec<Vec<f64>> = (0..ms.len())
            .map(|mi| {
                let mut v = vec![0.0f64; N_DRAWS];
                for r in mine.iter().filter(|r| r.mi == mi) {
                    for (a, b) in v.iter_mut().zip(&r.draws) {
                        *a += b;
                    }
                }
                v
            })
            .collect();
        let (z, hi, lo) = z_and_bar(&reals, &draws);
        for mi in 0..ms.len() {
            let both = mine.iter().filter(|r| r.mi == mi).all(|r| r.change > 0.0);
            let nm = mine.iter().filter(|r| r.mi == mi).count();
            let zi = z.get(mi).copied().unwrap_or(f64::NAN);
            per_choice.insert(((*ch).to_string(), mi), (zi, hi, lo, both && nm >= 2));
            pooled.insert(
                ((*ch).to_string(), mi),
                (
                    reals.get(mi).copied().unwrap_or(f64::NAN),
                    mine.iter().filter(|r| r.mi == mi).map(|r| r.capsum).sum(),
                ),
            );
        }
    }
    for r in &res {
        if let Some(&(zi, hi, lo, _)) = per_choice.get(&(r.choice.clone(), r.mi)) {
            let _ = lo;
            zmap.insert((r.choice.clone(), r.month.clone(), r.mi), (zi, hi));
        }
    }
    for (mi, m) in ms.iter().enumerate() {
        let k = choices.len();
        let (mut above_same, mut below, mut above) = (0usize, 0usize, 0usize);
        for ch in &choices {
            if let Some(&(zi, hi, lo, both)) = per_choice.get(&((*ch).to_string(), mi)) {
                above += usize::from(zi > hi);
                above_same += usize::from(zi > hi && both);
                below += usize::from(zi < lo);
            }
        }
        let lab = label_of(k, above_same, below);
        let _ = writeln!(
            label_md,
            "| {m} | {k} | {above} | {above_same} | {below} | **{lab}** | the 8 choices share coins and days: not independent repeats; the month split is the only near-independent replication (F6); money is biased against T1 on open positions and for T1 on centre-lifted carried exits (F1), MAE a lower bound (A5) |"
        );
    }
    // the per-part table: z of the choice's pooled draws, with and without the open bound
    for rw in &rows {
        let Some(r) = res.get(rw.ri) else { continue };
        let (zi, hi) = zmap
            .get(&(r.choice.clone(), r.month.clone(), r.mi))
            .copied()
            .unwrap_or((f64::NAN, f64::NAN));
        let (rm, _, p5, p95) = dist(&r.draws);
        let above = zi > hi;
        let flag = if rw.wo.is_nan() || (r.change.signum() * rw.wo.signum()) < 0.0 {
            "not decided (sign flips without the windows holding a forced position)"
        } else {
            "sign kept without them (still not a label: N3)"
        };
        let _ = writeln!(
            md,
            "| {} | {rm:.1} / {p5:.1} / {p95:.1} | {zi:.2} ({hi:.2}) | {above} | {flag} |",
            rw.line.replace('|', " | ")
        );
        let _ = writeln!(
            csv,
            "{},{rm:.4},{p5:.4},{p95:.4},{zi:.4},{hi:.4},{above},{:.2}",
            rw.line.replace('|', ","),
            rw.bound
        );
    }
    md.push_str(&label_md);
    md.push_str("\n## Counts of the two flatterers and of the gaps (critic 3)\n\n");
    md.push_str(CNT_HEAD);
    md.push_str(&cnt.lines().skip(2).collect::<Vec<_>>().join("\n"));
    md.push('\n');
    // A5: the bound added to each choice's pooled change: does it put T1 over the R1′ bar?
    let mut bound_md = String::from("\n## A5: would the open bound put T1 over the R1′ bar? (pooled over the two months of a choice)\n\n| choice | m | pooled change `$` | + bound `$` | z | z with the bound | bar | over the bar with the bound |\n|---|---|---|---|---|---|---|---|\n");
    for ch in &choices {
        for (mi, m) in ms.iter().enumerate() {
            let b: f64 = rows
                .iter()
                .filter(|rw| {
                    res.get(rw.ri)
                        .is_some_and(|r| r.choice == *ch && r.mi == mi)
                })
                .map(|rw| rw.bound)
                .sum();
            let Some(&(zi, hi, _, _)) = per_choice.get(&((*ch).to_string(), mi)) else {
                continue;
            };
            let Some(&(pc, _)) = pooled.get(&((*ch).to_string(), mi)) else {
                continue;
            };
            let dsum: Vec<f64> = {
                let mut v = vec![0.0f64; N_DRAWS];
                for r in res.iter().filter(|r| r.choice == *ch && r.mi == mi) {
                    for (a, x) in v.iter_mut().zip(&r.draws) {
                        *a += x;
                    }
                }
                v
            };
            let (dm, dsd, _, _) = dist(&dsum);
            let zb = if dsd > 0.0 {
                (pc + b - dm) / dsd
            } else {
                f64::NAN
            };
            let _ = writeln!(
                bound_md,
                "| {ch} | {m} | {pc:+.2} | {b:+.2} | {zi:.2} | {zb:.2} | {hi:.2} | {} |",
                zb > hi
            );
        }
    }
    md.push_str(&bound_md);
    fs::write(out.join("exitt1.md"), md)?;
    fs::write(out.join("exitt1.csv"), csv)?;
    fs::write(out.join("exitt1-coins.tsv"), coins)?;
    fs::write(out.join("exitt1-forced.tsv"), tsv)?;
    Ok(())
}
