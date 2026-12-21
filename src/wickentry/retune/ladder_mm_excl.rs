//! TK-1125 run M-MACD, the realized row without given coins (owner: «по лин самая большая прибыль и один из самых больших убытков. ни то ни это невозможно достичь на такой марже там просто нет такого объёма» ·
//! «ake такая же хуйня какой там объём то вообще»; the turbo-critic's FIX 3, `docs/research/reviews/tk1125-turbo-critic-2026-12-21-run-m-macd.md` § 3; В-339: every number is computed here).
//!
//! `alpha-wickentry retune ladder-mm-excl --dir <root> --pick <mm-cost-pick.tsv> --coins LYNUSDT,AKEUSDT --phases 0,250,500,750 --out <dir>` reads, for every row of the pick file (combo, X, tag, host, chunk, id), the closed
//! positions of `<root>/M<chunk>-p<phase>/out/positions.tsv` (cell, coin, t_close_ms, lots, usd) and rebuilds from them the REALIZED curve of `risk.rs`: `Er(k) = D0 + R(k)`, `R(k)` = the nets booked up to and including the second
//! `k` (the close second, `t_close_ms` div 1000), once with every coin (`all`) and once without the given coins (`ex`). Per (row, phase): net $, return in % of `D0`, the realized max drawdown in $ (`max(peak - Er)`) and in % of the
//! running peak (`risk.rs` `dd_real_pct`), the realized new-high days (UTC days with a second `Er(k) > peak(k - 1)`, `peak(-1) = D0`), and per given coin its net $, its positions and the most lots in one of them. The open marks
//! are not in `positions.tsv`: every number here is REALIZED, never the marked curve of the main reading. Equality: the `all` return and drawdown % against `ret_real_pct` / `dd_real_pct` of the same pass's `risk.tsv`.

use super::combos_tables::{id_of, parse_f, read_risk, read_tsv, sc};
use crate::wickwalk::num::f64_from_usize;
use anyhow::{anyhow, Context, Result};
use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

/// The account of `risk.rs` (10 000 $, fixed lots, no compounding).
pub const D0_USD: f64 = 10_000.0;
const DAY_S: i64 = 86_400;

/// What `retune ladder-mm-excl` reads.
pub struct ExclArgs {
    pub dir: PathBuf,
    pub pick: PathBuf,
    pub coins: Vec<String>,
    pub phases: Vec<i64>,
    pub d0: f64,
    pub out: PathBuf,
}

/// One closed position: close time, coin, lots, net $.
#[derive(Clone, Debug)]
pub struct Pos {
    pub t_ms: i64,
    pub coin: String,
    pub lots: u32,
    pub usd: f64,
}

/// The realized curve of one set of positions.
#[derive(Clone, Copy, Debug, Default)]
pub struct Curve {
    pub net: f64,
    pub ret_pct: f64,
    pub dd_usd: f64,
    pub dd_pct: f64,
    pub hi_days: u32,
    pub n: usize,
}

impl Curve {
    /// net $ / realized max drawdown $ (NaN without a drawdown)
    #[must_use]
    pub fn ratio(&self) -> f64 {
        if self.dd_usd > 0.0 {
            self.net / self.dd_usd
        } else {
            f64::NAN
        }
    }
}

/// The realized curve `Er = D0 + R` of the positions (any order; sorted here by close time), booked per close second as `risk.rs` books them.
#[must_use]
pub fn curve(pos: &[&Pos], d0: f64) -> Curve {
    let mut v: Vec<(i64, f64)> = pos
        .iter()
        .map(|p| (p.t_ms.div_euclid(1000), p.usd))
        .collect();
    v.sort_by_key(|x| x.0);
    let mut c = Curve {
        n: v.len(),
        ..Curve::default()
    };
    let (mut r, mut peak, mut hi_day) = (0.0f64, d0, i64::MIN);
    let mut i = 0;
    while let Some(&(sec, _)) = v.get(i) {
        while let Some(&(s, u)) = v.get(i) {
            if s != sec {
                break;
            }
            r += u;
            i += 1;
        }
        let er = d0 + r;
        if er > peak {
            peak = er;
            let day = sec.div_euclid(DAY_S);
            if day != hi_day {
                hi_day = day;
                c.hi_days += 1;
            }
        }
        if peak > 0.0 {
            c.dd_pct = c.dd_pct.max(100.0 * (peak - er) / peak);
        }
        c.dd_usd = c.dd_usd.max(peak - er);
    }
    c.net = r;
    c.ret_pct = 100.0 * r / d0;
    c
}

/// One given coin in one (row, phase): net $, positions, the most lots in one position.
#[derive(Clone, Copy, Debug, Default)]
pub struct CoinStat {
    pub net: f64,
    pub n: usize,
    pub max_lots: u32,
}

/// One (row, phase): both curves, the given coins, and the pass's own realized numbers (`risk.tsv`).
#[derive(Clone, Debug)]
pub struct PhaseRow {
    pub phase: i64,
    pub all: Curve,
    pub ex: Curve,
    pub coins: Vec<CoinStat>,
    pub risk_ret_real: f64,
    pub risk_dd_real: f64,
}

/// Both curves and the given coins' numbers of one cell's positions.
#[must_use]
pub fn split(pos: &[Pos], coins: &[String], d0: f64) -> (Curve, Curve, Vec<CoinStat>) {
    let all: Vec<&Pos> = pos.iter().collect();
    let ex: Vec<&Pos> = pos.iter().filter(|p| !coins.contains(&p.coin)).collect();
    let cs = coins
        .iter()
        .map(|c| {
            let mine: Vec<&Pos> = pos.iter().filter(|p| &p.coin == c).collect();
            CoinStat {
                net: mine.iter().map(|p| p.usd).sum(),
                n: mine.len(),
                max_lots: mine.iter().map(|p| p.lots).max().unwrap_or(0),
            }
        })
        .collect();
    (curve(&all, d0), curve(&ex, d0), cs)
}

/// The positions of the given cells in one `positions.tsv`, by cell id (streamed: the file is ~70 MB).
pub fn read_positions(p: &Path, ids: &HashSet<u32>) -> Result<HashMap<u32, Vec<Pos>>> {
    let f = std::fs::File::open(p).with_context(|| format!("open {}", p.display()))?;
    let mut lines = BufReader::new(f).lines();
    let head: Vec<String> = lines
        .next()
        .ok_or_else(|| anyhow!("{} is empty", p.display()))??
        .split('\t')
        .map(str::to_string)
        .collect();
    let ix = |n: &str| {
        head.iter()
            .position(|c| c == n)
            .ok_or_else(|| anyhow!("{}: no column {n}", p.display()))
    };
    let (i_cell, i_coin, i_t, i_lots, i_usd) = (
        ix("cell")?,
        ix("coin")?,
        ix("t_close_ms")?,
        ix("lots")?,
        ix("usd")?,
    );
    let mut out: HashMap<u32, Vec<Pos>> = HashMap::new();
    for l in lines {
        let l = l?;
        if l.is_empty() {
            continue;
        }
        let f: Vec<&str> = l.split('\t').collect();
        let g = |i: usize| f.get(i).copied().unwrap_or("");
        let Ok(cell) = g(i_cell).parse::<u32>() else {
            continue;
        };
        if !ids.contains(&cell) {
            continue;
        }
        out.entry(cell).or_default().push(Pos {
            t_ms: g(i_t)
                .parse()
                .with_context(|| format!("{}: t_close_ms {}", p.display(), g(i_t)))?,
            coin: g(i_coin).to_string(),
            lots: g(i_lots).parse().unwrap_or(0),
            usd: parse_f(g(i_usd)),
        });
    }
    Ok(out)
}

/// One row of the pick file with its phases.
#[derive(Clone, Debug)]
pub struct ExclRow {
    pub combo: String,
    pub x: String,
    pub tag: String,
    pub host: String,
    pub chunk: String,
    pub id: u32,
    pub phases: Vec<PhaseRow>,
}

/// Every pick row at every phase (`M<chunk>-p<phase>` passes read once each).
pub fn read_excl(a: &ExclArgs) -> Result<Vec<ExclRow>> {
    let (ph, picks) = read_tsv(&a.pick)?;
    let ix = |n: &str| {
        ph.iter()
            .position(|c| c == n)
            .ok_or_else(|| anyhow!("pick: no column {n}"))
    };
    let (ic, ixx, it, ih, ik, ii) = (
        ix("combo")?,
        ix("X")?,
        ix("tag")?,
        ix("host")?,
        ix("chunk")?,
        ix("id")?,
    );
    let mut rows: Vec<ExclRow> = picks
        .iter()
        .map(|r| {
            let g = |i: usize| r.get(i).cloned().unwrap_or_default();
            ExclRow {
                combo: g(ic),
                x: g(ixx),
                tag: g(it),
                host: g(ih),
                chunk: g(ik),
                id: id_of(parse_f(&g(ii))),
                phases: Vec::new(),
            }
        })
        .collect();
    let mut chunks: Vec<String> = rows.iter().map(|r| r.chunk.clone()).collect();
    chunks.sort();
    chunks.dedup();
    for ch in &chunks {
        let ids: HashSet<u32> = rows
            .iter()
            .filter(|r| &r.chunk == ch)
            .map(|r| r.id)
            .collect();
        for &p in &a.phases {
            let d = a.dir.join(format!("M{ch}-p{p}/out"));
            let pos = read_positions(&d.join("positions.tsv"), &ids)?;
            let risk = read_risk(&d.join("risk.tsv"))?;
            for r in rows.iter_mut().filter(|r| &r.chunk == ch) {
                let mine = pos.get(&r.id).map_or(&[][..], Vec::as_slice);
                let (all, ex, coins) = split(mine, &a.coins, a.d0);
                let rec = risk.get(&r.id);
                r.phases.push(PhaseRow {
                    phase: p,
                    all,
                    ex,
                    coins,
                    risk_ret_real: rec.map_or(f64::NAN, |x| sc(x, "ret_real_pct")),
                    risk_dd_real: rec.map_or(f64::NAN, |x| sc(x, "dd_real_pct")),
                });
            }
        }
    }
    Ok(rows)
}

fn med(v: &[f64]) -> f64 {
    super::volcut::median(
        &v.iter()
            .copied()
            .filter(|x| !x.is_nan())
            .collect::<Vec<f64>>(),
    )
}

fn fx(x: f64, d: usize) -> String {
    if x.is_nan() {
        "n/a".to_string()
    } else {
        format!("{x:.d$}")
    }
}

/// The medians over the phases of one row: `[net, ret %, dd $, dd %, net / dd, new-high days]` of a curve picked by `f`.
#[must_use]
pub fn row_medians(r: &ExclRow, f: fn(&PhaseRow) -> Curve) -> [f64; 6] {
    let c: Vec<Curve> = r.phases.iter().map(f).collect();
    let m = |g: fn(&Curve) -> f64| med(&c.iter().map(g).collect::<Vec<f64>>());
    [
        m(|x| x.net),
        m(|x| x.ret_pct),
        m(|x| x.dd_usd),
        m(|x| x.dd_pct),
        m(Curve::ratio),
        m(|x| f64::from(x.hi_days)),
    ]
}

/// The `all` curve against `risk.tsv` over every (row, phase): the largest |difference| of the return % and of the drawdown %, the (row, phase) read, and those whose drawdown % is equal within 0.001 points (a position
/// whose lots close at different seconds, e.g. a stop on some of them, is booked here at its last close, in the engine lot by lot: the drawdown here can only be smaller).
#[must_use]
pub fn equality(rows: &[ExclRow]) -> (f64, f64, usize, usize) {
    let (mut dr, mut dd, mut n, mut eq) = (0.0f64, 0.0f64, 0usize, 0usize);
    for p in rows.iter().flat_map(|r| r.phases.iter()) {
        let d = (p.all.dd_pct - p.risk_dd_real).abs();
        dr = dr.max((p.all.ret_pct - p.risk_ret_real).abs());
        dd = dd.max(d);
        n += 1;
        eq += usize::from(d < 1e-3);
    }
    (dr, dd, n, eq)
}

/// The paired gap of a row to `q` (R2): the median over the phases both read of the per-phase net difference, for the curve picked by `f`.
#[must_use]
pub fn paired_gap(r: &ExclRow, q: &ExclRow, f: fn(&PhaseRow) -> Curve) -> f64 {
    let d: Vec<f64> = r
        .phases
        .iter()
        .filter_map(|p| {
            q.phases
                .iter()
                .find(|x| x.phase == p.phase)
                .map(|x| f(p).net - f(x).net)
        })
        .collect();
    med(&d)
}

/// `mm-excl.tsv`: one line per (row, phase, set).
#[must_use]
pub fn excl_tsv(rows: &[ExclRow], coins: &[String]) -> String {
    let mut s = String::from("combo\tX\ttag\thost\tchunk\tid\tphase\tset\tpositions\tnet_usd\tret_pct\tdd_usd\tdd_pct\tnet_over_dd\thi_days\trisk_ret_real_pct\trisk_dd_real_pct");
    for c in coins {
        let _ = write!(s, "\t{c}_net_usd\t{c}_positions\t{c}_max_lots");
    }
    s.push('\n');
    for r in rows {
        for p in &r.phases {
            for (set, c) in [("all", &p.all), ("ex", &p.ex)] {
                let _ = write!(
                    s,
                    "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{set}\t{}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{}\t{}\t{}\t{}",
                    r.combo,
                    r.x,
                    r.tag,
                    r.host,
                    r.chunk,
                    r.id,
                    p.phase,
                    c.n,
                    c.net,
                    c.ret_pct,
                    c.dd_usd,
                    c.dd_pct,
                    fx(c.ratio(), 4),
                    c.hi_days,
                    fx(p.risk_ret_real, 4),
                    fx(p.risk_dd_real, 4)
                );
                for k in &p.coins {
                    let _ = write!(s, "\t{:.4}\t{}\t{}", k.net, k.n, k.max_lots);
                }
                s.push('\n');
            }
        }
    }
    s
}

/// `mm-excl.md`: the label row (medians over the phases), the gap to R2 with and without the coins, the coins by phase, the equality.
#[must_use]
pub fn excl_md(rows: &[ExclRow], coins: &[String], phases: &[i64]) -> String {
    let names = coins.join(" + ");
    let mut s = String::new();
    let _ = writeln!(s, "# TK-1125 run M-MACD: the REALIZED row without {names} (`retune ladder-mm-excl`, medians over the phases {phases:?})\n");
    let _ = writeln!(
        s,
        "Realized curve `Er = D0 + R` (`D0` 10 000 $, the nets booked at the close second), from `positions.tsv`; NOT the marked curve of the main reading (the open marks are not in `positions.tsv`). `all` = every coin, `ex` = without {names}.\n"
    );
    let (dr, dd, n, eq) = equality(rows);
    let _ = writeln!(
        s,
        "Equality of `all` with the pass's `risk.tsv` (`ret_real_pct`, `dd_real_pct`), {n} (row, phase): largest |difference| {dr:.6} / {dd:.6} percentage points; drawdown equal within 0.001 in {eq} of {n} (the others: a position whose lots close at different seconds is booked here at its last close, so its drawdown here is smaller than the engine's).\n"
    );
    let _ = writeln!(
        s,
        "| combo | row | net $ all / ex | return % all / ex | realized max DD $ all / ex | realized max DD % all / ex | net / DD all / ex | new-high days all / ex | {} |",
        coins.iter().map(|c| format!("{c} net $ / most lots in a position")).collect::<Vec<String>>().join(" | ")
    );
    let _ = writeln!(
        s,
        "|---|---|---|---|---|---|---|---|{}",
        "---|".repeat(coins.len())
    );
    for r in rows {
        let (a, e) = (row_medians(r, |p| p.all), row_medians(r, |p| p.ex));
        let _ = write!(
            s,
            "| {} X {} | {} {} | {} / {} | {} / {} | {} / {} | {} / {} | {} / {} | {} / {} |",
            r.combo,
            r.x,
            r.tag,
            r.host,
            fx(a[0], 0),
            fx(e[0], 0),
            fx(a[1], 1),
            fx(e[1], 1),
            fx(a[2], 0),
            fx(e[2], 0),
            fx(a[3], 2),
            fx(e[3], 2),
            fx(a[4], 2),
            fx(e[4], 2),
            fx(a[5], 1),
            fx(e[5], 1)
        );
        for k in 0..coins.len() {
            let net = med(&r
                .phases
                .iter()
                .map(|p| p.coins.get(k).map_or(f64::NAN, |c| c.net))
                .collect::<Vec<f64>>());
            let ml = r
                .phases
                .iter()
                .filter_map(|p| p.coins.get(k))
                .map(|c| c.max_lots)
                .max()
                .unwrap_or(0);
            let _ = write!(s, " {} / {ml} |", fx(net, 0));
        }
        s.push('\n');
    }
    let _ = writeln!(
        s,
        "\n## The gap to R2 (median net $), with / without {names}\n"
    );
    let _ = writeln!(
        s,
        "| combo | row | gap $ all / ex (difference of the medians) | share carried by {names} | paired gap $ all / ex (median of the per-phase gaps) | share carried (paired) | DD $ fall without them |"
    );
    let _ = writeln!(s, "|---|---|---|---|---|---|---|");
    let mut combos: Vec<&str> = rows.iter().map(|r| r.combo.as_str()).collect();
    combos.dedup();
    for c in combos {
        let r2 = rows.iter().find(|r| r.combo == c && r.tag == "R2");
        for r in rows.iter().filter(|r| r.combo == c) {
            let (a, e) = (row_medians(r, |p| p.all), row_medians(r, |p| p.ex));
            let fall = if a[2] > 0.0 {
                100.0 * (a[2] - e[2]) / a[2]
            } else {
                f64::NAN
            };
            let (ga, ge, pa, pe) = r2.map_or((f64::NAN, f64::NAN, f64::NAN, f64::NAN), |q| {
                let (qa, qe) = (row_medians(q, |p| p.all), row_medians(q, |p| p.ex));
                (
                    a[0] - qa[0],
                    e[0] - qe[0],
                    paired_gap(r, q, |p| p.all),
                    paired_gap(r, q, |p| p.ex),
                )
            });
            let share = |g: f64, h: f64| {
                if r.tag != "R2" && g.abs() > 1e-9 {
                    100.0 * (g - h) / g
                } else {
                    f64::NAN
                }
            };
            let _ = writeln!(
                s,
                "| {c} | {} {} | {} / {} | {} % | {} / {} | {} % | {} % |",
                r.tag,
                r.host,
                fx(ga, 0),
                fx(ge, 0),
                fx(share(ga, ge), 1),
                fx(pa, 0),
                fx(pe, 0),
                fx(share(pa, pe), 1),
                fx(fall, 1)
            );
        }
    }
    let _ = writeln!(s, "\n## {names} by phase (net $ per phase {phases:?}; positions; most lots in one position)\n");
    let _ = writeln!(s, "| combo | row | {} |", coins.join(" | "));
    let _ = writeln!(s, "|---|---|{}", "---|".repeat(coins.len()));
    for r in rows {
        let _ = write!(s, "| {} X {} | {} {} |", r.combo, r.x, r.tag, r.host);
        for k in 0..coins.len() {
            let per: Vec<String> = r
                .phases
                .iter()
                .map(|p| {
                    p.coins
                        .get(k)
                        .map_or("n/a".to_string(), |c| format!("{:.0}", c.net))
                })
                .collect();
            let n: usize = r
                .phases
                .iter()
                .filter_map(|p| p.coins.get(k))
                .map(|c| c.n)
                .sum();
            let ml = r
                .phases
                .iter()
                .filter_map(|p| p.coins.get(k))
                .map(|c| c.max_lots)
                .max()
                .unwrap_or(0);
            let _ = write!(s, " {}; {n}; {ml} |", per.join(" / "));
        }
        s.push('\n');
    }
    s
}

/// `retune ladder-mm-excl`: writes `mm-excl.tsv` and `mm-excl.md`, returns the summary line.
pub fn cmd_excl(a: &ExclArgs) -> Result<String> {
    let rows = read_excl(a)?;
    std::fs::create_dir_all(&a.out)?;
    std::fs::write(a.out.join("mm-excl.tsv"), excl_tsv(&rows, &a.coins))?;
    std::fs::write(
        a.out.join("mm-excl.md"),
        excl_md(&rows, &a.coins, &a.phases),
    )?;
    let (dr, dd, n, eq) = equality(&rows);
    let pos: usize = rows
        .iter()
        .flat_map(|r| r.phases.iter())
        .map(|p| p.all.n)
        .sum();
    Ok(format!(
        "ladder-mm-excl: {} rows x {} phases, {pos} positions ({:.0} per row-phase), equality with risk.tsv over {n}: ret {dr:.6}, dd {dd:.6} pp, dd equal in {eq} -> {}",
        rows.len(),
        a.phases.len(),
        f64_from_usize(pos) / f64_from_usize(n.max(1)),
        a.out.display()
    ))
}

#[cfg(test)]
#[path = "ladder_mm_excl_tests.rs"]
mod tests;
