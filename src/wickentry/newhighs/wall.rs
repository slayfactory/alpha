//! `new-highs wall`: TK-1125, H-534 point 0 — a count, no money. The blows of the list against the exchange's wall of the SECOND: mark x (1 -+ bound) of the last row of the one-second mark stream, taken twice:
//! by its stamp + 0 ms (the exchange's own wall: does anything print beyond it) and by its stamp + 90 ms (the wall we could know: where an order of ours could stand). The object is every blow of `wide.tsv`
//! with its FULL extreme (`who-marks`), LYNUSDT out; the tables of the crowd, of the prints beyond and of the gate take the blows of `min_size_pct` and more, the levels and the walk of the mark both.

use super::bound::{beyond_pct, bound_price, num, parse_candles, test, Blow, Candle, CENTRES};
use super::event::DAY_MS;
use super::tables::bounds;
use super::tsv;
use super::wall_stream::{gate_days, Marks};
use super::wall_touch;
use crate::wickwalk::num::{f64_from_i64, f64_from_usize, usize_from_f64};
use crate::wickwalk::tape::{CoinTape, ROOT};
use anyhow::{Context, Result};
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// A row of the stream is known this long after its stamp: the exchange's own wall and the one we could know, ms.
pub const LAGS: [i64; 2] = [0, 90];
/// The levels against the wall, % of the wall's price, plus = beyond.
pub const LEVELS: [f64; 5] = [-3.0, -2.0, -1.0, 0.0, 1.0];
/// A row older than this draws no wall.
const STALE_MS: i64 = 10_000;
/// A print is beyond the wall when it is over this far past it, %.
const OVER: f64 = 0.1;
/// The order rests this far before the wall, %: a blow "reached" the wall when a print came this close.
const BEFORE: f64 = 0.1;
/// The window of the prints of a blow is at least this long from its first moving print.
const WINDOW_MS: i64 = 1_000;
const HORIZONS_MS: [i64; 4] = [1_000, 2_000, 5_000, 10_000];
const MIN_MS: i64 = 60_000;

#[derive(clap::Args, Debug)]
pub struct WallArgs {
    /// the list of 2.5 % (`wide.tsv` of `new-highs events`)
    #[arg(long)]
    pub events: PathBuf,
    /// the full extreme of every blow of the list (`who-marks`: `coin sd t0 ext status t_e`)
    #[arg(long)]
    pub full: PathBuf,
    /// the exchange's settings by coin (`{sym: [marketTakeBound, ..]}`)
    #[arg(long)]
    pub exinfo: PathBuf,
    /// the compact mark files of `wall-fetch`
    #[arg(long)]
    pub mark: PathBuf,
    /// the public one-minute mark-price candles, for the gate
    #[arg(long)]
    pub candles: PathBuf,
    /// the coin-days of the gate
    #[arg(long, default_value_t = 20)]
    pub gate_days: usize,
    #[arg(long, default_value = ROOT)]
    pub root: PathBuf,
    /// the first day of the resting-limit table, days since 1970 (20727 = 1.10.2026)
    #[arg(long, default_value_t = 20_727)]
    pub first_day: i64,
    /// the last day the tape is read to, days since 1970 (20805 = 18.12.2026)
    #[arg(long)]
    pub last_day: i64,
    /// the smallest blow of the narrow list, %
    #[arg(long, default_value_t = 8.0)]
    pub min_size_pct: f64,
    #[arg(long)]
    pub out: PathBuf,
}

/// What one blow is, before its prints are read.
#[derive(Clone, Debug)]
struct Item {
    sym: String,
    sd: i8,
    t_blow: i64,
    t_e: i64,
    ref_px: f64,
    e: f64,
    size: f64,
    bound: f64,
}

/// What the prints of a blow met at one lag.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Met {
    /// prints with a wall under them
    pub with_wall: usize,
    /// how far the furthest print lies past its wall, %; `None` = no print had one
    pub max_d: Option<f64>,
    /// the age of the row under that print, ms
    pub age_ms: i64,
    /// prints over 0.1 % past their wall
    pub over: usize,
    /// by `LEVELS`: `None` = not reached; (the first print of the blow was there already, the price went 1 % further)
    pub levels: [Option<(bool, bool)>; 5],
}

/// The prints `(t, price)` of a blow against the wall of the rows `marks` known `lag` ms after their stamp.
pub fn met(prints: &[(i64, f64)], marks: &Marks, lag: i64, bound: f64, sd: i8) -> Met {
    let mut out = Met::default();
    // by `LEVELS`: the price of the level when it was reached
    let mut at: [Option<f64>; 5] = [None; 5];
    for (k, &(t, p)) in prints.iter().enumerate() {
        for (slot, level) in out.levels.iter_mut().zip(at) {
            if let (Some((_, on)), Some(price)) = (slot.as_mut(), level) {
                *on |= f64::from(sd) * (price * (1.0 - f64::from(sd) * 0.01) - p) >= 0.0;
            }
        }
        let Some(i) = marks.last(t - lag) else {
            continue;
        };
        let (Some(&stamp), Some(&mark)) = (marks.t.get(i), marks.mark.get(i)) else {
            continue;
        };
        if t - stamp > STALE_MS {
            continue;
        }
        let mark = f64_from_i64(mark) / 1e8;
        let d = beyond_pct(p, mark, bound, sd);
        out.with_wall += 1;
        out.over += usize::from(d > OVER);
        if out.max_d.is_none_or(|m| d > m) {
            out.max_d = Some(d);
            out.age_ms = t - stamp;
        }
        let wall = bound_price(mark, bound, sd);
        for ((slot, price), &level) in out.levels.iter_mut().zip(&mut at).zip(&LEVELS) {
            if slot.is_none() && d >= level {
                let here = wall * (1.0 - f64::from(sd) * level / 100.0);
                *price = Some(here);
                let on = f64::from(sd) * (here * (1.0 - f64::from(sd) * 0.01) - p) >= 0.0;
                *slot = Some((k == 0, on));
            }
        }
    }
    out
}

/// The mark of the last row known `lag` ms after its stamp at `t`, none when it is stale.
fn known(marks: &Marks, t: i64, lag: i64, of: &[i64]) -> Option<f64> {
    let i = marks.last(t - lag)?;
    let stamp = *marks.t.get(i)?;
    let x = *of.get(i)?;
    (t - stamp <= STALE_MS && x > 0).then(|| f64_from_i64(x) / 1e8)
}

struct Seen {
    item: Item,
    met: [Met; 2],
    /// the wall's mark under the full extreme
    at_e: [Option<f64>; 2],
    /// by `HORIZONS_MS`: how far the mark and the index went the blow's way from their value at the blow, %
    walk: [(Option<f64>, Option<f64>); 4],
}

/// (coin, sd, t0) -> (full extreme, its ms).
type Extremes = HashMap<(String, i64, i64), (f64, i64)>;

/// `coin sd t0` -> (full extreme, its ms) of the `who-marks` table.
fn full_extremes(path: &Path) -> Result<Extremes> {
    let table = tsv::read(path)?;
    table.require(&["coin", "sd", "t0", "ext", "status", "t_e"])?;
    Ok(table
        .rows()
        .filter(|r| r.str("status") == "ok")
        .filter_map(|r| {
            Some((
                (r.str("coin").to_string(), r.i("sd"), r.i("t0")),
                (r.f("ext")?, r.i("t_e")),
            ))
        })
        .collect())
}

fn items(a: &WallArgs, left: &mut BTreeMap<&'static str, usize>) -> Result<Vec<Item>> {
    let table = tsv::read(&a.events)?;
    table.require(&["sym", "sd", "t_blow", "t_e", "ref_e8", "e_e8", "size_pct"])?;
    let bounds = bounds(&a.exinfo)?;
    let full = full_extremes(&a.full)?;
    let mut out = Vec::new();
    for r in table.rows() {
        let sym = r.str("sym");
        if sym == "LYNUSDT" {
            *left.entry("lynusdt").or_default() += 1;
            continue;
        }
        let Some(&bound) = bounds.get(sym) else {
            *left.entry("no_bound").or_default() += 1;
            continue;
        };
        let (e, t_e) = if let Some(&x) = full.get(&(sym.to_string(), r.i("sd"), r.i("t_blow"))) {
            x
        } else {
            *left.entry("no_full_extreme_listed_taken").or_default() += 1;
            (f64_from_i64(r.i("e_e8")) / 1e8, r.i("t_e"))
        };
        out.push(Item {
            sym: sym.to_string(),
            sd: if r.i("sd") > 0 { 1 } else { -1 },
            t_blow: r.i("t_blow"),
            t_e,
            ref_px: f64_from_i64(r.i("ref_e8")) / 1e8,
            e,
            size: r.f("size_pct").unwrap_or(0.0),
            bound,
        });
    }
    out.sort_by(|x, y| (&x.sym, x.t_blow).cmp(&(&y.sym, y.t_blow)));
    Ok(out)
}

fn read(a: &WallArgs, items: Vec<Item>) -> Result<Vec<Seen>> {
    let mut held: Option<(String, Marks, CoinTape)> = None;
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        if held.as_ref().is_none_or(|h| h.0 != item.sym) {
            held = Some((
                item.sym.clone(),
                Marks::load(&a.mark, &item.sym)?,
                CoinTape::with_last_day(&a.root, &item.sym, a.last_day),
            ));
        }
        let Some((_, marks, tape)) = held.as_mut() else {
            continue;
        };
        let end = item.t_e.max(item.t_blow + WINDOW_MS);
        let sl = tape.slice(item.t_blow, end + 1, item.t_blow);
        let prints: Vec<(i64, f64)> =
            sl.t.iter()
                .zip(&sl.pe8)
                .map(|(&t, &p)| (t, f64_from_i64(p) / 1e8))
                .collect();
        let met = LAGS.map(|lag| met(&prints, marks, lag, item.bound, item.sd));
        let at_e = LAGS.map(|lag| known(marks, item.t_e, lag, &marks.mark));
        let way = |from: Option<f64>, to: Option<f64>| {
            Some(f64::from(item.sd) * (from? - to?) / from? * 100.0)
        };
        let walk = HORIZONS_MS.map(|h| {
            (
                way(
                    known(marks, item.t_blow, 0, &marks.mark),
                    known(marks, item.t_blow + h, 0, &marks.mark),
                ),
                way(
                    known(marks, item.t_blow, 0, &marks.index),
                    known(marks, item.t_blow + h, 0, &marks.index),
                ),
            )
        });
        out.push(Seen {
            item,
            met,
            at_e,
            walk,
        });
    }
    Ok(out)
}

fn side_of(sd: i8) -> &'static str {
    if sd > 0 {
        "long"
    } else {
        "short"
    }
}

fn in_group(bound: f64, group: &str) -> bool {
    let is = |b: f64| (bound - b).abs() < 1e-9;
    match group {
        "10" => is(0.10),
        "15" => is(0.15),
        "other" => !is(0.10) && !is(0.15),
        _ => true,
    }
}

const SIDES: [&str; 3] = ["both", "long", "short"];
const GROUPS: [&str; 4] = ["all", "10", "15", "other"];

fn pick<'a>(seen: &[&'a Seen], side: &str, group: &str) -> Vec<&'a Seen> {
    seen.iter()
        .copied()
        .filter(|s| side == "both" || side == side_of(s.item.sd))
        .filter(|s| in_group(s.item.bound, group))
        .collect()
}

/// The value at this share of the sorted values.
fn at_share(mut v: Vec<f64>, q: f64) -> Option<f64> {
    v.sort_by(f64::total_cmp);
    let last = v.len().checked_sub(1)?;
    v.get(usize_from_f64((q * f64_from_usize(last)).round()))
        .copied()
}

fn share(k: usize, n: usize) -> String {
    num((n > 0).then(|| f64_from_usize(k) / f64_from_usize(n)))
}

fn beyond_sum(narrow: &[&Seen]) -> String {
    let mut s = String::from(
        "lag_ms\tside\tbounds\tblows\twith_wall\treached\tover_0.1\tover_share_of_all\tover_share_of_reached\tover_0.25\tover_1\texcess_med\texcess_p90\texcess_max\tage_med_ms\tage_p90_ms\n",
    );
    for (k, lag) in LAGS.iter().enumerate() {
        for side in SIDES {
            for group in GROUPS {
                let set = pick(narrow, side, group);
                let met: Vec<&Met> = set.iter().filter_map(|x| x.met.get(k)).collect();
                let count =
                    |f: &dyn Fn(f64) -> bool| met.iter().filter(|m| m.max_d.is_some_and(f)).count();
                let over: Vec<&&Met> = met
                    .iter()
                    .filter(|m| m.max_d.is_some_and(|d| d > OVER))
                    .collect();
                let excess: Vec<f64> = over.iter().filter_map(|m| m.max_d).collect();
                let age: Vec<f64> = over.iter().map(|m| f64_from_i64(m.age_ms)).collect();
                let with = count(&|_| true);
                let reached = count(&|d| d >= -BEFORE);
                let _ = writeln!(
                    s,
                    "{lag}\t{side}\t{group}\t{}\t{with}\t{reached}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                    set.len(),
                    over.len(),
                    share(over.len(), with),
                    share(over.len(), reached),
                    count(&|d| d > 0.25),
                    count(&|d| d > 1.0),
                    num(at_share(excess.clone(), 0.5)),
                    num(at_share(excess.clone(), 0.9)),
                    num(at_share(excess, 1.0)),
                    num(at_share(age.clone(), 0.5)),
                    num(at_share(age, 0.9)),
                );
            }
        }
    }
    s
}

fn beyond_rows(narrow: &[&Seen]) -> String {
    let mut s = String::from(
        "sym\tsd\tt_blow\tbound\tsize_pct\td_extreme_0\tmax_d_0\tover_prints_0\tage_ms_0\td_extreme_90\tmax_d_90\tover_prints_90\tage_ms_90\n",
    );
    for x in narrow {
        let i = &x.item;
        let _ = write!(
            s,
            "{}\t{}\t{}\t{}\t{:.3}",
            i.sym, i.sd, i.t_blow, i.bound, i.size
        );
        for (m, at) in x.met.iter().zip(x.at_e) {
            let d = at.map(|q| beyond_pct(i.e, q, i.bound, i.sd));
            let _ = write!(
                s,
                "\t{}\t{}\t{}\t{}",
                num(d),
                num(m.max_d),
                m.over,
                m.age_ms
            );
        }
        s.push('\n');
    }
    s
}

/// The crowd of H-503 with the wall of the second under the full extreme, both lags, with the placebos.
fn crowd(narrow: &[&Seen]) -> String {
    let blows: Vec<Blow> = narrow
        .iter()
        .map(|x| Blow {
            sym: x.item.sym.clone(),
            sd: x.item.sd,
            t_blow: x.item.t_blow,
            t_e: x.item.t_e,
            e: x.item.e,
            size_pct: x.item.size,
            bound: x.item.bound,
            refs: [
                x.at_e.first().copied().flatten(),
                x.at_e.get(1).copied().flatten(),
                None,
                None,
            ],
        })
        .collect();
    let mut s =
        String::from("lag_ms\tside\tbounds\tcentre\tblows\tnear\tbeside\tratio\tp_blocks\n");
    for (k, lag) in LAGS.iter().enumerate() {
        for side in SIDES {
            for group in ["all", "10", "15"] {
                for centre in CENTRES {
                    let t = test(&blows, side, group, k, centre);
                    let _ = writeln!(
                        s,
                        "{lag}\t{side}\t{group}\t{centre}\t{}\t{}\t{}\t{}\t{}",
                        t.blows,
                        t.near,
                        t.beside,
                        num(t.ratio),
                        num(t.p)
                    );
                }
            }
        }
    }
    s
}

fn levels(lists: &[(&str, &[&Seen])]) -> String {
    let mut s = String::from(
        "list\tlag_ms\tside\tbounds\tlevel_pct\tblows\treached\tthere_at_first_print\twent_1pct_on\tshare_on\tshare_on_of_not_first\n",
    );
    for (name, list) in lists {
        for (k, lag) in LAGS.iter().enumerate() {
            for side in SIDES {
                for group in GROUPS {
                    let set = pick(list, side, group);
                    for (l, level) in LEVELS.iter().enumerate() {
                        let got: Vec<(bool, bool)> = set
                            .iter()
                            .filter_map(|x| x.met.get(k)?.levels.get(l).copied().flatten())
                            .collect();
                        let first = got.iter().filter(|g| g.0).count();
                        let on = got.iter().filter(|g| g.1).count();
                        let later = got.iter().filter(|g| !g.0 && g.1).count();
                        let _ = writeln!(
                            s,
                            "{name}\t{lag}\t{side}\t{group}\t{level}\t{}\t{}\t{first}\t{on}\t{}\t{}",
                            set.len(),
                            got.len(),
                            share(on, got.len()),
                            share(later, got.len() - first)
                        );
                    }
                }
            }
        }
    }
    s
}

fn walk(lists: &[(&str, &[&Seen])]) -> String {
    let mut s = String::from(
        "list\tside\tafter_ms\tblows\tfutures_way_med\tmark_way_med\tindex_way_med\tmark_part_med\tindex_part_med\n",
    );
    for (name, list) in lists {
        // our long side is a fall of the price, our short side a rise
        for (side, label) in [("long", "fall"), ("short", "rise")] {
            let set = pick(list, side, "all");
            for (k, h) in HORIZONS_MS.iter().enumerate() {
                let way = |x: &Seen| {
                    f64::from(x.item.sd) * (x.item.ref_px - x.item.e) / x.item.ref_px * 100.0
                };
                let got: Vec<(f64, f64, f64)> = set
                    .iter()
                    .filter_map(|x| {
                        let (m, i) = x.walk.get(k).copied()?;
                        Some((way(x), m?, i?))
                    })
                    .collect();
                let med = |f: &dyn Fn(&(f64, f64, f64)) -> f64| {
                    num(at_share(got.iter().map(f).collect(), 0.5))
                };
                let _ = writeln!(
                    s,
                    "{name}\t{label}\t{h}\t{}\t{}\t{}\t{}\t{}\t{}",
                    got.len(),
                    med(&|g| g.0),
                    med(&|g| g.1),
                    med(&|g| g.2),
                    med(&|g| g.1 / g.0),
                    med(&|g| g.2 / g.0),
                );
            }
        }
    }
    s
}

/// The last row of each minute against the public minute's close, and the gaps between the rows.
fn gate(a: &WallArgs, coins: &[String]) -> Result<String> {
    let days = gate_days(&a.candles, a.gate_days)?;
    let (mut minutes, mut equal, mut over_1, mut over_10, mut far) = (0, 0, 0, 0, 0.0f64);
    let mut days_seen = 0;
    for (sym, day) in &days {
        let path = a
            .candles
            .join(format!("{sym}-1m-{}.csv", super::bound::date(*day)));
        let text = std::fs::read_to_string(&path)
            .with_context(|| format!("candles {}", path.display()))?;
        let mut candles: HashMap<i64, Candle> = HashMap::new();
        parse_candles(&text, &mut candles);
        let marks = Marks::load(&a.mark, sym)?;
        let before = minutes;
        for m in day * DAY_MS / MIN_MS..(day + 1) * DAY_MS / MIN_MS {
            let Some(c) = candles.get(&m) else { continue };
            let Some(i) = marks.last((m + 1) * MIN_MS - 1) else {
                continue;
            };
            let (Some(&t), Some(&x)) = (marks.t.get(i), marks.mark.get(i)) else {
                continue;
            };
            if t < m * MIN_MS {
                continue;
            }
            let off = (f64_from_i64(x) / 1e8 - c.close).abs() / c.close * 100.0;
            minutes += 1;
            equal += usize::from(off < 1e-6);
            over_1 += usize::from(off > 0.01);
            over_10 += usize::from(off > 0.1);
            far = far.max(off);
        }
        days_seen += usize::from(minutes > before);
    }
    let (mut pairs, mut late, mut longest) = (0usize, 0usize, 0i64);
    for sym in coins {
        for w in Marks::load(&a.mark, sym)?.t.windows(2) {
            let &[x, y] = w else { continue };
            // rows of one hour or of two hours side by side: a wider step is an hour that was not asked for
            if y.div_euclid(3_600_000) - x.div_euclid(3_600_000) <= 1 {
                pairs += 1;
                late += usize::from(y - x > 1_500);
                longest = longest.max(y - x);
            }
        }
    }
    Ok(format!(
        "coin_days\t{days_seen}\nminutes\t{minutes}\nequal_share\t{}\nover_0.01pct\t{over_1}\nover_0.1pct\t{over_10}\nmax_off_pct\t{far:.4}\nrow_pairs\t{pairs}\ngap_over_1.5s\t{late}\ngap_share\t{}\nlongest_gap_ms\t{longest}\n",
        share(equal, minutes),
        num((pairs > 0).then(|| f64_from_usize(late) / f64_from_usize(pairs)))
    ))
}

pub fn run(a: &WallArgs) -> Result<()> {
    let mut left = BTreeMap::new();
    let items = items(a, &mut left)?;
    let mut pairs: Vec<(String, f64)> = items.iter().map(|x| (x.sym.clone(), x.bound)).collect();
    pairs.dedup_by(|x, y| x.0 == y.0);
    let coins: Vec<String> = pairs.iter().map(|x| x.0.clone()).collect();
    let seen = read(a, items)?;
    let all: Vec<&Seen> = seen.iter().collect();
    let narrow: Vec<&Seen> = seen
        .iter()
        .filter(|x| x.item.size >= a.min_size_pct)
        .collect();
    std::fs::create_dir_all(&a.out).context("out dir")?;
    let mut counts = format!("blows\t{}\nnarrow\t{}\n", all.len(), narrow.len());
    for (why, n) in &left {
        let _ = writeln!(counts, "{why}\t{n}");
    }
    for (k, lag) in LAGS.iter().enumerate() {
        let no = |s: &[&Seen]| {
            s.iter()
                .filter(|x| x.met.get(k).is_none_or(|m| m.with_wall == 0))
                .count()
        };
        let _ = writeln!(
            counts,
            "no_wall_lag{lag}\t{}\tnarrow {}",
            no(&all),
            no(&narrow)
        );
    }
    let lists: [(&str, &[&Seen]); 2] = [("narrow", &narrow), ("all", &all)];
    let sum = beyond_sum(&narrow);
    let (touch, hours) = wall_touch::run(&a.mark, &a.root, a.first_day, a.last_day, &pairs)?;
    let _ = writeln!(counts, "coins\t{}\nhours_read\t{hours}", pairs.len());
    for (name, text) in [
        ("counts", counts.clone()),
        ("gate", gate(a, &coins)?),
        ("beyond", beyond_rows(&narrow)),
        ("beyond-sum", sum),
        ("crowd", crowd(&narrow)),
        ("levels", levels(&lists)),
        ("walk", walk(&lists)),
        ("touch", touch),
    ] {
        std::fs::write(a.out.join(format!("wall-{name}.tsv")), text)?;
    }
    print!("{counts}");
    Ok(())
}

#[cfg(test)]
#[path = "wall_tests.rs"]
mod tests;
