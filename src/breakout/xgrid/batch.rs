//! TK-1108 part B: entry-side batching — many entry configs of one window in ONE superset table with per-signal masks (`kb/task/TK-1108/format.md`, «Batch of entry configs»).
//!
//! An entry config is the part of a variant that decides WHICH signals exist: the signal keys of phase 1 (`SigCfg`: `nc24`, `e`, `natr_min`, …) and the feature filter (`fa fo fv fu`: night
//! `s0004`, hot `h3n`, …). The table-level keys (`lat`, `ew`, `slip`, `e2`, `s` …) must be equal inside a batch (checked). The batch is the union of the signal streams of its configs, each signal
//! of the engine (a `TSig` of equal content) built ONCE by `table::build` itself (one call per signal — the lots, the compressed tape, the reference outcome are the engine's own, nothing is
//! re-implemented here), plus per config two bits: «the signal is in the stream of the config» (`in`) and «the config drops it» (`drop`, the `skip` set of `fu = 1`). A config's table is then
//! the masked view: the rows with its `in` bit, in the order of the union (= the engine order `sort_tsigs`, verified per config), the dropped ones in the dropped form, the level ids renumbered
//! by first appearance, the lot / tick / funding offsets rebased — byte-equal to `table::build` of that config alone (`check`).
//!
//! Cost: phase 1 per distinct `SigCfg` is the engine's (the signal cache serves repeats); the table work (entry decision, two tape walks per lot, the reference run) is per union row, not per
//! config row, and runs on all threads over the rows (the single-table hook runs one table per variant thread).

use super::table::{build, BuildIn, Meta, Sig, Table, XTick, F_DROPPED, F_OWNKEY, F_WOULD};
use super::walk::{MR_DROP, MR_WOULD};
use crate::breakout::data::{t0_ms, Sym};
use crate::breakout::params::Params;
use crate::breakout::rowcache::{self, Kind, RowCache};
use crate::breakout::tick::{SwTag, TSig, TradeSrc};
use crate::breakout::{par_map, Side};
use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Instant;

pub const BATCH_FORMAT: &str = "xgrid-batch v1";
pub const MASK_MAGIC: [u8; 4] = *b"XGM1";
pub const MASK_VERSION: u32 = 1;

/// Row class (low nibble of `cls`): what the engine does with the signal when no config drops it.
pub const C_OK: u8 = 0;
/// `EntryDec::Reject`: not written in a config that keeps it (counted).
pub const C_ENTRY_REJ: u8 = 1;
/// `units` not ok: not written in a config that keeps it (counted).
pub const C_UNITS_BAD: u8 = 2;
/// Dropped by every config that has it and could not have entered: never walked, never needs its class.
pub const C_DROP_ONLY: u8 = 3;
pub const C_CLASS: u8 = 0x0f;
/// The engine's own single-signal run entered at another ms than the table (`n_ref_mismatch_entry`).
pub const C_REFMIS: u8 = 0x80;

/// One entry config of the batch: the variant's id (the table id of the single-table hook), its params, the stream the engine passes to the portfolio and the `fu = 1` skip set.
pub struct CfgIn<'a> {
    pub id: &'a str,
    pub p: &'a Params,
    pub sigs: &'a [TSig],
    pub skip: Option<&'a HashSet<(u16, i64)>>,
}

/// Inputs of the batch builder (one window, one side, N entry configs); the common fields are those of `table::BuildIn`.
pub struct BatchIn<'a> {
    pub syms: &'a [Sym],
    pub src: &'a dyn TradeSrc,
    pub side: Side,
    pub window: String,
    pub own: (String, String),
    pub graph: String,
    pub horizon_ms: i64,
    pub base: &'a Params,
    pub cfgs: Vec<CfgIn<'a>>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct CfgMeta {
    pub id: String,
    pub params_debug: String,
    /// Rows of the config's stream (dropped ones included).
    pub n_stream: usize,
    pub n_dropped: usize,
    pub n_entry_rej: usize,
    pub n_units_bad: usize,
    pub n_ref_mismatch_entry: usize,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct BatchJson {
    format: String,
    n_rows: usize,
    words: usize,
    n_kid: usize,
    tmpl: Meta,
    cfgs: Vec<CfgMeta>,
}

/// The superset table and its mask columns.
#[derive(Clone, Debug, Default)]
pub struct Batch {
    /// Meta of the window common to every config (entry line / params / counts are per config).
    pub tmpl: Meta,
    pub cfgs: Vec<CfgMeta>,
    /// The union table: one SIG row per distinct signal (all classes; only the rows a config walks have lots), engine order.
    pub sup: Table,
    /// Per row: class (`C_*`) | `C_REFMIS`.
    pub cls: Vec<u8>,
    /// `u64` words per row of a mask.
    pub words: usize,
    /// `in` mask, `words` per row: bit `i` — the signal is in the stream of config `i`.
    pub inm: Vec<u64>,
    /// `drop` mask: bit `i` — config `i` has it as a dropped candidate (`DROPPED`, `WOULD` when class OK).
    pub drp: Vec<u64>,
    n_kid: usize,
}

/// The identity of a signal: every field of `TSig` (exhaustive pattern: a new field breaks the build here) except the ones the table provably does not read under the batch's exit keys: `lv` / `lv_n`
/// (read only with `lvs`), `deep` (only with `lq`, which `table::build` refuses) and `pa` (only for a line signal, `lx != 0`, which `table::build` refuses). The signal cache does not store them, so a
/// signal read from the cache and the same signal computed fresh in one run would otherwise be two rows. The first five fields are the engine's sort key (`sort_tsigs`): the derived order of two
/// keys is the engine order of the two signals.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct SigKey {
    ms: i64,
    zone_sig: bool,
    dist: u32,
    sym: u16,
    level: u32,
    t: u32,
    day: u16,
    idx: u32,
    lp: i64,
    far: i64,
    ws: bool,
    nxt: i64,
    lx: i64,
    zone: i64,
    lv: [i64; 8],
    lv_n: u8,
    sw: (u8, i64, i32, u32, u32, bool, u8, i64, i64),
}

fn key_of(s: &TSig, lvs: bool) -> SigKey {
    let TSig {
        ms,
        sym,
        level,
        dist,
        t,
        day,
        idx,
        lp,
        far,
        ws,
        nxt,
        lx,
        zone,
        pa: _,
        lv,
        lv_n,
        sw,
        deep: _,
    } = *s;
    let SwTag {
        case,
        e,
        depth_m,
        tp,
        tr,
        own,
        brk,
        n,
        stop,
    } = sw;
    SigKey {
        ms,
        zone_sig: lx == 0,
        dist,
        sym,
        level,
        t,
        day,
        idx,
        lp,
        far,
        ws,
        nxt,
        lx,
        zone,
        lv: if lvs { lv } else { [0; 8] },
        lv_n: if lvs { lv_n } else { 0 },
        sw: (case, e, depth_m, tp, tr, own, brk, n, stop),
    }
}

/// The union of the streams: rows in the engine order, the masks, which rows some config walks.
pub(super) struct Plan {
    pub(super) rows: Vec<TSig>,
    words: usize,
    inm: Vec<u64>,
    drp: Vec<u64>,
    pub(super) walk: Vec<bool>,
    n_stream: Vec<usize>,
}

pub(super) fn plan(cfgs: &[CfgIn]) -> Result<Plan> {
    if cfgs.is_empty() {
        bail!("xgrid batch: no entry configs");
    }
    let n = cfgs.len();
    let words = n.div_ceil(64);
    let mut ids: HashSet<&str> = HashSet::new();
    for c in cfgs {
        if !ids.insert(c.id) {
            bail!("xgrid batch: the config id {} is given twice", c.id);
        }
    }
    let lvs = cfgs[0].p.exit.lvs_pm > 0;
    let mut uid: HashMap<SigKey, u32> = HashMap::new();
    let mut ukeys: Vec<SigKey> = Vec::new();
    let mut utsig: Vec<TSig> = Vec::new();
    let mut streams: Vec<Vec<u32>> = Vec::with_capacity(n);
    for c in cfgs {
        let mut v = Vec::with_capacity(c.sigs.len());
        for sg in c.sigs {
            let k = key_of(sg, lvs);
            let u = match uid.get(&k) {
                Some(&u) => u,
                None => {
                    let u = ukeys.len() as u32;
                    uid.insert(k, u);
                    ukeys.push(k);
                    utsig.push(*sg);
                    u
                }
            };
            v.push(u);
        }
        streams.push(v);
    }
    let mut ord: Vec<u32> = (0..ukeys.len() as u32).collect();
    ord.sort_unstable_by(|&a, &b| ukeys[a as usize].cmp(&ukeys[b as usize]));
    let mut rank = vec![0u32; ukeys.len()];
    for (r, &u) in ord.iter().enumerate() {
        rank[u as usize] = r as u32;
    }
    let nr = ord.len();
    let rows: Vec<TSig> = ord.iter().map(|&u| utsig[u as usize]).collect();
    let mut inm = vec![0u64; nr * words];
    let mut drp = vec![0u64; nr * words];
    let mut n_stream = Vec::with_capacity(n);
    for (i, c) in cfgs.iter().enumerate() {
        let (w, bit) = (i / 64, 1u64 << (i % 64));
        let mut prev: Option<u32> = None;
        for (pos, (&u, sg)) in streams[i].iter().zip(c.sigs).enumerate() {
            let r = rank[u as usize];
            if prev.is_some_and(|p| r <= p) {
                bail!(
                    "xgrid batch: config {}: the stream is not in the union order at position {pos} (a repeated signal, or an order other than the engine's `sort_tsigs`)",
                    c.id
                );
            }
            prev = Some(r);
            let at = r as usize * words + w;
            inm[at] |= bit;
            if c.skip.is_some_and(|k| k.contains(&(sg.sym, sg.ms))) {
                drp[at] |= bit;
            }
        }
        n_stream.push(c.sigs.len());
    }
    let walk: Vec<bool> = (0..nr)
        .map(|r| (0..words).any(|w| inm[r * words + w] & !drp[r * words + w] != 0))
        .collect();
    Ok(Plan {
        rows,
        words,
        inm,
        drp,
        walk,
        n_stream,
    })
}

/// The table-level keys must agree inside a batch: only `sig` and `filt` may differ.
fn compatible(cfgs: &[CfgIn]) -> Result<()> {
    let c0 = &cfgs[0];
    for c in &cfgs[1..] {
        let (a, b) = (c0.p, c.p);
        if a.exit != b.exit || a.port != b.port || a.mk != b.mk || a.ek != b.ek || a.xb != b.xb {
            bail!(
                "xgrid batch: config {} differs from {} in a key outside the entry keys (the signal keys and the feature filter): put them in separate batches",
                c.id,
                c0.id
            );
        }
    }
    Ok(())
}

/// Days of the source files before / after the signal's day that the row's key stamps (the price step of the days before the entry, the tape and the reference run after it).
const ROW_DAYS_BEFORE: i64 = 8;
const ROW_DAYS_AFTER: i64 = 7;

/// TK-1115 part LS: what every row of this batch shares in its cache key — the entry config, the base config, the side, the owned range, the horizon, the grid start.
fn row_ctx(inp: &BatchIn) -> String {
    format!(
        "{:?}|{:?}|{}|{}-{}|{}|{}",
        inp.cfgs[0].p,
        inp.base,
        inp.side.name(),
        inp.own.0,
        inp.own.1,
        inp.horizon_ms,
        t0_ms()
    )
}

/// The cache key of a row: the batch's context, the coin, the signal with every field, the stamps of the source files of the days it reads. `None`: the source has no stamps.
fn row_key(inp: &BatchIn, ctx: &str, sg: &TSig, drop_only: bool) -> Option<String> {
    let name = &inp.syms[usize::from(sg.sym)].name;
    let mut k = format!("row|{ctx}|{name}|{drop_only}|{sg:?}");
    for d in i64::from(sg.day) - ROW_DAYS_BEFORE..=i64::from(sg.day) + ROW_DAYS_AFTER {
        let st = match usize::try_from(d) {
            Ok(d) => inp.src.day_stamp(name, d)?,
            Err(_) => "-".into(),
        };
        k.push('|');
        k.push_str(&st);
    }
    Some(k)
}

/// A row's table as a cache payload: the counters `from_built` reads, then the bytes of `xtable.bin`.
fn encode_row(t: &Table) -> Vec<u8> {
    let m = &t.meta;
    let mut b = Vec::new();
    for v in [
        m.n_dropped,
        m.n_entry_rej,
        m.n_units_bad,
        m.n_ref_mismatch_entry,
        m.n_at_horizon,
    ] {
        b.extend_from_slice(&(v as u32).to_le_bytes());
    }
    b.extend_from_slice(&t.body_bytes());
    b
}

fn decode_row(b: &[u8]) -> Option<Table> {
    let mut c = [0usize; 5];
    for (i, x) in c.iter_mut().enumerate() {
        *x = u32::from_le_bytes(b.get(4 * i..4 * i + 4)?.try_into().ok()?) as usize;
    }
    let meta = Meta {
        n_dropped: c[0],
        n_entry_rej: c[1],
        n_units_bad: c[2],
        n_ref_mismatch_entry: c[3],
        n_at_horizon: c[4],
        ..Meta::default()
    };
    Table::from_body(b.get(20..)?, meta, "rowcache").ok()
}

/// `row_build` through the row cache (TK-1115 part LS): a record under the row's key is the row; otherwise it is built and stored; every N-th record is built again and compared.
fn row_build_with(
    rc: Option<&RowCache>,
    ctx: &str,
    inp: &BatchIn,
    sg: &TSig,
    drop_only: bool,
) -> Result<Table> {
    let Some((rc, key)) = rc.and_then(|c| Some((c, row_key(inp, ctx, sg, drop_only)?))) else {
        return row_build(inp, sg, drop_only);
    };
    if let Some(b) = rc.lookup(Kind::Row, &key) {
        if let Some(t) = decode_row(&b) {
            if !rc.verify_due() {
                return Ok(t);
            }
            let fresh = row_build(inp, sg, drop_only)?;
            if encode_row(&fresh) == b {
                rc.verified_ok();
                return Ok(t);
            }
            rc.mismatch(&key.chars().take(160).collect::<String>());
            return Ok(fresh);
        }
    }
    let t = row_build(inp, sg, drop_only)?;
    rc.store(Kind::Row, &key, &encode_row(&t));
    Ok(t)
}

/// One signal through the single-table builder: the table holds the signal's row and lots (offsets from 0). `drop_only`: built as a dropped candidate (no lots, `WOULD` decided).
fn row_build(inp: &BatchIn, sg: &TSig, drop_only: bool) -> Result<Table> {
    let one = [*sg];
    let skip: HashSet<(u16, i64)> = if drop_only {
        HashSet::from([(sg.sym, sg.ms)])
    } else {
        HashSet::new()
    };
    build(&BuildIn {
        syms: inp.syms,
        src: inp.src,
        side: inp.side,
        p: inp.cfgs[0].p,
        sigs: &one,
        skip: drop_only.then_some(&skip),
        window: String::new(),
        own: inp.own.clone(),
        graph: String::new(),
        entry_line: String::new(),
        horizon_ms: inp.horizon_ms,
        base: inp.base,
        cells: None,
    })
}

/// Append row `r` of `src` (its SIG row and its two lots with their tick / funding slices) to `dst`, with the level id `kid`; offsets are rebased exactly as the single-table builder lays them out.
fn append_row(dst: &mut Table, src: &Table, r: usize, kid: u32) -> Result<()> {
    let s = &src.sigs[r];
    if s.lot_lo == u32::MAX {
        bail!("xgrid batch: row {r} has no lots (a dropped form where a walked row is needed)");
    }
    let lot_lo = dst.lots.len() as u32;
    for k in 0..2 {
        let mut l = src.lots[s.lot_lo as usize + k].clone();
        if l.present != 0 {
            let n = dst.ticks.len() as u32;
            dst.ticks
                .extend_from_slice(&src.ticks[l.tick_lo as usize..l.tick_hi as usize]);
            (l.tick_lo, l.tick_hi) = (n, dst.ticks.len() as u32);
            let m = dst.fund.len() as u32;
            dst.fund
                .extend_from_slice(&src.fund[l.fund_lo as usize..l.fund_hi as usize]);
            (l.fund_lo, l.fund_hi) = (m, dst.fund.len() as u32);
        }
        dst.lots.push(l);
    }
    let mut ns = s.clone();
    ns.kid = kid;
    ns.lot_lo = lot_lo;
    dst.sigs.push(ns);
    Ok(())
}

/// Where one lot's ticks of a built row go in the union table: `n` ticks of row `r` from `src` (the row's own table, lot ticks from 0) to `dst` (their place among all the rows' ticks).
struct TickCopy {
    r: usize,
    src: usize,
    dst: usize,
    n: usize,
}

/// Copy the ticks of the rows `[r0, r1)` (`rows` = their tables, `cps` = their copies, ordered) into `dst`, the slice of the union ticks that starts at `d0`; then drop the rows' tables, so the memory goes back on the
/// worker that has just read it. Every element of `dst` is written (the copies of the group tile it, checked by the caller).
fn copy_group(
    rows: &mut [Table],
    r0: usize,
    dst: &mut [std::mem::MaybeUninit<XTick>],
    d0: usize,
    cps: &[TickCopy],
) {
    for c in cps {
        let from = &rows[c.r - r0].ticks[c.src..c.src + c.n];
        for (d, x) in dst[c.dst - d0..c.dst - d0 + c.n].iter_mut().zip(from) {
            d.write(*x);
        }
    }
    for t in rows.iter_mut() {
        *t = Table::default();
    }
}

fn placeholder(sg: &TSig, kid: u32) -> Sig {
    Sig {
        sig_ms: sg.ms,
        lp: sg.lp,
        ref_net: f64::NAN,
        level: sg.level,
        lot_lo: u32::MAX,
        kid,
        sym: sg.sym,
        flags: if sg.sw.own { F_OWNKEY } else { 0 },
        ..Sig::default()
    }
}

/// Counters of the build, for the log and the card.
#[derive(Clone, Debug, Default)]
pub struct BatchStat {
    pub rows: usize,
    pub stream_rows: usize,
    pub walked_rows: usize,
    pub single_walked_rows: usize,
    pub drop_only_rows: usize,
    pub build_s: f64,
}

impl Batch {
    #[cfg(test)]
    pub(super) fn from_built(
        tmpl: Meta,
        cfgs: Vec<CfgMeta>,
        plan: &Plan,
        built: Vec<Table>,
    ) -> Result<Batch> {
        Batch::from_built_par(tmpl, cfgs, plan, built, 1)
    }

    /// The union table of the built rows. Pass 1 (one thread, rows in order) decides the class and the level id of every row and lays out its SIG row and lots, with the offsets of the ticks and the funding
    /// exactly as appending the rows one after another would; pass 2 copies the ticks, which are all of the volume, on `threads` threads, each a run of rows into its own part of the union array, and frees the row
    /// tables there. The result is the same bytes for any `threads`.
    pub(super) fn from_built_par(
        tmpl: Meta,
        cfgs: Vec<CfgMeta>,
        plan: &Plan,
        built: Vec<Table>,
        threads: usize,
    ) -> Result<Batch> {
        Batch::from_built_cfg(tmpl, cfgs, plan, built, (threads, 1 << 16))
    }

    /// `from_built_par` with the least number of ticks for which more than one thread is used given too (the tests set it to 0).
    pub(super) fn from_built_cfg(
        tmpl: Meta,
        mut cfgs: Vec<CfgMeta>,
        plan: &Plan,
        mut built: Vec<Table>,
        (threads, par_min): (usize, usize),
    ) -> Result<Batch> {
        let nr = plan.rows.len();
        if built.len() != nr {
            bail!("xgrid batch: {} rows built of {nr}", built.len());
        }
        let mut sup = Table {
            meta: tmpl.clone(),
            ..Table::default()
        };
        sup.meta.entry_line = "batch".into();
        let mut cls = Vec::with_capacity(nr);
        let mut kids: HashMap<(u16, u32, bool), u32> = HashMap::new();
        let mut cps: Vec<TickCopy> = Vec::new();
        let mut nt = 0usize;
        for (r, t) in built.iter().enumerate() {
            let sg = &plan.rows[r];
            let nk = kids.len() as u32;
            let kid = *kids.entry((sg.sym, sg.level, sg.sw.own)).or_insert(nk);
            if plan.walk[r] {
                if t.sigs.len() == 1 {
                    let s = &t.sigs[0];
                    if s.lot_lo == u32::MAX {
                        bail!("xgrid batch: row {r} has no lots (a dropped form where a walked row is needed)");
                    }
                    let lot_lo = sup.lots.len() as u32;
                    for k in 0..2 {
                        let mut l = t.lots[s.lot_lo as usize + k].clone();
                        if l.present != 0 {
                            let n = (l.tick_hi - l.tick_lo) as usize;
                            cps.push(TickCopy {
                                r,
                                src: l.tick_lo as usize,
                                dst: nt,
                                n,
                            });
                            (l.tick_lo, l.tick_hi) = (nt as u32, (nt + n) as u32);
                            nt += n;
                            let m = sup.fund.len() as u32;
                            sup.fund
                                .extend_from_slice(&t.fund[l.fund_lo as usize..l.fund_hi as usize]);
                            (l.fund_lo, l.fund_hi) = (m, sup.fund.len() as u32);
                        }
                        sup.lots.push(l);
                    }
                    let mut ns = s.clone();
                    ns.kid = kid;
                    ns.lot_lo = lot_lo;
                    sup.sigs.push(ns);
                    cls.push(
                        C_OK | if t.meta.n_ref_mismatch_entry > 0 {
                            C_REFMIS
                        } else {
                            0
                        },
                    );
                } else {
                    let c = if t.meta.n_units_bad > 0 {
                        C_UNITS_BAD
                    } else if t.meta.n_entry_rej > 0 {
                        C_ENTRY_REJ
                    } else {
                        bail!("xgrid batch: row {r} built to nothing");
                    };
                    sup.sigs.push(placeholder(sg, kid));
                    cls.push(c);
                }
            } else {
                let mut s = t
                    .sigs
                    .first()
                    .context("xgrid batch: a dropped row built to nothing")?
                    .clone();
                s.kid = kid;
                cls.push(if s.flags & F_WOULD != 0 {
                    C_OK
                } else {
                    C_DROP_ONLY
                });
                sup.sigs.push(s);
            }
        }
        // pass 2: runs of rows with about the same number of ticks, one run per thread
        let mut ticks: Vec<XTick> = Vec::with_capacity(nt);
        let nthr = if nt < par_min {
            1
        } else {
            threads.clamp(1, 16)
        };
        let mut cuts = vec![0usize]; // the first row of each run
        for g in 1..nthr {
            let want = nt * g / nthr;
            let at = cps.partition_point(|c| c.dst + c.n <= want);
            let r = cps.get(at).map_or(nr, |c| c.r);
            if r > *cuts.last().unwrap_or(&0) {
                cuts.push(r);
            }
        }
        cuts.push(nr);
        {
            let mut spare = &mut ticks.spare_capacity_mut()[..nt];
            let mut rest: &mut [Table] = &mut built;
            let (mut r0, mut d0, mut c0) = (0usize, 0usize, 0usize);
            std::thread::scope(|sc| {
                for w in cuts.windows(2) {
                    let r1 = w[1];
                    let c1 = c0 + cps[c0..].partition_point(|c| c.r < r1);
                    let d1 = cps.get(c1).map_or(nt, |c| c.dst);
                    let (rows, rr) = std::mem::take(&mut rest).split_at_mut(r1 - r0);
                    let (dst, dr) = std::mem::take(&mut spare).split_at_mut(d1 - d0);
                    (rest, spare) = (rr, dr);
                    let group = &cps[c0..c1];
                    let (gr0, gd0) = (r0, d0);
                    if r1 == nr {
                        copy_group(rows, gr0, dst, gd0, group);
                    } else {
                        sc.spawn(move || copy_group(rows, gr0, dst, gd0, group));
                    }
                    (r0, d0, c0) = (r1, d1, c1);
                }
            });
        }
        // SAFETY: the runs tile `0..nt` (each ends where the next starts, the last at `nt`), the copies of a run tile its part (their `dst` are the running sums of `n`), and `copy_group` writes every element of
        // every copy, so all `nt` elements are initialised.
        unsafe { ticks.set_len(nt) };
        sup.ticks = ticks.into();
        let mut b = Batch {
            tmpl,
            cfgs: Vec::new(),
            sup,
            cls,
            words: plan.words,
            inm: plan.inm.clone(),
            drp: plan.drp.clone(),
            n_kid: kids.len(),
        };
        for (i, c) in cfgs.iter_mut().enumerate() {
            c.n_stream = plan.n_stream[i];
            let (d, rj, ub, rm) = b.counts(i);
            (
                c.n_dropped,
                c.n_entry_rej,
                c.n_units_bad,
                c.n_ref_mismatch_entry,
            ) = (d, rj, ub, rm);
        }
        b.cfgs = cfgs;
        Ok(b)
    }

    #[inline]
    fn bit(&self, m: &[u64], r: usize, i: usize) -> bool {
        (m[r * self.words + i / 64] >> (i % 64)) & 1 != 0
    }

    pub fn n_rows(&self) -> usize {
        self.cls.len()
    }

    pub fn index_of(&self, id: &str) -> Option<usize> {
        self.cfgs.iter().position(|c| c.id == id)
    }

    /// `(dropped, entry rejected, units bad, reference-entry mismatches)` of config `i`.
    fn counts(&self, i: usize) -> (usize, usize, usize, usize) {
        let (mut d, mut rj, mut ub, mut rm) = (0, 0, 0, 0);
        for r in 0..self.n_rows() {
            if !self.bit(&self.inm, r, i) {
                continue;
            }
            if self.bit(&self.drp, r, i) {
                d += 1;
                continue;
            }
            match self.cls[r] & C_CLASS {
                C_ENTRY_REJ => rj += 1,
                C_UNITS_BAD => ub += 1,
                _ => rm += usize::from(self.cls[r] & C_REFMIS != 0),
            }
        }
        (d, rj, ub, rm)
    }

    /// The table of entry config `i`: the masked view of the union, equal to `table::build` of the config alone.
    pub fn view(&self, i: usize) -> Result<Table> {
        let c = self.cfgs.get(i).context("xgrid batch: no such config")?;
        let mut t = Table {
            meta: self.tmpl.clone(),
            ..Table::default()
        };
        t.meta.entry_line = c.id.clone();
        t.meta.params_debug = c.params_debug.clone();
        let mut kmap = vec![u32::MAX; self.n_kid];
        let mut nk = 0u32;
        for r in 0..self.n_rows() {
            if !self.bit(&self.inm, r, i) {
                continue;
            }
            let s = &self.sup.sigs[r];
            let k = &mut kmap[s.kid as usize];
            if *k == u32::MAX {
                *k = nk;
                nk += 1;
            }
            let kid = *k;
            let class = self.cls[r] & C_CLASS;
            if self.bit(&self.drp, r, i) {
                t.sigs.push(Sig {
                    sig_ms: s.sig_ms,
                    lp: s.lp,
                    ref_net: f64::NAN,
                    level: s.level,
                    lot_lo: u32::MAX,
                    kid,
                    sym: s.sym,
                    flags: (s.flags & F_OWNKEY)
                        | F_DROPPED
                        | if class == C_OK { F_WOULD } else { 0 },
                    ..Sig::default()
                });
                t.meta.n_dropped += 1;
                continue;
            }
            match class {
                C_ENTRY_REJ => t.meta.n_entry_rej += 1,
                C_UNITS_BAD => t.meta.n_units_bad += 1,
                C_OK => {
                    append_row(&mut t, &self.sup, r, kid)?;
                    t.meta.n_ref_mismatch_entry += usize::from(self.cls[r] & C_REFMIS != 0);
                }
                _ => bail!("xgrid batch: row {r} is walked by config {i} but its class is {class}"),
            }
        }
        t.meta.n_at_horizon = t
            .lots
            .iter()
            .filter(|l| l.present != 0 && l.eod == 0)
            .count();
        Ok(t)
    }

    /// The rows of config `i` as a mask over the superset table (`walk::View::masks`, TK-1112): `row << 2 | state` in the order of the union — exactly the rows `view(i)` holds, each in the form it
    /// holds it (the full row, the dropped one with or without `F_WOULD`); the rows `view` leaves out (not in the stream, entry rejected, units bad) are not listed.
    pub fn mask_rows(&self, i: usize) -> Result<Vec<u32>> {
        self.cfgs.get(i).context("xgrid batch: no such config")?;
        if self.n_rows() >= 1 << 30 {
            bail!("xgrid batch: {} rows do not fit a mask row", self.n_rows());
        }
        let mut out = Vec::new();
        for r in 0..self.n_rows() {
            if !self.bit(&self.inm, r, i) {
                continue;
            }
            let class = self.cls[r] & C_CLASS;
            let st = if self.bit(&self.drp, r, i) {
                MR_DROP | if class == C_OK { MR_WOULD } else { 0 }
            } else {
                match class {
                    C_ENTRY_REJ | C_UNITS_BAD => continue,
                    C_OK => 0,
                    _ => bail!(
                        "xgrid batch: row {r} is walked by config {i} but its class is {class}"
                    ),
                }
            };
            out.push((r as u32) << 2 | st);
        }
        Ok(out)
    }

    /// `xbatch.json`, `xmask.bin` and the union table in `super/` of `dir`.
    pub fn write(&self, dir: &Path) -> Result<()> {
        self.write_with(dir, 1)
    }

    /// `write` with `threads` workers for the big files of the union table (the same bytes for any number).
    pub fn write_with(&self, dir: &Path, threads: usize) -> Result<()> {
        fs::create_dir_all(dir)?;
        self.sup.write_with(&dir.join("super"), threads)?;
        let j = BatchJson {
            format: BATCH_FORMAT.into(),
            n_rows: self.n_rows(),
            words: self.words,
            n_kid: self.n_kid,
            tmpl: self.tmpl.clone(),
            cfgs: self.cfgs.clone(),
        };
        fs::write(dir.join("xbatch.json"), serde_json::to_vec_pretty(&j)?)?;
        let mut b: Vec<u8> = Vec::with_capacity(16 + self.n_rows() * (8 + 16 * self.words));
        b.extend_from_slice(&MASK_MAGIC);
        b.extend_from_slice(&MASK_VERSION.to_le_bytes());
        b.extend_from_slice(&(self.n_rows() as u32).to_le_bytes());
        b.extend_from_slice(&(self.words as u32).to_le_bytes());
        for r in 0..self.n_rows() {
            b.push(self.cls[r]);
            b.extend_from_slice(&[0; 7]);
            for w in 0..self.words {
                b.extend_from_slice(&self.inm[r * self.words + w].to_le_bytes());
            }
            for w in 0..self.words {
                b.extend_from_slice(&self.drp[r * self.words + w].to_le_bytes());
            }
        }
        fs::write(dir.join("xmask.bin"), b)?;
        Ok(())
    }

    pub fn read(dir: &Path) -> Result<Batch> {
        let ctx = || dir.display().to_string();
        let j: BatchJson =
            serde_json::from_slice(&fs::read(dir.join("xbatch.json")).with_context(ctx)?)?;
        if j.format != BATCH_FORMAT {
            bail!(
                "{}: batch format {}, expected {BATCH_FORMAT}",
                ctx(),
                j.format
            );
        }
        let sup = Table::read(&dir.join("super"))?;
        let m = fs::read(dir.join("xmask.bin")).with_context(ctx)?;
        if m.len() < 16 || m[0..4] != MASK_MAGIC {
            bail!("{}: not an xgrid mask file", ctx());
        }
        let u = |o: usize| u32::from_le_bytes([m[o], m[o + 1], m[o + 2], m[o + 3]]) as usize;
        if u(4) != MASK_VERSION as usize {
            bail!("{}: mask version {}, expected {MASK_VERSION}", ctx(), u(4));
        }
        let (nr, words) = (u(8), u(12));
        let rec = 8 + 16 * words;
        if nr != j.n_rows || words != j.words || nr != sup.sigs.len() || m.len() != 16 + nr * rec {
            bail!(
                "{}: mask file does not fit the batch (rows {nr}, words {words}, size {})",
                ctx(),
                m.len()
            );
        }
        let (mut cls, mut inm, mut drp) = (
            Vec::with_capacity(nr),
            Vec::with_capacity(nr * words),
            Vec::with_capacity(nr * words),
        );
        let w64 = |o: usize| u64::from_le_bytes(m[o..o + 8].try_into().unwrap_or([0; 8]));
        for r in 0..nr {
            let o = 16 + r * rec;
            cls.push(m[o]);
            for w in 0..words {
                inm.push(w64(o + 8 + 8 * w));
            }
            for w in 0..words {
                drp.push(w64(o + 8 + 8 * words + 8 * w));
            }
        }
        Ok(Batch {
            tmpl: j.tmpl,
            cfgs: j.cfgs,
            sup,
            cls,
            words,
            inm,
            drp,
            n_kid: j.n_kid,
        })
    }
}

/// Drop-in for `Table::read` in the evaluator: a directory with `xbatch.json` is a batch — the table of config `id` (with the derived lot index, as `Table::read` returns it); any other directory is a single table (`id` unused).
pub fn read_table(dir: &Path, id: &str) -> Result<Table> {
    if dir.join("xbatch.json").exists() {
        let b = Batch::read(dir)?;
        let i = b
            .index_of(id)
            .with_context(|| format!("{}: no entry config {id} in the batch", dir.display()))?;
        let mut t = b.view(i)?;
        t.derive();
        return Ok(t);
    }
    Table::read(dir)
}

/// The batch of the configs of `inp`: one table build per distinct signal on `threads` threads.
pub fn build_batch(inp: &BatchIn, threads: usize) -> Result<(Batch, BatchStat)> {
    let t0 = Instant::now();
    compatible(&inp.cfgs)?;
    let c0 = &inp.cfgs[0];
    // the window meta and the checks of `table::build` on the shared keys (it refuses the entry paths a table cannot represent), with no signal
    let mut tmpl = build(&BuildIn {
        syms: inp.syms,
        src: inp.src,
        side: inp.side,
        p: c0.p,
        sigs: &[],
        skip: None,
        window: inp.window.clone(),
        own: inp.own.clone(),
        graph: inp.graph.clone(),
        entry_line: String::new(),
        horizon_ms: inp.horizon_ms,
        base: inp.base,
        cells: None,
    })?
    .meta;
    tmpl.params_debug = String::new();
    let pl = plan(&inp.cfgs)?;
    let work: Vec<usize> = (0..pl.rows.len()).collect();
    let (rc, ctx) = (rowcache::get(), row_ctx(inp));
    let tl = super::table::xtimes().then(|| Mutex::new(Vec::<(f64, f64, usize)>::new()));
    let t_rows = Instant::now();
    let order = work_order(inp, &pl, threads);
    let res = par_map(&order, threads, |&r| {
        let s = t_rows.elapsed().as_secs_f64();
        let t = row_build_with(rc, &ctx, inp, &pl.rows[r], !pl.walk[r]);
        if let Some(m) = &tl {
            if let Ok(mut g) = m.lock() {
                g.push((s, t_rows.elapsed().as_secs_f64(), r));
            }
        }
        t
    });
    // the results come back in the order the rows were handed out; put each in the place of its row (the first error in the order of the rows, as before)
    let mut slots: Vec<Option<Result<Table>>> = (0..work.len()).map(|_| None).collect();
    for (r, t) in order.iter().zip(res) {
        slots[*r] = Some(t);
    }
    let built: Vec<Table> = slots
        .into_iter()
        .map(|t| t.context("xgrid batch: a row was not built"))
        .collect::<Result<Vec<_>>>()?
        .into_iter()
        .collect::<Result<_>>()?;
    if let Some(m) = tl {
        let iv = m.into_inner().unwrap_or_default();
        xtimes_rows(
            &iv,
            &pl.rows,
            inp.syms,
            threads,
            t_rows.elapsed().as_secs_f64(),
        );
    }
    let t_from = Instant::now();
    let cfgs: Vec<CfgMeta> = inp
        .cfgs
        .iter()
        .map(|c| CfgMeta {
            id: c.id.to_string(),
            params_debug: format!("{:?}", c.p),
            ..CfgMeta::default()
        })
        .collect();
    let b = Batch::from_built_par(tmpl, cfgs, &pl, built, threads)?;
    if super::table::xtimes() {
        eprintln!(
            "xtimes batch: from_built {:.3} s",
            t_from.elapsed().as_secs_f64()
        );
    }
    let walked_rows = (0..b.n_rows())
        .filter(|&r| pl.walk[r] && b.cls[r] & C_CLASS == C_OK)
        .count();
    let single_walked_rows = (0..inp.cfgs.len())
        .map(|i| {
            (0..b.n_rows())
                .filter(|&r| {
                    b.bit(&b.inm, r, i) && !b.bit(&b.drp, r, i) && b.cls[r] & C_CLASS == C_OK
                })
                .count()
        })
        .sum();
    let st = BatchStat {
        rows: b.n_rows(),
        stream_rows: pl.n_stream.iter().sum(),
        walked_rows,
        single_walked_rows,
        drop_only_rows: pl.walk.iter().filter(|&&w| !w).count(),
        build_s: t0.elapsed().as_secs_f64(),
    };
    Ok((b, st))
}

/// Days after the signal's day whose files a row's walk can read (the 72 h horizon).
const WEIGHT_DAYS: usize = 3;

/// The order in which the rows are handed to the workers: the `2 × threads` rows whose days (the signal's and the next ones) have the biggest source files first, the heaviest first, then every other row in the
/// order of the plan. A row's walk is as long as the trades of its days, and a heavy row that starts last runs alone at the end of the stage; the rest stay in plan order, which keeps the rows that read the same
/// coin-day together (the day cache). Only the order of the work changes: each row is built from itself alone and its table goes to its own place. A source with no file sizes gives the plan order.
fn work_order(inp: &BatchIn, pl: &Plan, threads: usize) -> Vec<usize> {
    let n = pl.rows.len();
    let first = (2 * threads).min(n);
    if first == 0 || threads < 2 {
        return (0..n).collect();
    }
    let w: Vec<u64> = (0..n)
        .map(|r| {
            let sg = &pl.rows[r];
            let name = &inp.syms[usize::from(sg.sym)].name;
            (0..=WEIGHT_DAYS)
                .map(|k| inp.src.day_weight(name, usize::from(sg.day) + k))
                .sum()
        })
        .collect();
    let mut by: Vec<usize> = (0..n).collect();
    by.sort_by(|&a, &b| w[b].cmp(&w[a]).then(a.cmp(&b)));
    let head: HashSet<usize> = by[..first].iter().copied().filter(|&r| w[r] > 0).collect();
    let mut order: Vec<usize> = by[..first]
        .iter()
        .copied()
        .filter(|r| head.contains(r))
        .collect();
    order.extend((0..n).filter(|r| !head.contains(r)));
    order
}

/// `P42_XTIMES=1`: how the row stage of `build_batch` ends — `iv` = (start s, end s, row) of every row, `wall` = the stage's wall. Prints the time from which fewer than 3 rows were in flight and the heaviest rows.
fn xtimes_rows(iv: &[(f64, f64, usize)], rows: &[TSig], syms: &[Sym], threads: usize, wall: f64) {
    let mut ev: Vec<(f64, i32)> = iv.iter().flat_map(|&(a, b, _)| [(a, 1), (b, -1)]).collect();
    ev.sort_by(|x, y| x.0.total_cmp(&y.0).then(x.1.cmp(&y.1)));
    let (mut cur, mut last3, mut low) = (0i32, 0.0f64, 0.0f64);
    let mut prev = 0.0f64;
    for &(t, d) in &ev {
        if cur < 3 && prev < wall {
            low += t - prev;
        }
        if cur >= 3 {
            last3 = t;
        }
        cur += d;
        prev = t;
    }
    let mut heavy: Vec<&(f64, f64, usize)> = iv.iter().collect();
    heavy.sort_by(|x, y| (y.1 - y.0).total_cmp(&(x.1 - x.0)));
    let top: Vec<String> = heavy
        .iter()
        .take(3)
        .map(|&&(a, b, r)| {
            format!(
                "{} {:.3} s (start {:.3})",
                syms.get(usize::from(rows[r].sym))
                    .map_or("?", |s| s.name.as_str()),
                b - a,
                a
            )
        })
        .collect();
    let sum: f64 = iv.iter().map(|x| x.1 - x.0).sum();
    eprintln!(
        "xtimes rows: {} rows on {} threads, wall {:.3} s, row-seconds {:.3}, fewer than 3 rows in flight {:.3} s (the last time 3+ ran: {:.3} s), heaviest: {}",
        iv.len(),
        threads,
        wall,
        sum,
        low,
        last3,
        top.join("; ")
    );
}

/// First difference of two files, named by the section of the table format.
fn first_diff(a: &[u8], b: &[u8]) -> Option<String> {
    use super::table::{FUND_BYTES, LOT_BYTES, SIG_BYTES, TICK_BYTES};
    if a == b {
        return None;
    }
    if a.len() < 24 || b.len() < 24 || a.len() != b.len() || a[..24] != b[..24] {
        return Some(format!("sizes {} / {} or header differ", a.len(), b.len()));
    }
    let n = |o: usize| u32::from_le_bytes([a[o], a[o + 1], a[o + 2], a[o + 3]]) as usize;
    let (ns, nl, nt) = (n(8), n(12), n(16));
    let o = a.iter().zip(b).position(|(x, y)| x != y).unwrap_or(0);
    let secs = [
        ("SIG", SIG_BYTES, ns),
        ("LOT", LOT_BYTES, nl),
        ("TICK", TICK_BYTES, nt),
        ("FUND", FUND_BYTES, usize::MAX),
    ];
    let mut at = 24;
    for (name, w, cnt) in secs {
        let end = if cnt == usize::MAX {
            a.len()
        } else {
            at + w * cnt
        };
        if o < end {
            return Some(format!("{name} row {} byte {}", (o - at) / w, (o - at) % w));
        }
        at = end;
    }
    Some(format!("byte {o}"))
}

/// Parity of every config: the masked view of the batch against `table::build` of the config alone, file by file (`xtable.bin` and `xtable.json` byte-equal). `b` is normally the batch READ
/// back from disk, so the write / read round trip is inside the check. Returns one line per config that differs (empty: all equal).
pub fn check(b: &Batch, inp: &BatchIn, scratch: &Path, threads: usize) -> Result<Vec<String>> {
    let idx: Vec<usize> = (0..inp.cfgs.len()).collect();
    let res = par_map(&idx, threads, |&i| -> Result<Option<String>> {
        let c = &inp.cfgs[i];
        let single = build(&BuildIn {
            syms: inp.syms,
            src: inp.src,
            side: inp.side,
            p: c.p,
            sigs: c.sigs,
            skip: c.skip,
            window: inp.window.clone(),
            own: inp.own.clone(),
            graph: inp.graph.clone(),
            entry_line: c.id.to_string(),
            horizon_ms: inp.horizon_ms,
            base: inp.base,
            cells: None,
        })?;
        let (da, db) = (
            scratch.join(format!("single-{i}")),
            scratch.join(format!("view-{i}")),
        );
        single.write(&da)?;
        let mut view = b.view(i)?;
        view.write(&db)?;
        let mut why = None;
        for f in ["xtable.bin", "xtable.json"] {
            let (x, y) = (fs::read(da.join(f))?, fs::read(db.join(f))?);
            if let Some(d) = first_diff(&x, &y) {
                why = Some(format!("{}: {f}: {d}", c.id));
                break;
            }
        }
        // the derived lot index (not in the file): the same slice, the same index, lot by lot
        if why.is_none() {
            let mut single = single;
            single.derive();
            view.derive();
            let bad = single.idx.len() != view.idx.len()
                || single
                    .idx
                    .iter()
                    .zip(&view.idx)
                    .any(|(x, y)| format!("{x:?}") != format!("{y:?}"));
            if bad {
                why = Some(format!("{}: the derived lot index differs", c.id));
            }
        }
        let _ = fs::remove_dir_all(&da);
        let _ = fs::remove_dir_all(&db);
        Ok(why)
    });
    if res.len() != idx.len() {
        bail!(
            "xgrid batch check: {} of {} configs checked",
            res.len(),
            idx.len()
        );
    }
    let mut out = Vec::new();
    for r in res {
        if let Some(w) = r? {
            out.push(w);
        }
    }
    Ok(out)
}

/// Build, write and log one batch; with `check_scratch` also the parity against the single tables (an error when one config differs).
pub fn hook(dir: &Path, inp: &BatchIn, threads: usize, check_scratch: Option<&Path>) -> Result<()> {
    let (b, st) = build_batch(inp, threads)?;
    let t1 = Instant::now();
    b.write_with(dir, threads)?;
    let sz = |f: &str| fs::metadata(dir.join(f)).map_or(0, |m| m.len());
    eprintln!(
        "xgrid batch {}: configs {}, stream rows {} (sum), union rows {} ({:.2} per row), walked rows {} against {} walked by single tables ({:.2}x), dropped-only rows {}, ticks {}, funding {}; built in {:.2} s on {} threads, written in {:.2} s ({:.1} MB)",
        inp.window,
        b.cfgs.len(),
        st.stream_rows,
        st.rows,
        st.stream_rows as f64 / st.rows.max(1) as f64,
        st.walked_rows,
        st.single_walked_rows,
        st.single_walked_rows as f64 / st.walked_rows.max(1) as f64,
        st.drop_only_rows,
        b.sup.ticks.len(),
        b.sup.fund.len(),
        st.build_s,
        threads,
        t1.elapsed().as_secs_f64(),
        (sz("super/xtable.bin") + sz("xmask.bin")) as f64 / 1e6
    );
    if let Some(sc) = check_scratch {
        let t2 = Instant::now();
        fs::create_dir_all(sc)?;
        let t3 = Instant::now();
        let rb = Batch::read(dir)?;
        let read_s = t3.elapsed().as_secs_f64();
        let t4 = Instant::now();
        let mut view_rows = 0usize;
        for i in 0..rb.cfgs.len() {
            view_rows += rb.view(i)?.sigs.len();
        }
        eprintln!(
            "xgrid batch {}: read back in {:.2} s, the views of all {} configs in {:.2} s ({} rows)",
            inp.window,
            read_s,
            rb.cfgs.len(),
            t4.elapsed().as_secs_f64(),
            view_rows
        );
        let diffs = check(&rb, inp, sc, threads)?;
        eprintln!(
            "xgrid batch parity {}: {} configs, {} different ({:.1} s)",
            inp.window,
            b.cfgs.len(),
            diffs.len(),
            t2.elapsed().as_secs_f64()
        );
        if !diffs.is_empty() {
            bail!("xgrid batch parity: {}", diffs.join("; "));
        }
    }
    Ok(())
}

struct Item {
    vi: usize,
    id: String,
    p: Params,
    side: Side,
    sigs: Vec<TSig>,
    skip: Option<HashSet<(u16, i64)>>,
}

/// Hook of `breakout tick` (`P42_XBATCH=<dir>`): collects, per variant, what the engine passes to the portfolio (the stream and the `fu` skip set), and builds ONE batch table of the window
/// after phase 2. `P42_XWIN`, `P42_XOWN`, `P42_XHORIZON_H`, `P42_XGRAPH` as for `P42_XTABLE`; `P42_XBATCH_CHECK=<scratch dir>` also checks every config against the single table.
pub struct Collector {
    dir: PathBuf,
    check: Option<PathBuf>,
    items: Mutex<Vec<Item>>,
}

impl Collector {
    pub fn from_env() -> Option<Collector> {
        let dir = std::env::var("P42_XBATCH").ok().filter(|v| !v.is_empty())?;
        let check = std::env::var("P42_XBATCH_CHECK")
            .ok()
            .filter(|v| !v.is_empty())
            .map(PathBuf::from);
        Some(Collector {
            dir: PathBuf::from(dir),
            check,
            items: Mutex::new(Vec::new()),
        })
    }

    /// Variant number `vi` (file order = the order of configs in the batch).
    pub fn add(
        &self,
        vi: usize,
        (id, p, side): (&str, &Params, Side),
        sigs: &[TSig],
        skip: Option<&HashSet<(u16, i64)>>,
    ) {
        if let Ok(mut g) = self.items.lock() {
            g.push(Item {
                vi,
                id: id.to_string(),
                p: p.clone(),
                side,
                sigs: sigs.to_vec(),
                skip: skip.cloned(),
            });
        }
    }

    pub fn finish(
        self,
        syms: &[Sym],
        src: &dyn TradeSrc,
        base: &Params,
        threads: usize,
    ) -> Result<()> {
        let mut items = self
            .items
            .into_inner()
            .map_err(|_| anyhow::anyhow!("xgrid batch: collector poisoned"))?;
        items.sort_by_key(|x| x.vi);
        let Some(first) = items.first() else {
            bail!("xgrid batch: no variants collected");
        };
        let side = first.side;
        if items.iter().any(|x| x.side != side) {
            bail!("xgrid batch: one side per batch (P42_SIDES)");
        }
        let own = std::env::var("P42_XOWN").unwrap_or_default();
        let (lo, hi) = own.split_once(',').unwrap_or(("", ""));
        let hz: i64 = std::env::var("P42_XHORIZON_H")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(72);
        let inp = BatchIn {
            syms,
            src,
            side,
            window: std::env::var("P42_XWIN").unwrap_or_default(),
            own: (lo.to_string(), hi.to_string()),
            graph: std::env::var("P42_XGRAPH").unwrap_or_default(),
            horizon_ms: hz * 3_600_000,
            base,
            cfgs: items
                .iter()
                .map(|x| CfgIn {
                    id: &x.id,
                    p: &x.p,
                    sigs: &x.sigs,
                    skip: x.skip.as_ref(),
                })
                .collect(),
        };
        hook(&self.dir, &inp, threads, self.check.as_deref())
    }
}

#[cfg(test)]
mod tests;
