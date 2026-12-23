//! TK-1125, H-490: the reading of the tape marks (PS-1497 point 6): two marks (`one`, `twins`), two sides, top third less bottom third in mean R, bootstrap by coin-day, Holm over 4; the rows of PS-1496 without a test.
//! R and $ of a trade: the engine's lot (`rr-lots.tsv`, the model price) and, where the `book walk` of the run has the lot, the exit at each of three real prices: `last` = the walk capped at the tape's last print
//! (`real_px` of a walk WITHOUT `--cap-own`), `own` = capped at our own side's print (`own_px`), `after` = the first stored book after the exit (`after_px`; without one the lot keeps `last`, counted). The column `old_px` of
//! that table is the walk without a cap, a stale book that pays what the tape no longer does: never read. A capped sum above the model's over the same lots stops the reading. Every table is read under one and the
//! same price; the word is that of the price with the lowest sum (PS-1494 point 6). A lot without a walk keeps the model price under every name and is counted. `$` = the sum of the grids / their number.
//! Every money table stands twice (column `book`): `deposit500` = the lots one deposit of 500 $ a grid takes, and `all_fills` = every filled order, with no limit, as PS-1497 registers the tests; the word is
//! that of `all_fills` alone. `dd_usd` = the drawdown of a grid's closed $ in exit order, the mean over the grids.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use super::book::read::drawdown_of;
use super::whoblow::{e8, int, real, Table};
use crate::wickwalk::num::{f64_from_usize, usize_from_f64};

const DRAWS: usize = 5000;
const DEPOSIT: f64 = 500.0;
const DAY_MS: i64 = 86_400_000;
pub const SIDES: [(&str, i64); 2] = [("rises", -1), ("falls", 1)];
const MARKS: [&str; 2] = ["one", "twins"];
/// the three real prices and the model
pub const PRICES: [&str; 4] = ["last", "own", "after", "model"];
const WALK_PX: [&str; 3] = ["real_px", "own_px", "after_px"];

#[derive(clap::Args, Debug)]
pub struct Args {
    /// `who-marks` of the orders' lists
    #[arg(long)]
    pub marks: PathBuf,
    /// `who-marks` of the 2.5 % list (the size-bin rows)
    #[arg(long)]
    pub sizes: Option<PathBuf>,
    /// one run directory a grid: `fills.tsv`, `blow-orders.tsv`, `rr-lots.tsv`
    #[arg(long = "run", required = true, num_args = 1..)]
    pub runs: Vec<PathBuf>,
    #[arg(long, default_value_t = 401)]
    pub cell: i64,
    /// `book walk` tables of those fills, made WITHOUT `--cap-own`
    #[arg(long, num_args = 1..)]
    pub walk: Vec<PathBuf>,
    /// counts, unknowns and borders only: no R and no $ is printed
    #[arg(long)]
    pub counts_only: bool,
    #[arg(long)]
    pub out: PathBuf,
}

/// The marks of one blow that the reading uses.
#[derive(Clone, Copy, Debug)]
pub struct M {
    pub one: f64,
    pub twins: f64,
    pub place: f64,
    pub orders: f64,
    pub step: f64,
    pub n0: f64,
    pub m1: f64,
    pub h1: f64,
    pub wave: i64,
    pub max1s: f64,
}

#[derive(Clone, Debug)]
pub struct Trade {
    pub coin: String,
    pub sd: i64,
    pub day: i64,
    pub oct: bool,
    pub r: f64,
    pub usd: f64,
    pub real_price: bool,
    /// $ and R under each of `PRICES`
    pub usds: [f64; 4],
    pub rs: [f64; 4],
    pub m: M,
    /// the run directory and the columns of `fills.tsv` that order the deposit
    pub grid: usize,
    pub phase: String,
    pub job: String,
    pub pos: String,
    pub t_in: i64,
    pub t_out: i64,
    pub size: f64,
}

impl Trade {
    fn mark(&self, name: &str) -> f64 {
        match name {
            "one" => self.m.one,
            "twins" => self.m.twins,
            _ => self.m.place,
        }
    }
}

fn marks_of(tab: &Table, r: &[String]) -> M {
    let g = |c| real(tab.get(r, c));
    M {
        one: g("one"),
        twins: g("twins"),
        place: g("place"),
        orders: if tab.get(r, "status") == "ok" {
            g("orders")
        } else {
            f64::NAN
        },
        step: g("step_pct"),
        n0: g("n0"),
        m1: g("m1"),
        h1: g("h1"),
        wave: int(tab.get(r, "wave")),
        max1s: g("max1s"),
    }
}

fn blow_key(coin: &str, sd: i64, t0: i64, ext: &str) -> (String, i64, i64, i64) {
    (coin.to_string(), sd, t0, e8(ext).unwrap_or(0))
}

/// The filled orders of the cell in every grid with their marks and money; the second value counts what did not join.
pub fn trades(args: &Args) -> Result<(Vec<Trade>, BTreeMap<&'static str, usize>)> {
    let tab = Table::read(&args.marks)?;
    let marks: HashMap<_, M> = tab
        .rows
        .iter()
        .map(|r| {
            let g = |c| tab.get(r, c);
            (
                blow_key(g("coin"), int(g("sd")), int(g("t0")), g("ext")),
                marks_of(&tab, r),
            )
        })
        .collect();
    let mut walked: HashMap<(i64, String, i64, i64, i64), [f64; 3]> = HashMap::new();
    let mut no_after = 0usize;
    for path in &args.walk {
        let w = Table::read(path)?;
        for r in &w.rows {
            let g = |c: &str| w.get(r, c);
            if int(g("cell")) != args.cell || g("status") != "walked" {
                continue;
            }
            let key = (
                int(g("phase")),
                g("coin").to_string(),
                int(g("sd")),
                int(g("t_in_ms")),
                int(g("t_out_ms")),
            );
            let (px, bps, size, p_in) = (
                real(g("real_px")),
                real(g("real_net_bps")),
                real(g("notional_usd")),
                real(g("p_in")),
            );
            let side = if int(g("sd")) < 0 { -1.0 } else { 1.0 };
            let usd = WALK_PX.map(|c| repriced(size, bps, side, p_in, px, real(g(c))));
            walked.insert(key, usd);
            no_after += usize::from(!real(g("after_px")).is_finite());
        }
    }
    let mut out = Vec::new();
    let mut missed: BTreeMap<&'static str, usize> = BTreeMap::new();
    missed.insert("walked lots without a book after the exit", no_after);
    for (grid, dir) in args.runs.iter().enumerate() {
        let orders = Table::read(&dir.join("blow-orders.tsv"))?;
        let by_fill: HashMap<(String, i64, i64), &Vec<String>> = orders
            .rows
            .iter()
            .filter(|r| {
                int(orders.get(r, "cell")) == args.cell && orders.get(r, "gone") == "filled"
            })
            .map(|r| {
                let g = |c| orders.get(r, c);
                (
                    (g("coin").to_string(), int(g("sd")), int(g("t_gone_ms"))),
                    r,
                )
            })
            .collect();
        let lots = Table::read(&dir.join("rr-lots.tsv"))?;
        let money: HashMap<(String, i64, i64, i64), &Vec<String>> = lots
            .rows
            .iter()
            .filter(|r| int(lots.get(r, "cell")) == args.cell)
            .map(|r| {
                let g = |c| lots.get(r, c);
                (
                    (
                        g("coin").to_string(),
                        int(g("sd")),
                        int(g("t_in_ms")),
                        int(g("t_out_ms")),
                    ),
                    r,
                )
            })
            .collect();
        let fills = Table::read(&dir.join("fills.tsv"))?;
        for f in fills
            .rows
            .iter()
            .filter(|r| int(fills.get(r, "cell")) == args.cell)
        {
            let g = |c| fills.get(f, c);
            let (coin, sd) = (g("coin").to_string(), int(g("sd")));
            let (t_in, t_out) = (int(g("t_in_ms")), int(g("t_out_ms")));
            *missed.entry("fills").or_default() += 1;
            let Some(o) = by_fill.get(&(coin.clone(), sd, t_in)) else {
                *missed.entry("fill without its order").or_default() += 1;
                continue;
            };
            let og = |c| orders.get(o, c);
            let t0 = int(og("t_blow_ms"));
            let Some(&m) = marks.get(&blow_key(&coin, sd, t0, og("extreme"))) else {
                *missed.entry("order without marks").or_default() += 1;
                continue;
            };
            let Some(l) = money.get(&(coin.clone(), sd, t_in, t_out)) else {
                *missed.entry("fill without a lot").or_default() += 1;
                continue;
            };
            let lg = |c| real(lots.get(l, c));
            let risk = lg("size_usd") * lg("r_pct") / 100.0;
            let found = walked.get(&(int(g("phase")), coin.clone(), sd, t_in, t_out));
            let (model_r, model) = (lg("net_r"), lg("net_usd"));
            let usds = found.map_or([model; 4], |&[a, b, c]| [a, b, c, model]);
            let rs = found.map_or([model_r; 4], |&[a, b, c]| {
                [a / risk, b / risk, c / risk, model_r]
            });
            out.push(Trade {
                coin,
                sd,
                day: t_in.div_euclid(DAY_MS),
                oct: og("job") == "2026-10",
                r: model_r,
                usd: model,
                real_price: found.is_some(),
                usds,
                rs,
                m,
                grid,
                phase: g("phase").to_string(),
                job: g("job").to_string(),
                pos: g("pos").to_string(),
                t_in,
                t_out,
                size: lg("size_usd"),
            });
        }
    }
    Ok((out, missed))
}

/// The $ of a lot with its exit at `alt` instead of the walked `px` (net bps on the entry price; an empty price keeps the walked one).
pub fn repriced(size: f64, bps: f64, side: f64, p_in: f64, px: f64, alt: f64) -> f64 {
    let alt = if alt.is_finite() { alt } else { px };
    size * (bps + side * (alt - px) / p_in * 1e4) / 1e4
}

/// The sums of the walked lots under each real price, refused when one is above the model's: a capped exit cannot earn more than the engine's own price over the same lots.
pub fn capped_not_above_model(all: &[Trade]) -> Result<[f64; 4]> {
    let mut s = [0.0; 4];
    for t in all.iter().filter(|t| t.real_price) {
        for (a, b) in s.iter_mut().zip(&t.usds) {
            *a += b;
        }
    }
    let [last, own, after, model] = s;
    anyhow::ensure!(
        [last, own, after].iter().all(|&x| x <= model + 1e-6),
        "a capped sum is above the model's over the same lots: last {last:.2}, own {own:.2}, after {after:.2}, model {model:.2} $"
    );
    Ok(s)
}

/// The lots one deposit of 500 $ a grid takes, first come (fill time, coin, job, pos), a lot only while its whole size fits: the rule of the other books (`book::followtables::grant`).
pub fn deposit_takes(all: &[Trade]) -> Vec<Trade> {
    let mut v: Vec<&Trade> = all.iter().collect();
    v.sort_by(|a, b| {
        (a.grid, &a.phase, a.t_in, &a.coin, &a.job, &a.pos)
            .cmp(&(b.grid, &b.phase, b.t_in, &b.coin, &b.job, &b.pos))
    });
    // (exit time, $ held)
    let mut held: Vec<(i64, f64)> = Vec::new();
    let mut grid: Option<(usize, &str)> = None;
    let mut out = Vec::new();
    for t in v {
        if grid != Some((t.grid, t.phase.as_str())) {
            grid = Some((t.grid, t.phase.as_str()));
            held.clear();
        }
        held.retain(|h| h.0 > t.t_in);
        let used: f64 = held.iter().map(|h| h.1).sum();
        if used + t.size <= DEPOSIT + 1e-9 {
            held.push((t.t_out, t.size));
            out.push(t.clone());
        }
    }
    out
}

/// The trades under price `k` of `PRICES`.
fn priced(all: &[Trade], k: usize) -> Vec<Trade> {
    all.iter()
        .map(|t| {
            let mut t = t.clone();
            t.r = t.rs.get(k).copied().unwrap_or(f64::NAN);
            t.usd = t.usds.get(k).copied().unwrap_or(f64::NAN);
            t
        })
        .collect()
}

/// The place in `PRICES` of the real price with the lowest sum of $.
pub fn worst_price(all: &[Trade]) -> usize {
    let sum = |k: usize| -> f64 {
        all.iter()
            .map(|t| t.usds.get(k).copied().unwrap_or(0.0))
            .sum()
    };
    (0..3)
        .min_by(|&a, &b| sum(a).total_cmp(&sum(b)))
        .unwrap_or(1)
}

/// The thirds' borders from the marks alone: the values a third and two thirds of the way up.
pub fn borders(values: &[f64]) -> Option<(f64, f64)> {
    let mut v: Vec<f64> = values.iter().copied().filter(|x| x.is_finite()).collect();
    v.sort_by(f64::total_cmp);
    let last = v.len().checked_sub(1)?;
    Some((*v.get(last / 3)?, *v.get(2 * last / 3)?))
}

/// -1 = bottom third, 1 = top third, 0 = the middle or unknown.
pub fn third(x: f64, (lo, hi): (f64, f64)) -> i8 {
    if x <= lo {
        -1
    } else if x >= hi {
        1
    } else {
        0
    }
}

fn mean(sum: f64, n: f64) -> f64 {
    if n > 0.0 {
        sum / n
    } else {
        f64::NAN
    }
}

/// Coin-day sums `[bottom R, bottom n, top R, top n]`.
fn clusters(v: &[&Trade], mark: &str, b: (f64, f64)) -> Vec<[f64; 4]> {
    let mut by: BTreeMap<(&str, i64), [f64; 4]> = BTreeMap::new();
    for t in v {
        let th = third(t.mark(mark), b);
        if th == 0 {
            continue;
        }
        let c = by.entry((t.coin.as_str(), t.day)).or_default();
        let [br, bn, tr, tn] = c;
        if th < 0 {
            *br += t.r;
            *bn += 1.0;
        } else {
            *tr += t.r;
            *tn += 1.0;
        }
    }
    by.into_values().collect()
}

fn diff_of(c: &[[f64; 4]]) -> f64 {
    let s = c.iter().fold([0.0; 4], add);
    let [br, bn, tr, tn] = s;
    mean(tr, tn) - mean(br, bn)
}

fn add(mut s: [f64; 4], z: &[f64; 4]) -> [f64; 4] {
    for (a, b) in s.iter_mut().zip(z) {
        *a += b;
    }
    s
}

#[derive(Clone, Copy, Debug)]
pub struct Boot {
    pub diff: f64,
    pub se: f64,
    pub lo: f64,
    pub hi: f64,
    /// two-sided, from the share of draws on the other side of zero
    pub p: f64,
}

/// The top less the bottom third with coin-days drawn with replacement.
pub fn bootstrap(c: &[[f64; 4]]) -> Boot {
    let diff = diff_of(c);
    let mut seed = 1125u64;
    let n = u64::try_from(c.len()).unwrap_or(0).max(1);
    let mut draws = Vec::with_capacity(DRAWS);
    for _ in 0..DRAWS {
        let mut s = [0.0; 4];
        for _ in 0..c.len() {
            seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let i = usize::try_from((seed >> 33) % n).unwrap_or(0);
            if let Some(z) = c.get(i) {
                s = add(s, z);
            }
        }
        let [br, bn, tr, tn] = s;
        if bn > 0.0 && tn > 0.0 {
            draws.push(tr / tn - br / bn);
        }
    }
    draws.sort_by(f64::total_cmp);
    let k = draws.len();
    if k == 0 {
        return Boot {
            diff,
            se: f64::NAN,
            lo: f64::NAN,
            hi: f64::NAN,
            p: f64::NAN,
        };
    }
    let kf = f64_from_usize(k);
    let mu = draws.iter().sum::<f64>() / kf;
    let se = (draws.iter().map(|x| (x - mu).powi(2)).sum::<f64>() / kf).sqrt();
    let at = |q: f64| {
        let i = usize_from_f64(f64_from_usize(k - 1) * q);
        draws.get(i).copied().unwrap_or(f64::NAN)
    };
    let below = f64_from_usize(draws.iter().filter(|&&x| x <= 0.0).count());
    let above = f64_from_usize(draws.iter().filter(|&&x| x >= 0.0).count());
    let p = (2.0 * (below.min(above) + 1.0) / (kf + 1.0)).min(1.0);
    Boot {
        diff,
        se,
        lo: at(0.025),
        hi: at(0.975),
        p,
    }
}

/// Holm's step-down over the given p.
pub fn holm(p: &[f64]) -> Vec<f64> {
    let mut order: Vec<(usize, f64)> = p.iter().copied().enumerate().collect();
    order.sort_by(|a, b| a.1.total_cmp(&b.1));
    let mut most = 0.0f64;
    let mut out: Vec<(usize, f64)> = order
        .iter()
        .enumerate()
        .map(|(rank, &(i, v))| {
            most = most.max((v * f64_from_usize(p.len() - rank)).min(1.0));
            (i, if v.is_finite() { most } else { f64::NAN })
        })
        .collect();
    out.sort_by_key(|x| x.0);
    out.into_iter().map(|x| x.1).collect()
}

fn median(v: impl Iterator<Item = f64>) -> f64 {
    let mut v: Vec<f64> = v.filter(|x| x.is_finite()).collect();
    v.sort_by(f64::total_cmp);
    let n = v.len();
    match (v.get(n.saturating_sub(1) / 2), v.get(n / 2)) {
        (Some(a), Some(b)) => (a + b) / 2.0,
        _ => f64::NAN,
    }
}

fn share(n: usize, of: usize) -> f64 {
    mean(100.0 * f64_from_usize(n), f64_from_usize(of))
}

struct Test {
    head: String,
    boot: Boot,
    oct: f64,
    nov: f64,
    best: String,
    without: f64,
    tail: String,
}

fn best_coin(v: &[&Trade]) -> String {
    let mut by: BTreeMap<&str, f64> = BTreeMap::new();
    for t in v {
        *by.entry(t.coin.as_str()).or_default() += t.usd;
    }
    by.into_iter()
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map_or_else(String::new, |x| x.0.to_string())
}

fn one_test(side: &str, v: &[&Trade], mark: &str, grids: f64) -> Test {
    let known: Vec<&Trade> = v
        .iter()
        .copied()
        .filter(|t| t.mark(mark).is_finite())
        .collect();
    let values: Vec<f64> = known.iter().map(|t| t.mark(mark)).collect();
    let b = borders(&values).unwrap_or((f64::NAN, f64::NAN));
    let in_third = |k: i8| -> Vec<&Trade> {
        known
            .iter()
            .copied()
            .filter(|t| third(t.mark(mark), b) == k)
            .collect()
    };
    let (bot, top) = (in_third(-1), in_third(1));
    let stat = |x: &[&Trade]| {
        let r = mean(x.iter().map(|t| t.r).sum(), f64_from_usize(x.len()));
        let usd = x.iter().map(|t| t.usd).sum::<f64>() / grids;
        (
            x.len(),
            r,
            usd,
            median(x.iter().map(|t| t.m.step)),
            median(x.iter().map(|t| t.m.n0)),
        )
    };
    let (bs, ts) = (stat(&bot), stat(&top));
    let part = |f: &dyn Fn(&Trade) -> bool| {
        let x: Vec<&Trade> = known.iter().copied().filter(|t| f(t)).collect();
        diff_of(&clusters(&x, mark, b))
    };
    let med_step = median(known.iter().map(|t| t.m.step));
    let best = best_coin(&known);
    let head = format!(
        "{mark}\t{side}\t{}\t{}\t{:.6}\t{:.6}\t{}\t{}\t{:+.4}\t{:+.4}\t{:+.2}\t{:+.2}\t{:+.2}\t{:+.2}",
        known.len(),
        v.len() - known.len(),
        b.0,
        b.1,
        bs.0,
        ts.0,
        bs.1,
        ts.1,
        bs.2,
        ts.2,
        100.0 * bs.2 / DEPOSIT,
        100.0 * ts.2 / DEPOSIT,
    );
    let tail = format!(
        "{:+.4}\t{:+.4}\t{:.5}\t{:.5}\t{:.0}\t{:.0}",
        part(&|t| t.m.step <= med_step),
        part(&|t| t.m.step > med_step),
        bs.3,
        ts.3,
        bs.4,
        ts.4,
    );
    Test {
        head,
        boot: bootstrap(&clusters(&known, mark, b)),
        oct: part(&|t| t.oct),
        nov: part(&|t| !t.oct),
        without: part(&|t| t.coin != best),
        best,
        tail,
    }
}

/// The label by the rule of PS-1497 point 6.
pub fn word(diff: f64, p_holm: f64, oct: f64, nov: f64, without: f64, se: f64) -> String {
    let same = |x: f64| x.is_finite() && x.signum() == diff.signum();
    if p_holm < 0.05 && same(oct) && same(nov) && same(without) {
        "seen".to_string()
    } else {
        format!("less than {:.2} R is not excluded", 2.8 * se)
    }
}

fn tests(all: &[Trade], grids: f64, worded: bool) -> String {
    let mut rows = Vec::new();
    for mark in MARKS {
        for (side, sd) in SIDES {
            let v: Vec<&Trade> = all.iter().filter(|t| t.sd == sd).collect();
            rows.push(one_test(side, &v, mark, grids));
        }
    }
    let adj = holm(&rows.iter().map(|t| t.boot.p).collect::<Vec<_>>());
    let mut out = String::from(
        "mark\tside\ttrades_known\ttrades_unknown\tborder_low\tborder_high\tn_bottom\tn_top\tR_bottom\tR_top\tusd_bottom\tusd_top\tdep_pct_bottom\tdep_pct_top\tse28\tdiff_R\tlo95\thi95\tp\tp_holm\tdiff_oct\tdiff_nov_dec\tbest_coin\tdiff_without_it\tdiff_step_low\tdiff_step_high\tstep_pct_bottom\tstep_pct_top\tprints_bottom\tprints_top\tword\n",
    );
    for (t, ph) in rows.iter().zip(adj) {
        let b = t.boot;
        let _ = writeln!(
            out,
            "{}\t{:.3}\t{:+.4}\t{:+.4}\t{:+.4}\t{:.4}\t{:.4}\t{:+.4}\t{:+.4}\t{}\t{:+.4}\t{}\t{}",
            t.head,
            2.8 * b.se,
            b.diff,
            b.lo,
            b.hi,
            b.p,
            ph,
            t.oct,
            t.nov,
            t.best,
            t.without,
            t.tail,
            if worded {
                word(b.diff, ph, t.oct, t.nov, t.without, b.se)
            } else {
                "no word: a further look on seen days".to_string()
            },
        );
    }
    out
}

/// Counts and borders, no money: gate (b).
fn counts(all: &[Trade], tab: &Table, missed: &BTreeMap<&str, usize>, grids: usize) -> String {
    let mut out = String::from("what\tvalue\n");
    let mut put = |k: &str, v: String| {
        let _ = writeln!(out, "{k}\t{v}");
    };
    put("grids", grids.to_string());
    put("blows in the marks file", tab.rows.len().to_string());
    let mut status: BTreeMap<&str, usize> = BTreeMap::new();
    let (mut no_one, mut no_twins) = (0usize, 0usize);
    for r in &tab.rows {
        *status.entry(tab.get(r, "status")).or_default() += 1;
        no_one += usize::from(!real(tab.get(r, "one")).is_finite());
        no_twins += usize::from(!real(tab.get(r, "twins")).is_finite());
    }
    for (k, v) in status {
        put(&format!("blows with status {k}"), v.to_string());
    }
    put("blows with one unknown", no_one.to_string());
    put("blows with twins unknown", no_twins.to_string());
    for (k, v) in missed {
        put(k, v.to_string());
    }
    for (side, sd) in SIDES {
        let v: Vec<&Trade> = all.iter().filter(|t| t.sd == sd).collect();
        let coins: BTreeSet<&str> = v.iter().map(|t| t.coin.as_str()).collect();
        let days: BTreeSet<(&str, i64)> = v.iter().map(|t| (t.coin.as_str(), t.day)).collect();
        put(&format!("{side}: trades, all grids"), v.len().to_string());
        put(
            &format!("{side}: trades with a real price"),
            v.iter().filter(|t| t.real_price).count().to_string(),
        );
        put(&format!("{side}: coins"), coins.len().to_string());
        put(&format!("{side}: coin-days"), days.len().to_string());
        for mark in MARKS.iter().chain(&["place"]) {
            let values: Vec<f64> = v.iter().map(|t| t.mark(mark)).collect();
            let b = borders(&values).unwrap_or((f64::NAN, f64::NAN));
            put(
                &format!("{side}: {mark} unknown trades"),
                values.iter().filter(|x| !x.is_finite()).count().to_string(),
            );
            put(
                &format!("{side}: {mark} borders"),
                format!("{:.6} {:.6}", b.0, b.1),
            );
        }
    }
    out
}

/// One blow a `(coin, side, t0)`: the rows count events, not grids.
fn events(tab: &Table) -> Vec<(String, i64, i64, M)> {
    let mut seen = BTreeSet::new();
    tab.rows
        .iter()
        .filter_map(|r| {
            let g = |c| tab.get(r, c);
            let (coin, sd, t0) = (g("coin").to_string(), int(g("sd")), int(g("t0")));
            seen.insert((coin.clone(), sd, t0))
                .then(|| (coin, sd, t0, marks_of(tab, r)))
        })
        .collect()
}

const ROW_HEAD: &str = "blows\tone_unknown\tone_med\tshare_one_ms_over_90pct\torders_med\tshare_one_order_ms\tplace_med\ttwins_unknown\ttwins_med\tstep_pct_med\tprints_med\tcoins\tcoin_days";

fn row(v: &[&(String, i64, i64, M)]) -> String {
    let n = v.len();
    let coins: BTreeSet<&str> = v.iter().map(|e| e.0.as_str()).collect();
    let days: BTreeSet<(&str, i64)> = v
        .iter()
        .map(|e| (e.0.as_str(), e.2.div_euclid(DAY_MS)))
        .collect();
    let known = v.iter().filter(|e| e.3.one.is_finite()).count();
    format!(
        "{n}\t{}\t{:.4}\t{:.1}\t{:.0}\t{:.1}\t{:.4}\t{}\t{:.4}\t{:.5}\t{:.0}\t{}\t{}",
        n - known,
        median(v.iter().map(|e| e.3.one)),
        share(v.iter().filter(|e| e.3.one >= 0.9).count(), known),
        median(v.iter().map(|e| e.3.orders)),
        share(
            v.iter()
                .filter(|e| e.3.orders > 0.5 && e.3.orders < 1.5)
                .count(),
            known
        ),
        median(v.iter().map(|e| e.3.place)),
        v.iter().filter(|e| !e.3.twins.is_finite()).count(),
        median(v.iter().map(|e| e.3.twins)),
        median(v.iter().map(|e| e.3.step)),
        median(v.iter().map(|e| e.3.n0)),
        coins.len(),
        days.len(),
    )
}

/// The size bin of a blow by its largest one-second move, %.
pub fn size_bin(max1s: f64) -> &'static str {
    match max1s {
        x if x >= 6.0 => "6+",
        x if x >= 5.0 => "5-6",
        x if x >= 4.0 => "4-5",
        x if x >= 2.5 => "2.5-4",
        x if x.is_finite() => "under 2.5",
        _ => "unknown",
    }
}

fn sizes(tab: &Table) -> String {
    let ev = events(tab);
    let mut out = format!("side\tbin\t{ROW_HEAD}\n");
    for (side, sd) in SIDES {
        for bin in ["2.5-4", "4-5", "5-6", "6+", "under 2.5", "unknown"] {
            let v: Vec<_> = ev
                .iter()
                .filter(|e| e.1 == sd && size_bin(e.3.max1s) == bin)
                .collect();
            let _ = writeln!(out, "{side}\t{bin}\t{}", row(&v));
        }
    }
    out
}

/// The class of the approach (PS-1493): the move of the last minute and of the last hour before the first moving print, the blow's way.
pub fn class(m1: f64, h1: f64) -> &'static str {
    if !m1.is_finite() || !h1.is_finite() {
        return "unknown";
    }
    match (m1 >= 3.0, h1 >= 15.0) {
        (false, false) => "ordinary",
        (false, true) => "strong",
        (true, false) => "wild",
        (true, true) => "wild+strong",
    }
}

fn classes(tab: &Table) -> String {
    let ev = events(tab);
    let mut out = format!("side\tby\tvalue\t{ROW_HEAD}\n");
    for (side, sd) in SIDES {
        for c in ["ordinary", "strong", "wild", "wild+strong", "unknown"] {
            let v: Vec<_> = ev
                .iter()
                .filter(|e| e.1 == sd && class(e.3.m1, e.3.h1) == c)
                .collect();
            let _ = writeln!(out, "{side}\tclass\t{c}\t{}", row(&v));
        }
        for (name, lo, hi) in [("0", 0, 0), ("1", 1, 1), ("2", 2, 2), ("3+", 3, i64::MAX)] {
            let v: Vec<_> = ev
                .iter()
                .filter(|e| e.1 == sd && e.3.wave >= lo && e.3.wave <= hi)
                .collect();
            let _ = writeln!(out, "{side}\twave\t{name}\t{}", row(&v));
        }
    }
    out
}

/// The place of the first moving prints in the second, the minute and the quarter hour, against chance.
fn clock(lists: &[(&str, &Table)]) -> String {
    let mut out = String::from("list\tside\twhere\tblows\thits\tshare_pct\tchance_pct\n");
    for (name, tab) in lists {
        let ev = events(tab);
        for (side, sd) in SIDES {
            let t: Vec<i64> = ev.iter().filter(|e| e.1 == sd).map(|e| e.2).collect();
            let mut put = |what: String, chance: f64, f: &dyn Fn(i64) -> bool| {
                let hits = t.iter().filter(|&&x| f(x)).count();
                let _ = writeln!(
                    out,
                    "{name}\t{side}\t{what}\t{}\t{hits}\t{:.2}\t{chance:.2}",
                    t.len(),
                    share(hits, t.len())
                );
            };
            put("first 50 ms of a second".into(), 5.0, &|x| x % 1000 < 50);
            put("first half of a second".into(), 50.0, &|x| x % 1000 < 500);
            for k in 0..10 {
                put(format!("tenth {k} of a second"), 10.0, &|x| {
                    x % 1000 / 100 == k
                });
            }
            put("first 2 s of a minute".into(), 100.0 / 30.0, &|x| {
                x % 60_000 < 2000
            });
            put("first 2 s of a quarter hour".into(), 100.0 / 450.0, &|x| {
                x % 900_000 < 2000
            });
        }
    }
    out
}

/// `place` by thirds: a look without a word.
fn place(all: &[Trade], grids: f64) -> String {
    let mut out = String::from("side\tthird\tborder_low\tborder_high\ttrades\tR\tusd\tdep_pct\n");
    for (side, sd) in SIDES {
        let v: Vec<&Trade> = all
            .iter()
            .filter(|t| t.sd == sd && t.m.place.is_finite())
            .collect();
        let values: Vec<f64> = v.iter().map(|t| t.m.place).collect();
        let b = borders(&values).unwrap_or((f64::NAN, f64::NAN));
        for (name, k) in [("first", -1i8), ("middle", 0), ("last", 1)] {
            let x: Vec<&&Trade> = v.iter().filter(|t| third(t.m.place, b) == k).collect();
            let usd = x.iter().map(|t| t.usd).sum::<f64>() / grids;
            let _ = writeln!(
                out,
                "{side}\t{name}\t{:.4}\t{:.4}\t{}\t{:+.4}\t{usd:+.2}\t{:+.2}",
                b.0,
                b.1,
                x.len(),
                mean(x.iter().map(|t| t.r).sum(), f64_from_usize(x.len())),
                100.0 * usd / DEPOSIT,
            );
        }
    }
    out
}

/// The mean over the grids of each grid's drawdown of closed $ in exit order.
pub fn drawdown_a_grid(v: &[&Trade], grids: f64) -> f64 {
    let mut by: BTreeMap<usize, Vec<(i64, f64)>> = BTreeMap::new();
    for t in v {
        by.entry(t.grid).or_default().push((t.t_out, t.usd));
    }
    by.values_mut().map(|x| drawdown_of(x).0).sum::<f64>() / grids
}

fn money(all: &[Trade], grids: f64) -> String {
    let mut out = String::from(
        "side\tmonths\ttrades\ttrades_real_price\tcoins\tcoin_days\tR_mean\tusd\tdep_pct\tdd_usd\tusd_without_best_coin\tbest_coin\n",
    );
    for (side, sd) in SIDES.into_iter().chain([("all", 0)]) {
        for (name, want) in [("all", None), ("oct", Some(true)), ("nov-dec", Some(false))] {
            let v: Vec<&Trade> = all
                .iter()
                .filter(|t| (sd == 0 || t.sd == sd) && want.is_none_or(|w| t.oct == w))
                .collect();
            let coins: BTreeSet<&str> = v.iter().map(|t| t.coin.as_str()).collect();
            let days: BTreeSet<(&str, i64)> = v.iter().map(|t| (t.coin.as_str(), t.day)).collect();
            let best = best_coin(&v);
            let usd = v.iter().map(|t| t.usd).sum::<f64>() / grids;
            let rest = v
                .iter()
                .filter(|t| t.coin != best)
                .map(|t| t.usd)
                .sum::<f64>()
                / grids;
            let _ = writeln!(
                out,
                "{side}\t{name}\t{}\t{}\t{}\t{}\t{:+.4}\t{usd:+.2}\t{:+.2}\t{:.2}\t{rest:+.2}\t{best}",
                v.len(),
                v.iter().filter(|t| t.real_price).count(),
                coins.len(),
                days.len(),
                mean(v.iter().map(|t| t.r).sum(), f64_from_usize(v.len())),
                100.0 * usd / DEPOSIT,
                drawdown_a_grid(&v, grids),
            );
        }
    }
    out
}

fn save(dir: &Path, name: &str, text: &str) -> Result<()> {
    let p = dir.join(name);
    std::fs::write(&p, text).with_context(|| p.display().to_string())
}

pub fn run(args: &Args) -> Result<()> {
    std::fs::create_dir_all(&args.out)?;
    let (all, missed) = trades(args)?;
    let tab = Table::read(&args.marks)?;
    let grids = f64_from_usize(args.runs.len().max(1));
    let [last, own, after, model] = capped_not_above_model(&all)?;
    println!("walked lots, $ of all grids: last {last:.2}, own {own:.2}, after {after:.2}, model {model:.2}");
    let c = counts(&all, &tab, &missed, args.runs.len());
    print!("{c}");
    save(&args.out, "who-counts.tsv", &c)?;
    let wide = args.sizes.as_deref().map(Table::read).transpose()?;
    if let Some(w) = &wide {
        save(&args.out, "who-sizes.tsv", &sizes(w))?;
    }
    save(&args.out, "who-class.tsv", &classes(&tab))?;
    let mut lists: Vec<(&str, &Table)> = vec![("5pct", &tab)];
    if let Some(w) = &wide {
        lists.push(("2.5pct", w));
    }
    save(&args.out, "who-clock.tsv", &clock(&lists))?;
    if args.counts_only {
        return Ok(());
    }
    let worst = worst_price(&all);
    let (mut t_all, mut p_all, mut m_all) = (String::new(), String::new(), String::new());
    let taken = deposit_takes(&all);
    for (k, name) in PRICES.iter().enumerate() {
        let tag = format!("{name}{}", if k == worst { "*" } else { "" });
        for (b, (book, lots)) in [("deposit500", &taken), ("all_fills", &all)]
            .into_iter()
            .enumerate()
        {
            let v = priced(lots, k);
            let (at, head) = (format!("{tag}\t{book}"), k == 0 && b == 0);
            tagged(
                &mut t_all,
                &at,
                &tests(&v, grids, book == "all_fills"),
                head,
            );
            tagged(&mut p_all, &at, &place(&v, grids), head);
            tagged(&mut m_all, &at, &money(&v, grids), head);
        }
    }
    save(&args.out, "who-tests.tsv", &t_all)?;
    save(&args.out, "who-place.tsv", &p_all)?;
    save(&args.out, "who-money.tsv", &m_all)
}

/// A table of one price and book under the columns `price` and `book`; the header only once. `*` = the price the word is read under.
fn tagged(out: &mut String, price: &str, table: &str, head: bool) {
    let mut lines = table.lines();
    let first = lines.next().unwrap_or("");
    if head {
        let _ = writeln!(out, "price\tbook\t{first}");
    }
    for l in lines {
        let _ = writeln!(out, "{price}\t{l}");
    }
}
