//! The tables of H-555: the counts, the word with its four conditions, the rule if the word is yes, the rows without a word, the attack.

use super::super::super::rec::{in_days, is_open};
use super::super::tables::{band_p, beside, bound, cell, fall, Input};
use super::super::{Live, Result1, Row};
use super::stats::{coin_hour, deal, diff, fifths, inside, Diff, Lot};
use super::{inputs, is_held, own_after, values, Val, ONE};
use crate::markevent::fade::trade::entry::Out;
use crate::markevent::fade::trade::{by_price, MAIN, WORD};
use crate::markevent::{n, DAY_MS, FIRST_DAY, HOUR_MS};
use anyhow::Result;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;

/// The blind number of the page: the difference seen at 80 of 100.
const BLIND: f64 = 1.28;
const DEPOSIT: f64 = 500.0;
/// The first row after a held one is looked for this long.
const AFTER: [i64; 2] = [10_000, 60_000];
const DEALS: usize = 1_000;
const SIDES: [(&str, Option<bool>); 3] =
    [("all", None), ("long", Some(true)), ("short", Some(false))];
const MONTHS: [(&str, i64, i64); 4] = [
    ("all", 0, 91),
    ("Oct", 0, 30),
    ("Nov", 31, 60),
    ("Dec", 61, 91),
];

/// The $ of a lot by a choice of price.
type Price = fn(&Val<'_>) -> Option<f64>;

fn ours(v: &Val<'_>) -> Option<f64> {
    Some(v.ours.money())
}

fn theirs(v: &Val<'_>) -> Option<f64> {
    v.theirs
}

fn ours2(v: &Val<'_>) -> Option<f64> {
    Some(v.ours2.money())
}

fn theirs2(v: &Val<'_>) -> Option<f64> {
    v.theirs2
}

fn lots<'a, 'b>(v: impl Iterator<Item = &'a Val<'b>>, price: Price) -> Vec<Lot>
where
    'b: 'a,
{
    v.filter_map(|x| price(x).map(|usd| Lot::new(usd, x.held, &x.row.coin, x.row.s)))
        .collect()
}

fn line_of(d: &Diff) -> String {
    format!(
        "held {} lots {:+.3} $ | others {} lots {:+.3} $ | held less others {:+.3} [{:+.3}; {:+.3}]",
        d.held, d.held_usd, d.other, d.other_usd, d.d, d.lo, d.hi
    )
}

fn count_line(out: &mut String, label: &str, v: &[&Val<'_>]) {
    let held: Vec<&&Val<'_>> = v.iter().filter(|x| x.held).collect();
    let coins: HashSet<&str> = held.iter().map(|x| x.row.coin.as_str()).collect();
    let days: HashSet<(&str, i64)> = held
        .iter()
        .map(|x| (x.row.coin.as_str(), x.row.day()))
        .collect();
    let month = |a: i64, b: i64| {
        held.iter()
            .filter(|x| (a..=b).contains(&(x.row.day() - FIRST_DAY)))
            .count()
    };
    let way: Vec<f64> = v.iter().map(|x| x.f60.unwrap_or(f64::NAN)).collect();
    let q = fifths(&way);
    let fifth = |k: usize| v.iter().zip(&q).filter(|(x, &f)| x.held && f == k).count();
    let stretch = held
        .iter()
        .filter(|x| (22..=23).contains(&(x.row.day() - FIRST_DAY)))
        .count();
    let irys = held.iter().filter(|x| x.row.coin == "IRYSUSDT").count();
    let tape = v.iter().filter(|x| x.spot.is_some()).count();
    let under = v.iter().filter(|x| x.spot.is_some_and(|s| s < 0.8)).count();
    let _ = writeln!(
        out,
        "{label}: lots {} | held {} | coins {} | coin-days {} | Oct / Nov / Dec {} / {} / {} | top / lowest fifth of the 60 s way {} / {} | 23-24.10 {stretch} | IRYSUSDT {irys} | with a spot tape {tape}, spot under 0.8 of the way {under} | 60 s way missing {}",
        v.len(),
        held.len(),
        coins.len(),
        days.len(),
        month(0, 30),
        month(31, 60),
        month(61, 91),
        fifth(4),
        fifth(0),
        v.iter().filter(|x| x.f60.is_none()).count()
    );
}

fn counts(out: &mut String, v: &[Val<'_>]) {
    let _ = writeln!(out, "## 1. Counts (our lots; the page: held 142, 31 coins, 64 coin-days, 111 in October, 62 / 12 in the fifths, 1 054 tape lots, 164 under 0.8)");
    let all: Vec<&Val<'_>> = v.iter().collect();
    let named: Vec<&Val<'_>> = v.iter().filter(|x| x.named).collect();
    count_line(out, "named cell, one deposit (step (g))", &named);
    count_line(
        out,
        "every row of rule 1, each alone (step (f), the word)",
        &all,
    );
    let _ = writeln!(
        out,
        "rows without the verifier's price: {} (1 push), {} (2 pushes)",
        v.iter().filter(|x| x.theirs.is_none()).count(),
        v.iter().filter(|x| x.theirs2.is_none()).count()
    );
}

/// The four conditions of the page: the difference keeps its sign and half its size.
fn conditions(out: &mut String, v: &[Val<'_>], price: Price, whole: f64) -> bool {
    let sticks = inputs::stick_days();
    let keeps = |d: f64| d < 0.0 && whole < 0.0 && d.abs() >= whole.abs() / 2.0;
    let mut all = true;
    let mut put = |label: &str, d: f64, text: String| {
        all &= keeps(d);
        let _ = writeln!(
            out,
            "{label}\t{text}\t{}",
            if keeps(d) { "keeps" } else { "does not keep" }
        );
    };
    let a = diff(&lots(
        v.iter()
            .filter(|x| !(22..=23).contains(&(x.row.day() - FIRST_DAY))),
        price,
    ));
    put("(a) without 23-24.10", a.d, line_of(&a));
    let b = diff(&lots(v.iter().filter(|x| x.row.coin != "IRYSUSDT"), price));
    put("(b) without IRYSUSDT", b.d, line_of(&b));
    let with: Vec<&Val<'_>> = v
        .iter()
        .filter(|x| x.f60.is_some() && price(x).is_some())
        .collect();
    let way: Vec<f64> = with.iter().filter_map(|x| x.f60).collect();
    let (c, _) = inside(&lots(with.iter().copied(), price), &fifths(&way));
    put(
        "(c) inside fifths of the 60 s way",
        c,
        format!("held less others {c:+.3} (fifths weighted by their held lots)"),
    );
    let d = diff(&lots(
        v.iter()
            .filter(|x| !sticks.contains(&(x.row.coin.clone(), x.row.day()))),
        price,
    ));
    put("(d) without the 13 sticks' coin-days", d.d, line_of(&d));
    all
}

fn word(out: &mut String, v: &[Val<'_>]) -> bool {
    let _ = writeln!(out, "\n## 2. The word: held less others, step (f), stop 1 push, O1, $ a lot; band = the wider of coin-days and 3-day blocks; blind: seen at 80 of 100 is {BLIND:.2} $");
    let mut yes = false;
    for (label, price) in [
        ("our price", ours as Price),
        ("the verifier's price", theirs),
    ] {
        let d = diff(&lots(v.iter(), price));
        let below = d.d < 0.0 && d.hi < 0.0;
        let _ = writeln!(
            out,
            "\n### {label}\nwhole\t{}\t{}",
            line_of(&d),
            if below {
                "below 0 with its band"
            } else {
                "not below 0 with its band"
            }
        );
        let all = conditions(out, v, price, d.d);
        let pass = below && all;
        let _ = writeln!(
            out,
            "word by {label}: {}",
            if pass {
                "THE HELD ROW RUNS ON"
            } else {
                "NOT DECIDABLE"
            }
        );
        // the page's word is read on our price; the verifier's stands beside it
        if label == "our price" {
            yes = pass;
        }
    }
    yes
}

/// lots, $ a lot (band), $ in all, % of the deposit, furthest fall, won of 100.
fn row_of(v: &[&Val<'_>], value: &dyn Fn(&Val<'_>) -> Option<Result1>) -> String {
    let got: Vec<(&Val<'_>, Result1)> =
        v.iter().filter_map(|&x| value(x).map(|r| (x, r))).collect();
    if got.is_empty() {
        return "0".to_string();
    }
    let total: f64 = got.iter().map(|x| x.1.money()).sum();
    let mut money: Vec<(i64, f64)> = got.iter().map(|x| (x.1.at, x.1.money())).collect();
    let per: Vec<(f64, i64, i64)> = got
        .iter()
        .map(|(x, r)| {
            (
                r.money(),
                x.row.id * 100_000 + x.row.day(),
                (x.row.day() - FIRST_DAY) / 3,
            )
        })
        .collect();
    let (m, lo, hi, _) = band_p(&per);
    let won = got.iter().filter(|x| x.1.money() > 0.0).count();
    format!(
        "{}\t{m:+.3} [{lo:+.3}; {hi:+.3}]\t{total:+.1}\t{:+.1} %\t{:+.1}\t{:.0}",
        got.len(),
        100.0 * total / DEPOSIT,
        fall(&mut money),
        100.0 * n(won) / n(got.len())
    )
}

const HEAD: &str = "group\tlots\t$ a lot [band]\t$ in all\t% of 500\tfurthest fall $\twon of 100";

fn main_table(out: &mut String, v: &[Val<'_>]) {
    let _ = writeln!(out, "\n## 3. Main table, step (f), our price, each lot alone (the fall is of these lots in the order they left)\n{HEAD}\tverifier's $ a lot");
    for (group, held) in [("held", Some(true)), ("others", Some(false)), ("all", None)] {
        for (side, buy) in SIDES {
            for (month, a, b) in MONTHS {
                let part: Vec<&Val<'_>> = v
                    .iter()
                    .filter(|x| held.is_none_or(|h| x.held == h))
                    .filter(|x| buy.is_none_or(|h| x.row.buy() == h))
                    .filter(|x| (a..=b).contains(&(x.row.day() - FIRST_DAY)))
                    .collect();
                let their: Vec<f64> = part.iter().filter_map(|x| x.theirs).collect();
                let _ = writeln!(
                    out,
                    "{group} {side} {month}\t{}\t{:+.3}",
                    row_of(&part, &|x| Some(x.ours)),
                    their.iter().sum::<f64>() / n(their.len())
                );
            }
        }
    }
}

fn held_less(out: &mut String, label: &str, v: &[&Val<'_>]) {
    let a = diff(&lots(v.iter().copied(), ours));
    let _ = writeln!(out, "{label}\tours: {}", line_of(&a));
}

/// The first later row of the coin, the same way, not held, within `within` ms of each held row.
pub(super) fn after_held<'a, 'b>(v: &'a [Val<'b>], within: i64) -> (usize, Vec<&'a Val<'b>>) {
    let mut by: HashMap<&str, Vec<&Val<'b>>> = HashMap::new();
    for x in v {
        by.entry(x.row.coin.as_str()).or_default().push(x);
    }
    for rows in by.values_mut() {
        rows.sort_by_key(|x| x.row.s);
    }
    let mut found: BTreeMap<(&str, i64), &Val<'b>> = BTreeMap::new();
    let mut with = 0;
    for h in v.iter().filter(|x| x.held) {
        let next = by.get(h.row.coin.as_str()).and_then(|rows| {
            rows.iter().find(|x| {
                !x.held
                    && x.row.s > h.row.s
                    && x.row.s <= h.row.s + within
                    && x.row.buy() == h.row.buy()
            })
        });
        if let Some(&x) = next {
            with += 1;
            found.insert((x.row.coin.as_str(), x.row.s), x);
        }
    }
    (with, found.into_values().collect())
}

fn middle(mut v: Vec<f64>) -> f64 {
    v.retain(|x| x.is_finite());
    v.sort_by(f64::total_cmp);
    v.get(v.len() / 2).copied().unwrap_or(f64::NAN)
}

fn first_after(out: &mut String, i: &Input<'_>, v: &[Val<'_>]) {
    let held = v.iter().filter(|x| x.held).count();
    for within in AFTER {
        let (with, next) = after_held(v, within);
        let _ = writeln!(
            out,
            "\nfirst row after a held one, not held, within {} s: {with} of {held} held rows have one, {} rows\n{HEAD}",
            within / 1_000,
            next.len()
        );
        let _ = writeln!(
            out,
            "of them without a book within 1 s of the arrival (no own price, left out of the next line): {}",
            next.iter()
                .filter(|x| own_after(i, x.row, ONE).is_none())
                .count()
        );
        let _ = writeln!(
            out,
            "own price, stop and limit of the first book after the arrival\t{}",
            row_of(&next, &|x| own_after(i, x.row, ONE))
        );
        let _ = writeln!(
            out,
            "the same rows, the word's price (stop and limit as registered)\t{}",
            row_of(&next, &|x| Some(x.ours))
        );
        let their: Vec<f64> = next.iter().filter_map(|x| x.theirs).collect();
        let _ = writeln!(
            out,
            "the same rows, the verifier's price\t{}\t{:+.3} $ a lot",
            their.len(),
            their.iter().sum::<f64>() / n(their.len())
        );
        let trades: Vec<(f64, f64)> = next
            .iter()
            .filter_map(|x| {
                let t = x
                    .row
                    .at
                    .get(MAIN)?
                    .as_ref()?
                    .moved
                    .first()?
                    .get(ONE)?
                    .as_ref()?;
                Some((t.risk, t.usd))
            })
            .collect();
        let _ = writeln!(
            out,
            "their median: entry to stop {:.2} %, limit {:.2} % from the entry, size {:.0} $",
            middle(trades.iter().map(|x| x.0).collect()),
            middle(
                trades
                    .iter()
                    .map(|x| super::super::entry::one_risk(x.0))
                    .collect()
            ),
            middle(trades.iter().map(|x| x.1).collect())
        );
    }
}

fn spot_rows(out: &mut String, v: &[Val<'_>]) {
    let _ = writeln!(
        out,
        "\nthe spot's own part (tapes), rows with a tape; step (f), our price\n{HEAD}"
    );
    for (label, under) in [
        ("spot under 0.8 of the way", true),
        ("spot 0.8 and over", false),
    ] {
        for (days, without) in [("all days", false), ("without 23-24.10", true)] {
            let part: Vec<&Val<'_>> = v
                .iter()
                .filter(|x| x.spot.is_some_and(|s| (s < 0.8) == under))
                .filter(|x| !(without && (22..=23).contains(&(x.row.day() - FIRST_DAY))))
                .collect();
            let _ = writeln!(out, "{label}, {days}\t{}", row_of(&part, &|x| Some(x.ours)));
        }
    }
}

fn index_thirds(out: &mut String, v: &[Val<'_>]) {
    let mut with: Vec<&Val<'_>> = v
        .iter()
        .filter(|x| x.irow.is_some_and(f64::is_finite))
        .collect();
    with.sort_by(|a, b| a.irow.unwrap_or(0.0).total_cmp(&b.irow.unwrap_or(0.0)));
    let _ = writeln!(
        out,
        "\nthe index's step in the row, thirds; step (f), our price\n{HEAD}\theld rows"
    );
    let size = with.len().div_ceil(3).max(1);
    for part in with.chunks(size) {
        let (lo, hi) = (
            part.first().and_then(|x| x.irow),
            part.last().and_then(|x| x.irow),
        );
        let _ = writeln!(
            out,
            "index {:+.2} .. {:+.2} %\t{}\t{}",
            lo.unwrap_or(f64::NAN),
            hi.unwrap_or(f64::NAN),
            row_of(part, &|x| Some(x.ours)),
            part.iter().filter(|x| x.held).count()
        );
    }
}

/// Held less others over every contract: the coarse step's rows from the stored books only, our price.
fn every_contract(out: &mut String, i: &Input<'_>, v: &[Val<'_>]) {
    let coarse: Vec<Lot> = i
        .rows
        .iter()
        .filter(|r| !r.quiet && !r.fine)
        .filter_map(|r| {
            cell(i, r, MAIN, ONE, Out::O1, None)
                .map(|x| Lot::new(x.money(), is_held(r.step), &r.coin, r.s))
        })
        .collect();
    let _ = writeln!(
        out,
        "\ncoarse step alone (stored books)\tours: {}",
        line_of(&diff(&coarse))
    );
    let mut all = lots(v.iter(), ours);
    all.extend(coarse);
    let _ = writeln!(out, "every contract\tours: {}", line_of(&diff(&all)));
}

fn beside_rows(out: &mut String, i: &Input<'_>, v: &[Val<'_>]) {
    let _ = writeln!(out, "\n## 4. Rows without a word");
    spot_rows(out, v);
    first_after(out, i, v);
    index_thirds(out, v);
    for (label, price) in [("ours", ours2 as Price), ("verifier's", theirs2)] {
        let _ = writeln!(
            out,
            "\nstop 2 pushes, O1, {label}\t{}",
            line_of(&diff(&lots(v.iter(), price)))
        );
    }
    every_contract(out, i, v);
    let live: Vec<&Val<'_>> = v.iter().filter(|x| x.row.open || x.row.later).collect();
    let _ = writeln!(
        out,
        "\nrows of the live strategy (a live lot of this coin and side open at our send or coming within 10 s): {} rows, held {}",
        live.len(),
        live.iter().filter(|x| x.held).count()
    );
    held_less(out, "among them", &live);
    let named: Vec<&Val<'_>> = v.iter().filter(|x| x.named).collect();
    held_less(out, "the named lots of one deposit (step (g))", &named);
}

fn range(out: &mut String, label: &str, v: &[Val<'_>], key: &dyn Fn(&Val<'_>) -> (String, i64)) {
    let keys: HashSet<(String, i64)> = v.iter().filter(|x| x.held).map(key).collect();
    let mut got: Vec<(f64, (String, i64))> = keys
        .into_iter()
        .map(|k| (plain(v.iter().filter(|x| key(x) != k)).0, k))
        .collect();
    got.sort_by(|a, b| a.0.total_cmp(&b.0));
    if let (Some(a), Some(b)) = (got.first(), got.last()) {
        let _ = writeln!(out, "without one {label}: held less others from {:+.3} (without {:?}) to {:+.3} (without {:?}), {} tried", a.0, a.1, b.0, b.1, got.len());
    }
}

/// Held less others of our price without a band: `(difference, held lots)`.
fn plain<'a, 'b: 'a>(v: impl Iterator<Item = &'a Val<'b>>) -> (f64, usize) {
    let (mut h, mut o) = ((0.0, 0usize), (0.0, 0usize));
    for x in v {
        let e = if x.held { &mut h } else { &mut o };
        e.0 += x.ours.money();
        e.1 += 1;
    }
    (h.0 / n(h.1) - o.0 / n(o.1), h.1)
}

fn attack(out: &mut String, v: &[Val<'_>]) {
    let _ = writeln!(out, "\n## 6. Attack (our price)");
    let with: Vec<&Val<'_>> = v.iter().filter(|x| x.f60.is_some()).collect();
    let way: Vec<f64> = with.iter().filter_map(|x| x.f60).collect();
    let q = fifths(&way);
    let (_, each) = inside(&lots(with.iter().copied(), ours), &q);
    for (k, d) in each.iter().enumerate() {
        let part: Vec<f64> = way
            .iter()
            .zip(&q)
            .filter(|x| *x.1 == k)
            .map(|x| *x.0)
            .collect();
        let lo = part.iter().copied().fold(f64::INFINITY, f64::min);
        let hi = part.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let _ = writeln!(
            out,
            "fifth {} of the 60 s way ({lo:+.1} .. {hi:+.1} %)\t{}",
            k + 1,
            line_of(d)
        );
    }
    let all: Vec<f64> = v.iter().map(|x| x.ours.money()).collect();
    let _ = writeln!(
        out,
        "every lot: {:+.3} $ a lot",
        all.iter().sum::<f64>() / n(all.len())
    );
    let night: Vec<&Val<'_>> = v
        .iter()
        .filter(|x| (22..=23).contains(&(x.row.day() - FIRST_DAY)))
        .collect();
    held_less(out, "inside 23-24.10 alone", &night);
    range(out, "coin", v, &|x| (x.row.coin.clone(), 0));
    range(out, "coin-day", v, &|x| (x.row.coin.clone(), x.row.day()));
    range(out, "3-day block", v, &|x| {
        (String::new(), (x.row.day() - FIRST_DAY) / 3)
    });
    let halves = v
        .iter()
        .filter(|x| x.held)
        .map(|x| (x.row.coin.clone(), x.row.s.div_euclid(12 * HOUR_MS)));
    let _ = writeln!(
        out,
        "held rows sit in {} coin-half-days",
        halves.collect::<HashSet<_>>().len()
    );
}

/// $ and fall of one deposit over the rows kept (step (g)).
fn walk(rows: &[&Row], value: &HashMap<(&str, i64), Result1>) -> (usize, f64, f64) {
    let (got, _) = bound(rows, false, |r| value.get(&(r.coin.as_str(), r.s)).copied());
    let mut money: Vec<(i64, f64)> = got.iter().map(|x| (x.1.at, x.1.money())).collect();
    let total = money.iter().map(|x| x.1).sum();
    (got.len(), total, fall(&mut money))
}

/// The wave at half the size beside the live strategy: `($, fall, live $ alone, live fall alone)`, the grids a quarter each.
fn half_beside(i: &Input<'_>, rows: &[&Row]) -> (f64, f64, f64, f64) {
    let grids = n(i.live.len());
    let open = |l: &&Live| {
        let d = l.t_in.div_euclid(DAY_MS);
        in_days(d) && is_open(d)
    };
    let (mut both, mut alone) = (Vec::new(), Vec::new());
    for grid in i.live {
        let w = beside(rows, grid, MAIN, |r, c| cell(i, r, MAIN, ONE, Out::O1, c));
        both.extend(w.lots.iter().map(|x| (x.1.at, x.1.money() / 2.0 / grids)));
        for l in grid.iter().filter(open) {
            both.push((l.t_in, l.usd / grids));
            alone.push((l.t_in, l.usd / grids));
        }
    }
    let sum = |v: &[(i64, f64)]| v.iter().map(|x| x.1).sum::<f64>();
    let (a, b) = (sum(&both), sum(&alone));
    (a, fall(&mut both), b, fall(&mut alone))
}

fn rule(out: &mut String, i: &Input<'_>, v: &[Val<'_>]) {
    let _ = writeln!(
        out,
        "\n## 5. The rule: rows held at 3 % are skipped; one deposit walked anew (our price)"
    );
    let all: Vec<&Row> = v.iter().map(|x| x.row).collect();
    let kept: Vec<&Row> = v.iter().filter(|x| !x.held).map(|x| x.row).collect();
    let value: HashMap<(&str, i64), Result1> = v
        .iter()
        .map(|x| ((x.row.coin.as_str(), x.row.s), x.ours))
        .collect();
    for (label, rows) in [("every row", &all), ("held skipped", &kept)] {
        let (lots, usd, f) = walk(rows, &value);
        let (a, af, b, bf) = half_beside(i, rows);
        let _ = writeln!(out, "{label}\tlots {lots}\t$ {usd:+.1}\tfall {f:+.1}\tbeside live at half {a:+.1}, fall {af:+.1}; live alone {b:+.1}, fall {bf:+.1}; $ at live's fall {:+.1}", a * bf / af);
    }
    random(out, &all, &value, all.len() - kept.len());
}

/// As many rows taken out at random by whole coin-hours, many times.
fn random(out: &mut String, all: &[&Row], value: &HashMap<(&str, i64), Result1>, target: usize) {
    let mut groups: BTreeMap<(String, i64), Vec<&Row>> = BTreeMap::new();
    for &r in all {
        groups.entry(coin_hour(&r.coin, r.s)).or_default().push(r);
    }
    let groups: Vec<Vec<&Row>> = groups.into_values().collect();
    let sizes: Vec<usize> = groups.iter().map(Vec::len).collect();
    let mut rng = super::super::tables::Rng(1);
    let (mut usd, mut falls) = (Vec::new(), Vec::new());
    for _ in 0..DEALS {
        let out_of = deal(&sizes, target, &mut rng);
        let rows: Vec<&Row> = groups
            .iter()
            .zip(&out_of)
            .filter(|x| !x.1)
            .flat_map(|x| x.0.iter().copied())
            .collect();
        let (_, total, f) = walk(&rows, value);
        usd.push(total);
        falls.push(f);
    }
    usd.sort_by(f64::total_cmp);
    falls.sort_by(f64::total_cmp);
    let at = |v: &[f64], p: usize| v.get(v.len() * p / 100).copied().unwrap_or(f64::NAN);
    let _ = writeln!(
        out,
        "{target} rows out at random by whole coin-hours, {DEALS} deals: $ middle 90 of 100 {:+.1} .. {:+.1}, fall middle 90 of 100 {:+.1} .. {:+.1}",
        at(&usd, 5),
        at(&usd, 95),
        at(&falls, 5),
        at(&falls, 95)
    );
}

/// Every row's values, for the check by hand and a verifier.
fn dump(i: &Input<'_>, v: &[Val<'_>]) -> String {
    let mut out = String::from("coin\ts\tside\tstep\theld\tnamed\tours\tours2\ttheirs\ttheirs2\tat\tentry\texit\thow\tf60\tspot\town_after\n");
    for x in v {
        let own = own_after(i, x.row, ONE).map_or(f64::NAN, |r| r.money());
        let t = x
            .row
            .at
            .get(MAIN)
            .and_then(Option::as_ref)
            .and_then(|w| w.book[1].get(ONE)?.as_ref());
        let again = t.and_then(|t| by_price(i.books, x.row, t, Out::O1, None, WORD));
        let _ = writeln!(
            out,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:?}\t{}\t{}\t{own}",
            x.row.coin,
            x.row.s,
            if x.row.buy() { "buy" } else { "sell" },
            x.row.step,
            u8::from(x.held),
            u8::from(x.named),
            x.ours.money(),
            x.ours2.money(),
            x.theirs.unwrap_or(f64::NAN),
            x.theirs2.unwrap_or(f64::NAN),
            x.ours.at,
            again.map_or(f64::NAN, |r| r.entry),
            again.map_or(f64::NAN, |r| r.exit),
            x.ours.how,
            x.f60.unwrap_or(f64::NAN),
            x.spot.unwrap_or(f64::NAN),
        );
    }
    out
}

pub fn all(i: &Input<'_>, paths: &inputs::Paths) -> Result<String> {
    let x = inputs::read(paths)?;
    let v = values(i, &x)?;
    let mut out = format!(
        "# H-555 (page {}), open half only: not at a row held at 3 %\nfine step rows of rule 1 with every price {} | book hours fetched into memory {} | lacking at the vendor {}\n",
        i.a.ps.as_deref().unwrap_or("?"),
        v.len(),
        i.books.fetched.len(),
        i.books.lacking.len()
    );
    counts(&mut out, &v);
    let yes = word(&mut out, &v);
    main_table(&mut out, &v);
    beside_rows(&mut out, i, &v);
    if yes {
        rule(&mut out, i, &v);
    } else {
        let _ = writeln!(out, "\n## 5. The rule\nnot run: the word is not yes");
    }
    attack(&mut out, &v);
    std::fs::write(i.a.fade.out.join("rows.tsv"), dump(i, &v))?;
    Ok(out)
}
