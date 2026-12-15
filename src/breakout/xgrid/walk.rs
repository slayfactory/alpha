//! TK-1108: the portfolio walk over the per-signal outcomes of one exit config (the engine's `Book`: coin busy, cooldown, coin and common stop series, level used up, places) and the
//! per-variant metrics: net % by month (16 buckets + the 17th), stops n × L, small minuses n × S, wins n × W, worst month, months below 0.

use super::kernel::{sig_out, ExitC, Kernel, RuleTab, SigOut};
use super::table::{Table, F_DROPPED, F_OWNED, F_WOULD};
use crate::breakout::data::MIN_MS;
use crate::breakout::params::Params;
use anyhow::{bail, Result};
use std::collections::VecDeque;

pub const NB: usize = 17;
/// The last owned day of the 16 monthly buckets (13.11.2026); days after it up to the isolation line are the 17th bucket.
pub const LAST_DAY: (i32, u32, u32) = (2026, 11, 13);
pub const U_HI: (i32, u32, u32) = (2026, 12, 10);

/// Portfolio keys of the supported set, compiled (ms).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PortC {
    pub cool_ms: i64,
    pub m_stops: u32,
    pub mm_ms: i64,
    pub s_glob: u32,
    pub w_ms: i64,
    pub ww_ms: i64,
    pub p: u32,
    pub reentry: u8,
    pub busy: bool,
    /// `fu` (TK-870): a dropped candidate that would have traded uses its level up.
    pub fu: bool,
    /// The entry config of the run (TK-1112, the mask axis `en`): the index into `View::masks` of the rows this config walks; 0 when the table is one config's own.
    pub mask: u16,
}

impl PortC {
    pub fn new(p: &Params) -> Result<PortC> {
        let pc = &p.port;
        if pc.zn != 0 || pc.sre != 0 || pc.pr != 0 || pc.pw_ms != 0 {
            bail!("zn / sre / pr / pw are not representable");
        }
        if pc.reentry > 2 {
            bail!("reentry {} not representable", pc.reentry);
        }
        Ok(PortC {
            cool_ms: pc.cool_min as i64 * MIN_MS,
            m_stops: pc.m_stops as u32,
            mm_ms: pc.mm_min as i64 * MIN_MS,
            s_glob: pc.s_glob as u32,
            w_ms: pc.w_min as i64 * MIN_MS,
            ww_ms: pc.ww_min as i64 * MIN_MS,
            p: pc.p as u32,
            reentry: pc.reentry,
            busy: pc.busy,
            fu: p.filt.fu,
            mask: 0,
        })
    }
}

/// A table with what the evaluator derives once: the month bucket of each signal.
pub struct View {
    pub tb: Table,
    pub bucket: Vec<u8>,
    pub nsym: usize,
    pub nkid: usize,
    pub t0: i64,
    pub name: String,
    /// The rule columns of the window (empty when the table has no `xcols`).
    pub rules: RuleTab,
    /// The entry configs of a batch seen through its superset table (`tb`), one list per config of the run (`PortC::mask`): the rows of the config's own table in the order of the union, each as
    /// `row << 2 | state` (`MR_*`). Empty — `tb` is one config's table and the walk takes every row.
    pub masks: Vec<Vec<u32>>,
    /// The rows a `from=` entry's filter dropped, per entry config of the run (TK-1112 part D, `signull.rs`): bit `r` of `filt[e]` is set when the filter put `MR_DROP | MR_WOULD` on row `r` of the
    /// list `masks[e]` (it had neither bit); empty for an entry that is a batch config and for a run without entry configs.
    pub filt: Vec<Vec<u64>>,
}

/// State bits of a mask row: bit 0 — the config has the signal as a dropped candidate (`F_DROPPED`), bit 1 — and it would have traded (`F_WOULD`). 0 — the full row.
pub const MR_DROP: u32 = 1;
pub const MR_WOULD: u32 = 2;

/// Month bucket of an epoch day: 0..16 = 2025-08 … 2026-11 (to 13.11.2026), 16 = the 17th bucket, 255 = outside.
pub fn bucket_of(epoch_day: i32) -> u8 {
    let base = chrono::NaiveDate::from_ymd_opt(1970, 1, 1).unwrap_or_default();
    let Some(d) = base.checked_add_signed(chrono::Duration::days(i64::from(epoch_day))) else {
        return 255;
    };
    use chrono::Datelike;
    let last = chrono::NaiveDate::from_ymd_opt(LAST_DAY.0, LAST_DAY.1, LAST_DAY.2).unwrap_or(d);
    let hi = chrono::NaiveDate::from_ymd_opt(U_HI.0, U_HI.1, U_HI.2).unwrap_or(d);
    let start = chrono::NaiveDate::from_ymd_opt(2025, 8, 1).unwrap_or(d);
    if d < start || d > hi {
        return 255;
    }
    if d > last {
        return 16;
    }
    ((d.year() - 2025) * 12 + d.month() as i32 - 8) as u8
}

impl View {
    pub fn new(tb: Table) -> View {
        let nsym = tb
            .sigs
            .iter()
            .map(|s| usize::from(s.sym) + 1)
            .max()
            .unwrap_or(0);
        let nkid = tb
            .sigs
            .iter()
            .map(|s| s.kid as usize + 1)
            .max()
            .unwrap_or(0);
        let bucket = tb
            .sigs
            .iter()
            .map(|s| {
                if s.flags & F_OWNED != 0 {
                    bucket_of(s.ent_day)
                } else {
                    255
                }
            })
            .collect();
        let t0 = tb.meta.t0_epoch_ms;
        let name = tb.meta.window.clone();
        View {
            tb,
            bucket,
            nsym,
            nkid,
            t0,
            name,
            rules: RuleTab::default(),
            masks: Vec::new(),
            filt: Vec::new(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct VarOut {
    pub id: u64,
    pub net: [f64; NB],
    pub n: [u32; 3],
    pub sum: [f64; 3],
    pub ntr: u32,
    pub unres: u32,
    /// Variants with exactly these metrics (a margin box of the portfolio grid; 1 for a single variant).
    pub cells: u64,
}

impl Default for VarOut {
    fn default() -> VarOut {
        VarOut {
            id: 0,
            net: [0.0; NB],
            n: [0; 3],
            sum: [0.0; 3],
            ntr: 0,
            unres: 0,
            cells: 1,
        }
    }
}

impl VarOut {
    /// Σ over the 16 monthly buckets, % of the 500 $ stake.
    pub fn sum16(&self) -> f64 {
        self.net[..16].iter().sum()
    }
    pub fn worst(&self) -> f64 {
        self.net[..16].iter().copied().fold(f64::INFINITY, f64::min)
    }
    pub fn neg_months(&self) -> u32 {
        self.net[..16].iter().filter(|&&x| x < 0.0).count() as u32
    }
}

#[derive(Clone, Copy, Debug)]
struct Open {
    exit_ms: i64,
    sym: u16,
    stop: bool,
    kid: u32,
}

#[derive(Clone, Copy, Debug)]
struct Tr {
    ent: i64,
    ext: i64,
    sym: u16,
    bucket: u8,
    stop: bool,
    net: f64,
}

/// «No such event yet» for a time kept in `Scratch` (far enough below every time, no overflow on `+ pause`).
const NONE_T: i64 = i64::MIN / 4;

/// Numeric portfolio keys with a threshold effect: the axes of a margin box (`Margin`).
pub const AX_C: usize = 0;
pub const AX_M: usize = 1;
pub const AX_MM: usize = 2;
pub const AX_SG: usize = 3;
pub const AX_W: usize = 4;
pub const AX_WW: usize = 5;
pub const AX_P: usize = 6;
pub const NAX: usize = 7;

/// The region of the numeric portfolio keys (in the units of `PortC`: ms for `c mm w ww`, counts for `m s_glob p`) inside which a walk takes every decision the same way. Every comparison
/// of a key against the state of the walk narrows its bounds (`x ≥ th` true: `lo ≥ th`; false: `hi ≤ th − 1`); a decision that is a rejection by several conditions narrows only by the first of
/// them, so for any joint move of the keys inside the box that condition (or, for an acceptance, every condition) keeps its value: the trajectory, hence every metric, is the same.
#[derive(Clone, Copy, Debug)]
pub struct Margin {
    pub lo: [i64; NAX],
    pub hi: [i64; NAX],
}

impl Margin {
    pub fn open() -> Margin {
        Margin {
            lo: [i64::MIN; NAX],
            hi: [i64::MAX; NAX],
        }
    }
}

/// Scratch of one worker: reused between variants, no allocation per variant after the first.
pub struct Scratch {
    busy: Vec<bool>,
    /// Exit time of the coin's last closed trade (cooldown starts there).
    last_exit: Vec<i64>,
    /// Exit time of the stop that started the coin's pause (`mm`).
    cp_base: Vec<i64>,
    streak: Vec<u32>,
    consumed: Vec<u32>,
    gen: u32,
    touched: Vec<u16>,
    gstops: VecDeque<i64>,
    /// Exit time of the stop that started the common pause (`ww`).
    gp_base: i64,
    open: Vec<Open>,
    trades: Vec<Tr>,
    /// Bounds of the key region of the last walk (`walk` narrows them; `Margin::open()` before the first window).
    pub mg: Margin,
    /// Every trade the walk accepts (all windows' signals, owned or not), for the trade-by-trade parity (`xgrid parity`); `None` — off.
    pub trace: Option<Vec<TraceRow>>,
}

/// One accepted trade of the walk.
#[derive(Clone, Debug)]
pub struct TraceRow {
    pub sym: u16,
    pub level: u32,
    pub sig_ms: i64,
    pub entry_ms: i64,
    pub out: SigOut,
}

impl Scratch {
    pub fn new(views: &[View]) -> Scratch {
        let nsym = views.iter().map(|v| v.nsym).max().unwrap_or(0);
        let nkid = views.iter().map(|v| v.nkid).max().unwrap_or(0);
        Scratch {
            busy: vec![false; nsym],
            last_exit: vec![NONE_T; nsym],
            cp_base: vec![NONE_T; nsym],
            streak: vec![0; nsym],
            consumed: vec![0; nkid],
            gen: 1,
            touched: Vec::new(),
            gstops: VecDeque::new(),
            gp_base: NONE_T,
            open: Vec::new(),
            trades: Vec::new(),
            mg: Margin::open(),
            trace: None,
        }
    }
}

/// First-come state across windows (the reader's `fc`: one place, a trade enters only if the previous accepted one has exited).
#[derive(Clone, Copy, Debug)]
pub struct Fc {
    pub on: bool,
    pub busy_until: i64,
}

#[inline]
fn close_due<const REC: bool>(sc: &mut Scratch, t: i64, pc: &PortC) {
    while !sc.open.is_empty() && sc.open[0].exit_ms <= t {
        let o = sc.open.remove(0);
        let si = usize::from(o.sym);
        sc.busy[si] = false;
        sc.last_exit[si] = o.exit_ms;
        if o.stop {
            if pc.reentry == 1 {
                sc.consumed[o.kid as usize] = sc.gen;
            }
            sc.streak[si] += 1;
            let k = i64::from(sc.streak[si]);
            let hit = k >= i64::from(pc.m_stops);
            if REC {
                if hit {
                    // `m ≤ k` (and `m ≥ 1` always): record as the negation of `m > k`
                    sc.mg.hi[AX_M] = sc.mg.hi[AX_M].min(k);
                } else {
                    sc.mg.lo[AX_M] = sc.mg.lo[AX_M].max(k + 1);
                }
            }
            if hit {
                sc.cp_base[si] = o.exit_ms;
                sc.streak[si] = 0;
            }
            sc.gstops.push_back(o.exit_ms);
            while let Some(&f) = sc.gstops.front() {
                let d = o.exit_ms - f;
                let pop = pc.w_ms <= d;
                if REC {
                    // `w ≤ d` popped; otherwise `w ≥ d + 1`
                    if pop {
                        sc.mg.hi[AX_W] = sc.mg.hi[AX_W].min(d);
                    } else {
                        sc.mg.lo[AX_W] = sc.mg.lo[AX_W].max(d + 1);
                    }
                }
                if pop {
                    sc.gstops.pop_front();
                } else {
                    break;
                }
            }
            let n = sc.gstops.len() as i64;
            let hit_g = n >= i64::from(pc.s_glob);
            if REC {
                if hit_g {
                    sc.mg.hi[AX_SG] = sc.mg.hi[AX_SG].min(n);
                } else {
                    sc.mg.lo[AX_SG] = sc.mg.lo[AX_SG].max(n + 1);
                }
            }
            if hit_g {
                if REC {
                    if pc.ww_ms > 0 {
                        sc.mg.lo[AX_WW] = sc.mg.lo[AX_WW].max(1);
                    } else {
                        sc.mg.hi[AX_WW] = sc.mg.hi[AX_WW].min(0);
                    }
                }
                if pc.ww_ms > 0 {
                    sc.gp_base = o.exit_ms;
                }
                sc.gstops.clear();
            }
        } else {
            sc.streak[si] = 0;
        }
    }
}

/// What the portfolio walk reads of a signal's outcome, in 16 bytes (the 80 of `SigOut`): the exit ms shifted left by two with the stop and unresolved flags in the low bits, and the net money. A
/// block's buffers are written lot by lot and read walk by walk, so their size is memory traffic.
#[derive(Clone, Copy, Debug, Default)]
pub struct Wo {
    x: i64,
    pub net: f64,
}

impl Wo {
    #[inline(always)]
    pub fn of(o: &SigOut) -> Wo {
        Wo {
            x: (o.exit_all << 2) | i64::from(o.stop) | (i64::from(o.unres) << 1),
            net: o.net,
        }
    }

    #[inline(always)]
    pub fn exit_all(&self) -> i64 {
        self.x >> 2
    }

    #[inline(always)]
    pub fn stop(&self) -> bool {
        self.x & 1 != 0
    }

    #[inline(always)]
    pub fn unres(&self) -> bool {
        self.x & 2 != 0
    }
}

/// The outcomes of the signals of one window under one exit config, computed when the walk first accepts a signal (`gen` stamps the exit config; a stamp equal to it = computed). With `eager`
/// every outcome was computed up front (rung 8: the buffer holds all of them, no stamp is kept). The outcome of signal `i` is `outs[i * stride + col]`: a buffer of one config has stride 1,
/// the block matrix of rung 9 has one row per signal and a column per config. With `full` the whole `SigOut` is kept too (the trace of `trace_csv`).
pub struct LazyOuts<'a> {
    pub c: &'a ExitC,
    pub tb: &'a Table,
    pub seg: Kernel,
    pub rules: &'a RuleTab,
    pub outs: &'a mut [Wo],
    pub stride: usize,
    pub col: usize,
    pub stamp: &'a mut [u32],
    pub gen: u32,
    pub memo: &'a super::kernel::Memo2,
    pub full: Option<&'a mut [SigOut]>,
    pub eager: bool,
}

impl LazyOuts<'_> {
    #[inline]
    pub fn get(&mut self, i: usize) -> Wo {
        let at = i * self.stride + self.col;
        if !self.eager && self.stamp[i] != self.gen {
            let so = sig_out(
                self.c,
                self.tb,
                &self.tb.sigs[i],
                self.seg,
                self.rules.at(self.c.rule, i),
                self.memo,
            );
            self.outs[at] = Wo::of(&so);
            if let Some(f) = self.full.as_deref_mut() {
                f[i] = so;
            }
            self.stamp[i] = self.gen;
        }
        self.outs[at]
    }

    /// The whole outcome of signal `i` (only kept when `full` is on, for the trace).
    pub fn full_at(&self, i: usize) -> SigOut {
        self.full.as_deref().map_or_else(SigOut::default, |f| f[i])
    }
}

/// Accumulator of one variant over all windows.
pub struct Acc {
    pub out: VarOut,
}

impl Acc {
    pub fn new(id: u64) -> Acc {
        Acc {
            out: VarOut {
                id,
                ..VarOut::default()
            },
        }
    }

    #[inline]
    fn add(&mut self, bucket: u8, stop: bool, net: f64) {
        let pct = net / 5.0;
        let o = &mut self.out;
        o.net[usize::from(bucket)] += pct;
        let c = if stop {
            0
        } else if net > 0.0 {
            2
        } else {
            1
        };
        o.n[c] += 1;
        o.sum[c] += pct;
        o.ntr += 1;
    }
}

/// The walk of one window under one portfolio config over the outcomes `outs` (one per signal row of the table). Owned trades go to `acc` (through the first-come filter when `fc.on`).
/// With `REC` the key region of the decisions is narrowed in `sc.mg` (`Margin`); the caller resets it with `Margin::open()` before the first window of a variant.
/// A view with `masks` (TK-1112) is the superset table of a batch: the walk takes the rows of the config `pc.mask` only, each in the form that config has it in — before anything else, so the
/// decisions, the margin and the metrics are those of the config's own table.
pub fn walk<const REC: bool>(
    sc: &mut Scratch,
    v: &View,
    outs: &mut LazyOuts,
    pc: &PortC,
    acc: &mut Acc,
    fc: &mut Fc,
) {
    if v.masks.is_empty() {
        walk_rows::<REC, false>(sc, v, outs, pc, acc, fc);
    } else {
        walk_rows::<REC, true>(sc, v, outs, pc, acc, fc);
    }
}

fn walk_rows<const REC: bool, const MASKED: bool>(
    sc: &mut Scratch,
    v: &View,
    outs: &mut LazyOuts,
    pc: &PortC,
    acc: &mut Acc,
    fc: &mut Fc,
) {
    let sigs = &v.tb.sigs;
    sc.trades.clear();
    let list: &[u32] = if MASKED {
        v.masks
            .get(usize::from(pc.mask))
            .map_or(&[][..], Vec::as_slice)
    } else {
        &[]
    };
    let n = if MASKED { list.len() } else { sigs.len() };
    for k in 0..n {
        let (i, dropped, would) = if MASKED {
            let x = list[k];
            ((x >> 2) as usize, x & MR_DROP != 0, x & MR_WOULD != 0)
        } else {
            let f = sigs[k].flags;
            (k, f & F_DROPPED != 0, f & F_WOULD != 0)
        };
        let sg = &sigs[i];
        let t = sg.sig_ms;
        close_due::<REC>(sc, t, pc);
        let si = usize::from(sg.sym);
        let kid = sg.kid as usize;
        // portfolio rejection (`Book::reject`): level used up, coin busy, cooldown, coin pause, common pause, no place; the order of the first two is state only
        let c_state = sc.consumed[kid] == sc.gen || (pc.busy && sc.busy[si]);
        let d_cool = t - sc.last_exit[si];
        let c_cool = pc.cool_ms > d_cool;
        let d_cp = t - sc.cp_base[si];
        let c_cp = pc.mm_ms > d_cp;
        let d_gp = t - sc.gp_base;
        let c_gp = pc.ww_ms > d_gp;
        let len = sc.open.len() as i64;
        let c_p = len >= i64::from(pc.p);
        let rejected = c_state || c_cool || c_cp || c_gp || c_p;
        if REC && !c_state {
            let mg = &mut sc.mg;
            // the bounds of a condition that is false: `key ≤ d`; of one that is true: `key ≥ d + 1`
            if !rejected {
                mg.hi[AX_C] = mg.hi[AX_C].min(d_cool);
                mg.hi[AX_MM] = mg.hi[AX_MM].min(d_cp);
                mg.hi[AX_WW] = mg.hi[AX_WW].min(d_gp);
                mg.lo[AX_P] = mg.lo[AX_P].max(len + 1);
            } else if c_cool {
                mg.lo[AX_C] = mg.lo[AX_C].max(d_cool + 1);
            } else if c_cp {
                mg.lo[AX_MM] = mg.lo[AX_MM].max(d_cp + 1);
            } else if c_gp {
                mg.lo[AX_WW] = mg.lo[AX_WW].max(d_gp + 1);
            } else {
                mg.hi[AX_P] = mg.hi[AX_P].min(len);
            }
        }
        if rejected {
            continue;
        }
        if dropped {
            if pc.fu && would {
                sc.consumed[kid] = sc.gen;
            }
            continue;
        }
        let o = outs.get(i);
        if pc.reentry == 0 {
            sc.consumed[kid] = sc.gen;
        }
        sc.busy[si] = true;
        sc.touched.push(sg.sym);
        let op = Open {
            exit_ms: o.exit_all(),
            sym: sg.sym,
            stop: o.stop(),
            kid: sg.kid,
        };
        let at = sc.open.partition_point(|x| x.exit_ms <= op.exit_ms);
        sc.open.insert(at, op);
        if let Some(tr) = sc.trace.as_mut() {
            tr.push(TraceRow {
                sym: sg.sym,
                level: sg.level,
                sig_ms: sg.sig_ms,
                entry_ms: v.tb.lots[sg.lot_lo as usize].entry_ms,
                out: outs.full_at(i),
            });
        }
        let b = v.bucket[i];
        if b != 255 {
            if o.unres() {
                acc.out.unres += 1;
            }
            let ent = v.t0 + v.tb.lots[sg.lot_lo as usize].entry_ms;
            let ext = v.t0 + o.exit_all();
            sc.trades.push(Tr {
                ent,
                ext,
                sym: sg.sym,
                bucket: b,
                stop: o.stop(),
                net: o.net,
            });
        }
    }
    if fc.on {
        let sorted = sc
            .trades
            .windows(2)
            .all(|w| (w[0].ent, w[0].sym) <= (w[1].ent, w[1].sym));
        if !sorted {
            sc.trades.sort_by_key(|x| (x.ent, x.sym));
        }
        for tr in &sc.trades {
            if tr.ent >= fc.busy_until {
                fc.busy_until = tr.ext;
                acc.add(tr.bucket, tr.stop, tr.net);
            }
        }
    } else {
        for tr in &sc.trades {
            acc.add(tr.bucket, tr.stop, tr.net);
        }
    }
    // reset what this window touched
    for &s in &sc.touched {
        let si = usize::from(s);
        sc.busy[si] = false;
        sc.last_exit[si] = NONE_T;
        sc.cp_base[si] = NONE_T;
        sc.streak[si] = 0;
    }
    sc.touched.clear();
    sc.gstops.clear();
    sc.gp_base = NONE_T;
    sc.open.clear();
    sc.gen = sc.gen.wrapping_add(1);
    if sc.gen == 0 {
        sc.consumed.iter_mut().for_each(|x| *x = 0);
        sc.gen = 1;
    }
}
