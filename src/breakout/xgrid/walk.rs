//! TK-1108: the portfolio walk over the per-signal outcomes of one exit config (the engine's `Book`: coin busy, cooldown, coin and common stop series, level used up, places) and the
//! per-variant metrics: net % by month (16 buckets + the 17th), stops n × L, small minuses n × S, wins n × W, worst month, months below 0.
//! TK-1114 part S: the walk is two steps — `decide` (the portfolio book: which signals trade; the trade list of the window) and `fold` (what is done with the list: the first-come filter, the
//! money of each accepted trade times its weight). A weight changes no decision of the book, so the trade list of a window is the same for every weight value of a run; the list is kept
//! (`WSlot`) and the next weight value of the same cell only folds it again.
//! TK-1114 part P: a rule on past trades (`ln`, `cd`: `PortC::ln`, `PortC::cd_ms`) is one more compare of the same fold, beside `fc.busy_until` (`fold_path`): it reads the accepted trades that
//! closed at or before the signal of the candidate, a skipped candidate does not take the place, and — like a weight — it changes no decision of the book, so the kept trade list serves every value.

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
    /// The stake weight column of the cell (TK-1114 part S, the exact axis `wt`): 0 — every trade at the engine's stake (weight 1), `k ≥ 1` — `View::wts[k - 1]`, one weight per signal row.
    pub wt: u16,
    /// A rule on past trades of the first-come pass (TK-1114 part P, the exact axis `ln`): skip the next entry after this many losses in a row of the counted trades (`net < 0`) that closed by
    /// the signal; 0 — off.
    pub ln: u32,
    /// A rule on past trades (the exact axis `cd`, minutes in a spec, ms here): no entry whose signal falls less than this long after the close of the latest counted stop; 0 — off.
    pub cd_ms: i64,
}

impl PortC {
    /// A rule on past trades is on: the cell is read in the first-come pass (`--fc`), the book's trade list is the same as without it.
    #[inline]
    pub fn path_on(&self) -> bool {
        self.ln != 0 || self.cd_ms != 0
    }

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
            wt: 0,
            ln: 0,
            cd_ms: 0,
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
    /// The stake weight columns of the run, one per `wt` value that is a column (`PortC::wt = k` reads `wts[k - 1]`); empty — the run has no weight axis (TK-1114 part S).
    pub wts: Vec<WtCol>,
}

/// A stake weight is an integer in units of 2^-20 (no `f64` for a size): `WT_ONE` is the engine's stake. The cap of the card is 1 (a weight above 1 is leverage, and the model is one 500 $ deposit
/// with none); the importer refuses a column above it, only the parity control `two` goes over.
pub const WT_SHIFT: u32 = 20;
pub const WT_ONE: u32 = 1 << WT_SHIFT;
/// 2^-20 exactly: `net × w × WT_UNIT` is one rounding of `net × w` (an integer below 2^21) and an exact scaling, so a weight of `WT_ONE` returns `net` bit for bit and a weight of `2 × WT_ONE`
/// exactly `2 × net`.
const WT_UNIT: f64 = 1.0 / (1u64 << WT_SHIFT) as f64;

/// One stake weight column of a window: a weight per row of its table.
#[derive(Clone, Debug, Default)]
pub struct WtCol {
    pub name: String,
    /// The weight of row `i` in units of 2^-20.
    pub q: Vec<u32>,
    /// Rows whose value of the column is unknown: their weight is 0 (no information, no stake).
    pub unknown: u32,
    /// The largest weight of the column (units of 2^-20).
    pub max_q: u32,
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
            wts: Vec::new(),
        }
    }

    /// The weights of the rows for the weight column `k` of a cell (`PortC::wt`); empty for `k = 0` (every weight 1) and for a column the view does not carry.
    #[inline]
    pub fn wcol(&self, k: u16) -> &[u32] {
        match usize::from(k).checked_sub(1) {
            Some(i) => self.wts.get(i).map_or(&[][..], |c| c.q.as_slice()),
            None => &[],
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
    /// The signal row of the table: the index of the trade's weight in a weight column.
    row: u32,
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

    /// The region inside both: every bound is a max of lows and a min of highs, so narrowing by the walks of two windows in either order — or by a window's own region recorded earlier — is one result.
    #[inline]
    pub fn narrow(&mut self, o: &Margin) {
        for (x, y) in self.lo.iter_mut().zip(&o.lo) {
            *x = (*x).max(*y);
        }
        for (x, y) in self.hi.iter_mut().zip(&o.hi) {
            *x = (*x).min(*y);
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
    /// The weight axis is in the run (a view carries a weight column).
    wc_on: bool,
    /// The trade lists of a margin walk are kept for the next weight value (`WSlot`); off with `P42_XWT_NOKEEP` set — every weight value walks the book again (the measurement of what the kept
    /// list saves; the results are the same).
    wc_keep: bool,
    /// One slot per window seen by a margin walk.
    wc: Vec<WSlot>,
    /// Margin walks of a window that took its trade list from a slot (no decision loop) / that made it.
    pub wc_hits: u64,
    pub wc_miss: u64,
    /// The counted trades of the first-come pass of the variant in hand, for the rules on past trades (TK-1114 part P); reset when the variant starts (`fc.busy_until` at its start value).
    path: PathSt,
    /// The diagnostic of the reader parity (`P42_XPR_KEPT=<dir>`): one line per candidate of the first-come pass of a cell with a rule on past trades, with what the pass did to it.
    kept: Option<Kept>,
    /// Bounds of the key region of the last walk (`walk` narrows them; `Margin::open()` before the first window).
    pub mg: Margin,
    /// Every trade the walk accepts (all windows' signals, owned or not), for the trade-by-trade parity (`xgrid parity`); `None` — off.
    pub trace: Option<Vec<TraceRow>>,
}

/// What the weight axis keeps of a window between two walks: the trade list of the last margin walk (before the first-come filter) with what the walk read to make it. The next walk of the
/// window that reads the same outcomes (the same buffer of the same exit config, `LazyOuts`) under the same portfolio keys but another weight takes the list and the region of keys as they are:
/// the decisions of the book do not read a weight.
struct WSlot {
    /// The window (`View` address).
    vp: usize,
    key: Option<WKey>,
    trades: Vec<Tr>,
    /// Owned trades of the list that are unresolved.
    unres: u32,
    /// The region of keys the window's own walk narrowed (from open).
    mg: Margin,
}

/// One counted trade of the first-come pass, for the rules on past trades: what the next candidate may read of it.
#[derive(Clone, Copy, Debug)]
struct PRec {
    /// Its exit (absolute ms); rises with the index (one place at a time).
    ext: i64,
    /// Losses in a row (`net < 0`) ending at this trade, over the whole list.
    streak: u32,
    /// Exit of the latest stop among the counted trades up to this one (`NONE_T` — none).
    stop_ext: i64,
}

/// The counted trades of the variant in hand (in the order the first-come pass took them) and where the last skip of the loss series left the count.
#[derive(Default)]
struct PathSt {
    hist: Vec<PRec>,
    /// Trades before this index of `hist` belong to the series a skip already used up.
    base: usize,
    /// The state after ALL counted trades — `hist.last()` without the read of the list: its exit, the losses in a row ending at it and the exit of the latest stop. Valid after `reset`.
    last_ext: i64,
    streak: u32,
    stop_ext: i64,
}

impl PathSt {
    /// The start of a variant: no counted trade.
    fn reset(&mut self) {
        self.hist.clear();
        self.base = 0;
        self.last_ext = i64::MIN;
        self.streak = 0;
        self.stop_ext = NONE_T;
    }

    /// What a candidate whose signal is at `sig` reads of the counted trades: the losses in a row at the end of those that had exited by `sig` (and were counted after the last skip of the loss
    /// series), and the exit of the latest stop among them. The common case — the last counted trade has exited — reads the state after all of them; otherwise the prefix of the list that had
    /// exited is found from its end (the exits rise with the index).
    #[inline]
    fn read_at(&self, sig: i64) -> (u32, i64) {
        let len = self.hist.len();
        if self.last_ext <= sig {
            return (
                self.streak.min(len.saturating_sub(self.base) as u32),
                self.stop_ext,
            );
        }
        let mut m = len;
        while m > 0 && self.hist[m - 1].ext > sig {
            m -= 1;
        }
        if m == 0 {
            return (0, NONE_T);
        }
        let r = self.hist[m - 1];
        (r.streak.min(m.saturating_sub(self.base) as u32), r.stop_ext)
    }

    /// A trade the pass counted.
    #[inline]
    fn count(&mut self, tr: &Tr) {
        self.streak = if tr.net < 0.0 { self.streak + 1 } else { 0 };
        if tr.stop {
            self.stop_ext = tr.ext;
        }
        self.last_ext = tr.ext;
        self.hist.push(PRec {
            ext: tr.ext,
            streak: self.streak,
            stop_ext: self.stop_ext,
        });
    }
}

/// The diagnostic file of the reader parity: the first-come pass of a cell with a rule, line by line.
struct Kept {
    w: Box<dyn std::io::Write + Send>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct WKey {
    /// The outcome buffer, its stamp of the exit config, its column and stride: what the config's outcomes are.
    op: usize,
    gen: u32,
    col: usize,
    stride: usize,
    fc_on: bool,
    /// The portfolio keys with the weight set to 0.
    pc: PortC,
}

/// One accepted trade of the walk.
#[derive(Clone, Debug)]
pub struct TraceRow {
    /// The signal row of the table.
    pub row: u32,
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
            wc_on: views.iter().any(|v| !v.wts.is_empty()),
            wc_keep: std::env::var_os("P42_XWT_NOKEEP").is_none_or(|x| x.is_empty()),
            wc: Vec::with_capacity(views.len()),
            wc_hits: 0,
            wc_miss: 0,
            path: PathSt::default(),
            kept: Kept::open(),
            mg: Margin::open(),
            trace: None,
        }
    }
}

impl Kept {
    /// A file of its own per scratch in the directory `P42_XPR_KEPT`, when the variable is set (a diagnostic, not a result: a failure to open it leaves the run without the lines).
    fn open() -> Option<Kept> {
        use std::io::Write as _;
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let dir = std::env::var_os("P42_XPR_KEPT").filter(|x| !x.is_empty())?;
        let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let path = std::path::Path::new(&dir).join(format!("kept-{}-{n}.csv", std::process::id()));
        let mut w = std::io::BufWriter::new(std::fs::File::create(path).ok()?);
        writeln!(
            w,
            "id,window,sym,level,sig_ms,ent_ms,ext_ms,stop,net,status"
        )
        .ok()?;
        Some(Kept { w: Box::new(w) })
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

    /// One accepted trade: its class is the engine trade's (`win` — the engine's net above 0), its money `net` ($ at the stake of the cell).
    #[inline]
    fn add_c(&mut self, bucket: u8, stop: bool, win: bool, net: f64) {
        let pct = net / 5.0;
        let o = &mut self.out;
        o.net[usize::from(bucket)] += pct;
        let c = if stop {
            0
        } else if win {
            2
        } else {
            1
        };
        o.n[c] += 1;
        o.sum[c] += pct;
        o.ntr += 1;
    }

    #[inline]
    fn add(&mut self, bucket: u8, stop: bool, net: f64) {
        self.add_c(bucket, stop, net > 0.0, net);
    }

    /// An accepted trade of the list. With `WTS` its money is the engine trade's times its weight (the class stays the engine trade's, so the counts of a weighted cell are those of the unweighted
    /// one); a weight of `WT_ONE` returns the money bit for bit.
    #[inline]
    fn take<const WTS: bool>(&mut self, tr: &Tr, wcol: &[u32]) {
        if WTS {
            let w = wcol.get(tr.row as usize).copied().unwrap_or(0);
            self.add_c(
                tr.bucket,
                tr.stop,
                tr.net > 0.0,
                tr.net * f64::from(w) * WT_UNIT,
            );
        } else {
            self.add(tr.bucket, tr.stop, tr.net);
        }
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
    // a rule on past trades is a second reader of the kept trade list, like a weight: the run that has one keeps the list of a window for the next value of the same cell (from the first
    // such cell on; the results do not depend on where a worker starts)
    if pc.path_on() {
        debug_assert!(fc.on, "a rule on past trades reads the first-come pass");
        sc.wc_on = true;
    }
    if !sc.wc_on {
        // no weight axis and no rule on past trades in the run: the book and the fold of before them
        decide::<REC, MASKED>(sc, v, outs, pc, &[], acc);
        fold::<false>(&mut sc.trades, &[], acc, fc);
        return;
    }
    let wcol = v.wcol(pc.wt);
    if !REC || sc.trace.is_some() || !sc.wc_keep {
        decide::<REC, MASKED>(sc, v, outs, pc, wcol, acc);
        let ps = (&mut sc.path, &mut sc.kept);
        if pc.wt == 0 {
            fold_any::<false>(ps, (v, pc), &mut sc.trades, &[], (acc, fc));
        } else {
            fold_any::<true>(ps, (v, pc), &mut sc.trades, wcol, (acc, fc));
        }
        return;
    }
    // a margin walk of a run with a weight axis: the trade list of the window is kept for the next weight value of the same cell (`WSlot`)
    let vp = v as *const View as usize;
    let key = WKey {
        op: outs.outs.as_ptr() as usize,
        gen: outs.gen,
        col: outs.col,
        stride: outs.stride,
        fc_on: fc.on,
        pc: PortC {
            wt: 0,
            ln: 0,
            cd_ms: 0,
            ..*pc
        },
    };
    let k = match sc.wc.iter().position(|s| s.vp == vp) {
        Some(k) => k,
        None => {
            sc.wc.push(WSlot {
                vp,
                key: None,
                trades: Vec::new(),
                unres: 0,
                mg: Margin::open(),
            });
            sc.wc.len() - 1
        }
    };
    if sc.wc[k].key == Some(key) {
        sc.wc_hits += 1;
        sc.mg.narrow(&sc.wc[k].mg);
        acc.out.unres += sc.wc[k].unres;
    } else {
        sc.wc_miss += 1;
        // the window's own region of keys, from open, so that the next weight value can narrow by it
        let outer = std::mem::replace(&mut sc.mg, Margin::open());
        let u0 = acc.out.unres;
        decide::<REC, MASKED>(sc, v, outs, pc, wcol, acc);
        let own = sc.mg;
        sc.mg = outer;
        sc.mg.narrow(&own);
        let s = &mut sc.wc[k];
        std::mem::swap(&mut sc.trades, &mut s.trades);
        s.unres = acc.out.unres - u0;
        s.mg = own;
        s.key = Some(key);
    }
    let ps = (&mut sc.path, &mut sc.kept);
    if pc.wt == 0 {
        fold_any::<false>(ps, (v, pc), &mut sc.wc[k].trades, &[], (acc, fc));
    } else {
        fold_any::<true>(ps, (v, pc), &mut sc.wc[k].trades, wcol, (acc, fc));
    }
}

/// The portfolio book over the signals of one window (the engine's `Book`): the list of the trades it takes, owned ones with a month, into `sc.trades` (in the order the book took them); the
/// owned unresolved ones are counted into `acc`. Reads no weight (`wcol` only scales what the trace of the parity writes), so its decisions, its trade list and its region of keys are the same for
/// every weight value of the cell.
fn decide<const REC: bool, const MASKED: bool>(
    sc: &mut Scratch,
    v: &View,
    outs: &mut LazyOuts,
    pc: &PortC,
    wcol: &[u32],
    acc: &mut Acc,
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
            let mut out = outs.full_at(i);
            if let Some(&w) = wcol.get(i) {
                // the parity trace of a weighted cell: every money field of the engine trade times its weight
                let f = |x: f64| x * f64::from(w) * WT_UNIT;
                (out.gross, out.fees, out.funding, out.net) =
                    (f(out.gross), f(out.fees), f(out.funding), f(out.net));
            }
            tr.push(TraceRow {
                row: i as u32,
                sym: sg.sym,
                level: sg.level,
                sig_ms: sg.sig_ms,
                entry_ms: v.tb.lots[sg.lot_lo as usize].entry_ms,
                out,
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
                row: i as u32,
            });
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

/// The fold over the trade list of one window: what is done with the trades the book took, in order — the first-come filter (the reader's `fc`: one place, a trade enters only if the previous
/// accepted one has exited, across windows through `fc`), and the money of each accepted trade into `acc`, times its weight when `WTS` (`wcol[row]`, units of 2^-20). It reads the list and
/// the weights only: a rule on past trades of the first-come pass (TK-1114 part P) is one more compare here, beside `fc.busy_until`; no new walk of the book.
#[inline]
fn fold<const WTS: bool>(trades: &mut [Tr], wcol: &[u32], acc: &mut Acc, fc: &mut Fc) {
    if fc.on {
        let sorted = trades
            .windows(2)
            .all(|w| (w[0].ent, w[0].sym) <= (w[1].ent, w[1].sym));
        if !sorted {
            trades.sort_by_key(|x| (x.ent, x.sym));
        }
        for tr in trades.iter() {
            if tr.ent >= fc.busy_until {
                fc.busy_until = tr.ext;
                acc.take::<WTS>(tr, wcol);
            }
        }
    } else {
        for tr in trades.iter() {
            acc.take::<WTS>(tr, wcol);
        }
    }
}

/// The fold of a cell: the plain first-come pass, or — when the cell carries a rule on past trades — the same pass with the rule (`fold_path`).
#[inline]
fn fold_any<const WTS: bool>(
    (ps, kept): (&mut PathSt, &mut Option<Kept>),
    (v, pc): (&View, &PortC),
    trades: &mut [Tr],
    wcol: &[u32],
    (acc, fc): (&mut Acc, &mut Fc),
) {
    if pc.path_on() && fc.on {
        fold_path::<WTS>(ps, kept, (v, pc), trades, wcol, (acc, fc));
    } else {
        fold::<WTS>(trades, wcol, acc, fc);
    }
}

/// `fold` with the rules on past trades (TK-1114 part P). The pass is the first-come pass — candidates in `(entry, sym)` order, one counted position at a time, a candidate enters only when the
/// previous counted trade has exited — with one more compare per candidate that is otherwise free to enter. The compare reads the counted trades that had closed **at or before the candidate's
/// signal** (`ext <= signal`, the book's own `close_due` boundary; the candidate enters a few ms after its signal, and a trade that closes in between is not known when the order is placed):
///
/// * `ln = N`: skip the candidate when the losses in a row (`net < 0` of the engine trade; a trade of net 0 or more ends the series) at the end of those trades number N or more, counting only
///   trades counted after the previous skip of this rule (a skip uses the series up: the entry after the skipped one starts a new count);
/// * `cd = T`: skip the candidate when its signal falls less than T after the close of the latest of those trades that was a stop.
///
/// A skipped candidate is not a trade: it takes no place (`fc.busy_until` stays), has no result and is read by no later rule. Both rules look at the same candidate; the loss series is used up
/// whenever its condition holds, whatever `cd` says. The counted trades close in the order they were counted (one place), so the ones closed by a signal are a prefix of the list and the state
/// of the rule at the signal is the state after that prefix (`PathSt::read_at`): kept per counted trade (three numbers), read from the end of the list — the state after all of them when the last
/// one has exited, which is the common case. The state is reset when `fc.busy_until` is at its start value (the first window of the variant), so `eval.rs` is not opened.
fn fold_path<const WTS: bool>(
    ps: &mut PathSt,
    kept: &mut Option<Kept>,
    (v, pc): (&View, &PortC),
    trades: &mut [Tr],
    wcol: &[u32],
    (acc, fc): (&mut Acc, &mut Fc),
) {
    let sorted = trades
        .windows(2)
        .all(|w| (w[0].ent, w[0].sym) <= (w[1].ent, w[1].sym));
    if !sorted {
        trades.sort_by_key(|x| (x.ent, x.sym));
    }
    if fc.busy_until == i64::MIN {
        ps.reset();
    }
    let logging = kept.is_some();
    for tr in trades.iter() {
        let mut status = 0u8;
        if tr.ent >= fc.busy_until {
            let sig = v.t0 + v.tb.sigs[tr.row as usize].sig_ms;
            let (series, stop_ext) = ps.read_at(sig);
            if pc.ln != 0 && series >= pc.ln {
                status |= 2;
                ps.base = ps.hist.len();
            }
            if pc.cd_ms != 0 && stop_ext != NONE_T && sig - stop_ext < pc.cd_ms {
                status |= 4;
            }
            if status == 0 {
                status = 1;
                ps.count(tr);
                fc.busy_until = tr.ext;
                acc.take::<WTS>(tr, wcol);
            }
        }
        if logging {
            if let Some(k) = kept.as_mut() {
                log_kept(k, v, tr, (acc.out.id, status));
            }
        }
    }
}

/// One line of the diagnostic file (`Kept`): out of the loop of `fold_path`, which never takes it unless the file is on.
#[cold]
#[inline(never)]
fn log_kept(k: &mut Kept, v: &View, tr: &Tr, (id, status): (u64, u8)) {
    use std::io::Write as _;
    let sg = &v.tb.sigs[tr.row as usize];
    let name =
        v.tb.meta
            .syms
            .get(usize::from(tr.sym))
            .map_or("?", |x| x.as_str());
    let _ = writeln!(
        k.w,
        "{id},{},{name},{},{},{},{},{},{:?},{status}",
        v.name,
        sg.level,
        sg.sig_ms,
        tr.ent - v.t0,
        tr.ext - v.t0,
        u8::from(tr.stop),
        tr.net
    );
}

#[cfg(test)]
#[path = "walk_tests.rs"]
mod tests;
