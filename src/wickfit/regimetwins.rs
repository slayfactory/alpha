//! TK-1125 trend filter, spec v8 E8b (the fourth reading's rule): the twins of the v5 cells — `alpha-wickfit twins`.
//!
//! Owner: «Нужно посчитать минутное, 5 минутное, 15 минутное, 30 минутное тоже» · «Добавь 2 фильтра по калману тоже виесте с этим» · «как накидаешь пусть критик посмотрит на то как выглядит спека и на новые все штуки проверит».
//! Per month: the v6 gate's `<part>/fills-<cell>.tsv` and the registered v5 run's `<part>/fills-<cell>.tsv`; per part the SAME base fill set in both runs (else the run stops); the refused set of a cell = the part's fills minus the kept rows
//! (key = `sym` + `t_in`, a multiset); the unit of the Jaccard = the refused set pooled over the 8 parts of the month (the key of a fill is (part label, `sym`, `t_in`)); pairs = every v6 cell against every v5 cell of its family at ANY `W`.
//! Output `twins-<month>.csv`. The rule «twin of v5 <cell>» (`J >= 0.8` in EITHER month, an empty set is never a twin, the pair of the largest `J`) is [`twin_of`]; `regimechoice` applies it.

use super::io::{read_fills, Fills};
use super::regime::{grid, grid_v6, parse_cells, Cell, Kind, CONSTS};
use crate::wickwalk::num::f64_from_usize;
use anyhow::{anyhow, bail, Context, Result};
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

type Key = (String, String);

/// The v5 concepts a v6 cell of this kind is compared with (spec § 5 (e), the family map).
pub fn family(kind: Kind) -> &'static [Kind] {
    match kind {
        Kind::C1 | Kind::C2 | Kind::K1 | Kind::K2 => &[Kind::C1, Kind::C2, Kind::C4],
        Kind::C3 => &[Kind::C3],
        Kind::C4 => &[Kind::C4],
        Kind::C8 | Kind::C8q => &[Kind::C8, Kind::C8q, Kind::C7, Kind::C7c],
        _ => &[],
    }
}

/// The fills of a part: the distinct keys (`sym`, `t_in`), their counts, the count per coin.
pub struct Base {
    ix: HashMap<Key, usize>,
    cnt: Vec<usize>,
    n: usize,
    by_sym: HashMap<String, usize>,
}

fn keys_of(f: &Fills) -> Result<Vec<Key>> {
    let (is, it) = (f.col("sym")?, f.col("t_in")?);
    f.rows
        .iter()
        .map(|r| match (r.get(is), r.get(it)) {
            (Some(a), Some(b)) => Ok((a.clone(), b.clone())),
            _ => Err(anyhow!("fills row too short")),
        })
        .collect()
}

impl Base {
    pub fn of(f: &Fills) -> Result<Base> {
        let mut ix: HashMap<Key, usize> = HashMap::new();
        let mut cnt: Vec<usize> = Vec::new();
        let mut by_sym: HashMap<String, usize> = HashMap::new();
        let keys = keys_of(f)?;
        for k in &keys {
            *by_sym.entry(k.0.clone()).or_insert(0) += 1;
            let n = cnt.len();
            let i = *ix.entry(k.clone()).or_insert(n);
            if i == n {
                cnt.push(0);
            }
            if let Some(c) = cnt.get_mut(i) {
                *c += 1;
            }
        }
        Ok(Base {
            ix,
            cnt,
            n: keys.len(),
            by_sym,
        })
    }

    /// The number of fills of the part.
    pub fn len(&self) -> usize {
        self.n
    }

    pub fn is_empty(&self) -> bool {
        self.n == 0
    }

    /// The same multiset of keys.
    pub fn same_as(&self, o: &Base) -> bool {
        self.n == o.n
            && self.ix.len() == o.ix.len()
            && self.ix.iter().all(|(k, &i)| {
                o.ix.get(k)
                    .is_some_and(|&j| self.cnt.get(i) == o.cnt.get(j))
            })
    }

    /// The kept counts per distinct key of a filtered fills file; the file must be a sub-multiset of the base.
    pub fn kept(&self, path: &Path) -> Result<Vec<usize>> {
        let mut out = vec![0usize; self.cnt.len()];
        for k in keys_of(&read_fills(path)?)? {
            let i = *self.ix.get(&k).ok_or_else(|| {
                anyhow!(
                    "{}: kept row {k:?} is not a fill of the base (the two runs do not share one base)",
                    path.display()
                )
            })?;
            if let Some(c) = out.get_mut(i) {
                *c += 1;
                if *c > self.cnt.get(i).copied().unwrap_or(0) {
                    bail!(
                        "{}: row {k:?} kept more often than the base holds it",
                        path.display()
                    );
                }
            }
        }
        Ok(out)
    }
}

/// The pooled counts of a pair: refused in A (the v6 cell), in B (the v5 cell), in both, in either.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub a: usize,
    pub b: usize,
    pub both: usize,
    pub union: usize,
}

impl Counts {
    pub fn add(&mut self, o: Counts) {
        self.a += o.a;
        self.b += o.b;
        self.both += o.both;
        self.union += o.union;
    }

    /// `|A ∩ B| / |A ∪ B|`; `NaN` when both sets are empty.
    pub fn jaccard(&self) -> f64 {
        if self.union == 0 {
            f64::NAN
        } else {
            f64_from_usize(self.both) / f64_from_usize(self.union)
        }
    }

    /// Either refused set is empty (pooled): never a twin.
    pub fn empty(&self) -> bool {
        self.a == 0 || self.b == 0
    }
}

/// The counts of one pair in one part: `n` fills, the kept counts of the two cells.
pub fn pair_counts(n: usize, ka: &[usize], kb: &[usize]) -> Counts {
    let (sa, sb): (usize, usize) = (ka.iter().sum(), kb.iter().sum());
    let inter: usize = ka.iter().zip(kb).map(|(x, y)| *x.min(y)).sum();
    Counts {
        a: n.saturating_sub(sa),
        b: n.saturating_sub(sb),
        both: (n + inter).saturating_sub(sa + sb),
        union: n.saturating_sub(inter),
    }
}

/// One line of `twins-<month>.csv`.
#[derive(Clone, Debug)]
pub struct TwinRow {
    pub v6: String,
    pub v5: String,
    pub counts: Counts,
}

fn f6(x: f64) -> String {
    if x.is_finite() {
        format!("{x:.6}")
    } else {
        String::from("NaN")
    }
}

/// `twins-<month>.csv` text.
pub fn rows_csv(rows: &[TwinRow]) -> String {
    let mut s = String::from("v6_cell,v5_cell,refused_v6,refused_v5,both,union,jaccard,empty\n");
    for r in rows {
        let _ = writeln!(
            s,
            "{},{},{},{},{},{},{},{}",
            r.v6,
            r.v5,
            r.counts.a,
            r.counts.b,
            r.counts.both,
            r.counts.union,
            f6(r.counts.jaccard()),
            r.counts.empty()
        );
    }
    s
}

/// Read a `twins-<month>.csv` back.
pub fn read_twins(path: &Path) -> Result<Vec<TwinRow>> {
    let text = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let mut out = Vec::new();
    for (n, l) in text.lines().enumerate().skip(1) {
        let f: Vec<&str> = l.split(',').collect();
        let [v6, v5, a, b, both, union, _j, _e] = f.as_slice() else {
            bail!("{}: line {}: need 8 fields", path.display(), n + 1);
        };
        let pu = |x: &str| {
            x.parse::<usize>()
                .with_context(|| format!("{}: line {}: {x:?}", path.display(), n + 1))
        };
        out.push(TwinRow {
            v6: (*v6).to_string(),
            v5: (*v5).to_string(),
            counts: Counts {
                a: pu(a)?,
                b: pu(b)?,
                both: pu(both)?,
                union: pu(union)?,
            },
        });
    }
    Ok(out)
}

/// The rule of spec § 7 step 4: a v6 cell is a twin of the v5 cell of the largest `J` when `J >= 0.8` in EITHER month; a pair with an empty refused set is never a twin; ties by v5 cell name.
pub fn twin_of(months: &[&[TwinRow]]) -> BTreeMap<String, (String, f64)> {
    let mut best: BTreeMap<String, (String, f64)> = BTreeMap::new();
    for rows in months {
        for r in *rows {
            let j = r.counts.jaccard();
            if r.counts.empty() || j.is_nan() || j < CONSTS.twin_jaccard {
                continue;
            }
            let better = best.get(&r.v6).is_none_or(|(n, bj)| match j.total_cmp(bj) {
                std::cmp::Ordering::Greater => true,
                std::cmp::Ordering::Equal => r.v5 < *n,
                std::cmp::Ordering::Less => false,
            });
            if better {
                best.insert(r.v6.clone(), (r.v5.clone(), j));
            }
        }
    }
    best
}

/// What to run.
pub struct Opts {
    /// `(label, fills file)` of the v6 gate's parts of ONE month (the files the gate read)
    pub parts: Vec<(String, PathBuf)>,
    /// `(label, fills file)` of the v5 run's source, optional; without it the v5 base is checked through the v5 gate files
    pub parts5: Vec<(String, PathBuf)>,
    /// the v6 gate output of the month (`<part>/fills-<cell>.tsv`)
    pub v6: PathBuf,
    /// the registered v5 gate output of the month (`regime-A` or `regime-B`)
    pub v5: PathBuf,
    pub out: PathBuf,
    /// the month label of the output file (`A` / `B`)
    pub month: String,
}

#[derive(Debug, Default)]
pub struct Summary {
    pub v6_cells: usize,
    pub pairs: usize,
    pub twins: usize,
    pub empty: usize,
}

fn cells_of(dir: &Path, default: fn() -> Vec<Cell>) -> Result<Vec<Cell>> {
    let f = dir.join("cells.tsv");
    if f.exists() {
        let t = fs::read_to_string(&f).with_context(|| format!("read {}", f.display()))?;
        return parse_cells(&t).map_err(|e| anyhow!("{}: {e}", f.display()));
    }
    Ok(default())
}

/// The fills per coin of a `gate-<cell>.csv` (`coin,sym,fills,...`).
fn gate_syms(path: &Path) -> Result<HashMap<String, usize>> {
    let t = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let mut ls = t.lines();
    let head: Vec<&str> = ls.next().unwrap_or("").split(',').collect();
    let (Some(is), Some(inf)) = (
        head.iter().position(|h| *h == "sym"),
        head.iter().position(|h| *h == "fills"),
    ) else {
        bail!("{}: no sym / fills columns", path.display());
    };
    let mut m = HashMap::new();
    for l in ls {
        let f: Vec<&str> = l.split(',').collect();
        if let (Some(s), Some(n)) = (f.get(is), f.get(inf)) {
            *m.entry((*s).to_string()).or_insert(0usize) += n.parse::<usize>().unwrap_or(0);
        }
    }
    Ok(m)
}

fn fills_path(dir: &Path, label: &str, cell: &str) -> PathBuf {
    dir.join(label).join(format!("fills-{cell}.tsv"))
}

/// The base of the v5 run is the base of the v6 run: from the v5 source file when given, else the v5 gate file's fills per coin.
fn check_base(o: &Opts, label: &str, base: &Base, first5: &str) -> Result<()> {
    if let Some((_, src5)) = o.parts5.iter().find(|(l, _)| l == label) {
        if !Base::of(&read_fills(src5)?)?.same_as(base) {
            bail!(
                "part {label}: the v5 source fills ({}) are not the v6 base",
                src5.display()
            );
        }
        return Ok(());
    }
    let g5 = o.v5.join(label).join(format!("gate-{first5}.csv"));
    let m = gate_syms(&g5)?;
    if m != base.by_sym {
        bail!(
            "part {label}: the fills per coin of {} differ from the v6 base ({} coins, {} fills): the two runs do not share one base",
            g5.display(),
            m.len(),
            base.len()
        );
    }
    Ok(())
}

pub fn run(o: &Opts) -> Result<Summary> {
    let cells6 = cells_of(&o.v6, grid_v6)?;
    let cells5 = cells_of(&o.v5, grid)?;
    let first5 = cells5
        .first()
        .map(|c| c.name.clone())
        .ok_or_else(|| anyhow!("no v5 cells"))?;
    let pairs: Vec<(usize, usize)> = cells6
        .iter()
        .enumerate()
        .flat_map(|(i, c6)| {
            cells5
                .iter()
                .enumerate()
                .filter(|(_, c5)| family(c6.kind).contains(&c5.kind))
                .map(move |(j, _)| (i, j))
        })
        .collect();
    let mut acc: HashMap<(usize, usize), Counts> = HashMap::new();
    for (label, src) in &o.parts {
        let base = Base::of(&read_fills(src)?)?;
        check_base(o, label, &base, &first5)?;
        let k6: Vec<Vec<usize>> = cells6
            .iter()
            .map(|c| base.kept(&fills_path(&o.v6, label, &c.name)))
            .collect::<Result<_>>()?;
        let k5: Vec<Vec<usize>> = cells5
            .iter()
            .map(|c| base.kept(&fills_path(&o.v5, label, &c.name)))
            .collect::<Result<_>>()?;
        for &(i, j) in &pairs {
            if let (Some(a), Some(b)) = (k6.get(i), k5.get(j)) {
                acc.entry((i, j))
                    .or_default()
                    .add(pair_counts(base.len(), a, b));
            }
        }
    }
    let rows: Vec<TwinRow> = pairs
        .iter()
        .filter_map(|&(i, j)| {
            Some(TwinRow {
                v6: cells6.get(i)?.name.clone(),
                v5: cells5.get(j)?.name.clone(),
                counts: acc.get(&(i, j)).copied().unwrap_or_default(),
            })
        })
        .collect();
    fs::create_dir_all(&o.out)?;
    fs::write(
        o.out.join(format!("twins-{}.csv", o.month)),
        rows_csv(&rows),
    )?;
    let of = twin_of(&[&rows]);
    Ok(Summary {
        v6_cells: cells6.len(),
        pairs: rows.len(),
        twins: of.len(),
        empty: rows.iter().filter(|r| r.counts.empty()).count(),
    })
}

/// `LABEL=FILLS.tsv`.
pub fn parse_part(s: &str) -> Result<(String, PathBuf)> {
    s.split_once('=')
        .map(|(l, f)| (l.to_string(), PathBuf::from(f)))
        .ok_or_else(|| anyhow!("--part {s:?}: LABEL=FILLS.tsv"))
}
