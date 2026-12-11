//! TK-929 (PS-1200): far-part drawdown remedies on top of the TK-865 far split — `fpl = 2` (the far split only on lot 2), `fzb` / `fzbl` (the far part's stop
//! to the entry / the take-1 price after X NATR), `fzy` (the far part exits on an alt-index bounce), `fzm` (the far split only after a pre-entry alt fall).
//! Short: entry 100, NATR 0,5 %, ladder 2 × 25 % of the lot at 99,5 / 99,0, stop 2,5 %; the alt series is one synthetic series per test process.

use super::*;
use crate::breakout::data::t0_ms;
use crate::breakout::fingerprint::exit_text;
use crate::breakout::params::{parse_variant, ExitCfg};
use crate::breakout::tick::alt::{alt24_before, bounce_due, install, AltSeries};
use crate::breakout::tick::{sim_fill_mem, LevelCtx, Units};

const D: usize = 3;
const N: i64 = 1_000_000_000;
const E0: u32 = 1_000;

fn entry_ms() -> i64 {
    D as i64 * DAY_MS + i64::from(E0)
}

/// The entry minute (absolute): the alt series starts 10 minutes before it; the index is flat, falls 5 % at minute +1, bounces +2,5 % (log) at minute +3;
/// alt24 = −2 % everywhere.
fn alt_on() {
    let me = (t0_ms() + entry_ms()).div_euclid(60_000);
    let n = 100;
    let mut idx = vec![0i64; n];
    for (k, v) in idx.iter_mut().enumerate() {
        if k >= 11 {
            *v = -50_000_000;
        }
        if k >= 13 {
            *v = -25_000_000;
        }
    }
    let _ = install(AltSeries {
        m0: me - 10,
        idx,
        a24: vec![-2_000; n],
    });
}

fn ex_far() -> ExitCfg {
    let mut ex = ex_test();
    ex.be_mode = 1;
    ex.s_pm = 2500;
    ex.lat_ms = 0;
    ex
}

fn ex_h10() -> ExitCfg {
    let mut ex = ex_far();
    ex.fp_pct = 50;
    ex.fz_m = 10_000;
    ex.fza_m = -1;
    ex.fzf_pm = -1;
    ex
}

fn lc(lot2: bool) -> LevelCtx {
    LevelCtx {
        lp: -px(98.0),
        far: -px(98.0),
        rng: None,
        vol: -1,
        volz: -1,
        nxt: 0,
        rp_from: None,
        pre: None,
        tk_ext: None,
        ext24: 0,
        l2s_ms: None,
        s1_end: None,
        sk: Default::default(),
        ps: 0,
        lv: [0; 8],
        lv_n: 0,
        rm_tk: 0,
        lot2,
        xd_ms: None,
        xbe_ms: None,
    }
}

fn run(ticks: &[(u32, f64)], ex: &ExitCfg, lot2: bool) -> TickOut {
    let v: Vec<Tick> = ticks
        .iter()
        .map(|&(off, p)| Tick::new(px(p), off, false))
        .collect();
    let mut m = HashMap::new();
    m.insert(("TEST".to_string(), D), Arc::new(v));
    let src = MemSrc(m);
    sim_fill_mem(
        &src,
        "TEST",
        entry_ms(),
        -px(100.0),
        Side::Short,
        Units::from(NATR),
        ex,
        lc(lot2),
        N,
        0,
        None,
    )
}

fn exits(o: &TickOut) -> Vec<(i64, i64, i64)> {
    o.legs
        .iter()
        .filter(|l| !l.maker)
        .map(|l| (l.ms - D as i64 * DAY_MS, l.px, l.u))
        .collect()
}

#[test]
fn fpl2_puts_the_far_part_on_lot_2_only() {
    let ticks = [(2_000, 98.9), (3_000, 102.6)];
    let base = run(&ticks, &ex_far(), false);
    let h10 = run(&ticks, &ex_h10(), false);
    let mut ex = ex_h10();
    ex.fpl = 2;
    let lot1 = run(&ticks, &ex, false);
    let lot2 = run(&ticks, &ex, true);
    assert_eq!(
        (lot1.legs.clone(), lot1.kind, lot1.exit_ms, lot1.takes),
        (base.legs.clone(), base.kind, base.exit_ms, base.takes),
        "lot 1 = the base lot"
    );
    assert_eq!(
        (lot2.legs.clone(), lot2.kind, lot2.exit_ms, lot2.takes),
        (h10.legs.clone(), h10.kind, h10.exit_ms, h10.takes),
        "lot 2 = the H10 lot"
    );
}

#[test]
fn fzb_moves_the_far_stop_to_the_entry_after_x_natr() {
    // 98,4 = 3,2 NATR in favour: both main takes; then 100,1 — the far part at the entry stop (100) leaves; the main remainder rides to 102,6
    let ticks = [(2_000, 98.4), (3_000, 100.1), (4_000, 102.6)];
    let plain = run(&ticks, &ex_h10(), false);
    assert_eq!(
        exits(&plain),
        vec![(4_000, px(102.6), N / 2)],
        "without fzb the far part rides to the stop"
    );
    let mut ex = ex_h10();
    ex.fzb_m = 3_000;
    let be = run(&ticks, &ex, false);
    assert_eq!(exits(&be), vec![(3_000, px(100.1), N / 2)]);
    assert_eq!(
        be.kind,
        ExitKind::BreakEven,
        "the main part closed by takes, the far part at breakeven: not a stop"
    );
    // not reached: 98,6 = 2,8 NATR — no move
    let short = run(&[(2_000, 98.6), (3_000, 100.1), (4_000, 102.6)], &ex, false);
    assert_eq!(exits(&short), vec![(4_000, px(102.6), N / 2)]);
    // fzbl = 1 NATR: the stop at 99,5 (the take-1 price) — 99,6 closes the far part
    ex.fzbl_m = 1_000;
    let t1 = run(&[(2_000, 98.4), (3_000, 99.6), (4_000, 102.6)], &ex, false);
    assert_eq!(exits(&t1), vec![(3_000, px(99.6), N / 2)]);
}

#[test]
fn fzy_exits_the_far_part_on_the_alt_bounce_minute_close() {
    alt_on();
    // the bounce is seen at the close of entry minute + 3 = 240 000 ms of the day (+ 1 000 entry offset is inside minute 0)
    assert_eq!(
        bounce_due(entry_ms(), 2_000, i64::MAX / 4),
        D as i64 * DAY_MS + 240_000
    );
    assert_eq!(
        bounce_due(entry_ms(), 3_000, i64::MAX / 4),
        i64::MAX,
        "2,5 % < 3 %"
    );
    let ticks = [
        (2_000, 99.4),
        (239_000, 99.7),
        (241_000, 99.8),
        (300_000, 102.6),
    ];
    let mut ex = ex_h10();
    ex.fzy_pm = 2_000;
    let out = run(&ticks, &ex, false);
    assert_eq!(
        exits(&out),
        vec![(241_000, px(99.8), N / 2), (300_000, px(102.6), N / 4)]
    );
    ex.fzy_pm = 3_000;
    let none = run(&ticks, &ex, false);
    assert_eq!(
        exits(&none),
        vec![(300_000, px(102.6), N / 4), (300_000, px(102.6), N / 2)]
    );
}

#[test]
fn fzm_keeps_the_far_part_only_after_a_pre_entry_alt_fall() {
    alt_on();
    assert_eq!(alt24_before(entry_ms()), Some(-2_000));
    let ticks = [(2_000, 98.9), (3_000, 102.6)];
    let base = run(&ticks, &ex_far(), false);
    let h10 = run(&ticks, &ex_h10(), false);
    let mut ex = ex_h10();
    ex.fzm_pm = -1_000; // −1 %: the alt fell 2 % — far on
    assert_eq!(run(&ticks, &ex, false).legs, h10.legs);
    ex.fzm_pm = -3_000; // −3 %: not enough — the base lot
    assert_eq!(run(&ticks, &ex, false).legs, base.legs);
}

#[test]
fn keys_parse_validate_and_fingerprint_only_when_on() {
    let (_, p) = parse_variant(
        "x ew=5 q=50 fp=50 fz=10000 fza=-1 fzf=-1 fzt=1440 fpl=2 fzb=3000 fzbl=1000 fzy=1 fzm=-0.001",
    )
    .expect("parse");
    assert_eq!(
        (
            p.exit.fpl,
            p.exit.fzb_m,
            p.exit.fzbl_m,
            p.exit.fzy_pm,
            p.exit.fzm_pm
        ),
        (2, 3000, 1000, 1000, -1)
    );
    let d = exit_text(&p.exit);
    for f in [
        "fpl: 2",
        "fzb_m: 3000",
        "fzbl_m: 1000",
        "fzy_pm: 1000",
        "fzm_pm: -1",
    ] {
        assert!(d.contains(f), "{f}");
    }
    let (_, h) = parse_variant("x ew=5 q=50 fp=50 fz=10000 fza=-1 fzf=-1 fzt=1440").expect("parse");
    let dh = exit_text(&h.exit);
    for f in ["fpl", "fzb_m", "fzbl_m", "fzy_pm", "fzm_pm"] {
        assert!(!dh.contains(f), "H10 fingerprint unchanged: {f}");
    }
    for bad in [
        "x ew=5 fpl=2",
        "x ew=5 q=50 fp=50 fpl=1",
        "x ew=5 q=50 fp=50 fzb=3000 fzbl=3000",
        "x ew=5 q=50 fp=50 fzm=1",
        "x ew=5 q=50 fp=50 fzy=-1",
    ] {
        assert!(parse_variant(bad).is_err(), "{bad}");
    }
}
