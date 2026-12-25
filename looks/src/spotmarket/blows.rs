//! The prints of the days the sieve kept -> the blows of the engine's own detector (`blowlist::Detector`: `ref_print`, `short_of`, `take_quiet`), 5 % and 3 %, with what can be said of a blow without
//! its price path: $ inside it, one taker order or not, and whether 500 $ printed at its extreme after a 2 % bounce (`blows.tsv`, `read.tsv` = a row a pair-day read).

use super::{parallel, read, Args, DAY_MS, FIRST_DAY, SIEVE_LOW, WIN_1S, X_LIVE, X_LOW};
use alpha::wickentry::blowlist::{Detector, Row};
use anyhow::Result;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::sync::atomic::{AtomicU64, Ordering};

pub const BOUNCE: f64 = 0.02;
const BOUNCE_WAIT_MS: i64 = 120_000;
const REACH_MS: i64 = 60_000;

/// What the prints say of one blow. `sd`: +1 a fall (our buy), -1 a rise.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Measure {
    pub ext: f64,
    pub t_bounce: i64,
    /// $ printed after the reference print, up to the extreme
    pub inside: f64,
    pub one_order: bool,
    /// $ at or beyond the extreme, strictly beyond it, within 60 s after the bounce print
    pub at: f64,
    pub beyond: f64,
}

/// The index of the trigger print of a row of the detector.
pub fn trigger(x: &read::Prints, row: &Row) -> Option<usize> {
    let from = x.t.partition_point(|&t| t < row.t);
    (from..x.t.len())
        .take_while(|&k| x.t.get(k) == Some(&row.t))
        .find(|&k| {
            x.p.get(k)
                .is_some_and(|p| p.to_bits() == row.price.to_bits())
        })
}

/// The prints of the trigger's microsecond and side alone carry the price `x` from the print before them.
fn one_order(x: &read::Prints, i: usize, sd: f64, size: f64, ref_p: f64) -> bool {
    let same = |k: usize| x.us.get(k) == x.us.get(i) && x.bm.get(k) == x.bm.get(i);
    let mut a = i;
    while a > 0 && same(a - 1) {
        a -= 1;
    }
    let before = a
        .checked_sub(1)
        .and_then(|k| x.p.get(k))
        .copied()
        .unwrap_or(ref_p);
    (a..x.p.len())
        .take_while(|&k| same(k))
        .filter_map(|k| x.p.get(k))
        .any(|&p| sd * (p / before - 1.0) <= -size)
}

pub fn measure(x: &read::Prints, i: usize, sd: f64, size: f64, ref_p: f64) -> Measure {
    let t0 = x.t.get(i).copied().unwrap_or(0);
    let mut ext = x.p.get(i).copied().unwrap_or(f64::NAN);
    let mut ext_i = i;
    let mut bounce = None;
    for k in i + 1..x.p.len() {
        let (Some(&t), Some(&p)) = (x.t.get(k), x.p.get(k)) else {
            break;
        };
        if t > t0 + BOUNCE_WAIT_MS {
            break;
        }
        if sd * (p - ext) < 0.0 {
            (ext, ext_i) = (p, k);
        } else if sd * (p / ext - 1.0) >= BOUNCE {
            bounce = Some(k);
            break;
        }
    }
    let after_ref = x.t.partition_point(|&t| t <= t0 - 1000);
    let inside = x.v.get(after_ref..=ext_i).map_or(0.0, |v| v.iter().sum());
    let mut m = Measure {
        ext,
        inside,
        one_order: one_order(x, i, sd, size, ref_p),
        ..Measure::default()
    };
    if let Some(kb) = bounce {
        m.t_bounce = x.t.get(kb).copied().unwrap_or(0);
        for k in kb + 1..x.p.len() {
            let (Some(&t), Some(&p), Some(&v)) = (x.t.get(k), x.p.get(k), x.v.get(k)) else {
                break;
            };
            if t > m.t_bounce + REACH_MS {
                break;
            }
            if sd * (p - ext) <= 0.0 {
                m.at += v;
            }
            if sd * (p - ext) < 0.0 {
                m.beyond += v;
            }
        }
    }
    m
}

/// One pair read: its blows, its days, and the archive checks.
#[derive(Default)]
struct Out {
    blows: String,
    days: String,
}

#[derive(Default)]
struct Checks {
    prints: AtomicU64,
    back: AtomicU64,
    id_back: AtomicU64,
    not_us: AtomicU64,
    out_of_day: AtomicU64,
    missing: AtomicU64,
}

/// (day -> range, the last traded ms and price)
type Days = BTreeMap<i64, (f64, i64, f64)>;

fn pair(a: &Args, sym: &str, days: &Days, checks: &Checks) -> Result<Out> {
    let mut out = Out::default();
    let mut det = [
        (5, X_LIVE, Detector::new(X_LIVE, &WIN_1S)),
        (3, X_LOW, Detector::new(X_LOW, &WIN_1S)),
    ];
    let mut last_read: Option<i64> = None;
    // the time of the last print fed
    let mut tail_t = 0i64;
    for (&day, &(range, _, _)) in days {
        if range < SIEVE_LOW {
            continue;
        }
        let path = a
            .work
            .join("trades")
            .join(format!("{sym}-aggTrades-{}.zip", read::date(day)));
        if !path.exists() {
            checks.missing.fetch_add(1, Ordering::Relaxed);
            continue;
        }
        let x = read::Prints::load(&path, day)?;
        for (c, v) in [
            (&checks.prints, x.t.len() as u64),
            (&checks.back, x.back),
            (&checks.id_back, x.id_back),
            (&checks.not_us, x.not_us),
            (&checks.out_of_day, x.out_of_day),
        ] {
            c.fetch_add(v, Ordering::Relaxed);
        }
        let start = day * DAY_MS;
        // the day before was not read: its last price is the only reference that can be carried in
        let seed = (last_read != Some(day - 1))
            .then(|| {
                days.range(FIRST_DAY..day)
                    .rev()
                    .find(|(_, v)| v.1 > 0)
                    .map(|(_, v)| (v.1, v.2))
            })
            .flatten();
        if let Some((t, _)) = seed {
            tail_t = t;
        }
        let mut found = [0usize; 2];
        for ((level, size, d), n) in det.iter_mut().zip(found.iter_mut()) {
            let mut rows = Vec::new();
            let mut moved = Vec::new();
            if last_read != Some(day - 1) {
                d.gap();
                if let Some((t, p)) = seed {
                    d.day(&[t], &[p], start, start, &mut rows, &mut moved);
                }
            }
            d.day(&x.t, &x.p, start + DAY_MS, start, &mut rows, &mut moved);
            *n = rows.len();
            for r in &rows {
                let Some(i) = trigger(&x, r) else {
                    anyhow::bail!("{sym} {day}: no trigger print at {}", r.t);
                };
                let sd = f64::from(r.sd);
                let m = measure(&x, i, sd, *size, r.ref_p);
                let t_ref =
                    x.t.partition_point(|&t| t <= r.t - 1000)
                        .checked_sub(1)
                        .and_then(|k| x.t.get(k))
                        .copied()
                        .unwrap_or(tail_t);
                writeln!(
                    out.blows,
                    "{level}\t{sym}\t{day}\t{}\t{}\t{:.4}\t{}\t{}\t{t_ref}\t{}\t{}\t{:.2}\t{}\t{:.2}\t{:.2}",
                    r.sd,
                    r.t,
                    r.move_pct,
                    r.price,
                    r.ref_p,
                    m.ext,
                    m.t_bounce,
                    m.inside,
                    u8::from(m.one_order),
                    m.at,
                    m.beyond
                )?;
            }
        }
        writeln!(
            out.days,
            "{sym}\t{day}\t{range:.6}\t{}\t{}\t{}",
            x.t.len(),
            found[0],
            found[1]
        )?;
        last_read = Some(day);
        tail_t = x.t.last().copied().unwrap_or(tail_t);
    }
    Ok(out)
}

pub fn run(a: &Args) -> Result<()> {
    let mut pairs: BTreeMap<String, Days> = BTreeMap::new();
    for r in read::tsv(&a.out.join("days.tsv"))? {
        // a day without a trade has no prints file
        if read::num::<u64>(&r, 5)? == 0 {
            continue;
        }
        pairs
            .entry(read::cell(&r, 0)?.to_string())
            .or_default()
            .insert(
                read::num(&r, 3)?,
                (read::num(&r, 4)?, read::num(&r, 9)?, read::num(&r, 10)?),
            );
    }
    let list: Vec<(String, Days)> = pairs
        .into_iter()
        .filter(|(_, d)| d.values().any(|v| v.0 >= SIEVE_LOW))
        .collect();
    let checks = Checks::default();
    let out = parallel(a.threads, &list, |(sym, days)| pair(a, sym, days, &checks))?;
    let mut blows = String::from("level\tsymbol\tday\tsd\tt\tmove_pct\tprice\tref\tt_ref\text\tt_bounce\tinside_usd\tone_order\tat_usd\tbeyond_usd\n");
    let mut days = String::from("symbol\tday\trange\tprints\tblows5\tblows3\n");
    for o in out {
        blows.push_str(&o.blows);
        days.push_str(&o.days);
    }
    std::fs::write(a.out.join("blows.tsv"), &blows)?;
    std::fs::write(a.out.join("read.tsv"), &days)?;
    let get = |c: &AtomicU64| c.load(Ordering::Relaxed);
    let text = format!("pair-days read\t{}\nprints\t{}\nrows whose time goes back\t{}\nrows whose id does not grow\t{}\nstamps not in microseconds\t{}\nstamps out of the file's day\t{}\npair-days without a prints file\t{}\n",
        days.lines().count() - 1, get(&checks.prints), get(&checks.back), get(&checks.id_back), get(&checks.not_us), get(&checks.out_of_day), get(&checks.missing));
    std::fs::write(a.out.join("checks.tsv"), &text)?;
    print!("{text}");
    println!("blow rows {}", blows.lines().count() - 1);
    Ok(())
}
