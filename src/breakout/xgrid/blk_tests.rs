//! TK-1108 rung 8: the block tables (`blk.rs`) against the reference kernel and against rung 7's `sig_out` on random tapes, two lots a signal, random exit configs in blocks.

use super::blk::Blk;
use super::gt::{Gt, ResTab};
use super::kernel::{resolve_fingerprints, sig_out, ExitC, Kernel, Memo2, Rule, RuleTab};
use super::table::{walk_tape, Fnd, Lot, Meta, Sig, Table};
use super::tests::{random_sets, tape, Rng};
use super::walk::{View, Wo};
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

/// The rule columns of the test table: where the rule fires against the lots' tapes.
const RULE_COLS: usize = 7;

/// A table of `n` signals (two lots each) on random tapes, shaped by the keys `shape` (latency, exit side, slippage), with funding records and `RULE_COLS` rule columns: 0 late in the tape
/// (sometimes never), 1 between ticks, 2 before the entry, 3 after the end of the tape, 4 soon after the entry, 5 at the ms of one of the first stored ticks of lot 1, 6 at the last ms of the tape.
fn table(rng: &mut Rng, shape: &[(&'static str, String)], n: usize) -> (Table, RuleTab) {
    let p = params(shape).unwrap_or_else(|| panic!("shape {shape:?}"));
    let ex = &p.exit;
    let s = Side::Short.s();
    let (mut sigs, mut lots, mut ticks, mut fund) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut rules = RuleTab {
        names: (0..RULE_COLS).map(|k| format!("r{k}")).collect(),
        fire: vec![Vec::new(); RULE_COLS],
        fill_ms: vec![Vec::new(); RULE_COLS],
        fill_p: vec![Vec::new(); RULE_COLS],
    };
    for i in 0..n {
        let tp = tape(rng, 2500, [-1, 0, 1][i % 3]);
        let natr = rng.pick(&[30_000i64, 60_000, 120_000]);
        let k0 = 5usize;
        let (entry_ms, px0, _) = tp[k0];
        let lp = s * (px0 - px0 / 500);
        let rule_k = k0 + 1 + rng.below(1500) as usize;
        let soon_k = k0 + 1 + rng.below(60) as usize;
        let end_ms = tp.last().map_or(0, |t| t.0);
        // (fire, fill index): the fill is the first trade after the fire, never earlier
        let cols = [
            (
                if rng.below(4) == 0 {
                    i64::MAX
                } else {
                    tp[rule_k].0
                },
                rule_k + 1,
            ),
            (tp[rule_k].0 + 1, rule_k + 1),
            (tp[k0].0 - 2, k0 + 2 + rng.below(10) as usize),
            (end_ms + 5, tp.len() - 1),
            (tp[soon_k].0, soon_k + 1),
        ];
        for (c, (fire, fk)) in cols.into_iter().enumerate() {
            rules.fire[c].push(fire);
            rules.fill_ms[c].push(tp[fk].0.max(fire));
            rules.fill_p[c].push(s * tp[fk].1);
        }
        // the last ms of the tape (the lots' `last_ms`)
        rules.fire[6].push(end_ms);
        rules.fill_ms[6].push(end_ms);
        rules.fill_p[6].push(s * tp[tp.len() - 1].1);
        let mut lot1 = (0usize, 0usize);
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
            if lot_no == 0 {
                lot1 = (tick_lo, ticks.len());
            }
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
        // column 5: the rule fires at the ms of a stored tick of lot 1 (the engine checks the stops and the takes on the trades of that ms before the rule), its fill a few stored ticks later
        let (lo1, hi1) = lot1;
        if hi1 > lo1 {
            let j = lo1 + rng.below((hi1 - lo1).min(40) as u64) as usize;
            let jf = (j + 1 + rng.below(30) as usize).min(hi1 - 1);
            rules.fire[5].push(ticks[j].ms);
            rules.fill_ms[5].push(ticks[jf].ms.max(ticks[j].ms));
            rules.fill_p[5].push(ticks[jf].p);
        } else {
            rules.fire[5].push(i64::MAX);
            rules.fill_ms[5].push(i64::MAX);
            rules.fill_p[5].push(0);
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
        ticks: ticks.into(),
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
                        c.rule = Some(rng.below(RULE_COLS as u64) as usize);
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

/// Rung 10: the rule exits served by the block's tables equal rung 7's whole-lot outcome with the rule (the kernel the rule exits ran on at rung 8) to the bit, for every config of every
/// block, with half of the configs carrying one of the five rule columns (the rule late, between ticks, before the entry, after the tape, soon after the entry).
#[test]
fn rule_exits_in_blocks_equal_the_fast_kernel() {
    let mut rng = Rng(0x7A3C_91E5_0B42_D6F8);
    let s = Side::Short.s();
    let (mut n_cmp, mut n_rule) = (0usize, 0usize);
    let (mut own, mut win, mut old) = (0u64, 0u64, 0u64);
    for round in 0..40 {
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
                    if rng.below(2) == 0 {
                        c.rule = Some(rng.below(RULE_COLS as u64) as usize);
                    }
                    c
                }));
            }
            // some configs get a rule column of their own that fires at the ms of the config's own exit (its trigger tick when the exit fill is not delayed): the stops and the takes of
            // that ms go before the rule
            let mut rules = rules.clone();
            for c in cs.iter_mut().flatten() {
                if rng.below(3) != 0 {
                    continue;
                }
                let plain = ExitC {
                    rule: None,
                    ..c.clone()
                };
                let col = rules.names.len();
                rules.names.push(format!("own{col}"));
                let (mut fire, mut fill_ms, mut fill_p) = (Vec::new(), Vec::new(), Vec::new());
                for sg in &tb.sigs {
                    let o = sig_out(&plain, &tb, sg, Kernel::Fast, None, &Memo2::default());
                    fire.push(o.exit_all);
                    fill_ms.push(o.exit_all + 1 + rng.below(50) as i64);
                    fill_p.push(tb.lots[sg.lot_lo as usize].p0);
                }
                rules.fire.push(fire);
                rules.fill_ms.push(fill_ms);
                rules.fill_p.push(fill_p);
                c.rule = Some(col);
            }
            resolve_fingerprints(&mut cs);
            let memo = Memo2::default();
            let mut blk = Blk::new(true);
            blk.begin(&cs);
            for (i, sg) in tb.sigs.iter().enumerate() {
                blk.signal(&cs, (&tb, sg, i), &rules, &memo);
                for (k, c) in cs.iter().enumerate() {
                    let Some(c) = c else { continue };
                    let fresh = Memo2::default();
                    let fast = Wo::of(&sig_out(
                        c,
                        &tb,
                        sg,
                        Kernel::Fast,
                        rules.at(c.rule, i),
                        &fresh,
                    ));
                    let got = blk.tmp[k];
                    assert!(
                        same(&got, &fast),
                        "round {round} signal {i} config {k} rule {:?}: block {got:?} vs fast {fast:?}",
                        c.rule
                    );
                    n_cmp += 1;
                    n_rule += usize::from(c.rule.is_some());
                }
            }
            let (a, b, c) = blk.rule_counts();
            (own, win, old) = (own + a, win + b, old + c);
        }
    }
    // the check must have met every way a lot meets a rule: its own exit first, the rule's exit from the tables, rung 7's path
    assert!(
        n_cmp > 20_000 && n_rule > 8_000 && own > 1_000 && win > 1_000 && old > 100,
        "compared {n_cmp}, rule {n_rule}, own {own}, rule exits {win}, rung 7's path {old}"
    );
}

/// Rung 11: a block that reads its groups from the run's tables (`gt.rs`) and takes its triggers from the lean tables gives the outcomes of the block that derives them itself, to the bit,
/// with rule columns among the configs; a block holding a key the run's tables lack (they were built from the other half of the configs) falls back to deriving the groups, and a block with
/// no run's tables at all still takes the lean triggers, with the same outcomes.
#[test]
fn run_group_tables_equal_the_blocks_own() {
    let mut rng = Rng(0x51D3_0A97_E6C4_218B);
    let s = Side::Short.s();
    let (mut n_cmp, mut n_rule, mut from_gt, mut fell_back) = (0usize, 0usize, 0usize, 0usize);
    for round in 0..40 {
        let shape: Vec<(&'static str, String)> = random_sets(&mut rng, None)
            .into_iter()
            .filter(|(k, _)| matches!(*k, "latx" | "xs" | "slip"))
            .collect();
        let (tb, rules) = table(&mut rng, &shape, 6);
        let view = View {
            tb,
            bucket: Vec::new(),
            nsym: 0,
            nkid: 0,
            t0: 0,
            name: String::new(),
            rules,
            masks: Vec::new(),
            filt: Vec::new(),
            wts: Vec::new(),
        };
        let mut cs: Vec<Option<ExitC>> = Vec::new();
        for _ in 0..140 {
            let sets = random_sets(&mut rng, Some(shape.as_slice()));
            let c = params(&sets).and_then(|p| ExitC::new(&p.exit, s, 4).ok());
            cs.push(c.map(|mut c| {
                if rng.below(2) == 0 {
                    c.rule = Some(rng.below(RULE_COLS as u64) as usize);
                }
                c
            }));
        }
        resolve_fingerprints(&mut cs);
        let all: Vec<ExitC> = cs.iter().flatten().cloned().collect();
        let half: Vec<ExitC> = all.iter().step_by(2).cloned().collect();
        let (gt_all, gt_half) = (
            Gt::from_configs(std::slice::from_ref(&view), &all),
            Gt::from_configs(std::slice::from_ref(&view), &half),
        );
        // the run's tables for every config, for half of them (a block may hold a key they lack), and none: the lean trigger tables serve all three
        for (gt, full) in [
            (Some(&gt_all), true),
            (Some(&gt_half), false),
            (None, false),
        ] {
            // blocks of 35 configs: the keys of a block are in the tables of every config, and of the half only sometimes
            for part in cs.chunks(35) {
                let part: Vec<Option<ExitC>> = part.to_vec();
                let (mut own, mut grp) = (Blk::new(true), Blk::new(true).lean(true));
                own.begin(&part);
                grp.begin_g(&part, gt);
                if full {
                    assert!(grp.from_tables(), "round {round}: a block's key is missing");
                    from_gt += 1;
                } else if gt.is_some() && !grp.from_tables() {
                    fell_back += 1;
                }
                let (m1, m2) = (Memo2::default(), Memo2::default());
                for (i, sg) in view.tb.sigs.iter().enumerate() {
                    own.signal(&part, (&view.tb, sg, i), &view.rules, &m1);
                    let gv = gt.and_then(|g| g.views.first());
                    grp.signal_v(&part, (&view.tb, sg, i), &view.rules, &m2, gv);
                    for (k, c) in part.iter().enumerate() {
                        let Some(c) = c else { continue };
                        assert!(
                            same(&own.tmp[k], &grp.tmp[k]),
                            "round {round} signal {i} config {k} rule {:?}: own {:?} vs tables {:?}",
                            c.rule,
                            own.tmp[k],
                            grp.tmp[k]
                        );
                        n_cmp += 1;
                        n_rule += usize::from(c.rule.is_some());
                    }
                }
            }
        }
    }
    assert!(
        n_cmp > 20_000 && n_rule > 8_000 && from_gt > 100 && fell_back > 10,
        "compared {n_cmp}, rule {n_rule}, blocks from the tables {from_gt}, fell back {fell_back}"
    );
}

/// Rung 12: the outcomes kept in the run's result table (`gt.rs`, `ResTab`) by one block are read by the next block, by a block of another worker (a second `Blk` on the same table) and by a
/// worker in the verifying mode (which recomputes every outcome the table gives), and every outcome equals the plain block's, to the bit; the verifying worker finds no difference. Blocks of the
/// same configs run again over the table find their outcomes in it (a table hit is counted), blocks of other configs find the ones they share.
#[test]
fn run_result_table_equals_the_blocks_own() {
    let mut rng = Rng(0x7A21_C0DE_4B5D_9E13);
    let s = Side::Short.s();
    let (mut n_cmp, mut hits, mut writes, mut bad) = (0usize, 0u64, 0u64, 0u64);
    let mut rk_used = 0usize;
    for round in 0..30 {
        let shape: Vec<(&'static str, String)> = random_sets(&mut rng, None)
            .into_iter()
            .filter(|(k, _)| matches!(*k, "latx" | "xs" | "slip"))
            .collect();
        let (tb, rules) = table(&mut rng, &shape, 6);
        let view = View {
            tb,
            bucket: Vec::new(),
            nsym: 0,
            nkid: 0,
            t0: 0,
            name: String::new(),
            rules,
            masks: Vec::new(),
            filt: Vec::new(),
            wts: Vec::new(),
        };
        let mut cs: Vec<Option<ExitC>> = Vec::new();
        for _ in 0..140 {
            let sets = random_sets(&mut rng, Some(shape.as_slice()));
            let c = params(&sets).and_then(|p| ExitC::new(&p.exit, s, 4).ok());
            cs.push(c.map(|mut c| {
                if rng.below(3) == 0 {
                    c.rule = Some(rng.below(RULE_COLS as u64) as usize);
                }
                c
            }));
        }
        resolve_fingerprints(&mut cs);
        let all: Vec<ExitC> = cs.iter().flatten().cloned().collect();
        let gt = Gt::from_configs_shared(std::slice::from_ref(&view), &all);
        assert!(!gt.views.is_empty(), "round {round}: no tables");
        // two workers and a verifier on one table; blocks of 35 configs, the second pass over the same blocks, a third over shifted blocks
        let mut workers = [
            Blk::new(true).lean(true).rung12(true),
            Blk::new(true).lean(true).rung12(true),
            Blk::new(true).lean(true).rung12(true).verify_res(true),
        ];
        let shifted: Vec<Option<ExitC>> = cs[17..].to_vec();
        for (pass, blocks) in [
            (0, cs.chunks(35).collect::<Vec<_>>()),
            (1, cs.chunks(35).collect::<Vec<_>>()),
            (2, shifted.chunks(35).collect::<Vec<_>>()),
        ] {
            for (bi, part) in blocks.into_iter().enumerate() {
                let part: Vec<Option<ExitC>> = part.to_vec();
                let mut own = Blk::new(true);
                own.begin(&part);
                let m1 = Memo2::default();
                let w = &mut workers[(pass + bi) % 3];
                w.begin_g(&part, Some(&gt));
                assert!(w.from_tables(), "round {round}: a block's key is missing");
                rk_used += w.rk_rows();
                let m2 = Memo2::default();
                for (i, sg) in view.tb.sigs.iter().enumerate() {
                    own.signal(&part, (&view.tb, sg, i), &view.rules, &m1);
                    w.signal_v(&part, (&view.tb, sg, i), &view.rules, &m2, gt.views.first());
                    for (k, c) in part.iter().enumerate() {
                        if c.is_none() {
                            continue;
                        }
                        assert!(
                            same(&own.tmp[k], &w.tmp[k]),
                            "round {round} pass {pass} block {bi} signal {i} config {k}: own {:?} vs table {:?}",
                            own.tmp[k],
                            w.tmp[k]
                        );
                        n_cmp += 1;
                    }
                }
            }
        }
        for w in &workers {
            let (h, p, d) = w.shared_counts();
            (hits, writes, bad) = (hits + h, writes + p, bad + d);
        }
    }
    assert_eq!(
        bad, 0,
        "the verifying worker found {bad} outcomes that differ"
    );
    assert!(
        n_cmp > 20_000 && hits > 2_000 && writes > 500,
        "compared {n_cmp}, table hits {hits}, table writes {writes}"
    );
    assert!(
        rk_used > 100,
        "blocks that read the run's return table: {rk_used}"
    );
}

/// Rung 12: the run's result table under eight threads that write and read the same keys at once: a read gives the value that was written under its key or nothing, never another key's value or a
/// half-written one (the value is a function of the key, so any mix-up shows), and a key written by one thread is read by the others once the writers are done.
#[test]
fn result_table_gives_the_value_of_its_key_or_nothing() {
    use super::kernel::LotOut;
    let (lots, rbits) = (6usize, 6u32);
    let of = |k1: u64, k2: u64| LotOut {
        exit_ms: (k1 as i64).wrapping_mul(31) ^ k2 as i64,
        kind: (k2 & 7) as u8,
        takes: (k1 ^ k2) as u32,
        unres: k2 & 1 == 1,
        gross: f64::from_bits(k1.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 12),
        fees: -(k2 as f64),
        funding: (k1 as f64) / 7.0,
    };
    let same_out = |a: &LotOut, b: &LotOut| {
        (a.exit_ms, a.kind, a.takes, a.unres) == (b.exit_ms, b.kind, b.takes, b.unres)
            && a.gross.to_bits() == b.gross.to_bits()
            && a.fees.to_bits() == b.fees.to_bits()
            && a.funding.to_bits() == b.funding.to_bits()
    };
    // 150 entries, 120 distinct keys (the last 30 repeat the first), over 6 regions of 64 slots with 8 probes; four keys share each `k1` and differ by `k2` alone
    let keys: Vec<(u64, u64)> = (0..150u64)
        .map(|i| {
            (
                ((i % lots as u64) << 32) | (i * 7 % 10),
                (i % 5) << 8 | (i % 3) | ((i / 30) % 4) << 4,
            )
        })
        .collect();
    let mut distinct = keys.clone();
    distinct.sort_unstable();
    distinct.dedup();
    // 200 fresh tables: the writers meet on empty slots every time, and that is where the race is
    let mut found = 0usize;
    for run in 0..200 {
        let tab = ResTab::with_lots(lots, rbits);
        let start = std::sync::Barrier::new(8);
        let (wrong, hit) = std::thread::scope(|sc| {
            let hs: Vec<_> = (0..8usize)
                .map(|t| {
                    let (tab, start, keys, of, same_out) = (&tab, &start, &keys, &of, &same_out);
                    sc.spawn(move || {
                        let (mut wrong, mut hit) = (0usize, 0usize);
                        start.wait();
                        for round in 0..4 {
                            for (j, &(k1, k2)) in keys.iter().enumerate() {
                                if (j + t + round) % 3 == 0 {
                                    tab.put(k1, k2, &of(k1, k2));
                                }
                                if let Some(o) = tab.get(k1, k2) {
                                    hit += 1;
                                    wrong += usize::from(!same_out(&o, &of(k1, k2)));
                                }
                            }
                        }
                        (wrong, hit)
                    })
                })
                .collect();
            hs.into_iter()
                .map(|h| h.join().unwrap())
                .fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1))
        });
        assert_eq!(
            wrong, 0,
            "run {run}: {wrong} reads gave another key's value"
        );
        found += hit;
        // The writers are done: a key that is read takes no further slot. How many slots they took is not fixed: a writer that
        // meets a slot another one is filling with the same key goes on and keeps a second, equal copy.
        let used = tab.used();
        let mut kept = 0usize;
        for &(k1, k2) in &distinct {
            if let Some(o) = tab.get(k1, k2) {
                assert!(same_out(&o, &of(k1, k2)), "run {run}: key {k1} {k2}");
                assert!(!tab.put(k1, k2, &of(k1, k2)), "run {run}: kept again");
                kept += 1;
            }
        }
        assert!(
            kept > 40 && kept <= used,
            "run {run}: kept {kept} of {used}"
        );
        assert_eq!(tab.used(), used, "run {run}");
    }
    assert!(found > 50_000, "only {found} reads found a value");
    // One writer: every key is kept, in exactly one slot (also after the same keys are written again), and reads its own value
    let tab = ResTab::with_lots(lots, rbits);
    let kept = keys
        .iter()
        .filter(|&&(k1, k2)| tab.put(k1, k2, &of(k1, k2)))
        .count();
    assert!(keys.iter().all(|&(k1, k2)| !tab.put(k1, k2, &of(k1, k2))));
    assert_eq!(tab.used(), kept);
    assert_eq!(kept, distinct.len(), "a key was not kept");
    for &(k1, k2) in &distinct {
        let o = tab.get(k1, k2);
        assert!(
            o.is_some_and(|o| same_out(&o, &of(k1, k2))),
            "key {k1} {k2}: not its own value"
        );
    }
}
