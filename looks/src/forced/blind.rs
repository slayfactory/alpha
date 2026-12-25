//! «Counted first», steps 1 - 3 of the page: coverage, holes, the proved side of each venue, the clock. No label is read here and no price after `t` decides anything.

use super::data::{load, stick_rows, Data, BACK};
use super::fetch::{liqs_of, path, Liq};
use super::{Args, Blow, HOUR, VENUES};
use alpha::wickwalk::num::{f64_from_i64, f64_from_usize, usize_from_f64};
use anyhow::Result;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

/// The value at share `q` of a sorted list.
pub fn at(v: &[f64], q: f64) -> f64 {
    let k = usize_from_f64((f64_from_usize(v.len().saturating_sub(1)) * q).round());
    v.get(k).copied().unwrap_or(f64::NAN)
}

pub fn quant(v: &mut [f64], q: f64) -> f64 {
    v.sort_by(f64::total_cmp);
    at(v, q)
}

/// Taker volume of the two sides within `[t - back, t + ahead]`: (buys, sells), in the row's unit (Binance: $).
fn taken(d: &Data, i: usize, v: usize, t: i64, back: i64, ahead: i64) -> (f64, f64) {
    let mut s = (0.0, 0.0);
    if v == 0 {
        let Some(seen) = d.seen_of(i) else { return s };
        let a = seen.tape.partition_point(|x| x.t < t - back);
        for x in seen.tape.iter().skip(a).take_while(|x| x.t <= t + ahead) {
            if x.sell {
                s.1 += x.usd;
            } else {
                s.0 += x.usd;
            }
        }
    } else {
        let p = &d.venue(i, v).prints;
        let a = p.partition_point(|x| x.t < t - back);
        for x in p.iter().skip(a).take_while(|x| x.t <= t + ahead) {
            if x.sell {
                s.1 += x.q;
            } else {
                s.0 += x.q;
            }
        }
    }
    s
}

/// The row's price lies within the venue's own prints of the half minute around it.
fn in_range(d: &Data, i: usize, v: usize, r: &Liq) -> Option<bool> {
    let near = |x: i64| (x - r.t).abs() <= 30_000;
    let prices: Vec<f64> = if v == 0 {
        d.seen_of(i)?
            .tape
            .iter()
            .filter(|x| near(x.t))
            .map(|x| x.p)
            .collect()
    } else {
        d.venue(i, v)
            .prints
            .iter()
            .filter(|x| near(x.t))
            .map(|x| x.p)
            .collect()
    };
    let lo = prices.iter().copied().fold(f64::INFINITY, f64::min);
    let hi = prices.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    (!prices.is_empty()).then_some(r.p >= lo && r.p <= hi)
}

struct Example {
    usd: f64,
    coin: String,
    r: Liq,
}

#[allow(clippy::too_many_lines)]
pub fn run(a: &Args) -> Result<()> {
    let d = load(a)?;
    let open: Vec<&Blow> = d.blows.list.iter().filter(|b| b.open).collect();
    let mut s = String::new();
    writeln!(
        s,
        "blows of 5 % (LYNUSDT out, {}): {}; under the ban {}; left {}: open half {}, shut half {}",
        d.blows.lyn,
        d.blows.all,
        d.blows.banned,
        d.blows.list.len(),
        open.len(),
        d.blows.list.len() - open.len()
    )?;
    let no_t = d.seen.iter().filter(|x| x.is_none()).count();
    writeln!(
        s,
        "open blows without a print 5 % away on the tick store: {no_t}"
    )?;
    writeln!(
        s,
        "\n## coverage, open half (side of the stick = after --flip {:?})",
        a.flip
    )?;
    writeln!(s, "venue\ttraded that day\tvendor has the hours\tof them coins never with a liquidation file\trow any side (t-5s,t-60ms]\trow of the stick's side\tnone of the stick's side\tstick's side 60 s earlier\trows of stick's side in the window, per blow")?;
    for (v, name) in VENUES.iter().enumerate() {
        let (mut traded, mut has, mut any, mut with, mut before) = (0, 0, 0, 0, 0);
        let mut coins_rows: BTreeMap<&str, usize> = BTreeMap::new();
        for (i, b) in open.iter().enumerate() {
            let x = d.venue(i, v);
            traded += usize::from(x.traded);
            let Some(seen) = d.seen_of(i) else { continue };
            if !x.has {
                continue;
            }
            has += 1;
            *coins_rows.entry(&b.coin).or_default() += x.rows.len();
            let t = seen.t;
            any += usize::from(x.rows.iter().any(|r| r.t > t - 5000 && r.t <= t - 60));
            with += usize::from(
                stick_rows(x, v, &a.flip, b.dir, t - 5000, t - 60)
                    .next()
                    .is_some(),
            );
            before += usize::from(
                stick_rows(x, v, &a.flip, b.dir, t - BACK, t - 60_060)
                    .next()
                    .is_some(),
            );
        }
        let never = coins_rows.values().filter(|&&n| n == 0).count();
        let per: usize = open
            .iter()
            .enumerate()
            .filter(|(i, _)| d.venue(*i, v).has)
            .map(|(i, b)| {
                stick_rows(d.venue(i, v), v, &a.flip, b.dir, b.t0 - BACK, b.t_e + 5000).count()
            })
            .sum();
        writeln!(
            s,
            "{name}\t{traded}\t{has}\t{never} of {}\t{any}\t{with}\t{}\t{before}\t{:.2}",
            coins_rows.len(),
            has - with,
            f64_from_usize(per) / f64_from_usize(has.max(1))
        )?;
    }
    let trio = |i: usize, b: &Blow, t: i64| {
        (1..4).any(|v| {
            d.venue(i, v).has
                && stick_rows(d.venue(i, v), v, &a.flip, b.dir, t - 5000, t - 60)
                    .next()
                    .is_some()
        })
    };
    let (mut n, mut w) = (0, 0);
    for (i, b) in open.iter().enumerate() {
        let Some(seen) = d.seen_of(i) else { continue };
        if (1..4).any(|v| d.venue(i, v).has) {
            n += 1;
            w += usize::from(trio(i, b, seen.t));
        }
    }
    writeln!(s, "any of OKX / Bybit / Bitget: blows {n}, with a row {w}")?;

    // shut half: numbers of blows and rows only
    let shut: Vec<&Blow> = d.blows.list.iter().filter(|b| !b.open).collect();
    let mut rows = [0usize; 4];
    for b in &shut {
        let (from, to) = b.window();
        for (v, sum) in rows.iter_mut().enumerate() {
            for h in from.div_euclid(HOUR)..=to.div_euclid(HOUR) {
                let p = path(&a.raw, v, &b.coin, h, false);
                if p.exists() {
                    *sum += liqs_of(std::fs::read(p)?)?
                        .iter()
                        .filter(|r| r.t >= from && r.t < to)
                        .count();
                }
            }
        }
    }
    writeln!(s, "\nshut half: blows {}, liquidation rows in their windows: binance {} okx {} bybit {} bitget {}", shut.len(), rows[0], rows[1], rows[2], rows[3])?;

    writeln!(s, "\n## holes (hours of the open blows' windows)")?;
    let mut used = BTreeSet::new();
    for b in &open {
        let (from, to) = b.window();
        used.extend(from.div_euclid(HOUR)..=to.div_euclid(HOUR));
    }
    writeln!(s, "venue\thours\thours with no BTC or ETH liquidation file\tof them with no coin's file either\tcoin-hours: trades asked, absent at the vendor\tdoubled rows dropped")?;
    for (v, name) in VENUES.iter().enumerate() {
        let silent: Vec<i64> = used
            .iter()
            .copied()
            .filter(|&h| {
                !["BTCUSDT", "ETHUSDT"]
                    .iter()
                    .any(|c| path(&a.raw, v, c, h, false).exists())
            })
            .collect();
        let dead = silent
            .iter()
            .filter(|&&h| {
                !open.iter().any(|b| {
                    let (from, to) = b.window();
                    h >= from.div_euclid(HOUR)
                        && h <= to.div_euclid(HOUR)
                        && path(&a.raw, v, &b.coin, h, false).exists()
                })
            })
            .count();
        let (mut asked, mut absent) = (BTreeSet::new(), BTreeSet::new());
        for (i, b) in open.iter().enumerate() {
            let (from, to) = b.window();
            if v == 0 || !d.venue(i, v).traded {
                continue;
            }
            for h in from.div_euclid(HOUR)..=to.div_euclid(HOUR) {
                let p = path(&a.raw, v, &b.coin, h, true);
                if p.exists() || p.with_extension("trno").exists() {
                    asked.insert((&b.coin, h));
                }
                if p.with_extension("trno").exists() {
                    absent.insert((&b.coin, h));
                }
            }
        }
        writeln!(
            s,
            "{name}\t{}\t{}\t{dead}\t{} of {}\t{}",
            used.len(),
            silent.len(),
            absent.len(),
            asked.len(),
            d.doubles.get(v).copied().unwrap_or(0)
        )?;
    }

    writeln!(
        s,
        "\n## side (raw `side` of the file, rows of [t0 - 1 s, end + 5 s]) and clock"
    )?;
    writeln!(s, "venue\trise BUY\trise SELL\tfall BUY\tfall SELL\trows with prints around\traw side = the larger taker side of [-200,+300] ms\trows of 100k $+\tsame-side volume >= row within 0.5 s\twithin 2 s\tprice inside own prints of +-30 s\treceipt - own time, ms: median\tp90\tp99\treceived within 2 s\twithin 60 s")?;
    let mut examples: Vec<[Option<Example>; 2]> = Vec::new();
    for (v, name) in VENUES.iter().enumerate() {
        let mut c = [[0usize; 2]; 2];
        let (mut near, mut agree, mut big, mut q1, mut q2, mut inside, mut judged) =
            (0, 0, 0, 0, 0, 0, 0);
        let mut delay = Vec::new();
        let mut ex: [Option<Example>; 2] = [None, None];
        let mut seen_row = BTreeSet::new();
        for (i, b) in open.iter().enumerate() {
            let x = d.venue(i, v);
            for r in &x.rows {
                if !seen_row.insert((&b.coin, r.t, r.buy, r.q.to_bits(), r.p.to_bits())) {
                    continue;
                }
                delay.push(f64_from_i64(r.recv - r.t));
                let usd = x.usd(r);
                let way = usize::from(b.dir < 0);
                if r.t >= b.t0 - 1000 && r.t <= b.t_e + 5000 {
                    if let Some(x) = c.get_mut(way).and_then(|x| x.get_mut(usize::from(!r.buy))) {
                        *x += 1;
                    }
                    if let Some(best) = ex.get_mut(way) {
                        if usd > best.as_ref().map_or(0.0, |e| e.usd) {
                            *best = Some(Example {
                                usd,
                                coin: b.coin.clone(),
                                r: *r,
                            });
                        }
                    }
                }
                let (buys, sells) = taken(&d, i, v, r.t, 200, 300);
                if buys + sells > 0.0 {
                    near += 1;
                    agree += usize::from(r.buy == (buys > sells));
                }
                if usd >= 100_000.0 {
                    big += 1;
                    // the forced side is taken from the prints themselves here: the larger of the two around the row
                    let need = if v == 0 { usd } else { r.q };
                    for (k, ms) in [500, 2000].into_iter().enumerate() {
                        let (bu, se) = taken(&d, i, v, r.t, ms, ms);
                        let got = bu.max(se) >= need * 0.999;
                        if k == 0 {
                            q1 += usize::from(got);
                        } else {
                            q2 += usize::from(got);
                        }
                    }
                    if let Some(yes) = in_range(&d, i, v, r) {
                        judged += 1;
                        inside += usize::from(yes);
                    }
                }
            }
        }
        let share = |ms: f64| {
            100.0 * f64_from_usize(delay.iter().filter(|&&x| x <= ms).count())
                / f64_from_usize(delay.len().max(1))
        };
        let (s2, s60) = (share(2000.0), share(60_000.0));
        writeln!(s, "{name}\t{}\t{}\t{}\t{}\t{near}\t{agree}\t{big}\t{q1}\t{q2}\t{inside} of {judged}\t{:.0}\t{:.0}\t{:.0}\t{s2:.1} %\t{s60:.1} %", c[0][0], c[0][1], c[1][0], c[1][1], quant(&mut delay, 0.5), quant(&mut delay, 0.9), quant(&mut delay, 0.99))?;
        examples.push(ex);
    }
    writeln!(s, "\n## by hand: the largest row of a rise and of a fall on each venue, beside the venue's own minute")?;
    writeln!(s, "venue\tstick\tcoin\town time ms\traw side\tprice\tusd\tminute open\thigh\tlow\tclose (own prints of the window)")?;
    for (v, name) in VENUES.iter().enumerate() {
        for (way, label) in [(0, "rise"), (1, "fall")] {
            let Some(Some(e)) = examples.get(v).and_then(|x| x.get(way)) else {
                continue;
            };
            let minute = e.r.t.div_euclid(60_000);
            let px: Vec<f64> = open
                .iter()
                .enumerate()
                .filter(|(_, b)| b.coin == e.coin)
                .find_map(|(i, b)| {
                    let (from, to) = b.window();
                    (e.r.t >= from && e.r.t < to).then(|| {
                        if v == 0 {
                            d.seen_of(i).map_or_else(Vec::new, |x| {
                                x.tape
                                    .iter()
                                    .filter(|p| p.t.div_euclid(60_000) == minute)
                                    .map(|p| p.p)
                                    .collect()
                            })
                        } else {
                            d.venue(i, v)
                                .prints
                                .iter()
                                .filter(|p| p.t.div_euclid(60_000) == minute)
                                .map(|p| p.p)
                                .collect()
                        }
                    })
                })
                .unwrap_or_default();
            let hi = px.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            let lo = px.iter().copied().fold(f64::INFINITY, f64::min);
            writeln!(
                s,
                "{name}\t{label}\t{}\t{}\t{}\t{}\t{:.0}\t{}\t{hi}\t{lo}\t{}",
                e.coin,
                e.r.t,
                if e.r.buy { "BUY" } else { "SELL" },
                e.r.p,
                e.usd,
                px.first().copied().unwrap_or(f64::NAN),
                px.last().copied().unwrap_or(f64::NAN)
            )?;
        }
    }
    std::fs::write(
        a.out.join(if a.flip.is_empty() {
            "blind-raw.txt"
        } else {
            "blind.txt"
        }),
        &s,
    )?;
    print!("{s}");
    Ok(())
}
