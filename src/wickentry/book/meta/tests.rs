//! Every feature against a brute-force count on a hand tape; a print after the send changes nothing; the sign for rises and falls; the model where the answer is known and where there is none.

use super::features::{btc_10s, company, marks, own, Signal, Stored, View, DAY_MS};
use super::gate::{bin_of, month_of, spearman};
use super::model::{best_third_cut, chance, label, plant, strata, Design, Item};
use crate::wickentry::retune::natr::Rng;

const T: i64 = 20_740 * DAY_MS + 7_000_000;
const BASE: i64 = 1_000_000;

struct Tape {
    t: Vec<i64>,
    p: Vec<i64>,
    v: Vec<f64>,
    maker: Vec<bool>,
}

impl Tape {
    fn view(&self) -> View<'_> {
        View {
            t: &self.t,
            p: &self.p,
            v: &self.v,
            maker: &self.maker,
        }
    }

    /// `x` = the offset in the direction of the blow `b`; `aggr` = the direction of the taker against the blow's.
    fn push(&mut self, t: i64, b: i64, x: i64, v: f64, with: bool) {
        self.t.push(t);
        self.p.push(BASE + b * x);
        self.v.push(v);
        // with the blow up: a taker buy, the buyer not the maker
        self.maker.push(with != (b > 0));
    }
}

/// 25 h of one print a second, then a blow of 5 % to an extreme of 7 % and the bounce at T + 200 ms; more prints after the send.
fn tape(b: i64) -> (Tape, Signal) {
    let mut x = Tape {
        t: Vec::new(),
        p: Vec::new(),
        v: Vec::new(),
        maker: Vec::new(),
    };
    let mut rng = Rng(7);
    let start = T - 1_000 - 90_000_000;
    for k in 0..=90_000i64 {
        let trend = if k > 86_400 { (k - 86_400) / 10 * 2 } else { 0 };
        let wobble = i64::try_from(rng.below(20)).unwrap_or(0) - 10;
        let quiet = if k == 90_000 {
            0
        } else {
            (wobble + trend - 720) * 100
        };
        x.push(
            start + k * 1_000,
            b,
            quiet,
            10.0 + f64::from(u8::try_from(k % 7).unwrap_or(0)),
            k % 2 == 0,
        );
    }
    x.push(T - 500, b, 10_000, 100.0, true);
    x.push(T - 20, b, 20_000, 300.0, true);
    x.push(T - 10, b, 30_000, 400.0, true);
    x.push(T, b, 50_000, 200.0, true);
    x.push(T + 40, b, 60_000, 50.0, true);
    x.push(T + 100, b, 70_000, 80.0, true);
    x.push(T + 150, b, 60_000, 90.0, false);
    x.push(T + 180, b, 65_000, 15.0, true);
    x.push(T + 200, b, 47_000, 110.0, false);
    x.push(T + 200, b, 45_000, 999.0, false);
    x.push(T + 300, b, 90_000, 5_000.0, true);
    let sig = Signal {
        sd: i8::try_from(-b).unwrap_or(0),
        t_blow: T,
        t_send: T + 200,
        ext: BASE + b * 70_000,
    };
    (x, sig)
}

fn close(a: Option<f64>, b: f64) {
    let a = a.expect("a value");
    assert!((a - b).abs() <= 1e-9 * b.abs().max(1.0), "{a} != {b}");
}

/// The last print at or before `at`, by reading every print.
fn brute_at(x: &Tape, at: i64) -> usize {
    (0..x.t.len())
        .filter(|&k| x.t[k] <= at)
        .max()
        .expect("a print")
}

#[test]
fn every_feature_is_its_brute_force_count() {
    for b in [1i64, -1] {
        let (x, sig) = tape(b);
        let w = x.view();
        let m = marks(w, sig).expect("marks");
        let jr = brute_at(&x, T - 1_000);
        let (ib, ke, ks) = (jr + 4, jr + 6, jr + 9);
        assert_eq!(
            (m.jr, m.ib, m.ke, m.ks, m.no_bounce),
            (jr, ib, ke, ks, false)
        );
        let f = own(w, sig, m, true);
        let price = |k: usize| x.p[k] as f64;
        let bf = b as f64;
        let size = (jr..=ks)
            .map(|k| bf * (price(k) / price(brute_at(&x, x.t[k] - 1_000)) - 1.0))
            .fold(0.0, f64::max);
        close(f[0], size * 100.0);
        let second: Vec<usize> = (0..x.t.len())
            .filter(|&k| x.t[k] > T - 1_000 && k <= ib)
            .collect();
        let all: f64 = second.iter().map(|&k| x.v[k]).sum();
        let densest = second
            .iter()
            .map(|&i| {
                second
                    .iter()
                    .filter(|&&k| x.t[k] >= x.t[i] && x.t[k] < x.t[i] + 50)
                    .map(|&k| x.v[k])
                    .sum::<f64>()
            })
            .fold(0.0, f64::max);
        close(f[1], densest / all);
        assert!(densest / all > 0.8);
        let tr = x.t[jr];
        let day: f64 = (0..x.t.len())
            .filter(|&k| x.t[k] > tr - DAY_MS && x.t[k] <= tr)
            .map(|k| x.v[k])
            .sum();
        close(f[2], all / (day / 1440.0));
        // every price of the history is a multiple of 100, and it moves by 100
        close(f[3], 100.0 / price(jr) * 100.0);
        let against: f64 = (ke + 1..=ks)
            .filter(|&k| x.maker[k] == (b > 0))
            .map(|k| x.v[k])
            .sum();
        assert!((against - 200.0).abs() < 1e-12);
        close(f[4], against / all);
        let ten: Vec<i64> = (0..x.t.len())
            .filter(|&k| x.t[k] > tr - 600_000 && x.t[k] <= tr)
            .map(|k| x.p[k])
            .collect();
        let (lo, hi) = (*ten.iter().min().unwrap(), *ten.iter().max().unwrap());
        close(f[5], (hi as f64 / lo as f64 - 1.0) * 100.0);
        close(
            f[6],
            bf * (price(jr) / price(brute_at(&x, tr - 3_600_000)) - 1.0) * 100.0,
        );
        assert!(f[6].unwrap() > 0.0, "the hour went with the blow");
        let sum = |from: i64, to: i64| -> f64 {
            (from..to)
                .map(|k| {
                    let r = (price(brute_at(&x, tr - k * 1_000))
                        / price(brute_at(&x, tr - (k + 1) * 1_000)))
                    .ln();
                    r * r
                })
                .sum()
        };
        close(f[8], sum(0, 60) / (sum(60, 660) / 10.0));
        let count =
            |from: usize, to: usize| (from..to).filter(|&k| x.maker[k] != (b > 0)).count() as f64;
        let after = count(ke + 1, ks + 1) / (sig.t_send - x.t[ke]) as f64;
        let before = count(jr + 1, ke + 1) / (x.t[ke] - tr) as f64;
        close(f[10], after / before);
        assert!(f[7].is_none() && f[9].is_none());
    }
}

#[test]
fn a_print_after_the_send_changes_nothing() {
    for b in [1i64, -1] {
        let (mut x, sig) = tape(b);
        let m = marks(x.view(), sig).expect("marks");
        let before = own(x.view(), sig, m, true);
        let n = m.ks + 1;
        for k in n..x.t.len() {
            x.p[k] += b * 12_345;
            x.v[k] *= 17.0;
            x.maker[k] = !x.maker[k];
        }
        assert_eq!(marks(x.view(), sig), Some(m));
        assert_eq!(own(x.view(), sig, m, true), before);
        x.t.truncate(n);
        x.p.truncate(n);
        x.v.truncate(n);
        x.maker.truncate(n);
        assert_eq!(marks(x.view(), sig), Some(m));
        assert_eq!(own(x.view(), sig, m, true), before);
    }
}

#[test]
fn a_rise_and_its_mirror_fall_read_alike() {
    let read = |b: i64| {
        let (x, sig) = tape(b);
        let m = marks(x.view(), sig).expect("marks");
        own(x.view(), sig, m, true)
    };
    let (up, down) = (read(1), read(-1));
    for k in [1, 2, 4, 10] {
        close(up[k], down[k].unwrap());
    }
    for k in [0, 6] {
        assert!(up[k].unwrap() > 0.0 && down[k].unwrap() > 0.0, "f{}", k + 1);
    }
}

#[test]
fn btc_and_company_read_only_what_is_before_the_send() {
    let t = [T - 10_000, T - 5_000, T - 1, T, T + 5];
    let p = [1_000_000, 1_005_000, 1_010_000, 2_000_000, 3_000_000];
    // a rise (our side sell): BTC up 1 % is with the blow; for a fall it is against
    close(btc_10s(&t, &p, -1, T), 1.0);
    close(btc_10s(&t, &p, 1, T), -1.0);
    assert!(btc_10s(&t[1..], &p[1..], 1, T).is_none());
    let blow = |t: i64, sd: i8, coin: &str| Stored {
        t,
        sd,
        coin: coin.to_string(),
    };
    let all = [
        blow(T - 10_000, -1, "A"),
        blow(T - 9_999, -1, "B"),
        blow(T - 50, -1, "B"),
        blow(T - 40, -1, "SELF"),
        blow(T - 30, 1, "C"),
        blow(T - 20, -1, "D"),
        blow(T, -1, "E"),
    ];
    assert!((company(&all, "SELF", -1, T) - 2.0).abs() < 1e-12);
}

#[test]
fn bins_months_and_ranks() {
    assert_eq!(
        (bin_of(4.2), bin_of(5.0), bin_of(6.99), bin_of(7.0)),
        (0, 1, 1, 2)
    );
    // 2026-10-31 23:59:59.999, 2026-11-01, 2026-12-01
    assert_eq!(month_of(20_758 * DAY_MS - 1), 0);
    assert_eq!(month_of(20_758 * DAY_MS), 1);
    assert_eq!(month_of(20_788 * DAY_MS), 2);
    let pairs = [(1.0, 10.0), (2.0, 30.0), (3.0, 20.0), (4.0, 40.0)];
    assert!((spearman(&pairs) - 0.8).abs() < 1e-12);
    assert!((best_third_cut(&mut [5.0, 1.0, 9.0, 3.0, 7.0, 2.0]) - 7.0).abs() < 1e-12);
}

/// A made-up side of `n` events, three months, eleven features; `pays` = the $ follow feature 5.
fn made_up(n: usize, pays: bool, rng: &mut Rng) -> Vec<Item> {
    let mut unit = move || f64::from(u32::try_from(rng.below(1_000_000)).unwrap_or(0)) / 1e6;
    (0..n)
        .map(|k| {
            let f: Vec<Option<f64>> = (0..11)
                .map(|c| (c != 2 || k % 13 != 0).then(&mut unit))
                .collect();
            let good = if pays {
                f[4].unwrap_or(0.0) > 0.6
            } else {
                unit() > 0.6
            };
            Item {
                month: k % 3,
                bin: k % 2,
                usd: if good { 8.0 } else { -3.0 } + unit(),
                f,
            }
        })
        .collect()
}

#[test]
fn the_model_finds_an_answer_that_is_there() {
    let mut rng = Rng(11);
    let items = made_up(600, true, &mut rng);
    let design = Design::new(&items);
    assert!(design.imputed > 0);
    let y: Vec<f64> = items.iter().map(|x| label(x.usd)).collect();
    let taken = design.take(&y);
    let (n, good) = items
        .iter()
        .zip(&taken)
        .filter(|(_, &t)| t)
        .fold((0, 0), |(n, g), (x, _)| {
            (n + 1, g + usize::from(x.usd > 0.0))
        });
    assert!((150..=250).contains(&n), "{n}");
    assert!(good * 10 >= n * 9, "{good} of {n}");
    let usd: Vec<f64> = items.iter().map(|x| x.usd).collect();
    assert!(chance(&design, &usd, &strata(&items), 199, &mut rng) < 0.01);
}

#[test]
fn where_there_is_no_answer_the_alarm_is_near_five_percent() {
    let mut rng = Rng(5);
    let sets = 200;
    let alarms = (0..sets)
        .filter(|_| {
            let items = made_up(150, false, &mut rng);
            let usd: Vec<f64> = items.iter().map(|x| x.usd).collect();
            chance(&Design::new(&items), &usd, &strata(&items), 99, &mut rng) < 0.05
        })
        .count();
    // 4 of 99 + 1 expected: 8 of 200
    assert!((1..=18).contains(&alarms), "{alarms} of {sets}");
}

#[test]
fn a_planted_difference_stands_between_the_halves() {
    let mut rng = Rng(3);
    let items = made_up(900, false, &mut rng);
    let by = 4;
    let mut sorted: Vec<f64> = items.iter().filter_map(|x| x.f[by]).collect();
    sorted.sort_by(f64::total_cmp);
    let mid = f64::midpoint(sorted[449], sorted[450]);
    let mean = |u: &[f64], upper: bool| {
        let v: Vec<f64> = items
            .iter()
            .zip(u)
            .filter(|(x, _)| (x.f[by].unwrap() > mid) == upper)
            .map(|(_, &u)| u)
            .collect();
        v.iter().sum::<f64>() / v.len() as f64
    };
    let mut diff = 0.0;
    for _ in 0..200 {
        let u = plant(&items, by, 1.0, &strata(&items), &mut rng);
        diff += (mean(&u, true) - mean(&u, false)) / 200.0;
    }
    assert!((diff - 5.0).abs() < 0.2, "{diff}");
}

#[test]
fn a_send_at_no_bounce_print_ends_before_its_millisecond() {
    let (x, sig) = tape(1);
    // a resend that leaves 250 ms after the blow: no print at that millisecond
    let late = Signal {
        t_send: T + 300,
        ..sig
    };
    let m = marks(x.view(), late).expect("marks");
    assert!(m.no_bounce);
    assert_eq!(x.t[m.ks], T + 200);
    // the print of T + 300 is at the send: it is not read
    assert!(x.t[m.ks + 1] == T + 300);
}

#[test]
fn the_extreme_may_be_printed_before_the_blow_print() {
    let (mut x, sig) = tape(1);
    // the print 500 ms before the blow print already stands at the extreme
    let k = x.t.iter().position(|&t| t == T - 500).expect("the print");
    x.p[k] = BASE + 80_000;
    let sig = Signal {
        ext: BASE + 80_000,
        ..sig
    };
    let m = marks(x.view(), sig).expect("marks");
    assert!(m.ke < m.ib && m.ks > m.ib);
    assert!(own(x.view(), sig, m, true)[4].is_some());
}

#[test]
fn the_overshoot_is_counted_in_shares_of_two_percent() {
    use super::ahead::{overshoot, turns};
    // our way is down from 1 000 000: it goes to 960 000 and turns back by 2 %
    let p = [1_000_000, 990_000, 960_000, 970_000, 979_200, 900_000];
    let (over, ended) = overshoot(&p, 1_000_000.0, -1.0);
    assert!(ended && (over - 2.0).abs() < 1e-12);
    let (over, ended) = overshoot(&p[..3], 1_000_000.0, -1.0);
    assert!(!ended && (over - 2.0).abs() < 1e-12);
    // a fall of 2 % from the high is a turn down at 0.98 of the high; 2 % back up from the low is a turn up
    let p = [1_000_000, 1_010_000, 985_000, 975_000, 995_000];
    let down = turns(&p, -1.0);
    assert_eq!(down.len(), 1);
    assert!(down[0].0 == 2 && (down[0].1 - 1_010_000.0 * 0.98).abs() < 1e-6);
    let up = turns(&p, 1.0);
    assert_eq!(up.len(), 1);
    assert!(up[0].0 == 4 && (up[0].1 - 975_000.0 * 1.02).abs() < 1e-6);
}

#[test]
fn a_turn_after_a_smaller_blow_is_taken_only_from_2_5_to_4_percent() {
    use super::ahead::small_turn;
    // a rise of 3 % in half a second, 2 % back, then 2 % further down and a turn
    let t = [0, 1_000, 1_500, 1_600, 1_700, 1_800];
    let p = [
        1_000_000, 1_000_000, 1_030_000, 1_009_000, 989_000, 1_010_000,
    ];
    let (over, ended) = small_turn(&t, &p, 1_500, -1.0).expect("a turn");
    let line = 1_030_000.0 * 0.98;
    assert!(ended && (over - (1.0 - 989_000.0 / line) / 0.02).abs() < 1e-9);
    // the same blow of 5 % is not the smaller one
    let big = [
        1_000_000, 1_000_000, 1_050_000, 1_029_000, 1_009_000, 1_030_000,
    ];
    assert!(small_turn(&t, &big, 1_500, -1.0).is_none());
}

#[test]
fn the_bounce_is_never_a_print_before_the_blow_print() {
    let (mut x, sig) = tape(1);
    // the extreme stands before the blow, a print back from it shares the millisecond of the blow and comes first
    let k = x.t.iter().position(|&t| t == T - 500).expect("the print");
    x.p[k] = BASE + 80_000;
    let ib = x.t.iter().position(|&t| t == T).expect("the blow print");
    x.t.insert(ib, T);
    x.p.insert(ib, BASE + 30_000);
    x.v.insert(ib, 1.0);
    x.maker.insert(ib, true);
    x.p[ib + 1] = BASE + 55_000;
    let sig = Signal {
        t_send: T,
        ext: BASE + 80_000,
        ..sig
    };
    let m = marks(x.view(), sig).expect("marks");
    // nothing after the blow print of that millisecond bounces: the order left at no bounce print
    assert!(m.no_bounce);
}

#[test]
fn the_own_overshoot_starts_at_the_bounce_print_not_at_the_first_print_of_the_send() {
    // a rise to 10 600; in the millisecond of the send a print still at the top stands before the bounce print 10 380
    let t = [0, 1_000, 2_000, 2_000, 2_100, 2_200];
    let p = [10_000, 10_600, 10_600, 10_380, 10_100, 10_400];
    let signal = super::features::Signal {
        sd: -1,
        t_blow: 1_000,
        t_send: 2_000,
        ext: 10_600,
    };
    let (over, turned) = super::ahead::own_overshoot(&t, &p, signal);
    let level = 10_600.0 * 0.98;
    assert!(turned);
    assert!(
        (over - (1.0 - 10_100.0 / level) / 0.02).abs() < 1e-9,
        "{over}"
    );
}
