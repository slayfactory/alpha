//! The one pass that reads results: the total back first, then the marked deposit, the crowd's lot, the cap and the attacks.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::PathBuf;

use alpha::wickentry::tape::ROOT;
use alpha::wickwalk::num::f64_from_usize;
use anyhow::{ensure, Result};

use super::blind::{bucket, open_at_fill, BUCKETS};
use super::mark::{self, Marks};
use super::rules::{self, Book, Chains, Grid, Rule, Set, DAYS, DEC4, NOV1};
use super::walk::{self, replay, walk, when, Ev, Low, Size, Walk, MMR, PLAIN};
use super::Args;
use crate::exit_ahead::orders::{DEPOSIT, MAKER, TAKER};
use crate::tipquotes::stats::{finite_sorted, quantile, Draws};

/// The sum of live's lots on the fine step, a grid, without 1 - 10 November, as the pages before have it.
const STORED_69: f64 = 857.3;
const DRAWS: usize = 2_000;
const BLOCK: usize = 7;
const RULES: [Rule; 9] = [
    Rule::Live,
    Rule::Side(3),
    Rule::Side(1),
    Rule::Side(2),
    Rule::Side(5),
    Rule::Side(10),
    Rule::Split,
    Rule::Both(3),
    Rule::Both(5),
];

fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / f64_from_usize(v.len().max(1))
}

fn total_back(book: &Book, s: &mut String) -> Result<()> {
    let sums = |skip: bool| -> Vec<f64> {
        book.grids
            .iter()
            .map(|g| {
                g.lots
                    .iter()
                    .filter(|l| l.fine && !(skip && (NOV1..NOV1 + 10).contains(&l.day())))
                    .map(|l| l.live)
                    .sum()
            })
            .collect()
    };
    let (all, sixty_nine) = (sums(false), sums(true));
    let _ = writeln!(s, "Stored lots back, fine step, $ a grid: 69 days {:.1} (pages before: {STORED_69}), 79 days {:.1}; by grid (79) {}.\n", mean(&sixty_nine), mean(&all), all.iter().map(|x| format!("{x:.1}")).collect::<Vec<_>>().join(" / "));
    ensure!(
        (mean(&sixty_nine) - STORED_69).abs() < 0.5,
        "the stored total does not come back: {:.2} on the 69 days (79: {:.2})",
        mean(&sixty_nine),
        mean(&all)
    );
    Ok(())
}

struct Run<'a> {
    book: &'a Book,
    ev: Vec<Vec<Ev>>,
}

impl Run<'_> {
    fn shares(&self, set: Set, rule: Rule, deposit: bool) -> Vec<Vec<f64>> {
        self.book
            .grids
            .iter()
            .map(|g| rules::take(g, set, rule, deposit))
            .collect()
    }
    fn walks(&self, shares: &[Vec<f64>], size: Size) -> Vec<Walk> {
        self.book
            .grids
            .iter()
            .zip(&self.ev)
            .zip(shares)
            .map(|((g, ev), sh)| walk(g, ev, sh, size))
            .collect()
    }
}

/// The lots open at `t` under the shares, named.
fn open_at(g: &Grid, share: &[f64], t: i64) -> String {
    let open: Vec<_> = g
        .lots
        .iter()
        .zip(share)
        .filter(|(l, s)| **s > 0.0 && l.t_in <= t && t <= l.t_out)
        .map(|(l, _)| l)
        .collect();
    let long = open.iter().filter(|l| l.long()).count();
    let names: Vec<String> = open
        .iter()
        .take(10)
        .map(|l| {
            format!(
                "{}{}",
                l.coin.trim_end_matches("USDT"),
                if l.long() { "+" } else { "-" }
            )
        })
        .collect();
    let more = open.len().saturating_sub(10);
    let tail = if more > 0 {
        format!(" +{more}")
    } else {
        String::new()
    };
    format!(
        "{long} long / {} short: {}{tail}",
        open.len() - long,
        names.join(" ")
    )
}

fn pct(v: f64) -> f64 {
    100.0 * v / DEPOSIT
}

fn money(l: Low) -> String {
    format!("{:.1} $ ({:.1} %)", l.v, pct(l.v))
}

fn over(w: &[Walk], f: fn(&Walk) -> f64) -> (f64, f64) {
    let v: Vec<f64> = w.iter().map(f).collect();
    (mean(&v), v.iter().copied().fold(f64::MIN, f64::max))
}

fn note(set: Set, deposit: bool) -> &'static str {
    match (set, deposit) {
        (Set::Fine, _) => "",
        (Set::All, true) => ", one 500 $ deposit (a fill on top of 500 $ standing not taken)",
        (Set::All, false) => ", no 500 $ rule",
    }
}

/// Step 2: the deposit marked every moment, live's lots.
fn mark_tables(s: &mut String, run: &Run, set: Set, deposit: bool) {
    let shares = run.shares(set, Rule::Live, deposit);
    let w = run.walks(&shares, PLAIN);
    let _ = writeln!(s, "#### {}{}\n", set.name(), note(set, deposit));
    let _ = writeln!(s, "| grid | lots | income $ | fall by closed trades | fall marked, open profit in the high | marked under the highest closed balance | fall marked, worst order inside a ms | from peak to trough marked, % of the peak | trough | open at the trough |");
    let _ = writeln!(s, "|---|---|---|---|---|---|---|---|---|---|");
    for ((gr, g), (w, sh)) in rules::GRIDS
        .iter()
        .zip(&run.book.grids)
        .zip(w.iter().zip(&shares))
    {
        let _ = writeln!(
            s,
            "| {gr} | {} | {:.1} | {} at {} | {} | {} at {} | {:.1} $ | {:.1} % | {} | {} |",
            w.lots,
            w.income,
            money(w.cfall),
            when(w.cfall.t),
            money(w.fall),
            money(w.fall_booked),
            when(w.fall_booked.t),
            w.fall_worst_order.v,
            100.0 * w.fall_rel.v,
            when(w.fall.t),
            open_at(g, sh, w.fall.t),
        );
    }
    let (inc, _) = over(&w, |w| w.income);
    let (c, cx) = over(&w, |w| w.cfall.v);
    let (m, mx) = over(&w, |w| w.fall.v);
    let (booked, booked_worst) = over(&w, |w| w.fall_booked.v);
    let _ = writeln!(s, "\nMean of the grids (worst): income {inc:.1} $ ({:.1} %); fall by closed trades {c:.1} $ = {:.1} % ({cx:.1}); marked {m:.1} $ = {:.1} % ({mx:.1}); marked under the closed high {booked:.1} $ = {:.1} % ({booked_worst:.1}).\n", pct(inc), pct(c), pct(m), pct(booked));
    let _ = writeln!(s, "| grid | worst minute | worst day, end under start | deepest inside a day | one lot's worst open loss | all open together at worst |");
    let _ = writeln!(s, "|---|---|---|---|---|---|");
    for ((gr, g), (w, sh)) in rules::GRIDS
        .iter()
        .zip(&run.book.grids)
        .zip(w.iter().zip(&shares))
    {
        let lot = g.lots.get(w.mae_lot);
        let one = lot.map_or(String::new(), |l| {
            let risk = l.usd * (l.stop + MAKER + TAKER);
            format!(
                "{:.1} $ ({:.1} R) {} {} {}",
                w.mae,
                w.mae / risk,
                l.coin,
                if l.long() { "long" } else { "short" },
                when(l.t_in)
            )
        });
        let _ = writeln!(
            s,
            "| {gr} | {} at {}; {} | {} on {} | {} on {} | {one} | -{:.1} $ at {}; {} |",
            money(w.minute),
            when(w.minute.t),
            open_at(g, sh, w.minute.t),
            money(w.day),
            when(w.day.t).split(' ').next().unwrap_or(""),
            money(w.day_low),
            when(w.day_low.t).split(' ').next().unwrap_or(""),
            w.open_low.v,
            when(w.open_low.t),
            open_at(g, sh, w.open_low.t),
        );
    }
    let _ = writeln!(s, "\nSize and margin (cross margin; liquidation when the deposit is at or under the maintenance margin and the closing fee; margin taken {} % and {} % of the notional at the mark, worst order inside a ms). At 2x each lot and the 500 $ standing rule are doubled.\n", 100.0 * MMR[0], 100.0 * MMR[1]);
    let _ = writeln!(s, "| size | income $ (mean) | fall marked $ (% of 500), mean of grids | marked under the closed high $ (% of 500) | fall marked, % of the peak: mean (worst) | by closed trades, % of the peak | most notional $ | lowest deposit $ | least left over the margin, 2.5 % / 5 % | the same had the run started at its worst moment | liquidation |");
    let _ = writeln!(s, "|---|---|---|---|---|---|---|---|---|---|---|");
    for (name, lev, reinvest) in [
        ("1x", 1.0, false),
        ("2x", 2.0, false),
        ("1x reinvested", 1.0, true),
        ("2x reinvested", 2.0, true),
    ] {
        let w = run.walks(&shares, Size { lev, reinvest });
        let (inc, _) = over(&w, |w| w.income);
        let (m, mx) = over(&w, |w| w.fall_rel.v);
        let (c, cx) = over(&w, |w| w.cfall_rel.v);
        let notional = w.iter().map(|w| w.notional).fold(0.0, f64::max);
        let lowest = w.iter().map(|w| w.lowest).fold(f64::MAX, f64::min);
        let cushion = |k: usize| {
            w.iter()
                .filter_map(|w| w.cushion.get(k))
                .copied()
                .fold(f64::MAX, f64::min)
        };
        let start = |k: usize| {
            w.iter()
                .filter_map(|w| w.cushion_start.get(k))
                .copied()
                .fold(f64::MAX, f64::min)
        };
        let dollars = |f: f64| format!("{f:.1} ({:.1} %)", pct(f));
        let (fall, booked, worst) = if reinvest {
            ("-".to_string(), "-".to_string(), "-".to_string())
        } else {
            (
                dollars(over(&w, |w| w.fall.v).0),
                dollars(over(&w, |w| w.fall_booked.v).0),
                format!("{:.0} / {:.0}", start(0), start(1)),
            )
        };
        let gone = |k: usize| cushion(k) <= 0.0 || (!reinvest && start(k) <= 0.0);
        let dead = if gone(0) {
            "yes"
        } else if gone(1) {
            "yes at 5 %"
        } else {
            "no"
        };
        let _ = writeln!(s, "| {name} | {inc:.0} | {fall} | {booked} | {:.1} ({:.1}) | {:.1} ({:.1}) | {notional:.0} | {lowest:.0} | {:.0} / {:.0} | {worst} | {dead} |", 100.0 * m, 100.0 * mx, 100.0 * c, 100.0 * cx, cushion(0), cushion(1));
    }
    s.push('\n');
}

/// (by, side, bucket) -> chain -> (R summed, $ summed, lots)
type Groups = BTreeMap<(usize, usize, usize), BTreeMap<usize, (f64, f64, f64)>>;

/// Whether a lot is struck out: (grid, fill time, day).
type Cut<'a> = &'a dyn Fn(usize, i64, i64) -> bool;

/// Step 3: R a lot by the crowd at its fill and at its send, bands over chains.
fn crowd_tables(s: &mut String, run: &Run, set: Set, deposit: bool) {
    let chains = Chains::new(run.book, set);
    let shares = run.shares(set, Rule::Live, deposit);
    let mut t = Groups::new();
    for (g, sh) in run.book.grids.iter().zip(&shares) {
        for (i, l) in g.lots.iter().enumerate() {
            if sh.get(i).is_none_or(|x| *x <= 0.0) {
                continue;
            }
            let c = chains.of(l.t_in);
            let keys = [
                bucket(open_at_fill(g, set, sh, i)),
                bucket(rules::resting(g, set, l)),
            ];
            for (by, b) in keys.into_iter().enumerate() {
                for side in [usize::from(!l.long()), 2] {
                    let e = t.entry((by, side, b)).or_default().entry(c).or_default();
                    e.0 += l.r();
                    e.1 += l.live;
                    e.2 += 1.0;
                }
            }
        }
    }
    let mut draws = Draws::new();
    let picks: Vec<Vec<usize>> = (0..DRAWS)
        .map(|_| {
            (0..chains.len())
                .map(|_| draws.below(chains.len()))
                .collect()
        })
        .collect();
    let dense = |m: &BTreeMap<usize, (f64, f64, f64)>| {
        let mut v = vec![(0.0, 0.0); chains.len()];
        for (&c, &(r, _, n)) in m {
            if let Some(x) = v.get_mut(c) {
                *x = (r, n);
            }
        }
        v
    };
    let ratio = |v: &[(f64, f64)], p: &[usize]| {
        let (r, n) = p
            .iter()
            .filter_map(|&c| v.get(c))
            .fold((0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1));
        r / n
    };
    let band = |v: Vec<f64>| {
        let v = finite_sorted(v.into_iter());
        format!(
            "[{:+.2} .. {:+.2}]",
            quantile(&v, 0.025),
            quantile(&v, 0.975)
        )
    };
    let _ = writeln!(s, "#### {}{}\n", set.name(), note(set, deposit));
    let _ = writeln!(s, "| by | side | group | lots a grid | chains | R a lot | 95 % | less the group 0 | $ a grid |");
    let _ = writeln!(s, "|---|---|---|---|---|---|---|---|---|");
    for (by, by_name) in [
        "open lots of its side at the fill",
        "resting orders of its side at the send",
    ]
    .into_iter()
    .enumerate()
    {
        for (side, side_name) in ["long", "short", "all"].into_iter().enumerate() {
            let zero = t.get(&(by, side, 0)).map(dense);
            for (b, name) in BUCKETS.into_iter().enumerate() {
                let Some(m) = t.get(&(by, side, b)) else {
                    continue;
                };
                let (r, usd, n) = m
                    .values()
                    .fold((0.0, 0.0, 0.0), |a, x| (a.0 + x.0, a.1 + x.1, a.2 + x.2));
                let v = dense(m);
                let own = band(picks.iter().map(|p| ratio(&v, p)).collect());
                let diff = match &zero {
                    Some(z) if b > 0 => {
                        let z0: (f64, f64) =
                            z.iter().fold((0.0, 0.0), |a, x| (a.0 + x.0, a.1 + x.1));
                        format!(
                            "{:+.2} {}",
                            r / n - z0.0 / z0.1,
                            band(picks.iter().map(|p| ratio(&v, p) - ratio(z, p)).collect())
                        )
                    }
                    _ => "-".into(),
                };
                let _ = writeln!(s, "| {by_name} | {side_name} | {name} | {:.0} | {} | {:+.2} | {own} | {diff} | {:+.0} |", n / 4.0, m.len(), r / n, usd / 4.0);
            }
        }
    }
    s.push('\n');
}

/// Day blocks of 7 days, the same draws for every rule.
fn blocks() -> Vec<Vec<usize>> {
    let mut draws = Draws::new();
    (0..DRAWS)
        .map(|_| {
            let mut days = Vec::with_capacity(DAYS + BLOCK);
            while days.len() < DAYS {
                let start = draws.below(DAYS);
                days.extend((0..BLOCK).map(|k| (start + k) % DAYS));
            }
            days.truncate(DAYS);
            days
        })
        .collect()
}

/// Income over the marked fall, both means of the four grids, per draw.
fn ratios(w: &[Walk], picks: &[Vec<usize>]) -> Vec<f64> {
    picks
        .iter()
        .map(|p| {
            let (mut i, mut f) = (0.0, 0.0);
            for g in w {
                let (a, b) = replay(&g.days, p);
                i += a;
                f += b;
            }
            i / f
        })
        .collect()
}

fn ratio_of(w: &[Walk]) -> f64 {
    over(w, |w| w.income).0 / over(w, |w| w.fall.v).0
}

/// Step 4: the caps beside live, one set.
fn cap_table(s: &mut String, run: &Run, set: Set, deposit: bool) {
    let picks = blocks();
    let walked = |rule| run.walks(&run.shares(set, rule, deposit), PLAIN);
    let live = walked(Rule::Live);
    let base = ratios(&live, &picks);
    let (li, lf) = (over(&live, |w| w.income).0, over(&live, |w| w.fall.v).0);
    let _ = writeln!(s, "#### {}{}\n", set.name(), note(set, deposit));
    let _ = writeln!(s, "| rule | lots a grid | income $: mean (worst grid) | marked fall $: mean (worst) | fall %, mean | fall by closed trades $ | income over fall | less live's, 95 % (day blocks) | live cut to this income: fall $ | live cut to this fall: income $ |");
    let _ = writeln!(s, "|---|---|---|---|---|---|---|---|---|---|");
    for rule in RULES {
        let w = walked(rule);
        let lots = over(&w, |w| f64_from_usize(w.lots)).0;
        let income = over(&w, |w| w.income).0;
        let low = w.iter().map(|w| w.income).fold(f64::MAX, f64::min);
        let (fall, worst) = over(&w, |w| w.fall.v);
        let closed = over(&w, |w| w.cfall.v).0;
        let diff = finite_sorted(ratios(&w, &picks).iter().zip(&base).map(|(a, b)| a - b));
        let (lo, hi) = (quantile(&diff, 0.025), quantile(&diff, 0.975));
        let word = match (rule, set) {
            (Rule::Side(3), Set::Fine) if lo > 0.0 => " **better**",
            (Rule::Side(3), Set::Fine) if hi < 0.0 => " **worse**",
            (Rule::Side(3), Set::Fine) => " **not told**",
            _ => "",
        };
        let cells = if rule == Rule::Live {
            "- | - | -".to_string()
        } else {
            format!(
                "{:+.2} [{lo:+.2} .. {hi:+.2}]{word} | {:.1} | {:.0}",
                ratio_of(&w) - ratio_of(&live),
                lf * income / li,
                li * fall / lf
            )
        };
        let _ = writeln!(s, "| {} | {lots:.0} | {income:.0} ({low:.0}) | {fall:.1} ({worst:.1}) | {:.1} | {closed:.1} | {:.2} | {cells} |", rule.name(), pct(fall), ratio_of(&w));
    }
    s.push('\n');
    let _ = writeln!(s, "Cap 3 a side by grid: | grid | income live / cap | marked fall live / cap $ | ratio live / cap |");
    let cap = walked(Rule::Side(3));
    for ((gr, a), b) in rules::GRIDS.iter().zip(&live).zip(&cap) {
        let _ = writeln!(
            s,
            "- grid {gr}: {:.0} / {:.0} $; {:.1} / {:.1} $; {:.2} / {:.2}",
            a.income,
            b.income,
            a.fall.v,
            b.fall.v,
            a.income / a.fall.v,
            b.income / b.fall.v
        );
    }
    s.push('\n');
}

/// Step 5: live and the named cap with lots struck out after the taking.
fn attacks(s: &mut String, run: &Run, set: Set, deposit: bool) {
    let chains = Chains::new(run.book, set);
    let live = run.shares(set, Rule::Live, deposit);
    let cap = run.shares(set, Rule::Side(3), deposit);
    let base = run.walks(&live, PLAIN);
    // per grid the chains of the lots open at live's trough
    let worst: Vec<BTreeSet<usize>> = run
        .book
        .grids
        .iter()
        .zip(&live)
        .zip(&base)
        .map(|((g, sh), w)| {
            g.lots
                .iter()
                .zip(sh)
                .filter(|(l, x)| **x > 0.0 && l.t_in <= w.fall.t && w.fall.t <= l.t_out)
                .map(|(l, _)| chains.of(l.t_in))
                .collect()
        })
        .collect();
    let strike = |shares: &[Vec<f64>], out: &dyn Fn(usize, i64, i64) -> bool| -> Vec<Vec<f64>> {
        shares
            .iter()
            .zip(&run.book.grids)
            .enumerate()
            .map(|(k, (sh, g))| {
                sh.iter()
                    .zip(&g.lots)
                    .map(|(x, l)| if out(k, l.t_in, l.day()) { 0.0 } else { *x })
                    .collect()
            })
            .collect()
    };
    let in_worst =
        |k: usize, t: i64, _: i64| worst.get(k).is_some_and(|c| c.contains(&chains.of(t)));
    let fourth = |_: usize, _: i64, d: i64| d == DEC4;
    let nothing = |_: usize, _: i64, _: i64| false;
    let _ = writeln!(s, "#### {}{}\n", set.name(), note(set, deposit));
    let _ = writeln!(
        s,
        "| cut | income live / cap $ | marked fall live / cap $ | income over fall live / cap |"
    );
    let _ = writeln!(s, "|---|---|---|---|");
    let cuts: [(&str, Cut); 3] = [
        ("nothing", &nothing),
        ("without each grid's worst window", &in_worst),
        ("without 4 December", &fourth),
    ];
    for (name, out) in cuts {
        let a = run.walks(&strike(&live, out), PLAIN);
        let b = run.walks(&strike(&cap, out), PLAIN);
        let _ = writeln!(
            s,
            "| {name} | {:.0} / {:.0} | {:.1} / {:.1} | {:.2} / {:.2} |",
            over(&a, |w| w.income).0,
            over(&b, |w| w.income).0,
            over(&a, |w| w.fall.v).0,
            over(&b, |w| w.fall.v).0,
            ratio_of(&a),
            ratio_of(&b)
        );
    }
    let b = run.walks(&cap, PLAIN);
    let _ = writeln!(
        s,
        "| worst order of prints inside a ms | - | {:.1} / {:.1} | {:.2} / {:.2} |",
        over(&base, |w| w.fall_worst_order.v).0,
        over(&b, |w| w.fall_worst_order.v).0,
        over(&base, |w| w.income).0 / over(&base, |w| w.fall_worst_order.v).0,
        over(&b, |w| w.income).0 / over(&b, |w| w.fall_worst_order.v).0
    );
    let spans: Vec<String> = worst
        .iter()
        .zip(rules::GRIDS)
        .map(|(c, gr)| {
            let v: Vec<String> = c
                .iter()
                .map(|&i| format!("{} - {}", when(chains.span(i).0), when(chains.span(i).1)))
                .collect();
            format!("grid {gr}: {}", v.join(", "))
        })
        .collect();
    let _ = writeln!(s, "\nThe worst windows struck: {}.\n", spans.join("; "));
}

fn sanity(s: &mut String, run: &Run, marks: &Marks) {
    let lots: usize = run.book.grids.iter().map(|g| g.lots.len()).sum();
    let through = run
        .book
        .grids
        .iter()
        .flat_map(|g| &g.lots)
        .filter(|l| marks.of(l).is_some_and(|m| m.through))
        .count();
    let _ = writeln!(s, "Rows read: {} orders of `orders.tsv` ({} of LYNUSDT left out), {lots} filled lots of the four grids, {} prints between a fill and its end. Fills with a print of our out side through our price in the fill's ms: {through} of {lots}.\n", run.book.rows, run.book.left_out, marks.prints);
}

pub fn run(book: &Book, a: &Args) -> Result<()> {
    let mut s = String::new();
    total_back(book, &mut s)?;
    let ticks = a.ticks.clone().unwrap_or_else(|| PathBuf::from(ROOT));
    let marks = mark::load(book, &ticks, a.threads)?;
    let run = Run {
        book,
        ev: book.grids.iter().map(|g| walk::events(g, &marks)).collect(),
    };
    sanity(&mut s, &run, &marks);
    s.push_str("### Step 2: the deposit marked every moment\n\n");
    mark_tables(&mut s, &run, Set::Fine, false);
    mark_tables(&mut s, &run, Set::All, true);
    mark_tables(&mut s, &run, Set::All, false);
    s.push_str("### Step 3: what a crowd's lot earns\n\n");
    crowd_tables(&mut s, &run, Set::Fine, false);
    crowd_tables(&mut s, &run, Set::All, true);
    crowd_tables(&mut s, &run, Set::All, false);
    s.push_str("### Step 4: the cap\n\n");
    cap_table(&mut s, &run, Set::Fine, false);
    cap_table(&mut s, &run, Set::All, true);
    cap_table(&mut s, &run, Set::All, false);
    s.push_str("### Step 5: attacks\n\n");
    attacks(&mut s, &run, Set::Fine, false);
    attacks(&mut s, &run, Set::All, true);
    attacks(&mut s, &run, Set::All, false);
    std::fs::write(a.out.join("read.md"), &s)?;
    print!("{s}");
    Ok(())
}
