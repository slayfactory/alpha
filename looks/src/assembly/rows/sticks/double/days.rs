//! В-402 (`kb/task/TK-1125/double-days.md`): version 4, D4, D4 with 40 ms and f on days nothing was chosen on, block by block
//! (each on its own deposit, by month) and both blocks on one deposit. Owner: «почему по 18 декабря?) ты даун? я сколько раз
//! просил считать по вчера».

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;

use alpha::wickentry::tape::DAY_MS;
use anyhow::{ensure, Context, Result};

use super::{
    bad, book, books_of, day_of, grounds, half_missed, items_of, joined, on_threads, real, reward,
    trades, Big, Book, Grid, Ground, Items, Prep, Spec, Trade, BLOCK, DEPOSIT, HALF_DRAWS, V4,
};
use crate::assembly::{Args, Span};
use crate::fastturn::load::Cases;
use crate::fastturn::money::{month, stats};

const FLIGHTS: [i64; 2] = [4, 3];
const MAGMA: &str = "MAGMAUSDT";
/// The mark: the gain holds at this times version 4's $ with a fall no larger, and does not under the lower one.
const HOLDS: f64 = 1.30;
const FAILS: f64 = 1.15;
const FALL_PCT: f64 = 14.5;
const SIDES: [(i8, &str); 3] = [(0, "all"), (1, "long"), (-1, "short")];
const MONTH_HEAD: &str =
    "range\trow\tside\tmonth\tlots\twon_pct\tusd\tusd_pct\tfall_usd\tfall_pct\trisk_reward\n";
const HEAD: &str = "range\troad\trow\tside\tfall_pct\tfall_usd\trisk_reward\tusd\tusd_pct\tlots\twon_pct\tbad_case_pct\tmagma_usd\tmagma_share_pct\n";

fn rows() -> Result<[Spec; 4]> {
    let find = |start: &str| -> Result<Spec> {
        joined()
            .into_iter()
            .find(|x| x.name.starts_with(start))
            .with_context(|| format!("no row {start}"))
    };
    let d4 = Spec {
        name: "D4",
        ..find("d c no coin brake")?
    };
    Ok([
        V4,
        d4,
        Spec {
            name: "D4, life 40 ms",
            life: 40,
            ..d4
        },
        Spec {
            name: "f",
            ..find("f d c no coin brake")?
        },
    ])
}

/// The two blocks' books as one: the second block's days stand right after the first's, for the fall's path and the redraws.
fn one_path<'p>(a: &Ground<'_>, x: Book<'p>, b: &Ground<'_>, y: Book<'p>) -> Result<Book<'p>> {
    let block = usize::try_from(BLOCK)?;
    let blocks = (a.days + b.days).div_ceil(block).max(1);
    let gap = (b.first - a.first - i64::try_from(a.days)?) * DAY_MS;
    let cut = x.prep.len();
    let mut prep = x.prep;
    prep.extend(y.prep);
    let grids = x
        .grids
        .into_iter()
        .zip(y.grids)
        .map(|(g, h)| {
            let n = g.lots.len();
            let mut at = g.at;
            at.extend(h.at.iter().map(|&i| i + cut));
            let mut by = vec![Vec::new(); blocks];
            let first = g
                .lots
                .iter()
                .map(|l| day_of(l.send, a.first, a.days))
                .enumerate();
            let second = h
                .lots
                .iter()
                .map(|l| a.days + day_of(l.send, b.first, b.days))
                .enumerate()
                .map(|(i, d)| (n + i, d));
            for (i, day) in first.chain(second) {
                if let Some(v) = by.get_mut((day / block).min(blocks - 1)) {
                    v.push(i);
                }
            }
            let mut lots = g.lots;
            lots.extend(h.lots);
            let mut shift = vec![0; lots.len()];
            shift.iter_mut().skip(n).for_each(|x| *x = gap);
            Grid {
                at,
                lots,
                blocks: by,
                shift,
            }
        })
        .collect();
    Ok(Book {
        prep,
        k: x.k,
        grids,
        blocks,
    })
}

/// A lot's coin, side and entry.
type Key = (String, i8, i64);

/// The keys of the sticks' lots of the two blocks, to mark a lot in the worst ones.
fn sticks_of(books: &[&Book<'_>]) -> HashSet<Key> {
    books
        .iter()
        .flat_map(|b| &b.prep)
        .filter(|p| p.stick)
        .map(|p| (p.lot.coin.clone(), p.lot.sd, p.lot.t_in))
        .collect()
}

fn side_of<'p>(v: &[Trade<'p>], sd: i8) -> Vec<Trade<'p>> {
    v.iter()
        .filter(|t| sd == 0 || t.l.sd == sd)
        .cloned()
        .collect()
}

/// One block's months; a lot of the last day past midnight in GMT+4 counts in the block's last month.
fn months(out: &mut String, g: &Ground<'_>, row: &str, v: &[Trade<'_>]) -> Result<()> {
    let cases = &g.cell()?.study.cases;
    let last = month((g.first + i64::try_from(g.days)? - 1) * DAY_MS);
    for (sd, side) in SIDES {
        let mut by: BTreeMap<u32, Vec<Trade<'_>>> = BTreeMap::new();
        for t in side_of(v, sd) {
            by.entry(month(t.l.t_in).min(last)).or_default().push(t);
        }
        for (key, part) in by {
            let s = stats(cases, &part);
            let _ = writeln!(
                out,
                "{}\t{row}\t{side}\t{key}\t{:.1}\t{:.1}\t{:.0}\t{:.1}\t{:.1}\t{:.2}\t{:.2}",
                g.name,
                s.trades,
                s.won,
                s.usd,
                100.0 * s.usd / DEPOSIT,
                s.fall,
                100.0 * s.fall / DEPOSIT,
                reward(&part),
            );
        }
    }
    Ok(())
}

/// What the mark reads of a row on one path.
#[derive(Clone, Copy, Default)]
struct Total {
    usd: f64,
    fall_pct: f64,
}

/// A path's lines, all / long / short.
struct Line<'a> {
    range: &'a str,
    road: i64,
    row: &'a str,
}

fn whole(out: &mut String, l: &Line<'_>, cases: &Cases, v: &[Trade<'_>], bad: [f64; 3]) -> Total {
    let mut total = Total::default();
    for ((sd, side), worst_case) in SIDES.into_iter().zip(bad) {
        let part = side_of(v, sd);
        let s = stats(cases, &part);
        let magma: f64 = part
            .iter()
            .filter(|t| t.l.coin == MAGMA)
            .map(|t| t.pnl / 4.0)
            .sum();
        let share = if s.usd.abs() > 1e-9 {
            100.0 * magma / s.usd
        } else {
            f64::NAN
        };
        if sd == 0 {
            total = Total {
                usd: s.usd,
                fall_pct: 100.0 * s.fall / DEPOSIT,
            };
        }
        let _ = writeln!(
            out,
            "{}\t{} ms\t{}\t{side}\t{:.2}\t{:.1}\t{:.2}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.2}\t{magma:.1}\t{share:.0}",
            l.range,
            l.road,
            l.row,
            100.0 * s.fall / DEPOSIT,
            s.fall,
            reward(&part),
            s.usd,
            100.0 * s.usd / DEPOSIT,
            s.trades,
            s.won,
            100.0 * worst_case / DEPOSIT,
        );
    }
    total
}

/// The five worst lots of the path, a lot once over the four grids.
fn worst(out: &mut String, row: &str, v: &[Trade<'_>], sticks: &HashSet<Key>) -> Result<()> {
    let mut by: HashMap<Key, (f64, f64)> = HashMap::new();
    for t in v {
        let at = by
            .entry((t.l.coin.clone(), t.l.sd, t.l.t_in))
            .or_insert((t.pnl, t.size));
        if t.pnl < at.0 {
            *at = (t.pnl, t.size);
        }
    }
    let mut all: Vec<(Key, (f64, f64))> = by.into_iter().collect();
    all.sort_by(|a, b| a.1 .0.total_cmp(&b.1 .0).then_with(|| a.0.cmp(&b.0)));
    for (key, (pnl, size)) in all.into_iter().take(5) {
        let time = chrono::DateTime::from_timestamp_millis(key.2 + 4 * 3_600_000)
            .context("time")?
            .format("%d.%m %H:%M:%S");
        let _ = writeln!(
            out,
            "{row}\t{}\t{}\t{time}\t{size:.0}\t{pnl:.2}\t{}",
            key.0,
            if key.1 > 0 { "long" } else { "short" },
            if sticks.contains(&key) {
                "stick"
            } else {
                "version 4"
            },
        );
    }
    Ok(())
}

/// One block's book with half of its fast winners missed.
fn halved<'p>(
    g: &Ground<'_>,
    items: &Items<'_>,
    cands: &[&'p Prep],
    spec: Spec,
    draw: usize,
) -> Book<'p> {
    let big = spec.big.map(|(k, cap)| Big { items, k, cap });
    book(g, half_missed(cands, draw), 1.0, big)
}

/// Half of the fast winners of each block missed at random, the mean of the draws on the one path.
fn half(
    g: [&Ground<'_>; 2],
    items: &[Items<'_>],
    spec: Spec,
    flight: i64,
    threads: usize,
) -> Result<Total> {
    let [a, b] = g;
    let [first, second] = items else {
        anyhow::bail!("two ranges");
    };
    let cases = &b.cell()?.study.cases;
    let cands_a = a.at(flight)?.of(spec);
    let cands_b = b.at(flight)?.of(spec);
    let got = on_threads(threads, HALF_DRAWS, |draw| -> Result<(f64, f64)> {
        let x = halved(a, first, &cands_a, spec, draw);
        let y = halved(b, second, &cands_b, spec, draw);
        let one = one_path(a, x, b, y)?;
        let v = trades(&one, &real(&one, spec.room()));
        let s = stats(cases, &v);
        Ok((s.usd, 100.0 * s.fall / DEPOSIT))
    })?;
    let mut out = Total::default();
    for x in got {
        let (usd, fall) = x?;
        out.usd += usd;
        out.fall_pct += fall;
    }
    let n = f64::from(u32::try_from(HALF_DRAWS)?);
    Ok(Total {
        usd: out.usd / n,
        fall_pct: out.fall_pct / n,
    })
}

fn verdict(v4: Total, d4: Total) -> (f64, &'static str) {
    if v4.usd <= 0.0 {
        return (f64::NAN, "no ratio: version 4 is not above zero");
    }
    let ratio = d4.usd / v4.usd;
    let word = if ratio >= HOLDS && d4.fall_pct <= FALL_PCT {
        "the gain holds"
    } else if ratio < FAILS || d4.fall_pct > FALL_PCT {
        "it does not hold"
    } else {
        "too few to say"
    };
    (ratio, word)
}

/// `--range` August - September first, 19 - 29 December second, or one of them alone; `--quotes` the books of version 4's
/// lots, one to each. Not `full`: 4 ms only, the months and the whole ranges' rows, no bad case, stress or worst lots.
pub(in crate::assembly::rows::sticks) fn read(
    pairs: &[super::super::Pair<'_>],
    a: &Args,
    spans: &[Span],
    ranges: &[String],
    full: bool,
) -> Result<Vec<(&'static str, String)>> {
    let mut grounds = grounds(pairs)?;
    ensure!(
        matches!(grounds.len(), 1 | 2),
        "one range or two, the earlier first"
    );
    let mut coins: Vec<String> = grounds
        .iter()
        .flat_map(|g| g.coins.keys().cloned())
        .collect();
    coins.sort();
    coins.dedup();
    let mut numbered = HashMap::new();
    for (i, coin) in coins.into_iter().enumerate() {
        numbered.insert(coin, u32::try_from(i + 1)?);
    }
    for g in &mut grounds {
        g.coins.clone_from(&numbered);
    }
    if let [first, second] = grounds.as_slice() {
        ensure!(
            first.first + i64::try_from(first.days)? <= second.first,
            "the earlier range first"
        );
    }
    let both: Vec<&Ground<'_>> = grounds.iter().collect();
    let mut items = Vec::new();
    for &g in &both {
        let at = ranges
            .iter()
            .position(|r| *r == g.name)
            .with_context(|| format!("{}: no range", g.name))?;
        let span = spans.get(at).context("a span")?;
        let quotes = a.quotes.get(at).context("--quotes: one to each --range")?;
        items.push(items_of(g, &books_of(g, a, span, quotes)?)?);
    }
    let days: usize = both.iter().map(|g| g.days).sum();
    let cases = &both.last().context("a range")?.cell()?.study.cases;
    let flights = FLIGHTS.into_iter().take(if full { 2 } else { 1 });
    let bad_of = |b: &Book<'_>, spec: Spec| -> Result<[f64; 3]> {
        if full {
            bad(std::slice::from_ref(b), spec.room(), a.threads)
        } else {
            Ok([f64::NAN; 3])
        }
    };
    let [mut by_4, mut by_3] = [String::from(MONTH_HEAD), String::from(MONTH_HEAD)];
    let mut totals = String::from(HEAD);
    let mut stress = String::from("row\troad\tstress\tusd\tfall_pct\n");
    let mut lots = String::from("row\tcoin\tside\ttime_gmt4\tsize_usd\tusd\tstream\n");
    let mut mark = String::from("road\trow\tusd\tfall_pct\ttimes_version_4\tword\n");
    for flight in flights {
        let mut v4 = Total::default();
        for spec in rows()? {
            let mut books = Vec::new();
            let mut last = Total::default();
            for (&g, items) in both.iter().zip(&items) {
                let big = spec.big.map(|(k, cap)| Big { items, k, cap });
                let b = book(g, g.at(flight)?.of(spec), 1.0, big);
                let v = trades(&b, &real(&b, spec.room()));
                let months_out = if flight == 4 { &mut by_4 } else { &mut by_3 };
                months(months_out, g, spec.name, &v)?;
                let cases = &g.cell()?.study.cases;
                let worst_case = bad_of(&b, spec)?;
                let line = Line {
                    range: &g.name,
                    road: flight,
                    row: spec.name,
                };
                last = whole(&mut totals, &line, cases, &v, worst_case);
                books.push(b);
            }
            // two ranges: the row on one deposit over both; one range: its own path
            let mut total = last;
            let mut books = books.into_iter();
            if let (&[first, second], Some(x), Some(y)) =
                (both.as_slice(), books.next(), books.next())
            {
                let sticks = sticks_of(&[&x, &y]);
                let one = one_path(first, x, second, y)?;
                let v = trades(&one, &real(&one, spec.room()));
                let worst_case = bad_of(&one, spec)?;
                let line = Line {
                    range: "both",
                    road: flight,
                    row: spec.name,
                };
                total = whole(&mut totals, &line, cases, &v, worst_case);
                if full {
                    let missed = half([first, second], &items, spec, flight, a.threads)?;
                    let _ = writeln!(
                        stress,
                        "{}\t{flight} ms\thalf of the fast winners missed\t{:.1}\t{:.2}",
                        spec.name, missed.usd, missed.fall_pct
                    );
                    if flight == 4 {
                        worst(&mut lots, spec.name, &v, &sticks)?;
                    }
                }
            }
            if spec.name == V4.name {
                v4 = total;
            }
            let (ratio, word) = verdict(v4, total);
            let word = if spec.name == V4.name { "-" } else { word };
            let _ = writeln!(
                mark,
                "{flight} ms\t{}\t{:.1}\t{:.2}\t{ratio:.2}\t{word}",
                spec.name, total.usd, total.fall_pct
            );
            println!("done\t{flight} ms\t{}\t{days} days", spec.name);
        }
    }
    let mut out = vec![
        ("months-4ms.tsv", by_4),
        ("totals.tsv", totals),
        ("mark.tsv", mark),
    ];
    if full {
        out.extend([
            ("months-3ms.tsv", by_3),
            ("stress.tsv", stress),
            ("worst.tsv", lots),
        ]);
    }
    Ok(out)
}
