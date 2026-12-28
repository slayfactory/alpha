//! The retune driver (TK-1125, SPEC v4 § 4.4 items 2 and 3): the cells of a cell file over the windows of the calendar blocks, every window's tape decoded ONCE, the 1-s filter run once per filter setting and window, the fills of every
//! (cell, phase) reduced on the spot to positions, lots and the open-notional events, the book of every block written (`kb/task/TK-1125/retune/book-schema.md`). No fills are kept.
//!
//! Per window and phase the tape-only arrays (last prints, second arrays, burst base) are built once and shared by every cell and filter setting; the share features of every window length a cell reads and the selector masks of every
//! (top-N, arming) are built on demand and shared too; per filter setting the centre and sigma. A cell then needs its gate mask, its share mask and the entry scan. The per-cell part is the body of `run::run_phase_ext` for R2 / R3
//! bases with the same expressions; the test `driver_fills_equal_run_phase_ext` compares the two fill by fill, and the controls' book against `calmonth` (README) is the gate on srv.
//!
//! The tape guard (v4): a context window that starts after the tape's last readable day, a context that has windows and decodes in 0 s, and a window whose tape is missing inside the readable range stop the run with an error.

use super::axes::read_cells;
use super::barsdump::{self, bars_parts, BarsPart};
use super::book::{
    block_of, block_peaks, block_row, coin3, coin3_line, header_line, mix, pack_ev, row_line,
    Block, BlockIn, LotAgg, PosRec, COIN3_HEAD, DAY_MS, LOT_USD,
};
use super::lotdrop::{self, LotDrop};
use super::margin::{self, MarginOut};
use super::overlay::{OvSink, OverlayText, WinOv, POST_S, PRE_S};
use super::risk::{self, RiskOut};
use super::rr_tables;
use super::stageclock;
use crate::wickentry::blow::{BlowOrder, Gone};
use crate::wickentry::cell::Floor;
use crate::wickentry::coinban::{ban_sel, read_table};
use crate::wickentry::drops::{count_true, count_true_with_print, Drops};
use crate::wickentry::engine::{
    crossed_entry_fee, gen_blow, gen_counted_memo, gen_counted_traced_memo, net_sets, EntryMemo,
    Fill, Ledger, LotPart, Params, ScanClass, Seg, WalkMemo, HOW_NET,
};
use crate::wickentry::fillcap::{FillTape, FillView};
use crate::wickentry::filter::{ceil_f, centre_tau, filter_from_y_fp, floor_f, FilterParams, STEP};
use crate::wickentry::grid::{
    burst_base, burst_features, gate_mask, grid_left, grid_right, move_r1, second_arrays, sel_mask,
    Burst, BurstBase, SecArrays, Selector, TapeIndex,
};
use crate::wickentry::io::{read_ctx, tick_on, CoinCtx, Win};
use crate::wickentry::keep::{self, KeepCoin, KeepTotal};
use crate::wickentry::macd::Shape;
use crate::wickentry::macd_events::{loss_ms, EventHist, EventMemo, HIST_MS};
use crate::wickentry::marks::{Closes, Extremes, MarkFill, MarkRun, PortSeries, SpanOut};
use crate::wickentry::run::{
    arm_of, coin_weight, default_root, natr_at, natr_band_mask, set_timeout_ms, timeout_ms, Arm,
    Base, Extras, TapeWin, LAT, RUNG_W, SHP, T0_MS, WARM,
};
use crate::wickentry::scan::{next_armed, sec_of, Scan};
use crate::wickentry::tape::{extend_last_day_to_month, last_readable_day, tick_of};
use crate::wickwalk::num::{f64_from_i64, f64_from_usize};
use crate::wickwalk::tape::{last_day_for, CoinTape};
use anyhow::{anyhow, bail, ensure, Context, Result};
use std::cell::{OnceCell, RefCell};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::Write as _;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

/// The blocks of a run: `key:first-day:last-day,...` (UTC days, both inclusive), in time order.
pub fn parse_blocks(s: &str) -> Result<Vec<Block>> {
    let mut out: Vec<Block> = Vec::new();
    for item in s.split(',').filter(|x| !x.is_empty()) {
        let f: Vec<&str> = item.split(':').collect();
        let [key, a, b] = f.as_slice() else {
            bail!("block {item:?}: `key:first-day:last-day`, e.g. 2026-10:2026-10-01:2026-10-31");
        };
        let m = crate::wickwalk::month::Month::parse(&format!("{a}:{b}"))?;
        let blk = Block {
            key: (*key).to_string(),
            lo: m.ms0 / DAY_MS,
            hi: m.ms1 / DAY_MS,
        };
        if let Some(prev) = out.last() {
            if blk.lo < prev.hi {
                bail!(
                    "blocks {} and {} overlap or are not in time order",
                    prev.key,
                    blk.key
                );
            }
        }
        out.push(blk);
    }
    if out.is_empty() {
        bail!("no blocks");
    }
    Ok(out)
}

pub struct RunArgs {
    pub stage: String,
    pub cells: PathBuf,
    pub ctx_root: PathBuf,
    pub blocks: Vec<Block>,
    pub phases: Vec<i64>,
    pub threads: usize,
    pub d0: f64,
    pub out: PathBuf,
    pub root: Option<PathBuf>,
    pub only: Vec<String>,
    /// SPEC § 4.3: counts and timings only, no book rows; nothing of the money is written or printed
    pub pilot: bool,
    /// TK-1125 volatility cut-off study: also write `positions.tsv` (every closed position with the coin's NATR and hour rank at its first fill)
    pub dump_pos: bool,
    /// the marked drawdown (the owner's question on the book's `dd`): every lot of every (cell, phase) marked at each 1-s close, ONE series from the first block's start to the last block's end, no reset at a month; `marks.tsv`
    pub marks: bool,
    /// `--timeout-s`: the tape kept after a window's end, in seconds (default `TIMEOUT` = 600 s); a lot still open at its end is closed by the end of the tape; the measurement of that closing
    pub timeout_s: Option<u32>,
    /// `--dump-fills` (needs `--marks`): also write `fills.tsv` (every lot as the engine walked it: prices, times, exit code, $) and `positions-all.tsv` (every position with its margin label); for the pages that draw the book's trades
    pub dump_fills: bool,
    /// `--no-overlays` (with `--dump-fills`): the lots and positions only, no `overlay-*.tsv` (≈ 50 MB a cell on the wk-rh books; the MACD grid runs hundreds of cells a pass); default off = the stored behaviour
    pub no_overlays: bool,
    /// `--coin-ban-file`: the table of `retune coin-ban` (`ban.tsv`); required by a cell with the key `cb` != 0, never read otherwise
    pub coin_ban: Option<PathBuf>,
    /// `--dump-bars` (with `--dump-fills`): also write `bars.tsv`, the 0.25-s MACD series (close, macd, signal, hist) around every position's lots (`barsdump.rs`; the page of the MACD combo trades draws the histogram)
    pub dump_bars: bool,
    /// `--lot-drop-file` (TK-1125 S-part, `lotdrop.rs`): the lots that are out (coin, side, rung, entry time), taken out of every cell's fills before the book, the marks and the dump are made; needs `--marks`; `lotdrop.tsv` counts them per (cell, phase)
    pub lot_drop: Option<PathBuf>,
    /// `--mark-rows` (TK-1125 `ma=a` / `ma=b`): the directories of the coins' mark rows (`<SYM>.mk`)
    pub mark_rows: Vec<PathBuf>,
    /// TK-1125 `bx=4`: this pass has no list of its own yet (`crossed.rs`)
    pub crossed_first_pass: bool,
}

/// The mark rows by coin name.
pub(super) type MarkRows = HashMap<String, Arc<[crate::wickentry::markgate::Row]>>;

/// One closed position with the coin's volatility at its FIRST fill's decision second (TK-1125): NATR in % of the price over 180 and over 1 440 one-minute candles before that minute (NaN = unknown) and the coin's hour rank (0 = unranked).
#[derive(Clone, Copy, Debug)]
pub(super) struct PosNat {
    pub(super) coin: u16,
    pub(super) t_in: i64,
    pub(super) t_close: i64,
    pub(super) usd: f64,
    pub(super) n3: f64,
    pub(super) n24: f64,
    pub(super) rank: i16,
}

/// What `account` needs to read the volatility of a position's first fill: the coin's two NATR series and hour ranks, and the grid start of the window and phase.
pub(super) struct NatIn<'a> {
    pub(super) n3: &'a [f32],
    pub(super) n24: &'a [f32],
    pub(super) rank: &'a [i16],
    pub(super) w0: i64,
}

impl NatIn<'_> {
    fn at(&self, f: &Fill, coin: u16) -> PosNat {
        let h = (self.w0 + f.sec * STEP - T0_MS).div_euclid(3_600_000);
        PosNat {
            coin,
            t_in: f.t_in,
            t_close: i64::MIN,
            usd: 0.0,
            n3: natr_at(self.n3, self.w0, f.sec) * 100.0,
            n24: natr_at(self.n24, self.w0, f.sec) * 100.0,
            rank: usize::try_from(h)
                .ok()
                .and_then(|hu| self.rank.get(hu))
                .copied()
                .unwrap_or(0),
        }
    }
}

/// What a cell reads, fixed for the run.
pub(super) struct CellDef {
    id: u32,
    ex: Extras,
    r2: bool,
    th: f64,
    floor: Floor,
    cap_n: i64,
    cap_mode: i64,
    reentry: bool,
    share_min: f64,
    lad: Vec<f64>,
    /// the index of its (top-N, arming) selector mask and of its three burst windows (rung, short, long) in the run's lists
    sel_ix: usize,
    fw: [usize; 3],
    /// the index into its group's lists of exit-centre memories and percent floors
    pub(super) taux_ix: usize,
    pct_ix: usize,
    /// the index into its group's list of armings (`ArmKey`): cells with the same one share the armed seconds of a window
    arm_ix: usize,
}

/// The cells that share one filter setting.
pub(super) struct FpGroup {
    pub(super) fp: FilterParams,
    pub(super) cells: Vec<usize>,
    pub(super) n_taux: usize,
    pub(super) n_pct: usize,
    /// the number of distinct armings (`ArmKey`) of its cells
    pub(super) n_arm: usize,
}

/// What the armed seconds of a cell on a (window, phase, filter setting) depend on: the selector mask, the range gate, the NATR band, and for R2 the two share windows and the approach-share bound. None of the ladder axes
/// (`ls`, `lk`, `ln`, `lr`), the cap, the re-entry or the stop reads it, so a ladder study's cells share one arming (bits for the floats; a bound the cell does not use is zeroed so that it does not split the key).
#[derive(Clone, Copy, PartialEq, Eq)]
struct ArmKey {
    sel_ix: usize,
    rg: u64,
    natr: Option<(u8, u64, u64)>,
    r2: bool,
    fw: [usize; 2],
    th: u64,
    /// the liquidity-ban rule of the cell (`cb`: 0 off, k = the k-th rule of the ban table): a coin in a banned block is not armed
    cb: u8,
}

pub(super) struct Plan {
    pub(super) cells: Vec<CellDef>,
    pub(super) groups: Vec<FpGroup>,
    /// the distinct (top-N, arm) selector masks and the distinct burst-window lengths
    sels: Vec<(i64, Arm)>,
    ws: Vec<usize>,
    n_r3: usize,
    /// a cell of the run has the key `kd`: every cell then traces its scans for the message files
    keeping: bool,
}

fn index_of<T: PartialEq + Clone>(v: &mut Vec<T>, x: &T) -> usize {
    match v.iter().position(|y| y == x) {
        Some(i) => i,
        None => {
            v.push(x.clone());
            v.len() - 1
        }
    }
}

/// A filter setting while the plan is built: its cells, the distinct exit-centre memories (bits of `taux`) and percent floors.
struct FpAcc {
    fp: FilterParams,
    cells: Vec<usize>,
    taux: Vec<u64>,
    pcts: Vec<u64>,
    arms: Vec<ArmKey>,
}

pub(super) fn plan_cells(cells: &[(u32, String, Base)]) -> Result<Plan> {
    let mut defs: Vec<CellDef> = Vec::with_capacity(cells.len());
    let mut sels: Vec<(i64, Arm)> = Vec::new();
    let mut ws: Vec<usize> = Vec::new();
    let mut fps: Vec<FpAcc> = Vec::new();
    let mut n_r3 = 0usize;
    for (id, _, b) in cells {
        let ex = b.extras();
        let arm = arm_of(b);
        let (r2, th, w, q, floor, cap_n, cap_mode, reentry, share_min) = match b.core() {
            Base::R3 {
                share_min,
                cap_n,
                cap_mode,
                reentry,
                ..
            } => {
                n_r3 += 1;
                (
                    false,
                    0.0,
                    RUNG_W,
                    1usize,
                    Floor::P15,
                    *cap_n,
                    *cap_mode,
                    *reentry,
                    *share_min,
                )
            }
            Base::R2 {
                w,
                q,
                th,
                floor,
                cap_n,
                cap_mode,
                reentry,
                ..
            } => (true, *th, *w, *q, *floor, *cap_n, *cap_mode, *reentry, 0.0),
            _ => bail!("cell {id}: the retune driver runs R2 and R3 bases only"),
        };
        let &(sa, sb) = SHP
            .get(q)
            .ok_or_else(|| anyhow!("cell {id}: share pair {q}"))?;
        let fw = [
            index_of(&mut ws, &w),
            index_of(&mut ws, &sa),
            index_of(&mut ws, &sb),
        ];
        let sel_ix = index_of(&mut sels, &(ex.topn, arm));
        let gi = match fps.iter().position(|g| g.fp == ex.fp) {
            Some(i) => i,
            None => {
                fps.push(FpAcc {
                    fp: ex.fp,
                    cells: Vec::new(),
                    taux: Vec::new(),
                    pcts: Vec::new(),
                    arms: Vec::new(),
                });
                fps.len() - 1
            }
        };
        let g = fps.get_mut(gi).ok_or_else(|| anyhow!("filter group"))?;
        let taux_ix = index_of(&mut g.taux, &ex.taux.to_bits());
        let pct_ix = match floor {
            Floor::Pct(x) => index_of(&mut g.pcts, &x.to_bits()),
            _ => 0,
        };
        let arm_ix = index_of(
            &mut g.arms,
            &ArmKey {
                sel_ix,
                rg: ex.rg.to_bits(),
                natr: ex
                    .natr_cut()
                    .then(|| (ex.nsrc, ex.nlo.to_bits(), ex.nhi.to_bits())),
                r2,
                fw: [fw[1], fw[2]],
                th: if r2 { th.to_bits() } else { 0 },
                cb: ex.cb,
            },
        );
        g.cells.push(defs.len());
        defs.push(CellDef {
            id: *id,
            ex,
            r2,
            th,
            floor,
            cap_n,
            cap_mode,
            reentry,
            share_min,
            lad: ex.ladder(),
            sel_ix,
            fw,
            taux_ix,
            pct_ix,
            arm_ix,
        });
    }
    let groups = fps
        .into_iter()
        .map(|g| FpGroup {
            fp: g.fp,
            cells: g.cells,
            n_taux: g.taux.len(),
            n_pct: g.pcts.len(),
            n_arm: g.arms.len(),
        })
        .collect();
    Ok(Plan {
        keeping: defs.iter().any(|c| c.ex.keep.on()),
        cells: defs,
        groups,
        sels,
        ws,
        n_r3,
    })
}

/// The arrays of one (window, phase) that no cell or filter setting changes.
pub(super) struct PhaseBase {
    w0: i64,
    lo: usize,
    hi: usize,
    pub(super) y: Vec<f64>,
    r1: Vec<f64>,
    bb: BurstBase,
    s4: SecArrays,
    pub(super) first: f64,
    feats: Vec<OnceCell<Burst>>,
    sels: Vec<OnceCell<Vec<bool>>>,
}

/// `y[s]` = the last print before `u_s = w0 + 1000 s` (`first` before any), `ns + 1` values: the first loop of `filter::grid_filter_fp`.
fn last_prints(t: &[i64], p: &[f64], w0: i64, ns: usize, first: f64) -> Vec<f64> {
    let mut y = vec![0.0; ns + 1];
    let mut prints = t.iter().zip(p).peekable();
    let mut last = first;
    let mut u = w0;
    for ys in &mut y {
        while let Some((_, &pj)) = prints.next_if(|&(&tj, _)| tj < u) {
            last = pj;
        }
        *ys = last;
        u += STEP;
    }
    y
}

#[cfg(test)]
pub(super) fn phase_base(
    tw: &TapeWin,
    d: i64,
    wend: i64,
    phase: i64,
    plan: &Plan,
) -> Option<PhaseBase> {
    phase_base_with(tw, d, wend, phase, plan, None)
}

/// `phase_base` with the shared tape index of the window (`grid::TapeIndex`, built once for the four phases): the last-print array and the second arrays at latency 0 and `LAT` are read from its bins instead of a scan of
/// the prints per phase and array (TK-1125 engine speed-up); the arrays are those of the scans bit for bit (`phase_arrays_ex` of the grid passes reads them the same way). A phase off the bins' grid, or an index of another base,
/// is scanned.
pub(super) fn phase_base_with(
    tw: &TapeWin,
    d: i64,
    wend: i64,
    phase: i64,
    plan: &Plan,
    idx: Option<&TapeIndex>,
) -> Option<PhaseBase> {
    let base = (d - WARM).div_euclid(STEP) * STEP;
    let w0 = base + phase;
    let t_last = *tw.t.last()?;
    let ns = usize::try_from(((t_last - w0).div_euclid(STEP) + 1).max(0)).unwrap_or(0);
    let first = *tw.p.first()?;
    let shared = idx.filter(|x| x.base == base).and_then(|x| {
        TapeIndex::qoff(phase)
            .filter(|&q| x.covers(q, ns + 1))
            .map(|q| (x, q))
    });
    let y = match shared {
        Some((x, q)) => x.last_prints(&tw.p, q, ns + 1),
        None => last_prints(&tw.t, &tw.p, w0, ns, first),
    };
    let ns1 = y.len();
    let s0 = match shared {
        Some((x, q)) => x.seconds0(q, ns1),
        None => second_arrays(&tw.t, &tw.p, w0, 0, ns1),
    };
    let s4 = match shared {
        Some((x, q)) => x.seconds_lat(q, ns1),
        None => second_arrays(&tw.t, &tw.p, w0, LAT, ns1),
    };
    Some(PhaseBase {
        w0,
        lo: grid_left(w0, d, ns1),
        hi: grid_right(w0, wend, ns1),
        r1: move_r1(&s0, ns1),
        bb: burst_base(&s0, ns1),
        s4,
        y,
        first,
        feats: (0..plan.ws.len()).map(|_| OnceCell::new()).collect(),
        sels: (0..plan.sels.len()).map(|_| OnceCell::new()).collect(),
    })
}

#[cfg(test)]
impl PhaseBase {
    /// Every array of the phase as bit patterns (the tests compare two builds of it); the burst base through the features of two window lengths.
    pub(super) fn bits(&self) -> Vec<u64> {
        let mut v: Vec<u64> = vec![
            u64::try_from(self.w0).unwrap_or(0),
            u64::try_from(self.lo).unwrap_or(0),
            u64::try_from(self.hi).unwrap_or(0),
            self.first.to_bits(),
        ];
        for a in [&self.y, &self.r1, &self.s4.smin, &self.s4.smax] {
            v.extend(a.iter().map(|x| x.to_bits()));
        }
        v.extend(self.s4.send.iter().map(|&x| u64::try_from(x).unwrap_or(0)));
        for w in [7usize, 90] {
            let b = burst_features(&self.bb, &self.y, w);
            for a in [&b.low, &b.high, &b.r, &b.v] {
                v.extend(a.iter().map(|x| x.to_bits()));
            }
        }
        v
    }
}

/// What one filter setting of a (window, phase) holds beyond the shared arrays.
pub(super) struct GroupArrays {
    pub(super) c: Vec<f64>,
    pub(super) sg: Vec<f64>,
    pub(super) k2: Vec<OnceCell<Vec<f64>>>,
    pub(super) pct: Vec<OnceCell<Vec<f64>>>,
    /// the armed seconds of each arming (`ArmKey`) of the group, built by the first cell that holds it
    arms: Vec<OnceCell<ArmData>>,
    /// the first entries of the rungs scanned by the cells of the group (`EntryMemo`)
    ents: RefCell<EntryMemo>,
}

impl GroupArrays {
    #[cfg(test)]
    pub(super) fn new(c: Vec<f64>, sg: Vec<f64>, g: &FpGroup) -> GroupArrays {
        GroupArrays::with_memo(c, sg, g, EntryMemo::new())
    }

    /// `new` with a recycled entry memo (`EntryMemo::reset` was called on it): the table of the last group is reused (TK-1125 engine speed-up 3).
    pub(super) fn with_memo(
        c: Vec<f64>,
        sg: Vec<f64>,
        g: &FpGroup,
        ents: EntryMemo,
    ) -> GroupArrays {
        GroupArrays {
            c,
            sg,
            k2: (0..g.n_taux).map(|_| OnceCell::new()).collect(),
            pct: (0..g.n_pct).map(|_| OnceCell::new()).collect(),
            arms: (0..g.n_arm).map(|_| OnceCell::new()).collect(),
            ents: RefCell::new(ents),
        }
    }

    /// The entry memo of the group, to be reset and handed to the next group.
    pub(super) fn into_memo(self) -> EntryMemo {
        self.ents.into_inner()
    }

    /// The rung scans asked of the group's memo and the ones it served (`EntryMemo`), and the armings built (`ArmData`) of the group's cells.
    #[cfg(test)]
    pub(super) fn memo_stats(&self) -> (u64, u64, usize) {
        let m = self.ents.borrow();
        (
            m.asked,
            m.hits,
            self.arms.iter().filter(|a| a.get().is_some()).count(),
        )
    }
}

/// The armed seconds of one arming of a (window, phase, filter setting): the counters of the selector and range-gate stages and, when a second survives the range gate, the share stage.
struct ArmData {
    n_sel: u64,
    n_act: u64,
    n_sel_pr: u64,
    n_act_pr: u64,
    /// `None` when no second survives the range gate (`n_act` = 0) or a share window of the cell is missing (status 6)
    share: Option<ShareArm>,
}

/// The seconds left armed by the R2 approach-share mask (R3: the range gate's seconds).
struct ShareArm {
    n_arm: u64,
    n_arm_pr: u64,
    /// the first armed second (-1 when none)
    first_arm: i64,
    act_c: Vec<bool>,
    /// `scan::next_armed` of `act_c` (empty when no second is armed)
    nact: Vec<u32>,
}

/// The arming of a cell, built once for every cell of the group that holds the same `ArmKey`: the selector mask AND the range gate (AND the NATR band), then the R2 share mask. Each array is computed by the expressions that the cell
/// computed for itself before (TK-1125 engine speed-up), so the counters and the masks are the same bit for bit.
#[allow(clippy::too_many_arguments)]
fn arm_build(
    plan: &Plan,
    cell: &CellDef,
    pb: &PhaseBase,
    ga: &GroupArrays,
    ctx: &CoinCtx,
    topn: i64,
    arm: Arm,
    sel_slot: &OnceCell<Vec<bool>>,
) -> ArmData {
    let ns1 = pb.y.len();
    let sel_all = sel_slot.get_or_init(|| {
        sel_mask(
            &Selector {
                n: topn,
                k: arm.1,
                w_ms: arm.0 * 60_000,
            },
            pb.w0,
            pb.lo,
            pb.hi,
            ns1,
            &ctx.tk,
            &ctx.rank,
            T0_MS,
        )
    });
    // TK-1125 liquidity ban: the seconds of a coin in a banned block leave the selector's mask BEFORE the range gate, so the funnel identity `sel_s = rg_s + sh_s + arm_s` holds; off (`cb` = 0) the mask is the shared one, untouched
    let banned_sel;
    let sel: &Vec<bool> = if cell.ex.cb == 0 {
        sel_all
    } else {
        banned_sel = ban_sel(sel_all, ctx.ban.as_ref(), cell.ex.cb, pb.w0).0;
        &banned_sel
    };
    let mut act = gate_mask(sel, &pb.r1, &ga.sg, cell.ex.rg);
    // TK-1125 volatility cut-off: the NATR bounds of the cell (nlo / nhi, series nsrc) come after the range gate and refuse their seconds in the gate's counters (`rg_s`, `rg_pr`, `st5_rg`), so that the funnel
    // identity `sel_s = rg_s + sh_s + arm_s` of the book holds for every cell; the seconds the bounds alone refuse = `d_rg_s` of the cell minus `d_rg_s` of the same base without the bounds (the study's reference cell)
    if cell.ex.natr_cut() {
        let natr = if cell.ex.nsrc == 24 {
            &ctx.natr24
        } else {
            &ctx.natr
        };
        let band = natr_band_mask(natr, pb.w0, pb.lo, pb.hi, ns1, cell.ex.nlo, cell.ex.nhi);
        for (a, b) in act.iter_mut().zip(&band) {
            *a = *a && *b;
        }
    }
    let (n_sel, n_act) = (count_true(sel), count_true(&act));
    let smin = pb.s4.smin.as_slice();
    let (n_sel_pr, n_act_pr) = (
        count_true_with_print(sel, smin),
        count_true_with_print(&act, smin),
    );
    let mut d = ArmData {
        n_sel,
        n_act,
        n_sel_pr,
        n_act_pr,
        share: None,
    };
    if n_act == 0 {
        // no second for the rungs: the blow entry still runs over it (a cell without one returned before this is read)
        d.share = Some(ShareArm {
            n_arm: 0,
            n_arm_pr: 0,
            first_arm: -1,
            nact: next_armed(&act),
            act_c: act,
        });
        return d;
    }
    let feat = |k: usize| -> Option<&Burst> {
        let i = *cell.fw.get(k)?;
        let w = *plan.ws.get(i)?;
        Some(
            pb.feats
                .get(i)?
                .get_or_init(|| burst_features(&pb.bb, &pb.y, w)),
        )
    };
    let (Some(fa), Some(fb)) = (feat(1), feat(2)) else {
        return d;
    };
    let act_c: Vec<bool> = if cell.r2 {
        fa.r.iter()
            .zip(&fb.r)
            .zip(&act)
            .map(|((&ra, &rl), &on)| {
                let share = if rl > 0.0 { ra / rl } else { f64::NAN };
                on && share >= cell.th
            })
            .collect()
    } else {
        act
    };
    let n_arm = count_true(&act_c);
    let n_arm_pr = count_true_with_print(&act_c, smin);
    let (first_arm, nact) = if n_arm == 0 {
        (-1, Vec::new())
    } else {
        (
            act_c
                .iter()
                .position(|&a| a)
                .and_then(|s| i64::try_from(s).ok())
                .unwrap_or(-1),
            next_armed(&act_c),
        )
    };
    d.share = Some(ShareArm {
        n_arm,
        n_arm_pr,
        first_arm,
        act_c,
        nact,
    });
    d
}

/// The scan class of a cell (`engine::ScanClass`): what picks the arrays and numbers of its `Scan` among the cells of one group on one window - the arming, the burst window of the rung base, the floor array and the
/// floor, the depth gate and the stop (bit patterns). Two cells with the same class scan every rung identically.
fn scan_class(cell: &CellDef, dfloor: f64) -> ScanClass {
    let floor_ix = match cell.floor {
        Floor::Pct(_) => 1 + u32::try_from(cell.pct_ix).unwrap_or(u32::MAX - 1),
        _ => 0,
    };
    (
        u32::try_from(cell.arm_ix).unwrap_or(u32::MAX),
        u32::try_from(cell.fw[0]).unwrap_or(u32::MAX),
        floor_ix,
        dfloor.to_bits(),
        cell.ex.dmax.to_bits(),
        cell.ex.stop_frac().to_bits(),
    )
}

/// Status 6 of `run_cell`, counted (R4).
fn status6(dr: &mut Drops) -> u8 {
    dr.st6 += 1;
    6
}

/// The status of a cell on a window and phase: 0 ran (the fills are in `out`, sorted by `ie`, netted), 5 no armed second, 6 the arrays disagree. `dr` gets the refusal counters of the call (`drops.rs`): they are plain adds on
/// the branches that exist and change no decision.
#[cfg(test)]
#[allow(clippy::too_many_arguments)]
pub(super) fn run_cell(
    plan: &Plan,
    cell: &CellDef,
    tw: &TapeWin,
    ctx: &CoinCtx,
    dfl: f64,
    pb: &PhaseBase,
    ga: &GroupArrays,
    led: &mut Ledger,
    memo: &mut WalkMemo,
    out: &mut Vec<Fill>,
    dr: &mut Drops,
    first_arm: &mut i64,
) -> u8 {
    run_cell_with(
        plan, cell, tw, ctx, dfl, pb, ga, led, memo, out, dr, first_arm, None,
    )
}

/// `run_cell` that, given `ov`, also keeps what the engine held around the fills (`overlay.rs`: the centre, the armed mask, the scans of the rungs); the fills, the counters and the status are those of `run_cell` bit for bit.
#[allow(clippy::too_many_arguments)]
pub(super) fn run_cell_with(
    plan: &Plan,
    cell: &CellDef,
    tw: &TapeWin,
    ctx: &CoinCtx,
    dfl: f64,
    pb: &PhaseBase,
    ga: &GroupArrays,
    led: &mut Ledger,
    memo: &mut WalkMemo,
    out: &mut Vec<Fill>,
    dr: &mut Drops,
    first_arm: &mut i64,
    ov: Option<&mut OvSink>,
) -> u8 {
    out.clear();
    *first_arm = -1;
    dr.calls += 1;
    let (Some(&(topn, arm)), Some(sel_slot)) =
        (plan.sels.get(cell.sel_ix), pb.sels.get(cell.sel_ix))
    else {
        return status6(dr);
    };
    let Some(arm_slot) = ga.arms.get(cell.arm_ix) else {
        return status6(dr);
    };
    let am = arm_slot.get_or_init(|| arm_build(plan, cell, pb, ga, ctx, topn, arm, sel_slot));
    // F3: the seconds the selector arms and the 1-s range gate refuses; the same seconds restricted to those that hold a print (the only seconds in which an entry could have happened)
    dr.sel_s += am.n_sel;
    dr.rg_s += am.n_sel - am.n_act.min(am.n_sel);
    dr.sel_pr += am.n_sel_pr;
    dr.rg_pr += am.n_sel_pr - am.n_act_pr.min(am.n_sel_pr);
    // the blow entry reads the coin choice alone: a window the rung filters leave empty still runs for it
    let blow = cell.ex.blow;
    if am.n_act == 0 && !blow.on() {
        if am.n_sel == 0 {
            dr.st5_sel += 1;
        } else {
            dr.st5_rg += 1;
        }
        return 5;
    }
    let feat = |k: usize| -> Option<&Burst> {
        let i = *cell.fw.get(k)?;
        let w = *plan.ws.get(i)?;
        Some(
            pb.feats
                .get(i)?
                .get_or_init(|| burst_features(&pb.bb, &pb.y, w)),
        )
    };
    let (Some(rb), Some(fa), Some(fb)) = (feat(0), feat(1), feat(2)) else {
        return status6(dr);
    };
    let Some(sh) = am.share.as_ref() else {
        return status6(dr);
    };
    // TK-1125 fill cap: a cell with `fc` / `fs` needs the window's prints with their $ and aggressor (`TapeWin::fill`); so does a flow MACD (`mq` / `zq`)
    let want_fill = cell.ex.fc != 0 || cell.ex.fs;
    let want_flow = cell.ex.macd.needs_flow();
    if (want_fill || want_flow) && tw.fill.is_none() {
        return status6(dr);
    }
    // F4: the seconds the range gate left and the R2 approach-share mask refuses (R3: none, the share is a gate at the fill)
    dr.sh_s += am.n_act - sh.n_arm.min(am.n_act);
    dr.arm_s += sh.n_arm;
    dr.sh_pr += am.n_act_pr - sh.n_arm_pr.min(am.n_act_pr);
    dr.arm_pr += sh.n_arm_pr;
    if sh.n_arm == 0 && !blow.on() {
        dr.st5_sh += 1;
        return 5;
    }
    // the first armed second of the window (TK-1125: the volatility of the coin when the window arms)
    *first_arm = sh.first_arm;
    let (act_c, nact) = (&sh.act_c, &sh.nact);
    let (dfloor, gs): (f64, &[f64]) = match cell.floor {
        Floor::P15 => (dfl, ga.sg.as_slice()),
        Floor::None => (0.0, ga.sg.as_slice()),
        Floor::Pct(x) => match ga.pct.get(cell.pct_ix) {
            Some(s) => (
                1.0,
                s.get_or_init(|| ga.c.iter().map(|c| x / 100.0 * c).collect())
                    .as_slice(),
            ),
            None => return status6(dr),
        },
    };
    let gx: &[f64] = if cell.ex.taux > 0.0 {
        match ga.k2.get(cell.taux_ix) {
            Some(s) => s
                .get_or_init(|| centre_tau(&pb.y, &ga.sg, 1.0 / cell.ex.taux))
                .as_slice(),
            None => return status6(dr),
        }
    } else {
        ga.c.as_slice()
    };
    let sc = Scan {
        t: &tw.t,
        p: &tw.p,
        w0: pb.w0,
        lat: LAT,
        tick: tw.tick,
        gy: &pb.y,
        gc: &ga.c,
        gx,
        gs,
        lbase: [&rb.low, &rb.high],
        lunit: [&rb.v, &rb.v],
        dfloor,
        dmaxv: cell.ex.dmax,
        ihs: cell.ex.stop_frac(),
        act: act_c,
        nact,
        send: &pb.s4.send,
        smin: &pb.s4.smin,
        smax: &pb.s4.smax,
        cands: None,
        fill: match (&tw.fill, want_fill) {
            (Some(f), true) => Some(FillView {
                v: &f.v,
                bm: &f.bm,
                cap: f64::from(cell.ex.fc) / 100.0,
                lot_usd: LOT_USD,
            }),
            _ => None,
        },
        flow: tw
            .fill
            .as_ref()
            .filter(|_| want_flow)
            .map(|f| (f.v.as_slice(), f.bm.as_slice())),
    };
    let prm = Params {
        share_min: cell.share_min,
        r10: &fa.r,
        r60: &fb.r,
        cap_n: cell.cap_n,
        cap_mode: cell.cap_mode,
        reentry: cell.reentry,
        lad: &cell.lad,
        macd: cell.ex.macd,
    };
    if !sc.lens_match() {
        return status6(dr);
    }
    let mut segs: Vec<Seg> = Vec::new();
    let mut ents = ga.ents.borrow_mut();
    let ents = Some((&mut *ents, scan_class(cell, dfloor)));
    led.keep = cell.ex.keep;
    if blow.on() && blow.alone {
        out.clear();
        led.parts.clear();
    } else if ov.is_some() || plan.keeping {
        gen_counted_traced_memo(
            &sc,
            tw.i0,
            tw.i1,
            &prm,
            led,
            out,
            Some(memo),
            dr,
            &mut segs,
            ents,
        );
    } else {
        gen_counted_memo(&sc, tw.i0, tw.i1, &prm, led, out, Some(memo), dr, ents);
    }
    // `kd`: the order messages over the engine's own scans of the rungs
    if plan.keeping {
        let late = led.keep.late_arrays(&sc);
        let late_sc = late.as_ref().map(|a| led.keep.late_scan(&sc, a));
        led.keep.window_messages(
            late_sc.as_ref().unwrap_or(&sc),
            prm.lad,
            &segs,
            tw.i1,
            &mut led.keep_buf,
        );
    }
    if blow.on() {
        let sel = Selector {
            n: topn,
            k: arm.1,
            w_ms: arm.0 * 60_000,
        };
        // the selector at the second of the print, as the rungs' arming reads it (without the range gate and the share gate: they filter rungs, not coins)
        let armed = |t: i64| {
            let us = sc.w0 + sec_of(t, LAT, sc.w0) * STEP;
            sel.armed_at(us, &ctx.tk, &ctx.rank, T0_MS)
        };
        gen_blow(
            &sc,
            tw.i0,
            tw.i1,
            &prm,
            &blow,
            &armed,
            led,
            out,
            Some(memo),
            dr,
        );
    }
    out.sort_by_key(|f| f.ie); // stable, as the Python's `argsort(kind="stable")`
                               // the exits tied to the risk are stop or target and their own breaks: no opposite fill nets a position out
    if !cell.ex.macd.rr.on() {
        net_sets(&tw.t, &tw.p, LAT, out, &blow, Some(&tw.mm));
    }
    if blow.on() && blow.bx == 1 {
        crossed_entry_fee(out, led.blow_orders());
    }
    // a pass with event bars: every lot of every cell (the base and the controls beside) gets its time in a loss, after the exits are final
    if plan.cells.iter().any(|c| c.ex.macd.ev.on()) {
        for f in out.iter_mut() {
            f.shape.loss_ms = loss_ms(&tw.t, &tw.p, f.ie, f.sd, f.p_in, f.t_in, f.t_out);
        }
    }
    if let Some(o) = ov {
        o.capture(&sc, &cell.lad, &segs, out, tw.i1);
    }
    0
}

/// What one coin accumulates for one (cell, phase).
#[derive(Default)]
pub(super) struct CoinCp {
    pub(super) pos: Vec<PosRec>,
    ev: Vec<u64>,
    pub(super) agg: Vec<LotAgg>,
    /// the same positions with their volatility (only when `positions.tsv` is asked for)
    pub(super) nat: Vec<PosNat>,
    /// every window run through the cell, with the coin's volatility at its first armed second (only when asked for: `windows-nat.tsv`)
    pub(super) wnat: Vec<WinNat>,
    /// `--marks` only: the marks of every lot of the coin (the portfolio series is their sum), the adverse excursion of every position, the lots closed by the end of the tape
    track: bool,
    mk: Vec<MarkRun>,
    pm: Vec<PosMae>,
    el: Vec<EndLot>,
    /// `--marks`: the number of the coin's current position (1 = the first position of the coin in this (cell, phase)) and, per lot `account` has taken, the position it belongs to
    pseq: u32,
    lot_pos: Vec<u32>,
    /// `--dump-fills` only: the lots as walked (`write_dump`)
    dump: bool,
    fd: Vec<DumpLot>,
    parts: Vec<DumpPart>,
    /// `--dump-fills` of a blow cell: its orders (`blow-orders.tsv`)
    pub(super) bo: Vec<DumpBlow>,
    /// `--dump-fills` only: the overlays of the window runs (`overlay.rs`)
    ov: Vec<WinOv>,
    /// `--dump-bars` only: the MACD series around the positions (`barsdump.rs`)
    fb: Vec<BarsPart>,
    /// `--lot-drop-file` only: the lots taken out of this coin's walks of the (cell, phase) (entry before the end of the blocks) and their stored net, $
    drop_n: u64,
    drop_usd: f64,
    /// runs with a `kd` cell only: what the key did (`keep.tsv`, `msg-peaks.tsv`, `first-lots.tsv`)
    keep: KeepCoin,
}

/// `--dump-fills`: one lot with the key of its position `(job, coin, pos)`; `job` = the index of the calendar block of the coin job, `pos` = the number `account` gave the position inside the coin job, `win_d` = the start of the window it was walked in.
#[derive(Clone, Copy, Debug)]
pub(super) struct DumpLot {
    pub(super) coin: u16,
    pub(super) job: usize,
    pub(super) pos: u32,
    pub(super) win_d: i64,
    pub(super) f: Fill,
    /// a lot of a `bs=f` cell: `touches` of its fill
    pub(super) touch: Option<[i64; 4]>,
}

/// How long after the fill `touches` looks (ours).
const TOUCH_MS: i64 = 3_600_000;

/// The first times of -1, +1, +2 and +3 % from the fill price, in the lot's favour = plus, at the prints after the fill and within `TOUCH_MS` of it (0 = not there). The lot's own exit does not end the look: the columns say which
/// level came first under any target.
pub(super) fn touches(t: &[i64], p: &[f64], f: &Fill) -> [i64; 4] {
    const LEVELS: [f64; 4] = [-0.01, 0.01, 0.02, 0.03];
    let mut at = [0i64; 4];
    let end = f.t_in.saturating_add(TOUCH_MS);
    for (&tk, &pk) in t.iter().zip(p).skip(f.ie + 1) {
        if tk > end || at.iter().all(|&x| x != 0) {
            break;
        }
        // the move from the fill in the lot's favour, with a hair of slack for the price's last bit
        let gain = f.sd * (pk / f.p_in - 1.0);
        for (x, &l) in at.iter_mut().zip(&LEVELS) {
            let hit = if l < 0.0 {
                gain <= l + 1e-9
            } else {
                gain >= l - 1e-9
            };
            if *x == 0 && hit {
                *x = tk;
            }
        }
    }
    at
}

/// `--dump-fills`: one part of a lot that left in more than one, with the key of its window (the lot's own key inside it: `LotPart`).
#[derive(Clone, Copy, Debug)]
pub(super) struct DumpPart {
    coin: u16,
    job: usize,
    win_d: i64,
    p: LotPart,
}

impl DumpPart {
    fn key(&self) -> (usize, u16, i64, usize, usize, bool) {
        (
            self.job,
            self.coin,
            self.win_d,
            self.p.ie,
            self.p.rung,
            self.p.long,
        )
    }
}

/// `--dump-fills` of a blow cell: one order, filled or not, with its coin job and the ladder of the same base at the second of the blow.
#[derive(Clone, Copy, Debug)]
pub(super) struct DumpBlow {
    pub(super) coin: u16,
    pub(super) job: usize,
    pub(super) o: BlowOrder,
    pub(super) lad: LadAt,
}

/// The cell's ladder at the second of a blow, whatever `ba` is: armed or not, the centre, the price of the nearest rung on the blow's side and the first filter that takes that rung out (`none` = it stood). `re-entry` is read only
/// when the ladder runs beside the blow (`ba=0`); the volatility bounds and the ban are refused for blow cells.
#[derive(Clone, Copy, Debug)]
pub(super) struct LadAt {
    pub(super) armed: bool,
    pub(super) centre: f64,
    pub(super) price: f64,
    pub(super) out: &'static str,
}

/// `LadAt` of the order `o`; `ladder` = the window's lots (the blow's are passed over). NaN and `other` when the window has no such arrays.
#[allow(clippy::too_many_arguments)]
fn ladder_at(
    cell: &CellDef,
    pb: &PhaseBase,
    ga: &GroupArrays,
    tick: f64,
    dfl: f64,
    o: &BlowOrder,
    ladder: &[Fill],
) -> LadAt {
    // the side of the blow (+1 = a fall): the ladder's rungs on it are the ones against the move
    let sd = if cell.ex.blow.follows() { -o.sd } else { o.sd };
    let none = LadAt {
        armed: false,
        centre: f64::NAN,
        price: f64::NAN,
        out: "other",
    };
    let feat = |k: usize| cell.fw.get(k).and_then(|&i| pb.feats.get(i)?.get());
    let s = usize::try_from(sec_of(o.t_blow, LAT, pb.w0).max(0))
        .unwrap_or(0)
        .min(pb.y.len().saturating_sub(1));
    let (Some(rb), Some(&sel), Some(&c), Some(&sg)) = (
        feat(0),
        pb.sels
            .get(cell.sel_ix)
            .and_then(|x| x.get())
            .and_then(|v| v.get(s)),
        ga.c.get(s),
        ga.sg.get(s),
    ) else {
        return none;
    };
    let armed = ga
        .arms
        .get(cell.arm_ix)
        .and_then(|a| a.get())
        .and_then(|a| a.share.as_ref())
        .and_then(|sh| sh.act_c.get(s).copied())
        .unwrap_or(false);
    let d = cell.lad.iter().copied().fold(f64::INFINITY, f64::min);
    let rung = cell.lad.iter().position(|&x| x <= d).unwrap_or(0);
    let base = if sd > 0.0 { &rb.low } else { &rb.high };
    let price = match (base.get(s), rb.v.get(s)) {
        (Some(&b), Some(&u)) => {
            let raw = b - sd * d * u;
            if sd > 0.0 {
                floor_f(raw / tick + 1e-9) * tick
            } else {
                ceil_f(raw / tick - 1e-9) * tick
            }
        }
        _ => f64::NAN,
    };
    let share = match (
        feat(1).and_then(|f| f.r.get(s)),
        feat(2).and_then(|f| f.r.get(s)),
    ) {
        (Some(&a), Some(&l)) if l > 0.0 => a / l,
        _ => f64::NAN,
    };
    let held = ladder.iter().any(|f| {
        f.rung == rung
            && f.sd * sd > 0.0
            && f.t_in <= o.t_blow
            && (o.t_blow < f.t_out || !cell.reentry)
    });
    let in_range = !sg.is_nan() && pb.r1.get(s).is_some_and(|&r| r >= cell.ex.rg * sg);
    let out = if !sel {
        "selector"
    } else if !in_range {
        "range gate"
    } else if !armed {
        "share mask"
    } else if cell.share_min > 0.0 && share < cell.share_min {
        "share gate"
    } else if matches!(cell.floor, Floor::P15) && sd * (c - price) < dfl * sg {
        "floor"
    } else if held {
        "re-entry"
    } else {
        "none"
    };
    LadAt {
        armed,
        centre: c,
        price,
        out,
    }
}

/// One window run through one (cell, phase): the coin's NATR (% of the price, 3 h and 24 h) at the window's first armed second, the armed seconds and the fills (TK-1125 label: the share of armed windows by absolute NATR bin).
#[derive(Clone, Copy, Debug)]
pub(super) struct WinNat {
    pub(super) bi: usize,
    pub(super) coin: u16,
    pub(super) d: i64,
    pub(super) wend: i64,
    pub(super) status: u8,
    pub(super) n_arm: u64,
    pub(super) n3: f64,
    pub(super) n24: f64,
    pub(super) n_fills: usize,
}

/// `--marks`: the adverse excursion of one position: the engine's own `mae` per lot (bps of the entry price, <= 0, the worst print before its exit), the mean over the lots of the position (equal lots) and the worst lot.
#[derive(Clone, Copy, Debug)]
pub(super) struct PosMae {
    pub(super) t_close: i64,
    pub(super) coin: u16,
    pub(super) lots: u32,
    pub(super) usd: f64,
    pub(super) mae_mean_bps: f64,
    pub(super) mae_worst_bps: f64,
}

/// `--marks`: a lot closed by the end of the tape slice (`how` 3), not by the strategy.
#[derive(Clone, Copy, Debug)]
pub(super) struct EndLot {
    pub(super) coin: u16,
    pub(super) t_in: i64,
    pub(super) t_out: i64,
    pub(super) net_bps: f64,
}

impl CoinCp {
    fn push_mae(&mut self, t_close: i64, usd: f64, coin: u16, pm: (u32, f64, f64)) {
        if self.track && pm.0 > 0 {
            self.pm.push(PosMae {
                t_close,
                coin,
                lots: pm.0,
                usd,
                mae_mean_bps: pm.1 / f64::from(pm.0),
                mae_worst_bps: pm.2,
            });
        }
    }
}

/// The windows of a coin that overlap another window of the same coin (the windows are sorted by `D`).
pub(super) fn overlap_flags(wins: &[Win]) -> Vec<bool> {
    let mut flags = vec![false; wins.len()];
    let mut max_end = i64::MIN;
    for (i, w) in wins.iter().enumerate() {
        if max_end > w.d {
            if let Some(f) = flags.get_mut(i) {
                *f = true;
            }
        }
        max_end = max_end.max(w.wend);
        if let Some(nx) = wins.get(i + 1) {
            if nx.d < w.wend {
                if let Some(f) = flags.get_mut(i) {
                    *f = true;
                }
            }
        }
    }
    flags
}

#[derive(Default, Clone)]
pub(super) struct JobStats {
    decode: f64,
    tape_arrays: f64,
    filter: f64,
    cell: f64,
    cell_r3: f64,
    cell_r2: f64,
    n_r3: u64,
    n_r2: u64,
    n_ran: u64,
    /// windows by status of the ladder cells: 0 ran, 1 tape missing, 2 tape short, 4 no floor and every cell reads it (the whole window skipped)
    pub(super) wins: [u64; 5],
    /// windows whose coin floor is unknown (`dfl` = nan) / of them the (cell, phase) calls that were skipped because the cell reads the floor (`Floor::P15`); a cell with `Floor::None` or `Floor::Pct` runs the window
    pub(super) wins_floor_nan: u64,
    pub(super) cell_floor_skips: u64,
    /// windows the ladder cells skip (under 1000 prints, or the tail past the block's last day) that the cells without a ladder ran
    pub(super) wins_free_only: u64,
    /// status-1 windows that end after the last readable day of the tape (dropped by the engine's own rule) / inside it (a hole: an error)
    edge: u64,
    holes: Vec<String>,
}

impl JobStats {
    fn add(&mut self, o: &JobStats) {
        self.decode += o.decode;
        self.tape_arrays += o.tape_arrays;
        self.filter += o.filter;
        self.cell += o.cell;
        self.cell_r3 += o.cell_r3;
        self.cell_r2 += o.cell_r2;
        self.n_r3 += o.n_r3;
        self.n_r2 += o.n_r2;
        self.n_ran += o.n_ran;
        for (a, b) in self.wins.iter_mut().zip(&o.wins) {
            *a += b;
        }
        self.edge += o.edge;
        self.wins_floor_nan += o.wins_floor_nan;
        self.cell_floor_skips += o.cell_floor_skips;
        self.wins_free_only += o.wins_free_only;
        self.holes.extend(o.holes.iter().cloned());
    }
}

/// The position and the lots of one window's fills (sorted by `ie`, netted) into the coin's accumulators of one (cell, phase). The positions follow `fastcmp::episodes` (the `onepos` walker's rule): an open lot = an exit print at or
/// after the next fill's print; a same-side fill adds a lot, an opposite fill reduces the position by its oldest lot and belongs to it; a fill that finds no open lot starts a position.
#[allow(clippy::too_many_arguments)]
pub(super) fn account(
    cp: &mut CoinCp,
    fills: &[Fill],
    win: &Win,
    coin: u16,
    overlapped: bool,
    ms1: i64,
    blocks: &[Block],
    open: &mut Vec<usize>,
    nat: Option<&NatIn>,
) {
    open.clear();
    let mut side = 0.0f64;
    let mut cur: Option<(i64, f64)> = None;
    let mut cur_nat: Option<PosNat> = None;
    // `--marks`: lots, sum of the lots' `mae`, the worst `mae` of the open position
    let mut pm = (0u32, 0.0f64, 0.0f64);
    for f in fills.iter().filter(|f| f.t_in < ms1) {
        let tied = open.iter().filter(|&&kx| kx == f.ie).count();
        open.retain(|&kx| kx >= f.ie);
        if open.is_empty() {
            if let Some((t_close, usd)) = cur.take() {
                cp.pos.push(PosRec { t_close, usd, coin });
                if let Some(mut n) = cur_nat.take() {
                    n.t_close = t_close;
                    n.usd = usd;
                    cp.nat.push(n);
                }
                cp.push_mae(t_close, usd, coin, pm);
            }
            pm = (0, 0.0, 0.0);
            side = f.sd;
            cur = Some((i64::MIN, 0.0));
            cur_nat = nat.map(|x| x.at(f, coin));
            open.push(f.kx);
            if cp.track {
                cp.pseq += 1;
            }
        } else if f.sd.to_bits() == side.to_bits() {
            open.push(f.kx);
        } else {
            open.remove(0);
        }
        let usd = if f.net.is_finite() {
            f.net * LOT_USD * f.w * 1e-4
        } else {
            0.0
        };
        if let Some(c) = cur.as_mut() {
            c.0 = c.0.max(f.t_out);
            c.1 += usd;
        }
        if cp.track {
            cp.lot_pos.push(cp.pseq);
            let m = if f.mae.is_finite() { f.mae } else { 0.0 };
            pm = (pm.0 + 1, pm.1 + m, pm.2.min(m));
            if f.how == 3 {
                cp.el.push(EndLot {
                    coin,
                    t_in: f.t_in,
                    t_out: f.t_out,
                    net_bps: f.net,
                });
            }
        }
        let h_in = mix(
            mix(
                mix(u64::from(coin), u64::try_from(win.d).unwrap_or(0)),
                mix(
                    u64::try_from(win.src).unwrap_or(0),
                    u64::try_from(f.ie).unwrap_or(0),
                ),
            ),
            mix(
                f.sd.to_bits(),
                mix(f.level.to_bits(), u64::try_from(f.rung).unwrap_or(0)),
            ),
        );
        let h_all = mix(
            h_in,
            mix(
                u64::try_from(f.t_out).unwrap_or(0),
                mix(u64::from(f.how), f.net.to_bits()),
            ),
        );
        if let Some(k) = block_of(blocks, f.t_out) {
            if let Some(a) = cp.agg.get_mut(k) {
                a.n += 1;
                a.sum_net += usd;
                if f.how == 3 {
                    a.n_end += 1;
                    a.end_net += usd;
                }
                if f.how == 21 {
                    a.n_net += 1;
                    a.netted_net += usd;
                }
                if overlapped {
                    a.n_ov += 1;
                }
                a.n_tie += u64::try_from(tied).unwrap_or(0);
                a.fp_in = a.fp_in.wrapping_add(h_in);
                a.fp_all = a.fp_all.wrapping_add(h_all);
            }
        }
        if f.t_out > f.t_in {
            cp.ev.push(pack_ev(f.t_in, true));
            cp.ev.push(pack_ev(f.t_out, false));
        }
    }
    if let Some((t_close, usd)) = cur.take() {
        cp.pos.push(PosRec { t_close, usd, coin });
        if let Some(mut n) = cur_nat.take() {
            n.t_close = t_close;
            n.usd = usd;
            cp.nat.push(n);
        }
        cp.push_mae(t_close, usd, coin, pm);
    }
}

pub(super) struct JobCtx<'a> {
    pub(super) plan: &'a Plan,
    pub(super) root: &'a Path,
    pub(super) phases: &'a [i64],
    pub(super) blocks: &'a [Block],
    pub(super) ms1: i64,
    /// the index of the context's own block in `blocks`: the refusal counters of its windows belong to it (the lots belong to the block of their exit)
    pub(super) bi: usize,
    /// keep the volatility of every position's first fill (`positions.tsv`)
    pub(super) dump_pos: bool,
    /// `--marks`: the origin of the portfolio series in ms (the first block's start); `None` = no marks
    pub(super) marks_ms0: Option<i64>,
    /// `--dump-fills`: every lot of the coin job is also kept as a `DumpLot`
    pub(super) dump: bool,
    /// `--dump-fills` without `--no-overlays`: the overlay stretches of the window runs are kept
    pub(super) overlays: bool,
    /// `--dump-bars`: the MACD series around every position of the coin job is kept (`BarsPart`)
    pub(super) dump_bars: bool,
    /// the last readable day (an epoch day) of the block's coin jobs; `None` = the process-wide one (`last_readable_day`)
    pub(super) last_day: Option<i64>,
    /// the last readable day of the run's last block: a cell that reads no ladder reads a window's tail up to it, so its lots do not hang on where its block ends
    pub(super) run_last: Option<i64>,
    /// `--lot-drop-file`: the lots that are out of every cell (S-part); `None` = no filter
    pub(super) lot_drop: Option<&'a LotDrop>,
    /// `ma=a` / `ma=b`: the mark rows; `None` = no cell reads them
    pub(super) mark_rows: Option<&'a MarkRows>,
}

/// A blow cell with `ba=1`: the blow entry alone, nothing of the ladder.
fn reads_no_ladder(cell: &CellDef) -> bool {
    cell.ex.blow.on() && cell.ex.blow.alone
}

pub(super) fn run_coin_job(jc: &JobCtx, ctx: &CoinCtx, coin: u16) -> (Vec<CoinCp>, JobStats) {
    let plan = jc.plan;
    let need_fill = plan
        .cells
        .iter()
        .any(|c| c.ex.fc != 0 || c.ex.fs || c.ex.macd.needs_flow());
    let nph = jc.phases.len();
    let ncp = plan.cells.len() * nph;
    let mut cps: Vec<CoinCp> = (0..ncp)
        .map(|_| CoinCp {
            pos: Vec::new(),
            ev: Vec::new(),
            agg: vec![LotAgg::default(); jc.blocks.len()],
            nat: Vec::new(),
            wnat: Vec::new(),
            track: jc.marks_ms0.is_some(),
            mk: Vec::new(),
            pm: Vec::new(),
            el: Vec::new(),
            pseq: 0,
            lot_pos: Vec::new(),
            dump: jc.dump && jc.marks_ms0.is_some(),
            fd: Vec::new(),
            parts: Vec::new(),
            bo: Vec::new(),
            ov: Vec::new(),
            fb: Vec::new(),
            drop_n: 0,
            drop_usd: 0.0,
            keep: KeepCoin::default(),
        })
        .collect();
    let mut leds: Vec<Ledger> = (0..ncp).map(|_| Ledger::lazy()).collect();
    if let Some(rows) = jc.mark_rows.and_then(|m| m.get(&ctx.sym)) {
        for led in &mut leds {
            led.marks = Some(Arc::clone(rows));
        }
    }
    if let Some(list) = crate::wickentry::crossed::of(&ctx.sym) {
        for led in &mut leds {
            led.crossed = Some(Arc::clone(&list));
        }
    }
    let mut tape = match jc.last_day {
        Some(d) => CoinTape::with_last_day(jc.root, &ctx.sym, d),
        None => CoinTape::new(jc.root, &ctx.sym),
    };
    let mut st = JobStats::default();
    let ov = overlap_flags(&ctx.wins);
    let mut fills: Vec<Fill> = Vec::new();
    // `ck`: the coin's prints from `HIST_MS` before a window on, rolled forward; only when a cell of the pass has event bars
    let want_ev = plan.cells.iter().any(|c| c.ex.macd.ev.on());
    let mut hist = Arc::new(EventHist::default());
    // the entry memo of the last group, emptied: its table serves the next group (`EntryMemo::reset`)
    let mut ents_pool = EntryMemo::new();
    let mut open: Vec<usize> = Vec::new();
    let last_day = jc.last_day.unwrap_or_else(last_readable_day);
    // a cell that reads no ladder has no minimum of prints and no block's end: whether a lot exists does not hang on the prints after the blow (PS-1510 C); the ladder cells of the pass skip such a window as before
    let any_free = plan.cells.iter().any(reads_no_ladder);
    let mut long_tape = jc
        .run_last
        .filter(|&r| any_free && r > last_day)
        .map(|r| CoinTape::with_last_day(jc.root, &ctx.sym, r));
    // a window with no coin floor (`dfl` = nan) is skipped only by the cells that read the floor (R4: counted, printed in run.json); every cell reads it -> the window is skipped whole, as before
    let all_read_floor = plan.cells.iter().all(|c| matches!(c.floor, Floor::P15));
    for (wi, w) in ctx.wins.iter().enumerate() {
        let no_floor = w.dfl.is_nan();
        if no_floor {
            st.wins_floor_nan += 1;
            if all_read_floor {
                st.wins[4] += 1;
                st.cell_floor_skips += u64::try_from(ncp).unwrap_or(0);
                continue;
            }
        }
        let t0 = Instant::now();
        let b = w.wend + timeout_ms() + 60_000;
        // TK-1125 fill cap: the prints' $ and aggressor are loaded beside the tape only when a cell of the pass has the fill rules (`fc` / `fs`); the slice is the same bit for bit
        let read = |tape: &mut CoinTape| {
            if need_fill {
                let (sl, v, bm) = tape.slice_usd_bm(w.d - WARM, b, w.d);
                (sl, Some(FillTape { v, bm }))
            } else {
                (tape.slice(w.d - WARM, b, w.d), None)
            }
        };
        let (mut sl, mut fill) = read(&mut tape);
        // the tail runs past the block's last readable day: the engine's own rule drops the window
        let cut = !sl.ok && (b - 1).div_euclid(DAY_MS) > last_day;
        let short = !sl.ok || sl.t.len() < 1000;
        if short {
            if sl.ok {
                st.wins[2] += 1;
            } else {
                st.wins[1] += 1;
                if cut {
                    st.edge += 1;
                } else if st.holes.len() < 8 {
                    st.holes
                        .push(format!("{} D={} wend={}", ctx.sym, w.d, w.wend));
                }
            }
        }
        let mut past_block = false;
        if let Some(long) = long_tape.as_mut().filter(|_| cut) {
            (sl, fill) = read(long);
            past_block = true;
        }
        st.decode += t0.elapsed().as_secs_f64();
        if short {
            if !(any_free && sl.ok) {
                continue;
            }
            st.wins_free_only += 1;
        } else {
            st.wins[0] += 1;
        }
        let p: Vec<f64> = sl.pe8.iter().map(|&x| f64_from_i64(x) / 1e8).collect();
        let i0 = sl.t.partition_point(|&x| x < w.d);
        let i1 = sl.t.partition_point(|&x| x <= w.wend);
        let tick = tick_on(ctx.ticks.as_ref(), w.d)
            .unwrap_or_else(|| tick_of(sl.pe8.get(i0..).unwrap_or(&[])));
        let tw = TapeWin {
            t: sl.t,
            p,
            i0,
            i1,
            tick,
            mm: Default::default(),
            fill,
        };
        let ev_off = if want_ev {
            let t_h = Instant::now();
            let h = Arc::make_mut(&mut hist);
            h.advance(
                long_tape
                    .as_mut()
                    .filter(|_| past_block)
                    .unwrap_or(&mut tape),
                w.d - WARM - HIST_MS,
                w.wend + timeout_ms() + 60_000,
            );
            st.decode += t_h.elapsed().as_secs_f64();
            tw.t.first()
                .map_or(0, |&first| h.t.partition_point(|&x| x < first))
        } else {
            0
        };
        let overlapped = ov.get(wi).copied().unwrap_or(false);
        // `--marks`: the 1-s closes of this window's tape slice, once for every cell and phase
        let closes: Option<(Closes, Extremes)> = jc.marks_ms0.map(|ms0| {
            let cl = Closes::of(&tw.t, &tw.p, ms0);
            let ex = Extremes::of(&tw.t, &tw.p, ms0, &cl);
            (cl, ex)
        });
        // the tape index of the window: the bins every phase of the window reads (built once, not once per phase)
        let t_ix = Instant::now();
        let tape_ix = TapeIndex::build(&tw.t, &tw.p, (w.d - WARM).div_euclid(STEP) * STEP, LAT);
        st.tape_arrays += t_ix.elapsed().as_secs_f64();
        for (pi, &ph) in jc.phases.iter().enumerate() {
            let t_a = Instant::now();
            let Some(pb) = phase_base_with(&tw, w.d, w.wend, ph, plan, Some(&tape_ix)) else {
                continue;
            };
            st.tape_arrays += t_a.elapsed().as_secs_f64();
            for g in &plan.groups {
                let t_f = Instant::now();
                let (_, c, sg) = filter_from_y_fp(pb.y.clone(), pb.first, &g.fp);
                st.filter += t_f.elapsed().as_secs_f64();
                let ga = GroupArrays::with_memo(c, sg, g, std::mem::take(&mut ents_pool));
                let mut memos: Vec<WalkMemo> = (0..g.n_taux).map(|_| WalkMemo::new()).collect();
                if want_ev {
                    for m in &mut memos {
                        m.set_events(EventMemo::new(Arc::clone(&hist), ev_off));
                    }
                }
                for &ci in &g.cells {
                    let Some(cell) = plan.cells.get(ci) else {
                        continue;
                    };
                    if no_floor && matches!(cell.floor, Floor::P15) {
                        st.cell_floor_skips += 1;
                        continue;
                    }
                    if short && !reads_no_ladder(cell) {
                        continue;
                    }
                    let cpi = ci * nph + pi;
                    let (Some(led), Some(memo)) = (leds.get_mut(cpi), memos.get_mut(cell.taux_ix))
                    else {
                        continue;
                    };
                    let t_c = Instant::now();
                    let mut dr = Drops::default();
                    let mut first_arm = -1i64;
                    let mut sink = (jc.dump && jc.overlays && jc.marks_ms0.is_some())
                        .then(|| OvSink::new(jc.bi, coin, w.d, jc.ms1));
                    let status = run_cell_with(
                        plan,
                        cell,
                        &tw,
                        ctx,
                        w.dfl,
                        &pb,
                        &ga,
                        led,
                        memo,
                        &mut fills,
                        &mut dr,
                        &mut first_arm,
                        sink.as_mut(),
                    );
                    let dt = t_c.elapsed().as_secs_f64();
                    st.cell += dt;
                    if cell.r2 {
                        st.cell_r2 += dt;
                        st.n_r2 += 1;
                    } else {
                        st.cell_r3 += dt;
                        st.n_r3 += 1;
                    }
                    if let Some(a) = cps.get_mut(cpi).and_then(|cp| cp.agg.get_mut(jc.bi)) {
                        a.drops.add(&dr);
                    }
                    if plan.keeping {
                        if let Some(cp) = cps.get_mut(cpi) {
                            cp.keep
                                .window(coin, w.d, &fills, &mut led.keep, &mut led.keep_buf);
                        }
                    }
                    // the blow's orders of this window (`led` keeps the last window's only; status 0 = it ran)
                    if status == 0 && cell.ex.blow.on() {
                        if let Some(cp) = cps.get_mut(cpi).filter(|cp| cp.dump) {
                            let orders = led.blow_orders().iter().filter(|o| o.t_blow < jc.ms1);
                            cp.bo.extend(orders.map(|o| DumpBlow {
                                coin,
                                job: jc.bi,
                                o: *o,
                                lad: ladder_at(cell, &pb, &ga, tw.tick, w.dfl, o, &fills),
                            }));
                        }
                    }
                    if jc.dump_pos && (status == 0 || status == 5) {
                        if let Some(cp) = cps.get_mut(cpi) {
                            let (n3, n24) = if first_arm >= 0 {
                                (
                                    natr_at(&ctx.natr, pb.w0, first_arm) * 100.0,
                                    natr_at(&ctx.natr24, pb.w0, first_arm) * 100.0,
                                )
                            } else {
                                (f64::NAN, f64::NAN)
                            };
                            cp.wnat.push(WinNat {
                                bi: jc.bi,
                                coin,
                                d: w.d,
                                wend: w.wend,
                                status,
                                n_arm: dr.arm_s,
                                n3,
                                n24,
                                n_fills: fills.len(),
                            });
                        }
                    }
                    if status == 0 {
                        st.n_ran += 1;
                        if let Some(cp) = cps.get_mut(cpi) {
                            let nat_in = jc.dump_pos.then_some(NatIn {
                                n3: &ctx.natr,
                                n24: &ctx.natr24,
                                rank: &ctx.rank,
                                w0: pb.w0,
                            });
                            let lot0 = cp.lot_pos.len();
                            if let Some(ld) = jc.lot_drop {
                                let (n, usd) = ld.take_out(coin, &mut fills, jc.ms1, lot_usd);
                                cp.drop_n += n;
                                cp.drop_usd += usd;
                            }
                            account(
                                cp,
                                &fills,
                                w,
                                coin,
                                overlapped,
                                jc.ms1,
                                jc.blocks,
                                &mut open,
                                nat_in.as_ref(),
                            );
                            if let (Some((cl, ex)), Some(ms0)) = (closes.as_ref(), jc.marks_ms0) {
                                let lot_pos = cp.lot_pos.get(lot0..).unwrap_or_default().to_vec();
                                for (f, &pos) in
                                    fills.iter().filter(|f| f.t_in < jc.ms1).zip(&lot_pos)
                                {
                                    let mut m = MarkRun::of(
                                        cl,
                                        ex,
                                        coin,
                                        &MarkFill {
                                            s_in: (f.t_in - ms0).div_euclid(1000),
                                            s_out: (f.t_out - ms0).div_euclid(1000),
                                            sd: f.sd,
                                            pin: f.p_in,
                                            net_bps: if f.net.is_finite() { f.net } else { 0.0 },
                                            w: f.w,
                                        },
                                    );
                                    m.pos = pos;
                                    m.blk = jc.bi;
                                    cp.mk.push(m);
                                    if cp.dump {
                                        cp.fd.push(DumpLot {
                                            coin,
                                            job: jc.bi,
                                            pos,
                                            win_d: w.d,
                                            f: *f,
                                            touch: cell
                                                .ex
                                                .blow
                                                .follows()
                                                .then(|| touches(&tw.t, &tw.p, f)),
                                        });
                                        // a netted lot left whole at the opposite fill: its earlier parts are not its row's
                                        if f.how != HOW_NET {
                                            let own = led.parts.iter().filter(|p| {
                                                (p.ie, p.rung, p.long) == (f.ie, f.rung, f.sd > 0.0)
                                            });
                                            cp.parts.extend(own.map(|p| DumpPart {
                                                coin,
                                                job: jc.bi,
                                                win_d: w.d,
                                                p: *p,
                                            }));
                                        }
                                    }
                                }
                                if cp.dump && jc.dump_bars {
                                    let lots =
                                        fills.iter().filter(|f| f.t_in < jc.ms1).zip(&lot_pos);
                                    for part in
                                        bars_parts(lots, &tw, &cell.ex.macd, (jc.bi, coin, w.d))
                                    {
                                        cp.fb.push(part);
                                    }
                                }
                                cp.lot_pos.truncate(lot0);
                            }
                            if let Some(mut k) = sink.take() {
                                cp.ov.append(&mut k.parts);
                            }
                        }
                    }
                }
                ents_pool = ga.into_memo();
                ents_pool.reset();
            }
        }
    }
    (cps, st)
}

/// What the run holds for one (cell, phase).
#[derive(Default)]
pub(super) struct CpData {
    pub(super) pos: Vec<PosRec>,
    nat: Vec<PosNat>,
    wnat: Vec<WinNat>,
    ev: Vec<u64>,
    agg: Vec<LotAgg>,
    /// per block: the most lots of ONE coin at one instant and the coin (the lowest id among equals; ids follow the names)
    max_lots: Vec<(i64, u16)>,
    /// `--marks` only
    pub(super) mk: Vec<MarkRun>,
    pm: Vec<PosMae>,
    el: Vec<EndLot>,
    /// `--marks` only: the margin label of the cell-part (`margin::label`), set by `marks_of`
    pub(super) mg: MarginOut,
    /// `--marks` only: the risk metrics of the cell-part (`risk::label`), set by `marks_of`
    pub(super) rk: RiskOut,
    /// `--dump-fills` only
    pub(super) fd: Vec<DumpLot>,
    /// `--dump-fills` only: the parts of the lots of `fd` that left in more than one
    pub(super) parts: Vec<DumpPart>,
    /// `--dump-fills` of a blow cell: its orders
    pub(super) bo: Vec<DumpBlow>,
    /// `--dump-fills` only: the overlays of the window runs
    pub(super) ov: Vec<WinOv>,
    /// `--dump-bars` only: the MACD series around the positions
    pub(super) fb: Vec<BarsPart>,
    /// `--lot-drop-file` only: the lots taken out of the (cell, phase) and their stored net, $ (`lotdrop.tsv`)
    pub(super) drop_n: u64,
    pub(super) drop_usd: f64,
    /// runs with a `kd` cell only
    keep: KeepTotal,
}

/// `marks.tsv`: one (cell, phase, block): the series restarts at 0 at the block's first second (the owner: «не мы пока считаем по месяцам. с обнулением»).
#[derive(Debug, PartialEq)]
pub(super) struct BlockMarks {
    pub(super) out: SpanOut,
    /// the coins and their lots open at the worst instant of the block (`t_umin`)
    pub(super) coins_umin: Vec<(u16, u32)>,
    /// positions that closed inside the block, and the most negative one in $ (0 when none lost)
    pub(super) n_pos: usize,
    pub(super) worst_pos_usd: f64,
}

/// The series of one (cell, phase) from its marks (added in a fixed order: the sum over coins does not depend on which thread finished first) cut into the blocks, and the positions of each block; the marks are freed.
pub(super) fn marks_of(
    g: &mut CpData,
    n_secs: usize,
    ms0: i64,
    blocks: &[Block],
    d0: f64,
) -> Vec<BlockMarks> {
    let t = Instant::now();
    g.mk.sort_by(|a, b| {
        (a.s_in, a.s_out, a.coin)
            .cmp(&(b.s_in, b.s_out, b.coin))
            .then(a.net_usd.total_cmp(&b.net_usd))
    });
    stageclock::part("marks_sort", t.elapsed().as_secs_f64());
    let t = Instant::now();
    let mut ps = PortSeries::new(n_secs);
    stageclock::part("marks_alloc", t.elapsed().as_secs_f64());
    let t = Instant::now();
    for r in &g.mk {
        ps.add(r);
    }
    stageclock::part("marks_add", t.elapsed().as_secs_f64());
    let t = Instant::now();
    let sec = |ms: i64| usize::try_from((ms - ms0).div_euclid(1000)).unwrap_or(0);
    let res = blocks
        .iter()
        .map(|b| {
            let out = ps.span(sec(b.t_lo()), sec(b.t_hi()), d0);
            let t = i64::try_from(out.t_umin).unwrap_or(0);
            let mut by: BTreeMap<u16, u32> = BTreeMap::new();
            for r in g.mk.iter().filter(|r| r.s_in <= t && t < r.s_out) {
                *by.entry(r.coin).or_insert(0) += 1;
            }
            let mut n_pos = 0usize;
            let mut worst = 0.0f64;
            for p in g
                .pos
                .iter()
                .filter(|p| p.t_close >= b.t_lo() && p.t_close < b.t_hi())
            {
                n_pos += 1;
                worst = worst.min(p.usd);
            }
            BlockMarks {
                out,
                coins_umin: by.into_iter().collect(),
                n_pos,
                worst_pos_usd: worst,
            }
        })
        .collect();
    stageclock::part("marks_span", t.elapsed().as_secs_f64());
    let t = Instant::now();
    let spans: Vec<(usize, usize)> = blocks
        .iter()
        .map(|b| (sec(b.t_lo()), sec(b.t_hi())))
        .collect();
    g.mg = margin::label(&g.mk, &ps, ms0, &spans, d0);
    stageclock::part("marks_margin", t.elapsed().as_secs_f64());
    let t = Instant::now();
    g.rk = risk::label(&ps, ms0, &spans, d0, &g.mg, &g.mk);
    g.rk.lots = g.mk.len();
    g.mk = Vec::new();
    stageclock::part("marks_risk", t.elapsed().as_secs_f64());
    res
}

const MARKS_HEAD: &str = "cell\tphase\tblock\tseconds\tpositions\tlot_seconds\tnet_real_usd\tdd_real_usd\tdd_mtm_close_usd\tdd_mtm_worst_usd\tfloat_min_close_usd\tfloat_min_worst_usd\tt_umin_unix_s\tlots_umin\tnotional_umin_usd\tcoins_umin\tin_market_s\tu1_worst_s\tu5_worst_s\tu1_close_s\tu5_close_s\tpeak_notional_usd\td_min_1pct_usd\td_min_2_5pct_usd\tuw_mtm_close_h\tuw_mtm_close_open_end\tuw_mtm_worst_h\tuw_mtm_worst_open_end\tworst_position_usd";

/// `--marks`: `marks.tsv` (one row per cell, phase, block: the realised drawdown and the marked drawdown at the 1-s closes and at the worst print of the second, each month from 0; the worst instant; the time in the market
/// with the open marks under -1 % / -5 % of D0; the smallest deposit that survives), `positions.tsv` (every position of the blocks with the engine's `mae` of its lots) and `endlots.tsv` (every lot closed by the end of the tape).
/// The blocks must follow each other without a gap (the series is cut into them; the lots open across a boundary keep their marks on both sides).
fn write_marks(args: &RunArgs, plan: &Plan, cps: &mut [CpData], syms: &[String]) -> Result<()> {
    let (Some(first), Some(last)) = (args.blocks.first(), args.blocks.last()) else {
        bail!("marks: no blocks");
    };
    for w in args.blocks.windows(2) {
        if let [a, b] = w {
            if a.t_hi() != b.t_lo() {
                bail!(
                    "marks: blocks {} and {} are not adjacent: the series is cut from one clock",
                    a.key,
                    b.key
                );
            }
        }
    }
    let (ms0, ms1) = (first.t_lo(), last.t_hi());
    let n_secs = usize::try_from((ms1 - ms0).div_euclid(1000))?;
    let nph = args.phases.len().max(1);
    let (d0, blocks) = (args.d0, &args.blocks);
    // the (cell, phase)s are taken one at a time by whichever thread is free (their cost differs by the lots they hold: a fixed chunk per thread left the others idle at the end); the rows come back in their order, a job that panicked is an
    // error naming its cell, a missing row is an error (`par_each`)
    let rows: Vec<(usize, Vec<BlockMarks>)> = par_each(
        args.threads,
        cps.iter_mut().collect::<Vec<_>>(),
        |k| cell_label(args, plan, k),
        |_, g| marks_of(g, n_secs, ms0, blocks, d0),
    )?
    .into_iter()
    .enumerate()
    .collect();
    stageclock::lap("marks_of");
    let hours = |s: i64| f64_from_i64(s) / 3600.0;
    let name = |c: u16| syms.get(usize::from(c)).map_or("?", String::as_str);
    let mut text = format!("{MARKS_HEAD}\n");
    let mut ptext = String::from(
        "cell\tphase\tblock\tcoin\tt_close_ms\tlots\tusd\tmae_mean_bps\tmae_worst_bps\n",
    );
    let mut etext =
        String::from("cell\tphase\tblock\tcoin\tt_in_ms\tt_out_ms\tseconds\tnet_bps\tnet_usd\n");
    for (cpi, bm) in &rows {
        let id = plan.cells.get(cpi / nph).map_or(0, |c| c.id);
        let ph = args.phases.get(cpi % nph).copied().unwrap_or(0);
        for (b, m) in args.blocks.iter().zip(bm) {
            let o = &m.out;
            let coins = m
                .coins_umin
                .iter()
                .map(|(c, n)| format!("{}:{n}", name(*c)))
                .collect::<Vec<_>>()
                .join("|");
            let _ = writeln!(
                text,
                "{id}\t{ph}\t{}\t{}\t{}\t{}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{}\t{}\t{:.1}\t{coins}\t{}\t{}\t{}\t{}\t{}\t{:.1}\t{:.4}\t{:.4}\t{:.3}\t{}\t{:.3}\t{}\t{:.4}",
                b.key,
                o.seconds,
                m.n_pos,
                o.n_marks,
                o.close.final_real,
                o.close.dd_real,
                o.close.dd_mtm,
                o.worst.dd_mtm,
                o.close.float_min,
                o.worst.float_min,
                ms0 / 1000 + i64::try_from(o.t_umin).unwrap_or(0),
                o.lots_umin,
                o.notional_umin,
                o.in_market_s,
                o.u1_worst,
                o.u5_worst,
                o.u1_close,
                o.u5_close,
                o.peak_notional,
                o.d_min[0],
                o.d_min[1],
                hours(o.close.uw_mtm_s),
                u8::from(o.close.uw_mtm_open_end),
                hours(o.worst.uw_mtm_s),
                u8::from(o.worst.uw_mtm_open_end),
                m.worst_pos_usd,
            );
        }
    }
    for (cpi, _) in &rows {
        let id = plan.cells.get(cpi / nph).map_or(0, |c| c.id);
        let ph = args.phases.get(cpi % nph).copied().unwrap_or(0);
        if let Some(g) = cps.get(*cpi) {
            for p in &g.pm {
                if let Some(b) = args
                    .blocks
                    .iter()
                    .find(|b| p.t_close >= b.t_lo() && p.t_close < b.t_hi())
                {
                    let _ = writeln!(
                        ptext,
                        "{id}\t{ph}\t{}\t{}\t{}\t{}\t{:.4}\t{:.3}\t{:.3}",
                        b.key,
                        name(p.coin),
                        p.t_close,
                        p.lots,
                        p.usd,
                        p.mae_mean_bps,
                        p.mae_worst_bps
                    );
                }
            }
            for e in &g.el {
                if let Some(b) = args
                    .blocks
                    .iter()
                    .find(|b| e.t_in >= b.t_lo() && e.t_in < b.t_hi())
                {
                    let _ = writeln!(
                        etext,
                        "{id}\t{ph}\t{}\t{}\t{}\t{}\t{:.1}\t{:.3}\t{:.4}",
                        b.key,
                        name(e.coin),
                        e.t_in,
                        e.t_out,
                        f64_from_i64(e.t_out - e.t_in) / 1000.0,
                        e.net_bps,
                        e.net_bps * LOT_USD * 1e-4
                    );
                }
            }
        }
    }
    let mut gtext = margin_head();
    let mut qtext = String::from(MARGIN_POS_HEAD);
    let mut rtext = format!("{}\n", risk::HEAD);
    let mut dtext = format!("{}\n", risk::DAYS_HEAD);
    for (cpi, bm) in &rows {
        let id = plan.cells.get(cpi / nph).map_or(0, |c| c.id);
        let ph = args.phases.get(cpi % nph).copied().unwrap_or(0);
        let Some(g) = cps.get(*cpi) else { continue };
        rtext.push_str(&risk::row(id, ph, g.rk.lots, &g.rk));
        dtext.push_str(&risk::days_rows(id, ph, &g.rk));
        for ((b, m), mb) in args.blocks.iter().zip(bm).zip(&g.mg.blocks) {
            gtext.push_str(&margin_row(id, ph, &b.key, m.out.close.final_real, mb));
        }
        for p in &g.mg.pos {
            let key = args.blocks.get(p.block).map_or("?", |b| b.key.as_str());
            let coin = name(p.coin);
            let _ = write!(
                qtext,
                "{id}\t{ph}\t{key}\t{coin}\t{}\t{}\t{}\t{}\t{:.0}\t{:.2}\t{}\t{:.4}\t{:.2}",
                if p.side > 0.0 { "long" } else { "short" },
                margin::gmt4(p.t_open_ms),
                margin::gmt4(p.t_close_ms),
                p.lots,
                p.notional_max,
                100.0 * p.worst_move,
                margin::gmt4(p.t_worst_ms),
                p.net_usd,
                p.exit_pct,
            );
            for l in p.liq {
                match l {
                    Some(v) => {
                        let _ = write!(qtext, "\t{v:.4}");
                    }
                    None => qtext.push('\t'),
                }
            }
            qtext.push('\n');
        }
    }
    stageclock::lap("marks_format");
    std::fs::write(args.out.join("marks.tsv"), text)?;
    std::fs::write(args.out.join("positions.tsv"), ptext)?;
    std::fs::write(args.out.join("endlots.tsv"), etext)?;
    std::fs::write(args.out.join("margin.tsv"), gtext)?;
    std::fs::write(args.out.join("margin-positions.tsv"), qtext)?;
    std::fs::write(args.out.join("risk.tsv"), rtext)?;
    std::fs::write(args.out.join("risk-days.tsv"), dtext)?;
    if args.lot_drop.is_some() {
        let nph = args.phases.len().max(1);
        let mut ltext = String::from(lotdrop::OUT_HEAD);
        for (cpi, g) in cps.iter().enumerate() {
            let id = plan.cells.get(cpi / nph).map_or(0, |c| c.id);
            let ph = args.phases.get(cpi % nph).copied().unwrap_or(0);
            let _ = writeln!(ltext, "{id}\t{ph}\t{}\t{:.6}", g.drop_n, g.drop_usd);
        }
        std::fs::write(args.out.join("lotdrop.tsv"), ltext)?;
    }
    stageclock::lap("marks_write");
    if args.dump_fills {
        write_dump(args, plan, cps, syms)?;
    }
    Ok(())
}

/// The columns a plan with a `bx` cell adds to `blow-orders.tsv`: the order crossed as a taker, the sends rejected before it, it rests at an older extreme than the running one, the sends before it that came to nothing (their number, then `;c|r,sent,arrive,gone,price,extreme` of the last kept ones; `c` cancelled, `r` rejected).
const DUMP_BLOW_FLIGHT: &str = "\ttaker\trejected\told_ext\tdropped";
/// The columns a plan with a `wx` cell adds: the blow and the way (%) an order of a next extreme takes its stop from; empty for every other order.
const DUMP_BLOW_NEXT: &str = "\twx_blow_pct\twx_way_pct";
/// The head of `blow-orders.tsv`. A `filled` order is the lot of `fills.tsv` with the same cell, phase, coin, sd, rung and `t_in_ms` = `t_gone_ms`. Times are event ms, 0 = never; `blow_pct` = from the reference price to the extreme;
/// `max1s_pct` = the largest move against the side within 1 s reached before the order was in the book. A plan with a `bs=f` cell adds two columns: the ms from the bounce to the break (`bg=x`) and how far beyond the extreme the fill
/// stands, % of the extreme (behind it = minus).
const DUMP_BLOW_FOLLOW: &str = "\tbounce_break_ms\tfill_ext_pct";
/// The columns a plan with a `bs=f` cell adds to `fills.tsv`: `touches` (empty for a lot of another cell).
const DUMP_FILLS_FOLLOW: &str = "\tt_m1_ms\tt_p1_ms\tt_p2_ms\tt_p3_ms";
/// The columns a plan with a `bh=1` cell adds to `blow-orders.tsv`: the reference print's time and the end of the side the engine used (0 in another cell).
const DUMP_BLOW_STATE: &str = "\tref_ms\tend_ms";
const DUMP_BLOW_HEAD: &str = "cell\tphase\tjob\tcoin\tsd\trung\tt_blow_ms\tt_bounce_ms\tt_order_ms\tt_gone_ms\tgone\tprice\tref_price\textreme\tblow_pct\tmax1s_pct\tlad_armed\tlad_centre\tlad_price\tlad_out\n";

const DUMP_FILLS_HEAD: &str = "cell\tphase\tjob\tep\tcoin\tpos\tlot\tsd\trung\tie\twin_d_ms\tt_in_ms\tp_in\tlevel\tcentre\tt_out_ms\tp_out\thow\tnet_bps\tnet_usd\tmfe_bps\tmae_bps\n";
const DUMP_PARTS_HEAD: &str = "cell\tphase\tjob\tcoin\tpos\tlot\tsd\trung\tt_in_ms\tp_in\tt_out_ms\tp_out\thow\tnet_bps\tnet_usd\tsize_usd\n";
const DUMP_POS_HEAD: &str = "cell\tphase\tjob\tep\tcoin\tside\tt_open_ms\tt_close_ms\tlots\tlots_same_side\tmax_lots\tavg_in\tavg_out\tnet_usd\tn_end_of_tape\tlast_how\tblock_close\tlabelled\tworst_move_pct\tliq_A1\tliq_A2.5\tliq_B2\tliq_B3\tliq_B5\tliq_B10\n";

/// The stored money of one lot, $ (the expression `account` books).
fn lot_usd(f: &Fill) -> f64 {
    if f.net.is_finite() {
        f.net * LOT_USD * f.w * 1e-4
    } else {
        0.0
    }
}

/// The most lots of one side open at one instant (`[t_in, t_out)`), a sweep over the lots' entry and exit times.
fn max_open(lots: &[DumpLot], side: f64) -> u32 {
    let mut ev: Vec<(i64, i32)> = Vec::new();
    for d in lots.iter().filter(|d| d.f.sd.to_bits() == side.to_bits()) {
        ev.push((d.f.t_in, 1));
        ev.push((d.f.t_out.max(d.f.t_in), -1));
    }
    ev.sort_unstable();
    let (mut cur, mut best) = (0i32, 0i32);
    for (_, k) in ev {
        cur += k;
        best = best.max(cur);
    }
    u32::try_from(best).unwrap_or(0)
}

/// `--dump-fills`: `fills.tsv` (one row per lot of every (cell, phase): the position it belongs to, its entry and exit print, price, exit code `how`, the stored net) and `positions-all.tsv` (one row per position: all lots of one coin and side until flat inside one
/// coin job, the engine's own positions; `ep` numbers them per (cell, phase) by the time of the first entry; the margin label of the F1 pass joined by `(job, coin, pos)`, empty when the position carries none). Every number is the engine's; nothing is
/// rounded.
pub(super) fn write_dump(
    args: &RunArgs,
    plan: &Plan,
    cps: &mut [CpData],
    syms: &[String],
) -> Result<()> {
    write_dump_with(args, plan, cps, |k, g, want_shape, want_cap| {
        dump_cell(args, plan, k, g, syms, want_shape, want_cap)
    })?;
    // the tables of the exits tied to the risk, only in a pass with such a cell
    if !plan.cells.iter().any(|c| c.ex.macd.rr.on()) {
        return Ok(());
    }
    let nph = args.phases.len().max(1);
    let rows = cps.iter().enumerate().filter_map(|(k, g)| {
        let c = plan.cells.get(k / nph)?;
        let ph = args.phases.get(k % nph).copied().unwrap_or(0);
        Some((c.id, ph, c.ex.macd.rr, c.ex.fc, g))
    });
    let block = |j: usize| {
        args.blocks
            .get(j)
            .map_or_else(|| "?".to_string(), |b| b.key.clone())
    };
    rr_tables::write(&args.out, rows, block, syms)
}

/// `write_dump` with the formatter of one (cell, phase) given (`cell(k, data, want_shape, want_cap)`; the tests give one that panics). A formatter that panics stops the run with an error naming the cell, and the cells merged into the files must be as many as
/// the cells scheduled: a missing cell is never a quiet hole in the dump (TK-1125 engine speed, loud failure).
pub(super) fn write_dump_with(
    args: &RunArgs,
    plan: &Plan,
    cps: &mut [CpData],
    cell: impl Fn(usize, &mut CpData, bool, bool) -> CellDump + Sync,
) -> Result<()> {
    let mut ftext = String::from(DUMP_FILLS_HEAD);
    if plan.cells.iter().any(|c| c.ex.blow.follows()) {
        ftext.insert_str(ftext.len() - 1, DUMP_FILLS_FOLLOW);
    }
    let mut qtext = String::from(DUMP_PARTS_HEAD);
    let mut ptext = String::from(DUMP_POS_HEAD);
    // TK-1125 MACD exit: the shape of every lot, a file of its own so that fills.tsv and positions-all.tsv keep their format
    let want_shape = plan.cells.iter().any(|c| c.ex.macd.on());
    let mut stext = String::new();
    if want_shape {
        stext.push_str(
            "cell\tphase\tjob\tep\tcoin\tpos\tlot\tsd\tt_in_ms\tt_out_ms\tp_out\thow\tnet_bps\t",
        );
        stext.push_str(Shape::COLS);
        // the state at the break (`hs`): two columns, only in a pass with such a cell
        if plan.cells.iter().any(|c| c.ex.macd.handover) {
            stext.push('\t');
            stext.push_str(Shape::COLS_STATE);
        }
        // event bars (`ck`): three columns, only in a pass with such a cell
        if plan.cells.iter().any(|c| c.ex.macd.ev.on()) {
            stext.push('\t');
            stext.push_str(Shape::COLS_EVENT);
        }
        stext.push('\n');
    }
    // TK-1125 fill cap: the share of the lot the entry was granted and the pieces of its maker exit, a file of its own (fills.tsv keeps its format; its `net_usd` is the weighted $)
    let want_cap = plan.cells.iter().any(|c| c.ex.fc != 0 || c.ex.fs);
    let mut ctext = String::new();
    if want_cap {
        ctext.push_str("cell\tphase\tjob\tep\tcoin\tpos\tlot\tw\tm_in_usd\tparts\n");
    }
    let mut otext = OverlayText::new();
    let mut btext = String::from(barsdump::BARS_HEAD);
    // TK-1125 blow entry: every order, filled or not, a file of its own (only in a pass with a blow cell)
    let want_blow = plan.cells.iter().any(|c| c.ex.blow.on());
    let mut atext = String::from(DUMP_BLOW_HEAD);
    if plan.cells.iter().any(|c| c.ex.blow.follows()) {
        atext.insert_str(atext.len() - 1, DUMP_BLOW_FOLLOW);
    }
    if plan.cells.iter().any(|c| c.ex.blow.bx > 0) {
        atext.insert_str(atext.len() - 1, DUMP_BLOW_FLIGHT);
    }
    if plan.cells.iter().any(|c| c.ex.blow.wx != 1) {
        atext.insert_str(atext.len() - 1, DUMP_BLOW_NEXT);
    }
    if plan.cells.iter().any(|c| c.ex.blow.state) {
        atext.insert_str(atext.len() - 1, DUMP_BLOW_STATE);
    }
    // the (cell, phase)s are formatted one at a time by whichever thread is free and joined in their order below: the text of one cell does not depend on any other, so the files are the ones the single loop wrote (TK-1125 engine speed)
    let n_sched = cps.len();
    let cells = par_each(
        args.threads,
        cps.iter_mut().collect::<Vec<_>>(),
        |k| cell_label(args, plan, k),
        |k, g| cell(k, g, want_shape, want_cap),
    )?;
    let mut n_merged = 0usize;
    for c in &cells {
        ftext.push_str(&c.fills);
        ptext.push_str(&c.pos);
        stext.push_str(&c.shape);
        ctext.push_str(&c.cap);
        qtext.push_str(&c.parts);
        atext.push_str(&c.blow);
        btext.push_str(&c.bars);
        otext.kalman.push_str(&c.ov.kalman);
        otext.signals.push_str(&c.ov.signals);
        otext.limits.push_str(&c.ov.limits);
        n_merged += 1;
    }
    if n_merged != n_sched {
        bail!("dump: {n_merged} cells merged into the files, {n_sched} scheduled");
    }
    stageclock::lap("dump_format");
    std::fs::write(args.out.join("fills.tsv"), ftext)?;
    std::fs::write(args.out.join("fills-parts.tsv"), qtext)?;
    std::fs::write(args.out.join("positions-all.tsv"), ptext)?;
    if want_shape {
        std::fs::write(args.out.join("macd-shape.tsv"), stext)?;
    }
    if want_cap {
        std::fs::write(args.out.join("fills-cap.tsv"), ctext)?;
    }
    if want_blow {
        std::fs::write(args.out.join("blow-orders.tsv"), atext)?;
    }
    if args.dump_bars {
        std::fs::write(args.out.join("bars.tsv"), btext)?;
    }
    std::fs::write(args.out.join("overlay-kalman.tsv"), otext.kalman)?;
    std::fs::write(args.out.join("overlay-signals.tsv"), otext.signals)?;
    std::fs::write(args.out.join("overlay-limits.tsv"), otext.limits)?;
    stageclock::lap("dump_write");
    Ok(())
}

/// "cell 12 phase 0": the (cell, phase) number `k` of the run, by the order of the plan's cells and of the phases.
fn cell_label(args: &RunArgs, plan: &Plan, k: usize) -> String {
    let nph = args.phases.len().max(1);
    let id = plan.cells.get(k / nph).map_or(0, |c| c.id);
    let ph = args.phases.get(k % nph).copied().unwrap_or(0);
    format!("cell {id} phase {ph}")
}

/// The text of a caught panic.
fn panic_text(p: &(dyn std::any::Any + Send)) -> String {
    p.downcast_ref::<&str>()
        .map(|s| (*s).to_string())
        .or_else(|| p.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "a panic without text".to_string())
}

/// Runs `f`; a panic inside it comes back as its text instead of unwinding out of the worker, so the caller can name the cell or coin and stop the run (the `p42` profile aborts on a panic and never gets here).
pub(super) fn catch_job<T>(f: impl FnOnce() -> T) -> Result<T, String> {
    catch_unwind(AssertUnwindSafe(f)).map_err(|p| panic_text(&*p))
}

/// What `par_each` got back, checked: the first failed job in job order is the error (it names its cell), then a worker that died outside its job, then every job must be there exactly once (`n` of them, numbered `0..n`). The results in job order.
pub(super) fn settle_jobs<T>(
    mut done: Vec<(usize, Result<T, String>)>,
    n: usize,
    lost: &[String],
) -> Result<Vec<T>> {
    done.sort_by_key(|d| d.0);
    let n_failed = done.iter().filter(|d| d.1.is_err()).count();
    if let Some(m) = done.iter().find_map(|d| d.1.as_ref().err()) {
        bail!("{m} ({n_failed} of {n} jobs failed)");
    }
    if let Some(m) = lost.first() {
        bail!("{m}");
    }
    if done.len() != n || done.iter().enumerate().any(|(i, d)| d.0 != i) {
        bail!(
            "{} of {n} jobs came back (a worker stopped early or a job came back twice)",
            done.len()
        );
    }
    Ok(done.into_iter().filter_map(|d| d.1.ok()).collect())
}

/// Runs `job(k, item)` for every item on `threads` workers (a free worker takes the next item) and returns the results in item order. A job that panics stops the run with an error naming `what(k)`; a result that is missing is an error too
/// (`settle_jobs`): the output is never a quiet subset of the work (TK-1125 engine speed, loud failure).
pub(super) fn par_each<I: Send, T: Send>(
    threads: usize,
    items: Vec<I>,
    what: impl Fn(usize) -> String + Sync,
    job: impl Fn(usize, I) -> T + Sync,
) -> Result<Vec<T>> {
    let n = items.len();
    let todo = Mutex::new(items.into_iter().enumerate());
    let stop = AtomicBool::new(false);
    let mut done: Vec<(usize, Result<T, String>)> = Vec::with_capacity(n);
    let mut lost: Vec<String> = Vec::new();
    std::thread::scope(|s| {
        let mut handles = Vec::new();
        for _ in 0..threads.max(1) {
            handles.push(s.spawn(|| {
                let mut out = Vec::new();
                while !stop.load(Ordering::Relaxed) {
                    let item = todo.lock().ok().and_then(|mut it| it.next());
                    let Some((k, x)) = item else { break };
                    let r =
                        catch_job(|| job(k, x)).map_err(|t| format!("{}: panicked: {t}", what(k)));
                    if r.is_err() {
                        stop.store(true, Ordering::Relaxed);
                    }
                    out.push((k, r));
                }
                out
            }));
        }
        for h in handles {
            match h.join() {
                Ok(v) => done.extend(v),
                Err(p) => lost.push(format!(
                    "a worker panicked outside its job: {}",
                    panic_text(&*p)
                )),
            }
        }
    });
    settle_jobs(done, n, &lost)
}

/// The text one (cell, phase) adds to each file of the dump (no header), in the order of its positions.
#[derive(Default)]
pub(super) struct CellDump {
    pub(super) fills: String,
    pub(super) pos: String,
    pub(super) shape: String,
    pub(super) cap: String,
    pub(super) parts: String,
    pub(super) blow: String,
    pub(super) bars: String,
    pub(super) ov: OverlayText,
}

/// The columns of `DUMP_FILLS_FOLLOW` for one lot.
fn touch_cols(plan: &Plan, touch: Option<[i64; 4]>) -> String {
    if !plan.cells.iter().any(|c| c.ex.blow.follows()) {
        return String::new();
    }
    match touch {
        Some([a, b, c, d]) => format!("\t{a}\t{b}\t{c}\t{d}"),
        None => "\t\t\t\t".into(),
    }
}

/// The four columns of `DUMP_BLOW_FLIGHT`: nothing in a plan without a `bx` cell (the base cells of such a plan write zeros).
fn flight_cols(plan: &Plan, o: &BlowOrder) -> String {
    if !plan.cells.iter().any(|c| c.ex.blow.bx > 0) {
        return String::new();
    }
    let mut dropped = o.drops.n.to_string();
    for d in o.drops.kept() {
        let how = if d.cancel { 'c' } else { 'r' };
        let _ = write!(
            dropped,
            ";{how},{},{},{},{},{}",
            d.sent, d.arrive, d.gone, d.price, d.ext
        );
    }
    format!(
        "\t{}\t{}\t{}\t{dropped}",
        u8::from(o.taker),
        o.rejected,
        u8::from(o.old_ext)
    )
}

/// The two columns of `DUMP_BLOW_NEXT`; nothing in a plan without a `wx` cell.
fn next_cols(plan: &Plan, o: &BlowOrder) -> String {
    if !plan.cells.iter().any(|c| c.ex.blow.wx != 1) {
        return String::new();
    }
    let pct = |x: f64| {
        if x.is_finite() {
            format!("{:.4}", x * 100.0)
        } else {
            String::new()
        }
    };
    format!("\t{}\t{}", pct(o.blow_move), pct(o.way_move))
}

/// The two columns of `DUMP_BLOW_FOLLOW` for an order of the plan's cell `ci`: nothing in a plan without a `bs=f` cell, empty fields for another cell of such a plan.
fn follow_cols(plan: &Plan, ci: usize, o: &BlowOrder) -> String {
    if !plan.cells.iter().any(|c| c.ex.blow.follows()) {
        return String::new();
    }
    if !plan.cells.get(ci).is_some_and(|c| c.ex.blow.follows()) {
        return "\t\t".into();
    }
    let wait = (o.t_break > 0).then(|| (o.t_break - o.t_bounce).to_string());
    let beyond =
        (o.why == Gone::Filled).then(|| format!("{:.4}", o.sd * (o.price / o.ext - 1.0) * 100.0));
    format!(
        "\t{}\t{}",
        wait.unwrap_or_default(),
        beyond.unwrap_or_default()
    )
}

/// The rows of `fills.tsv`, `positions-all.tsv`, `macd-shape.tsv`, `fills-cap.tsv`, `bars.tsv` and the overlay files for the (cell, phase) number `cpi`.
fn dump_cell(
    args: &RunArgs,
    plan: &Plan,
    cpi: usize,
    g: &mut CpData,
    syms: &[String],
    want_shape: bool,
    want_cap: bool,
) -> CellDump {
    let want_state = plan.cells.iter().any(|c| c.ex.macd.handover);
    let want_events = plan.cells.iter().any(|c| c.ex.macd.ev.on());
    let nph = args.phases.len().max(1);
    let name = |c: u16| syms.get(usize::from(c)).map_or("?", String::as_str);
    let (mut ftext, mut ptext, mut stext, mut ctext) =
        (String::new(), String::new(), String::new(), String::new());
    let mut otext = OverlayText::default();
    let mut btext = String::new();
    let mut qtext = String::new();
    g.parts
        .sort_by_key(|a| (a.key(), a.p.t_out, a.p.how, a.p.p_out.to_bits()));
    let parts = &g.parts;
    let id = plan.cells.get(cpi / nph).map_or(0, |c| c.id);
    let ph = args.phases.get(cpi % nph).copied().unwrap_or(0);
    g.bo.sort_by_key(|b| (b.job, b.coin, b.o.t_blow, b.o.sd > 0.0, b.o.rung));
    let mut atext = String::new();
    for b in &g.bo {
        let (o, l) = (&b.o, &b.lad);
        let state = if plan.cells.iter().any(|c| c.ex.blow.state) {
            format!("\t{}\t{}", o.t_ref, o.t_end)
        } else {
            String::new()
        };
        let _ = writeln!(
            atext,
            "{id}\t{ph}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.3}\t{:.3}\t{}\t{}\t{}\t{}{}{}{state}",
            args.blocks.get(b.job).map_or("?", |k| k.key.as_str()),
            name(b.coin),
            o.sd,
            o.rung,
            o.t_blow,
            o.t_bounce,
            o.t_order,
            o.t_gone,
            o.why.word(),
            o.price,
            o.ref_p,
            o.ext,
            (o.ext / o.ref_p - 1.0).abs() * 100.0,
            o.max1s * 100.0,
            u8::from(l.armed),
            l.centre,
            l.price,
            l.out,
            follow_cols(plan, cpi / nph, o),
            flight_cols(plan, o) + &next_cols(plan, o)
        );
    }
    g.fd.sort_by(|a, b| {
        (a.job, a.coin, a.pos, a.f.ie, a.f.t_in).cmp(&(b.job, b.coin, b.pos, b.f.ie, b.f.t_in))
    });
    let fd = &g.fd;
    let mut spans: Vec<(usize, usize)> = Vec::new();
    let mut lo = 0usize;
    for i in 1..=fd.len() {
        let same = match (fd.get(i), fd.get(lo)) {
            (Some(a), Some(b)) => (a.job, a.coin, a.pos) == (b.job, b.coin, b.pos),
            _ => false,
        };
        if !same {
            if i > lo {
                spans.push((lo, i));
            }
            lo = i;
        }
    }
    let t_open_of = |s: &(usize, usize)| {
        fd.get(s.0..s.1)
            .unwrap_or_default()
            .iter()
            .map(|d| d.f.t_in)
            .min()
            .unwrap_or(0)
    };
    spans.sort_by_key(|s| {
        let k = fd.get(s.0);
        (
            t_open_of(s),
            k.map_or(0, |d| d.coin),
            k.map_or(0, |d| d.job),
            k.map_or(0, |d| d.pos),
        )
    });
    // the overlay stretches of the window runs, by the key `DumpLot` carries
    let mut ovx: HashMap<(usize, u16, i64), Vec<usize>> = HashMap::new();
    for (i, o) in g.ov.iter().enumerate() {
        ovx.entry((o.job, o.coin, o.win_d)).or_default().push(i);
    }
    // the MACD series of the positions (`--dump-bars`), by the key `DumpLot` carries
    let mut bx: HashMap<(usize, u16, u32), Vec<usize>> = HashMap::new();
    for (i, b) in g.fb.iter().enumerate() {
        bx.entry((b.job, b.coin, b.pos)).or_default().push(i);
    }
    let lab: HashMap<(u16, usize, u32), &margin::LabelledPos> =
        g.mg.pos
            .iter()
            .map(|p| ((p.coin, p.job, p.pos), p))
            .collect();
    for (k, s) in spans.iter().enumerate() {
        let ep = k + 1;
        let lots = fd.get(s.0..s.1).unwrap_or_default();
        let Some(first) = lots.first() else { continue };
        let side = first.f.sd;
        let same: Vec<&DumpLot> = lots
            .iter()
            .filter(|d| d.f.sd.to_bits() == side.to_bits())
            .collect();
        let n_same = f64_from_usize(same.len().max(1));
        let avg_in = same.iter().map(|d| d.f.p_in).sum::<f64>() / n_same;
        let avg_out = same.iter().map(|d| d.f.p_out).sum::<f64>() / n_same;
        let net: f64 = lots.iter().map(|d| lot_usd(&d.f)).sum();
        let n_end = lots.iter().filter(|d| d.f.how == 3).count();
        let last_how = lots.iter().max_by_key(|d| d.f.t_out).map_or(0, |d| d.f.how);
        let t_close = lots.iter().map(|d| d.f.t_out).max().unwrap_or(0);
        let key = (first.coin, first.job, first.pos);
        let block_close = args
            .blocks
            .iter()
            .find(|b| t_close >= b.t_lo() && t_close < b.t_hi())
            .map_or("", |b| b.key.as_str());
        let job_key = args.blocks.get(first.job).map_or("?", |b| b.key.as_str());
        let _ = write!(
            ptext,
            "{id}\t{ph}\t{job_key}\t{ep}\t{}\t{}\t{}\t{t_close}\t{}\t{}\t{}\t{avg_in}\t{avg_out}\t{net}\t{n_end}\t{last_how}\t{block_close}\t",
            name(first.coin),
            if side > 0.0 { "long" } else { "short" },
            t_open_of(s),
            lots.len(),
            same.len(),
            max_open(lots, side),
        );
        match lab.get(&key) {
            Some(p) => {
                let _ = write!(ptext, "1\t{}", 100.0 * p.worst_move);
                for l in p.liq {
                    match l {
                        Some(v) => {
                            let _ = write!(ptext, "\t{v}");
                        }
                        None => ptext.push('\t'),
                    }
                }
            }
            None => ptext.push_str("0\t\t\t\t\t\t\t"),
        }
        ptext.push('\n');
        // the overlays of the position: the stretch each lot was walked in, in the order of the entries
        let mut by_in: Vec<&DumpLot> = lots.iter().collect();
        by_in.sort_by_key(|d| (d.f.t_in, d.f.ie));
        let mut chain_ix: Vec<(usize, i64)> = Vec::new();
        for d in by_in {
            let part = ovx.get(&(d.job, d.coin, d.win_d)).and_then(|v| {
                v.iter().copied().find(|&i| {
                    g.ov.get(i).is_some_and(|o| {
                        let (lo, hi) = o.span_ms();
                        d.f.t_in >= lo && d.f.t_in <= hi
                    })
                })
            });
            if let Some(i) = part {
                if !chain_ix.iter().any(|c| c.0 == i) {
                    chain_ix.push((i, d.f.t_in));
                }
            }
        }
        let chain: Vec<(&WinOv, i64)> = chain_ix
            .iter()
            .filter_map(|&(i, t)| g.ov.get(i).map(|o| (o, t)))
            .collect();
        if !chain.is_empty() {
            let t_lo = lots.iter().map(|d| d.f.t_in).min().unwrap_or(0) - PRE_S * 1000;
            otext.position(
                &format!("{id}\t{ph}\t{ep}"),
                &chain,
                (t_lo, t_close + POST_S * 1000),
            );
        }
        if let Some(ix) = bx.get(&(first.job, first.coin, first.pos)) {
            let prefix = format!(
                "{id}\t{ph}\t{job_key}\t{ep}\t{}\t{}",
                name(first.coin),
                first.pos
            );
            let mut ix = ix.clone();
            ix.sort_by_key(|&i| g.fb.get(i).map_or(0, |b| b.bar0_ms));
            for i in ix {
                if let Some(b) = g.fb.get(i) {
                    barsdump::line(&prefix, b, &mut btext);
                }
            }
        }
        for (li, d) in lots.iter().enumerate() {
            let f = &d.f;
            let _ = writeln!(
                ftext,
                "{id}\t{ph}\t{job_key}\t{ep}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}{}",
                name(d.coin),
                d.pos,
                li + 1,
                f.sd,
                f.rung,
                f.ie,
                d.win_d,
                f.t_in,
                f.p_in,
                f.level,
                f.centre,
                f.t_out,
                f.p_out,
                f.how,
                f.net,
                lot_usd(f),
                f.mfe,
                f.mae,
                touch_cols(plan, d.touch)
            );
            // the parts of a lot that left in more than one: its row's key, each part's own exit; sizes and $ make up the lot's
            let key = (d.job, d.coin, d.win_d, f.ie, f.rung, f.sd > 0.0);
            let lo = parts.partition_point(|q| q.key() < key);
            let hi = parts.partition_point(|q| q.key() <= key);
            let own = parts.get(lo..hi).unwrap_or_default();
            if own.len() > 1 && f.how != HOW_NET {
                for q in own {
                    let size = LOT_USD * f.w * q.p.frac;
                    let _ = writeln!(
                        qtext,
                        "{id}\t{ph}\t{job_key}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{size}",
                        name(d.coin),
                        d.pos,
                        li + 1,
                        f.sd,
                        f.rung,
                        f.t_in,
                        f.p_in,
                        q.p.t_out,
                        q.p.p_out,
                        q.p.how,
                        q.p.net,
                        q.p.net * size * 1e-4,
                    );
                }
            }
            if want_cap {
                let _ = writeln!(
                    ctext,
                    "{id}\t{ph}\t{job_key}\t{ep}\t{}\t{}\t{}\t{}\t{}\t{}",
                    name(d.coin),
                    d.pos,
                    li + 1,
                    f.w,
                    f.m_in,
                    f.parts
                );
            }
            if want_shape {
                let _ = write!(
                    stext,
                    "{id}\t{ph}\t{job_key}\t{ep}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t",
                    name(d.coin),
                    d.pos,
                    li + 1,
                    f.sd,
                    f.t_in,
                    f.t_out,
                    f.p_out,
                    f.how,
                    f.net
                );
                f.shape.tsv(&mut stext);
                if want_state {
                    f.shape.tsv_state(&mut stext);
                }
                if want_events {
                    f.shape.tsv_event(&mut stext);
                }
                stext.push('\n');
            }
        }
    }
    CellDump {
        fills: ftext,
        pos: ptext,
        shape: stext,
        cap: ctext,
        parts: qtext,
        blow: atext,
        bars: btext,
        ov: otext,
    }
}

const MARGIN_POS_HEAD: &str = "cell\tphase\tblock\tcoin\tside\tt_open_gmt4\tt_close_gmt4\tlots\tnotional_max_usd\tworst_move_pct\tt_worst_gmt4\tnet_usd\texit_pct\tliq_A1\tliq_A2.5\tliq_B2\tliq_B3\tliq_B5\tliq_B10\n";

/// `margin.tsv`: one row per cell, phase, block (see `margin.rs`): the positions and their net, the lowest equity of the block, and for each of the six labels the labelled positions, their net, their result at liquidation and
/// the change to the block's realised net (the month with the labelled positions at liquidation = `book_net_usd + delta`).
fn margin_head() -> String {
    let mut h = String::from("cell\tphase\tblock\tn_pos\tnet_usd\tbook_net_usd\tbeyond50\tbeyond100\teq_min_usd\teq_min_unix_s\tratio_min");
    for (j, n) in margin::LAB.iter().enumerate() {
        if j < 2 {
            let _ = write!(h, "\t{n}_breach_s\t{n}_first_unix_s\t{n}_worst_equity_usd\t{n}_worst_loss_usd\t{n}_worst_unix_s");
        }
        let _ = write!(h, "\t{n}_n\t{n}_net_usd\t{n}_liq_usd\t{n}_delta_usd");
    }
    h.push('\n');
    h
}

fn margin_row(id: u32, ph: i64, key: &str, book_net: f64, m: &margin::MarginBlock) -> String {
    let mut r = format!(
        "{id}\t{ph}\t{key}\t{}\t{:.4}\t{book_net:.4}\t{}\t{}\t{:.4}\t{}\t{:.4}",
        m.n_pos, m.net_usd, m.n_beyond[0], m.n_beyond[1], m.eq_min, m.eq_min_unix_s, m.ratio_min
    );
    let lab = |r: &mut String, l: &margin::LabelBlock| {
        let _ = write!(
            r,
            "\t{}\t{:.4}\t{:.4}\t{:.4}",
            l.n, l.net_usd, l.liq_usd, l.delta_usd
        );
    };
    for c in &m.cross {
        let _ = write!(
            r,
            "\t{}\t{}\t{:.4}\t{:.4}\t{}",
            c.breach_s, c.first_unix_s, c.worst_equity, c.worst_loss_usd, c.worst_unix_s
        );
        lab(&mut r, &c.lab);
    }
    for l in &m.iso {
        lab(&mut r, l);
    }
    r.push('\n');
    r
}

/// The coins of a block that have finished and wait for their turn in the global sums (`slots` by rank of the coin order; `next` = the first rank not merged yet).
pub(super) struct MergeQueue<T> {
    next: usize,
    slots: Vec<Option<T>>,
}

impl<T> MergeQueue<T> {
    pub(super) fn new(n: usize) -> Self {
        MergeQueue {
            next: 0,
            slots: (0..n).map(|_| None).collect(),
        }
    }

    /// Rank `k` has finished: files it and returns every result that can now be merged, in rank order (none while an earlier rank is still running).
    pub(super) fn put(&mut self, k: usize, item: T) -> Vec<T> {
        if let Some(slot) = self.slots.get_mut(k) {
            *slot = Some(item);
        }
        let mut out = Vec::new();
        while let Some(Some(x)) = self.slots.get_mut(self.next).map(Option::take) {
            out.push(x);
            self.next += 1;
        }
        out
    }

    /// The first rank that has not been merged: `None` once every rank has finished and drained (a coin a worker skipped leaves its rank, and every later one, in the queue).
    pub(super) fn missing(&self) -> Option<usize> {
        (self.next < self.slots.len()).then_some(self.next)
    }
}

fn merge_coin(global: &mut [CpData], coin_cps: Vec<CoinCp>, coin: u16, blocks: &[Block]) {
    for (g, mut c) in global.iter_mut().zip(coin_cps) {
        if !c.ev.is_empty() {
            c.ev.sort_unstable();
            let pk = block_peaks(&c.ev, blocks);
            for (slot, p) in g.max_lots.iter_mut().zip(pk) {
                if p > slot.0 || (p == slot.0 && p > 0 && coin < slot.1) {
                    *slot = (p, coin);
                }
            }
            g.ev.append(&mut c.ev);
        }
        g.pos.append(&mut c.pos);
        g.nat.append(&mut c.nat);
        g.wnat.append(&mut c.wnat);
        g.mk.append(&mut c.mk);
        g.pm.append(&mut c.pm);
        g.el.append(&mut c.el);
        g.fd.append(&mut c.fd);
        g.parts.append(&mut c.parts);
        g.bo.append(&mut c.bo);
        g.ov.append(&mut c.ov);
        g.fb.append(&mut c.fb);
        g.drop_n += c.drop_n;
        g.drop_usd += c.drop_usd;
        g.keep.merge(coin, c.keep);
        for (a, b) in g.agg.iter_mut().zip(&c.agg) {
            a.add(b);
        }
    }
}

fn coin_names(ctx_dir: &Path) -> Result<BTreeSet<String>> {
    let text = std::fs::read_to_string(ctx_dir.join("windows.tsv"))
        .with_context(|| format!("read {}/windows.tsv", ctx_dir.display()))?;
    Ok(text
        .lines()
        .skip(1)
        .filter_map(|l| l.split('\t').nth(1))
        .map(str::to_string)
        .collect())
}

fn rss_gb() -> Option<f64> {
    let s = std::fs::read_to_string("/proc/self/status").ok()?;
    let kb: f64 = s
        .lines()
        .find(|l| l.starts_with("VmHWM:"))?
        .split_whitespace()
        .nth(1)?
        .parse()
        .ok()?;
    Some(kb / 1_048_576.0)
}

/// Nanoseconds since `t`, saturated into a u64 (the counters of the stage clock).
fn nanos(t: Instant) -> u64 {
    u64::try_from(t.elapsed().as_nanos()).unwrap_or(u64::MAX)
}

fn secs(ns: u64) -> f64 {
    f64_from_i64(i64::try_from(ns).unwrap_or(i64::MAX)) / 1e9
}

fn load_line() -> String {
    let cores = std::thread::available_parallelism().map_or(0, std::num::NonZeroUsize::get);
    let la = std::fs::read_to_string("/proc/loadavg")
        .ok()
        .and_then(|s| s.split_whitespace().next().map(str::to_string))
        .unwrap_or_else(|| "n/a".to_string());
    format!("load {la}/{cores} cores")
}

/// The last readable day each block had in the sequential run, where the process-wide day (`first` at the start) was lifted to the month's end of every block in turn and never lowered: block `k` read `max(first, the end of blocks 0..=k)`.
pub(super) fn block_last_days(blocks: &[Block], first: i64) -> Vec<i64> {
    let mut ld = first;
    blocks
        .iter()
        .map(|b| {
            ld = ld.max(last_day_for(b.t_hi()));
            ld
        })
        .collect()
}

/// One block of the run, loaded: the coins' windows and series, the guards passed, the coins in the order of their work (the heaviest first).
pub(super) struct Prepared {
    pub(super) coins: Vec<CoinCtx>,
    /// `order[k]` = the index in `coins` of the coin of rank `k`; `weights[k]` = the work of that coin
    pub(super) order: Vec<usize>,
    pub(super) weights: Vec<u64>,
    pub(super) n_wins: usize,
    ms1: i64,
    /// the last readable day this block had in the sequential run: `max(DAY1, the end of every block up to this one)`
    pub(super) last_day: i64,
    load_s: f64,
}

/// Loads the context of block `bi` and runs the tape guards on it. Reads no tape and touches no process-wide state: the blocks of a pass are loaded at the same time (TK-1125 engine speed).
fn prepare_block(
    plan: &Plan,
    args: &RunArgs,
    blk: &Block,
    root: &Path,
    last_day: i64,
) -> Result<Prepared> {
    let t0 = Instant::now();
    let dir = args.ctx_root.join(&blk.key);
    let mut coins = read_ctx(&dir, &args.only)?;
    // TK-1125 coin-day liquidity ban: the table is read only when a cell asks for it (`cb` != 0); a coin without a row keeps `ban = None` = banned on every day for such a cell
    if let (true, Some(bp)) = (
        plan.cells.iter().any(|c| c.ex.cb != 0),
        args.coin_ban.as_ref(),
    ) {
        let tab = read_table(bp)?;
        let top = plan
            .cells
            .iter()
            .map(|c| usize::from(c.ex.cb))
            .max()
            .unwrap_or(0);
        if top > tab.rules.len() {
            bail!(
                "a cell has cb = {top} but {} has {} rules",
                bp.display(),
                tab.rules.len()
            );
        }
        let mut none = 0usize;
        for c in &mut coins {
            c.ban = tab.by_sym.get(&c.sym).cloned();
            none += usize::from(c.ban.is_none());
        }
        eprintln!(
            "coin ban: block {}: {} coins, {none} without a row in {} (banned on every day)",
            blk.key,
            coins.len(),
            bp.display()
        );
    }
    let ms1 = blk.t_hi();
    // the tape guard (v4): no window may START after the last readable day of the tape (the engine bug: a binary that read no day after 13.11 gave 0 fills silently); a window that starts inside
    // the readable days and needs the tape past the block's last day is dropped by the engine's own rule, as in the stored calendar tables, and counted (`wins_dropped_at_tape_end`)
    let max_day = coins
        .iter()
        .flat_map(|c| c.wins.iter())
        .map(|w| w.d.div_euclid(DAY_MS))
        .max();
    if let Some(md) = max_day {
        if md > last_day {
            bail!(
                "tape guard: block {}: a window starts on day {md}, the tape's last readable day is {last_day}",
                blk.key
            );
        }
    }
    if plan.cells.iter().any(|c| c.ex.nsrc == 24)
        && coins.iter().filter(|c| c.natr24.is_empty()).count()
            > coins.iter().filter(|c| c.natr.is_empty()).count()
    {
        bail!(
            "block {}: a cell reads the 24-h NATR (nsrc=24) but the context has no `natr24/` files for every coin that has `natr/`",
            blk.key
        );
    }
    let n_wins: usize = coins.iter().map(|c| c.wins.len()).sum();
    let mut order: Vec<usize> = (0..coins.len()).collect();
    let w_of: Vec<u64> = coins.iter().map(|c| coin_weight(root, c)).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(w_of.get(i).copied().unwrap_or(0)));
    let weights = order
        .iter()
        .map(|&i| w_of.get(i).copied().unwrap_or(0))
        .collect();
    Ok(Prepared {
        coins,
        order,
        weights,
        n_wins,
        ms1,
        last_day,
        load_s: t0.elapsed().as_secs_f64(),
    })
}

/// Loads every block of the run, `threads` at a time; the first block's error (in block order) is the run's error.
pub(super) fn prepare_blocks(
    plan: &Plan,
    args: &RunArgs,
    root: &Path,
    last_days: &[i64],
) -> Result<Vec<Prepared>> {
    let next = AtomicUsize::new(0);
    let slots: Mutex<Vec<Option<Result<Prepared>>>> =
        Mutex::new((0..args.blocks.len()).map(|_| None).collect());
    std::thread::scope(|s| {
        for _ in 0..args.threads.max(1).min(args.blocks.len()) {
            s.spawn(|| loop {
                let bi = next.fetch_add(1, Ordering::SeqCst);
                let (Some(blk), Some(&ld)) = (args.blocks.get(bi), last_days.get(bi)) else {
                    break;
                };
                let r = prepare_block(plan, args, blk, root, ld);
                if let Ok(mut v) = slots.lock() {
                    if let Some(slot) = v.get_mut(bi) {
                        *slot = Some(r);
                    }
                }
            });
        }
    });
    let slots = slots
        .into_inner()
        .map_err(|_| anyhow!("a loader thread panicked"))?;
    slots
        .into_iter()
        .map(|r| r.unwrap_or_else(|| Err(anyhow!("a block was not loaded"))))
        .collect()
}

/// What the pool reports of one block: its statistics and the span of its coin jobs (seconds from the pool's start to the first start / the last end).
struct BlockOut {
    st: JobStats,
    first_start: f64,
    last_end: f64,
}

/// The coin jobs of EVERY block in one pool (TK-1125 engine speed): the jobs start in the order of their work, the heaviest first, whatever the block, so the heavy coin of a block no longer runs alone while the next block waits. The results
/// still enter the global sums in the rank of the sequential run (block by block, in the order of `Prepared::order`), through one `MergeQueue`: the float sums and the dump are byte-equal to the sequential run's.
fn run_pool(
    plan: &Plan,
    args: &RunArgs,
    root: &Path,
    ids: &HashMap<String, u16>,
    global: &Mutex<Vec<CpData>>,
    prep: &[Prepared],
    mark_rows: Option<&MarkRows>,
) -> Result<Vec<BlockOut>> {
    // the job's merge rank = its place in the sequential run
    let mut base = Vec::with_capacity(prep.len());
    let mut n_jobs = 0usize;
    for p in prep {
        base.push(n_jobs);
        n_jobs += p.order.len();
    }
    let lot_drop = args
        .lot_drop
        .as_deref()
        .map(|p| LotDrop::read(p, ids))
        .transpose()?;
    if let Some(ld) = &lot_drop {
        eprintln!("retune: lot-drop file: {} lots out", ld.len());
    }
    let jcs: Vec<JobCtx> = prep
        .iter()
        .enumerate()
        .map(|(bi, p)| JobCtx {
            plan,
            root,
            phases: &args.phases,
            blocks: &args.blocks,
            ms1: p.ms1,
            bi,
            dump_pos: args.dump_pos,
            marks_ms0: args
                .marks
                .then(|| args.blocks.first().map_or(0, Block::t_lo)),
            dump: args.dump_fills,
            overlays: !args.no_overlays,
            dump_bars: args.dump_bars && args.dump_fills,
            last_day: Some(p.last_day),
            run_last: prep.iter().map(|p| p.last_day).max(),
            lot_drop: lot_drop.as_ref(),
            mark_rows,
        })
        .collect();
    // (block, rank in the block, merge rank, work), the heaviest first; equal work keeps the sequential order
    let mut jobs: Vec<(usize, usize, usize, u64)> = Vec::with_capacity(n_jobs);
    for (bi, p) in prep.iter().enumerate() {
        for (k, &w) in p.weights.iter().enumerate() {
            jobs.push((bi, k, base.get(bi).copied().unwrap_or(0) + k, w));
        }
    }
    jobs.sort_by_key(|j| (std::cmp::Reverse(j.3), j.2));
    let next = AtomicUsize::new(0);
    let outs: Vec<Mutex<BlockOut>> = prep
        .iter()
        .map(|_| {
            Mutex::new(BlockOut {
                st: JobStats::default(),
                first_start: f64::INFINITY,
                last_end: 0.0,
            })
        })
        .collect();
    let failed: Mutex<Option<String>> = Mutex::new(None);
    let stop = AtomicBool::new(false);
    // the coins' results enter the global sums in the rank of the sequential run, not in the order the threads finish (TK-1125 engine speed-up: the float sums `end_net`, `netted_net`, `sum_net` were added in finish order, so two runs
    // of one binary differed in their last digits); a finished coin waits in its slot until every coin before it is in
    let ready: Mutex<MergeQueue<(u16, Vec<CoinCp>)>> = Mutex::new(MergeQueue::new(n_jobs));
    let (job_ns, merge_ns) = (AtomicU64::new(0), AtomicU64::new(0));
    // per worker: when it ran out of jobs (seconds from the start of the pool), per coin job: its seconds - the tail of the pool
    let t_pool = Instant::now();
    let ends: Mutex<Vec<f64>> = Mutex::new(Vec::new());
    let coin_s: Mutex<Vec<(String, f64, usize)>> = Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..args.threads.max(1) {
            s.spawn(|| loop {
                if stop.load(Ordering::Relaxed) {
                    break;
                }
                let n = next.fetch_add(1, Ordering::SeqCst);
                let Some(&(bi, k, g, _)) = jobs.get(n) else {
                    if let Ok(mut e) = ends.lock() {
                        e.push(t_pool.elapsed().as_secs_f64());
                    }
                    break;
                };
                let (Some(p), Some(jc)) = (prep.get(bi), jcs.get(bi)) else {
                    break;
                };
                let Some(c) = p.order.get(k).and_then(|&i| p.coins.get(i)) else {
                    break;
                };
                let Some(&cid) = ids.get(&c.sym) else {
                    if let Ok(mut f) = failed.lock() {
                        *f = Some(format!("coin {} has no id", c.sym));
                    }
                    break;
                };
                // a panic in the job or in its merge is the run's error naming the block and the coin (TK-1125 loud failure), never a coin quietly missing from the book
                let r = catch_job(|| {
                    let t_job = Instant::now();
                    let start = t_pool.elapsed().as_secs_f64();
                    let (cps, st) = run_coin_job(jc, c, cid);
                    let end = t_pool.elapsed().as_secs_f64();
                    job_ns.fetch_add(nanos(t_job), Ordering::Relaxed);
                    if let Ok(mut v) = coin_s.lock() {
                        v.push((c.sym.clone(), end - start, c.wins.len()));
                    }
                    let t_mg = Instant::now();
                    if let Ok(mut q) = ready.lock() {
                        for (cid, cps) in q.put(g, (cid, cps)) {
                            if let Ok(mut gl) = global.lock() {
                                merge_coin(&mut gl, cps, cid, &args.blocks);
                            }
                        }
                    }
                    merge_ns.fetch_add(nanos(t_mg), Ordering::Relaxed);
                    if let Some(Ok(mut o)) = outs.get(bi).map(Mutex::lock) {
                        o.st.add(&st);
                        o.first_start = o.first_start.min(start);
                        o.last_end = o.last_end.max(end);
                    }
                });
                if let Err(t) = r {
                    let key = args.blocks.get(bi).map_or("?", |b| b.key.as_str());
                    if let Ok(mut f) = failed.lock() {
                        if f.is_none() {
                            *f = Some(format!("block {key}, coin {}: panicked: {t}", c.sym));
                        }
                    }
                    stop.store(true, Ordering::Relaxed);
                    break;
                }
            });
        }
    });
    stageclock::lap("coin_loop");
    if let (Ok(e), Ok(mut v)) = (ends.lock(), coin_s.lock()) {
        let t_end = t_pool.elapsed().as_secs_f64();
        let tail: f64 = e.iter().map(|x| t_end - x).sum();
        v.sort_by(|a, b| b.1.total_cmp(&a.1));
        let top: Vec<String> = v
            .iter()
            .take(4)
            .map(|(n, t, w)| format!("{n} {t:.1} s/{w} win"))
            .collect();
        eprintln!(
            "retune: pool: {n_jobs} coin jobs of {} blocks, {t_end:.1} s, tail idle {tail:.1} thread-s of {:.1}, coin jobs {:.1} thread-s, merge (lock wait included) {:.1} thread-s, slowest: {}",
            prep.len(),
            t_end * f64::from(u32::try_from(e.len()).unwrap_or(1)),
            secs(job_ns.load(Ordering::Relaxed)),
            secs(merge_ns.load(Ordering::Relaxed)),
            top.join(", ")
        );
    }
    if let Ok(f) = failed.lock() {
        if let Some(m) = f.as_ref() {
            bail!("{m}");
        }
    }
    // every rank must have drained into the global sums: a skipped coin is an error, never a quiet hole in the book
    let q = ready
        .into_inner()
        .map_err(|_| anyhow!("a worker thread panicked"))?;
    if let Some(k) = q.missing() {
        bail!(
            "merge queue: coin rank {k} of {n_jobs} never finished, its results and every later rank's were not merged"
        );
    }
    let mut res = Vec::with_capacity(prep.len());
    for (p, o) in prep.iter().zip(outs) {
        let o = o
            .into_inner()
            .map_err(|_| anyhow!("a worker thread panicked"))?;
        let key = args.blocks.get(res.len()).map_or("?", |b| b.key.as_str());
        if p.n_wins > 0 && o.st.decode <= 0.0 {
            bail!(
                "tape guard: block {key}: {} windows decoded in 0 s",
                p.n_wins
            );
        }
        if !o.st.holes.is_empty() {
            bail!(
                "tape guard: block {key}: {} windows have no tape inside the readable days, e.g. {}",
                o.st.holes.len(),
                o.st.holes.join("; ")
            );
        }
        res.push(o);
    }
    Ok(res)
}

/// `alpha-wickentry retune run`.
/// `ma=a` / `ma=b`: every coin's mark rows (an empty list for a coin with no file); a cell that needs them and no directory is a fault.
fn load_mark_rows(plan: &Plan, dirs: &[PathBuf], syms: &[String]) -> Result<Option<MarkRows>> {
    if !plan.cells.iter().any(|c| c.ex.blow.gate.needs_rows()) {
        return Ok(None);
    }
    ensure!(
        !dirs.is_empty() && dirs.iter().all(|d| d.is_dir()),
        "a cell with `ma=a` / `ma=b` needs `--mark-rows`, the directories of the mark rows: {dirs:?}"
    );
    let mut out = MarkRows::new();
    let (mut coins, mut n) = (0usize, 0usize);
    for sym in syms {
        let rows = crate::wickentry::markgate::load(dirs, sym)?;
        coins += usize::from(!rows.is_empty());
        n += rows.len();
        out.insert(sym.clone(), rows.into());
    }
    eprintln!(
        "retune: mark rows: {n} rows of {coins} coins of {}",
        syms.len()
    );
    Ok(Some(out))
}

pub fn run(args: &RunArgs) -> Result<()> {
    let t_all = Instant::now();
    stageclock::start();
    if args.marks && args.dump_pos {
        bail!("--marks and --dump-pos both write `positions.tsv`: ask for one at a time");
    }
    if let Some(s) = args.timeout_s {
        set_timeout_ms(i64::from(s) * 1000);
    }
    if args.dump_fills && !args.marks {
        bail!(
            "--dump-fills needs --marks (the positions and their labels come from the marks pass)"
        );
    }
    if args.dump_bars && !args.dump_fills {
        bail!("--dump-bars needs --dump-fills (the bars are cut around the lots of the dump)");
    }
    if args.lot_drop.is_some() && !args.marks {
        bail!("--lot-drop-file needs --marks (the filter acts in the risk step: marks, risk and the dump)");
    }
    let cells = read_cells(&args.cells)?;
    let plan = plan_cells(&cells)?;
    if !args.dump_fills && plan.cells.iter().any(|c| c.ex.macd.rr.on()) {
        bail!("cells with rt / rx need --marks --dump-fills: their tables (rr-*.tsv) are cut from the dumped lots");
    }
    if plan.cells.iter().any(|c| c.ex.cb != 0) && args.coin_ban.is_none() {
        bail!("a cell has the liquidity-ban key `cb` != 0: --coin-ban-file <ban.tsv> (from `retune coin-ban`) is required");
    }
    let crossed_flights: Vec<i64> = plan
        .cells
        .iter()
        .filter(|c| c.ex.blow.bx == 4)
        .map(|c| c.ex.blow.flight_ms)
        .collect();
    let days = (
        args.blocks.first().map_or(0, |b| b.lo),
        args.blocks.last().map_or(0, |b| b.hi),
    );
    crate::wickentry::crossed::check(
        &crossed_flights,
        crate::wickentry::crossed::head(),
        days,
        args.crossed_first_pass,
    )?;
    let nph = args.phases.len();
    let ncp = plan.cells.len() * nph;
    let root = args.root.clone().unwrap_or_else(default_root);
    std::fs::create_dir_all(&args.out)?;
    // coin ids follow the names, so "the lowest id" is "the first by name"
    let mut names: BTreeSet<String> = BTreeSet::new();
    for b in &args.blocks {
        names.extend(coin_names(&args.ctx_root.join(&b.key))?);
    }
    let syms: Vec<String> = names.into_iter().collect();
    let mark_rows = load_mark_rows(&plan, &args.mark_rows, &syms)?;
    let ids: HashMap<String, u16> = syms
        .iter()
        .enumerate()
        .map(|(i, s)| Ok((s.clone(), u16::try_from(i)?)))
        .collect::<Result<_>>()?;
    let nb = args.blocks.len();
    let global: Mutex<Vec<CpData>> = Mutex::new(
        (0..ncp)
            .map(|_| CpData {
                pos: Vec::new(),
                nat: Vec::new(),
                wnat: Vec::new(),
                ev: Vec::new(),
                agg: vec![LotAgg::default(); nb],
                max_lots: vec![(0, 0); nb],
                mk: Vec::new(),
                pm: Vec::new(),
                el: Vec::new(),
                mg: MarginOut::default(),
                rk: RiskOut::default(),
                fd: Vec::new(),
                parts: Vec::new(),
                bo: Vec::new(),
                ov: Vec::new(),
                fb: Vec::new(),
                drop_n: 0,
                drop_usd: 0.0,
                keep: KeepTotal::default(),
            })
            .collect(),
    );
    // the last readable day of every block as the sequential run had it: the process-wide day is lifted to each block's month end in turn (never lowered), so block k read `max(DAY1, the end of blocks 0..=k)`
    let last_days = block_last_days(&args.blocks, last_readable_day());
    for blk in &args.blocks {
        extend_last_day_to_month(blk.t_hi());
    }
    stageclock::lap("setup");
    let prep = prepare_blocks(&plan, args, &root, &last_days)?;
    stageclock::lap("ctx_load");
    for (blk, p) in args.blocks.iter().zip(&prep) {
        eprintln!(
            "retune: block {}: {} coins, {} windows, {} cells x {} phases, {} threads, context loaded in {:.2} s",
            blk.key,
            p.coins.len(),
            p.n_wins,
            plan.cells.len(),
            args.phases.len(),
            args.threads,
            p.load_s
        );
    }
    let outs = run_pool(&plan, args, &root, &ids, &global, &prep, mark_rows.as_ref())?;
    let mut ctx_json: Vec<serde_json::Value> = Vec::new();
    let mut total = JobStats::default();
    let mut n_windows = 0usize;
    for ((blk, p), o) in args.blocks.iter().zip(&prep).zip(&outs) {
        let (st, nw) = (&o.st, p.n_wins);
        let wall = (o.last_end - o.first_start).max(0.0);
        eprintln!(
            "retune: block {} done: coin jobs {:.1} s to {:.1} s into the pool ({}, rss {:.2} GB)",
            blk.key,
            o.first_start,
            o.last_end,
            load_line(),
            rss_gb().unwrap_or(f64::NAN)
        );
        ctx_json.push(serde_json::json!({
            "block": blk.key, "windows": nw, "wins_ran": st.wins[0], "wins_tape_missing": st.wins[1], "wins_short": st.wins[2],
            "wins_no_ladder": st.wins[4], "wins_floor_unknown": st.wins_floor_nan, "cells_skipped_floor_unknown": st.cell_floor_skips, "wins_dropped_at_tape_end": st.edge, "wins_run_by_ladder_free_cells_only": st.wins_free_only,
            "decode_s": st.decode, "tape_arrays_s": st.tape_arrays, "filter_s": st.filter, "cell_s": st.cell,
            "cell_calls": st.n_r2 + st.n_r3, "cell_runs_with_fills_or_armed": st.n_ran, "wall_s": wall, "load_s": p.load_s,
        }));
        total.add(st);
        n_windows += nw;
    }
    let compute_s = t_all.elapsed().as_secs_f64();
    stageclock::lap("block_checks");
    let mut cps = global
        .into_inner()
        .map_err(|_| anyhow!("a worker thread panicked"))?;
    // distinct fill sets (counts and fingerprints only)
    let fp_of = |g: &CpData| -> u64 { g.agg.iter().fold(0u64, |h, a| mix(h, a.fp_in)) };
    let mut distinct_cp: HashSet<u64> = HashSet::new();
    let mut distinct_cell: HashSet<u64> = HashSet::new();
    for chunk in cps.chunks(nph.max(1)) {
        distinct_cell.insert(chunk.iter().fold(0u64, |h, g| mix(h, fp_of(g))));
        for g in chunk {
            distinct_cp.insert(fp_of(g));
        }
    }
    let distinct_canon = cells
        .iter()
        .map(|c| c.1.as_str())
        .collect::<HashSet<_>>()
        .len();
    let mut json = serde_json::json!({
        "stage": args.stage, "pilot": args.pilot, "cells": plan.cells.len(), "cells_r3": plan.n_r3, "cells_r2": plan.cells.len() - plan.n_r3,
        "phases": args.phases, "blocks": args.blocks.iter().map(|b| b.key.clone()).collect::<Vec<_>>(),
        "threads": args.threads, "cores": std::thread::available_parallelism().map_or(0, std::num::NonZeroUsize::get),
        "filter_groups": plan.groups.len(), "distinct_canon": distinct_canon,
        "distinct_fp_cell_parts": distinct_cp.len(), "cell_parts": ncp, "distinct_fp_cells": distinct_cell.len(),
        "distinct_share_cell_parts": f64_from_usize(distinct_cp.len()) / f64_from_usize(ncp.max(1)),
        "windows": n_windows, "contexts": ctx_json, "compute_s": compute_s,
        "thread_s": {"decode": total.decode, "tape_arrays": total.tape_arrays, "filter": total.filter, "cell": total.cell},
        "cell_calls": {"r3": total.n_r3, "r2": total.n_r2},
        "cell_us_per_call": {
            "r3": if total.n_r3 > 0 { 1e6 * total.cell_r3 / f64_from_i64(i64::try_from(total.n_r3).unwrap_or(1)) } else { 0.0 },
            "r2": if total.n_r2 > 0 { 1e6 * total.cell_r2 / f64_from_i64(i64::try_from(total.n_r2).unwrap_or(1)) } else { 0.0 },
        },
        "rss_peak_gb": rss_gb(), "load": load_line(),
        "guard": {"last_readable_day": last_readable_day(), "tape_missing_inside_readable_days": 0, "wins_dropped_at_tape_end": total.edge},
    });
    if args.pilot {
        let wall = t_all.elapsed().as_secs_f64();
        if let Some(o) = json.as_object_mut() {
            o.insert("wall_s".into(), serde_json::json!(wall));
            o.insert(
                "cells_months_per_s".into(),
                serde_json::json!(f64_from_usize(plan.cells.len() * nb) / wall),
            );
            o.insert("stages_s".into(), stageclock::json());
        }
        std::fs::write(
            args.out.join("run.json"),
            serde_json::to_string_pretty(&json)?,
        )?;
        println!("{}", serde_json::to_string(&json)?);
        return Ok(());
    }
    if args.marks {
        let t_m = Instant::now();
        write_marks(args, &plan, &mut cps, &syms)?;
        eprintln!(
            "retune: marks.tsv written in {:.1} s",
            t_m.elapsed().as_secs_f64()
        );
    }
    // the book: one row per (cell, phase, block)
    let t_fin = Instant::now();
    let nthreads = args.threads.max(1);
    let per = ncp.div_ceil(nthreads).max(1);
    let mut lines: Vec<(Vec<String>, Vec<String>)> = Vec::new();
    let blocks = &args.blocks;
    let (phases, d0) = (&args.phases, args.d0);
    let syms_ref = &syms;
    let plan_ref = &plan;
    std::thread::scope(|s| {
        let mut handles = Vec::new();
        for (ti, part) in cps.chunks_mut(per).enumerate() {
            handles.push(s.spawn(move || {
                let mut out: Vec<(Vec<String>, Vec<String>)> = Vec::with_capacity(part.len());
                for (k, g) in part.iter_mut().enumerate() {
                    let cpi = ti * per + k;
                    g.pos.sort_by_key(|p| (p.t_close, p.coin));
                    g.ev.sort_unstable();
                    let cell_ix = cpi / nph.max(1);
                    let id = plan_ref.cells.get(cell_ix).map_or(0, |c| c.id);
                    let ph = phases.get(cpi % nph.max(1)).copied().unwrap_or(0);
                    let mut ls = Vec::with_capacity(blocks.len());
                    for (bi, blk) in blocks.iter().enumerate() {
                        let agg = g.agg.get(bi).cloned().unwrap_or_default();
                        let ml = g.max_lots.get(bi).copied().unwrap_or((0, 0));
                        let row = block_row(&BlockIn {
                            blk,
                            pos: &g.pos,
                            ev: &g.ev,
                            agg: &agg,
                            max_lots: ml,
                            syms: syms_ref,
                            d0,
                        });
                        ls.push(row_line(id, ph, &blk.key, &row));
                    }
                    // the per-coin nets of the pooled tune span and of every block (`coin3.tsv`)
                    let mut c3 = Vec::with_capacity(blocks.len() + 1);
                    let tune = coin3(&g.pos, |t| block_of(blocks, t).is_some(), syms_ref);
                    c3.push(coin3_line(id, ph, "tune", &tune));
                    for blk in blocks {
                        let c = coin3(&g.pos, |t| t >= blk.t_lo() && t < blk.t_hi(), syms_ref);
                        c3.push(coin3_line(id, ph, &blk.key, &c));
                    }
                    out.push((ls, c3));
                }
                out
            }));
        }
        for h in handles {
            if let Ok(v) = h.join() {
                lines.extend(v);
            }
        }
    });
    stageclock::lap("book_rows");
    let mut text = format!(
        "# d0={} blocks={} phases={} stage={} schema=3\n{}\n",
        args.d0,
        args.blocks
            .iter()
            .map(|b| b.key.as_str())
            .collect::<Vec<_>>()
            .join(","),
        args.phases
            .iter()
            .map(i64::to_string)
            .collect::<Vec<_>>()
            .join(","),
        args.stage,
        header_line()
    );
    let mut n_rows = 0usize;
    let mut c3text = format!("{COIN3_HEAD}\n");
    for (ls, c3) in &lines {
        for l in ls {
            text.push_str(l);
            text.push('\n');
            n_rows += 1;
        }
        for l in c3 {
            c3text.push_str(l);
            c3text.push('\n');
        }
    }
    if n_rows != ncp * nb {
        bail!("book: {n_rows} rows written, {} expected", ncp * nb);
    }
    std::fs::write(args.out.join("book.tsv"), text)?;
    std::fs::write(args.out.join("coin3.tsv"), c3text)?;
    if plan.keeping {
        let mut ktext = String::from(keep::HEAD);
        let mut peaks = String::from(keep::PEAKS_HEAD);
        let mut firsts = String::from(keep::FIRST_HEAD);
        for (cpi, g) in cps.iter_mut().enumerate() {
            let id = plan.cells.get(cpi / nph).map_or(0, |c| c.id);
            let ph = args.phases.get(cpi % nph).copied().unwrap_or(0);
            g.keep
                .write(id, ph, &syms, &mut ktext, &mut peaks, &mut firsts);
        }
        std::fs::write(args.out.join("keep.tsv"), ktext)?;
        std::fs::write(args.out.join("msg-peaks.tsv"), peaks)?;
        std::fs::write(args.out.join("first-lots.tsv"), firsts)?;
    }
    stageclock::lap("book_write");
    if args.dump_pos {
        let mut ptxt = String::from(
            "cell\tphase\tblock\tcoin\tt_in\tt_close\tusd\tnatr3_pct\tnatr24_pct\trank\n",
        );
        for (cpi, g) in cps.iter_mut().enumerate() {
            g.nat.sort_by_key(|n| (n.t_close, n.coin, n.t_in));
            let id = plan.cells.get(cpi / nph.max(1)).map_or(0, |c| c.id);
            let ph = args.phases.get(cpi % nph.max(1)).copied().unwrap_or(0);
            for n in &g.nat {
                let blk = block_of(&args.blocks, n.t_close)
                    .and_then(|k| args.blocks.get(k))
                    .map_or("-", |b| b.key.as_str());
                let sym = syms.get(usize::from(n.coin)).map_or("?", String::as_str);
                ptxt.push_str(&format!(
                    "{id}\t{ph}\t{blk}\t{sym}\t{}\t{}\t{:.6}\t{:.6}\t{:.6}\t{}\n",
                    n.t_in, n.t_close, n.usd, n.n3, n.n24, n.rank
                ));
            }
        }
        std::fs::write(args.out.join("positions.tsv"), ptxt)?;
        let mut wtxt = String::from(
            "cell\tphase\tblock\tcoin\tD\twend\tstatus\tarmed_s\tnatr3_pct\tnatr24_pct\tfills\n",
        );
        for (cpi, g) in cps.iter_mut().enumerate() {
            g.wnat.sort_by_key(|n| (n.bi, n.coin, n.d));
            let id = plan.cells.get(cpi / nph.max(1)).map_or(0, |c| c.id);
            let ph = args.phases.get(cpi % nph.max(1)).copied().unwrap_or(0);
            for n in &g.wnat {
                let blk = args.blocks.get(n.bi).map_or("-", |b| b.key.as_str());
                let sym = syms.get(usize::from(n.coin)).map_or("?", String::as_str);
                wtxt.push_str(&format!(
                    "{id}\t{ph}\t{blk}\t{sym}\t{}\t{}\t{}\t{}\t{:.6}\t{:.6}\t{}\n",
                    n.d, n.wend, n.status, n.n_arm, n.n3, n.n24, n.n_fills
                ));
            }
        }
        std::fs::write(args.out.join("windows-nat.tsv"), wtxt)?;
    }
    crate::wickentry::crossed::check_hits(
        &crossed_flights,
        crate::wickentry::crossed::hits(),
        args.crossed_first_pass,
    )?;
    std::fs::copy(&args.cells, args.out.join("cells.tsv"))?;
    let wall = t_all.elapsed().as_secs_f64();
    if let Some(o) = json.as_object_mut() {
        o.insert(
            "finalize_s".into(),
            serde_json::json!(t_fin.elapsed().as_secs_f64()),
        );
        o.insert("wall_s".into(), serde_json::json!(wall));
        o.insert(
            "cells_months_per_s".into(),
            serde_json::json!(f64_from_usize(plan.cells.len() * nb) / wall),
        );
        o.insert("rows".into(), serde_json::json!(n_rows));
        stageclock::lap("finalize_files");
        o.insert("stages_s".into(), stageclock::json());
    }
    stageclock::print(args.threads);
    std::fs::write(
        args.out.join("run.json"),
        serde_json::to_string_pretty(&json)?,
    )?;
    println!("{}", serde_json::to_string(&json)?);
    Ok(())
}
