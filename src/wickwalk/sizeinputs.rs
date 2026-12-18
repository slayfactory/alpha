//! TK-1125 size levers (В-339; critic R2, R3 of `docs/research/reviews/tk1125-critic-2026-12-18-size-levers.md`): the two inputs of the size levers that must be known before the month they are run on, computed here from the files the protocol names.
//! * the cut capital (`cut-caps.csv`, `symbol,capital,source`): a coin's capital from month B's capital file (the R7 rule: the most `ctrl-live` positions open at one instant x 500 $, from B's own fills); a coin of the month under test that B has no capital for
//!   gets the median of B's capitals rounded down to a multiple of `--step` (500 $). The count per source is printed;
//! * the NATR size constant K per base (`natr-k.tsv`): `K = N / sum(1 / n)` over the fills of month B's fills files of that base (the four phases pooled: N and the sum of `1 / n` are summed over the files), the same formula as the walker's `natr_k`.
//!
//! Owner: «всё в раст» · «нельзя просто взять и написать нужно соблюдать конвенцию скорости». Only counts and the fills' NATR are read: no drawdown, money, stop or null of month B.

use super::io::read_fills;
use super::num::f64_from_usize;
use super::run::natr_sums;
use anyhow::{bail, Context, Result};
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

/// What to compute.
pub struct InputsParams {
    /// month B's capital file (`coin,capital,...`, a header line)
    pub b_capitals: PathBuf,
    /// the fills files of the month under test (the universe of coins and their own, hindsight, capital)
    pub a_fills: Vec<PathBuf>,
    /// `(base, fills file)` of month B, the four phases of a base are four entries with the same base
    pub b_fills: Vec<(String, PathBuf)>,
    /// the capital unit the fallback is rounded down to
    pub step: f64,
    pub out: PathBuf,
}

/// The median of a list (the mean of the two middle values when even).
pub(super) fn median(v: &mut [f64]) -> Option<f64> {
    v.sort_by(f64::total_cmp);
    let n = v.len();
    if n == 0 {
        return None;
    }
    let (Some(&hi), Some(&lo)) = (v.get(n / 2), v.get(n.saturating_sub(1) / 2)) else {
        return None;
    };
    Some(if n % 2 == 1 { hi } else { (lo + hi) / 2.0 })
}

/// Read `coin,capital,...` (a header line is skipped; a coin with a capital of 0 or less is not a coin with a capital).
pub(super) fn read_b_capitals(path: &Path) -> Result<BTreeMap<String, f64>> {
    let text = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let mut m = BTreeMap::new();
    for (i, ln) in text
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty() && !l.starts_with('#'))
    {
        let mut it = ln.split(',');
        let (Some(sym), Some(cap)) = (it.next(), it.next()) else {
            bail!("capital line {ln:?}: expected coin,capital");
        };
        match cap.trim().parse::<f64>() {
            Ok(v) if v > 0.0 => {
                m.insert(sym.trim().to_string(), v);
            }
            Ok(_) => {}
            Err(_) if i == 0 => {}
            Err(_) => bail!("capital line {ln:?}: the capital is not a number"),
        }
    }
    Ok(m)
}

/// Read `base<TAB>K<TAB>...` (a header line is skipped): the K of each base.
pub fn read_natr_k_file(path: &Path) -> Result<HashMap<String, f64>> {
    let text = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let mut m = HashMap::new();
    for ln in text
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
    {
        let f: Vec<&str> = ln.split('\t').collect();
        let (Some(base), Some(k)) = (f.first(), f.get(1)) else {
            bail!("natr-k line {ln:?}: expected base<TAB>K");
        };
        if let Ok(v) = k.trim().parse::<f64>() {
            m.insert((*base).to_string(), v);
        }
    }
    if m.is_empty() {
        bail!("no K in {}", path.display());
    }
    Ok(m)
}

/// Write `cut-caps.csv` and `natr-k.tsv` to `p.out` and print the counts.
pub fn run(p: &InputsParams) -> Result<()> {
    fs::create_dir_all(&p.out)?;
    let b_caps = read_b_capitals(&p.b_capitals)?;
    let mut vals: Vec<f64> = b_caps.values().copied().collect();
    let Some(med) = median(&mut vals) else {
        bail!("no capital in {}", p.b_capitals.display());
    };
    let fallback = (med / p.step).floor() * p.step;
    // the coins of the month under test and the capital its own fills file carries (the hindsight value, a description only)
    let mut a_coins: BTreeMap<String, f64> = BTreeMap::new();
    for f in &p.a_fills {
        let ff = read_fills(f)?;
        for r in &ff.rows {
            if let Some(sym) = ff.syms.get(&r.coin) {
                a_coins.entry(sym.clone()).or_insert(r.cap);
            }
        }
    }
    if a_coins.is_empty() {
        bail!("no coin in the fills files of the month under test");
    }
    let mut csv = String::from("symbol,capital,source\n");
    let (mut n_b, mut n_fb) = (0usize, 0usize);
    let (mut below, mut equal, mut above) = (0usize, 0usize, 0usize);
    for (sym, &hind) in &a_coins {
        let (cap, src) = match b_caps.get(sym) {
            Some(&c) => {
                n_b += 1;
                (c, "B")
            }
            None => {
                n_fb += 1;
                (fallback, "fallback")
            }
        };
        if cap < hind {
            below += 1;
        } else if cap > hind {
            above += 1;
        } else {
            equal += 1;
        }
        csv.push_str(&format!("{sym},{cap:.1},{src}\n"));
    }
    fs::write(p.out.join("cut-caps.csv"), &csv)?;
    println!(
        "{{\"stage\":\"sizeinputs-caps\",\"a_coins\":{},\"b_coins_with_capital\":{},\"a_from_b\":{n_b},\"a_fallback\":{n_fb},\"median\":{med},\"fallback\":{fallback},\"vs_hindsight_below\":{below},\"vs_hindsight_equal\":{equal},\"vs_hindsight_above\":{above}}}",
        a_coins.len(),
        b_caps.len()
    );
    // K per base: the sums over the files of the base, in the order given
    let mut order: Vec<String> = Vec::new();
    let mut sums: HashMap<String, (f64, f64, usize, usize)> = HashMap::new();
    for (base, f) in &p.b_fills {
        let ff = read_fills(f)?;
        let (n, inv) = natr_sums(&ff);
        if !sums.contains_key(base) {
            order.push(base.clone());
        }
        let e = sums.entry(base.clone()).or_insert((0.0, 0.0, 0, 0));
        e.0 += n;
        e.1 += inv;
        e.2 += ff.rows.len();
        e.3 += 1;
    }
    let mut tsv = String::from("base\tK\tn_with_natr\tsum_inv_natr\tn_fills\tfiles\n");
    for base in &order {
        let Some(&(n, inv, rows, files)) = sums.get(base) else {
            continue;
        };
        let k = if inv > 0.0 { n / inv } else { 1.0 };
        tsv.push_str(&format!(
            "{base}\t{k:.12}\t{n}\t{inv:.6}\t{rows}\t{files}\n"
        ));
        println!(
            "{{\"stage\":\"sizeinputs-k\",\"base\":\"{base}\",\"K\":{k:.12},\"n_with_natr\":{n},\"n_fills\":{rows},\"files\":{files},\"fills_without_natr\":{}}}",
            f64_from_usize(rows) - n
        );
    }
    fs::write(p.out.join("natr-k.tsv"), tsv)?;
    Ok(())
}
