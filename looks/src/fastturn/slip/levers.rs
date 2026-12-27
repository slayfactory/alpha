//! Item 3: exits that answer the slip (a limit at the stop, a resting stop, half of the stop) and sizes by the likely jump, each
//! also on top of the risk set; then the named rows under bands (item 6).

use std::collections::BTreeSet;
use std::fmt::Write as _;

use super::read::{Read, MARKS, OFFSETS, WAITS};
use super::tables::{Borders, MAKER, TAKER};
use crate::fastturn::load::{Cases, Meta};
use crate::fastturn::money::{self, count, in_set, Set, Stats, SETS};
use crate::fastturn::push::group;
use crate::fastturn::saw::attack::{carriers, diffs, drawn, episodes};
use crate::riskset::lots::Lot;
use crate::riskset::money::{granted, scale, taking, Trade};

const FLIGHT: i64 = 4;
/// The life of the order in the risk set, ms (the page's 1 s).
const LIFE: i64 = 1_000;

/// How a lot leaves.
#[derive(Clone, Copy)]
pub enum Exit {
    Stored,
    /// (offset's place, wait's place or none = no limit)
    Limit(usize, usize),
    /// the limit where the spread at the trigger is wide, the market order at once where it is narrow
    Spread,
    /// a resting stop: the sale at 0 or 1 ms (the walk's place)
    Resting(usize),
    Half,
}

/// The sale of a lot by the exit rule: (ms, net share), `None` = the stored one.
fn sale(l: &Lot, m: &Meta, r: &Read, b: &Borders, exit: Exit) -> Option<(i64, f64)> {
    let sd = l.sign();
    if let Exit::Half = exit {
        let (t, jump) = r.half?;
        let (at, px) = r.half_exit?;
        if jump <= b.half || t + FLIGHT >= l.t_out {
            return None;
        }
        let book = l.net - m.tape / l.size;
        return Some((
            at,
            sd * (px / l.p_in - 1.0) - MAKER - TAKER * px / l.p_in + book,
        ));
    }
    let trigger = r.trigger?;
    // the walk's sale against its own sale at the stored moment, on the lot's stored net
    let moved = |k: usize| {
        let s = r.sales.get(k).copied().flatten()?;
        let base = r.sales.get(2).copied().flatten()?;
        Some((s.t, l.net + s.net - base.net))
    };
    let (offset, wait) = match exit {
        Exit::Resting(k) => return moved(k),
        Exit::Limit(offset, wait) => (offset, wait),
        Exit::Spread => {
            if r.spread.is_none_or(|s| s <= b.spread) {
                return None;
            }
            (0, 1)
        }
        Exit::Stored | Exit::Half => return None,
    };
    let limit = l.stop_px * (1.0 + sd * OFFSETS.get(offset)?);
    // the order takes at its arrival whatever stands at its price or better, as the stored exit does
    if sd * (r.p_out - limit) >= 0.0 {
        return None;
    }
    let wait_ms = *WAITS.get(wait)?;
    let until = trigger + FLIGHT + wait_ms;
    let want = l.size / l.p_in;
    let (mut got, mut last) = (0.0, trigger + FLIGHT);
    for &(t, coins) in r.quals.get(offset)?.iter().take_while(|q| q.0 < until) {
        got += coins;
        last = t;
        if got >= want {
            break;
        }
    }
    let filled = (got / want).min(1.0);
    let at_limit = sd * (limit / l.p_in - 1.0) - MAKER - MAKER * limit / l.p_in;
    if filled >= 1.0 {
        return Some((last, at_limit));
    }
    // the rest by the market order: the walk's sale X + 8 ms after the trigger
    let (t, market) = moved(3 + wait)?;
    Some((t, filled * at_limit + (1.0 - filled) * market))
}

/// Every lot's sale by the limit at the stop, 100 ms: (ms, net); `None` = the stored one.
pub fn late(c: &Cases, read: &[Read], b: &Borders) -> Vec<Option<(i64, f64)>> {
    c.lots
        .iter()
        .zip(&c.meta)
        .zip(read)
        .map(|((l, m), r)| sale(l, m, r, b, Exit::Limit(0, 1)))
        .collect()
}

/// What a row does: the exit, the mark whose third sets the size, the risk set on top.
#[derive(Clone, Copy)]
pub struct Row {
    pub exit: Exit,
    pub size_by: Option<usize>,
    pub risk_set: bool,
}

const LIVE: Row = Row {
    exit: Exit::Stored,
    size_by: None,
    risk_set: false,
};

/// The lots of a row: the exit's sale in place of the stored one, the size's factor; and each lot's adverse excursion.
struct Book {
    lots: Vec<Lot>,
    size: Vec<f64>,
    against: Vec<f64>,
}

fn lots_of(c: &Cases, read: &[Read], b: &Borders, row: Row, set: Set, only: Option<&str>) -> Book {
    let mut out = Book {
        lots: Vec::new(),
        size: Vec::new(),
        against: Vec::new(),
    };
    for (i, ((l, m), r)) in c.lots.iter().zip(&c.meta).zip(read).enumerate() {
        if !in_set(c, i, set)
            || only.is_some_and(|coin| l.coin != coin)
            || (row.risk_set && m.wait > LIFE)
        {
            continue;
        }
        let mut x = l.clone();
        x.path.clear();
        let mut against = -m.mae / 100.0;
        if let Some((t, net)) = sale(l, m, r, b, row.exit) {
            x.t_out = t;
            x.net = net;
            against = r.against_to(t);
        }
        let mut size = l.size;
        if let Some(k) = row.size_by {
            let name = MARKS.get(k).copied().unwrap_or("");
            let third = b
                .marks
                .get(name)
                .map(|&edge| group(r.marks.get(k).copied().flatten(), edge));
            if let (Some(third), Some(jumps)) = (third, b.jumps.get(name)) {
                if let Some(&j) = jumps.get(third) {
                    let fees = l.stop_share() + MAKER + TAKER;
                    size *= fees / (fees + j.max(0.0));
                }
            }
        }
        if row.risk_set {
            size *= scale(l);
        }
        out.lots.push(x);
        out.size.push(size);
        out.against.push(against);
    }
    out
}

/// The deposit dealt over the row's lots, every size times `by`.
fn trades<'a>(book: &'a Book, row: Row, by: f64) -> Vec<Trade<'a>> {
    granted(
        book.lots
            .iter()
            .zip(&book.size)
            .filter_map(|(l, &size)| {
                let size = (size * by).min(500.0);
                if size <= 0.0 {
                    return None;
                }
                let share = if row.risk_set { 0.5 } else { 0.0 };
                let quals = l.quals.iter().copied().take_while(|q| q.0 < l.t_out);
                Some(taking(l, size, l.lim, share, quals))
            })
            .collect(),
    )
}

/// The factor of every size at which the row's largest fall is `fall`, and the numbers there.
fn at_fall(c: &Cases, book: &Book, row: Row, fall: f64) -> (f64, Stats) {
    let mut by = 1.0;
    let mut best = (1.0, f64::INFINITY);
    for _ in 0..14 {
        let s = money::stats(c, &trades(book, row, by));
        if (s.fall - fall).abs() < best.1 {
            best = (by, (s.fall - fall).abs());
        }
        if s.fall <= 0.0 || (s.fall - fall).abs() < 0.05 {
            break;
        }
        by *= fall / s.fall;
    }
    (best.0, money::stats(c, &trades(book, row, best.0)))
}

fn named_rows() -> Vec<(String, Row)> {
    let exit = |exit| Row { exit, ..LIVE };
    let mut out = vec![
        ("live".to_string(), LIVE),
        ("e_x0_calibration".to_string(), exit(Exit::Resting(2))),
    ];
    // the longest wait has no row: the walk's books reach 2 s past the trigger for 592 of 2724 lots of October - December
    for (w, ms) in WAITS.iter().enumerate().take(WAITS.len() - 1) {
        out.push((format!("e_limit_stop_{ms}ms"), exit(Exit::Limit(0, w))));
    }
    for (o, off) in OFFSETS.iter().enumerate().skip(1) {
        let side = if *off > 0.0 { "better" } else { "worse" };
        out.push((
            format!("e_limit_{side}{}_100ms", off.abs() * 100.0),
            exit(Exit::Limit(o, 1)),
        ));
    }
    out.push(("e_spread_wide_limit_100ms".to_string(), exit(Exit::Spread)));
    for (k, name) in MARKS.iter().enumerate() {
        out.push((
            format!("a_size_by_{name}"),
            Row {
                size_by: Some(k),
                ..LIVE
            },
        ));
    }
    out.push(("b_resting_stop_ceiling".to_string(), exit(Exit::Resting(0))));
    out.push((
        "b_resting_stop_next_print".to_string(),
        exit(Exit::Resting(1)),
    ));
    out.push(("c_half_stop_jump".to_string(), exit(Exit::Half)));
    for (name, row) in [
        ("d_risk_set", LIVE),
        ("d_risk_set_e100", exit(Exit::Limit(0, 1))),
        ("d_risk_set_e_spread", exit(Exit::Spread)),
        (
            "d_risk_set_a_G",
            Row {
                size_by: Some(0),
                ..LIVE
            },
        ),
        ("d_risk_set_b_next", exit(Exit::Resting(1))),
        ("d_risk_set_c", exit(Exit::Half)),
    ] {
        out.push((
            name.to_string(),
            Row {
                risk_set: true,
                ..row
            },
        ));
    }
    out
}

/// Live's largest fall by set.
fn live_fall(c: &Cases, read: &[Read], b: &Borders, set: Set) -> f64 {
    let book = lots_of(c, read, b, LIVE, set, None);
    money::stats(c, &trades(&book, LIVE, 1.0)).fall
}

/// The trades of one side (0 = all).
fn side<'a>(all: &[Trade<'a>], sd: i8) -> Vec<Trade<'a>> {
    all.iter()
        .filter(|t| sd == 0 || t.l.sd == sd)
        .cloned()
        .collect()
}

pub fn rows(c: &Cases, read: &[Read], b: &Borders) -> String {
    let mut out = String::from(
        "set\twho\trow\tusd\tfall\tminus\ttrades\twon\tworst_usd\tmae_mean_pct\tmae_worst_pct\tfall_factor\tusd_at_fall\tfall_got\n",
    );
    for &(set, set_name) in &SETS {
        let target = live_fall(c, read, b, set);
        for (name, row) in named_rows() {
            let book = lots_of(c, read, b, row, set, None);
            let v = trades(&book, row, 1.0);
            let (factor, at) = at_fall(c, &book, row, target);
            let scaled = trades(&book, row, factor);
            let siren = lots_of(c, read, b, row, set, Some("SIRENUSDT"));
            let siren_v = trades(&siren, row, 1.0);
            let against = |lots: &Book| {
                let n = count(lots.against.len().max(1));
                let mean = lots.against.iter().sum::<f64>() / n;
                let worst = lots.against.iter().copied().fold(0.0, f64::max);
                (mean * 100.0, worst * 100.0)
            };
            let mut line = |who: &str, s: &Stats, mae: (f64, f64), f: &Stats| {
                let _ = writeln!(
                    out,
                    "{set_name}\t{who}\t{name}\t{:.1}\t{:.1}\t{:.1}\t{:.2}\t{:.1}\t{:.1}\t{:.3}\t{:.2}\t{factor:.3}\t{:.1}\t{:.1}",
                    s.usd,
                    s.fall,
                    s.minus,
                    s.trades,
                    s.won,
                    s.worst,
                    mae.0,
                    mae.1,
                    f.usd,
                    f.fall
                );
            };
            for (sd, who) in [(0i8, "all"), (1, "long"), (-1, "short")] {
                let s = money::stats(c, &side(&v, sd));
                let f = money::stats(c, &side(&scaled, sd));
                line(who, &s, against(&book), if sd == 0 { &at } else { &f });
            }
            let s = money::stats(c, &siren_v);
            line("SIRENUSDT", &s, against(&siren), &s);
        }
    }
    out
}

const ATTACKED: [&str; 5] = [
    "e_limit_stop_100ms",
    "e_spread_wide_limit_100ms",
    "a_size_by_G_gap",
    "b_resting_stop_next_print",
    "d_risk_set_e100",
];

pub fn attack(c: &Cases, read: &[Read], b: &Borders) -> String {
    let mut out = String::from(
        "set\trow\tat\tcut\tdiff_usd\tblock_lo\tblock_hi\tcoin_lo\tcoin_hi\tdiff_fall\tcoins_out\n",
    );
    for &(set, set_name) in &SETS {
        let target = live_fall(c, read, b, set);
        let live_book = lots_of(c, read, b, LIVE, set, None);
        for (name, row) in named_rows()
            .into_iter()
            .filter(|(n, _)| ATTACKED.contains(&n.as_str()))
        {
            let book = lots_of(c, read, b, row, set, None);
            for scaled in [false, true] {
                let factor = if scaled {
                    at_fall(c, &book, row, target).0
                } else {
                    1.0
                };
                let three: BTreeSet<String> =
                    carriers(&trades(&book, row, factor), &trades(&live_book, LIVE, 1.0));
                for cut in ["whole", "without_3_coins", "without_2_episodes"] {
                    let keep = |v: Vec<Trade<'_>>| -> Vec<usize> {
                        (0..v.len())
                            .filter(|&i| {
                                v.get(i).is_some_and(|t| match cut {
                                    "without_3_coins" => !three.contains(&t.l.coin),
                                    "without_2_episodes" => !episodes(t.l.t_in),
                                    _ => true,
                                })
                            })
                            .collect()
                    };
                    let mine = trades(&book, row, factor);
                    let was = trades(&live_book, LIVE, 1.0);
                    let mine: Vec<Trade<'_>> = keep(mine.clone())
                        .iter()
                        .filter_map(|&i| mine.get(i).cloned())
                        .collect();
                    let was: Vec<Trade<'_>> = keep(was.clone())
                        .iter()
                        .filter_map(|&i| was.get(i).cloned())
                        .collect();
                    let (a, z) = (money::stats(c, &mine), money::stats(c, &was));
                    let blocks = drawn(&diffs(c, &mine, &was, false), |t| t[0]);
                    let coins = drawn(&diffs(c, &mine, &was, true), |t| t[0]);
                    let _ = writeln!(
                        out,
                        "{set_name}\t{name}\t{}\t{cut}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{}",
                        if scaled { "live_fall" } else { "as_is" },
                        a.usd - z.usd,
                        blocks.0,
                        blocks.1,
                        coins.0,
                        coins.1,
                        a.fall - z.fall,
                        if cut == "without_3_coins" {
                            three.iter().cloned().collect::<Vec<_>>().join(",")
                        } else {
                            String::new()
                        }
                    );
                }
            }
        }
    }
    out
}
