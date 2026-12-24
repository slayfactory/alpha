//! M1: which number the printed mark stands nearest to, the cap, the hours of the protected mode.

use super::data::{Coin, HOUR_MS};
use super::stats::{slot, val};
use alpha::wickwalk::num::f64_from_u64;
use anyhow::Result;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

/// Errors, %: bins of 0.001 up to 1 %, the last holds the rest.
const BINS: usize = 1001;
const NAMES: [&str; 7] = [
    "index x last ratio",
    "index",
    "index + mean gap 30 s",
    "index + mean gap 60 s",
    "last price",
    "median of index, +30 s, last",
    "median of index, +60 s, last",
];
const N: usize = NAMES.len();

/// A coin-hour of the index made of our futures: coin, hour, rows, moves of the index, of them a futures print, the largest mark step, steps of 1.000 and of 3.000.
type OwnHour = (String, i64, u32, u32, u32, f64, u32, u32);

#[derive(Clone)]
struct Cell {
    n: u64,
    same_ratio: u64,
    /// nearest of index / +30 / +60 / last price, on all rows and on rows where the ratio moved
    near: [u64; 4],
    near_moved: [u64; 4],
    moved: u64,
    /// rows within 0.01 % of each of the five, rows where the ratio moved
    hit: [u64; N],
    /// 30 s nearer than 60 s, of rows where the two differ by 0.01 % and more and the ratio moved
    thirty: [u64; 2],
    err: Vec<[u64; N]>,
}

impl Default for Cell {
    fn default() -> Cell {
        Cell {
            n: 0,
            same_ratio: 0,
            near: [0; 4],
            near_moved: [0; 4],
            moved: 0,
            hit: [0; N],
            thirty: [0; 2],
            err: vec![[0; N]; BINS],
        }
    }
}

#[derive(Default, Clone)]
struct Hour {
    rows: u32,
    moved: u32,
    /// moved rows whose index is a futures print exactly
    own: u32,
    max_step: f64,
    one: u32,
    three: u32,
}

#[derive(Default)]
pub struct Acc {
    cells: BTreeMap<(&'static str, usize), Cell>,
    /// steps of the mark at 1 % and 3 %: within 0.001 points of the level, and 0.002..0.004 below / above it
    cap: BTreeMap<(&'static str, u8, u8), u64>,
    rows: BTreeMap<&'static str, u64>,
    /// coin-hours with a step at a level
    one: BTreeSet<(String, i64)>,
    three: BTreeSet<(String, i64)>,
    one_twice: BTreeSet<(String, i64)>,
    protected: Vec<OwnHour>,
    hours: u64,
    still: BTreeMap<(&'static str, bool), u64>,
    /// steps of the index at 3 % and 5 %: just below, at, just above (0.002..0.022), and everything above the level
    icap: BTreeMap<(&'static str, u8, u8), u64>,
    /// coin -> index steps of 5.000, of them after another one
    five: BTreeMap<String, (u64, u64)>,
    one_hours: Vec<(String, i64, u32, f64, u32)>,
}

pub fn month(t: i64) -> &'static str {
    if t < 1_793_491_200_000 {
        "2026-10"
    } else if t < 1_796_083_200_000 {
        "2026-11"
    } else {
        "2026-12"
    }
}

const GAPS: [&str; 4] = [
    "gap under 0.3",
    "gap 0.3 - 1",
    "gap 1 - 5",
    "gap 5 and more",
];

fn gap_bin(g: f64) -> usize {
    if g < 0.3 {
        0
    } else if g < 1.0 {
        1
    } else if g < 5.0 {
        2
    } else {
        3
    }
}

fn err_bin(e: f64) -> usize {
    let mut lo = 0;
    let mut hi = BINS - 1;
    while lo < hi {
        let mid = (lo + hi) / 2;
        if e < f64_from_u64(u64::try_from(mid + 1).unwrap_or(0)) / 1000.0 {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    lo
}

impl Acc {
    fn hour_done(&mut self, sym: &str, hour: i64, h: &Hour) {
        if h.rows == 0 {
            return;
        }
        self.hours += 1;
        let key = (sym.to_string(), hour);
        if h.one > 0 {
            self.one.insert(key.clone());
        }
        if h.one > 1 {
            self.one_twice.insert(key.clone());
            self.one_hours.push((
                sym.to_string(),
                hour,
                h.one,
                h.max_step,
                h.own * 100 / h.moved.max(1),
            ));
        }
        if h.three > 0 {
            self.three.insert(key);
        }
        if h.rows >= 600 && h.moved >= 60 && h.own * 2 >= h.moved {
            self.protected.push((
                sym.to_string(),
                hour,
                h.rows,
                h.moved,
                h.own,
                h.max_step,
                h.one,
                h.three,
            ));
        }
    }

    pub fn coin(&mut self, c: &Coin) {
        let n = c.t.len();
        // running sums of futures - index over the rows with a price, and how many there are
        let mut sum = vec![0.0f64; n + 1];
        let mut have = vec![0u32; n + 1];
        for j in 0..n {
            let ok = val(&c.f[0], j) > 0;
            *slot(&mut sum, j + 1) = val(&sum, j) + if ok { c.fut(0, j) - c.index(j) } else { 0.0 };
            *slot(&mut have, j + 1) = val(&have, j) + u32::from(ok);
        }
        let mean = |j: usize, len: usize| -> Option<f64> {
            if usize::try_from(val(&c.run, j)).unwrap_or(0) + 1 < len || j + 1 < len {
                return None;
            }
            let k = val(&have, j + 1) - val(&have, j + 1 - len);
            (usize::try_from(k).unwrap_or(0) * 10 >= len * 9)
                .then(|| (val(&sum, j + 1) - val(&sum, j + 1 - len)) / f64::from(k))
        };
        let mut hour = Hour::default();
        let mut at = val(&c.t, 0) / HOUR_MS;
        for j in 1..n {
            let h = val(&c.t, j) / HOUR_MS;
            if h != at {
                self.hour_done(&c.name, at, &hour);
                hour = Hour::default();
                at = h;
            }
            let mo = month(val(&c.t, j));
            *self.rows.entry(mo).or_default() += 1;
            hour.rows += 1;
            if val(&c.run, j) == 0 {
                continue;
            }
            let step = (c.mark(j) / c.mark(j - 1) - 1.0).abs() * 100.0;
            hour.max_step = hour.max_step.max(step);
            for (level, value) in [(1u8, 1.0), (3u8, 3.0)] {
                let d = step - value;
                let slot = if d.abs() <= 0.001 {
                    Some(1u8)
                } else if (-0.004..-0.002).contains(&d) {
                    Some(0)
                } else if (0.002..0.004).contains(&d) {
                    Some(2)
                } else {
                    None
                };
                if let Some(s) = slot {
                    *self.cap.entry((mo, level, s)).or_default() += 1;
                }
                if d.abs() <= 0.001 {
                    if level == 1 {
                        hour.one += 1;
                    } else {
                        hour.three += 1;
                    }
                }
            }
            *self
                .still
                .entry((mo, val(&c.i, j) == val(&c.i, j - 1)))
                .or_default() += 1;
            let istep = (c.index(j) / c.index(j - 1) - 1.0).abs() * 100.0;
            for level in [3u8, 5] {
                let d = istep - f64::from(level);
                let slot = if d.abs() <= 0.001 {
                    Some(1u8)
                } else if (-0.022..-0.002).contains(&d) {
                    Some(0)
                } else if (0.002..0.022).contains(&d) {
                    Some(2)
                } else if d > 0.001 {
                    Some(3)
                } else {
                    None
                };
                if let Some(s) = slot {
                    *self.icap.entry((mo, level, s)).or_default() += 1;
                }
                if level == 5 && d.abs() <= 0.001 {
                    let e = self.five.entry(c.name.clone()).or_default();
                    e.0 += 1;
                    e.1 += u64::from(
                        val(&c.i, j - 1) != val(&c.i, j)
                            && val(&c.run, j) > 1
                            && ((c.index(j - 1) / c.index(j - 2) - 1.0).abs() * 100.0 - 5.0).abs()
                                <= 0.001,
                    );
                }
            }
            if val(&c.i, j) != val(&c.i, j - 1) {
                hour.moved += 1;
                if c.f.iter().any(|col| val(col.as_slice(), j) == val(&c.i, j)) {
                    hour.own += 1;
                }
            }
            let (Some(g30), Some(g60)) = (mean(j, 30), mean(j, 60)) else {
                continue;
            };
            if val(&c.f[0], j) <= 0 {
                continue;
            }
            let (m, i, f) = (c.mark(j), c.index(j), c.fut(0, j));
            let ratio = c.mark(j - 1) / c.index(j - 1);
            let med3 = |a: f64, b: f64, c: f64| a.max(b).min(a.min(b).max(c));
            let cand = [
                i * ratio,
                i,
                i + g30,
                i + g60,
                f,
                med3(i, i + g30, f),
                med3(i, i + g60, f),
            ];
            let e = cand.map(|p| (p / m - 1.0).abs() * 100.0);
            let cell = self
                .cells
                .entry((mo, gap_bin((f / i - 1.0).abs() * 100.0)))
                .or_default();
            cell.n += 1;
            let moved = (m / i - ratio).abs() >= 2e-5;
            cell.same_ratio += u64::from(!moved);
            let best = (1..5)
                .min_by(|&x, &y| val(&e, x).total_cmp(&val(&e, y)))
                .unwrap_or(1)
                - 1;
            *slot(&mut cell.near, best) += 1;
            if moved {
                cell.moved += 1;
                *slot(&mut cell.near_moved, best) += 1;
                for k in 0..N {
                    *slot(&mut cell.hit, k) += u64::from(val(&e, k) <= 0.01);
                }
                if ((cand[2] - cand[3]) / m).abs() >= 1e-4 {
                    *slot(&mut cell.thirty, usize::from(e[2] > e[3])) += 1;
                }
            }
            for k in 0..N {
                *slot(slot(&mut cell.err, err_bin(val(&e, k))).as_mut_slice(), k) += 1;
            }
        }
        self.hour_done(&c.name, at, &hour);
    }

    pub fn merge(&mut self, o: Acc) {
        for (k, v) in o.cells {
            let c = self.cells.entry(k).or_default();
            c.n += v.n;
            c.same_ratio += v.same_ratio;
            c.moved += v.moved;
            for x in 0..4 {
                *slot(&mut c.near, x) += val(&v.near, x);
                *slot(&mut c.near_moved, x) += val(&v.near_moved, x);
            }
            for x in 0..N {
                *slot(&mut c.hit, x) += val(&v.hit, x);
            }
            for x in 0..2 {
                *slot(&mut c.thirty, x) += val(&v.thirty, x);
            }
            for (a, b) in c.err.iter_mut().zip(&v.err) {
                for x in 0..N {
                    *slot(a.as_mut_slice(), x) += val(b.as_slice(), x);
                }
            }
        }
        for (k, v) in o.cap {
            *self.cap.entry(k).or_default() += v;
        }
        for (k, v) in o.rows {
            *self.rows.entry(k).or_default() += v;
        }
        self.one.extend(o.one);
        self.three.extend(o.three);
        self.one_twice.extend(o.one_twice);
        self.protected.extend(o.protected);
        self.hours += o.hours;
        for (k, v) in o.still {
            *self.still.entry(k).or_default() += v;
        }
        for (k, v) in o.icap {
            *self.icap.entry(k).or_default() += v;
        }
        for (k, v) in o.five {
            let e = self.five.entry(k).or_default();
            e.0 += v.0;
            e.1 += v.1;
        }
        self.one_hours.extend(o.one_hours);
    }

    pub fn write(&mut self, out: &Path) -> Result<()> {
        let share = |a: u64, b: u64| f64_from_u64(a) / f64_from_u64(b.max(1));
        let mut s = String::from("month\tgap\trows\tratio_same\tnear_index\tnear_30\tnear_60\tnear_last\trows_ratio_moved\tm_near_index\tm_near_30\tm_near_60\tm_near_last");
        for name in NAMES {
            let _ = write!(s, "\twithin001_{name}");
        }
        for name in NAMES {
            let _ = write!(s, "\tmedian_err_{name}");
        }
        s.push_str("\t30_nearer_than_60\tn_30_60\n");
        for (&(mo, g), c) in &self.cells {
            let _ = write!(
                s,
                "{mo}\t{}\t{}\t{:.3}",
                val(&GAPS, g),
                c.n,
                share(c.same_ratio, c.n)
            );
            for x in c.near {
                let _ = write!(s, "\t{:.3}", share(x, c.n));
            }
            let _ = write!(s, "\t{}", c.moved);
            for x in c.near_moved {
                let _ = write!(s, "\t{:.3}", share(x, c.moved));
            }
            for x in c.hit {
                let _ = write!(s, "\t{:.3}", share(x, c.moved));
            }
            for k in 0..N {
                let mut seen = 0;
                let at = c.err.iter().position(|b| {
                    seen += val(b.as_slice(), k);
                    seen * 2 >= c.n
                });
                let _ = write!(
                    s,
                    "\t{:.3}",
                    f64_from_u64(u64::try_from(at.unwrap_or(0)).unwrap_or(0)) / 1000.0
                );
            }
            let both = c.thirty[0] + c.thirty[1];
            let _ = writeln!(s, "\t{:.3}\t{both}", share(c.thirty[0], both));
        }
        std::fs::write(out.join("m1-nearest.tsv"), s)?;
        let mut s = String::from("month\trows\tlevel\tbelow\tat\tabove\n");
        for (mo, rows) in &self.rows {
            for level in [1u8, 3] {
                let g = |x: u8| self.cap.get(&(*mo, level, x)).copied().unwrap_or(0);
                let _ = writeln!(s, "{mo}\t{rows}\t{level}\t{}\t{}\t{}", g(0), g(1), g(2));
            }
        }
        let coins = |set: &BTreeSet<(String, i64)>| {
            set.iter()
                .map(|x| x.0.as_str())
                .collect::<BTreeSet<_>>()
                .len()
        };
        let _ = writeln!(s, "# coin-hours {}; with a 3.000 step {} ({} coins); with a 1.000 step {} ({} coins); with two and more 1.000 steps {} ({} coins)", self.hours, self.three.len(), coins(&self.three), self.one.len(), coins(&self.one), self.one_twice.len(), coins(&self.one_twice));
        std::fs::write(out.join("m1-cap.tsv"), s)?;
        let mut s = String::from("month\tlevel\tjust_below\tat\tjust_above\tall_above\n");
        for mo in self.rows.keys() {
            for level in [3u8, 5] {
                let g = |x: u8| self.icap.get(&(*mo, level, x)).copied().unwrap_or(0);
                let _ = writeln!(
                    s,
                    "{mo}\t{level}\t{}\t{}\t{}\t{}",
                    g(0),
                    g(1),
                    g(2),
                    g(2) + g(3)
                );
            }
        }
        for mo in self.rows.keys() {
            let g = |x: bool| self.still.get(&(*mo, x)).copied().unwrap_or(0);
            let _ = writeln!(
                s,
                "# {mo}: share of rows with the index unchanged {:.3}",
                share(g(true), g(true) + g(false))
            );
        }
        let mut five: Vec<_> = self.five.iter().collect();
        five.sort_by(|a, b| b.1 .0.cmp(&a.1 .0).then(a.0.cmp(b.0)));
        let _ = writeln!(
            s,
            "# index steps of exactly 5.000: {} on {} coins, after another one {}; most {:?}",
            five.iter().map(|x| x.1 .0).sum::<u64>(),
            five.len(),
            five.iter().map(|x| x.1 .1).sum::<u64>(),
            five.iter().take(8).collect::<Vec<_>>()
        );
        std::fs::write(out.join("m1-index-steps.tsv"), s)?;
        self.one_hours.sort_by(|a, b| (&a.0, a.1).cmp(&(&b.0, b.1)));
        let mut s =
            String::from("sym\tutc_hour\tsteps_1\tmax_mark_step\tindex_futures_print_pct\n");
        for p in &self.one_hours {
            let at = chrono::DateTime::from_timestamp_millis(p.1 * HOUR_MS)
                .map_or_else(String::new, |d| d.format("%Y-%m-%d %H").to_string());
            let _ = writeln!(s, "{}\t{at}\t{}\t{:.4}\t{}", p.0, p.2, p.3, p.4);
        }
        std::fs::write(out.join("m1-one-hours.tsv"), s)?;
        self.protected.sort_by(|a, b| (&a.0, a.1).cmp(&(&b.0, b.1)));
        let mut s = String::from("sym\tutc_hour\trows\tindex_moved\tof_them_a_futures_print\tmax_mark_step\tsteps_1\tsteps_3\n");
        for p in &self.protected {
            let at = chrono::DateTime::from_timestamp_millis(p.1 * HOUR_MS)
                .map_or_else(String::new, |d| d.format("%Y-%m-%d %H").to_string());
            let _ = writeln!(
                s,
                "{}\t{at}\t{}\t{}\t{}\t{:.4}\t{}\t{}",
                p.0, p.2, p.3, p.4, p.5, p.6, p.7
            );
        }
        std::fs::write(out.join("m1-own-index-hours.tsv"), s)?;
        let held: Vec<_> = self.protected.iter().filter(|p| p.5 <= 1.001).collect();
        let names: BTreeSet<&str> = self.protected.iter().map(|p| p.0.as_str()).collect();
        let held_names: BTreeSet<&str> = held.iter().map(|p| p.0.as_str()).collect();
        std::fs::write(
            out.join("m1-own-index.txt"),
            format!(
                "coin-hours {}\nindex is a futures print in half and more of its moves: {} coin-hours, {} coins\n  of them the mark never moves over 1.001 % a row: {} coin-hours, {} coins; with a step of 1.000: {}\n",
                self.hours,
                self.protected.len(),
                names.len(),
                held.len(),
                held_names.len(),
                held.iter().filter(|p| p.6 > 0).count()
            ),
        )?;
        Ok(())
    }
}
