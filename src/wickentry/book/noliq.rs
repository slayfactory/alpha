//! `book noliq` (TK-1125, H-491, page PS-1526): a lot of cell 1700 (= 1504) whose blow has no forced liquidation of its side leaves at the
//! quick MACD of cell 1715 (6/52/21) when that break comes first and at fill + L or later; all others stay. Stored tables only: the walk of
//! the re-check map, the runs' lots, the vendor's liquidation hours, the tick store for the reference print and the price at fill + L.
//! Without `--money` the blind part only: counts and the pooled spread for the gate, no R by the mark.
//!
//! Owner: «таймер мне совсем не нравится. лучше макди покрути» · «лонги отделить от шортов» · «в анализе используй мпп и мпу тоже».

use anyhow::{ensure, Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use super::short::over_tape;
use super::{float, grant, load_based, num, step_before, Days, Lot, Table, DEPOSIT, FINE, GRIDS};
use crate::wickentry::book::read::{drawdown_of, quantile};
use crate::wickentry::book::tsv;
use crate::wickentry::newhighs::event::{before, Minutes, Tape};
use crate::wickentry::newhighs::liq::{self, Liq};
use crate::wickentry::retune::natr::Rng;
use crate::wickentry::tape::CoinTape;
use crate::wickwalk::num::f64_from_i64;

/// The slow exit (= 1504 in every stored lot) and the quick one.
const SLOW: u32 = 1700;
const QUICK: u32 = 1715;
/// The feed's own delay, fixed on 20 - 30 September 2026.
pub(crate) const L_MS: i64 = 1_200;
/// The row's «mark with the window to fill + 1.0 s».
const WIDE_WINDOW_MS: i64 = 1_000;
/// A lot this close to a PS-1493 event of its coin and side is OLD.
const OLD_MS: i64 = 60_000;
/// «none» needs a row of any coin this long before the decision.
const ALIVE_MS: i64 = 60_000;
const HOUR_MS: i64 = 3_600_000;
const REF_MS: i64 = 1_000;
/// Wild: this move, %, in the minute before the blow.
const WILD_PCT: f64 = 3.0;
const GATE: [f64; 2] = [0.5, 0.6];

pub struct Args {
    pub runs: Vec<PathBuf>,
    pub walk: PathBuf,
    pub days: PathBuf,
    /// `coin sd t …`: the PS-1493 events (the site book's entries)
    pub site: PathBuf,
    pub liq: PathBuf,
    pub tape: PathBuf,
    pub out: PathBuf,
    pub draws: usize,
    pub seed: u64,
    pub threads: usize,
    /// the money part; without it only the blind counts and the gate
    pub money: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Mark {
    Has,
    #[default]
    None,
    /// no row of the coin's side, and no row of any coin in the 60 s before the decision
    Silent,
}

/// `rows`: the coin's liquidations; `any`: the receipt times of every coin, sorted. `has` = a row of the blow's side (a long's lot: a
/// SELL), trade time in `[t_ref, upto]`, received by `decision`.
pub(crate) fn mark(
    rows: &[Liq],
    any: &[i64],
    sd: i8,
    t_ref: i64,
    upto: i64,
    decision: i64,
) -> Mark {
    let sell = sd > 0;
    if rows
        .iter()
        .any(|x| x.sell == sell && x.trade >= t_ref && x.trade <= upto && x.recv <= decision)
    {
        return Mark::Has;
    }
    let from = any.partition_point(|&r| r <= decision - ALIVE_MS);
    if any.get(from).is_some_and(|&r| r <= decision) {
        Mark::None
    } else {
        Mark::Silent
    }
}

/// The quick exit comes first and at fill + L or later.
pub(crate) fn fires(t_in: i64, out_quick: i64, out_slow: i64) -> bool {
    out_quick >= t_in + L_MS && out_quick < out_slow
}

/// What the tape says of a lot.
#[derive(Clone, Copy, Debug, Default)]
struct Seen {
    read: bool,
    /// the print 1 s before the blow and its price check
    t_ref: i64,
    ref_differs: bool,
    wild: Option<bool>,
    noise: Option<f64>,
    blow_usd: f64,
    med_sec_usd: f64,
    /// at fill + L the price is beyond the extreme (else back inside it)
    beyond: Option<bool>,
}

fn look(tape: &mut CoinTape, l: &Lot) -> Seen {
    let from = l.t_blow - 2 * HOUR_MS;
    let (s, v, _) = tape.slice_usd_bm(from, l.t_in + L_MS + 1, l.t_blow - HOUR_MS);
    let mut out = Seen::default();
    if !s.ok || s.t.is_empty() {
        return out;
    }
    let win = Tape {
        t: s.t,
        p: s.pe8,
        v,
        ..Tape::default()
    };
    let end = l.t_blow - REF_MS;
    let Some(jr) = win.t.partition_point(|&x| x <= end).checked_sub(1) else {
        return out;
    };
    let price = |p: i64| f64_from_i64(p) / 1e8;
    let tol = l.extreme.abs() * 1e-7;
    out.read = true;
    out.t_ref = win.time(jr);
    out.ref_differs = (price(win.price(jr)) - l.ref_price).abs() > tol;
    // the blow runs against the lot's side
    let d = -i64::from(l.sd);
    let b = before(&win, &Minutes::build(&win), jr, end, d);
    out.wild = b.moves[0].map(|m| m >= WILD_PCT);
    out.noise = b.noise;
    out.med_sec_usd = b.med_sec_usd;
    let i_e = (jr..win.len())
        .take_while(|&k| win.time(k) <= l.t_in)
        .find(|&k| (price(win.price(k)) - l.extreme).abs() <= tol)
        .unwrap_or(jr);
    out.blow_usd = win
        .v
        .get(jr + 1..=i_e.max(jr + 1).min(win.len().saturating_sub(1)))
        .map_or(0.0, |v| v.iter().sum());
    out.beyond = win
        .price_at(l.t_in + L_MS)
        .map(|p| f64::from(-l.sd) * (price(p) - l.extreme) > tol);
    out
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Cover {
    #[default]
    Full,
    NoFile,
    AfterEnd,
}

struct Pair<'a> {
    slow: &'a Lot,
    quick: &'a Lot,
    cover: Cover,
    mark: Mark,
    /// the same with the window to fill + 1.0 s
    mark_wide: Mark,
    /// `has` differs when the decision is at fill + L instead of the break
    at_l_differs: bool,
    old: bool,
    fine: bool,
    seen: Seen,
    fires: bool,
}

impl Pair<'_> {
    /// R of the cell's exit less R of the slow one, when the quick break fires.
    fn diff(&self) -> f64 {
        if self.fires {
            self.quick.r() - self.slow.r()
        } else {
            0.0
        }
    }
    fn new_full(&self) -> bool {
        !self.old && self.cover == Cover::Full
    }
    /// The object of the tests: NEW, a file, the break fires, the mark known.
    fn tested(&self) -> bool {
        self.new_full() && self.fires && self.mark != Mark::Silent
    }
    fn wild(&self) -> bool {
        self.seen.wild == Some(true)
    }
}

/// (mean, 2.5 %, 97.5 %, se, share of the draws at or below zero) of a statistic of clusters drawn with replacement; `stat` takes how many
/// times each cluster is drawn.
pub(super) fn boot(k: usize, draws: usize, seed: u64, stat: impl Fn(&[f64]) -> f64) -> [f64; 5] {
    let once = vec![1.0; k];
    let mean = stat(&once);
    let mut rng = Rng(seed);
    let mut w = vec![0.0; k];
    let mut all: Vec<f64> = (0..draws)
        .map(|_| {
            w.iter_mut().for_each(|x| *x = 0.0);
            for _ in 0..k {
                if let Some(x) = w.get_mut(rng.below(k)) {
                    *x += 1.0;
                }
            }
            stat(&w)
        })
        .filter(|x| x.is_finite())
        .collect();
    all.sort_by(f64::total_cmp);
    let n = float(all.len());
    let m = all.iter().sum::<f64>() / n;
    let se = (all.iter().map(|v| (v - m) * (v - m)).sum::<f64>() / n).sqrt();
    let low = all.partition_point(|&v| v <= 0.0);
    [
        mean,
        quantile(&all, 25),
        quantile(&all, 975),
        se,
        (float(low) + 1.0) / (n + 1.0),
    ]
}

/// The clusters of the lots: by 3-day block and by coin-day. Returns (number of clusters, the cluster of each lot) for both.
fn clusters(v: &[&Pair]) -> [(usize, Vec<usize>); 2] {
    let by = |key: &dyn Fn(&Pair) -> (String, usize)| {
        let mut ids: BTreeMap<(String, usize), usize> = BTreeMap::new();
        let of: Vec<usize> = v
            .iter()
            .map(|p| {
                let n = ids.len();
                *ids.entry(key(p)).or_insert(n)
            })
            .collect();
        (ids.len(), of)
    };
    [
        by(&|p| (String::new(), p.slow.block())),
        by(&|p| (p.slow.coin.clone(), p.slow.day())),
    ]
}

/// The wider of the two bands of a statistic of the lots' weights.
fn wider(v: &[&Pair], draws: usize, seed: u64, stat: impl Fn(&[f64]) -> f64) -> [f64; 5] {
    let [a, b] = clusters(v).map(|(k, of)| {
        boot(k, draws, seed, |w| {
            let lot: Vec<f64> = of
                .iter()
                .map(|&c| w.get(c).copied().unwrap_or(0.0))
                .collect();
            stat(&lot)
        })
    });
    if a[3] >= b[3] {
        a
    } else {
        b
    }
}

fn weighted_mean(x: &[f64], w: &[f64], keep: impl Fn(usize) -> bool) -> f64 {
    let (mut s, mut n) = (0.0, 0.0);
    for (i, (&x, &w)) in x.iter().zip(w).enumerate() {
        if keep(i) {
            s += x * w;
            n += w;
        }
    }
    s / n
}

/// Test 1: the mean difference of the `none` lots.
fn test1(v: &[&Pair], draws: usize, seed: u64, wide: bool) -> [f64; 5] {
    let m = |p: &Pair| if wide { p.mark_wide } else { p.mark };
    let only: Vec<&Pair> = v.iter().copied().filter(|p| m(p) == Mark::None).collect();
    let d: Vec<f64> = only.iter().map(|p| p.diff()).collect();
    wider(&only, draws, seed, |w| weighted_mean(&d, w, |_| true))
}

/// Test 2: `none` less `has` inside side x wild / other, weighted by the `none` lots.
fn test2(v: &[&Pair], draws: usize, seed: u64, wide: bool) -> [f64; 5] {
    let d: Vec<f64> = v.iter().map(|p| p.diff()).collect();
    let cell: Vec<usize> = v
        .iter()
        .map(|p| usize::from(p.slow.sd > 0) * 2 + usize::from(p.wild()))
        .collect();
    let has: Vec<bool> = v
        .iter()
        .map(|p| (if wide { p.mark_wide } else { p.mark }) == Mark::Has)
        .collect();
    wider(v, draws, seed, |w| {
        let mut sum = [[0.0f64; 2]; 4];
        let mut n = [[0.0f64; 2]; 4];
        for i in 0..d.len() {
            let (Some(&c), Some(&h), Some(&x), Some(&w)) =
                (cell.get(i), has.get(i), d.get(i), w.get(i))
            else {
                continue;
            };
            if let (Some(s), Some(k)) = (sum.get_mut(c), n.get_mut(c)) {
                let (sum, count) = if h {
                    (&mut s[1], &mut k[1])
                } else {
                    (&mut s[0], &mut k[0])
                };
                *sum += x * w;
                *count += w;
            }
        }
        let (mut out, mut tot) = (0.0, 0.0);
        for (s, k) in sum.iter().zip(&n) {
            if k[0] > 0.0 && k[1] > 0.0 {
                out += k[0] * (s[0] / k[0] - s[1] / k[1]);
                tot += k[0];
            }
        }
        out / tot
    })
}

/// The mean difference without the coin, or the 3-day block, that gives the most of its sum.
fn without_best<K: Ord + Clone>(v: &[&Pair], key: impl Fn(&Pair) -> K) -> f64 {
    let mut by: BTreeMap<K, f64> = BTreeMap::new();
    for p in v {
        *by.entry(key(p)).or_default() += p.diff();
    }
    let Some((best, _)) = by.into_iter().max_by(|a, b| a.1.total_cmp(&b.1)) else {
        return f64::NAN;
    };
    let rest: Vec<f64> = v
        .iter()
        .filter(|p| key(p) != best)
        .map(|p| p.diff())
        .collect();
    rest.iter().sum::<f64>() / float(rest.len())
}

fn avg(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / float(v.len())
}

/// What a lot's row is cut in halves by.
type Feature = fn(&Pair<'_>) -> Option<f64>;

/// One row, long and short apart.
fn row(t: &mut Table, name: &str, v: &[&Pair], draws: usize, seed: u64) {
    for (side, sd) in [("all", 0), ("long", 1), ("short", -1)] {
        let lots: Vec<&Pair> = v
            .iter()
            .copied()
            .filter(|p| sd == 0 || p.slow.sd == sd)
            .collect();
        let f: Vec<&Pair> = lots.iter().copied().filter(|p| p.fires).collect();
        let d: Vec<f64> = f.iter().map(|p| p.diff()).collect();
        let b = if f.len() > 1 {
            wider(&f, draws, seed, |w| weighted_mean(&d, w, |_| true))
        } else {
            [f64::NAN; 5]
        };
        let of = |g: &dyn Fn(&Pair) -> f64, on: &[&Pair]| {
            avg(&on.iter().map(|p| g(p)).collect::<Vec<_>>())
        };
        let sec = |l: &Lot| f64_from_i64(l.t_out - l.t_in) / 1e3;
        t.push(&[
            name.into(),
            side.into(),
            num(float(lots.len()) / GRIDS),
            num(float(f.len()) / GRIDS),
            num(b[0]),
            num(b[1]),
            num(b[2]),
            num(2.8 * b[3]),
            num(d.iter().sum::<f64>() / GRIDS),
            num(of(&|p| p.slow.r(), &lots)),
            num(of(&|p| p.slow.r() + p.diff(), &lots)),
            num(of(&|p| p.slow.r(), &f)),
            num(of(&|p| p.quick.r(), &f)),
            num(of(&|p| p.slow.mfe_r, &f)),
            num(of(&|p| p.slow.mae_r, &f)),
            num(of(&|p| sec(p.slow), &f)),
            num(of(&|p| p.quick.mfe_r, &f)),
            num(of(&|p| p.quick.mae_r, &f)),
            num(of(&|p| sec(p.quick), &f)),
        ]);
    }
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    quantile(&v, 500)
}

/// `coin sd t` of the site book.
fn read_site(path: &Path) -> Result<HashMap<(String, i8), Vec<i64>>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(&head, ["coin", "sd", "t"])?;
    let mut out: HashMap<(String, i8), Vec<i64>> = HashMap::new();
    for line in lines {
        let line = line?;
        let [coin, sd, t] = tsv::fields(&line, &at)?;
        out.entry((coin.to_string(), tsv::parse(sd)?))
            .or_default()
            .push(tsv::parse(t)?);
    }
    Ok(out)
}

/// The hours of the files in the directory (ms / 3 600 000).
fn file_hours(dir: &Path) -> Result<BTreeSet<i64>> {
    let mut out = BTreeSet::new();
    for e in std::fs::read_dir(dir).with_context(|| format!("list {}", dir.display()))? {
        let name = e?.file_name().to_string_lossy().into_owned();
        let Some(stem) = name.strip_suffix(".parquet") else {
            continue;
        };
        let t =
            chrono::NaiveDateTime::parse_from_str(&format!("{stem}:00:00"), "%Y-%m-%d_%H:%M:%S")?;
        out.insert(t.and_utc().timestamp_millis() / HOUR_MS);
    }
    Ok(out)
}

pub fn run(a: &Args) -> Result<()> {
    let (_, days, lots) = load_based(&a.runs, &a.walk, &a.days, SLOW)?;
    let slow: Vec<&Lot> = lots.iter().filter(|l| l.cell == SLOW).collect();
    let quick: HashMap<(u32, &str, i8, i64), &Lot> = lots
        .iter()
        .filter(|l| l.cell == QUICK)
        .map(|l| ((l.phase, l.coin.as_str(), l.sd, l.t_in), l))
        .collect();
    let pairs: Vec<(&Lot, &Lot)> = slow
        .iter()
        .filter_map(|s| {
            quick
                .get(&(s.phase, s.coin.as_str(), s.sd, s.t_in))
                .map(|&q| (*s, q))
        })
        .collect();
    ensure!(!pairs.is_empty(), "no pair of {SLOW} and {QUICK}");
    let seen = over_tape(
        &a.tape,
        &pairs,
        |p| &p.0.coin,
        a.threads,
        |tape, p| look(tape, p.0),
    );
    let site = read_site(&a.site)?;
    let pairs = mark_pairs(a, &pairs, &seen, &site, &days)?;
    std::fs::create_dir_all(&a.out)?;
    let v: Vec<&Pair> = pairs.iter().collect();
    counts(a, &v, slow.len(), quick.len())?;
    gate(a, &v)?;
    if a.money {
        money(a, &v)?;
    }
    Ok(())
}

fn mark_pairs<'a>(
    a: &Args,
    pairs: &[(&'a Lot, &'a Lot)],
    seen: &[Seen],
    site: &HashMap<(String, i8), Vec<i64>>,
    days: &Days,
) -> Result<Vec<Pair<'a>>> {
    let files = file_hours(&a.liq)?;
    let end = files.last().copied().context("no liquidation file")?;
    // the hours a lot's mark reads: from the reference print to the latest decision, and the minute before the earliest one
    let span = |p: &(&Lot, &Lot), s: &Seen| {
        let t_ref = if s.read { s.t_ref } else { p.0.t_blow - REF_MS };
        let lo = t_ref.min(p.0.t_in + L_MS - ALIVE_MS);
        (
            lo.div_euclid(HOUR_MS),
            (p.1.t_out.min(p.0.t_out).max(p.0.t_in + L_MS)).div_euclid(HOUR_MS),
        )
    };
    let need: BTreeSet<i64> = pairs
        .iter()
        .zip(seen)
        .flat_map(|(p, s)| {
            let (x, y) = span(p, s);
            x..=y
        })
        .filter(|h| files.contains(h))
        .collect();
    let feed = liq::load_hours(&a.liq, &need.iter().copied().collect::<Vec<_>>(), a.threads)?;
    let mut any: Vec<i64> = feed.by_sym.values().flatten().map(|x| x.recv).collect();
    any.sort_unstable();
    Ok(pairs
        .iter()
        .zip(seen)
        .map(|(p, s)| {
            let (slow, quick) = *p;
            let (x, y) = span(p, s);
            let cover = if slow.t_in >= (end + 1) * HOUR_MS {
                Cover::AfterEnd
            } else if (x..=y).all(|h| files.contains(&h)) {
                Cover::Full
            } else {
                Cover::NoFile
            };
            let fired = fires(slow.t_in, quick.t_out, slow.t_out);
            let at = if fired { quick.t_out } else { slow.t_in + L_MS };
            let t_ref = if s.read {
                s.t_ref
            } else {
                slow.t_blow - REF_MS
            };
            let rows = feed.by_sym.get(&slow.coin).map_or(&[][..], Vec::as_slice);
            let from = rows.partition_point(|x| x.trade < t_ref);
            let rows = rows.get(from..).unwrap_or(&[]);
            let of = |upto: i64, at: i64| mark(rows, &any, slow.sd, t_ref, upto, at);
            let m = of(slow.t_in, at);
            let old = site
                .get(&(slow.coin.clone(), slow.sd))
                .is_some_and(|t| t.iter().any(|&t| (t - slow.t_in).abs() <= OLD_MS));
            Pair {
                slow,
                quick,
                cover,
                mark: m,
                mark_wide: of(slow.t_in + WIDE_WINDOW_MS, at),
                at_l_differs: of(slow.t_in, slow.t_in + L_MS) != m,
                old,
                fine: step_before(slow, days).is_some_and(|s| s < FINE),
                seen: *s,
                fires: fired,
            }
        })
        .collect())
}

/// The blind counts, lots a grid, beside the critic's.
fn counts(a: &Args, v: &[&Pair], slow: usize, quick: usize) -> Result<()> {
    let mut t = Table::new("noliq-counts.tsv", "row lots_a_grid critic");
    let mut add = |name: &str, f: &dyn Fn(&Pair) -> bool, critic: &str| {
        let n = float(v.iter().filter(|p| f(p)).count()) / GRIDS;
        t.push(&[name.into(), num(n), critic.into()]);
    };
    add("pairs", &|_| true, "-");
    add("no_liquidation_file", &|p| p.cover == Cover::NoFile, "145");
    add("after_feed_end", &|p| p.cover == Cover::AfterEnd, "147");
    add("with_file", &|p| p.cover == Cover::Full, "1028.5");
    add("old", &|p| p.cover == Cover::Full && p.old, "235");
    add("new", &|p| p.new_full(), "793");
    add(
        "new_break_first_after_L",
        &|p| p.new_full() && p.fires,
        "420.5",
    );
    add(
        "new_break_not_first_or_before_L",
        &|p| p.new_full() && !p.fires,
        "-",
    );
    add(
        "new_fired_none",
        &|p| p.tested() && p.mark == Mark::None,
        "275.5",
    );
    add(
        "new_fired_has",
        &|p| p.tested() && p.mark == Mark::Has,
        "145",
    );
    add(
        "new_fired_silent",
        &|p| p.new_full() && p.fires && p.mark == Mark::Silent,
        "about 1",
    );
    add(
        "new_fired_none_wild",
        &|p| p.tested() && p.mark == Mark::None && p.wild(),
        "34",
    );
    add(
        "new_fired_has_wild",
        &|p| p.tested() && p.mark == Mark::Has && p.wild(),
        "62.5",
    );
    add(
        "new_fired_none_long",
        &|p| p.tested() && p.mark == Mark::None && p.slow.sd > 0,
        "-",
    );
    add(
        "new_fired_has_long",
        &|p| p.tested() && p.mark == Mark::Has && p.slow.sd > 0,
        "-",
    );
    add(
        "new_fired_none_wide_window",
        &|p| p.new_full() && p.fires && p.mark_wide == Mark::None,
        "-",
    );
    add(
        "new_fired_has_wide_window",
        &|p| p.new_full() && p.fires && p.mark_wide == Mark::Has,
        "-",
    );
    add(
        "new_fired_mark_differs_at_fill_plus_L",
        &|p| p.tested() && p.at_l_differs,
        "0",
    );
    add("tape_unread", &|p| !p.seen.read, "-");
    add("ref_price_differs", &|p| p.seen.ref_differs, "-");
    add(
        "wild_unknown",
        &|p| p.seen.read && p.seen.wild.is_none(),
        "-",
    );
    add(
        "price_at_fill_plus_L_unknown",
        &|p| p.seen.beyond.is_none(),
        "-",
    );
    t.push(&[
        "cell_1700_lots".into(),
        num(float(slow) / GRIDS),
        "-".into(),
    ]);
    t.push(&[
        "cell_1715_lots".into(),
        num(float(quick) / GRIDS),
        "-".into(),
    ]);
    t.write(&a.out)
}

/// 2.8 SE of the two tests from the spread of (R quick - R slow) pooled over `none` and `has`: no mean by the mark is read.
fn gate(a: &Args, v: &[&Pair]) -> Result<()> {
    let pool: Vec<&Pair> = v.iter().copied().filter(|p| p.tested()).collect();
    let d: Vec<f64> = pool.iter().map(|p| p.diff()).collect();
    let se = wider(&pool, a.draws, a.seed, |w| weighted_mean(&d, w, |_| true))[3];
    let n = float(pool.len());
    let mean = d.iter().sum::<f64>() / n;
    let sd = (d.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / n).sqrt();
    let mut cells = [[0.0f64; 2]; 4];
    for p in &pool {
        let c = usize::from(p.slow.sd > 0) * 2 + usize::from(p.wild());
        if let Some(x) = cells.get_mut(c) {
            let slot = if p.mark == Mark::Has {
                &mut x[1]
            } else {
                &mut x[0]
            };
            *slot += 1.0;
        }
    }
    let none: f64 = cells.iter().map(|c| c[0]).sum();
    let used: f64 = cells
        .iter()
        .filter(|c| c[0] > 0.0 && c[1] > 0.0)
        .map(|c| c[0])
        .sum();
    let two: f64 = cells
        .iter()
        .filter(|c| c[0] > 0.0 && c[1] > 0.0)
        .map(|c| (c[0] / used).powi(2) * (1.0 / c[0] + 1.0 / c[1]))
        .sum();
    let se1 = 2.8 * se * (n / none).sqrt();
    let se2 = 2.8 * se * (n * two).sqrt();
    let mut t = Table::new("noliq-gate.tsv", "row value limit word");
    let mut add = |name: &str, x: f64, limit: Option<f64>| {
        t.push(&[
            name.into(),
            num(x),
            limit.map_or_else(|| "-".into(), num),
            limit.map_or_else(
                || "-".into(),
                |l| (if x <= l { "open" } else { "no word" }).into(),
            ),
        ]);
    };
    add("sd_of_diff_R_pooled", sd, None);
    add("se_pooled_wider_cluster", se, None);
    add("2.8se_test1", se1, Some(GATE[0]));
    add("2.8se_test2", se2, Some(GATE[1]));
    t.write(&a.out)
}

fn money(a: &Args, v: &[&Pair]) -> Result<()> {
    let (draws, seed) = (a.draws, a.seed);
    let object: Vec<&Pair> = v.iter().copied().filter(|p| p.tested()).collect();
    let mut tests = Table::new(
        "noliq-tests.tsv",
        "test window mean_r lo hi se28 p holm oct_r nov_dec_r without_best_coin_r without_best_block_r lots_a_grid seen",
    );
    let mut seen1 = false;
    for (window, wide) in [("to_fill", false), ("to_fill_plus_1s", true)] {
        let (x, y) = (
            test1(&object, draws, seed, wide),
            test2(&object, draws, seed, wide),
        );
        let pass = super::holm(&[x[4], y[4]], 0.025);
        let m = |p: &Pair| if wide { p.mark_wide } else { p.mark };
        let none: Vec<&Pair> = object
            .iter()
            .copied()
            .filter(|p| m(p) == Mark::None)
            .collect();
        let part = |keep: &dyn Fn(usize) -> bool| {
            avg(&none
                .iter()
                .filter(|p| keep(p.slow.month()))
                .map(|p| p.diff())
                .collect::<Vec<_>>())
        };
        let (oct, late) = (part(&|m| m == 0), part(&|m| m > 0));
        let coin = without_best(&none, |p| p.slow.coin.clone());
        let block = without_best(&none, |p| p.slow.block());
        for (i, b) in [x, y].into_iter().enumerate() {
            let held = pass.get(i).copied().unwrap_or(false)
                && (i == 1 || (oct > 0.0 && late > 0.0 && coin > 0.0 && block > 0.0));
            if i == 0 && !wide {
                seen1 = held;
            }
            tests.push(&[
                (i + 1).to_string(),
                window.into(),
                num(b[0]),
                num(b[1]),
                num(b[2]),
                num(2.8 * b[3]),
                num(b[4]),
                u8::from(pass.get(i).copied().unwrap_or(false)).to_string(),
                if i == 0 { num(oct) } else { "-".into() },
                if i == 0 { num(late) } else { "-".into() },
                if i == 0 { num(coin) } else { "-".into() },
                if i == 0 { num(block) } else { "-".into() },
                num(float(none.len()) / GRIDS),
                u8::from(held).to_string(),
            ]);
        }
    }
    tests.write(&a.out)?;

    let mut t = Table::new(
        "noliq-rows.tsv",
        "row side lots fired diff_r lo hi se28 sum_diff_r slow_r_all cell_r_all slow_r quick_r slow_mfe slow_mae slow_sec quick_mfe quick_mae quick_sec",
    );
    let new: Vec<&Pair> = v.iter().copied().filter(|p| p.new_full()).collect();
    let mut add = |name: &str, from: &[&Pair<'_>], f: &dyn Fn(&Pair<'_>) -> bool| {
        let v: Vec<&Pair> = from.iter().copied().filter(|&p| f(p)).collect();
        row(&mut t, name, &v, draws, seed);
    };
    add("new", &new, &|_| true);
    add("new_none", &new, &|p| p.mark == Mark::None);
    add("new_has", &new, &|p| p.mark == Mark::Has);
    add("new_silent", &new, &|p| p.mark == Mark::Silent);
    add("new_none_fine_step", &new, &|p| {
        p.mark == Mark::None && p.fine
    });
    add("new_has_fine_step", &new, &|p| {
        p.mark == Mark::Has && p.fine
    });
    add("new_none_wild", &new, &|p| p.mark == Mark::None && p.wild());
    add("new_has_wild", &new, &|p| p.mark == Mark::Has && p.wild());
    add("new_none_other", &new, &|p| {
        p.mark == Mark::None && !p.wild()
    });
    add("new_has_other", &new, &|p| p.mark == Mark::Has && !p.wild());
    add("new_none_to_fill_plus_1s", &new, &|p| {
        p.mark_wide == Mark::None
    });
    add("new_has_to_fill_plus_1s", &new, &|p| {
        p.mark_wide == Mark::Has
    });
    // his split, beside the mark and two by two
    add("new_back_inside", &new, &|p| p.seen.beyond == Some(false));
    add("new_beyond", &new, &|p| p.seen.beyond == Some(true));
    add("new_none_back_inside", &new, &|p| {
        p.mark == Mark::None && p.seen.beyond == Some(false)
    });
    add("new_none_beyond", &new, &|p| {
        p.mark == Mark::None && p.seen.beyond == Some(true)
    });
    add("new_has_back_inside", &new, &|p| {
        p.mark == Mark::Has && p.seen.beyond == Some(false)
    });
    add("new_has_beyond", &new, &|p| {
        p.mark == Mark::Has && p.seen.beyond == Some(true)
    });
    add("every_lot_back_inside", v, &|p| {
        p.seen.beyond == Some(false)
    });
    add("every_lot_beyond", v, &|p| p.seen.beyond == Some(true));
    // by halves of the tested lots' median
    let half =
        |g: &dyn Fn(&Pair) -> Option<f64>| median(object.iter().filter_map(|p| g(p)).collect());
    let noise = half(&|p| p.seen.noise);
    let usd = half(&|p| Some(p.seen.blow_usd));
    let sec = half(&|p| Some(p.seen.med_sec_usd));
    let halves: [(&str, f64, Feature); 3] = [
        ("noise", noise, |p| p.seen.noise),
        ("blow_usd", usd, |p| p.seen.read.then_some(p.seen.blow_usd)),
        ("median_second", sec, |p| {
            p.seen.read.then_some(p.seen.med_sec_usd)
        }),
    ];
    for (name, mid, g) in &halves {
        for (word, m) in [("none", Mark::None), ("has", Mark::Has)] {
            add(&format!("{word}_{name}_low"), &new, &|p| {
                p.mark == m && g(p).is_some_and(|x| x <= *mid)
            });
            add(&format!("{word}_{name}_high"), &new, &|p| {
                p.mark == m && g(p).is_some_and(|x| x > *mid)
            });
        }
    }
    add("old_none", v, &|p| {
        p.old && p.cover == Cover::Full && p.mark == Mark::None
    });
    add("old_has", v, &|p| {
        p.old && p.cover == Cover::Full && p.mark == Mark::Has
    });
    // every row a drop takes away
    add("drop_old", v, &|p| p.old && p.cover == Cover::Full);
    add("drop_no_file", v, &|p| p.cover == Cover::NoFile);
    add("drop_after_feed_end", v, &|p| p.cover == Cover::AfterEnd);
    add("drop_new_break_not_first_or_before_L", &new, &|p| !p.fires);
    t.write(&a.out)?;
    quick_alone(a, v)?;
    if seen1 {
        deposit(a, v)?;
    }
    Ok(())
}

/// R quick - R slow with no rule of the cell: every pair, and what the «first and at fill + L or later» condition takes and leaves. The sum
/// over every pair is the quick exit on all lots (recheck map, P15).
fn quick_alone(a: &Args, v: &[&Pair]) -> Result<()> {
    type Group = (&'static str, fn(&Pair<'_>) -> bool);
    let groups: [Group; 4] = [
        ("every_pair", |_| true),
        ("break_first_before_l", |p| {
            p.quick.t_out < p.slow.t_out && !p.fires
        }),
        ("break_first_at_l_or_later", |p| p.fires),
        ("break_not_first", |p| p.quick.t_out >= p.slow.t_out),
    ];
    let mut t = Table::new(
        "noliq-quick.tsv",
        "set group side lots sum_diff_r mean_diff_r",
    );
    for (set, new_only) in [("new", true), ("every_lot", false)] {
        for (group, keep) in groups {
            for (side, sd) in [("all", 0), ("long", 1), ("short", -1)] {
                let d: Vec<f64> = v
                    .iter()
                    .filter(|p| !new_only || p.new_full())
                    .filter(|p| sd == 0 || p.slow.sd == sd)
                    .filter(|p| keep(p))
                    .map(|p| p.quick.r() - p.slow.r())
                    .collect();
                t.push(&[
                    set.into(),
                    group.into(),
                    side.into(),
                    num(float(d.len()) / GRIDS),
                    num(d.iter().sum::<f64>() / GRIDS),
                    num(avg(&d)),
                ]);
            }
        }
    }
    t.write(&a.out)
}

/// The cell against 1504 on one 500 $ deposit: $ at 1504's drawdown.
fn deposit(a: &Args, v: &[&Pair]) -> Result<()> {
    let slow: Vec<Lot> = v.iter().map(|p| p.slow.clone()).collect();
    let cell: Vec<Lot> = v
        .iter()
        .map(|p| {
            if p.fires && p.mark == Mark::None && p.cover == Cover::Full {
                p.quick.clone()
            } else {
                p.slow.clone()
            }
        })
        .collect();
    let of = |lots: &[Lot]| {
        let granted = grant(&lots.iter().collect::<Vec<_>>());
        let total: f64 = granted.iter().map(|l| l.usd()).sum::<f64>() / GRIDS;
        let mut by: BTreeMap<u32, Vec<(i64, f64)>> = BTreeMap::new();
        for l in &granted {
            by.entry(l.phase).or_default().push((l.t_out, l.usd()));
        }
        let dd: Vec<f64> = by.values_mut().map(|x| drawdown_of(x).0).collect();
        (total, avg(&dd))
    };
    let (base, base_dd) = of(&slow);
    let (ours, ours_dd) = of(&cell);
    let mut t = Table::new(
        "noliq-deposit.tsv",
        "cell usd dd_usd usd_at_1504_dd pct_of_deposit",
    );
    for (name, total, dd) in [("1504", base, base_dd), ("cell", ours, ours_dd)] {
        let at = total * (base_dd / dd).abs();
        t.push(&[
            name.into(),
            num(total),
            num(dd),
            num(at),
            num(at / DEPOSIT * 100.0),
        ]);
    }
    t.write(&a.out)
}
