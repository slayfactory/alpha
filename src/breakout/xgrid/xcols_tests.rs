//! TK-1108 part C: the rule columns on a synthetic tape (hand-computed expectations), the file round trip, the BTC bounce rule, the date helper.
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
