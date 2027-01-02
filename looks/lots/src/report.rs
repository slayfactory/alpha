//! Rows on ranges, their table and the gate.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;

use anyhow::{ensure, Result};

use crate::blows;
use crate::deal::{Beside, Held, Room};
use crate::measure::{
    against, bad, book, civil, extra, measure, month, on_threads, pct, rests, room, trades,
    without_ten_sticks, Against, Book, Figures, Measure, Trade, STICK_MS,
};
use crate::roads::{known, Ground, DAY_MS, HOUR_MS};
use crate::runs::{read as read_runs, One};
use crate::spec::{parse, Spec};
use crate::table::{Lot, Stream};

pub const HEAD: &str = "kind\trange\trow\tside\tmonth\tfall_usd\tfall_pct\tbad_pct\trisk_reward\tusd\tusd_pct\tlots\twon_pct\n";

/// One row on one range.
pub struct Read {
    pub measure: Measure,
    /// $, all, long, short
    pub bad: [f64; 3],
}

/// `who` = (kind, range, row).
fn line(
    out: &mut String,
    who: (&str, &str, &str),
    side: &str,
    month: &str,
    f: Figures,
    bad: Option<f64>,
) {
    let (kind, range, row) = who;
    let bad = bad.map_or_else(|| "-".to_owned(), |x| format!("{:.2}", pct(x)));
    let _ = writeln!(
        out,
        "{kind}\t{range}\t{row}\t{side}\t{month}\t{:.1}\t{:.2}\t{bad}\t{:.2}\t{:.1}\t{:.1}\t{:.1}\t{:.1}",
        f.fall,
        pct(f.fall),
        f.reward,
        f.usd,
        pct(f.usd),
        f.lots,
        f.won
    );
}

fn put(out: &mut String, range: &str, row: &str, m: &Measure, bads: Option<[f64; 3]>) {
    let names = ["all", "long", "short"];
    for (i, ((f, months), side)) in m.sides.iter().zip(&m.months).zip(names).enumerate() {
        let bad = bads.and_then(|b| b.get(i).copied());
        line(out, ("row", range, row), side, "-", *f, bad);
        for (key, f) in months {
            line(out, ("month", range, row), side, &key.to_string(), *f, None);
        }
    }
    for (i, w) in m.worst.iter().enumerate() {
        let day = (w.t_in + 4 * HOUR_MS).div_euclid(DAY_MS);
        let (y, mo, d) = civil(day);
        let ms = (w.t_in + 4 * HOUR_MS).rem_euclid(DAY_MS);
        let _ = writeln!(
            out,
            "worst\t{range}\t{row}\t{}\t{}\t{}\t{y}-{mo:02}-{d:02} {:02}:{:02}:{:02}\torder {:.0} $\t{:.1} $",
            i + 1,
            w.coin,
            w.sd,
            ms / HOUR_MS,
            ms / 60_000 % 60,
            ms / 1_000 % 60,
            w.size,
            w.pnl
        );
    }
}

/// What a row makes on a range, the three sides together: no redraws.
pub fn made(g: &Ground, spec: &Spec, threads: usize) -> Result<crate::measure::Figures> {
    let room = room(spec);
    let books = books(g, spec, threads)?;
    let real: Vec<_> = books.iter().map(|b| trades(b, &room)).collect();
    Ok(measure(&real).sides[0])
}

/// The books of a row on a range.
fn books<'t>(g: &'t Ground, spec: &Spec, threads: usize) -> Result<Vec<Book<'t>>> {
    let sets = g.candidates(spec)?;
    let rest = if spec.resting {
        sets.iter()
            .map(|s| g.unfilled(spec, s))
            .collect::<Result<Vec<_>>>()?
    } else {
        Vec::new()
    };
    // `Room` sizes without the blows: a lot with none only has no word on its stop
    if spec.beside == Beside::Pair {
        for l in sets.iter().chain(&rest).flatten() {
            ensure!(
                g.blows.contains_key(&blows::key(l)),
                "{}: {}: no blow of {} at {} (--blows DIR)",
                g.name,
                spec.name,
                l.coin,
                l.send
            );
        }
    }
    on_threads(threads, sets.len(), |i| {
        sets.get(i)
            .map(|s| book(g, spec, s, rest.get(i).map_or(&[], Vec::as_slice)))
    })
    .map(|v| v.into_iter().flatten().collect())
}

/// One row on one range.
pub fn read(g: &Ground, spec: &Spec, threads: usize) -> Result<Read> {
    let books = books(g, spec, threads)?;
    let room = room(spec);
    let real: Vec<_> = books.iter().map(|b| trades(b, &room)).collect();
    Ok(Read {
        measure: measure(&real),
        bad: bad(&books, &room, threads)?,
    })
}

/// `--trades`: a row's lots on every range one by one, the grids of one stick as one line (same coin and side, filled within
/// [`STICK_MS`] of the first): `trade range row coin side time(GMT+4) lots usd`, `lots` the grid lots of the line, `usd` their
/// sum with each grid a quarter, so that a row's lines add up to its `usd`.
pub fn listed(grounds: &[Ground], specs: &[Spec], threads: usize) -> Result<String> {
    let mut out = String::new();
    for spec in specs {
        let room = room(spec);
        for g in grounds {
            let books = books(g, spec, threads)?;
            // each grid a quarter of its book, the books a mean (as `measure`)
            let n = 4.0 * f64::from(u32::try_from(books.len().max(1)).unwrap_or(1));
            let mut all: Vec<Trade<'_>> = books.iter().flat_map(|b| trades(b, &room)).collect();
            all.sort_by(|a, b| (a.coin, a.sd, a.t_in).cmp(&(b.coin, b.sd, b.t_in)));
            // (first fill, coin, side, lots, $)
            let mut sticks: Vec<(i64, &str, i8, u32, f64)> = Vec::new();
            for t in &all {
                match sticks.last_mut() {
                    Some(s) if s.1 == t.coin && s.2 == t.sd && t.t_in - s.0 <= STICK_MS => {
                        s.3 += 1;
                        s.4 += t.pnl;
                    }
                    _ => sticks.push((t.t_in, t.coin, t.sd, 1, t.pnl)),
                }
            }
            sticks.sort_by_key(|s| s.0);
            for (t_in, coin, sd, lots, usd) in sticks {
                let day = (t_in + 4 * HOUR_MS).div_euclid(DAY_MS);
                let (y, mo, d) = civil(day);
                let ms = (t_in + 4 * HOUR_MS).rem_euclid(DAY_MS);
                let _ = writeln!(
                    out,
                    "trade\t{}\t{}\t{coin}\t{sd}\t{y}-{mo:02}-{d:02} {:02}:{:02}:{:02}\t{lots}\t{:.2}",
                    g.name,
                    spec.name,
                    ms / HOUR_MS,
                    ms / 60_000 % 60,
                    ms / 1_000 % 60,
                    usd / n
                );
            }
        }
    }
    Ok(out)
}

/// `--runs`: the taken lots of each grid of each book, read by [`crate::runs`].
pub fn in_runs(grounds: &[Ground], specs: &[Spec], threads: usize) -> Result<String> {
    let mut out = String::new();
    for spec in specs {
        let room = room(spec);
        for g in grounds {
            let mut seqs = Vec::new();
            for b in books(g, spec, threads)? {
                let mut by: BTreeMap<u32, Vec<One>> = BTreeMap::new();
                for t in trades(&b, &room) {
                    let close = t.pieces.iter().map(|p| p.t).max().unwrap_or(t.t_in);
                    by.entry(t.grid).or_default().push(One {
                        at: t.t_in,
                        close,
                        usd: t.pnl,
                    });
                }
                seqs.extend(by.into_values());
            }
            let _ = writeln!(out, "runs\t{}\t{}\t{}", g.name, spec.name, seqs.len());
            out.push_str(&read_runs(&seqs));
        }
    }
    Ok(out)
}

/// The table of the rows: each on every range, and on all of them together where there are several (the brake starts anew at
/// each range; no bad case over ranges). `more` adds a line a row and range: `extra range row losing_run without_ten_sticks_usd
/// without_best_coin_usd most_out fall_pct` (the last one to four places, for a row that stands on a mark).
pub fn table(grounds: &[Ground], specs: &[Spec], threads: usize, more: bool) -> Result<String> {
    for spec in specs {
        known(grounds, spec)?;
    }
    let mut out = HEAD.to_owned();
    for spec in specs {
        let room = room(spec);
        let mut made = Vec::new();
        for g in grounds {
            made.push(books(g, spec, threads)?);
        }
        let mut joined = Vec::new();
        for (g, books) in grounds.iter().zip(&made) {
            let real: Vec<_> = books.iter().map(|b| trades(b, &room)).collect();
            let m = measure(&real);
            put(
                &mut out,
                &g.name,
                &spec.name,
                &m,
                Some(bad(books, &room, threads)?),
            );
            if more {
                let x = extra(books, &room);
                let _ = writeln!(
                    out,
                    "extra\t{}\t{}\t{}\t{:.1}\t{:.1}\t{:.0}\t{:.4}",
                    g.name,
                    spec.name,
                    x.losing_run,
                    x.without_ten_sticks,
                    x.without_best_coin,
                    x.most_out,
                    pct(m.sides[0].fall)
                );
            }
            if more && spec.beside != Beside::Off {
                added(&mut out, &g.name, &spec.name, books, &room);
            }
            if spec.resting {
                if let Some(b) = books.first() {
                    let x = rests(b, &room);
                    let _ = writeln!(
                        out,
                        "resting\t{}\t{}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}",
                        g.name,
                        spec.name,
                        x.meets,
                        x.full[0],
                        x.full[1],
                        x.coin[0],
                        x.coin[1],
                        x.cancelled
                    );
                }
            }
            joined.resize(real.len().max(joined.len()), Vec::new());
            for (all, one) in joined.iter_mut().zip(real) {
                all.extend(one);
            }
        }
        if grounds.len() > 1 {
            put(&mut out, "all ranges", &spec.name, &measure(&joined), None);
        }
    }
    Ok(out)
}

/// The version 4 lots a row took beside a stick, the mean of the books, each grid a quarter: `beside` = lots, $, lots cut,
/// $ of their ten best sticks; then by what the stick was doing, by month, and by coin (the eight with the most $, the rest).
fn added(out: &mut String, range: &str, row: &str, books: &[Book<'_>], room: &Room) {
    let share = 0.25 / f64::from(u32::try_from(books.len().max(1)).unwrap_or(1));
    let mut total = [0.0; 4];
    let mut by: [BTreeMap<String, (f64, f64)>; 3] = Default::default();
    // by the blow and the coin's line at the stick's send: sticks, those the blow ran on from, their $, the others' $
    let mut sent: BTreeMap<(bool, u8), [f64; 4]> = BTreeMap::new();
    for b in books {
        let all = trades(b, room);
        for t in &all {
            let Some(s) = t.stick else { continue };
            let blow = s.stop * 4.0;
            let band = if blow > 0.0 {
                [3.5, 4.0, 4.5].iter().map(|&x| u8::from(blow >= x)).sum()
            } else {
                4
            };
            let [sticks, ran, ran_usd, rest_usd] = sent.entry((s.still, band)).or_default();
            *sticks += share;
            if s.ran_on {
                *ran += share;
                *ran_usd += t.pnl * share;
            } else {
                *rest_usd += t.pnl * share;
            }
        }
        let v: Vec<Trade<'_>> = all.into_iter().filter(|t| t.beside.is_some()).collect();
        let usd: f64 = v.iter().map(|t| t.pnl).sum();
        let [lots, all, cut, best] = &mut total;
        *all += usd * share;
        // `without_ten_sticks` is already a quarter of the grids' sum
        *best += (usd * 0.25 - without_ten_sticks(&v)) * share * 4.0;
        for t in &v {
            let Some(a) = t.beside else { continue };
            *lots += share;
            if a.cut {
                *cut += share;
            }
            let held = match a.held {
                Held::Resting => "resting",
                Held::Open => "open",
                Held::Fired => "stop fired",
                Held::Unknown => "filled, stop unknown",
            };
            let keys = [
                held.to_owned(),
                month(t.t_in).to_string(),
                t.coin.to_owned(),
            ];
            for (into, key) in by.iter_mut().zip(keys) {
                let x = into.entry(key).or_default();
                x.0 += share;
                x.1 += t.pnl * share;
            }
        }
    }
    let [lots, usd, cut, best] = total;
    let _ = writeln!(
        out,
        "beside\t{range}\t{row}\t{lots:.1}\t{usd:.1}\t{cut:.1}\t{best:.1}"
    );
    for ((still, band), [sticks, ran, ran_usd, rest_usd]) in sent {
        let line = if still { "still" } else { "list" };
        let blow = ["under 3.5", "3.5-4", "4-4.5", "4.5 and over", "unknown"]
            .get(usize::from(band))
            .copied()
            .unwrap_or("");
        let _ = writeln!(
            out,
            "beside-sent\t{range}\t{row}\t{line}\t{blow}\t{sticks:.1}\t{ran:.1}\t{ran_usd:.1}\t{rest_usd:.1}"
        );
    }
    let [held, months, coins] = by;
    for (kind, map) in [("beside-state", held), ("beside-month", months)] {
        for (key, (lots, usd)) in map {
            let _ = writeln!(out, "{kind}\t{range}\t{row}\t{key}\t{lots:.1}\t{usd:.1}");
        }
    }
    let mut coins: Vec<(String, (f64, f64))> = coins.into_iter().collect();
    coins.sort_by(|a, b| b.1 .1.total_cmp(&a.1 .1).then_with(|| a.0.cmp(&b.0)));
    let n = coins.len();
    let lost = coins.iter().filter(|x| x.1 .1 < 0.0).count();
    let rest = coins
        .iter()
        .skip(8)
        .fold((0.0, 0.0), |a, x| (a.0 + x.1 .0, a.1 + x.1 .1));
    for (coin, (lots, usd)) in coins.iter().take(8) {
        let _ = writeln!(
            out,
            "beside-coin\t{range}\t{row}\t{coin}\t{lots:.1}\t{usd:.1}"
        );
    }
    let _ = writeln!(
        out,
        "beside-coin\t{range}\t{row}\tthe other {} of {n} ({lost} in minus)\t{:.1}\t{:.1}",
        n.saturating_sub(8),
        rest.0,
        rest.1
    );
}

/// The longest life of a stick's order whose fill the tables of lots hold, ms.
const HELD_WAIT: i64 = 60;
/// Version 4's life on a list coin: a later fill of such an order is no lot of the tables.
const LIFE_WAIT: i64 = 1_000;

/// The tables of lots against the sent orders of the same range and flight: every lot must be a sent order that filled when the
/// lot says (stream, grid, coin, side, arrival), and every filled order the tables hold lots of (version 4's on a still coin all,
/// on a list coin those filled within its 1 s life, a stick filled within 60 ms) must be a lot. The order's $ may differ (a thin book's lot is smaller than the engine's order): counted, not
/// held against. Returns the lines and whether no order is missing on either side.
#[must_use]
pub fn check_sends(grounds: &[Ground]) -> (String, bool) {
    let mut out = String::from(
        "check\trange\tflight\tstream\tlots\tsends\tfilled\tnot_sent\tother_fill\tnot_a_lot\tsmaller\tlarger\n",
    );
    let mut met = true;
    for g in grounds {
        for (flight, sent) in &g.sent {
            let Some(t) = g.flights.get(flight) else {
                met = false;
                continue;
            };
            let filled = g.filled.get(flight);
            for stream in [Stream::V4, Stream::S, Stream::C] {
                let key = |l: &Lot| (l.grid, l.coin.clone(), l.sd, l.arrive);
                let orders: HashMap<_, (&Lot, bool)> = sent
                    .iter()
                    .enumerate()
                    .filter(|x| x.1.stream == stream)
                    .map(|(i, l)| {
                        let full = filled.and_then(|f| f.get(i)).copied().unwrap_or(false);
                        (key(l), (l, full))
                    })
                    .collect();
                let lots: Vec<&Lot> = t.lots.iter().filter(|l| l.stream == stream).collect();
                let (mut not_sent, mut other, mut smaller, mut larger) = (0, 0, 0, 0);
                let mut held = HashSet::new();
                let mut first = String::new();
                for l in &lots {
                    let Some(&(o, full)) = orders.get(&key(l)) else {
                        not_sent += 1;
                        let _ = write!(first, "not_sent {} {} {};", l.grid, l.coin, l.arrive);
                        continue;
                    };
                    held.insert(key(l));
                    if !full || o.fill != l.fill {
                        other += 1;
                        let _ = write!(first, "other_fill {} {} {};", l.grid, l.coin, l.arrive);
                    }
                    if o.base() > l.base() + 0.01 {
                        smaller += 1;
                    } else if l.base() > o.base() + 0.01 {
                        larger += 1;
                    }
                }
                let filled_orders: Vec<_> = orders.iter().filter(|x| x.1 .1).collect();
                let not_a_lot = filled_orders
                    .iter()
                    .filter(|x| match stream {
                        Stream::V4 => x.1 .0.line || x.1 .0.wait() <= LIFE_WAIT,
                        Stream::S | Stream::C => x.1 .0.wait() <= HELD_WAIT,
                    })
                    .filter(|x| !held.contains(x.0))
                    .count();
                met &= not_sent == 0 && other == 0 && not_a_lot == 0;
                let _ = writeln!(
                    out,
                    "check\t{}\t{flight}\t{stream:?}\t{}\t{}\t{}\t{not_sent}\t{other}\t{not_a_lot}\t{smaller}\t{larger}",
                    g.name,
                    lots.len(),
                    orders.len(),
                    filled_orders.len()
                );
                if !first.is_empty() {
                    let _ = writeln!(
                        out,
                        "first\t{}",
                        first.chars().take(400).collect::<String>()
                    );
                }
            }
        }
    }
    (out, met && grounds.iter().any(|g| !g.sent.is_empty()))
}

/// Every row after the first beside the first row's lots, on every range, by month and in all (`measure.rs`, [`Against`]).
/// A row on a flight alone: the draws of «as in life» and of the missed winners have no one book.
pub fn beside(grounds: &[Ground], specs: &[Spec], threads: usize) -> Result<String> {
    let mut out = String::from(
        "against\trange\trow\tmonth\tbase_usd\trow_usd\tsticks_usd\tcoin_lots\tcoin_usd\tfull_lots\tfull_usd\tresized_usd\tgained_usd\n",
    );
    let Some((base, rows)) = specs.split_first() else {
        return Ok(out);
    };
    for g in grounds {
        let was = books(g, base, threads)?;
        for spec in rows {
            let now = books(g, spec, threads)?;
            let ([a], [b]) = (was.as_slice(), now.as_slice()) else {
                continue;
            };
            let months = against(a, &room(base), b, &room(spec));
            let mut all = Against::default();
            for (key, x) in &months {
                all.add(x);
                line_against(&mut out, &g.name, &spec.name, &key.to_string(), x);
            }
            line_against(&mut out, &g.name, &spec.name, "-", &all);
        }
    }
    Ok(out)
}

fn line_against(out: &mut String, range: &str, row: &str, month: &str, x: &Against) {
    let _ = writeln!(
        out,
        "against\t{range}\t{row}\t{month}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}",
        x.base,
        x.row,
        x.sticks,
        x.coin_lots,
        x.coin,
        x.full_lots,
        x.full,
        x.resized,
        x.gained
    );
}

/// (row, what it makes by the range's first month: $, fall %, bad case %), from `double-set.md`.
type Asked = (&'static str, [(&'static str, f64, f64, f64); 2]);
const GATE: [Asked; 3] = [
    (
        "v4",
        [
            ("2026-02", 4_362.0, 7.11, 7.34),
            ("2026-10", 1_366.0, 7.14, 7.53),
        ],
    ),
    (
        "d4",
        [
            ("2026-02", 10_000.0, 10.35, 10.35),
            ("2026-10", 2_077.0, 7.87, 8.43),
        ],
    ),
    (
        "f",
        [
            ("2026-02", 10_687.0, 10.35, 10.35),
            ("2026-10", 2_255.0, 7.87, 8.61),
        ],
    ),
];

/// Version 4, D4 and f at 4 ms against the stored reader's numbers: $ within 0.2 %, falls and bad cases within 0.05 points.
/// Returns the lines and whether all are met.
pub fn gate(grounds: &[Ground], threads: usize) -> Result<(String, bool)> {
    let mut out =
        String::from("gate\trange\trow\tusd\tasked\tfall_pct\tasked\tbad_pct\tasked\tresult\n");
    let (mut all, mut any) = (true, false);
    for (name, asked) in GATE {
        // the stored reader judges at the fill
        let spec = parse(&format!("{name} judge=fill"))?;
        for g in grounds {
            let Some(&(_, usd, fall, bad)) = asked.iter().find(|x| g.name.starts_with(x.0)) else {
                continue;
            };
            let r = read(g, &spec, threads)?;
            let got = r.measure.sides[0];
            let got_bad = pct(r.bad[0]);
            let met = (got.usd - usd).abs() <= 0.002 * usd
                && (pct(got.fall) - fall).abs() <= 0.05
                && (got_bad - bad).abs() <= 0.05;
            (all, any) = (all && met, true);
            let _ = writeln!(
                out,
                "gate\t{}\t{name} [fill]\t{:.1}\t{usd}\t{:.2}\t{fall}\t{got_bad:.2}\t{bad}\t{}",
                g.name,
                got.usd,
                pct(got.fall),
                if met { "ok" } else { "MISS" }
            );
        }
    }
    Ok((out, all && any))
}
