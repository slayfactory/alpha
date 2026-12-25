//! The label, the word, the eight rows without a word, the attack and the row of the end. The difference seen at 80 of 100 is printed before the word.

use super::data::{load, stick_rows, Data};
use super::stats::{band, dealt, part, Item};
use super::{Args, Blow, Print, Seen, DAY};
use alpha::wickwalk::num::{f64_from_i64, f64_from_usize};
use anyhow::Result;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

/// After `t`: a new extreme 1 % beyond the extreme at `t` comes before 2 % back from the running extreme, within 60 s.
pub fn goes_on(tape: &[Print], t0: i64, t: i64, dir: i64) -> bool {
    let d = if dir > 0 { 1.0 } else { -1.0 };
    let mut at = f64::NAN;
    for x in tape
        .iter()
        .skip_while(|x| x.t < t0)
        .take_while(|x| x.t <= t)
    {
        if at.is_nan() || d * (x.p - at) > 0.0 {
            at = x.p;
        }
    }
    let mut run = at;
    for x in tape
        .iter()
        .skip_while(|x| x.t <= t)
        .take_while(|x| x.t <= t + 60_000)
    {
        if d * (x.p - at) >= 0.01 * at - 1e-9 * at {
            return true;
        }
        if d * (x.p - run) > 0.0 {
            run = x.p;
        } else if d * (run - x.p) >= 0.02 * run - 1e-9 * run {
            return false;
        }
    }
    false
}

struct One<'a> {
    i: usize,
    b: &'a Blow,
    s: &'a Seen,
    on: bool,
}

#[derive(Clone, Copy)]
enum Size {
    /// the stick's size (the page's)
    Stick,
    /// the time it took to travel 5 %: known at `t`
    Speed,
}

/// A row flag of one blow: `None` = the blow is not in this comparison.
type Flag<'f> = dyn Fn(&One) -> Option<bool> + 'f;

struct Cells {
    size: usize,
    push: usize,
    by: Size,
}

const PAGE: Cells = Cells {
    size: 3,
    push: 3,
    by: Size::Stick,
};

fn coin_day(coin: &str, t: i64) -> u64 {
    coin.bytes()
        .chain(t.div_euclid(DAY).to_le_bytes())
        .fold(0xcbf2_9ce4_8422_2325, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)
        })
}

fn items(all: &[One], flag: &Flag, c: &Cells) -> (Vec<Item>, Vec<usize>) {
    let took: Vec<(usize, bool)> = all
        .iter()
        .enumerate()
        .filter_map(|(k, o)| flag(o).map(|f| (k, f)))
        .collect();
    let size = |o: &One| match c.by {
        Size::Stick => o.b.size,
        Size::Speed => -f64_from_i64(o.s.t - o.b.t0),
    };
    let pick = |k: usize| all.get(k);
    let mut sizes: Vec<f64> = took
        .iter()
        .filter_map(|&(k, _)| pick(k).map(size))
        .collect();
    let mut pushes: Vec<f64> = took
        .iter()
        .filter_map(|&(k, _)| pick(k).map(|o| o.s.push))
        .collect();
    sizes.sort_by(f64::total_cmp);
    pushes.sort_by(f64::total_cmp);
    let out = took
        .iter()
        .filter_map(|&(k, with)| pick(k).map(|o| (o, with)))
        .map(|(o, with)| Item {
            x: f64::from(u8::from(o.on)),
            n: 1.0,
            with,
            cell: part(&sizes, size(o), c.size) * 100 + part(&pushes, o.s.push, c.push),
            coin_day: coin_day(&o.b.coin, o.b.t0),
            block: super::block(o.b.day()),
        })
        .collect();
    (out, took.iter().map(|x| x.0).collect())
}

fn top(
    at: &[usize],
    items: &[Item],
    all: &[One],
    key: impl Fn(&Blow) -> String,
) -> (String, usize, usize) {
    let mut m: BTreeMap<String, usize> = BTreeMap::new();
    let mut n = 0;
    for (&k, i) in at.iter().zip(items) {
        if i.with {
            if let Some(o) = all.get(k) {
                *m.entry(key(o.b)).or_default() += 1;
                n += 1;
            }
        }
    }
    let best = m
        .into_iter()
        .max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(&a.0)))
        .unwrap_or_default();
    (best.0, best.1, n)
}

const HEAD: &str = "comparison\tblows with\tgo on %\tblows without\tgo on %\tdifference at equal cells, points\tband lo\tband hi\tseen at 80 of 100\tlargest day of the with-blows\tlargest coin";

fn line(s: &mut String, name: &str, all: &[One], flag: &Flag, c: &Cells) -> Result<()> {
    let (items, at) = items(all, flag, c);
    let share = |w: bool| {
        let v: Vec<&Item> = items.iter().filter(|i| i.with == w).collect();
        (
            v.len(),
            100.0 * v.iter().map(|i| i.x).sum::<f64>() / f64_from_usize(v.len()),
        )
    };
    let ((n1, p1), (n0, p0)) = (share(true), share(false));
    let b = band(&items);
    let blind = band(&dealt(&items));
    let day = top(&at, &items, all, |b| format!("{}", b.day() - super::D0 + 1));
    let coin = top(&at, &items, all, |b| b.coin.clone());
    writeln!(s, "{name}\t{n1}\t{p1:.1}\t{n0}\t{p0:.1}\t{:+.1}\t{:+.1}\t{:+.1}\t{:.1}\tday {} of Oct+: {} of {n1}\t{}: {} of {n1}", 100.0 * b.d, 100.0 * b.lo, 100.0 * b.hi, 100.0 * blind.seen(), day.0, day.1, coin.0, coin.1)?;
    Ok(())
}

/// Which rows count: the venues, the age window before `t`, and which of them.
struct Pick<'a> {
    d: &'a Data,
    flip: &'a [usize],
}

impl Pick<'_> {
    fn covered(&self, o: &One, venues: &[usize]) -> Vec<usize> {
        venues
            .iter()
            .copied()
            .filter(|&v| v == 0 || self.d.venue(o.i, v).has)
            .collect()
    }
    /// Times of the stick's rows of the covered venues whose exchange time is in `(t - 5 s, t - lag]`.
    fn times(&self, o: &One, venues: &[usize], lag: i64) -> Vec<(usize, i64, i64, f64)> {
        let t = o.s.t;
        let mut out = Vec::new();
        for v in self.covered(o, venues) {
            let x = self.d.venue(o.i, v);
            out.extend(
                stick_rows(x, v, self.flip, o.b.dir, t - 5000, t - lag)
                    .map(|r| (v, r.t, r.recv, x.usd(r))),
            );
        }
        out
    }
    fn flag(&self, o: &One, venues: &[usize], lag: i64) -> Option<bool> {
        (!self.covered(o, venues).is_empty()).then(|| !self.times(o, venues, lag).is_empty())
    }
    /// The venue's own price had moved under 1 % from its price a second before `t0` when the row came.
    fn early(&self, o: &One, v: usize, row: i64) -> Option<bool> {
        let d = if o.b.dir > 0 { 1.0 } else { -1.0 };
        let (from, at) = if v == 0 {
            let p = |t: i64| {
                let k = o.s.tape.partition_point(|x| x.t <= t);
                o.s.tape.get(..k).and_then(<[Print]>::last).map(|x| x.p)
            };
            (p(o.b.t0 - 1000)?, p(row)?)
        } else {
            let x = self.d.venue(o.i, v);
            (x.price_at(o.b.t0 - 1000)?, x.price_at(row)?)
        };
        Some(d * (at - from) < 0.01 * from)
    }
}

/// One blow's moments for the row of the end: (silent after forced rows, silent on Binance) by way travelled.
fn moments(o: &One, forced: &[i64], last: i64) -> Vec<(u32, bool, bool, bool)> {
    let d = if o.b.dir > 0 { 1.0 } else { -1.0 };
    let tape = &o.s.tape;
    let mut out = Vec::new();
    let end = last;
    let mut k = tape.partition_point(|x| x.t < o.b.t0);
    let (mut ext, mut last_own) = (f64::NAN, None::<i64>);
    let mut m = o.s.t;
    while m <= end {
        while let Some(&x) = tape.get(k).filter(|x| x.t <= m) {
            if ext.is_nan() || d * (x.p - ext) > 0.0 {
                ext = x.p;
            }
            if x.sell == (o.b.dir < 0) {
                last_own = Some(x.t);
            }
            k += 1;
        }
        let way = d * (ext - o.b.ref_px) / o.b.ref_px;
        let cell = u32::from(way >= 0.06) + u32::from(way >= 0.08);
        let seen = forced.partition_point(|&t| t <= m - 60);
        let silent_forced = forced
            .get(..seen)
            .and_then(<[i64]>::last)
            .is_some_and(|&t| t <= m - 560);
        let silent_own = last_own.is_some_and(|t| t <= m - 500);
        let held = !tape
            .iter()
            .skip(k)
            .take_while(|x| x.t <= m + 10_000)
            .any(|x| d * (x.p - ext) > 0.005 * ext);
        out.push((cell, silent_forced, silent_own, held));
        m += 100;
    }
    out
}

#[allow(clippy::too_many_lines)]
pub fn run(a: &Args) -> Result<()> {
    let d = load(a)?;
    let all: Vec<One> = d
        .blows
        .list
        .iter()
        .filter(|b| b.open)
        .enumerate()
        .filter_map(|(i, b)| {
            d.seen_of(i).map(|s| One {
                i,
                b,
                s,
                on: goes_on(&s.tape, b.t0, s.t, b.dir),
            })
        })
        .collect();
    let p = Pick {
        d: &d,
        flip: &a.flip,
    };
    let mut s = String::new();
    writeln!(
        s,
        "open blows with a print 5 % away: {}; go on: {} ({:.1} %)",
        all.len(),
        all.iter().filter(|o| o.on).count(),
        100.0 * f64_from_usize(all.iter().filter(|o| o.on).count()) / f64_from_usize(all.len())
    )?;

    writeln!(s, "\n## known at t without any row: share that goes on by the time from t0 to the first print 5 % away (described, not pre-registered)")?;
    for (name, lo, hi) in [
        ("under 10 ms", 0, 10),
        ("10 - 100 ms", 10, 100),
        ("100 ms - 1 s", 100, 1000),
        ("1 - 5 s", 1000, 5000),
        ("5 s and more", 5000, i64::MAX),
    ] {
        let v: Vec<&One> = all
            .iter()
            .filter(|o| (lo..hi).contains(&(o.s.t - o.b.t0)))
            .collect();
        let days: BTreeSet<u64> = v.iter().map(|o| coin_day(&o.b.coin, o.b.t0)).collect();
        writeln!(
            s,
            "{name}\tblows {}\tcoin-days {}\tgo on {:.1} %",
            v.len(),
            days.len(),
            100.0 * f64_from_usize(v.iter().filter(|o| o.on).count())
                / f64_from_usize(v.len().max(1))
        )?;
    }
    // the time to 5 % by itself, with its band at equal push, by month; and the rows before the stick among the fast ones only
    writeln!(s, "{HEAD}")?;
    line(
        &mut s,
        "100 ms and more to 5 % against under 100 ms, cells push",
        &all,
        &|o| Some(o.s.t - o.b.t0 >= 100),
        &Cells {
            size: 1,
            push: 3,
            by: Size::Stick,
        },
    )?;
    for (month, lo, hi) in [
        ("October", 0, 31),
        ("November", 31, 61),
        ("1 - 18 December", 61, 79),
    ] {
        for (name, slow) in [("under 100 ms", false), ("100 ms and more", true)] {
            let v: Vec<&One> = all
                .iter()
                .filter(|o| {
                    (lo..hi).contains(&(o.b.day() - super::D0)) && (o.s.t - o.b.t0 >= 100) == slow
                })
                .collect();
            writeln!(
                s,
                "{month}, {name}\tblows {}\tgo on {:.1} %",
                v.len(),
                100.0 * f64_from_usize(v.iter().filter(|o| o.on).count())
                    / f64_from_usize(v.len().max(1))
            )?;
        }
    }
    for (name, venues) in [
        ("any of the three", vec![1usize, 2, 3]),
        ("Binance own", vec![0]),
    ] {
        line(
            &mut s,
            &format!("under 100 ms to 5 %: rows all before t0 against no row, {name}"),
            &all,
            &|o| {
                if o.s.t - o.b.t0 >= 100 || p.flag(o, &venues, 60).is_none() {
                    return None;
                }
                let rows = p.times(o, &venues, 60);
                if rows.is_empty() {
                    return Some(false);
                }
                rows.iter().all(|x| x.1 < o.b.t0).then_some(true)
            },
            &PAGE,
        )?;
    }
    let okx: &Flag = &|o| p.flag(o, &[1], 60);
    let (w, _) = items(&all, okx, &PAGE);
    let (n1, n0) = (
        w.iter().filter(|i| i.with).count(),
        w.iter().filter(|i| !i.with).count(),
    );
    let seen = band(&dealt(&w)).seen();
    let gate = n1 >= 100 && n0 >= 100;
    writeln!(s, "\n## gate and power (told before the word)\nblows on coins of OKX: with a row {n1}, without {n0}; gate 100 and 100: {}\ndifference seen at 80 of 100 (rows dealt at random inside the cells): {:.1} points; the word asks 8", if gate { "holds" } else { "not held" }, 100.0 * seen)?;

    if gate {
        let b = band(&w);
        writeln!(
            s,
            "\n## the word: «forced closing on OKX feeds the stick»\n{HEAD}"
        )?;
        line(
            &mut s,
            "OKX row in (t-5s, t-60ms], cells size x push",
            &all,
            okx,
            &PAGE,
        )?;
        writeln!(
            s,
            "word: {} (difference {:+.1} points of 8 asked, band from {:+.1})",
            if 100.0 * b.d >= 8.0 && b.lo > 0.0 {
                "yes"
            } else {
                "not shown"
            },
            100.0 * b.d,
            100.0 * b.lo
        )?;
    } else {
        writeln!(s, "word: not read (the count is the answer)")?;
    }

    writeln!(s, "\n## the rows without a word\n{HEAD}")?;
    line(&mut s, "Bybit row", &all, &|o| p.flag(o, &[2], 60), &PAGE)?;
    line(&mut s, "Bitget row", &all, &|o| p.flag(o, &[3], 60), &PAGE)?;
    let trio = [1, 2, 3];
    line(
        &mut s,
        "any of OKX / Bybit / Bitget",
        &all,
        &|o| p.flag(o, &trio, 60),
        &PAGE,
    )?;
    line(
        &mut s,
        "Binance's own row",
        &all,
        &|o| p.flag(o, &[0], 60),
        &PAGE,
    )?;
    let usd = |o: &One| {
        p.times(o, &trio, 60)
            .iter()
            .map(|x| x.3)
            .filter(|x| x.is_finite())
            .sum::<f64>()
    };
    let mut sums: Vec<f64> = all
        .iter()
        .filter(|o| p.flag(o, &trio, 60) == Some(true))
        .map(usd)
        .collect();
    sums.sort_by(f64::total_cmp);
    for k in 0..3u32 {
        let lo = sums
            .get(sums.len() * usize::try_from(k).unwrap_or(0) / 3)
            .copied()
            .unwrap_or(f64::NAN);
        line(
            &mut s,
            &format!(
                "$ of the three, third {} (from {lo:.0} $) against no row",
                k + 1
            ),
            &all,
            &|o| match p.flag(o, &trio, 60)? {
                false => Some(false),
                true => (part(&sums, usd(o), 3) == k).then_some(true),
            },
            &PAGE,
        )?;
    }
    for (name, fresh) in [
        ("last row under 0.5 s old against no row", true),
        ("last row 0.5 - 5 s old against no row", false),
    ] {
        line(
            &mut s,
            name,
            &all,
            &|o| match p.flag(o, &trio, 60)? {
                false => Some(false),
                true => {
                    let last = p.times(o, &trio, 60).iter().map(|x| x.1).max()?;
                    ((o.s.t - last < 500) == fresh).then_some(true)
                }
            },
            &PAGE,
        )?;
    }
    line(
        &mut s,
        "last row under 0.5 s against 0.5 - 5 s",
        &all,
        &|o| {
            let last = p.times(o, &trio, 60).iter().map(|x| x.1).max()?;
            Some(o.s.t - last < 500)
        },
        &PAGE,
    )?;
    line(
        &mut s,
        "live list (price step < 0.01 %), OKX row",
        &all,
        &|o| (o.b.step_pct < 0.01).then(|| p.flag(o, &[1], 60)).flatten(),
        &PAGE,
    )?;
    line(
        &mut s,
        "live list, any of the three",
        &all,
        &|o| {
            (o.b.step_pct < 0.01)
                .then(|| p.flag(o, &trio, 60))
                .flatten()
        },
        &PAGE,
    )?;
    for (name, way) in [("rises", 1), ("falls", -1)] {
        line(
            &mut s,
            &format!("{name}, OKX row"),
            &all,
            &|o| (o.b.dir == way).then(|| p.flag(o, &[1], 60)).flatten(),
            &PAGE,
        )?;
        line(
            &mut s,
            &format!("{name}, any of the three"),
            &all,
            &|o| (o.b.dir == way).then(|| p.flag(o, &trio, 60)).flatten(),
            &PAGE,
        )?;
    }

    for (who, venues) in [
        ("OKX", vec![1usize]),
        ("any of the three", trio.to_vec()),
        ("Binance own", vec![0]),
    ] {
        writeln!(s, "\n## attack: {who}\n{HEAD}")?;
        let base: &Flag = &|o| p.flag(o, &venues, 60);
        for (name, c) in [
            (
                "no cells (raw shares)",
                Cells {
                    size: 1,
                    push: 1,
                    by: Size::Stick,
                },
            ),
            (
                "cells 2 x 2",
                Cells {
                    size: 2,
                    push: 2,
                    by: Size::Stick,
                },
            ),
            ("cells 3 x 3 (the page)", PAGE),
            (
                "cells 5 x 5",
                Cells {
                    size: 5,
                    push: 5,
                    by: Size::Stick,
                },
            ),
            (
                "size 10 x push 3",
                Cells {
                    size: 10,
                    push: 3,
                    by: Size::Stick,
                },
            ),
            (
                "push only",
                Cells {
                    size: 1,
                    push: 3,
                    by: Size::Stick,
                },
            ),
            (
                "speed to 5 % x push (all known at t)",
                Cells {
                    size: 3,
                    push: 3,
                    by: Size::Speed,
                },
            ),
        ] {
            line(&mut s, name, &all, base, &c)?;
        }
        for lag in [0, 200] {
            line(
                &mut s,
                &format!("rows older than {lag} ms"),
                &all,
                &|o| p.flag(o, &venues, lag),
                &PAGE,
            )?;
        }
        line(
            &mut s,
            "rows the vendor had received 60 ms before t",
            &all,
            &|o| {
                p.flag(o, &venues, 0)
                    .map(|_| p.times(o, &venues, 0).iter().any(|x| x.2 <= o.s.t - 60))
            },
            &PAGE,
        )?;
        for (name, want) in [
            (
                "only rows before the venue itself had moved 1 %, against no row",
                true,
            ),
            ("only rows after it had moved 1 %, against no row", false),
        ] {
            line(
                &mut s,
                name,
                &all,
                &|o| {
                    if !p.flag(o, &venues, 60)? {
                        return Some(false);
                    }
                    let rows = p.times(o, &venues, 60);
                    let early = rows
                        .iter()
                        .any(|&(v, t, _, _)| p.early(o, v, t) == Some(true));
                    (early == want).then_some(true)
                },
                &PAGE,
            )?;
        }
        let split = |o: &One| -> Option<Option<bool>> {
            Some(p.flag(o, &venues, 60)?.then(|| {
                p.times(o, &venues, 60)
                    .iter()
                    .any(|&(v, t, _, _)| p.early(o, v, t) == Some(true))
            }))
        };
        let fast = Cells {
            size: 3,
            push: 3,
            by: Size::Speed,
        };
        for (name, want) in [
            ("early rows against no row, cells speed x push", true),
            ("late rows against no row, cells speed x push", false),
        ] {
            line(
                &mut s,
                name,
                &all,
                &|o| match split(o)? {
                    None => Some(false),
                    Some(early) => (early == want).then_some(true),
                },
                &fast,
            )?;
        }
        for (name, group) in [
            ("early rows", Some(true)),
            ("late rows", Some(false)),
            ("no row", None),
        ] {
            let mut ms: Vec<f64> = all
                .iter()
                .filter(|o| split(o) == Some(group))
                .map(|o| f64_from_i64(o.s.t - o.b.t0))
                .collect();
            let under = 100.0 * f64_from_usize(ms.iter().filter(|&&x| x < 5000.0).count())
                / f64_from_usize(ms.len().max(1));
            writeln!(
                s,
                "time from t0 to t, {name}: blows {}, median {:.0} ms, under 5 s {under:.0} %",
                ms.len(),
                super::blind::quant(&mut ms, 0.5)
            )?;
        }
        let before = |o: &One| -> Option<Option<bool>> {
            Some(
                p.flag(o, &venues, 60)?
                    .then(|| p.times(o, &venues, 60).iter().all(|x| x.1 < o.b.t0)),
            )
        };
        for (name, want) in [
            (
                "all the rows came before t0 (before the stick), against no row",
                true,
            ),
            ("a row came from t0 on, against no row", false),
        ] {
            for (cells, c) in [("size x push", &PAGE), ("speed x push", &fast)] {
                line(
                    &mut s,
                    &format!("{name}, cells {cells}"),
                    &all,
                    &|o| match before(o)? {
                        None => Some(false),
                        Some(b) => (b == want).then_some(true),
                    },
                    c,
                )?;
            }
        }
        line(
            &mut s,
            "sticks that took 1 s and more to 5 %",
            &all,
            &|o| (o.s.t - o.b.t0 >= 1000).then(|| base(o)).flatten(),
            &PAGE,
        )?;
        line(
            &mut s,
            "sticks that took 1 s and more to 5 %, cells speed x push",
            &all,
            &|o| (o.s.t - o.b.t0 >= 1000).then(|| base(o)).flatten(),
            &fast,
        )?;
        let (w, at) = items(&all, base, &PAGE);
        let day = top(&at, &w, &all, |b| b.day().to_string()).0;
        let coin = top(&at, &w, &all, |b| b.coin.clone()).0;
        line(
            &mut s,
            "without the largest day",
            &all,
            &|o| (o.b.day().to_string() != day).then(|| base(o)).flatten(),
            &PAGE,
        )?;
        line(
            &mut s,
            "without the largest coin",
            &all,
            &|o| (o.b.coin != coin).then(|| base(o)).flatten(),
            &PAGE,
        )?;
        // the vendor's silence: an absent file is "no liquidation"; here a no-row blow counts only if the venue's file of the coin has shown a row somewhere
        let alive: BTreeSet<(usize, &str)> = all
            .iter()
            .flat_map(|o| {
                (0..4)
                    .filter(|&v| !d.venue(o.i, v).rows.is_empty())
                    .map(move |v| (v, o.b.coin.as_str()))
            })
            .collect();
        line(
            &mut s,
            "venues whose liquidations of the coin were seen at least once",
            &all,
            &|o| {
                let v: Vec<usize> = venues
                    .iter()
                    .copied()
                    .filter(|&v| alive.contains(&(v, o.b.coin.as_str())))
                    .collect();
                (!v.is_empty()).then(|| p.flag(o, &v, 60)).flatten()
            },
            &PAGE,
        )?;
        line(
            &mut s,
            "blows with a row of the coin (either side) in the window at all",
            &all,
            &|o| {
                venues
                    .iter()
                    .any(|&v| !d.venue(o.i, v).rows.is_empty())
                    .then(|| base(o))
                    .flatten()
            },
            &PAGE,
        )?;
    }

    for (cut, past) in [(false, 5_000), (true, 0)] {
        if !gate {
            break;
        }
        if cut {
            writeln!(s, "\nattack: the same, moments up to the stick's extreme only (not the 5 s after it, where nothing is passed by construction)")?;
        }
        writeln!(s, "\n## the row of the end: moments every 100 ms from t to the stick's extreme + 5 s; share after which the extreme is not passed by over 0.5 % within 10 s")?;
        let mut forced_items = Vec::new();
        let (mut totals, mut moments_all) = ([[0usize; 2]; 3], 0usize);
        let mut from = [0usize; 3];
        for o in &all {
            let t = o.s.t;
            let mut forced: Vec<i64> = Vec::new();
            for v in p.covered(o, &trio) {
                forced.extend(
                    stick_rows(
                        d.venue(o.i, v),
                        v,
                        &a.flip,
                        o.b.dir,
                        o.b.t0,
                        o.b.t_e.max(t) + 5000,
                    )
                    .map(|r| r.t),
                );
            }
            forced.sort_unstable();
            if p.covered(o, &trio).is_empty() {
                continue;
            }
            let ms = moments(o, &forced, o.b.t_e.max(t) + past);
            moments_all += ms.len();
            let mut by: BTreeMap<(u32, bool), [f64; 2]> = BTreeMap::new();
            for (sum, any) in from.iter_mut().zip([
                usize::from(ms.iter().any(|x| x.1)),
                usize::from(ms.iter().any(|x| x.2)),
                usize::from(!ms.is_empty()),
            ]) {
                *sum += any;
            }
            for (cell, f, own, held) in ms {
                for (k, is) in [(0, f), (1, own), (2, true)] {
                    if is {
                        if let Some([held_n, n]) = totals.get_mut(k) {
                            *held_n += usize::from(held);
                            *n += 1;
                        }
                    }
                }
                for (with, is) in [(true, f), (false, own)] {
                    if is {
                        let e = by.entry((cell, with)).or_default();
                        e[0] += f64::from(u8::from(held));
                        e[1] += 1.0;
                    }
                }
            }
            for ((cell, with), [x, n]) in by {
                forced_items.push(Item {
                    x,
                    n,
                    with,
                    cell,
                    coin_day: coin_day(&o.b.coin, o.b.t0),
                    block: super::block(o.b.day()),
                });
            }
        }
        for ((name, [held, n]), blows) in [
            "no forced row for 0.5 s after there has been one",
            "no Binance print of the stick's way for 0.5 s",
            "every moment",
        ]
        .iter()
        .zip(totals)
        .zip(from)
        {
            writeln!(
                s,
                "{name}\tmoments {n}\textreme not passed {:.1} %\tblows with such a moment {blows}",
                100.0 * f64_from_usize(held) / f64_from_usize(n.max(1))
            )?;
        }
        let b = band(&forced_items);
        writeln!(s, "moments in all {moments_all}; forced silence minus Binance silence at an equal way travelled (5-6, 6-8, 8 %+): {:+.1} points, band {:+.1} {:+.1}", 100.0 * b.d, 100.0 * b.lo, 100.0 * b.hi)?;
    }
    std::fs::write(a.out.join("read.txt"), &s)?;
    print!("{s}");
    Ok(())
}
