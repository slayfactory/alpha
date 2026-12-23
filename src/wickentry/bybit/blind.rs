//! The blind table (PS-1513): counts only. From the engine's files it reads the coin, side, times, the order's end, the fill price (for the step) and the exit KIND; no column of money or result is opened.
//!
//! Kind of a blow: the largest move of Binance on the same coin and side within 1 s, from 60 s before to 60 s after it, the Bybit time moved by the day's clock difference (PS-1502 item 11): `own` under 2.5 %, `near`
//! 2.5 - 5 %, `both` 5 % and more. Fine = Bybit's price step of the last full day before under 0.01 % of the price; thin = the calendar day before traded under 1 M$ on Bybit (a row, out of the word).
//! The number that decides: lots a grid, `own`, fine, not thin.

use super::fetch::{symbols_of, STEP_PRINTS};
use crate::breakout::xgrid::xcols::date_of_day;
use crate::wickentry::blow::ref_print;
use crate::wickwalk::num::f64_from_i64;
use crate::wickwalk::tape::{CoinTape, DAY_MS};
use anyhow::{anyhow, Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

const NEAR_MS: i64 = 60_000;
/// the read around a blow: the window, the clock correction and the second a move is measured over
const PAD_MS: i64 = 62_000;
const OWN_UNDER: f64 = 0.025;
const BOTH_FROM: f64 = 0.05;
const THIN_USD: f64 = 1_000_000.0;
const CLOCK_MS: i64 = 30;
const FINE: f64 = 1e-4;
const PHASES: [u32; 4] = [0, 500, 250, 750];

#[derive(clap::Args, Debug)]
pub struct BlindArgs {
    /// the directory of `bybit fetch` / `bybit binance`
    #[arg(long)]
    pub dir: PathBuf,
    /// the engine's runs: `<run>/p<phase>/{fills.tsv, blow-orders.tsv}`
    #[arg(long)]
    pub run: PathBuf,
    #[arg(long)]
    pub out: PathBuf,
    /// `symbols.tsv` of `bybit universe`
    #[arg(long)]
    pub symbols: PathBuf,
    /// the Binance tick store
    #[arg(long)]
    pub binance_root: PathBuf,
    /// Binance's `days.tsv` (`sym`, `day`, `step_e8`): the step class of the coin there
    #[arg(long)]
    pub binance_days: PathBuf,
    /// Binance's stored runs of the same days (`<dir>/p<phase>/fills.tsv`): coin-days with a lot there
    #[arg(long)]
    pub binance_run: PathBuf,
}

/// A TSV with a header, read by column names.
struct Tsv {
    text: String,
    col: HashMap<String, usize>,
}

impl Tsv {
    fn open(path: &Path) -> Result<Tsv> {
        let text = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
        let col = text
            .lines()
            .next()
            .unwrap_or_default()
            .split('\t')
            .enumerate()
            .map(|(i, n)| (n.to_string(), i))
            .collect();
        Ok(Tsv { text, col })
    }

    fn rows(&self, names: &[&str]) -> Result<Vec<Vec<&str>>> {
        let idx: Vec<usize> = names
            .iter()
            .map(|n| {
                self.col
                    .get(*n)
                    .copied()
                    .ok_or_else(|| anyhow!("no column {n}"))
            })
            .collect::<Result<_>>()?;
        self.text
            .lines()
            .skip(1)
            .map(|l| {
                let f: Vec<&str> = l.split('\t').collect();
                idx.iter()
                    .map(|&i| f.get(i).copied().ok_or_else(|| anyhow!("a short row: {l}")))
                    .collect()
            })
            .collect()
    }
}

fn num<T: std::str::FromStr>(s: &str) -> Result<T> {
    s.parse().map_err(|_| anyhow!("not a number: {s}"))
}

fn at<'a>(r: &[&'a str], i: usize) -> &'a str {
    r.get(i).copied().unwrap_or("")
}

fn month(t: i64) -> String {
    date_of_day(t.div_euclid(DAY_MS))
        .get(..7)
        .unwrap_or_default()
        .to_string()
}

#[derive(Clone, Debug)]
struct Blow {
    level: u32,
    rpi: bool,
    sym: String,
    sd: i8,
    t: i64,
    price: f64,
    half: i64,
}

fn blows(path: &Path) -> Result<Vec<Blow>> {
    let t = Tsv::open(path)?;
    t.rows(&["level", "rpi", "sym", "sd", "t_ms", "price", "half_ms"])?
        .iter()
        .map(|r| {
            Ok(Blow {
                level: num(at(r, 0))?,
                rpi: at(r, 1) == "1",
                sym: at(r, 2).to_string(),
                sd: num(at(r, 3))?,
                t: num(at(r, 4))?,
                price: num(at(r, 5))?,
                half: num(at(r, 6))?,
            })
        })
        .collect()
}

/// What Binance did around one Bybit blow.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Around {
    /// the largest move against the side within 1 s, a fraction
    pub max_move: f64,
    /// the first print past half of 5 % of Binance's own first 5 % blow of the window
    pub half: Option<i64>,
    /// the price at the blow's time (the last print at or before it)
    pub price: f64,
}

/// `t`, `p` = Binance's prints around the blow; `[from, to]` = the window of the moves; `at` = the blow's time on Binance's clock.
#[must_use]
pub fn around(t: &[i64], p: &[f64], sd: f64, from: i64, to: i64, at: i64) -> Option<Around> {
    let (mut j, mut max_move, mut half) = (0usize, 0.0f64, None);
    let mut seen = false;
    for (i, (&ti, &pi)) in t.iter().zip(p).enumerate() {
        if ti > to {
            break;
        }
        let Some(k) = ref_print(t, i, 1_000, &mut j) else {
            continue;
        };
        if ti < from {
            continue;
        }
        let Some(&r) = p.get(k) else {
            continue;
        };
        seen = true;
        let m = -sd * (pi / r - 1.0);
        max_move = max_move.max(m);
        if half.is_none() && m >= BOTH_FROM {
            half = t
                .iter()
                .zip(p)
                .skip(k + 1)
                .find(|(_, &q)| -sd * (q / r - 1.0) >= BOTH_FROM / 2.0)
                .map(|(&x, _)| x);
        }
    }
    let n = t.partition_point(|&x| x <= at);
    let price = *p.get(n.checked_sub(1)?)?;
    seen.then_some(Around {
        max_move,
        half,
        price,
    })
}

/// Binance's tapes, one coin at a time, and the clock difference of each day (Bybit less Binance, ms).
struct Binance {
    root: PathBuf,
    names: BTreeMap<String, String>,
    tape: Option<(String, CoinTape)>,
    clock: HashMap<i64, i64>,
    steps: HashMap<(String, i64), i64>,
}

impl Binance {
    fn around(&mut self, sym: &str, sd: i8, t: i64) -> Result<Option<Around>> {
        let name = self
            .names
            .get(sym)
            .ok_or_else(|| anyhow!("{sym}: no Binance name"))?
            .clone();
        if self.tape.as_ref().is_none_or(|x| x.0 != name) {
            let tape = CoinTape::with_last_day(&self.root, &name, i64::MAX);
            self.tape = Some((name, tape));
        }
        let Some((_, tape)) = self.tape.as_mut() else {
            return Ok(None);
        };
        let at = t - self.clock.get(&t.div_euclid(DAY_MS)).copied().unwrap_or(0);
        let sl = tape.slice(at - NEAR_MS - PAD_MS, at + PAD_MS, at);
        let p: Vec<f64> = sl.pe8.iter().map(|&x| f64_from_i64(x) / 1e8).collect();
        Ok(around(
            &sl.t,
            &p,
            f64::from(sd),
            at - NEAR_MS,
            at + NEAR_MS,
            at,
        ))
    }

    /// Is the coin's step on Binance the day before under 0.01 % of its price there.
    fn fine(&self, sym: &str, t: i64, price: f64) -> Option<bool> {
        let name = self.names.get(sym)?;
        let day = t.div_euclid(DAY_MS);
        let step = self
            .steps
            .get(&(name.clone(), day - 1))
            .or_else(|| self.steps.get(&(name.clone(), day)))?;
        Some(f64_from_i64(*step) / 1e8 / price < FINE)
    }

    /// PS-1502 item 11: per day, the median difference of the half-way ms over common 5 % blows where it is under 30 ms.
    fn set_clock(&mut self, bybit: &[Blow]) -> Result<String> {
        let mut by_day: BTreeMap<i64, Vec<i64>> = BTreeMap::new();
        let mut all: Vec<i64> = Vec::new();
        let mut common = 0usize;
        let mut order: Vec<&Blow> = bybit.iter().filter(|b| !b.rpi && b.level == 5).collect();
        order.sort_by(|a, b| (&a.sym, a.t).cmp(&(&b.sym, b.t)));
        for b in order {
            let Some(half) = self.around(&b.sym, b.sd, b.t)?.and_then(|a| a.half) else {
                continue;
            };
            let d = b.half - half;
            common += 1;
            all.push(d);
            if d.abs() < CLOCK_MS {
                by_day.entry(b.t.div_euclid(DAY_MS)).or_default().push(d);
            }
        }
        let mut close = 0usize;
        for (day, mut v) in by_day {
            v.sort_unstable();
            close += v.len();
            if let Some(&m) = v.get(v.len() / 2) {
                self.clock.insert(day, m);
            }
        }
        let early = all.iter().filter(|&&d| d <= -CLOCK_MS).count();
        let late = all.iter().filter(|&&d| d >= CLOCK_MS).count();
        let mut days: Vec<i64> = self.clock.values().copied().collect();
        Ok(format!(
            "clock: common 5 % blows {common}, within 30 ms {close}, Bybit first by 30 ms or more {early}, Binance first {late}; median of all {} ms; days with a correction {}, median correction {} ms (Bybit less Binance)\n",
            median(&mut all),
            days.len(),
            median(&mut days)
        ))
    }
}

fn kind(a: Option<Around>) -> &'static str {
    match a {
        None => "no Binance tape",
        Some(a) if a.max_move < OWN_UNDER => "own",
        Some(a) if a.max_move < BOTH_FROM => "near",
        Some(_) => "both",
    }
}

struct Days(HashMap<(String, i64), (i64, u64, f64)>);

impl Days {
    /// Is the step of the last day before `t` with 1 000 prints (the own day's where there is none) under 0.01 % of `price`.
    fn fine(&self, sym: &str, t: i64, price: f64) -> Result<bool> {
        let day = t.div_euclid(DAY_MS);
        let get = |d: i64| self.0.get(&(sym.to_string(), d));
        let step = (day - 14..day)
            .rev()
            .filter_map(get)
            .find(|x| x.1 >= u64::try_from(STEP_PRINTS).unwrap_or(u64::MAX) && x.0 > 0)
            .or_else(|| get(day))
            .ok_or_else(|| anyhow!("{sym}: no price step on day {day}"))?
            .0;
        Ok(f64_from_i64(step) / 1e8 / price < FINE)
    }

    fn thin(&self, sym: &str, t: i64) -> bool {
        self.0
            .get(&(sym.to_string(), t.div_euclid(DAY_MS) - 1))
            .is_none_or(|x| x.2 < THIN_USD)
    }
}

fn median(v: &mut [i64]) -> String {
    v.sort_unstable();
    v.get(v.len() / 2).map_or("-".into(), i64::to_string)
}

fn pct(n: usize, of: usize) -> String {
    if of == 0 {
        return "-".into();
    }
    let p = (n * 1000 + of / 2) / of;
    format!("{}.{}", p / 10, p % 10)
}

/// Counts of one row of the blow table.
#[derive(Default)]
struct Count {
    n: usize,
    long: usize,
    fine: usize,
    thin: usize,
    kinds: BTreeMap<&'static str, usize>,
    coins: BTreeSet<String>,
}

const KINDS: [&str; 4] = ["own", "near", "both", "no Binance tape"];

fn blow_table(bybit: &[Blow], bn: &mut Binance, days: &Days) -> Result<String> {
    let mut rows: BTreeMap<(u32, bool, String), Count> = BTreeMap::new();
    let mut order: Vec<&Blow> = bybit.iter().collect();
    order.sort_by(|a, b| (&a.sym, a.t).cmp(&(&b.sym, b.t)));
    for b in order {
        let fine = days.fine(&b.sym, b.t, b.price)?;
        let thin = days.thin(&b.sym, b.t);
        let k = kind(bn.around(&b.sym, b.sd, b.t)?);
        for m in [month(b.t), "all".to_string()] {
            let c = rows.entry((b.level, b.rpi, m)).or_default();
            c.n += 1;
            c.long += usize::from(b.sd > 0);
            c.fine += usize::from(fine);
            c.thin += usize::from(thin);
            *c.kinds.entry(k).or_default() += 1;
            c.coins.insert(b.sym.clone());
        }
    }
    let mut s = String::from("level\twith_rpi\tmonth\tblows\tcontracts\tlong\tshort\tfine_step\tother_step\tunder_1m_usd\town\tnear\tboth\tno_binance_tape\n");
    for ((level, rpi, m), c) in &rows {
        let kinds: Vec<String> = KINDS
            .iter()
            .map(|k| c.kinds.get(k).copied().unwrap_or(0).to_string())
            .collect();
        writeln!(
            s,
            "{level}\t{}\t{m}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            u8::from(*rpi),
            c.n,
            c.coins.len(),
            c.long,
            c.n - c.long,
            c.fine,
            c.n - c.fine,
            c.thin,
            kinds.join("\t")
        )?;
    }
    Ok(s)
}

/// Files without the `RPI` column, and the first day one has it.
fn rpi_column(days: &Tsv) -> Result<String> {
    let (mut without, mut first) = (0usize, None::<i64>);
    let rows = days.rows(&["day", "rpi_col"])?;
    for r in &rows {
        if at(r, 1) == "1" {
            let d: i64 = num(at(r, 0))?;
            first = Some(first.map_or(d, |x| x.min(d)));
        } else {
            without += 1;
        }
    }
    Ok(format!(
        "files read {}, without the RPI column {without}, first day with it {}\n",
        rows.len(),
        first.map_or_else(|| "-".into(), date_of_day)
    ))
}

fn rpi_table(days: &Tsv) -> Result<(String, String)> {
    let mut by: BTreeMap<String, (u64, u64)> = BTreeMap::new();
    for r in days.rows(&["sym", "rows", "rpi_rows"])? {
        let c = by.entry(at(&r, 0).to_string()).or_default();
        c.0 += num::<u64>(at(&r, 1))?;
        c.1 += num::<u64>(at(&r, 2))?;
    }
    let (rows, rpi) = by
        .values()
        .fold((0u64, 0u64), |a, c| (a.0 + c.0, a.1 + c.1));
    let mut full = String::from("sym\trows\trpi_rows\trpi_pct\n");
    let mut shares: Vec<u64> = Vec::new();
    for (sym, (n, p)) in &by {
        let permille = (p * 1000).checked_div(*n).unwrap_or(0);
        shares.push(permille);
        writeln!(full, "{sym}\t{n}\t{p}\t{}.{}", permille / 10, permille % 10)?;
    }
    shares.sort_unstable();
    let q = |k: usize| {
        let v = shares
            .get((shares.len() * k / 10).min(shares.len().saturating_sub(1)))
            .copied()
            .unwrap_or(0);
        format!("{}.{}", v / 10, v % 10)
    };
    let all = (rpi * 1000).checked_div(rows).unwrap_or(0);
    let head = format!(
        "RPI rows dropped: {rpi} of {rows} ({}.{} %); by contract: median {} %, 90th percentile {} %, highest {} %\n",
        all / 10,
        all % 10,
        q(5),
        q(9),
        q(10)
    );
    Ok((head, full))
}

fn how_word(how: &str) -> &'static str {
    match how {
        "0" => "centre",
        "3" => "end of tape",
        "4" => "stop",
        "21" => "net",
        "30" => "MACD",
        "31" => "timer",
        "32" => "low",
        "33" => "target",
        _ => "other",
    }
}

/// (lots of all four grids, by key).
type Tally = BTreeMap<String, usize>;

struct Engine {
    by_phase: String,
    by_group: String,
    /// lots of all four grids that decide the word: `own`, fine step, 1 M$ and more
    deciding: usize,
}

fn count(t: &mut Tally, key: String) {
    *t.entry(key).or_default() += 1;
}

fn engine_table(
    run: &Path,
    bn: &mut Binance,
    days: &Days,
    bn_lot_days: &BTreeSet<(String, i64)>,
) -> Result<Engine> {
    let mut by_phase = String::from("phase\tkey\tcount\n");
    let mut all: Tally = BTreeMap::new();
    let mut deciding = 0usize;
    for p in PHASES {
        let dir = run.join(format!("p{p}"));
        let orders = Tsv::open(&dir.join("blow-orders.tsv"))?;
        let mut t: Tally = BTreeMap::new();
        // (coin, side) -> the blows of the filled orders, in time order
        let mut filled: HashMap<(String, i8), Vec<i64>> = HashMap::new();
        for r in orders.rows(&["coin", "sd", "t_blow_ms", "gone"])? {
            let (sym, sd) = (at(&r, 0), num::<i8>(at(&r, 1))?);
            let gone = at(&r, 3);
            count(&mut t, "engine blows (order rows)".into());
            count(&mut t, format!("order end: {gone}"));
            if gone != "not sent" {
                count(&mut t, "orders sent".into());
            }
            if gone == "filled" {
                count(&mut t, "orders filled".into());
                filled
                    .entry((sym.to_string(), sd))
                    .or_default()
                    .push(num(at(&r, 2))?);
            }
        }
        filled.values_mut().for_each(|v| v.sort_unstable());
        let fills = Tsv::open(&dir.join("fills.tsv"))?;
        for r in fills.rows(&["coin", "sd", "t_in_ms", "p_in", "how"])? {
            let (sym, sd) = (at(&r, 0), num::<i8>(at(&r, 1))?);
            let t_in: i64 = num(at(&r, 2))?;
            let blow = filled
                .get(&(sym.to_string(), sd))
                .and_then(|v| v.iter().rev().find(|&&x| x <= t_in))
                .copied();
            if blow.is_none() {
                count(&mut t, "lots with no filled order row".into());
            }
            let t_blow = blow.unwrap_or(t_in);
            let fine = days.fine(sym, t_in, num(at(&r, 3))?)?;
            let thin = days.thin(sym, t_in);
            let around = bn.around(sym, sd, t_blow)?;
            let k = kind(around);
            let step = if fine { "fine" } else { "other" };
            let usd = if thin { "under1M" } else { "1M+" };
            count(&mut t, "lots".into());
            count(&mut t, format!("lots step={step}"));
            count(&mut t, format!("lots turnover={usd}"));
            count(
                &mut t,
                format!("lots side={}", if sd > 0 { "long" } else { "short" }),
            );
            count(&mut t, format!("lots month={} step={step}", month(t_in)));
            count(
                &mut t,
                format!("exit {} ({})", at(&r, 4), how_word(at(&r, 4))),
            );
            count(&mut t, format!("lots kind={k} step={step} turnover={usd}"));
            let bn_step = match around.and_then(|a| bn.fine(sym, t_blow, a.price)) {
                Some(true) => "fine",
                Some(false) => "other",
                None => "unknown",
            };
            count(
                &mut t,
                format!("lots kind={k} step={step} binance_step={bn_step}"),
            );
            if k == "own" {
                let day = t_in.div_euclid(DAY_MS);
                let name = bn.names.get(sym).cloned().unwrap_or_default();
                if !bn_lot_days.contains(&(name, day)) {
                    count(
                        &mut t,
                        format!("own lots on coin-days without a Binance lot step={step}"),
                    );
                }
                if fine && !thin {
                    deciding += 1;
                }
            }
        }
        for (k, v) in &t {
            writeln!(by_phase, "{p}\t{k}\t{v}")?;
            *all.entry(k.clone()).or_default() += v;
        }
    }
    let mut by_group = String::from("key\tfour_grids\ta_grid\n");
    for (k, v) in &all {
        writeln!(by_group, "{k}\t{v}\t{}.{:02}", v / 4, v % 4 * 25)?;
    }
    Ok(Engine {
        by_phase,
        by_group,
        deciding,
    })
}

/// `alpha-wickentry bybit blind`.
pub fn run(a: &BlindArgs) -> Result<()> {
    let bybit = blows(&a.dir.join("levels.tsv"))?;
    let days_tsv = Tsv::open(&a.dir.join("days.tsv"))?;
    let mut days = HashMap::new();
    for r in days_tsv.rows(&["sym", "day", "step_e8", "prints", "usd"])? {
        days.insert(
            (at(&r, 0).to_string(), num(at(&r, 1))?),
            (num(at(&r, 2))?, num(at(&r, 3))?, num(at(&r, 4))?),
        );
    }
    let days = Days(days);
    let bn_days = Tsv::open(&a.binance_days)?;
    let mut steps = HashMap::new();
    for r in bn_days.rows(&["sym", "day", "step_e8"])? {
        steps.insert((at(&r, 0).to_string(), num(at(&r, 1))?), num(at(&r, 2))?);
    }
    let mut lot_days = BTreeSet::new();
    for p in PHASES {
        let fills = Tsv::open(&a.binance_run.join(format!("p{p}")).join("fills.tsv"))?;
        for r in fills.rows(&["coin", "t_in_ms"])? {
            lot_days.insert((
                at(&r, 0).to_string(),
                num::<i64>(at(&r, 1))?.div_euclid(DAY_MS),
            ));
        }
    }
    let mut bn = Binance {
        root: a.binance_root.clone(),
        names: symbols_of(&a.symbols)?,
        tape: None,
        clock: HashMap::new(),
        steps,
    };
    fs::create_dir_all(&a.out)?;
    let clock = bn.set_clock(&bybit)?;
    let (rpi_head, rpi_full) = rpi_table(&days_tsv)?;
    let column = rpi_column(&days_tsv)?;
    let blows = blow_table(&bybit, &mut bn, &days)?;
    let engine = engine_table(&a.run, &mut bn, &days, &lot_days)?;
    let head = format!(
        "DECIDING: lots a grid, kind own, fine step, 1 M$ and more: {}.{:02} (the word is not read under 100 on all days)\n",
        engine.deciding / 4,
        engine.deciding % 4 * 25
    );
    let summary = format!(
        "{head}{rpi_head}{column}{clock}\n{blows}\n{}",
        engine.by_group
    );
    fs::write(a.out.join("summary.tsv"), &summary)?;
    fs::write(a.out.join("rpi.tsv"), rpi_full)?;
    fs::write(a.out.join("lots-by-grid.tsv"), &engine.by_phase)?;
    println!("{summary}");
    Ok(())
}
