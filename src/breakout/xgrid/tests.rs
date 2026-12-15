//! TK-1108: the kernel against the engine's `sim_fill` on synthetic tapes (random exit configs, latencies, exit sides), the table round trip, the spec ranges, the month buckets.
//! The parity on real windows (trade by trade against the engine's cells) is `tools/p42/tk1108/parity.py`.

use super::index::LotIdx;
use super::kernel::{
    lot_out, replay, replay_ev, replay_fast, replay_seg, resolve_fingerprints, ExitC, Kernel,
    LotIn, Memo, Rule,
};
use super::spec::parse_values;
use super::table::{kind_code, walk_tape, Fnd, Lot, Table, XTick};
use super::walk::bucket_of;
use crate::breakout::params::Params;
use crate::breakout::tick::{sim_fill, FillOpts, LevelCtx, SkCtx};
use crate::breakout::trade::frac;
use crate::breakout::Side;

pub(super) struct Rng(pub(super) u64);

impl Rng {
    pub(super) fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    pub(super) fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    pub(super) fn pick<T: Copy>(&mut self, v: &[T]) -> T {
        v[self.below(v.len() as u64) as usize]
    }
}

/// A tape: ms increasing with ties, prices a random walk on a 1e5 grid around 100.0, random aggressor side.
pub(super) fn tape(rng: &mut Rng, n: usize, drift: i64) -> Vec<(i64, i64, bool)> {
    let mut v = Vec::with_capacity(n);
    let (mut ms, mut px) = (1_000_000i64, 10_000_000_000i64);
    for _ in 0..n {
        ms += rng.below(40) as i64;
        px += (rng.below(7) as i64 - 3) * 100_000 + drift * 100_000 * i64::from(rng.below(10) == 0);
        v.push((ms, px, rng.below(2) == 0));
    }
    v
}

fn lc(lp: i64) -> LevelCtx {
    LevelCtx {
        lp,
        far: lp,
        rng: None,
        vol: -1,
        volz: -1,
        nxt: 0,
        rp_from: None,
        pre: None,
        tk_ext: None,
        ext24: 0,
        ps: 0,
        lv: [0; 8],
        lv_n: 0,
        rm_tk: 0,
        l2s_ms: None,
        s1_end: None,
        lot2: false,
        xd_ms: None,
        xbe_ms: None,
        sk: SkCtx::default(),
    }
}

/// The keys the random configs draw from; `latx`, `xs` and `slip` shape the stored ticks and the entry, so a sibling config on the same lot keeps them.
pub(super) const GRID: [(&str, &[&str]); 15] = [
    ("s", &["0.3", "0.8", "2.5"]),
    ("n_tp", &["2", "3", "8"]),
    ("t_low", &["0.5", "1", "1.5"]),
    ("t_high", &["3", "5", "8"]),
    ("q", &["30", "50", "100"]),
    ("a", &["1", "2", "3"]),
    ("rr", &["0.5", "1", "2"]),
    ("rf", &["0", "0.1", "0.2", "0.5"]),
    ("bm", &["0", "1", "2"]),
    ("be", &["0", "1"]),
    ("tr", &["0", "1"]),
    ("rk", &["0", "1"]),
    ("latx", &["0", "4", "50"]),
    ("xs", &["0", "1"]),
    ("slip", &["0", "1", "2"]),
];

/// A random draw of every key of `GRID`; with `keep` the keys that shape the tape stay as they were.
pub(super) fn random_sets(
    rng: &mut Rng,
    keep: Option<&[(&'static str, String)]>,
) -> Vec<(&'static str, String)> {
    GRID.iter()
        .map(|&(k, v)| {
            let old = keep.and_then(|ks| ks.iter().find(|(n, _)| *n == k));
            match old {
                Some((_, o)) if matches!(k, "latx" | "xs" | "slip") => (k, o.clone()),
                _ => (k, rng.pick(v).to_string()),
            }
        })
        .collect()
}

/// `rule_mode`: 0 — no rule; 1 — an external exit at the ms of a tape tick, against the engine's `xd_ms` (`xx`, TK-951); 2 — a rule moment between ticks (no engine twin: the three kernels must agree).
fn one_case(rng: &mut Rng, drift: i64, rule_mode: u8) -> (u64, u64) {
    let tp = tape(rng, 3000, drift);
    let k0 = 5usize;
    let side = Side::Short;
    let s = side.s();
    let (entry_ms, px0, _) = tp[k0];
    let p0 = s * px0;
    let lvl_px = px0 - px0 / 500; // the level 0.2 % below the entry
    let lp = s * lvl_px;
    let natr = rng.pick(&[30_000i64, 60_000, 120_000]);
    let mut p = Params::base();
    let sets = random_sets(rng, None);
    for (k, v) in &sets {
        p.set(k, v).unwrap_or_else(|e| panic!("{k}={v}: {e}"));
    }
    if p.validate().is_err() {
        return (0, 0);
    }
    let ex = &p.exit;
    // TK-787 (`rp`): the level touched between the signal and the fill
    let pre = rng.below(3) == 0;
    let rule_fire = match rule_mode {
        0 => None,
        1 => Some(tp[k0 + 1 + rng.below(1500) as usize].0),
        // before the entry: the first trade after the fill is the trigger (a second lot that fills after the moment)
        3 => Some(entry_ms - 1 - rng.below(50) as i64),
        _ => Some(tp[k0 + 1 + rng.below(1500) as usize].0 + rng.below(40) as i64 + 1),
    };
    // the engine
    let mut it = tp[k0 + 1..].iter().copied();
    let eng = sim_fill(
        &mut || it.next(),
        entry_ms,
        p0,
        side,
        natr,
        ex,
        FillOpts {
            lc: Some(LevelCtx {
                pre: pre.then_some((entry_ms, false)),
                xd_ms: if rule_mode == 1 || rule_mode == 3 {
                    rule_fire
                } else {
                    None
                },
                ..lc(lp)
            }),
            ..FillOpts::default()
        },
    );
    // the table walk + the kernel
    let mut it2 = tp[k0 + 1..].iter().copied();
    let mut ticks: Vec<XTick> = Vec::new();
    let end = walk_tape(
        &mut || it2.next(),
        entry_ms,
        s,
        (p0, lp, pre),
        (ex.lat_exit_ms, ex.x_side),
        i64::MAX,
        &mut ticks,
    );
    let e = p0 + frac(p0.abs(), ex.slip_bps, 10_000);
    let lot = Lot {
        present: 1,
        eod: u8::from(end.eod),
        pre: u8::from(pre),
        entry_ms,
        p0,
        e,
        trig_ms: entry_ms,
        last_ms: end.last_ms,
        last_p: end.last_p,
        tick_lo: 0,
        tick_hi: ticks.len() as u32,
        ..Lot::default()
    };
    let c = ExitC::new(ex, s, 0).unwrap_or_else(|e| panic!("{e}"));
    let ix = LotIdx::build(&lot, &ticks);
    // the rule's exit fill as `xcols` takes it: the first exit-side tick at or after `fire + latx` after the entry (frame price)
    let rule = rule_fire.and_then(|f| {
        let want = f + ex.lat_exit_ms;
        tp[k0 + 1..]
            .iter()
            .find(|&&(ms, _, bm)| ms >= want && (!ex.x_side || !bm))
            .map(|&(ms, px, _)| Rule {
                fire_ms: f,
                fill_ms: ms,
                fill_p: s * px,
            })
    });
    if rule_mode != 0 && rule.is_none() {
        return (0, 0);
    }
    let memo0 = Memo::default();
    let li = LotIn {
        rule,
        lot: &lot,
        ticks: &ticks,
        lp,
        unit_tp: natr,
        unit_tr: natr,
        notional: c.n1,
        lots: &c.lots1,
        ix: &ix,
        memo: &memo0,
    };
    let ctx = format!(
        "{sets:?} natr {natr} drift {drift} pre {pre} ticks stored {} heads {}",
        ticks.len(),
        ix.hd.len()
    );
    // the reference, the segment and the event kernel must all equal the engine
    if rule_mode == 2 {
        let r0 = replay(&c, &li);
        for (name, r) in [
            ("segment", replay_seg(&c, &li)),
            ("event", replay_ev(&c, &li)),
            ("fast", replay_fast(&c, &li)),
        ] {
            assert_eq!(
                (r.exit_ms, r.kind, r.takes, r.n_legs),
                (r0.exit_ms, r0.kind, r0.takes, r0.n_legs),
                "{name} vs reference with a rule: {ctx} {rule:?}"
            );
            for (a, b) in r.legs[..r.n_legs].iter().zip(&r0.legs) {
                assert_eq!(
                    (a.ms, a.px, a.u, a.maker),
                    (b.ms, b.px, b.u, b.maker),
                    "{name}: leg: {ctx} {rule:?}"
                );
            }
        }
        return (0, 0);
    }
    let ctx = format!("{ctx} rule {rule:?}");
    for (name, r) in [
        ("reference", replay(&c, &li)),
        ("segment", replay_seg(&c, &li)),
        ("event", replay_ev(&c, &li)),
        ("fast", replay_fast(&c, &li)),
    ] {
        assert!(!r.unres, "{name}: unresolved: {ctx}");
        assert_eq!(r.exit_ms, eng.exit_ms, "{name}: exit_ms: {ctx}");
        assert_eq!(
            r.kind,
            kind_code(eng.kind),
            "{name}: kind {:?} vs {}: {ctx}",
            eng.kind,
            r.kind
        );
        assert_eq!(r.takes, eng.takes, "{name}: takes: {ctx}");
        assert_eq!(r.n_legs, eng.legs.len(), "{name}: legs: {ctx}");
        for (a, b) in r.legs[..r.n_legs].iter().zip(&eng.legs) {
            assert_eq!(
                (a.ms, a.px, a.u, a.maker),
                (b.ms, b.px, b.u, b.maker),
                "{name}: leg: {ctx}"
            );
        }
    }
    let mut counts = memo0.counts();
    if rule_mode == 0 {
        // sibling configs on the same lot share one memo: the event kernel with a warm memo equals the reference kernel
        let memo = Memo::default();
        // funding records inside the tape: the money of the lot is checked bit for bit through the result cache too
        let funds: Vec<Fnd> = (0..3)
            .map(|_| Fnd {
                ms: tp[k0 + 1 + rng.below(1500) as usize].0,
                rate_e8: (rng.below(2000) as i64 - 1000) * 100,
                mark: p0.abs() + rng.below(100) as i64,
            })
            .collect();
        for it in 0..9 {
            let sets2 = if it == 0 {
                sets.clone()
            } else {
                random_sets(rng, Some(sets.as_slice()))
            };
            let mut p2 = Params::base();
            for (k, v) in &sets2 {
                p2.set(k, v).unwrap_or_else(|e| panic!("{k}={v}: {e}"));
            }
            if p2.validate().is_err() {
                continue;
            }
            let Ok(c2) = ExitC::new(&p2.exit, s, 0) else {
                continue;
            };
            let li2 = LotIn {
                rule: None,
                lot: &lot,
                ticks: &ticks,
                lp,
                unit_tp: natr,
                unit_tr: natr,
                notional: c2.n1,
                lots: &c2.lots1,
                ix: &ix,
                memo: &memo,
            };
            let r0 = replay(&c2, &li2);
            for (name, r) in [
                ("event", replay_ev(&c2, &li2)),
                ("fast", replay_fast(&c2, &li2)),
            ] {
                assert_eq!(
                    (r.exit_ms, r.kind, r.takes, r.n_legs),
                    (r0.exit_ms, r0.kind, r0.takes, r0.n_legs),
                    "warm memo {name}: {sets2:?} {ctx}"
                );
                for (a, b) in r.legs[..r.n_legs].iter().zip(&r0.legs) {
                    assert_eq!(
                        (a.ms, a.px, a.u, a.maker),
                        (b.ms, b.px, b.u, b.maker),
                        "warm memo {name}: leg: {sets2:?} {ctx}"
                    );
                }
            }
            // the lot's outcome with its money, every kernel; the decomposed kernel twice (computed, then from the result cache)
            let o0 = lot_out(&c2, Kernel::Reference, &li2, &funds);
            let key = |o: &super::kernel::LotOut| {
                (
                    o.exit_ms,
                    o.kind,
                    o.takes,
                    o.unres,
                    o.gross.to_bits(),
                    o.fees.to_bits(),
                    o.funding.to_bits(),
                )
            };
            for (name, k) in [
                ("segment", Kernel::Segment),
                ("event", Kernel::Event),
                ("fast", Kernel::Fast),
                ("fast again", Kernel::Fast),
            ] {
                let o = lot_out(&c2, k, &li2, &funds);
                assert_eq!(key(&o), key(&o0), "lot outcome {name}: {sets2:?} {ctx}");
            }
        }
        let c2 = memo.counts();
        counts = (counts.0 + c2.0, counts.1 + c2.1);
    }
    assert_eq!(s * e, eng.entry_px, "entry px: {ctx}");
    counts
}

#[test]
fn kernel_equals_engine_on_random_tapes() {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let (mut fast, mut fell) = (0, 0);
    for i in 0..4000 {
        let (f, b) = one_case(&mut rng, [-1, 0, 1][i % 3], 0);
        fast += f;
        fell += b;
    }
    // the decomposed kernel runs the configs without a rule (and with a usable trail); the check above must have exercised it, not the fallback
    assert!(
        fast > 20 * fell.max(1),
        "decomposed kernel ran {fast} lots, fell back {fell}"
    );
}

/// A rule exit at the ms of a tape tick equals the engine's external exit (`xd_ms`): own exit first on the tick, then the time exit at market on the first trade not earlier than the moment,
/// takes keep filling until its fill.
#[test]
fn rule_exit_equals_engine_external_exit() {
    let mut rng = Rng(0x1234_5678_9ABC_DEF1);
    for i in 0..4000 {
        let _ = one_case(&mut rng, [-1, 0, 1][i % 3], 1);
    }
}

/// A rule moment before the entry: the lot's first trade is the trigger and its stored exit fill is the order's fill, as the engine's external exit on a lot that fills after the moment.
#[test]
fn rule_exit_before_the_entry_equals_engine() {
    let mut rng = Rng(0x5151_5151_ABAB_0101);
    for i in 0..4000 {
        let _ = one_case(&mut rng, [-1, 0, 1][i % 3], 3);
    }
}

/// A rule moment between ticks: the segment and the event kernel equal the reference kernel.
#[test]
fn rule_exit_kernels_agree_between_ticks() {
    let mut rng = Rng(0x0F0F_1234_ABCD_9876);
    for i in 0..4000 {
        let _ = one_case(&mut rng, [-1, 0, 1][i % 3], 2);
    }
}

/// The caches of the decomposed kernel are keyed by fingerprints of the config inputs; a collision between configs with different inputs is made impossible per block (`resolve_fingerprints`).
#[test]
fn fingerprint_collisions_are_resolved() {
    let mk = |sets: &[(&str, &str)]| {
        let mut p = Params::base();
        for (k, v) in sets {
            p.set(k, v).unwrap_or_else(|e| panic!("{k}={v}: {e}"));
        }
        ExitC::new(&p.exit, -1, 0).unwrap_or_else(|e| panic!("{e}"))
    };
    let a = mk(&[("n_tp", "8"), ("t_low", "1")]);
    let a2 = mk(&[("n_tp", "8"), ("t_low", "1"), ("s", "3")]);
    let b = mk(&[("n_tp", "8"), ("t_low", "1.5")]);
    let q = mk(&[("n_tp", "8"), ("t_low", "1"), ("q", "70")]);
    // the same inputs, the same fingerprints (the stop does not enter them); different inputs, different ones
    assert_eq!((a.fp, a.lfp), (a2.fp, a2.lfp));
    assert!(a.same_inputs(&a2) && !a.same_inputs(&b) && !a.same_inputs(&q));
    assert!(a.same_ladder(&q) && !a.same_ladder(&b));
    assert_ne!(a.fp, b.fp);
    assert_ne!(a.fp, q.fp);
    assert_eq!(a.lfp, q.lfp);
    // forced collisions: the later config of a pair with different inputs is salted
    let (mut b1, mut q1, mut a3) = (b.clone(), q.clone(), a2.clone());
    b1.fp = a.fp;
    b1.lfp = a.lfp;
    q1.fp = a.fp;
    a3.fp = a.fp;
    let mut cs = vec![
        Some(a.clone()),
        Some(b1),
        Some(q1),
        Some(a3),
        Some(b.clone()),
    ];
    let salted = resolve_fingerprints(&mut cs);
    assert!(salted >= 3, "salted {salted}");
    let c: Vec<&ExitC> = cs.iter().flatten().collect();
    for i in 0..c.len() {
        for j in 0..i {
            // soundness: equal fingerprints only for equal inputs (a salted config may lose a hit, never gain a wrong one)
            assert!(c[i].fp != c[j].fp || c[i].same_inputs(c[j]), "fp {i} {j}");
            assert!(
                c[i].lfp != c[j].lfp || c[i].same_ladder(c[j]),
                "lfp {i} {j}"
            );
        }
    }
    // no collision: nothing is touched
    let mut ok = vec![Some(a), Some(b), Some(q)];
    assert_eq!(resolve_fingerprints(&mut ok), 0);
}

#[test]
fn spec_ranges() {
    assert_eq!(parse_values("1 2 3").unwrap(), vec!["1", "2", "3"]);
    assert_eq!(
        parse_values("0.5:2.5:0.5").unwrap(),
        vec!["0.5", "1", "1.5", "2", "2.5"]
    );
    assert_eq!(parse_values("1:3:1").unwrap(), vec!["1", "2", "3"]);
    assert_eq!(parse_values("5,10").unwrap(), vec!["5", "10"]);
    assert!(parse_values("3:1:1").is_err());
}

#[test]
fn month_buckets() {
    let day = |y: i32, m: u32, d: u32| {
        (chrono::NaiveDate::from_ymd_opt(y, m, d).unwrap()
            - chrono::NaiveDate::from_ymd_opt(1970, 1, 1).unwrap())
        .num_days() as i32
    };
    assert_eq!(bucket_of(day(2025, 8, 1)), 0);
    assert_eq!(bucket_of(day(2025, 12, 31)), 4);
    assert_eq!(bucket_of(day(2026, 1, 1)), 5);
    assert_eq!(bucket_of(day(2026, 11, 13)), 15);
    assert_eq!(bucket_of(day(2026, 11, 14)), 16);
    assert_eq!(bucket_of(day(2026, 12, 10)), 16);
    assert_eq!(bucket_of(day(2026, 12, 11)), 255);
    assert_eq!(bucket_of(day(2025, 7, 31)), 255);
}

#[test]
fn table_roundtrip() {
    let mut t = Table::default();
    t.meta.window = "w".into();
    t.sigs.push(super::table::Sig {
        sig_ms: 5,
        lp: -7,
        unit_tp: 3,
        unit_tr: 4,
        ref_net: 1.25,
        ref_exit_ms: 9,
        level: 2,
        lot_lo: 0,
        kid: 1,
        ent_day: 20_000,
        sym: 3,
        flags: 9,
        ref_kind: 5,
    });
    t.lots.push(Lot {
        present: 1,
        imm: 1,
        eod: 1,
        pre: 1,
        entry_ms: 10,
        p0: -100,
        e: -99,
        trig_ms: 11,
        last_ms: 12,
        last_p: -98,
        tick_lo: 0,
        tick_hi: 1,
        fund_lo: 0,
        fund_hi: 1,
    });
    t.ticks.push(XTick {
        seq: 0,
        kind: 3,
        ms: 11,
        p: -97,
        xseq: 4,
        xms: 15,
        xp: -96,
    });
    t.fund.push(super::table::Fnd {
        ms: 1,
        rate_e8: 2,
        mark: 3,
    });
    let dir = std::env::temp_dir().join(format!("xgrid-rt-{}", std::process::id()));
    t.write(&dir).unwrap();
    let r = Table::read(&dir).unwrap();
    assert_eq!(r.sigs.len(), 1);
    assert_eq!(
        (
            r.sigs[0].sig_ms,
            r.sigs[0].lp,
            r.sigs[0].ref_net,
            r.sigs[0].ent_day
        ),
        (5, -7, 1.25, 20_000)
    );
    assert_eq!(
        (r.lots[0].p0, r.lots[0].e, r.lots[0].fund_hi),
        (-100, -99, 1)
    );
    assert_eq!(r.ticks[0], t.ticks[0]);
    assert_eq!(r.fund[0], t.fund[0]);
    let _ = std::fs::remove_dir_all(&dir);
}
