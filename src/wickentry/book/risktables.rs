//! `book risk`: the reading of the risk run (`risk-reward-prereg.md` § 3 - § 5) from the engine's `rr-positions.tsv`, `rr-lots.tsv`, `rr-cells.tsv`
//! (one run directory a grid) and, with `--real`, the walk table of `book walk`. Tables only, no verdict. Owner: «соответствующий риску профит должен быть» · «чтобы например мы
//! тратили при этом стопе 1 или 2% а зарабатывали в два раза больше» · «лонги надо отделить от шортов» · «в анализе используй мпп и мпу тоже».
//!
//! Unit: $ on one 500 $ deposit, the sum of the grids / their number; counts too. A trade is a position; one still open at the end of its tape is
//! counted apart. R of a position = its $ / (its size x (stop + both fees)). Months are GMT+4 of the close (the engine's), 3-day blocks are of the
//! open (the reader's). The bar of § 5 stands as columns.

use anyhow::{ensure, Context, Result};
use chrono::Datelike;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use super::read::{boot, drawdown_of, quantile, sup_t, DAY_MS, GMT4_MS, ORIGIN_MS};
use super::tsv;
use super::walk::{MAKER_BPS, TAKER_BPS};

const DEPOSIT: f64 = 500.0;
/// both fees of a lot, a fraction (the engine's `lot_usd`)
const FEES: f64 = (MAKER_BPS + TAKER_BPS) / 1e4;
/// «-1 R or worse» as the engine's buckets cut it
const LOST_FULL: f64 = -0.95;
const BEST_COINS: usize = 3;
const BEST_TRADES: usize = 10;
/// gate (e): a cell with more of its exits unknown gets no real-book label
const UNKNOWN_LIMIT: f64 = 0.05;
const SIDES: [(&str, i8); 3] = [("all", 0), ("long", 1), ("short", -1)];
/// the touch columns of `rr-positions.tsv` and their names here
const TOUCHES: [(&str, &str); 7] = [
    ("t_m1_ms", "m1"),
    ("t_m05_ms", "m05"),
    ("t_back0_ms", "back0"),
    ("t_p05_ms", "p05"),
    ("t_p1_ms", "p1"),
    ("t_p2_ms", "p2"),
    ("t_p3_ms", "p3"),
];

#[path = "followtables.rs"]
pub mod follow;

pub struct Args {
    pub runs: Vec<PathBuf>,
    pub real: Vec<PathBuf>,
    /// `cells-rr.names`: names, and what a neighbour is
    pub names: Option<PathBuf>,
    pub out: PathBuf,
    /// `s,b`: ids or names
    pub pairs: Vec<String>,
    pub need: Vec<String>,
    /// 0 = no bands
    pub draws: usize,
    pub seed: u64,
    pub threads: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum End {
    Target,
    Stop,
    /// the break with the position in plus (`b`) / after the touch
    MacdAfter,
    Tape,
    Other,
}

#[derive(Clone, Debug)]
struct Pos {
    cell: u32,
    phase: String,
    job: String,
    coin: String,
    pos: String,
    sd: i8,
    t_open: i64,
    t_close: i64,
    /// GMT+4 month of the close, `yyyymm`
    month: u32,
    /// the stop, a fraction of the price
    r: f64,
    end: End,
    size: f64,
    /// $ at the model price and through the book
    model: f64,
    real: f64,
    /// the share of the planned size the 500 $ account gave (0 = refused)
    share: f64,
    mfe_r: f64,
    mae_r: f64,
    touch: [bool; TOUCHES.len()],
    exits: u32,
    unknown: u32,
}

/// (account, price)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct View {
    capped: bool,
    real: bool,
}

impl View {
    fn account(self) -> &'static str {
        if self.capped {
            "capped"
        } else {
            "planned"
        }
    }

    fn price(self) -> &'static str {
        if self.real {
            "real"
        } else {
            "model"
        }
    }

    fn share(self, p: &Pos) -> f64 {
        if self.capped {
            p.share
        } else {
            1.0
        }
    }

    fn usd(self, p: &Pos) -> f64 {
        let v = if self.real { p.real } else { p.model };
        v * self.share(p)
    }

    fn r_of(self, p: &Pos) -> f64 {
        let v = if self.real { p.real } else { p.model };
        let planned = p.size * (p.r + FEES);
        if planned > 0.0 {
            // to 1e-9, so that a trade of exactly 2 R stands on the edge of its bucket
            (v / planned * 1e9).round() / 1e9
        } else {
            0.0
        }
    }

    fn taken(self, p: &Pos) -> bool {
        self.share(p) > 0.0
    }
}

/// The account of `planned` sizes or what is left of 500 $, positions in the order given (the engine's: opening time, coin, job, pos), first
/// come first served; `q` = percent of the deposit a position may lose (`rq`, 0 = no account). The rule of `rr_tables::trades`.
fn grant(ps: &mut [Pos], q: f64) {
    if q <= 0.0 {
        return;
    }
    // (close time, $ held)
    let mut held: Vec<(i64, f64)> = Vec::new();
    for p in ps {
        held.retain(|h| h.0 > p.t_open);
        let used: f64 = held.iter().map(|h| h.1).sum();
        let plan = if p.r > 0.0 {
            (DEPOSIT * q / 100.0 / (p.r + FEES))
                .min(DEPOSIT)
                .max(p.size)
        } else {
            p.size
        };
        let got = plan.min((DEPOSIT - used).max(0.0));
        if got > 1e-9 && plan > 0.0 {
            p.share = got / plan;
            held.push((p.t_close, got));
        } else {
            p.share = 0.0;
        }
    }
}

type PosKey = (u32, String, String, String, String);

#[derive(Default, Clone, Copy)]
struct Real {
    real: f64,
    model: f64,
    exits: u32,
    unknown: u32,
}

/// The walk table(s): a position's $ through the book; a lot's several rows (parts) are summed, an unknown book keeps the model price.
fn read_walk(path: &Path) -> Result<HashMap<PosKey, Real>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(
        &head,
        [
            "cell",
            "phase",
            "job",
            "coin",
            "pos",
            "status",
            "real_net_usd",
            "net_usd",
        ],
    )?;
    let mut out: HashMap<PosKey, Real> = HashMap::new();
    for line in lines {
        let line = line?;
        let [cell, phase, job, coin, pos, status, real, model] = tsv::fields(&line, &at)?;
        let model: f64 = tsv::parse(model)?;
        let e = out
            .entry((
                tsv::parse(cell)?,
                phase.into(),
                job.into(),
                coin.into(),
                pos.into(),
            ))
            .or_default();
        e.model += model;
        e.real += if status == "walked" {
            tsv::parse(real)?
        } else {
            model
        };
        if status != "zero_leg" {
            e.exits += 1;
            e.unknown += u32::from(status != "walked" && status != "maker");
        }
    }
    Ok(out)
}

/// A row of the engine's `rr-cells.tsv` (accounts `planned` and `capped`).
struct EngineRow {
    cell: u32,
    phase: String,
    capped: bool,
    side: i8,
    /// `yyyymm`, 0 = all
    month: u32,
    trades: usize,
    wins: usize,
    net_usd: f64,
    open_n: usize,
    open_usd: f64,
    refused: usize,
    cut: usize,
    q: f64,
}

fn read_engine(path: &Path) -> Result<Vec<EngineRow>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(
        &head,
        [
            "cell",
            "phase",
            "account",
            "side",
            "month",
            "trades",
            "wins",
            "net_usd",
            "open_end",
            "open_end_usd",
            "refused",
            "cut",
            "planned_q",
        ],
    )?;
    let mut out = Vec::new();
    for line in lines {
        let line = line?;
        let [cell, phase, account, side, month, trades, wins, net, open_n, open_usd, refused, cut, q] =
            tsv::fields(&line, &at)?;
        let capped = match account {
            "planned" => false,
            "capped" => true,
            _ => continue,
        };
        out.push(EngineRow {
            cell: tsv::parse(cell)?,
            phase: phase.into(),
            capped,
            side: SIDES
                .iter()
                .find(|s| s.0 == side)
                .with_context(|| format!("side {side}"))?
                .1,
            month: match month {
                "all" => 0,
                m => tsv::parse(&m.replace('-', ""))?,
            },
            trades: tsv::parse(trades)?,
            wins: tsv::parse(wins)?,
            net_usd: tsv::parse(net)?,
            open_n: tsv::parse(open_n)?,
            open_usd: tsv::parse(open_usd)?,
            refused: tsv::parse(refused)?,
            cut: tsv::parse(cut)?,
            q: tsv::parse(q)?,
        });
    }
    Ok(out)
}

/// (first fill, last exit) of every position, from the lots table.
fn read_times(path: &Path) -> Result<HashMap<PosKey, (i64, i64)>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(
        &head,
        ["cell", "phase", "job", "coin", "pos", "t_in_ms", "t_out_ms"],
    )?;
    let mut out: HashMap<PosKey, (i64, i64)> = HashMap::new();
    for line in lines {
        let line = line?;
        let [cell, phase, job, coin, pos, t_in, t_out] = tsv::fields(&line, &at)?;
        let (t_in, t_out): (i64, i64) = (tsv::parse(t_in)?, tsv::parse(t_out)?);
        let e = out
            .entry((
                tsv::parse(cell)?,
                phase.into(),
                job.into(),
                coin.into(),
                pos.into(),
            ))
            .or_insert((t_in, t_out));
        e.0 = e.0.min(t_in);
        e.1 = e.1.max(t_out);
    }
    Ok(out)
}

struct Run {
    /// in the engine's order
    positions: Vec<Pos>,
    engine: Vec<EngineRow>,
    /// the engine's `granted` of every position
    granted: Vec<f64>,
}

fn read_run(dir: &Path) -> Result<Run> {
    let engine = read_engine(&dir.join("rr-cells.tsv"))?;
    let times = read_times(&dir.join("rr-lots.tsv"))?;
    let (head, lines) = tsv::open(&dir.join("rr-positions.tsv"))?;
    let at = tsv::places(
        &head,
        [
            "cell", "phase", "job", "coin", "pos", "side", "r_pct", "end", "size_usd", "mfe_r",
            "mae_r", "net_usd", "granted",
        ],
    )?;
    let touch_at = tsv::places(&head, TOUCHES.map(|t| t.0))?;
    let (mut positions, mut granted) = (Vec::new(), Vec::new());
    for line in lines {
        let line = line?;
        let [cell, phase, job, coin, pos, side, r, end, size, mfe, mae, net, share] =
            tsv::fields(&line, &at)?;
        let cell: u32 = tsv::parse(cell)?;
        let key: PosKey = (cell, phase.into(), job.into(), coin.into(), pos.into());
        let &(t_open, t_close) = times
            .get(&key)
            .with_context(|| format!("no lot of the position {key:?} in {}", dir.display()))?;
        // the engine wins by its unrounded net: a `0.0000` without a minus was above zero
        let mut model: f64 = tsv::parse(net)?;
        if model == 0.0 && model.is_sign_positive() {
            model = f64::MIN_POSITIVE;
        }
        let touch = tsv::fields(&line, &touch_at)?.map(|v| !v.is_empty());
        granted.push(tsv::parse(share)?);
        let (_, phase, job, coin, pos) = key;
        positions.push(Pos {
            cell,
            phase,
            job,
            coin,
            pos,
            sd: if side == "long" { 1 } else { -1 },
            t_open,
            t_close,
            month: month_of(t_close),
            r: tsv::parse::<f64>(r)? / 100.0,
            end: match end {
                "target" => End::Target,
                "stop" => End::Stop,
                "macd_after" => End::MacdAfter,
                "end" => End::Tape,
                _ => End::Other,
            },
            size: tsv::parse(size)?,
            model,
            real: model,
            share: 1.0,
            mfe_r: tsv::parse(mfe)?,
            mae_r: tsv::parse(mae)?,
            touch,
            exits: 0,
            unknown: 0,
        });
    }
    Ok(Run {
        positions,
        engine,
        granted,
    })
}

#[derive(Clone, Debug)]
struct Name {
    name: String,
    entry: String,
    form: String,
    stop: String,
    k: String,
    macd: String,
    steps: String,
}

fn read_names(path: &Path) -> Result<BTreeMap<u32, Name>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(
        &head,
        [
            "cell", "name", "entry", "form", "stop", "K", "macd", "steps",
        ],
    )?;
    let mut out = BTreeMap::new();
    for line in lines {
        let line = line?;
        let [cell, name, entry, form, stop, k, macd, steps] = tsv::fields(&line, &at)?;
        out.insert(
            tsv::parse(cell)?,
            Name {
                name: name.into(),
                entry: entry.into(),
                form: form.into(),
                stop: stop.into(),
                k: k.into(),
                macd: macd.into(),
                steps: steps.into(),
            },
        );
    }
    Ok(out)
}

/// The stop of a names row as (family, value): a percent of the price, or a share of the move (`0.15 x move, ..`; its limits follow the target).
fn stop_of(s: &str) -> Option<(u8, f64)> {
    if let Some((share, _)) = s.split_once(" x move") {
        share.parse().ok().map(|v| (1, v))
    } else {
        s.strip_suffix('%')?.parse().ok().map(|v| (0, v))
    }
}

/// The 5 % stop is a control row, no neighbour.
fn control(stop: (u8, f64)) -> bool {
    stop.0 == 0 && stop.1 >= 5.0
}

/// The cells next to `cell`: one step of the stop with the same target, one step of the target with the same stop.
fn neighbours(names: &BTreeMap<u32, Name>, cell: u32) -> Vec<u32> {
    let Some(me) = names.get(&cell) else {
        return Vec::new();
    };
    let Some(stop) = stop_of(&me.stop) else {
        return Vec::new();
    };
    let kin = |n: &Name| {
        (&n.entry, &n.form, &n.macd, &n.steps) == (&me.entry, &me.form, &me.macd, &me.steps)
    };
    // (value, cell) along one axis
    let mut stops: Vec<(f64, u32)> = Vec::new();
    let mut targets: Vec<(f64, u32)> = Vec::new();
    let my_k: Option<f64> = me.k.parse().ok();
    for (&id, n) in names.iter().filter(|&(&id, n)| id != cell && kin(n)) {
        let Some(s) = stop_of(&n.stop) else { continue };
        if n.k == me.k && s.0 == stop.0 && !control(s) {
            stops.push((s.1, id));
        }
        if s == stop {
            if let (Some(_), Ok(k)) = (my_k, n.k.parse::<f64>()) {
                targets.push((k, id));
            }
        }
    }
    let mut out = Vec::new();
    for (mut axis, at) in [(stops, Some(stop.1)), (targets, my_k)] {
        let Some(at) = at else { continue };
        axis.sort_by(|a, b| a.0.total_cmp(&b.0));
        out.extend(axis.iter().rev().find(|v| v.0 < at).map(|v| v.1));
        out.extend(axis.iter().find(|v| v.0 > at).map(|v| v.1));
    }
    out
}

fn float(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

fn seconds(ms: i64) -> f64 {
    f64::from(u32::try_from(ms).unwrap_or(u32::MAX)) / 1000.0
}

fn mean(v: &[f64]) -> f64 {
    if v.is_empty() {
        f64::NAN
    } else {
        v.iter().sum::<f64>() / float(v.len())
    }
}

fn sorted(mut v: Vec<f64>) -> Vec<f64> {
    v.sort_by(f64::total_cmp);
    v
}

/// GMT+4 month as `yyyymm`: computed once a position, the engine check reads it millions of times.
fn month_of(ms: i64) -> u32 {
    chrono::DateTime::from_timestamp_millis(ms + GMT4_MS).map_or(0, |d| {
        u32::try_from(d.year()).unwrap_or(0) * 100 + d.month()
    })
}

fn month_name(month: u32) -> String {
    format!("{}-{:02}", month / 100, month % 100)
}

fn block_of(t: i64) -> i64 {
    (t - ORIGIN_MS).div_euclid(3 * DAY_MS)
}

/// A table row: (column, value).
type Line = Vec<(String, String)>;

fn put(line: &mut Line, name: impl Into<String>, v: impl std::fmt::Display) {
    line.push((name.into(), v.to_string()));
}

/// A number to 4 decimals, `-` when there is none.
fn num(line: &mut Line, name: impl Into<String>, v: f64) {
    let text = if v.is_finite() {
        // the sum of nothing is -0.0
        format!("{:.4}", v + 0.0)
    } else {
        "-".to_string()
    };
    line.push((name.into(), text));
}

fn table(lines: &[Line]) -> String {
    let mut out = String::new();
    if let Some(first) = lines.first() {
        let head: Vec<&str> = first.iter().map(|c| c.0.as_str()).collect();
        let _ = writeln!(out, "{}", head.join("\t"));
    }
    for l in lines {
        let vals: Vec<&str> = l.iter().map(|c| c.1.as_str()).collect();
        let _ = writeln!(out, "{}", vals.join("\t"));
    }
    out
}

/// What every table is read with.
struct Ctx {
    grids: f64,
    /// the first 3-day block and their number
    first: i64,
    blocks: usize,
    draws: usize,
    seed: u64,
}

impl Ctx {
    /// Sums per 3-day block, all grids inside, of (opening time, $).
    fn by_block(&self, v: impl Iterator<Item = (i64, f64)>) -> Vec<f64> {
        let mut out = vec![0.0; self.blocks];
        for (t, usd) in v {
            let i = usize::try_from(block_of(t) - self.first).unwrap_or(0);
            if let Some(b) = out.get_mut(i) {
                *b += usd / self.grids;
            }
        }
        out
    }

    /// (2.5 %, 97.5 %, standard error); none without draws.
    fn band(&self, blocks: &[f64]) -> (f64, f64, f64) {
        if self.draws == 0 || blocks.is_empty() {
            (f64::NAN, f64::NAN, f64::NAN)
        } else {
            boot(blocks, self.draws, self.seed)
        }
    }

    fn per_grid(&self, n: usize) -> f64 {
        float(n) / self.grids
    }
}

/// One (cell, side) of one view: its columns, what the widened band and the bar need.
struct Level {
    cell: u32,
    side: &'static str,
    line: Line,
    blocks: Vec<f64>,
    usd: f64,
    se: f64,
    ratio_r: f64,
    no_best3: f64,
}

fn of_side(ps: &[Pos], sd: i8) -> impl Iterator<Item = &Pos> {
    ps.iter().filter(move |p| sd == 0 || p.sd == sd)
}

/// The trades of a view: taken by the account and closed.
fn closed(ps: &[Pos], sd: i8, view: View) -> Vec<&Pos> {
    of_side(ps, sd)
        .filter(|p| view.taken(p) && p.end != End::Tape)
        .collect()
}

fn level(ctx: &Ctx, cell: u32, ps: &[Pos], side: (&'static str, i8), view: View) -> Level {
    let t = closed(ps, side.1, view);
    let g = ctx.grids;
    let usd: Vec<f64> = t.iter().map(|p| view.usd(p)).collect();
    let total = usd.iter().sum::<f64>() / g;
    let blocks = ctx.by_block(t.iter().zip(&usd).map(|(p, &u)| (p.t_open, u)));
    let (lo, hi, se) = ctx.band(&blocks);
    let mut l = Line::new();
    num(&mut l, "usd", total);
    num(&mut l, "lo", lo);
    num(&mut l, "hi", hi);
    num(&mut l, "se28", 2.8 * se);
    num(&mut l, "trades", ctx.per_grid(t.len()));
    let refused = of_side(ps, side.1).filter(|p| !view.taken(p)).count();
    let cut = of_side(ps, side.1)
        .filter(|p| view.taken(p) && view.share(p) < 1.0 - 1e-9)
        .count();
    let open: Vec<&Pos> = of_side(ps, side.1)
        .filter(|p| view.taken(p) && p.end == End::Tape)
        .collect();
    num(&mut l, "refused", ctx.per_grid(refused));
    num(&mut l, "cut", ctx.per_grid(cut));
    num(&mut l, "open_end", ctx.per_grid(open.len()));
    num(
        &mut l,
        "open_end_usd",
        open.iter().map(|p| view.usd(p)).sum::<f64>() / g,
    );
    let wins: Vec<&&Pos> = t.iter().filter(|p| view.usd(p) > 0.0).collect();
    let losses: Vec<&&Pos> = t.iter().filter(|p| view.usd(p) <= 0.0).collect();
    num(&mut l, "win_share", float(wins.len()) / float(t.len()));
    let usd_of = |v: &[&&Pos]| mean(&v.iter().map(|p| view.usd(p)).collect::<Vec<_>>());
    let r_of = |v: &[&&Pos]| mean(&v.iter().map(|p| view.r_of(p)).collect::<Vec<_>>());
    let (win_usd, loss_usd) = (usd_of(&wins), usd_of(&losses));
    let (win_r, loss_r) = (r_of(&wins), r_of(&losses));
    let ratio_r = win_r / -loss_r;
    num(&mut l, "mean_win_usd", win_usd);
    num(&mut l, "mean_loss_usd", loss_usd);
    num(&mut l, "ratio_usd", win_usd / -loss_usd);
    num(&mut l, "mean_win_r", win_r);
    num(&mut l, "mean_loss_r", loss_r);
    num(&mut l, "ratio_r", ratio_r);
    let count = |v: &[&&Pos], lo: f64, hi: f64| {
        ctx.per_grid(
            v.iter()
                .filter(|p| view.r_of(p) > lo && view.r_of(p) <= hi)
                .count(),
        )
    };
    let inf = f64::INFINITY;
    num(&mut l, "lost_1r_or_worse", count(&losses, -inf, LOST_FULL));
    num(&mut l, "lost_half_to_1r", count(&losses, LOST_FULL, -0.5));
    num(&mut l, "lost_under_half_r", count(&losses, -0.5, inf));
    for (name, a, b) in [
        ("won_0_1r", -inf, 1.0),
        ("won_1_2r", 1.0, 2.0),
        ("won_2_3r", 2.0, 3.0),
        ("won_3_5r", 3.0, 5.0),
        ("won_5r", 5.0, inf),
    ] {
        num(&mut l, name, count(&wins, a, b));
    }
    let mfe = sorted(t.iter().map(|p| p.mfe_r).collect());
    let mae = sorted(t.iter().map(|p| p.mae_r).collect());
    num(&mut l, "mfe_r_mean", mean(&mfe));
    num(&mut l, "mfe_r_median", quantile(&mfe, 500));
    num(&mut l, "mfe_r_p95", quantile(&mfe, 950));
    num(&mut l, "mae_r_mean", mean(&mae));
    num(&mut l, "mae_r_median", quantile(&mae, 500));
    // 95 % of the trades went no further against than this
    num(&mut l, "mae_r_p95", quantile(&mae, 50));
    num(
        &mut l,
        "mae_r_worst",
        mae.first().copied().unwrap_or(f64::NAN),
    );
    for (name, v) in [("win", &wins), ("loss", &losses)] {
        let hold = sorted(v.iter().map(|p| seconds(p.t_close - p.t_open)).collect());
        num(&mut l, format!("hold_{name}_mean_s"), mean(&hold));
        num(
            &mut l,
            format!("hold_{name}_median_s"),
            quantile(&hold, 500),
        );
        num(&mut l, format!("hold_{name}_p95_s"), quantile(&hold, 950));
        num(
            &mut l,
            format!("hold_{name}_longest_s"),
            hold.last().copied().unwrap_or(f64::NAN),
        );
    }
    // gate (d): the loss of the trades that left by the stop, % of the deposit
    for real in [false, true] {
        let v = View { real, ..view };
        let dep: Vec<f64> = t
            .iter()
            .filter(|p| p.end == End::Stop)
            .map(|p| -v.usd(p) / DEPOSIT * 100.0)
            .collect();
        if !real {
            num(&mut l, "stops", ctx.per_grid(dep.len()));
        }
        num(&mut l, format!("stop_dep_{}_mean", v.price()), mean(&dep));
        num(
            &mut l,
            format!("stop_dep_{}_worst", v.price()),
            dep.iter().copied().fold(f64::NAN, f64::max),
        );
    }
    let exits: u32 = t.iter().map(|p| p.exits).sum();
    let unknown: u32 = t.iter().map(|p| p.unknown).sum();
    put(&mut l, "exits", exits);
    put(&mut l, "unknown_exits", unknown);
    num(
        &mut l,
        "unknown_share",
        f64::from(unknown) / f64::from(exits),
    );
    let mut coins: BTreeMap<&str, f64> = BTreeMap::new();
    for (p, u) in t.iter().zip(&usd) {
        *coins.entry(&p.coin).or_default() += u;
    }
    let mut coins: Vec<f64> = coins.into_values().collect();
    coins.sort_by(|a, b| b.total_cmp(a));
    let no_best3 = coins.iter().skip(BEST_COINS).sum::<f64>() / g;
    num(&mut l, "no_best3coins_usd", no_best3);
    let mut by_grid: BTreeMap<&str, Vec<(i64, f64)>> = BTreeMap::new();
    for (p, &u) in t.iter().zip(&usd) {
        by_grid.entry(&p.phase).or_default().push((p.t_close, u));
    }
    let best10 = by_grid
        .values()
        .map(|v| {
            let mut u: Vec<f64> = v.iter().map(|v| v.1).collect();
            u.sort_by(|a, b| b.total_cmp(a));
            u.iter().take(BEST_TRADES).sum::<f64>()
        })
        .sum::<f64>()
        / g;
    num(&mut l, "best10_usd", best10);
    num(&mut l, "best10_share", best10 / total);
    num(&mut l, "no_best10_usd", total - best10);
    let falls: Vec<f64> = by_grid
        .into_values()
        .map(|mut v| drawdown_of(&mut v).0)
        .collect();
    num(&mut l, "dd_usd_mean", falls.iter().sum::<f64>() / g);
    num(
        &mut l,
        "dd_usd_worst",
        falls.iter().copied().fold(0.0, f64::max),
    );
    Level {
        cell,
        side: side.0,
        line: l,
        blocks,
        usd: total,
        se,
        ratio_r,
        no_best3,
    }
}

/// `f` over `items` on `threads` threads, results in the order of the items.
pub(super) fn par_map<T: Sync, R: Send>(
    items: &[T],
    threads: usize,
    f: impl Fn(&T) -> R + Sync,
) -> Vec<R> {
    let chunk = items.len().div_ceil(threads.max(1)).max(1);
    let f = &f;
    std::thread::scope(|s| {
        let parts: Vec<_> = items
            .chunks(chunk)
            .map(|c| s.spawn(move || c.iter().map(f).collect::<Vec<R>>()))
            .collect();
        parts
            .into_iter()
            .flat_map(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e)))
            .collect()
    })
}

/// (exits, of them without a real price) of the positions.
fn exits<'a>(ps: impl Iterator<Item = &'a Pos>) -> (u64, u64) {
    ps.fold((0, 0), |a, p| {
        (a.0 + u64::from(p.exits), a.1 + u64::from(p.unknown))
    })
}

fn share_of((exits, unknown): (u64, u64)) -> f64 {
    let float = |n: u64| f64::from(u32::try_from(n).unwrap_or(u32::MAX));
    float(unknown) / float(exits)
}

/// May the rows of these cells be read as the real book's: `-` for the model price, `no` when one of them is over the limit of gate (e).
fn real_label(view: View, cells: &[&[Pos]]) -> &'static str {
    if !view.real {
        "-"
    } else if cells
        .iter()
        .any(|ps| share_of(exits(ps.iter())) > UNKNOWN_LIMIT)
    {
        "no"
    } else {
        "yes"
    }
}

/// The levels of one view with the widened band and the bar of § 5.
fn levels(
    ctx: &Ctx,
    cells: &BTreeMap<u32, Vec<Pos>>,
    names: &BTreeMap<u32, Name>,
    view: View,
    threads: usize,
) -> (Vec<Line>, f64) {
    let ids: Vec<u32> = cells.keys().copied().collect();
    let all: Vec<Level> = par_map(&ids, threads, |&cell| {
        let ps = cells.get(&cell).map(Vec::as_slice).unwrap_or_default();
        SIDES.map(|side| level(ctx, cell, ps, side, view))
    })
    .into_iter()
    .flatten()
    .collect();
    let wide = if ctx.draws == 0 {
        f64::NAN
    } else {
        let rows: Vec<Vec<f64>> = all.iter().map(|l| l.blocks.clone()).collect();
        sup_t(&rows, ctx.draws, ctx.seed)
    };
    let usd: HashMap<(u32, &str), f64> = all.iter().map(|l| ((l.cell, l.side), l.usd)).collect();
    let lines = all
        .iter()
        .map(|l| {
            let mut line = Line::new();
            put(&mut line, "account", view.account());
            put(&mut line, "price", view.price());
            put(&mut line, "cell", l.cell);
            put(
                &mut line,
                "name",
                names.get(&l.cell).map_or("-", |n| n.name.as_str()),
            );
            put(&mut line, "side", l.side);
            line.extend(l.line.iter().cloned());
            let (lo, hi) = (l.usd - wide * l.se, l.usd + wide * l.se);
            num(&mut line, "wide_lo", lo);
            num(&mut line, "wide_hi", hi);
            let near: Vec<(u32, f64)> = neighbours(names, l.cell)
                .into_iter()
                .filter_map(|n| usd.get(&(n, l.side)).map(|&u| (n, u)))
                .collect();
            let same = !near.is_empty()
                && near
                    .iter()
                    .all(|n| (n.1 > 0.0) == (l.usd > 0.0) && n.1 != 0.0);
            let listed: Vec<String> = near
                .iter()
                .map(|(n, u)| format!("{n}{}", if *u > 0.0 { "+" } else { "-" }))
                .collect();
            put(
                &mut line,
                "neighbours",
                if listed.is_empty() {
                    "-".to_string()
                } else {
                    listed.join(",")
                },
            );
            let bar = [
                lo > 0.0,
                l.ratio_r >= 1.5,
                l.no_best3 > 0.0,
                same && l.usd > 0.0,
            ];
            for (name, ok) in ["bar_wide", "bar_ratio", "bar_no_best3", "bar_neighbours"]
                .into_iter()
                .zip(bar)
            {
                put(&mut line, name, u8::from(ok));
            }
            let ps = cells.get(&l.cell).map(Vec::as_slice).unwrap_or_default();
            let label = real_label(view, &[ps]);
            put(&mut line, "real_label", label);
            // without a label the numbers stand and the bar is not read
            if label == "no" {
                put(&mut line, "passes", "");
            } else {
                put(&mut line, "passes", u8::from(bar.iter().all(|&b| b)));
            }
            line
        })
        .collect();
    (lines, wide)
}

fn months(ctx: &Ctx, cells: &BTreeMap<u32, Vec<Pos>>, view: View, threads: usize) -> Vec<Line> {
    let ids: Vec<u32> = cells.keys().copied().collect();
    par_map(&ids, threads, |&cell| {
        let ps = cells.get(&cell).map(Vec::as_slice).unwrap_or_default();
        let mut out = Vec::new();
        for (side, sd) in SIDES {
            let mut by: BTreeMap<u32, Vec<&Pos>> = BTreeMap::new();
            for p in closed(ps, sd, view) {
                by.entry(p.month).or_default().push(p);
            }
            for (m, t) in by {
                let mut l = Line::new();
                put(&mut l, "account", view.account());
                put(&mut l, "price", view.price());
                put(&mut l, "cell", cell);
                put(&mut l, "side", side);
                put(&mut l, "month", month_name(m));
                num(&mut l, "trades", ctx.per_grid(t.len()));
                num(
                    &mut l,
                    "usd",
                    t.iter().map(|p| view.usd(p)).sum::<f64>() / ctx.grids,
                );
                let wins: Vec<f64> = t
                    .iter()
                    .filter(|p| view.usd(p) > 0.0)
                    .map(|p| view.r_of(p))
                    .collect();
                let losses: Vec<f64> = t
                    .iter()
                    .filter(|p| view.usd(p) <= 0.0)
                    .map(|p| view.r_of(p))
                    .collect();
                num(&mut l, "win_share", float(wins.len()) / float(t.len()));
                num(&mut l, "mean_win_r", mean(&wins));
                num(&mut l, "mean_loss_r", mean(&losses));
                out.push(l);
            }
        }
        out
    })
    .into_iter()
    .flatten()
    .collect()
}

/// One trade of a paired difference: the same fill in both cells.
type PairKey<'a> = (&'a str, &'a str, &'a str, i8, i64);

fn pair_key(p: &Pos) -> PairKey<'_> {
    (&p.phase, &p.job, &p.coin, p.sd, p.t_open)
}

/// The four lines of MAIN 1; a pair is in exactly one. 0: the stop at -1 R of `b` became smaller in `s`; 1: the break in plus below +1 R of `b`
/// that `s` holds longer; 2: the winner of 1 R and more that `s` shook out (left earlier with less); 3: the rest.
fn line_of(s: &Pos, b: &Pos, view: View) -> usize {
    let (rs, rb) = (view.r_of(s), view.r_of(b));
    if b.end == End::Stop && rb <= LOST_FULL && rs > rb {
        0
    } else if b.end == End::MacdAfter && rb > 0.0 && rb < 1.0 && s.t_close > b.t_close {
        1
    } else if rb >= 1.0 && s.t_close < b.t_close && view.usd(s) < view.usd(b) {
        2
    } else {
        3
    }
}

const PAIR_LINES: [&str; 4] = ["stop_smaller", "plus_held", "winner_shaken", "rest"];

/// `s - b` on one account and price, one side: the whole account of `s` less that of `b`. A position only one cell has (the same lots can group
/// otherwise once a cell has left earlier) is counted in `only_s` / `only_b`, stands in the difference and in the line «rest»; a pair with an end
/// of tape in either cell is left out of both.
fn pair(ctx: &Ctx, s: &[Pos], b: &[Pos], side: (&str, i8), view: View) -> Line {
    let theirs: HashMap<PairKey<'_>, &Pos> = of_side(b, side.1).map(|p| (pair_key(p), p)).collect();
    let mine: BTreeSet<PairKey<'_>> = of_side(s, side.1).map(pair_key).collect();
    let only_s: Vec<&Pos> = of_side(s, side.1)
        .filter(|p| !theirs.contains_key(&pair_key(p)))
        .collect();
    let only_b: Vec<&Pos> = of_side(b, side.1)
        .filter(|p| !mine.contains(&pair_key(p)))
        .collect();
    let mut open = 0;
    // (s, b) of the pairs both closed
    let mut both: Vec<(&Pos, &Pos)> = Vec::new();
    for p in of_side(s, side.1) {
        if let Some(&q) = theirs.get(&pair_key(p)) {
            if p.end == End::Tape || q.end == End::Tape {
                open += 1;
            } else {
                both.push((p, q));
            }
        }
    }
    let diff = |p: &(&Pos, &Pos)| view.usd(p.0) - view.usd(p.1);
    // (opening time, $ in the difference) of the positions of one cell alone
    let alone: Vec<(i64, f64)> = only_s
        .iter()
        .map(|p| (*p, 1.0))
        .chain(only_b.iter().map(|p| (*p, -1.0)))
        .filter(|(p, _)| view.taken(p) && p.end != End::Tape)
        .map(|(p, sign)| (p.t_open, sign * view.usd(p)))
        .collect();
    let alone_usd = alone.iter().map(|a| a.1).sum::<f64>();
    let blocks = ctx.by_block(
        both.iter()
            .map(|p| (p.0.t_open, diff(p)))
            .chain(alone.iter().copied()),
    );
    let (lo, hi, se) = ctx.band(&blocks);
    let differ = both
        .iter()
        .filter(|p| p.0.t_close != p.1.t_close || diff(p).abs() > 0.005)
        .count();
    let mut l = Line::new();
    put(&mut l, "side", side.0);
    put(&mut l, "account", view.account());
    put(&mut l, "price", view.price());
    num(&mut l, "only_s", ctx.per_grid(only_s.len()));
    num(&mut l, "only_b", ctx.per_grid(only_b.len()));
    num(&mut l, "only_usd", alone_usd / ctx.grids);
    num(&mut l, "se28", 2.8 * se);
    num(&mut l, "differ", ctx.per_grid(differ));
    num(
        &mut l,
        "diff_usd",
        (both.iter().map(diff).sum::<f64>() + alone_usd) / ctx.grids,
    );
    num(&mut l, "lo", lo);
    num(&mut l, "hi", hi);
    num(&mut l, "pairs", ctx.per_grid(both.len()));
    num(&mut l, "open_end_pairs", ctx.per_grid(open));
    for (i, name) in PAIR_LINES.iter().enumerate() {
        let mut of: Vec<f64> = both
            .iter()
            .filter(|p| line_of(p.0, p.1, view) == i)
            .map(diff)
            .collect();
        if i + 1 == PAIR_LINES.len() {
            of.extend(alone.iter().map(|a| a.1));
        }
        num(&mut l, format!("{name}_n"), ctx.per_grid(of.len()));
        num(
            &mut l,
            format!("{name}_usd"),
            of.iter().sum::<f64>() / ctx.grids,
        );
    }
    let cut: Vec<f64> = both
        .iter()
        .filter(|p| view.r_of(p.1) >= 3.0 && view.r_of(p.0) < 1.0)
        .map(diff)
        .collect();
    num(&mut l, "b_3r_cut_below_1r_n", ctx.per_grid(cut.len()));
    num(
        &mut l,
        "b_3r_cut_below_1r_usd",
        cut.iter().sum::<f64>() / ctx.grids,
    );
    for (who, ps) in [("s", s), ("b", b)] {
        let t = closed(ps, side.1, view);
        for (i, (_, name)) in TOUCHES.iter().enumerate() {
            let hit = t
                .iter()
                .filter(|p| p.touch.get(i).copied().unwrap_or(false))
                .count();
            num(
                &mut l,
                format!("{who}_touch_{name}"),
                float(hit) / float(t.len()),
            );
        }
    }
    l
}

/// The line of a pair as a sentence, the noise and the trades that differ first.
fn pair_sentence(l: &Line) -> String {
    let get = |n: &str| l.iter().find(|c| c.0 == n).map_or("-", |c| c.1.as_str());
    let mut out = format!("{} {} {}: ", get("account"), get("price"), get("side"));
    if get("only_s") != "0.0000" || get("only_b") != "0.0000" {
        let _ = write!(
            out,
            "NOT the same set: only in s {}, only in b {} (their {} $ are in the difference and in «rest»); ",
            get("only_s"),
            get("only_b"),
            get("only_usd")
        );
    }
    let _ = write!(
        out,
        "2.8 SE {} $, trades that differ {} of {}; s - b {} $ [{} .. {}]",
        get("se28"),
        get("differ"),
        get("pairs"),
        get("diff_usd"),
        get("lo"),
        get("hi")
    );
    out
}

/// MAIN 3: the share of wins against the share needed, (1 + a) / (1 + a + K - w), a = the loss beyond the stop of the stopped trades in R,
/// w = K less the R of the trades that reached the target.
fn need(ctx: &Ctx, cell: u32, ps: &[Pos], k: f64, side: (&str, i8), view: View) -> Line {
    let t = closed(ps, side.1, view);
    let of = |end: End| -> Vec<f64> {
        t.iter()
            .filter(|p| p.end == end)
            .map(|p| view.r_of(p))
            .collect()
    };
    let (stops, targets) = (of(End::Stop), of(End::Target));
    let a = -mean(&stops) - 1.0;
    let w = k - mean(&targets);
    let needed = (1.0 + a) / (1.0 + a + k - w);
    let wins = t.iter().filter(|p| view.usd(p) > 0.0).count();
    let share = float(wins) / float(t.len());
    let hold = sorted(t.iter().map(|p| seconds(p.t_close - p.t_open)).collect());
    let mut l = Line::new();
    put(&mut l, "cell", cell);
    put(&mut l, "side", side.0);
    put(&mut l, "account", view.account());
    put(&mut l, "price", view.price());
    num(&mut l, "k", k);
    num(&mut l, "trades", ctx.per_grid(t.len()));
    num(&mut l, "win_share", share);
    num(&mut l, "needed_share", needed);
    num(&mut l, "over_need", share - needed);
    num(&mut l, "a_r", a);
    num(&mut l, "w_r", w);
    num(&mut l, "stops", ctx.per_grid(stops.len()));
    num(&mut l, "targets", ctx.per_grid(targets.len()));
    num(
        &mut l,
        "other_ends",
        ctx.per_grid(t.len() - stops.len() - targets.len()),
    );
    num(&mut l, "hold_mean_s", mean(&hold));
    num(&mut l, "hold_median_s", quantile(&hold, 500));
    num(&mut l, "hold_p95_s", quantile(&hold, 950));
    num(
        &mut l,
        "hold_longest_s",
        hold.last().copied().unwrap_or(f64::NAN),
    );
    l
}

/// The gate against the engine's own table: its `planned` and `capped` rows at model prices, row by row.
fn engine_check(
    cells: &BTreeMap<u32, Vec<Pos>>,
    engine: &[EngineRow],
    threads: usize,
) -> (usize, Vec<Line>) {
    let bad = par_map(engine, threads, |e| {
        let ps = cells.get(&e.cell).map(Vec::as_slice).unwrap_or_default();
        differs(ps, e)
    });
    (engine.len(), bad.into_iter().flatten().collect())
}

/// What one row of the engine says otherwise than the positions of its cell, if anything.
fn differs(ps: &[Pos], e: &EngineRow) -> Option<Line> {
    let view = View {
        capped: e.capped,
        real: false,
    };
    let (mut trades, mut wins, mut net, mut open_n, mut open_usd) = (0, 0, 0.0, 0, 0.0);
    let (mut refused, mut cut) = (0, 0);
    for p in
        of_side(ps, e.side).filter(|p| p.phase == e.phase && (e.month == 0 || p.month == e.month))
    {
        if !view.taken(p) {
            refused += 1;
            continue;
        }
        cut += usize::from(view.share(p) < 1.0 - 1e-9);
        if p.end == End::Tape {
            open_n += 1;
            open_usd += view.usd(p);
        } else {
            trades += 1;
            wins += usize::from(view.usd(p) > 0.0);
            net += view.usd(p);
        }
    }
    let counts =
        (trades, wins, open_n, refused, cut) == (e.trades, e.wins, e.open_n, e.refused, e.cut);
    if counts && (net - e.net_usd).abs() <= 0.05 && (open_usd - e.open_usd).abs() <= 0.05 {
        return None;
    }
    let mut l = Line::new();
    put(&mut l, "cell", e.cell);
    put(&mut l, "phase", &e.phase);
    put(&mut l, "account", view.account());
    put(&mut l, "side", e.side);
    put(&mut l, "month", e.month);
    put(
        &mut l,
        "engine_trades_wins",
        format!("{}/{}", e.trades, e.wins),
    );
    put(&mut l, "mine_trades_wins", format!("{trades}/{wins}"));
    put(
        &mut l,
        "engine_refused_cut",
        format!("{}/{}", e.refused, e.cut),
    );
    put(&mut l, "mine_refused_cut", format!("{refused}/{cut}"));
    num(&mut l, "engine_usd", e.net_usd);
    num(&mut l, "mine_usd", net);
    Some(l)
}

/// A cell given by id or name.
fn cell_of(s: &str, cells: &BTreeMap<u32, Vec<Pos>>, names: &BTreeMap<u32, Name>) -> Result<u32> {
    let id = s
        .parse()
        .ok()
        .or_else(|| names.iter().find(|n| n.1.name == s).map(|n| *n.0))
        .with_context(|| format!("no cell «{s}» in the names file"))?;
    ensure!(
        cells.contains_key(&id),
        "cell {s} has no position in the runs"
    );
    Ok(id)
}

struct Loaded {
    cells: BTreeMap<u32, Vec<Pos>>,
    engine: Vec<EngineRow>,
    phases: usize,
    positions: usize,
    /// positions whose share differs from the engine's `granted`
    granted_off: usize,
    /// with a walk: positions it lacks, and positions whose model $ in it differ from the engine's
    walk_missing: usize,
    walk_off: usize,
    /// (cell, grid) in two walk tables, taken from the later one
    replaced: BTreeSet<(u32, String)>,
}

fn load(args: &Args) -> Result<Loaded> {
    let threads = args.threads;
    let mut runs = Vec::new();
    for r in par_map(&args.runs, threads, |d| read_run(d)) {
        runs.push(r?);
    }
    // a (cell, grid) of a later table is taken from it alone (the second pass over some of the cells)
    let mut walk: HashMap<PosKey, Real> = HashMap::new();
    let (mut have, mut replaced) = (BTreeSet::new(), BTreeSet::new());
    for w in par_map(&args.real, threads, |p| read_walk(p)) {
        let w = w?;
        let mine: BTreeSet<(u32, String)> = w.keys().map(|k| (k.0, k.1.clone())).collect();
        let again: Vec<(u32, String)> = mine.intersection(&have).cloned().collect();
        if !again.is_empty() {
            walk.retain(|k, _| !mine.contains(&(k.0, k.1.clone())));
        }
        replaced.extend(again);
        have.extend(mine);
        walk.extend(w);
    }
    let mut out = Loaded {
        cells: BTreeMap::new(),
        engine: Vec::new(),
        phases: 0,
        positions: 0,
        granted_off: 0,
        walk_missing: 0,
        walk_off: 0,
        replaced,
    };
    let mut phases = BTreeSet::new();
    let mut seen = BTreeSet::new();
    for run in runs {
        let q: HashMap<(u32, &str), f64> = run
            .engine
            .iter()
            .map(|e| ((e.cell, e.phase.as_str()), e.q))
            .collect();
        let mut by: BTreeMap<(u32, String), Vec<(Pos, f64)>> = BTreeMap::new();
        for (p, g) in run.positions.into_iter().zip(run.granted) {
            by.entry((p.cell, p.phase.clone()))
                .or_default()
                .push((p, g));
        }
        for ((cell, phase), list) in by {
            ensure!(
                seen.insert((cell, phase.clone())),
                "cell {cell} of grid {phase} is in two runs"
            );
            let q = *q
                .get(&(cell, phase.as_str()))
                .with_context(|| format!("no rr-cells row of cell {cell} grid {phase}"))?;
            let (mut ps, granted): (Vec<Pos>, Vec<f64>) = list.into_iter().unzip();
            grant(&mut ps, q);
            out.granted_off += ps
                .iter()
                .zip(&granted)
                .filter(|(p, g)| (p.share - **g).abs() > 2e-4)
                .count();
            if !args.real.is_empty() {
                for p in &mut ps {
                    let key = (
                        cell,
                        phase.clone(),
                        p.job.clone(),
                        p.coin.clone(),
                        p.pos.clone(),
                    );
                    match walk.get(&key) {
                        Some(w) => {
                            out.walk_off += usize::from((w.model - p.model).abs() > 0.02);
                            (p.real, p.exits, p.unknown) = (w.real, w.exits, w.unknown);
                        }
                        None => {
                            out.walk_missing += 1;
                            (p.exits, p.unknown) = (1, 1);
                        }
                    }
                }
            }
            out.positions += ps.len();
            phases.insert(phase);
            out.cells.entry(cell).or_default().extend(ps);
        }
        out.engine.extend(run.engine);
    }
    ensure!(out.positions > 0, "no position in the runs");
    out.phases = phases.len();
    Ok(out)
}

/// The rows of `lines` whose `column` is one of `values`, as a markdown table of the named columns.
fn markdown(lines: &[Line], keep: impl Fn(&Line) -> bool, columns: &[&str]) -> String {
    let mut out = format!(
        "| {} |\n|{}\n",
        columns.join(" | "),
        "---|".repeat(columns.len())
    );
    for l in lines.iter().filter(|l| keep(l)) {
        let vals: Vec<&str> = columns
            .iter()
            .map(|c| l.iter().find(|x| x.0 == *c).map_or("-", |x| x.1.as_str()))
            .collect();
        let _ = writeln!(out, "| {} |", vals.join(" | "));
    }
    out
}

fn value<'a>(l: &'a Line, column: &str) -> &'a str {
    l.iter()
        .find(|c| c.0 == column)
        .map_or("", |c| c.1.as_str())
}

const SHOWN: [&str; 18] = [
    "account",
    "price",
    "name",
    "side",
    "usd",
    "wide_lo",
    "wide_hi",
    "se28",
    "trades",
    "win_share",
    "ratio_r",
    "no_best3coins_usd",
    "best10_share",
    "no_best10_usd",
    "stop_dep_real_mean",
    "unknown_share",
    "real_label",
    "passes",
];

pub fn run(args: &Args) -> Result<()> {
    let data = load(args)?;
    let names = args
        .names
        .as_deref()
        .map(read_names)
        .transpose()?
        .unwrap_or_default();
    let cells = &data.cells;
    let opens: BTreeSet<i64> = cells
        .values()
        .flatten()
        .map(|p| block_of(p.t_open))
        .collect();
    let first = opens.first().copied().unwrap_or(0);
    let last = opens.last().copied().unwrap_or(0);
    let ctx = Ctx {
        grids: float(data.phases),
        first,
        blocks: usize::try_from(last - first + 1).unwrap_or(0),
        draws: args.draws,
        seed: args.seed,
    };
    let mut views = Vec::new();
    for capped in [false, true] {
        views.push(View {
            capped,
            real: false,
        });
        if !args.real.is_empty() {
            views.push(View { capped, real: true });
        }
    }
    let pairs = args
        .pairs
        .iter()
        .map(|p| {
            let (s, b) = p
                .split_once(',')
                .with_context(|| format!("--pair s,b, not «{p}»"))?;
            Ok((cell_of(s, cells, &names)?, cell_of(b, cells, &names)?))
        })
        .collect::<Result<Vec<_>>>()?;
    let needs = args
        .need
        .iter()
        .map(|c| cell_of(c, cells, &names))
        .collect::<Result<Vec<_>>>()?;

    let (mut level_lines, mut month_lines) = (Vec::new(), Vec::new());
    let mut factors = Vec::new();
    for &view in &views {
        let (lines, wide) = levels(&ctx, cells, &names, view, args.threads);
        level_lines.extend(lines);
        factors.push(format!("{} {}: {wide:.3} SE", view.account(), view.price()));
        month_lines.extend(months(&ctx, cells, view, args.threads));
    }
    let of = |c: u32| cells.get(&c).map(Vec::as_slice).unwrap_or_default();
    let mut pair_lines = Vec::new();
    for &(s, b) in &pairs {
        for &view in &views {
            for side in SIDES {
                let mut l = Line::new();
                put(&mut l, "s", s);
                put(&mut l, "b", b);
                put(&mut l, "real_label", real_label(view, &[of(s), of(b)]));
                l.extend(pair(&ctx, of(s), of(b), side, view));
                pair_lines.push(l);
            }
        }
    }
    let mut need_lines = Vec::new();
    for &cell in &needs {
        let k = names
            .get(&cell)
            .and_then(|n| n.k.parse().ok())
            .unwrap_or(2.0);
        for &view in &views {
            for side in SIDES {
                let mut l = need(&ctx, cell, of(cell), k, side, view);
                put(&mut l, "real_label", real_label(view, &[of(cell)]));
                need_lines.push(l);
            }
        }
    }
    let (checked, bad) = engine_check(cells, &data.engine, args.threads);

    std::fs::create_dir_all(&args.out).with_context(|| format!("create {}", args.out.display()))?;
    let write = |name: &str, text: &str| {
        let p = args.out.join(name);
        std::fs::write(&p, text).with_context(|| format!("write {}", p.display()))
    };
    write("cells.tsv", &table(&level_lines))?;
    write("months.tsv", &table(&month_lines))?;
    write("pair.tsv", &table(&pair_lines))?;
    write("need.tsv", &table(&need_lines))?;
    write("check.tsv", &table(&bad))?;

    let mut gate = format!(
        "engine check at model prices: {checked} rows of rr-cells.tsv, {} differ; positions whose share of the 500 $ differs from `granted`: {} of {}",
        bad.len(),
        data.granted_off,
        data.positions
    );
    if !args.real.is_empty() {
        let total = exits(cells.values().flatten());
        let over = cells
            .values()
            .filter(|ps| share_of(exits(ps.iter())) > UNKNOWN_LIMIT)
            .count();
        let _ = write!(
            gate,
            "; gate (e): unknown exits (no book, frozen, mixed) {} of {} = {:.2} % (limit 5 %){}; cells over it, without a real-book label: {over} of {}; positions the walk lacks {}, whose model $ differ {}",
            total.1,
            total.0,
            share_of(total) * 100.0,
            if share_of(total) > UNKNOWN_LIMIT { " FAILED" } else { "" },
            cells.len(),
            data.walk_missing,
            data.walk_off
        );
        if !data.replaced.is_empty() {
            let ids: BTreeSet<u32> = data.replaced.iter().map(|r| r.0).collect();
            let list: Vec<String> = ids.iter().map(u32::to_string).collect();
            let _ = write!(
                gate,
                "; {} (cell, grid) are in two walk tables and are taken from the later one alone, cells {}",
                data.replaced.len(),
                list.join(",")
            );
        }
    }
    let mut md = format!(
        "# Risk run tables\n\n{gate}\n\n$ = the sum of the {} grids / {0}, counts too; one 500 $ deposit. {} draws of 3-day blocks, seed {}. R = $ / (size x (stop + both fees)). Seconds in minus are not computed: the engine's rr tables do not carry them (holds are given). The widened band is sup-t over all cells and sides of this call: {}.\n",
        data.phases,
        args.draws,
        args.seed,
        factors.join(", ")
    );
    if !pair_lines.is_empty() {
        md.push_str("\n## Pairs\n\n");
        for l in &pair_lines {
            let _ = writeln!(
                md,
                "- {} - {}, {}",
                value(l, "s"),
                value(l, "b"),
                pair_sentence(l)
            );
        }
        let mut columns = vec!["s", "b", "account", "price", "side", "real_label"];
        let four: Vec<String> = PAIR_LINES
            .iter()
            .flat_map(|n| [format!("{n}_n"), format!("{n}_usd")])
            .collect();
        columns.extend(four.iter().map(String::as_str));
        columns.extend(["b_3r_cut_below_1r_n", "b_3r_cut_below_1r_usd"]);
        let _ = write!(md, "\n{}", markdown(&pair_lines, |_| true, &columns));
    }
    if !need_lines.is_empty() {
        let columns = [
            "cell",
            "side",
            "account",
            "price",
            "trades",
            "win_share",
            "needed_share",
            "a_r",
            "w_r",
            "other_ends",
            "hold_median_s",
            "hold_longest_s",
            "real_label",
        ];
        let _ = write!(
            md,
            "\n## Wins against the share needed\n\n{}",
            markdown(&need_lines, |_| true, &columns)
        );
    }
    let named: BTreeSet<String> = pairs
        .iter()
        .flat_map(|p| [p.0, p.1])
        .chain(needs.iter().copied())
        .map(|c| c.to_string())
        .collect();
    let _ = write!(
        md,
        "\n## The named cells\n\n{}",
        markdown(&level_lines, |l| named.contains(value(l, "cell")), &SHOWN)
    );
    let _ = write!(
        md,
        "\n## Rows with every column of the bar (§ 5)\n\n{}",
        markdown(&level_lines, |l| value(l, "passes") == "1", &SHOWN)
    );
    write("read.md", &md)?;
    println!("{gate}");
    println!(
        "book risk: {} cells, {} positions -> {}",
        cells.len(),
        data.positions,
        args.out.display()
    );
    Ok(())
}

#[cfg(test)]
#[path = "risktables_tests.rs"]
mod tests;
