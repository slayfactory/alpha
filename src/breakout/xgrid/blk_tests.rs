//! TK-1108 rung 8: the block tables (`blk.rs`) against the reference kernel and against rung 7's `sig_out` on random tapes, two lots a signal, random exit configs in blocks.

use super::blk::Blk;
use super::kernel::{resolve_fingerprints, sig_out, ExitC, Kernel, Memo2, Rule, RuleTab};
use super::table::{walk_tape, Fnd, Lot, Meta, Sig, Table};
use super::tests::{random_sets, tape, Rng};
use super::walk::Wo;
use crate::breakout::params::Params;
use crate::breakout::trade::frac;
use crate::breakout::Side;

fn params(sets: &[(&'static str, String)]) -> Option<Params> {
    let mut p = Params::base();
    for (k, v) in sets {
        p.set(k, v).unwrap_or_else(|e| panic!("{k}={v}: {e}"));
    }
    p.validate().is_ok().then_some(p)
}

/// A table of `n` signals (two lots each) on random tapes, shaped by the keys `shape` (latency, exit side, slippage), with funding records and one rule column.
fn table(rng: &mut Rng, shape: &[(&'static str, String)], n: usize) -> (Table, RuleTab) {
    let p = params(shape).unwrap_or_else(|| panic!("shape {shape:?}"));
    let ex = &p.exit;
    let s = Side::Short.s();
    let (mut sigs, mut lots, mut ticks, mut fund) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut rules = RuleTab {
        names: vec!["r0".to_string()],
        fire: vec![Vec::new()],
        fill_ms: vec![Vec::new()],
        fill_p: vec![Vec::new()],
    };
    for i in 0..n {
        let tp = tape(rng, 2500, [-1, 0, 1][i % 3]);
        let natr = rng.pick(&[30_000i64, 60_000, 120_000]);
        let k0 = 5usize;
        let (entry_ms, px0, _) = tp[k0];
        let lp = s * (px0 - px0 / 500);
        let rule_k = k0 + 1 + rng.below(1500) as usize;
        rules.fire[0].push(if rng.below(4) == 0 {
            i64::MAX
        } else {
            tp[rule_k].0
        });
        rules.fill_ms[0].push(tp[rule_k + 1].0);
        rules.fill_p[0].push(s * tp[rule_k + 1].1);
        for lot_no in 0..2usize {
            let k = if lot_no == 0 {
                k0
            } else {
                k0 + 3 + rng.below(80) as usize
            };
            let (ems, px, _) = tp[k];
            let p0 = s * px;
            let pre = rng.below(3) == 0;
            let mut it = tp[k + 1..].iter().copied();
            let tick_lo = ticks.len();
            let end = walk_tape(
                &mut || it.next(),
                ems,
                s,
                (p0, lp, pre),
                (ex.lat_exit_ms, ex.x_side),
                i64::MAX,
                &mut ticks,
            );
            let fund_lo = fund.len();
            for _ in 0..2 {
                fund.push(Fnd {
                    ms: tp[k + 1 + rng.below(1500) as usize].0,
                    rate_e8: (rng.below(2000) as i64 - 1000) * 100,
                    mark: p0.abs() + rng.below(100) as i64,
                });
            }
            lots.push(Lot {
                present: u8::from(lot_no == 0 || rng.below(5) != 0),
                imm: u8::from(rng.below(2) == 0),
                eod: u8::from(end.eod),
                pre: u8::from(pre),
                entry_ms: ems,
                p0,
                e: p0 + frac(p0.abs(), ex.slip_bps, 10_000),
                trig_ms: ems,
                last_ms: end.last_ms,
                last_p: end.last_p,
                tick_lo: tick_lo as u32,
                tick_hi: ticks.len() as u32,
                fund_lo: fund_lo as u32,
                fund_hi: fund.len() as u32,
            });
        }
        sigs.push(Sig {
            sig_ms: entry_ms,
            lp,
            unit_tp: natr,
            unit_tr: natr,
            lot_lo: (2 * i) as u32,
            kid: i as u32,
            ..Sig::default()
        });
    }
    let mut tb = Table {
        idx: Vec::new(),
        meta: Meta::default(),
        sigs,
        lots,
        ticks,
        fund,
    };
    tb.derive();
    (tb, rules)
}

fn same(a: &Wo, b: &Wo) -> bool {
    a.exit_all() == b.exit_all()
        && a.net.to_bits() == b.net.to_bits()
        && a.stop() == b.stop()
        && a.unres() == b.unres()
}

/// Rung 8's outcomes equal the reference kernel's (and rung 7's, which is the reference to the bit) for every config of every block, with rule columns among the configs.
#[test]
fn block_tables_equal_the_reference_kernel() {
    let mut rng = Rng(0x2545_F491_4F6C_DD1D);
    let s = Side::Short.s();
    let (mut n_cmp, mut n_rule) = (0usize, 0usize);
    let (mut via_tables, mut via_old) = (0u64, 0u64);
    for round in 0..14 {
        let shape: Vec<(&'static str, String)> = random_sets(&mut rng, None)
            .into_iter()
            .filter(|(k, _)| matches!(*k, "latx" | "xs" | "slip"))
            .collect();
        let (tb, rules) = table(&mut rng, &shape, 6);
        for _blk in 0..2 {
            let mut cs: Vec<Option<ExitC>> = Vec::new();
            for _ in 0..70 {
                let sets = random_sets(&mut rng, Some(shape.as_slice()));
                let c = params(&sets).and_then(|p| ExitC::new(&p.exit, s, 4).ok());
                cs.push(c.map(|mut c| {
                    if rng.below(12) == 0 {
                        c.rule = Some(0);
                    }
                    c
                }));
            }
            resolve_fingerprints(&mut cs);
            let memo = Memo2::default();
            let mut blk = Blk::default();
            blk.begin(&cs);
            for (i, sg) in tb.sigs.iter().enumerate() {
                blk.signal(&cs, (&tb, sg, i), &rules, &memo);
                for (k, c) in cs.iter().enumerate() {
                    let Some(c) = c else {
                        assert!(blk.is_none(k));
                        continue;
                    };
                    let got = blk.tmp[k];
                    let fresh = Memo2::default();
                    let rule: Option<Rule> = rules.at(c.rule, i);
                    let fast = Wo::of(&sig_out(c, &tb, sg, Kernel::Fast, rule, &fresh));
                    assert!(
                        same(&got, &fast),
                        "round {round} signal {i} config {k}: block {got:?} vs fast {fast:?}"
                    );
                    if c.rule.is_none() {
                        let r = Wo::of(&sig_out(c, &tb, sg, Kernel::Reference, None, &fresh));
                        assert!(
                            same(&got, &r),
                            "round {round} signal {i} config {k}: block {got:?} vs reference {r:?}"
                        );
                    } else {
                        n_rule += 1;
                    }
                    n_cmp += 1;
                }
            }
            let (t, o) = blk.served();
            via_tables += t;
            via_old += o;
        }
    }
    assert!(
        n_cmp > 5000 && n_rule > 50,
        "compared {n_cmp}, rule {n_rule}"
    );
    // the check must have exercised the tables, not only the fallback
    assert!(
        via_tables > 5 * via_old.max(1),
        "tables served {via_tables} lots, rung 7's path {via_old}"
    );
}
