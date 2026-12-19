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
use super::exitcarry::{carry, r1p_draw, splitmix, Carry, Tape, Touched};
use super::io::read_fills;
use super::kernel::POS;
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

/// `z` of T1's money change against each margin's R1′ draws, and the best-of-N bar (95th percentile over draws of the best `z`).
pub fn z_and_bar(real: &[f64], draws: &[Vec<f64>]) -> (Vec<f64>, f64) {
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
    let mut best: Vec<f64> = (0..n)
        .map(|i| {
            draws
                .iter()
                .zip(&st)
                .filter(|(_, (_, sd))| *sd > 0.0)
                .filter_map(|(d, (m, sd))| d.get(i).map(|x| (x - m) / sd))
                .fold(f64::NEG_INFINITY, f64::max)
        })
        .filter(|x| x.is_finite())
        .collect();
    best.sort_by(f64::total_cmp);
    let bar = best
        .get(usize_from_f64(
            0.95 * f64_from_usize(best.len().saturating_sub(1)),
        ))
        .copied()
        .unwrap_or(f64::NAN);
    (z, bar)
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
        let tapes: Vec<Tape> = later.iter().map(|x| Tape { t: &x.t, p: &x.p }).collect();
        let prices: Vec<f64> = lf.iter().map(|f| f.p_in).collect();
        let avg_open = avg_open_of(&prices);
        let cr = carry(e.sd, avg_open, lf.len(), m, w.tick, e.t_close, &tapes);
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

/// One part (month) of the run.
struct PartIn {
    label: String,
    pos: Vec<Pos>,
    base_fl: Vec<FlRow>,
    t1: Vec<(Vec<EpRow>, Vec<FlRow>)>,
    wins: Vec<WinCache>,
    coin_of: HashMap<String, u32>,
}

fn md_header() -> String {
    String::from("| month | m (bps) | base positions | T1 positions | base positions touched | touched coins | forced by the walker | carried: back at the floor / open | open `$` | worst mark (gross `$`) | worst mark, % of the coin's capital | capital·hours locked (`$·h`) | unobserved gap (h) | joins (n / `$`) | base `$` (touched coins) | T1 `$` with the carry | money change `$` | % of the touched coins' capital | coins up / down | change without the windows holding a forced position | R1′ mean / p5 / p95 | z (bar) | above R1′ | flag |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|\n")
}

/// Run the T1 runner over the parts.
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
            pos,
            base_fl,
            t1,
            wins,
            coin_of,
        });
    }
    let mut md = String::from("# TK-1125 T1 runner (`alpha-wick exitt1`)\n\nSpec `exit-and-coin/SPEC.md` rev 3, T1. A position the walker closes at the end of its window is carried on the coin's LATER cached windows: first print through the floor (exit at the floor, two maker fees) or OPEN at the last cached print (marked to market, entry fee paid). The seconds between two windows are not on the tape (`gap`). Later fills of the coin are not merged into a carried position (joins, counted). Money = stored per-lot `$` after fees, per window; % = of the touched coins' capital (max positions open at once × 500 $, base rows).\n\n");
    md.push_str(&md_header());
    let mut csv = String::from("month,m,base_pos,t1_pos,touched_pos,touched_coins,forced,carried_back/open,open_usd,worst_mark_usd,worst_mark_pct_capital,locked_usd_h,gap_h,joins_n/usd,base_usd,t1_usd,change_usd,change_pct_capital,coins_up/down,change_without_usd,r1p_mean,r1p_p5,r1p_p95,z,bar,above\n");
    let mut tsv = String::from("month\tm\tsym\td\tside\tt_close\tn_open\tavg_open\tbackinside\tt_end\tend_price\tusd\tworst_mark_usd\tlocked_usd_h\tgap_s\tn_windows\tjoins_n\tjoins_usd\n");
    for pin in &ins {
        let ix = WinIx::new(&pin.wins);
        let base_w = window_sums(&pin.base_fl, &[]);
        // capital per coin from the base intervals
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
        let mut real: Vec<f64> = Vec::new();
        let mut draws: Vec<Vec<f64>> = Vec::new();
        let mut rows: Vec<String> = Vec::new();
        let mut wos: Vec<f64> = Vec::new();
        for (j, (m, k)) in ms.iter().zip(&ks).enumerate() {
            let mf = f64_from_i64(*m);
            let Some((eps1, fl1)) = pin.t1.get(j) else {
                bail!("{}: no T1 rows for m {m}", pin.label);
            };
            let forced = carry_all(eps1, fl1, mf, &ix, &pin.coin_of)?;
            let t1_w = window_sums(fl1, &forced);
            // touched base positions: the base exit under the floor (the audit's first-order `touched`)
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
            let (mut open_usd, mut worst, mut worst_pct, mut locked, mut gap) =
                (0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64);
            let (mut jn, mut ju) = (0usize, 0.0f64);
            for x in &forced {
                if x.cr.reached {
                    back += 1;
                } else {
                    open += 1;
                    open_usd += x.cr.usd;
                }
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
                    "{}\t{m}\t{}\t{}\t{}\t{}\t{}\t{:.6}\t{}\t{}\t{:.6}\t{:.4}\t{:.4}\t{:.4}\t{:.1}\t{}\t{}\t{:.4}",
                    pin.label, x.sym, x.d, x.sd, x.t_close, x.n_open, x.avg_open,
                    x.cr.reached, x.cr.t_end, x.cr.end_price, x.cr.usd, x.cr.mae_usd,
                    x.cr.locked_usd_h, x.cr.gap_s, x.cr.n_windows, x.joins_n, x.joins_usd
                );
            }
            // R1′: the touched base positions, centre exit delayed by T1's own extensions (first-order return time, the window end for a never position)
            let mut dr: Vec<f64> = vec![0.0; N_DRAWS];
            let mut by_coin: BTreeMap<&str, Vec<&Pos>> = BTreeMap::new();
            for p in &touched {
                by_coin.entry(p.sym.as_str()).or_default().push(p);
            }
            for (ci, (sym, ps)) in by_coin.iter().enumerate() {
                let Some(&coin) = pin.coin_of.get(*sym) else {
                    continue;
                };
                let mut ts: Vec<Touched> = Vec::new();
                let mut pool: Vec<i64> = Vec::new();
                for p in ps {
                    let Some(w) = ix.get(coin, p.d) else {
                        continue;
                    };
                    if let Some(r) = p.t1.get(*k) {
                        pool.push(r.ret_ms.unwrap_or(r.forced_ms));
                    }
                    ts.push(Touched {
                        sd: p.sd,
                        avg_in: p.avg_in,
                        n_fills: p.n_fills,
                        t_close: p.t_close,
                        base_usd: p.usd,
                        win: w,
                    });
                }
                let mut rng = SEED
                    ^ (u64::try_from(j).unwrap_or(0) + 1).wrapping_mul(0xD1B5_4A32_D192_ED03)
                    ^ (u64::try_from(ci).unwrap_or(0) + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
                for b in pin.label.bytes() {
                    rng = rng.wrapping_mul(31).wrapping_add(u64::from(b));
                }
                let _ = splitmix(&mut rng);
                for slot in dr.iter_mut() {
                    *slot += r1p_draw(&ts, &pool, &mut rng);
                }
            }
            let ch = dl.change();
            real.push(ch);
            draws.push(dr);
            wos.push(dl_wo.change());
            let nb = pin.pos.len();
            let line = format!(
                "{}|{m}|{nb}|{}|{}|{}|{}|{back}/{open}|{open_usd:.2}|{worst:.2}|{worst_pct:.2}|{locked:.1}|{gap:.1}|{jn}/{ju:.2}|{:.2}|{:.2}|{ch:+.2}|{:+.2}|{}/{}|{:+.2}",
                pin.label, eps1.len(), touched.len(), tcoins.len(), forced.len(),
                dl.base, dl.t1, if capsum > 0.0 { 100.0 * ch / capsum } else { f64::NAN },
                dl.coins_up, dl.coins_down, dl_wo.change()
            );
            rows.push(line);
        }
        let (z, bar) = z_and_bar(&real, &draws);
        for (j, (line, (r, d))) in rows.iter().zip(real.iter().zip(&draws)).enumerate() {
            let (rm, _, p5, p95) = dist(d);
            let zj = z.get(j).copied().unwrap_or(f64::NAN);
            let above = zj > bar;
            let wo = wos.get(j).copied().unwrap_or(f64::NAN);
            // N3: the arm without the forced windows is conditioned on the outcome: it can only flag «not decided»
            let flag = if wo.is_nan() || (r.signum() * wo.signum()) < 0.0 {
                "not decided (sign flips without the windows holding a forced position)"
            } else {
                "sign kept without them (still not a label: N3)"
            };
            let _ = writeln!(
                md,
                "| {} | {rm:.1} / {p5:.1} / {p95:.1} | {zj:.2} ({bar:.2}) | {above} | {flag} |",
                line.replace('|', " | ")
            );
            let _ = writeln!(
                csv,
                "{},{rm:.4},{p5:.4},{p95:.4},{zj:.4},{bar:.4},{above}",
                line.replace('|', ",")
            );
        }
    }
    fs::write(out.join("exitt1.md"), md)?;
    fs::write(out.join("exitt1.csv"), csv)?;
    fs::write(out.join("exitt1-forced.tsv"), tsv)?;
    Ok(())
}
