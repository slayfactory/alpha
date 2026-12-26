//! `book flight`: the tables of the order in flight and of the entry delay (TK-1125): the engine's cells at the model price, at the
//! real book (`book walk`) and by the fill rule of the book. Tables and counts, no verdict. Owner: «почему 50мс. у нас же задержка 4мс
//! расширенная и можно подумать над снижением до 2 мс если это чето даст» · «не забывай проверять себя в спеке на хуйню».
//!
//! A cell is read with one 500 $ deposit a grid. A cell of the `L` kind is read at `--five-pct` % of blow and more (`max1s`, for a
//! `bx` cell up to the bounce print of the order sent). `model` = the engine's net. `real` = the walked book (maker entry, taker exit;
//! a lot that crossed pays the taker entry too); an exit without a book = model less the mean of the worst quarter of the gaps of its
//! volume band. `rule` = the real price, and only the lots the book gives: a crossed one, or one whose $ printed beyond its price from
//! its arrival on reach the lot, or whose $ at its price reach what rested there on arrival plus the lot. `rule_strict` = the same
//! with prints of the very ms of the arrival left out. A `bx` order is decided anew by the best price of the other side at its
//! arrival (`real`, `rule`): where the book holds it, a lot that crossed is entered there (never worse than the limit); a lot that
//! the engine rested and the book crosses is a taker at the book's price (`bx=1`) or no trade (post-only).
//!
//! The walk is the capped one (`--cap-tape`): `old` = the walk before the cap, `cut_own` = the cap at the last print of our own
//! side newer than the book, `after` = the first book stamped strictly after the exit.
//! At the arrival the tape's last print rules; the book only when its stamp is not older than that print.
//!
//! The runs of other delays' bases come in sets of as many directories as `--run`.
//!
//! A child of `late` (and so of `rings`): the stored trades, the deposit, the band and the gap of a band are theirs.

use anyhow::{ensure, Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use super::*;
use crate::wickentry::book::store::{self, LevelAsk, Stored};
use crate::wickentry::tape::CoinTape;

/// 1 October 2026 and the last day, days since 1970: the days of the daily returns
const FIRST_DAY: i64 = 20_727;
/// a fill this soon after the arrival is a fast one, ms
const FAST_MS: i64 = 10;
const GMT4: i64 = 4 * 3_600_000;

pub struct FlightArgs {
    pub runs: Vec<PathBuf>,
    pub walk: Option<PathBuf>,
    /// the runs that hold the bases of the other delays
    pub base_runs: Vec<PathBuf>,
    pub base_walk: Vec<PathBuf>,
    /// `cell <tab> name <tab> label <tab> base cell (0 = none)`
    pub names: PathBuf,
    pub out: PathBuf,
    pub five_pct: f64,
    /// write the tables by the size of the blow (`border.rs`) in place of the others
    pub border: bool,
    /// write the joint row (`joint.rs`) in place of the others
    pub joint: bool,
    pub tape: PathBuf,
    pub books: pipeline::Opts,
    pub draws: usize,
    pub seed: u64,
    pub threads: usize,
    /// `next.rs`: the tables of the next extreme beside the flight's own
    pub next: Option<next::NextArgs>,
    /// `all_coins.rs`: the robot on every contract beside the list's run
    pub all: Option<all_coins::AllArgs>,
    /// a cell and a directory: its kept lots at the real price and its first grid's row (`flight_lots.rs`)
    pub lots: Option<(u32, PathBuf)>,
    /// `--lots` at our own side's price (`cut_own`) in place of the last print's
    pub lots_own: bool,
    /// `--lots` over the lots whose price step of the day before is under this part of the entry price; the steps come from `lots_ticks`
    pub lots_step_under: Option<f64>,
    pub lots_ticks: Vec<PathBuf>,
    /// the $ the open lots of `--lots` may hold together (500 = the deposit, no leverage); every % stays of the 500 $ deposit
    pub power: f64,
    /// `--lots` with sizes that follow the deposit (`flight_reinvest.rs`)
    pub reinvest: Option<ReinvestArgs>,
    /// `--beyond-after`: a volume band with fewer than 30 walked lots takes the charge of all lots (the walk's flag of the same name prices the exits
    /// past the last band)
    pub beyond_after: bool,
    /// `--charge-cell`: the charge of an exit without a book comes from this cell's walked lots alone, as `book new-days` charges
    /// its rows from the live cell's
    pub charge_cell: Option<u32>,
}

/// `--reinvest-lev`, `--reinvest-caps`' run directories are `runs`, `--reinvest-frozen`.
#[derive(Clone, Copy, Debug)]
pub struct ReinvestArgs {
    pub lev: f64,
    pub frozen: bool,
    /// `--order-ceil`, $ (infinite = none)
    pub ceil: f64,
}

#[path = "flight_lots.rs"]
mod lots;

#[derive(Clone, Debug)]
struct Cell {
    id: u32,
    label: String,
    base: u32,
}

impl Cell {
    /// 1 when the prints of the arrival ms stand after the order (`after` in the label), else 0.
    fn first(&self) -> i64 {
        i64::from(self.label.contains("after"))
    }

    /// The `bx` of the cell, from its label; 0 = the engine's rule.
    fn bx(&self) -> u8 {
        ["bx1", "bx2", "bx3"]
            .iter()
            .zip(1u8..)
            .find_map(|(k, n)| self.label.contains(k).then_some(n))
            .unwrap_or(0)
    }
}

/// What the book at the arrival says of a sent order.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Arrival {
    #[default]
    Unknown,
    Rests,
    /// it crosses; the price a lot of its size pays, never worse than the limit
    Crosses(f64),
}

/// An order of `blow-orders.tsv`; the last three are zero in a run without a `bx` cell.
#[derive(Clone, Debug)]
struct Order {
    key: Key,
    t_blow: i64,
    t_order: i64,
    filled: bool,
    price: f64,
    taker: bool,
    rejected: u32,
    old_ext: bool,
    max1s: f64,
    /// the size of the blow, % (NaN in a run without it)
    blow_pct: f64,
    /// sent to the exchange: `gone` is not `not sent`
    sent: bool,
}

fn read_cells(path: &Path) -> Result<Vec<Cell>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(&head, ["cell", "label", "base"])?;
    let mut out = Vec::new();
    for line in lines {
        let line = line?;
        let [cell, label, base] = tsv::fields(&line, &at)?;
        out.push(Cell {
            id: tsv::parse(cell)?,
            label: label.into(),
            base: tsv::parse(base)?,
        });
    }
    Ok(out)
}

fn read_orders(path: &Path, cells: &BTreeSet<u32>) -> Result<Vec<Order>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(
        &head,
        [
            "cell",
            "phase",
            "job",
            "coin",
            "sd",
            "t_blow_ms",
            "t_order_ms",
            "t_gone_ms",
            "gone",
            "max1s_pct",
            "price",
        ],
    )?;
    let flight = tsv::places(&head, ["cell", "taker", "rejected", "old_ext"]).ok();
    let size = tsv::places(&head, ["cell", "blow_pct"]).ok();
    let mut out = Vec::new();
    for line in lines {
        let line = line?;
        let [cell, phase, job, coin, sd, t_blow, t_order, t_gone, gone, max1s, price] =
            tsv::fields(&line, &at)?;
        let cell: u32 = tsv::parse(cell)?;
        if !cells.contains(&cell) || coin == DROPPED_COIN {
            continue;
        }
        let (mut taker, mut rejected, mut old_ext) = (false, 0, false);
        if let Some(at) = &flight {
            let [_, x, r, o] = tsv::fields(&line, at)?;
            (taker, rejected, old_ext) = (x == "1", tsv::parse(r)?, o == "1");
        }
        let mut blow_pct = f64::NAN;
        if let Some(at) = &size {
            let [_, b] = tsv::fields(&line, at)?;
            blow_pct = tsv::parse(b)?;
        }
        out.push(Order {
            key: (
                cell,
                phase.into(),
                job.into(),
                coin.into(),
                tsv::parse(sd)?,
                tsv::parse(t_gone)?,
            ),
            t_blow: tsv::parse(t_blow)?,
            t_order: tsv::parse(t_order)?,
            filled: gone == "filled",
            price: tsv::parse(price)?,
            taker,
            rejected,
            old_ext,
            max1s: tsv::parse(max1s)?,
            blow_pct,
            sent: gone != "not sent",
        });
    }
    Ok(out)
}

/// What the tape says of one lot from its order's arrival to its exit.
#[derive(Clone, Copy, Debug, Default)]
struct Said {
    day_usd: Option<f64>,
    /// $ printed beyond and at our price, from the arrival on; the same without the arrival's own ms
    beyond: [f64; 2],
    at: [f64; 2],
    /// prints and $ beyond our price within `FAST_MS` of the arrival
    fast_prints: usize,
    fast_usd: f64,
    ok: bool,
    /// the last print at or before the arrival: (time, price)
    last: Option<(i64, f64)>,
}

/// One lot of one cell with all that is read of it.
struct Lot {
    cell: u32,
    trade: Trade,
    walk: Option<f64>,
    order: Order,
    said: Said,
    rest: Option<f64>,
    bx: u8,
    /// `Cell::first`: the arrival stands this many ms before its print time
    first: i64,
    arrival: Arrival,
    /// what the book alone said at the arrival (the rule before the tape ruled)
    by_book: Arrival,
    beside: Beside,
}

/// The columns `book walk --cap-tape` adds beside its price, and the age of its book.
#[derive(Clone, Copy, Debug, Default)]
struct Beside {
    px: Option<f64>,
    tape: Option<f64>,
    old: Option<f64>,
    own: Option<f64>,
    after: Option<f64>,
    age: Option<f64>,
}

type WalkKey = (u32, String, String, String, String, String);

fn read_beside(paths: &[PathBuf]) -> Result<HashMap<WalkKey, Beside>> {
    let mut out = HashMap::new();
    for path in paths {
        let (head, lines) = tsv::open(path)?;
        let at = tsv::places(&head, ["cell", "phase", "job", "coin", "pos", "lot"])?;
        let more = tsv::places(
            &head,
            ["real_px", "tape_px", "old_px", "own_px", "after_px", "age"],
        )?;
        for line in lines {
            let line = line?;
            let [cell, phase, job, coin, pos, lot] = tsv::fields(&line, &at)?;
            let [px, tape, old, own, after, age] = tsv::fields(&line, &more)?;
            let of = |s: &str| s.parse::<f64>().ok();
            out.insert(
                (
                    tsv::parse(cell)?,
                    phase.into(),
                    job.into(),
                    coin.into(),
                    pos.into(),
                    lot.into(),
                ),
                Beside {
                    px: of(px),
                    tape: of(tape),
                    old: of(old),
                    own: of(own),
                    after: of(after),
                    age: of(age),
                },
            );
        }
    }
    Ok(out)
}

impl Lot {
    fn netted(&self) -> bool {
        self.trade.how == HOW_NETTED
    }

    /// The book crosses what the engine rested.
    fn crosses_after_all(&self) -> bool {
        self.bx > 0 && !self.order.taker && matches!(self.arrival, Arrival::Crosses(_))
    }

    /// The real result, a fraction; `gap` = the charge of an exit without a book; `None` = the book rejects a post-only order.
    fn real(&self, gap: f64) -> Option<f64> {
        if !self.netted() && (self.order.taker || self.crosses_after_all()) {
            if self.bx >= 2 {
                return None;
            }
            // the model net of a lot as if it came in as a maker: the exit and its fee are read from it
            let model = self.trade.net + if self.order.taker { FEE_ADDED } else { 0.0 };
            let exit = exit_of(&self.trade, model, self.walk, gap);
            let px = match self.arrival {
                Arrival::Crosses(px) => px,
                _ => self.trade.p_in,
            };
            return Some(net_of(self.trade.sd, px, TAKER_BPS, exit));
        }
        Some(self.walk.unwrap_or(self.trade.net - gap))
    }

    /// Does the book give the lot? `strict` = without the prints of the arrival's own ms.
    fn given(&self, strict: bool) -> bool {
        if self.order.taker || (self.bx == 1 && self.crosses_after_all()) {
            return true;
        }
        let i = usize::from(strict);
        let (beyond, at) = (
            self.said.beyond.get(i).copied().unwrap_or(0.0),
            self.said.at.get(i).copied().unwrap_or(0.0),
        );
        self.said.ok
            && (beyond >= self.trade.size || self.rest.is_some_and(|r| at >= r + self.trade.size))
    }

    /// What the result gains when the exit is priced at `px` in place of the walk's own price, a fraction.
    fn shift(&self, px: Option<f64>) -> f64 {
        match (px, self.beside.px) {
            (Some(x), Some(used)) if !self.netted() => {
                f64::from(self.trade.sd) * (x - used) / self.trade.p_in
            }
            _ => 0.0,
        }
    }

    /// $ by which the walk before the cap beat the tape's price; 0 when it did not.
    fn beat_usd(&self) -> f64 {
        match (self.beside.old, self.beside.tape) {
            (Some(o), Some(t)) if !self.netted() => {
                (f64::from(self.trade.sd) * (o - t) / self.trade.p_in).max(0.0) * self.trade.size
            }
            _ => 0.0,
        }
    }

    fn fast(&self) -> bool {
        self.trade.t_in - self.order.t_order <= FAST_MS
    }
}

/// The lots of one coin, in the order of their arrivals.
fn read_tape(root: &Path, coin: &str, lots: &[&Lot]) -> Vec<Said> {
    let mut tape = CoinTape::with_last_day(root, coin, LAST_DAY);
    let mut volumes: HashMap<i64, Option<f64>> = HashMap::new();
    lots.iter()
        .map(|l| {
            let day = l.order.t_blow.div_euclid(DAY_MS);
            let day_usd = *volumes.entry(day - 1).or_insert_with(|| {
                let from = (day - 1) * DAY_MS;
                let (usd, ok) = tape.usd(from, from + DAY_MS, from);
                ok.then_some(usd)
            });
            let from = l.order.t_order;
            let (slice, usd) =
                tape.slice_usd(from - 60_000, l.trade.t_out.max(from + FAST_MS) + 1, from);
            let upto = slice
                .t
                .partition_point(|&t| t <= from - l.first)
                .checked_sub(1);
            let mut said = Said {
                day_usd,
                ok: slice.ok,
                last: upto
                    .and_then(|i| Some((*slice.t.get(i)?, f64_from_i64(*slice.pe8.get(i)?) / 1e8))),
                ..Said::default()
            };
            let (price, sd) = (l.trade.p_in, f64::from(l.trade.sd));
            let tol = price.abs() * 1e-9;
            for ((&t, &pe8), &v) in slice.t.iter().zip(&slice.pe8).zip(&usd) {
                if t < from {
                    continue;
                }
                let past = sd * (price - f64_from_i64(pe8) / 1e8);
                let beyond = past > tol;
                if beyond && t - from <= FAST_MS {
                    said.fast_prints += 1;
                    said.fast_usd += v;
                }
                if t > l.trade.t_out {
                    continue;
                }
                for (i, (b, a)) in said.beyond.iter_mut().zip(said.at.iter_mut()).enumerate() {
                    if i == 1 && t == from {
                        continue;
                    }
                    if beyond {
                        *b += v;
                    } else if past >= -tol {
                        *a += v;
                    }
                }
            }
            said
        })
        .collect()
}

/// The asks of one coin-hour: (coin, hour), (the lot, its ask).
type Hourly = ((String, i64), Vec<(usize, LevelAsk)>);

/// The $ resting at our price at each arrival, from the stored books; `None` where the store does not cover the moment.
fn read_rest(dir: &Path, lots: &mut [Lot], threads: usize) -> Result<()> {
    let mut by: BTreeMap<(String, i64), Vec<usize>> = BTreeMap::new();
    for (i, l) in lots.iter().enumerate() {
        by.entry((l.trade.coin.clone(), l.order.t_order.div_euclid(HOUR_MS)))
            .or_default()
            .push(i);
    }
    let jobs: Vec<Hourly> = by
        .into_iter()
        .map(|(k, v)| {
            let mut asks: Vec<(usize, LevelAsk)> = v
                .into_iter()
                .filter_map(|i| {
                    lots.get(i).map(|l| {
                        let ask = LevelAsk {
                            t: l.order.t_order,
                            price: l.trade.p_in,
                            bid: l.trade.sd > 0,
                        };
                        (i, ask)
                    })
                })
                .collect();
            asks.sort_by_key(|a| a.1.t);
            (k, asks)
        })
        .collect();
    let answers = par_map(&jobs, threads, |(k, asks)| -> Result<Vec<(usize, f64)>> {
        let file = store::path(dir, &k.0, k.1)?;
        if !file.exists() {
            return Ok(Vec::new());
        }
        let stored = Stored::open(&file)?;
        let held: Vec<(usize, LevelAsk)> = asks
            .iter()
            .copied()
            .filter(|a| store::covered(&stored.cover, a.1.t))
            .collect();
        let asked: Vec<LevelAsk> = held.iter().map(|a| a.1).collect();
        Ok(held
            .iter()
            .zip(stored.level_usd(&asked)?)
            .filter_map(|(a, usd)| usd.map(|u| (a.0, u)))
            .collect())
    });
    for answer in answers {
        for (i, usd) in answer? {
            if let Some(l) = lots.get_mut(i) {
                l.rest = Some(usd);
            }
        }
    }
    Ok(())
}

/// The best price of the other side at the arrival of every `bx` lot, from the stored books (nothing is fetched).
fn read_arrivals(opts: &pipeline::Opts, lots: &mut [Lot]) -> Result<()> {
    let moments: BTreeSet<(String, i64)> = lots
        .iter()
        .filter(|l| l.bx > 0)
        .map(|l| (l.trade.coin.clone(), l.order.t_order - l.first))
        .collect();
    let jobs = pipeline::jobs(
        moments
            .iter()
            .map(|(c, t)| (c.clone(), t.div_euclid(HOUR_MS), *t)),
    );
    let pass = pipeline::pass(&jobs, opts)?;
    pass.check()?;
    let mut books = Answers::new();
    for (job, hour) in jobs.iter().zip(&pass.hours) {
        for a in &hour.answers {
            books.insert((job.coin.clone(), a.t), a.book);
        }
    }
    for l in lots.iter_mut().filter(|l| l.bx > 0) {
        let held = books
            .get(&(l.trade.coin.clone(), l.order.t_order - l.first))
            .and_then(Option::as_ref);
        let by_book = held.map_or(Arrival::Unknown, |book| {
            cross(book, l.trade.sd, l.order.price, l.trade.size)
                .map_or(Arrival::Rests, |(px, _)| Arrival::Crosses(px))
        });
        l.by_book = by_book;
        let (sd, limit) = (f64::from(l.trade.sd), l.order.price);
        // never better than the last print, never worse than the limit
        let capped = |px: f64, last: f64| {
            if sd > 0.0 {
                px.max(last).min(limit)
            } else {
                px.min(last).max(limit)
            }
        };
        l.arrival = match (held, l.said.last) {
            (Some(book), Some((at, last))) if l.order.t_order - l.first - book.age >= at => {
                match by_book {
                    Arrival::Crosses(px) => Arrival::Crosses(capped(px, last)),
                    other => other,
                }
            }
            (_, Some((_, last))) => {
                if sd * (limit - last) > limit.abs() * 1e-9 {
                    Arrival::Crosses(capped(last, last))
                } else {
                    Arrival::Rests
                }
            }
            (_, None) => by_book,
        };
    }
    Ok(())
}

/// The lots of one set of runs.
fn lots_of(
    args: &FlightArgs,
    runs: &[PathBuf],
    walk: &[PathBuf],
    spots: &[Spot],
    cells: &[Cell],
) -> Result<(Vec<Lot>, Vec<Order>, usize)> {
    let data = load(
        &Args {
            runs: runs.to_vec(),
            names: args.names.clone(),
            walk: walk.to_vec(),
            gap: GAP_FAST,
            gap_slow: GAP_SLOW,
            out: args.out.clone(),
            draws: args.draws,
            seed: args.seed,
            threads: args.threads,
        },
        spots,
    )?;
    let ids: BTreeSet<u32> = cells.iter().map(|c| c.id).collect();
    let files: Vec<PathBuf> = runs.iter().map(|d| d.join("blow-orders.tsv")).collect();
    let mut orders = Vec::new();
    for file in par_map(&files, args.threads, |p| read_orders(p, &ids)) {
        orders.extend(file?);
    }
    let of: HashMap<&Key, &Order> = orders
        .iter()
        .filter(|o| o.filled)
        .map(|o| (&o.key, o))
        .collect();
    let beside = if walk.is_empty() {
        HashMap::new()
    } else {
        read_beside(walk)?
    };
    let mut lots = Vec::new();
    for (&id, fills) in &data.fills {
        for f in fills {
            let t = &f.trade;
            let key = (
                id,
                t.phase.clone(),
                t.job.clone(),
                t.coin.clone(),
                t.sd,
                t.t_in,
            );
            let order = of.get(&key).with_context(|| {
                format!("cell {id} {} {}: a fill without an order", t.coin, t.t_in)
            })?;
            let at = (
                id,
                t.phase.clone(),
                t.job.clone(),
                t.coin.clone(),
                t.pos.clone(),
                t.lot.clone(),
            );
            lots.push(Lot {
                beside: beside.get(&at).copied().unwrap_or_default(),
                by_book: Arrival::Unknown,
                bx: cells.iter().find(|c| c.id == id).map_or(0, Cell::bx),
                first: cells.iter().find(|c| c.id == id).map_or(0, Cell::first),
                arrival: Arrival::Unknown,
                cell: id,
                trade: t.clone(),
                walk: f.walk,
                order: (*order).clone(),
                said: Said::default(),
                rest: None,
            });
        }
    }
    // the tape, a coin at a time, the heavy coins spread over the threads
    let mut by_coin: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (i, l) in lots.iter().enumerate() {
        by_coin.entry(l.trade.coin.clone()).or_default().push(i);
    }
    let mut coins: Vec<(String, Vec<usize>)> = by_coin.into_iter().collect();
    for c in &mut coins {
        c.1.sort_by_key(|&i| lots.get(i).map_or(0, |l| l.order.t_order));
    }
    coins.sort_by_key(|c| std::cmp::Reverse(c.1.len()));
    let mut order: Vec<usize> = (0..coins.len()).collect();
    order.sort_by_key(|i| (i % args.threads.max(1), *i));
    let dealt: Vec<&(String, Vec<usize>)> = order.iter().filter_map(|&i| coins.get(i)).collect();
    let said = par_map(&dealt, args.threads, |c| {
        let list: Vec<&Lot> = c.1.iter().filter_map(|&i| lots.get(i)).collect();
        read_tape(&args.tape, &c.0, &list)
    });
    for (c, list) in dealt.iter().zip(said) {
        for (&i, s) in c.1.iter().zip(list) {
            if let Some(l) = lots.get_mut(i) {
                l.said = s;
            }
        }
    }
    read_rest(&args.books.store, &mut lots, args.threads)?;
    read_arrivals(&args.books, &mut lots)?;
    Ok((lots, orders, data.grids))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Price {
    Model,
    Real,
    Rule,
    RuleStrict,
    Old,
    Own,
    After,
    /// the walk file's `tape_px`: in a walk run with `--cap-own` the last print of our own side itself, one print with no size walked (a ceiling, not a price of the exit), not the walk capped at the tape; the tables keep the word `tape_cap`
    Tape,
}

impl Price {
    fn word(self) -> &'static str {
        match self {
            Price::Model => "model",
            Price::Real => "real",
            Price::Rule => "rule",
            Price::RuleStrict => "rule_strict",
            Price::Old => "old_walk",
            Price::Own => "cut_own",
            Price::After => "after_book",
            Price::Tape => "tape_cap",
        }
    }
}

/// `--beyond-after`: a volume band with fewer walked lots than this has no charge of its own.
const BAND_LOTS: usize = 30;

/// The charge of an exit without a book: the mean of the worst quarter of model-minus-walk of its volume band, over every walked lot
/// that neither netted nor crossed.
struct Charges {
    bands: BTreeMap<usize, f64>,
    any: f64,
    /// there is a walked lot
    booked: bool,
}

impl Charges {
    fn of(lots: &[Lot]) -> Charges {
        Charges::of_at_least(lots, 0)
    }

    /// `of` where a band with fewer than `min` walked lots is as a band without one: it takes the charge of all lots.
    fn of_at_least<'a>(lots: impl IntoIterator<Item = &'a Lot>, min: usize) -> Charges {
        let mut by_band: HashMap<usize, Vec<f64>> = HashMap::new();
        let mut every = Vec::new();
        for l in lots.into_iter().filter(|l| !l.netted() && !l.order.taker) {
            if let Some(w) = l.walk {
                by_band
                    .entry(band_of(l.said.day_usd))
                    .or_default()
                    .push(l.trade.net - w);
                every.push(l.trade.net - w);
            }
        }
        Charges::of_gaps(by_band, every, min)
    }

    fn of_gaps(by_band: HashMap<usize, Vec<f64>>, every: Vec<f64>, min: usize) -> Charges {
        Charges {
            booked: !every.is_empty(),
            any: worst_quarter(every),
            bands: by_band
                .into_iter()
                .filter(|(_, v)| v.len() >= min)
                .map(|(b, v)| (b, worst_quarter(v)))
                .collect(),
        }
    }

    fn at(&self, l: &Lot) -> f64 {
        self.of_band(band_of(l.said.day_usd))
    }

    fn of_band(&self, band: usize) -> f64 {
        self.bands.get(&band).copied().unwrap_or(self.any)
    }
}

/// The 3-day blocks of the lots, a grid's $ of each.
fn ctx_of(args: &FlightArgs, lots: &[Lot], grids: usize) -> Ctx {
    let blocks: BTreeSet<i64> = lots.iter().map(|l| block_of(l.trade.t_in)).collect();
    let first = blocks.first().copied().unwrap_or(0);
    let last = blocks.last().copied().unwrap_or(0);
    Ctx {
        grids: float(grids),
        first,
        blocks: usize::try_from(last - first + 1).unwrap_or(0),
        draws: args.draws,
        seed: args.seed,
    }
}

/// The trades of a cell at one price, the deposit granted anew.
fn priced(lots: &[&Lot], price: Price, gaps: &Charges) -> Vec<Trade> {
    priced_within(lots, price, gaps, DEPOSIT)
}

/// `priced` with the buying power of the deposit.
fn priced_within(lots: &[&Lot], price: Price, gaps: &Charges, power: f64) -> Vec<Trade> {
    let mut out = priced_raw(lots, price, gaps);
    grant_within(&mut out, power);
    out
}

/// The trades of a cell at one price in the deposit's order, none granted yet.
fn priced_raw(lots: &[&Lot], price: Price, gaps: &Charges) -> Vec<Trade> {
    let mut out: Vec<Trade> = lots
        .iter()
        .filter(|l| match price {
            Price::Model | Price::Real | Price::Old | Price::Own | Price::After | Price::Tape => {
                true
            }
            Price::Rule => l.given(false),
            Price::RuleStrict => l.given(true),
        })
        .filter_map(|l| {
            let mut t = l.trade.clone();
            if price != Price::Model {
                t.net = l.real(gaps.at(l))?
                    + match price {
                        Price::Old => l.shift(l.beside.old),
                        Price::Own => l.shift(l.beside.own),
                        Price::After => l.shift(l.beside.after),
                        Price::Tape => l.shift(l.beside.tape),
                        _ => 0.0,
                    };
            }
            Some(t)
        })
        .collect();
    out.sort_by(|a, b| {
        (&a.phase, a.t_in, &a.coin, &a.job, &a.pos)
            .cmp(&(&b.phase, b.t_in, &b.coin, &b.job, &b.pos))
    });
    out
}

/// The annualised mean over the standard deviation of the daily returns of the deposit, by the day of the exit (GMT+4), days without a
/// trade included.
fn sharpe(trades: &[&Trade]) -> f64 {
    let days = usize::try_from(LAST_DAY - FIRST_DAY + 1).unwrap_or(1);
    let mut r = vec![0.0f64; days];
    for t in trades {
        let d = (t.t_out + GMT4).div_euclid(DAY_MS) - FIRST_DAY;
        let d = usize::try_from(d).unwrap_or(0).min(days - 1);
        if let Some(x) = r.get_mut(d) {
            *x += usd_of(t) / DEPOSIT;
        }
    }
    let m = mean(&r);
    let var = r.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / float(days - 1);
    m / var.sqrt() * 365f64.sqrt()
}

/// The money columns of one (cell, price, side) against the same of its base cell.
fn row(ctx: &Ctx, trades: &[Trade], base: Option<&[Trade]>, old: Option<&[Trade]>, sd: i8) -> Line {
    let t = taken(trades, sd);
    let blocks = blocks_of(ctx, &t);
    let (lo, hi, _) = ctx.band(&blocks);
    let usd: f64 = blocks.iter().sum();
    let mut l = Line::new();
    // `by_block` is already a grid's $
    num(&mut l, "usd", usd);
    num(&mut l, "pct_of_500", usd / DEPOSIT * 100.0);
    num(&mut l, "lo", lo);
    num(&mut l, "hi", hi);
    num(&mut l, "trades", ctx.per_grid(t.len()));
    let wins: Vec<f64> = t.iter().map(|x| usd_of(x)).filter(|&v| v > 0.0).collect();
    let losses: Vec<f64> = t.iter().map(|x| usd_of(x)).filter(|&v| v <= 0.0).collect();
    num(&mut l, "wins", ctx.per_grid(wins.len()));
    num(&mut l, "losses", ctx.per_grid(losses.len()));
    num(
        &mut l,
        "mfe_bps",
        mean(&t.iter().map(|x| x.mfe * 1e4).collect::<Vec<_>>()),
    );
    num(
        &mut l,
        "mae_bps",
        mean(&t.iter().map(|x| x.mae * 1e4).collect::<Vec<_>>()),
    );
    num(&mut l, "win_over_loss", mean(&wins) / -mean(&losses));
    let mut grids: BTreeMap<&str, Vec<&Trade>> = BTreeMap::new();
    let mut months: BTreeMap<u32, f64> = BTreeMap::new();
    for x in &t {
        grids.entry(x.phase.as_str()).or_default().push(x);
        *months.entry(month_of(x.t_out)).or_default() += usd_of(x) / ctx.grids;
    }
    let drawdowns: Vec<f64> = grids
        .values()
        .map(|v| {
            let mut seq: Vec<(i64, f64)> = v.iter().map(|t| (t.t_out, usd_of(t))).collect();
            drawdown_of(&mut seq).0
        })
        .collect();
    let sharpes: Vec<f64> = grids.values().map(|v| sharpe(v)).collect();
    num(&mut l, "dd_mean", mean(&drawdowns));
    num(
        &mut l,
        "dd_worst",
        drawdowns.iter().copied().fold(f64::NAN, f64::max),
    );
    num(&mut l, "sharpe", mean(&sharpes));
    num(
        &mut l,
        "worst_usd",
        t.iter().map(|x| usd_of(x)).fold(f64::NAN, f64::min),
    );
    let (mut diff, mut dlo, mut dhi) = (f64::NAN, f64::NAN, f64::NAN);
    if let Some(base) = base {
        let b = blocks_of(ctx, &taken(base, sd));
        let d: Vec<f64> = blocks.iter().zip(&b).map(|(v, b)| v - b).collect();
        let (x, y, _) = ctx.band(&d);
        (diff, dlo, dhi) = (d.iter().sum::<f64>(), x, y);
    }
    num(&mut l, "diff_base", diff);
    num(&mut l, "diff_lo", dlo);
    num(&mut l, "diff_hi", dhi);
    // the ten best of each grid out
    let ten: f64 = grids
        .values()
        .map(|v| {
            let mut of: Vec<f64> = v.iter().map(|t| usd_of(t)).collect();
            of.sort_by(|a, b| b.total_cmp(a));
            of.iter().take(10).sum::<f64>()
        })
        .sum::<f64>()
        / ctx.grids;
    num(&mut l, "without_ten_best", usd - ten);
    let (mut diff, mut dlo, mut dhi) = (f64::NAN, f64::NAN, f64::NAN);
    if let Some(old) = old {
        let b = blocks_of(ctx, &taken(old, sd));
        let d: Vec<f64> = blocks.iter().zip(&b).map(|(v, b)| v - b).collect();
        let (x, y, _) = ctx.band(&d);
        (diff, dlo, dhi) = (d.iter().sum::<f64>(), x, y);
    }
    num(&mut l, "vs_old_walk", diff);
    num(&mut l, "vs_old_lo", dlo);
    num(&mut l, "vs_old_hi", dhi);
    let months: Vec<String> = months
        .into_iter()
        .map(|(m, usd)| format!("{}:{usd:.1}", month_name(m)))
        .collect();
    put(&mut l, "months", join_or_dash(&months));
    l
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v.get(v.len() / 2).copied().unwrap_or(f64::NAN)
}

/// How the lots of a cell came in, a grid: crossed, at an old extreme, after a rejection, fast ones; $ at the model and the real price
/// before the deposit.
fn kinds(ctx: &Ctx, lots: &[&Lot], orders: &[&Order], gaps: &Charges) -> Line {
    let mut l = Line::new();
    num(&mut l, "lots", ctx.per_grid(lots.len()));
    let usd = |l: &mut Line, name: &str, keep: &dyn Fn(&Lot) -> bool| {
        let of: Vec<&&Lot> = lots.iter().filter(|x| keep(x)).collect();
        num(l, format!("{name}_n"), ctx.per_grid(of.len()));
        let model: f64 = of.iter().map(|x| x.trade.size * x.trade.net).sum();
        let real: f64 = of
            .iter()
            .map(|x| x.trade.size * x.real(gaps.at(x)).unwrap_or(0.0))
            .sum();
        num(l, format!("{name}_model"), model / ctx.grids);
        num(l, format!("{name}_real"), real / ctx.grids);
    };
    usd(&mut l, "crossed", &|x| x.order.taker);
    usd(&mut l, "old_extreme", &|x| x.order.old_ext);
    usd(&mut l, "after_reject", &|x| x.order.rejected > 0);
    usd(&mut l, "book_unknown", &|x| x.walk.is_none());
    usd(&mut l, "fast", &Lot::fast);
    usd(&mut l, "not_given", &|x| !x.given(false));
    usd(&mut l, "book_crosses_a_rested", &Lot::crosses_after_all);
    usd(&mut l, "book_rests_a_crossed", &|x| {
        x.order.taker && x.arrival == Arrival::Rests
    });
    usd(&mut l, "arrival_book_unknown", &|x| {
        x.bx > 0 && x.arrival == Arrival::Unknown
    });
    let beat: Vec<&&Lot> = lots.iter().filter(|x| x.beat_usd() > 0.0).collect();
    for (name, stops) in [("beat", false), ("beat_stop", true)] {
        let of = beat.iter().filter(|x| !stops || x.trade.how == HOW_STOP);
        num(
            &mut l,
            format!("{name}_n"),
            ctx.per_grid(of.clone().count()),
        );
        num(
            &mut l,
            format!("{name}_usd"),
            of.map(|x| x.beat_usd()).sum::<f64>() / ctx.grids,
        );
    }
    for (name, stops) in [("age", false), ("age_stop", true)] {
        let mut ages: Vec<f64> = lots
            .iter()
            .filter(|x| !stops || x.trade.how == HOW_STOP)
            .filter_map(|x| x.beside.age)
            .collect();
        ages.sort_by(f64::total_cmp);
        let at = |share: usize| {
            ages.get(ages.len().saturating_sub(1) * share / 100)
                .copied()
                .unwrap_or(f64::NAN)
        };
        num(&mut l, format!("{name}_p50"), at(50));
        num(&mut l, format!("{name}_p95"), at(95));
    }
    usd(&mut l, "arrival_differs_from_book_rule", &|x| {
        x.bx > 0
            && std::mem::discriminant(&x.arrival) != std::mem::discriminant(&x.by_book)
            && x.by_book != Arrival::Unknown
    });
    num(
        &mut l,
        "orders_rejected",
        ctx.per_grid(orders.iter().filter(|o| o.rejected > 0).count()),
    );
    num(&mut l, "orders", ctx.per_grid(orders.len()));
    let rest: Vec<f64> = lots.iter().filter_map(|x| x.rest).collect();
    num(&mut l, "rest_known_n", ctx.per_grid(rest.len()));
    num(&mut l, "rest_usd_med", median(rest));
    let fast: Vec<&&Lot> = lots.iter().filter(|x| x.fast()).collect();
    num(
        &mut l,
        "fast_prints_med",
        median(fast.iter().map(|x| float(x.said.fast_prints)).collect()),
    );
    num(
        &mut l,
        "fast_beyond_usd_med",
        median(fast.iter().map(|x| x.said.fast_usd).collect()),
    );
    l
}

pub fn run(args: &FlightArgs) -> Result<()> {
    let cells = read_cells(&args.names)?;
    let spots = read_spots(&args.names)?;
    let ids_of = |runs: &[PathBuf]| -> Result<BTreeSet<u32>> {
        let mut ids = BTreeSet::new();
        if let Some(dir) = runs.first() {
            let (head, lines) = tsv::open(&dir.join("fills.tsv"))?;
            let at = tsv::places(&head, ["cell"])?;
            for line in lines {
                let line = line?;
                let [cell] = tsv::fields(&line, &at)?;
                ids.insert(tsv::parse(cell)?);
            }
        }
        Ok(ids)
    };
    let mut lots = Vec::new();
    let mut orders = Vec::new();
    let mut grids = 0;
    let own: Vec<PathBuf> = args.walk.iter().cloned().collect();
    let sets = std::iter::once((args.runs.as_slice(), own.as_slice())).chain(
        args.base_runs
            .chunks(args.runs.len().max(1))
            .map(|c| (c, args.base_walk.as_slice())),
    );
    for (runs, walk) in sets {
        let here = ids_of(runs)?;
        let spots: Vec<Spot> = spots
            .iter()
            .filter(|s| here.contains(&s.id))
            .map(|s| spot(s.id, &s.name))
            .collect::<Result<_>>()?;
        let cells: Vec<Cell> = cells
            .iter()
            .filter(|c| here.contains(&c.id))
            .cloned()
            .collect();
        let (l, o, g) = lots_of(args, runs, walk, &spots, &cells)?;
        lots.extend(l);
        orders.extend(o);
        grids = g;
    }
    ensure!(grids > 0, "no run directory");
    if args.all.is_some() {
        // the walked exit of a lot and, under `bx`, the arrival of its order: a book hour the store lacks is silent in both readers
        all_coins::covered(
            &args.books,
            all_coins::moments(lots.iter().map(|l| {
                (
                    l.trade.coin.as_str(),
                    l.walk.is_some().then_some(l.trade.t_out),
                    (l.bx > 0).then_some(l.order.t_order - l.first),
                )
            }))
            .into_iter(),
        )?;
    }

    let min = if args.beyond_after { BAND_LOTS } else { 0 };
    let gaps = match args.charge_cell {
        Some(id) => {
            ensure!(
                lots.iter().any(|l| l.cell == id),
                "no lot of the charge cell {id}"
            );
            Charges::of_at_least(lots.iter().filter(|l| l.cell == id), 0)
        }
        None => Charges::of_at_least(&lots, min),
    };
    let ctx = ctx_of(args, &lots, grids);

    if args.border || args.joint {
        let read = border::Read {
            ctx: &ctx,
            cells: &cells,
            lots: &lots,
            orders: &orders,
            gaps: &gaps,
            booked: gaps.booked,
        };
        let steps = joint::Steps::read(&args.tape, &lots, args.threads);
        if args.joint {
            return joint::write(&read, &steps, &args.out);
        }
        return border::write(&read, &steps, &args.out);
    }

    // an `L` cell is read at `five_pct` % and more
    let read_at = |c: &Cell, max1s: f64| !c.label.starts_with('L') || max1s >= args.five_pct;
    let lots_at = |id: u32| -> Vec<&Lot> {
        cells
            .iter()
            .find(|c| c.id == id)
            .map_or_else(Vec::new, |c| {
                lots.iter()
                    .filter(|l| l.cell == id && read_at(c, l.order.max1s))
                    .collect()
            })
    };
    let prices: &[Price] = if gaps.booked {
        &[
            Price::Model,
            Price::Real,
            Price::Rule,
            Price::RuleStrict,
            Price::Old,
            Price::Own,
            Price::After,
        ]
    } else {
        &[Price::Model]
    };
    let (mut table_lines, mut kind_lines) = (Vec::new(), Vec::new());
    for c in &cells {
        let own = lots_at(c.id);
        if own.is_empty() {
            continue;
        }
        let base = lots_at(c.base);
        let mine: Vec<&Order> = orders
            .iter()
            .filter(|o| o.key.0 == c.id && read_at(c, o.max1s))
            .collect();
        for &price in prices {
            let trades = priced(&own, price, &gaps);
            let of_base = (!base.is_empty()).then(|| priced(&base, price, &gaps));
            let old = (price == Price::Real).then(|| priced(&own, Price::Old, &gaps));
            for (side, sd) in [("all", 0i8), ("long", 1), ("short", -1)] {
                let mut line = Line::new();
                put(&mut line, "cell", c.id);
                put(&mut line, "label", &c.label);
                put(&mut line, "price", price.word());
                put(&mut line, "side", side);
                put(&mut line, "base", c.base);
                line.extend(row(&ctx, &trades, of_base.as_deref(), old.as_deref(), sd));
                table_lines.push(line);
            }
        }
        let mut line = Line::new();
        put(&mut line, "cell", c.id);
        put(&mut line, "label", &c.label);
        line.extend(kinds(&ctx, &own, &mine, &gaps));
        kind_lines.push(line);
    }

    if let Some((id, dir)) = &args.lots {
        lots::write(&ctx, &lots_at(*id), &gaps, args, dir)?;
    }

    std::fs::create_dir_all(&args.out).with_context(|| format!("create {}", args.out.display()))?;
    for (name, lines) in [("table.tsv", &table_lines), ("kinds.tsv", &kind_lines)] {
        let p = args.out.join(name);
        std::fs::write(&p, table(lines)).with_context(|| format!("write {}", p.display()))?;
    }
    if let Some(n) = &args.next {
        next::write(args, n, &lots, &cells, &gaps, &ctx, grids)?;
    }
    if let Some(a) = &args.all {
        all_coins::write(args, a, &lots, &orders, &cells, &gaps, &ctx)?;
    }
    println!(
        "book flight: {} cells, {} lots, {grids} grids, gap of an unknown exit {:.1} bps -> {}",
        cells.len(),
        lots.len(),
        gaps.any * 1e4,
        args.out.display()
    );
    Ok(())
}

#[path = "border.rs"]
pub mod border;

#[path = "joint.rs"]
pub mod joint;

#[path = "wait.rs"]
pub mod wait;

#[path = "all_coins.rs"]
pub mod all_coins;

#[path = "next.rs"]
pub mod next;
