//! TK-1125 exit and coin audit, N1 of the critic's 2nd reading: the WINDOW-level lot arithmetic on the stored fills, no walker cell.
//!
//! * «Rest of the window» (T2 / T3): at the first trigger of the window (the earliest trigger over its positions) every fill of the window filled more than `LAT` after it is removed; the current position exits at the
//!   same centre print (the exit order does not depend on the lots), a later position vanishes whole. Money change = − the stored `$` of the removed lots. Lots filled in `(trigger, trigger + LAT]` stay (the position goes on).
//! * T4: a window of a «stick» coin (class of the window's FIRST position, `R` from the coin's earlier fills of the stored rows) is refused whole: every fill of the window is removed. The history `R` reads the stored
//!   fills including those of windows this rule would refuse (the stored rows hold the would-be fills): no feedback in the audit, but a live filter would not see a refused window's outcome without a shadow reading.
//! * Controls (500 draws, per coin of a part): R1 = the same number of windows per coin as fired, at random, each with an offset drawn from the coin's own fired offsets; R4 = the per-window fired flags (with their
//!   offsets) rotated circularly in the coin's window order. The bar of a control = the 95th percentile of the best-of-N `z` of the draws (N = the cells read here); a cell is «above» when its `z` clears BOTH bars.

use super::exitarith::LAT;
use super::exitaudit::{FlRow, Pos};
use super::num::{f64_from_usize, usize_from_f64};
use std::collections::HashMap;
use std::fmt::Write as _;

/// Cells of the window arithmetic: 9 T2 + 4 T3 triggers (rest of the window) and 2 T4 cells.
pub const NCELL: usize = 15;
/// Number of trigger cells (T2 9 + T3 4).
pub const NTRIG: usize = 13;
/// T4 cells `(Rc, n_min)`: the primary fixed before any count, and the second kept by F4.
pub const T4_CELLS: [(f64, usize); 2] = [(0.5, 5), (0.75, 5)];
/// Draws per control.
pub const N_DRAWS: usize = 500;
/// The fixed seed base of the draws.
pub const SEED: u64 = 0x1125_0000_E817;
/// Offset that makes every fill of the window «after the trigger» (T4 refuses the window whole).
pub const REFUSE_ALL: i64 = -(LAT + 1);

/// One window of a part: its fills and the trigger offset of each cell, ms after the window's first fill.
#[derive(Clone, Debug)]
pub struct Win {
    pub sym: String,
    pub t_first: i64,
    /// (time, stored `$`), sorted by time
    pub fills: Vec<(i64, f64)>,
    /// opening times of the positions of the window
    pub pos_open: Vec<i64>,
    pub ev: [Option<i64>; NCELL],
}

/// What a trigger removes from one window.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Rm {
    pub n: usize,
    pub usd: f64,
    /// lots filled in `(trigger, trigger + LAT]`: they stay
    pub stay: usize,
    /// positions whose every lot is removed
    pub gone: usize,
}

pub fn removal_of(w: &Win, off: i64) -> Rm {
    let thr = w.t_first + off;
    let mut r = Rm::default();
    for &(t, u) in &w.fills {
        if t > thr + LAT {
            r.n += 1;
            r.usd += u;
        } else if t > thr {
            r.stay += 1;
        }
    }
    r.gone = w.pos_open.iter().filter(|&&t| t > thr + LAT).count();
    r
}

/// Group the stored fills and positions of one part into windows and set the cell offsets.
pub fn build_windows(pos: &[Pos], fl: &[FlRow]) -> Vec<Win> {
    let mut by: HashMap<(String, i64), Win> = HashMap::new();
    for f in fl {
        let w = by.entry((f.sym.clone(), f.d)).or_insert_with(|| Win {
            sym: f.sym.clone(),
            t_first: f.t_in,
            fills: Vec::new(),
            pos_open: Vec::new(),
            ev: [None; NCELL],
        });
        w.t_first = w.t_first.min(f.t_in);
        w.fills.push((f.t_in, f.usd));
    }
    let mut first_pos: HashMap<(String, i64), (i64, usize)> = HashMap::new();
    for (i, p) in pos.iter().enumerate() {
        let key = (p.sym.clone(), p.d);
        if let Some(w) = by.get_mut(&key) {
            w.pos_open.push(p.t_open);
        }
        let e = first_pos.entry(key).or_insert((p.t_open, i));
        if p.t_open < e.0 {
            *e = (p.t_open, i);
        }
    }
    let mut out: Vec<Win> = Vec::with_capacity(by.len());
    for (key, mut w) in by {
        w.fills.sort_by_key(|x| x.0);
        for p in pos {
            if p.sym != key.0 || p.d != key.1 {
                continue;
            }
            for c in 0..NTRIG {
                let tr = if c < 9 {
                    p.t2.get(c).and_then(|a| a.trig)
                } else {
                    p.t3.get(c - 9).and_then(|a| a.trig)
                };
                if let (Some(t), Some(slot)) = (tr, w.ev.get_mut(c)) {
                    let off = t - w.t_first;
                    *slot = Some(slot.map_or(off, |o| o.min(off)));
                }
            }
        }
        if let Some(&(_, ip)) = first_pos.get(&key) {
            if let Some(p) = pos.get(ip) {
                for (j, (rc, nmin)) in T4_CELLS.iter().enumerate() {
                    if p.past_n >= *nmin && !p.r.is_nan() && p.r < *rc {
                        if let Some(slot) = w.ev.get_mut(NTRIG + j) {
                            *slot = Some(REFUSE_ALL);
                        }
                    }
                }
            }
        }
        out.push(w);
    }
    out.sort_by(|a, b| (a.sym.as_str(), a.t_first).cmp(&(b.sym.as_str(), b.t_first)));
    out
}

/// The real removal of one cell over all windows.
#[derive(Clone, Copy, Default, Debug)]
pub struct CellRm {
    pub fired: usize,
    pub pos_in_fired: usize,
    pub rm: Rm,
    pub fired_usd: f64,
}

pub fn cell_real(wins: &[Win], c: usize) -> CellRm {
    let mut a = CellRm::default();
    for w in wins {
        let Some(off) = w.ev.get(c).copied().flatten() else {
            continue;
        };
        let r = removal_of(w, off);
        a.fired += 1;
        a.pos_in_fired += w.pos_open.len();
        a.rm.n += r.n;
        a.rm.usd += r.usd;
        a.rm.stay += r.stay;
        a.rm.gone += r.gone;
        a.fired_usd += w.fills.iter().map(|x| x.1).sum::<f64>();
    }
    a
}

fn splitmix(x: &mut u64) -> u64 {
    *x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *x;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn below(rng: &mut u64, n: usize) -> usize {
    let m = u64::try_from(n.max(1)).unwrap_or(1);
    usize::try_from(splitmix(rng) % m).unwrap_or(0)
}

/// Windows of each coin (indices in `wins`, ordered by the first fill: `build_windows` sorts by coin and time).
fn per_coin(wins: &[Win]) -> Vec<Vec<usize>> {
    let mut out: Vec<Vec<usize>> = Vec::new();
    let mut last: Option<&str> = None;
    for (i, w) in wins.iter().enumerate() {
        if last != Some(w.sym.as_str()) {
            out.push(Vec::new());
            last = Some(w.sym.as_str());
        }
        if let Some(v) = out.last_mut() {
            v.push(i);
        }
    }
    out
}

/// Removed `$` of cell `c` in one draw: `mode` 1 = R1 (random windows, random own offsets), 2 = R4 (circular shift).
fn draw(wins: &[Win], coins: &[Vec<usize>], c: usize, mode: u8, rng: &mut u64) -> f64 {
    let mut tot = 0.0f64;
    for idx in coins {
        let evs: Vec<Option<i64>> = idx
            .iter()
            .map(|&i| wins.get(i).and_then(|w| w.ev.get(c).copied().flatten()))
            .collect();
        let pool: Vec<i64> = evs.iter().flatten().copied().collect();
        if pool.is_empty() {
            continue;
        }
        let n = idx.len();
        let mut flags: Vec<Option<i64>> = vec![None; n];
        if mode == 1 {
            let mut order: Vec<usize> = (0..n).collect();
            for k in 0..pool.len().min(n) {
                let j = k + below(rng, n - k);
                order.swap(k, j);
                let off = pool.get(below(rng, pool.len())).copied();
                if let Some(slot) = order.get(k).and_then(|&o| flags.get_mut(o)) {
                    *slot = off;
                }
            }
        } else {
            let s = if n > 1 { 1 + below(rng, n - 1) } else { 0 };
            for (i, slot) in flags.iter_mut().enumerate() {
                *slot = evs.get((i + s) % n).copied().flatten();
            }
        }
        for (k, off) in flags.iter().enumerate() {
            if let (Some(o), Some(w)) = (off, idx.get(k).and_then(|&i| wins.get(i))) {
                tot += removal_of(w, *o).usd;
            }
        }
    }
    tot
}

/// Mean and sd of draws.
fn mean_sd(v: &[f64]) -> (f64, f64) {
    let n = f64_from_usize(v.len().max(1));
    let m = v.iter().sum::<f64>() / n;
    let var = v.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / n;
    (m, var.sqrt())
}

fn pct(v: &mut [f64], q: f64) -> f64 {
    v.sort_by(f64::total_cmp);
    let i = usize_from_f64(q * f64_from_usize(v.len().saturating_sub(1)));
    v.get(i).copied().unwrap_or(f64::NAN)
}

/// One control's result for a cell.
#[derive(Clone, Copy, Debug)]
pub struct Ctl {
    pub mean: f64,
    pub p5: f64,
    pub z: f64,
    /// the best-of-N bar (95th percentile over draws of the best `z` over the cells)
    pub bar: f64,
}

/// Both controls for the cells that fired at least once (cells with no fired window give `None`).
pub fn controls(wins: &[Win], label: &str) -> Vec<Option<(Ctl, Ctl)>> {
    let coins = per_coin(wins);
    let mut seed: u64 = SEED;
    for b in label.bytes() {
        seed = seed.wrapping_mul(31).wrapping_add(u64::from(b));
    }
    let real: Vec<CellRm> = (0..NCELL).map(|c| cell_real(wins, c)).collect();
    let mut res: Vec<Option<(Ctl, Ctl)>> = vec![None; NCELL];
    let mut draws: Vec<[Vec<f64>; 2]> = Vec::with_capacity(NCELL);
    for c in 0..NCELL {
        let mut rng =
            seed ^ (u64::try_from(c).unwrap_or(0) + 1).wrapping_mul(0xD1B5_4A32_D192_ED03);
        let mut d1 = Vec::with_capacity(N_DRAWS);
        let mut d4 = Vec::with_capacity(N_DRAWS);
        if real.get(c).is_some_and(|r| r.fired > 0) {
            for _ in 0..N_DRAWS {
                d1.push(draw(wins, &coins, c, 1, &mut rng));
                d4.push(draw(wins, &coins, c, 2, &mut rng));
            }
        }
        draws.push([d1, d4]);
    }
    for m in 0..2usize {
        // z of a draw: (mean of the control − removed `$`) / sd: higher = a smaller removal than the control
        let stats: Vec<Option<(f64, f64)>> = draws
            .iter()
            .map(|d| d.get(m).filter(|v| !v.is_empty()).map(|v| mean_sd(v)))
            .collect();
        let mut best: Vec<f64> = vec![f64::NEG_INFINITY; N_DRAWS];
        for (c, d) in draws.iter().enumerate() {
            let (Some(v), Some(Some((mu, sd)))) = (d.get(m), stats.get(c)) else {
                continue;
            };
            if *sd <= 0.0 {
                continue;
            }
            for (i, x) in v.iter().enumerate() {
                if let Some(b) = best.get_mut(i) {
                    *b = b.max((mu - x) / sd);
                }
            }
        }
        best.retain(|x| x.is_finite());
        let bar = pct(&mut best, 0.95);
        for (c, d) in draws.iter().enumerate() {
            let (Some(v), Some(Some((mu, sd))), Some(r)) = (d.get(m), stats.get(c), real.get(c))
            else {
                continue;
            };
            let mut s = v.clone();
            let ctl = Ctl {
                mean: *mu,
                p5: pct(&mut s, 0.05),
                z: if *sd > 0.0 {
                    (mu - r.rm.usd) / sd
                } else {
                    f64::NAN
                },
                bar,
            };
            if let Some(slot) = res.get_mut(c) {
                match slot {
                    Some(pair) => {
                        pair.1 = ctl;
                    }
                    None => {
                        *slot = Some((ctl, ctl));
                    }
                }
            }
        }
    }
    res
}

/// The name of a cell.
pub fn cell_name(c: usize) -> String {
    use super::exitarith::{T2_MINS, T2_X, T3_D};
    if c < 9 {
        let (a, b) = (c / 3, c % 3);
        format!(
            "T2 fall ≥ {} % in {} min",
            T2_X.get(b).copied().unwrap_or(f64::NAN),
            T2_MINS.get(a).copied().unwrap_or(0)
        )
    } else if c < NTRIG {
        format!(
            "T3 Dk ≥ {} bps",
            T3_D.get(c - 9).copied().unwrap_or(f64::NAN)
        )
    } else {
        let (rc, nm) = T4_CELLS.get(c - NTRIG).copied().unwrap_or((f64::NAN, 0));
        format!("T4 stick R < {rc}, ≥ {nm} earlier fills")
    }
}

/// The markdown / CSV block of one month.
pub fn emit_windows(md: &mut String, csv: &mut String, month: &str, wins: &[Win]) {
    let ctl = controls(wins, month);
    let n_pos: usize = wins.iter().map(|w| w.pos_open.len()).sum();
    let n_lots: usize = wins.iter().map(|w| w.fills.len()).sum();
    let base: f64 = wins.iter().flat_map(|w| w.fills.iter()).map(|x| x.1).sum();
    let _ = writeln!(md, "**Window arithmetic, part {month} (critic N1): «rest of the window» for T2 / T3 triggers, «refuse the window» for T4; {} windows, {n_pos} positions, {n_lots} lots, base {base:.2} $.** A window's trigger = the earliest trigger of its positions; removed = every fill of the window filled more than {LAT} ms after it (a later position vanishes whole); money change = − removed `$`. R1 / R4: {N_DRAWS} draws per control, `z` = (control mean − removed `$`) / control sd (higher = smaller removal than random); bar = the 95th percentile of the best `z` over the {NCELL} cells; «above» = `z` over both bars.\n", wins.len());
    md.push_str("| cell | windows fired | positions in them | lots removed | lots that stay (≤ lat) | positions gone whole | removed lots' $ (money change = −this) | base $ of the fired windows | R1 mean / p5 | R4 mean / p5 | z R1 (bar) | z R4 (bar) | above both |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|\n");
    for c in 0..NCELL {
        let r = cell_real(wins, c);
        let name = cell_name(c);
        let (a, b) = ctl
            .get(c)
            .copied()
            .flatten()
            .map_or((None, None), |(x, y)| (Some(x), Some(y)));
        let f = |x: Option<Ctl>| {
            x.map_or(String::from("–"), |k| {
                format!("{:.1} / {:.1}", k.mean, k.p5)
            })
        };
        let g = |x: Option<Ctl>| {
            x.map_or(String::from("–"), |k| {
                format!("{:.2} ({:.2})", k.z, k.bar)
            })
        };
        let above = match (a, b) {
            (Some(x), Some(y)) => (x.z > x.bar && y.z > y.bar).to_string(),
            _ => String::from("–"),
        };
        let _ = writeln!(
            md,
            "| {name} | {} | {} | {} | {} | {} | {:.2} | {:.2} | {} | {} | {} | {} | {above} |",
            r.fired,
            r.pos_in_fired,
            r.rm.n,
            r.rm.stay,
            r.rm.gone,
            r.rm.usd,
            r.fired_usd,
            f(a),
            f(b),
            g(a),
            g(b)
        );
        let _ = writeln!(
            csv,
            "window-arith,{month},\"{name}\",{},{},{},{},{},{:.4},{:.4},{},{},{},{},{above}",
            r.fired,
            r.pos_in_fired,
            r.rm.n,
            r.rm.stay,
            r.rm.gone,
            r.rm.usd,
            r.fired_usd,
            f(a),
            f(b),
            g(a),
            g(b)
        );
    }
    md.push('\n');
}
