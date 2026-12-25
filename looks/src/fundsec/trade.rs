//! The page's one trade as one switch: buys of a predicted rate of -0.3 % and lower, 1.25 rates under, cancel at T + 0.5 s, out by
//! one reduce-only market order 10 s after the fill or at a stop of one rate. A word for each half that is read, and the rows beside it.

use super::cells::{first_come, size, Rng};
use super::run::{Fill, Out, KS, VARIANTS};
use super::sim::{Closed, EXITS};
use super::{open_day, D0, DAY_MS};
use alpha::wickwalk::num::{f64_from_usize, usize_from_f64};
use anyhow::Result;
use std::collections::BTreeMap;
use std::path::Path;

/// "c0.5" of `VARIANTS`: 4 ms of flight, cancel at T + 0.5 s
pub const VARIANT: usize = 5;
/// 1.25 of `KS`
pub const K: usize = 2;
/// "10s+stop1rate" of `EXITS`
pub const EXIT: usize = 14;
/// the rate from which it is traded, a fraction
const BORDER: f64 = 0.003;
/// the mean % a fill the word asks for
const BAR: f64 = 0.05;
const DRAWS: usize = 2_000;

/// One set of fills read by one exit.
pub struct Stats {
    pub fills: usize,
    pub stamps: usize,
    pub mean: f64,
    pub lo: f64,
    pub hi: f64,
    pub won: f64,
    pub mean_win: f64,
    pub mean_loss: f64,
    pub stopped: f64,
    pub sum: f64,
    pub no_best_day: f64,
    pub no_best_coin: f64,
    /// on one deposit, first come: positions paid for, dollars, the largest fall
    pub usd_fills: usize,
    pub usd: f64,
    pub fall: f64,
}

/// The account of one deposit: (positions taken, dollars, largest fall).
fn account(v: &[(&Fill, Closed)]) -> (usize, f64, f64) {
    let mut order: Vec<&(&Fill, Closed)> = v.iter().collect();
    order.sort_by_key(|(f, _)| (f.t + f.at, f.coin));
    let asked: Vec<(i64, i64, f64)> = order
        .iter()
        .map(|(f, c)| (f.t + f.at, c.until, size(c.stop)))
        .collect();
    let (mut n, mut usd, mut top, mut fall) = (0, 0.0, 0.0_f64, 0.0_f64);
    for ((_, c), fits) in order.into_iter().zip(first_come(&asked)) {
        if fits {
            n += 1;
            usd += c.net / 100.0 * size(c.stop);
            top = top.max(usd);
            fall = fall.max(top - usd);
        }
    }
    (n, usd, fall)
}

/// The 95 % band of the mean, days drawn whole.
fn band(days: &[(f64, usize)]) -> (f64, f64) {
    if days.len() < 2 {
        return (f64::NAN, f64::NAN);
    }
    let mut rng = Rng(1);
    let mut means: Vec<f64> = (0..DRAWS)
        .map(|_| {
            let (mut s, mut n) = (0.0, 0_usize);
            for _ in 0..days.len() {
                if let Some(&(x, m)) = days.get(rng.below(days.len())) {
                    s += x;
                    n += m;
                }
            }
            s / f64_from_usize(n.max(1))
        })
        .collect();
    means.sort_by(f64::total_cmp);
    let at = |q: f64| {
        means
            .get(usize_from_f64(q * f64_from_usize(DRAWS - 1)))
            .copied()
            .unwrap_or(f64::NAN)
    };
    (at(0.025), at(0.975))
}

fn stats(v: &[(&Fill, Closed)]) -> Stats {
    let mut days: BTreeMap<i64, (f64, usize)> = BTreeMap::new();
    let mut coins: BTreeMap<usize, f64> = BTreeMap::new();
    let mut stamps = std::collections::BTreeSet::new();
    let (mut sum, mut plus, mut minus, mut won, mut hit) = (0.0, 0.0, 0.0, 0_usize, 0_usize);
    for (f, c) in v {
        let day = days.entry(f.t.div_euclid(DAY_MS)).or_default();
        day.0 += c.net;
        day.1 += 1;
        *coins.entry(f.coin).or_default() += c.net;
        stamps.insert(f.t);
        sum += c.net;
        if c.net > 0.0 {
            plus += c.net;
            won += 1;
        } else {
            minus += c.net;
        }
        hit += usize::from(c.hit);
    }
    let per_day: Vec<(f64, usize)> = days.values().copied().collect();
    let (lo, hi) = band(&per_day);
    let n = f64_from_usize(v.len());
    let (usd_fills, usd, fall) = account(v);
    Stats {
        usd_fills,
        usd,
        fall,
        fills: v.len(),
        stamps: stamps.len(),
        mean: sum / n,
        lo,
        hi,
        won: 100.0 * f64_from_usize(won) / n,
        mean_win: plus / f64_from_usize(won),
        mean_loss: minus / f64_from_usize(v.len() - won),
        stopped: 100.0 * f64_from_usize(hit) / n,
        sum,
        no_best_day: sum - per_day.iter().map(|d| d.0).fold(0.0, f64::max),
        no_best_coin: sum - coins.values().copied().fold(0.0, f64::max),
    }
}

/// The page's three bars.
pub fn pays(s: &Stats) -> bool {
    s.mean >= BAR && s.lo > 0.0 && s.no_best_day > 0.0
}

/// PRED away from the paid rate by more than a tenth of it.
fn off(rate: f64, paid: f64) -> bool {
    (rate - paid).abs() > 0.1 * paid.abs()
}

fn half(t: i64) -> &'static str {
    let day = t.div_euclid(DAY_MS);
    if day < D0 {
        "B-2025"
    } else if open_day(day) {
        "open"
    } else {
        "A-shut2026"
    }
}

fn month(t: i64, quarter: bool) -> String {
    chrono::DateTime::from_timestamp_millis(t).map_or_else(String::new, |d| {
        let m = d.format("%m").to_string().parse::<u32>().unwrap_or(1);
        if quarter {
            format!("quarter {}-Q{}", d.format("%Y"), m.div_ceil(3))
        } else {
            format!("month {}", d.format("%Y-%m"))
        }
    })
}

/// 15 - 18 December 2026, the last four days: 49 fills of the page's first form.
fn last_days(t: i64) -> bool {
    let day = t.div_euclid(DAY_MS);
    (D0 + 75..=super::LAST).contains(&day)
}

/// A row beside the trade: its name, variant, k, exit and which fills of them.
struct Beside {
    name: String,
    variant: usize,
    k: usize,
    exit: usize,
    keep: Box<dyn Fn(&Fill) -> bool>,
}

fn buys(f: &Fill) -> bool {
    f.side > 0 && -f.rate >= BORDER
}

fn row(name: &str, keep: impl Fn(&Fill) -> bool + 'static) -> Beside {
    Beside {
        name: name.to_string(),
        variant: VARIANT,
        k: K,
        exit: EXIT,
        keep: Box::new(keep),
    }
}

fn variant(name: &str) -> usize {
    VARIANTS
        .iter()
        .position(|v| v.name == name)
        .unwrap_or(VARIANT)
}

fn exit(name: &str) -> usize {
    EXITS.iter().position(|e| e.0 == name).unwrap_or(EXIT)
}

fn rows(periods: &[String]) -> Vec<Beside> {
    let mut out = vec![
        row("trade", buys),
        row("trade, PRED within 10 % of paid", |f| {
            buys(f) && !off(f.rate, f.paid)
        }),
        row("trade, PRED off paid by over 10 %", |f| {
            buys(f) && off(f.rate, f.paid)
        }),
        Beside {
            variant: 0,
            exit: exit("10s+stop2rate"),
            ..row("first form: cancel 5 s, stop 2 rates", buys)
        },
        row("stamps on the cap", |f| buys(f) && f.capped),
        row("to 14 December", |f| buys(f) && !last_days(f.t)),
        row("15-18 December", |f| buys(f) && last_days(f.t)),
        Beside {
            exit: exit("10s"),
            ..row("no stop", buys)
        },
        Beside {
            exit: exit("10s+stop1rate,capped"),
            ..row("exit never above the last seller's print", buys)
        },
        Beside {
            exit: exit("10s+stop1rate,first"),
            ..row("exit at the first seller's print", buys)
        },
        Beside {
            exit: exit("take1+stop1:1"),
            ..row("take at 1 rate, stop of its size", buys)
        },
    ];
    for (name, keep) in [
        ("to 14 December", (|f| !last_days(f.t)) as fn(&Fill) -> bool),
        ("15-18 December", |f| last_days(f.t)),
        ("15-18 December, filled by T + 0.5 s", |f| {
            last_days(f.t) && f.at <= 504
        }),
        ("15-18 December, filled after T + 0.5 s", |f| {
            last_days(f.t) && f.at > 504
        }),
    ] {
        out.push(Beside {
            variant: 0,
            exit: exit("10s+stop2rate"),
            ..row(&format!("first form, {name}"), move |f| buys(f) && keep(f))
        });
    }
    for name in ["c60", "t-m30", "t-p30", "t-f20", "t-f50"] {
        out.push(Beside {
            variant: variant(name),
            ..row(&format!("variant {name}"), buys)
        });
    }
    for (k, x) in KS.iter().enumerate() {
        if k != K {
            out.push(Beside {
                k,
                ..row(&format!("k {x}"), buys)
            });
        }
    }
    out.push(row("rate 0.3-0.5", |f| buys(f) && -f.rate < 0.005));
    out.push(row("rate 0.5-1", |f| {
        buys(f) && -f.rate >= 0.005 && -f.rate < 0.01
    }));
    out.push(row("rate 1+", |f| buys(f) && -f.rate >= 0.01));
    for h in [1, 4, 8] {
        out.push(row(&format!("period {h} h"), move |f| {
            buys(f) && f.hours == h
        }));
    }
    out.push(row("price step under 0.01 %", |f| {
        buys(f) && f.step_pct < 0.01
    }));
    out.push(row("price step 0.01 % and over", |f| {
        buys(f) && f.step_pct >= 0.01
    }));
    out.push(row("positive rates, mirrored", |f| {
        f.side < 0 && f.rate >= BORDER
    }));
    for p in periods {
        let (p, quarter) = (p.clone(), p.starts_with("quarter"));
        out.push(row(&p.clone(), move |f| {
            buys(f) && month(f.t, quarter) == p
        }));
    }
    for (lo, hi) in [
        (i64::MIN, 100),
        (100, 200),
        (200, 500),
        (500, 1_000),
        (1_000, 2_000),
        (2_000, 5_000),
        (5_000, 10_000),
        (10_000, i64::MAX),
    ] {
        let name = format!(
            "filled {} - {} ms after T (cancel 60 s)",
            lo.max(0),
            hi.min(60_004)
        );
        out.push(Beside {
            variant: variant("c60"),
            ..row(&name, move |f| buys(f) && f.at >= lo && f.at < hi)
        });
    }
    out
}

pub const HEAD: &str = "half\trow\tfills\tstamps\tmean_pct\tlo95_by_day\thi95_by_day\twon_pct\tmean_win\tmean_loss\tstopped_pct\tsum_pct\tsum_no_best_day\tsum_no_best_coin\tusd_fills\tusd\tmax_fall_usd";

/// `trade.tsv` (every row of every half read) and `trade.txt` (the words), which is returned.
pub fn write(dir: &Path, out: &Out, coins: &[&str]) -> Result<String> {
    let mut table = format!("{HEAD}\n");
    let mut words = String::new();
    let mut halves: BTreeMap<&str, Vec<i64>> = BTreeMap::new();
    for &(_, t, rate, ..) in &out.stamps {
        if -rate >= BORDER {
            halves.entry(half(t)).or_default().push(t);
        }
    }
    for (name, stamps) in &halves {
        let mut periods: Vec<String> = stamps
            .iter()
            .map(|&t| month(t, *name == "B-2025"))
            .collect();
        periods.sort();
        periods.dedup();
        let off_count = out
            .stamps
            .iter()
            .filter(|&&(_, t, rate, paid, _)| {
                half(t) == *name && -rate >= BORDER && off(rate, paid)
            })
            .count();
        let capped = out
            .stamps
            .iter()
            .filter(|&&(_, t, rate, _, at)| half(t) == *name && -rate >= BORDER && at)
            .count();
        // for the dollars by month
        let days = match *name {
            "open" => super::OPEN_DAYS,
            "A-shut2026" => 39.0,
            _ => 365.0,
        };
        words += &format!(
            "{name}: coin-stamps {}, PRED off the paid rate by over 10 % on {off_count}, paid rate on the cap on {capped}\n",
            stamps.len()
        );
        for b in rows(&periods) {
            let v: Vec<(&Fill, Closed)> = out
                .fills
                .iter()
                .filter(|f| {
                    f.variant == b.variant && f.k == b.k && half(f.t) == *name && (b.keep)(f)
                })
                .filter_map(|f| Some((f, f.exits.get(b.exit).copied().flatten()?)))
                .collect();
            if v.is_empty() {
                table += &format!("{name}\t{}\t0\n", b.name);
                continue;
            }
            let s = stats(&v);
            table += &format!(
                "{name}\t{}\t{}\t{}\t{:.3}\t{:.3}\t{:.3}\t{:.1}\t{:.3}\t{:.3}\t{:.1}\t{:.2}\t{:.2}\t{:.2}\t{}\t{:.2}\t{:.2}\n",
                b.name, s.fills, s.stamps, s.mean, s.lo, s.hi, s.won, s.mean_win, s.mean_loss, s.stopped, s.sum,
                s.no_best_day, s.no_best_coin, s.usd_fills, s.usd, s.fall
            );
            if b.name.starts_with("trade") && !b.name.contains("over 10 %") {
                let word = match *name {
                    "open" => "chosen on, no word".to_string(),
                    _ if pays(&s) => "PAYS".to_string(),
                    _ => "DOES NOT PAY".to_string(),
                };
                words += &format!(
                    "{name}: {}: fills {}, mean {:+.3} %, by day {:+.3} .. {:+.3}, won {:.0}, without the best day {:+.2} % -> {word}; one 500 $ deposit: {} fills, {:+.0} $, {:+.0} $ a month, largest fall {:.0} $\n",
                    b.name, s.fills, s.mean, s.lo, s.hi, s.won, s.no_best_day, s.usd_fills, s.usd, s.usd / days * 30.0, s.fall
                );
            }
        }
    }
    let mut fills =
        String::from("half\tcoin\tstamp_ms\tpredicted_pct\tpaid_pct\tfill_ms\tnet_pct\tstopped\n");
    for f in out
        .fills
        .iter()
        .filter(|f| f.variant == VARIANT && f.k == K && buys(f))
    {
        if let Some(Some(c)) = f.exits.get(EXIT) {
            fills += &format!(
                "{}\t{}\t{}\t{:.4}\t{:.4}\t{}\t{:.3}\t{}\n",
                half(f.t),
                coins.get(f.coin).copied().unwrap_or(""),
                f.t,
                f.rate * 100.0,
                f.paid * 100.0,
                f.at,
                c.net,
                u8::from(c.hit)
            );
        }
    }
    std::fs::write(dir.join("trade-fills.tsv"), fills)?;
    std::fs::write(dir.join("trade.tsv"), table)?;
    std::fs::write(dir.join("trade.txt"), &words)?;
    Ok(words)
}
