//! Table 7: funding, extreme and moving. Sticks by the state known before them, sticks a coin-day, the filled lots, and the live
//! book without the shorts at a falling rate.
//! Owner: «если у монеты предельный фандос то скорее всего там будут продолжительные палки. или динамика в набор отрицательного фандоса».

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use alpha::wickentry::retune::natr::Rng;
use alpha::wickwalk::num::f64_from_usize;
use anyhow::{Context, Result};

use super::lots::Lot;
use super::marks::{Marks, Stick};
use super::stats::{at, share, Band, Items, Of, DRAWS};
use super::tables::{
    banded, num, of_stick, r_of, side_of_range, usd, All, L, LISTS, RANGES, SIDES,
};
use crate::fastturn::load::Cases;
use crate::fastturn::money::stats;
use crate::riskset::lots::Lot as Stored;
use crate::riskset::money::{granted_capped, trade};

/// A move of the 24-hour sum, percentage points, that counts.
const MOVED: f64 = 0.2;

type Keep = fn(&Marks) -> bool;

fn within(x: Option<f64>, lo: f64, hi: f64) -> bool {
    x.is_some_and(|v| v > lo && v <= hi)
}

const LOW: f64 = f64::NEG_INFINITY;
const HIGH: f64 = f64::INFINITY;

/// The states a coin-day can be classed by (all but open interest).
const STATES: [(&str, Keep); 22] = [
    ("all", |_| true),
    ("cap_le_-50", |m| within(m.cap_share, LOW, -0.5)),
    ("cap_-50_-10", |m| within(m.cap_share, -0.5, -0.1)),
    ("cap_-10_10", |m| {
        m.cap_share.is_some_and(|v| v > -0.1 && v < 0.1)
    }),
    ("cap_10_50", |m| {
        m.cap_share.is_some_and(|v| (0.1..0.5).contains(&v))
    }),
    ("cap_ge_50", |m| m.cap_share.is_some_and(|v| v >= 0.5)),
    ("sum_le_-1", |m| within(m.fund24, LOW, -1.0)),
    ("sum_-1_-0.3", |m| within(m.fund24, -1.0, -0.3)),
    ("sum_-0.3_0", |m| {
        m.fund24.is_some_and(|v| v > -0.3 && v < 0.0)
    }),
    ("sum_0_0.1", |m| {
        m.fund24.is_some_and(|v| (0.0..=0.1).contains(&v))
    }),
    ("sum_0.1_1", |m| within(m.fund24, 0.1, 1.0)),
    ("sum_gt_1", |m| within(m.fund24, 1.0, HIGH)),
    ("d8_falling", |m| m.d8.is_some_and(|v| v <= -MOVED)),
    ("d8_flat", |m| m.d8.is_some_and(|v| v.abs() < MOVED)),
    ("d8_rising", |m| m.d8.is_some_and(|v| v >= MOVED)),
    ("d24_falling", |m| m.d24.is_some_and(|v| v <= -MOVED)),
    ("d24_flat", |m| m.d24.is_some_and(|v| v.abs() < MOVED)),
    ("d24_rising", |m| m.d24.is_some_and(|v| v >= MOVED)),
    ("d3d_falling", |m| m.d3d.is_some_and(|v| v <= -MOVED)),
    ("d3d_rising", |m| m.d3d.is_some_and(|v| v >= MOVED)),
    ("crossed_to_neg", |m| m.cross == Some(1)),
    ("crossed_to_pos", |m| m.cross == Some(-1)),
];

const WITH_OI: [(&str, Keep); 2] = [
    ("d24_falling_oi_up", |m| {
        m.d24.is_some_and(|v| v <= -MOVED) && m.oi_prev24.is_some_and(|v| v > 0.0)
    }),
    ("d24_falling_oi_down", |m| {
        m.d24.is_some_and(|v| v <= -MOVED) && m.oi_prev24.is_some_and(|v| v < 0.0)
    }),
];

fn states() -> impl Iterator<Item = (&'static str, Keep)> {
    STATES.into_iter().chain(WITH_OI)
}

fn of_run(
    all: &All<'_>,
    range: Option<usize>,
    sd: i8,
    keep: Keep,
) -> (Items, Items, Items, usize, Items, Items) {
    let here = side_of_range(range, sd);
    let v = all.sticks(|s| here(s.range, s.sd) && keep(&s.marks));
    let run = |f: fn(&Stick) -> Option<f64>| of_stick(&v, f);
    (
        run(|s| s.run.map(|r| r.size)),
        run(|s| s.run.map(|r| r.past)),
        run(|s| s.run.map(|r| r.len)),
        v.len(),
        run(|s| s.given.get(3).copied().flatten()),
        run(|s| s.past_tip.map(|p| f64::from(u8::from(p)))),
    )
}

fn sticks_table(all: &All<'_>) -> String {
    let mut out = String::from(
        "range\tside\tstate\tsticks\tmeasured\tsize_med_pct\tpast_med_pct\tpast_lo\tpast_hi\tpast_q75\tlen_med_s\tlen_lo\tlen_hi\tlen_q75\tg60_med\tpast_tip\n",
    );
    for (range, r) in RANGES {
        for (side, sd) in SIDES {
            for (name, keep) in states() {
                let (size, past, len, n, g60, tip) = of_run(all, r, sd, keep);
                let _ = writeln!(
                    out,
                    "{range}\t{side}\t{name}\t{n}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                    past.len(),
                    num(at(&size, 500)),
                    banded(all.band(&past, None, Of::Median)),
                    num(at(&past, 750)),
                    banded(all.band(&len, None, Of::Median)),
                    num(at(&len, 750)),
                    num(at(&g60, 500)),
                    num(share(&tip, |x| x > 0.5))
                );
            }
        }
    }
    out
}

fn coin_days(all: &All<'_>) -> String {
    let mut out = String::from("range\tstate\tcoin_days\trises\tfalls\trises_a_day\tfalls_a_day\n");
    for (range, r) in RANGES {
        for (name, keep) in STATES {
            let (mut n, mut up, mut down) = (0usize, 0u64, 0u64);
            for d in all.days {
                if r.is_none_or(|x| x == d.range) && keep(&d.marks) {
                    n += 1;
                    up += u64::from(d.rises);
                    down += u64::from(d.falls);
                }
            }
            let a = |x: u64| f64_from_usize(usize::try_from(x).unwrap_or(0)) / f64_from_usize(n);
            let _ = writeln!(
                out,
                "{range}\t{name}\t{n}\t{up}\t{down}\t{}\t{}",
                num(a(up)),
                num(a(down))
            );
        }
    }
    out
}

fn lots_table(all: &All<'_>) -> String {
    let mut out = String::from("range\tlist\tstate\tside\tlots\tr\tr_lo\tr_hi\tusd\tstopped\n");
    for (range, r) in RANGES {
        for (list, l) in LISTS {
            for (name, keep) in states() {
                for (side, sd) in [("long", 1i8), ("short", -1)] {
                    let here = side_of_range(r, sd);
                    let v = all.lots(|x| {
                        here(x.range, x.lot.sd)
                            && l.is_none_or(|y| y == x.lot.listed)
                            && keep(&x.marks)
                    });
                    let band = all.band(&r_of(&v), None, Of::Mean);
                    let stopped = v.iter().filter(|x| x.x.lot.stopped).count();
                    let _ = writeln!(
                        out,
                        "{range}\t{list}\t{name}\t{side}\t{}\t{}\t{:.1}\t{}",
                        v.len(),
                        banded(band),
                        usd(&v),
                        num(f64_from_usize(stopped) / f64_from_usize(v.len()))
                    );
                }
            }
        }
    }
    out
}

/// R7 and R8 of the page: rises, the medians of the run past the 5 % price and of the length, one state less the other.
pub fn reading(all: &All<'_>, out: &mut String) {
    let pairs: [(&str, &str, Keep, Keep); 2] = [
        (
            "R7",
            "rises: sum <= -1 less sum 0..0.1",
            |m| within(m.fund24, LOW, -1.0),
            |m| m.fund24.is_some_and(|v| (0.0..=0.1).contains(&v)),
        ),
        (
            "R8",
            "rises: d24 falling less flat",
            |m| m.d24.is_some_and(|v| v <= -MOVED),
            |m| m.d24.is_some_and(|v| v.abs() < MOVED),
        ),
    ];
    for (range, r) in RANGES {
        for (rule, what, a, b) in pairs {
            let (x, y) = (of_run(all, r, -1, a), of_run(all, r, -1, b));
            for (which, p, q) in [("past %", &x.1, &y.1), ("length s", &x.2, &y.2)] {
                let d: Band = all.band(p, Some(q), Of::Median);
                let _ = writeln!(
                    out,
                    "{rule}\t{range}\t{what}, {which}\t{}\t{}\t{}",
                    p.len(),
                    q.len(),
                    banded(d)
                );
            }
        }
    }
}

/// (lots, $, largest fall) of one 500 $ deposit a grid over the lots `keep` leaves, at `size` times their own.
fn dealt(cases: &Cases, lots: &[&Lot], size: impl Fn(&Lot) -> f64) -> (usize, f64, f64) {
    let mut own: Vec<Stored> = Vec::with_capacity(lots.len());
    for l in lots {
        if let Some(x) = cases.lots.get(l.at) {
            let mut x = x.clone();
            x.size *= size(l);
            own.push(x);
        }
    }
    let trades = own
        .iter()
        .filter_map(|l| trade(l, false, false, 0))
        .collect();
    let v = granted_capped(trades, &|_| false, usize::MAX);
    let s = stats(cases, &v);
    (v.len(), s.usd, s.fall)
}

fn book(all: &All<'_>, cases: &[Cases]) -> String {
    let mut out = String::from(
        "range\tset\trow\tlots\tusd\tfall\tremoved\trandom_usd_med\tshare_of_random_at_or_above\n",
    );
    for (range, c) in cases.iter().enumerate() {
        let of: Vec<&L<'_>> = all.lots(|x| x.range == range);
        for (set, listed) in [("live", true), ("outside", false)] {
            let lots: Vec<(&Lot, bool)> = of
                .iter()
                .filter(|x| x.x.lot.listed == listed)
                .map(|x| (&x.x.lot, x.x.marks.d24.is_some_and(|v| v <= -MOVED)))
                .collect();
            let mut by_coin: BTreeMap<&str, f64> = BTreeMap::new();
            for (l, _) in &lots {
                *by_coin.entry(l.sym.as_str()).or_default() += l.pnl;
            }
            let mut best: Vec<(&str, f64)> = by_coin.into_iter().collect();
            best.sort_by(|a, b| b.1.total_cmp(&a.1));
            best.truncate(3);
            for (tail, drop_best) in [("", false), ("_without_3_best", true)] {
                let kept: Vec<(&Lot, bool)> = lots
                    .iter()
                    .copied()
                    .filter(|(l, _)| !drop_best || !best.iter().any(|b| b.0 == l.sym))
                    .collect();
                let all_of: Vec<&Lot> = kept.iter().map(|x| x.0).collect();
                let shorts: Vec<usize> = (0..kept.len())
                    .filter(|&k| kept.get(k).is_some_and(|x| x.0.sd < 0))
                    .collect();
                let refused = kept.iter().filter(|x| x.1 && x.0.sd < 0).count();
                let without: Vec<&Lot> = kept
                    .iter()
                    .filter(|x| !(x.1 && x.0.sd < 0))
                    .map(|x| x.0)
                    .collect();
                let twice = |l: &Lot| {
                    let falling = kept.iter().any(|x| x.1 && std::ptr::eq(x.0, l));
                    if falling && l.sd > 0 {
                        2.0
                    } else {
                        1.0
                    }
                };
                for (row, v) in [
                    ("as_is", dealt(c, &all_of, |_| 1.0)),
                    ("no_short_at_falling", dealt(c, &without, |_| 1.0)),
                    ("and_long_twice_there", dealt(c, &without, twice)),
                ] {
                    let _ = write!(
                        out,
                        "{range}\t{set}\t{row}{tail}\t{}\t{:.1}\t{:.1}",
                        v.0, v.1, v.2
                    );
                    if row != "no_short_at_falling" {
                        out.push_str("\t\t\t\n");
                        continue;
                    }
                    // as many shorts removed at random
                    let mut rng = Rng(0x1125 ^ u64::try_from(shorts.len()).unwrap_or(0));
                    let mut drawn: Vec<f64> = (0..DRAWS)
                        .map(|_| {
                            let mut pool = shorts.clone();
                            let mut gone = vec![false; kept.len()];
                            for _ in 0..refused.min(pool.len()) {
                                let k = rng.below(pool.len());
                                if let Some(g) = gone.get_mut(pool.swap_remove(k)) {
                                    *g = true;
                                }
                            }
                            let left: Vec<&Lot> = all_of
                                .iter()
                                .zip(&gone)
                                .filter(|x| !*x.1)
                                .map(|x| *x.0)
                                .collect();
                            dealt(c, &left, |_| 1.0).1
                        })
                        .collect();
                    drawn.sort_by(f64::total_cmp);
                    let above = drawn.iter().filter(|&&x| x >= v.1).count();
                    let _ = writeln!(
                        out,
                        "\t{refused}\t{}\t{}",
                        num(drawn.get(drawn.len() / 2).copied().unwrap_or(f64::NAN)),
                        num(f64_from_usize(above) / f64_from_usize(drawn.len()))
                    );
                }
            }
        }
    }
    out
}

pub fn write(all: &All<'_>, cases: &[Cases], dir: &Path) -> Result<()> {
    let put = |name: &str, text: &str| {
        std::fs::write(dir.join(name), text).with_context(|| name.to_string())
    };
    put("t7a_sticks.tsv", &sticks_table(all))?;
    put("t7b_coin_days.tsv", &coin_days(all))?;
    put("t7c_lots.tsv", &lots_table(all))?;
    put("t7d_book.tsv", &book(all, cases))
}
