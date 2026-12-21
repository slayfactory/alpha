//! TK-1108 part C: the rule columns on a synthetic tape (hand-computed expectations), the file round trip, the BTC bounce rule, the date helper.
//! TK-1112 part A: the column registry (families, `known_at`, `checked`, the count assert), a demo family plugged in with one function, the merge of imported parts by name.
//! The parity against the Python 1D / 2A scripts on the real windows is `tools/p42/tk1108/xcols_parity.py`.

use super::*;
use crate::breakout::xgrid::table::Sig;

const D0: i64 = 20_000;

/// A coin tape: one print per second from 3 h before to 3 h after the entry (10:00:05 of day 20000); every print before the entry is a taker sell (1000 notional),
/// after it the aggressor alternates (odd seconds buy = exit side); the price falls 1e6 every 10 s of age down to age 100 s, then stays.
fn tape() -> (Span, i64) {
    let ent = D0 * DAY + 10 * HOUR + 5_000;
    let mut sp = Span::default();
    for k in -10_800i64..=10_800 {
        let t = ent + k * 1000;
        let p = if k <= 0 {
            10_000_000_000
        } else {
            10_000_000_000 - 1_000_000 * (k.min(100) / 10)
        };
        sp.t.push(t);
        sp.p.push(p);
        sp.v.push(1000.0);
        sp.bm.push(k <= 0 || k % 2 == 0);
    }
    sp.ok.push((D0, true));
    (sp, ent)
}

fn si(ent: i64) -> SigIn {
    SigIn {
        sig: ent - 4,
        ent,
        l8: 10_000_000_000 - 5_000_000,
        e8: 10_000_000_000,
        p0_tab: 10_000_000_000,
    }
}

fn cfg() -> Cfg {
    Cfg {
        t0: D0 * DAY,
        latx: 4,
        x_side: true,
        horizon_ms: 72 * HOUR,
    }
}

fn col(out: &RowOut, name: &str) -> Fire {
    let k = fire_names()
        .iter()
        .position(|(n, _)| n == name)
        .expect("fire column");
    out.f[k]
}

fn vcol(out: &RowOut, name: &str) -> i32 {
    let k = value_specs()
        .iter()
        .position(|c| c.name == name)
        .expect("value column");
    out.v[k]
}

#[test]
fn row_shape_follows_the_specs() {
    let (sp, ent) = tape();
    let mut out = RowOut::default();
    compute(
        &sp,
        &si(ent),
        &cfg(),
        &BtcTab::default(),
        &mut Scratch::default(),
        &mut out,
    );
    assert_eq!(out.v.len(), value_specs().len());
    assert_eq!(out.f.len(), fire_names().len());
    assert_eq!(all_specs().len(), out.v.len() + 3 * out.f.len());
    let mut names: Vec<String> = all_specs().into_iter().map(|c| c.name).collect();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), all_specs().len(), "column names are unique");
}

#[test]
fn ages_timers_stuck_and_fills_on_the_synthetic_tape() {
    let (sp, ent) = tape();
    let mut out = RowOut::default();
    let notes = compute(
        &sp,
        &si(ent),
        &cfg(),
        &BtcTab::default(),
        &mut Scratch::default(),
        &mut out,
    );
    assert!(!notes.missing_days && !notes.p0_differs);
    let t0 = D0 * DAY;
    // the first print strictly below L = 5e6 under the fill: price level 6 (age 60 s); first 10 bps (1e7 of 1e10) print: level 10 (age 100 s)
    assert_eq!(vcol(&out, "age_lt_L_ms"), 60_000);
    assert_eq!(vcol(&out, "age_le_L_ms"), 50_000);
    assert_eq!(vcol(&out, "age_mfe10_ms"), 100_000);
    assert_eq!(vcol(&out, "age_fav10_ms"), 100_000);
    // not below L by 30 s: fires at the entry + 30 s; at 60 s the print below L is at age 60 s ≤ T: no fire; the fill is the first buy-side print at or after fire + 4 ms (age 31 s)
    let f = col(&out, "nobelowL_30s");
    assert_eq!(f.ms, ent + 30_000 - t0);
    assert_eq!(f.fill_ms, ent + 31_000 - t0);
    assert_eq!(f.fill_p, -(10_000_000_000 - 1_000_000 * 3));
    assert_eq!(col(&out, "nobelowL_60s"), NEVER);
    // never 10 bps by 30 / 60 s fires, by 300 s not
    assert_eq!(col(&out, "nofav10_30s").ms, ent + 30_000 - t0);
    assert_eq!(col(&out, "nofav10_300s"), NEVER);
    // timers
    assert_eq!(col(&out, "timer_ent_300s").ms, ent + 300_000 - t0);
    assert_eq!(col(&out, "timer_sig_30s").ms, ent - 4 + 30_000 - t0);
    // stuck: the last extreme at age 100 s, the gaps before it are 10 s
    assert_eq!(col(&out, "stuck_30s").ms, ent + 130_000 - t0);
    assert_eq!(col(&out, "stuck_600s").ms, ent + 700_000 - t0);
    // the tape does not die or burst on this flow, no BTC table
    assert_eq!(col(&out, "burst_a5_W30"), NEVER);
    assert_eq!(col(&out, "btc_bounce_D0_X5"), NEVER);
    // first closed 5-min bar: [10:00:00, 10:05:00) holds the fall of 1e7; its ATR(14) = 1e7 / 14, close = fill - 1e7, L is 5e6 above the close
    assert_eq!(vcol(&out, "bc5m_dL_atr"), 7_000);
    assert_eq!(vcol(&out, "bc5m_adv_atr"), -14_000);
    assert_eq!(col(&out, "bc5m_ms").ms, (ent - 5_000) + 300_000 - t0);
    // the 1-h bar [10:00, 11:00): the same fall, the 14 bars before it (the day before, no prints: the carried first price) are flat
    assert_eq!(vcol(&out, "bc1h_dL_atr"), 7_000);
    assert_eq!(col(&out, "bc1h_ms").ms, 11 * HOUR);
}

#[test]
fn flow_burst_and_dies_on_a_heavy_segment() {
    let (mut sp, ent) = tape();
    // ages 200 .. 260 s: every print a taker sell of 10 000 notional
    for k in 0..sp.t.len() {
        let age = (sp.t[k] - ent) / 1000;
        if (200..=260).contains(&age) {
            sp.v[k] = 10_000.0;
            sp.bm[k] = true;
        }
    }
    let mut out = RowOut::default();
    compute(
        &sp,
        &si(ent),
        &cfg(),
        &BtcTab::default(),
        &mut Scratch::default(),
        &mut out,
    );
    // the 1-s bins of the first 24 h (bin k = ages (k s, k+1 s]) and the windows of 30 bins, summed directly
    let mut flow = vec![0.0f64; 86_400];
    for k in 0..sp.t.len() {
        let age = sp.t[k] - ent;
        if age >= 1 && sp.bm[k] {
            flow[(age as usize - 1) / 1000] += sp.v[k];
        }
    }
    let win = |j: usize| flow[j..j + 30].iter().sum::<f64>();
    // reference rate: 15 whole minutes x 60 prints x 1000 over 900 s → 30 000 per 30 s
    let r = 900_000.0 * 30.0 / 900.0;
    let jb = (0..flow.len() - 30)
        .find(|&j| win(j) >= 2.0 * r)
        .expect("burst window");
    let f = col(&out, "burst_a2_W30");
    assert_eq!(f.ms, ent + (jb as i64 + 30) * 1000 - D0 * DAY);
    assert!(jb < 280, "the burst is inside the heavy segment: {jb}");
    // the tape dies when the window flow falls below a third of the rate: the first such window is after the end of the tape (the quiet flow is 15 000 per window)
    let jd = (0..flow.len() - 30)
        .find(|&j| win(j) * 3.0 < r)
        .expect("dying window");
    assert_eq!(
        col(&out, "dies_W30_r3_Znone_U15").ms,
        ent + (jd as i64 + 30) * 1000 - D0 * DAY
    );
    assert!(jd > 10_000);
    // no Z column fires on a falling price (Z >= 0 needs the price above the fill)
    assert_eq!(col(&out, "dies_W30_r3_Z0_U15"), NEVER);
}

#[test]
fn bounce_rule_of_the_btc_columns() {
    // closes of minutes ref .. ref + 6: a drop to a low of 99, then a bounce
    let c = [100_000i64, 99_900, 99_000, 99_000, 99_200, 99_150, 99_100];
    // D = 0, X = 20 bp: 99 000 × 1.002 = 99 198: the close 99 200 at i = 4 fires; its close ms = (ref + 4 + 1) × 60 000
    assert_eq!(bounce_fire(&c, 10, 0, 20), Some(15 * MIN));
    // D = 100 bp needs a drop of ≥ 1 % high to low: 100 000 → 99 000 is exactly 100 bp: fires; D = 101 never
    assert_eq!(bounce_fire(&c, 10, 100, 20), Some(15 * MIN));
    assert_eq!(bounce_fire(&c, 10, 101, 20), None);
    // an unreadable minute (0) is skipped, an unreadable reference gives no fire
    assert_eq!(bounce_fire(&[0, 99_000, 99_500], 0, 0, 5), None);
}

#[test]
fn file_round_trip_and_row_key() {
    let dir = std::env::temp_dir().join(format!("xcols_rt_{}", std::process::id()));
    let cols = all_specs();
    let nv = value_specs().len();
    let nf = fire_names().len();
    let mut rows = Vec::new();
    for r in 0..3i64 {
        let mut ro = RowOut {
            v: (0..nv as i32).map(|x| x * 10 + r as i32).collect(),
            f: vec![NEVER; nf],
        };
        ro.f[1] = Fire {
            ms: 1000 + r,
            fill_ms: 1004 + r,
            fill_p: -77 - r,
        };
        rows.push(ro);
    }
    let sigs: Vec<Sig> = (0..3)
        .map(|i| Sig {
            sig_ms: 500 + i,
            sym: (i % 2) as u16,
            ..Default::default()
        })
        .collect();
    let syms = vec!["AAAUSDT".to_string(), "BBBUSDT".to_string()];
    let meta = XMeta {
        format: FORMAT.into(),
        rows: 3,
        window: "w".into(),
        rows_key: rows_key(&sigs, &syms),
        row_bytes: cols.iter().map(ColSpec::width).sum(),
        cols,
        ..Default::default()
    };
    write(&dir, &meta, &rows).expect("write");
    let x = Xcols::read(&dir).expect("read");
    x.check_rows(&sigs, &syms).expect("rows key");
    let mut other = sigs.clone();
    other[1].sig_ms += 1;
    assert!(x.check_rows(&other, &syms).is_err());
    assert_eq!(x.col_i32("pre_flow15_kusd").expect("col"), &[10, 11, 12]);
    let name = fire_names()[1].0.clone();
    let f = x.fire(&name).expect("fire");
    assert_eq!(f.ms, &[1000, 1001, 1002]);
    assert_eq!(f.fill_ms, &[1004, 1005, 1006]);
    assert_eq!(f.fill_p, &[-77, -78, -79]);
    assert_eq!(x.fire(&fire_names()[0].0).expect("fire").ms, &[i64::MAX; 3]);
    assert!(x.fire("pre_flow15_kusd").is_none());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn dates_and_the_isolation_day() {
    assert_eq!(date_of_day(20_798), "2026-12-11");
    assert_eq!(date_of_day(20_454), "2026-01-01");
    assert_eq!(date_of_day(0), "1970-01-01");
    assert_eq!(date_of_day(19_782), "2024-02-29");
    let a: Vec<f32> = vec![1.0; 15];
    assert_eq!(np_sum_f32(&a), 15.0);
}

// ───────────────────────────── TK-1112 part A: the registry ─────────────────────────────

/// The error text of a refusal (`accepted` when there was none).
fn refused<T>(r: Result<T>) -> String {
    match r {
        Ok(_) => "accepted".to_string(),
        Err(e) => e.to_string(),
    }
}

fn names_of(defs: &[ColDef]) -> Vec<&str> {
    defs.iter().map(|d| d.name.as_str()).collect()
}

#[test]
fn the_native_registry_is_the_old_file_layout() {
    let r = native();
    assert_eq!(r.value_defs().len(), 12);
    assert_eq!(r.fire_defs().len(), 115);
    assert_eq!(
        r.family_names(),
        [
            "refs",
            "bars",
            "ages",
            "btc_bounce",
            "absorb",
            "dies",
            "burst",
            "stuck",
            "timers"
        ]
    );
    let specs = all_specs();
    assert_eq!(specs.len(), 12 + 3 * 115);
    // the value columns, then every fire column with its two fills: the order of the files written before the registry
    let v = names_of(r.value_defs());
    assert_eq!(
        v,
        [
            "pre_atr1m_bps",
            "pre_flow15_kusd",
            "bc5m_dL_atr",
            "bc5m_adv_atr",
            "bc30m_dL_atr",
            "bc30m_adv_atr",
            "bc1h_dL_atr",
            "bc1h_adv_atr",
            "age_lt_L_ms",
            "age_le_L_ms",
            "age_mfe10_ms",
            "age_fav10_ms"
        ]
    );
    let f = names_of(r.fire_defs());
    assert_eq!(&f[..4], ["bc5m_ms", "bc30m_ms", "bc1h_ms", "nobelowL_30s"]);
    assert_eq!(f[27], "absorb_a2_t1bp_Znone");
    assert_eq!(f[87], "dies_W30_r3_Znone_U1");
    assert_eq!(f[88], "burst_a2_W30");
    assert_eq!(f[94], "stuck_30s");
    assert_eq!(f[99], "timer_sig_30s");
    assert_eq!(f[114], "timer_ent_3600s");
    assert_eq!(specs[12].name, "bc5m_ms");
    assert_eq!(specs[13].name, "bc5m_ms.fill_ms");
    assert_eq!(specs[14].name, "bc5m_ms.fill_p");
    // the old accessors are views of the registry
    assert_eq!(value_specs().len(), 12);
    assert_eq!(fire_names().len(), 115);
    // an old file's columns equal the registry's: nothing to report
    let mut names: Vec<&str> = specs.iter().map(|c| c.name.as_str()).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), specs.len());
}

#[test]
fn known_at_and_checked_are_per_column() {
    let r = native();
    for d in r.value_defs() {
        let want = if d.name.starts_with("pre_") {
            KnownAt::Signal
        } else {
            KnownAt::Fire
        };
        assert_eq!(d.known_at, want, "{}", d.name);
    }
    assert!(r.fire_defs().iter().all(|d| d.known_at == KnownAt::Fire));
    // 14 columns were compared with the engine, all of them fire columns; the other 101 never were
    let checked: Vec<&str> = r
        .fire_defs()
        .iter()
        .filter(|d| d.checked)
        .map(|d| d.name.as_str())
        .collect();
    assert_eq!(checked.len(), 14);
    for n in CHECKED_AGAINST_ENGINE {
        assert!(checked.contains(&n), "{n}");
    }
    assert!(r.value_defs().iter().all(|d| !d.checked));
    // the fill columns carry the fire column's flags; the registry answers by name
    let i = r.info("timer_sig_60s.fill_ms").expect("fill column");
    assert!(i.checked && i.known_at == KnownAt::Fire && i.family == "timers");
    assert!(!r.info("timer_sig_30s").expect("column").checked);
    assert_eq!(
        r.info("pre_flow15_kusd").expect("column").known_at,
        KnownAt::Signal
    );
    assert!(r.info("no_such_column").is_none());
}

fn bad_defs() -> Vec<ColDef> {
    vec![
        ColDef::value("bad_a", 1, KnownAt::Signal, "a"),
        ColDef::value("bad_b", 1, KnownAt::Signal, "b"),
    ]
}

/// Declares two value columns and writes one.
fn bad_compute(_c: &SigCtx, _sc: &mut Scratch, out: &mut FamOut) {
    out.put_v(1);
}

#[test]
#[should_panic(expected = "wrote 1 value and 0 fire columns")]
fn a_family_that_writes_fewer_columns_than_it_declares_stops_the_run() {
    let mut fams = FAMILIES.to_vec();
    fams.push(Family {
        name: "bad",
        defs: bad_defs,
        compute: bad_compute,
        needs_path: false,
    });
    let reg = Registry::new(&fams).expect("registry");
    let (sp, ent) = tape();
    let mut out = RowOut::default();
    compute_with(
        &reg,
        &sp,
        &si(ent),
        &cfg(),
        &BtcTab::default(),
        &mut Scratch::default(),
        &mut out,
    );
}

#[test]
fn the_registry_refuses_a_repeated_name_and_a_fill_suffix() {
    fn twin() -> Vec<ColDef> {
        vec![ColDef::value("pre_atr1m_bps", 1, KnownAt::Signal, "x")]
    }
    fn fill() -> Vec<ColDef> {
        vec![ColDef::fire("mine.fill_ms", "x")]
    }
    fn zz() -> Vec<ColDef> {
        vec![ColDef::value("zz", 1, KnownAt::Signal, "x")]
    }
    fn yy() -> Vec<ColDef> {
        vec![ColDef::value("yy", 1, KnownAt::Signal, "x")]
    }
    fn nop(_c: &SigCtx, _sc: &mut Scratch, _o: &mut FamOut) {}
    fn fam(name: &'static str, defs: fn() -> Vec<ColDef>) -> Family {
        Family {
            name,
            defs,
            compute: nop,
            needs_path: false,
        }
    }
    let mut fams = FAMILIES.to_vec();
    fams.push(fam("twin", twin));
    let e = refused(Registry::new(&fams));
    assert!(e.contains("already a column of family `refs`"), "{e}");
    let e = refused(Registry::new(&[fam("fill", fill)]));
    assert!(e.contains(".fill_ms"), "{e}");
    let e = refused(Registry::new(&[fam("a", zz), fam("a", yy)]));
    assert!(e.contains("registered twice"), "{e}");
}

fn demo_defs() -> Vec<ColDef> {
    vec![
        ColDef::value(
            "demo_gap_bps",
            100,
            KnownAt::Signal,
            "demo: the last close before the entry minute against the fill, bps of the fill; known at the signal",
        ),
        ColDef::fire("demo_late_90s", "demo: entry + 90 s"),
    ]
}

/// The whole of a new idea: one function.
fn demo_compute(c: &SigCtx, _sc: &mut Scratch, out: &mut FamOut) {
    out.put_v(if c.pre_ok {
        scaled((c.c14 - c.si.e8) as f64 / c.si.e8 as f64 * 1e4, 100.0)
    } else {
        UNK
    });
    out.put_f(Some(c.si.ent + 90_000));
}

#[test]
fn a_new_column_plugs_in_with_one_function_and_one_spec_key() {
    use crate::breakout::params::Params;
    use crate::breakout::xgrid::kernel::RuleTab;
    use crate::breakout::xgrid::spec::{parse_spec, Source};
    let mut fams = FAMILIES.to_vec();
    fams.push(Family {
        name: "demo",
        defs: demo_defs,
        compute: demo_compute,
        needs_path: false,
    });
    let reg = Registry::new(&fams).expect("registry");
    assert_eq!(reg.value_defs().len(), 13);
    assert_eq!(reg.fire_defs().len(), 116);
    let (sp, ent) = tape();
    let (mut a, mut b) = (RowOut::default(), RowOut::default());
    let mut sc = Scratch::default();
    compute(&sp, &si(ent), &cfg(), &BtcTab::default(), &mut sc, &mut a);
    compute_with(
        &reg,
        &sp,
        &si(ent),
        &cfg(),
        &BtcTab::default(),
        &mut sc,
        &mut b,
    );
    // the 127 old columns are the same bits with the extra family beside them, the new ones come last
    assert_eq!(&b.v[..12], &a.v[..]);
    assert_eq!(&b.f[..115], &a.f[..]);
    assert_eq!(b.v[12], 0);
    let t0 = D0 * DAY;
    assert_eq!(b.f[115].ms, ent + 90_000 - t0);
    // the first exit-side print after the order's latency: age 91 s, level 9
    assert_eq!(b.f[115].fill_ms, ent + 91_000 - t0);
    assert_eq!(b.f[115].fill_p, -(10_000_000_000 - 9_000_000));
    // a table's file with the new column, read back, is a rule the spec names by the column's own name
    let dir = std::env::temp_dir().join(format!("xcols_demo_{}", std::process::id()));
    let sigs: Vec<Sig> = (0..2)
        .map(|i| Sig {
            sig_ms: 500 + i,
            sym: 0,
            ..Default::default()
        })
        .collect();
    let syms = vec!["AAAUSDT".to_string()];
    let cols = reg.specs();
    let meta = XMeta {
        format: FORMAT.into(),
        rows: 2,
        window: "w".into(),
        rows_key: rows_key(&sigs, &syms),
        row_bytes: cols.iter().map(ColSpec::width).sum(),
        cols,
        ..Default::default()
    };
    write(&dir, &meta, &[b.clone(), b]).expect("write");
    let x = Xcols::read(&dir).expect("read");
    x.check_rows(&sigs, &syms).expect("rows");
    assert_eq!(x.known_at("demo_gap_bps"), Some(KnownAt::Signal));
    assert_eq!(
        x.origin("demo_late_90s"),
        Some(("native?".to_string(), false))
    );
    let names = RuleTab::from_xcols(&x).names;
    assert_eq!(names.len(), 116);
    assert_eq!(names.last().map(String::as_str), Some("demo_late_90s"));
    let axes = parse_spec("s = 3 4\nxr = none demo_late_90s").expect("spec");
    let src =
        Source::from_spec(&Params::base(), axes, -1, 5, &names, &[]).expect("the name resolves");
    assert_eq!(src.e_count(), 4);
    let bad = parse_spec("xr = demo_late_91s").expect("spec");
    let e = Source::from_spec(&Params::base(), bad, -1, 5, &names, &[]).err();
    assert!(e.is_some_and(|e| e.to_string().contains("not a fire column")));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn the_exit_fill_of_every_native_moment_is_reproduced_from_the_moment_alone() {
    // what an import does with a foreign moment: the engine's external exit, from the moment and the tape only — equal to the native column's, for every column that fires
    let (sp, ent) = tape();
    let (s, c) = (si(ent), cfg());
    let mut out = RowOut::default();
    compute(
        &sp,
        &s,
        &c,
        &BtcTab::default(),
        &mut Scratch::default(),
        &mut out,
    );
    let mut n = 0;
    for f in &out.f {
        if f.ms != i64::MAX {
            n += 1;
            assert_eq!(fire_fill(&sp, &s, &c, Some(f.ms + c.t0)), *f);
        }
    }
    assert!(n >= 30, "{n} columns fire on this tape");
    assert_eq!(fire_fill(&sp, &s, &c, None), NEVER);
}

fn part_meta(rows: usize, key: &str, cols: Vec<ColSpec>) -> XMeta {
    XMeta {
        format: FORMAT.into(),
        rows,
        window: "w".into(),
        rows_key: key.into(),
        row_bytes: cols.iter().map(ColSpec::width).sum(),
        cols,
        ..Default::default()
    }
}

fn i32_col(name: &str, scale: i64, k: Option<KnownAt>) -> ColSpec {
    ColSpec {
        name: name.into(),
        kind: "i32".into(),
        scale,
        note: String::new(),
        known_at: k,
        checked: false,
    }
}

#[test]
fn an_old_file_gets_its_classes_from_the_registry_and_the_refs_follow_n_ref_after_sig() {
    let dir = std::env::temp_dir().join(format!("xcols_old_{}", std::process::id()));
    let sigs: Vec<Sig> = vec![Sig::default(); 2];
    let syms = vec!["AAAUSDT".to_string()];
    let key = rows_key(&sigs, &syms);
    // a file as the producer wrote it before TK-1112: no known_at, no checked
    let mut cols = all_specs();
    for c in &mut cols {
        c.known_at = None;
        c.checked = false;
    }
    let mut m = part_meta(2, &key, cols);
    let ro = RowOut {
        v: vec![7; 12],
        f: vec![NEVER; 115],
    };
    write(&dir, &m, &[ro.clone(), ro.clone()]).expect("write");
    let x = Xcols::read(&dir).expect("read");
    assert!(x.registry_diff().is_empty());
    assert_eq!(x.known_at("pre_atr1m_bps"), Some(KnownAt::Signal));
    assert_eq!(x.known_at("age_lt_L_ms"), Some(KnownAt::Fire));
    assert_eq!(x.known_at("timer_sig_60s"), Some(KnownAt::Fire));
    let v = x.value("pre_flow15_kusd").expect("value column");
    assert_eq!((v.scale, v.v), (1, &[7, 7][..]));
    assert!(x.value("timer_sig_60s").is_none());
    assert_eq!(
        x.origin("timer_sig_60s"),
        Some(("timers".to_string(), true))
    );
    assert_eq!(
        x.origin("timer_sig_30s"),
        Some(("timers".to_string(), false))
    );
    // a signal whose reference minute ends after the signal makes the two references `Entry`
    m.n_ref_after_sig = 1;
    write(&dir, &m, &[ro.clone(), ro]).expect("write");
    let x = Xcols::read(&dir).expect("read");
    assert_eq!(x.known_at("pre_atr1m_bps"), Some(KnownAt::Entry));
    assert_eq!(x.known_at("age_lt_L_ms"), Some(KnownAt::Fire));
    // a column of another name is a different file
    let mut cols = all_specs();
    cols[0].name = "pre_atr1m_bps_x".into();
    let m2 = part_meta(2, &key, cols);
    let ro = RowOut {
        v: vec![7; 12],
        f: vec![NEVER; 115],
    };
    write(&dir, &m2, &[ro.clone(), ro]).expect("write");
    let x = Xcols::read(&dir).expect("read");
    assert!(!x.registry_diff().is_empty());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn imported_parts_merge_by_name_under_the_rows_key() {
    let dir = std::env::temp_dir().join(format!("xcols_parts_{}", std::process::id()));
    let sigs: Vec<Sig> = (0..2)
        .map(|i| Sig {
            sig_ms: 10 + i,
            ..Default::default()
        })
        .collect();
    let syms = vec!["AAAUSDT".to_string()];
    let key = rows_key(&sigs, &syms);
    let nat = RowOut {
        v: vec![1; 12],
        f: vec![NEVER; 115],
    };
    write(&dir, &part_meta(2, &key, all_specs()), &[nat.clone(), nat]).expect("native");
    // an imported part: one value column and one fire column with its fills
    let mut cols = vec![i32_col("my_val", 1000, Some(KnownAt::Signal))];
    for (n, k) in [
        ("my_fire", "fire_ms"),
        ("my_fire.fill_ms", "fill_ms"),
        ("my_fire.fill_p", "fill_p"),
    ] {
        cols.push(ColSpec {
            name: n.into(),
            kind: k.into(),
            scale: 1,
            note: String::new(),
            known_at: Some(KnownAt::Fire),
            checked: false,
        });
    }
    let rows: Vec<RowOut> = (0..2)
        .map(|r| RowOut {
            v: vec![100 + r],
            f: vec![Fire {
                ms: 5 + i64::from(r),
                fill_ms: 9,
                fill_p: -3,
            }],
        })
        .collect();
    write_part(&dir, "xcols.mine", &part_meta(2, &key, cols.clone()), &rows).expect("part");
    let x = Xcols::read(&dir).expect("read");
    x.check_rows(&sigs, &syms)
        .expect("both parts match the table");
    assert_eq!(x.parts.len(), 2);
    assert_eq!(x.cols.len(), 12 + 3 * 115 + 4);
    assert_eq!(x.col_i32("my_val"), Some(&[100, 101][..]));
    assert_eq!(x.fire_cols().len(), 116);
    assert_eq!(x.fire_cols().last(), Some(&"my_fire"));
    let f = x.fire("my_fire").expect("fire by name");
    assert_eq!(
        (f.ms, f.fill_ms, f.fill_p),
        (&[5, 6][..], &[9, 9][..], &[-3, -3][..])
    );
    assert_eq!(
        x.origin("my_fire"),
        Some(("import:mine".to_string(), false))
    );
    assert_eq!(x.known_at("my_val"), Some(KnownAt::Signal));
    // the rule table the evaluator reads carries the imported column as the value of `xr`
    assert_eq!(
        crate::breakout::xgrid::kernel::RuleTab::from_xcols(&x)
            .names
            .len(),
        116
    );
    // another table's rows: every part is checked
    let mut other = sigs.clone();
    other[0].sig_ms += 1;
    assert!(x.check_rows(&other, &syms).is_err());
    let bad = part_meta(2, "0000000000000000", cols.clone());
    write_part(&dir, "xcols.mine", &bad, &rows).expect("part");
    assert!(Xcols::read(&dir)
        .expect("read")
        .check_rows(&sigs, &syms)
        .is_err());
    // a name in two files is refused at read
    let mut dup = cols;
    dup[0].name = "pre_atr1m_bps".into();
    write_part(&dir, "xcols.mine", &part_meta(2, &key, dup), &rows).expect("part");
    let e = refused(Xcols::read(&dir));
    assert!(
        e.contains("pre_atr1m_bps") && e.contains("xcols.mine"),
        "{e}"
    );
    // a part of another row count is refused
    let one = RowOut {
        v: vec![5],
        f: Vec::new(),
    };
    write_part(
        &dir,
        "xcols.mine",
        &part_meta(1, &key, vec![i32_col("my_val", 1, None)]),
        &[one],
    )
    .expect("part");
    assert!(Xcols::read(&dir).is_err());
    let _ = fs::remove_dir_all(&dir);
}

/// TK-1115 part LS: the row cache's payload of a native-columns row reads back as the same row and flags; a payload of another shape is none.
#[test]
fn a_row_cache_payload_of_the_native_columns_round_trips() {
    let (nv, nf) = (value_specs().len(), fire_names().len());
    let ro = RowOut {
        v: (0..nv as i32).map(|k| k * 7 - 3).collect(),
        f: (0..nf as i64)
            .map(|k| Fire {
                ms: k * 1000,
                fill_ms: k * 1000 + 5,
                fill_p: -k,
            })
            .collect(),
    };
    let res: RowRes = (ro, true, false, true);
    let b = encode_cols(&res);
    let back = decode_cols(&b, nv, nf).expect("same shape");
    assert_eq!(encode_cols(&back), b);
    assert_eq!((back.1, back.2, back.3), (true, false, true));
    assert_eq!(back.0.v, res.0.v);
    assert_eq!(back.0.f.len(), nf);
    assert!(decode_cols(&b[1..], nv, nf).is_none() && decode_cols(&b, nv + 1, nf).is_none());
    // an unbuilt row (`UNK` values, `NEVER` fires) is a row like another
    let un = (
        RowOut {
            v: vec![UNK; nv],
            f: vec![NEVER; nf],
        },
        false,
        false,
        false,
    );
    assert_eq!(
        encode_cols(&decode_cols(&encode_cols(&un), nv, nf).unwrap()),
        encode_cols(&un)
    );
}

// TK-1125: the second reader of a `.tk` file (`read_day_into`) against `read_day_file` — the same prints, the same refusals.

/// A `.tk` file of the store's layout (header, price stream, quantity stream) from raw streams: the header fields the two readers read.
fn tk_file(n: u32, qty_dec: u32, step: u64, raw: &[u8], qraw: &[u8]) -> Vec<u8> {
    let a = zstd::bulk::compress(raw, 3).expect("zstd");
    let q = zstd::bulk::compress(qraw, 3).expect("zstd");
    let mut h = vec![0u8; HEAD_LEN];
    let mut put = |o: usize, x: &[u8]| h[o..o + x.len()].copy_from_slice(x);
    put(0, b"TK42");
    put(4, &store::STORE_VERSION.to_le_bytes());
    put(28, &n.to_le_bytes());
    put(64, &(raw.len() as u32).to_le_bytes());
    put(68, &(a.len() as u32).to_le_bytes());
    put(76, &qty_dec.to_le_bytes());
    put(80, &step.to_le_bytes());
    put(88, &(qraw.len() as u32).to_le_bytes());
    put(92, &(q.len() as u32).to_le_bytes());
    h.extend_from_slice(&a);
    h.extend_from_slice(&q);
    h
}

fn varint(out: &mut Vec<u8>, mut v: u64) {
    while v >= 0x80 {
        out.push((v as u8 & 0x7f) | 0x80);
        v >>= 7;
    }
    out.push(v as u8);
}

/// `n` prints with price moves and gaps of one, two and more varint bytes: the two raw streams.
fn streams(n: u32) -> (Vec<u8>, Vec<u8>) {
    let ticks: Vec<crate::breakout::tick::Tick> = (0..n)
        .map(|k| {
            let px = 5_000_000_000 + i64::from(k % 11) * 37 - i64::from(k % 7) * 1_000_003;
            let off = k * 40 + (k % 5) * 3 + if k > n / 2 { 3_000_000 } else { 0 };
            crate::breakout::tick::Tick::new(px, off, k % 3 == 0)
        })
        .collect();
    let raw = store::encode(&ticks).expect("in order");
    let mut qraw = Vec::new();
    for k in 0..u64::from(n) {
        varint(&mut qraw, 1 + (k * k) % 100_003);
    }
    (raw, qraw)
}

/// Both readers on one file, the second one into the reused `buf` and `out`, with and without the notionals; `true` when the file was read.
fn same_as_read_day_file(path: &Path, day: i64, buf: &mut DayBuf, out: &mut Day) -> bool {
    let old = read_day_file(path, day);
    for want_v in [true, false] {
        let new = read_day_into(path, day, want_v, buf, out);
        assert_eq!(new.is_some(), old.is_some(), "{}", path.display());
        if let Some(a) = &old {
            assert!(
                a.t == out.t && a.p == out.p && a.bm == out.bm,
                "{}",
                path.display()
            );
            if want_v {
                let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
                assert!(bits(&a.v) == bits(&out.v), "v of {}", path.display());
            } else {
                assert!(out.v.is_empty());
            }
        }
    }
    old.is_some()
}

fn empty_day() -> Day {
    Day {
        t: Vec::new(),
        p: Vec::new(),
        v: Vec::new(),
        bm: Vec::new(),
    }
}

#[test]
fn the_lean_reader_equals_read_day_file_on_good_truncated_and_corrupted_files() {
    let dir = tempfile::tempdir().expect("tmp");
    let path = dir.path().join("X.tk");
    let (mut buf, mut out) = (DayBuf::default(), empty_day());
    let mut read = |b: &[u8]| {
        std::fs::write(&path, b).expect("write");
        same_as_read_day_file(&path, D0, &mut buf, &mut out)
    };
    // a long day, then a shorter one into the same vectors, then an empty one
    for n in [5_000, 300, 1, 0] {
        let (raw, qraw) = streams(n);
        assert!(read(&tk_file(n, 3, 10, &raw, &qraw)), "{n}");
    }
    let (n, (raw, qraw)) = (300, streams(300));
    let good = tk_file(n, 3, 10, &raw, &qraw);
    for len in 0..good.len() {
        assert!(!read(&good[..len]), "cut to {len}");
    }
    // every byte flipped; the high bytes of the counts and lengths are left alone (the old reader allocates what they say)
    for i in 0..good.len() {
        if [28, 64, 88].iter().any(|&o| i == o + 2 || i == o + 3) {
            continue;
        }
        for mask in [0x01, 0x80] {
            let mut b = good.clone();
            b[i] ^= mask;
            read(&b);
        }
    }
    // broken streams inside a sound file: cut, extended, a wrong count, a day overrun, a quantity overflow
    let mut long = raw.clone();
    long.push(0);
    let mut qlong = qraw.clone();
    qlong.push(1);
    let mut late = raw[..16].to_vec();
    varint(&mut late, 0);
    varint(&mut late, (DAY as u64) << 1);
    let bad: [Vec<u8>; 9] = [
        tk_file(n, 3, 10, &raw[..raw.len() - 1], &qraw),
        tk_file(n, 3, 10, &raw[..10], &qraw),
        tk_file(n, 3, 10, &long, &qraw),
        tk_file(n, 3, 10, &raw, &qraw[..qraw.len() - 1]),
        tk_file(n, 3, 10, &raw, &qlong),
        tk_file(n + 1, 3, 10, &raw, &qraw),
        tk_file(1, 3, 10, &late, &[1]),
        tk_file(n, 3, u64::MAX / 2, &raw, &qraw),
        tk_file(n, 19, 10, &raw, &qraw),
    ];
    for (k, b) in bad.iter().enumerate() {
        assert!(!read(b), "case {k}");
    }
    assert!(!same_as_read_day_file(
        &dir.path().join("none.tk"),
        D0,
        &mut buf,
        &mut out
    ));
}

/// A tape that was first read without the notionals decodes the day again for them; dropped days' vectors are decoded into again.
#[test]
fn a_tape_gives_the_same_prints_and_notionals_in_any_order_of_calls() {
    use crate::wickwalk::tape::{CoinTape, DAY0};
    let dir = tempfile::tempdir().expect("tmp");
    std::fs::create_dir(dir.path().join("X")).expect("dir");
    let mut want = Vec::new();
    for k in 0..9i64 {
        let n = 200 + 50 * (9 - k as u32);
        let (raw, qraw) = streams(n);
        let p = dir
            .path()
            .join("X")
            .join(format!("X-{}.tk", date_of_day(DAY0 + k)));
        std::fs::write(&p, tk_file(n, 3, 10, &raw, &qraw)).expect("write");
        want.push(read_day_file(&p, DAY0 + k).expect("day"));
    }
    let mut tape = CoinTape::new(dir.path(), "X");
    let span = |k: i64| ((DAY0 + k) * DAY, (DAY0 + k + 1) * DAY);
    for (k, usd) in [
        (0, false),
        (0, true),
        (1, false),
        (6, false),
        (0, false),
        (8, true),
        (2, true),
        (7, false),
    ] {
        let (a, b) = span(k);
        let d = &want[k as usize];
        if usd {
            let (s, v, bm) = tape.slice_usd_bm(a, b, a);
            assert!(
                s.ok && s.t == d.t && s.pe8 == d.p && v == d.v && bm == d.bm,
                "{k}"
            );
        } else {
            let s = tape.slice(a, b, a);
            assert!(s.ok && s.t == d.t && s.pe8 == d.p, "{k}");
        }
    }
}

/// The proof over the real store (srv only, by hand: `cargo test --release the_lean_reader_on_the_store -- --ignored --nocapture`): every coin-day the run windows of the tune blocks Oct - Dec 2026 touch.
#[test]
#[ignore = "reads the tick store of srv"]
fn the_lean_reader_on_the_store() {
    let mut days = std::collections::BTreeSet::new();
    for block in ["2026-10", "2026-11", "2026-12"] {
        let f = format!("/data/tk1125/retune-v3/ctx/one/{block}/windows.tsv");
        for line in std::fs::read_to_string(&f)
            .expect("windows.tsv")
            .lines()
            .skip(1)
        {
            let c: Vec<&str> = line.split('\t').collect();
            let (a, b): (i64, i64) = (c[2].parse().expect("D"), c[3].parse().expect("wend"));
            for d in a.div_euclid(DAY) - 1..=b.div_euclid(DAY) + 1 {
                days.insert((c[1].to_string(), d));
            }
        }
    }
    let (mut buf, mut out) = (DayBuf::default(), empty_day());
    let (mut read, mut refused, mut absent) = (0, 0, 0);
    for (sym, d) in &days {
        let p = PathBuf::from(crate::wickwalk::tape::ROOT)
            .join(sym)
            .join(format!("{sym}-{}.tk", date_of_day(*d)));
        if !p.exists() {
            absent += 1;
        } else if same_as_read_day_file(&p, *d, &mut buf, &mut out) {
            read += 1;
        } else {
            refused += 1;
        }
    }
    println!(
        "test coin-days {}: equal {read}, refused by both {refused}, no file {absent}",
        days.len()
    );
    assert!(read > 800);
}
