//! TK-1125 R7 (prereg `kb/task/TK-1125/r7-prereg.md` § 3, critic F3 + G1): ONE capital per coin from the open `ctrl-live` positions (Rust, rule В-339; port of `wick_e1_metrics.max_concurrent`).
//!
//! capital of a coin = the maximum over the parts of the most `ctrl-live` positions open at one instant × 500 $, the same capital for every part, cell and null draw. Open = `t_in` ≤ t < the `ctrl-live` exit time
//! (a position that exits at the instant another enters is closed first; one that exits at its own entry instant is never open). A coin with no open position in any part has NO capital: it is named, counted, and
//! enters no drawdown ranking. No drawdown and no money is read here: only entry and exit times.
//!
//! The exit time of a part comes from one of two places (the runs file is the one of `alpha-wick tables`: tab separated `label base phase_ms fills_path run_dir`):
//! * `run_dir` = a walker run directory: the exit time (`X1`, ms of the exit print) of the `ctrl-live` cell's rows of `rows.f64`; a row is joined to its fill by (coin, `D`, `src`, `ie`), the entry time is the fill's `t_in`;
//! * `run_dir` = `-`: the fills file's own `t_out0` column (the base exit of an entry engine, no walker run needed — the first pass of the two-pass entry run, before any capital exists).

use super::io::{read_f64, read_fills, FillsFile};
use super::num::{f64_from_usize, i64_from_f64, u32_from_f64, usize_from_f64};
use super::tables::{read_runs, RunSpec};
use anyhow::{anyhow, bail, Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::time::Instant;

/// The size of one position, $.
pub const POS: f64 = 500.0;

/// The positions of one part: coin symbol -> `(t_in, t_out)` in ms.
#[derive(Clone, Debug)]
pub struct Part {
    pub label: String,
    pub by_coin: BTreeMap<String, Vec<(i64, i64)>>,
}

/// The most positions open at one instant: open = `t_in` ≤ t < `t_out`; at one instant the exits are counted before the entries.
pub fn max_open(pos: &[(i64, i64)]) -> usize {
    let mut ev: Vec<(i64, i64)> = Vec::with_capacity(pos.len() * 2);
    for &(a, b) in pos {
        ev.push((a, 1));
        ev.push((b, -1));
    }
    ev.sort_unstable(); // (time, delta): at one time the -1 sorts before the +1
    let (mut cur, mut best) = (0i64, 0i64);
    for (_, d) in ev {
        cur += d;
        best = best.max(cur);
    }
    usize::try_from(best).unwrap_or(0)
}

fn sym_of(ff: &FillsFile, coin: u32) -> Result<&String> {
    ff.syms
        .get(&coin)
        .ok_or_else(|| anyhow!("coin id {coin} has no symbol"))
}

/// A part from the fills file's own exit column `t_out0`.
pub fn part_from_exits(label: &str, ff: &FillsFile) -> Result<Part> {
    let mut by_coin: BTreeMap<String, Vec<(i64, i64)>> = BTreeMap::new();
    for r in &ff.rows {
        let t_out = r
            .t_out0
            .ok_or_else(|| anyhow!("{label}: the fills file has no t_out0 column"))?;
        by_coin
            .entry(sym_of(ff, r.coin)?.clone())
            .or_default()
            .push((r.t_in, t_out));
    }
    Ok(Part {
        label: label.to_string(),
        by_coin,
    })
}

/// A part from the rows of the cell `ctrl` of a walker run (`rows.f64`, 13 columns: cell, coin, D, src, ie, then X; the exit time is `X1`): every fill of the fills file must have exactly one row.
pub fn part_from_walk(
    label: &str,
    ff: &FillsFile,
    names: &[String],
    rows: &[Vec<f64>],
    ctrl: &str,
) -> Result<Part> {
    type Key = (u32, i64, i64, usize);
    let ci = names
        .iter()
        .position(|n| n == ctrl)
        .ok_or_else(|| anyhow!("{label}: the run has no cell {ctrl}"))?;
    let mut ent: HashMap<Key, Vec<i64>> = HashMap::new();
    for r in &ff.rows {
        let k = (r.coin, i64_from_f64(r.d), i64_from_f64(r.src), r.ie);
        let v = ent.entry(k).or_default();
        if v.first().is_some_and(|t| *t != r.t_in) {
            bail!(
                "{label}: fills of coin {} with the same ie {} have different t_in",
                r.coin,
                r.ie
            );
        }
        v.push(r.t_in);
    }
    let mut by_coin: BTreeMap<String, Vec<(i64, i64)>> = BTreeMap::new();
    let mut n = 0usize;
    for r in rows {
        let [c, coin, d, src, ie, _x0, t_out, ..] = r.as_slice() else {
            continue; // `read_f64` hands over whole rows of 13 columns
        };
        if usize_from_f64(*c) != ci {
            continue;
        }
        let coin = u32_from_f64(*coin);
        let k = (
            coin,
            i64_from_f64(*d),
            i64_from_f64(*src),
            usize_from_f64(*ie),
        );
        let t_in = ent.get_mut(&k).and_then(Vec::pop).ok_or_else(|| {
            anyhow!(
                "{label}: a {ctrl} row of coin {coin}, ie {ie} has no fill left in the fills file"
            )
        })?;
        by_coin
            .entry(sym_of(ff, coin)?.clone())
            .or_default()
            .push((t_in, i64_from_f64(*t_out)));
        n += 1;
    }
    if n != ff.rows.len() {
        bail!(
            "{label}: {n} {ctrl} rows for {} fills (the cell must keep every fill)",
            ff.rows.len()
        );
    }
    Ok(Part {
        label: label.to_string(),
        by_coin,
    })
}

/// Load one part of the runs file.
pub fn load_part(spec: &RunSpec, ctrl: &str) -> Result<Part> {
    let ff = read_fills(Path::new(&spec.fills))?;
    if spec.dir == "-" {
        return part_from_exits(&spec.label, &ff);
    }
    let dir = Path::new(&spec.dir);
    let names: Vec<String> = fs::read_to_string(dir.join("cells.txt"))
        .with_context(|| format!("read {}/cells.txt", spec.dir))?
        .lines()
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect();
    let rows = read_f64(&dir.join("rows.f64"), 13)?;
    part_from_walk(&spec.label, &ff, &names, &rows, ctrl)
}

/// One coin with a capital: the most open positions of each part and the maximum over the parts.
#[derive(Clone, Debug)]
pub struct CoinCap {
    pub sym: String,
    pub per_part: Vec<usize>,
    pub max_open: usize,
}

impl CoinCap {
    /// The coin's one capital, $.
    pub fn capital(&self) -> f64 {
        POS * f64_from_usize(self.max_open)
    }
}

#[derive(Clone, Debug)]
pub struct Capitals {
    pub labels: Vec<String>,
    /// the coins with a capital, by symbol
    pub coins: Vec<CoinCap>,
    /// the coins with no open position in any part (seen in a part or named in the universe), by symbol
    pub none: Vec<String>,
}

/// The one capital per coin over the parts; `universe` = coins that have windows (named in the count of the coins without a capital even when no part holds a fill of them).
pub fn capitals(parts: &[Part], universe: &[String]) -> Capitals {
    let syms: BTreeSet<&String> = parts
        .iter()
        .flat_map(|p| p.by_coin.keys())
        .chain(universe.iter())
        .collect();
    let mut coins = Vec::new();
    let mut none = Vec::new();
    for s in syms {
        let per_part: Vec<usize> = parts
            .iter()
            .map(|p| p.by_coin.get(s).map_or(0, |v| max_open(v)))
            .collect();
        let m = per_part.iter().copied().max().unwrap_or(0);
        if m == 0 {
            none.push(s.clone());
        } else {
            coins.push(CoinCap {
                sym: s.clone(),
                per_part,
                max_open: m,
            });
        }
    }
    Capitals {
        labels: parts.iter().map(|p| p.label.clone()).collect(),
        coins,
        none,
    }
}

/// `coin,capital,max_open,<one column per part>`: the capital in $ with one decimal (the format of `r7-capitals.csv`).
pub fn capitals_csv(c: &Capitals) -> String {
    let mut s = String::from("coin,capital,max_open");
    for l in &c.labels {
        s.push(',');
        s.push_str(l);
    }
    s.push('\n');
    for x in &c.coins {
        let _ = write!(s, "{},{:.1},{}", x.sym, x.capital(), x.max_open);
        for n in &x.per_part {
            let _ = write!(s, ",{n}");
        }
        s.push('\n');
    }
    s
}

/// The symbols of a windows file (`coin sym D wend src dfl`, tab separated, no header; a `#` line and a header line with `sym` in field 2 are skipped); a file of one field per line is a plain list.
pub fn read_universe(path: &Path) -> Result<Vec<String>> {
    let text = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let mut out = BTreeSet::new();
    for ln in text.lines() {
        if ln.is_empty() || ln.starts_with('#') {
            continue;
        }
        let mut f = ln.split('\t');
        let first = f.next().unwrap_or_default();
        let sym = f.next().unwrap_or(first);
        if sym != "sym" && sym != "coin" {
            out.insert(sym.to_string());
        }
    }
    Ok(out.into_iter().collect())
}

/// The comparison of the rule with a stored capitals csv (`coin,capital,cap_src`).
#[derive(Clone, Debug, Default)]
pub struct Against {
    pub same: usize,
    pub rule_higher: usize,
    pub rule_lower: usize,
    pub only_rule: usize,
    pub only_stored: usize,
    /// per part: the coins in both lists whose open count × 500 $ is the stored capital
    pub part_equal: Vec<(String, usize)>,
}

/// The stored capitals: coin -> number of positions (capital / 500 $, a capital that is not a multiple of 500 $ is an error).
pub fn read_stored(path: &Path) -> Result<BTreeMap<String, usize>> {
    let text = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let mut out = BTreeMap::new();
    for (i, ln) in text.lines().enumerate() {
        if ln.is_empty() || (i == 0 && ln.starts_with("coin,")) {
            continue;
        }
        let mut f = ln.split(',');
        let (Some(sym), Some(cap)) = (f.next(), f.next()) else {
            bail!("{}: line {} has no capital", path.display(), i + 1);
        };
        let cap: f64 = cap
            .parse()
            .with_context(|| format!("{}: capital {cap:?}", path.display()))?;
        let k = (cap / POS).round();
        if (cap / POS - k).abs() > 1e-9 || k < 0.0 {
            bail!(
                "{}: capital {cap} of {sym} is not a multiple of {POS} $",
                path.display()
            );
        }
        out.insert(sym.to_string(), usize_from_f64(k));
    }
    Ok(out)
}

/// `coin,rule_capital,stored_capital,status,rule_max_open,stored_open,max_at,<part columns>`; status = same | rule_higher | rule_lower | only_rule | only_stored. `max_at` = the parts that hold the maximum.
pub fn against(c: &Capitals, stored: &BTreeMap<String, usize>) -> (String, Against) {
    let mut a = Against {
        part_equal: c.labels.iter().map(|l| (l.clone(), 0)).collect(),
        ..Against::default()
    };
    let mut s =
        String::from("coin,rule_capital,stored_capital,status,rule_max_open,stored_open,max_at");
    for l in &c.labels {
        s.push(',');
        s.push_str(l);
    }
    s.push('\n');
    let rule: BTreeMap<&String, &CoinCap> = c.coins.iter().map(|x| (&x.sym, x)).collect();
    let names: BTreeSet<&String> = rule.keys().copied().chain(stored.keys()).collect();
    for n in names {
        let (r, b) = (rule.get(n), stored.get(n));
        let status = match (r, b) {
            (Some(x), Some(y)) => match x.max_open.cmp(y) {
                std::cmp::Ordering::Equal => {
                    a.same += 1;
                    "same"
                }
                std::cmp::Ordering::Greater => {
                    a.rule_higher += 1;
                    "rule_higher"
                }
                std::cmp::Ordering::Less => {
                    a.rule_lower += 1;
                    "rule_lower"
                }
            },
            (Some(_), None) => {
                a.only_rule += 1;
                "only_rule"
            }
            (None, _) => {
                a.only_stored += 1;
                "only_stored"
            }
        };
        let cap = |k: Option<usize>| {
            k.map_or(String::from("-"), |k| {
                format!("{:.1}", POS * f64_from_usize(k))
            })
        };
        let cnt = |k: Option<usize>| k.map_or(String::from("-"), |k| k.to_string());
        let max_at: Vec<&str> = r
            .map(|x| {
                c.labels
                    .iter()
                    .zip(&x.per_part)
                    .filter(|(_, n)| **n == x.max_open)
                    .map(|(l, _)| l.as_str())
                    .collect()
            })
            .unwrap_or_default();
        let _ = write!(
            s,
            "{n},{},{},{status},{},{},{}",
            cap(r.map(|x| x.max_open)),
            cap(b.copied()),
            cnt(r.map(|x| x.max_open)),
            cnt(b.copied()),
            if max_at.is_empty() {
                "-".to_string()
            } else {
                max_at.join("|")
            }
        );
        for (i, pe) in a.part_equal.iter_mut().enumerate() {
            let k = r.and_then(|x| x.per_part.get(i)).copied();
            let _ = write!(s, ",{}", cnt(k));
            if k.is_some() && k == b.copied() {
                pe.1 += 1;
            }
        }
        s.push('\n');
    }
    (s, a)
}

/// The whole command: load the parts, write `capitals.csv`, `no-capital.txt` (and `against.csv` with a stored csv) to `out_dir`, print one JSON line per stage.
pub fn run(
    runs_file: &Path,
    out_dir: &Path,
    ctrl: &str,
    windows: Option<&Path>,
    stored: Option<&Path>,
) -> Result<()> {
    let t0 = Instant::now();
    let specs = read_runs(runs_file)?;
    if specs.is_empty() {
        bail!("no runs in {}", runs_file.display());
    }
    let mut parts = Vec::new();
    for sp in &specs {
        parts.push(load_part(sp, ctrl)?);
    }
    let universe = match windows {
        Some(p) => read_universe(p)?,
        None => Vec::new(),
    };
    let c = capitals(&parts, &universe);
    fs::create_dir_all(out_dir)?;
    fs::write(out_dir.join("capitals.csv"), capitals_csv(&c))?;
    let mut none = c.none.join("\n");
    if !none.is_empty() {
        none.push('\n');
    }
    fs::write(out_dir.join("no-capital.txt"), none)?;
    let fills: usize = parts
        .iter()
        .map(|p| p.by_coin.values().map(Vec::len).sum::<usize>())
        .sum();
    println!(
        "{{\"stage\":\"capital\",\"parts\":{},\"fills\":{fills},\"coins_with_capital\":{},\"coins_no_capital\":{},\"universe\":{}}}",
        parts.len(),
        c.coins.len(),
        c.none.len(),
        universe.len()
    );
    if let Some(p) = stored {
        let (csv, a) = against(&c, &read_stored(p)?);
        fs::write(out_dir.join("against.csv"), csv)?;
        let pe: Vec<String> = a
            .part_equal
            .iter()
            .map(|(l, n)| format!("\"{l}\":{n}"))
            .collect();
        println!(
            "{{\"stage\":\"against\",\"same\":{},\"rule_higher\":{},\"rule_lower\":{},\"only_rule\":{},\"only_stored\":{},\"part_equal\":{{{}}}}}",
            a.same,
            a.rule_higher,
            a.rule_lower,
            a.only_rule,
            a.only_stored,
            pe.join(",")
        );
    }
    println!(
        "{{\"stage\":\"capital-wall\",\"wall_s\":{:.3}}}",
        t0.elapsed().as_secs_f64()
    );
    Ok(())
}
