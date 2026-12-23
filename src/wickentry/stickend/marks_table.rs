//! Step 1: each mark against `stop first`, blind to money. Ranks are taken inside a level of the way and the levels averaged by their sticks; the bands resample 3-day blocks and coin-days (4 000 draws, seed 1)
//! with the ranks of the sample held fixed. A share is over the passed of the group, `neither` counted in it.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use super::read::{block, busiest, pct, share, One, DAY0};
use super::stick::{First, Kind, NAMES, N_MARKS};
use super::store::{MAIN, WIDE};
use crate::wickentry::newhighs::events::parallel;
use crate::wickentry::newhighs::stats::{holm, p_two_sided, quantile, ranks, Rng};
use crate::wickwalk::num::{f64_from_usize, usize_from_f64};

const DRAWS: usize = 4_000;
const SEED: u64 = 1;
/// The four tests: the moment and the mark.
pub const TESTS: [(Kind, usize); 4] = [
    (Kind::Ext, 2),
    (Kind::Ext, 3),
    (Kind::Bounce1, 2),
    (Kind::Bounce1, 4),
];

#[derive(Clone, Copy)]
struct Obs {
    coin: usize,
    day: i64,
    level: i64,
    x: f64,
    passed: bool,
    stop: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Period {
    All,
    Choose,
    Confirm,
    NoDec3,
    NoTop5,
    Oct,
    Nov,
    Dec,
}

impl Period {
    fn name(self) -> &'static str {
        match self {
            Period::All => "all",
            Period::Choose => "1oct-8nov",
            Period::Confirm => "9nov-18dec",
            Period::NoDec3 => "9nov-18dec_no_3dec_block",
            Period::NoTop5 => "all_no_top5_coins",
            Period::Oct => "oct",
            Period::Nov => "nov",
            Period::Dec => "dec",
        }
    }

    fn keeps(self, o: &Obs, top: &BTreeSet<usize>) -> bool {
        let at = o.day - DAY0;
        match self {
            Period::All => true,
            Period::Choose => at < 39,
            Period::Confirm => at >= 39,
            Period::NoDec3 => at >= 39 && block(o.day) != block(DAY0 + 63),
            Period::NoTop5 => !top.contains(&o.coin),
            Period::Oct => at < 31,
            Period::Nov => (31..61).contains(&at),
            Period::Dec => at >= 61,
        }
    }
}

fn kind_name(k: Kind) -> &'static str {
    match k {
        Kind::Ext => "ext",
        Kind::Bounce1 => "bounce1",
        Kind::Bounce2 => "bounce2",
    }
}

fn observations(all: &[One], list: u8, kind: Kind, mark: usize, side: i64) -> Vec<Obs> {
    all.iter()
        .filter(|s| s.list == list && (side == 0 || s.d == side))
        .flat_map(|s| {
            s.rows.iter().filter(|r| r.m.kind == kind).filter_map(|r| {
                Some(Obs {
                    coin: s.coin,
                    day: s.day,
                    level: crate::wickwalk::num::i64_from_f64(r.m.level * 10.0),
                    x: r.marks.get(mark).copied().flatten()?,
                    passed: r.a.fill.is_some(),
                    stop: r.a.first == Some(First::Stop),
                })
            })
        })
        .collect()
}

/// The sums of one level of one cluster: `[n, x, y, xx, yy, xy]` of the ranks.
type Sums = [f64; 6];

fn pearson(s: &Sums) -> Option<f64> {
    let [n, x, y, xx, yy, xy] = *s;
    if n < 3.0 {
        return None;
    }
    let (vx, vy) = (xx - x * x / n, yy - y * y / n);
    (vx > 1e-9 && vy > 1e-9).then(|| (xy - x * y / n) / (vx * vy).sqrt())
}

fn pooled(levels: &[Sums]) -> Option<f64> {
    let (mut sum, mut n) = (0.0, 0.0);
    for l in levels {
        if let Some(r) = pearson(l) {
            sum += r * l[0];
            n += l[0];
        }
    }
    (n > 0.0).then(|| sum / n)
}

struct Band {
    rho: Option<f64>,
    n: usize,
    lo: f64,
    hi: f64,
    p: f64,
    clusters: usize,
}

/// The rank correlation of the passed, level by level, and its band over the clusters of `key`.
fn band(obs: &[Obs], key: impl Fn(&Obs) -> (usize, i64)) -> Band {
    let passed: Vec<&Obs> = obs.iter().filter(|o| o.passed).collect();
    let mut by_level: BTreeMap<i64, Vec<&Obs>> = BTreeMap::new();
    for &o in &passed {
        by_level.entry(o.level).or_default().push(o);
    }
    let levels = by_level.len();
    let mut clusters: BTreeMap<(usize, i64), Vec<Sums>> = BTreeMap::new();
    for (l, v) in by_level.values().enumerate() {
        let rx = ranks(&v.iter().map(|o| o.x).collect::<Vec<_>>());
        let ry = ranks(
            &v.iter()
                .map(|o| f64::from(u8::from(o.stop)))
                .collect::<Vec<_>>(),
        );
        for ((o, x), y) in v.iter().zip(rx).zip(ry) {
            let c = clusters
                .entry(key(o))
                .or_insert_with(|| vec![[0.0; 6]; levels]);
            if let Some(s) = c.get_mut(l) {
                for (a, b) in s.iter_mut().zip([1.0, x, y, x * x, y * y, x * y]) {
                    *a += b;
                }
            }
        }
    }
    let list: Vec<Vec<Sums>> = clusters.into_values().collect();
    let add = |into: &mut Vec<Sums>, c: &[Sums]| {
        for (s, t) in into.iter_mut().zip(c) {
            for (a, b) in s.iter_mut().zip(t) {
                *a += b;
            }
        }
    };
    let mut total = vec![[0.0; 6]; levels];
    for c in &list {
        add(&mut total, c);
    }
    let rho = pooled(&total);
    let mut draws = Vec::with_capacity(DRAWS);
    let mut rng = Rng(SEED);
    let mut tot = vec![[0.0; 6]; levels];
    if !list.is_empty() {
        for _ in 0..DRAWS {
            tot.iter_mut().for_each(|s| *s = [0.0; 6]);
            for _ in 0..list.len() {
                if let Some(c) = list.get(rng.below(list.len())) {
                    add(&mut tot, c);
                }
            }
            draws.extend(pooled(&tot));
        }
    }
    draws.sort_by(f64::total_cmp);
    Band {
        rho,
        n: passed.len(),
        lo: quantile(&draws, 0.025).unwrap_or(f64::NAN),
        hi: quantile(&draws, 0.975).unwrap_or(f64::NAN),
        p: if draws.is_empty() {
            1.0
        } else {
            p_two_sided(&draws)
        },
        clusters: list.len(),
    }
}

/// The fifth (0 .. 4) of each observation, by its rank inside its level.
fn fifths(obs: &[Obs]) -> Vec<usize> {
    let mut by_level: BTreeMap<i64, Vec<usize>> = BTreeMap::new();
    for (k, o) in obs.iter().enumerate() {
        by_level.entry(o.level).or_default().push(k);
    }
    let mut out = vec![0; obs.len()];
    for v in by_level.values() {
        let r = ranks(
            &v.iter()
                .filter_map(|&k| obs.get(k).map(|o| o.x))
                .collect::<Vec<_>>(),
        );
        for (&k, r) in v.iter().zip(r) {
            let f = usize_from_f64((5.0 * (r + 0.5) / f64_from_usize(v.len())).floor()).min(4);
            if let Some(slot) = out.get_mut(k) {
                *slot = f;
            }
        }
    }
    out
}

struct Job {
    list: u8,
    kind: Kind,
    mark: usize,
    side: i64,
    period: Period,
}

struct Done {
    line: String,
    fifth: String,
    p_wide: f64,
}

fn side_name(s: i64) -> &'static str {
    match s {
        1 => "rises",
        -1 => "falls",
        _ => "both",
    }
}

fn job(all: &[One], j: &Job, top: &BTreeSet<usize>) -> Done {
    let every = observations(all, j.list, j.kind, j.mark, j.side);
    let total = all
        .iter()
        .filter(|s| s.list == j.list && (j.side == 0 || s.d == j.side))
        .flat_map(|s| s.rows.iter().map(move |r| (s, r)))
        .filter(|(s, r)| {
            r.m.kind == j.kind
                && j.period.keeps(
                    &Obs {
                        coin: s.coin,
                        day: s.day,
                        level: 0,
                        x: 0.0,
                        passed: false,
                        stop: false,
                    },
                    top,
                )
        })
        .count();
    let obs: Vec<Obs> = every
        .into_iter()
        .filter(|o| j.period.keeps(o, top))
        .collect();
    let by_block = band(&obs, |o| (0, block(o.day)));
    let by_day = band(&obs, |o| (o.coin, o.day));
    let wider = if by_block.hi - by_block.lo >= by_day.hi - by_day.lo {
        &by_block
    } else {
        &by_day
    };
    let head = format!(
        "{}\t{}\t{}\t{}\t{}",
        if j.list == MAIN { "5%" } else { "2.5%" },
        kind_name(j.kind),
        NAMES.get(j.mark).copied().unwrap_or(""),
        side_name(j.side),
        j.period.name()
    );
    let line = format!(
        "{head}\t{}\t{:.1}\t{}\t{:.4}\t{:.4}\t{:.4}\t{}\t{:.4}\t{:.4}\t{}\t{:.4}",
        by_block.n,
        100.0 * share(obs.len(), total),
        total,
        by_block.rho.unwrap_or(f64::NAN),
        by_block.lo,
        by_block.hi,
        by_block.clusters,
        by_day.lo,
        by_day.hi,
        by_day.clusters,
        wider.p
    );
    // stop first by fifth among the passed
    let passed: Vec<Obs> = obs.iter().copied().filter(|o| o.passed).collect();
    let f = fifths(&passed);
    let mut stop = [(0usize, 0usize); 5];
    for (o, &k) in passed.iter().zip(&f) {
        if let Some(c) = stop.get_mut(k) {
            c.0 += usize::from(o.stop);
            c.1 += 1;
        }
    }
    let mut pass = [(0usize, 0usize); 5];
    for (o, k) in obs.iter().zip(fifths(&obs)) {
        if let Some(c) = pass.get_mut(k) {
            c.0 += usize::from(o.passed);
            c.1 += 1;
        }
    }
    let base = share(passed.iter().filter(|o| o.stop).count(), passed.len());
    let mut fifth = format!("{head}\t{}\t{}", passed.len(), pct(base));
    for (s, n) in stop {
        let _ = write!(fifth, "\t{}\t{n}", pct(share(s, n)));
    }
    let ratio = |k: usize| {
        stop.get(k)
            .filter(|c| c.1 > 0 && base > 0.0)
            .map_or(f64::NAN, |c| share(c.0, c.1) / base)
    };
    let top_ratio = (0..5).map(ratio).fold(0.0, f64::max);
    let _ = write!(fifth, "\t{:.2}\t{:.2}", ratio(0), top_ratio);
    for (s, n) in pass {
        let _ = write!(fifth, "\t{}", pct(share(s, n)));
    }
    Done {
        line,
        fifth,
        p_wide: wider.p,
    }
}

/// `(the correlations and bands, the fifths)`.
pub fn tables(all: &[One]) -> (String, String) {
    let top = busiest(all, 5);
    let periods = [
        Period::All,
        Period::Choose,
        Period::Confirm,
        Period::NoDec3,
        Period::NoTop5,
        Period::Oct,
        Period::Nov,
        Period::Dec,
    ];
    let mut jobs = Vec::new();
    for list in [MAIN, WIDE] {
        for kind in [Kind::Ext, Kind::Bounce1, Kind::Bounce2] {
            for mark in 0..N_MARKS {
                for period in periods {
                    jobs.push(Job {
                        list,
                        kind,
                        mark,
                        side: 0,
                        period,
                    });
                }
                for side in [1, -1] {
                    for period in [Period::All, Period::Choose, Period::Confirm] {
                        jobs.push(Job {
                            list,
                            kind,
                            mark,
                            side,
                            period,
                        });
                    }
                }
            }
        }
    }
    let done =
        parallel(jobs.len(), 8, |k| jobs.get(k).map(|j| job(all, j, &top))).unwrap_or_default();
    let mut main = String::from("list\tmoment\tmark\tside\tperiod\tpassed_with_value\tcoverage_pct\tmoments\trho\tlo_block\thi_block\tblocks\tlo_coinday\thi_coinday\tcoindays\tp_wider\n");
    let mut fifth = String::from("list\tmoment\tmark\tside\tperiod\tpassed\tstop_all\ts1\tn1\ts2\tn2\ts3\tn3\ts4\tn4\ts5\tn5\tlow_fifth_ratio\tmax_ratio\tpass1\tpass2\tpass3\tpass4\tpass5\n");
    for d in done.iter().flatten() {
        main.push_str(&d.line);
        main.push('\n');
        fifth.push_str(&d.fifth);
        fifth.push('\n');
    }
    // Holm over the four tests, in each half and in all
    for period in [Period::All, Period::Choose, Period::Confirm] {
        let p: Vec<f64> = TESTS
            .iter()
            .map(|&(kind, mark)| {
                jobs.iter()
                    .zip(&done)
                    .find(|(j, _)| {
                        j.list == MAIN
                            && j.kind == kind
                            && j.mark == mark
                            && j.side == 0
                            && j.period == period
                    })
                    .and_then(|(_, d)| d.as_ref())
                    .map_or(1.0, |d| d.p_wide)
            })
            .collect();
        for (&(kind, mark), h) in TESTS.iter().zip(holm(&p)) {
            let _ = writeln!(
                main,
                "holm\t{}\t{}\tboth\t{}\t{h:.4}",
                kind_name(kind),
                NAMES.get(mark).copied().unwrap_or(""),
                period.name()
            );
        }
    }
    (main, fifth)
}
