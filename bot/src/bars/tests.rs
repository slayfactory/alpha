//! Spec 0.4, 11.1 - 11.3, 12.1.

use super::*;

fn closed_by(bars: &mut Bars, t: i64, px: Px) -> Vec<(i64, Px)> {
    let mut v = Vec::new();
    bars.on_print(t, px, |e, c| v.push((e, c)));
    v
}

#[test]
fn a_print_at_the_end_opens_the_next_bar() {
    let mut b = Bars::new(125);
    assert_eq!(b.next_end_ms(), None);
    assert!(closed_by(&mut b, 1_000, 10).is_empty());
    assert_eq!(b.next_end_ms(), Some(1_125));
    assert!(closed_by(&mut b, 1_124, 11).is_empty());
    assert_eq!(closed_by(&mut b, 1_125, 12), vec![(1_125, 11)]);
    assert_eq!(b.next_end_ms(), Some(1_375));
}

#[test]
fn a_silent_bar_keeps_the_close_by_print_or_clock() {
    let mut by_print = Bars::new(0);
    closed_by(&mut by_print, 10, 7);
    let a = closed_by(&mut by_print, 1_010, 9);
    let mut by_clock = Bars::new(0);
    closed_by(&mut by_clock, 10, 7);
    let mut c = Vec::new();
    by_clock.close_until(249, |e, p| c.push((e, p)));
    assert!(c.is_empty());
    by_clock.close_until(1_000, |e, p| c.push((e, p)));
    assert_eq!(a, vec![(250, 7), (500, 7), (750, 7), (1_000, 7)]);
    assert_eq!(a, c);
    // the clock closed it already: the print closes nothing more
    assert!(closed_by(&mut by_clock, 1_010, 9).is_empty());
}

#[test]
fn a_late_print_becomes_the_last_price_only() {
    let mut b = Bars::new(0);
    closed_by(&mut b, 10, 7);
    b.close_until(500, |_, _| {});
    assert!(closed_by(&mut b, 200, 8).is_empty());
    let mut v = Vec::new();
    b.close_until(750, |e, p| v.push((e, p)));
    assert_eq!(v, vec![(750, 8)]);
}

#[test]
fn the_offset_is_taken_within_a_bar() {
    let mut b = Bars::new(250 + 62);
    closed_by(&mut b, 0, 1);
    assert_eq!(b.next_end_ms(), Some(62));
}

#[test]
fn dollars_are_the_parsed_bits() {
    assert_eq!(dollars(98_501_000).to_bits(), 0.98501_f64.to_bits());
    assert_eq!(
        dollars(9_876_543_210_123).to_bits(),
        98_765.432_101_23_f64.to_bits()
    );
}

#[test]
fn no_histogram_before_forty_times_the_longest() {
    let mut m = Macd::new(6, 52, 21);
    for n in 1..2_080 {
        assert_eq!(m.push(n, 100 * crate::types::E8 + n).hist, None, "bar {n}");
    }
    assert!(m.push(2_080, 100 * crate::types::E8).hist.is_some());
    let mut long_signal = Macd::new(2, 3, 5);
    for n in 1..200 {
        assert_eq!(long_signal.push(n, 1).hist, None);
    }
    assert!(long_signal.push(200, 1).hist.is_some());
}

#[test]
fn the_three_emas_by_hand() {
    // periods 1, 3, 1: fast = the close, slow moves half the way, the signal = the macd, so the histogram is zero.
    let mut m = Macd::new(1, 3, 1);
    for n in 0..120 {
        m.push(n, 0);
    }
    assert_eq!(m.push(120, 4 * crate::types::E8).hist, Some(0.0));
    // periods 1, 3, 3: macd = 4 - 2 = 2, signal = 1.
    let mut m = Macd::new(1, 3, 3);
    for n in 0..120 {
        m.push(n, 0);
    }
    assert_eq!(m.push(120, 4 * crate::types::E8).hist, Some(1.0));
}

/// A walk of closes around 1 $ with quiet stretches.
fn series(n: usize) -> Vec<Px> {
    let (mut x, mut px) = (0x2545_f491_4f6c_dd1d_u64, 100_000_000_i64);
    (0..n)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            if x % 4 != 0 {
                px += i64::try_from((x >> 8) % 200_001).unwrap() - 100_000;
                px = px.max(1_000_000);
            }
            px
        })
        .collect()
}

#[test]
fn the_engine_seed_and_the_all_day_seed_agree() {
    // The engine starts its EMAs 40 x the slow period before a fill (1 040 s for 12/104/42); the bot runs them all day. What is left of a seed
    // after 4 160 bars is (103/105)^4160 = e^-80: the two histograms are apart by rounding only (at most 1e-14 $ on a price of 1 $), and the sign
    // of `hist - previous` is the same on every bar that moves by more than that.
    let px = series(40_000);
    for (f, s, g) in [(12, 104, 42), (6, 52, 21)] {
        let warm = usize::try_from(WARM_MULT * s).unwrap();
        let (mut all_day, mut late) = (Macd::new(f, s, g), Macd::new(f, s, g));
        let fill = 20_000;
        let (mut worst, mut prev, mut compared) = (0.0_f64, None::<(f64, f64)>, 0_u32);
        for (i, &p) in px.iter().enumerate() {
            let a = all_day.push(0, p);
            if i + warm < fill {
                continue;
            }
            let b = late.push(0, p);
            if let (Some(a), Some(b)) = (a.hist, b.hist) {
                worst = worst.max((a - b).abs());
                if let Some((pa, pb)) = prev {
                    let (da, db): (f64, f64) = (a - pa, b - pb);
                    if da.abs() > 1e-12 {
                        compared += 1;
                        assert_eq!(da > 0.0, db > 0.0, "bar {i}");
                    }
                }
                prev = Some((a, b));
            }
        }
        assert!(compared > 10_000);
        assert!(worst < 1e-14, "{f}/{s}/{g}: {worst}");
    }
}

fn bar(end_ms: i64, h: f64) -> BarEnd {
    BarEnd {
        end_ms,
        hist: Some(h),
    }
}

/// Which bar (index) fires.
fn fires(side: Side, from_ms: i64, hist: &[f64]) -> Option<usize> {
    let mut c = Colour::new(side, from_ms);
    let mut end = 0;
    let mut at = None;
    for (i, &h) in hist.iter().enumerate() {
        end += BAR_MS;
        if c.on_bar(&bar(end, h)) {
            assert!(at.is_none(), "fires once");
            at = Some(i);
        }
    }
    at
}

#[test]
fn the_cross_arms_and_the_first_lower_bar_leaves() {
    // equal is not lower
    assert_eq!(
        fires(Side::Long, 0, &[-1.0, 1.0, 2.0, 2.0, 1.5, 0.5]),
        Some(4)
    );
    // a bar that falls straight through zero is lower too
    assert_eq!(fires(Side::Long, 0, &[0.0, 1.0, -3.0]), Some(2));
    // a short: the mirror
    assert_eq!(fires(Side::Short, 0, &[1.0, -1.0, -2.0, -1.0]), Some(3));
    assert_eq!(fires(Side::Long, 0, &[1.0, -1.0, -2.0, -1.0]), None);
    // in our favour already at the fill does not count: a new cross is needed
    assert_eq!(fires(Side::Long, 0, &[3.0, 4.0, 2.0, 1.0]), None);
    assert_eq!(fires(Side::Long, 0, &[3.0, -1.0, 2.0, 1.0]), Some(3));
}

#[test]
fn bars_before_the_fill_only_give_the_previous_value() {
    // the cross on the bar that ends at the fill's ms is before the fill's bar; the one after it counts
    assert_eq!(fires(Side::Long, 500, &[-1.0, 1.0, 2.0, 1.0]), None);
    assert_eq!(fires(Side::Long, 499, &[-1.0, 1.0, 2.0, 1.0]), Some(3));
}

#[test]
fn seeding_reads_a_bar_closed_after_the_fill() {
    // periods 1, 3, 3 with a warm-up of 120 bars: flat, then up (the cross), seeded one bar late.
    let mut m = Macd::new(1, 3, 3);
    for n in 0..130 {
        m.push(n * BAR_MS, 0);
    }
    let cross = m.push(130 * BAR_MS, 4 * crate::types::E8);
    let mut c = Colour::new(Side::Long, cross.end_ms - 4);
    m.seed(&mut c);
    assert!(c.on_bar(&m.push(131 * BAR_MS, 4 * crate::types::E8)));
}

#[test]
fn a_cold_bar_fires_nothing() {
    let mut c = Colour::new(Side::Long, 0);
    assert!(!c.on_bar(&bar(250, -1.0)));
    assert!(!c.on_bar(&bar(500, 1.0)));
    assert!(!c.on_bar(&BarEnd {
        end_ms: 750,
        hist: None
    }));
    assert!(!c.on_bar(&bar(1_000, 0.5)));
}
