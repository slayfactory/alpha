//! `new-highs before-wall-exits`: step 1 of H-537. No new arming: every stored fill of `before-wall` is walked forward on the tape. Knowledge of a fill comes 4 ms after it; what is sent then arrives 4 ms later, so
//! nothing of ours stands before fill + 8 ms. The stop is a market order sent at the print that touches it; the MACD 12/104/42 exit is sent at the close of its bar; both fill at our own side's first print from
//! their arrival. Writes the lots (with R), the rows of what the price did after, and the blind power table (`power.tsv`), which is read before the others.

use super::machine::{Ends, FLIGHT_MS, STOP_BEHIND};
use super::parallel;
use super::read::{gcd, TapeEnds};
use crate::wickentry::newhighs::bound::num;
use crate::wickentry::newhighs::event::DAY_MS;
use crate::wickentry::newhighs::tables::bounds;
use crate::wickentry::newhighs::tsv;
use crate::wickwalk::num::{f64_from_i64, f64_from_usize, i64_from_f64};
use crate::wickwalk::tape::{CoinTape, ROOT};
use anyhow::Result;
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::PathBuf;

/// The round trip's fees, a share of the price: the live rule's.
pub const FEES: f64 = 0.000_49;
const RISK_USD: f64 = 5.0;
const MOST_USD: f64 = 500.0;
/// A lot with neither a stop nor an exit is closed this long after its fill.
const CAP_MS: i64 = 3_600_000;
/// The tape of a day is read with this much before it and after it.
const PAD_MS: i64 = 3_600_000;
const FORWARD_MS: i64 = 7_200_000;
/// A price step under this share of the order's price is fine.
const FINE: f64 = 1e-4;
/// The live rule's quiet after a close, the row beside.
pub const QUIET_MS: i64 = 60_000;
/// The first day of the page (1 October 2026), days since 1970.
pub const FIRST_DAY: i64 = 20_727;
pub const BLOCK_DAYS: i64 = 3;

#[derive(clap::Args, Debug)]
pub struct ExitArgs {
    /// `bw-rows.tsv` of `before-wall`
    #[arg(long)]
    pub rows: PathBuf,
    /// `bw-refused.tsv` of `before-wall`
    #[arg(long)]
    pub refused: PathBuf,
    #[arg(long)]
    pub exinfo: PathBuf,
    #[arg(long, default_value = ROOT)]
    pub root: PathBuf,
    #[arg(long, default_value_t = 20_805)]
    pub last_day: i64,
    #[arg(long, default_value_t = 6)]
    pub threads: usize,
    #[arg(long)]
    pub out: PathBuf,
}

/// A stored row: a fill, a touch at the price, or a refused order.
#[derive(Clone, Debug)]
struct Seen {
    wall: String,
    place: String,
    sd: i8,
    arm: i64,
    /// the fill, the first print at the price, or the refusal
    t: i64,
    price: i64,
    wall_px: i64,
    fill_px: i64,
    moves_refused: i64,
    live0: i64,
    live_any: i64,
    kind: Kind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Filled,
    Turned,
    Refused,
}

/// The way a lot is closed: the stop's distance behind the wall and, for the row beside, the half-way target in place of the MACD exit.
#[derive(Clone, Copy, Debug)]
pub struct Rule {
    pub name: &'static str,
    pub behind: f64,
    pub target: bool,
}

const MAIN: Rule = Rule {
    name: "main",
    behind: STOP_BEHIND,
    target: false,
};
const BESIDE: [Rule; 3] = [
    Rule {
        name: "stop-0.25",
        behind: 0.0025,
        target: false,
    },
    Rule {
        name: "stop-1",
        behind: 0.01,
        target: false,
    },
    Rule {
        name: "target",
        behind: STOP_BEHIND,
        target: true,
    },
];

/// Prints: time, price 1e8, was the buyer the maker (a sell that hit the bid).
pub struct Prints<'a> {
    pub t: &'a [i64],
    pub p: &'a [i64],
    pub bm: &'a [bool],
}

/// How a lot ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Out {
    pub how: &'static str,
    /// the decision (the touch, the bar's close, the cap)
    pub t_dec: i64,
    pub t_out: i64,
    pub px: i64,
    /// the print it filled on
    pub j: usize,
}

/// The first print from `from` whose time and price satisfy `is`.
fn first(x: &Prints<'_>, from: usize, is: impl Fn(i64, i64) -> bool) -> Option<usize> {
    x.t.iter()
        .zip(x.p)
        .enumerate()
        .skip(from)
        .find(|(_, (&t, &p))| is(t, p))
        .map(|(i, _)| i)
}

/// The lot of side `sd` filled on print `k`: its stop, the MACD exit's bar close (`i64::MAX` = none) and, when asked, the resting target.
pub fn close(x: &Prints<'_>, k: usize, sd: i8, stop: i64, macd: i64, target: Option<i64>) -> Out {
    close_after(x, k, sd, stop, macd, target, FLIGHT_MS)
}

/// `close` with our messages `flight` ms on the way.
pub fn close_after(
    x: &Prints<'_>,
    k: usize,
    sd: i8,
    stop: i64,
    macd: i64,
    target: Option<i64>,
    flight: i64,
) -> Out {
    let s = i64::from(sd);
    let t_fill = x.t.get(k).copied().unwrap_or(0);
    let cap = t_fill + CAP_MS;
    let other = if target.is_some() { i64::MAX } else { macd };
    let limit = other.min(cap);
    // the fill's own print may already stand beyond the stop
    let touched = first(x, k, |_, p| s * (stop - p) >= 0)
        .and_then(|i| x.t.get(i).copied())
        .filter(|&t| t <= limit);
    let (how, t_dec) = match touched {
        Some(t) => ("stop", t),
        None if other <= cap => ("macd", other),
        None => ("cap", cap),
    };
    let arrive = t_dec.max(t_fill + flight) + flight;
    if let Some(price) = target {
        // a limit resting from fill + 8 ms: filled by a print beyond it, before the other order gets there
        let stands = t_fill + 2 * flight;
        let hit = first(x, k, |t, p| {
            t >= stands && t < arrive && s * (p - price) > 0
        });
        if let Some(j) = hit {
            let t = x.t.get(j).copied().unwrap_or(0);
            return Out {
                how: "target",
                t_dec: t,
                t_out: t,
                px: price,
                j,
            };
        }
    }
    // our own side: a long is sold into a print that hit the bid, a short bought from one that lifted the ask
    let own =
        x.t.iter()
            .zip(x.bm)
            .enumerate()
            .skip(k)
            .find(|(_, (&t, &bm))| t >= arrive && bm == (sd > 0))
            .map(|(i, _)| i);
    let j = own.unwrap_or_else(|| x.t.len().saturating_sub(1));
    Out {
        how,
        t_dec,
        t_out: x.t.get(j).copied().unwrap_or(t_dec),
        px: x.p.get(j).copied().unwrap_or(0),
        j,
    }
}

/// The last print at or before `t`.
fn price_at(x: &Prints<'_>, t: i64) -> Option<i64> {
    let n = x.t.partition_point(|&v| v <= t);
    x.p.get(n.checked_sub(1)?).copied()
}

/// The move from our price `X` ms later, our way, %.
fn moved(x: &Prints<'_>, sd: i8, price: i64, t: i64, later: i64) -> Option<f64> {
    let p = price_at(x, t + later)?;
    Some(f64::from(sd) * (f64_from_i64(p - price)) / f64_from_i64(price) * 100.0)
}

/// How far the blow went: from the print 1 s before the arming to the furthest print, its way, from the arming until `till`, %.
fn blow(x: &Prints<'_>, sd: i8, arm: i64, till: i64) -> Option<f64> {
    let base = price_at(x, arm - 1_000)?;
    let (a, b) = (
        x.t.partition_point(|&v| v < arm),
        x.t.partition_point(|&v| v <= till),
    );
    let span = x.p.get(a..b)?;
    let far = if sd > 0 {
        span.iter().min()
    } else {
        span.iter().max()
    }?;
    Some(-f64::from(sd) * f64_from_i64(far - base) / f64_from_i64(base) * 100.0)
}

/// One lot under one rule.
#[derive(Clone, Debug)]
struct Closed {
    coin: String,
    seen: Seen,
    rule: &'static str,
    stop: i64,
    out: Out,
    net: f64,
    r: f64,
    size: f64,
    mfe: f64,
    mae: f64,
    beyond: f64,
    fine: bool,
    blow: Option<f64>,
    after: [Option<f64>; 3],
}

const LATER: [i64; 3] = [1_000, 10_000, 60_000];

fn lot(
    x: &Prints<'_>,
    coin: &str,
    seen: &Seen,
    k: usize,
    rule: Rule,
    macd: i64,
    step: i64,
) -> Closed {
    let s = f64::from(seen.sd);
    let stop = i64_from_f64((f64_from_i64(seen.wall_px) * (1.0 - s * rule.behind)).round());
    let target = rule
        .target
        .then(|| {
            let base = price_at(x, seen.arm - 1_000)?;
            let half = seen.price + (base - seen.price) / 2;
            (i64::from(seen.sd) * (half - seen.price) > 0).then_some(half)
        })
        .flatten();
    let out = close(x, k, seen.sd, stop, macd, target);
    let price = f64_from_i64(seen.price);
    let way = |p: i64| s * (f64_from_i64(p) - price) / price;
    let net = way(out.px) - FEES;
    let risk = (price - f64_from_i64(stop)).abs() / price + FEES;
    let span = x.p.get(k..=out.j).unwrap_or(&[]);
    let (mfe, mae) = span.iter().fold((0.0f64, 0.0f64), |(hi, lo), &p| {
        (hi.max(way(p)), lo.min(way(p)))
    });
    Closed {
        coin: coin.to_string(),
        seen: seen.clone(),
        rule: rule.name,
        stop,
        out,
        net,
        r: net / risk,
        size: (RISK_USD / risk).min(MOST_USD),
        mfe: mfe * 100.0,
        mae: mae * 100.0,
        beyond: if out.how == "stop" {
            s * f64_from_i64(stop - out.px) / f64_from_i64(stop) * 100.0
        } else {
            0.0
        },
        fine: f64_from_i64(step) / price < FINE,
        blow: blow(x, seen.sd, seen.arm, out.t_out.max(seen.t + 10_000)),
        after: LATER.map(|h| moved(x, seen.sd, seen.price, seen.t, h)),
    }
}

/// What a coin's rows gave.
#[derive(Default)]
struct Got {
    lots: Vec<Closed>,
    after: String,
    lost: usize,
}

fn after_line(out: &mut String, kind: &str, x: &Prints<'_>, s: &Seen) {
    let m = LATER.map(|h| num(moved(x, s.sd, s.price, s.t, h)));
    let _ = writeln!(
        out,
        "{kind}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        s.wall, s.place, s.sd, s.t, s.price, m[0], m[1], m[2]
    );
}

fn coin(a: &ExitArgs, sym: &str, seen: &[Seen]) -> Got {
    let mut got = Got::default();
    let mut tape = CoinTape::with_last_day(&a.root, sym, a.last_day);
    let mut days: BTreeMap<i64, Vec<&Seen>> = BTreeMap::new();
    for s in seen {
        days.entry(s.t.div_euclid(DAY_MS)).or_default().push(s);
    }
    for (day, list) in days {
        let (from, till) = (day * DAY_MS, (day + 1) * DAY_MS);
        // the price step of the day before (the first day of the page: its own)
        let before = if day > FIRST_DAY { day - 1 } else { day };
        let prior = tape.slice(before * DAY_MS, (before + 1) * DAY_MS, before * DAY_MS);
        let step_before = prior.pe8.iter().fold(0, |acc, &x| gcd(acc, x));
        let (sl, _, bm) = tape.slice_usd_bm(from - PAD_MS, till + FORWARD_MS, from);
        if sl.t.is_empty() {
            got.lost += list.len();
            continue;
        }
        // the step the MACD is read with is step 0's: the day and an hour each side
        let n = sl.t.partition_point(|&t| t < till + PAD_MS);
        let tick = sl.pe8.iter().take(n).fold(0, |acc, &x| gcd(acc, x)).max(1);
        let prices: Vec<f64> = sl.pe8.iter().map(|&x| f64_from_i64(x) / 1e8).collect();
        let mut ends = TapeEnds {
            t: &sl.t,
            p: &prices,
            tick: f64_from_i64(tick) / 1e8,
        };
        let x = Prints {
            t: &sl.t,
            p: &sl.pe8,
            bm: &bm,
        };
        let mut memo: HashMap<(usize, i8), i64> = HashMap::new();
        for s in list {
            match s.kind {
                Kind::Turned => after_line(&mut got.after, "turned", &x, s),
                Kind::Refused => after_line(&mut got.after, "refused", &x, s),
                Kind::Filled => {
                    let at = x.t.partition_point(|&t| t < s.t);
                    let Some(k) = first(&x, at, |t, p| t == s.t && p == s.fill_px) else {
                        got.lost += 1;
                        continue;
                    };
                    after_line(&mut got.after, "filled", &x, s);
                    let macd = *memo.entry((k, s.sd)).or_insert_with(|| ends.exit(k, s.sd));
                    let step = if step_before > 0 { step_before } else { tick };
                    got.lots.push(lot(&x, sym, s, k, MAIN, macd, step));
                    if s.wall == "true" && s.place == "1.5" {
                        for rule in BESIDE {
                            got.lots.push(lot(&x, sym, s, k, rule, macd, step));
                        }
                    }
                }
            }
        }
    }
    got
}

fn read_rows(a: &ExitArgs) -> Result<BTreeMap<String, Vec<Seen>>> {
    let mut by: BTreeMap<String, Vec<Seen>> = BTreeMap::new();
    let table = tsv::read(&a.rows)?;
    table.require(&[
        "coin",
        "wall",
        "place_pct",
        "sd",
        "arm_ms",
        "end_ms",
        "end",
        "price",
        "wall_px",
        "fill_px",
        "moves_refused",
        "at_ms",
    ])?;
    for r in table.rows() {
        let filled = r.str("end") == "filled";
        by.entry(r.str("coin").to_string()).or_default().push(Seen {
            wall: r.str("wall").to_string(),
            place: r.str("place_pct").to_string(),
            sd: if r.i("sd") > 0 { 1 } else { -1 },
            arm: r.i("arm_ms"),
            t: if filled { r.i("end_ms") } else { r.i("at_ms") },
            price: r.i("price"),
            wall_px: r.i("wall_px"),
            fill_px: r.i("fill_px"),
            moves_refused: r.i("moves_refused"),
            live0: r.i("live_first_grid"),
            live_any: r.i("live_any_grid"),
            kind: if filled { Kind::Filled } else { Kind::Turned },
        });
    }
    let table = tsv::read(&a.refused)?;
    table.require(&[
        "coin",
        "wall",
        "place_pct",
        "sd",
        "arm_ms",
        "end_ms",
        "price",
    ])?;
    for r in table.rows() {
        by.entry(r.str("coin").to_string()).or_default().push(Seen {
            wall: r.str("wall").to_string(),
            place: r.str("place_pct").to_string(),
            sd: if r.i("sd") > 0 { 1 } else { -1 },
            arm: r.i("arm_ms"),
            t: r.i("end_ms"),
            price: r.i("price"),
            wall_px: 0,
            fill_px: 0,
            moves_refused: 0,
            live0: 0,
            live_any: 0,
            kind: Kind::Refused,
        });
    }
    Ok(by)
}

/// The blind table of one set: what its fills can see, without the sign of R.
fn power_lines(out: &mut String, set: &str, lots: &[&Closed]) {
    let n = lots.len();
    for (by, key) in [("coin-day", false), ("3-day block", true)] {
        let mut sums: BTreeMap<(&str, i64), f64> = BTreeMap::new();
        for l in lots {
            let day = l.seen.t.div_euclid(DAY_MS);
            let k = if key {
                ("", (day - FIRST_DAY).div_euclid(BLOCK_DAYS))
            } else {
                (l.coin.as_str(), day)
            };
            *sums.entry(k).or_insert(0.0) += l.r;
        }
        let total: f64 = sums.values().map(|v| v * v).sum();
        let se = (n > 0).then(|| total.sqrt() / f64_from_usize(n));
        let _ = writeln!(
            out,
            "{set}\t{by}\t{n}\t{}\t{}\t{}\t{}",
            sums.len(),
            num((!sums.is_empty()).then(|| total / f64_from_usize(sums.len()))),
            num(se),
            num(se.map(|x| 2.8 * x)),
        );
    }
}

/// The blind counts of the two rows beside: fills within 60 s of the close of the lot before on the same coin and side, and fills of an order a move of which was refused.
fn blind_counts(out: &mut String, set: &str, lots: &[&Closed]) {
    let mut sorted = lots.to_vec();
    sorted.sort_by(|a, b| (&a.coin, a.seen.sd, a.seen.t).cmp(&(&b.coin, b.seen.sd, b.seen.t)));
    let (mut by_arm, mut by_fill) = (0, 0);
    for pair in sorted.windows(2) {
        if let [a, b] = pair {
            if a.coin == b.coin && a.seen.sd == b.seen.sd {
                by_arm += usize::from(b.seen.arm < a.out.t_out + QUIET_MS);
                by_fill += usize::from(b.seen.t < a.out.t_out + QUIET_MS);
            }
        }
    }
    let refused = lots.iter().filter(|l| l.seen.moves_refused > 0).count();
    let _ = writeln!(out, "{set}\t{}\t{by_arm}\t{by_fill}\t{refused}", lots.len());
}

fn power(lots: &[Closed], bound: &BTreeMap<String, f64>) -> String {
    let mut out = String::from(
        "set\tby\tfills\tclusters\tmean_square_of_r\tstandard_error\tseen_at_2.8_se\n",
    );
    let main: Vec<&Closed> = lots
        .iter()
        .filter(|l| l.rule == "main" && l.seen.wall == "true" && l.seen.place == "1.5")
        .collect();
    let same: Vec<&Closed> = main
        .iter()
        .copied()
        .filter(|l| {
            bound
                .get(&l.coin)
                .is_some_and(|b| (b - super::FALSE_ON).abs() < 1e-9)
        })
        .collect();
    power_lines(&mut out, "true 1.5", &main);
    power_lines(&mut out, "true 1.5, coins of the 15 % bound", &same);
    out.push_str(
        "\nset\tfills\twithin_60s_of_a_close_by_arming\tby_fill\tfills_of_an_order_with_a_refused_move\n",
    );
    blind_counts(&mut out, "true 1.5", &main);
    out
}

fn lots_table(lots: &[Closed]) -> String {
    let mut out = String::from(
        "coin\twall\tplace_pct\tsd\trule\tarm_ms\tt_in\tprice\tstop\thow\tt_dec\tt_out\tout_px\tnet\tr\tsize\tusd\tmfe_pct\tmae_pct\tbeyond_pct\tfine\tblow_pct\tm1\tm10\tm60\tmoves_refused\tlive_first_grid\tlive_any_grid\n",
    );
    for l in lots {
        let s = &l.seen;
        let _ = writeln!(
            out,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.8}\t{:.5}\t{:.4}\t{:.5}\t{:.4}\t{:.4}\t{:.4}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            l.coin,
            s.wall,
            s.place,
            s.sd,
            l.rule,
            s.arm,
            s.t,
            s.price,
            l.stop,
            l.out.how,
            l.out.t_dec,
            l.out.t_out,
            l.out.px,
            l.net,
            l.r,
            l.size,
            l.size * l.net,
            l.mfe,
            l.mae,
            l.beyond,
            u8::from(l.fine),
            num(l.blow),
            num(l.after[0]),
            num(l.after[1]),
            num(l.after[2]),
            s.moves_refused,
            s.live0,
            s.live_any
        );
    }
    out
}

pub fn run(a: &ExitArgs) -> Result<()> {
    let bound = bounds(&a.exinfo)?;
    let by = read_rows(a)?;
    let items: Vec<(&String, &Vec<Seen>)> = by.iter().collect();
    let got = parallel(&items, a.threads, |&(sym, seen)| coin(a, sym, seen));
    let mut lots = Vec::new();
    let mut after = String::from("kind\twall\tplace_pct\tsd\tt\tprice\tm1\tm10\tm60\n");
    let mut lost = 0;
    for g in got {
        lots.extend(g.lots);
        after.push_str(&g.after);
        lost += g.lost;
    }
    std::fs::create_dir_all(&a.out)?;
    std::fs::write(a.out.join("power.tsv"), power(&lots, &bound))?;
    std::fs::write(a.out.join("lots.tsv"), lots_table(&lots))?;
    std::fs::write(a.out.join("after.tsv"), after)?;
    println!(
        "coins\t{}\nlots\t{}\nrows_not_found\t{lost}",
        items.len(),
        lots.len()
    );
    Ok(())
}
