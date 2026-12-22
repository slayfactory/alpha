//! `book risk --fills-only`: the reading tables of the entry WITH the blow (`blow-follow-prereg.md` § 2 - § 4) from the engine's `fills.tsv` and
//! `blow-orders.tsv` (one run directory a grid) and, with `--real`, the walk table of `book walk --entry taker`. Owner: «искать взлом рынка в
//! другом месте, либо в этом со стопом, но если сджелки реально охуевше приносят» · «но соответствующий риску профит должен быть тогжа» ·
//! «лонги надо отделить от шортов».
//!
//! A trade is a lot (the netting legs carry no money and are left out). Size = 5 $ / (stop % + both fees), at most 500 $ and never more than was
//! filled; R = $ / (5 $, or less where 500 $ cuts the size: 2.85 $ at a stop of 0.5 %). One deposit of 500 $ a (cell, grid), first come, taken
//! only while the whole size fits. A side is the ORDER's side. $ = the sum of the grids / their number; counts too. The book is of 3-day blocks
//! of the fill; months are GMT+4 of the exit.

use anyhow::{ensure, Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use super::super::read::{quantile, sup_t};
use super::super::tsv;
use super::super::walk::{read_fills, Lot, TAKER_BPS};
use super::{block_of, float, markdown, mean, num, par_map, put, sorted, table, value, Ctx, Line};

const DEPOSIT: f64 = 500.0;
/// $ a trade may lose at its stop: 1 % of the deposit
const RISK: f64 = 5.0;
/// both ends are a taker's
const FEES: f64 = 2.0 * TAKER_BPS * 1e-4;
/// § 3 (f): a walked cell with more of its lots unknown has no step 2
const UNKNOWN_LIMIT: f64 = 0.05;
/// § 3 (b): the order lives this long from the time it is in the book, ms
const LIFE_MS: i64 = 1000;
/// § 4: below this upper end of R a side is refuted
const HOPE_R: f64 = 0.2;
/// § 3 (d): fewer `o` trades a grid and MAIN 3 has no label
const O_FLOOR: f64 = 150.0;
/// § 4 label 4
const NAMED_TRADES: f64 = 100.0;
const NAMED_WINS: f64 = 0.9;
const DROPPED_COIN: &str = "LYNUSDT";
const MAIN: [&str; 3] = ["be4-a1-s1-r12", "be4-n-s1-r12", "be4-o1-s1-r12"];
const SIDES: [(&str, i8); 3] = [("all", 0), ("long", 1), ("short", -1)];
const STOPS: [&str; 3] = ["0.5", "1", "2"];
const BLOWS: [&str; 3] = ["3", "4", "6"];
/// `how` of the engine's fill
const HOW_NETTED: u8 = 21;
const HOW_TAPE: u8 = 3;

pub struct Args {
    /// directories with `fills.tsv` and `blow-orders.tsv`, one a grid
    pub runs: Vec<PathBuf>,
    /// the engine's cells files (`cell`, `canon` with `ihs`)
    pub cells: Vec<PathBuf>,
    /// `cell <tab> name`, no header
    pub names: PathBuf,
    pub real: Vec<PathBuf>,
    pub out: PathBuf,
    /// 0 = no bands
    pub draws: usize,
    pub seed: u64,
    pub threads: usize,
}

/// A cell: its name's parts and its stop.
#[derive(Clone, Debug)]
struct Cell {
    id: u32,
    name: String,
    blow: String,
    form: String,
    stop: String,
    exit: String,
    /// `150` / `300` of a delay row, else empty
    delay: String,
    /// %
    stop_pct: f64,
}

impl Cell {
    fn main(&self) -> bool {
        MAIN.contains(&self.name.as_str())
    }

    /// The 216 cells of the map (the delay rows are not).
    fn map(&self) -> bool {
        self.delay.is_empty()
    }

    fn o_form(&self) -> bool {
        self.form.starts_with('o')
    }
}

/// `be4-o1-s1-r12[-bf150]`.
fn name_parts(name: &str) -> Result<[String; 5]> {
    let parts: Vec<&str> = name.split('-').collect();
    let (&[blow, form, stop, exit], delay) =
        parts.split_at_checked(4).context("a name of 4 parts")?
    else {
        anyhow::bail!("a name of 4 parts");
    };
    let delay = match delay {
        [] => "",
        [d] => d.strip_prefix("bf").context("the fifth part is bfNNN")?,
        _ => anyhow::bail!("too many parts"),
    };
    Ok([
        blow.strip_prefix("be").context("be")?.into(),
        form.into(),
        stop.strip_prefix('s').context("s")?.into(),
        exit.into(),
        delay.into(),
    ])
}

/// `ihs` of an engine cell string, %.
fn stop_of(canon: &str) -> Option<f64> {
    canon
        .split(';')
        .find_map(|k| k.strip_prefix("ihs="))
        .and_then(|v| v.parse().ok())
}

fn read_cells(names: &Path, engine: &[PathBuf]) -> Result<BTreeMap<u32, Cell>> {
    let mut stops: HashMap<u32, f64> = HashMap::new();
    for path in engine {
        let (head, lines) = tsv::open(path)?;
        let at = tsv::places(&head, ["cell", "canon"])?;
        for line in lines {
            let line = line?;
            let [cell, canon] = tsv::fields(&line, &at)?;
            let Some(stop) = stop_of(canon) else { continue };
            let was = stops.insert(tsv::parse(cell)?, stop);
            ensure!(
                was.is_none_or(|w| (w - stop).abs() < 1e-12),
                "cell {cell}: two stops in the cells files"
            );
        }
    }
    let mut out = BTreeMap::new();
    let text =
        std::fs::read_to_string(names).with_context(|| format!("read {}", names.display()))?;
    for line in text.lines().filter(|l| !l.is_empty()) {
        let (id, name) = line.split_once('\t').context("`cell <tab> name`")?;
        let id: u32 = tsv::parse(id)?;
        let [blow, form, stop, exit, delay] =
            name_parts(name).with_context(|| format!("name {name}"))?;
        let stop_pct = *stops
            .get(&id)
            .with_context(|| format!("cell {id} {name}: no `ihs` in the cells files"))?;
        out.insert(
            id,
            Cell {
                id,
                name: name.into(),
                blow,
                form,
                stop,
                exit,
                delay,
                stop_pct,
            },
        );
    }
    Ok(out)
}

/// The sizes of § 2: (size $, planned loss $ of the row).
fn size_of(stop_pct: f64, filled: f64) -> (f64, f64) {
    let lost = stop_pct / 100.0 + FEES;
    let full = (RISK / lost).min(DEPOSIT);
    (full.min(filled), (DEPOSIT * lost).min(RISK))
}

/// A lot under § 2.
#[derive(Clone, Debug)]
struct Trade {
    /// the grid
    phase: String,
    job: String,
    coin: String,
    pos: String,
    lot: String,
    sd: i8,
    t_in: i64,
    t_out: i64,
    how: u8,
    size: f64,
    planned: f64,
    /// the filled $ are under the size of the risk
    partial: bool,
    /// result as a fraction of the size, after both fees: the engine's price, the book's, the book's with the exit 500 $ deeper
    net: [f64; 3],
    /// the walk has no book for this lot
    unknown: bool,
    taken: bool,
}

impl Trade {
    fn usd(&self, price: Price) -> f64 {
        self.size * self.net[price as usize]
    }

    fn r_of(&self, price: Price) -> f64 {
        // to 1e-9, so that a trade of exactly 3 R stands on the edge
        (self.usd(price) / self.planned * 1e9).round() / 1e9
    }

    fn closed(&self) -> bool {
        self.how != HOW_TAPE
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Price {
    Model = 0,
    Real = 1,
    Deep = 2,
}

impl Price {
    fn name(self) -> &'static str {
        match self {
            Price::Model => "model",
            Price::Real => "real",
            Price::Deep => "deep",
        }
    }
}

fn trade_of(l: Lot, cell: &Cell) -> Trade {
    let (size, planned) = size_of(cell.stop_pct, l.notional());
    let full = (RISK / (cell.stop_pct / 100.0 + FEES)).min(DEPOSIT);
    let net = l.net_bps * 1e-4;
    Trade {
        partial: size < full * (1.0 - 1e-6),
        phase: l.phase,
        job: l.job,
        coin: l.coin,
        pos: l.pos,
        lot: l.lot,
        sd: l.sd,
        t_in: l.t_in,
        t_out: l.t_out,
        how: l.how,
        size,
        planned,
        net: [net; 3],
        unknown: false,
        taken: false,
    }
}

/// One deposit of 500 $ a grid, first come (fill time, coin, job, pos): a lot is taken only while its whole size fits.
fn grant(trades: &mut [Trade]) {
    trades.sort_by(|a, b| {
        (&a.phase, a.t_in, &a.coin, &a.job, &a.pos)
            .cmp(&(&b.phase, b.t_in, &b.coin, &b.job, &b.pos))
    });
    // (exit time, $ held)
    let mut held: Vec<(i64, f64)> = Vec::new();
    let mut grid = String::new();
    for t in trades {
        if t.phase != grid {
            grid.clone_from(&t.phase);
            held.clear();
        }
        held.retain(|h| h.0 > t.t_in);
        let used: f64 = held.iter().map(|h| h.1).sum();
        t.taken = used + t.size <= DEPOSIT + 1e-9;
        if t.taken {
            held.push((t.t_out, t.size));
        }
    }
}

type LotKey = (u32, String, String, String, String, String);

/// The book's result of a lot: (exit walk, the 500 $ deeper one), fractions; `None` = the model price stands.
#[derive(Clone, Copy, Default)]
struct Walk {
    real: Option<f64>,
    deep: Option<f64>,
}

/// The walk table(s); the netting legs (`zero_leg`) carry no order.
fn read_walk(paths: &[PathBuf]) -> Result<(HashMap<LotKey, Walk>, bool)> {
    let mut out = HashMap::new();
    let mut deeper = false;
    for path in paths {
        let (head, lines) = tsv::open(path)?;
        let at = tsv::places(
            &head,
            [
                "cell",
                "phase",
                "job",
                "coin",
                "pos",
                "lot",
                "status",
                "real_net_bps",
            ],
        )?;
        let deep_at = head.iter().position(|h| h == "deep_net_bps");
        deeper |= deep_at.is_some();
        for line in lines {
            let line = line?;
            let [cell, phase, job, coin, pos, lot, status, real] = tsv::fields(&line, &at)?;
            if status == "zero_leg" {
                continue;
            }
            let bps = |v: &str| v.parse::<f64>().ok().map(|b| b * 1e-4);
            let known = status == "walked" || status == "maker";
            let real = bps(real).filter(|_| known);
            let deep = deep_at
                .and_then(|i| line.split('\t').nth(i))
                .and_then(bps)
                .filter(|_| known);
            let key = (
                tsv::parse(cell)?,
                phase.into(),
                job.into(),
                coin.into(),
                pos.into(),
                lot.into(),
            );
            out.insert(key, Walk { real, deep });
        }
    }
    Ok((out, deeper))
}

/// An order of `blow-orders.tsv` that filled.
#[derive(Clone, Copy)]
struct Order {
    /// in the book from
    t_order: i64,
    bounce_break_ms: Option<f64>,
    /// how far beyond the extreme the fill stands, %
    ext_pct: Option<f64>,
}

type OrderKey = (u32, String, String, String, i8, i64);

fn read_orders(path: &Path) -> Result<Vec<(OrderKey, Order)>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(
        &head,
        [
            "cell",
            "phase",
            "job",
            "coin",
            "sd",
            "t_order_ms",
            "t_gone_ms",
            "gone",
        ],
    )?;
    let extra = ["bounce_break_ms", "fill_ext_pct"].map(|n| head.iter().position(|h| h == n));
    let mut out = Vec::new();
    for line in lines {
        let line = line?;
        let [cell, phase, job, coin, sd, t_order, t_gone, gone] = tsv::fields(&line, &at)?;
        if gone != "filled" {
            continue;
        }
        let [bounce_break_ms, ext_pct] = extra.map(|i| {
            i.and_then(|i| line.split('\t').nth(i))
                .and_then(|v| v.parse().ok())
        });
        let key = (
            tsv::parse(cell)?,
            phase.into(),
            job.into(),
            coin.into(),
            tsv::parse(sd)?,
            tsv::parse(t_gone)?,
        );
        let order = Order {
            t_order: tsv::parse(t_order)?,
            bounce_break_ms,
            ext_pct,
        };
        out.push((key, order));
    }
    Ok(out)
}

/// The counts of the gates of one cell, all grids.
#[derive(Default)]
struct Gate {
    lots: usize,
    dropped_coin: usize,
    netting_legs: usize,
    unmatched: usize,
    late: usize,
    early: usize,
    behind: usize,
    ext: Vec<f64>,
    bounce: Vec<f64>,
}

struct Data {
    trades: BTreeMap<u32, Vec<Trade>>,
    gates: BTreeMap<u32, Gate>,
    grids: usize,
    /// lots of a cell the names file lacks
    unnamed: usize,
    /// lots the walk table(s) hold, of the lots of its cells
    walked_cells: BTreeSet<u32>,
    walk_missing: usize,
    deeper: bool,
}

fn load(args: &Args, cells: &BTreeMap<u32, Cell>) -> Result<Data> {
    let files: Vec<PathBuf> = args.runs.iter().map(|d| d.join("fills.tsv")).collect();
    let lots = read_fills(&files, &[])?;
    let order_files: Vec<PathBuf> = args
        .runs
        .iter()
        .map(|d| d.join("blow-orders.tsv"))
        .collect();
    let orders: HashMap<OrderKey, Order> = par_map(&order_files, args.threads, |p| read_orders(p))
        .into_iter()
        .collect::<Result<Vec<_>>>()?
        .into_iter()
        .flatten()
        .collect();
    let (walk, deeper) = read_walk(&args.real)?;
    let walked_cells: BTreeSet<u32> = walk.keys().map(|k| k.0).collect();
    let grids: BTreeSet<&str> = lots.iter().map(|l| l.phase.as_str()).collect();
    let grids = grids.len();
    let (mut trades, mut gates) = (BTreeMap::new(), BTreeMap::new());
    for &id in cells.keys() {
        trades.insert(id, Vec::new());
        gates.insert(id, Gate::default());
    }
    let (mut unnamed, mut walk_missing) = (0, 0);
    for l in lots {
        let (Some(cell), Some(list), Some(gate)) = (
            cells.get(&l.cell),
            trades.get_mut(&l.cell),
            gates.get_mut(&l.cell),
        ) else {
            unnamed += 1;
            continue;
        };
        // the leg that only nets another: no order of its own, no money
        if l.how == HOW_NETTED && l.t_in == l.t_out {
            gate.netting_legs += 1;
            continue;
        }
        if l.coin == DROPPED_COIN {
            gate.dropped_coin += 1;
            continue;
        }
        gate.lots += 1;
        let key = (
            l.cell,
            l.phase.clone(),
            l.job.clone(),
            l.coin.clone(),
            l.sd,
            l.t_in,
        );
        match orders.get(&key) {
            None => gate.unmatched += 1,
            Some(o) => {
                gate.late += usize::from(l.t_in - o.t_order > LIFE_MS);
                gate.early += usize::from(l.t_in < o.t_order);
                if let Some(x) = o.ext_pct {
                    gate.behind += usize::from(x < 0.0);
                    gate.ext.push(x);
                }
                if let Some(b) = o.bounce_break_ms {
                    gate.bounce.push(b);
                }
            }
        }
        let mut t = trade_of(l, cell);
        if walked_cells.contains(&cell.id) {
            let key = (
                cell.id,
                t.phase.clone(),
                t.job.clone(),
                t.coin.clone(),
                t.pos.clone(),
                t.lot.clone(),
            );
            match walk.get(&key) {
                Some(w) => {
                    t.unknown = w.real.is_none();
                    if let Some(v) = w.real {
                        t.net[Price::Real as usize] = v;
                    }
                    t.net[Price::Deep as usize] = w.deep.unwrap_or(t.net[Price::Real as usize]);
                }
                None => {
                    walk_missing += 1;
                    t.unknown = true;
                }
            }
        }
        list.push(t);
    }
    for list in trades.values_mut() {
        grant(list);
    }
    Ok(Data {
        trades,
        gates,
        grids,
        unnamed,
        walked_cells,
        walk_missing,
        deeper,
    })
}

/// The trades of a side the deposit took and that closed.
fn taken(ts: &[Trade], sd: i8) -> Vec<&Trade> {
    ts.iter()
        .filter(|t| (sd == 0 || t.sd == sd) && t.taken && t.closed())
        .collect()
}

/// One (cell, side, price).
#[derive(Clone)]
struct Level {
    cell: u32,
    side: &'static str,
    price: Price,
    /// trades a grid
    n: f64,
    planned: f64,
    usd: f64,
    lo: f64,
    hi: f64,
    se: f64,
    win_share: f64,
    mean_win: f64,
    mean_loss: f64,
    share_3r: f64,
    blocks: Vec<f64>,
}

impl Level {
    /// $ of the band as R a trade.
    fn in_r(&self, usd: f64) -> f64 {
        usd / self.n / self.planned
    }

    fn ratio(&self) -> f64 {
        self.mean_win / -self.mean_loss
    }
}

fn level(ctx: &Ctx, cell: u32, ts: &[Trade], side: (&'static str, i8), price: Price) -> Level {
    let t = taken(ts, side.1);
    let usd: Vec<f64> = t.iter().map(|t| t.usd(price)).collect();
    let blocks = ctx.by_block(t.iter().zip(&usd).map(|(t, &u)| (t.t_in, u)));
    let (lo, hi, se) = ctx.band(&blocks);
    let wins: Vec<f64> = usd.iter().copied().filter(|&u| u > 0.0).collect();
    let losses: Vec<f64> = usd.iter().copied().filter(|&u| u <= 0.0).collect();
    Level {
        cell,
        side: side.0,
        price,
        n: ctx.per_grid(t.len()),
        planned: ts.first().map_or(RISK, |t| t.planned),
        usd: usd.iter().sum::<f64>() / ctx.grids,
        lo,
        hi,
        se,
        win_share: float(wins.len()) / float(t.len()),
        mean_win: mean(&wins),
        mean_loss: mean(&losses),
        share_3r: float(t.iter().filter(|t| t.r_of(price) >= 3.0).count()) / float(t.len()),
        blocks,
    }
}

/// § 4 step 1, a side of a main cell at the model price; `r_hi` = the upper end as R a trade.
fn step1_word(lo: f64, r_hi: f64) -> &'static str {
    if lo > 0.0 {
        "0: the band is above 0, its book is walked"
    } else if r_hi < HOPE_R {
        "0: refuted for this cell"
    } else {
        "0: not visible at the model price"
    }
}

/// § 4 labels 1 - 3 of a side at a book price; `ratio` = mean win / mean loss in $.
fn step2_word(lo: f64, hi: f64, ratio: f64) -> String {
    if lo > 0.0 && ratio >= 1.0 {
        let above = [3.0, 2.0, 1.5]
            .into_iter()
            .find(|&k| ratio >= k)
            .map_or(String::new(), |k| format!(", 1 to {k} and better"));
        format!("1: passes 1 to 1{above}")
    } else if lo > 0.0 {
        "2: in plus, does not pass 1 to 1".into()
    } else if hi < 0.0 {
        "3: not visible (the whole band is below 0)".into()
    } else {
        "3: not visible".into()
    }
}

/// The delay rows of a main side: above 0 at 50 ms, at 150 and at 300.
fn delay_word(lo50: f64, lo150: f64, lo300: f64) -> &'static str {
    match (lo50 > 0.0, lo150 > 0.0, lo300 > 0.0) {
        (false, _, _) => "not above 0 at 50 ms",
        (true, false, _) => "holds only at 50 ms",
        (true, true, false) => "holds up to 150 ms",
        (true, true, true) => "above 0 at 300 ms too",
    }
}

/// The stop or blow neighbours of a map cell with the sign of each side's sum.
fn neighbour_signs(
    cells: &BTreeMap<u32, Cell>,
    usd: &HashMap<(u32, &str, Price), f64>,
    me: &Cell,
    side: &str,
    price: Price,
) -> String {
    let near = |values: &[&str; 3], mine: &str| -> Vec<String> {
        let at = values.iter().position(|&v| v == mine);
        values
            .iter()
            .enumerate()
            .filter(|&(i, _)| at.is_some_and(|a| a.abs_diff(i) == 1))
            .map(|(_, &v)| v.to_string())
            .collect()
    };
    let mut out = Vec::new();
    for (by_stop, value) in near(&STOPS, &me.stop)
        .into_iter()
        .map(|v| (true, v))
        .chain(near(&BLOWS, &me.blow).into_iter().map(|v| (false, v)))
    {
        let kin = cells.values().find(|c| {
            c.map()
                && c.form == me.form
                && c.exit == me.exit
                && if by_stop {
                    c.blow == me.blow && c.stop == value
                } else {
                    c.stop == me.stop && c.blow == value
                }
        });
        if let Some(&u) = kin.and_then(|c| usd.get(&(c.id, side, price))) {
            let axis = if by_stop { "s" } else { "be" };
            out.push(format!("{axis}{value}{}", if u > 0.0 { '+' } else { '-' }));
        }
    }
    if out.is_empty() {
        "-".into()
    } else {
        out.join(",")
    }
}

/// Two-sided p of the sum from the block standard error, the normal law; Holm over the given ones.
fn holm(z: &[f64]) -> Vec<f64> {
    let p: Vec<f64> = z.iter().map(|&z| two_sided(z)).collect();
    let mut order: Vec<usize> = (0..p.len()).collect();
    order.sort_by(|&a, &b| {
        p.get(a)
            .copied()
            .unwrap_or(f64::NAN)
            .total_cmp(&p.get(b).copied().unwrap_or(f64::NAN))
    });
    let mut out = vec![f64::NAN; p.len()];
    let mut most: f64 = 0.0;
    for (rank, &i) in order.iter().enumerate() {
        let v = p.get(i).copied().unwrap_or(f64::NAN);
        most = most.max((v * float(p.len() - rank)).min(1.0));
        if let Some(o) = out.get_mut(i) {
            *o = if v.is_finite() { most } else { f64::NAN };
        }
    }
    out
}

/// 2 x (1 - Phi(|z|)), Abramowitz and Stegun 26.2.17 (error under 1e-7).
fn two_sided(z: f64) -> f64 {
    let x = z.abs();
    let t = 1.0 / (1.0 + 0.231_641_9 * x);
    let poly = t
        * (0.319_381_530
            + t * (-0.356_563_782
                + t * (1.781_477_937 + t * (-1.821_255_978 + t * 1.330_274_429))));
    let density = (-x * x / 2.0).exp() / (2.0 * std::f64::consts::PI).sqrt();
    (2.0 * density * poly).min(1.0)
}

/// The levels of every cell and price; a book price only for the cells of the walk.
fn all_levels(ctx: &Ctx, data: &Data, threads: usize) -> Vec<Level> {
    let ids: Vec<u32> = data.trades.keys().copied().collect();
    par_map(&ids, threads, |&id| {
        let ts = data.trades.get(&id).map(Vec::as_slice).unwrap_or_default();
        let mut prices = vec![Price::Model];
        if data.walked_cells.contains(&id) {
            prices.push(Price::Real);
            if data.deeper {
                prices.push(Price::Deep);
            }
        }
        prices
            .into_iter()
            .flat_map(|p| SIDES.map(|side| level(ctx, id, ts, side, p)))
            .collect::<Vec<_>>()
    })
    .into_iter()
    .flatten()
    .collect()
}

/// (all lots, of them without a book) of a walked cell.
fn unknown_of(data: &Data, id: u32) -> (usize, usize) {
    let ts = data.trades.get(&id).map(Vec::as_slice).unwrap_or_default();
    (ts.len(), ts.iter().filter(|t| t.unknown).count())
}

fn step2_allowed(data: &Data, id: u32) -> bool {
    let (lots, unknown) = unknown_of(data, id);
    float(unknown) <= UNKNOWN_LIMIT * float(lots)
}

/// Filled trades a grid of a cell (`o` floor).
fn filled_a_grid(ctx: &Ctx, data: &Data, id: u32) -> f64 {
    ctx.per_grid(data.trades.get(&id).map_or(0, Vec::len))
}

/// The rows of `cells.tsv`: (cell, side, price) with the band, the widened band and the words of § 4.
fn level_lines(
    ctx: &Ctx,
    cells: &BTreeMap<u32, Cell>,
    data: &Data,
    levels: &[Level],
    wide: f64,
) -> Vec<Line> {
    let usd: HashMap<(u32, &str, Price), f64> = levels
        .iter()
        .map(|l| ((l.cell, l.side, l.price), l.usd))
        .collect();
    let model_lo: HashMap<(u32, &str), f64> = levels
        .iter()
        .filter(|l| l.price == Price::Model)
        .map(|l| ((l.cell, l.side), l.lo))
        .collect();
    // the six main questions, a Holm set a price
    let mut holm_p: HashMap<(u32, &str, Price), f64> = HashMap::new();
    for price in [Price::Model, Price::Real, Price::Deep] {
        let asked: Vec<&Level> = levels
            .iter()
            .filter(|l| {
                l.price == price && l.side != "all" && cells.get(&l.cell).is_some_and(Cell::main)
            })
            .collect();
        let z: Vec<f64> = asked.iter().map(|l| l.usd / l.se).collect();
        for (l, p) in asked.iter().zip(holm(&z)) {
            holm_p.insert((l.cell, l.side, price), p);
        }
    }
    let mut out = Vec::new();
    for l in levels {
        let Some(c) = cells.get(&l.cell) else {
            continue;
        };
        let mut line = Line::new();
        put(&mut line, "price", l.price.name());
        put(&mut line, "cell", l.cell);
        put(&mut line, "name", &c.name);
        put(&mut line, "side", l.side);
        num(&mut line, "trades", l.n);
        let (wlo, whi) = (l.usd - wide * l.se, l.usd + wide * l.se);
        for (name, v) in [
            ("usd", l.usd),
            ("lo", l.lo),
            ("hi", l.hi),
            ("se28", 2.8 * l.se),
            ("wide_lo", wlo),
            ("wide_hi", whi),
        ] {
            num(&mut line, name, v);
        }
        for (name, v) in [
            ("r", l.usd),
            ("r_lo", l.lo),
            ("r_hi", l.hi),
            ("r_se28", 2.8 * l.se),
            ("r_wide_lo", wlo),
            ("r_wide_hi", whi),
        ] {
            num(&mut line, name, l.in_r(v));
        }
        num(&mut line, "win_share", l.win_share);
        num(&mut line, "mean_win_usd", l.mean_win);
        num(&mut line, "mean_loss_usd", l.mean_loss);
        num(&mut line, "ratio_usd", l.ratio());
        num(&mut line, "share_3r", l.share_3r);
        let (lots, unknown) = unknown_of(data, l.cell);
        num(
            &mut line,
            "unknown_share",
            if l.price == Price::Model {
                f64::NAN
            } else {
                float(unknown) / float(lots)
            },
        );
        num(
            &mut line,
            "holm_p",
            holm_p
                .get(&(l.cell, l.side, l.price))
                .copied()
                .unwrap_or(f64::NAN),
        );
        put(
            &mut line,
            "neighbours",
            if c.map() {
                neighbour_signs(cells, &usd, c, l.side, l.price)
            } else {
                "-".into()
            },
        );
        let label4 = l.n >= NAMED_TRADES && l.win_share >= NAMED_WINS;
        put(&mut line, "label4", if label4 { "yes" } else { "-" });
        // step 1: is the book walked for this row
        let sum_above = model_lo.get(&(l.cell, "all")).is_some_and(|&lo| lo > 0.0);
        let walk = l.price == Price::Model
            && if c.main() {
                (l.side != "all" && l.lo > 0.0) || (c.name != MAIN[1] && sum_above)
            } else {
                c.map() && l.side != "all" && wlo > 0.0
            };
        put(&mut line, "walk", if walk { "yes" } else { "-" });
        put(
            &mut line,
            "label",
            label(ctx, data, c, l, &model_lo, (wlo, whi)),
        );
        out.push(line);
    }
    out
}

/// The words of § 4 for a row: main cells at both steps, map cells at step 2 (on the widened band).
fn label(
    ctx: &Ctx,
    data: &Data,
    c: &Cell,
    l: &Level,
    model_lo: &HashMap<(u32, &str), f64>,
    (wlo, whi): (f64, f64),
) -> String {
    if l.side == "all" || !c.map() {
        return "-".into();
    }
    if c.main() && c.o_form() && filled_a_grid(ctx, data, c.id) < O_FLOOR {
        return "not read: fewer than 150 `o` trades a grid".into();
    }
    if l.price == Price::Model {
        return if c.main() {
            step1_word(l.lo, l.in_r(l.hi)).into()
        } else {
            "-".into()
        };
    }
    if !step2_allowed(data, c.id) {
        return "no step 2: more than 5 % of the lots have no book".into();
    }
    let (lo, hi) = if c.main() { (l.lo, l.hi) } else { (wlo, whi) };
    let mut word = step2_word(lo, hi, l.ratio());
    if c.main() && lo <= 0.0 && model_lo.get(&(c.id, l.side)).is_some_and(|&m| m > 0.0) {
        word.push_str("; only at model prices");
    }
    word
}

/// The delay rows of the main cells, a side and a price.
fn delay_lines(cells: &BTreeMap<u32, Cell>, levels: &[Level]) -> Vec<Line> {
    let find = |name: &str| cells.values().find(|c| c.name == name).map(|c| c.id);
    let mut out = Vec::new();
    for name in MAIN {
        let ids = [
            find(name),
            find(&format!("{name}-bf150")),
            find(&format!("{name}-bf300")),
        ];
        for price in [Price::Model, Price::Real, Price::Deep] {
            for (side, _) in SIDES.into_iter().skip(1) {
                let at = ids.map(|id| {
                    levels
                        .iter()
                        .find(|l| Some(l.cell) == id && l.side == side && l.price == price)
                });
                let [Some(a), Some(b), Some(c)] = at else {
                    continue;
                };
                let mut line = Line::new();
                put(&mut line, "name", name);
                put(&mut line, "price", price.name());
                put(&mut line, "side", side);
                for (ms, l) in [("50", a), ("150", b), ("300", c)] {
                    num(&mut line, format!("r_{ms}"), l.in_r(l.usd));
                    num(&mut line, format!("r_lo_{ms}"), l.in_r(l.lo));
                    num(&mut line, format!("r_hi_{ms}"), l.in_r(l.hi));
                    num(&mut line, format!("trades_{ms}"), l.n);
                }
                put(&mut line, "delay", delay_word(a.lo, b.lo, c.lo));
                out.push(line);
            }
        }
    }
    out
}

/// § 3 (b) and (d), counts only.
fn gate_lines(ctx: &Ctx, cells: &BTreeMap<u32, Cell>, data: &Data) -> Vec<Line> {
    let mut out = Vec::new();
    for (&id, g) in &data.gates {
        let Some(c) = cells.get(&id) else { continue };
        let ts = data.trades.get(&id).map(Vec::as_slice).unwrap_or_default();
        let mut l = Line::new();
        put(&mut l, "cell", id);
        put(&mut l, "name", &c.name);
        put(&mut l, "lots", g.lots);
        num(&mut l, "lots_a_grid", ctx.per_grid(g.lots));
        put(&mut l, "lynusdt_out", g.dropped_coin);
        put(&mut l, "netting_legs", g.netting_legs);
        put(&mut l, "no_order", g.unmatched);
        put(&mut l, "late_1s", g.late);
        put(&mut l, "before_order", g.early);
        put(&mut l, "partial", ts.iter().filter(|t| t.partial).count());
        put(&mut l, "refused", ts.iter().filter(|t| !t.taken).count());
        put(
            &mut l,
            "open_at_end",
            ts.iter().filter(|t| t.taken && !t.closed()).count(),
        );
        let ext = sorted(g.ext.clone());
        num(&mut l, "behind_extreme", float(g.behind) / float(ext.len()));
        num(&mut l, "ext_pct_median", quantile(&ext, 500));
        let bounce = sorted(g.bounce.clone());
        for (name, pm) in [("p10", 100), ("p50", 500), ("p90", 900)] {
            num(
                &mut l,
                format!("bounce_break_ms_{name}"),
                quantile(&bounce, pm),
            );
        }
        out.push(l);
    }
    out
}

pub fn run(args: &Args) -> Result<()> {
    ensure!(!args.runs.is_empty(), "no run directory");
    let cells = read_cells(&args.names, &args.cells)?;
    let data = load(args, &cells)?;
    let blocks: BTreeSet<i64> = data
        .trades
        .values()
        .flatten()
        .map(|t| block_of(t.t_in))
        .collect();
    let first = blocks.first().copied().unwrap_or(0);
    let last = blocks.last().copied().unwrap_or(0);
    let ctx = Ctx {
        grids: float(data.grids),
        first,
        blocks: usize::try_from(last - first + 1).unwrap_or(0),
        draws: args.draws,
        seed: args.seed,
    };
    let levels = all_levels(&ctx, &data, args.threads);
    // sup-t over the map cells and the two sides, at the model price; the same factor at a book price
    let wide = if ctx.draws == 0 {
        f64::NAN
    } else {
        let rows: Vec<Vec<f64>> = levels
            .iter()
            .filter(|l| {
                l.price == Price::Model
                    && l.side != "all"
                    && cells.get(&l.cell).is_some_and(Cell::map)
            })
            .map(|l| l.blocks.clone())
            .collect();
        sup_t(&rows, ctx.draws, ctx.seed)
    };
    let lines = level_lines(&ctx, &cells, &data, &levels, wide);
    let delays = delay_lines(&cells, &levels);
    let gates = gate_lines(&ctx, &cells, &data);

    std::fs::create_dir_all(&args.out).with_context(|| format!("create {}", args.out.display()))?;
    let write = |name: &str, text: &str| {
        let p = args.out.join(name);
        std::fs::write(&p, text).with_context(|| format!("write {}", p.display()))
    };
    write("cells.tsv", &table(&lines))?;
    write("delay.tsv", &table(&delays))?;
    write("gates.tsv", &table(&gates))?;
    let mut stops = String::from("cell\tstop_pct\n");
    for c in cells.values() {
        let _ = writeln!(stops, "{}\t{}", c.id, c.stop_pct);
    }
    write("stops.tsv", &stops)?;
    let walk: BTreeSet<u32> = lines
        .iter()
        .filter(|l| value(l, "walk") == "yes")
        .filter_map(|l| value(l, "cell").parse().ok())
        .collect();
    let walk: Vec<String> = walk.iter().map(u32::to_string).collect();
    write("walk-cells.txt", &walk.join(","))?;

    let summary = gate_summary(&data, &cells, &gates, wide);
    write(
        "read.md",
        &report(&summary, args, data.grids, &lines, &delays),
    )?;
    println!("{summary}");
    println!(
        "book risk --fills-only: {} cells, {} lots, {} grids, cells to walk {} -> {}",
        cells.len(),
        data.trades.values().map(Vec::len).sum::<usize>(),
        data.grids,
        walk.len(),
        args.out.display()
    );
    Ok(())
}

/// The gates and counts printed: no $ and no R.
fn gate_summary(data: &Data, cells: &BTreeMap<u32, Cell>, gates: &[Line], wide: f64) -> String {
    let sum = |f: fn(&Gate) -> usize| data.gates.values().map(f).sum::<usize>();
    let mut out = format!(
        "lots {}, netting legs {}, LYNUSDT out {}, lots of cells not named {}; (b) fills later than 1 s after the order {}, before it {}, lots with no order {}; widened band = {wide:.3} SE",
        sum(|g| g.lots),
        sum(|g| g.netting_legs),
        sum(|g| g.dropped_coin),
        data.unnamed,
        sum(|g| g.late),
        sum(|g| g.early),
        sum(|g| g.unmatched),
    );
    if !data.walked_cells.is_empty() {
        let over: Vec<String> = data
            .walked_cells
            .iter()
            .filter(|&&id| cells.contains_key(&id) && !step2_allowed(data, id))
            .map(u32::to_string)
            .collect();
        let _ = write!(
            out,
            "; walked cells {}, lots the walk lacks {}, cells over 5 % unknown (no step 2): {}",
            data.walked_cells.len(),
            data.walk_missing,
            if over.is_empty() {
                "none".into()
            } else {
                over.join(",")
            }
        );
    }
    for l in gates.iter().filter(|l| MAIN.contains(&value(l, "name"))) {
        let _ = write!(
            out,
            "\n(d) {}: lots {} ({} a grid), behind the extreme {}, median {} %, bounce to break ms p10/p50/p90 {}/{}/{}, late {}, partial {}, refused {}",
            value(l, "name"),
            value(l, "lots"),
            value(l, "lots_a_grid"),
            value(l, "behind_extreme"),
            value(l, "ext_pct_median"),
            value(l, "bounce_break_ms_p10"),
            value(l, "bounce_break_ms_p50"),
            value(l, "bounce_break_ms_p90"),
            value(l, "late_1s"),
            value(l, "partial"),
            value(l, "refused"),
        );
    }
    out
}

const SHOWN: [&str; 21] = [
    "price",
    "name",
    "side",
    "trades",
    "usd",
    "lo",
    "hi",
    "se28",
    "r",
    "r_lo",
    "r_hi",
    "r_se28",
    "win_share",
    "mean_win_usd",
    "mean_loss_usd",
    "ratio_usd",
    "share_3r",
    "holm_p",
    "wide_lo",
    "walk",
    "label",
];

fn report(summary: &str, args: &Args, grids: usize, lines: &[Line], delays: &[Line]) -> String {
    let mut md = format!(
        "# The entry with the blow\n\n{summary}\n\n$ = the sum of the {grids} grids / {grids}, counts too; size = 5 $ / (stop + 7 bps), at most 500 $; one deposit of 500 $ a grid. {} draws of 3-day blocks, seed {}. Holm: normal p from the block SE over the six main sides, decides nothing.\n",
        args.draws, args.seed
    );
    let _ = write!(
        md,
        "\n## Main cells\n\n{}",
        markdown(lines, |l| MAIN.contains(&value(l, "name")), &SHOWN)
    );
    if !delays.is_empty() {
        let columns = [
            "name", "price", "side", "r_50", "r_lo_50", "r_150", "r_lo_150", "r_300", "r_lo_300",
            "delay",
        ];
        let _ = write!(md, "\n## Delay\n\n{}", markdown(delays, |_| true, &columns));
    }
    let _ = write!(
        md,
        "\n## Map cells: walked (step 1), labelled 1 or 2 (step 2) or 90 % of wins\n\n{}",
        markdown(
            lines,
            |l| {
                !MAIN.contains(&value(l, "name"))
                    && (value(l, "walk") == "yes"
                        || value(l, "label").starts_with("1:")
                        || value(l, "label").starts_with("2:")
                        || value(l, "label4") == "yes")
            },
            &SHOWN
        )
    );
    md
}

#[cfg(test)]
#[path = "followtables_tests.rs"]
mod tests;
