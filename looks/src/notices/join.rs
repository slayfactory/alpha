//! Events (blows, lots) in windows after / before a notice against the same minutes of other days of the same coin.
//! A window after a release starts at the release: an event before the stamp is never inside it.

use std::collections::{BTreeMap, BTreeSet};

const DAY_MS: i64 = 86_400_000;

/// Where a window of one (notice, coin) lies: `[from, to)` ms.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Window {
    pub notice: usize,
    pub from: i64,
    pub to: i64,
}

/// One coin: its windows of the cut read, every notice window it must avoid on other days, its days of tape.
#[derive(Debug, Default)]
pub struct CoinWindows {
    pub windows: Vec<Window>,
    pub busy: Vec<(i64, i64)>,
    pub days: BTreeSet<i64>,
}

/// Sorted by start, each cut to begin where the one before it ends: an event is counted once, to the earlier notice.
pub fn disjoint(mut windows: Vec<Window>) -> Vec<Window> {
    windows.sort_by_key(|w| (w.from, w.to, w.notice));
    let mut end = i64::MIN;
    windows
        .into_iter()
        .filter_map(|mut w| {
            w.from = w.from.max(end);
            (w.from < w.to).then(|| {
                end = w.to;
                w
            })
        })
        .collect()
}

/// Events of `sorted` in `[from, to)`.
pub fn count(sorted: &[i64], from: i64, to: i64) -> usize {
    sorted.partition_point(|&t| t < to) - sorted.partition_point(|&t| t < from)
}

/// The count of the window moved to each other day of the coin that has no notice window in those minutes.
pub fn other_days(c: &CoinWindows, w: &Window, events: &[i64]) -> Vec<usize> {
    let day = w.from.div_euclid(DAY_MS);
    c.days
        .iter()
        .filter(|&&d| d != day)
        .filter_map(|&d| {
            let shift = (d - day) * DAY_MS;
            let (from, to) = (w.from + shift, w.to + shift);
            let busy = c.busy.iter().any(|&(a, b)| a < to && from < b);
            (!busy).then(|| count(events, from, to))
        })
        .collect()
}

/// One notice's sum over its coins.
#[derive(Clone, Copy, Debug, Default)]
pub struct Sum {
    pub observed: f64,
    pub expected: f64,
}

#[derive(Debug, Default)]
pub struct Row {
    pub notices: usize,
    pub windows: usize,
    /// windows with no other day to compare with: not counted
    pub no_other: usize,
    pub observed: usize,
    pub notices_hit: usize,
    pub expected: f64,
    /// infinite: nothing on other days and something here; `None`: nothing in either
    pub ratio: Option<f64>,
    pub lo: Option<f64>,
    pub hi: Option<f64>,
    /// share of the draws of other days with at least the observed count
    pub p: f64,
}

pub struct Rng(pub u64);

impl Rng {
    /// splitmix64
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    pub fn below(&mut self, n: usize) -> usize {
        usize::try_from(self.next() % u64::try_from(n.max(1)).unwrap_or(1)).unwrap_or(0)
    }
}

pub const DRAWS: usize = 1_000;
const RESAMPLES: usize = 4_000;

fn num(x: usize) -> f64 {
    f64::from(u32::try_from(x).unwrap_or(u32::MAX))
}

/// The 2.5 and 97.5 percentiles of the ratio over notices drawn with replacement.
fn band(sums: &[Sum], rng: &mut Rng) -> (Option<f64>, Option<f64>) {
    let mut ratios: Vec<f64> = (0..RESAMPLES)
        .map(|_| {
            let mut total = Sum::default();
            for _ in 0..sums.len() {
                let s = sums.get(rng.below(sums.len())).copied().unwrap_or_default();
                total.observed += s.observed;
                total.expected += s.expected;
            }
            if total.expected > 0.0 {
                total.observed / total.expected
            } else if total.observed > 0.0 {
                f64::INFINITY
            } else {
                0.0
            }
        })
        .collect();
    ratios.sort_by(f64::total_cmp);
    let at = |permille: usize| {
        ratios
            .get(ratios.len().saturating_sub(1) * permille / 1000)
            .copied()
    };
    (at(25), at(975))
}

pub fn read(coins: &BTreeMap<String, CoinWindows>, events: &BTreeMap<String, Vec<i64>>) -> Row {
    let mut rng = Rng(1127);
    let mut row = Row::default();
    let mut sums: BTreeMap<usize, Sum> = BTreeMap::new();
    let mut draws = vec![0usize; DRAWS];
    for (coin, c) in coins {
        let ev = events.get(coin).map_or(&[][..], Vec::as_slice);
        for w in disjoint(c.windows.clone()) {
            let others = other_days(c, &w, ev);
            if others.is_empty() {
                row.no_other += 1;
                continue;
            }
            let got = count(ev, w.from, w.to);
            let expected = num(others.iter().sum()) / num(others.len());
            let s = sums.entry(w.notice).or_default();
            s.observed += num(got);
            s.expected += expected;
            row.windows += 1;
            row.observed += got;
            row.expected += expected;
            for d in &mut draws {
                *d += others.get(rng.below(others.len())).copied().unwrap_or(0);
            }
        }
    }
    let sums: Vec<Sum> = sums.into_values().collect();
    row.notices = sums.len();
    row.notices_hit = sums.iter().filter(|s| s.observed > 0.0).count();
    if row.expected > 0.0 {
        row.ratio = Some(num(row.observed) / row.expected);
    } else if row.observed > 0 {
        row.ratio = Some(f64::INFINITY);
    }
    if !sums.is_empty() {
        (row.lo, row.hi) = band(&sums, &mut rng);
        row.p = num(draws.iter().filter(|&&d| d >= row.observed).count()) / num(DRAWS);
    }
    row
}
