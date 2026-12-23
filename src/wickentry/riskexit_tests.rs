//! TK-1125, the exits tied to the risk (`riskexit.rs`): hand tapes, each built so that the rule it names decides the outcome.

use super::blow::{BlowCfg, BLOW_RUNG, BLOW_RUNG2};
use super::engine::{gen_blow, Fill, Ledger, LotPart, Params};
use super::fillcap::FillView;
use super::macd::{MacdCfg, MacdMode, Shape, HOW_MACD, RULE_P};
use super::riskexit::{
    walk, Carried, RrCfg, RrForm, RrLot, HOW_RR_AFTER, HOW_RR_MIN, HOW_RR_MOVED, HOW_RR_TGT,
    HOW_RR_THRU, HOW_RR_WEAK,
};
use super::walk::{Exit, StopCfg, StopRef, HOW_STOP, MK, TK};

const LAT: i64 = 4;
const W0: i64 = 1_790_000_000_000;
/// The risk of the hand tapes: an entry at 100, the stop at 99 (a short: 101).
const R: f64 = 0.01;

struct Tape {
    d: super::tests::ScanData,
}

impl Tape {
    /// Prints `(ms from the grid's start, price)`.
    fn new(prints: &[(i64, f64)]) -> Tape {
        let t: Vec<i64> = prints.iter().map(|x| W0 + x.0).collect();
        let p: Vec<f64> = prints.iter().map(|x| x.1).collect();
        let ns = usize::try_from((t[t.len() - 1] - W0) / 1000 + 3).unwrap_or(0);
        let sa = super::grid::second_arrays(&t, &p, W0, LAT, ns);
        let gy = (0..ns)
            .map(|s| {
                let k = t.partition_point(|&v| v < W0 + LAT + 1000 * i64::try_from(s).unwrap_or(0));
                k.checked_sub(1).map_or(f64::NAN, |k| p[k])
            })
            .collect();
        Tape {
            d: super::tests::ScanData {
                t,
                p,
                w0: W0,
                sa,
                gy,
                gc: vec![101.0; ns],
                gs: vec![1.0; ns],
                low: vec![101.0; ns],
                high: vec![101.0; ns],
                v: vec![1.0; ns],
                act: vec![true; ns],
                r10: vec![1.0; ns],
                r60: vec![1.0; ns],
            },
        }
    }

    /// The exit of a lot filled at print `ie` at its price, side `sd`, stop `R` from it.
    fn exit(&self, ie: usize, sd: f64, macd: MacdCfg) -> (Exit, Shape) {
        let d = &self.d;
        let nact = super::scan::next_armed(&d.act);
        let sc = super::tests::scan_of(d, &d.act, &nact, (0.0, 0.0), None);
        let prm = params(d, macd);
        let lot = RrLot {
            r: R,
            carried: Carried::default(),
        };
        let entry = d.p[ie];
        let stop = entry * (1.0 - sd * R);
        walk(&sc, &prm, None, &lot, ie, entry, sd, stop, d.t[ie], None).expect("walked")
    }

    fn at(&self, ms: i64) -> i64 {
        W0 + ms
    }

    fn when(&self, x: &Exit) -> i64 {
        self.d.t[x.kx] - W0
    }
}

fn params<'a>(d: &'a super::tests::ScanData, macd: MacdCfg) -> Params<'a> {
    Params {
        share_min: 0.0,
        r10: &d.r10,
        r60: &d.r60,
        cap_n: 0,
        cap_mode: 1,
        reentry: false,
        lad: &[],
        macd,
    }
}

fn macd(form: RrForm, k: f64) -> MacdCfg {
    MacdCfg {
        mode: MacdMode::Only,
        rule: RULE_P,
        fast: 2,
        slow: 4,
        sig: 2,
        rr: RrCfg {
            form,
            k,
            ..RrCfg::OFF
        },
        ..MacdCfg::OFF
    }
}

/// The tape of a long (`sd` 1) or its mirror for a short, about 100.
fn mirrored(sd: f64, prints: &[(i64, f64)]) -> Tape {
    let v: Vec<(i64, f64)> = prints
        .iter()
        .map(|&(t, p)| (t, if sd > 0.0 { p } else { 200.0 - p }))
        .collect();
    Tape::new(&v)
}

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-6, "{a} != {b}");
}

#[test]
fn a_resting_target_needs_a_print_beyond_it_and_the_first_of_the_two_levels_wins() {
    for sd in [1.0, -1.0] {
        let m = |p: f64| if sd > 0.0 { p } else { 200.0 - p };
        // 102.00 touches the target and fills nothing; 102.01 fills it; the stop's print comes later in the same second
        let s = mirrored(
            sd,
            &[(1000, 100.0), (1100, 102.0), (1200, 102.01), (1300, 99.0)],
        );
        let (x, _) = s.exit(0, sd, macd(RrForm::Target, 2.0));
        assert_eq!((s.when(&x), x.how), (1200, HOW_RR_TGT), "{sd}");
        close(x.xp, m(102.0));
        close(x.net, sd * (m(102.0) - 100.0) * 100.0 - 2.0 * MK);
        // the stop first
        let s = mirrored(sd, &[(1000, 100.0), (1100, 99.0), (1200, 103.0)]);
        let (x, sh) = s.exit(0, sd, macd(RrForm::Target, 2.0));
        assert_eq!((s.when(&x), x.how), (1100, HOW_STOP), "{sd}");
        close(x.xp, m(99.0));
        close(x.net, -100.0 - MK - TK);
        close(sh.stop_gap_ms, 0.0);
    }
}

#[test]
fn the_target_is_in_the_book_50_ms_after_the_fill() {
    // beyond the target before the order arrives and back: it rests and fills later
    let s = Tape::new(&[(1000, 100.0), (1020, 102.5), (1040, 101.0), (2000, 102.5)]);
    let (x, _) = s.exit(0, 1.0, macd(RrForm::Target, 2.0));
    assert_eq!((s.when(&x), x.how), (2000, HOW_RR_TGT));
    close(x.xp, 102.0);
    // still beyond when it arrives: a taker at the first print of the book's time
    let s = Tape::new(&[(1000, 100.0), (1040, 102.5), (1060, 101.0), (2000, 102.5)]);
    let (x, _) = s.exit(0, 1.0, macd(RrForm::Target, 2.0));
    assert_eq!((s.when(&x), x.how), (1060, HOW_RR_THRU));
    close(x.xp, 101.0);
}

/// Flat at 100 for four bars, the fill at 1 000 ms, two rising bars that arm rule P, then `after`.
fn armed(after: &[(i64, f64)]) -> Tape {
    let mut v = vec![
        (100, 100.0),
        (350, 100.0),
        (600, 100.0),
        (850, 100.0),
        (1000, 100.0),
        (1300, 100.2),
        (1550, 100.9),
    ];
    v.extend_from_slice(after);
    Tape::new(&v)
}

#[test]
fn a_break_in_minus_leaves_and_a_break_in_plus_is_held() {
    // the bar that breaks closes at 99.5: the market order at the first print after the bar's end
    let s = armed(&[(1800, 99.5), (2100, 99.4), (2200, 98.0)]);
    let (x, sh) = s.exit(4, 1.0, macd(RrForm::Minus, 2.0));
    assert_eq!((s.when(&x), x.how), (2100, HOW_RR_MIN));
    assert_eq!(sh.t_sig, s.at(2000));
    close(x.xp, 99.4);
    // `t` reads no break at all
    let (x, _) = s.exit(4, 1.0, macd(RrForm::Target, 2.0));
    assert_eq!((s.when(&x), x.how), (2200, HOW_STOP));
    // the same break with the close at 100.3, in plus: held to the stop
    let s = armed(&[(1800, 100.3), (2100, 100.3), (2200, 98.0)]);
    let (x, _) = s.exit(4, 1.0, macd(RrForm::Minus, 2.0));
    assert_eq!((s.when(&x), x.how), (2200, HOW_STOP));
}

#[test]
fn after_the_touch_the_break_takes_the_position_out_and_the_stop_is_at_breakeven() {
    // 100.9 touches + 0.5 R; the next break, in plus, leaves
    let s = armed(&[(1800, 100.3), (2100, 100.3), (2200, 98.0)]);
    let (x, _) = s.exit(4, 1.0, macd(RrForm::Run, 0.5));
    assert_eq!((s.when(&x), x.how), (2100, HOW_RR_AFTER));
    // the price back at the entry before any break: the moved stop, not the first one
    let s = armed(&[(1700, 100.0), (2100, 100.3)]);
    let (x, _) = s.exit(4, 1.0, macd(RrForm::Run, 0.5));
    assert_eq!((s.when(&x), x.how), (1700, HOW_RR_MOVED));
    // `h`: half at + 0.5 R by the resting order, the rest by the same rule
    let s = armed(&[(1800, 100.3), (2100, 100.3), (2200, 98.0)]);
    let (x, _) = s.exit(4, 1.0, macd(RrForm::Half, 0.5));
    assert_eq!((s.when(&x), x.how), (2100, HOW_RR_AFTER));
    close(x.xp, 0.5 * 100.5 + 0.5 * 100.3);
    close(x.net, 0.5 * (50.0 - 2.0 * MK) + 0.5 * (30.0 - MK - TK));
}

#[test]
fn the_weak_bars_in_a_row_leave_a_position_in_minus() {
    let v = [
        (100, 100.0),
        (350, 100.0),
        (600, 100.0),
        (850, 100.0),
        (1000, 100.0),
        (1300, 99.9),
        (1550, 99.6),
        (1800, 99.6),
        (2100, 99.6),
        (2400, 98.0),
    ];
    let s = Tape::new(&v);
    let mut m = macd(RrForm::Led, 0.0);
    m.rr.weak = 2;
    let (x, _) = s.exit(4, 1.0, m);
    assert_eq!((s.when(&x), x.how), (1800, HOW_RR_WEAK));
    m.rr.weak = 0;
    let (x, _) = s.exit(4, 1.0, m);
    assert_eq!((s.when(&x), x.how), (2400, HOW_STOP));
}

#[test]
fn a_step_moves_the_stop_up_after_50_ms_and_never_back() {
    for sd in [1.0, -1.0] {
        let led = macd(RrForm::Led, 0.0);
        // + 1 R: the stop to the average, live at 1 060
        let s = mirrored(
            sd,
            &[(1000, 100.0), (1010, 101.0), (1080, 99.6), (1090, 99.0)],
        );
        let (x, _) = s.exit(0, sd, led);
        assert_eq!((s.when(&x), x.how), (1080, HOW_RR_MOVED), "{sd}");
        // the step and the old side of it inside the 50 ms: the old stop still stands
        let s = mirrored(
            sd,
            &[
                (1000, 100.0),
                (1010, 101.0),
                (1030, 99.6),
                (1050, 99.7),
                (1070, 99.7),
            ],
        );
        let (x, _) = s.exit(0, sd, led);
        assert_eq!((s.when(&x), x.how), (1070, HOW_RR_MOVED), "{sd}");
        // + 2 R: the stop to + 1 R; a later pass through + 0.5 R does not take it back
        let s = mirrored(
            sd,
            &[
                (1000, 100.0),
                (1010, 102.0),
                (1080, 101.2),
                (1100, 100.6),
                (1120, 100.0),
            ],
        );
        let (x, _) = s.exit(0, sd, led);
        assert_eq!((s.when(&x), x.how), (1100, HOW_RR_MOVED), "{sd}");
    }
}

#[test]
fn the_half_leaves_at_one_r_and_the_rest_at_the_moved_stop() {
    let mut m = macd(RrForm::Led, 0.0);
    m.rr.part = 0.5;
    let s = Tape::new(&[(1000, 100.0), (1060, 101.0), (1100, 101.01), (1200, 99.5)]);
    let (x, _) = s.exit(0, 1.0, m);
    assert_eq!((s.when(&x), x.how), (1200, HOW_RR_MOVED));
    close(x.xp, 0.5 * 101.0 + 0.5 * 99.5);
    close(x.net, 0.5 * (100.0 - 2.0 * MK) + 0.5 * (-50.0 - MK - TK));
}

#[test]
fn a_new_lot_moves_the_average_the_stop_and_the_target_and_the_size_comes_from_the_risk() {
    // the blow order at 94 (the extreme of a fall from 100), a second 4 % below it: alone the first lot's target is 98.70, with the second the average is 92.08 and the target 96.69
    let t = Tape::new(&[
        (700, 100.0),
        (2_000, 95.0),
        (2_100, 94.0),
        (2_299, 94.5),
        (2_400, 93.9),
        (2_600, 91.0),
        (2_700, 90.2),
        (3_000, 93.0),
        (4_000, 96.8),
    ]);
    let d = &t.d;
    let nact = super::scan::next_armed(&d.act);
    let sc = super::tests::scan_of(d, &d.act, &nact, (0.0, 0.0), None);
    let c = BlowCfg {
        x: 0.04,
        second: 0.04,
        ..BlowCfg::OFF
    };
    let run = |rq: f64| {
        let prm = params(
            d,
            MacdCfg {
                stop: StopCfg {
                    x: 0.05,
                    refr: StopRef::Average,
                    grace_ms: 0,
                    restart: true,
                },
                rr: RrCfg {
                    form: RrForm::Target,
                    k: 1.0,
                    rq,
                    ..RrCfg::OFF
                },
                ..MacdCfg::OFF
            },
        );
        let (mut led, mut out) = (Ledger::new(), Vec::<Fill>::new());
        let mut dr = super::drops::Drops::default();
        gen_blow(
            &sc,
            0,
            d.t.len(),
            &prm,
            &c,
            &|_| true,
            &mut led,
            &mut out,
            None,
            &mut dr,
        );
        out
    };
    let out = run(0.0);
    let got: Vec<(usize, i64, u8)> = out.iter().map(|f| (f.rung, f.t_out, f.how)).collect();
    assert_eq!(
        got,
        [
            (BLOW_RUNG, t.at(4_000), HOW_RR_TGT),
            (BLOW_RUNG2, t.at(4_000), HOW_RR_TGT)
        ]
    );
    let avg = 2.0 / (1.0 / out[0].p_in + 1.0 / out[1].p_in);
    close(out[0].p_out, (avg * 1.05 / 0.01 - 1e-9).ceil() * 0.01);
    close(out[0].w, 1.0);
    close(out[0].r, 0.05);
    // 1 % of 500 $ lost at a stop 5 % away = a position of 100 $, split over the two orders
    let out = run(1.0);
    let half = 0.5 * 5.0 / (0.05 + (MK + TK) / 1e4);
    close(out[0].w * 500.0, half);
    close(out[1].w * 500.0, half);
}

#[test]
fn the_keys_parse_print_back_and_refuse_what_does_not_fit() {
    let mut c = RrCfg::OFF;
    for (k, v) in [
        ("rx", "s"),
        ("rw", "0.7:-0.3,1:0"),
        ("rp", "0.5"),
        ("rn3", "3"),
    ] {
        assert!(c.set(k, v).unwrap(), "{k}");
    }
    assert!(!c.set("ihs", "5").unwrap());
    assert_eq!((c.n_steps, c.steps[1]), (2, (1.0, 0.0)));
    let mut s = String::new();
    c.suffix(&mut s);
    assert_eq!(s, ";rx=s;rp=0.5;rn3=3;rw=0.7:-0.3,1:0");
    c.check(1.0, true, 0.0).unwrap();
    assert!(c.check(1.0, false, 0.0).is_err(), "ihs without sr=a");
    assert!(c.check(0.0, false, 0.0).is_err(), "no stop");
    assert!(c.set("rw", "1:0,0.5:0.2").is_err(), "not ascending");
    let mut t = RrCfg {
        form: RrForm::Target,
        ..RrCfg::OFF
    };
    assert!(t.check(1.0, true, 0.0).is_err(), "rx=t without rt");
    t.k = 2.0;
    t.rs = 0.25;
    t.check(0.0, false, 0.0).unwrap();
    assert!(t.check(1.0, true, 0.0).is_err(), "two stops");
    // `R` from the move inside the bounds; the $ of a lot from `R`
    close(t.risk_of(0.0, 0.04), 0.01);
    close(t.risk_of(0.0, 0.001), 0.003);
    close(t.risk_of(0.0, 0.9), 0.05);
    t.rq = 1.0;
    // the loss at the stop with both fees is `Q`: 476.6 $ at a stop 1 % away
    let fees = (MK + TK) / 1e4;
    close(t.lot_usd(0.05, 1.0).unwrap(), 5.0 / (0.05 + fees));
    close(t.lot_usd(0.01, 1.0).unwrap(), 5.0 / (0.01 + fees));
    close(t.lot_usd(0.005, 2.0).unwrap(), 250.0);
    // leverage 2 (`rd=1000`): 10 $ at the stop, a near stop is cut at 1 000 $; the prints of its second cut the order further
    t.rd = 1000.0;
    close(t.lot_usd(0.05, 1.0).unwrap(), 10.0 / (0.05 + fees));
    close(t.lot_usd(0.001, 1.0).unwrap(), 1000.0);
    let mut book = crate::wickentry::fillcap::CapBook::default();
    let want = t.lot_usd(0.001, 1.0).unwrap();
    close(book.grant(1_000, 100, true, true, want, 300.0), 300.0);
}

#[test]
fn the_base_leaves_at_the_break_in_minus_and_in_plus_and_at_the_stop() {
    // in minus
    let s = armed(&[(1800, 99.5), (2100, 99.4), (2200, 98.0)]);
    let (x, _) = s.exit(4, 1.0, macd(RrForm::Base, 0.0));
    assert_eq!((s.when(&x), x.how), (2100, HOW_RR_MIN));
    close(x.xp, 99.4);
    // the same break in plus leaves too
    let s = armed(&[(1800, 100.3), (2100, 100.3), (2200, 98.0)]);
    let (x, sh) = s.exit(4, 1.0, macd(RrForm::Base, 0.0));
    assert_eq!((s.when(&x), x.how), (2100, HOW_MACD));
    assert_eq!(sh.t_sig, s.at(2000));
    // a stop sent while the break's order flies takes the lot unless the break's fill is strictly earlier, as without `rx`; with the stored zero delay the stop fills on its own print, the order's print included
    for (stop_at, when) in [(2002, 2002), (2100, 2100)] {
        let v = [(1800, 99.5), (stop_at, 98.9), (2200, 99.4)];
        let s = armed(&v);
        let (x, _) = s.exit(4, 1.0, macd(RrForm::Base, 0.0));
        assert_eq!((s.when(&x), x.how), (when, HOW_STOP));
    }
    // with `ml=100` the stop triggered at 2 050 fills at 2 200, after the break's order at 2 100
    let s = armed(&[(1800, 99.5), (2050, 98.9), (2100, 99.4), (2200, 99.4)]);
    let mut late = macd(RrForm::Base, 0.0);
    late.lat_ms = 100;
    let (x, _) = s.exit(4, 1.0, late);
    assert_eq!((s.when(&x), x.how), (2100, HOW_RR_MIN));
    // the stop before the bar ends
    let s = armed(&[(1700, 99.0), (2100, 100.3)]);
    let (x, _) = s.exit(4, 1.0, macd(RrForm::Base, 0.0));
    assert_eq!((s.when(&x), x.how), (1700, HOW_STOP));
}

#[test]
fn the_first_touches_stop_at_the_exit_and_the_return_needs_a_quarter_r_away_first() {
    for sd in [1.0, -1.0] {
        // R = 1: +0.1 and back is no return; +0.3 and back is; then +0.6, then the stop; +2 after the exit is not counted
        let s = mirrored(
            sd,
            &[
                (1000, 100.0),
                (1100, 100.1),
                (1200, 100.0),
                (1300, 100.3),
                (1400, 100.0),
                (1500, 100.6),
                (1600, 99.0),
                (1700, 102.5),
            ],
        );
        let (_, sh) = s.exit(0, sd, macd(RrForm::Target, 3.0));
        let at = |ms: i64| s.at(ms);
        assert_eq!(
            sh.touch,
            [at(1600), at(1600), at(1400), at(1500), 0, 0, 0],
            "{sd}"
        );
    }
}

#[test]
fn a_print_of_the_fills_millisecond_before_the_fill_is_not_the_lots_excursion() {
    // 103 (3 R) and the fill at 100 in one millisecond, then the stop
    let s = Tape::new(&[(1000, 103.0), (1000, 100.0), (1100, 99.0)]);
    let (x, _) = s.exit(1, 1.0, macd(RrForm::Target, 5.0));
    assert_eq!((s.when(&x), x.how), (1100, HOW_STOP));
    close(x.mfe, 0.0);
    close(x.mae, -100.0);
}

#[test]
fn the_resting_target_leaves_by_what_the_prints_could_fill_and_the_rest_stays_under_stop_and_target(
) {
    let head = [
        (700, 100.0),
        (2_000, 95.0),
        (2_100, 94.0),
        (2_299, 94.5),
        (2_400, 93.9),
        (3_000, 93.0),
        (4_100, 99.0),
    ];
    let c = BlowCfg {
        x: 0.04,
        ..BlowCfg::OFF
    };
    let cfg = MacdCfg {
        stop: StopCfg {
            x: 0.05,
            refr: StopRef::Average,
            grace_ms: 0,
            restart: true,
        },
        rr: RrCfg {
            form: RrForm::Target,
            k: 1.0,
            ..RrCfg::OFF
        },
        ..MacdCfg::OFF
    };
    // `at_target` = the $ of the print that fills the target first; `after` = what follows a second later
    let run = |at_target: f64, after: f64| {
        let mut prints = head.to_vec();
        prints.push((5_500, after));
        let t = Tape::new(&prints);
        let d = &t.d;
        // the entry and the stop sell into bids (`bm`), the target is filled by buyers
        let bm: Vec<bool> = d.p.iter().map(|&p| p < 98.0).collect();
        let v: Vec<f64> =
            d.p.iter()
                .enumerate()
                .map(|(k, &p)| match (p > 98.0, k + 1 == d.p.len()) {
                    (true, false) => at_target,
                    _ => 1e7,
                })
                .collect();
        let nact = super::scan::next_armed(&d.act);
        let mut sc = super::tests::scan_of(d, &d.act, &nact, (0.0, 0.0), None);
        sc.fill = Some(FillView {
            v: &v,
            bm: &bm,
            cap: 1.0,
            lot_usd: 500.0,
        });
        let prm = params(d, cfg);
        let (mut led, mut out) = (Ledger::new(), Vec::<Fill>::new());
        let mut dr = super::drops::Drops::default();
        gen_blow(
            &sc,
            0,
            d.t.len(),
            &prm,
            &c,
            &|_| true,
            &mut led,
            &mut out,
            None,
            &mut dr,
        );
        assert_eq!(out.len(), 1);
        (out[0], led.parts.clone())
    };
    let (whole, none) = run(1e7, 88.0);
    assert!(none.is_empty());
    assert_eq!((whole.parts, whole.how), (0, HOW_RR_TGT));
    let (entry, target) = (whole.p_in, whole.p_out);
    let half = 0.5 * 500.0 * target / entry;
    let stop_net = (88.0 - entry) / entry * 1e4 - MK - TK;
    let (f, parts) = run(half, 88.0);
    assert_eq!((f.parts, f.how), (1, HOW_STOP));
    close(f.p_out, 0.5 * target + 0.5 * 88.0);
    close(f.net, 0.5 * whole.net + 0.5 * stop_net);
    two_parts(&f, &parts, [(HOW_RR_TGT, target), (HOW_STOP, 88.0)]);
    close(parts[0].net, whole.net);
    close(parts[1].net, stop_net);
    // the rest still rests at the target
    let (f, parts) = run(half, 99.0);
    assert_eq!((f.parts, f.how), (1, HOW_RR_TGT));
    close(f.p_out, target);
    two_parts(&f, &parts, [(HOW_RR_TGT, target), (HOW_RR_TGT, target)]);
}

/// Two halves of one lot: codes and prices, in time order; shares, net and price make up the lot's row.
fn two_parts(f: &Fill, parts: &[LotPart], want: [(u8, f64); 2]) {
    assert_eq!(parts.len(), 2);
    for (p, (how, price)) in parts.iter().zip(want) {
        assert_eq!((p.ie, p.rung, p.how), (f.ie, f.rung, how));
        close(p.frac, 0.5);
        close(p.p_out, price);
    }
    assert!(parts[0].t_out < parts[1].t_out);
    assert_eq!(parts[1].t_out, f.t_out);
    close(parts.iter().map(|p| p.frac * p.net).sum(), f.net);
    close(parts.iter().map(|p| p.frac * p.p_out).sum(), f.p_out);
}

#[test]
fn a_half_and_the_rest_at_the_moved_stop_are_two_parts_of_the_lot() {
    // the blow order at 94, its target above 98: the print at 99 takes the half, the print at 88 the rest
    let t = Tape::new(&[
        (700, 100.0),
        (2_000, 95.0),
        (2_100, 94.0),
        (2_299, 94.5),
        (2_400, 93.9),
        (3_000, 93.0),
        (4_100, 99.0),
        (5_500, 88.0),
    ]);
    let d = &t.d;
    let nact = super::scan::next_armed(&d.act);
    let sc = super::tests::scan_of(d, &d.act, &nact, (0.0, 0.0), None);
    let c = BlowCfg {
        x: 0.04,
        ..BlowCfg::OFF
    };
    let mut led_form = macd(RrForm::Led, 0.0);
    led_form.rr.part = 0.5;
    for form in [macd(RrForm::Half, 1.0), led_form] {
        let prm = params(
            d,
            MacdCfg {
                stop: StopCfg {
                    x: 0.05,
                    refr: StopRef::Average,
                    grace_ms: 0,
                    restart: true,
                },
                // no bar closes inside the tape: no break, the stops and the take alone
                bar_ms: 3_600_000,
                ..form
            },
        );
        let (mut led, mut out) = (Ledger::new(), Vec::<Fill>::new());
        let mut dr = super::drops::Drops::default();
        gen_blow(
            &sc,
            0,
            d.t.len(),
            &prm,
            &c,
            &|_| true,
            &mut led,
            &mut out,
            None,
            &mut dr,
        );
        assert_eq!(out.len(), 1);
        let (f, parts) = (out[0], &led.parts);
        assert_eq!(f.how, HOW_RR_MOVED);
        let target = parts.first().map_or(f64::NAN, |p| p.p_out);
        assert!(target > 98.0 && target < 99.0, "{target}");
        two_parts(&f, parts, [(HOW_RR_TGT, target), (HOW_RR_MOVED, 88.0)]);
        close(parts[0].net, (target - f.p_in) / f.p_in * 1e4 - 2.0 * MK);
        close(parts[1].net, (88.0 - f.p_in) / f.p_in * 1e4 - MK - TK);
    }
}

/// `sl` under `rx=b`: the stop's order waits, and a break whose order fills inside the wait takes the lot.
#[test]
fn the_stop_delay_lets_a_break_that_fills_first_win() {
    let s = armed(&[
        (1950, 98.9),
        (2060, 98.7),
        (2110, 98.6),
        (2200, 98.5),
        (2600, 98.5),
    ]);
    let cfg = |sl| MacdCfg {
        lat_ms: 100,
        stop_lat_ms: sl,
        ..macd(RrForm::Base, 0.0)
    };
    let (x, _) = s.exit(4, 1.0, cfg(0));
    assert_eq!((s.when(&x), x.how), (2060, HOW_STOP));
    let (x, _) = s.exit(4, 1.0, cfg(150));
    assert_eq!((s.when(&x), x.how), (2110, HOW_RR_MIN));
    // no break inside the wait: the stop, at the later print
    let s = Tape::new(&[(1000, 100.0), (1100, 99.0), (1200, 98.9), (1350, 98.5)]);
    let (x, _) = s.exit(0, 1.0, cfg(150));
    assert_eq!((s.when(&x), x.how), (1350, HOW_STOP));
}

/// The stop's level is a product (`0.06 x 0.99` is under 0.0594 by the last bit): under `rx=b` a print exactly on it is a stop.
#[test]
fn stop_line_rx_base_takes_a_print_on_a_level_off_by_the_last_bit() {
    for (sd, entry, level) in [(1.0, 0.06, 0.0594), (-1.0, 0.07, 0.0707)] {
        let s = Tape::new(&[
            (1000, entry),
            (1100, entry),
            (1200, level),
            (1300, entry),
            (2600, entry),
        ]);
        let (x, _) = s.exit(0, sd, macd(RrForm::Base, 0.0));
        assert_eq!((s.when(&x), x.how), (1200, HOW_STOP), "{sd}");
    }
}

/// `sl` under `rx=b`: a stop crossed after a break, before the break's order fills, waits `sl` too and loses the race.
#[test]
fn stop_line_a_stop_crossed_after_a_break_keeps_its_delay() {
    let s = armed(&[
        (1950, 99.5),
        (2050, 98.9),
        (2600, 98.9),
        (3200, 98.5),
        (4000, 98.5),
    ]);
    let cfg = |sl| MacdCfg {
        lat_ms: 100,
        stop_lat_ms: sl,
        ..macd(RrForm::Base, 0.0)
    };
    // without the delay the two orders fill at one print and the stop's is taken
    let (x, _) = s.exit(4, 1.0, cfg(0));
    assert_eq!((s.when(&x), x.how), (2600, HOW_STOP));
    let (x, _) = s.exit(4, 1.0, cfg(1000));
    assert_eq!((s.when(&x), x.how), (2600, HOW_RR_MIN));
}
