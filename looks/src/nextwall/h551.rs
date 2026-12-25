//! Item 5, H-551 alone, over every stored mark row: after an index row of exactly 5.000 %, the next index step the same way.

use super::report::{band, coin_day, quantile, share};
use super::{each, held, marks, pair, step, Args, Mark, CAP, INDEX_LIMIT};
use anyhow::{Context, Result};
use std::collections::{BTreeSet, HashMap};
use std::fmt::Write as _;

#[derive(Clone, Debug)]
pub(crate) struct After {
    pub coin: String,
    pub t: i64,
    pub way: f64,
    /// the next index and mark steps the same way, %; `None`: no next row
    pub index: Option<f64>,
    pub mark: Option<f64>,
    /// the cap's rule (a) already tells the next row: the mark held at 3 % that way and the index further on
    pub told: bool,
}

/// Every row of exactly 5.000 % in one coin's rows, and the chains of them (their lengths, two rows and more).
pub(crate) fn scan(coin: &str, rows: &[Mark]) -> (Vec<After>, Vec<usize>) {
    let mut out = Vec::new();
    let mut chains = Vec::new();
    let mut run = (0usize, 0.0f64, 0usize);
    for k in 1..rows.len() {
        let Some((prev, row)) = pair(rows, k) else {
            continue;
        };
        let Some(way) = held(prev.index, row.index, INDEX_LIMIT) else {
            continue;
        };
        // a chain goes on when the row before this one was the last one of it, the same way
        if run.0 + 1 == k && run.1 * way > 0.0 {
            run = (k, way, run.2 + 1);
        } else {
            if run.2 > 1 {
                chains.push(run.2);
            }
            run = (k, way, 1);
        }
        let next = pair(rows, k + 1).map(|x| x.1);
        out.push(After {
            coin: coin.to_string(),
            t: row.t,
            way,
            index: next.map(|x| way * step(row.index, x.index)),
            mark: next.map(|x| way * step(row.mark, x.mark)),
            told: held(prev.mark, row.mark, CAP) == Some(way)
                && way * step(row.mark, row.index) > 0.0,
        });
    }
    if run.2 > 1 {
        chains.push(run.2);
    }
    (out, chains)
}

type Of = fn(&After) -> Option<f64>;

fn text(out: &mut String, name: &str, v: &[&After]) {
    let coins: BTreeSet<&str> = v.iter().map(|x| x.coin.as_str()).collect();
    let days: BTreeSet<String> = v.iter().map(|x| coin_day(&x.coin, x.t)).collect();
    let _ = writeln!(
        out,
        "{name}: rows {} (up {}), coins {}, coin-days {}",
        v.len(),
        v.iter().filter(|x| x.way > 0.0).count(),
        coins.len(),
        days.len()
    );
    let steps: [(&str, Of); 2] = [("index", |x| x.index), ("mark", |x| x.mark)];
    for (what, of) in steps {
        let m: Vec<f64> = v.iter().filter_map(|x| of(x)).collect();
        let same: Vec<(String, bool)> = v
            .iter()
            .filter_map(|x| Some((coin_day(&x.coin, x.t), of(x)? > 0.0)))
            .collect();
        let _ = writeln!(
            out,
            "  next {what} step the same way {}; median {:.3}, 10/90 {:.3}/{:.3}; 0.5 %+ {:.0}, 5.000 again {:.0} of 100",
            band(&same),
            quantile(&m, 0.5),
            quantile(&m, 0.1),
            quantile(&m, 0.9),
            share(m.iter().filter(|x| **x >= 0.5).count(), m.len()),
            share(
                m.iter()
                    .filter(|x| (**x - INDEX_LIMIT).abs() <= super::EXACT)
                    .count(),
                m.len()
            ),
        );
    }
}

pub(crate) fn run(a: &Args) -> Result<String> {
    let mut names: BTreeSet<String> = BTreeSet::new();
    for dir in &a.marks {
        for x in std::fs::read_dir(dir).with_context(|| dir.display().to_string())? {
            let name = x?.file_name().to_string_lossy().into_owned();
            if let Some(coin) = name.strip_suffix(".mk") {
                names.insert(coin.to_string());
            }
        }
    }
    let dropped = names.remove(super::DROPPED);
    let jobs: Vec<String> = names.into_iter().collect();
    let done = each(&jobs, a.threads, |name| {
        let rows = marks(&a.marks, name);
        let (found, chains) = scan(name, &rows);
        let mut tape =
            alpha::wickentry::tape::CoinTape::with_last_day(a.tape.clone(), name, super::LAST_DAY);
        let gone = if found.is_empty() {
            None
        } else {
            super::settled(&mut tape)
        };
        let all = found.len();
        let kept: Vec<After> = found
            .into_iter()
            .filter(|x| {
                !gone.is_some_and(|g| x.t >= g - super::SHUT_MS && x.t < g + super::SLACK_MS)
            })
            .collect();
        let cut = all - kept.len();
        (kept, chains, cut, rows.len())
    });
    let mut found = Vec::new();
    let mut chains = Vec::new();
    let (mut cut, mut rows) = (0, 0);
    for (k, c, x, r) in done {
        found.extend(k);
        chains.extend(c);
        cut += x;
        rows += r;
    }
    let mut by_length: HashMap<usize, usize> = HashMap::new();
    for c in &chains {
        *by_length.entry(*c).or_default() += 1;
    }
    let mut by_length: Vec<(usize, usize)> = by_length.into_iter().collect();
    by_length.sort_unstable();
    let mut out = format!(
        "5. H-551, all stored mark rows: coins {}, rows {rows}; LYNUSDT files {}; rows of 5.000 % in the last half hour before a delisting, dropped {cut}; chains of 2 and more (length, how many, delisting not cut out): {by_length:?}\n",
        jobs.len(),
        u8::from(dropped),
    );
    let all: Vec<&After> = found.iter().collect();
    text(&mut out, "after an index row of 5.000 %", &all);
    let new: Vec<&After> = found.iter().filter(|x| !x.told).collect();
    text(&mut out, "of them not told by the cap's rule", &new);
    // the sum opened: without the two coins that hold the most rows
    let mut count: HashMap<&str, usize> = HashMap::new();
    for x in &found {
        *count.entry(&x.coin).or_default() += 1;
    }
    let mut count: Vec<(usize, &str)> = count.into_iter().map(|(c, k)| (k, c)).collect();
    count.sort_unstable_by(|a, b| b.cmp(a));
    count.truncate(2);
    let rest: Vec<&After> = found
        .iter()
        .filter(|x| !count.iter().any(|c| c.1 == x.coin))
        .collect();
    text(
        &mut out,
        &format!("without the two largest coins {count:?}"),
        &rest,
    );
    Ok(out)
}
