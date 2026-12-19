//! TK-1125 «flat with spikes» (`kb/task/TK-1125/flat-spikes/SPEC.md` v2, decision В-346): the lot-level reading of the per-fill gate verdicts on the stored one-position lots — `alpha-wickfit fsrun`. Rule В-339: computing code is Rust.
//!
//! Owner: «я вроде говорил что если идёт ровно и даёт пики это наше». The thesis: on the flagged lots more size (or keeping the position) earns more money than on the others; the test is the share of the money against the share of the lots, per month.
//!
//! Inputs per month (ONE part of it): the base fills file the gate read (row order), the stored `ctrl-live` lots of the one-position walk (`sym`, `t_in`, `level`, `ep`, `usd`), the gate output (`cells.tsv` and `<part>/verdict-<cell>.txt`: one `K` kept
//! (known), `R` refused, `U` unknown per base row). A lot is *flagged* when its verdict is `K` in the cell, *unknown* when `U`, *refused* when `R`. In `ctrl-live` every lot has its own exit at the live centre, so the `$` of a lot does not depend on the
//! other lots (the stored equality of the one-position run, 0.00 $ on 902 coin-parts): the sum over any lot set is exact, no walk is needed for the z (critic A3).
//!
//! Statistics (spec § 5): the sum `S_F` of the flagged lots against the sums of random `n_F`-subsets of (a) all lots (R1 over lots), (b) the lots kept by each of the cell's two halves (the nested controls of critic F2); the z is the exact finite-population
//! one (`E = n mean`, `Var = n s^2 (N - n) / (N - 1)`), the Monte-Carlo p is a check of its normality. The reading rule of [`read_cell`] is fixed before the run; the labels are directions, never a closure.

use super::io::read_fills;
use super::regime::{centre_window, parse_cells, Cell, Kind, CONSTS};
use super::regime_run::file_sha256;
use crate::wickwalk::num::{f64_from_usize, i64_from_f64};
use anyhow::{anyhow, bail, Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

/// `(sym, t_in, level)`: several rungs can fill at one print, so the level (10 significant digits) is part of the key.
pub type Key = (String, i64, String);

/// A cell with fewer flagged lots than this in a part has no readable z (a convention; the thin cut-off of the spec is per choice, 100, and every cell of the count is under it).
pub const MIN_LOTS: usize = 10;
/// The one-sided level of the best-of-N bar.
const ALPHA: f64 = 0.05;
/// The Jaccard of two flagged sets from which two cells are named twins.
const TWIN_J: f64 = 0.8;

pub fn key_of(sym: &str, t_in: &str, level: &str) -> Result<Key> {
    let t = t_in
        .parse::<f64>()
        .with_context(|| format!("t_in {t_in:?}"))?;
    let l = level
        .parse::<f64>()
        .with_context(|| format!("level {level:?}"))?;
    Ok((sym.to_string(), i64_from_f64(t), format!("{l:.9e}")))
}

/// The keys of the base fills file, in its row order.
pub fn read_base_keys(path: &Path) -> Result<Vec<Key>> {
    let f = read_fills(path)?;
    let (is, it, il) = (f.col("sym")?, f.col("t_in")?, f.col("level")?);
    f.rows
        .iter()
        .map(|r| {
            let g = |k: usize| r.get(k).map_or("", String::as_str);
            key_of(g(is), g(it), g(il))
        })
        .collect()
}

/// The stored lots: key, position (`ep`) and net `$` after fees, in the file's order.
pub struct Lots {
    pub keys: Vec<Key>,
    pub ep: Vec<i64>,
    pub usd: Vec<f64>,
}

fn tsv_rows(path: &Path) -> Result<(Vec<String>, Vec<Vec<String>>)> {
    let text = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let head: Vec<String> = lines
        .next()
        .ok_or_else(|| anyhow!("{}: empty", path.display()))?
        .split('\t')
        .map(str::to_string)
        .collect();
    let rows = lines
        .filter(|l| !l.is_empty())
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect();
    Ok((head, rows))
}

fn col(head: &[String], name: &str, path: &Path) -> Result<usize> {
    head.iter()
        .position(|c| c == name)
        .ok_or_else(|| anyhow!("{}: no column {name}", path.display()))
}

fn cell_of<'a>(r: &'a [String], k: usize, path: &Path) -> Result<&'a str> {
    r.get(k)
        .map(String::as_str)
        .ok_or_else(|| anyhow!("{}: a row is too short", path.display()))
}

pub fn read_lots(path: &Path) -> Result<Lots> {
    let (head, rows) = tsv_rows(path)?;
    let (is, it, il, ie, iu) = (
        col(&head, "sym", path)?,
        col(&head, "t_in", path)?,
        col(&head, "level", path)?,
        col(&head, "ep", path)?,
        col(&head, "usd", path)?,
    );
    let mut out = Lots {
        keys: Vec::new(),
        ep: Vec::new(),
        usd: Vec::new(),
    };
    for r in &rows {
        out.keys.push(key_of(
            cell_of(r, is, path)?,
            cell_of(r, it, path)?,
            cell_of(r, il, path)?,
        )?);
        out.ep.push(
            cell_of(r, ie, path)?
                .parse::<i64>()
                .with_context(|| format!("{}: ep", path.display()))?,
        );
        out.usd.push(
            cell_of(r, iu, path)?
                .parse::<f64>()
                .with_context(|| format!("{}: usd", path.display()))?,
        );
    }
    Ok(out)
}

/// The episodes of the one-position walk: `(ep, n_fills, usd)`.
pub fn read_episodes(path: &Path) -> Result<Vec<(i64, usize, f64)>> {
    let (head, rows) = tsv_rows(path)?;
    let (ie, inf, iu) = (
        col(&head, "ep", path)?,
        col(&head, "n_fills", path)?,
        col(&head, "usd", path)?,
    );
    rows.iter()
        .map(|r| {
            Ok((
                cell_of(r, ie, path)?.parse::<i64>()?,
                cell_of(r, inf, path)?.parse::<usize>()?,
                cell_of(r, iu, path)?.parse::<f64>()?,
            ))
        })
        .collect()
}

/// The stop conditions of the join and the map base row -> lot: the key sets are equal and unique in both files.
pub fn join(base: &[Key], lots: &Lots) -> Result<Vec<usize>> {
    let mut ix: HashMap<&Key, usize> = HashMap::with_capacity(lots.keys.len());
    for (i, k) in lots.keys.iter().enumerate() {
        if ix.insert(k, i).is_some() {
            bail!("STOP: duplicate (sym, t_in, level) in the stored lots: {k:?}");
        }
    }
    if base.len() != lots.keys.len() {
        bail!(
            "STOP: base fills {} != stored lots {}",
            base.len(),
            lots.keys.len()
        );
    }
    let mut seen = vec![false; lots.keys.len()];
    let mut order = Vec::with_capacity(base.len());
    for k in base {
        let i = *ix
            .get(k)
            .ok_or_else(|| anyhow!("STOP: a base fill is not in the stored lots: {k:?}"))?;
        if std::mem::replace(
            seen.get_mut(i)
                .ok_or_else(|| anyhow!("STOP: lot index out of range"))?,
            true,
        ) {
            bail!("STOP: duplicate (sym, t_in, level) in the base fills: {k:?}");
        }
        order.push(i);
    }
    Ok(order)
}

/// The verdict byte of every LOT (in the lots' order) from a `verdict-<cell>.txt` (one char per base row).
pub fn lot_verdicts(order: &[usize], txt: &str) -> Result<Vec<u8>> {
    let v = txt.trim_end_matches('\n').as_bytes();
    if v.len() != order.len() {
        bail!("verdict file: {} chars, {} base rows", v.len(), order.len());
    }
    let mut out = vec![b'?'; order.len()];
    for (&b, &i) in v.iter().zip(order) {
        if !matches!(b, b'K' | b'R' | b'U') {
            bail!("verdict file: char {:?}", char::from(b));
        }
        *out.get_mut(i)
            .ok_or_else(|| anyhow!("lot index out of range"))? = b;
    }
    Ok(out)
}

// ---- statistics ----

/// The population of a random draw: size, mean and variance (divisor `N`) of the `$` of its lots.
#[derive(Clone, Copy, Debug)]
pub struct Pool {
    pub n: usize,
    pub mean: f64,
    pub var: f64,
}

pub fn pool(u: &[f64]) -> Pool {
    let n = u.len();
    let nf = f64_from_usize(n.max(1));
    let mean = u.iter().sum::<f64>() / nf;
    let var = u.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / nf;
    Pool { n, mean, var }
}

/// The z of a sum `sum` of `n_f` lots against the sums of random `n_f`-subsets of the pool (sampling without replacement); `NaN` unless `0 < n_f < N`.
pub fn z_sum(sum: f64, n_f: usize, p: &Pool) -> f64 {
    if n_f == 0 || n_f >= p.n || p.n < 2 {
        return f64::NAN;
    }
    let (nf, n) = (f64_from_usize(n_f), f64_from_usize(p.n));
    let sd = (nf * p.var * (n - nf) / (n - 1.0)).sqrt();
    if sd > 0.0 {
        (sum - nf * p.mean) / sd
    } else {
        f64::NAN
    }
}

fn erf(x: f64) -> f64 {
    // Abramowitz and Stegun 7.1.26, |error| <= 1.5e-7
    let t = 1.0 / (1.0 + 0.327_591_1 * x.abs());
    let poly = ((((1.061_405_429 * t - 1.453_152_027) * t + 1.421_413_741) * t - 0.284_496_736)
        * t
        + 0.254_829_592)
        * t;
    let y = 1.0 - poly * (-x * x).exp();
    if x < 0.0 {
        -y
    } else {
        y
    }
}

pub fn norm_cdf(x: f64) -> f64 {
    0.5 * (1.0 + erf(x / std::f64::consts::SQRT_2))
}

/// The inverse of [`norm_cdf`] by bisection.
pub fn norm_inv(p: f64) -> f64 {
    let (mut lo, mut hi) = (-10.0f64, 10.0f64);
    for _ in 0..80 {
        let mid = 0.5 * (lo + hi);
        if norm_cdf(mid) < p {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

/// The best-of-`t` bar: the z that one of `t` independent one-sided tests exceeds with probability 5 % under the null (`t = 8` -> about 2.49, `t = 3` -> about 2.12).
pub fn bar(t: usize) -> f64 {
    norm_inv((1.0 - ALPHA).powf(1.0 / f64_from_usize(t.max(1))))
}

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        // xorshift64*
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn below(&mut self, n: usize) -> usize {
        let m = u64::try_from(n).unwrap_or(1).max(1);
        usize::try_from(self.next() % m).unwrap_or(0)
    }
}

fn fnv(s: &str) -> u64 {
    s.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// The one-sided Monte-Carlo p of a sum against `draws` random `n_f`-subsets of `u` (partial Fisher-Yates, seeded); `NaN` for an empty set.
pub fn mc_p(u: &[f64], n_f: usize, sum: f64, draws: usize, seed: u64) -> f64 {
    let n = u.len();
    if n_f == 0 || n_f > n || draws == 0 {
        return f64::NAN;
    }
    let mut idx: Vec<usize> = (0..n).collect();
    let mut rng = Rng(seed | 1);
    let mut ge = 0usize;
    let tol = 1e-9 * sum.abs().max(1.0);
    for _ in 0..draws {
        let mut s = 0.0f64;
        for k in 0..n_f {
            let j = k + rng.below(n - k);
            idx.swap(k, j);
            s += idx.get(k).and_then(|&i| u.get(i)).copied().unwrap_or(0.0);
        }
        ge += usize::from(s >= sum - tol);
    }
    (1.0 + f64_from_usize(ge)) / (1.0 + f64_from_usize(draws))
}

// ---- the rows ----

/// A nested control: the cell's own half, the flagged sum against random `n_F`-subsets of its pool. The pool is the lots the half keeps (`K`) where the OTHER conjunct is known (`K` or `R` in the other half): a lot whose other
/// conjunct is unknown (the source-fail coins: spikes unknown, centre read) can never be flagged, so it is not a draw of the conditional null «does the second condition add inside the first» (critic N1).
#[derive(Clone, Debug, Default)]
pub struct Half {
    pub name: String,
    /// the size of the pool
    pub n: usize,
    /// every lot the half keeps (the pool before the other conjunct is required to be known)
    pub k: usize,
    pub usd: f64,
    pub z: f64,
    pub p: f64,
}

/// The numbers of one cell in one month part.
#[derive(Clone, Debug, Default)]
pub struct Row {
    pub cell: String,
    pub role: &'static str,
    pub n_lots: usize,
    pub n_f: usize,
    pub n_u: usize,
    pub n_r: usize,
    pub usd_all: f64,
    pub usd_f: f64,
    pub usd_u: f64,
    pub usd_r: f64,
    pub pct_lots: f64,
    pub pct_usd: f64,
    pub ratio: f64,
    pub z: f64,
    pub p: f64,
    pub h1: Half,
    pub h2: Half,
    pub size_up_usd: f64,
    pub size_up_pct: f64,
    pub keep_walked_usd: f64,
    pub keep_walked_pct: f64,
    pub keep_flagged_usd: f64,
    pub keep_flagged_pct: f64,
    pub coins_f: usize,
    pub coins_pos: usize,
    pub coins_neg: usize,
    pub top_coin: String,
    pub top_usd: f64,
    pub loo1: f64,
    pub loo3: f64,
    pub src_fail_f: usize,
    pub losers_f_n: usize,
    pub losers_f_usd: f64,
    pub max_j: f64,
    pub max_j_cell: String,
    pub twins: String,
}

/// The two halves a flag cell must beat, by the names of the grid: the centre / price flat only, and the spikes only (critic F2).
pub fn halves_of(c: &Cell) -> Option<(String, String)> {
    let spikes = |kind: Kind| Cell::new(kind, c.w, 0, 0, c.s).name;
    match c.kind {
        Kind::Fs1 => Some((
            Cell::new(Kind::K1, centre_window(c.w), c.q1, 0, 0).name,
            spikes(Kind::Spx),
        )),
        Kind::Fs2 => Some((
            Cell::new(Kind::K1, centre_window(c.w), c.q1, 0, 0).name,
            spikes(Kind::Sp),
        )),
        Kind::Fs3 => Some((Cell::new(Kind::C7, c.w, c.q1, 0, 0).name, spikes(Kind::Spx))),
        _ => None,
    }
}

fn role_of(c: &Cell) -> &'static str {
    match c.kind {
        Kind::Fs1 | Kind::Fs2 | Kind::Fs3 => "flag",
        Kind::Spx | Kind::Sp | Kind::K1 | Kind::C7 => "half",
        _ => "seen",
    }
}

fn pct(x: f64, of: f64) -> f64 {
    if of.abs() > 0.0 {
        100.0 * x / of
    } else {
        f64::NAN
    }
}

fn jaccard(a: &[u8], b: &[u8]) -> f64 {
    let (mut i, mut u) = (0usize, 0usize);
    for (&x, &y) in a.iter().zip(b) {
        i += usize::from(x == b'K' && y == b'K');
        u += usize::from(x == b'K' || y == b'K');
    }
    if u == 0 {
        f64::NAN
    } else {
        f64_from_usize(i) / f64_from_usize(u)
    }
}

/// What one month part gives for every cell of the gate.
pub struct MonthIn {
    pub label: String,
    pub part: String,
    pub base: PathBuf,
    pub lots: PathBuf,
    pub episodes: Option<PathBuf>,
    pub gate: PathBuf,
}

pub struct Opts {
    /// exactly the months `A` and `B` (the pick is made on `B`, read on `A`)
    pub months: Vec<MonthIn>,
    pub out: PathBuf,
    /// the size multiple of the size-up (`m = 2`: a flagged lot opens at twice the size)
    pub m: f64,
    pub draws: usize,
    /// the coins of `source-fail.txt` (tagged in the coin counts only)
    pub source_fail: BTreeSet<String>,
}

/// The facts of a month part that do not depend on a cell: the lots, the net `$`, the one-fill losers (positions with one lot and a negative `$`).
#[derive(Clone, Copy, Debug, Default)]
pub struct MonthTot {
    pub lots: usize,
    pub positions: usize,
    pub usd: f64,
    pub losers_n: usize,
    pub losers_usd: f64,
}

/// The rows of one month: every cell of the gate's `cells.tsv`.
pub fn month_rows(o: &Opts, mi: &MonthIn) -> Result<(Vec<Row>, MonthTot)> {
    // the base fills file given here must be the file the gate read (critic N2): the verdict chars map to its rows by order, so a copy in another order would shift them silently
    let sha_path = mi.gate.join(&mi.part).join("fills.sha256");
    let want = fs::read_to_string(&sha_path)
        .with_context(|| format!("read {} (run the gate again)", sha_path.display()))?;
    let have = file_sha256(&mi.base)?;
    if want.trim() != have {
        bail!(
            "STOP: the base fills file {} has sha256 {have}; the gate read {}",
            mi.base.display(),
            want.trim()
        );
    }
    let base = read_base_keys(&mi.base)?;
    let lots = read_lots(&mi.lots)?;
    let order = join(&base, &lots)?;
    let n = lots.usd.len();
    let usd_all: f64 = lots.usd.iter().sum();
    // the episodes: the lots of a position sum to its `$` (5e-3)
    let mut by_ep: BTreeMap<i64, (usize, f64)> = BTreeMap::new();
    for (&e, &u) in lots.ep.iter().zip(&lots.usd) {
        let x = by_ep.entry(e).or_insert((0, 0.0));
        x.0 += 1;
        x.1 += u;
    }
    if let Some(p) = &mi.episodes {
        let eps = read_episodes(p)?;
        if eps.len() != by_ep.len() {
            bail!(
                "STOP: {} episodes, {} positions in the lots",
                eps.len(),
                by_ep.len()
            );
        }
        for (e, nf, u) in eps {
            match by_ep.get(&e) {
                Some(&(c, s)) if c == nf && (s - u).abs() <= 5e-3 => {}
                other => bail!("STOP: position {e}: episode n {nf} $ {u:.4}, lots {other:?}"),
            }
        }
    }
    let cells_path = mi.gate.join("cells.tsv");
    let cells = parse_cells(
        &fs::read_to_string(&cells_path)
            .with_context(|| format!("read {}", cells_path.display()))?,
    )
    .map_err(|e| anyhow!(e))?;
    let mut verd: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for c in &cells {
        let p = mi
            .gate
            .join(&mi.part)
            .join(format!("verdict-{}.txt", c.name));
        let txt = fs::read_to_string(&p).with_context(|| format!("read {}", p.display()))?;
        verd.insert(c.name.clone(), lot_verdicts(&order, &txt)?);
    }
    let pool_all = pool(&lots.usd);
    let sym_of = |i: usize| lots.keys.get(i).map_or("", |k| k.0.as_str());
    // the one-fill losers: positions with one lot and a negative `$`
    let loser_lot: Vec<bool> = lots
        .ep
        .iter()
        .zip(&lots.usd)
        .map(|(e, &u)| u < 0.0 && by_ep.get(e).is_some_and(|x| x.0 == 1))
        .collect();
    let mut rows = Vec::new();
    for c in &cells {
        let Some(v) = verd.get(&c.name) else {
            continue;
        };
        let at = |b: u8| -> Vec<usize> {
            v.iter()
                .enumerate()
                .filter(|(_, &x)| x == b)
                .map(|(i, _)| i)
                .collect()
        };
        let (f, u, r) = (at(b'K'), at(b'U'), at(b'R'));
        let sum = |ix: &[usize]| -> f64 { ix.iter().filter_map(|&i| lots.usd.get(i)).sum::<f64>() };
        let (usd_f, usd_u, usd_r) = (sum(&f), sum(&u), sum(&r));
        let seed = CONSTS.choice_seed ^ fnv(&c.name);
        let mut row = Row {
            cell: c.name.clone(),
            role: role_of(c),
            n_lots: n,
            n_f: f.len(),
            n_u: u.len(),
            n_r: r.len(),
            usd_all,
            usd_f,
            usd_u,
            usd_r,
            pct_lots: pct(f64_from_usize(f.len()), f64_from_usize(n)),
            pct_usd: pct(usd_f, usd_all),
            z: z_sum(usd_f, f.len(), &pool_all),
            p: mc_p(&lots.usd, f.len(), usd_f, o.draws, seed),
            size_up_usd: (o.m - 1.0) * usd_f,
            size_up_pct: pct((o.m - 1.0) * usd_f, usd_all),
            keep_walked_usd: -usd_r,
            keep_walked_pct: pct(-usd_r, usd_all),
            keep_flagged_usd: usd_f - usd_all,
            keep_flagged_pct: pct(usd_f - usd_all, usd_all),
            ..Row::default()
        };
        row.ratio = if row.pct_lots > 0.0 {
            row.pct_usd / row.pct_lots
        } else {
            f64::NAN
        };
        // the coins of the flagged lots
        let mut by_coin: BTreeMap<&str, f64> = BTreeMap::new();
        for &i in &f {
            *by_coin.entry(sym_of(i)).or_insert(0.0) += lots.usd.get(i).copied().unwrap_or(0.0);
        }
        row.coins_f = by_coin.len();
        row.coins_pos = by_coin.values().filter(|&&x| x > 0.0).count();
        row.coins_neg = by_coin.values().filter(|&&x| x < 0.0).count();
        row.src_fail_f = f
            .iter()
            .filter(|&&i| o.source_fail.contains(sym_of(i)))
            .count();
        let mut top: Vec<(&str, f64)> = by_coin.into_iter().collect();
        top.sort_by(|a, b| b.1.total_cmp(&a.1));
        if let Some(&(name, x)) = top.first() {
            row.top_coin = name.to_string();
            row.top_usd = x;
        }
        row.loo1 = usd_f - top.iter().take(1).map(|x| x.1).sum::<f64>();
        row.loo3 = usd_f - top.iter().take(3).map(|x| x.1).sum::<f64>();
        let lf: Vec<usize> = f
            .iter()
            .copied()
            .filter(|&i| loser_lot.get(i).copied().unwrap_or(false))
            .collect();
        row.losers_f_n = lf.len();
        row.losers_f_usd = sum(&lf);
        // the nested controls of a flag cell
        if let Some((n1, n2)) = halves_of(c) {
            let half_v = |name: &str| {
                verd.get(name).ok_or_else(|| {
                    anyhow!(
                        "cell {} needs the half {name}, which is not in the gate",
                        c.name
                    )
                })
            };
            let (v1, v2) = (half_v(&n1)?, half_v(&n2)?);
            for (slot, name, hv, other) in [(&mut row.h1, n1, v1, v2), (&mut row.h2, n2, v2, v1)] {
                if f.iter().any(|&i| hv.get(i).copied() != Some(b'K')) {
                    bail!(
                        "STOP: a flagged lot of {} is not kept by its half {name}",
                        c.name
                    );
                }
                // the pool: the lots this half keeps where the other conjunct is known (critic N1)
                let (mut hu, mut k_all) = (Vec::new(), 0usize);
                for ((&x, &y), &u) in hv.iter().zip(other).zip(&lots.usd) {
                    if x == b'K' {
                        k_all += 1;
                        if y != b'U' {
                            hu.push(u);
                        }
                    }
                }
                let hp = pool(&hu);
                *slot = Half {
                    name: name.clone(),
                    n: hu.len(),
                    k: k_all,
                    usd: hu.iter().sum(),
                    z: z_sum(usd_f, f.len(), &hp),
                    p: mc_p(&hu, f.len(), usd_f, o.draws, seed ^ fnv(&name)),
                };
            }
        }
        // the twins: the Jaccard of the flagged sets against every other cell of the gate
        if row.role == "flag" {
            let mut best = (f64::NAN, String::new());
            let mut tw: Vec<String> = Vec::new();
            for d in &cells {
                if d.name == c.name {
                    continue;
                }
                let Some(w) = verd.get(&d.name) else {
                    continue;
                };
                let j = jaccard(v, w);
                if j.is_finite() && (!best.0.is_finite() || j > best.0) {
                    best = (j, d.name.clone());
                }
                if j >= TWIN_J {
                    tw.push(d.name.clone());
                }
            }
            row.max_j = best.0;
            row.max_j_cell = best.1;
            row.twins = tw.join("|");
        }
        rows.push(row);
    }
    let tot = MonthTot {
        lots: n,
        positions: by_ep.len(),
        usd: usd_all,
        losers_n: loser_lot.iter().filter(|&&x| x).count(),
        losers_usd: lots
            .usd
            .iter()
            .zip(&loser_lot)
            .filter(|(_, &l)| l)
            .map(|(&u, _)| u)
            .sum(),
    };
    Ok((rows, tot))
}

fn f2(x: f64) -> String {
    if x.is_finite() {
        format!("{x:.2}")
    } else {
        "nan".to_string()
    }
}

fn f3(x: f64) -> String {
    if x.is_finite() {
        format!("{x:.3}")
    } else {
        "nan".to_string()
    }
}

pub const HEAD: &str = "month,cell,role,lots,flagged,unknown,refused,pct_lots,usd_flagged,pct_usd,ratio,z,p_mc,half1,half1_pool,half1_kept,half1_usd,half1_z,half1_p,half2,half2_pool,half2_kept,half2_usd,half2_z,half2_p,sizeup_usd,sizeup_pct,keep_walked_usd,keep_walked_pct,keep_flagged_usd,keep_flagged_pct,coins,coins_pos,coins_neg,top_coin,top_coin_usd,loo1_usd,loo3_usd,source_fail_flagged,losers_flagged,losers_flagged_usd,max_j,max_j_cell,twins\n";

pub fn csv_line(month: &str, r: &Row) -> String {
    let h = |x: &Half| {
        format!(
            "{},{},{},{},{},{}",
            x.name,
            x.n,
            x.k,
            f2(x.usd),
            f3(x.z),
            f3(x.p)
        )
    };
    let fields: Vec<String> = vec![
        month.to_string(),
        r.cell.clone(),
        r.role.to_string(),
        r.n_lots.to_string(),
        r.n_f.to_string(),
        r.n_u.to_string(),
        r.n_r.to_string(),
        f2(r.pct_lots),
        f2(r.usd_f),
        f2(r.pct_usd),
        f3(r.ratio),
        f3(r.z),
        f3(r.p),
        h(&r.h1),
        h(&r.h2),
        f2(r.size_up_usd),
        f2(r.size_up_pct),
        f2(r.keep_walked_usd),
        f2(r.keep_walked_pct),
        f2(r.keep_flagged_usd),
        f2(r.keep_flagged_pct),
        r.coins_f.to_string(),
        r.coins_pos.to_string(),
        r.coins_neg.to_string(),
        r.top_coin.clone(),
        f2(r.top_usd),
        f2(r.loo1),
        f2(r.loo3),
        r.src_fail_f.to_string(),
        r.losers_f_n.to_string(),
        f2(r.losers_f_usd),
        f3(r.max_j),
        r.max_j_cell.clone(),
        r.twins.clone(),
    ];
    let mut line = fields.join(",");
    line.push('\n');
    line
}

// ---- the reading rule (fixed before the run; spec v3 § 5.4, critic R1 – R4) ----

/// The label of one flag cell in one month: `unreadable` (fewer than [`MIN_LOTS`] flagged lots); `above` (the flagged $ is positive; its z against all lots AND against both halves is at the best-of-`T` bar; and the Monte-Carlo p of
/// all three is at the tail of that bar, `1 - Phi(bar)`: critic R3); `sign-up` (positive $ and the $ share beats the lot share, under the bar: this is a SIGN, about half of the cells under the null, a descriptive direction only,
/// critic R1); `down` (otherwise). The flag `one coin`: the flagged $ without the top coin is not positive (critic R4: it is printed, and a `sign-up one-coin` counts as `down` in the thesis column).
pub fn read_cell(r: &Row, bar_z: f64) -> (&'static str, bool) {
    if r.n_f < MIN_LOTS {
        return ("unreadable", false);
    }
    let one_coin = r.loo1 <= 0.0;
    let nested = r.h1.z >= bar_z && r.h2.z >= bar_z;
    let p_bar = 1.0 - norm_cdf(bar_z);
    let mc_ok = r.p <= p_bar && r.h1.p <= p_bar && r.h2.p <= p_bar;
    if r.usd_f > 0.0 && r.z >= bar_z && nested && mc_ok {
        ("above", one_coin)
    } else if r.usd_f > 0.0 && r.ratio > 1.0 {
        ("sign-up", one_coin)
    } else {
        ("down", false)
    }
}

fn concept(c: &str) -> &str {
    c.split('-').next().unwrap_or(c)
}

/// What of a cell was already seen on this part before the registration (critic R2); the labels of these rows are not confirmatory.
pub fn seen_of(cell: &str) -> &'static str {
    match concept(cell) {
        "fs1" => "seen-subset-of-count-FC",
        "fs2" => "seen-count-FC",
        "fs3" => "seen-count-PF-s1",
        _ => "-",
    }
}

/// `EK4 / EK2 open` on every FS1 / FS2 result (spec § 6: the stored centre is the base's; chunked equals continuous); FS3 does not read the centre.
pub fn ek_of(cell: &str) -> &'static str {
    match concept(cell) {
        "fs1" | "fs2" => "EK4/EK2-open",
        _ => "-",
    }
}

/// The labels of the flag cells of both months, the pick of each concept on month B and its reading on month A (spec § 5.5), as `labels.csv`.
pub fn labels_csv(a: &[Row], b: &[Row]) -> String {
    let flags = |rows: &[Row]| rows.iter().filter(|r| r.role == "flag").count();
    let t = flags(a).max(flags(b)).max(1);
    let bar_t = bar(t);
    let bar3 = bar(3);
    let mut s = format!(
        "# best-of-{t} bar {bar_t:.3}; best-of-3 bar {bar3:.3}; readable = at least {MIN_LOTS} flagged lots\n# `above` = the thesis is supported on this part; `sign-up` is a sign (about half of the cell-months under the null), descriptive only; rows marked seen-* were seen before the registration and are not confirmatory\ncell,A_label,A_flags,B_label,B_flags,thesis_both_months,seen_before_registration,ek\n"
    );
    let (mut n_above, mut n_sign, mut n_all) = (0usize, 0usize, 0usize);
    for ra in a.iter().filter(|r| r.role == "flag") {
        let Some(rb) = b.iter().find(|r| r.cell == ra.cell) else {
            continue;
        };
        let ((la, oa), (lb, ob)) = (read_cell(ra, bar_t), read_cell(rb, bar_t));
        // the thesis column: `above` counts; a `sign-up` counts unless it rests on one coin (critic R4)
        let supports = |l: &str, one: bool| l == "above" || (l == "sign-up" && !one);
        let thesis = if la == "above" && lb == "above" {
            "above in both months"
        } else if supports(la, oa) && supports(lb, ob) {
            "sign-up in both months (descriptive)"
        } else if la == "unreadable" || lb == "unreadable" {
            "unreadable"
        } else if supports(la, oa) || supports(lb, ob) {
            "split"
        } else {
            "no lift in either month"
        };
        n_all += 1;
        n_above += usize::from(la == "above" && lb == "above");
        n_sign += usize::from(supports(la, oa) && supports(lb, ob));
        let tag = |one: bool| if one { "one-coin" } else { "-" };
        let _ = writeln!(
            s,
            "{},{la},{},{lb},{},{thesis},{},{}",
            ra.cell,
            tag(oa),
            tag(ob),
            seen_of(&ra.cell),
            ek_of(&ra.cell)
        );
    }
    let null_sign = f64_from_usize(n_all) / 4.0;
    let _ = writeln!(
        s,
        "# cells with a sign-up (not one-coin) in both months: {n_sign} of {n_all}; under the null about {null_sign:.1} of {n_all} (model: P(sign-up) about 0.5 a cell-month, the cells are correlated, so the count has a wide spread); cells `above` in both months: {n_above} of {n_all}; under the null the chance that any cell is `above` in one month is at most {ALPHA}"
    );
    s.push_str("# picks: the cell of each concept with the largest z on month B (readable), read on month A at the best-of-3 bar; a pick of a seen-* concept is not blind\nconcept,pick,B_z,A_label,A_z,A_ratio,seen_before_registration,ek\n");
    for k in ["fs1", "fs2", "fs3"] {
        let pick = b
            .iter()
            .filter(|r| {
                r.role == "flag" && concept(&r.cell) == k && r.n_f >= MIN_LOTS && r.z.is_finite()
            })
            .max_by(|x, y| x.z.total_cmp(&y.z));
        let Some(pb) = pick else {
            let _ = writeln!(
                s,
                "{k},none,nan,unreadable,nan,nan,{},{}",
                seen_of(k),
                ek_of(k)
            );
            continue;
        };
        match a.iter().find(|r| r.cell == pb.cell) {
            Some(pa) => {
                let (la, _) = read_cell(pa, bar3);
                let _ = writeln!(
                    s,
                    "{k},{},{},{la},{},{},{},{}",
                    pb.cell,
                    f3(pb.z),
                    f3(pa.z),
                    f3(pa.ratio),
                    seen_of(&pb.cell),
                    ek_of(&pb.cell)
                );
            }
            None => {
                let _ = writeln!(
                    s,
                    "{k},{},{},unreadable,nan,nan,{},{}",
                    pb.cell,
                    f3(pb.z),
                    seen_of(&pb.cell),
                    ek_of(&pb.cell)
                );
            }
        }
    }
    s
}

pub struct Summary {
    pub rows: BTreeMap<String, Vec<Row>>,
    pub totals: BTreeMap<String, MonthTot>,
    pub wall_s: f64,
}

/// The run: both months, the cell CSV per month and `labels.csv`.
pub fn run(o: &Opts) -> Result<Summary> {
    let t0 = Instant::now();
    if o.months.len() != 2
        || o.months.first().map(|m| m.label.as_str()) != Some("A")
        || o.months.get(1).map(|m| m.label.as_str()) != Some("B")
    {
        bail!("fsrun: give the months A and B, in this order");
    }
    fs::create_dir_all(&o.out)?;
    let mut rows = BTreeMap::new();
    let mut tot = BTreeMap::new();
    for mi in &o.months {
        let (r, mt) = month_rows(o, mi)?;
        let mut csv = String::from(HEAD);
        for x in &r {
            csv.push_str(&csv_line(&mi.label, x));
        }
        fs::write(o.out.join(format!("cells-{}.csv", mi.label)), csv)?;
        rows.insert(mi.label.clone(), r);
        tot.insert(mi.label.clone(), mt);
    }
    let empty: Vec<Row> = Vec::new();
    let labels = labels_csv(
        rows.get("A").unwrap_or(&empty),
        rows.get("B").unwrap_or(&empty),
    );
    fs::write(o.out.join("labels.csv"), labels)?;
    let mut txt = String::new();
    for (m, t) in &tot {
        let _ = writeln!(
            txt,
            "{m}: lots {}, positions {}, net {:.2} $, one-fill losers {} at {:.2} $",
            t.lots, t.positions, t.usd, t.losers_n, t.losers_usd
        );
    }
    fs::write(o.out.join("month-totals.txt"), txt)?;
    Ok(Summary {
        rows,
        totals: tot,
        wall_s: t0.elapsed().as_secs_f64(),
    })
}
