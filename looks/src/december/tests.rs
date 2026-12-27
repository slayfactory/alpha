use super::data::{allowed, day_of, day_of_columns, Lot, Stick};
use super::stats::{ranks, spearman, Rng};
use super::{chain, draw, week_of, weeks};

#[test]
fn closed_days_are_refused() {
    for d in [day_of(1, 31), day_of(8, 1), day_of(9, 30), day_of(12, 26)] {
        assert!(!allowed(d));
    }
    for d in [day_of(2, 1), day_of(7, 31), day_of(10, 1), day_of(12, 25)] {
        assert!(allowed(d));
    }
}

#[test]
fn weeks_are_anchored_at_both_ends() {
    let w = weeks();
    assert_eq!(w.len(), 26 + 12);
    assert_eq!(w[0].days.len(), 7);
    assert_eq!(w[25].days.len(), 6);
    assert_eq!(w[26].days.len(), 9);
    assert_eq!(
        w[37].days,
        (day_of(12, 19)..=day_of(12, 25)).collect::<Vec<_>>()
    );
    assert_eq!(week_of(day_of(10, 1)), week_of(day_of(10, 9)));
    assert_eq!(w.iter().map(|x| x.days.len()).sum::<usize>(), 181 + 86);
}

fn stick(grid: usize, long: bool, fine: bool, sent: bool, filled: bool) -> Stick {
    Stick {
        grid,
        coin: "A".into(),
        long,
        day: 10,
        fine,
        sent,
        filled,
        t: 0,
    }
}

#[test]
fn the_product_is_the_dollars() {
    let mut s = Vec::new();
    for g in 0..4 {
        s.push(stick(g, true, true, true, true));
        s.push(stick(g, false, true, true, false));
        s.push(stick(g, true, true, false, false));
        s.push(stick(g, true, false, true, true));
    }
    let l: Vec<Lot> = (0..4)
        .map(|g| Lot {
            grid: g,
            long: true,
            day: 10,
            usd: 2.0 + g as f64,
            notional: 100.0,
        })
        .collect();
    let c = chain(&s, &l, |_| true, None);
    assert_eq!(
        (c.sticks_all, c.sticks, c.sent, c.filled, c.lots),
        (4.0, 3.0, 2.0, 1.0, 1.0)
    );
    assert!((c.usd - 3.5).abs() < 1e-12);
    let product = c.sticks
        * (c.sent / c.sticks)
        * (c.filled / c.sent)
        * (c.lots / c.filled)
        * (c.usd / c.lots);
    assert!((product - c.usd).abs() < 1e-12);
    assert!((c.r() - 0.7).abs() < 1e-12);
    assert_eq!(chain(&s, &l, |_| true, Some(false)).sticks, 1.0);
}

#[test]
fn a_draw_takes_december_counts_by_side() {
    let weeks = vec![[vec![1.0; 3], vec![10.0; 3]], [vec![1.0; 3], vec![10.0; 3]]];
    let mut rng = Rng(7);
    for _ in 0..20 {
        assert!((draw(&weeks, [4, 2], &mut rng) - 24.0).abs() < 1e-12);
    }
}

#[test]
fn ranks_share_ties() {
    assert_eq!(ranks(&[3.0, 1.0, 3.0, 2.0]), vec![3.5, 1.0, 3.5, 2.0]);
    assert!((spearman(&[1.0, 2.0, 3.0, f64::NAN], &[9.0, 16.0, 30.0, 1.0]) - 1.0).abs() < 1e-12);
}

#[test]
fn a_day_skips_empty_minutes() {
    let mut c = Box::new([0i64; 5 * 1440]);
    for (i, p) in [(60usize, 100i64), (61, 120)] {
        c[i] = p;
        c[1440 + i] = p + 5;
        c[2880 + i] = p - 5;
        c[4320 + i] = p + 1;
    }
    let d = day_of_columns(&c).expect("a day");
    assert_eq!(
        (d.open, d.close, d.high, d.low),
        (100.0, 121.0, 125.0, 95.0)
    );
    assert_eq!(d.hours[1], 121.0);
    assert!(d.hours[0].is_nan());
}
