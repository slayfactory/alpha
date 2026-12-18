//! TK-1125 gap 7: the tables of the R2 grid at four phases, from the per-coin files of `gridrun` (`percoin-ph<P>.tsv`, `cells.tsv`), and the equality of phase +0 with the stored Python R2 per-coin tables.
//!
//! Denominators (named in every table): the DRAWDOWN % is the largest fall of the coin's series in $ over the coin's ONE capital (the E1 base's capital of the coin, `base-per-coin.csv`; a coin outside the base keeps the
//! widest own capital over the cells of the phase: the most positions open at one instant x 500 $), the largest over the coins; the MONEY % is over the CELL'S OWN capital (the sum over the coins the cell trades of their own capital) and, as
//! a second column, over the book's fixed capital (the sum of the E1 base's capital of its 56 coins, the same number for every cell). The R2 bar: the cell's ex-UAI money against the ex-UAI money of the same-phase
//! reference (the E1 base W10 / p15 / no gate), >= 90 % (`wick_r2_agg`: «ranked by the largest drawdown among the cells that keep >= 90 % of the ex-UAI money»).

use anyhow::{anyhow, bail, Context, Result};
use std::collections::HashMap;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

pub const UAI: &str = "UAIUSDT";
pub const POS_USD: f64 = 500.0;
/// a cell keeps the R2 bar when its ex-UAI money is at least this share of the same-phase reference's
pub const BAR: f64 = 90.0;
/// «the tail holds»: the largest drawdown (realised, one capital) at most this many % at a phase (the thesis of R2: «about 17-21 %»)
pub const TAIL_PCT: f64 = 21.0;

#[derive(Clone, Debug)]
struct CellInfo {
    name: String,
    kind: String,
}

#[derive(Clone, Debug)]
struct CoinRow {
    cell: usize,
    coin: String,
    trades: u32,
    max_open: u32,
    net_usd: f64,
    dd_real: f64,
    dd_mtm: f64,
}

/// A cell at a phase, pooled over the coins.
#[derive(Clone, Debug, Default)]
pub struct CellPhase {
    pub fills: u32,
    pub coins: u32,
    pub money_usd: f64,
    pub money_ex_uai_usd: f64,
    pub own_capital: f64,
    pub dd_real_pct: f64,
    pub dd_real_coin: String,
    pub dd_mtm_pct: f64,
    pub dd_mtm_coin: String,
    /// the ex-UAI money as % of the same-phase reference's
    pub bar_pct: f64,
}

fn read_cells(dir: &Path) -> Result<Vec<CellInfo>> {
    let text = fs::read_to_string(dir.join("cells.tsv")).context("read cells.tsv")?;
    let mut v = Vec::new();
    for ln in text.lines().skip(1) {
        let f: Vec<&str> = ln.split('\t').collect();
        let [_, name, kind, ..] = f.as_slice() else {
            continue;
        };
        v.push(CellInfo {
            name: (*name).to_string(),
            kind: (*kind).to_string(),
        });
    }
    Ok(v)
}

fn read_percoin(path: &Path) -> Result<Vec<CoinRow>> {
    let text = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let mut v = Vec::new();
    for (n, ln) in text.lines().enumerate().skip(1) {
        let f: Vec<&str> = ln.split('\t').collect();
        let [f0, _, _, f3, f4, f5, f6, f7, f8, _, _] = f.as_slice() else {
            bail!("{}: row {} has {} fields", path.display(), n + 1, f.len());
        };
        v.push(CoinRow {
            cell: f0.parse()?,
            coin: (*f3).to_string(),
            trades: f4.parse()?,
            max_open: f5.parse()?,
            net_usd: f6.parse()?,
            dd_real: f7.parse()?,
            dd_mtm: f8.parse()?,
        });
    }
    Ok(v)
}

fn read_caps(path: &Path) -> Result<HashMap<String, f64>> {
    super::io::read_caps(path)
}

/// The coin's own capital at its widest: the most positions open at one instant over EVERY cell of the phase x 500 $ (the stored tables' `cap_src` «max over passes» for a coin outside the E1 base).
fn widest_own(rows: &[CoinRow]) -> HashMap<String, f64> {
    let mut m: HashMap<String, f64> = HashMap::new();
    for r in rows {
        let own = f64::from(r.max_open) * POS_USD;
        let e = m.entry(r.coin.clone()).or_insert(0.0);
        if own > *e {
            *e = own;
        }
    }
    m
}

/// Pool the per-coin rows of a phase into cells.
fn pool(rows: &[CoinRow], ncell: usize, caps: &HashMap<String, f64>) -> Vec<CellPhase> {
    let mut out = vec![CellPhase::default(); ncell];
    let wide = widest_own(rows);
    for r in rows {
        let Some(c) = out.get_mut(r.cell) else {
            continue;
        };
        let own = f64::from(r.max_open) * POS_USD;
        let cap = caps
            .get(&r.coin)
            .copied()
            .or_else(|| wide.get(&r.coin).copied())
            .unwrap_or(0.0);
        c.fills += r.trades;
        c.coins += 1;
        c.money_usd += r.net_usd;
        if r.coin != UAI {
            c.money_ex_uai_usd += r.net_usd;
        }
        c.own_capital += own;
        let d = r.dd_real / cap * 100.0;
        if d > c.dd_real_pct || c.dd_real_coin.is_empty() {
            c.dd_real_pct = d;
            c.dd_real_coin = r.coin.clone();
        }
        let m = r.dd_mtm / cap * 100.0;
        if m > c.dd_mtm_pct || c.dd_mtm_coin.is_empty() {
            c.dd_mtm_pct = m;
            c.dd_mtm_coin = r.coin.clone();
        }
    }
    out
}

/// 1 + the number of strictly smaller keys (a tie shares its rank).
fn ranks(keys: &[Option<f64>]) -> Vec<Option<usize>> {
    keys.iter()
        .map(|k| {
            k.map(|x| {
                1 + keys
                    .iter()
                    .filter(|o| o.is_some_and(|y| y < x - 1e-12))
                    .count()
            })
        })
        .collect()
}

fn f1(x: f64) -> String {
    format!("{x:.1}")
}

pub struct RankArgs {
    pub grid_dir: PathBuf,
    pub caps_csv: PathBuf,
    pub stored_csv: Option<PathBuf>,
    pub out_dir: PathBuf,
    pub phases: Vec<i64>,
    pub choice: String,
}

pub fn rank(a: &RankArgs) -> Result<()> {
    let cells = read_cells(&a.grid_dir)?;
    let caps = read_caps(&a.caps_csv)?;
    let book_cap: f64 = caps.values().sum();
    let nph = a.phases.len();
    let mut cp: Vec<Vec<CellPhase>> = Vec::new();
    let mut raw: Vec<Vec<CoinRow>> = Vec::new();
    for ph in &a.phases {
        let rows = read_percoin(&a.grid_dir.join(format!("percoin-ph{ph}.tsv")))?;
        cp.push(pool(&rows, cells.len(), &caps));
        raw.push(rows);
    }
    let ref_i = cells
        .iter()
        .position(|c| c.kind == "reference")
        .ok_or_else(|| anyhow!("no reference cell"))?;
    for pc in &mut cp {
        let base = pc.get(ref_i).map_or(0.0, |x| x.money_ex_uai_usd);
        for x in pc.iter_mut() {
            x.bar_pct = if base > 0.0 {
                100.0 * x.money_ex_uai_usd / base
            } else {
                f64::NAN
            };
        }
    }
    fs::create_dir_all(&a.out_dir)?;
    // 1. every cell at every phase
    let mut csv = String::from("cell,name,kind,phase_ms,fills,coins,money_usd,money_ex_uai_usd,money_pct_own_capital,money_pct_book_capital,ex_uai_money_pct_of_reference,dd_real_pct,dd_real_coin,dd_mtm_pct,dd_mtm_coin\n");
    for (c, info) in cells.iter().enumerate() {
        for (pc, ph) in cp.iter().zip(&a.phases) {
            let Some(x) = pc.get(c) else {
                continue;
            };
            if x.fills == 0 {
                continue;
            }
            let _ = writeln!(
                csv,
                "{c},{},{},{},{},{},{:.2},{:.2},{:.3},{:.3},{:.2},{:.3},{},{:.3},{}",
                info.name,
                info.kind,
                ph,
                x.fills,
                x.coins,
                x.money_usd,
                x.money_ex_uai_usd,
                100.0 * x.money_usd / x.own_capital,
                100.0 * x.money_usd / book_cap,
                x.bar_pct,
                x.dd_real_pct,
                x.dd_real_coin,
                x.dd_mtm_pct,
                x.dd_mtm_coin
            );
        }
    }
    fs::write(a.out_dir.join("by-cell-phase.csv"), csv)?;
    // 2. rank by the worst phase (the largest drawdown over the phases), ranked cells = flag + run (the reference is the yardstick)
    struct Agg<'a> {
        c: usize,
        info: &'a CellInfo,
        dd_real: Vec<f64>,
        dd_mtm: Vec<f64>,
        bar: Vec<f64>,
        money_own: Vec<f64>,
        worst_real: f64,
        worst_mtm: f64,
        holds_bar: bool,
        holds_tail: bool,
        r_all: Option<usize>,
        r_bar: Option<usize>,
        r_mtm_all: Option<usize>,
        r_mtm_bar: Option<usize>,
        phase_rank: Vec<Option<usize>>,
    }
    let mut ag: Vec<Agg> = Vec::new();
    for (c, info) in cells
        .iter()
        .enumerate()
        .filter(|(_, ci)| ci.kind != "reference")
    {
        let Some(pcs) = cp
            .iter()
            .map(|pc| pc.get(c))
            .collect::<Option<Vec<&CellPhase>>>()
        else {
            continue;
        };
        if pcs.iter().any(|x| x.fills == 0) {
            continue; // a cell with no fill at a phase has no drawdown there: not ranked
        }
        let dd_real: Vec<f64> = pcs.iter().map(|x| x.dd_real_pct).collect();
        let dd_mtm: Vec<f64> = pcs.iter().map(|x| x.dd_mtm_pct).collect();
        let bar: Vec<f64> = pcs.iter().map(|x| x.bar_pct).collect();
        let money_own: Vec<f64> = pcs
            .iter()
            .map(|x| 100.0 * x.money_usd / x.own_capital)
            .collect();
        let worst_real = dd_real.iter().copied().fold(f64::MIN, f64::max);
        let worst_mtm = dd_mtm.iter().copied().fold(f64::MIN, f64::max);
        let min_bar = bar.iter().copied().fold(f64::MAX, f64::min);
        ag.push(Agg {
            c,
            info,
            worst_real,
            worst_mtm,
            holds_bar: min_bar >= BAR,
            holds_tail: min_bar >= BAR && worst_real <= TAIL_PCT,
            dd_real,
            dd_mtm,
            bar,
            money_own,
            r_all: None,
            r_bar: None,
            r_mtm_all: None,
            r_mtm_bar: None,
            phase_rank: Vec::new(),
        });
    }
    let r_all = ranks(&ag.iter().map(|g| Some(g.worst_real)).collect::<Vec<_>>());
    let r_bar = ranks(
        &ag.iter()
            .map(|g| g.holds_bar.then_some(g.worst_real))
            .collect::<Vec<_>>(),
    );
    let r_mtm_all = ranks(&ag.iter().map(|g| Some(g.worst_mtm)).collect::<Vec<_>>());
    let r_mtm_bar = ranks(
        &ag.iter()
            .map(|g| g.holds_bar.then_some(g.worst_mtm))
            .collect::<Vec<_>>(),
    );
    for (g, (((ra, rb), rm), rmb)) in ag
        .iter_mut()
        .zip(r_all.into_iter().zip(r_bar).zip(r_mtm_all).zip(r_mtm_bar))
    {
        g.r_all = ra;
        g.r_bar = rb;
        g.r_mtm_all = rm;
        g.r_mtm_bar = rmb;
    }
    // the stored rule at each phase: the rank by the largest drawdown among the cells that keep the bar at THAT phase
    for pc in &cp {
        let keys: Vec<Option<f64>> = ag
            .iter()
            .map(|g| {
                pc.get(g.c)
                    .and_then(|x| (x.bar_pct >= BAR).then_some(x.dd_real_pct))
            })
            .collect();
        for (g, r) in ag.iter_mut().zip(ranks(&keys)) {
            g.phase_rank.push(r);
        }
    }
    let mut csv = String::from("cell,name,kind");
    for ph in &a.phases {
        let _ = write!(csv, ",dd_real_pct_ph{ph}");
    }
    csv.push_str(",worst_dd_real_pct,rank_worst_all,rank_worst_among_bar,holds_bar_all_phases,holds_tail_all_phases");
    for ph in &a.phases {
        let _ = write!(csv, ",dd_mtm_pct_ph{ph}");
    }
    csv.push_str(",worst_dd_mtm_pct,rank_mtm_worst_all,rank_mtm_worst_among_bar");
    for ph in &a.phases {
        let _ = write!(csv, ",bar_pct_ph{ph}");
    }
    for ph in &a.phases {
        let _ = write!(csv, ",money_pct_own_capital_ph{ph}");
    }
    for ph in &a.phases {
        let _ = write!(csv, ",rank_at_ph{ph}_by_the_stored_rule");
    }
    csv.push('\n');
    let opt = |x: Option<usize>| x.map_or(String::from("-"), |v| v.to_string());
    for g in &ag {
        let _ = write!(csv, "{},{},{}", g.c, g.info.name, g.info.kind);
        for v in &g.dd_real {
            let _ = write!(csv, ",{v:.3}");
        }
        let _ = write!(
            csv,
            ",{:.3},{},{},{},{}",
            g.worst_real,
            opt(g.r_all),
            opt(g.r_bar),
            g.holds_bar,
            g.holds_tail
        );
        for v in &g.dd_mtm {
            let _ = write!(csv, ",{v:.3}");
        }
        let _ = write!(
            csv,
            ",{:.3},{},{}",
            g.worst_mtm,
            opt(g.r_mtm_all),
            opt(g.r_mtm_bar)
        );
        for v in &g.bar {
            let _ = write!(csv, ",{v:.2}");
        }
        for v in &g.money_own {
            let _ = write!(csv, ",{v:.3}");
        }
        for pr in &g.phase_rank {
            let _ = write!(csv, ",{}", opt(*pr));
        }
        csv.push('\n');
    }
    fs::write(a.out_dir.join("rank-by-worst-phase.csv"), csv)?;
    // 3. the markdown tables
    let mut md = String::new();
    let n_bar = ag.iter().filter(|g| g.holds_bar).count();
    let n_tail = ag.iter().filter(|g| g.holds_tail).count();
    let _ = writeln!(
        md,
        "## Counts\n\n{} cells ranked (144 flag + 128 run), {} keep the R2 bar (ex-UAI money >= {BAR} % of the same-phase reference) at all {nph} phases, {} of them also have the largest realised drawdown <= {TAIL_PCT} % at all {nph} phases (`holds`).\n",
        ag.len(),
        n_bar,
        n_tail
    );
    let chosen = ag.iter().find(|g| g.info.name == a.choice);
    let head = |md: &mut String| {
        let _ = write!(md, "| cell | kind |");
        for ph in &a.phases {
            let _ = write!(md, " dd real % +{ph} |");
        }
        let _ = write!(md, " worst real % |");
        for ph in &a.phases {
            let _ = write!(md, " dd marks % +{ph} |");
        }
        let _ = write!(md, " worst marks % |");
        for ph in &a.phases {
            let _ = write!(md, " bar % +{ph} |");
        }
        let _ = write!(
            md,
            " money % own cap. +0 / worst | rank worst (all / among bar) |\n|---|---|"
        );
        for _ in 0..(3 * nph + 4) {
            md.push_str("---|");
        }
        md.push('\n');
    };
    let line = |md: &mut String, g: &Agg| {
        let _ = write!(md, "| {} | {} |", g.info.name, g.info.kind);
        for v in &g.dd_real {
            let _ = write!(md, " {} |", f1(*v));
        }
        let _ = write!(md, " **{}** |", f1(g.worst_real));
        for v in &g.dd_mtm {
            let _ = write!(md, " {} |", f1(*v));
        }
        let _ = write!(md, " {} |", f1(g.worst_mtm));
        for v in &g.bar {
            let _ = write!(md, " {} |", f1(*v));
        }
        let mw = g.money_own.iter().copied().fold(f64::MAX, f64::min);
        let _ = writeln!(
            md,
            " {} / {} | {} / {} |",
            f1(g.money_own.first().copied().unwrap_or(f64::NAN)),
            f1(mw),
            opt(g.r_all),
            opt(g.r_bar)
        );
    };
    if let Some(g) = chosen {
        let _ = writeln!(md, "## The choice at phase +0 ({})\n", a.choice);
        head(&mut md);
        line(&mut md, g);
        let _ = writeln!(
            md,
            "\nRank by the worst phase among {} cells: **{} of {}** (realised), among the {} that keep the bar at all phases: **{}**; at 1-s marks: {} of {} (all), {} (among the bar). Rank at each phase by the stored rule (the largest drawdown among the cells that keep the bar AT THAT phase): {}.\n",
            ag.len(),
            opt(g.r_all),
            ag.len(),
            n_bar,
            opt(g.r_bar),
            opt(g.r_mtm_all),
            ag.len(),
            opt(g.r_mtm_bar),
            a.phases
                .iter()
                .zip(&g.phase_rank)
                .map(|(ph, r)| format!("+{ph}: {}", opt(*r)))
                .collect::<Vec<_>>()
                .join(", ")
        );
    } else {
        let _ = writeln!(
            md,
            "## The choice at phase +0\n\n`{}` is not among the ranked cells.\n",
            a.choice
        );
    }
    let mut order_bar: Vec<&Agg> = ag.iter().filter(|g| g.holds_bar).collect();
    order_bar.sort_by(|x, y| {
        x.worst_real
            .partial_cmp(&y.worst_real)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let _ = writeln!(
        md,
        "## Top 10 by the worst phase, realised drawdown, among the cells that keep the bar at all phases\n\nDrawdown % = largest over the coins of the coin's largest fall in $ over the coin's ONE capital (the E1 base's); marks % = the same on the 1-s marked series; bar % = the cell's ex-UAI money against the same-phase reference's; money % = over the cell's own capital.\n"
    );
    head(&mut md);
    for g in order_bar.iter().take(10) {
        line(&mut md, g);
    }
    let mut order_all: Vec<&Agg> = ag.iter().collect();
    order_all.sort_by(|x, y| {
        x.worst_real
            .partial_cmp(&y.worst_real)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let _ = writeln!(
        md,
        "\n## Top 10 by the worst phase, realised drawdown, no money bar\n"
    );
    head(&mut md);
    for g in order_all.iter().take(10) {
        line(&mut md, g);
    }
    let mut order_mtm: Vec<&Agg> = ag.iter().filter(|g| g.holds_bar).collect();
    order_mtm.sort_by(|x, y| {
        x.worst_mtm
            .partial_cmp(&y.worst_mtm)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let _ = writeln!(
        md,
        "\n## Top 10 by the worst phase at 1-s marks, among the cells that keep the bar at all phases\n"
    );
    head(&mut md);
    for g in order_mtm.iter().take(10) {
        line(&mut md, g);
    }
    let holds: Vec<&Agg> = ag.iter().filter(|g| g.holds_tail).collect();
    let _ = writeln!(
        md,
        "\n## Cells whose tail holds at all phases (bar >= {BAR} % and realised drawdown <= {TAIL_PCT} % at every phase): {}\n",
        holds.len()
    );
    if !holds.is_empty() {
        head(&mut md);
        let mut hs = holds.clone();
        hs.sort_by(|x, y| {
            x.worst_real
                .partial_cmp(&y.worst_real)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        for g in hs.iter().take(30) {
            line(&mut md, g);
        }
    }
    // the per-phase picture of the stored rule: the best cell at every phase
    let _ = writeln!(md, "\n## The best cell at each phase by the stored rule (the largest realised drawdown among the cells that keep the bar at that phase)\n");
    let _ = writeln!(md, "| phase ms | cell | kind | dd real % | dd marks % | bar % | fills | money % own cap. |\n|---|---|---|---|---|---|---|---|");
    for (pc, ph) in cp.iter().zip(&a.phases) {
        let best = ag
            .iter()
            .filter_map(|g| pc.get(g.c).map(|x| (g, x)))
            .filter(|(_, x)| x.bar_pct >= BAR)
            .min_by(|x, y| {
                x.1.dd_real_pct
                    .partial_cmp(&y.1.dd_real_pct)
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
        if let Some((g, x)) = best {
            let _ = writeln!(
                md,
                "| +{} | {} | {} | {} ({}) | {} | {} | {} | {} |",
                ph,
                g.info.name,
                g.info.kind,
                f1(x.dd_real_pct),
                x.dd_real_coin,
                f1(x.dd_mtm_pct),
                f1(x.bar_pct),
                x.fills,
                f1(100.0 * x.money_usd / x.own_capital)
            );
        }
    }
    // the reference rows
    let _ = writeln!(
        md,
        "\n## The reference (E1 base, W10 / p15 / no gate) at each phase\n"
    );
    let _ = writeln!(md, "| phase ms | fills | coins | ex-UAI money $ | money $ | money % own cap. | dd real % | dd marks % |\n|---|---|---|---|---|---|---|---|");
    for (pc, ph) in cp.iter().zip(&a.phases) {
        let Some(x) = pc.get(ref_i) else {
            continue;
        };
        let _ = writeln!(
            md,
            "| +{} | {} | {} | {:.0} | {:.0} | {} | {} ({}) | {} ({}) |",
            ph,
            x.fills,
            x.coins,
            x.money_ex_uai_usd,
            x.money_usd,
            f1(100.0 * x.money_usd / x.own_capital),
            f1(x.dd_real_pct),
            x.dd_real_coin,
            f1(x.dd_mtm_pct),
            x.dd_mtm_coin
        );
    }
    // 4. equality of phase +0 with the stored tables
    if let Some(sp) = &a.stored_csv {
        let p0 = a
            .phases
            .iter()
            .position(|&x| x == 0)
            .ok_or_else(|| anyhow!("no phase 0 for the equality"))?;
        let rows0 = raw
            .get(p0)
            .ok_or_else(|| anyhow!("no rows for phase 0 for the equality"))?;
        md.push_str(&equality(sp, &cells, rows0, &caps, &a.out_dir)?);
    }
    fs::write(a.out_dir.join("tables.md"), md)?;
    Ok(())
}

/// Phase +0 against the stored per-coin tables of R2 (`per-coin-all-cells-final.csv`: coin, cell, trades, max_dd_pct, capital, net_usd, capital_own).
fn equality(
    stored: &Path,
    cells: &[CellInfo],
    mine: &[CoinRow],
    caps: &HashMap<String, f64>,
    out_dir: &Path,
) -> Result<String> {
    let mut rd =
        csv::Reader::from_path(stored).with_context(|| format!("read {}", stored.display()))?;
    let h = rd.headers()?.clone();
    let col = |n: &str| -> Result<usize> {
        h.iter()
            .position(|x| x == n)
            .ok_or_else(|| anyhow!("stored csv has no column {n}"))
    };
    let (ic, il, it, idd, icap, inet, iown) = (
        col("coin")?,
        col("cell")?,
        col("trades")?,
        col("max_dd_pct")?,
        col("capital")?,
        col("net_usd")?,
        col("capital_own")?,
    );
    // stored name -> mine; the stored base is "BASE (1-s grid, E1)" and the re-run "grid W10 p15 none (reference re-run)"
    let by_name: HashMap<&str, usize> = cells
        .iter()
        .enumerate()
        .map(|(i, c)| (c.name.as_str(), i))
        .collect();
    let wide = widest_own(mine);
    let mut mine_by: HashMap<(usize, &str), &CoinRow> = HashMap::new();
    for r in mine {
        mine_by.insert((r.cell, r.coin.as_str()), r);
    }
    let (mut n_cmp, mut bad_trades, mut bad_net, mut bad_dd, mut bad_own, mut bad_cap, mut missing) =
        (0usize, 0usize, 0usize, 0usize, 0usize, 0usize, 0usize);
    let (mut max_net, mut max_dd) = (0.0f64, 0.0f64);
    let mut seen: HashMap<usize, usize> = HashMap::new();
    let mut seen_pairs: std::collections::HashSet<(usize, String)> =
        std::collections::HashSet::new();
    let mut bad_rows = String::from("cell,coin,what,stored,mine\n");
    for r in rd.records() {
        let r = r?;
        let get = |i: usize| {
            r.get(i)
                .ok_or_else(|| anyhow!("a stored row has no column {i}"))
        };
        let name = match get(il)? {
            "grid W10 p15 none (reference re-run)" => "grid BASE W10-p15-none",
            x => x,
        };
        let Some(&ci) = by_name.get(name) else {
            continue;
        };
        let coin = get(ic)?.to_string();
        let st_trades: u32 = get(it)?.parse()?;
        let st_net: f64 = get(inet)?.parse()?;
        let st_dd: f64 = get(idd)?.parse()?;
        let st_cap: f64 = get(icap)?.parse()?;
        let st_own: f64 = get(iown)?.parse()?;
        *seen.entry(ci).or_insert(0) += 1;
        seen_pairs.insert((ci, coin.clone()));
        let Some(m) = mine_by.get(&(ci, coin.as_str())) else {
            missing += 1;
            let _ = writeln!(bad_rows, "{name},{coin},missing in mine,{st_trades},");
            continue;
        };
        n_cmp += 1;
        if m.trades != st_trades {
            bad_trades += 1;
            let _ = writeln!(bad_rows, "{name},{coin},trades,{st_trades},{}", m.trades);
        }
        let dn = (m.net_usd - st_net).abs();
        max_net = max_net.max(dn);
        if dn > 1e-6 {
            bad_net += 1;
            let _ = writeln!(bad_rows, "{name},{coin},net_usd,{st_net},{}", m.net_usd);
        }
        let own = f64::from(m.max_open) * POS_USD;
        if (own - st_own).abs() > 1e-9 {
            bad_own += 1;
            let _ = writeln!(bad_rows, "{name},{coin},capital_own,{st_own},{own}");
        }
        let cap = caps
            .get(&coin)
            .copied()
            .or_else(|| wide.get(&coin).copied())
            .unwrap_or(0.0);
        if (cap - st_cap).abs() > 1e-9 {
            bad_cap += 1;
            let _ = writeln!(bad_rows, "{name},{coin},capital,{st_cap},{cap}");
        }
        let dd = m.dd_real / st_cap * 100.0;
        let dd_diff = (dd - st_dd).abs();
        max_dd = max_dd.max(dd_diff);
        if dd_diff > 1e-6 {
            bad_dd += 1;
            let _ = writeln!(bad_rows, "{name},{coin},max_dd_pct,{st_dd},{dd}");
        }
    }
    // pairs of mine (cells present in the stored table) that the stored table lacks
    let mut extra = 0usize;
    for m in mine {
        if seen.contains_key(&m.cell) && !seen_pairs.contains(&(m.cell, m.coin.clone())) {
            extra += 1;
            let _ = writeln!(
                bad_rows,
                "{},{},extra in mine,,{}",
                cells.get(m.cell).map_or("?", |c| c.name.as_str()),
                m.coin,
                m.trades
            );
        }
    }
    fs::write(out_dir.join("equality-ph0-mismatches.csv"), bad_rows)?;
    let mut s = String::new();
    let _ = writeln!(
        s,
        "\n## Equality of phase +0 with the stored Python R2 per-coin tables\n\nCompared: {} (cell, coin) pairs of {} cells that the stored table (`per-coin-all-cells-final.csv`, the E1 one-capital file) also holds, by cell name; per pair: fills, money $ (tolerance 1e-6 $), the coin's own capital (max open x 500 $), the one capital, the realised largest drawdown % of the one capital (tolerance 1e-6 pp).\n\n| check | mismatches |\n|---|---|\n| pairs missing in mine | {missing} |\n| pairs extra in mine (cell in the stored table, coin not) | {extra} |\n| fills | {bad_trades} |\n| money $ (max abs diff {max_net:.2e}) | {bad_net} |\n| own capital | {bad_own} |\n| one capital | {bad_cap} |\n| realised drawdown % (max abs diff {max_dd:.2e} pp) | {bad_dd} |\n",
        n_cmp,
        seen.len()
    );
    Ok(s)
}
