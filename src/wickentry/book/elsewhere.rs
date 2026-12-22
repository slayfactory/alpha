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
/// the tape read before a blow: the engine's warm-up
const BEFORE_MS: i64 = 7_200_000;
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
const SETS: [&str; 4] = ["rule", "all", "under4", "4to5"];
/// `O` = outside: `N` and `H` together with one deposit (the protocol's two main questions read it, both are known at the blow)
const GROUPS: [&str; 4] = ["O", "N", "H", "I"];
/// 4 December 2026, days since 1970: read with and without in the first table
const DEC_4: i64 = 20_791;

#[path = "later.rs"]
mod later;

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
}

/// What the walk says of a lot.
#[derive(Clone, Copy, Default)]
struct Booked {
    /// the result through the book, a fraction
    real: Option<f64>,
    spread_bps: Option<f64>,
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

/// A lot of the run with all the reading needs of it.
struct Item<'a> {
    fill: &'a Fill,
    mark: Option<Mark>,
    group: &'static str,
    band: &'static str,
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
        let v = self.move_pct();
        match set {
            "rule" => v >= RULE_PCT,
            "under4" => v < SLOW_PCT,
            "4to5" => (SLOW_PCT..RULE_PCT).contains(&v),
            _ => true,
        }
    }

    /// GMT+4 day of the fill.
    fn day(&self) -> i64 {
        (self.fill.trade.t_in + GMT4_MS).div_euclid(DAY_MS)
    }
}

/// A lot under one price with the deposit of its set.
struct Held<'a, 'b> {
    item: &'b Item<'a>,
    fill: Fill,
}

/// One 500 $ deposit a grid over exactly `items`, at the model or the real price.
fn account<'a, 'b>(items: &[&'b Item<'a>], real: bool) -> Vec<Held<'a, 'b>> {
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
    deposit(&mut fills);
    order
        .into_iter()
        .zip(fills)
        .map(|(item, fill)| Held { item, fill })
        .collect()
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
    ) -> Vec<Line> {
        let mut out = Vec::new();
        for (price, real) in [("model", false), ("real", true)] {
            let held = account(items, real);
            let held: Vec<&Held<'_, '_>> = held.iter().filter(|h| keep(h.item)).collect();
            let trades: Vec<Trade> = held.iter().map(|h| h.fill.trade.clone()).collect();
            for (side, sd) in SIDES {
                let mut l = Line::new();
                for (name, v) in head {
                    put(&mut l, *name, v);
                }
                put(&mut l, "price", price);
                put(&mut l, "side", side);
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
    ) -> (Vec<Line>, Vec<Line>) {
        let (mut out, mut months) = (Vec::new(), Vec::new());
        for (price, real) in [("model", false), ("real", true)] {
            let held = account(items, real);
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
            for band in BANDS.iter().map(|b| b.1).chain([NO_FILE]) {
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

/// The mean gap (model minus book, a fraction) of the walked lots of every volume band, and of all of them for a band without one.
fn band_gaps(walked: &[(&'static str, f64)]) -> (HashMap<&'static str, f64>, f64) {
    let mut by: HashMap<&'static str, Vec<f64>> = HashMap::new();
    for &(band, gap) in walked {
        by.entry(band).or_default().push(gap);
    }
    let all: Vec<f64> = walked.iter().map(|w| w.1).collect();
    let all = if all.is_empty() { 0.0 } else { mean(&all) };
    (by.into_iter().map(|(b, v)| (b, mean(&v))).collect(), all)
}

fn band_of(usd: Option<f64>) -> &'static str {
    usd.and_then(|v| BANDS.iter().find(|b| v < b.0))
        .map_or(NO_FILE, |b| b.1)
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
        let spread_at = head.iter().position(|h| h == "spread_bps");
        for line in lines {
            let line = line?;
            let [cell, phase, job, coin, pos, lot, status, real] = tsv::fields(&line, &at)?;
            if status != "walked" {
                continue;
            }
            let booked = Booked {
                real: real.parse::<f64>().ok().map(|b| b * 1e-4),
                spread_bps: spread_at
                    .and_then(|i| line.split('\t').nth(i))
                    .and_then(|v| v.parse().ok()),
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

/// `(symbol, day) -> $` of `days.tsv` and `symbol -> first print` of `coins.tsv`.
type Listing = (HashMap<(String, i64), f64>, HashMap<String, i64>);

fn read_list(dir: &Path) -> Result<Listing> {
    let mut usd = HashMap::new();
    let (head, lines) = tsv::open(&dir.join("days.tsv"))?;
    let at = tsv::places(&head, ["sym", "day", "usd"])?;
    for line in lines {
        let line = line?;
        let [sym, day, v] = tsv::fields(&line, &at)?;
        usd.insert((sym.to_string(), tsv::parse(day)?), tsv::parse(v)?);
    }
    let mut first = HashMap::new();
    let (head, lines) = tsv::open(&dir.join("coins.tsv"))?;
    let at = tsv::places(&head, ["sym", "listing_first_ms"])?;
    for line in lines {
        let line = line?;
        let [sym, t] = tsv::fields(&line, &at)?;
        first.insert(sym.to_string(), tsv::parse(t)?);
    }
    Ok((usd, first))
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

/// The marks of every lot, coin by coin over its tape; `None` = the tape cannot be read at that blow.
fn marks(
    lots: &[(&Spot, &Fill)],
    ticks: &Path,
    last_day: i64,
    threads: usize,
) -> Vec<Option<Mark>> {
    let mut by_coin: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (k, (_, f)) in lots.iter().enumerate() {
        by_coin.entry(f.trade.coin.as_str()).or_default().push(k);
    }
    let coins: Vec<(&str, Vec<usize>)> = by_coin.into_iter().collect();
    let done = par_map(&coins, threads, |(coin, at)| {
        let mut at = at.clone();
        at.sort_by_key(|&k| lots.get(k).map_or(0, |l| l.1.stamp.t_blow));
        let mut tape = CoinTape::with_last_day(ticks, coin, last_day);
        at.into_iter()
            .map(|k| {
                let found = lots.get(k).and_then(|&(spot, f)| {
                    let s = &f.stamp;
                    let end = s.t_bounce.max(s.t_order) + 1;
                    let slice = tape.slice(s.t_blow - BEFORE_MS, end, s.t_blow);
                    if !slice.ok {
                        return None;
                    }
                    let p: Vec<f64> = slice
                        .pe8
                        .iter()
                        .map(|&x| crate::wickwalk::num::f64_from_i64(x) / 1e8)
                        .collect();
                    mark(
                        &slice.t,
                        &p,
                        i64::from(spot.window),
                        s,
                        f64::from(f.trade.sd),
                    )
                });
                (k, found)
            })
            .collect::<Vec<_>>()
    });
    let mut out = vec![None; lots.len()];
    for (k, m) in done.into_iter().flatten() {
        if let Some(slot) = out.get_mut(k) {
            *slot = m;
        }
    }
    out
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
    let (usd, listing) = read_list(&args.list)?;
    let booked = read_booked(&args.walk)?;
    let blows = listed_blows(&args.runs, main.id, &ids)?;

    let by_id: HashMap<u32, &Spot> = spots.iter().map(|s| (s.id, s)).collect();
    let lots: Vec<(&Spot, &Fill)> = spots
        .iter()
        .filter_map(|s| data.fills.get(&s.id))
        .flatten()
        .filter_map(|f| by_id.get(&f.cell).map(|&s| (s, f)))
        .collect();
    let found = marks(&lots, &args.ticks, last.hi, args.threads);
    let mut items: Vec<Item<'_>> = lots
        .iter()
        .zip(found)
        .map(|(&(_, f), mark)| {
            let t = &f.trade;
            let t_blow = f.stamp.t_blow;
            let group = match ids.get(&t.coin) {
                None => "N",
                Some(&id) if wins.at(id, t_blow, &selector).1 => "I",
                Some(_) => "H",
            };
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
                mark,
                group,
                band: band_of(usd.get(&(t.coin.clone(), day - 1)).copied()),
                booked,
                real: booked.real.unwrap_or(t.net),
                known: netted || booked.real.is_some(),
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
    ensure!(!walked.is_empty(), "the walk holds no lot of {MAIN_CELL}");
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
        tables.set_rows(&head, &of, &|_| true)
    })
    .into_iter()
    .flatten()
    .collect();
    let mut head: Vec<Line> = cells
        .iter()
        .filter(|l| value(l, "name") == MAIN_CELL && value(l, "set") == "rule")
        .cloned()
        .collect();
    let outside: Vec<&Item<'_>> = mains
        .iter()
        .copied()
        .filter(|i| i.in_group("O") && i.in_set("rule"))
        .collect();
    head.extend(tables.set_rows(
        &[
            ("name", MAIN_CELL),
            ("group", "O"),
            ("set", "rule"),
            ("days", "without 4 Dec"),
        ],
        &outside,
        &|i| i.day() != DEC_4,
    ));
    let (mut splits, mut months, mut named) = (Vec::new(), Vec::new(), Vec::new());
    for group in GROUPS {
        let rule: Vec<&Item<'_>> = mains
            .iter()
            .copied()
            .filter(|i| i.in_group(group) && i.in_set("rule"))
            .collect();
        let (s, m) = tables.splits(MAIN_CELL, group, &rule, market_day);
        splits.extend(s);
        months.extend(m);
        let held = account(&rule, true);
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
    let gates = gate_lines(&spots, &data, &items, tables.reader.ctx.grids);
    let stopped = later::read(&args.walk)?;
    let sold_later = if stopped.is_empty() {
        Vec::new()
    } else {
        later::table(&tables.reader.ctx, &spots, &items, &stopped)?
    };

    std::fs::create_dir_all(&args.out).with_context(|| format!("create {}", args.out.display()))?;
    for (name, lines) in [
        ("costs.tsv", &costs),
        ("gates.tsv", &gates),
        ("main.tsv", &head),
        ("cells.tsv", &cells),
        ("splits.tsv", &splits),
        ("months.tsv", &months),
        ("trades.tsv", &named),
        ("later.tsv", &sold_later),
    ] {
        let p = args.out.join(name);
        std::fs::write(&p, table(lines)).with_context(|| format!("write {}", p.display()))?;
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
