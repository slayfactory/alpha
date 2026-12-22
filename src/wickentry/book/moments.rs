//! `book moments`: the (coin, moment) pairs a stored run needs — every taker exit (the engine's own `t_out_ms`: the print that filled the order,
//! its 100 ms after the decision inside), every resting target of the exits tied to the risk (the check against the book) and the first fill of every position (the state before it), with taker entries every fill — less those
//! already answered.

use anyhow::{Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use super::taker::{self, Entry};
use super::walk::{exit_moment, read_fills, Lot};
use super::{tsv, HOUR_MS};

pub fn need(lots: &[Lot], exit_add_ms: i64, entry: Entry) -> BTreeSet<(String, i64)> {
    let mut first: BTreeMap<_, i64> = BTreeMap::new();
    let mut out = BTreeSet::new();
    // the leg that only nets has no order of its own
    for l in lots.iter().filter(|l| !l.zero_leg()) {
        let key = (l.file, l.cell, &l.phase, &l.job, &l.coin, &l.pos, l.sd);
        let t = first.entry(key).or_insert(l.t_in);
        *t = (*t).min(l.t_in);
        if entry == Entry::Taker {
            out.insert((l.coin.clone(), l.t_in));
        }
        if let Some(t) = exit_moment(l, exit_add_ms) {
            out.insert((l.coin.clone(), t));
        }
    }
    out.extend(first.into_iter().map(|(k, t)| (k.4.clone(), t)));
    out
}

/// The (coin, moment) pairs of the answer files.
fn answered(paths: &[PathBuf]) -> Result<HashSet<(String, i64)>> {
    let mut have = HashSet::new();
    for path in paths {
        let (head, lines) = tsv::open(path)?;
        let at = tsv::places(&head, ["coin", "T"])?;
        for line in lines {
            let line = line?;
            let [coin, t] = tsv::fields(&line, &at)?;
            have.insert((coin.to_string(), tsv::parse(t)?));
        }
    }
    Ok(have)
}

pub fn run(
    fills: &[PathBuf],
    have: &[PathBuf],
    cells: &[u32],
    exit_add_ms: i64,
    entry: Entry,
    out: &Path,
) -> Result<()> {
    let mut lots = read_fills(fills, cells)?;
    if entry == Entry::Taker {
        taker::mark_netted(&mut lots);
    }
    let need = need(&lots, exit_add_ms, entry);
    let have = answered(have)?;
    let f = std::fs::File::create(out).with_context(|| format!("create {}", out.display()))?;
    let mut o = BufWriter::new(f);
    writeln!(o, "coin\tT")?;
    let mut new = 0usize;
    let mut hours = BTreeSet::new();
    for (coin, t) in need.iter().filter(|m| !have.contains(*m)) {
        writeln!(o, "{coin}\t{t}")?;
        new += 1;
        hours.insert((coin, t.div_euclid(HOUR_MS)));
    }
    o.flush()?;
    println!(
        "book moments: needed {}, answered {}, new {new} in {} coin-hours -> {}",
        need.len(),
        need.len() - new,
        hours.len(),
        out.display()
    );
    Ok(())
}
