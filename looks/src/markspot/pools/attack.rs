//! What is asked of the answer: the level (a wrong token or decimals), the age of the last swap, the days, the steps without a swap, what else the
//! part follows, and whether two coins' differences are one common factor. Everything here is beside the word.

use super::data::{last, ticker};
use super::exact::{Coin, BEFORE_MS};
use super::{Cell, Row, EQUAL};
use crate::markspot::alpha::net::FREE_DAYS;
use crate::markspot::Args;
use anyhow::Result;
use std::collections::BTreeMap;

/// The level, the age of the last swap, the days and the steps without a swap, at the lag of the least median of the last swap.
pub fn attack(name: &str, c: &Coin, list: &[(&Row, f64)], l: i64, bl: i64) -> String {
    let mut s = String::new();
    let Some(&(_, main)) = c.pools.first() else {
        return s;
    };
    let main = &main.0;
    let mut signed = Vec::new();
    let mut ages: BTreeMap<&str, Cell> = Default::default();
    let mut days: [Cell; 3] = Default::default();
    // (steps with no swap, of them the part moved), (all steps, moved)
    let (mut quiet, mut all) = ((0usize, 0usize), (0usize, 0usize));
    // our futures' part in the same quiet steps: a calm market or a silent pool
    let mut fut = 0usize;
    let mut fut_was: Option<f64> = None;
    let mut prev: Option<(i64, usize, f64)> = None;
    for (r, want) in list {
        let at = r.t - l * 1000;
        if let (Some(x), Some((ms, _))) = (c.price(0, r.t, l, bl, FREE_DAYS[r.day]), last(main, at))
        {
            signed.push(want / x - 1.0);
            let age = match at - ms {
                ..=3_000 => "last swap 0 - 3 s old",
                3_001..=60_000 => "last swap 3 - 60 s old",
                _ => "last swap over 60 s old",
            };
            ages.entry(age).or_default().add(x, *want);
            if let Some(d) = days.get_mut(r.day) {
                d.add(x, *want);
            }
        }
        let read = last(main, at).is_some_and(|x| x.0 >= FREE_DAYS[r.day] - BEFORE_MS);
        if let Some((t, _, was)) = prev.filter(|p| read && p.1 == r.day && r.t - p.0 < 150_000) {
            let moved = usize::from((want / was - 1.0).abs() > EQUAL);
            all = (all.0 + 1, all.1 + moved);
            // no swap in the step nor in the two minutes before it
            if last(main, at).is_none_or(|x| x.0 <= t - l * 1000 - 120_000) {
                quiet = (quiet.0 + 1, quiet.1 + moved);
                fut += usize::from(
                    r.fut
                        .zip(fut_was)
                        .is_some_and(|(x, y)| (x / y - 1.0).abs() > EQUAL),
                );
            }
        }
        prev = Some((r.t, r.day, *want));
        fut_was = r.fut;
    }
    signed.sort_by(f64::total_cmp);
    let q = |p: f64| {
        signed
            .get((signed.len().saturating_sub(1) as f64 * p) as usize)
            .map_or(f64::NAN, |x| x * 100.0)
    };
    s.push_str(&format!(
        "{name}\tpart over pool less 1, % p10 / p50 / p90\t{:.4} / {:.4} / {:.4}\n",
        q(0.1),
        q(0.5),
        q(0.9)
    ));
    for (age, cell) in &ages {
        s.push_str(&format!("{name}\t{age}\t{}\n", cell.line()));
    }
    for (d, cell) in days.iter().enumerate() {
        let day = FREE_DAYS[d];
        let n = main
            .iter()
            .filter(|x| x.0 >= day && x.0 < day + crate::markspot::DAY_MS)
            .count();
        s.push_str(&format!(
            "{name}\tday {}, swaps in the dominant pool {n}\t{}\n",
            ["1 October", "1 November", "1 December"][d],
            cell.line()
        ));
    }
    s.push_str(&format!(
        "{name}\tsteps of 2 minutes with no swap in them nor 2 minutes before: {}, the part moved in {:.1} of 100, our futures' part in {:.1} (all steps: {}, {:.1})\n",
        quiet.0,
        100.0 * quiet.1 as f64 / quiet.0.max(1) as f64,
        100.0 * fut as f64 / quiet.0.max(1) as f64,
        all.0,
        100.0 * all.1 as f64 / all.0.max(1) as f64
    ));
    s
}

/// The Alpha part against what else we hold, by the same rule: the other parts of its own row and the mark.
pub fn others(a: &Args, coin: &str, list: &[(&Row, f64)]) -> Result<String> {
    let mark = ticker(&a.dex, &format!("marktick-{coin}-"), "mark_price")?;
    let mut s = String::new();
    type Get = fn(&Row) -> Option<f64>;
    let parts: [(&str, Get); 3] = [
        ("our futures' part of the row", |r| r.fut),
        ("Gate's part of the row", |r| r.gate),
        ("MEXC's part of the row", |r| r.mexc),
    ];
    for (name, get) in parts {
        let mut c = Cell::default();
        for (r, want) in list {
            if let Some(x) = get(r) {
                c.add(x, *want);
            }
        }
        if c.n() > 0 {
            s.push_str(&format!("{coin}\t{name}\t{}\n", c.line()));
        }
    }
    let mut c = Cell::default();
    for (r, want) in list {
        if let Some((_, x)) = last(&mark, r.t) {
            c.add(x, *want);
        }
    }
    s.push_str(&format!("{coin}\tthe mark at the stamp\t{}\n", c.line()));
    Ok(s)
}

/// The pool's own part of the same row, where the index names one: Binance's two parts of one token side by side.
pub fn pool_part(name: &str, list: &[(&Row, f64)]) -> String {
    let mut c = Cell::default();
    for (r, want) in list {
        if let Some(x) = r.dex {
            c.add(x, *want);
        }
    }
    if c.n() == 0 {
        String::new()
    } else {
        format!("{name}\tthe row's own pancakeswapV3 part\t{}\n", c.line())
    }
}

/// minute -> part over the dominant pool less 1, at the coin's lag of the least median.
pub fn level(c: &Coin, list: &[(&Row, f64)], l: i64, bl: i64) -> BTreeMap<i64, f64> {
    list.iter()
        .filter_map(|(r, want)| {
            let x = c.price(0, r.t, l, bl, FREE_DAYS[r.day])?;
            Some((r.t / 60_000, want / x - 1.0))
        })
        .collect()
}

/// Post hoc: is the rest one factor common to the coins (a conversion), seen as two coins' differences of the same minute moving together.
pub fn shared(all: &[(&str, BTreeMap<i64, f64>)]) -> String {
    let mut s = String::from("\ncoins (same minute)\trows\tcorrelation of part over pool\tmedian difference of the two, %\tmedian of each alone, %\n");
    for (i, (a, x)) in all.iter().enumerate() {
        for (b, y) in all.iter().skip(i + 1) {
            // the day's rows with both; a wild row (1 % and more) would carry the correlation alone
            let v: Vec<(f64, f64)> = x
                .iter()
                .filter_map(|(m, p)| Some((*p, *y.get(m)?)))
                .filter(|p| p.0.abs() < 0.01 && p.1.abs() < 0.01)
                .collect();
            let n = v.len().max(1) as f64;
            let (mx, my) = v
                .iter()
                .fold((0.0, 0.0), |s, p| (s.0 + p.0 / n, s.1 + p.1 / n));
            let (sxy, sxx, syy) = v.iter().fold((0.0, 0.0, 0.0), |s, p| {
                let (dx, dy) = (p.0 - mx, p.1 - my);
                (s.0 + dx * dy, s.1 + dx * dx, s.2 + dy * dy)
            });
            let med = |f: &dyn Fn(&(f64, f64)) -> f64| {
                let mut d: Vec<f64> = v.iter().map(f).collect();
                d.sort_by(f64::total_cmp);
                d.get(d.len() / 2).map_or(f64::NAN, |x| x * 100.0)
            };
            s.push_str(&format!(
                "{a} and {b}\t{}\t{:.2}\t{:.4}\t{:.4} / {:.4}\n",
                v.len(),
                sxy / (sxx * syy).sqrt(),
                med(&|p| (p.0 - p.1).abs()),
                med(&|p| p.0.abs()),
                med(&|p| p.1.abs())
            ));
        }
    }
    s
}
