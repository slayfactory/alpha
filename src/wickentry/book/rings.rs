//! `book rings`: the reading tables of the map of the blow (PS-1476, `macd-exit/blow-map-prereg.md` § 4). Tables and gates only, no verdict.
//! Owner: «Почему именно 4% за одну секунду?» · «нет выход может быть любой какой придумаешь но соответствующий риску профит должен быть тогжа».
//!
//! A child of `followtables` (and so of `risktables`): the band, the R, win / loss, МПП / МПУ, months, ten best and three coins are theirs.
//! A trade is a filled lot. A leg that only nets another (`how` 21, gone at the moment of its fill) is dropped from everything. One 500 $
//! deposit a cell and grid, first come, a lot is taken only while its whole size fits (`grant`); presence of a fill asks every lot.

use anyhow::{ensure, Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};

use super::*;
use crate::wickentry::book::walk::MAKER_BPS;

/// The engine sizes a lot by the stop and both fees (maker and taker).
const PLAN_FEES: f64 = (MAKER_BPS + TAKER_BPS) * 1e-4;
/// «the same trade»: the same coin, side and grid within this much of the fill
const NEAR_MS: i64 = 60_000;
/// the blows of the map, tenths of a percent, and its windows, ms
const BLOWS10: [u32; 6] = [25, 30, 40, 50, 60, 80];
const WINDOWS: [u32; 5] = [250, 500, 1000, 2000, 5000];
/// the stop of the `a` cells, %
const A_STOP_PCT: f64 = 1.5;
/// the stop of the `q` cells without a row in `rr-lots.tsv`: a quarter of the blow, at most 5 %
const Q_SHARE: f64 = 0.25;
const Q_CAP_PCT: f64 = 5.0;
/// a blow under this much within one second is slow
const SLOW_PCT: f64 = 4.0;
/// lower edges of the size rings, %
const RINGS: [f64; 6] = [2.5, 3.0, 4.0, 5.0, 6.0, 8.0];
const CENTRE: &str = "q-be4-w1000";
/// MAIN 1: the neighbours of the centre, the 2 % bounce in all of them
const MAIN1: [&str; 8] = [
    "q-be3-w500-bb2",
    "q-be3-w1000-bb2",
    "q-be3-w2000-bb2",
    "q-be4-w500",
    "q-be4-w2000",
    "q-be5-w500-bb2",
    "q-be5-w1000-bb2",
    "q-be5-w2000-bb2",
];
/// the one second cells with a 2 % bounce
const UNION_1S: [&str; 5] = [
    "q-be2.5-w1000-bb2",
    "q-be3-w1000-bb2",
    CENTRE,
    "q-be5-w1000-bb2",
    "q-be6-w1000-bb2",
];

pub struct Args {
    pub runs: Vec<PathBuf>,
    /// `cell, name, base, twin` with a header
    pub names: PathBuf,
    /// `--out` tables of `book walk` over the same fills
    pub walk: Vec<PathBuf>,
    /// $ a trade the model price is over the real one, fast blows and slow ones
    pub gap: f64,
    pub gap_slow: f64,
    pub out: PathBuf,
    pub draws: usize,
    pub seed: u64,
    pub threads: usize,
}

/// A row of the names: `q-be4-w1000[-bb2]`.
#[derive(Clone, Debug)]
struct Spot {
    id: u32,
    name: String,
    /// `q` or `a`
    stop: char,
    blow10: u32,
    window: u32,
    /// the bounce held at 2 %
    held: bool,
}

fn spot(id: u32, name: &str) -> Result<Spot> {
    let parts: Vec<&str> = name.split('-').collect();
    let (&[stop, blow, window], rest) = parts.split_at_checked(3).context("a name of 3 parts")?
    else {
        anyhow::bail!("a name of 3 parts");
    };
    let held = match rest {
        [] => false,
        ["bb2"] => true,
        _ => anyhow::bail!("the fourth part is bb2"),
    };
    let blow: f64 = tsv::parse(blow.strip_prefix("be").context("be")?)?;
    let blow10 = BLOWS10
        .into_iter()
        .find(|&b| (f64::from(b) / 10.0 - blow).abs() < 1e-9)
        .with_context(|| format!("blow {blow}"))?;
    Ok(Spot {
        id,
        name: name.into(),
        stop: stop.chars().next().context("stop")?,
        blow10,
        window: tsv::parse(window.strip_prefix('w').context("w")?)?,
        held,
    })
}

impl Spot {
    fn at(&self, list: &[u32], v: u32) -> usize {
        list.iter().position(|&x| x == v).unwrap_or(0)
    }

    /// (grid steps from the centre, window, blow): the smaller comes first.
    fn rank(&self) -> (usize, u32, u32) {
        let dist =
            self.at(&BLOWS10, self.blow10).abs_diff(2) + self.at(&WINDOWS, self.window).abs_diff(2);
        (dist, self.window, self.blow10)
    }
}

/// The rows one step of the blow or of the window from `me`, under the same stop and the same bounce rule: a 2 % row looks for 2 % rows
/// (`bb2`, else the 4 % row), a scaled row for scaled ones; the 4 % row is both.
fn neighbours_of<'a>(spots: &'a [Spot], me: &Spot) -> Vec<&'a Spot> {
    let b = me.at(&BLOWS10, me.blow10);
    let w = me.at(&WINDOWS, me.window);
    let mut out = Vec::new();
    for (bi, wi) in [
        (b.checked_sub(1), Some(w)),
        (b.checked_add(1), Some(w)),
        (Some(b), w.checked_sub(1)),
        (Some(b), w.checked_add(1)),
    ] {
        let (Some(&blow), Some(&window)) = (
            bi.and_then(|i| BLOWS10.get(i)),
            wi.and_then(|i| WINDOWS.get(i)),
        ) else {
            continue;
        };
        let at = |held: bool| {
            spots.iter().find(|s| {
                s.stop == me.stop && s.blow10 == blow && s.window == window && s.held == held
            })
        };
        let found = if me.blow10 != 40 && me.held {
            at(true).or_else(|| at(false).filter(|s| s.blow10 == 40))
        } else if me.blow10 == 40 {
            at(true).or_else(|| at(false))
        } else {
            at(false)
        };
        out.extend(found);
    }
    out
}

/// A filled lot with the blow of its order.
#[derive(Clone, Debug)]
struct Fill {
    cell: u32,
    trade: Trade,
    /// the order's `blow_pct`, `max1s_pct` (NaN without an order)
    blow: f64,
    max1s: f64,
    /// the walk knows the price of this lot: its result, a fraction
    walk: Option<f64>,
    stamp: Stamp,
}

/// The order's times and reference price (`elsewhere` reads the tape by them); zeros where the table lacks the columns.
#[derive(Clone, Copy, Debug, Default)]
struct Stamp {
    t_blow: i64,
    t_bounce: i64,
    t_order: i64,
    ref_p: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum View {
    Model,
    /// the model price minus the gap
    Gap,
    /// the walk's price where it is known, else the model price minus the gap
    Real,
}

impl View {
    const ALL: [View; 3] = [View::Model, View::Gap, View::Real];

    fn name(self) -> &'static str {
        match self {
            View::Model => "model",
            View::Gap => "gap",
            View::Real => "real",
        }
    }
}

struct Gaps {
    fast: f64,
    slow: f64,
}

impl Fill {
    /// The trade at a price: `net` is its result there.
    fn at(&self, view: View, gaps: &Gaps) -> Trade {
        let mut t = self.trade.clone();
        let gap = if self.max1s < SLOW_PCT {
            gaps.slow
        } else {
            gaps.fast
        };
        let less = t.net - gap / t.size;
        t.net = match view {
            View::Model => t.net,
            View::Gap => less,
            View::Real => self.walk.unwrap_or(less),
        };
        t.unknown = view == View::Real && self.walk.is_none();
        t
    }

    fn near(&self, other: &Fill) -> bool {
        let (a, b) = (&self.trade, &other.trade);
        a.phase == b.phase && a.coin == b.coin && a.sd == b.sd && (a.t_in - b.t_in).abs() <= NEAR_MS
    }
}

/// (grid, coin, side) -> fills of one cell.
type Index<'a> = HashMap<(&'a str, &'a str, i8), Vec<&'a Fill>>;

fn index<'a>(fills: impl IntoIterator<Item = &'a Fill>) -> Index<'a> {
    let mut out: Index<'a> = HashMap::new();
    for f in fills {
        let t = &f.trade;
        out.entry((t.phase.as_str(), t.coin.as_str(), t.sd))
            .or_default()
            .push(f);
    }
    out
}

fn has_near(idx: &Index<'_>, f: &Fill) -> bool {
    let t = &f.trade;
    idx.get(&(t.phase.as_str(), t.coin.as_str(), t.sd))
        .is_some_and(|v| v.iter().any(|o| o.near(f)))
}

/// Own trades: those of `of` the cell of `idx` has no fill near.
fn own<'a>(of: &[&'a Fill], idx: &Index<'_>) -> Vec<&'a Fill> {
    of.iter().copied().filter(|f| !has_near(idx, f)).collect()
}

/// The same trade in several cells counts once: `cands` carry the rank of their cell (the smaller wins); a cell never drops its own.
fn dedup(mut cands: Vec<((usize, u32, u32), &Fill)>) -> Vec<&Fill> {
    cands.sort_by(|a, b| {
        (a.0, a.1.trade.t_in, &a.1.trade.coin, &a.1.trade.phase).cmp(&(
            b.0,
            b.1.trade.t_in,
            &b.1.trade.coin,
            &b.1.trade.phase,
        ))
    });
    let mut kept: Vec<&Fill> = Vec::new();
    let mut idx: HashMap<(&str, &str, i8), Vec<usize>> = HashMap::new();
    for (_, f) in cands {
        let t = &f.trade;
        let at = idx
            .entry((t.phase.as_str(), t.coin.as_str(), t.sd))
            .or_default();
        if at
            .iter()
            .filter_map(|&i| kept.get(i))
            .any(|k| k.cell != f.cell && k.near(f))
        {
            continue;
        }
        at.push(kept.len());
        kept.push(f);
    }
    kept
}

/// The size ring of a largest move within one second, `None` below the first edge.
fn ring(max1s: f64) -> Option<&'static str> {
    const NAMES: [&str; 6] = ["[2.5,3)", "[3,4)", "[4,5)", "[5,6)", "[6,8)", "[8,..)"];
    let at = RINGS.iter().rposition(|&lo| max1s >= lo)?;
    NAMES.get(at).copied()
}

/// An order of `blow-orders.tsv` that filled.
#[derive(Clone, Copy)]
struct Sent {
    price: f64,
    blow: f64,
    max1s: f64,
    stamp: Stamp,
}

type SentKey = (u32, String, String, String, i8, i64);

fn read_sent(path: &Path) -> Result<HashMap<SentKey, Sent>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(
        &head,
        [
            "cell",
            "phase",
            "job",
            "coin",
            "sd",
            "t_gone_ms",
            "gone",
            "price",
            "blow_pct",
            "max1s_pct",
        ],
    )?;
    let extra = ["t_blow_ms", "t_bounce_ms", "t_order_ms", "ref_price"]
        .map(|n| head.iter().position(|h| h == n));
    let mut out = HashMap::new();
    for line in lines {
        let line = line?;
        let [cell, phase, job, coin, sd, t_gone, gone, price, blow, max1s] =
            tsv::fields(&line, &at)?;
        if gone != "filled" {
            continue;
        }
        let [t_blow, t_bounce, t_order, ref_p] =
            extra.map(|i| i.and_then(|i| line.split('\t').nth(i)));
        let ms = |v: Option<&str>| v.and_then(|v| v.parse().ok()).unwrap_or(0);
        let stamp = Stamp {
            t_blow: ms(t_blow),
            t_bounce: ms(t_bounce),
            t_order: ms(t_order),
            ref_p: ref_p.and_then(|v| v.parse().ok()).unwrap_or(0.0),
        };
        out.insert(
            (
                tsv::parse(cell)?,
                phase.into(),
                job.into(),
                coin.into(),
                tsv::parse(sd)?,
                tsv::parse(t_gone)?,
            ),
            Sent {
                price: tsv::parse(price)?,
                blow: tsv::parse(blow)?,
                max1s: tsv::parse(max1s)?,
                stamp,
            },
        );
    }
    Ok(out)
}

/// (cell, phase, job, coin, pos, sd, t_in) -> the stop of the lot, %.
type Stops = HashMap<(u32, String, String, String, String, i8, i64), f64>;

fn read_stops(path: &Path) -> Result<Stops> {
    let mut out = HashMap::new();
    if !path.exists() {
        return Ok(out);
    }
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(
        &head,
        [
            "cell", "phase", "job", "coin", "pos", "sd", "t_in_ms", "r_pct",
        ],
    )?;
    for line in lines {
        let line = line?;
        let [cell, phase, job, coin, pos, sd, t_in, r] = tsv::fields(&line, &at)?;
        out.insert(
            (
                tsv::parse(cell)?,
                phase.into(),
                job.into(),
                coin.into(),
                pos.into(),
                tsv::parse(sd)?,
                tsv::parse(t_in)?,
            ),
            tsv::parse(r)?,
        );
    }
    Ok(out)
}

/// The counts of one cell, all grids.
#[derive(Default, Clone)]
struct Count {
    lots: usize,
    phantom: usize,
    dropped_coin: usize,
    no_order: usize,
    other_price: usize,
    two_fills: usize,
    small_blow: usize,
    no_stop: usize,
    refused: usize,
    known: usize,
}

struct Loaded {
    fills: BTreeMap<u32, Vec<Fill>>,
    counts: BTreeMap<u32, Count>,
    /// the fills without an order and the orders with two
    bad: Vec<Line>,
    grids: usize,
    unnamed: usize,
    lots: usize,
}

/// One grid: its fills with their orders, one pass over each file.
fn load_grid(dir: &Path, by: &HashMap<u32, &Spot>) -> Result<Loaded> {
    let lots = read_fills(&[dir.join("fills.tsv")], &[])?;
    let sent = read_sent(&dir.join("blow-orders.tsv"))?;
    let stops = read_stops(&dir.join("rr-lots.tsv"))?;
    let mut out = Loaded {
        fills: by.keys().map(|&id| (id, Vec::new())).collect(),
        counts: by.keys().map(|&id| (id, Count::default())).collect(),
        bad: Vec::new(),
        grids: 1,
        unnamed: 0,
        lots: 0,
    };
    let mut seen: HashMap<SentKey, usize> = HashMap::new();
    for l in lots {
        let (Some(s), Some(list), Some(n)) = (
            by.get(&l.cell),
            out.fills.get_mut(&l.cell),
            out.counts.get_mut(&l.cell),
        ) else {
            out.unnamed += 1;
            continue;
        };
        if l.how == HOW_NETTED && l.t_in == l.t_out {
            n.phantom += 1;
            continue;
        }
        if l.coin == DROPPED_COIN {
            n.dropped_coin += 1;
            continue;
        }
        n.lots += 1;
        out.lots += 1;
        let key: SentKey = (
            l.cell,
            l.phase.clone(),
            l.job.clone(),
            l.coin.clone(),
            l.sd,
            l.t_in,
        );
        let order = sent.get(&key).copied();
        let row = |what: &str| {
            let mut line = Line::new();
            put(&mut line, "what", what);
            put(&mut line, "cell", l.cell);
            put(&mut line, "name", &s.name);
            put(&mut line, "grid", &l.phase);
            put(&mut line, "coin", &l.coin);
            put(&mut line, "sd", l.sd);
            put(&mut line, "t_in_ms", l.t_in);
            put(&mut line, "p_in", l.p_in);
            put(&mut line, "lot", &l.lot);
            line
        };
        match order {
            None => {
                n.no_order += 1;
                out.bad.push(row("no order"));
            }
            Some(o) if (o.price - l.p_in).abs() > 1e-9 * l.p_in.abs() => {
                n.other_price += 1;
                out.bad.push(row("price differs"));
            }
            Some(o) => {
                n.small_blow += usize::from(o.blow < f64::from(s.blow10) / 10.0 - 1e-3);
            }
        }
        if order.is_some() {
            let times = seen.entry(key).or_default();
            *times += 1;
            if *times == 2 {
                n.two_fills += 1;
                out.bad.push(row("order with two fills"));
            }
        }
        let (blow, max1s) = order.map_or((f64::NAN, f64::NAN), |o| (o.blow, o.max1s));
        let stop_key = (
            l.cell,
            l.phase.clone(),
            l.job.clone(),
            l.coin.clone(),
            l.pos.clone(),
            l.sd,
            l.t_in,
        );
        let stop_pct = if s.stop == 'a' {
            A_STOP_PCT
        } else if let Some(&r) = stops.get(&stop_key) {
            r
        } else {
            n.no_stop += 1;
            (Q_SHARE * blow).min(Q_CAP_PCT)
        };
        let size = l.notional();
        let net = l.net_bps * 1e-4;
        let trade = Trade {
            phase: l.phase,
            job: l.job,
            coin: l.coin,
            pos: l.pos,
            lot: l.lot,
            sd: l.sd,
            t_in: l.t_in,
            t_out: l.t_out,
            how: l.how,
            p_in: l.p_in,
            p_out: l.p_out,
            filled: size,
            mfe: l.mfe_bps * 1e-4,
            mae: l.mae_bps * 1e-4,
            size,
            planned: size * (stop_pct / 100.0 + PLAN_FEES),
            partial: false,
            net,
            real: net,
            deep: net,
            unknown: false,
            taken: false,
        };
        list.push(Fill {
            cell: l.cell,
            trade,
            blow,
            max1s,
            walk: None,
            stamp: order.map(|o| o.stamp).unwrap_or_default(),
        });
    }
    Ok(out)
}

/// The cell's deposit, grid by grid: `grant` over its trades in its own order.
fn deposit(fills: &mut [Fill]) {
    fills.sort_by(|a, b| {
        let (a, b) = (&a.trade, &b.trade);
        (&a.phase, a.t_in, &a.coin, &a.job, &a.pos)
            .cmp(&(&b.phase, b.t_in, &b.coin, &b.job, &b.pos))
    });
    let mut trades: Vec<Trade> = fills.iter().map(|f| f.trade.clone()).collect();
    grant(&mut trades);
    for (f, t) in fills.iter_mut().zip(trades) {
        f.trade.taken = t.taken;
    }
}

fn load(args: &Args, spots: &[Spot]) -> Result<Loaded> {
    let by: HashMap<u32, &Spot> = spots.iter().map(|s| (s.id, s)).collect();
    let mut all = Loaded {
        fills: by.keys().map(|&id| (id, Vec::new())).collect(),
        counts: by.keys().map(|&id| (id, Count::default())).collect(),
        bad: Vec::new(),
        grids: 0,
        unnamed: 0,
        lots: 0,
    };
    let mut phases = BTreeSet::new();
    for grid in par_map(&args.runs, args.threads, |d| load_grid(d, &by)) {
        let grid = grid?;
        for (id, list) in grid.fills {
            phases.extend(list.iter().map(|f| f.trade.phase.clone()));
            all.fills.entry(id).or_default().extend(list);
        }
        for (id, n) in grid.counts {
            let to = all.counts.entry(id).or_default();
            to.lots += n.lots;
            to.phantom += n.phantom;
            to.dropped_coin += n.dropped_coin;
            to.no_order += n.no_order;
            to.other_price += n.other_price;
            to.two_fills += n.two_fills;
            to.small_blow += n.small_blow;
            to.no_stop += n.no_stop;
        }
        all.bad.extend(grid.bad);
        all.unnamed += grid.unnamed;
        all.lots += grid.lots;
    }
    all.grids = phases.len();
    ensure!(
        all.grids == args.runs.len(),
        "{} run directories hold {} grids",
        args.runs.len(),
        all.grids
    );
    let walk = if args.walk.is_empty() {
        HashMap::new()
    } else {
        read_walk(&args.walk)?.0
    };
    for (&id, list) in &mut all.fills {
        let n = all.counts.entry(id).or_default();
        for f in list.iter_mut() {
            let t = &f.trade;
            // a lot netted by an opposite fill left as a maker: the model price is the price
            f.walk = if t.how == HOW_NETTED {
                Some(t.net)
            } else {
                walk.get(&(
                    id,
                    t.phase.clone(),
                    t.job.clone(),
                    t.coin.clone(),
                    t.pos.clone(),
                    t.lot.clone(),
                ))
                .and_then(|w| w.real)
            };
            n.known += usize::from(f.walk.is_some());
        }
        deposit(list);
        n.refused = list.iter().filter(|f| !f.trade.taken).count();
    }
    Ok(all)
}

/// `values`: trades, the fixed $, the end of the deposit, its drawdown %, then the deposit at each month's end.
fn reinvest_line(grid: &str, months: &[u32], values: &[f64]) -> Line {
    let mut l = Line::new();
    put(&mut l, "grid", grid);
    let names = ["trades", "fixed_usd", "end_usd", "drawdown_pct"]
        .map(String::from)
        .into_iter()
        .chain(months.iter().map(|m| format!("end_{m}_usd")));
    for (name, &v) in names.zip(values) {
        num(&mut l, name, v);
    }
    l
}

struct Reader<'a> {
    ctx: Ctx,
    gaps: Gaps,
    spots: &'a [Spot],
    data: &'a Loaded,
    threads: usize,
}

impl<'a> Reader<'a> {
    fn of(&self, name: &str) -> Vec<&'a Fill> {
        self.spots
            .iter()
            .find(|s| s.name == name)
            .and_then(|s| self.data.fills.get(&s.id))
            .map(|v| v.iter().collect())
            .unwrap_or_default()
    }

    fn spot(&self, name: &str) -> Option<&'a Spot> {
        self.spots.iter().find(|s| s.name == name)
    }

    /// The trades a view reads: every one the deposit took and that closed.
    fn trades(&self, fills: &[&Fill], view: View) -> Vec<Trade> {
        fills.iter().map(|f| f.at(view, &self.gaps)).collect()
    }

    /// The gate of the new list's reinvest table (`elsewhere::newlist::reinvest`): the same deposit that reinvests over the trades
    /// this reading's deposit took, at the real price, grid by grid and the grids / 4.
    fn reinvested(&self, fills: &[&Fill]) -> Vec<Line> {
        let trades = self.trades(fills, View::Real);
        let mut grids: BTreeMap<&str, Vec<(i64, i64, f64)>> = BTreeMap::new();
        for t in taken(&trades, 0) {
            let row = (t.t_in, t.t_out, t.usd(Price::Model));
            grids.entry(t.phase.as_str()).or_default().push(row);
        }
        let months: Vec<u32> = grids
            .values()
            .flatten()
            .map(|x| month_of(x.1))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let n = float(grids.len());
        let mut sum = vec![0.0; 4 + months.len()];
        let mut lines = Vec::new();
        for (grid, rows) in &grids {
            let r = elsewhere::newlist::reinvest(rows, &months);
            let fixed: f64 = rows.iter().map(|x| x.2).sum();
            let mut values = vec![float(rows.len()), fixed, r.end, r.drawdown_pct];
            values.extend(r.at_month);
            for (s, v) in sum.iter_mut().zip(&values) {
                *s += v;
            }
            lines.push(reinvest_line(grid, &months, &values));
        }
        let mean: Vec<f64> = sum.iter().map(|s| s / n).collect();
        lines.push(reinvest_line("grids / 4", &months, &mean));
        lines
    }

    /// The columns of a row of one (side, price).
    fn columns(&self, fills: &[&Fill], sd: i8, view: View) -> Line {
        let ts = self.trades(fills, view);
        let level = level(&self.ctx, 0, &ts, ("all", sd), Price::Model);
        let t = taken(&ts, sd);
        let n = self.ctx.per_grid(t.len());
        let r: Vec<f64> = t.iter().map(|t| t.r_of(Price::Model)).collect();
        let blocks = self
            .ctx
            .by_block(t.iter().zip(&r).map(|(t, &r)| (t.t_in, r)));
        let (r_lo, r_hi, _) = self.ctx.band(&blocks);
        let mut l = Line::new();
        num(&mut l, "trades", n);
        num(&mut l, "usd", level.usd);
        num(&mut l, "usd_a_trade", level.usd / n);
        num(&mut l, "lo", level.lo);
        num(&mut l, "hi", level.hi);
        num(&mut l, "r", mean(&r));
        num(&mut l, "r_lo", r_lo / n);
        num(&mut l, "r_hi", r_hi / n);
        num(
            &mut l,
            "wins",
            self.ctx.per_grid(t.iter().filter(|t| t.net > 0.0).count()),
        );
        num(&mut l, "win_pct", level.win_share * 100.0);
        num(&mut l, "win_loss", level.ratio());
        num(
            &mut l,
            "worst_usd",
            t.iter()
                .map(|t| t.usd(Price::Model))
                .fold(f64::NAN, f64::min),
        );
        let coins: HashSet<&str> = t.iter().map(|t| t.coin.as_str()).collect();
        put(&mut l, "coins", coins.len());
        let mut months: BTreeMap<u32, f64> = BTreeMap::new();
        for t in &t {
            *months.entry(month_of(t.t_out)).or_default() += t.usd(Price::Model) / self.ctx.grids;
        }
        let months: Vec<String> = months
            .into_iter()
            .map(|(m, usd)| format!("{}:{usd:.1}", month_name(m)))
            .collect();
        put(&mut l, "months", join_or_dash(&months));
        if view == View::Real {
            let known = t.iter().filter(|t| !t.unknown).count();
            num(&mut l, "known_pct", float(known) / float(t.len()) * 100.0);
        } else {
            put(&mut l, "known_pct", "-");
        }
        l
    }

    /// A row for every price and side of one set of fills.
    fn rows(&self, table: &str, row: &str, fills: &[&Fill]) -> Vec<Line> {
        let mut out = Vec::new();
        for view in View::ALL {
            for (side, sd) in SIDES {
                let mut l = Line::new();
                put(&mut l, "table", table);
                put(&mut l, "row", row);
                put(&mut l, "price", view.name());
                put(&mut l, "side", side);
                l.append(&mut self.columns(fills, sd, view));
                out.push(l);
            }
        }
        out
    }

    /// Own trades of MAIN 1 after dedup, and of each neighbour before it.
    fn main1(&self) -> (Vec<Line>, Vec<&'a Fill>) {
        let centre = self.of(CENTRE);
        let at_centre = index(centre.iter().copied());
        let mut out = Vec::new();
        let mut cands = Vec::new();
        let mut each = Vec::new();
        for name in MAIN1 {
            let Some(s) = self.spot(name) else { continue };
            let mine = own(&self.of(name), &at_centre);
            out.extend(self.rows("own_neighbour_before_dedup", name, &mine));
            cands.extend(mine.into_iter().map(|f| (s.rank(), f)));
            each.push(self.of(name));
        }
        let united = dedup(cands);
        let mut head = self.rows("main1_own", "union", &united);
        head.extend(out);
        for view in View::ALL {
            for (side, sd) in SIDES {
                let (mut n, mut usd) = (0.0, 0.0);
                for fills in &each {
                    let ts = self.trades(fills, view);
                    let t = taken(&ts, sd);
                    n += self.ctx.per_grid(t.len());
                    usd += t.iter().map(|t| t.usd(Price::Model)).sum::<f64>() / self.ctx.grids;
                }
                let mut l = Line::new();
                put(&mut l, "table", "mean_of_the_eight_cells");
                put(&mut l, "row", "mean8");
                put(&mut l, "price", view.name());
                put(&mut l, "side", side);
                num(&mut l, "trades", n / float(each.len()));
                num(&mut l, "usd", usd / float(each.len()));
                head.push(pad(l, &head));
            }
        }
        (head, united)
    }

    /// MAIN 2: the slow fills of a longer window and the centre's trades it lost.
    fn slow(&self) -> Vec<Line> {
        let centre = self.of(CENTRE);
        let mut out = Vec::new();
        for window in ["q-be4-w2000", "q-be4-w5000"] {
            let fills = self.of(window);
            let slow: Vec<&Fill> = fills
                .iter()
                .copied()
                .filter(|f| f.max1s < SLOW_PCT)
                .collect();
            out.extend(self.rows("main2_slow", window, &slow));
            let lost = own(&centre, &index(fills.iter().copied()));
            out.extend(self.rows("main2_centre_lost", window, &lost));
        }
        out
    }

    /// The rings of size (two sources) and of time, and the centre from 5 % on.
    fn rings(&self) -> (Vec<Line>, Vec<Line>, Vec<&'a Fill>) {
        let single = self.of("q-be2.5-w1000-bb2");
        let cands = UNION_1S
            .iter()
            .filter_map(|&n| self.spot(n))
            .flat_map(|s| {
                let rank = s.rank();
                self.of(&s.name).into_iter().map(move |f| (rank, f))
            })
            .collect();
        let union = dedup(cands);
        let mut size = Vec::new();
        for (source, fills) in [("q-be2.5-w1000-bb2", &single), ("union_1s", &union)] {
            for edge in RINGS {
                let name = ring(edge).unwrap_or("-");
                let of: Vec<&Fill> = fills
                    .iter()
                    .copied()
                    .filter(|f| ring(f.max1s) == Some(name))
                    .collect();
                size.extend(self.rows(&format!("ring_size_{source}"), name, &of));
            }
        }
        let longest = self.of("q-be4-w5000");
        let windows: Vec<(u32, Index<'_>)> = WINDOWS
            .iter()
            .map(|&w| {
                let fills = self.of(&format!("q-be4-w{w}"));
                (w, index(fills))
            })
            .collect();
        let mut by: BTreeMap<u32, Vec<&Fill>> = WINDOWS.iter().map(|&w| (w, Vec::new())).collect();
        for &f in &longest {
            // every trade of the 5 s cell has itself near it
            if let Some((w, _)) = windows.iter().find(|(_, idx)| has_near(idx, f)) {
                by.entry(*w).or_default().push(f);
            }
        }
        let mut time = Vec::new();
        for (w, fills) in &by {
            time.extend(self.rows("ring_time_4pct", &format!("w{w}"), fills));
        }
        size.extend(time);
        let centre = self.of(CENTRE);
        let five: Vec<&Fill> = centre.iter().copied().filter(|f| f.max1s >= 5.0).collect();
        let mut lines = self.rows("centre_5pct_and_more", "5+", &five);
        lines.extend(self.rows("centre_all", "all", &centre));
        (size, lines, five)
    }

    /// The tail columns of a set: ten best, three coins, drawdown, МПП / МПУ (`followtables::details`), months and the trades by name.
    fn tails(&self, table: &str, fills: &[&Fill]) -> (Vec<Line>, Vec<Line>, Vec<Line>) {
        let (mut det, mut months, mut named) = (Vec::new(), Vec::new(), Vec::new());
        for view in View::ALL {
            let ts = self.trades(fills, view);
            for (side, sd) in SIDES {
                let usd = level(&self.ctx, 0, &ts, (side, sd), Price::Model).usd;
                let head = |mut l: Line| {
                    let mut out = Line::new();
                    put(&mut out, "table", table);
                    put(&mut out, "price", view.name());
                    put(&mut out, "side", side);
                    out.append(&mut l);
                    out
                };
                det.push(head(details(&self.ctx, &ts, sd, Price::Model, usd)));
                months.extend(
                    month_lines(&self.ctx, &ts, sd, Price::Model)
                        .into_iter()
                        .map(head),
                );
                if sd != 0 {
                    named.extend(extreme_lines(&ts, sd, Price::Model).into_iter().map(head));
                }
            }
        }
        (det, months, named)
    }

    /// The map: every cell, its difference to the centre and the signs of its neighbours' own trades.
    fn map(&self) -> Vec<Line> {
        let x3 = self.of(CENTRE);
        let mut rows: Vec<MapRow> = par_map(self.spots, self.threads, |s| self.map_cell(s, &x3))
            .into_iter()
            .flatten()
            .collect();
        for view in View::ALL {
            let of = |f: &dyn Fn(&MapRow) -> &Vec<f64>| -> Vec<Vec<f64>> {
                rows.iter()
                    .filter(|r| r.view == view && r.sd != 0)
                    .map(|r| f(r).clone())
                    .collect()
            };
            let wide = |b: Vec<Vec<f64>>| {
                if self.ctx.draws == 0 {
                    f64::NAN
                } else {
                    sup_t(&b, self.ctx.draws, self.ctx.seed)
                }
            };
            let own_f = wide(of(&|r| &r.blocks));
            let diff_f = wide(of(&|r| &r.diff));
            for r in rows.iter_mut().filter(|r| r.view == view) {
                let se = self.ctx.band(&r.blocks).2;
                let dse = self.ctx.band(&r.diff).2;
                let usd: f64 = r.blocks.iter().sum();
                let diff: f64 = r.diff.iter().sum();
                num(&mut r.line, "wide_lo", usd - own_f * se);
                num(&mut r.line, "wide_hi", usd + own_f * se);
                num(&mut r.line, "diff_wide_lo", diff - diff_f * dse);
                num(&mut r.line, "diff_wide_hi", diff + diff_f * dse);
            }
        }
        rows.into_iter().map(|r| r.line).collect()
    }

    fn map_cell(&self, s: &Spot, x3: &[&Fill]) -> Vec<MapRow> {
        let fills = self.of(&s.name);
        let near = neighbours_of(self.spots, s);
        let at = index(fills.iter().copied());
        let n = self.data.counts.get(&s.id).cloned().unwrap_or_default();
        let mut out = Vec::new();
        for view in View::ALL {
            let ts = self.trades(&fills, view);
            let base = self.trades(x3, view);
            for (side, sd) in SIDES {
                let mut line = Line::new();
                put(&mut line, "cell", s.id);
                put(&mut line, "name", &s.name);
                put(&mut line, "price", view.name());
                put(&mut line, "side", side);
                let mut cols = self.columns(&fills, sd, view);
                line.append(&mut cols);
                let usd = level(&self.ctx, s.id, &ts, (side, sd), Price::Model);
                let t_base = level(&self.ctx, s.id, &base, (side, sd), Price::Model);
                let diff: Vec<f64> = usd
                    .blocks
                    .iter()
                    .zip(&t_base.blocks)
                    .map(|(a, b)| a - b)
                    .collect();
                let (lo, hi, _) = self.ctx.band(&diff);
                num(&mut line, "diff_x3", diff.iter().sum());
                num(&mut line, "diff_lo", lo);
                num(&mut line, "diff_hi", hi);
                let det = details(&self.ctx, &ts, sd, Price::Model, usd.usd);
                for name in [
                    "best10_usd",
                    "no_best10_usd",
                    "best3coins",
                    "no_best3coins_usd",
                    "dd_pct_mean",
                    "dd_pct_worst",
                    "mfe_pct_mean",
                    "mfe_r_mean",
                    "mae_pct_mean",
                    "mae_r_mean",
                    "exit_stop",
                    "open_end",
                ] {
                    put(&mut line, name, value(&det, name));
                }
                let signs: Vec<String> = near
                    .iter()
                    .map(|nb| {
                        let theirs = own(&self.of(&nb.name), &at);
                        let ts = self.trades(&theirs, view);
                        let t = taken(&ts, sd);
                        let v: f64 = t.iter().map(|t| t.usd(Price::Model)).sum();
                        let sign = if t.is_empty() {
                            "none"
                        } else if v > 0.0 {
                            "+"
                        } else {
                            "-"
                        };
                        format!("{}:{sign}({})", nb.name, t.len())
                    })
                    .collect();
                put(&mut line, "neighbours_own", join_or_dash(&signs));
                put(&mut line, "refused_lots", n.refused);
                out.push(MapRow {
                    view,
                    sd,
                    line,
                    blocks: usd.blocks,
                    diff,
                });
            }
        }
        out
    }
}

struct MapRow {
    view: View,
    sd: i8,
    line: Line,
    blocks: Vec<f64>,
    diff: Vec<f64>,
}

/// A short line set into the columns of the head row: what it lacks is `-`.
fn pad(line: Line, head: &[Line]) -> Line {
    let Some(first) = head.first() else {
        return line;
    };
    first
        .iter()
        .map(|(name, _)| {
            let v = line
                .iter()
                .find(|c| &c.0 == name)
                .map_or("-", |c| c.1.as_str());
            (name.clone(), v.to_string())
        })
        .collect()
}

fn join_or_dash(v: &[String]) -> String {
    if v.is_empty() {
        "-".into()
    } else {
        v.join(",")
    }
}

/// The nearest fill of the centre on the coin, side and grid of `f`, whatever the distance.
fn nearest<'a>(centre: &Index<'a>, f: &Fill) -> Option<&'a Fill> {
    let t = &f.trade;
    centre
        .get(&(t.phase.as_str(), t.coin.as_str(), t.sd))?
        .iter()
        .copied()
        .min_by_key(|c| (c.trade.t_in - t.t_in).abs())
}

/// The own short trades of MAIN 1, each with the nearest fill of the centre.
fn hand_lines(r: &Reader<'_>, own_union: &[&Fill]) -> Vec<Line> {
    let centre = r.of(CENTRE);
    let at = index(centre);
    let mut shorts: Vec<&&Fill> = own_union.iter().filter(|f| f.trade.sd < 0).collect();
    shorts.sort_by_key(|f| (f.trade.t_in, f.cell));
    shorts
        .iter()
        .map(|f| {
            let t = &f.trade;
            let mut l = Line::new();
            put(&mut l, "cell", f.cell);
            put(&mut l, "grid", &t.phase);
            put(&mut l, "coin", &t.coin);
            put(&mut l, "job", &t.job);
            put(&mut l, "t_in_ms", t.t_in);
            put(&mut l, "p_in", t.p_in);
            num(&mut l, "usd", t.usd(Price::Model));
            num(&mut l, "blow_pct", f.blow);
            num(&mut l, "max1s_pct", f.max1s);
            match nearest(&at, f) {
                Some(c) => {
                    put(&mut l, "centre_t_in_ms", c.trade.t_in);
                    num(&mut l, "gap_s", seconds((c.trade.t_in - t.t_in).abs()));
                }
                None => {
                    put(&mut l, "centre_t_in_ms", "-");
                    put(&mut l, "gap_s", "-");
                }
            }
            l
        })
        .collect()
}

fn gate_lines(spots: &[Spot], data: &Loaded, grids: f64) -> Vec<Line> {
    spots
        .iter()
        .map(|s| {
            let n = data.counts.get(&s.id).cloned().unwrap_or_default();
            let fills = data.fills.get(&s.id).map(Vec::as_slice).unwrap_or_default();
            let mut l = Line::new();
            put(&mut l, "cell", s.id);
            put(&mut l, "name", &s.name);
            for (side, sd) in SIDES {
                let t = fills.iter().filter(|f| sd == 0 || f.trade.sd == sd).count();
                num(&mut l, format!("lots_a_grid_{side}"), float(t) / grids);
            }
            put(&mut l, "lots", n.lots);
            put(&mut l, "phantom_legs", n.phantom);
            put(&mut l, "lyn_out", n.dropped_coin);
            put(&mut l, "no_order", n.no_order);
            put(&mut l, "price_differs", n.other_price);
            put(&mut l, "orders_two_fills", n.two_fills);
            put(&mut l, "d_blow_below_cell", n.small_blow);
            put(&mut l, "stop_not_in_rr", n.no_stop);
            put(&mut l, "refused_by_deposit", n.refused);
            num(
                &mut l,
                "walk_known_pct",
                float(n.known) / float(fills.len()) * 100.0,
            );
            l
        })
        .collect()
}

fn read_spots(path: &Path) -> Result<Vec<Spot>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(&head, ["cell", "name"])?;
    let mut out = Vec::new();
    for line in lines {
        let line = line?;
        let [cell, name] = tsv::fields(&line, &at)?;
        out.push(spot(tsv::parse(cell)?, name).with_context(|| format!("name {name}"))?);
    }
    Ok(out)
}

pub fn run(args: &Args) -> Result<()> {
    ensure!(!args.runs.is_empty(), "no run directory");
    let spots = read_spots(&args.names)?;
    ensure!(
        spots.iter().any(|s| s.name == CENTRE),
        "the names lack {CENTRE}"
    );
    let data = load(args, &spots)?;
    let blocks: BTreeSet<i64> = data
        .fills
        .values()
        .flatten()
        .map(|f| block_of(f.trade.t_in))
        .collect();
    let first = blocks.first().copied().unwrap_or(0);
    let last = blocks.last().copied().unwrap_or(0);
    let reader = Reader {
        ctx: Ctx {
            grids: float(data.grids),
            first,
            blocks: usize::try_from(last - first + 1).unwrap_or(0),
            draws: args.draws,
            seed: args.seed,
        },
        gaps: Gaps {
            fast: args.gap,
            slow: args.gap_slow,
        },
        spots: &spots,
        data: &data,
        threads: args.threads,
    };
    let (own_lines, united) = reader.main1();
    let slow = reader.slow();
    let (rings, five_lines, five) = reader.rings();
    let centre = reader.of(CENTRE);
    let (mut tails, mut months, mut named) = (Vec::new(), Vec::new(), Vec::new());
    for (table, fills) in [
        ("centre_all", &centre),
        ("centre_5pct_and_more", &five),
        ("main1_own", &united),
    ] {
        let (d, m, t) = reader.tails(table, fills);
        tails.extend(d);
        months.extend(m);
        named.extend(t);
    }
    let gates = gate_lines(&spots, &data, reader.ctx.grids);
    let reinvest = reader.reinvested(&five);
    let map = reader.map();
    let hand = hand_lines(&reader, &united);

    std::fs::create_dir_all(&args.out).with_context(|| format!("create {}", args.out.display()))?;
    for (name, lines) in [
        ("gates.tsv", &gates),
        ("join.tsv", &data.bad),
        ("own.tsv", &own_lines),
        ("slow.tsv", &slow),
        ("rings.tsv", &rings),
        ("five.tsv", &five_lines),
        ("tails.tsv", &tails),
        ("months.tsv", &months),
        ("trades.tsv", &named),
        ("map.tsv", &map),
        ("hand.tsv", &hand),
        ("reinvest.tsv", &reinvest),
    ] {
        let p = args.out.join(name);
        std::fs::write(&p, table(lines)).with_context(|| format!("write {}", p.display()))?;
    }
    let sum = |f: fn(&Count) -> usize| data.counts.values().map(f).sum::<usize>();
    let summary = format!(
        "book rings: {} cells, {} lots, {} grids, lots of cells not named {}; no order {}, price differs {}, orders with two fills {}, blow below the cell {}, stop not in rr-lots {}, refused by the deposit {} -> {}",
        spots.len(),
        data.lots,
        data.grids,
        data.unnamed,
        sum(|c| c.no_order),
        sum(|c| c.other_price),
        sum(|c| c.two_fills),
        sum(|c| c.small_blow),
        sum(|c| c.no_stop),
        sum(|c| c.refused),
        args.out.display()
    );
    println!("{summary}");
    Ok(())
}

#[path = "elsewhere.rs"]
pub mod elsewhere;
#[path = "late.rs"]
pub mod late;
#[path = "line.rs"]
pub mod line;

#[cfg(test)]
#[path = "rings_tests.rs"]
mod tests;
