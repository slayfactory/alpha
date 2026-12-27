//! TK-1125 H-604 (`kb/task/TK-1125/december-regime.md`): what regime December is. The strategy's weeks opened as a product (sticks,
//! orders, fills, lots, $ a lot) beside the market's columns of the same days, the rank correlations, the likeness, the draws and what was
//! known the evening before. Reads stored files only; a day outside 1.02 - 31.07 and 1.10 - 25.12 is never decoded.

// rows and grids are indexed by positions built beside them, as in `markwho/`
#![allow(clippy::indexing_slicing)]

mod data;
mod stats;
#[cfg(test)]
mod tests;

use alpha::wickwalk::num::{f64_from_i64, f64_from_usize};
use anyhow::{ensure, Context, Result};
use data::{day_of, stretches, Coin, Lot, Stick, FINE};
use stats::{block_band, mean, quantile, spearman, Rng};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::PathBuf;

/// R = 5 $, as the readers count it.
const R_USD: f64 = 5.0;
const BLOCK: usize = 4;
const BOOT: usize = 4000;
const CHANCE: usize = 20_000;
const SEED: u64 = 1;

#[derive(clap::Args, Debug)]
pub struct Args {
    /// the minute store (`<SYM>.m42`)
    #[arg(long, default_value = "/data/bars/m42")]
    bars: PathBuf,
    /// `days.tsv` of `blow-list`, both ranges
    #[arg(long, num_args = 1.., required = true)]
    days: Vec<PathBuf>,
    /// `ctx-db/*/ticks.tsv`, both ranges
    #[arg(long, num_args = 1.., required = true)]
    ticks: Vec<PathBuf>,
    /// the run directories of the cell: four grids of February - July, then four of October - December
    #[arg(long, num_args = 8, required = true)]
    runs: Vec<PathBuf>,
    /// `lots.tsv` of the two ranges
    #[arg(long, num_args = 1.., required = true)]
    lots: Vec<PathBuf>,
    #[arg(long, default_value_t = 3404)]
    cell: u32,
    #[arg(long)]
    out: PathBuf,
}

/// The week of an allowed day: 7 days from 1.02 in the first stretch, 7 days backwards from 25.12 in the second (1 - 2.10 join the first).
fn week_of(day: i64) -> usize {
    let [(a, b), (_, d)] = stretches();
    let index = |v: i64| usize::try_from(v).unwrap_or(0);
    let first = index((b - a) / 7 + 1);
    if day <= b {
        index((day - a) / 7)
    } else {
        first + 11 - index(((d - day) / 7).min(11))
    }
}

struct Week {
    days: Vec<i64>,
    month: u32,
}

fn weeks() -> Vec<Week> {
    let mut map: BTreeMap<usize, Vec<i64>> = BTreeMap::new();
    for (a, b) in stretches() {
        for d in a..=b {
            map.entry(week_of(d)).or_default().push(d);
        }
    }
    map.into_values()
        .map(|days| Week {
            month: month_of(days[3.min(days.len() - 1)]),
            days,
        })
        .collect()
}

fn month_of(day: i64) -> u32 {
    (2..=12).rev().find(|&m| day >= day_of(m, 1)).unwrap_or(1)
}

fn date(day: i64) -> String {
    chrono::NaiveDate::default()
        .checked_add_signed(chrono::Duration::days(day))
        .map_or_else(String::new, |d| d.format("%d.%m").to_string())
}

/// The market columns, in the page's order.
const COLS: [&str; 19] = [
    "coins",
    "wide10",
    "wide20",
    "wide10_fine",
    "range_med",
    "range_p90",
    "alt_usd",
    "top10_share",
    "btc_ret7",
    "btc_ret30",
    "btc_range",
    "btc_share",
    "falling",
    "btc_corr",
    "new",
    "gone",
    "fine",
    "funding",
    "funding_neg",
];

// every name is a literal of `COLS`: a wrong one must stop the run, not fill another column
#[allow(clippy::expect_used)]
fn col(name: &str) -> usize {
    COLS.iter().position(|c| *c == name).expect("a column")
}

/// The columns of the likeness (`alt_usd` by its logarithm).
const LIKE: [&str; 10] = [
    "wide10",
    "wide20",
    "range_med",
    "range_p90",
    "alt_usd",
    "btc_ret7",
    "btc_range",
    "falling",
    "btc_corr",
    "fine",
];

struct Market {
    coins: BTreeMap<String, Coin>,
    usd: HashMap<(String, i64), f64>,
    steps: HashMap<(String, i64), f64>,
}

fn median(v: &[f64]) -> f64 {
    quantile(v, 0.5)
}

impl Market {
    fn btc(&self) -> Result<&Coin> {
        self.coins.get("BTCUSDT").context("no BTC bars")
    }

    /// BTC's close over `n` days to `day`; NaN where the window leaves the stretch.
    fn btc_ret(&self, day: i64, n: i64) -> f64 {
        let Some(&(a, _)) = stretches().iter().find(|&&(a, b)| (a..=b).contains(&day)) else {
            return f64::NAN;
        };
        let Ok(btc) = self.btc() else {
            return f64::NAN;
        };
        match (btc.days.get(&day), btc.days.get(&(day - n))) {
            (Some(x), Some(y)) if day - n >= a => x.close / y.close - 1.0,
            _ => f64::NAN,
        }
    }

    /// The columns of one day (those of the week stay NaN).
    fn day(&self, day: i64) -> [f64; COLS.len()] {
        let mut out = [f64::NAN; COLS.len()];
        let (mut ranges, mut alts, mut funds) = (Vec::new(), Vec::new(), Vec::new());
        let (mut n, mut w10, mut w20, mut w10f, mut fine) = (0.0, 0.0, 0.0, 0.0, 0.0);
        let (mut total, mut btc_usd) = (0.0, 0.0);
        for (sym, coin) in &self.coins {
            let key = (sym.clone(), day);
            if let Some(&u) = self.usd.get(&key) {
                total += u;
                if sym == "BTCUSDT" {
                    btc_usd = u;
                } else if sym != "ETHUSDT" {
                    alts.push(u);
                }
            }
            if let Some(&f) = coin.funding.get(&day) {
                funds.push(f);
            }
            let Some(d) = coin.days.get(&day) else {
                continue;
            };
            let r = d.high / d.low - 1.0;
            // the store's prices are 1e8 units
            let thin = self
                .steps
                .get(&key)
                .is_some_and(|&s| s / (d.close / 1e8) < FINE);
            n += 1.0;
            ranges.push(r);
            fine += f64::from(u8::from(thin));
            w10 += f64::from(u8::from(r >= 0.10));
            w20 += f64::from(u8::from(r >= 0.20));
            w10f += f64::from(u8::from(r >= 0.10 && thin));
        }
        alts.sort_by(|a, b| b.total_cmp(a));
        let alt: f64 = alts.iter().sum();
        out[col("coins")] = n;
        out[col("wide10")] = w10;
        out[col("wide20")] = w20;
        out[col("wide10_fine")] = w10f;
        out[col("fine")] = fine;
        out[col("range_med")] = median(&ranges) * 100.0;
        out[col("range_p90")] = quantile(&ranges, 0.9) * 100.0;
        out[col("alt_usd")] = alt / 1e9;
        out[col("top10_share")] = alts.iter().take(10).sum::<f64>() / alt * 100.0;
        out[col("btc_share")] = btc_usd / total * 100.0;
        if let Some(d) = self.btc().ok().and_then(|c| c.days.get(&day)) {
            out[col("btc_range")] = (d.high / d.low - 1.0) * 100.0;
        }
        if !funds.is_empty() {
            out[col("funding")] = median(&funds) * 100.0;
            out[col("funding_neg")] = f64_from_usize(funds.iter().filter(|f| **f < 0.0).count())
                / f64_from_usize(funds.len())
                * 100.0;
        }
        out
    }

    /// The columns of a week: the mean of its days, and those a week has of its own.
    fn week(&self, days: &[i64], daily: &BTreeMap<i64, [f64; COLS.len()]>) -> [f64; COLS.len()] {
        let mut out = [f64::NAN; COLS.len()];
        for (k, o) in out.iter_mut().enumerate() {
            let v: Vec<f64> = days
                .iter()
                .filter_map(|d| daily.get(d))
                .map(|r| r[k])
                .filter(|x| x.is_finite())
                .collect();
            if !v.is_empty() {
                *o = mean(&v);
            }
        }
        let (first, last) = (days[0], days[days.len() - 1]);
        out[col("btc_ret7")] = self.btc_ret(last, 7) * 100.0;
        out[col("btc_ret30")] = self.btc_ret(last, 30) * 100.0;
        let btc = self.btc().map(|c| hourly(c, days)).unwrap_or_default();
        let (mut fell, mut n, mut corr) = (0.0, 0.0, Vec::new());
        for (sym, coin) in &self.coins {
            if sym == "BTCUSDT" {
                continue;
            }
            let open = days.iter().find_map(|d| coin.days.get(d)).map(|d| d.open);
            let close = days
                .iter()
                .rev()
                .find_map(|d| coin.days.get(d))
                .map(|d| d.close);
            if let (Some(o), Some(c)) = (open, close) {
                n += 1.0;
                fell += f64::from(u8::from(c < o));
            }
            let (a, b): (Vec<f64>, Vec<f64>) = hourly(coin, days)
                .iter()
                .zip(&btc)
                .filter(|(a, b)| a.is_finite() && b.is_finite())
                .map(|(a, b)| (*a, *b))
                .unzip();
            if a.len() >= 100 {
                let r = stats::pearson(&a, &b);
                if r.is_finite() {
                    corr.push(r);
                }
            }
        }
        out[col("falling")] = fell / n * 100.0;
        out[col("btc_corr")] = median(&corr);
        out[col("new")] = f64_from_usize(
            self.coins
                .values()
                .filter(|c| (first..=last).contains(&c.first))
                .count(),
        );
        out[col("gone")] = f64_from_usize(
            self.coins
                .values()
                .filter(|c| (first..=last).contains(&c.last) && c.last < day_of(12, 25))
                .count(),
        );
        out
    }
}

/// The hourly log returns of the days, NaN where an end of the hour has no bar.
fn hourly(coin: &Coin, days: &[i64]) -> Vec<f64> {
    let closes: Vec<f64> = days
        .iter()
        .flat_map(|d| coin.days.get(d).map_or([f64::NAN; 24], |x| x.hours))
        .collect();
    closes.windows(2).map(|w| (w[1] / w[0]).ln()).collect()
}

/// The strategy over a set of days, the mean of four grids.
#[derive(Default, Clone, Copy)]
struct Chain {
    sticks_all: f64,
    sticks: f64,
    sent: f64,
    filled: f64,
    lots: f64,
    usd: f64,
    notional: f64,
}

impl Chain {
    fn r(&self) -> f64 {
        self.usd / self.lots / R_USD
    }
}

/// `side`: `None` = both.
fn chain(sticks: &[Stick], lots: &[Lot], keep: impl Fn(i64) -> bool, side: Option<bool>) -> Chain {
    let mut c = Chain::default();
    for s in sticks {
        if !keep(s.day) || side.is_some_and(|l| l != s.long) {
            continue;
        }
        c.sticks_all += 0.25;
        if s.fine {
            c.sticks += 0.25;
            c.sent += 0.25 * f64::from(u8::from(s.sent));
            c.filled += 0.25 * f64::from(u8::from(s.filled));
        }
    }
    for l in lots {
        if !keep(l.day) || side.is_some_and(|x| x != l.long) {
            continue;
        }
        c.lots += 0.25;
        c.usd += 0.25 * l.usd;
        c.notional += 0.25 * l.notional;
    }
    c
}

/// The periods of the factor table: name and its days.
fn periods() -> Vec<(&'static str, i64, i64)> {
    let end = |m: u32| day_of(m + 1, 1) - 1;
    let mut v: Vec<(&str, i64, i64)> = ["Feb", "Mar", "Apr", "May", "Jun", "Jul"]
        .into_iter()
        .zip(2u32..)
        .map(|(n, m)| (n, day_of(m, 1), end(m)))
        .collect();
    v.extend([
        ("Oct", day_of(10, 1), end(10)),
        ("Nov", day_of(11, 1), end(11)),
        ("Dec 1-18", day_of(12, 1), day_of(12, 18)),
        ("Dec 19-25", day_of(12, 19), day_of(12, 25)),
        ("Dec 1-25", day_of(12, 1), day_of(12, 25)),
    ]);
    v
}

fn factors(sticks: &[Stick], lots: &[Lot]) -> String {
    let mut out = String::from(
        "period\tside\tdays\tsticks_all_7d\tsticks_fine_7d\tsent_share\tfill_share\ttaken_share\tlots_7d\tusd_lot\tr_lot\tret_bps\tnotional\tusd_7d\tusd\n",
    );
    for (name, a, b) in periods() {
        let days = f64_from_i64(b - a + 1);
        for (side, sn) in [(None, "all"), (Some(true), "long"), (Some(false), "short")] {
            let c = chain(sticks, lots, |d| (a..=b).contains(&d), side);
            let k = 7.0 / days;
            let _ = writeln!(
                out,
                "{name}\t{sn}\t{days}\t{:.1}\t{:.1}\t{:.3}\t{:.3}\t{:.3}\t{:.1}\t{:.3}\t{:.3}\t{:.1}\t{:.1}\t{:.1}\t{:.1}",
                c.sticks_all * k,
                c.sticks * k,
                c.sent / c.sticks,
                c.filled / c.sent,
                c.lots / c.filled,
                c.lots * k,
                c.usd / c.lots,
                c.r(),
                c.usd / c.notional * 1e4,
                c.notional / c.lots,
                c.usd * k,
                c.usd,
            );
        }
    }
    out
}

fn fmt(x: f64) -> String {
    if x.is_finite() {
        format!("{x:.3}")
    } else {
        String::new()
    }
}

fn market_table(
    wk: &[Week],
    weekly: &[[f64; COLS.len()]],
    daily: &BTreeMap<i64, [f64; COLS.len()]>,
    market: &Market,
) -> (String, Vec<(&'static str, [f64; COLS.len()])>) {
    let mut out = format!("period\t{}\n", COLS.join("\t"));
    let mut rows = Vec::new();
    // a column that only a week has goes to a day as its week's value
    let of_week: BTreeSet<usize> = [
        "btc_ret7",
        "btc_ret30",
        "falling",
        "btc_corr",
        "new",
        "gone",
    ]
    .iter()
    .map(|c| col(c))
    .collect();
    for (name, a, b) in periods() {
        let mut row = [f64::NAN; COLS.len()];
        for (k, r) in row.iter_mut().enumerate() {
            let v: Vec<f64> = (a..=b)
                .map(|d| {
                    if of_week.contains(&k) && !matches!(COLS[k], "btc_ret7" | "btc_ret30") {
                        wk.iter()
                            .position(|w| w.days.contains(&d))
                            .map_or(f64::NAN, |i| weekly[i][k])
                    } else if COLS[k] == "btc_ret7" {
                        market.btc_ret(d, 7) * 100.0
                    } else if COLS[k] == "btc_ret30" {
                        market.btc_ret(d, 30) * 100.0
                    } else {
                        daily.get(&d).map_or(f64::NAN, |r| r[k])
                    }
                })
                .filter(|x| x.is_finite())
                .collect();
            if !v.is_empty() {
                *r = mean(&v);
            }
        }
        let _ = writeln!(out, "{name}\t{}", row.map(fmt).join("\t"));
        rows.push((name, row));
    }
    (out, rows)
}

fn goes(wk: &[Week], weekly: &[[f64; COLS.len()]], per: &[Chain]) -> String {
    let targets: [(&str, Vec<f64>); 3] = [
        (
            "sticks_fine",
            per.iter()
                .zip(wk)
                .map(|(c, w)| c.sticks * 7.0 / f64_from_usize(w.days.len()))
                .collect(),
        ),
        (
            "sticks_all",
            per.iter()
                .zip(wk)
                .map(|(c, w)| c.sticks_all * 7.0 / f64_from_usize(w.days.len()))
                .collect(),
        ),
        ("r_lot", per.iter().map(Chain::r).collect()),
    ];
    let months: BTreeSet<u32> = wk.iter().map(|w| w.month).collect();
    let mut out = String::from("column\ttarget\tweeks\trho\tlo\thi\tloo_min\tloo_max\tgoes\n");
    for (k, name) in COLS.iter().enumerate() {
        for (target, y) in &targets {
            let rows: Vec<usize> = (0..wk.len())
                .filter(|&i| weekly[i][k].is_finite() && y[i].is_finite())
                .collect();
            let a: Vec<f64> = rows.iter().map(|&i| weekly[i][k]).collect();
            let b: Vec<f64> = rows.iter().map(|&i| y[i]).collect();
            let rho = spearman(&a, &b);
            let (lo, hi) = block_band(&a, &b, BLOCK, BOOT, SEED);
            let loo: Vec<f64> = months
                .iter()
                .map(|&m| {
                    let (a, b): (Vec<f64>, Vec<f64>) = rows
                        .iter()
                        .filter(|&&i| wk[i].month != m)
                        .map(|&i| (weekly[i][k], y[i]))
                        .unzip();
                    spearman(&a, &b)
                })
                .collect();
            let (min, max) = (quantile(&loo, 0.0), quantile(&loo, 1.0));
            let yes = (lo > 0.0 && min > 0.0) || (hi < 0.0 && max < 0.0);
            let _ = writeln!(
                out,
                "{name}\t{target}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                rows.len(),
                fmt(rho),
                fmt(lo),
                fmt(hi),
                fmt(min),
                fmt(max),
                if yes { "yes" } else { "no" },
            );
        }
    }
    out
}

/// December's columns against the weeks of the other months.
fn guesses(wk: &[Week], weekly: &[[f64; COLS.len()]], dec: &[f64; COLS.len()]) -> String {
    let mut out = String::from(
        "column\tdec_1_25\tother_p25\tother_p50\tother_p75\tother_weeks_under_dec\tweeks\n",
    );
    for (k, name) in COLS.iter().enumerate() {
        let v: Vec<f64> = wk
            .iter()
            .zip(weekly)
            .filter(|(w, r)| w.month != 12 && r[k].is_finite())
            .map(|(_, r)| r[k])
            .collect();
        let under = v.iter().filter(|x| **x < dec[k]).count();
        let _ = writeln!(
            out,
            "{name}\t{}\t{}\t{}\t{}\t{under}\t{}",
            fmt(dec[k]),
            fmt(quantile(&v, 0.25)),
            fmt(quantile(&v, 0.5)),
            fmt(quantile(&v, 0.75)),
            v.len()
        );
    }
    out
}

fn like(
    wk: &[Week],
    weekly: &[[f64; COLS.len()]],
    dec: &[f64; COLS.len()],
    per: &[Chain],
) -> String {
    let value = |row: &[f64; COLS.len()], name: &str| {
        let x = row[col(name)];
        if name == "alt_usd" {
            x.ln()
        } else {
            x
        }
    };
    let sd: Vec<f64> = LIKE
        .iter()
        .map(|n| {
            let v: Vec<f64> = weekly
                .iter()
                .map(|r| value(r, n))
                .filter(|x| x.is_finite())
                .collect();
            let m = mean(&v);
            (v.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / f64_from_usize(v.len() - 1)).sqrt()
        })
        .collect();
    let mut all: Vec<(f64, usize)> = (0..wk.len())
        .filter(|&i| wk[i].days[0] <= day_of(7, 31))
        .map(|i| {
            let d: f64 = LIKE
                .iter()
                .zip(&sd)
                .map(|(n, s)| ((value(&weekly[i], n) - value(dec, n)) / s).powi(2))
                .sum();
            (d.sqrt(), i)
        })
        .filter(|(d, _)| d.is_finite())
        .collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out = String::from(
        "rank\tfrom\tto\tdistance\twide10\trange_med\talt_usd\tbtc_ret7\tfalling\tsticks_fine_7d\tlots_7d\tr_lot\tusd_7d\n",
    );
    for (rank, &(d, i)) in all.iter().enumerate() {
        let (w, c, r) = (&wk[i], &per[i], &weekly[i]);
        let k = 7.0 / f64_from_usize(w.days.len());
        let _ = writeln!(
            out,
            "{}\t{}\t{}\t{d:.2}\t{:.1}\t{:.2}\t{:.1}\t{}\t{:.0}\t{:.1}\t{:.1}\t{}\t{:.1}",
            rank + 1,
            date(w.days[0]),
            date(w.days[w.days.len() - 1]),
            r[col("wide10")],
            r[col("range_med")],
            r[col("alt_usd")],
            fmt(r[col("btc_ret7")]),
            r[col("falling")],
            c.sticks * k,
            c.lots * k,
            fmt(c.r()),
            c.usd * k,
        );
    }
    out
}

/// One draw: whole weeks in random order, lots of each side until December's count, the last week's in random order.
fn draw(weeks: &[[Vec<f64>; 2]], want: [usize; 2], rng: &mut Rng) -> f64 {
    let mut order: Vec<usize> = (0..weeks.len()).collect();
    rng.shuffle(&mut order);
    let mut sum = 0.0;
    for side in 0..2 {
        let mut left = want[side];
        for &w in &order {
            let v = &weeks[w][side];
            if v.len() <= left {
                sum += v.iter().sum::<f64>();
                left -= v.len();
            } else {
                let mut some = v.clone();
                rng.shuffle(&mut some);
                sum += some[..left].iter().sum::<f64>();
                left = 0;
            }
            if left == 0 {
                break;
            }
        }
    }
    sum
}

fn chance(lots: &[Lot]) -> String {
    let mut out = String::from(
        "december\tlots_long\tlots_short\tusd\tdraw_p05\tdraw_p25\tdraw_p50\tdraw_p75\tdraw_p95\tshare_at_or_under\n",
    );
    let n_weeks = weeks().len();
    for (name, last) in [("1-18", day_of(12, 18)), ("1-25", day_of(12, 25))] {
        let dec = |d: i64| (day_of(12, 1)..=last).contains(&d);
        let real = chain(&[], lots, dec, None).usd;
        let mut pool = vec![vec![<[Vec<f64>; 2]>::default(); n_weeks]; 4];
        let mut want = [[0usize; 2]; 4];
        for l in lots {
            let side = usize::from(!l.long);
            if dec(l.day) {
                want[l.grid][side] += 1;
            } else if l.day < day_of(12, 1) {
                pool[l.grid][week_of(l.day)][side].push(l.usd);
            }
        }
        let mut rng = Rng(SEED);
        let v: Vec<f64> = (0..CHANCE)
            .map(|_| {
                let g = rng.below(4);
                draw(&pool[g], want[g], &mut rng)
            })
            .collect();
        let under =
            f64_from_usize(v.iter().filter(|x| **x <= real).count()) / f64_from_usize(v.len());
        let side = |s: usize| want.iter().map(|w| f64_from_usize(w[s])).sum::<f64>() / 4.0;
        let _ = writeln!(
            out,
            "{name}\t{:.1}\t{:.1}\t{real:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{under:.4}",
            side(0),
            side(1),
            quantile(&v, 0.05),
            quantile(&v, 0.25),
            quantile(&v, 0.5),
            quantile(&v, 0.75),
            quantile(&v, 0.95),
        );
    }
    out
}

fn evening(
    wk: &[Week],
    sticks: &[Stick],
    lots: &[Lot],
    daily: &BTreeMap<i64, [f64; COLS.len()]>,
    per: &[Chain],
) -> String {
    let (mut before7, mut wide, mut month) = (Vec::new(), Vec::new(), Vec::new());
    let (mut usd, mut next) = (Vec::new(), Vec::new());
    for (w, c) in wk.iter().zip(per) {
        let d = w.days[0];
        if !stretches().iter().any(|&(a, b)| d - 7 >= a && d <= b) {
            continue;
        }
        let k = 7.0 / f64_from_usize(w.days.len());
        before7.push(chain(sticks, lots, |x| (d - 7..d).contains(&x), None).sticks);
        wide.push(daily.get(&(d - 1)).map_or(f64::NAN, |r| r[col("wide10")]));
        usd.push(c.usd * k);
        month.push(w.month);
        next.push(c.sticks * k);
    }
    let mut out = String::from(
        "known_the_evening_before\ttarget\tweeks\trho\tlo\thi\tlow_third\tmid_third\ttop_third\tloo_min\tloo_max\n",
    );
    for (pn, x) in [
        ("fine_sticks_of_7_days", &before7),
        ("wide10_yesterday", &wide),
    ] {
        for (tn, y) in [("usd_7d", &usd), ("sticks_fine_7d", &next)] {
            let (lo, hi) = block_band(x, y, BLOCK, BOOT, SEED);
            let mut order: Vec<usize> = (0..x.len()).collect();
            order.sort_by(|&a, &b| x[a].total_cmp(&x[b]));
            let third = |k: usize| {
                let v: Vec<f64> = order[k * x.len() / 3..(k + 1) * x.len() / 3]
                    .iter()
                    .map(|&i| y[i])
                    .collect();
                mean(&v)
            };
            let months: BTreeSet<u32> = month.iter().copied().collect();
            let loo: Vec<f64> = months
                .iter()
                .map(|&m| {
                    let (a, b): (Vec<f64>, Vec<f64>) = (0..x.len())
                        .filter(|&i| month[i] != m)
                        .map(|i| (x[i], y[i]))
                        .unzip();
                    spearman(&a, &b)
                })
                .collect();
            let _ = writeln!(
                out,
                "{pn}\t{tn}\t{}\t{}\t{}\t{}\t{:.1}\t{:.1}\t{:.1}\t{}\t{}",
                x.len(),
                fmt(spearman(x, y)),
                fmt(lo),
                fmt(hi),
                third(0),
                third(1),
                third(2),
                fmt(quantile(&loo, 0.0)),
                fmt(quantile(&loo, 1.0)),
            );
        }
    }
    out
}

/// A coin's price step and close over a stretch, the medians of its days.
fn step_close(market: &Market, sym: &str, a: i64, b: i64) -> Option<(f64, f64)> {
    let coin = market.coins.get(sym)?;
    let (steps, closes): (Vec<f64>, Vec<f64>) = coin
        .days
        .range(a..=b)
        .filter_map(|(d, x)| {
            let s = market.steps.get(&(sym.to_string(), *d))?;
            Some((*s, x.close / 1e8))
        })
        .unzip();
    (!steps.is_empty()).then(|| (median(&steps), median(&closes)))
}

/// Who left and who joined the fine step between a month and December 1 - 25, and whether the price or the step did it.
fn fine_why(market: &Market) -> String {
    let mut out = String::from(
        "from\tcoins_in_both\tfine_then\tfine_dec\tleft\tleft_by_price_alone\tleft_by_step_alone\tleft_needs_both_or_either\tjoined\tmedian_price_change_pct\tstep_finer\tstep_coarser\n",
    );
    for (name, a, b) in periods().into_iter().filter(|p| !p.0.starts_with("Dec")) {
        let (mut n, mut then, mut now, mut left, mut price, mut step, mut both, mut joined) =
            (0, 0, 0, 0, 0, 0, 0, 0);
        let (mut finer, mut coarser, mut change) = (0, 0, Vec::new());
        for sym in market.coins.keys() {
            let (Some((s0, c0)), Some((s1, c1))) = (
                step_close(market, sym, a, b),
                step_close(market, sym, day_of(12, 1), day_of(12, 25)),
            ) else {
                continue;
            };
            n += 1;
            change.push((c1 / c0 - 1.0) * 100.0);
            finer += i32::from(s1 < s0 * 0.999);
            coarser += i32::from(s1 > s0 * 1.001);
            let (x, y) = (s0 / c0 < FINE, s1 / c1 < FINE);
            then += i32::from(x);
            now += i32::from(y);
            joined += i32::from(!x && y);
            if x && !y {
                left += 1;
                // the old step at the new price, and the new step at the old price
                let by_price = s0 / c1 >= FINE;
                let by_step = s1 / c0 >= FINE;
                match (by_price, by_step) {
                    (true, false) => price += 1,
                    (false, true) => step += 1,
                    _ => both += 1,
                }
            }
        }
        let _ = writeln!(
            out,
            "{name}\t{n}\t{then}\t{now}\t{left}\t{price}\t{step}\t{both}\t{joined}\t{:.1}\t{finer}\t{coarser}",
            median(&change)
        );
    }
    out
}

/// Counts that must equal the published ones: sticks by month (any grid), $ and lots of February - July.
fn gate(sticks: &[Stick], lots: &[Lot]) -> String {
    let mut out = String::from("what\tperiod\tcount\n");
    for (name, a, b) in periods() {
        let set: BTreeSet<(&str, bool, i64)> = sticks
            .iter()
            .filter(|s| (a..=b).contains(&s.day))
            .map(|s| (s.coin.as_str(), s.long, s.t))
            .collect();
        let _ = writeln!(out, "sticks_any_grid\t{name}\t{}", set.len());
        let g0: Vec<&Stick> = sticks
            .iter()
            .filter(|s| (a..=b).contains(&s.day) && s.grid == 0 && s.fine)
            .collect();
        let _ = writeln!(out, "fine_sticks_grid0\t{name}\t{}", g0.len());
    }
    let c = chain(sticks, lots, |d| d <= day_of(7, 31), None);
    let _ = writeln!(out, "lots\tFeb-Jul\t{}", c.lots);
    let _ = writeln!(out, "usd\tFeb-Jul\t{:.2}", c.usd);
    out
}

pub fn run(a: &Args) -> Result<()> {
    let steps = data::read_steps(&a.ticks)?;
    let usd = data::read_days(&a.days)?;
    let names: BTreeSet<&String> = usd.keys().map(|k| &k.0).collect();
    let mut coins = BTreeMap::new();
    let mut without = Vec::new();
    for sym in names {
        match data::read_coin(&a.bars, sym, day_of(12, 18))? {
            Some(c) => {
                coins.insert(sym.clone(), c);
            }
            None => without.push(sym.clone()),
        }
    }
    ensure!(coins.contains_key("BTCUSDT"), "no BTC");
    let market = Market { coins, usd, steps };
    let sticks = data::read_sticks(&a.runs, a.cell, &market.steps)?;
    let lots = data::read_lots(&a.lots)?;

    // the coin-days traded (the engine's day table) against those the bar store holds
    let (mut traded, mut barred) = (0u32, 0u32);
    for (sym, day) in market.usd.keys() {
        traded += 1;
        barred += u32::from(
            market
                .coins
                .get(sym)
                .is_some_and(|c| c.days.contains_key(day)),
        );
    }

    let daily: BTreeMap<i64, [f64; COLS.len()]> = stretches()
        .iter()
        .flat_map(|&(a, b)| a..=b)
        .map(|d| (d, market.day(d)))
        .collect();
    let wk = weeks();
    let weekly: Vec<[f64; COLS.len()]> = wk.iter().map(|w| market.week(&w.days, &daily)).collect();
    let per: Vec<Chain> = wk
        .iter()
        .map(|w| chain(&sticks, &lots, |d| w.days.contains(&d), None))
        .collect();

    std::fs::create_dir_all(&a.out)?;
    let write = |name: &str, text: String| {
        std::fs::write(a.out.join(name), text).with_context(|| name.to_string())
    };
    let mut head = format!(
        "week\tfrom\tto\tdays\tmonth\tsticks_all\tsticks_fine\tsent\tfilled\tlots\tusd\tr_lot\t{}\n",
        COLS.join("\t")
    );
    for (i, (w, c)) in wk.iter().zip(&per).enumerate() {
        let _ = writeln!(
            head,
            "{i}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.1}\t{}\t{}",
            date(w.days[0]),
            date(w.days[w.days.len() - 1]),
            w.days.len(),
            w.month,
            c.sticks_all,
            c.sticks,
            c.sent,
            c.filled,
            c.lots,
            c.usd,
            fmt(c.r()),
            weekly[i].map(fmt).join("\t"),
        );
    }
    write("weeks.tsv", head)?;
    write("factors.tsv", factors(&sticks, &lots))?;
    let (table, rows) = market_table(&wk, &weekly, &daily, &market);
    write("market.tsv", table)?;
    let dec = rows
        .iter()
        .find(|r| r.0 == "Dec 1-25")
        .context("December")?
        .1;
    write("goes.tsv", goes(&wk, &weekly, &per))?;
    write("guesses.tsv", guesses(&wk, &weekly, &dec))?;
    write("like.tsv", like(&wk, &weekly, &dec, &per))?;
    write("chance.tsv", chance(&lots))?;
    write("finestep.tsv", fine_why(&market))?;
    write("evening.tsv", evening(&wk, &sticks, &lots, &daily, &per))?;
    let mut g = gate(&sticks, &lots);
    let _ = writeln!(g, "coins\tall\t{}", market.coins.len());
    let _ = writeln!(
        g,
        "coins_without_bars\tall\t{} {}",
        without.len(),
        without.join(",")
    );
    let _ = writeln!(g, "coin_days_traded\tall\t{traded}");
    let _ = writeln!(g, "coin_days_with_bars\tall\t{barred}");
    for d in [day_of(2, 1), day_of(12, 25)] {
        let c = market
            .btc()?
            .days
            .get(&d)
            .map_or(f64::NAN, |x| x.close / 1e8);
        let _ = writeln!(g, "btc_close\t{}\t{c}", date(d));
    }
    for (name, a, b) in periods() {
        let in_it = |d: &i64| (a..=b).contains(d);
        let all = market.usd.keys().filter(|k| in_it(&k.1)).count();
        let have = market
            .usd
            .keys()
            .filter(|(s, d)| {
                in_it(d) && market.coins.get(s).is_some_and(|c| c.days.contains_key(d))
            })
            .count();
        let _ = writeln!(g, "coin_days_without_bars\t{name}\t{} of {all}", all - have);
    }
    write("gate.tsv", g)?;
    Ok(())
}
