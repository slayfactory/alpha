//! TK-1125, rule P, decision В-354 (owner: «нет неправильно. выход должжен был быть как только тренд зеленых прервется.» · «да идея пика была такаова, что сначала из зоны выходим в ноль, потом в
//! противоположной идет тренд, и когда в противоположной тренд нарушается - то выход»): on hand-made tapes of one print a bar (100-ms and 250-ms bars, a long and its mirror short), P waits for the
//! histogram to cross zero into the position's favour and exits at the end of the first bar lower than the bar before it, read on an independent histogram; the stored G fires earlier, on the colour
//! against the position; an entry already in the favourable colour waits for a new cross; the labels of the run after the exit (breaks, a one-bar dip, a new high) against an independent count.

use super::macd::{
    bar_end, bar_of, macd_exit, MacdCfg, MacdMode, PosIn, Shape, HOW_MACD, RULE_G, RULE_P,
};
use super::walk::Exit;

const T0: i64 = 1_797_609_000_123;
const TICK: f64 = 0.01;
const LAT: i64 = 4;
const LEAD: usize = 300;

/// The textbook MACD histogram of a series of closes (an independent recursion, `a x + (1 - a) e`).
fn ref_hist(c: &[f64]) -> Vec<f64> {
    let ema = |xs: &[f64], n: u32| -> Vec<f64> {
        let a = 2.0 / (f64::from(n) + 1.0);
        let mut e: Vec<f64> = Vec::with_capacity(xs.len());
        for &x in xs {
            let v = match e.last() {
                Some(&prev) => a * x + (1.0 - a) * prev,
                None => x,
            };
            e.push(v);
        }
        e
    };
    let (ef, es) = (ema(c, 2), ema(c, 39));
    let m: Vec<f64> = ef.iter().zip(&es).map(|(a, b)| a - b).collect();
    let sg = ema(&m, 15);
    m.iter().zip(&sg).map(|(a, b)| a - b).collect()
}

/// One print 10 ms into every `w`-ms bar: `LEAD` flat prints at 100.0, then the path, then one print 400 ms later so the last bar closes. The bar of print `i` is the `i`-th bar.
fn bar_tape(w: i64, path: &[f64]) -> (Vec<i64>, Vec<f64>) {
    let t0 = (T0 / 1000) * 1000;
    let (mut t, mut p) = (Vec::new(), Vec::new());
    for (i, &x) in std::iter::repeat_n(&100.0, LEAD).chain(path).enumerate() {
        t.push(t0 + i64::try_from(i).unwrap_or(0) * w + 10);
        p.push(x);
    }
    if let (Some(&tl), Some(&pl)) = (t.last(), p.last()) {
        t.push(tl + 400);
        p.push(pl);
    }
    (t, p)
}

fn push_n(path: &mut Vec<f64>, n: usize, step: f64) {
    for _ in 0..n {
        let x = path.last().copied().unwrap_or(100.0) + step;
        path.push((x * 1e4).round() / 1e4);
    }
}

/// A long's path: the price falls 12 bars (the fill on the 6th: the histogram red), rises 24 bars (faster, then slower), then falls 29 bars.
fn path_peak() -> Vec<f64> {
    let mut v = Vec::new();
    push_n(&mut v, 12, -0.05);
    for i in 1..=24 {
        let step = if i <= 12 {
            0.02 * f64::from(i)
        } else {
            0.02 * f64::from(25 - i)
        };
        push_n(&mut v, 1, step);
    }
    push_n(&mut v, 29, -0.05);
    v
}

/// The fall, 8 bars up, one flat bar, a jump and 6 bars up (the histogram dips for one bar and makes a new high), then 40 bars down.
fn path_one_bar_dip() -> Vec<f64> {
    let mut v = Vec::new();
    push_n(&mut v, 12, -0.05);
    push_n(&mut v, 8, 0.06);
    push_n(&mut v, 1, 0.0);
    push_n(&mut v, 1, 0.4);
    push_n(&mut v, 6, 0.08);
    push_n(&mut v, 40, -0.06);
    v
}

/// The fall, 8 bars up, one bar down, then up again (the histogram dips, comes back over two bars and makes a new high), then 40 bars down.
fn path_slow_dip() -> Vec<f64> {
    let mut v = Vec::new();
    push_n(&mut v, 12, -0.05);
    push_n(&mut v, 8, 0.06);
    push_n(&mut v, 1, -0.05);
    push_n(&mut v, 10, 0.1);
    push_n(&mut v, 6, 0.02);
    push_n(&mut v, 1, -0.03);
    push_n(&mut v, 5, 0.05);
    push_n(&mut v, 40, -0.06);
    v
}

/// A long filled in a rise (the histogram green at the fill): up 15 bars (the fill on the 8th), down 15, up 15, then a slow drift down 20.
fn path_green_entry() -> Vec<f64> {
    let mut v = Vec::new();
    push_n(&mut v, 15, 0.05);
    push_n(&mut v, 15, -0.05);
    push_n(&mut v, 15, 0.06);
    push_n(&mut v, 20, -0.01);
    v
}

/// Rule P on the independent histogram `u` (in the position's favour): the arm (the first bar at or after the fill's bar `b0` in favour while the bar before is not) and the signal bar.
fn expect_p(u: &[f64], b0: usize) -> (usize, usize) {
    let arm = (b0.max(1)..u.len())
        .find(|&b| u[b] > 0.0 && u[b - 1] <= 0.0)
        .unwrap_or(usize::MAX);
    let fire = ((arm + 1).max(b0 + 1)..u.len())
        .find(|&b| u[b - 1] > 0.0 && u[b] < u[b - 1])
        .unwrap_or(usize::MAX);
    (arm, fire)
}

/// The labels of the run after the break bar `k`: (breaks, one-bar dip, new high), the run's end is the first bar at <= 0.
fn expect_labels(u: &[f64], k: usize) -> (f64, f64, f64) {
    if u[k] <= 0.0 {
        return (1.0, 0.0, 0.0);
    }
    let end = (k + 1..u.len())
        .find(|&j| u[j] <= 0.0)
        .unwrap_or(usize::MAX);
    assert!(end < u.len() - 1, "the run ends inside the tape");
    let n = 1 + (k + 1..=end).filter(|&j| u[j] < u[j - 1]).count();
    let x1 = u[k + 1] > u[k - 1];
    let newh = (k + 1..end).any(|j| u[j] > u[k - 1]);
    (
        f64::from(u32::try_from(n).unwrap_or(0)),
        f64::from(u8::from(x1)),
        f64::from(u8::from(newh)),
    )
}

/// One position under one rule: the exit, the shape, the independent histogram in the position's favour, the fill's print, the tape.
struct Got {
    x: Exit,
    s: Shape,
    u: Vec<f64>,
    ie: usize,
    t: Vec<i64>,
    p: Vec<f64>,
}

/// Run `rule` on a path for a position of side `sd` (a short reads the path mirrored around 100) filled at path bar `fill` (1-based), bars of `w` ms.
fn run(path: &[f64], fill: usize, sd: f64, rule: u8, w: i64) -> Got {
    let mirrored: Vec<f64> = path
        .iter()
        .map(|&x| if sd > 0.0 { x } else { 200.0 - x })
        .collect();
    let (t, p) = bar_tape(w, &mirrored);
    let ie = LEAD - 1 + fill;
    let u: Vec<f64> = ref_hist(&p).iter().map(|h| sd * h).collect();
    let last = t.len() - 1;
    let cfg = MacdCfg {
        mode: MacdMode::Only,
        rule,
        bar_ms: w,
        ..MacdCfg::OFF
    };
    let pos = PosIn {
        t: &t,
        p: &p,
        ie,
        entry_p: p[ie],
        sd,
        lat: LAT,
        tick: TICK,
        stop: 0.0,
        arm_t: i64::MIN,
    };
    let walked = Some(Exit {
        kx: last,
        kt: last,
        xp: p[last],
        how: 0,
        net: 0.0,
        mfe: 0.0,
        mae: 0.0,
    });
    let (x, s) = macd_exit(&pos, &cfg, walked).expect("a walked position");
    Got { x, s, u, ie, t, p }
}

/// The end of the bar of print `i`.
fn end_of(t: &[i64], i: usize, w: i64) -> i64 {
    bar_end(bar_of(t[i], 0, w), 0, w)
}

#[test]
fn peak_waits_for_the_cross_then_exits_at_the_first_lower_bar() {
    for w in [100i64, 250] {
        for sd in [1.0f64, -1.0] {
            let Got { x, s, u, ie, t, p } = run(&path_peak(), 6, sd, RULE_P, w);
            let (arm, fire) = expect_p(&u, ie);
            assert!(
                u[ie] < 0.0,
                "the fill is in the colour against the position"
            );
            assert!(
                ie < arm && arm < fire && fire < u.len() - 2,
                "{ie} {arm} {fire}"
            );
            assert!(
                u[arm] > 0.0 && (arm + 1..fire).all(|b| u[b] > u[b - 1]),
                "a rising run up to the break"
            );
            assert_eq!(
                (s.kind, x.how, s.t_sig),
                (RULE_P, HOW_MACD, end_of(&t, fire, w)),
                "w {w} sd {sd}"
            );
            let m = t
                .iter()
                .position(|&v| v >= s.t_sig + LAT)
                .unwrap_or(usize::MAX);
            assert_eq!((x.kx, x.xp.to_bits()), (m, p[m].to_bits()));
            // the stored G fires before the cross, on the colour against the position weakening: it is not P
            let sg = run(&path_peak(), 6, sd, RULE_G, w).s;
            let gb = (ie + 1..u.len())
                .find(|&b| u[b] < 0.0 && u[b - 1] < 0.0 && u[b] > u[b - 1])
                .unwrap_or(usize::MAX);
            assert!(gb < arm, "{gb} {arm}");
            assert_eq!((sg.kind, sg.t_sig), (RULE_G, end_of(&t, gb, w)));
            assert!(sg.t_sig < s.t_sig);
            // the labels of the run after the break: here the trend never comes back
            assert_eq!(
                (s.brk, s.brk_x1, s.brk_new),
                expect_labels(&u, fire),
                "w {w} sd {sd}"
            );
            assert_eq!(s.brk_new, 0.0);
            // another rule leaves the labels empty
            assert!(sg.brk.is_nan() && sg.brk_x1.is_nan() && sg.brk_new.is_nan());
        }
    }
}

#[test]
fn peak_on_an_entry_in_the_favourable_colour_waits_for_a_new_cross() {
    for w in [100i64, 250] {
        for sd in [1.0f64, -1.0] {
            let Got { s, u, ie, t, .. } = run(&path_green_entry(), 8, sd, RULE_P, w);
            assert!(u[ie] > 0.0, "the fill is in the favourable colour");
            // a lower favourable bar before any cross: the unarmed rule passes it
            let early = (ie + 1..u.len())
                .find(|&b| u[b - 1] > 0.0 && u[b] < u[b - 1])
                .unwrap_or(usize::MAX);
            let (arm, fire) = expect_p(&u, ie);
            assert!(
                early < arm && arm < fire && fire < u.len() - 2,
                "{early} {arm} {fire}"
            );
            assert!(
                (ie..arm).any(|b| u[b] <= 0.0),
                "the histogram went to the zero line in between"
            );
            assert_eq!(
                (s.kind, s.t_sig),
                (RULE_P, end_of(&t, fire, w)),
                "w {w} sd {sd}"
            );
        }
    }
}

#[test]
fn peak_labels_count_the_breaks_of_the_run_after_the_exit() {
    for w in [100i64, 250] {
        for sd in [1.0f64, -1.0] {
            for (path, want) in [
                (path_one_bar_dip(), (1.0, 1.0)),
                (path_slow_dip(), (0.0, 1.0)),
            ] {
                let Got { s, u, ie, t, .. } = run(&path, 6, sd, RULE_P, w);
                let (_, fire) = expect_p(&u, ie);
                assert_eq!((s.kind, s.t_sig), (RULE_P, end_of(&t, fire, w)));
                let lab = expect_labels(&u, fire);
                assert_eq!((s.brk, s.brk_x1, s.brk_new), lab, "w {w} sd {sd}");
                assert_eq!((s.brk_x1, s.brk_new), want, "w {w} sd {sd}");
                assert!(s.brk >= 2.0, "more than one break in the run: {}", s.brk);
            }
        }
    }
}
