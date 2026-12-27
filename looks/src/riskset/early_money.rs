//! The $ of `--stage early`'s passing signs (TK-1125 H-617, `early-sign.md`): a first part leaves at the sign as a market order
//! walked through the book on the usual ruler (never better than our side's last print of its ms), the rest on the colour at the
//! stored usual-ruler result. The live list here in one 500 $ deposit; every lot's pieces are written beside for the set.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;

use alpha::wickentry::walk::{MK, TK};
use anyhow::{Context, Result};

use super::early::{names, Read, Sold};
use super::lots::Lot;
use super::money::{self, n, Span, Trade, GRIDS};
use super::{exitwalk, late, Args};

const SHARES: [(&str, f64); 3] = [("1/3", 1.0 / 3.0), ("1/2", 0.5), ("2/3", 2.0 / 3.0)];
/// The engine's taker slippage, price steps: the price of a part whose moment has no book, before the mean walk's cost.
const SLIP_STEPS: f64 = 2.0;

type Pieces = Vec<(i64, f64, f64)>;

/// A row: its name and what every lot did under it.
struct Row {
    name: String,
    pieces: Vec<Pieces>,
    /// the lot's first part left
    filled: Vec<bool>,
}

fn whole(l: &Lot) -> Pieces {
    vec![(l.t_out, l.size, l.size * l.net)]
}

/// One row's orders: its name, its share, the lots whose sign came and their orders' places in the one list.
struct Asked {
    name: String,
    share: f64,
    /// (lot, its order)
    at: Vec<(usize, Sold)>,
    from: usize,
}

/// The orders of every chosen sign and share, one list: the books are read once.
fn orders(
    lots: &[Lot],
    read: &[Option<Read>],
    chosen: &[usize],
) -> Result<(Vec<Asked>, Vec<exitwalk::Order>)> {
    let (mut asked, mut list) = (Vec::new(), Vec::new());
    for &j in chosen {
        let name = names().get(j).cloned().context("no sign")?;
        for (share_name, share) in SHARES {
            let from = list.len();
            let mut at = Vec::new();
            for (i, (l, r)) in lots.iter().zip(read).enumerate() {
                let Some(sold) = r
                    .as_ref()
                    .filter(|_| l.fine)
                    .and_then(|r| r.sold.get(j).copied().flatten())
                else {
                    continue;
                };
                at.push((i, sold));
                list.push(exitwalk::Order {
                    coin: l.coin.clone(),
                    at: sold.0,
                    sell: l.sd > 0,
                    coins: share * l.size / l.p_in,
                    step: l.step,
                    print: sold.2,
                });
            }
            asked.push(Asked {
                name: format!("{name} {share_name}"),
                share,
                at,
                from,
            });
        }
    }
    Ok((asked, list))
}

/// A row of walked first parts.
fn of_asked(lots: &[Lot], q: &Asked, prices: &[exitwalk::Price], said: &mut String) -> Row {
    let fee = (MK + TK) * 1e-4;
    let prices = prices.get(q.from..q.from + q.at.len()).unwrap_or_default();
    // what the walk loses to the engine's print and 2 steps, the mean over the walked parts
    let (mut gap, mut walked) = (0.0, 0usize);
    for (&(i, (_, px, _)), price) in q.at.iter().zip(prices) {
        let (Some(l), Some((w, _))) = (lots.get(i), price) else {
            continue;
        };
        gap += l.sign() * (px - l.sign() * SLIP_STEPS * l.step - w) / l.p_in;
        walked += 1;
    }
    let gap = gap / n(walked.max(1));
    let mut pieces: Vec<Pieces> = lots.iter().map(whole).collect();
    let mut filled = vec![false; lots.len()];
    for (&(i, (t, px, _)), price) in q.at.iter().zip(prices) {
        let Some(l) = lots.get(i) else {
            continue;
        };
        let sd = l.sign();
        let got = price.map_or(px - sd * SLIP_STEPS * l.step - sd * gap * l.p_in, |p| p.0);
        let part = q.share * l.size;
        let rest = l.size - part;
        if let Some(x) = pieces.get_mut(i) {
            *x = vec![
                (t, part, part * (sd * (got / l.p_in - 1.0) - fee)),
                (l.t_out, rest, rest * l.net),
            ];
        }
        if let Some(x) = filled.get_mut(i) {
            *x = true;
        }
    }
    let _ = writeln!(
        said,
        "walk\t{}\torders {}\tno_book {}\tmean_cost_bps {:.1}",
        q.name,
        q.at.len(),
        q.at.len() - walked,
        gap * 1e4
    );
    Row {
        name: q.name.clone(),
        pieces,
        filled,
    }
}

fn limit_row(name: &str, k: usize, lots: &[Lot], read: &[Option<Read>]) -> Row {
    let pieces: Vec<Pieces> = lots
        .iter()
        .zip(read)
        .map(|(l, r)| {
            r.as_ref()
                .and_then(|r| r.limits.get(k).cloned())
                .unwrap_or_else(|| whole(l))
        })
        .collect();
    let filled = pieces.iter().map(|p| p.len() > 1).collect();
    Row {
        name: name.to_string(),
        pieces,
        filled,
    }
}

/// The trades of one deposit: `side` 0 = long and short in one, else that side alone with a deposit of its own.
fn trades<'a>(lots: &'a [Lot], row: &Row, side: i8) -> Vec<Trade<'a>> {
    money::granted(
        lots.iter()
            .zip(&row.pieces)
            .filter(|(l, _)| l.fine && (side == 0 || l.sd == side))
            .map(|(l, p)| money::made(l, l.size, p))
            .collect(),
    )
}

/// The row's $ a coin less the base's.
fn by_coin<'a>(mine: &[&'a Trade], base: &[&'a Trade]) -> Vec<f64> {
    let mut out: BTreeMap<&str, f64> = BTreeMap::new();
    for (v, way) in [(mine, 1.0), (base, -1.0)] {
        for t in v {
            *out.entry(t.l.coin.as_str()).or_default() += way * t.pnl / 4.0;
        }
    }
    let mut out: Vec<f64> = out.into_values().collect();
    out.sort_by(|a, b| b.total_cmp(a));
    out
}

const HEAD: &str = "row\tside\tusd\ttrades\tfall\tfall5\tminus\twon\twin_loss\tworst\tvs_none\tnone5\tnone50\tnone95\tvs_mix\tmix5\tmix50\tmix95\tdfall_none\tdf5\tdf50\tdf95\two3_row\two3_vs_none\tpart\tmonths\n";

fn table(span: &Span, lots: &[Lot], rows: &[Row]) -> Result<String> {
    let mut out = String::from(HEAD);
    let order = late::draws(span.days.div_ceil(3));
    let none = rows.first().context("no rows")?;
    let mix = rows.get(1).context("no rows")?;
    let index: HashMap<usize, usize> = lots
        .iter()
        .enumerate()
        .map(|(i, l)| (std::ptr::from_ref(l) as usize, i))
        .collect();
    for (side, side_name) in [(0, "all"), (1, "long"), (-1, "short")] {
        let (b, m) = (trades(lots, none, side), trades(lots, mix, side));
        let base: Vec<&Trade> = b.iter().collect();
        let mixed: Vec<&Trade> = m.iter().collect();
        for row in rows {
            let v = trades(lots, row, side);
            let mine: Vec<&Trade> = v.iter().collect();
            let s = money::sums(span, &mine);
            let [l5, l50, l95] = money::band(span, &mine, &base);
            let [m5, m50, m95] = money::band(span, &mine, &mixed);
            let (a, c) = (late::blocks(span, &mine), late::blocks(span, &base));
            let [f5, f50, f95] = late::quantiles(
                order
                    .iter()
                    .map(|o| late::path(&a, o).1 - late::path(&c, o).1)
                    .collect(),
            );
            let fall = late::fall_of(&mine);
            let wins = mine.iter().filter(|t| t.pnl > 0.0).count();
            let own = by_coin(&mine, &[]);
            let over = by_coin(&mine, &base);
            let without = |v: &[f64]| v.iter().skip(3).sum::<f64>();
            let left = mine
                .iter()
                .filter_map(|t| index.get(&(std::ptr::from_ref(t.l) as usize)))
                .filter(|&&i| row.filled.get(i) == Some(&true))
                .count();
            let _ = write!(out, "{}\t{side_name}", row.name);
            for x in [
                s.usd,
                s.trades,
                fall,
                late::five_deepest(&mine),
                s.minus,
                n(wins) / n(mine.len().max(1)),
                s.win_loss,
                s.worst,
                s.usd - money::sums(span, &base).usd,
                l5,
                l50,
                l95,
                s.usd - money::sums(span, &mixed).usd,
                m5,
                m50,
                m95,
                fall - late::fall_of(&base),
                f5,
                f50,
                f95,
                without(&own),
                without(&over),
                n(left) / n(mine.len().max(1)),
            ] {
                let _ = write!(out, "\t{x:.3}");
            }
            let said: Vec<String> = late::months(&mine)
                .iter()
                .map(|(m, usd)| format!("{m}:{usd:.1}"))
                .collect();
            let _ = writeln!(out, "\t{}", said.join(","));
        }
    }
    debug_assert_eq!(GRIDS.len(), 4);
    Ok(out)
}

/// Every lot's pieces in the format of the exit split's critic (`kb/task/TK-1125/exit-split-critic/sp.py`), times from the fill,
/// every price final (no order of its own to re-price).
fn dump(lots: &[Lot], rows: &[Row]) -> String {
    let mut out = String::new();
    for (j, row) in rows.iter().enumerate() {
        let _ = writeln!(out, "N\t{j}\t{}", row.name);
    }
    for (i, l) in lots.iter().enumerate() {
        let _ = writeln!(
            out,
            "L\t{i}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t0\t0\t0\t-\t-\t0\t-\t-\t-",
            l.grid, l.coin, l.sd, l.t_in, l.size, l.p_in, l.stop_px, l.step
        );
        for (j, row) in rows.iter().enumerate() {
            // a coarse lot is in the set's line alone, and there it has no part
            if !l.fine && j > 0 {
                break;
            }
            let Some(p) = row.pieces.get(i) else {
                continue;
            };
            let pieces: Vec<String> = p
                .iter()
                .map(|x| format!("{}:{}:{}:-1", x.0 - l.t_in, x.1, x.2))
                .collect();
            let _ = writeln!(out, "P\t{i}\t{j}\t{}\t{}", p.len() - 1, pieces.join(";"));
        }
    }
    out
}

pub(super) fn run(
    a: &Args,
    lots: &[Lot],
    read: &[Option<Read>],
    chosen: &[usize],
) -> Result<String> {
    let mut said = String::new();
    let mut rows = vec![
        Row {
            name: "none".into(),
            pieces: lots.iter().map(whole).collect(),
            filled: vec![false; lots.len()],
        },
        limit_row("mix limit", 0, lots, read),
        limit_row("half limit", 1, lots, read),
    ];
    let (asked, list) = orders(lots, read, chosen)?;
    // the moments `book warm` builds a store for: the days before 15.09 have no snapshot of their own
    let mut moments = String::from("coin\tms\n");
    for q in &list {
        let _ = writeln!(moments, "{}\t{}", q.coin, q.at);
    }
    std::fs::write(a.out.join("early-moments.tsv"), moments).context("write the moments")?;
    let (prices, hours, fetched, absent) = exitwalk::prices(&list, &a.store, a.threads)?;
    let _ = writeln!(
        said,
        "books\torders {}\tcoin_hours {hours}\tfetched {fetched}\tabsent {absent}",
        list.len()
    );
    rows.extend(asked.iter().map(|q| of_asked(lots, q, &prices, &mut said)));
    let (first, last) = (money::day_of(a.from), money::day_of(a.to));
    let span = Span {
        first,
        days: usize::try_from(last - first + 1).unwrap_or(1),
    };
    for (name, body) in [
        ("early-usd.tsv", table(&span, lots, &rows)?),
        ("early-pieces.tsv", dump(lots, &rows)),
    ] {
        std::fs::write(a.out.join(name), body).with_context(|| format!("write {name}"))?;
    }
    Ok(said)
}
