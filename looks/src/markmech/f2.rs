//! F2: the next row from our own futures' part of the index: the row before, plus today's weight x the change of the futures' gap (held at 5 % or not).

use super::data::{Coin, OFF};
use super::stats::{item, quantile, val, Boot};
use alpha::wickwalk::num::{f64_from_u64, f64_from_usize};
use anyhow::Result;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

/// (target, weights, rows, forecast, ms before the stamp)
type Key = (&'static str, &'static str, &'static str, &'static str, i64);

#[derive(Default, Clone, Copy)]
struct Sum {
    n: u64,
    /// errors and moves, % of the last value
    err: f64,
    mv: f64,
    /// rows where the forecast moves and the row moves; of them the same way
    both: u64,
    same: u64,
}

impl Sum {
    fn add(&mut self, last: f64, guess: f64, real: f64) {
        self.n += 1;
        self.err += (guess - real).abs() / last * 100.0;
        self.mv += (real - last).abs() / last * 100.0;
        let (g, r) = (guess - last, real - last);
        if g.abs() > last * 1e-7 && r.abs() > last * 1e-7 {
            self.both += 1;
            self.same += u64::from((g > 0.0) == (r > 0.0));
        }
    }
}

#[derive(Default)]
pub struct Acc {
    /// by key, one sum a coin-day
    days: BTreeMap<Key, Vec<Sum>>,
}

impl Acc {
    pub fn coin(&mut self, c: &Coin) {
        let Some(w) = c.w.filter(|w| *w > 0.0) else {
            return;
        };
        let group = if w < 0.25 {
            "own under 0.25"
        } else {
            "own 0.25+"
        };
        let n = c.t.len();
        let mut day: BTreeMap<Key, Sum> = BTreeMap::new();
        let mut at = val(&c.t, 0) / 86_400_000;
        let mut ratio = 0.0;
        for j in 1..n {
            let d = val(&c.t, j) / 86_400_000;
            if d != at {
                for (k, v) in std::mem::take(&mut day) {
                    self.days.entry(k).or_default().push(v);
                }
                at = d;
            }
            if val(&c.run, j - 1) == 0 || val(&c.run, j) == 0 {
                ratio = 0.0;
                continue;
            }
            // the last ratio mark / index of a row that did not stand at the cap, known from the row before
            let capped = ((c.mark(j - 1) / c.mark(j - 2) - 1.0).abs() - 0.03).abs() < 5e-5;
            if !capped || ratio <= 0.0 {
                ratio = c.mark(j - 1) / c.index(j - 1);
            }
            let (i0, i1, m0, m1) = (c.index(j - 1), c.index(j), c.mark(j - 1), c.mark(j));
            let cap = |p: f64| p.clamp(m0 * 0.97, m0 * 1.03);
            let catch = cap(i0 * ratio);
            let moved_i = (i1 / i0 - 1.0).abs() >= 0.003;
            let moved_m = (m1 / m0 - 1.0).abs() >= 0.003;
            for (x, &off) in OFF.iter().enumerate() {
                if val(item(&c.f, x).as_slice(), j) <= 0
                    || val(item(&c.f, x).as_slice(), j - 1) <= 0
                {
                    continue;
                }
                let (now, was) = (c.fut(x, j) / i0 - 1.0, c.fut(x, j - 1) / i0 - 1.0);
                let held = i0 * (1.0 + w * (now.clamp(-0.05, 0.05) - was.clamp(-0.05, 0.05)));
                let free = i0 * (1.0 + w * (now - was));
                for (how, guess) in [("held at 5", held), ("not held", free)] {
                    let mark = cap(guess * ratio);
                    let rows = [
                        ("index", "all", true, i0, guess, i1),
                        ("index", "the row moves 0.3+", moved_i, i0, guess, i1),
                        (
                            "index",
                            "foretold 0.3+",
                            (guess / i0 - 1.0).abs() >= 0.003,
                            i0,
                            guess,
                            i1,
                        ),
                        (
                            "index",
                            "futures 5+ off the last index",
                            now.abs() >= 0.05,
                            i0,
                            guess,
                            i1,
                        ),
                        ("mark", "all", true, m0, mark, m1),
                        ("mark", "the row moves 0.3+", moved_m, m0, mark, m1),
                        (
                            "mark",
                            "foretold 0.3+",
                            (mark / m0 - 1.0).abs() >= 0.003,
                            m0,
                            mark,
                            m1,
                        ),
                    ];
                    for (target, subset, is, last, guess, real) in rows {
                        if is {
                            for g in [group, "own any"] {
                                day.entry((target, g, subset, how, off))
                                    .or_default()
                                    .add(last, guess, real);
                            }
                        }
                    }
                }
            }
            // the guess from the printed row alone: index x last ratio, at most 3 %
            for (subset, is) in [
                ("all", true),
                ("the row moves 0.3+", moved_m),
                ("foretold 0.3+", (catch / m0 - 1.0).abs() >= 0.003),
            ] {
                if is {
                    for g in [group, "own any"] {
                        day.entry(("mark", g, subset, "catch-up alone", -1))
                            .or_default()
                            .add(m0, catch, m1);
                    }
                }
            }
        }
        for (k, v) in day {
            self.days.entry(k).or_default().push(v);
        }
    }

    pub fn merge(&mut self, o: Acc) {
        for (k, v) in o.days {
            self.days.entry(k).or_default().extend(v);
        }
    }

    pub fn write(&mut self, out: &Path) -> Result<()> {
        let mut s = String::from("target\tweights\trows\tforecast\tms_before_stamp\tn\tcoin_days\tforetold\tlo\thi\tright_way_of_100\tn_both_move\tmean_move_pct\n");
        for (k, v) in &mut self.days {
            v.sort_by(|a, b| a.mv.total_cmp(&b.mv).then(a.err.total_cmp(&b.err)));
            let mut t = Sum::default();
            for x in v.iter() {
                t.n += x.n;
                t.err += x.err;
                t.mv += x.mv;
                t.both += x.both;
                t.same += x.same;
            }
            let mut boot = Boot::new();
            let mut draws: Vec<f64> = (0..200)
                .map(|_| {
                    let (mut e, mut m) = (0.0, 0.0);
                    for _ in 0..v.len() {
                        let x = val(v, boot.below(v.len()));
                        e += x.err;
                        m += x.mv;
                    }
                    1.0 - e / m
                })
                .collect();
            let _ = writeln!(
                s,
                "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.3}\t{:.3}\t{:.3}\t{:.1}\t{}\t{:.4}",
                k.0,
                k.1,
                k.2,
                k.3,
                k.4,
                t.n,
                v.len(),
                1.0 - t.err / t.mv,
                quantile(&mut draws, 0.025),
                quantile(&mut draws, 0.975),
                100.0 * f64_from_u64(t.same) / f64_from_u64(t.both.max(1)),
                t.both,
                t.mv / f64_from_usize(usize::try_from(t.n).unwrap_or(1).max(1)),
            );
        }
        std::fs::write(out.join("f2.tsv"), s)?;
        Ok(())
    }
}
