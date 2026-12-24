//! TK-1125: the anatomy of the wave (page `kb/task/TK-1125/mark-anatomy-draft.md`): the futures' price from 1 s before to 60 s after a
//! printed mark row, by the row's size, with the four controls. Descriptive: no order, no fee. A path is read for the OPEN half of the
//! days only: a row of a closed day keeps NaN prices unless `--closed-half` is given (nobody gives it), and only its count is printed.
//! `alpha-look mark-anatomy` without `--paths` prints the counts, the spread of the drawn zero and three rows by hand.

use super::record::Day;
use super::rows::{self, Mark};
use super::{date, f, n, DAY_MS, FIRST_DAY, LAST_DAY};
use alpha::wickentry::tape::CoinTape;
use anyhow::{anyhow, Context, Result};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

const HN: usize = 18;
const H: [i64; HN] = [
    -1_000, -500, -250, -100, -1, 50, 100, 150, 200, 250, 300, 500, 1_000, 2_000, 5_000, 10_000,
    30_000, 60_000,
];
const AT_250: usize = 9;
/// The horizons of «given back»: + 500 ms and later.
const BACK: std::ops::Range<usize> = 11..HN;
const OPEN_BLOCKS: [i64; 14] = [1, 2, 3, 5, 6, 8, 10, 11, 12, 17, 21, 23, 26, 27];
const SIZES: [&str; 5] = ["under 0.05", "0.05 - 0.3", "0.3 - 1", "1 - 2.9", "cap"];
const AGES: [i64; 3] = [2_000, 5_000, 10_000];
const DRAWS: usize = 1_000;
const BOOT: usize = 2_000;

pub struct Args {
    pub marks: PathBuf,
    /// the coin-hours fetched beside the store
    pub more: Option<PathBuf>,
    pub tape: PathBuf,
    pub blows: PathBuf,
    /// `<COIN>.json` of `/fapi/v1/constituents`
    pub weights: PathBuf,
    pub out: PathBuf,
    pub paths: bool,
    pub closed: bool,
    pub threads: usize,
}

type Path18 = [f32; HN];
const NO_PATH: Path18 = [f32::NAN; HN];

struct P {
    coin: u16,
    s: i64,
    moved: f32,
    /// the next row as the row foretells it, %; NaN = no next row
    next: f32,
    /// which row of a run of 0.3 % and more one way
    run: u16,
    /// the blow of 5 % it stands in (place in the coin's list)
    blow: Option<u32>,
    age: u8,
    /// a print in the second before the stamp
    live: bool,
    gap: f32,
    speed: f32,
    ten: f32,
    first_sec: bool,
    /// last print at or before S + h, % of the last print before S: any side, the buyers', the sellers'
    all: Path18,
    buy: Path18,
    sell: Path18,
    /// the same from S + 500 ms
    clock: Path18,
    /// highest and lowest print by + 1 s, by + 10 s, %
    far: [f32; 4],
    /// index x last ratio over the mark; the mark 1, 2, 3 rows on; the price at those rows + 250 ms, %
    debt: f32,
    marks: [f32; 3],
    prices: [f32; 3],
}

#[derive(Clone, Copy)]
struct Blow {
    way: f64,
    t0: i64,
    te: i64,
    pct: f64,
}

fn small(x: f64) -> f32 {
    #[allow(clippy::cast_possible_truncation)]
    let y = x as f32;
    y
}

fn open(day: i64) -> bool {
    OPEN_BLOCKS.contains(&((day - FIRST_DAY).div_euclid(3) + 1))
}

fn size(moved: f64) -> usize {
    match moved.abs() {
        x if x < 0.05 => 0,
        x if x < 0.3 => 1,
        x if x < 1.0 => 2,
        x if x < 2.9 => 3,
        _ => 4,
    }
}

fn read_blows(path: &Path) -> Result<HashMap<String, Vec<Blow>>> {
    let text = std::fs::read_to_string(path).with_context(|| path.display().to_string())?;
    let mut out: HashMap<String, Vec<Blow>> = HashMap::new();
    for line in text.lines().skip(1) {
        let p: Vec<&str> = line.split('\t').collect();
        let [coin, sd, t0, reference, ext, status, te, ..] = p[..] else {
            continue;
        };
        if status != "ok" {
            continue;
        }
        let (r, e): (f64, f64) = (reference.parse()?, ext.parse()?);
        let pct = (e / r - 1.0).abs() * 100.0;
        if pct >= 5.0 {
            out.entry(coin.into()).or_default().push(Blow {
                way: -sd.parse::<f64>()?,
                t0: t0.parse()?,
                te: te.parse()?,
                pct,
            });
        }
    }
    for v in out.values_mut() {
        v.sort_by_key(|b| b.t0);
    }
    Ok(out)
}

/// The mark rows of the store and of the fetched hours, one row a stamp.
fn marks(a: &Args, coin: &str) -> Vec<Mark> {
    let mut v = rows::load(&a.marks, coin).unwrap_or_default();
    if let Some(more) = &a.more {
        v.extend(rows::load(more, coin).unwrap_or_default());
        v.sort_by_key(|m| m.t);
        v.dedup_by_key(|m| m.t);
    }
    v
}

fn rel(x: f64, to: f64) -> f64 {
    (x / to - 1.0) * 100.0
}

fn path(day: &Day, s: i64, reference: f64) -> Path18 {
    H.map(|h| small(rel(day.last(s + h), reference)))
}

fn side_path(day: &Day, s: i64, reference: f64, buy: bool) -> Path18 {
    H.map(|h| small(rel(day.last_of(s + h, buy), reference)))
}

struct Got {
    rows: Vec<P>,
}

fn coin_pass(a: &Args, index: u16, coin: &str, blows: &[Blow]) -> Got {
    let v = marks(a, coin);
    let told = rows::told(&v);
    let left = super::gone(&a.tape, coin);
    // the ratio before each row, as `told` holds it, for the debt
    let mut ratio = vec![f64::NAN; v.len()];
    let mut r = f64::NAN;
    for (j, m) in v.iter().enumerate() {
        let Some(t) = told.get(j) else { break };
        if t.reset || (t.moved.abs() - 3.0).abs() >= 0.005 {
            r = m.mark / m.index;
        }
        ratio[j] = r;
    }
    let mut want: BTreeMap<i64, Vec<usize>> = BTreeMap::new();
    for (j, t) in told.iter().enumerate() {
        let Some(m) = v.get(j) else { break };
        let d = m.t.div_euclid(DAY_MS);
        if t.reset
            || !(FIRST_DAY..=LAST_DAY).contains(&d)
            || left.is_some_and(|g| (g - 1_800_000..=g + 300_000).contains(&m.t))
        {
            continue;
        }
        let near = blows.iter().any(|b| (b.t0..=b.te + 60_000).contains(&m.t));
        if t.moved.abs() >= 0.3 || near {
            want.entry(d).or_default().push(j);
        }
    }
    let mut tape = CoinTape::with_last_day(&a.tape, coin, LAST_DAY);
    let mut out = Vec::new();
    for (&d, js) in &want {
        let Some(day) = Day::load(&mut tape, d, LAST_DAY) else {
            continue;
        };
        let windows: Vec<(u32, i64, i64, f64)> = blows
            .iter()
            .enumerate()
            .filter(|(_, b)| (d * DAY_MS - 3_600_000..(d + 1) * DAY_MS).contains(&b.t0))
            .filter_map(|(k, b)| {
                let one = day.blow_marks(b.t0, b.way).0?;
                Some((u32::try_from(k).ok()?, one, b.te + 60_000, b.way))
            })
            .collect();
        let read = a.closed || open(d);
        for &j in js {
            let (Some(x), Some(t)) = (v.get(j), told.get(j)) else {
                continue;
            };
            let s = x.t;
            let blow = windows.iter().find(|w| (w.1..=w.2).contains(&s));
            if blow.is_none() && t.moved.abs() < 0.3 {
                continue;
            }
            let reference = day.last(s - 1);
            let next = told.get(j + 1).filter(|n| !n.reset).map(|n| n.foretold);
            let mut run = 1u16;
            let mut k = j;
            while t.moved.abs() >= 0.3 && k > 0 {
                k -= 1;
                let same = told
                    .get(k)
                    .is_some_and(|b| !b.reset && b.moved.abs() >= 0.3 && b.moved * t.moved > 0.0);
                if !same
                    || v.get(k + 1)
                        .zip(v.get(k))
                        .is_none_or(|(a, b)| a.t - b.t > 1_500)
                {
                    break;
                }
                run = run.saturating_add(1);
            }
            let age = blow.map_or(0, |w| {
                u8::try_from(AGES.iter().filter(|&&g| s - w.1 >= g).count()).unwrap_or(3)
            });
            let mut p = P {
                coin: index,
                s,
                moved: small(t.moved),
                next: next.map_or(f32::NAN, small),
                run,
                blow: blow.map(|w| w.0),
                age,
                live: day.from(s) > day.from(s - 1_000),
                gap: small(rel(reference, x.index / 1e8)),
                speed: small(rel(reference, day.last(s - 1_001))),
                ten: small(rel(reference, day.last(s - 10_001))),
                first_sec: s.rem_euclid(60_000) < 1_000,
                all: NO_PATH,
                buy: NO_PATH,
                sell: NO_PATH,
                clock: NO_PATH,
                far: [f32::NAN; 4],
                debt: small(rel(
                    x.index * ratio.get(j).copied().unwrap_or(f64::NAN),
                    x.mark,
                )),
                marks: [f32::NAN; 3],
                prices: [f32::NAN; 3],
            };
            if read {
                p.all = path(&day, s, reference);
                p.buy = side_path(&day, s, reference, true);
                p.sell = side_path(&day, s, reference, false);
                p.clock = path(&day, s + 500, day.last(s + 499));
                for (k, on) in [1_000, 10_000].into_iter().enumerate() {
                    let (lo, hi) = day.range(s - 1, s + on);
                    p.far[2 * k] = small(rel(hi, reference));
                    p.far[2 * k + 1] = small(rel(lo, reference));
                }
                for k in 1..=3usize {
                    let Some(m) = v.get(j + k).filter(|m| m.t - s <= 1_500 * 3) else {
                        continue;
                    };
                    p.marks[k - 1] = small(rel(m.mark, x.mark));
                    p.prices[k - 1] = small(rel(day.last(m.t + 250), reference));
                }
            }
            out.push(p);
        }
    }
    Got { rows: out }
}

fn weights(dir: &Path, coin: &str) -> Option<f64> {
    let text = std::fs::read_to_string(dir.join(format!("{coin}.json"))).ok()?;
    if !text.contains("\"constituents\"") {
        return None;
    }
    let Some(at) = text.find("\"binance_future\"") else {
        return Some(0.0);
    };
    let rest = text.get(at..)?;
    let w = rest.get(rest.find("\"weight\":\"")? + 10..)?;
    w.get(..w.find('"')?)?.parse().ok()
}

// ---------------------------------------------------------------- statistics

fn way(p: &P) -> f64 {
    if p.moved < 0.0 {
        -1.0
    } else {
        1.0
    }
}

fn cluster(p: &P, block: bool) -> (u16, i64) {
    let d = p.s.div_euclid(DAY_MS);
    if block {
        (0, (d - FIRST_DAY).div_euclid(3))
    } else {
        (p.coin, d)
    }
}

/// Sums of one path over rows.
#[derive(Clone, Copy)]
struct Sum {
    n: [f64; HN],
    x: [f64; HN],
}

impl Default for Sum {
    fn default() -> Sum {
        Sum {
            n: [0.0; HN],
            x: [0.0; HN],
        }
    }
}

impl Sum {
    fn add(&mut self, path: &Path18, side: f64) {
        for ((n, x), &v) in self.n.iter_mut().zip(&mut self.x).zip(path) {
            if v.is_finite() {
                *n += 1.0;
                *x += side * f64::from(v);
            }
        }
    }
    fn join(&mut self, o: &Sum) {
        for h in 0..HN {
            self.n[h] += o.n[h];
            self.x[h] += o.x[h];
        }
    }
    fn mean(&self) -> [f64; HN] {
        std::array::from_fn(|h| self.x[h] / self.n[h])
    }
}

fn mean_of<'a>(rows: impl Iterator<Item = &'a P>, pick: impl Fn(&P) -> &Path18) -> [f64; HN] {
    let mut s = Sum::default();
    for p in rows {
        s.add(pick(p), way(p));
    }
    s.mean()
}

struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % (n.max(1) as u64)).unwrap_or(0)
    }
}

fn quantile(mut v: Vec<f64>, q: f64) -> f64 {
    v.sort_by(f64::total_cmp);
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let at = ((n(v.len()) - 1.0) * q).round().max(0.0) as usize;
    v.get(at).copied().unwrap_or(f64::NAN)
}

/// The least of the steps from + 250 ms to a later horizon.
fn back_step(m: &[f64; HN]) -> f64 {
    BACK.map(|h| m[h] - m[AT_250]).fold(f64::INFINITY, f64::min)
}

/// The drawn zero: the labels dealt anew inside each blow among the rows of the same age. Returns every draw's mean path.
fn drawn(rows: &[P], treated: &[&P]) -> Vec<[f64; HN]> {
    let key = |p: &P| (p.coin, p.blow, p.age);
    let mut want: BTreeMap<(u16, Option<u32>, u8), Vec<f64>> = BTreeMap::new();
    for p in treated {
        want.entry(key(p)).or_default().push(way(p));
    }
    let mut pool: BTreeMap<(u16, Option<u32>, u8), Vec<&P>> = BTreeMap::new();
    for p in rows.iter().filter(|p| p.blow.is_some() && p.live) {
        if want.contains_key(&key(p)) {
            pool.entry(key(p)).or_default().push(p);
        }
    }
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    (0..DRAWS)
        .map(|_| {
            let mut s = Sum::default();
            for (k, sides) in &want {
                let Some(list) = pool.get_mut(k) else {
                    continue;
                };
                for (i, &side) in sides.iter().enumerate() {
                    if i >= list.len() {
                        break;
                    }
                    let j = i + rng.below(list.len() - i);
                    list.swap(i, j);
                    s.add(&list[i].all, side);
                }
            }
            s.mean()
        })
        .collect()
}

struct Zero {
    mean: [f64; HN],
    sd: [f64; HN],
    /// the 95 % of the largest of all horizons, in standard deviations
    max: f64,
    /// the 5 % of the least step back
    back: f64,
    back_sd: f64,
}

fn zero_of(draws: &[[f64; HN]]) -> Zero {
    let k = n(draws.len());
    let mean: [f64; HN] = std::array::from_fn(|h| draws.iter().map(|d| d[h]).sum::<f64>() / k);
    let sd: [f64; HN] = std::array::from_fn(|h| {
        (draws.iter().map(|d| (d[h] - mean[h]).powi(2)).sum::<f64>() / k).sqrt()
    });
    let max = quantile(
        draws
            .iter()
            .map(|d| {
                (0..HN)
                    .filter(|&h| sd[h] > 0.0)
                    .map(|h| ((d[h] - mean[h]) / sd[h]).abs())
                    .fold(0.0, f64::max)
            })
            .collect(),
        0.95,
    );
    let backs: Vec<f64> = draws.iter().map(back_step).collect();
    let bm = backs.iter().sum::<f64>() / k;
    let back_sd = (backs.iter().map(|x| (x - bm).powi(2)).sum::<f64>() / k).sqrt();
    Zero {
        mean,
        sd,
        max,
        back: quantile(backs, 0.05),
        back_sd,
    }
}

/// Thirds of a number turned the row's way.
struct Thirds([f64; 2]);

impl Thirds {
    fn of(treated: &[&P], pick: impl Fn(&P) -> f32) -> Thirds {
        let v: Vec<f64> = treated
            .iter()
            .map(|p| way(p) * f64::from(pick(p)))
            .filter(|x| x.is_finite())
            .collect();
        Thirds([quantile(v.clone(), 1.0 / 3.0), quantile(v, 2.0 / 3.0)])
    }
    fn at(&self, x: f64) -> usize {
        usize::from(x >= self.0[0]) + usize::from(x >= self.0[1])
    }
}

/// Treated (cell 0) and quiet rows of the same blows by the side and the third (cells 1 - 6), by cluster.
fn cells(
    rows: &[P],
    treated: &[&P],
    pick: impl Fn(&P) -> f32 + Copy,
    block: bool,
) -> (Vec<[Sum; 7]>, [f64; 7]) {
    let thirds = Thirds::of(treated, pick);
    let cell =
        |p: &P, side: f64| 1 + usize::from(side < 0.0) * 3 + thirds.at(side * f64::from(pick(p)));
    let blows: HashSet<(u16, Option<u32>)> = treated.iter().map(|p| (p.coin, p.blow)).collect();
    let mut by: BTreeMap<(u16, i64), [Sum; 7]> = BTreeMap::new();
    let mut weight = [0.0; 7];
    for p in treated {
        by.entry(cluster(p, block)).or_default()[0].add(&p.all, way(p));
        weight[cell(p, way(p))] += 1.0 / n(treated.len());
    }
    for p in rows {
        if p.live
            && p.blow.is_some()
            && f64::from(p.moved).abs() < 0.05
            && blows.contains(&(p.coin, p.blow))
        {
            for side in [1.0, -1.0] {
                by.entry(cluster(p, block)).or_default()[cell(p, side)].add(&p.all, side);
            }
        }
    }
    (by.into_values().collect(), weight)
}

fn total<const G: usize>(list: impl Iterator<Item = [Sum; G]>) -> [Sum; G] {
    let mut out = [Sum::default(); G];
    for a in list {
        for (o, x) in out.iter_mut().zip(&a) {
            o.join(x);
        }
    }
    out
}

/// The statistic (a value a horizon) and its 95 % band by resampling whole clusters.
fn boot<const G: usize>(
    clusters: &[[Sum; G]],
    stat: impl Fn(&[Sum; G]) -> [f64; HN],
) -> ([f64; HN], Vec<[f64; HN]>) {
    let point = stat(&total(clusters.iter().copied()));
    let mut rng = Rng(0x2545_F491_4F6C_DD1D);
    let draws = (0..BOOT)
        .map(|_| {
            let picks = (0..clusters.len()).map(|_| clusters[rng.below(clusters.len())]);
            stat(&total(picks))
        })
        .collect();
    (point, draws)
}

struct Band {
    point: f64,
    lo: f64,
    hi: f64,
}

/// The wider of the bands by 3-day blocks and by coin-days, for the step to + 250 ms and the least step back.
fn controlled(
    rows: &[P],
    treated: &[&P],
    pick: impl Fn(&P) -> f32 + Copy,
) -> ([f64; HN], Band, Band) {
    let mut diff = [f64::NAN; HN];
    let mut out: Option<(Band, Band)> = None;
    for block in [false, true] {
        let (clusters, weight) = cells(rows, treated, pick, block);
        let (point, draws) = boot(&clusters, |s| {
            let t = s[0].mean();
            std::array::from_fn(|h| {
                t[h] - (1..7)
                    .filter(|&c| weight[c] > 0.0 && s[c].n[h] > 0.0)
                    .map(|c| weight[c] * s[c].x[h] / s[c].n[h])
                    .sum::<f64>()
            })
        });
        diff = point;
        let band = |g: &dyn Fn(&[f64; HN]) -> f64| {
            let v: Vec<f64> = draws.iter().map(g).filter(|x| x.is_finite()).collect();
            Band {
                point: g(&point),
                lo: quantile(v.clone(), 0.025),
                hi: quantile(v, 0.975),
            }
        };
        let push = band(&|m| m[AT_250]);
        let back = band(&back_step);
        out = Some(match out {
            None => (push, back),
            Some((p, b)) => (
                if push.hi - push.lo > p.hi - p.lo {
                    push
                } else {
                    p
                },
                if back.hi - back.lo > b.hi - b.lo {
                    back
                } else {
                    b
                },
            ),
        });
    }
    let none = || Band {
        point: f64::NAN,
        lo: f64::NAN,
        hi: f64::NAN,
    };
    let (push, back) = out.unwrap_or_else(|| (none(), none()));
    (diff, push, back)
}

// ---------------------------------------------------------------- tables

struct Ctx {
    coins: Vec<String>,
    weights: Vec<Option<f64>>,
}

type Cut<'a> = (String, Box<dyn Fn(&P) -> bool + 'a>);

fn cuts(c: &Ctx) -> Vec<Cut<'_>> {
    let mut out: Vec<Cut<'_>> = Vec::new();
    for inside in [true, false] {
        for (k, name) in SIZES.iter().enumerate() {
            // quiet and small rows are read inside blows only
            if !inside && k < 2 {
                continue;
            }
            out.push((
                format!(
                    "size {name}, {}",
                    if inside { "in a blow" } else { "outside blows" }
                ),
                Box::new(move |p: &P| p.blow.is_some() == inside && size(f64::from(p.moved)) == k),
            ));
        }
    }
    let big = |p: &P| p.blow.is_some() && f64::from(p.moved).abs() >= 1.0;
    let mut add = |name: &str, keep: Box<dyn Fn(&P) -> bool>| {
        out.push((
            format!("1+ in a blow, {name}"),
            Box::new(move |p: &P| big(p) && keep(p)),
        ));
    };
    add("all", Box::new(|_| true));
    add(
        "next foretold on",
        Box::new(|p| p.next.abs() >= 0.3 && p.next * p.moved > 0.0),
    );
    add("next: nothing owed", Box::new(|p| p.next.abs() < 0.3));
    add(
        "next foretold back",
        Box::new(|p| p.next.abs() >= 0.3 && p.next * p.moved < 0.0),
    );
    add("first row of a run", Box::new(|p| p.run == 1));
    add("second", Box::new(|p| p.run == 2));
    add("later", Box::new(|p| p.run > 2));
    add("rise", Box::new(|p| p.moved > 0.0));
    add("fall", Box::new(|p| p.moved < 0.0));
    add(
        "index alone (futures under 1 % that way in 10 s)",
        Box::new(|p| p.moved.signum() * p.ten < 1.0),
    );
    add(
        "with the futures",
        Box::new(|p| p.moved.signum() * p.ten >= 1.0),
    );
    add(
        "without the minute's first second",
        Box::new(|p| !p.first_sec),
    );
    for (name, lo, hi) in [
        ("futures weight 0", -0.5, 1e-9),
        ("futures weight above 0", 1e-9, 2.0),
    ] {
        out.push((
            format!("1+ in a blow, {name}"),
            Box::new(move |p: &P| {
                big(p)
                    && c.weights
                        .get(usize::from(p.coin))
                        .copied()
                        .flatten()
                        .is_some_and(|w| w >= lo && w < hi)
            }),
        ));
    }
    out.push((
        "1+ in a blow, futures weight unknown".into(),
        Box::new(move |p: &P| {
            big(p)
                && c.weights
                    .get(usize::from(p.coin))
                    .copied()
                    .flatten()
                    .is_none()
        }),
    ));
    out
}

fn head() -> String {
    H.iter()
        .map(|h| format!("{h}"))
        .collect::<Vec<_>>()
        .join(" | ")
}

fn line(m: &[f64; HN]) -> String {
    m.iter()
        .map(|x| format!("{x:+.3}"))
        .collect::<Vec<_>>()
        .join(" | ")
}

fn count(s: &mut String, name: &str, rows: &[&P]) {
    let coins: HashSet<u16> = rows.iter().map(|p| p.coin).collect();
    let cd: HashSet<(u16, i64)> = rows.iter().map(|p| cluster(p, false)).collect();
    let _ = writeln!(
        s,
        "{name} | {} | {} | {}",
        rows.len(),
        coins.len(),
        cd.len()
    );
}

/// Counts of every cell on both halves (no price).
fn counts(c: &Ctx, rows: &[P]) -> String {
    let mut s = String::from("## counts (both halves; the closed half is counted only)\nhalf | cell | rows | coins | coin-days\n");
    for (half, is) in [("open", true), ("closed", false)] {
        for (name, keep) in cuts(c) {
            let list: Vec<&P> = rows
                .iter()
                .filter(|p| open(p.s.div_euclid(DAY_MS)) == is && keep(p))
                .collect();
            count(&mut s, &format!("{half} | {name}"), &list);
        }
        let dead = rows
            .iter()
            .filter(|p| open(p.s.div_euclid(DAY_MS)) == is && !p.live)
            .count();
        let _ = writeln!(s, "{half} | rows with no print in the second before the stamp (kept out of the paths) | {dead} | |");
    }
    s
}

fn open_live<'a>(rows: &'a [P], keep: &dyn Fn(&P) -> bool) -> Vec<&'a P> {
    rows.iter()
        .filter(|p| p.live && open(p.s.div_euclid(DAY_MS)) && keep(p))
        .collect()
}

/// The spread of the drawn zero of every table inside blows: no mean is printed.
fn spread(c: &Ctx, rows: &[P]) -> String {
    let mut s = format!("\n## the drawn zero's standard deviation by horizon, %, and the smallest mean seen in 80 of 100 (open half)\ntable | rows | what | {}\n", head());
    for (name, keep) in cuts(c) {
        let list = open_live(rows, &|p| p.blow.is_some() && keep(p));
        if list.len() < 30 {
            continue;
        }
        let z = zero_of(&drawn(rows, &list));
        let _ = writeln!(s, "{name} | {} | sd | {}", list.len(), line(&z.sd));
        let seen: [f64; HN] = std::array::from_fn(|h| 2.8 * z.sd[h]);
        let _ = writeln!(
            s,
            "{name} | {} | seen | {}  (step back: {:.3})",
            list.len(),
            line(&seen),
            2.8 * z.back_sd
        );
    }
    s
}

fn tables(c: &Ctx, rows: &[P]) -> String {
    let mut s = format!("## paths, % of the last print before the stamp, in the row's way (open half)\ntable | rows | coin-days | what | {}\n", head());
    // coins with a moved row (0.3 % and more) by second
    let mut crowd: HashMap<i64, HashSet<u16>> = HashMap::new();
    for p in rows.iter().filter(|p| p.moved.abs() >= 0.3) {
        crowd
            .entry(p.s.div_euclid(1_000))
            .or_default()
            .insert(p.coin);
    }
    for (name, keep) in cuts(c) {
        let list = open_live(rows, &*keep);
        if list.len() < 30 {
            let _ = writeln!(s, "{name} | {} | | under 30 rows, not printed", list.len());
            continue;
        }
        let cd: HashSet<(u16, i64)> = list.iter().map(|p| cluster(p, false)).collect();
        let tag = format!("{name} | {} | {}", list.len(), cd.len());
        let m = mean_of(list.iter().copied(), |p| &p.all);
        let _ = writeln!(s, "{tag} | path | {}", line(&m));
        let _ = writeln!(
            s,
            "{tag} | buyers' prints | {}",
            line(&mean_of(list.iter().copied(), |p| &p.buy))
        );
        let _ = writeln!(
            s,
            "{tag} | sellers' prints | {}",
            line(&mean_of(list.iter().copied(), |p| &p.sell))
        );
        let _ = writeln!(
            s,
            "{tag} | clock + 500 ms | {}",
            line(&mean_of(list.iter().copied(), |p| &p.clock))
        );
        // one vote a coin-day, and without the largest coin and day of the step to + 250 ms
        let mut votes: BTreeMap<(u16, i64), Sum> = BTreeMap::new();
        let (mut coin, mut day): (BTreeMap<u16, f64>, BTreeMap<i64, f64>) = Default::default();
        for p in &list {
            votes
                .entry(cluster(p, false))
                .or_default()
                .add(&p.all, way(p));
            let x = way(p) * f64::from(p.all[AT_250]);
            if x.is_finite() {
                *coin.entry(p.coin).or_default() += x;
                *day.entry(p.s.div_euclid(DAY_MS)).or_default() += x;
            }
        }
        let vote: [f64; HN] = std::array::from_fn(|h| {
            votes
                .values()
                .map(|v| v.x[h] / v.n[h])
                .filter(|x| x.is_finite())
                .sum::<f64>()
                / n(votes.len())
        });
        let _ = writeln!(s, "{tag} | one vote a coin-day | {}", line(&vote));
        let top_coin = coin
            .iter()
            .max_by(|a, b| a.1.abs().total_cmp(&b.1.abs()))
            .map(|x| *x.0);
        let top_day = day
            .iter()
            .max_by(|a, b| a.1.abs().total_cmp(&b.1.abs()))
            .map(|x| *x.0);
        let _ = writeln!(
            s,
            "{tag} | without the largest coin {} | {}",
            top_coin
                .and_then(|i| c.coins.get(usize::from(i)))
                .map_or("?", String::as_str),
            line(&mean_of(
                list.iter().copied().filter(|p| Some(p.coin) != top_coin),
                |p| &p.all
            ))
        );
        let _ = writeln!(
            s,
            "{tag} | without the largest day {} | {}",
            top_day.map_or_else(String::new, date),
            line(&mean_of(
                list.iter()
                    .copied()
                    .filter(|p| Some(p.s.div_euclid(DAY_MS)) != top_day),
                |p| &p.all
            ))
        );
        let hour = |p: &P| p.s.div_euclid(super::HOUR_MS);
        let mut hours: [BTreeMap<i64, f64>; 2] = Default::default();
        for p in &list {
            let at = |h: usize| way(p) * f64::from(p.all[h]);
            for (k, x) in [at(AT_250), at(BACK.end - 1) - at(AT_250)]
                .into_iter()
                .enumerate()
            {
                if x.is_finite() {
                    *hours[k].entry(hour(p)).or_default() += x;
                }
            }
        }
        let top = |k: usize, sign: f64| {
            hours[k]
                .iter()
                .max_by(|a, b| (sign * a.1).total_cmp(&(sign * b.1)))
                .map(|x| *x.0)
        };
        let without = |h: Option<i64>| {
            mean_of(list.iter().copied().filter(|p| Some(hour(p)) != h), |p| {
                &p.all
            })
        };
        let (push_hour, back_hour) = (top(0, m[AT_250].signum()), top(1, -1.0));
        let stamp = |h: Option<i64>| {
            h.and_then(|h| chrono::DateTime::from_timestamp_millis(h * super::HOUR_MS))
                .map_or_else(String::new, |t| t.format("%d.%m %H h").to_string())
        };
        let crowded = list
            .iter()
            .filter(|p| {
                crowd
                    .get(&p.s.div_euclid(1_000))
                    .is_some_and(|c| c.len() >= 20)
            })
            .count();
        let _ = writeln!(
            s,
            "{tag} | without the largest clock hour: step to +250 ms {:+.3} (hour {}), step back {:+.3} (hour {}); rows in seconds with 20 and more coins moved {:.3}",
            without(push_hour)[AT_250],
            stamp(push_hour),
            back_step(&without(back_hour)),
            stamp(back_hour),
            n(crowded) / n(list.len())
        );
        let far: [f64; 4] = std::array::from_fn(|k| {
            // on = the far end the row's way, back = against it
            list.iter()
                .map(|p| {
                    let side = way(p);
                    let at = 2 * (k / 2);
                    let on = k % 2 == 0;
                    let pick = if (side > 0.0) == on { at } else { at + 1 };
                    side * f64::from(p.far[pick])
                })
                .filter(|x| x.is_finite())
                .sum::<f64>()
                / n(list.len())
        });
        let _ = writeln!(
            s,
            "{tag} | furthest: on by 1 s {:+.3}, back by 1 s {:+.3}, on by 10 s {:+.3}, back by 10 s {:+.3}",
            far[0], far[1], far[2], far[3]
        );
        if list.iter().all(|p| p.blow.is_some()) {
            let z = zero_of(&drawn(rows, &list));
            let _ = writeln!(s, "{tag} | drawn zero, mean | {}", line(&z.mean));
            let top: [f64; HN] = std::array::from_fn(|h| z.mean[h] + z.max * z.sd[h]);
            let low: [f64; HN] = std::array::from_fn(|h| z.mean[h] - z.max * z.sd[h]);
            let _ = writeln!(
                s,
                "{tag} | drawn zero, upper 95 % of all horizons | {}",
                line(&top)
            );
            let _ = writeln!(
                s,
                "{tag} | drawn zero, lower 95 % of all horizons | {}",
                line(&low)
            );
            let _ = writeln!(
                s,
                "{tag} | step back: the least of +500 ms .. 60 s after +250 ms {:+.3}, the drawn zero's 5 % {:+.3}",
                back_step(&m),
                z.back
            );
            for (what, pick) in [("gap", 0), ("speed", 1)] {
                let get = move |p: &P| if pick == 0 { p.gap } else { p.speed };
                let (diff, push, back) = controlled(rows, &list, get);
                let _ = writeln!(
                    s,
                    "{tag} | less quiet rows of the same {what} third | {}",
                    line(&diff)
                );
                let _ = writeln!(
                    s,
                    "{tag} | the same, band: step to +250 ms {:+.3} [{:+.3}; {:+.3}] sees {:.3}; step back {:+.3} [{:+.3}; {:+.3}] sees {:.3}",
                    push.point,
                    push.lo,
                    push.hi,
                    (push.hi - push.lo) * 2.8 / 3.92,
                    back.point,
                    back.lo,
                    back.hi,
                    (back.hi - back.lo) * 2.8 / 3.92
                );
            }
        }
    }
    s
}

/// Pairs inside a blow: a row of 0.3 % and more against the nearest quiet second of the same blow; the step to + 250 ms less the step of
/// the 250 ms before the stamp, as a slope over the size.
fn slope(rows: &[P]) -> String {
    let y = |p: &P, side: f64| side * f64::from(p.all[AT_250] + p.all[2]);
    let mut quiet: HashMap<(u16, Option<u32>), Vec<&P>> = HashMap::new();
    for p in open_live(rows, &|p| {
        p.blow.is_some() && f64::from(p.moved).abs() < 0.05
    }) {
        quiet.entry((p.coin, p.blow)).or_default().push(p);
    }
    let mut pairs: Vec<(&P, f64, f64)> = Vec::new();
    for p in open_live(rows, &|p| {
        p.blow.is_some() && f64::from(p.moved).abs() >= 0.3
    }) {
        let Some(q) = quiet
            .get(&(p.coin, p.blow))
            .and_then(|v| v.iter().min_by_key(|q| (q.s - p.s).abs()))
        else {
            continue;
        };
        let d = y(p, way(p)) - y(q, way(p));
        if d.is_finite() {
            pairs.push((p, f64::from(p.moved).abs(), d));
        }
    }
    let mut s = String::from("\n## the slope over the size (pairs inside a blow, open half)\nsize | pairs | mean difference, %\n");
    for (k, name) in SIZES.iter().enumerate().skip(2) {
        let v: Vec<f64> = pairs
            .iter()
            .filter(|x| size(x.1) == k)
            .map(|x| x.2)
            .collect();
        let _ = writeln!(
            s,
            "{name} | {} | {:+.4}",
            v.len(),
            v.iter().sum::<f64>() / n(v.len())
        );
    }
    let fit = |v: &[[f64; 5]]| {
        let t = v.iter().fold([0.0; 5], |mut a, b| {
            for (x, y) in a.iter_mut().zip(b) {
                *x += y;
            }
            a
        });
        (t[0] * t[4] - t[1] * t[2]) / (t[0] * t[3] - t[1] * t[1])
    };
    for block in [false, true] {
        let mut by: BTreeMap<(u16, i64), [f64; 5]> = BTreeMap::new();
        for &(p, x, d) in &pairs {
            let e = by.entry(cluster(p, block)).or_default();
            for (a, b) in e.iter_mut().zip([1.0, x, d, x * x, x * d]) {
                *a += b;
            }
        }
        let v: Vec<[f64; 5]> = by.into_values().collect();
        let mut rng = Rng(0x1234_5678_9ABC_DEF1);
        let draws: Vec<f64> = (0..BOOT)
            .map(|_| {
                let pick: Vec<[f64; 5]> = (0..v.len()).map(|_| v[rng.below(v.len())]).collect();
                fit(&pick)
            })
            .collect();
        let _ = writeln!(
            s,
            "slope, % a 1 % of size, clusters by {}: {:+.4} [{:+.4}; {:+.4}], pairs {}",
            if block { "3-day blocks" } else { "coin-days" },
            fit(&v),
            quantile(draws.clone(), 0.025),
            quantile(draws, 0.975),
            pairs.len()
        );
    }
    s
}

/// Rows whose next row is foretold on: how far the mark went in 1, 2, 3 rows, and the price with it, by the debt.
fn debt(rows: &[P]) -> String {
    let mut s = String::from("\n## the debt of the mark (rows «on», open half; % in the row's way)\ndebt, % | rows | mark +1 | +2 | +3 rows | price at those rows + 250 ms: +1 | +2 | +3\n");
    for (name, lo, hi) in [
        ("under 3", -1e9, 3.0),
        ("3 - 6", 3.0, 6.0),
        ("6 - 10", 6.0, 10.0),
        ("10 and more", 10.0, 1e9),
    ] {
        let list = open_live(rows, &|p| {
            let d = way(p) * f64::from(p.debt);
            f64::from(p.moved).abs() >= 0.3
                && p.next.abs() >= 0.3
                && p.next * p.moved > 0.0
                && d >= lo
                && d < hi
        });
        let mean = |pick: &dyn Fn(&P) -> f32| {
            let v: Vec<f64> = list
                .iter()
                .map(|p| way(p) * f64::from(pick(p)))
                .filter(|x| x.is_finite())
                .collect();
            v.iter().sum::<f64>() / n(v.len())
        };
        let _ = write!(s, "{name} | {}", list.len());
        for k in 0..3 {
            let _ = write!(s, " | {:+.3}", mean(&|p| p.marks[k]));
        }
        for k in 0..3 {
            let _ = write!(s, " | {:+.3}", mean(&|p| p.prices[k]));
        }
        s.push('\n');
    }
    s
}

/// The mean paths by size inside blows with the quiet rows of the same gap and the drawn zero beside, as an svg.
fn picture(c: &Ctx, rows: &[P]) -> String {
    let mut lines: Vec<(String, &str, bool, [f64; HN])> = Vec::new();
    let colors = ["#888888", "#1f77b4", "#2ca02c", "#ff7f0e", "#d62728"];
    for (k, name) in SIZES.iter().enumerate() {
        let list = open_live(rows, &|p| p.blow.is_some() && size(f64::from(p.moved)) == k);
        if list.len() < 30 {
            continue;
        }
        let color = colors[k];
        let m = mean_of(list.iter().copied(), |p| &p.all);
        lines.push((format!("{name} ({})", list.len()), color, false, m));
        if k >= 2 {
            let (diff, _, _) = controlled(rows, &list, |p| p.gap);
            let quiet = std::array::from_fn(|h| m[h] - diff[h]);
            lines.push((format!("{name}: quiet rows, same gap"), color, true, quiet));
        }
    }
    let _ = c;
    let (w, h, left, top) = (1100.0, 620.0, 60.0, 30.0);
    let lo = lines
        .iter()
        .flat_map(|l| l.3)
        .filter(|x| x.is_finite())
        .fold(0.0, f64::min);
    let hi = lines
        .iter()
        .flat_map(|l| l.3)
        .filter(|x| x.is_finite())
        .fold(0.0, f64::max);
    let x = |i: usize| left + n(i) * (w - left - 320.0) / n(HN - 1);
    let y = |v: f64| top + (hi - v) / (hi - lo).max(1e-9) * (h - top - 50.0);
    let mut s = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" font-family=\"sans-serif\" font-size=\"11\"><rect width=\"100%\" height=\"100%\" fill=\"white\"/>\n<text x=\"{left}\" y=\"16\">Futures price around a mark row in a blow, % in the row's way (open half); dashed = quiet rows, same gap</text>\n");
    for k in 0..=8 {
        let v = lo + (hi - lo) * f64::from(k) / 8.0;
        let _ = writeln!(s, "<line x1=\"{left}\" x2=\"{}\" y1=\"{1:.1}\" y2=\"{1:.1}\" stroke=\"#e5e5e5\"/><text x=\"8\" y=\"{2:.1}\">{v:+.2}</text>", x(HN - 1), y(v), y(v) + 4.0);
    }
    for (i, t) in H.iter().enumerate() {
        let _ = writeln!(
            s,
            "<text x=\"{:.1}\" y=\"{}\" text-anchor=\"middle\">{}</text>",
            x(i),
            h - 28.0,
            if t.abs() >= 1_000 {
                format!("{}s", t / 1_000)
            } else {
                format!("{t}")
            }
        );
    }
    let _ = writeln!(s, "<line x1=\"{0:.1}\" x2=\"{0:.1}\" y1=\"{top}\" y2=\"{1}\" stroke=\"#999\" stroke-dasharray=\"2 3\"/>", x(4), h - 50.0);
    for (i, (name, color, dash, m)) in lines.iter().enumerate() {
        let points: Vec<String> = (0..HN)
            .filter(|&k| m[k].is_finite())
            .map(|k| format!("{:.1},{:.1}", x(k), y(m[k])))
            .collect();
        let dash = if *dash {
            " stroke-dasharray=\"5 4\""
        } else {
            ""
        };
        let _ = writeln!(
            s,
            "<polyline fill=\"none\" stroke=\"{color}\" stroke-width=\"1.8\"{dash} points=\"{}\"/>",
            points.join(" ")
        );
        let ly = top + 14.0 * n(i) + 10.0;
        let _ = writeln!(s, "<line x1=\"{}\" x2=\"{}\" y1=\"{ly}\" y2=\"{ly}\" stroke=\"{color}\" stroke-width=\"2\"{dash}/><text x=\"{}\" y=\"{}\">{name}</text>", w - 305.0, w - 280.0, w - 274.0, ly + 4.0);
    }
    s.push_str("</svg>\n");
    s
}

fn clock_text(t: i64) -> String {
    chrono::DateTime::from_timestamp_millis(t)
        .map_or_else(String::new, |x| x.format("%d.%m %H:%M:%S%.3f").to_string())
}

/// Three rows of the open half by hand: the middle one (by time) of the rows of 0.3 - 1, 1 - 2.9 and the cap inside blows.
fn hand(a: &Args, c: &Ctx, rows: &[P]) -> Result<String> {
    let mut s = String::from(
        "\n## three rows by hand (UTC; raw mark rows and raw prints of the open half)\n",
    );
    for (k, name) in SIZES.iter().enumerate().skip(2) {
        let list = open_live(rows, &|p| p.blow.is_some() && size(f64::from(p.moved)) == k);
        let Some(p) = list.get(list.len() / 2) else {
            continue;
        };
        let coin = c.coins.get(usize::from(p.coin)).map_or("?", String::as_str);
        let v = marks(a, coin);
        let told = rows::told(&v);
        let j = v.partition_point(|m| m.t < p.s);
        let _ = writeln!(s, "\n{coin}, size {name}: stamp {}", clock_text(p.s));
        for i in j.saturating_sub(2)..(j + 2).min(v.len()) {
            if let (Some(m), Some(t)) = (v.get(i), told.get(i)) {
                let _ = writeln!(
                    s,
                    "  mark row {} mark {:.8} index {:.8} printed {:+.3} %",
                    clock_text(m.t),
                    m.mark / 1e8,
                    m.index / 1e8,
                    t.moved
                );
            }
        }
        let mut tape = CoinTape::with_last_day(&a.tape, coin, LAST_DAY);
        let sl = tape.slice(p.s - 1_100, p.s + 1_100, p.s - 1_100);
        let last = |t: i64| {
            sl.t.partition_point(|&x| x <= t)
                .checked_sub(1)
                .and_then(|i| sl.t.get(i).zip(sl.pe8.get(i)))
        };
        for h in [-1_000, -250, -1, 100, 250, 500, 1_000] {
            if let Some((&t, &px)) = last(p.s + h) {
                let at = H
                    .iter()
                    .position(|&x| x == h)
                    .map_or(f32::NAN, |i| p.all[i]);
                let _ = writeln!(
                    s,
                    "  last print at {h:+} ms: {} {:.8}; the reader holds {at:+.4} %",
                    clock_text(t),
                    f(px) / 1e8
                );
            }
        }
    }
    Ok(s)
}

pub fn run(a: &Args) -> Result<String> {
    let mut coins: Vec<String> = Vec::new();
    for dir in std::iter::once(&a.marks).chain(a.more.as_ref()) {
        for e in std::fs::read_dir(dir)?.flatten() {
            if let Some(c) = e.file_name().to_str().and_then(|x| x.strip_suffix(".mk")) {
                coins.push(c.into());
            }
        }
    }
    coins.sort();
    coins.dedup();
    coins.retain(|c| c != super::DROPPED);
    let blows = read_blows(&a.blows)?;
    let next = std::sync::atomic::AtomicUsize::new(0);
    let done: std::sync::Mutex<Vec<(usize, Got)>> = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..a.threads.max(1) {
            s.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let (Some(coin), Ok(index)) = (coins.get(i), u16::try_from(i)) else {
                    break;
                };
                let got = coin_pass(
                    a,
                    index,
                    coin,
                    blows.get(coin).map_or(&[][..], Vec::as_slice),
                );
                if let Ok(mut list) = done.lock() {
                    list.push((i, got));
                }
            });
        }
    });
    let mut done = done.into_inner().map_err(|_| anyhow!("a worker died"))?;
    done.sort_by_key(|x| x.0);
    anyhow::ensure!(done.len() == coins.len(), "a coin was not read");
    let rows: Vec<P> = done.into_iter().flat_map(|x| x.1.rows).collect();
    let c = Ctx {
        weights: coins.iter().map(|x| weights(&a.weights, x)).collect(),
        coins,
    };
    std::fs::create_dir_all(&a.out)?;
    let mut blind = counts(&c, &rows);
    blind += &spread(&c, &rows);
    blind += &hand(a, &c, &rows)?;
    std::fs::write(a.out.join("anatomy-counts.txt"), &blind)?;
    if a.paths {
        let text = tables(&c, &rows) + &slope(&rows) + &debt(&rows);
        std::fs::write(a.out.join("anatomy-paths.txt"), &text)?;
        std::fs::write(a.out.join("anatomy-paths.svg"), picture(&c, &rows))?;
    }
    Ok(format!(
        "anatomy: {} rows of {} coins -> {}\n",
        rows.len(),
        c.coins.len(),
        a.out.display()
    ))
}

/// The coin-hours outside the store whose minute mark candle spans 2.9 % and more (the critic's `study.rs`), as a list for `wall-fetch`.
pub fn missing_hours(marks_dir: &Path, candles: &Path) -> Result<String> {
    let mut out = String::from("sym\tt_blow\n");
    let mut names: Vec<String> = std::fs::read_dir(candles)?
        .flatten()
        .filter_map(|e| {
            e.file_name()
                .to_str()
                .and_then(|x| x.strip_suffix(".csv"))
                .map(str::to_string)
        })
        .filter(|c| c != super::DROPPED)
        .collect();
    names.sort();
    for coin in names {
        let held: HashSet<i64> = std::fs::read_to_string(marks_dir.join(format!("{coin}.hours")))
            .unwrap_or_default()
            .lines()
            .filter(|l| l.ends_with("ok"))
            .filter_map(|l| l.split('\t').next()?.parse().ok())
            .collect();
        let text = std::fs::read_to_string(candles.join(format!("{coin}.csv")))?;
        let mut hours: Vec<i64> = text
            .lines()
            .filter_map(|l| {
                let mut f = l.split(',');
                let t: i64 = f.next()?.parse().ok()?;
                let (high, low): (f64, f64) = (f.next()?.parse().ok()?, f.next()?.parse().ok()?);
                let hour = t.div_euclid(super::HOUR_MS);
                (t.div_euclid(DAY_MS) >= FIRST_DAY
                    && t.div_euclid(DAY_MS) <= LAST_DAY
                    && rel(high, low) >= 2.9
                    && !held.contains(&hour))
                .then_some(hour)
            })
            .collect();
        hours.sort_unstable();
        hours.dedup();
        for h in hours {
            let _ = writeln!(out, "{coin}\t{}", h * super::HOUR_MS + super::HOUR_MS / 2);
        }
    }
    Ok(out)
}
