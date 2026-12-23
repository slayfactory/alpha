//! The R step of PS-1529 with its amendment 1 (`book passport --read-r`): three tests with Holm (`load`, `behind`, `unload`), each a slope
//! of R on the mark's rank inside the lot's side, less the mean of its placebo; beside them the rows the page names. The lots are those the
//! one 500 $ deposit a grid takes; R is at our own side's price of the walk given (`--walk` with the mended exits).
//!
//! Owner: «если кто то сильно разгружается или сильно загружается, как на power, то лучше не лезть? я бы хотел происследовать феномен
//! power».

use anyhow::Result;
use std::collections::{BTreeMap, BTreeSet, HashSet};

use super::super::grant;
use super::super::noliq::boot;
use super::tables::thirds;
use super::{float, num, Args, Row, Table, BEHIND, DAY_MS, GRIDS, LOAD, MARKS, MEMORY, UNLOAD};

const DRAWS: usize = 4_000;
const PLACEBO: usize = 1_000;
const BORDERS: [f64; 3] = [1.3, 1.5, 2.0];
const CASE: &str = "POWERUSDT";
/// 1 October 2026
const FIRST_DAY: i64 = 20_727;
/// The page's bound for the upper edge of the marked lots' mean R.
const UPPER: f64 = 0.10;

/// One lot of the deposit.
#[derive(Clone, Copy)]
struct Lot1<'r, 'a> {
    row: &'r Row<'a>,
    r: f64,
}

impl Lot1<'_, '_> {
    fn coin(&self) -> &str {
        &self.row.lot.coin
    }
    fn day(&self) -> i64 {
        self.row.send.div_euclid(DAY_MS)
    }
    fn side(&self) -> usize {
        usize::from(self.row.lot.sd > 0)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum By {
    Coin,
    CoinDay,
    Block,
}

/// The cluster of every lot, and how many there are.
fn clusters(v: &[Lot1], by: By) -> (Vec<usize>, usize) {
    let mut seen: BTreeMap<(&str, i64), usize> = BTreeMap::new();
    let ids = v
        .iter()
        .map(|l| {
            let key = match by {
                By::Coin => (l.coin(), 0),
                By::CoinDay => (l.coin(), l.day()),
                By::Block => ("", (l.day() - FIRST_DAY).div_euclid(3)),
            };
            let n = seen.len();
            *seen.entry(key).or_insert(n)
        })
        .collect();
    (ids, seen.len())
}

/// Mid-ranks over the count, inside each side.
fn rank_in_side(v: &[Lot1], x: &[f64]) -> Vec<f64> {
    let mut out = vec![0.0; x.len()];
    for side in 0..2 {
        let ix: Vec<usize> = (0..v.len())
            .filter(|&i| v.get(i).is_some_and(|l| l.side() == side))
            .collect();
        let mut s: Vec<f64> = ix.iter().filter_map(|&i| x.get(i).copied()).collect();
        s.sort_by(f64::total_cmp);
        for &i in &ix {
            let Some(&value) = x.get(i) else { continue };
            let under = s.partition_point(|y| y.total_cmp(&value).is_lt());
            let upto = s.partition_point(|y| y.total_cmp(&value).is_le());
            if let Some(slot) = out.get_mut(i) {
                *slot = (float(under) + float(upto)) / 2.0 / float(s.len());
            }
        }
    }
    out
}

/// One point of a slope: its cluster, side, the rank of the mark, the rank beside it (0 without one) and R.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Point {
    pub cluster: usize,
    pub side: usize,
    pub x: f64,
    pub z: f64,
    pub y: f64,
}

/// (slope on x, slope on z) of one side.
fn side_slope(p: &[Point], side: usize, w: &[f64], two: bool) -> Option<(f64, f64, f64)> {
    let weight = |q: &Point| w.get(q.cluster).copied().unwrap_or(0.0);
    let own = || p.iter().filter(|q| q.side == side);
    let n: f64 = own().map(weight).sum();
    if n <= 0.0 {
        return None;
    }
    let mean = |f: fn(&Point) -> f64| own().map(|q| weight(q) * f(q)).sum::<f64>() / n;
    let (mx, mz, my) = (mean(|q| q.x), mean(|q| q.z), mean(|q| q.y));
    let (mut xx, mut zz, mut xz, mut xy, mut zy) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for q in own() {
        let (k, x, z, y) = (weight(q), q.x - mx, q.z - mz, q.y - my);
        xx += k * x * x;
        zz += k * z * z;
        xz += k * x * z;
        xy += k * x * y;
        zy += k * z * y;
    }
    if two {
        let det = xx * zz - xz * xz;
        (det > 1e-12).then(|| ((zz * xy - xz * zy) / det, (xx * zy - xz * xy) / det, n))
    } else {
        (xx > 1e-12).then(|| (xy / xx, 0.0, n))
    }
}

/// The sides' slopes weighted by their lots: (on x, on z).
pub(crate) fn held(p: &[Point], w: &[f64], two: bool) -> (f64, f64) {
    let (mut a, mut b, mut n) = (0.0, 0.0, 0.0);
    for side in 0..2 {
        if let Some((x, z, k)) = side_slope(p, side, w, two) {
            a += k * x;
            b += k * z;
            n += k;
        }
    }
    (a / n, b / n)
}

/// The mark dealt among the coins of the same day and side: every coin's lots take another coin's values.
fn dealt(v: &[Lot1], x: &[f64], state: &mut u64) -> Vec<f64> {
    let mut groups: BTreeMap<(i64, usize), BTreeMap<&str, Vec<usize>>> = BTreeMap::new();
    for (i, l) in v.iter().enumerate() {
        groups
            .entry((l.day(), l.side()))
            .or_default()
            .entry(l.coin())
            .or_default()
            .push(i);
    }
    let mut out = x.to_vec();
    for coins in groups.values() {
        let own: Vec<&Vec<usize>> = coins.values().collect();
        let mut from: Vec<usize> = (0..own.len()).collect();
        for i in (1..from.len()).rev() {
            let k = u64::try_from(i + 1).unwrap_or(1);
            let j = usize::try_from(next_random(state) % k).unwrap_or(0);
            from.swap(i, j);
        }
        for (to, &donor) in own.iter().zip(&from) {
            let Some(values) = own.get(donor) else {
                continue;
            };
            for (k, &i) in to.iter().enumerate() {
                let value = values
                    .get(k % values.len().max(1))
                    .and_then(|&j| x.get(j))
                    .copied();
                if let (Some(slot), Some(value)) = (out.get_mut(i), value) {
                    *slot = value;
                }
            }
        }
    }
    out
}

fn next_random(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// The mean R of the lots and its band by the clusters given.
fn mean_band(v: &[Lot1], by: By) -> [f64; 3] {
    let (ids, k) = clusters(v, by);
    let mut sums = vec![(0.0, 0.0); k];
    for (l, &c) in v.iter().zip(&ids) {
        if let Some(s) = sums.get_mut(c) {
            s.0 += l.r;
            s.1 += 1.0;
        }
    }
    let b = boot(k, DRAWS, 1, |w| {
        let (mut s, mut n) = (0.0, 0.0);
        for (x, &k) in sums.iter().zip(w) {
            s += k * x.0;
            n += k * x.1;
        }
        s / n
    });
    [b[0], b[1], b[2]]
}

type Get = fn(&Row) -> Option<f64>;

/// One slope as registered.
struct Spec {
    name: &'static str,
    x: Get,
    /// the rank beside it
    z: Option<Get>,
    /// the band's clusters beside the coin-days
    by: By,
    /// which third inside each side would be called off: 2 = upper, 0 = lower, none = a row only
    marked: Option<usize>,
}

struct Read {
    cells: Vec<String>,
    p: f64,
    marked_loses: bool,
}

const TEST_HEAD: &str = "test set lots coins slope_short slope_long upper_less_lower_third placebo_mean less_placebo band_low band_high band_by p placebo_p beside_third marked_lots marked_r_a_lot marked_low marked_high opposite_signs";

fn slope_row(set: &str, v: &[Lot1], s: &Spec) -> Read {
    let v: Vec<Lot1> = v
        .iter()
        .copied()
        .filter(|l| (s.x)(l.row).is_some() && s.z.map_or(true, |z| z(l.row).is_some()))
        .collect();
    let x: Vec<f64> = v.iter().filter_map(|l| (s.x)(l.row)).collect();
    let z = match s.z {
        Some(z) => rank_in_side(&v, &v.iter().filter_map(|l| z(l.row)).collect::<Vec<_>>()),
        None => vec![0.0; v.len()],
    };
    let two = s.z.is_some();
    let points = |x: &[f64], ids: &[usize]| -> Vec<Point> {
        let rank = rank_in_side(&v, x);
        v.iter()
            .enumerate()
            .filter_map(|(i, l)| {
                Some(Point {
                    cluster: *ids.get(i)?,
                    side: l.side(),
                    x: *rank.get(i)?,
                    z: *z.get(i)?,
                    y: l.r,
                })
            })
            .collect()
    };
    // the middle of the upper third less the middle of the lower
    let third = 2.0 / 3.0;
    let (ids, k) = clusters(&v, s.by);
    let base = points(&x, &ids);
    let all = vec![1.0; k];
    let effect = held(&base, &all, two).0 * third;
    let mut state = 1125u64;
    let dealt_effects: Vec<f64> = (0..PLACEBO)
        .map(|_| held(&points(&dealt(&v, &x, &mut state), &ids), &all, two).0 * third)
        .filter(|e| e.is_finite())
        .collect();
    let placebo = dealt_effects.iter().sum::<f64>() / float(dealt_effects.len());
    let read = effect - placebo;
    let far = dealt_effects
        .iter()
        .filter(|&&e| (e - placebo).abs() >= read.abs())
        .count();
    let placebo_p = (float(far) + 1.0) / (float(dealt_effects.len()) + 1.0);
    // the wider of the two bands
    let mut band = [f64::NAN; 5];
    let mut label = "-";
    for by in [s.by, By::CoinDay] {
        let (ids, k) = clusters(&v, by);
        let p = points(&x, &ids);
        let b = boot(k, DRAWS, 1, |w| held(&p, w, two).0 * third - placebo);
        if band[1].is_nan() || b[2] - b[1] > band[2] - band[1] {
            band = b;
            label = match by {
                By::Coin => "coins",
                By::CoinDay => "coin_days",
                By::Block => "3day_blocks",
            };
        }
    }
    let p = (2.0 * band[4].min(1.0 - band[4])).min(1.0);
    let unit = vec![1.0; k];
    let side = |n: usize| side_slope(&base, n, &unit, two).map_or(f64::NAN, |x| x.0 * third);
    let (short, long) = (side(0), side(1));
    let marked: Vec<Lot1> = s.marked.map_or_else(Vec::new, |which| {
        let mut out = Vec::new();
        for n in 0..2 {
            let own: Vec<usize> = (0..v.len())
                .filter(|&i| v.get(i).is_some_and(|l| l.side() == n))
                .collect();
            let (low, high) = thirds(
                &own.iter()
                    .filter_map(|&i| x.get(i).copied())
                    .collect::<Vec<_>>(),
            );
            out.extend(own.iter().filter_map(|&i| {
                let value = *x.get(i)?;
                let inside = if which == 2 {
                    value >= high && value > low
                } else {
                    value <= low
                };
                v.get(i).copied().filter(|_| inside)
            }));
        }
        out
    });
    let m = if marked.is_empty() {
        [f64::NAN; 3]
    } else {
        let a = mean_band(&marked, s.by);
        let b = mean_band(&marked, By::CoinDay);
        if b[2] - b[1] > a[2] - a[1] {
            b
        } else {
            a
        }
    };
    let beside = if two {
        num(held(&base, &unit, two).1 * third)
    } else {
        "-".to_string()
    };
    Read {
        cells: vec![
            s.name.into(),
            set.into(),
            num(float(v.len()) / GRIDS),
            v.iter()
                .map(Lot1::coin)
                .collect::<BTreeSet<_>>()
                .len()
                .to_string(),
            num(short),
            num(long),
            num(effect),
            num(placebo),
            num(read),
            num(band[1]),
            num(band[2]),
            label.into(),
            num(p),
            num(placebo_p),
            beside,
            num(float(marked.len()) / GRIDS),
            num(m[0]),
            num(m[1]),
            num(m[2]),
            (short * long < 0.0).to_string(),
        ],
        p,
        marked_loses: m[0] < 0.0 && m[2] < UPPER,
    }
}

fn mark(m: usize) -> Get {
    const GET: [Get; 11] = [
        |r| r.v(0),
        |r| r.v(1),
        |r| r.v(2),
        |r| r.v(3),
        |r| r.v(4),
        |r| r.v(5),
        |r| r.v(6),
        |r| r.v(7),
        |r| r.v(8),
        |r| r.v(9),
        |r| r.v(10),
    ];
    GET.get(m).copied().unwrap_or(|_| None)
}

const DEPTH: Get = |r| r.seen.depth;
const DAY_USD: Get = |r| r.day_usd;
const RISE: Get = |r| r.seen.rise;

fn tests() -> [Spec; 3] {
    [
        Spec {
            name: "load",
            x: mark(LOAD),
            z: None,
            by: By::Coin,
            marked: Some(2),
        },
        Spec {
            name: "behind_beside_depth",
            x: mark(BEHIND),
            z: Some(DEPTH),
            by: By::Block,
            marked: Some(0),
        },
        Spec {
            name: "unload",
            x: mark(UNLOAD),
            z: None,
            by: By::Coin,
            marked: Some(0),
        },
    ]
}

fn beside() -> [Spec; 4] {
    [
        Spec {
            name: "load_beside_day_volume",
            x: mark(LOAD),
            z: Some(DAY_USD),
            by: By::Coin,
            marked: None,
        },
        Spec {
            name: "price_rise_since_low",
            x: RISE,
            z: None,
            by: By::Coin,
            marked: None,
        },
        Spec {
            name: "load_beside_unload",
            x: mark(LOAD),
            z: Some(mark(UNLOAD)),
            by: By::Coin,
            marked: None,
        },
        Spec {
            name: "unload_beside_load",
            x: mark(UNLOAD),
            z: Some(mark(LOAD)),
            by: By::Coin,
            marked: None,
        },
    ]
}

/// The lots one 500 $ deposit a grid takes of these: the fine step and every contract each have their own.
fn deposit<'r, 'a>(v: &[Lot1<'r, 'a>]) -> Vec<Lot1<'r, 'a>> {
    let lots: Vec<&super::Lot> = v.iter().map(|l| l.row.lot).collect();
    let taken: HashSet<*const super::Lot> =
        grant(&lots).into_iter().map(std::ptr::from_ref).collect();
    v.iter()
        .copied()
        .filter(|l| taken.contains(&std::ptr::from_ref(l.row.lot)))
        .collect()
}

/// The sets a slope is read on; the first is the page's main one.
fn sets<'r, 'a>(all: &[Lot1<'r, 'a>]) -> Vec<(&'static str, Vec<Lot1<'r, 'a>>)> {
    let fine: Vec<Lot1> = all.iter().copied().filter(|l| l.row.fine).collect();
    let fine = deposit(&fine);
    let mut by: BTreeMap<&str, f64> = BTreeMap::new();
    for l in &fine {
        *by.entry(l.coin()).or_default() += l.r;
    }
    let best = by
        .into_iter()
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map_or(String::new(), |x| x.0.to_string());
    let keep = |f: &dyn Fn(&Lot1) -> bool| fine.iter().copied().filter(|l| f(l)).collect();
    vec![
        ("fine", fine.clone()),
        ("every", deposit(all)),
        ("fine_long", keep(&|l| l.side() == 1)),
        ("fine_short", keep(&|l| l.side() == 0)),
        ("fine_without_powerusdt", keep(&|l| l.coin() != CASE)),
        ("fine_without_best_coin", keep(&|l| l.coin() != best)),
    ]
}

/// The three tests with Holm on the main set, then every test and every row beside on every set.
fn slopes(all: &[Lot1]) -> (Table, Table) {
    let mut t = Table::new("reading-slopes.tsv", TEST_HEAD);
    let mut h = Table::new(
        "reading-holm.tsv",
        "test p holm_p marked_lots_lose candidate",
    );
    let mut main = Vec::new();
    for (set, v) in sets(all) {
        for s in tests().iter().chain(beside().iter()) {
            let read = slope_row(set, &v, s);
            if set == "fine" && s.marked.is_some() {
                main.push((s.name, read.p, read.marked_loses));
            }
            t.push(&read.cells);
        }
    }
    let mut order: Vec<usize> = (0..main.len()).collect();
    order.sort_by(|&a, &b| {
        let p = |i: usize| main.get(i).map_or(1.0, |x| x.1);
        p(a).total_cmp(&p(b))
    });
    let mut holm = vec![1.0; main.len()];
    let mut so_far = 0.0f64;
    for (k, &i) in order.iter().enumerate() {
        so_far = so_far
            .max(main.get(i).map_or(1.0, |x| x.1) * float(main.len() - k))
            .min(1.0);
        if let Some(slot) = holm.get_mut(i) {
            *slot = so_far;
        }
    }
    for (&(name, p, loses), adj) in main.iter().zip(holm) {
        h.push(&[
            name.into(),
            num(p),
            num(adj),
            loses.to_string(),
            (adj <= 0.05 && loses).to_string(),
        ]);
    }
    (t, h)
}

/// R by thirds of every mark over the set, the band by 3-day blocks.
fn thirds_table(all: &[Lot1]) -> Table {
    let mut t = Table::new(
        "reading-thirds.tsv",
        "mark set part from to lots coins r_a_lot band_low band_high sum_r",
    );
    for (m, name) in MARKS.iter().enumerate() {
        // memory against R over time is what it is made of; its thirds are printed as the page's label
        let get = mark(m);
        for (set, v) in sets(all).into_iter().take(4) {
            let values: Vec<f64> = v.iter().filter_map(|l| get(l.row)).collect();
            if values.is_empty() {
                continue;
            }
            let (low, high) = thirds(&values);
            let part = |x: f64| {
                if x <= low {
                    "low"
                } else if x >= high {
                    "high"
                } else {
                    "mid"
                }
            };
            for label in ["low", "mid", "high", "no_mark"] {
                let g: Vec<Lot1> = v
                    .iter()
                    .copied()
                    .filter(|l| get(l.row).map_or("no_mark", part) == label)
                    .collect();
                if g.is_empty() {
                    continue;
                }
                let span = |f: fn(f64, f64) -> f64| {
                    g.iter()
                        .filter_map(|l| get(l.row))
                        .reduce(f)
                        .filter(|_| m != MEMORY)
                        .map_or_else(|| "-".to_string(), num)
                };
                let band = mean_band(&g, By::Block);
                t.push(&[
                    (*name).into(),
                    set.into(),
                    label.into(),
                    span(f64::min),
                    span(f64::max),
                    num(float(g.len()) / GRIDS),
                    g.iter()
                        .map(Lot1::coin)
                        .collect::<BTreeSet<_>>()
                        .len()
                        .to_string(),
                    num(band[0]),
                    num(band[1]),
                    num(band[2]),
                    num(g.iter().map(|l| l.r).sum::<f64>() / GRIDS),
                ]);
            }
        }
    }
    t
}

/// The load over a border against under it, and the old `with` less `against` at 1.3 and more.
fn load_table(all: &[Lot1]) -> Table {
    let mut t = Table::new(
        "reading-load.tsv",
        "set split lots_first r_a_lot_first sum_first lots_second r_a_lot_second sum_second first_less_second",
    );
    let line = |t: &mut Table, set: &str, split: String, a: &[Lot1], b: &[Lot1]| {
        let sum = |v: &[Lot1]| v.iter().map(|l| l.r).sum::<f64>();
        let mean = |v: &[Lot1]| sum(v) / float(v.len());
        t.push(&[
            set.into(),
            split,
            num(float(a.len()) / GRIDS),
            num(mean(a)),
            num(sum(a) / GRIDS),
            num(float(b.len()) / GRIDS),
            num(mean(b)),
            num(sum(b) / GRIDS),
            num(mean(a) - mean(b)),
        ]);
    };
    for (set, v) in sets(all) {
        let have: Vec<Lot1> = v
            .iter()
            .copied()
            .filter(|l| l.row.v(LOAD).is_some())
            .collect();
        for border in BORDERS {
            let (over, under): (Vec<Lot1>, Vec<Lot1>) = have
                .iter()
                .copied()
                .partition(|l| l.row.v(LOAD).is_some_and(|x| x >= border));
            line(
                &mut t,
                set,
                format!("load_at_least_{border}"),
                &over,
                &under,
            );
        }
        let loaded: Vec<Lot1> = have
            .iter()
            .copied()
            .filter(|l| l.row.v(LOAD).is_some_and(|x| x >= 1.3))
            .collect();
        let (with, against): (Vec<Lot1>, Vec<Lot1>) = loaded
            .into_iter()
            .partition(|l| l.row.seen.with == Some(true));
        line(
            &mut t,
            set,
            "with_less_against_at_1.3".into(),
            &with,
            &against,
        );
    }
    t
}

/// The deposit's lots against the page's base: how many and what they sum to.
fn gate(all: &[Lot1]) -> Table {
    let mut t = Table::new("reading-gate.tsv", "set lots_a_grid sum_r r_a_lot coins");
    for (set, v) in sets(all) {
        let sum: f64 = v.iter().map(|l| l.r).sum();
        t.push(&[
            set.into(),
            num(float(v.len()) / GRIDS),
            num(sum / GRIDS),
            num(sum / float(v.len())),
            v.iter()
                .map(Lot1::coin)
                .collect::<BTreeSet<_>>()
                .len()
                .to_string(),
        ]);
    }
    t
}

pub(super) fn write(args: &Args, rows: &[Row]) -> Result<()> {
    let all: Vec<Lot1> = rows
        .iter()
        .map(|row| Lot1 {
            row,
            r: row.lot.r(),
        })
        .collect();
    let (slopes, holm) = slopes(&all);
    for t in [
        gate(&all),
        slopes,
        holm,
        thirds_table(&all),
        load_table(&all),
    ] {
        t.write(&args.out)?;
    }
    Ok(())
}
