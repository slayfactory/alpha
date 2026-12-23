//! `new-highs spot`: TK-1125, H-535 (PS-1544), steps 1-4 and 6 — the stick against the index. A blow of cell 1504 (every order of the passes), its lot, and the one-second stream: how far the futures ran
//! from the index, who comes to whom, whether the index had moved first, and what leaving or taking back by the index would have made. `--blind` stops before any R. Money is the lots' own, the only
//! new prices are our exits 4 ms after a row is known, at our side's print.

use super::bound::{beyond_pct, num, parse_candles};
use super::event::DAY_MS;
use super::spot_data::{
    constituents, lots, net_at, orders, way, without_own, Around, Index, Lot, Order, FLIGHT_MS,
    WEIGHT_UNKNOWN,
};
use super::spot_tables as tables;
use super::tables::bounds;
use super::wall_stream::{coin_day, Marks};
use crate::wickwalk::num::f64_from_i64;
use crate::wickwalk::tape::{CoinTape, ROOT};
use anyhow::{Context, Result};
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::PathBuf;

/// The part of the gap is read this long after the send, ms.
pub const AFTER_MS: [i64; 4] = [1_000, 5_000, 10_000, 60_000];
/// The part of the way is read this long after the blow (the gate of the old recording), ms.
pub const GATE_MS: [i64; 3] = [2_000, 5_000, 10_000];
/// `spot first` looks this far back, ms.
pub const BACK_MS: [i64; 2] = [10_000, 60_000];
/// The covered parts of the way an open lot is left at.
pub const LEVELS: [f64; 3] = [0.5, 0.75, 1.0];
/// A waiting order is taken back at this covered part.
const TAKE_BACK: f64 = 0.5;
/// A lot is `came` when it fills this long after the blow's first print, ms.
const LATE_MS: i64 = 1_000;
/// The path: from 10 s before the blow to 60 s after, a step of 500 ms.
pub const PATH_FROM_MS: i64 = -10_000;
pub const PATH_STEP_MS: i64 = 500;
pub const PATH_STEPS: usize = 141;
const EXTREME_WITHIN_MS: i64 = 120_000;

#[derive(clap::Args, Debug)]
pub struct SpotArgs {
    /// the `blow-orders.tsv` of the passes
    #[arg(long, num_args = 1..)]
    pub orders: Vec<PathBuf>,
    /// the lots of every contract, mended exits (`lots.tsv` of `book flight --lots`): the main sample
    #[arg(long)]
    pub lots: PathBuf,
    /// the lots of the fine price step: a row beside
    #[arg(long)]
    pub fine_lots: PathBuf,
    /// the compact mark files of `wall-fetch`
    #[arg(long)]
    pub mark: PathBuf,
    #[arg(long)]
    pub exinfo: PathBuf,
    /// today's index composition by coin
    #[arg(long)]
    pub constituents: PathBuf,
    #[arg(long, default_value = ROOT)]
    pub root: PathBuf,
    #[arg(long)]
    pub last_day: i64,
    #[arg(long)]
    pub out: PathBuf,
    /// the public one-minute index-price candles of the coin-days of the gate
    #[arg(long)]
    pub index_candles: PathBuf,
    /// coverage and correlations only, no R
    #[arg(long)]
    pub blind: bool,
}

/// One order with what the stream says at its times.
#[derive(Clone, Debug, Default)]
pub struct Seen {
    pub sym: String,
    pub phase: i64,
    pub sd: i8,
    pub t_blow: i64,
    pub t_order: i64,
    pub size: f64,
    /// the blow's way from the price before it to the extreme, %
    pub way: f64,
    /// how far the extreme stands past the index known at the send, the blow's way, %
    pub gap: Option<f64>,
    /// by `AFTER_MS`: the part of that gap the futures / the index closed
    pub closed: [(Option<f64>, Option<f64>); 4],
    /// by `GATE_MS` after the blow: the part of the blow's way the index went
    pub idx_part: [Option<f64>; 3],
    /// the part of the way the index shows in its first row after the extreme
    pub first_row: Option<f64>,
    /// by the half-second steps: the part of the way of the futures / the index
    pub path: Vec<(Option<f64>, Option<f64>)>,
    /// `spot first` by `BACK_MS`: (as it is, without the own futures)
    pub first: [(Option<f64>, Option<f64>); 2],
    /// the futures' way of the minute before, the blow's way, %
    pub minute: Option<f64>,
    /// the price before the blow over the index, %
    pub premium: Option<f64>,
    /// how far before the exchange's wall the extreme stands, %
    pub wall: Option<f64>,
    pub venues: Option<usize>,
    pub alpha: Option<f64>,
    pub filled: bool,
    pub main: Option<Trade>,
    pub fine: Option<Trade>,
}

/// One lot with its alternatives.
#[derive(Clone, Copy, Debug, Default)]
pub struct Trade {
    pub t_in: i64,
    pub t_out: i64,
    /// net over the stop's distance with the fees
    pub r: f64,
    pub usd: f64,
    pub net: f64,
    pub risk: f64,
    /// `spot came`: (as it is, without the own futures)
    pub came: (Option<f64>, Option<f64>),
    pub to_fill: f64,
    /// by `LEVELS`: the net of leaving at that covered part (`None` = the lot is as it was)
    pub left: [Option<f64>; 3],
    /// the net of leaving where our side's print meets the last known index
    pub target: Option<f64>,
    /// the order would have been taken back before this fill
    pub taken_back: bool,
    /// still open 2 s after the blow
    pub open_2s: bool,
}

/// What is read of one order, the lot aside.
struct Frame {
    i0: Option<f64>,
    f0: Option<f64>,
    way: f64,
    w: f64,
}

impl Frame {
    /// The part of the blow's way the index covered by `at`, without the own futures.
    fn covered(&self, a: &Around<'_>, sd: i8, at: i64) -> Option<f64> {
        let index = way(sd, self.i0?, a.index(at)?);
        let futures = way(sd, self.f0?, a.price(at)?);
        Some(without_own(index, futures, self.w) / self.way)
    }
}

fn trade(a: &Around<'_>, o: &Order, f: &Frame, lot: &Lot) -> Option<Trade> {
    let risk = (lot.p_in - lot.stop).abs() / lot.p_in + super::spot_data::FEES;
    if !(lot.p_in > 0.0 && lot.stop > 0.0 && risk > 0.0) {
        return None;
    }
    let mut x = Trade {
        t_in: lot.t_in,
        t_out: lot.t_out,
        r: lot.net / risk,
        usd: lot.usd,
        net: lot.net,
        risk,
        to_fill: f64_from_i64(lot.t_in - o.t_blow),
        open_2s: lot.t_out > o.t_blow + 2_000 && lot.t_in <= o.t_blow + 2_000,
        ..Trade::default()
    };
    // `came`: what the index closed of the gap at the send by the last row known before a late fill
    if lot.t_in - o.t_blow > LATE_MS {
        if let (Some(is), Some(fs), Some(it), Some(ft)) = (
            a.index(o.t_order),
            a.price(o.t_order),
            a.index(lot.t_in),
            a.price(lot.t_in - 1),
        ) {
            let gap = way(o.sd, is, o.e);
            if gap > 0.0 {
                let index = way(o.sd, is, it);
                let futures = way(o.sd, fs, ft);
                x.came = (
                    Some(index / gap),
                    Some(without_own(index, futures, f.w) / gap),
                );
            }
        }
    }
    for (slot, level) in x.left.iter_mut().zip(LEVELS) {
        let first = a
            .known_in(lot.t_in, lot.t_out)
            .find(|&k| f.covered(a, o.sd, k).is_some_and(|c| c >= level));
        *slot = first
            .and_then(|k| a.exit_from(k, lot.t_out, o.sd))
            .map(|(_, p)| net_at(o.sd, lot.p_in, p));
    }
    x.taken_back = a
        .known_in(o.t_order, lot.t_in - FLIGHT_MS)
        .any(|k| f.covered(a, o.sd, k).is_some_and(|c| c >= TAKE_BACK));
    // the target: our side's print at or past the index known then
    let from = a.t.partition_point(|&t| t <= lot.t_in);
    x.target =
        a.t.iter()
            .zip(&a.p)
            .zip(&a.bm)
            .skip(from)
            .take_while(|((&t, _), _)| t < lot.t_out)
            .find(|((&t, &p), &bm)| {
                bm == (o.sd > 0) && a.index(t).is_some_and(|i| f64::from(o.sd) * (p - i) >= 0.0)
            })
            .map(|((_, &p), _)| net_at(o.sd, lot.p_in, p));
    Some(x)
}

fn seen(a: &Around<'_>, o: &Order, index: Option<&Index>, bound: Option<f64>) -> Seen {
    let f = Frame {
        i0: a.index(o.t_blow),
        f0: a.price(o.t_blow - 1),
        way: way(o.sd, o.ref_px, o.e),
        w: index.and_then(|x| x.own).unwrap_or(WEIGHT_UNKNOWN),
    };
    let part = |from: Option<f64>, to: Option<f64>| Some(way(o.sd, from?, to?) / f.way);
    let mut out = Seen {
        sym: o.sym.clone(),
        phase: o.phase,
        sd: o.sd,
        t_blow: o.t_blow,
        t_order: o.t_order,
        size: o.size,
        way: f.way,
        venues: index.map(|x| x.venues),
        alpha: index.map(|x| x.alpha),
        minute: a
            .price(o.t_blow - 60_000)
            .zip(f.f0)
            .map(|(x, y)| way(o.sd, x, y)),
        premium: f.i0.zip(f.f0).map(|(i, p)| (p - i) / i * 100.0),
        wall: bound
            .zip(a.mark(o.t_order))
            .map(|(b, m)| -beyond_pct(o.e, m, b, o.sd)),
        ..Seen::default()
    };
    if let Some(is) = a.index(o.t_order) {
        // plus = the extreme lies past the index, the blow's way
        let gap = way(o.sd, is, o.e);
        out.gap = Some(gap);
        if gap > 0.0 {
            out.closed = AFTER_MS.map(|h| {
                let t = o.t_order + h;
                (
                    a.price(t).map(|p| (p - o.e) / (is - o.e)),
                    a.index(t).map(|i| (i - is) / (o.e - is)),
                )
            });
        }
    }
    out.idx_part = GATE_MS.map(|h| part(f.i0, a.index(o.t_blow + h)));
    let t_e =
        a.t.iter()
            .zip(&a.p)
            .skip(a.t.partition_point(|&t| t < o.t_blow))
            .take_while(|(&t, _)| t <= o.t_blow + EXTREME_WITHIN_MS)
            .find(|(_, &p)| (p - o.e).abs() < o.e * 1e-9)
            .map(|(&t, _)| t);
    out.first_row = t_e.and_then(|t| {
        let i = a.marks.t.partition_point(|&s| s < t);
        let stamp = *a.marks.t.get(i)?;
        let value = f64_from_i64(*a.marks.index.get(i)?) / 1e8;
        (stamp - t <= 2_000).then_some(())?;
        part(f.i0, Some(value))
    });
    out.path = (0..PATH_STEPS)
        .map(|k| {
            let t = o.t_blow + PATH_FROM_MS + PATH_STEP_MS * i64::try_from(k).unwrap_or(i64::MAX);
            (part(f.f0, a.price(t)), part(f.i0, a.index(t)))
        })
        .collect();
    let mut first = [(None, None); 2];
    for (slot, back) in first.iter_mut().zip(BACK_MS) {
        if let (Some(i_then), Some(i0), Some(f_then), Some(f0)) = (
            a.index(o.t_blow - back),
            f.i0,
            a.price(o.t_blow - back),
            f.f0,
        ) {
            let index = way(o.sd, i_then, i0);
            let futures = way(o.sd, f_then, f0);
            *slot = (
                Some((index - futures) / f.way),
                Some((without_own(index, futures, f.w) - futures) / f.way),
            );
        }
    }
    out.first = first;
    out
}

type Lots = HashMap<(String, i64, i8, i64), Lot>;

fn read(a: &SpotArgs, list: &[Order], main: &Lots, fine: &Lots) -> Result<Vec<Seen>> {
    let index = constituents(&a.constituents)?;
    let bounds = bounds(&a.exinfo)?;
    let mut held: Option<(String, Marks, CoinTape)> = None;
    let mut out = Vec::with_capacity(list.len());
    for o in list {
        if held.as_ref().is_none_or(|h| h.0 != o.sym) {
            held = Some((
                o.sym.clone(),
                Marks::load(&a.mark, &o.sym)?,
                CoinTape::with_last_day(&a.root, &o.sym, a.last_day),
            ));
        }
        let Some((_, marks, tape)) = held.as_mut() else {
            continue;
        };
        let key = (o.sym.clone(), o.phase, o.sd, o.t_gone);
        let (m, n) = (main.get(&key), fine.get(&key));
        let last = m
            .iter()
            .chain(n.iter())
            .map(|l| l.t_out)
            .max()
            .unwrap_or(0)
            .max(o.t_order + 61_000);
        let around = Around::read(tape, marks, o.t_blow - 62_000, last);
        let mut s = seen(&around, o, index.get(&o.sym), bounds.get(&o.sym).copied());
        s.filled = m.is_some();
        let f = Frame {
            i0: around.index(o.t_blow),
            f0: around.price(o.t_blow - 1),
            way: s.way,
            w: index
                .get(&o.sym)
                .and_then(|x| x.own)
                .unwrap_or(WEIGHT_UNKNOWN),
        };
        s.main = m.and_then(|l| trade(&around, o, &f, l));
        s.fine = n.and_then(|l| trade(&around, o, &f, l));
        out.push(s);
    }
    Ok(out)
}

/// The rows of the five lots by hand: `POWERUSDT` 11 Dec and the four the three-quarters rule moves most.
fn cases(list: &[Seen]) -> String {
    let moved = |s: &&Seen| {
        s.main.map_or(0.0, |x| {
            x.left
                .get(1)
                .copied()
                .flatten()
                .map_or(0.0, |n| ((n - x.net) / x.risk).abs())
        })
    };
    let mut rest: Vec<&Seen> = list
        .iter()
        .filter(|s| s.phase == 0 && s.main.is_some())
        .collect();
    rest.sort_by(|a, b| moved(b).total_cmp(&moved(a)));
    let mut picked: Vec<&Seen> = list
        .iter()
        .filter(|s| {
            s.phase == 0
                && s.sym == "POWERUSDT"
                && (1_796_984_724_000..1_796_984_725_000).contains(&s.t_blow)
        })
        .collect();
    for s in rest {
        if picked.len() >= 5 {
            break;
        }
        if !picked
            .iter()
            .any(|p| p.sym == s.sym && p.t_blow == s.t_blow)
        {
            picked.push(s);
        }
    }
    let mut out = String::from(
        "sym\tsd\tt_blow\tt_order\tt_in\tt_out\tway_pct\tgap_pct\tfirst10_ex\tcame_ex\tr_live\tr_left_0.75\tr_target\ttaken_back\n",
    );
    for s in picked {
        let x = s.main.unwrap_or_default();
        let r = |n: Option<f64>| num(s.main.and(n).map(|n| n / x.risk));
        let _ = writeln!(
            out,
            "{}\t{}\t{}\t{}\t{}\t{}\t{:.3}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            s.sym,
            s.sd,
            s.t_blow,
            s.t_order,
            x.t_in,
            x.t_out,
            s.way,
            num(s.gap),
            num(s.first.first().and_then(|p| p.1)),
            num(x.came.1),
            num(s.main.map(|x| x.r)),
            r(x.left.get(1).copied().flatten()),
            r(x.target),
            x.taken_back
        );
    }
    out
}

/// The stream's last index row of each minute against the public minute's close, over the coin-days of `--index-candles`.
fn gate(a: &SpotArgs) -> Result<String> {
    let mut off: Vec<f64> = Vec::new();
    let mut days = 0;
    for entry in std::fs::read_dir(&a.index_candles).context("index candles")? {
        let path = entry?.path();
        let Some((sym, day)) = path.file_name().and_then(|x| x.to_str()).and_then(coin_day) else {
            continue;
        };
        let mut candles = HashMap::new();
        parse_candles(&std::fs::read_to_string(&path)?, &mut candles);
        let marks = Marks::load(&a.mark, &sym)?;
        let before = off.len();
        for m in day * 1_440..(day + 1) * 1_440 {
            let Some(c) = candles.get(&m) else { continue };
            let Some(i) = marks.last((m + 1) * 60_000 - 1) else {
                continue;
            };
            let (Some(&t), Some(&x)) = (marks.t.get(i), marks.index.get(i)) else {
                continue;
            };
            if t >= m * 60_000 {
                off.push((f64_from_i64(x) / 1e8 - c.close).abs() / c.close * 100.0);
            }
        }
        days += usize::from(off.len() > before);
    }
    let over = |x: f64| off.iter().filter(|&&v| v > x).count();
    Ok(format!(
        "coin_days\t{days}\nminutes\t{}\nequal\t{}\nover_0.01pct\t{}\nover_0.1pct\t{}\nmax_off_pct\t{:.4}\n",
        off.len(),
        off.len() - over(1e-6),
        over(0.01),
        over(0.1),
        off.iter().copied().fold(0.0, f64::max)
    ))
}

pub fn run(a: &SpotArgs) -> Result<()> {
    let list = orders(&a.orders)?;
    let (main, fine) = (lots(&a.lots)?, lots(&a.fine_lots)?);
    let seen = read(a, &list, &main, &fine)?;
    std::fs::create_dir_all(&a.out).context("out dir")?;
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    counts.insert("orders", list.len());
    counts.insert("lots_main_in_file", main.len());
    counts.insert("lots_fine_in_file", fine.len());
    counts.insert(
        "lots_main_joined",
        seen.iter().filter(|s| s.main.is_some()).count(),
    );
    counts.insert(
        "lots_fine_joined",
        seen.iter().filter(|s| s.fine.is_some()).count(),
    );
    counts.insert(
        "index_at_send",
        seen.iter().filter(|s| s.gap.is_some()).count(),
    );
    counts.insert(
        "gap_above_0",
        seen.iter()
            .filter(|s| s.gap.is_some_and(|g| g > 0.0))
            .count(),
    );
    counts.insert(
        "days",
        seen.iter()
            .map(|s| s.t_blow.div_euclid(DAY_MS))
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
    );
    let mut text = String::new();
    for (k, v) in &counts {
        let _ = writeln!(text, "{k}\t{v}");
    }
    let mut files = vec![
        ("counts", text.clone()),
        ("gate", gate(a)?),
        ("data", tables::data(&seen)),
        ("gap", tables::gap(&seen)),
        ("path", tables::path(&seen)),
        ("blind", tables::blind(&seen)),
    ];
    if !a.blind {
        files.push(("tests", tables::tests(&seen)));
        files.push(("rows", tables::rows(&seen)));
        files.push(("open", tables::open(&seen)));
        files.push(("cases", cases(&seen)));
    }
    for (name, body) in files {
        std::fs::write(a.out.join(format!("spot-{name}.tsv")), body)?;
    }
    print!("{text}");
    Ok(())
}
