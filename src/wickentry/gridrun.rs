//! TK-1125 gap 7: the whole R2 grid (W 10 / 20 / 30 / 60 s x floor none / 1 / 2 / 3 % x 9 gates, `wick_r2_agg`) at every grid phase, in ONE pass over the tape of each window.
//!
//! The Python R2 run was 17 engine passes per clock and a pandas aggregation on top (the 144 FLAG cells = the fills of a floor-only pass with the gate as a mask on the fill, a refused fill dropped and nothing re-armed;
//! the 3 best cells re-run with the gate INSIDE the engine). Here the window's tape is decoded once per window and the 1-s filter, the arming mask, the burst features and the shares are built once per phase; then
//!   * 17 floor-only passes (`Gate::None`: 16 of the grid + the E1 base W10 / p15) are walked; every flag cell is the fills of its pass that satisfy the gate's flag (`depth_v <= v + 1e-12`, `share >= th - 1e-12`);
//!   * 128 RUN cells (floor and gate inside the engine) are walked, each with its own one-price ledger carried across the coin's windows.
//!
//! The 1-s closes of the window are built once and every cell adds its fills' marks to its coin series (`marks`); the realised metrics and the drawdowns are written per (phase, cell, coin).
//! Cells are named as the stored R2 tables name them (`grid W60 f2 a0.33@5/30`, `grid RUN W60-f2-a0.33@5/30`). Month cut as the stored tables: a fill counts when its ENTRY lies in the month `[ms0, ms1)` (`--month`, default 2026-10-14 .. 2026-11-13).

use super::cell::{
    cell_name, floor_name, gate_name, grid_gates, Cell, Floor, Gate, GRID_FLOORS, GRID_W, SHP,
};
use super::engine::{gen_with, Fill, Ledger, Params, WalkMemo};
use super::filter::STEP;
use super::grid::TapeIndex;
use super::io::{ff, read_ctx, CoinCtx};
use super::macd::MacdCfg;
use super::marks::{realised, Closes, MarkFill, Realised, SeriesAcc, SeriesOut};
use super::run::{
    coin_weight, phase_arrays_with, share_at, FeatCache, Month, Prof, TapeWin, ARM0, LAD, LAT, OFF,
    TIMEOUT, WARM,
};
use super::scan::{next_armed, Cands, Scan};
use super::tape::{tick_of, CoinTape};
use crate::wickwalk::num::{f64_from_i64, f64_from_usize};
use anyhow::{anyhow, Result};
use std::collections::HashMap;
use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    /// the E1 base (W10 / own p15 floor / no gate)
    Ref,
    /// a floor-only pass with the gate as a flag on its fills
    Flag,
    /// the gate inside the engine
    Run,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Ref => "reference",
            Kind::Flag => "flag",
            Kind::Run => "run",
        }
    }
}

/// One reported cell: the engine pass it reads and the flag it applies to that pass's fills (`Gate::None` = all of them).
#[derive(Clone, Debug)]
pub struct OutCell {
    pub name: String,
    pub kind: Kind,
    pub pass: usize,
    pub flag: Gate,
    pub w: usize,
    pub floor: Floor,
    pub gate: Gate,
}

pub struct Plan {
    pub passes: Vec<Cell>,
    pub cells: Vec<OutCell>,
}

fn fname(f: Floor) -> String {
    match f {
        Floor::None => "none".into(),
        other => floor_name(other),
    }
}

/// The 17 floor-only passes, the 128 run passes and the 273 cells they report.
pub fn plan() -> Plan {
    let mut passes = Vec::new();
    let mut cells = Vec::new();
    passes.push(Cell {
        w: 10,
        floor: Floor::P15,
        gate: Gate::None,
    });
    cells.push(OutCell {
        name: "grid BASE W10-p15-none".into(),
        kind: Kind::Ref,
        pass: 0,
        flag: Gate::None,
        w: 10,
        floor: Floor::P15,
        gate: Gate::None,
    });
    let gates = grid_gates();
    for &w in &GRID_W {
        for &floor in &GRID_FLOORS {
            let pi = passes.len();
            passes.push(Cell {
                w,
                floor,
                gate: Gate::None,
            });
            for &g in &gates {
                cells.push(OutCell {
                    name: format!("grid W{w} {} {}", fname(floor), gate_name(g)),
                    kind: Kind::Flag,
                    pass: pi,
                    flag: g,
                    w,
                    floor,
                    gate: g,
                });
            }
        }
    }
    for &w in &GRID_W {
        for &floor in &GRID_FLOORS {
            for &g in &gates {
                if g == Gate::None {
                    continue;
                }
                let c = Cell { w, floor, gate: g };
                let pi = passes.len();
                passes.push(c);
                cells.push(OutCell {
                    name: format!("grid RUN {}", cell_name(&c)),
                    kind: Kind::Run,
                    pass: pi,
                    flag: Gate::None,
                    w,
                    floor,
                    gate: g,
                });
            }
        }
    }
    Plan { passes, cells }
}

/// The flag of a fill: `wick_r2_agg.mask_of` (the depth in units of V and the three shares at the fill's decision second).
fn flag_ok(g: Gate, depth_v: f64, sh: &[f64; 3]) -> bool {
    match g {
        Gate::None => true,
        Gate::Depth(v) => depth_v <= v + 1e-12,
        Gate::Share { th, q } => sh.get(q).is_some_and(|&x| x >= th - 1e-12),
    }
}

/// One result row: a cell of a phase on a coin.
#[derive(Clone, Debug)]
pub struct GridRow {
    pub phase: usize,
    pub cell: usize,
    pub coin: String,
    pub real: Realised,
    pub ser: SeriesOut,
}

struct CellState {
    fills: Vec<(i64, i64, f64)>,
    acc: SeriesAcc,
}

pub struct CoinGrid {
    pub rows: Vec<GridRow>,
    pub prof: Prof,
    pub marks_s: f64,
}

/// The floor as a hash key: a tag and the bits of its number.
fn floor_key(f: Floor) -> (u8, u64) {
    match f {
        Floor::P15 => (0, 0),
        Floor::None => (1, 0),
        Floor::Pct(x) => (2, x.to_bits()),
    }
}

/// The seconds of the arming mask, in order.
pub(crate) fn armed_seconds(act: &[bool]) -> Vec<usize> {
    act.iter()
        .enumerate()
        .filter(|&(_, &on)| on)
        .map(|(s, _)| s)
        .collect()
}

/// The armed seconds of a share-gated run, `act AND share >= th`, over `n` seconds: the share `ra / rb` is read at the armed seconds alone (the ranges are NaN at the others, so the full-array share is NaN there and the gate is false). `.1` = at least one second is armed.
pub(crate) fn share_mask(
    n: usize,
    armed: &[usize],
    ra: &[f64],
    rb: &[f64],
    th: f64,
) -> (Vec<bool>, bool) {
    let mut m = vec![false; n];
    let mut any = false;
    for &s in armed {
        if let (Some(&a), Some(&b), Some(slot)) = (ra.get(s), rb.get(s), m.get_mut(s)) {
            if share_at(a, b) >= th {
                *slot = true;
                any = true;
            }
        }
    }
    (m, any)
}

#[allow(clippy::too_many_arguments)]
pub fn run_coin_grid(
    ctx: &CoinCtx,
    root: &Path,
    plan: &Plan,
    phases: &[i64],
    month: Month,
) -> CoinGrid {
    let np = plan.passes.len();
    let nc = plan.cells.len();
    let mut tape = CoinTape::new(root, &ctx.sym);
    let mut prof = Prof::default();
    let mut marks_s = 0.0f64;
    let mut leds: Vec<Ledger> = (0..phases.len() * np).map(|_| Ledger::new()).collect();
    let mut st: Vec<Vec<CellState>> = (0..phases.len())
        .map(|_| {
            (0..nc)
                .map(|_| CellState {
                    fills: Vec::new(),
                    acc: SeriesAcc::new(),
                })
                .collect()
        })
        .collect();
    // the start of the earliest window still to come, for the finalisation of the series
    let nw = ctx.wins.len();
    let mut min_future_d = vec![i64::MAX; nw + 1];
    let mut min_d = i64::MAX;
    for (slot, w) in min_future_d.iter_mut().zip(&ctx.wins).rev() {
        min_d = min_d.min(w.d);
        *slot = min_d;
    }
    let shares_q: Vec<(usize, f64)> = {
        let mut v: Vec<(usize, f64)> = Vec::new();
        for g in grid_gates() {
            if let Gate::Share { th, q } = g {
                v.push((q, th));
            }
        }
        v
    };
    for (wi, w) in ctx.wins.iter().enumerate() {
        if w.dfl.is_nan() {
            continue;
        }
        let t0 = Instant::now();
        let sl = tape.slice(w.d - WARM, w.wend + TIMEOUT + 60_000, w.d);
        prof.decode += t0.elapsed().as_secs_f64();
        if !sl.ok || sl.t.len() < 1000 {
            continue;
        }
        let p: Vec<f64> = sl.pe8.iter().map(|&x| f64_from_i64(x) / 1e8).collect();
        let i0 = sl.t.partition_point(|&x| x < w.d);
        let i1 = sl.t.partition_point(|&x| x <= w.wend);
        let tick = tick_of(sl.pe8.get(i0..).unwrap_or(&[]));
        let tw = TapeWin {
            t: sl.t,
            p,
            i0,
            i1,
            tick,
            mm: Default::default(),
            fill: None,
        };
        let mut closes: Option<Closes> = None;
        // one pass over the prints for every phase of the window (the bins of the shared tape index)
        let t_x = Instant::now();
        let idx = TapeIndex::build(&tw.t, &tw.p, (w.d - WARM).div_euclid(STEP) * STEP, LAT);
        prof.arrays += t_x.elapsed().as_secs_f64();
        for (phi, &ph) in phases.iter().enumerate() {
            let pa = phase_arrays_with(
                &tw,
                w.d,
                w.wend,
                &ctx.tk,
                &ctx.rank,
                ph,
                LAT,
                &[ARM0],
                &mut prof,
                Some(&idx),
            );
            let (Some(pa_act), Some(&n_act)) = (pa.acts.first(), pa.n_acts.first()) else {
                continue;
            };
            if n_act == 0 {
                continue;
            }
            let t_f = Instant::now();
            let mut fc = FeatCache {
                bb: &pa.bb,
                y: &pa.y,
                act: pa_act,
                got: Vec::new(),
            };
            for k in [5usize, 10, 20, 30, 60, 120] {
                fc.ensure(k);
            }
            let armed: Vec<usize> = armed_seconds(pa_act);
            let nact_base = next_armed(pa_act);
            // the armed seconds of a share-gated run: `act AND share >= th`
            let mut masks: Vec<(Vec<bool>, Vec<u32>, bool)> = Vec::with_capacity(shares_q.len());
            for &(q, th) in &shares_q {
                let Some((fa, fb)) = SHP
                    .get(q)
                    .and_then(|&(a_, b_)| Some((fc.get(a_)?, fc.get(b_)?)))
                else {
                    break;
                };
                let (m, any) = share_mask(pa_act.len(), &armed, &fa.r, &fb.r, th);
                let na = next_armed(&m);
                masks.push((m, na, any));
            }
            if masks.len() != shares_q.len() {
                continue;
            }
            let mut gs_pct: HashMap<u64, Vec<f64>> = HashMap::new();
            for c in &plan.passes {
                if let Floor::Pct(f) = c.floor {
                    gs_pct
                        .entry(f.to_bits())
                        .or_insert_with(|| pa.c.iter().map(|x| f / 100.0 * x).collect());
                }
            }
            prof.feat += t_f.elapsed().as_secs_f64();
            let mut pass_fills: Vec<Vec<Fill>> = Vec::with_capacity(np);
            // the candidate seconds of the rungs, one set per (W, floor): the passes of a pair differ only in the arming mask and the depth gate
            let mut cands: HashMap<(usize, (u8, u64)), Cands> = HashMap::new();
            // the base exits of the window and phase, shared by the passes: the tape and the centre grid are the same for all of them
            let mut walks = WalkMemo::new();
            let t_g = Instant::now();
            for (pi, cell) in plan.passes.iter().enumerate() {
                let (act_c, nact_c, any): (&[bool], &[u32], bool) = match cell.gate {
                    Gate::Share { th, q } => {
                        let k = shares_q
                            .iter()
                            .position(|&(qq, tt)| qq == q && tt.total_cmp(&th).is_eq())
                            .unwrap_or(0);
                        match masks.get(k) {
                            Some((m, na, any)) => (m.as_slice(), na.as_slice(), *any),
                            None => {
                                pass_fills.push(Vec::new());
                                continue;
                            }
                        }
                    }
                    _ => (pa_act, &nact_base, true),
                };
                let mut fills: Vec<Fill> = Vec::new();
                if any {
                    let (Some(rb), Some(f10), Some(f60)) = (fc.get(cell.w), fc.get(10), fc.get(60))
                    else {
                        pass_fills.push(Vec::new());
                        continue;
                    };
                    let Some(led) = leds.get_mut(phi * np + pi) else {
                        pass_fills.push(Vec::new());
                        continue;
                    };
                    let (dfloor, gs): (f64, &[f64]) = match cell.floor {
                        Floor::P15 => (w.dfl, &pa.sg),
                        Floor::None => (0.0, &pa.sg),
                        Floor::Pct(f) => match gs_pct.get(&f.to_bits()) {
                            Some(g) => (1.0, g.as_slice()),
                            None => {
                                pass_fills.push(Vec::new());
                                continue;
                            }
                        },
                    };
                    let dmaxv = if let Gate::Depth(v) = cell.gate {
                        v
                    } else {
                        0.0
                    };
                    let cd: &Cands =
                        cands
                            .entry((cell.w, floor_key(cell.floor)))
                            .or_insert_with(|| {
                                let base = Scan {
                                    t: &tw.t,
                                    p: &tw.p,
                                    w0: pa.w0,
                                    lat: LAT,
                                    tick: tw.tick,
                                    gy: &pa.y,
                                    gc: &pa.c,
                                    gx: &pa.c,
                                    gs,
                                    lbase: [&rb.low, &rb.high],
                                    lunit: [&rb.v, &rb.v],
                                    dfloor,
                                    dmaxv: 0.0,
                                    ihs: 0.0,
                                    act: pa_act,
                                    nact: &nact_base,
                                    send: &pa.s4.send,
                                    smin: &pa.s4.smin,
                                    smax: &pa.s4.smax,
                                    cands: None,
                                    fill: None,
                                    flow: None,
                                };
                                base.build_cands(&armed, tw.i0, tw.i1, &LAD)
                            });
                    let sc = Scan {
                        t: &tw.t,
                        p: &tw.p,
                        w0: pa.w0,
                        lat: LAT,
                        tick: tw.tick,
                        gy: &pa.y,
                        gc: &pa.c,
                        gx: &pa.c,
                        gs,
                        lbase: [&rb.low, &rb.high],
                        lunit: [&rb.v, &rb.v],
                        dfloor,
                        dmaxv,
                        ihs: 0.0,
                        act: act_c,
                        nact: nact_c,
                        send: &pa.s4.send,
                        smin: &pa.s4.smin,
                        smax: &pa.s4.smax,
                        cands: Some(cd),
                        fill: None,
                        flow: None,
                    };
                    let prm = Params {
                        share_min: 0.0,
                        r10: &f10.r,
                        r60: &f60.r,
                        cap_n: 0,
                        cap_mode: 1,
                        reentry: false,
                        lad: &LAD,
                        macd: MacdCfg::OFF,
                    };
                    gen_with(&sc, tw.i0, tw.i1, &prm, led, &mut fills, Some(&mut walks));
                    fills.sort_by_key(|f| f.ie); // stable, as the Python's `argsort(kind="stable")`
                }
                pass_fills.push(fills);
            }
            prof.gen += t_g.elapsed().as_secs_f64();
            // the flag attributes of the fills of the floor-only passes: the depth in units of V and the three shares at the decision second
            let t_m = Instant::now();
            // the ranges behind the three shares (a fill's decision second is an armed one, where they are computed)
            let share_rs: Vec<Option<(&[f64], &[f64])>> = SHP
                .iter()
                .take(3)
                .map(|&(a_, b_)| Some((fc.get(a_)?.r.as_slice(), fc.get(b_)?.r.as_slice())))
                .collect();
            let attrs: Vec<Vec<(f64, [f64; 3])>> = pass_fills
                .iter()
                .zip(&plan.passes)
                .map(|(fl, cell)| {
                    if cell.gate != Gate::None {
                        return Vec::new();
                    }
                    fl.iter()
                        .map(|f| {
                            let d_ = f.sd * (f.centre - f.p_in);
                            let sec = usize::try_from(f.sec).unwrap_or(usize::MAX);
                            let at = |q: usize| {
                                share_rs
                                    .get(q)
                                    .copied()
                                    .flatten()
                                    .and_then(|(ra, rb)| {
                                        Some(share_at(*ra.get(sec)?, *rb.get(sec)?))
                                    })
                                    .unwrap_or(f64::NAN)
                            };
                            (d_ / f.unit, [at(0), at(1), at(2)])
                        })
                        .collect()
                })
                .collect();
            for (ci, oc) in plan.cells.iter().enumerate() {
                let Some(fl) = pass_fills.get(oc.pass) else {
                    continue;
                };
                if fl.is_empty() {
                    continue;
                }
                let Some(cs) = st.get_mut(phi).and_then(|sp| sp.get_mut(ci)) else {
                    continue;
                };
                for (k, f) in fl.iter().enumerate() {
                    if f.t_in < month.ms0 || f.t_in >= month.ms1 {
                        continue;
                    }
                    if oc.flag != Gate::None {
                        let Some((dv, sh)) = attrs.get(oc.pass).and_then(|a| a.get(k)) else {
                            continue;
                        };
                        if !flag_ok(oc.flag, *dv, sh) {
                            continue;
                        }
                    }
                    cs.fills.push((f.t_in, f.t_out, f.net));
                    let cl = closes.get_or_insert_with(|| Closes::of(&tw.t, &tw.p, month.ms0));
                    cs.acc.add(
                        cl,
                        OFF,
                        &MarkFill {
                            s_in: (f.t_in - month.ms0).div_euclid(1000),
                            s_out: (f.t_out - month.ms0).div_euclid(1000),
                            sd: f.sd,
                            pin: f.p_in,
                            net_bps: f.net,
                            w: 1.0,
                        },
                    );
                }
            }
            // every second before the next window's start is final
            let next_d = min_future_d.get(wi + 1).copied().unwrap_or(i64::MAX);
            let lim = next_d.saturating_sub(month.ms0).div_euclid(1000) + OFF;
            if next_d != i64::MAX {
                for c in st.get_mut(phi).into_iter().flatten() {
                    c.acc.finalise_before(lim);
                }
            }
            marks_s += t_m.elapsed().as_secs_f64();
        }
    }
    let mut rows = Vec::new();
    for (phi, sp) in st.iter_mut().enumerate() {
        for (ci, c) in sp.iter_mut().enumerate() {
            if c.fills.is_empty() {
                continue;
            }
            let real = realised(&c.fills);
            let ser = c.acc.finish();
            rows.push(GridRow {
                phase: phi,
                cell: ci,
                coin: ctx.sym.clone(),
                real,
                ser,
            });
        }
    }
    CoinGrid {
        rows,
        prof,
        marks_s,
    }
}

/// Run the plan over the context for every phase and write `cells.tsv` and `percoin-ph<P>.tsv` into `out_dir`.
pub fn run_grid(
    ctx_dir: &Path,
    out_dir: &Path,
    root: &Path,
    phases: &[i64],
    threads: usize,
    only: &[String],
    month: Month,
) -> Result<()> {
    let t0 = Instant::now();
    let coins = read_ctx(ctx_dir, only)?;
    let plan = plan();
    std::fs::create_dir_all(out_dir)?;
    let mut order: Vec<(usize, u64)> = coins
        .iter()
        .enumerate()
        .map(|(i, c)| (i, coin_weight(root, c)))
        .collect();
    order.sort_by_key(|&(_, w)| std::cmp::Reverse(w));
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<(usize, CoinGrid)>> = Mutex::new(Vec::new());
    let nw: usize = coins.iter().map(|c| c.wins.len()).sum();
    eprintln!(
        "wickentry grid: {} coins, {} windows, {} passes, {} cells, {} phases, {} threads",
        coins.len(),
        nw,
        plan.passes.len(),
        plan.cells.len(),
        phases.len(),
        threads
    );
    std::thread::scope(|s| {
        for _ in 0..threads.max(1) {
            s.spawn(|| loop {
                let k = next.fetch_add(1, Ordering::SeqCst);
                if k >= order.len() {
                    break;
                }
                let Some(&(i, _)) = order.get(k) else {
                    break;
                };
                let Some(coin) = coins.get(i) else {
                    break;
                };
                let o = run_coin_grid(coin, root, &plan, phases, month);
                if let Ok(mut g) = done.lock() {
                    g.push((i, o));
                    eprintln!(
                        "{} / {} {}: {:.0} s",
                        g.len(),
                        order.len(),
                        coin.sym,
                        t0.elapsed().as_secs_f64()
                    );
                }
            });
        }
    });
    let mut done = done
        .into_inner()
        .map_err(|_| anyhow!("a worker thread panicked"))?;
    done.sort_by_key(|(i, _)| coins.get(*i).map(|c| c.coin));
    let compute_s = t0.elapsed().as_secs_f64();
    let mut prof = Prof::default();
    let mut marks_s = 0.0;
    for (_, o) in &done {
        prof.decode += o.prof.decode;
        prof.filter += o.prof.filter;
        prof.arrays += o.prof.arrays;
        prof.feat += o.prof.feat;
        prof.gen += o.prof.gen;
        marks_s += o.marks_s;
    }
    let mut idx = String::from("cell\tname\tkind\tw\tfloor\tgate\tflag\tpass\n");
    for (ci, c) in plan.cells.iter().enumerate() {
        idx.push_str(&format!(
            "{ci}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            c.name,
            c.kind.name(),
            c.w,
            fname_p(c.floor),
            gate_name(c.gate),
            gate_name(c.flag),
            c.pass
        ));
    }
    std::fs::write(out_dir.join("cells.tsv"), idx)?;
    let mut n_rows = 0usize;
    for (phi, &ph) in phases.iter().enumerate() {
        let mut f = std::io::BufWriter::new(std::fs::File::create(
            out_dir.join(format!("percoin-ph{ph}.tsv")),
        )?);
        writeln!(
            f,
            "cell\tname\tkind\tcoin\ttrades\tmax_open\tnet_usd\tdd_real_usd\tdd_mtm_usd\tfloat_min_usd\tn_marks"
        )?;
        for (_, o) in &done {
            for r in o.rows.iter().filter(|r| r.phase == phi) {
                let Some(c) = plan.cells.get(r.cell) else {
                    continue;
                };
                writeln!(
                    f,
                    "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                    r.cell,
                    c.name,
                    c.kind.name(),
                    r.coin,
                    r.real.trades,
                    r.real.max_open,
                    ff(r.real.net_usd),
                    ff(r.real.dd_real_usd),
                    ff(r.ser.dd_mtm),
                    ff(r.ser.float_min),
                    r.ser.n_marks
                )?;
                n_rows += 1;
            }
        }
        f.flush()?;
    }
    let wall = t0.elapsed().as_secs_f64();
    let variants = plan.passes.len() * phases.len();
    println!(
        "{{\"stage\":\"grid\",\"coins\":{},\"windows\":{},\"passes\":{},\"cells\":{},\"phases\":{},\"variants\":{},\"cell_phases\":{},\"rows\":{},\"threads\":{},\"compute_s\":{:.1},\"wall_s\":{:.1},\"rate_vps\":{:.3},\"thread_s\":{{\"decode\":{:.1},\"filter\":{:.1},\"arrays\":{:.1},\"feat\":{:.1},\"gen\":{:.1},\"marks\":{:.1}}}}}",
        coins.len(),
        nw,
        plan.passes.len(),
        plan.cells.len(),
        phases.len(),
        variants,
        plan.cells.len() * phases.len(),
        n_rows,
        threads,
        compute_s,
        wall,
        f64_from_usize(variants) / wall,
        prof.decode,
        prof.filter,
        prof.arrays,
        prof.feat,
        prof.gen,
        marks_s
    );
    Ok(())
}

fn fname_p(f: Floor) -> String {
    floor_name(f)
}
