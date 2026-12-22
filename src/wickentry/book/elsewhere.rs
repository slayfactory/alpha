//! `book elsewhere`: the reading of the blow entry on every crypto contract (`macd-exit/blow-elsewhere-prereg.md` § 2 - § 4). Tables only, no
//! verdict. Owner: «в общем мой адвайс такой - искать взлом рынка в другом месте, либо в этом со стопом, но если сджелки реально охуевше
//! приносят».
//!
//! A child of `rings`: its fills, its deposit, its row columns and tails. A coin's group: I = the blow lies in an old window with the coin
//! armed and ranked (`blowgate::OldWins`, the engine's own selector), H = a coin of some old window otherwise, N = a coin of none. The rule
//! reads the largest move within 1 s at the BOUNCE print, from the tape, by the engine's `max_1s`.

use anyhow::{ensure, Context, Result};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

use super::*;
use crate::wickentry::blow::{max_1s, ref_print};
use crate::wickentry::blowgate::OldWins;
use crate::wickentry::blowlist::old_ids;
use crate::wickentry::grid::Selector;
use crate::wickentry::retune::driver::parse_blocks;
use crate::wickwalk::tape::CoinTape;

/// The one cell the two main questions read.
const MAIN_CELL: &str = CENTRE;
/// the rule drops a blow under this move, %
const RULE_PCT: f64 = 5.0;
const DAY_MS: i64 = 86_400_000;
/// the orders' table holds `max1s_pct` with three decimals
const MARK_PRINTED: f64 = 0.000_6;
/// above this share of unknown books a row is not counted
const UNKNOWN_MAX: f64 = 0.15;
/// volume of the day before, upper edges in $ and names
const BANDS: [(f64, &str); 5] = [
    (5e6, "under 5M"),
    (20e6, "5-20M"),
    (70e6, "20-70M"),
    (850e6, "70-850M"),
    (f64::INFINITY, "over 850M"),
];
const NO_FILE: &str = "no file";
/// the day's price step over our entry price, upper edges and names (the lower edge is inside a band). Owner: «проверь еще с ебаным шагом
/// цены монеты. туда в любом случае не получится ни заходить ни выходить хорошо, но на бумаге давать будут хорошо».
const STEP_BANDS: [(f64, &str); 4] = [
    (0.000_1, "step under 0.01%"),
    (0.000_3, "step 0.01-0.03%"),
    (0.001, "step 0.03-0.1%"),
    (f64::INFINITY, "step 0.1% and more"),
];
const SETS: [&str; 4] = ["rule", "all", "under4", "4to5"];
/// `O` = outside: `N` and `H` together with one deposit (the protocol's two main questions read it, both are known at the blow)
const GROUPS: [&str; 4] = ["O", "N", "H", "I"];
/// 4 December 2026, days since 1970, the GMT date the protocol names
const DEC_4: i64 = 20_791;
/// its one event, GMT: 22:46 - 23:10, the last minute whole
const EVENT: std::ops::Range<i64> =
    DEC_4 * DAY_MS + (22 * 60 + 46) * 60_000..DEC_4 * DAY_MS + (23 * 60 + 11) * 60_000;
/// the name of a cut and whether a fill time is in it
type Cut = (&'static str, fn(i64) -> bool);
/// the first table and the answers once more without the lots filled then
const WITHOUT: [Cut; 2] = [
    ("without 4 Dec", |t| t.div_euclid(DAY_MS) == DEC_4),
    ("without 4 Dec 22:46-23:10", |t| EVENT.contains(&t)),
];
/// MAIN 1's twin (amendment 1): 5 % asked of the engine directly, without our one blow a coin and side in 60 s
const TWIN_CELL: &str = "q-be5-w1000-bb2";
/// step 0: the gap of the list a trade, $
const GAP_A_TRADE: f64 = 0.17;

#[path = "later.rs"]
mod later;
#[path = "newlist.rs"]
pub(super) mod newlist;
#[path = "outside.rs"]
mod outside;

pub struct Args {
    pub runs: Vec<PathBuf>,
    pub names: PathBuf,
    pub walk: Vec<PathBuf>,
    pub old_ctx: PathBuf,
    pub blocks: String,
    pub topn: i64,
    pub arm: String,
    pub list: PathBuf,
    pub ticks: PathBuf,
    pub exclude: String,
    pub out: PathBuf,
    pub draws: usize,
    pub seed: u64,
    pub threads: usize,
    /// what is read
    pub only: Only,
    /// the table of known wicks: the reading of the other lists in place of the groups' tables
    pub lists: Option<PathBuf>,
    pub walk_list: Option<PathBuf>,
}

/// What `book elsewhere` reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Only {
    All,
    /// step 0: MAIN 1 in the model, no book
    Step0,
    /// the stopped lots alone: MAIN 2 and § 4b
    Stops,
}

/// What the walk says of a lot.
#[derive(Clone, Copy, Default)]
struct Booked {
    /// the result through the book, a fraction
    real: Option<f64>,
    spread_bps: Option<f64>,
    /// the age of the exit's book, ms
    age: Option<i64>,
    /// $ resting at our price and better when the order comes to stand, and near the best price at the exit
    rest: Option<f64>,
    near: Option<f64>,
    /// the lot sold `LATER_MS` after its stop exit: net (a fraction) and the age of that book
    later: Option<(f64, i64)>,
    /// $ resting at exactly the order's price when it arrives
    at_price: Option<f64>,
    /// the exit's book holds less than the lot within its deepest band
    deep_short: Option<bool>,
    /// a resting exit: the model price is the price
    maker: bool,
}

/// The largest move within 1 s of a blow, %, read twice from the tape, and the reference price found.
#[derive(Clone, Copy, Debug)]
struct Mark {
    at_order: f64,
    at_bounce: f64,
    ref_p: f64,
}

/// `max_1s` of the engine from the reference print of the blow to the print that sent the order (as `blow-orders.tsv` has it) and to the
/// bounce print (the rule of the protocol). `None` when the tape has no reference print or no blow print.
fn mark(t: &[i64], p: &[f64], win_ms: i64, s: &Stamp, sd: f64) -> Option<Mark> {
    let i = t.partition_point(|&x| x < s.t_blow);
    if t.get(i) != Some(&s.t_blow) {
        return None;
    }
    let jr = ref_print(t, i, win_ms, &mut 0)?;
    let at_order = t.partition_point(|&x| x < s.t_order).max(i + 1);
    let at_bounce = t.partition_point(|&x| x <= s.t_bounce).max(i + 1);
    Some(Mark {
        at_order: max_1s(t, p, jr, at_order, sd) * 100.0,
        at_bounce: max_1s(t, p, jr, at_bounce, sd) * 100.0,
        ref_p: *p.get(jr)?,
    })
}

/// Whether a blow of `move_pct` % at the bounce print is in the set.
fn in_move_set(move_pct: f64, set: &str) -> bool {
    match set {
        "rule" => move_pct >= RULE_PCT,
        "under4" => move_pct < SLOW_PCT,
        "4to5" => (SLOW_PCT..RULE_PCT).contains(&move_pct),
        _ => true,
    }
}

/// A lot of the run with all the reading needs of it.
struct Item<'a> {
    fill: &'a Fill,
    mark: Option<Mark>,
    /// $ traded at our price and beyond in the second after the fill
    traded: Option<f64>,
    group: &'static str,
    band: &'static str,
    /// the day's price step over our entry price
    step: Option<f64>,
    booked: Booked,
    /// the result at the real price: the book's, else the model minus the mean gap of the volume band
    real: f64,
    known: bool,
    /// the listing is under a day old
    young: bool,
    /// a blow on a listed coin of another symbol within a minute
    beside_listed: bool,
}

impl Item<'_> {
    /// The move the rule reads; the order's own mark where the tape has none.
    fn move_pct(&self) -> f64 {
        self.mark.map_or(self.fill.max1s, |m| m.at_bounce)
    }

    fn in_group(&self, group: &str) -> bool {
        self.group == group || (group == "O" && self.group != "I")
    }

    fn in_set(&self, set: &str) -> bool {
        in_move_set(self.move_pct(), set)
    }

    /// GMT+4 day of the fill.
    fn day(&self) -> i64 {
        (self.fill.trade.t_in + GMT4_MS).div_euclid(DAY_MS)
    }
}

/// A lot under one price with the account of its set.
struct Held<'a, 'b> {
    item: &'b Item<'a>,
    fill: Fill,
}

/// The account over exactly `items`, at the model or the real price: the orders the deposit took (`by_order`), else one 500 $ deposit a grid
/// filled first come.
fn account<'a, 'b>(
    items: &[&'b Item<'a>],
    real: bool,
    taken: Option<&outside::Taken>,
) -> Vec<Held<'a, 'b>> {
    let mut order: Vec<&'b Item<'a>> = items.to_vec();
    order.sort_by(|a, b| {
        let (a, b) = (&a.fill.trade, &b.fill.trade);
        (&a.phase, a.t_in, &a.coin, &a.job, &a.pos)
            .cmp(&(&b.phase, b.t_in, &b.coin, &b.job, &b.pos))
    });
    let mut fills: Vec<Fill> = order
        .iter()
        .map(|i| {
            let mut f = i.fill.clone();
            if real {
                f.trade.net = i.real;
                f.trade.unknown = !i.known;
            }
            f
        })
        .collect();
    // `deposit` sorts by the same key and the sort is stable: the order stands
    match taken {
        None => deposit(&mut fills),
        Some(t) => {
            for f in &mut fills {
                let x = &f.trade;
                f.trade.taken =
                    t.contains(&(x.phase.clone(), x.job.clone(), x.coin.clone(), x.t_in));
            }
        }
    }
    order
        .into_iter()
        .zip(fills)
        .map(|(item, fill)| Held { item, fill })
        .collect()
}

/// The orders every (cell, group, set) took, by `account_key`.
type Accounts = HashMap<(u32, usize, usize), (outside::Taken, outside::Standing)>;

fn account_key(cell: u32, group: &str, set: &str) -> (u32, usize, usize) {
    let at = |list: &[&str], x: &str| list.iter().position(|&y| y == x).unwrap_or(list.len());
    (cell, at(&GROUPS, group), at(&SETS, set))
}

/// Ties what the closure returns to the map it borrows, not to the names it is asked by.
fn lent<'a, F: Fn(u32, &str, &str) -> &'a outside::Taken>(f: F) -> F {
    f
}

struct Tables<'a> {
    reader: Reader<'a>,
    /// days of the run
    days: f64,
}

impl Tables<'_> {
    /// The columns of one side of a set of lots that already stand in their account.
    fn row(&self, held: &[&Held<'_, '_>], sd: i8, real: bool) -> Line {
        let fills: Vec<&Fill> = held.iter().map(|h| &h.fill).collect();
        let mut l = self.reader.columns(&fills, sd, View::Model);
        let of = |h: &&&Held<'_, '_>| sd == 0 || h.fill.trade.sd == sd;
        let taken: Vec<&&Held<'_, '_>> = held
            .iter()
            .filter(of)
            .filter(|h| h.fill.trade.taken && h.fill.trade.closed())
            .collect();
        let grids = self.reader.ctx.grids;
        num(
            &mut l,
            "trades_a_day",
            float(taken.len()) / grids / self.days,
        );
        num(
            &mut l,
            "refused_lots",
            float(
                held.iter()
                    .filter(of)
                    .filter(|h| !h.fill.trade.taken)
                    .count(),
            ) / grids,
        );
        let known = float(taken.iter().filter(|h| h.item.known).count()) / float(taken.len());
        for c in &mut l {
            if c.0 == "known_pct" && real {
                c.1 = format!("{:.4}", known * 100.0);
            }
        }
        put(
            &mut l,
            "counted",
            if !real || 1.0 - known <= UNKNOWN_MAX {
                "yes"
            } else {
                "not counted"
            },
        );
        l
    }

    /// The rows of one set, both prices and the three sides, with the tail columns: the lots `keep` takes out of the set's one account.
    fn set_rows(
        &self,
        head: &[(&str, &str)],
        items: &[&Item<'_>],
        keep: &dyn Fn(&Item<'_>) -> bool,
        taken: Option<&outside::Taken>,
    ) -> Vec<Line> {
        let mut out = Vec::new();
        for (price, real) in [("model", false), ("real", true)] {
            let held = account(items, real, taken);
            let held: Vec<&Held<'_, '_>> = held.iter().filter(|h| keep(h.item)).collect();
            let trades: Vec<Trade> = held.iter().map(|h| h.fill.trade.clone()).collect();
            for (side, sd) in SIDES {
                let mut l = Line::new();
                for (name, v) in head {
                    put(&mut l, *name, v);
                }
                put(&mut l, "price", price);
                put(&mut l, "side", side);
                put(
                    &mut l,
                    "account",
                    if taken.is_some() { "order" } else { "fill" },
                );
                l.append(&mut self.row(&held, sd, real));
                let ctx = &self.reader.ctx;
                let usd = level(ctx, 0, &trades, (side, sd), Price::Model).usd;
                let det = details(ctx, &trades, sd, Price::Model, usd);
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
                    put(&mut l, name, value(&det, name));
                }
                out.push(l);
            }
        }
        out
    }

    /// The rule's trades of one cell and group cut into the parts of § 4, each part out of the one account of the set.
    fn splits(
        &self,
        name: &str,
        group: &str,
        items: &[&Item<'_>],
        market_day: i64,
        taken: &outside::Taken,
    ) -> (Vec<Line>, Vec<Line>) {
        let (mut out, mut months) = (Vec::new(), Vec::new());
        for (price, real) in [("model", false), ("real", true)] {
            let held = account(items, real, Some(taken));
            let mut by_day: BTreeMap<i64, f64> = BTreeMap::new();
            for h in held.iter().filter(|h| h.fill.trade.taken) {
                *by_day.entry(h.item.day()).or_default() += h.fill.trade.usd(Price::Model);
            }
            let best_day = by_day
                .iter()
                .max_by(|a, b| a.1.abs().total_cmp(&b.1.abs()))
                .map_or(0, |d| *d.0);
            let mut parts: Vec<(String, Vec<&Held<'_, '_>>)> = Vec::new();
            let mut cut = |part: String, keep: &dyn Fn(&Item<'_>) -> bool| {
                parts.push((part, held.iter().filter(|h| keep(h.item)).collect()));
            };
            // the owner's line first, then the price step, then the bands under the line
            cut("volume 70M and more".to_string(), &|i| {
                i.band == BANDS[3].1 || i.band == BANDS[4].1
            });
            for band in STEP_BANDS.map(|b| b.1) {
                cut(band.to_string(), &|i| step_band(i.step) == band);
            }
            for band in BANDS.iter().take(3).map(|b| b.1) {
                cut(format!("volume {band}"), &|i| i.band == band);
            }
            cut("known books only".to_string(), &|i| i.known);
            for (word, yes) in [("on", true), ("without", false)] {
                cut(format!("{word} the market's largest day"), &|i| {
                    (i.day() == market_day) == yes
                });
                cut(format!("{word} the set's largest day"), &|i| {
                    (i.day() == best_day) == yes
                });
                cut(format!("{word} a listed blow within a minute"), &|i| {
                    i.beside_listed == yes
                });
                cut(format!("{word} a listing under a day"), &|i| i.young == yes);
            }
            for band in BANDS.iter().skip(3).map(|b| b.1).chain([NO_FILE]) {
                cut(format!("volume {band}"), &|i| i.band == band);
            }
            for (side, sd) in SIDES {
                for (part, of) in &parts {
                    let mut l = Line::new();
                    put(&mut l, "name", name);
                    put(&mut l, "group", group);
                    put(&mut l, "part", part);
                    put(&mut l, "price", price);
                    put(&mut l, "side", side);
                    l.append(&mut self.row(of, sd, real));
                    out.push(l);
                }
                let trades: Vec<Trade> = held.iter().map(|h| h.fill.trade.clone()).collect();
                for mut month in month_lines(&self.reader.ctx, &trades, sd, Price::Model) {
                    let mut l = Line::new();
                    put(&mut l, "name", name);
                    put(&mut l, "group", group);
                    put(&mut l, "price", price);
                    put(&mut l, "side", side);
                    l.append(&mut month);
                    months.push(l);
                }
            }
        }
        (out, months)
    }
}

/// The costs before any money: the lots of the main cell by group and volume band (no account), the spread at the exit and the gap of the
/// model to the book.
fn cost_lines(items: &[&Item<'_>]) -> Vec<Line> {
    let mut out = Vec::new();
    for group in GROUPS {
        for band in BANDS.iter().map(|b| b.1).chain([NO_FILE, "all"]) {
            let of: Vec<&Item<'_>> = items
                .iter()
                .copied()
                .filter(|i| i.in_group(group) && (band == "all" || i.band == band))
                .collect();
            // the walked lots: the netted ones have no book and no gap
            let walked: Vec<&&Item<'_>> = of
                .iter()
                .filter(|i| i.booked.real.is_some() && i.fill.trade.how != HOW_NETTED)
                .collect();
            let gap: Vec<f64> = walked
                .iter()
                .map(|i| (i.fill.trade.net - i.real) * 1e4)
                .collect();
            let gap_usd: Vec<f64> = walked
                .iter()
                .map(|i| (i.fill.trade.net - i.real) * i.fill.trade.size)
                .collect();
            let spread = sorted(walked.iter().filter_map(|i| i.booked.spread_bps).collect());
            let mut l = Line::new();
            put(&mut l, "group", group);
            put(&mut l, "volume", band);
            put(&mut l, "lots", of.len());
            num(
                &mut l,
                "known_pct",
                float(of.iter().filter(|i| i.known).count()) / float(of.len()) * 100.0,
            );
            put(&mut l, "walked", walked.len());
            num(&mut l, "spread_bps_mean", mean(&spread));
            num(&mut l, "spread_bps_median", quantile(&spread, 500));
            num(&mut l, "gap_bps_mean", mean(&gap));
            num(&mut l, "gap_usd_mean", mean(&gap_usd));
            out.push(l);
        }
    }
    out
}

/// The mean of the worst quarter of the gaps (model minus book, a fraction) of the walked lots of every volume band, and of all of them for a
/// band without one.
fn band_gaps(walked: &[(&'static str, f64)]) -> (HashMap<&'static str, f64>, f64) {
    let mut by: HashMap<&'static str, Vec<f64>> = HashMap::new();
    for &(band, gap) in walked {
        by.entry(band).or_default().push(gap);
    }
    let all: Vec<f64> = walked.iter().map(|w| w.1).collect();
    let worst = |v: Vec<f64>| {
        let v = sorted(v);
        let n = v.len().div_ceil(4);
        if n == 0 {
            0.0
        } else {
            mean(v.get(v.len() - n..).unwrap_or(&[]))
        }
    };
    (
        by.into_iter().map(|(b, v)| (b, worst(v))).collect(),
        worst(all),
    )
}

fn band_of(usd: Option<f64>) -> &'static str {
    usd.and_then(|v| BANDS.iter().find(|b| v < b.0))
        .map_or(NO_FILE, |b| b.1)
}

fn step_band(step: Option<f64>) -> &'static str {
    // a step over a price that stands on an edge is that edge, not a float below it
    step.map(|v| (v * 1e9).round() / 1e9)
        .and_then(|v| STEP_BANDS.iter().find(|b| v < b.0))
        .map_or(NO_FILE, |b| b.1)
}

/// Under 0.03 % of step over price: the first two bands.
fn fine_step(step: Option<f64>) -> Option<bool> {
    let band = step_band(step);
    (band != NO_FILE).then(|| band == STEP_BANDS[0].1 || band == STEP_BANDS[1].1)
}

type LotId = (u32, String, String, String, String, String);

fn read_booked(paths: &[PathBuf]) -> Result<HashMap<LotId, Booked>> {
    let mut out = HashMap::new();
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
        let extra = [
            "spread_bps",
            "age",
            "entry_rest_usd",
            "near_usd",
            "later_status",
            "later_real_bps",
            "later_age",
            "entry_at_usd",
            "deep_short",
        ]
        .map(|n| head.iter().position(|h| h == n));
        for line in lines {
            let line = line?;
            let [cell, phase, job, coin, pos, lot, status, real] = tsv::fields(&line, &at)?;
            let all: Vec<&str> = line.split('\t').collect();
            let [spread, age, rest, near, later_status, later_real, later_age, at_price, deep_short] =
                extra.map(|i| i.and_then(|i| all.get(i).copied()).unwrap_or(""));
            let walked = status == "walked";
            let booked = Booked {
                real: real
                    .parse::<f64>()
                    .ok()
                    .filter(|_| walked)
                    .map(|b| b * 1e-4),
                spread_bps: spread.parse().ok(),
                age: age.parse().ok().filter(|_| walked),
                rest: rest.parse().ok(),
                near: near.parse().ok(),
                later: (later_status == "walked")
                    .then(|| {
                        Some((
                            later_real.parse::<f64>().ok()? * 1e-4,
                            later_age.parse().ok()?,
                        ))
                    })
                    .flatten(),
                at_price: at_price.parse().ok(),
                deep_short: deep_short.parse::<u8>().ok().map(|v| v != 0),
                maker: status == "maker",
            };
            let key = (
                tsv::parse(cell)?,
                phase.into(),
                job.into(),
                coin.into(),
                pos.into(),
                lot.into(),
            );
            out.insert(key, booked);
        }
    }
    Ok(out)
}

/// `(symbol, day) -> $` and `-> price step` of `days.tsv`, `symbol -> first print` of `coins.tsv`.
type Listing = (
    HashMap<(String, i64), f64>,
    HashMap<(String, i64), f64>,
    HashMap<String, i64>,
);

fn read_list(dir: &Path) -> Result<Listing> {
    let mut usd = HashMap::new();
    let (head, lines) = tsv::open(&dir.join("days.tsv"))?;
    let at = tsv::places(&head, ["sym", "day", "usd", "step_e8"])?;
    let mut steps = HashMap::new();
    for line in lines {
        let line = line?;
        let [sym, day, v, step] = tsv::fields(&line, &at)?;
        let key: (String, i64) = (sym.to_string(), tsv::parse(day)?);
        let step: f64 = tsv::parse(step)?;
        if step > 0.0 {
            steps.insert(key.clone(), step / 1e8);
        }
        usd.insert(key, tsv::parse(v)?);
    }
    let mut first = HashMap::new();
    let (head, lines) = tsv::open(&dir.join("coins.tsv"))?;
    let at = tsv::places(&head, ["sym", "listing_first_ms"])?;
    for line in lines {
        let line = line?;
        let [sym, t] = tsv::fields(&line, &at)?;
        first.insert(sym.to_string(), tsv::parse(t)?);
    }
    Ok((usd, steps, first))
}

/// The blows of the main cell's orders (filled or not) on coins of an old window: (time, symbol), sorted.
fn listed_blows(
    runs: &[PathBuf],
    cell: u32,
    listed: &HashMap<String, u32>,
) -> Result<Vec<(i64, String)>> {
    let mut out = Vec::new();
    let cell = cell.to_string();
    for dir in runs {
        let (head, lines) = tsv::open(&dir.join("blow-orders.tsv"))?;
        let at = tsv::places(&head, ["cell", "coin", "t_blow_ms"])?;
        for line in lines {
            let line = line?;
            let [c, coin, t] = tsv::fields(&line, &at)?;
            if c == cell && listed.contains_key(coin) {
                out.push((tsv::parse(t)?, coin.to_string()));
            }
        }
    }
    out.sort_unstable();
    out.dedup();
    Ok(out)
}

fn beside(blows: &[(i64, String)], t: i64, coin: &str) -> bool {
    let from = blows.partition_point(|b| b.0 < t - NEAR_MS);
    blows
        .iter()
        .skip(from)
        .take_while(|b| b.0 <= t + NEAR_MS)
        .any(|b| b.1 != coin)
}

/// The counts a reader checks before any $: groups, marks, unknown books.
fn gate_lines(spots: &[Spot], data: &Loaded, items: &[Item<'_>], grids: f64) -> Vec<Line> {
    spots
        .iter()
        .map(|s| {
            let of: Vec<&Item<'_>> = items.iter().filter(|i| i.fill.cell == s.id).collect();
            let n = data.counts.get(&s.id).cloned().unwrap_or_default();
            let count = |f: &dyn Fn(&Item<'_>) -> bool| of.iter().filter(|i| f(i)).count();
            let mut l = Line::new();
            put(&mut l, "cell", s.id);
            put(&mut l, "name", &s.name);
            put(&mut l, "lots", of.len());
            for group in GROUPS {
                num(
                    &mut l,
                    format!("lots_a_grid_{group}"),
                    float(count(&|i| i.in_group(group))) / grids,
                );
            }
            put(&mut l, "no_order", n.no_order);
            put(&mut l, "price_differs", n.other_price);
            put(&mut l, "orders_two_fills", n.two_fills);
            put(&mut l, "stop_not_in_rr", n.no_stop);
            put(&mut l, "no_tape", count(&|i| i.mark.is_none()));
            put(
                &mut l,
                "ref_price_differs",
                count(&|i| {
                    i.mark.is_some_and(|m| {
                        (m.ref_p - i.fill.stamp.ref_p).abs() > 1e-9 * m.ref_p.abs()
                    })
                }),
            );
            put(
                &mut l,
                "order_mark_differs",
                count(&|i| {
                    i.mark
                        .is_some_and(|m| (m.at_order - i.fill.max1s).abs() > MARK_PRINTED)
                }),
            );
            put(
                &mut l,
                "order_mark_5_and_more",
                count(&|i| i.fill.max1s >= RULE_PCT),
            );
            put(
                &mut l,
                "bounce_mark_5_and_more",
                count(&|i| i.move_pct() >= RULE_PCT),
            );
            put(
                &mut l,
                "moved_under_5",
                count(&|i| i.fill.max1s >= RULE_PCT && i.move_pct() < RULE_PCT),
            );
            put(&mut l, "no_day_file", count(&|i| i.band == NO_FILE));
            l
        })
        .collect()
}

/// What § 3.1 reads of a lot.
fn entry_of(i: &Item<'_>) -> outside::Entry {
    let t = &i.fill.trade;
    outside::Entry {
        rest: i.booked.rest,
        traded: i.traded,
        near: i.booked.near,
        lot: t.size,
        step: i.step,
    }
}

/// The entry before any $: the rule's fills of the main cell by group and volume band, no account.
fn entry_table(cell: u32, items: &[Item<'_>]) -> Vec<Line> {
    let mut out = Vec::new();
    for group in ["O", "I"] {
        for band in BANDS.iter().map(|b| b.1).chain([NO_FILE, "all"]) {
            let of: Vec<outside::Entry> = items
                .iter()
                .filter(|i| {
                    i.fill.cell == cell
                        && i.in_group(group)
                        && i.in_set("rule")
                        && (band == "all" || i.band == band)
                })
                .map(entry_of)
                .collect();
            let mut l = Line::new();
            put(&mut l, "group", group);
            put(&mut l, "volume", band);
            l.append(&mut outside::entry_line(&of));
            out.push(l);
        }
    }
    out
}

/// One price-step band of the rule's fills of the main cell: the money of the lots its group's one account took, at the real price and
/// beside it in the model (`[real, model]`, «на бумаге»), the entry of § 3.1 over all its fills, and the spread, the bounce and the stop
/// counted in steps.
fn step_line(
    ctx: &Ctx,
    group: &str,
    band: &str,
    of: &[&Item<'_>],
    trades: [&[outside::One]; 2],
) -> Line {
    let mut l = Line::new();
    put(&mut l, "group", group);
    put(&mut l, "step", band);
    let [real, model] = trades;
    for (name, value) in outside::answer(ctx, "real", real) {
        if name != "row" {
            put(&mut l, name, value);
        }
    }
    for (name, value) in outside::answer(ctx, "model", model) {
        if name != "row" && name != "trades" {
            put(&mut l, format!("model_{name}"), value);
        }
    }
    let entries: Vec<outside::Entry> = of.iter().map(|i| entry_of(i)).collect();
    l.append(&mut outside::entry_line(&entries));
    let median = |v: Vec<f64>| quantile(&sorted(v), 500);
    num(
        &mut l,
        "spread_steps_median",
        median(
            of.iter()
                .filter_map(|i| {
                    let t = &i.fill.trade;
                    // the spread is in bps of the exit's price, the step over the entry's
                    Some(i.booked.spread_bps? * 1e-4 * t.p_out / (i.step? * t.p_in))
                })
                .collect(),
        ),
    );
    num(
        &mut l,
        "bounce_steps_median",
        median(
            of.iter()
                .filter_map(|i| Some(outside::BOUNCE / i.step?))
                .collect(),
        ),
    );
    num(
        &mut l,
        "stop_steps_median",
        median(
            of.iter()
                .filter_map(|i| {
                    let t = &i.fill.trade;
                    Some((t.planned / t.size - PLAN_FEES) / i.step?)
                })
                .collect(),
        ),
    );
    l
}

/// MAIN 2: every stopped lot, no deposit, the book `LATER_MS` after the engine's stop exit less the book at that exit.
fn main2(ctx: &Ctx, spots: &[Spot], items: &[Item<'_>]) -> Vec<Line> {
    let mut out = Vec::new();
    for name in [MAIN_CELL, "a-be4-w1000"] {
        let Some(cell) = spots.iter().find(|s| s.name == name).map(|s| s.id) else {
            continue;
        };
        for group in GROUPS {
            for (side, sd) in SIDES {
                let of: Vec<&Item<'_>> = items
                    .iter()
                    .filter(|i| {
                        i.fill.cell == cell
                            && i.fill.trade.how == HOW_STOP
                            && i.in_group(group)
                            && (sd == 0 || i.fill.trade.sd == sd)
                    })
                    .collect();
                let pairs: Vec<outside::Pair> = of
                    .iter()
                    .filter_map(|i| {
                        let (at, age) = (i.booked.real?, i.booked.age?);
                        let (after, late_age) = i.booked.later?;
                        Some(outside::Pair {
                            t_in: i.fill.trade.t_in,
                            at: at * i.fill.trade.size,
                            after: after * i.fill.trade.size,
                            same_row: late_age == age + outside::LATER_MS,
                        })
                    })
                    .collect();
                let mut l = Line::new();
                put(&mut l, "cell", name);
                put(&mut l, "group", group);
                put(&mut l, "side", side);
                l.append(&mut outside::main2_line(ctx, of.len(), &pairs));
                out.push(l);
            }
        }
    }
    out
}

pub fn run(args: &Args) -> Result<()> {
    ensure!(!args.runs.is_empty(), "no run directory");
    let spots = read_spots(&args.names)?;
    let main = spots
        .iter()
        .find(|s| s.name == MAIN_CELL)
        .with_context(|| format!("the names lack {MAIN_CELL}"))?;
    let data = load(
        &super::Args {
            runs: args.runs.clone(),
            names: args.names.clone(),
            walk: Vec::new(),
            gap: 0.0,
            gap_slow: 0.0,
            out: args.out.clone(),
            draws: args.draws,
            seed: args.seed,
            threads: args.threads,
        },
        &spots,
    )?;
    let blocks = parse_blocks(&args.blocks)?;
    let (Some(first), Some(last)) = (blocks.first(), blocks.last()) else {
        anyhow::bail!("no blocks");
    };
    let keys: Vec<String> = blocks.iter().map(|b| b.key.clone()).collect();
    let (arm_min, arm_k) = args.arm.split_once(':').context("--arm minutes:wicks")?;
    let selector = Selector {
        n: args.topn,
        k: tsv::parse(arm_k)?,
        w_ms: tsv::parse::<i64>(arm_min)? * 60_000,
    };
    let wins = OldWins::read(&args.old_ctx, &keys, &args.exclude)?;
    let ids = old_ids(&args.old_ctx, &keys)?;
    let (usd, steps, listing) = read_list(&args.list)?;
    let booked = read_booked(&args.walk)?;
    let blows = listed_blows(&args.runs, main.id, &ids)?;

    let by_id: HashMap<u32, &Spot> = spots.iter().map(|s| (s.id, s)).collect();
    let lots: Vec<(&Spot, &Fill)> = spots
        .iter()
        .filter_map(|s| data.fills.get(&s.id))
        .flatten()
        .filter_map(|f| by_id.get(&f.cell).map(|&s| (s, f)))
        .collect();
    let cells_read: HashSet<u32> = spots.iter().map(|s| s.id).collect();
    let orders = outside::read_orders(&args.runs, &cells_read)?;
    let window = |cell: u32| by_id.get(&cell).map_or(0, |s| i64::from(s.window));
    let asks: Vec<(&outside::Order, i64)> = orders.iter().map(|o| (o, window(o.cell))).collect();
    let reads = outside::tape_reads(&asks, &args.ticks, last.hi, args.threads);
    let group_of = |coin: &str, t_blow: i64| match ids.get(coin) {
        None => "N",
        Some(&id) if wins.at(id, t_blow, &selector).1 => "I",
        Some(_) => "H",
    };
    let mut items: Vec<Item<'_>> = lots
        .iter()
        .map(|&(spot, f)| {
            let t = &f.trade;
            let t_blow = f.stamp.t_blow;
            let group = group_of(&t.coin, t_blow);
            // the fill's order: the same blow, bounce, order and side, gone at the fill
            let read = reads
                .get(&(
                    t.coin.clone(),
                    i64::from(spot.window),
                    t_blow,
                    f.stamp.t_bounce,
                    f.stamp.t_order,
                    t.sd,
                    t.t_in,
                ))
                .copied()
                .unwrap_or_default();
            let day = t_blow.div_euclid(DAY_MS);
            let known = booked.get(&(
                f.cell,
                t.phase.clone(),
                t.job.clone(),
                t.coin.clone(),
                t.pos.clone(),
                t.lot.clone(),
            ));
            let netted = t.how == HOW_NETTED;
            let booked = known.copied().unwrap_or_default();
            Item {
                fill: f,
                mark: read.mark,
                traded: read.traded,
                group,
                band: band_of(usd.get(&(t.coin.clone(), day - 1)).copied()),
                step: steps.get(&(t.coin.clone(), day)).map(|s| s / t.p_in),
                booked,
                real: booked.real.unwrap_or(t.net),
                known: netted || booked.maker || booked.real.is_some(),
                young: listing
                    .get(&t.coin)
                    .is_some_and(|&first| first > 0 && (0..DAY_MS).contains(&(t_blow - first))),
                beside_listed: beside(&blows, t_blow, &t.coin),
            }
        })
        .collect();
    // the gap of a band is measured on the walked lots of the main cell and charged to the lots without a book
    let walked: Vec<(&str, f64)> = items
        .iter()
        .filter(|i| i.fill.cell == main.id)
        .filter_map(|i| i.booked.real.map(|r| (i.band, i.fill.trade.net - r)))
        .collect();
    ensure!(
        args.only != Only::All || args.lists.is_some() || !walked.is_empty(),
        "the walk holds no lot of {MAIN_CELL}"
    );
    let (gaps, any_gap) = band_gaps(&walked);
    for i in &mut items {
        if !i.known {
            i.real = i.fill.trade.net - gaps.get(i.band).copied().unwrap_or(any_gap);
        }
    }

    let block_ids: BTreeSet<i64> = items.iter().map(|i| block_of(i.fill.trade.t_in)).collect();
    let first_block = block_ids.first().copied().unwrap_or(0);
    let last_block = block_ids.last().copied().unwrap_or(0);
    let tables = Tables {
        reader: Reader {
            ctx: Ctx {
                grids: float(data.grids),
                first: first_block,
                blocks: usize::try_from(last_block - first_block + 1).unwrap_or(0),
                draws: args.draws,
                seed: args.seed,
            },
            gaps: Gaps {
                fast: 0.0,
                slow: 0.0,
            },
            spots: &spots,
            data: &data,
            threads: args.threads,
        },
        days: f64::from(u32::try_from(last.hi - first.lo).unwrap_or(0)),
    };
    let mains: Vec<&Item<'_>> = items.iter().filter(|i| i.fill.cell == main.id).collect();
    let mut per_day: BTreeMap<i64, usize> = BTreeMap::new();
    for i in &mains {
        *per_day.entry(i.day()).or_default() += 1;
    }
    let market_day = per_day.iter().max_by_key(|d| *d.1).map_or(0, |d| *d.0);

    // the main account of every (cell, group, set): the first order sent holds the deposit
    let mut closed: HashMap<(u32, String, String, String, i64), i64> = HashMap::new();
    for i in &items {
        let t = &i.fill.trade;
        let key = (
            i.fill.cell,
            t.phase.clone(),
            t.job.clone(),
            t.coin.clone(),
            t.t_in,
        );
        let out = closed.entry(key).or_insert(t.t_out);
        *out = (*out).max(t.t_out);
    }
    let ordered: Vec<(&outside::Order, &str, f64, bool)> = orders
        .iter()
        .map(|o| {
            let read = reads
                .get(&o.key(window(o.cell)))
                .copied()
                .unwrap_or_default();
            let move_pct = read.mark.map_or(o.max1s, |m| m.at_bounce);
            let group = group_of(&o.coin, o.stamp.t_blow);
            (o, group, move_pct, read.passed)
        })
        .collect();
    let mut accounts: Accounts = HashMap::new();
    for s in &spots {
        for group in GROUPS {
            for set in SETS {
                let of: Vec<&outside::Order> = ordered
                    .iter()
                    .filter(|x| {
                        x.0.cell == s.id
                            && (x.1 == group || (group == "O" && x.1 != "I"))
                            && in_move_set(x.2, set)
                    })
                    .map(|x| x.0)
                    .collect();
                accounts.insert(
                    account_key(s.id, group, set),
                    outside::by_order(&of, &closed),
                );
            }
        }
    }
    let nothing = outside::Taken::new();
    let taken_of = lent(|cell, group, set| {
        accounts
            .get(&account_key(cell, group, set))
            .map_or(&nothing, |a| &a.0)
    });
    std::fs::create_dir_all(&args.out).with_context(|| format!("create {}", args.out.display()))?;
    let write = |name: &str, lines: &[Line]| {
        let p = args.out.join(name);
        std::fs::write(&p, table(lines)).with_context(|| format!("write {}", p.display()))
    };
    // the trades of a set of lots in the main account, at the model or the real price
    let ones = |of: &[&Item<'_>], taken: &outside::Taken, real: bool| -> Vec<(outside::One, u32)> {
        account(of, real, Some(taken))
            .iter()
            .filter(|h| h.fill.trade.taken && h.fill.trade.closed())
            .map(|h| {
                let t = &h.fill.trade;
                let one = outside::One {
                    t_in: t.t_in,
                    usd: t.usd(Price::Model),
                    r: t.r_of(Price::Model),
                };
                (one, month_of(t.t_out))
            })
            .collect()
    };
    let rule_of = |group: &str| -> Vec<&Item<'_>> {
        mains
            .iter()
            .copied()
            .filter(|i| i.in_group(group) && i.in_set("rule"))
            .collect()
    };
    if let Some(wicks) = &args.lists {
        let lists = newlist::Lists {
            tables: &tables,
            items: &items,
            orders: ordered
                .iter()
                .map(|&(o, group, moved, _)| (o, group == "I", moved))
                .collect(),
            closed: &closed,
            wicks: newlist::Wicks::read(wicks)?,
            last_day: usd.keys().fold(HashMap::new(), |mut m, (sym, day)| {
                let d = m.entry(sym.clone()).or_insert(*day);
                *d = (*d).max(*day);
                m
            }),
            run_end: last.hi - 1,
            first_day: first.lo,
            market_day,
            months: keys
                .iter()
                .filter_map(|k| k.replace('-', "").parse().ok())
                .collect(),
            booked: !args.walk.is_empty(),
        };
        let printed = lists.printed(&args.ticks, last.hi, args.threads);
        for (name, lines) in lists.report(&printed) {
            write(name, &lines)?;
        }
        if let Some(dir) = &args.walk_list {
            lists.walk_list(&args.runs, dir)?;
        }
        println!("book elsewhere: the lists -> {}", args.out.display());
        return Ok(());
    }
    if args.only == Only::Step0 {
        // the model less the gap of the list, a trade: the book only takes away
        let ctx = &tables.reader.ctx;
        let twin = spots.iter().find(|s| s.name == TWIN_CELL);
        let rule_in = |cell: u32, group: &str| -> Vec<&Item<'_>> {
            items
                .iter()
                .filter(|i| i.fill.cell == cell && i.in_group(group) && i.in_set("rule"))
                .collect()
        };
        let line = |name: &str, group: &str, fills: usize, trades: &[outside::One]| {
            let usd: f64 = trades.iter().map(|x| x.usd).sum();
            let less: f64 = trades.iter().map(|x| x.usd - GAP_A_TRADE).sum();
            let mut l = Line::new();
            put(&mut l, "cell", name);
            put(&mut l, "group", group);
            num(&mut l, "fills", ctx.per_grid(fills));
            num(&mut l, "trades", ctx.per_grid(trades.len()));
            num(&mut l, "usd_less_gap", less / ctx.grids);
            num(&mut l, "usd_a_trade", usd / float(trades.len()));
            l
        };
        let mut lines = Vec::new();
        for (spot, word) in std::iter::once((main, "")).chain(twin.map(|t| (t, " twin"))) {
            for group in ["O", "I"] {
                let of = rule_in(spot.id, group);
                let trades: Vec<outside::One> = ones(&of, taken_of(spot.id, group, "rule"), false)
                    .iter()
                    .map(|x| x.0)
                    .collect();
                let less: f64 = trades.iter().map(|x| x.usd - GAP_A_TRADE).sum();
                if group == "O" {
                    println!(
                        "step0{word}: O {:.2} $ a grid on {:.2} trades -> {}",
                        less / ctx.grids,
                        ctx.per_grid(trades.len()),
                        if less > 0.0 { "go" } else { "stop" }
                    );
                }
                lines.push(line(&spot.name, group, of.len(), &trades));
            }
        }
        // the fills only the twin has: the main cell holds no fill of that grid, coin, side and time
        if let Some(twin) = twin {
            let key = |i: &Item<'_>| {
                let t = &i.fill.trade;
                (t.phase.clone(), t.coin.clone(), t.sd, t.t_in)
            };
            let held_by_main: HashSet<_> = items
                .iter()
                .filter(|i| i.fill.cell == main.id)
                .map(key)
                .collect();
            for group in ["O", "I"] {
                let of = rule_in(twin.id, group);
                let fills = of
                    .iter()
                    .filter(|i| !held_by_main.contains(&key(i)))
                    .count();
                let trades: Vec<outside::One> =
                    account(&of, false, Some(taken_of(twin.id, group, "rule")))
                        .iter()
                        .filter(|h| h.fill.trade.taken && h.fill.trade.closed())
                        .filter(|h| !held_by_main.contains(&key(h.item)))
                        .map(|h| outside::One {
                            t_in: h.fill.trade.t_in,
                            usd: h.fill.trade.usd(Price::Model),
                            r: h.fill.trade.r_of(Price::Model),
                        })
                        .collect();
                lines.push(line(&format!("only {TWIN_CELL}"), group, fills, &trades));
            }
        }
        return write("step0.tsv", &lines);
    }
    let stops: Vec<Line> = main2(&tables.reader.ctx, &spots, &items);
    write("main2.tsv", &stops)?;
    let stopped = later::read(&args.walk)?;
    let sold_later = if stopped.is_empty() {
        Vec::new()
    } else {
        later::table(&tables.reader.ctx, &spots, &items, &stopped, &taken_of)?
    };
    write("later.tsv", &sold_later)?;
    if args.only == Only::Stops {
        println!(
            "book elsewhere: the stopped lots alone -> {}",
            args.out.display()
        );
        return Ok(());
    }

    let mut sets: Vec<(&Spot, &str, &str)> = Vec::new();
    for s in &spots {
        for group in GROUPS {
            for set in SETS {
                sets.push((s, group, set));
            }
        }
    }
    let cells: Vec<Line> = par_map(&sets, args.threads, |&(s, group, set)| {
        let of: Vec<&Item<'_>> = items
            .iter()
            .filter(|i| i.fill.cell == s.id && i.in_group(group) && i.in_set(set))
            .collect();
        let head = [
            ("name", s.name.as_str()),
            ("group", group),
            ("set", set),
            ("days", "all"),
        ];
        let mut rows = tables.set_rows(&head, &of, &|_| true, Some(taken_of(s.id, group, set)));
        rows.extend(tables.set_rows(&head, &of, &|_| true, None));
        rows
    })
    .into_iter()
    .flatten()
    .collect();
    let mut head: Vec<Line> = cells
        .iter()
        .filter(|l| value(l, "name") == MAIN_CELL && value(l, "set") == "rule")
        .cloned()
        .collect();
    let without = rule_of("O");
    for (days, gone) in WITHOUT {
        head.extend(tables.set_rows(
            &[
                ("name", MAIN_CELL),
                ("group", "O"),
                ("set", "rule"),
                ("days", days),
            ],
            &without,
            &|i| !gone(i.fill.trade.t_in),
            Some(taken_of(main.id, "O", "rule")),
        ));
    }
    let (mut splits, mut months, mut named) = (Vec::new(), Vec::new(), Vec::new());
    for group in GROUPS {
        let rule = rule_of(group);
        let taken = taken_of(main.id, group, "rule");
        let (s, m) = tables.splits(MAIN_CELL, group, &rule, market_day, taken);
        splits.extend(s);
        months.extend(m);
        let held = account(&rule, true, Some(taken));
        let trades: Vec<Trade> = held.iter().map(|h| h.fill.trade.clone()).collect();
        for sd in [1, -1] {
            for mut line in extreme_lines(&trades, sd, Price::Model) {
                let mut l = Line::new();
                put(&mut l, "group", group);
                put(&mut l, "side", if sd > 0 { "long" } else { "short" });
                l.append(&mut line);
                named.push(l);
            }
        }
    }
    let costs = cost_lines(&mains);
    let mut gates = gate_lines(&spots, &data, &items, tables.reader.ctx.grids);
    for (l, s) in gates.iter_mut().zip(&spots) {
        // of the rule's blows
        let passed = ordered
            .iter()
            .filter(|x| x.0.cell == s.id && x.3 && in_move_set(x.2, "rule"))
            .count();
        num(l, "passed_in_flight", tables.reader.ctx.per_grid(passed));
    }
    let standing: Vec<Line> = spots
        .iter()
        .flat_map(|s| GROUPS.map(|g| (s, g)))
        .filter_map(|(s, group)| {
            let n = accounts.get(&account_key(s.id, group, "rule"))?.1;
            let mut l = Line::new();
            put(&mut l, "name", &s.name);
            put(&mut l, "group", group);
            num(&mut l, "sent", tables.reader.ctx.per_grid(n.sent));
            num(&mut l, "taken", tables.reader.ctx.per_grid(n.taken));
            put(&mut l, "most_standing", n.most);
            num(
                &mut l,
                "two_and_more_pct",
                100.0 * float(n.together) / float(n.sent),
            );
            Some(l)
        })
        .collect();
    let entries = entry_table(main.id, &items);
    let mut by_step = Vec::new();
    for group in ["O", "I"] {
        // the lots of the group's one account, at the real price and in the model
        let held = [true, false].map(|real| {
            account(
                &rule_of(group),
                real,
                Some(taken_of(main.id, group, "rule")),
            )
        });
        for band in STEP_BANDS.map(|b| b.1).into_iter().chain([NO_FILE, "all"]) {
            let here = |i: &Item<'_>| band == "all" || step_band(i.step) == band;
            let of: Vec<&Item<'_>> = rule_of(group).into_iter().filter(|i| here(i)).collect();
            let trades = held.each_ref().map(|held| {
                held.iter()
                    .filter(|h| h.fill.trade.taken && h.fill.trade.closed() && here(h.item))
                    .map(|h| outside::One {
                        t_in: h.fill.trade.t_in,
                        usd: h.fill.trade.usd(Price::Model),
                        r: h.fill.trade.r_of(Price::Model),
                    })
                    .collect::<Vec<outside::One>>()
            });
            let [real, model] = &trades;
            by_step.push(step_line(
                &tables.reader.ctx,
                group,
                band,
                &of,
                [real, model],
            ));
        }
    }
    let mut answers = Vec::new();
    for (price, real) in [("model", false), ("real", true)] {
        let of = |group: &str| ones(&rule_of(group), taken_of(main.id, group, "rule"), real);
        let just = |v: &[(outside::One, u32)]| v.iter().map(|x| x.0).collect::<Vec<_>>();
        let (o, inside) = (of("O"), of("I"));
        let mut by_month: BTreeMap<u32, f64> = BTreeMap::new();
        for x in &o {
            *by_month.entry(x.1).or_default() += x.0.usd;
        }
        let best = by_month
            .iter()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .map_or(0, |m| *m.0);
        let ctx = &tables.reader.ctx;
        // of the same account: the lots a condition leaves
        let part = |keep: &dyn Fn(&Item<'_>) -> bool| {
            let taken = taken_of(main.id, "O", "rule");
            account(&rule_of("O"), real, Some(taken))
                .iter()
                .filter(|h| h.fill.trade.taken && h.fill.trade.closed() && keep(h.item))
                .map(|h| outside::One {
                    t_in: h.fill.trade.t_in,
                    usd: h.fill.trade.usd(Price::Model),
                    r: h.fill.trade.r_of(Price::Model),
                })
                .collect::<Vec<_>>()
        };
        let [without_dec, without_event] = WITHOUT.map(|(_, gone)| {
            o.iter()
                .filter(|x| !gone(x.0.t_in))
                .map(|x| x.0)
                .collect::<Vec<outside::One>>()
        });
        let without_month: Vec<outside::One> =
            o.iter().filter(|x| x.1 != best).map(|x| x.0).collect();
        // H against I on the coins that have both
        let coins_of = |group: &str| -> HashSet<&str> {
            rule_of(group)
                .iter()
                .map(|i| i.fill.trade.coin.as_str())
                .collect()
        };
        let both: HashSet<&str> = coins_of("H")
            .intersection(&coins_of("I"))
            .copied()
            .collect();
        let paired = |group: &str| {
            let of: Vec<&Item<'_>> = rule_of(group)
                .into_iter()
                .filter(|i| both.contains(i.fill.trade.coin.as_str()))
                .collect();
            ones(&of, taken_of(main.id, group, "rule"), real)
                .iter()
                .map(|x| x.0)
                .collect::<Vec<_>>()
        };
        let mut rows = vec![
            outside::answer(ctx, "O", &just(&o)),
            outside::answer(ctx, "O without 4 Dec", &without_dec),
            outside::answer(ctx, "O without 4 Dec 22:46-23:10", &without_event),
            outside::answer(ctx, "O without its best month", &without_month),
            outside::answer(
                ctx,
                "O on 5M a day and more",
                &part(&|i| i.band != BANDS[0].1 && i.band != NO_FILE),
            ),
            outside::answer(
                ctx,
                "O without the thin fills",
                &part(&|i| entry_of(i).thin() != Some(true)),
            ),
            outside::answer(
                ctx,
                "O without step 0.1% and more",
                &part(&|i| step_band(i.step) != STEP_BANDS[3].1),
            ),
            // the question written before the run: do the fine-step coins carry the money
            outside::answer(
                ctx,
                "O under step 0.03%",
                &part(&|i| fine_step(i.step) == Some(true)),
            ),
            outside::answer(
                ctx,
                "O on step 0.03% and more",
                &part(&|i| fine_step(i.step) == Some(false)),
            ),
            outside::answer(
                ctx,
                "O on 70M a day and more",
                &part(&|i| i.band == BANDS[3].1 || i.band == BANDS[4].1),
            ),
            outside::answer(ctx, "I", &just(&inside)),
            outside::difference(ctx, "O less I", &just(&o), &just(&inside)),
            outside::difference(
                ctx,
                "H less I on the same coins",
                &paired("H"),
                &paired("I"),
            ),
        ];
        for l in &mut rows {
            put(l, "price", price);
        }
        answers.extend(rows);
    }
    for (name, lines) in [
        ("costs.tsv", &costs),
        ("entry.tsv", &entries),
        ("steps.tsv", &by_step),
        ("gates.tsv", &gates),
        ("account.tsv", &standing),
        ("main.tsv", &head),
        ("answers.tsv", &answers),
        ("cells.tsv", &cells),
        ("splits.tsv", &splits),
        ("months.tsv", &months),
        ("trades.tsv", &named),
    ] {
        write(name, lines)?;
    }
    let coins: HashSet<&str> = mains.iter().map(|i| i.fill.trade.coin.as_str()).collect();
    println!(
        "book elsewhere: {} cells, {} lots, {} grids, main cell {} lots on {} coins (N {}, H {}, I {}), walked {}, without a tape mark {} -> {}",
        spots.len(),
        items.len(),
        data.grids,
        mains.len(),
        coins.len(),
        mains.iter().filter(|i| i.group == "N").count(),
        mains.iter().filter(|i| i.group == "H").count(),
        mains.iter().filter(|i| i.group == "I").count(),
        walked.len(),
        items.iter().filter(|i| i.mark.is_none()).count(),
        args.out.display()
    );
    Ok(())
}

#[cfg(test)]
#[path = "elsewhere_tests.rs"]
mod tests;
