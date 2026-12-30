//! Rows on ranges, their table and the gate.

use std::collections::HashMap;
use std::fmt::Write as _;

use anyhow::Result;

use crate::measure::{
    against, bad, book, civil, extra, measure, on_threads, pct, room, trades, Against, Book,
    Figures, Measure,
};
use crate::roads::{known, Ground, DAY_MS, HOUR_MS};
use crate::spec::{parse, Spec};
use crate::table::Stream;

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

/// The books of a row on a range.
fn books<'t>(g: &'t Ground, spec: &Spec, threads: usize) -> Result<Vec<Book<'t>>> {
    let sets = g.candidates(spec)?;
    on_threads(threads, sets.len(), |i| {
        sets.get(i).map(|s| book(g, spec, s))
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

/// Every lot each row's deposit takes on its real path, one line a lot; `since` = ms from the coin's previous stick candidate
/// of the same grid to this lot's fill, -1 without one.
pub fn lots(grounds: &[Ground], specs: &[Spec], threads: usize) -> Result<String> {
    let mut out = String::from(
        "range\trow\tgrid\tstream\tline\tcoin\tsd\tsend\tarrive\tfill\tsize\tpnl\ttaken\tt\tnet\tt_market\tnet_market\tp_in\tsince\n",
    );
    for g in grounds {
        for spec in specs {
            let sets = g.candidates(spec)?;
            let room = room(spec);
            for (set, book) in sets.iter().zip(books(g, spec, threads)?) {
                let mut sticks: HashMap<(u32, &str), Vec<i64>> = HashMap::new();
                for l in set.iter().filter(|l| l.stream != Stream::V4) {
                    sticks.entry((l.grid, &l.coin)).or_default().push(l.fill);
                }
                for fills in sticks.values_mut() {
                    fills.sort_unstable();
                }
                for t in trades(&book, &room) {
                    let l = t.lot;
                    let since = sticks
                        .get(&(t.grid, t.coin))
                        .and_then(|f| f.iter().rev().find(|&&x| x < l.fill))
                        .map_or(-1, |&x| l.fill - x);
                    let _ = writeln!(
                        out,
                        "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{since}",
                        g.name,
                        spec.name,
                        t.grid,
                        l.stream.name(),
                        u8::from(l.line),
                        l.coin,
                        l.sd,
                        l.send,
                        l.arrive,
                        l.fill,
                        t.size,
                        t.pnl,
                        u8::from(t.pieces.len() > 1),
                        l.limit.t,
                        l.limit.net,
                        l.market.t,
                        l.market.net,
                        l.p_in,
                    );
                }
            }
        }
    }
    Ok(out)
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
