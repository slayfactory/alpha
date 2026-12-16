//! TK-1112 part B: a run over the entry configs of a batch as the axis `en` against the separate runs of each config (`--entry`), on synthetic windows with real tapes: every box of every config
//! bit for bit (all eight kinds of portfolio key, `fu` and `reentry` together, two windows, the first-come state), the trade lists of the walk, the files of the command (`top.csv`, the dump),
//! and the refusals. The batch is assembled by `Batch::from_built` from rows built here (a tape per signal walked by `table::walk_tape`, the lots, the funding); that the real builder
//! (`table::build` per row) makes the same rows as a table per config is the in-process check `P42_XBATCH_CHECK` (`batch.rs`).

use super::*;
use crate::breakout::ftab::{filter_sigs, skip_set, FeatTab};
use crate::breakout::tick::{SwTag, TSig};
use crate::breakout::trade::frac;
use crate::breakout::xgrid::batch::{plan, CfgIn, CfgMeta};
use crate::breakout::xgrid::eval::{self, EvalOpts, Rank};
use crate::breakout::xgrid::kernel::RuleTab;
use crate::breakout::xgrid::plug::{ValEntry, ValTab};
use crate::breakout::xgrid::spec::{parse_spec, Axis, Source, PORT_KEYS};
use crate::breakout::xgrid::table::{
    walk_tape, Fnd, Lot, Meta, Sig, F_DROPPED, F_OWNED, F_OWNKEY, F_WOULD,
};
use crate::breakout::xgrid::walk::{PortC, VarOut, View};
use crate::breakout::xgrid::xcols::KnownAt;
use crate::breakout::Side;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

/// The entry lines of the test batches (engine lines on `Params::base()`): filters on and off, `fu` 1 and 0, signal keys, another zone.
const ENTRY_LINES: [&str; 5] = [
    "a ew=5 nc24=0",
    "b ew=5 nc24=190000",
    "c ew=5 nc24=190000 fa=s0004 fo=hi fv=0.5 fu=1",
    "d ew=5 nc24=190000 fa=s0004 fo=hi fv=0.5 fu=0",
    "e ew=5 e=0.3 fa=h3n fo=hi fv=0.5 fu=1",
];

fn entries() -> Vec<Entry> {
    parse_entries(&ENTRY_LINES.join("\n"), &Params::base()).unwrap()
}

fn tsig(ms: i64, sym: u16, level: u32, own: bool, zone: i64) -> TSig {
    TSig {
        ms,
        sym,
        level,
        dist: (ms % 5) as u32,
        t: (ms / 60_000) as u32,
        day: (ms / 86_400_000) as u16,
        idx: (ms % 1000) as u32,
        lp: -(1_000_000 + i64::from(level)),
        far: -(1_000_000 + i64::from(level)),
        ws: false,
        nxt: 0,
        lx: 0,
        zone,
        pa: 0,
        lv: [0; 8],
        lv_n: 0,
        sw: SwTag {
            own,
            ..SwTag::default()
        },
        deep: 0,
    }
}

/// What «the engine» makes of a signal: class 0–2 a lot (a tape of its own, the stored ticks of `walk_tape`, funding), 3 entry rejected, 4 units bad; the dropped form with `F_WOULD` for 0–2.
fn row_class(sg: &TSig) -> u8 {
    ((sg.ms / 7 + i64::from(sg.level)) % 5) as u8
}

fn real_row(sg: &TSig, dropped: bool) -> Table {
    let class = row_class(sg);
    let own = if sg.sw.own { F_OWNKEY } else { 0 };
    let mut t = Table::default();
    if dropped {
        t.sigs.push(Sig {
            sig_ms: sg.ms,
            lp: sg.lp,
            ref_net: f64::NAN,
            level: sg.level,
            lot_lo: u32::MAX,
            sym: sg.sym,
            flags: own | F_DROPPED | if class < 3 { F_WOULD } else { 0 },
            ..Sig::default()
        });
        return t;
    }
    match class {
        3 => t.meta.n_entry_rej = 1,
        4 => t.meta.n_units_bad = 1,
        _ => {
            let mut rng = Rng((sg.ms as u64) ^ (u64::from(sg.level) << 40) ^ 0x9e37_79b9_7f4a_7c15);
            let s = Side::Short.s();
            let ex = Params::base().exit;
            // the tape: ms increasing with ties, a random walk with a drift on a 5e5 grid around 100.0, random aggressor side
            let (mut ms, mut px) = (sg.ms + 20_000, 10_000_000_000i64);
            let drift = rng.below(3) as i64 - 1;
            let mut tp = Vec::new();
            for _ in 0..1500 {
                ms += rng.below(40) as i64;
                px += (rng.below(7) as i64 - 3) * 500_000
                    + drift * 500_000 * i64::from(rng.below(8) == 0);
                tp.push((ms, px, rng.below(2) == 0));
            }
            let k0 = 5;
            let (entry_ms, px0, _) = tp[k0];
            let p0 = s * px0;
            let lp = s * (px0 - px0 / 500);
            let mut it = tp[k0 + 1..].iter().copied();
            let end = walk_tape(
                &mut || it.next(),
                entry_ms,
                s,
                (p0, lp, false),
                (ex.lat_exit_ms, ex.x_side),
                i64::MAX,
                &mut t.ticks.vec_mut(),
            );
            let nf = rng.below(3) as u32;
            for _ in 0..nf {
                t.fund.push(Fnd {
                    ms: tp[k0 + 1 + rng.below(1000) as usize].0,
                    rate_e8: (rng.below(2000) as i64 - 1000) * 100,
                    mark: p0.abs() + rng.below(100) as i64,
                });
            }
            let natr = [30_000i64, 60_000, 120_000][rng.below(3) as usize];
            t.sigs.push(Sig {
                sig_ms: sg.ms,
                lp,
                unit_tp: natr,
                unit_tr: natr,
                ref_net: 0.0,
                ref_exit_ms: entry_ms,
                level: sg.level,
                lot_lo: 0,
                kid: 0,
                ent_day: 20_320 + rng.below(380) as i32,
                sym: sg.sym,
                flags: own | if rng.below(8) != 0 { F_OWNED } else { 0 },
                ref_kind: 0,
            });
            t.lots.push(Lot {
                present: 1,
                eod: u8::from(end.eod),
                entry_ms,
                p0,
                e: p0 + frac(p0.abs(), ex.slip_bps, 10_000),
                trig_ms: entry_ms,
                last_ms: end.last_ms,
                last_p: end.last_p,
                tick_lo: 0,
                tick_hi: t.ticks.len() as u32,
                fund_lo: 0,
                fund_hi: nf,
                ..Lot::default()
            });
            t.lots.push(Lot::default());
        }
    }
    t
}

/// The streams of the configs over a universe of signals: each config takes a random subset (in the engine order, the same signal in many configs; some pairs differ only by `zone`) and a
/// random skip set or none.
struct World {
    streams: Vec<Vec<TSig>>,
    skips: Vec<Option<HashSet<(u16, i64)>>>,
}

fn world(rng: &mut Rng, n: usize, t0: i64) -> World {
    let mut uni: Vec<TSig> = Vec::new();
    for k in 0..150 {
        let ms = t0 + (rng.below(4000) as i64) * 1000 + k;
        let (sym, level) = (rng.below(4) as u16, 1 + rng.below(6) as u32);
        uni.push(tsig(ms, sym, level, rng.below(5) == 0, 100));
        if rng.below(4) == 0 {
            uni.push(tsig(ms, sym, level, false, 200));
        }
    }
    let mut w = World {
        streams: Vec::new(),
        skips: Vec::new(),
    };
    for i in 0..n {
        let mut s: Vec<TSig> = uni
            .iter()
            .filter(|_| rng.below(100) < 40 + (i as u64 * 9) % 50)
            .copied()
            .collect();
        s.sort_unstable_by_key(|x| (x.ms, x.lx == 0, x.dist, x.sym, x.level));
        s.dedup_by_key(|x| (x.sym, x.ms));
        let skip = (rng.below(3) != 0).then(|| {
            s.iter()
                .filter(|_| rng.below(4) == 0)
                .map(|x| (x.sym, x.ms))
                .collect::<HashSet<_>>()
        });
        w.streams.push(s);
        w.skips.push(skip);
    }
    w
}

fn tmpl(name: &str, own_lo: &str) -> Meta {
    Meta {
        format: "xgrid-table v1".into(),
        window: name.into(),
        side: "short".into(),
        own_lo: own_lo.into(),
        own_hi: "2026-11-13".into(),
        syms: ["AAA", "BBB", "CCC", "DDD"].map(String::from).to_vec(),
        ..Meta::default()
    }
}

/// A batch of the entry configs `es` over a world.
fn batch_of(w: &World, es: &[Entry], meta: &Meta) -> Batch {
    let cfgs: Vec<CfgIn> = es
        .iter()
        .enumerate()
        .map(|(i, e)| CfgIn {
            id: &e.id,
            p: &e.p,
            sigs: &w.streams[i],
            skip: w.skips[i].as_ref(),
        })
        .collect();
    let pl = plan(&cfgs).unwrap();
    let built: Vec<Table> = (0..pl.rows.len())
        .map(|r| real_row(&pl.rows[r], !pl.walk[r]))
        .collect();
    let metas: Vec<CfgMeta> = es
        .iter()
        .map(|e| CfgMeta {
            id: e.id.clone(),
            params_debug: format!("{:?}", e.p),
            ..CfgMeta::default()
        })
        .collect();
    Batch::from_built(meta.clone(), metas, &pl, built).unwrap()
}

fn world_batches(es: &[Entry]) -> Vec<Batch> {
    let mut rng = Rng(0x1234_5678_9abc_def1);
    [
        ("w1", "2025-08-01", 1_000_000i64),
        ("w2", "2026-03-01", 9_000_000),
    ]
    .iter()
    .map(|&(name, lo, t0)| {
        let w = world(&mut rng, es.len(), t0);
        batch_of(&w, es, &tmpl(name, lo))
    })
    .collect()
}

/// The views of the separate run of config `i` (one per window) and the masked views of the run over all configs.
fn separate_views(bs: &[Batch], i: usize) -> Vec<View> {
    bs.iter()
        .map(|b| {
            let mut t = b.view(i).unwrap();
            t.derive();
            View::new(t)
        })
        .collect()
}

fn masked_views(bs: &[Batch], n: usize) -> Vec<View> {
    bs.iter()
        .map(|b| {
            let mut t = b.sup.clone();
            t.derive();
            let mut v = View::new(t);
            v.masks = (0..n).map(|i| b.mask_rows(i).unwrap()).collect();
            v
        })
        .collect()
}

const SPEC: &str = "s = 0.3 0.8 2.5
t_low = 0.5 1
a = 1 2
c = 0 5 30
m = 2 3
mm = 30 60
s_glob = 2 4
w = 5 20
p = 2 3
reentry = 0 1
busy = 0 1
fu = 0 1
";

fn eopts(rung: u8, fc: bool) -> EvalOpts {
    EvalOpts {
        threads: 2,
        topk: 10_000_000,
        fc,
        rank: Rank::Sum16,
        dump: None,
        side: -1,
        lat_ms: 0,
        verify: 2,
        rung,
        eblock: 4,
        panel_rows: None,
        distinct_cap: None,
    }
}

fn same_out(a: &VarOut, b: &VarOut) -> bool {
    a.cells == b.cells
        && a.ntr == b.ntr
        && a.n == b.n
        && a.unres == b.unres
        && a.net
            .iter()
            .zip(&b.net)
            .all(|(x, y)| x.to_bits() == y.to_bits())
        && a.sum
            .iter()
            .zip(&b.sum)
            .all(|(x, y)| x.to_bits() == y.to_bits())
}

/// What a test does to the masks before the run (a negative control): `None` — nothing.
type Tamper = Option<fn(&mut [Vec<u32>])>;

/// What a comparison runs: the windows' batches, the configs of the batch, the entry configs of the masked run (`res`: batch configs, or `from=` lines that put a filter on one) and, for each, the
/// config of the batch whose own table the separate run walks (`twin`: itself, or the config the engine built with the same filter), the value columns of each window.
struct Case {
    bs: Vec<Batch>,
    bes: Vec<Entry>,
    res: Vec<Entry>,
    twin: Vec<usize>,
    vts: Vec<Option<ValTab>>,
    spec: &'static str,
    /// Compare the cells, not the boxes: the entry configs of the run hold rows the config of the separate run does not (the rows a `fu = 0` filter removes), so the margin boxes may be narrower
    /// than the separate run's, never different in what a cell gives.
    cell_level: bool,
}

/// What a variant gives, bit for bit (the metrics of a box): the key of the multiset of the cells of a run.
fn outcome_key(v: &VarOut) -> Vec<u64> {
    let mut k = vec![u64::from(v.ntr), u64::from(v.unres)];
    k.extend(v.n.iter().map(|&x| u64::from(x)));
    k.extend(v.net.iter().map(|x| x.to_bits()));
    k.extend(v.sum.iter().map(|x| x.to_bits()));
    k
}

/// The cells of the boxes `top` counted by outcome.
fn cells_by_outcome<'a>(top: impl Iterator<Item = &'a VarOut>) -> BTreeMap<Vec<u64>, u64> {
    let mut m = BTreeMap::new();
    for v in top {
        *m.entry(outcome_key(v)).or_insert(0) += v.cells;
    }
    m
}

fn plain_case() -> Case {
    let es = entries();
    Case {
        bs: world_batches(&es),
        twin: (0..es.len()).collect(),
        res: es.clone(),
        bes: es,
        vts: vec![None, None],
        spec: SPEC,
        cell_level: false,
    }
}

/// The masked views of a case: the lists of the batch configs, the `from=` ones derived from their value columns.
fn case_views(c: &Case) -> Vec<View> {
    c.bs.iter()
        .zip(&c.vts)
        .map(|(b, vt)| {
            let mut t = b.sup.clone();
            t.derive();
            let mut v = View::new(t);
            v.masks = c
                .res
                .iter()
                .map(|e| {
                    b.mask_rows(b.index_of(e.from.as_deref().unwrap_or(&e.id)).unwrap())
                        .unwrap()
                })
                .collect();
            v.filt = derive_lists(
                &mut v.masks,
                &c.res,
                vt.as_ref(),
                std::path::Path::new("test"),
            )
            .unwrap();
            v
        })
        .collect()
}

fn compare_with(rung: u8, fc: bool, tamper: Tamper) -> Result<(), String> {
    compare_case(rung, fc, tamper, &plain_case())
}

/// The run over the entry axis against the separate run of every config: the same boxes (id up to the entry axis, cells), the same metrics to the bit, the same counters. `Err` names the first
/// difference.
fn compare_case(rung: u8, fc: bool, tamper: Tamper, c: &Case) -> Result<(), String> {
    let (es, bs) = (&c.res, &c.bs);
    let n = es.len();
    let axes = parse_spec(c.spec).unwrap();
    let mut maxes = axes.clone();
    maxes.push(Axis {
        key: "en".into(),
        vals: es.iter().map(|e| e.id.clone()).collect(),
    });
    let mut mviews = case_views(c);
    if let Some(f) = tamper {
        mviews.iter_mut().for_each(|v| f(&mut v.masks));
    }
    let msrc = Source::from_spec(&es[0].p, maxes, -1, 0, &[], es).unwrap();
    let mres = eval::run(&mviews, &msrc, &eopts(rung, fc)).unwrap();
    assert_eq!(mres.box_bad, 0, "the margin boxes of the mask run");
    let p_single: u64 = parse_spec(c.spec)
        .unwrap()
        .iter()
        .filter(|a| PORT_KEYS.contains(&a.key.as_str()))
        .map(|a| a.vals.len() as u64)
        .product();
    let by_id: HashMap<u64, &VarOut> = mres.top.iter().map(|v| (v.id, v)).collect();
    assert_eq!(by_id.len(), mres.top.len(), "an id twice in the mask run");
    let (mut boxes, mut variants, mut invalid, mut trades, mut stops) =
        (0usize, 0u64, 0u64, 0u64, 0u64);
    for (k, e) in es.iter().enumerate() {
        let sviews = separate_views(bs, c.twin[k]);
        let ssrc = Source::from_spec(
            &c.bes[c.twin[k]].p,
            parse_spec(c.spec).unwrap(),
            -1,
            0,
            &[],
            &[],
        )
        .unwrap();
        let sres = eval::run(&sviews, &ssrc, &eopts(rung, fc)).unwrap();
        assert_eq!(sres.box_bad, 0, "the margin boxes of config {}", e.id);
        if c.cell_level {
            let want = cells_by_outcome(sres.top.iter());
            let got = cells_by_outcome(
                mres.top
                    .iter()
                    .filter(|v| (v.id / p_single) % (n as u64) == k as u64),
            );
            if want != got {
                return Err(format!(
                    "config {}: the cells of the separate run give {} outcomes, the mask run {}",
                    e.id,
                    want.len(),
                    got.len()
                ));
            }
            trades += sres
                .top
                .iter()
                .map(|v| u64::from(v.ntr) * v.cells)
                .sum::<u64>();
            stops += sres
                .top
                .iter()
                .map(|v| u64::from(v.n[0]) * v.cells)
                .sum::<u64>();
            variants += sres.variants;
            invalid += sres.invalid;
            continue;
        }
        for s in &sres.top {
            // id of the single run: e·P + rest; of the mask run: e·N·P + k·P + rest
            let (ex, rest) = (s.id / p_single, s.id % p_single);
            let mid = ex * (n as u64) * p_single + (k as u64) * p_single + rest;
            let m = by_id.get(&mid).ok_or_else(|| {
                format!("config {}: box {} (mask id {mid}) is missing", e.id, s.id)
            })?;
            if !same_out(s, m) {
                return Err(format!(
                    "config {} box {}: cells {} vs {}, trades {} vs {}, sum16 {} vs {}",
                    e.id,
                    s.id,
                    s.cells,
                    m.cells,
                    s.ntr,
                    m.ntr,
                    s.sum16(),
                    m.sum16()
                ));
            }
            trades += u64::from(s.ntr);
            stops += u64::from(s.n[0]);
        }
        boxes += sres.top.len();
        variants += sres.variants;
        invalid += sres.invalid;
    }
    if !c.cell_level && boxes != mres.top.len() {
        return Err(format!("boxes: separate {boxes}, mask {}", mres.top.len()));
    }
    if variants != mres.variants || invalid != mres.invalid {
        return Err(format!(
            "variants {variants} vs {}, invalid {invalid} vs {}",
            mres.variants, mres.invalid
        ));
    }
    // the comparison is not empty: trades happen, stops happen, boxes are wider than a cell, cells of an entry config are refused
    assert!(trades > 1000, "trades {trades}");
    assert!(stops > 100, "stops {stops}");
    assert!(mres.top.iter().any(|v| v.cells > 1));
    assert!(mres.top.iter().any(|v| v.cells == 1));
    assert!(invalid > 0, "no invalid fu × reentry cell was exercised");
    Ok(())
}

/// Two configs hold each other's rows.
fn swap_two_configs(m: &mut [Vec<u32>]) {
    m.swap(1, 2);
}

/// Every dropped row loses `F_WOULD`: the levels of the configs that drop candidates (`fu = 1`) are no longer used up by them.
fn forget_would(m: &mut [Vec<u32>]) {
    for x in m.iter_mut().flatten() {
        *x &= !crate::breakout::xgrid::walk::MR_WOULD;
    }
}

/// One row of config `a` is gone.
fn lose_a_row(m: &mut [Vec<u32>]) {
    let k = m[0].len() / 2;
    m[0].remove(k);
}

/// The comparison has teeth: a wrong mask is found on the same spec and data (every difference the walk can see: another config's rows, a dropped row that no longer uses its level up, a missing row).
#[test]
fn a_wrong_mask_is_found_by_the_comparison() {
    for (name, f) in [
        ("swapped", swap_two_configs as fn(&mut [Vec<u32>])),
        ("no F_WOULD", forget_would),
        ("a row lost", lose_a_row),
    ] {
        let r = compare_with(7, false, Some(f));
        assert!(r.is_err(), "the comparison did not see `{name}`");
    }
}

#[test]
fn mask_run_equals_separate_runs_rung7() {
    compare_with(7, false, None).unwrap();
}

/// Rung 8 (the default of the engine: every outcome of the table up front, the searches shared in groups of a block) and rung 9 (the block matrix).
#[test]
fn mask_run_equals_separate_runs_rung8() {
    compare_with(8, false, None).unwrap();
}

#[test]
fn mask_run_equals_separate_runs_rung8_first_come() {
    compare_with(8, true, None).unwrap();
}

/// Rung 10, the default (the configs with a rule column are served by the block's tables too).
#[test]
fn mask_run_equals_separate_runs_rung10() {
    compare_with(10, false, None).unwrap();
}

#[test]
fn mask_run_equals_separate_runs_rung10_first_come() {
    compare_with(10, true, None).unwrap();
}

#[test]
fn mask_run_equals_separate_runs_rung9() {
    compare_with(9, false, None).unwrap();
}

#[test]
fn mask_run_equals_separate_runs_first_come() {
    compare_with(7, true, None).unwrap();
}

#[test]
fn mask_run_equals_separate_runs_reference_kernel() {
    compare_with(2, false, None).unwrap();
}

/// The trade list of the walk (`xgrid parity`): the masked superset gives the rows of the config's own table, entry by entry, to the digit.
#[test]
fn trade_lists_of_the_mask_equal_the_view() {
    let es = entries();
    let bs = world_batches(&es);
    let mviews = masked_views(&bs, es.len());
    let src = Source::from_spec(
        &es[0].p,
        parse_spec("s = 0.8 2.5\nt_low = 0.5\nc = 5\nm = 3").unwrap(),
        -1,
        0,
        &[],
        &[],
    )
    .unwrap();
    let mut rows = 0;
    for (k, e) in es.iter().enumerate() {
        let sviews = separate_views(&bs, k);
        for ei in 0..src.e_count() {
            let c = src.exit_at(ei, -1, 0).unwrap();
            for (mv, sv) in mviews.iter().zip(&sviews) {
                let mut pc = PortC::new(&e.p).unwrap();
                pc.cool_ms = 5 * 60_000;
                // rung 7 (the walk's own lots) and rung 10 (every outcome from the block's tables, the default)
                for rung in [7u8, 10] {
                    pc.mask = 0;
                    let kr = (eval::kernel_of(rung), rung);
                    let want = eval::trace_csv(sv, &c, &pc, kr);
                    pc.mask = k as u16;
                    let got = eval::trace_csv(mv, &c, &pc, kr);
                    rows += want.lines().count() - 1;
                    assert_eq!(want, got, "config {} exit {ei} rung {rung}", e.id);
                }
            }
        }
    }
    assert!(rows > 200, "trade rows {rows}");
}

/// The rows of a mask are the rows of the view, each in the form the view has it in.
#[test]
fn mask_rows_are_the_rows_of_the_view() {
    let es = entries();
    let bs = world_batches(&es);
    for b in &bs {
        for i in 0..es.len() {
            let view = b.view(i).unwrap();
            let rows = b.mask_rows(i).unwrap();
            assert_eq!(rows.len(), view.sigs.len(), "config {i}");
            assert!(rows.windows(2).all(|w| w[0] >> 2 < w[1] >> 2));
            for (m, v) in rows.iter().zip(&view.sigs) {
                let s = &b.sup.sigs[(m >> 2) as usize];
                assert_eq!((s.sig_ms, s.sym, s.level), (v.sig_ms, v.sym, v.level));
                let dropped = v.flags & F_DROPPED != 0;
                assert_eq!(m & 1 != 0, dropped);
                assert_eq!(m & 2 != 0, v.flags & F_WOULD != 0);
                if !dropped {
                    assert!(v.lot_lo != u32::MAX);
                    let (la, lb) = (
                        &b.sup.lots[s.lot_lo as usize],
                        &view.lots[v.lot_lo as usize],
                    );
                    assert_eq!(
                        (
                            la.entry_ms,
                            la.p0,
                            la.e,
                            la.tick_hi - la.tick_lo,
                            la.last_ms
                        ),
                        (
                            lb.entry_ms,
                            lb.p0,
                            lb.e,
                            lb.tick_hi - lb.tick_lo,
                            lb.last_ms
                        )
                    );
                    assert_eq!(s.flags, v.flags, "the full row keeps its flags");
                }
            }
        }
    }
}

#[test]
fn the_entry_axis_is_first_and_exact() {
    let es = entries();
    let src = Source::from_spec(
        &es[0].p,
        parse_spec("c = 0 5\nen = c a\nreentry = 0 1\nfu = 0 1").unwrap(),
        -1,
        0,
        &[],
        &es,
    )
    .unwrap();
    let Source::Grid { pgrid, .. } = &src else {
        panic!("a grid");
    };
    assert_eq!(pgrid.axes[0].name, "en");
    assert_eq!(pgrid.axes[0].vals, vec![2, 0]);
    assert_eq!(pgrid.axes[0].key.margin_axis(), None);
    assert_eq!(pgrid.np_all, 2 * 2 * 2 * 2);
    // the entry config brings its own `fu`; the axis `fu` overrides it; `fu` with `reentry` is refused for a filtering entry only
    let full = pgrid.full().unwrap();
    let mut seen = HashSet::new();
    let mut cell = full.lo;
    for e0 in 0..2u16 {
        for fu in 0..2u16 {
            for re in 0..2u16 {
                cell[0] = e0;
                cell[2] = re;
                cell[3] = fu;
                let pc = pgrid.portc(&cell);
                assert_eq!(pc.mask, [2u16, 0][usize::from(e0)]);
                assert_eq!(pc.fu, fu == 1);
                // `c` (cell 0) filters and carries `fu=1`: no `reentry` other than 0; `a` has no filter: no `fu`
                let ok = if e0 == 0 { re == 0 } else { fu == 0 };
                assert_eq!(pgrid.valid(&pc), ok);
                seen.insert(pgrid.id_of(3, &cell));
                let text = pgrid.describe(pgrid.id_of(3, &cell));
                assert!(
                    text.starts_with(if e0 == 0 { "en=c " } else { "en=a " }),
                    "{text}"
                );
            }
        }
    }
    assert_eq!(seen.len(), 8);
    // `en = all` is every line of the file, in the order of the file
    let all = Source::from_spec(
        &es[0].p,
        parse_spec("en = all\nc = 0 5").unwrap(),
        -1,
        0,
        &[],
        &es,
    )
    .unwrap();
    let Source::Grid { pgrid, .. } = &all else {
        panic!("a grid");
    };
    assert_eq!(pgrid.axes[0].vals, vec![0, 1, 2, 3, 4]);
    // `en` comes first whatever its place in the spec
    assert_eq!(pgrid.axes[1].name, "c");
}

#[test]
fn the_entry_axis_is_refused_without_its_entries() {
    let es = entries();
    let base = &es[0].p;
    let spec =
        |t: &str, es: &[Entry]| Source::from_spec(base, parse_spec(t).unwrap(), -1, 0, &[], es);
    let e = spec("c = 0 5\nen = a", &[]).err().unwrap().to_string();
    assert!(e.contains("--entries"), "{e}");
    let e = spec("c = 0 5\nen = zz", &es).err().unwrap().to_string();
    assert!(e.contains("en=zz") && e.contains("a, b"), "{e}");
    let e = spec("en = a a", &es).err().unwrap().to_string();
    assert!(e.contains("twice"), "{e}");
    let e = spec("c = 0 5", &es).err().unwrap().to_string();
    assert!(e.contains("en = all"), "{e}");
    assert!(
        spec("c = 0 5", &es[..1]).is_ok(),
        "one entry line needs no axis"
    );
    // a list of cell lines names the entry config with `en=<id>`
    let lines = "x1 s=0.8 en=c\nx2 s=0.8 en=d fu=1\nx3 s=1 en=b";
    let Source::List { ports, .. } = Source::from_lines(base, lines, -1, 0, &[], &es).unwrap()
    else {
        panic!("a list");
    };
    assert_eq!(
        ports.iter().map(|p| p.mask).collect::<Vec<_>>(),
        vec![2, 3, 1]
    );
    assert_eq!(
        ports.iter().map(|p| p.fu).collect::<Vec<_>>(),
        vec![true, true, false]
    );
    let e = Source::from_lines(base, "x s=1", -1, 0, &[], &es)
        .err()
        .unwrap()
        .to_string();
    assert!(e.contains("en=<id>"), "{e}");
    let e = Source::from_lines(base, "x s=1 en=q", -1, 0, &[], &es)
        .err()
        .unwrap()
        .to_string();
    assert!(e.contains("en=q"), "{e}");
    // the entries file: ids once, comments and blank lines skipped
    assert_eq!(
        parse_entries("# x\n\na nc24=0\nb nc24=1\n", &Params::base())
            .unwrap()
            .len(),
        2
    );
    assert!(parse_entries("a nc24=0\na nc24=1\n", &Params::base()).is_err());
    assert!(parse_entries("# nothing\n", &Params::base()).is_err());
}

fn xopts(
    dir: &std::path::Path,
    out: &str,
    entry: &str,
    entries: Option<&std::path::Path>,
) -> crate::breakout::xgrid::XOpts {
    crate::breakout::xgrid::XOpts {
        tables: vec![dir.join("w1"), dir.join("w2")],
        graph: None,
        entry: entry.to_string(),
        entries: entries.map(|p| p.to_path_buf()),
        spec: Some(dir.join(if entries.is_some() {
            "spec-en.txt"
        } else {
            "spec.txt"
        })),
        variants: None,
        out: dir.join(out),
        threads: 2,
        topk: 10_000_000,
        fc: false,
        rank: "sum16".into(),
        dump: true,
        check: false,
        parity: false,
        verify_boxes: 2,
        rung: 10,
        eblock: 8,
        xe_cols: None,
        null_draws: 0,
        null_seed: 1112,
        null_min_train: 5,
        null_max_rows: 1_000_000,
        count_distinct: false,
        signal_null: crate::breakout::xgrid::signull::Cfg {
            draws: 0,
            ..Default::default()
        },
    }
}

/// `top.csv` rows as (keys without `en=`, the entry id) → the row without its id; the dump records as bytes.
fn top_rows(path: &std::path::Path) -> Vec<(String, String, String)> {
    let text = fs::read_to_string(path).unwrap();
    text.lines()
        .skip(1)
        .map(|l| {
            let q = l.find(",\"").unwrap();
            let q2 = q + 2 + l[q + 2..].find('"').unwrap();
            let head: Vec<&str> = l[..q].split(',').collect();
            let keys = &l[q + 2..q2];
            let mut en = String::new();
            let kept: Vec<&str> = keys
                .split(' ')
                .filter(|t| match t.strip_prefix("en=") {
                    Some(id) => {
                        en = id.to_string();
                        false
                    }
                    None => true,
                })
                .collect();
            // score, cells | keys | the metrics
            (
                kept.join(" "),
                en,
                format!("{},{}{}", head[0], head[2], &l[q2 + 1..]),
            )
        })
        .collect()
}

fn dump_records(dir: &std::path::Path) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    for e in fs::read_dir(dir.join("dump")).unwrap() {
        let b = fs::read(e.unwrap().path()).unwrap();
        out.extend(b.chunks(eval::DUMP_BYTES).map(<[u8]>::to_vec));
    }
    out
}

/// A variant text without its `en=<id>` token, and the id.
fn take_en(text: &str) -> (String, String) {
    let mut en = String::new();
    let kept: Vec<&str> = text
        .split(' ')
        .filter(|t| match t.strip_prefix("en=") {
            Some(id) => {
                en = id.to_string();
                false
            }
            None => true,
        })
        .collect();
    (kept.join(" "), en)
}

/// The command on batch directories: `--entries` + the spec's `en = all` against `--entry` once per config — `top.csv` rows and the dump records equal, the counters of `run.json` summed.
#[test]
fn the_command_writes_the_same_files() {
    let es = entries();
    let n = es.len();
    let bs = world_batches(&es);
    let dir = std::env::temp_dir().join(format!("xgrid-mask-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    for (b, w) in bs.iter().zip(["w1", "w2"]) {
        b.write(&dir.join(w)).unwrap();
    }
    fs::write(dir.join("spec.txt"), SPEC).unwrap();
    fs::write(dir.join("spec-en.txt"), format!("{SPEC}en = all\n")).unwrap();
    fs::write(
        dir.join("entries.txt"),
        format!("{}\n", ENTRY_LINES.join("\n")),
    )
    .unwrap();
    crate::breakout::xgrid::run(xopts(&dir, "mask", "", Some(&dir.join("entries.txt")))).unwrap();
    // P: the portfolio axes of SPEC — c 3, m 2, mm 2, s_glob 2, w 2, p 2, reentry 2, busy 2, fu 2
    let p_single = 3u64 * 2 * 2 * 2 * 2 * 2 * 2 * 2 * 2;
    let mut want_rows: Vec<(String, String, String)> = Vec::new();
    let mut want_dump: Vec<Vec<u8>> = Vec::new();
    let (mut variants, mut invalid) = (0u64, 0u64);
    for (k, line) in ENTRY_LINES.iter().enumerate() {
        let out = format!("sep{k}");
        crate::breakout::xgrid::run(xopts(&dir, &out, line, None)).unwrap();
        for (keys, _, rest) in top_rows(&dir.join(&out).join("top.csv")) {
            want_rows.push((keys, es[k].id.clone(), rest));
        }
        for mut r in dump_records(&dir.join(&out)) {
            let id = u64::from_le_bytes(r[0..8].try_into().unwrap());
            let mid =
                (id / p_single) * (n as u64) * p_single + (k as u64) * p_single + id % p_single;
            r[0..8].copy_from_slice(&mid.to_le_bytes());
            want_dump.push(r);
        }
        let js: serde_json::Value =
            serde_json::from_slice(&fs::read(dir.join(&out).join("run.json")).unwrap()).unwrap();
        variants += js["variants"].as_u64().unwrap();
        invalid += js["invalid_variants"].as_u64().unwrap();
        assert_eq!(js["box_cells_different"].as_u64(), Some(0));
    }
    let mut got_rows = top_rows(&dir.join("mask").join("top.csv"));
    want_rows.sort();
    got_rows.sort();
    assert_eq!(got_rows.len(), want_rows.len());
    assert!(got_rows == want_rows, "top.csv rows differ");
    let mut got_dump = dump_records(&dir.join("mask"));
    want_dump.sort();
    got_dump.sort();
    assert_eq!(got_dump.len(), want_dump.len());
    assert!(got_dump == want_dump, "dump records differ");
    let js: serde_json::Value =
        serde_json::from_slice(&fs::read(dir.join("mask").join("run.json")).unwrap()).unwrap();
    assert_eq!(js["variants"].as_u64(), Some(variants));
    assert_eq!(js["invalid_variants"].as_u64(), Some(invalid));
    assert_eq!(js["entry_configs"].as_u64(), Some(n as u64));
    assert_eq!(js["box_cells_different"].as_u64(), Some(0));
    // `xselect` names a variant of the masked run: the line of the single run of its entry config with `en=<id>` after the exit keys (TK-1112; before this the entry of run.json was empty)
    let msrc = super::super::xselect::Run::open(&dir.join("mask"))
        .unwrap()
        .source()
        .unwrap();
    for (k, line) in ENTRY_LINES.iter().enumerate() {
        let ssrc = super::super::xselect::Run::open(&dir.join(format!("sep{k}")))
            .unwrap()
            .source()
            .unwrap();
        for id in [0u64, 7, 12_345, 2 * p_single + 3, 5 * p_single - 1] {
            let want = ssrc.describe(id);
            let (e, rest) = (id / p_single, id % p_single);
            let got = msrc.describe(e * (n as u64) * p_single + (k as u64) * p_single + rest);
            let (kept, en) = take_en(&got);
            assert_eq!(en, es[k].id, "{line}: {got}");
            assert_eq!(kept, want, "{line}");
        }
    }
    // one of the two ways to name the entry configs
    assert!(crate::breakout::xgrid::run(xopts(
        &dir,
        "both",
        ENTRY_LINES[0],
        Some(&dir.join("entries.txt"))
    ))
    .is_err());
    // a single table is no batch; a line the batch was not built with is refused
    fs::write(
        dir.join("entries-bad.txt"),
        "a ew=5 nc24=0\nb ew=5 nc24=5\n",
    )
    .unwrap();
    let e = crate::breakout::xgrid::run(xopts(&dir, "bad", "", Some(&dir.join("entries-bad.txt"))))
        .err()
        .unwrap()
        .to_string();
    assert!(
        e.contains("batch config b was") && e.contains("other keys"),
        "{e}"
    );
    let _ = fs::remove_dir_all(&dir);
}

/// TK-1112 part D: the null built into the sweep. The outputs of the sweep (`top.csv`, the dump) are byte for byte those of the run without it; `run.json` carries the distinct result vectors (equal to
/// the distinct payloads of the dump) and the null block; the same null made from the stored dump by `xsweepnull` (the base cell run on its own, its box in a dump of its own) equals the one built in.
#[test]
fn the_null_is_built_into_the_sweep() {
    let bs = world_batches(&entries());
    let dir = std::env::temp_dir().join(format!("xgrid-null-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    for (b, w) in bs.iter().zip(["w1", "w2"]) {
        b.write(&dir.join(w)).unwrap();
    }
    fs::write(dir.join("spec.txt"), SPEC).unwrap();
    fs::write(dir.join("base.txt"), "base\n").unwrap();
    let line = ENTRY_LINES[0];
    crate::breakout::xgrid::run(xopts(&dir, "off", line, None)).unwrap();
    let mut on = xopts(&dir, "on", line, None);
    on.null_draws = 60;
    on.null_min_train = 3;
    on.signal_null.draws = 12;
    crate::breakout::xgrid::run(on).unwrap();
    // the base cell alone, as `--variants` (the box with id 0)
    let mut b = xopts(&dir, "basecell", line, None);
    b.spec = None;
    b.variants = Some(dir.join("base.txt"));
    b.null_draws = 20;
    b.null_min_train = 3;
    crate::breakout::xgrid::run(b).unwrap();
    let rd = |o: &str, f: &str| fs::read(dir.join(o).join(f)).unwrap();
    assert!(
        rd("off", "top.csv") == rd("on", "top.csv"),
        "top.csv differs with the null on"
    );
    let (mut a, mut c) = (
        dump_records(&dir.join("off")),
        dump_records(&dir.join("on")),
    );
    a.sort();
    c.sort();
    assert!(a == c && !a.is_empty(), "the dump differs with the null on");
    let js = |o: &str| -> serde_json::Value { serde_json::from_slice(&rd(o, "run.json")).unwrap() };
    let (joff, jon) = (js("off"), js("on"));
    // the critic's null (`signull.rs`) is a line of run.json: off, and «не применимо» for a sweep whose best rows have no filter entry and no rule
    assert_eq!(
        joff["signal_null"]["status"].as_str(),
        Some("off (--signal-null-draws 0)")
    );
    assert!(jon["signal_null"]["status"]
        .as_str()
        .unwrap()
        .starts_with("не применимо"));
    // distinct result vectors: the distinct payloads of the dump (the record without its id and variants)
    let payloads: std::collections::HashSet<Vec<u8>> = a.iter().map(|r| r[16..].to_vec()).collect();
    assert_eq!(
        jon["distinct_result_vectors"].as_u64(),
        Some(payloads.len() as u64)
    );
    // with the null off the boxes are not hashed (the evaluator does what it did before part D): «не посчитано» in the ledger; `--count-distinct` asks for the count alone
    assert!(joff["distinct_result_vectors"].is_null());
    assert!(joff["ledger"]["distinct_result_vectors_note"]
        .as_str()
        .unwrap()
        .contains("не посчитано"));
    let mut cnt = xopts(&dir, "cnt", line, None);
    cnt.count_distinct = true;
    crate::breakout::xgrid::run(cnt).unwrap();
    assert_eq!(
        js("cnt")["distinct_result_vectors"],
        jon["distinct_result_vectors"]
    );
    assert!(js("cnt")["null"]["status"]
        .as_str()
        .unwrap()
        .starts_with("off"));
    assert_eq!(
        jon["ledger"]["distinct_result_vectors"],
        jon["distinct_result_vectors"]
    );
    assert!(!payloads.is_empty() && (payloads.len() as u64) <= jon["walks"].as_u64().unwrap());
    assert_eq!(
        joff["null"]["status"].as_str(),
        Some("off (--null-draws 0)")
    );
    let n = &jon["null"];
    assert_eq!(n["draws"].as_u64(), Some(60));
    assert_eq!(n["walk_forward"].as_array().unwrap().len(), 4);
    assert!(n["best_row"]["p_best_row"].as_f64().unwrap() > 0.0);
    assert!(dir.join("on").join("null.txt").exists() && !dir.join("off").join("null.txt").exists());
    // the same null from the stored dump
    let out = dir.join("stored");
    crate::breakout::xgrid::nullrun::run_stored(crate::breakout::xgrid::nullrun::StoredOpts {
        runs: vec![dir.join("on")],
        base: format!("{}:0", dir.join("basecell").display()),
        draws: 60,
        seed: 1112,
        threads: 3,
        min_train: 3,
        rank: "sum16".into(),
        reference: true,
        out: out.clone(),
    })
    .unwrap();
    let st: serde_json::Value =
        serde_json::from_slice(&fs::read(out.join("sweepnull.json")).unwrap()).unwrap();
    for k in ["draws", "seed", "panel_rows", "panel_cells", "walk_forward"] {
        assert_eq!(st[k], n[k], "{k}");
    }
    for k in [
        "real_best_key_fx",
        "draws_with_best_key_at_or_above",
        "null_best_key_lo5_fx",
        "null_best_key_hi95_fx",
        "real_best_row_first_variant",
    ] {
        assert_eq!(st["best_row"][k], n["best_row"][k], "{k}");
    }
    assert!(st["reference"]["checks"]
        .as_array()
        .unwrap()
        .iter()
        .all(|c| c["equal_to_flip_null"] == true));
    // a list of cells (`--variants`) gets its null too (one row and the base cell)
    let jb = js("basecell");
    assert_eq!(jb["null"]["draws"].as_u64(), Some(20));
    assert_eq!(jb["null"]["panel_rows"].as_u64(), Some(1));
    // a masked batch: the base cell is the first entry config, named in the line it was run with
    fs::write(dir.join("spec-en.txt"), format!("{SPEC}en = all\n")).unwrap();
    fs::write(
        dir.join("entries.txt"),
        format!("{}\n", ENTRY_LINES.join("\n")),
    )
    .unwrap();
    let mut m = xopts(&dir, "masked", "", Some(&dir.join("entries.txt")));
    m.null_draws = 30;
    m.null_min_train = 3;
    crate::breakout::xgrid::run(m).unwrap();
    let jm = js("masked");
    assert_eq!(jm["null"]["draws"].as_u64(), Some(30), "{}", jm["null"]);
    assert!(
        jm["null"]["base"].as_str().unwrap().contains("en=a"),
        "{}",
        jm["null"]["base"]
    );
    // a row budget too small: the null says why it is not made, the sweep's own outputs are written and equal
    let mut small = xopts(&dir, "small", line, None);
    small.null_draws = 30;
    small.null_max_rows = 1;
    crate::breakout::xgrid::run(small).unwrap();
    let js_small = js("small");
    assert!(
        js_small["null"]["status"]
            .as_str()
            .unwrap()
            .contains("не посчитано"),
        "{}",
        js_small["null"]
    );
    // the hashes have the same budget: one hash allowed, the count is «не посчитано», the rest of the run is not touched
    assert!(js_small["distinct_result_vectors"].is_null());
    assert!(rd("small", "top.csv") == rd("off", "top.csv"));
    let _ = fs::remove_dir_all(&dir);
}

// ───────────────────────────── filters on value columns (`from=` lines) ─────────────────────────────

/// The value of the column `which` at a candidate, in the fixed point of a value column (scale 1000): a pure function of the key `(sym, sig_ms)`, as a feature file is. One in 17 keys has no value,
/// one in 17 sits exactly on the threshold of the `hi` filter (500) and one in 17 on that of the `lo` filter (300) — the strict comparison of the engine is part of what is compared.
fn col_value(sym: u16, ms: i64, which: u64) -> i32 {
    // a key the file has no row for: the column holds «unknown» there (the engine reads «no row» as a pass, as it reads an empty cell)
    if no_row(sym, ms) {
        return i32::MIN;
    }
    let mut h = (u64::from(sym) << 48) ^ (ms as u64) ^ (which << 56);
    h ^= h >> 31;
    h = h.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    h ^= h >> 29;
    match h % 17 {
        0 => i32::MIN,
        1 => 500,
        2 => 300,
        _ => ((h >> 8) % 1001) as i32,
    }
}

const COLS: [&str; 2] = ["sigcol_a", "sigcol_b"];

fn no_row(sym: u16, ms: i64) -> bool {
    (ms / 1000 + i64::from(sym)) % 17 == 5
}

/// The engine's ftab text of the two columns over the candidates of a window (the form of `plug::export_ftab_text`: `sym,sig_ms,<names>`, the value `i / scale`, an unknown one an empty cell), without
/// the rows of one key in 17 (the engine's «no row», which passes).
fn ftab_text(uni: &[TSig], syms: &[String]) -> String {
    use std::fmt::Write as _;
    let mut keys: Vec<(u16, i64)> = uni.iter().map(|x| (x.sym, x.ms)).collect();
    keys.sort_unstable();
    keys.dedup();
    let mut t = format!("sym,sig_ms,{}\n", COLS.join(","));
    for (sym, ms) in keys {
        if no_row(sym, ms) {
            continue;
        }
        let _ = write!(t, "{},{ms}", syms[usize::from(sym)]);
        for (w, _) in COLS.iter().enumerate() {
            t.push(',');
            let v = col_value(sym, ms, w as u64);
            if v != i32::MIN {
                let _ = write!(t, "{}", f64::from(v) / 1000.0);
            }
        }
        t.push('\n');
    }
    t
}

/// The value columns of the superset of a window, row by row (what `xcols` holds beside it), both known at the signal, and a third known only after the entry.
fn window_valtab(b: &Batch) -> ValTab {
    let mut cols: Vec<ValEntry> = COLS
        .iter()
        .enumerate()
        .map(|(w, n)| ValEntry {
            name: (*n).to_string(),
            scale: 1000,
            known_at: Some(KnownAt::Signal),
            v: b.sup
                .sigs
                .iter()
                .map(|g| col_value(g.sym, g.sig_ms, w as u64))
                .collect(),
        })
        .collect();
    cols.push(ValEntry {
        name: "latecol".into(),
        scale: 1000,
        known_at: Some(KnownAt::Fire),
        v: vec![1000; b.sup.sigs.len()],
    });
    ValTab { cols }
}

/// The batch lines the engine built (a config without a filter, and the same config with a filter `fa fo fv fu` on a column) and the lines of the run that put the same filters on the unfiltered one.
const FILTER_BASE: &str = "a ew=5 nc24=0";
const FILTER_TWINS: [(&str, &str); 4] = [
    ("yh1", "fa=sigcol_a fo=hi fv=0.5 fu=1"),
    ("yh0", "fa=sigcol_a fo=hi fv=0.5 fu=0"),
    ("zl1", "fa=sigcol_b fo=lo fv=0.3 fu=1"),
    ("zl0", "fa=sigcol_b fo=lo fv=0.3 fu=0"),
];

/// A case of filters on value columns: the batch is built the engine's way — the filtered configs get the stream and the skip set that `ftab::filter_sigs` / `ftab::skip_set` make over the FILE
/// (`FeatTab::parse` of the engine's text) — and the masked run lists the unfiltered config and the `from=` lines of the same filters, which read the columns of the superset. `which`: the twins
/// (indices into `FILTER_TWINS`) the run lists as `from=` lines.
fn filter_case(which: &[usize], spec: &'static str, fv_hi: &str) -> Case {
    // the twins at index 1 and 3 (`yh0`, `zl0`) are the engine's `fu = 0` tables
    let fu0 = which.iter().any(|k| k % 2 == 1);
    let mut rng = Rng(0x0f11_7e75);
    let (mut bs, mut vts) = (Vec::new(), Vec::new());
    let mut bes: Vec<Entry> = Vec::new();
    let line = |id: &str, keys: &str| {
        parse_entries(&format!("{id} ew=5 nc24=0 {keys}"), &Params::base())
            .unwrap()
            .remove(0)
    };
    bes.push(line("a", ""));
    for (id, keys) in FILTER_TWINS {
        bes.push(line(id, keys));
    }
    for &(name, lo, t0) in &[
        ("w1", "2025-08-01", 1_000_000i64),
        ("w2", "2026-03-01", 9_000_000),
    ] {
        let meta = tmpl(name, lo);
        let w0 = world(&mut rng, 6, t0);
        let stream = w0.streams[5].clone();
        let text = ftab_text(&stream, &meta.syms);
        let idx: HashMap<&str, u16> = meta
            .syms
            .iter()
            .enumerate()
            .map(|(i, s)| (s.as_str(), i as u16))
            .collect();
        let tab = FeatTab::parse(&text, &idx, &COLS).unwrap();
        let mut w = World {
            streams: vec![stream.clone()],
            skips: vec![None],
        };
        for e in &bes[1..] {
            let (c, hi, fv) = (
                tab.col(&e.p.filt.name).unwrap(),
                e.p.filt.hi == Some(true),
                e.p.filt.v.unwrap(),
            );
            if e.p.filt.fu {
                // `fu = 1`: the dropped candidates stay in the stream and are the skip set
                let (set, st) = skip_set(&stream, &tab, c, hi, fv);
                assert!(st.dropped > 5 && st.no_key > 0 && st.no_value > 0, "{st:?}");
                w.streams.push(stream.clone());
                w.skips.push(Some(set));
            } else {
                // `fu = 0`: they are removed from the stream
                w.streams.push(filter_sigs(&stream, &tab, c, hi, fv).0);
                w.skips.push(None);
            }
        }
        let b = batch_of(&w, &bes, &meta);
        vts.push(Some(window_valtab(&b)));
        bs.push(b);
    }
    // the lines of the run: the unfiltered config, and each chosen filter as a `from=` line
    let mut res = vec![bes[0].clone()];
    let mut twin = vec![0];
    for &k in which {
        let (id, keys) = FILTER_TWINS[k];
        let keys = keys.replace("fv=0.5", &format!("fv={fv_hi}"));
        let text = format!("d{id} from=a ew=5 nc24=0 {keys}");
        res.extend(parse_entries(&text, &Params::base()).unwrap());
        twin.push(k + 1);
    }
    Case {
        bs,
        bes,
        res,
        twin,
        vts,
        spec,
        cell_level: fu0,
    }
}

/// SPEC without `fu`: the walk reads the `fu` of the line (a table the engine built with `fu = 0` holds no dropped rows, so a `fu = 1` cell is not asked of it).
const SPEC_NO_FU: &str = "s = 0.3 0.8 2.5
t_low = 0.5 1
a = 1 2
c = 0 5 30
m = 2 3
mm = 30 60
s_glob = 2 4
w = 5 20
p = 2 3
reentry = 0 1
busy = 0 1
";

/// The tests of the filters on the columns of the tables against the engine's own reader: the same boxes, to the bit, as the separate runs of the configs the engine built with the same
/// `fa fo fv fu` out of the same values (`ftab::skip_set` / `ftab::filter_sigs` over `FeatTab::parse` of the file the column is exported to).
#[test]
fn value_column_filters_equal_the_engines_ftab_reader() {
    // `fu = 1`: dropped candidates use their level up; the `fu` axis (0 and 1) is exact on them
    for rung in [2, 7, 8, 10] {
        compare_case(rung, false, None, &filter_case(&[0, 2], SPEC, "0.5")).unwrap();
    }
    compare_case(7, true, None, &filter_case(&[0, 2], SPEC, "0.5")).unwrap();
}

#[test]
fn value_column_filters_equal_the_engines_reader_at_fu_0_and_1() {
    for rung in [7, 10] {
        compare_case(
            rung,
            false,
            None,
            &filter_case(&[0, 1, 2, 3], SPEC_NO_FU, "0.5"),
        )
        .unwrap();
    }
}

/// The comparison sees a filter that is not the engine's: another threshold (the ties at 0.5 are dropped by `x > 0.4999`) and a filter on the other direction.
#[test]
fn another_threshold_is_found_by_the_comparison() {
    let r = compare_case(7, false, None, &filter_case(&[0, 2], SPEC, "0.4999"));
    assert!(r.is_err(), "the threshold 0.4999 equals the engine's 0.5");
    let r = compare_case(7, false, None, &filter_case(&[1], SPEC_NO_FU, "0.4999"));
    assert!(
        r.is_err(),
        "the threshold 0.4999 at fu = 0 equals the engine's 0.5"
    );
}

#[test]
fn a_filter_on_a_column_known_late_or_unknown_is_refused() {
    let c = filter_case(&[0], SPEC, "0.5");
    let vt = c.vts[0].as_ref();
    let mk = |keys: &str| {
        parse_entries(&format!("x from=a ew=5 nc24=0 {keys}"), &Params::base()).unwrap()
    };
    let run = |es: &[Entry], vt: Option<&ValTab>| {
        let mut m = vec![c.bs[0].mask_rows(0).unwrap(); es.len()];
        derive_lists(&mut m, es, vt, std::path::Path::new("dir"))
            .err()
            .map(|e| format!("{e:#}"))
    };
    let e = run(&mk("fa=latecol fo=hi fv=0.5 fu=1"), vt).unwrap();
    assert!(e.contains("latecol") && e.contains("look-ahead"), "{e}");
    let e = run(&mk("fa=nope fo=hi fv=0.5 fu=1"), vt).unwrap();
    assert!(
        e.contains("nope") && e.contains("not a value column"),
        "{e}"
    );
    let e = run(&mk("fa=sigcol_a fo=hi fv=0.5 fu=1"), None).unwrap();
    assert!(e.contains("no value columns"), "{e}");
    assert!(run(&mk("fa=sigcol_a fo=hi fv=0.5 fu=1"), vt).is_none());
    // a line of a batch config is not touched
    let plain = parse_entries(FILTER_BASE, &Params::base()).unwrap();
    assert!(run(&plain, None).is_none());
    // the lines: `from=` needs the filter; the column of the filter is what the ledger counts
    assert!(parse_entries("x from=a ew=5", &Params::base()).is_err());
    assert!(parse_entries("x from=a ew=5 fa=sigcol_a", &Params::base()).is_err());
    assert_eq!(
        used_columns(&mk("fa=sigcol_b fo=lo fv=0.3 fu=0")),
        ["sigcol_b"]
    );
    assert!(used_columns(&plain).is_empty());
}

/// A filter derived from a batch config is only the batch config plus a filter: a config the batch holds with another key, or one that has a filter of its own, is refused when the batch is read.
#[test]
fn a_from_line_must_be_the_batch_config_plus_a_filter() {
    let es = parse_entries(
        &format!("{FILTER_BASE}\nb ew=5 nc24=190000 fa=s0004 fo=hi fv=0.5 fu=1"),
        &Params::base(),
    )
    .unwrap();
    let b = batch_of(
        &world(&mut Rng(77), 2, 1_000_000),
        &es,
        &tmpl("w1", "2025-08-01"),
    );
    let dir = std::env::temp_dir().join(format!("xgrid-mask-from-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    b.write(&dir).unwrap();
    let ok = parse_entries(
        "d from=a ew=5 nc24=0 fa=sigcol_a fo=hi fv=0.5 fu=1\n",
        &Params::base(),
    )
    .unwrap();
    assert!(read_masked(&dir, &ok).is_ok());
    for bad in [
        // another key than the config `a`
        "d from=a ew=5 nc24=5 fa=sigcol_a fo=hi fv=0.5 fu=1",
        // `b` has a filter of its own: the engine has one filter
        "d from=b ew=5 nc24=190000 fa=sigcol_a fo=hi fv=0.5 fu=1",
        // no such config
        "d from=zz ew=5 nc24=0 fa=sigcol_a fo=hi fv=0.5 fu=1",
    ] {
        let es = parse_entries(bad, &Params::base()).unwrap();
        assert!(read_masked(&dir, &es).is_err(), "{bad}");
    }
    let _ = fs::remove_dir_all(&dir);
}

// ───────────── TK-1112 part D: the critic's null on the mask and rule axes (`signull.rs`) ─────────────

/// The sweep over the entries of a case (`en = all`) at the given rung, and its results: what `signull::run` is given.
fn sweep_of(c: &Case, views: &[View], rung: u8) -> (Source, eval::EvalRes) {
    let mut axes = parse_spec(c.spec).unwrap();
    axes.push(Axis {
        key: "en".into(),
        vals: c.res.iter().map(|e| e.id.clone()).collect(),
    });
    let src = Source::from_spec(&c.res[0].p, axes, -1, 0, &views[0].rules.names, &c.res).unwrap();
    let res = eval::run(views, &src, &eopts(rung, false)).unwrap();
    (src, res)
}

fn lens(views: &[View]) -> Vec<(usize, usize)> {
    views
        .iter()
        .map(|v| (v.masks.len(), v.rules.names.len()))
        .collect()
}

/// The draws of a filter, walked as one more mask column by the evaluator, against the same draws set by hand as `F_DROPPED | F_WOULD` on the rows of the config's own table (the unmasked walk) on the
/// reference kernel: every field of every result, bit for bit — the dropped rows are the pool's draw, the application to the list and the walk are what is compared.
#[test]
fn the_signal_null_of_a_filter_equals_flags_set_by_hand() {
    use crate::breakout::xgrid::signull::{self, draw_seed, mask_pool};
    let c = filter_case(&[0, 2], SPEC, "0.5");
    let mut views = case_views(&c);
    let (src, res) = sweep_of(&c, &views, 10);
    let before = lens(&views);
    let cfg = signull::Cfg {
        draws: 9,
        cells: 3,
        verify: 2,
        keep: true,
        ..Default::default()
    };
    let sn = signull::run(&mut views, &src, &res.top, &c.res, &eopts(10, false), &cfg).unwrap();
    assert_eq!(sn.status, "done, 0 of 3 cells short, 0 degenerate");
    assert!(sn.cells.iter().all(|c| c.label() == "ok"));
    assert_eq!(sn.cells.len(), 3);
    assert_eq!((sn.verified, sn.outs.len()), (2, 27));
    assert_eq!(
        lens(&views),
        before,
        "the views are given back as they were"
    );
    // the cells are rows of filter entries
    for (ci, cell) in sn.cells.iter().enumerate() {
        let (_, port) = src.cell_of(cell.id, -1, 0).unwrap();
        assert!(
            c.res[usize::from(port.mask)].from.is_some(),
            "cell {ci} is a filter entry"
        );
    }
    let mut compared = 0;
    for d in 0..cfg.draws {
        for (ci, cell) in sn.cells.iter().enumerate() {
            let (exit, mut port) = src.cell_of(cell.id, -1, 0).unwrap();
            let entry = usize::from(port.mask);
            // the config's own table, the drawn rows flagged by hand
            let rviews: Vec<View> =
                c.bs.iter()
                    .enumerate()
                    .map(|(vi, b)| {
                        let mut t = b.view(b.index_of("a").unwrap()).unwrap();
                        let (sd, rev) = signull::mask_stream(&c.res[entry], &cfg);
                        let mut pool = mask_pool(&views[vi], entry);
                        pool.rev = rev;
                        pool.draw(draw_seed(sd, d as u64, vi), |k| {
                            t.sigs[k as usize].flags |= F_DROPPED | F_WOULD;
                        });
                        t.derive();
                        View::new(t)
                    })
                    .collect();
            port.mask = 0;
            let rsrc = Source::List {
                names: vec!["r".into()],
                exits: vec![exit],
                ports: vec![port],
            };
            let r = eval::run(&rviews, &rsrc, &eopts(1, false)).unwrap();
            let got = &sn.outs[d * 3 + ci];
            assert!(
                same_out(&r.top[0], got),
                "draw {d} cell {ci}: hand-set flags {:?} vs drawn column {:?}",
                r.top[0].net,
                got.net
            );
            compared += 1;
        }
    }
    assert_eq!(compared, 27);
    // the draws are not all the same, and the count dropped is the filter's own
    let scores: std::collections::BTreeSet<u64> =
        sn.outs.iter().map(|v| v.sum16().to_bits()).collect();
    assert!(scores.len() > 5, "{} distinct scores of 27", scores.len());
    for cell in &sn.cells {
        assert!(
            cell.need > 3 && cell.need < cell.pool && cell.short == 0,
            "{cell:?}"
        );
    }
}

/// The rule columns of a view: two timers (2 s and 20 s after the entry of lot 1; the tapes of the fixture last about a minute) and `r_real`, a rule that fires 18 s after the entry on about two rows of five.
fn with_rules(views: &mut [View]) {
    for v in views.iter_mut() {
        let n = v.tb.sigs.len();
        let mut t = RuleTab::default();
        for name in ["timer_ent_2s", "timer_ent_20s", "r_real"] {
            t.names.push(name.to_string());
            t.fire.push(vec![i64::MAX; n]);
            t.fill_ms.push(vec![i64::MAX; n]);
            t.fill_p.push(vec![0; n]);
        }
        for (r, sg) in v.tb.sigs.iter().enumerate() {
            if sg.lot_lo == u32::MAX {
                continue;
            }
            let lot = &v.tb.lots[sg.lot_lo as usize];
            for (c, age) in [(0usize, 2_000i64), (1, 20_000), (2, 18_000)] {
                if c == 2 && (r * 7 + 3) % 5 >= 2 {
                    continue;
                }
                t.fire[c][r] = lot.entry_ms + age;
                t.fill_ms[c][r] = lot.entry_ms + age + 4;
                t.fill_p[c][r] = lot.p0;
            }
        }
        v.rules = t;
    }
}

/// The draws of a rule, walked as one more rule column (rung 10) against the same columns built by hand from the same subsets and walked on the reference kernel (rung 1): every field, bit for bit;
/// a cell with no rule and no filter is no cell of the null; the views are given back.
#[test]
fn the_signal_null_of_a_rule_equals_columns_built_by_hand() {
    use crate::breakout::xgrid::signull::{self, draw_seed, rule_pool};
    let c = plain_case();
    let mut views = case_views(&c);
    with_rules(&mut views);
    let names = views[0].rules.names.clone();
    let src = Source::from_lines(
        &c.res[0].p,
        "x1 s=2.5 xr=r_real en=a\nx2 s=1.5 c=5 xr=r_real en=b\nx3 s=2.5 en=a\nx4 s=3 en=c xr=timer_ent_2s",
        -1,
        0,
        &names,
        &c.res,
    )
    .unwrap();
    let eo = eopts(10, false);
    let res = eval::run(&views, &src, &eo).unwrap();
    let before = lens(&views);
    let cfg = signull::Cfg {
        draws: 7,
        cells: 3,
        verify: 7,
        keep: true,
        ..Default::default()
    };
    let sn = signull::run(&mut views, &src, &res.top, &c.res, &eo, &cfg).unwrap();
    // x4 is a timer judged against itself: no freedom in its draw, said beside its p (F1)
    assert_eq!(sn.status, "done, 0 of 3 cells short, 1 degenerate");
    assert_eq!(sn.cells.len(), 3, "x1, x2 and x4 have a rule, x3 has not");
    assert_eq!(sn.verified, 7);
    assert_eq!(lens(&views), before);
    assert!(sn
        .cells
        .iter()
        .all(|r| r.twin.is_some() && r.action.starts_with("rule")));
    // the donor of r_real (age 18 s) is the 20 s timer
    assert!(sn
        .cells
        .iter()
        .any(|r| r.action == "rule r_real ← timer timer_ent_20s"));
    // the cells have different exit configs: an action each (the rows a rule changes depend on the cell's exit config)
    let cells: Vec<_> = sn
        .cells
        .iter()
        .map(|r| {
            let (e, p) = src.cell_of(r.id, -1, 0).unwrap();
            let rule = e.rule.unwrap();
            let donor = signull::donor_of(&views, rule, Some(usize::from(p.mask)))
                .unwrap()
                .0;
            (e, p, (rule, donor, usize::from(p.mask)))
        })
        .collect();
    let kernel = crate::breakout::xgrid::eval::kernel_of(10);
    for d in 0..cfg.draws {
        for (ci, (e, p, key)) in cells.iter().enumerate() {
            let base = views[0].rules.names.len();
            for (vi, v) in views.iter_mut().enumerate() {
                let pool = rule_pool(v, (key.0, key.1), Some(key.2), e, kernel);
                let n = v.tb.sigs.len();
                let (mut f, mut m, mut pr) = (vec![i64::MAX; n], vec![i64::MAX; n], vec![0i64; n]);
                pool.draw(draw_seed(cfg.seed, d as u64, vi), |r| {
                    let r = r as usize;
                    (f[r], m[r], pr[r]) = (
                        v.rules.fire[key.1][r],
                        v.rules.fill_ms[key.1][r],
                        v.rules.fill_p[key.1][r],
                    );
                });
                v.rules.names.push("hand".into());
                v.rules.fire.push(f);
                v.rules.fill_ms.push(m);
                v.rules.fill_p.push(pr);
            }
            let rsrc = Source::List {
                names: vec!["r".into()],
                exits: vec![crate::breakout::xgrid::kernel::ExitC {
                    rule: Some(base),
                    ..e.clone()
                }],
                ports: vec![*p],
            };
            let r = eval::run(&views, &rsrc, &eopts(1, false)).unwrap();
            for v in views.iter_mut() {
                v.rules.names.truncate(base);
                v.rules.fire.truncate(base);
                v.rules.fill_ms.truncate(base);
                v.rules.fill_p.truncate(base);
            }
            let got = &sn.outs[d * 3 + ci];
            assert!(
                same_out(&r.top[0], got),
                "draw {d} cell {ci}: hand-built column {:?} vs drawn column {:?}",
                r.top[0].net,
                got.net
            );
        }
    }
    // the rule changes some signals and the timer of its age has some to draw from
    let scores: std::collections::BTreeSet<u64> =
        sn.outs.iter().map(|v| v.sum16().to_bits()).collect();
    assert!(
        scores.len() > 3,
        "{} distinct scores of {}",
        scores.len(),
        sn.outs.len()
    );
    for r in &sn.cells {
        assert!(r.need > 0 && r.pool > 0, "{r:?}");
    }
    // no cell with an action among the best rows: not applicable, and nothing is drawn
    let only_x3: Vec<VarOut> = res.top.iter().filter(|v| v.id == 2).cloned().collect();
    let na = signull::run(&mut views, &src, &only_x3, &c.res, &eo, &cfg).unwrap();
    assert!(
        na.status.starts_with("не применимо") && !na.applicable(),
        "{}",
        na.status
    );
    assert_eq!(lens(&views), before);
}

// ───────────── TK-1114 part N: the repairs of the null (F1 labels, F2 shared numbers, F3 the blind sample, the blocks, F4 the identity dump) ─────────────

use crate::breakout::xgrid::signull;

/// The rule fixture of part D: the plain case with its rule columns, and a list of rule lines over it.
fn rule_lines(lines: &str) -> (Case, Vec<View>, Source) {
    let c = plain_case();
    let mut views = case_views(&c);
    with_rules(&mut views);
    let names = views[0].rules.names.clone();
    let src = Source::from_lines(&c.res[0].p, lines, -1, 0, &names, &c.res).unwrap();
    (c, views, src)
}

/// A sweep over rule columns × exit configs × the entries of the plain case (`xr`, `s`, `en`).
fn rule_sweep(c: &Case, views: &[View], rung: u8) -> (Source, eval::EvalRes) {
    let mut axes = parse_spec("s = 1.5 2.5\nxr = none r_real timer_ent_2s timer_ent_20s").unwrap();
    axes.push(Axis {
        key: "en".into(),
        vals: c.res.iter().map(|e| e.id.clone()).collect(),
    });
    let src = Source::from_spec(&c.res[0].p, axes, -1, 0, &views[0].rules.names, &c.res).unwrap();
    let res = eval::run(views, &src, &eopts(rung, false)).unwrap();
    (src, res)
}

fn same_run(a: &signull::SigNull, b: &signull::SigNull) {
    assert_eq!(a.cells.len(), b.cells.len());
    for (x, y) in a.cells.iter().zip(&b.cells) {
        assert_eq!(
            (x.id, x.key, x.ge, x.short, x.degenerate),
            (y.id, y.key, y.ge, y.short, y.degenerate)
        );
        assert_eq!(x.real.to_bits(), y.real.to_bits());
        assert_eq!(x.twin.map(f64::to_bits), y.twin.map(f64::to_bits));
        assert_eq!(
            x.null.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
            y.null.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
            "the draws of cell {}",
            x.id
        );
    }
    assert_eq!(a.best_ge, b.best_ge);
    assert_eq!(
        a.best_null.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
        b.best_null.iter().map(|v| v.to_bits()).collect::<Vec<_>>()
    );
    assert_eq!(a.outs.len(), b.outs.len());
    for (x, y) in a.outs.iter().zip(&b.outs) {
        assert!(same_out(x, y));
    }
}

/// The cells are taken in blocks when their pools and columns do not fit the memory: the draws, the p values, the twins and the best of the cells are the same however the cells are cut.
#[test]
fn the_signal_null_does_not_depend_on_the_blocks() {
    let (c, mut views, src) = rule_lines(
        "x1 s=2.5 xr=r_real en=a\nx2 s=1.5 c=5 xr=r_real en=b\nx3 s=3 xr=r_real en=a\nx4 s=3 en=c xr=timer_ent_2s",
    );
    let eo = eopts(10, false);
    let res = eval::run(&views, &src, &eo).unwrap();
    let before = lens(&views);
    let cfg = signull::Cfg {
        draws: 9,
        cells: 4,
        verify: 3,
        keep: true,
        ..Default::default()
    };
    let one = signull::run(&mut views, &src, &res.top, &c.res, &eo, &cfg).unwrap();
    assert_eq!((one.blocks, one.cells.len()), (1, 4));
    // a memory of one byte: a block per action and a draw per chunk
    let tiny = signull::Cfg {
        mem_bytes: 1,
        ..cfg.clone()
    };
    let cut = signull::run(&mut views, &src, &res.top, &c.res, &eo, &tiny).unwrap();
    let keys: std::collections::BTreeSet<usize> = cut.cells.iter().map(|r| r.key).collect();
    assert_eq!(cut.blocks, keys.len());
    assert!(
        keys.len() >= 3 && cut.chunks == cut.blocks * 9,
        "{} blocks, {} chunks",
        cut.blocks,
        cut.chunks
    );
    same_run(&one, &cut);
    // and two blocks of a few draws
    let mid = signull::Cfg {
        mem_bytes: 20_000,
        ..cfg
    };
    let m = signull::run(&mut views, &src, &res.top, &c.res, &eo, &mid).unwrap();
    same_run(&one, &m);
    assert_eq!(one.verified, 3);
    assert_eq!(
        cut.verified, 3,
        "the first three draws of every block, a draw per chunk"
    );
    assert_eq!(lens(&views), before);
}

/// Cells that differ in the portfolio keys alone have the same pools and the same drawn columns: one action between them.
#[test]
fn cells_with_the_same_exit_shape_share_one_action() {
    let (c, mut views, src) = rule_lines(
        "x1 s=2.5 xr=r_real en=a\nx5 s=2.5 c=5 xr=r_real en=a\nx2 s=1.5 xr=r_real en=a\nx6 s=2.5 xr=r_real en=b",
    );
    let eo = eopts(10, false);
    let res = eval::run(&views, &src, &eo).unwrap();
    let cfg = signull::Cfg {
        draws: 5,
        cells: 4,
        ..Default::default()
    };
    let sn = signull::run(&mut views, &src, &res.top, &c.res, &eo, &cfg).unwrap();
    let key = |name: &str| sn.cells.iter().find(|r| r.describe == name).unwrap().key;
    assert_eq!(
        key("x1"),
        key("x5"),
        "the same exit shape and entry list, another cool-off"
    );
    assert_ne!(
        key("x1"),
        key("x2"),
        "another stop: another set of changed signals"
    );
    // the walks (the cool-off) are the cells' own, the pools and the draws are shared
    let x1 = sn.cells.iter().find(|r| r.describe == "x1").unwrap();
    let x5 = sn.cells.iter().find(|r| r.describe == "x5").unwrap();
    assert_eq!((x1.need, x1.pool, x1.short), (x5.need, x5.pool, x5.short));
}

/// F3: the sample is drawn by the seed from the cells that have an action, stratified by rule column and entry, and does not look at the score: another top list, another real score, the same cells.
#[test]
fn a_blind_sample_depends_on_the_seed_and_the_sweep_alone() {
    let c = plain_case();
    let mut views = case_views(&c);
    with_rules(&mut views);
    let (src, res) = rule_sweep(&c, &views, 10);
    let eo = eopts(10, false);
    let cfg = signull::Cfg {
        draws: 6,
        sample: 9,
        verify: 1,
        ..Default::default()
    };
    let before = lens(&views);
    let full = signull::run(&mut views, &src, &res.top, &c.res, &eo, &cfg).unwrap();
    let info = full.sample.clone().expect("a sample");
    // 3 rule columns × 5 entries are strata of 2 cells (s = 1.5, 2.5); the cells with no rule have no action
    assert_eq!(
        (info.asked, info.taken, info.strata),
        (9, 9, 15),
        "{info:?}"
    );
    assert_eq!(info.population + info.cells_without_action, src.total());
    assert_eq!(info.population, 30);
    assert!(!full.leader && full.sample.is_some());
    assert!(full.status.starts_with("done, "), "{}", full.status);
    // proportional: 9 of 15 strata of equal size get one cell each, never two in one stratum while another has none
    let mut by: HashMap<(Option<usize>, u16), usize> = HashMap::new();
    for r in &full.cells {
        let (e, p) = src.cell_of(r.id, -1, 0).unwrap();
        assert!(
            e.rule.is_some(),
            "a cell with no rule has no action to draw"
        );
        *by.entry((e.rule, p.mask)).or_default() += 1;
    }
    assert_eq!(by.len(), 9);
    assert!(by.values().all(|&n| n == 1), "{by:?}");
    // blind: the same cells whatever the top list says; a cell outside the list is walked for its real score
    let short = signull::run(&mut views, &src, &res.top[..3], &c.res, &eo, &cfg).unwrap();
    assert_eq!(
        full.cells.iter().map(|r| r.id).collect::<Vec<_>>(),
        short.cells.iter().map(|r| r.id).collect::<Vec<_>>()
    );
    for (a, b) in full.cells.iter().zip(&short.cells) {
        assert_eq!(a.real.to_bits(), b.real.to_bits(), "cell {}", a.id);
        assert_eq!(a.ge, b.ge);
        assert!(b.rank == 0 || b.rank <= 3);
    }
    assert!(short.cells.iter().filter(|r| r.rank == 0).count() >= 6);
    // another seed: another sample; the same seed: the same one
    let again = signull::run(&mut views, &src, &res.top, &c.res, &eo, &cfg).unwrap();
    assert_eq!(
        again.cells.iter().map(|r| r.id).collect::<Vec<_>>(),
        full.cells.iter().map(|r| r.id).collect::<Vec<_>>()
    );
    let other = signull::run(
        &mut views,
        &src,
        &res.top,
        &c.res,
        &eo,
        &signull::Cfg {
            seed: 99,
            ..cfg.clone()
        },
    )
    .unwrap();
    assert_ne!(
        other.cells.iter().map(|r| r.id).collect::<Vec<_>>(),
        full.cells.iter().map(|r| r.id).collect::<Vec<_>>()
    );
    // the best of the sample is the best real score of its cells, against the draws' best of the same cells
    let best = full
        .cells
        .iter()
        .map(|r| r.real)
        .fold(f64::NEG_INFINITY, f64::max);
    assert_eq!(full.best_real.to_bits(), best.to_bits());
    assert_eq!(full.best_null.len(), 6);
    // more than the population: every cell with an action
    let all = signull::run(
        &mut views,
        &src,
        &res.top,
        &c.res,
        &eo,
        &signull::Cfg {
            sample: 1000,
            ..cfg
        },
    )
    .unwrap();
    assert_eq!(all.cells.len(), 30);
    assert_eq!(lens(&views), before);
}

/// The sample of a sweep over filter entries: every cell is a filter cell, and the strata are the entries.
#[test]
fn a_blind_sample_of_filter_cells() {
    let c = filter_case(&[0, 2], SPEC, "0.5");
    let mut views = case_views(&c);
    let (src, res) = sweep_of(&c, &views, 10);
    let cfg = signull::Cfg {
        draws: 5,
        sample: 7,
        ..Default::default()
    };
    let sn = signull::run(&mut views, &src, &res.top, &c.res, &eopts(10, false), &cfg).unwrap();
    assert_eq!(sn.cells.len(), 7);
    let info = sn.sample.clone().unwrap();
    assert!(info.strata >= 1 && info.population > 0, "{info:?}");
    for r in &sn.cells {
        let (_, p) = src.cell_of(r.id, -1, 0).unwrap();
        assert!(c.res[usize::from(p.mask)].from.is_some(), "{r:?}");
        assert!(r.action.starts_with("mask"));
    }
}

/// TK-1117: the family null reads the draws in draw order. `by_draw` is `null` before the sort, `best_by_draw[d]` is the best of the cells under draw `d`, and a cell has the same score under draw `d` whatever other
/// cells are judged with it (the numbers are by draw, window and row): two runs of the same tables and seed are compared draw by draw.
#[test]
fn the_draws_come_out_in_draw_order_and_a_cell_has_the_same_draws_in_any_run() {
    let c = filter_case(&[0, 2], SPEC, "0.5");
    let mut views = case_views(&c);
    let (src, res) = sweep_of(&c, &views, 10);
    let eo = eopts(10, false);
    let run = |views: &mut Vec<View>, sample: usize| {
        let cfg = signull::Cfg {
            draws: 9,
            sample,
            ..Default::default()
        };
        signull::run(views, &src, &res.top, &c.res, &eo, &cfg).unwrap()
    };
    let a = run(&mut views, 7);
    assert_eq!(a.best_by_draw.len(), 9);
    for r in &a.cells {
        assert_eq!(r.by_draw.len(), 9, "cell {}", r.id);
        let mut sorted = r.by_draw.clone();
        sorted.sort_by(f64::total_cmp);
        assert_eq!(
            sorted.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
            r.null.iter().map(|v| v.to_bits()).collect::<Vec<_>>()
        );
    }
    for d in 0..9 {
        let best = a
            .cells
            .iter()
            .map(|r| r.by_draw[d])
            .fold(f64::NEG_INFINITY, f64::max);
        assert_eq!(a.best_by_draw[d].to_bits(), best.to_bits(), "draw {d}");
    }
    // another set of judged cells (a bigger sample holds the cells of the smaller one only by luck of the strata, so the cells common to both are looked up by id): the same cell, the same draws
    let b = run(&mut views, 12);
    let mut common = 0;
    for x in &a.cells {
        if let Some(y) = b.cells.iter().find(|y| y.id == x.id) {
            common += 1;
            assert_eq!(
                x.by_draw.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
                y.by_draw.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
                "cell {} under the same seed",
                x.id
            );
        }
    }
    assert!(common >= 1, "the two samples share no cell");
    // the file: draw order, the real score, the label, compact and the same bytes for the same bits
    let j = a.draws_json();
    assert_eq!(j["draws"], 9);
    assert_eq!(j["cells"].as_array().unwrap().len(), a.cells.len());
    assert_eq!(j["cells"][0]["draw_scores"].as_array().unwrap().len(), 9);
    assert_eq!(
        serde_json::to_vec(&j).unwrap(),
        serde_json::to_vec(&run(&mut views, 7).draws_json()).unwrap()
    );
}

/// TK-1117 (the family null): the identity of the feature code is in the stream. The same code identity gives the same bits on a rerun, another one other draws; two columns of one run have other streams, and an
/// entry that drops the low end of its column (`fo=lo`) draws from the high end of its numbers.
#[test]
fn the_feature_identity_is_in_the_stream_and_a_rerun_of_it_is_bit_identical() {
    let c = filter_case(&[0, 2], SPEC, "0.5");
    let mut views = case_views(&c);
    let (src, res) = sweep_of(&c, &views, 10);
    let eo = eopts(10, false);
    let run = |views: &mut Vec<View>, stream: u64| {
        let cfg = signull::Cfg {
            draws: 9,
            sample: 7,
            stream,
            panel_draws: 1,
            ..Default::default()
        };
        signull::run(views, &src, &res.top, &c.res, &eo, &cfg).unwrap()
    };
    let bits = |sn: &signull::SigNull| -> Vec<Vec<u64>> {
        sn.cells
            .iter()
            .map(|r| r.by_draw.iter().map(|v| v.to_bits()).collect())
            .collect()
    };
    let (a, b, a2, z) = (
        run(&mut views, 7),
        run(&mut views, 8),
        run(&mut views, 7),
        run(&mut views, 0),
    );
    assert_eq!(bits(&a), bits(&a2), "a rerun of the same feature");
    assert_eq!(
        serde_json::to_vec(&a.draws_json()).unwrap(),
        serde_json::to_vec(&a2.draws_json()).unwrap()
    );
    assert_ne!(bits(&a), bits(&b), "another feature code, the same draws");
    assert_ne!(
        bits(&a),
        bits(&z),
        "no identity and an identity, the same draws"
    );
    assert_eq!((a.draws_json()["stream"].as_u64(), z.stream), (Some(7), 0));
    // the stream of every action in the panel: its column and code, and the end of the numbers
    let panel = a.panel.expect("a panel");
    let mut cols = std::collections::BTreeSet::new();
    for k in panel["keys"].as_array().unwrap() {
        let act = k["action"].as_str().unwrap();
        let n: usize = act
            .trim_start_matches("Mask { entry: ")
            .trim_end_matches(" }")
            .parse()
            .unwrap();
        let e = &c.res[n];
        assert_eq!(
            k["rev"].as_bool(),
            Some(e.p.filt.hi == Some(false)),
            "{act}"
        );
        assert_eq!(
            k["seed"].as_u64(),
            Some(signull::stream_seed(1112, 7, &e.p.filt.name)),
            "{act}"
        );
        cols.insert(k["seed"].as_u64().unwrap());
    }
    assert_eq!(cols.len(), 2, "two columns, two streams");
}

/// The draws of the run are, in every stratum of every pool, the `need` rows with the smallest numbers of the draw's stream (the panel of the run, checked here by a sort, in
/// `tools/p42/tk1112/signull_reference.py` by another implementation).
#[test]
fn the_panel_of_a_run_is_the_smallest_numbers_of_every_stratum() {
    use crate::breakout::xgrid::signull::{self, draw_seed, number};
    let (c, mut views, src) =
        rule_lines("x1 s=2.5 xr=r_real en=a\nx2 s=1.5 c=5 xr=r_real en=b\nx3 s=3 xr=r_real en=c");
    let eo = eopts(10, false);
    let res = eval::run(&views, &src, &eo).unwrap();
    let cfg = signull::Cfg {
        draws: 4,
        cells: 3,
        panel_draws: 4,
        ..Default::default()
    };
    let sn = signull::run(&mut views, &src, &res.top, &c.res, &eo, &cfg).unwrap();
    let panel = sn.panel.expect("a panel");
    let (mut compared, mut taken) = (0, 0);
    for dr in panel["draws"].as_array().unwrap() {
        let d = dr["draw"].as_u64().unwrap();
        for rec in dr["picks"].as_array().unwrap() {
            let (key, w) = (
                rec["key"].as_u64().unwrap() as usize,
                rec["window"].as_u64().unwrap() as usize,
            );
            let win = &panel["keys"][key]["windows"][w];
            let items: Vec<(u64, u64, u64)> = win["items"]
                .as_array()
                .unwrap()
                .iter()
                .map(|x| {
                    (
                        x[0].as_u64().unwrap(),
                        x[1].as_u64().unwrap(),
                        x[2].as_u64().unwrap(),
                    )
                })
                .collect();
            let cnt = |k: &str, s: u64| {
                win[k]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|x| x[0].as_u64() == Some(s))
                    .map_or(0, |x| x[1].as_u64().unwrap())
            };
            let base = draw_seed(cfg.seed, d, w);
            let mut want: Vec<u64> = Vec::new();
            for s in 0..256u64 {
                let mut st: Vec<(u64, u64)> = items
                    .iter()
                    .filter(|x| x.2 == s)
                    .map(|x| (number(base, x.1 as u32), x.0))
                    .collect();
                st.sort_unstable();
                let n = cnt("need", s).min(cnt("pool", s)) as usize;
                want.extend(st.iter().take(n).map(|x| x.1));
            }
            want.sort_unstable();
            let got: Vec<u64> = rec["picks"]
                .as_array()
                .unwrap()
                .iter()
                .map(|x| x.as_u64().unwrap())
                .collect();
            assert_eq!(got, want, "draw {d} key {key} window {w}");
            compared += 1;
            taken += got.len();
        }
    }
    assert_eq!(
        compared,
        4 * sn
            .cells
            .iter()
            .map(|r| r.key)
            .collect::<std::collections::BTreeSet<_>>()
            .len()
            * views.len()
    );
    assert!(taken > 0);
}

/// F4: the identity of the rows of the pools — what the engine check reads — has one line per row, as many as the counts of the cells say.
#[test]
fn the_identity_of_the_pools_is_written_row_by_row() {
    let (c, mut views, src) = rule_lines("x1 s=2.5 xr=r_real en=a\nx2 s=1.5 c=5 xr=r_real en=b");
    let eo = eopts(10, false);
    let res = eval::run(&views, &src, &eo).unwrap();
    let cfg = signull::Cfg {
        draws: 3,
        cells: 2,
        ident: true,
        ..Default::default()
    };
    let sn = signull::run(&mut views, &src, &res.top, &c.res, &eo, &cfg).unwrap();
    let text = sn.ident.clone().expect("the identity");
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some("key,window,kind,sym,level,sig_ms"));
    let mut count: HashMap<(usize, String), u64> = HashMap::new();
    for l in lines {
        let f: Vec<&str> = l.split(',').collect();
        assert_eq!(f.len(), 6, "{l}");
        *count
            .entry((f[0].parse().unwrap(), f[2].to_string()))
            .or_default() += 1;
        assert!(f[5].parse::<i64>().is_ok(), "{l}");
    }
    for r in &sn.cells {
        let n = |k: &str| count.get(&(r.key, k.to_string())).copied().unwrap_or(0);
        assert_eq!((n("need"), n("pool")), (r.need, r.pool));
        assert!(r.need > 0 && r.pool > 0);
    }
    // off by default
    let off = signull::run(
        &mut views,
        &src,
        &res.top,
        &c.res,
        &eo,
        &signull::Cfg {
            ident: false,
            ..cfg
        },
    )
    .unwrap();
    assert!(off.ident.is_none());
}
