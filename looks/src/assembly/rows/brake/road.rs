//! H-635's switch-off line at the road of an order (`kb/task/TK-1125/launch.md`): version 4 under the launch brake on the stored
//! 4, 6 and 8 ms lots. How often a line «from the 20th lot won < slope x lots - 13.6, or a fall over F %», looked at after every
//! closed piece, calls a sound robot within 300 lots, and how soon it calls one that gets half of the fast fills.
//!
//! The rule of the two moved numbers, written before any count: at 6 ms, both ranges together, each of the two lines alone calls
//! the same share s of sound histories; the largest s at which the two together call at most 1 in 20.

use std::fmt::Write as _;

use alpha::wickentry::tape::DAY_MS;
use anyhow::{ensure, Context, Result};
use chrono::Datelike;
use sitecount::brake::LAUNCH;

use super::super::super::read::Range;
use super::super::super::{Args, Span};
use super::sim::{deal, Lot1, Rule, FULL};
use super::{book, count, on_threads, rng, total, Book, BLOCK, DEPOSIT};
use crate::assembly::levers::Rng;
use crate::fastturn::load;

/// The roads read, and version 4's cell of each (H-623's stored lots).
pub const CELLS: [(i64, u32); 3] = [(4, 8504), (6, 8506), (8, 8508)];
const HISTORIES: usize = 4_000;
/// The line is judged over this many lots; a robot that is not sound is followed further.
const JUDGED: usize = 300;
const FOLLOWED: usize = 1_000;
const FROM_LOT: usize = 20;
/// The line as `brake.md` has it: the slope of the won line, its offset, the fall in % of the deposit.
const SLOPE: f64 = 0.575;
const OFFSET: f64 = 13.6;
const FALL: f64 = 7.5;
/// A fast fill: at most this many ms after the order's arrival.
const FAST_MS: i64 = 4;
const NEVER: usize = usize::MAX;

/// A lot as a history takes it.
struct Kept {
    /// a fill in the first 4 ms whose full-size result is above zero
    fast_win: bool,
}

/// One range's lots of one grid: what is dealt, and the 3-day blocks with the time each starts at.
struct Pool {
    lots: Vec<Lot1>,
    kept: Vec<Kept>,
    blocks: Vec<(i64, Vec<usize>)>,
    days: usize,
}

fn pool(b: &Book<'_>, grid: usize, span: &Span) -> Result<Pool> {
    let g = b.grids.get(grid).context("a grid")?;
    let first = load::day_of(span.from);
    let days = usize::try_from(load::day_of(span.to) - first + 1)?;
    let kept =
        g.at.iter()
            .zip(&g.lots)
            .map(|(&i, l)| {
                let p = b.prep.get(i).context("a lot")?;
                let pnl: f64 = l.at.first().context("a size")?.1.iter().map(|x| x.2).sum();
                Ok(Kept {
                    fast_win: p.lot.t_in - p.lot.t_arrive <= FAST_MS && pnl > 0.0,
                })
            })
            .collect::<Result<Vec<_>>>()?;
    let blocks = g
        .blocks
        .iter()
        .enumerate()
        .map(|(k, v)| {
            let start = (first + i64::try_from(k).unwrap_or(0) * BLOCK) * DAY_MS;
            (start, v.clone())
        })
        .collect();
    Ok(Pool {
        lots: g.lots.clone(),
        kept,
        blocks,
        days,
    })
}

/// One closed piece of a history: its time, $, and on a lot's last piece whether the lot won.
#[derive(Clone, Copy)]
struct Piece {
    t: i64,
    pnl: f64,
    last: Option<bool>,
}

/// The pieces in time order of the lots the deposit took.
fn pieces(lots: &[Lot1], order: &[(usize, i64)]) -> Vec<Piece> {
    let dealt = deal(lots, order.iter().copied(), &Rule::At(LAUNCH), &[], true);
    let mut out = Vec::new();
    let mut taken = dealt.took.iter().peekable();
    // `took` is a subsequence of `order`
    for &(i, shift) in order {
        let Some(&&(k, size)) = taken.peek() else {
            break;
        };
        if k != i {
            continue;
        }
        taken.next();
        let Some((_, at)) = lots.get(i).and_then(|l| l.at.get(size)) else {
            continue;
        };
        let won = at.iter().map(|x| x.2).sum::<f64>() > 0.0;
        let end = at.iter().map(|x| x.0).max();
        let mut closed = false;
        for &(t, _, pnl) in at {
            let last = (!closed && Some(t) == end).then_some(won);
            closed |= last.is_some();
            out.push(Piece {
                t: t + shift,
                pnl,
                last,
            });
        }
    }
    out.sort_by(|a, b| a.t.cmp(&b.t).then_with(|| a.pnl.total_cmp(&b.pnl)));
    out
}

/// After a piece: lots closed, won among them, and the fall from the peak, % of the deposit.
#[derive(Clone, Copy)]
struct Seen {
    lots: usize,
    won: usize,
    fall: f64,
}

/// A history as a line looks at it: from the 20th lot, up to `upto` lots.
fn seen(pieces: &[Piece], upto: usize) -> Vec<Seen> {
    let (mut sum, mut peak) = (0.0_f64, 0.0_f64);
    let (mut lots, mut won) = (0, 0);
    let mut out = Vec::with_capacity(pieces.len());
    for p in pieces {
        sum += p.pnl;
        peak = peak.max(sum);
        if let Some(w) = p.last {
            lots += 1;
            won += usize::from(w);
        }
        if lots > upto {
            break;
        }
        if lots >= FROM_LOT {
            out.push(Seen {
                lots,
                won,
                fall: 100.0 * (peak - sum) / DEPOSIT,
            });
        }
    }
    out
}

/// The lot at which the won line is first crossed.
fn by_won(h: &[Seen], slope: f64) -> usize {
    h.iter()
        .find(|s| count(s.won) < slope * count(s.lots) - OFFSET)
        .map_or(NEVER, |s| s.lots)
}

/// The lot at which the fall line is first crossed.
fn by_fall(h: &[Seen], fall: f64) -> usize {
    h.iter()
        .find(|s| s.fall > fall + 1e-9)
        .map_or(NEVER, |s| s.lots)
}

#[derive(Clone, Copy)]
struct Line {
    slope: f64,
    fall: f64,
}

impl Line {
    fn first(self, h: &[Seen]) -> usize {
        by_won(h, self.slope).min(by_fall(h, self.fall))
    }
}

/// One redraw: blocks of the ranges, a range by its days, until more than `lots` lots stand; `half` = each fast winner is missed
/// with a half.
fn history(pools: &[&Pool], half: bool, lots: usize, draw: usize) -> Vec<Seen> {
    let mut r: Rng = rng(draw);
    let mut miss: Rng = rng(draw + 7_000_000);
    let days: usize = pools.iter().map(|p| p.days).sum();
    let mut all: Vec<Lot1> = Vec::new();
    let mut order = Vec::new();
    let (mut place, mut tries) = (0_i64, 0);
    // a tenth over: the deposit refuses some
    while order.len() < lots + lots / 10 + 10 && tries < 100_000 {
        tries += 1;
        let mut x = r.below(days);
        let Some(p) = pools.iter().find(|p| {
            if x < p.days {
                true
            } else {
                x -= p.days;
                false
            }
        }) else {
            break;
        };
        let Some((start, block)) = p.blocks.get(r.below(p.blocks.len())) else {
            break;
        };
        let shift = place * BLOCK * DAY_MS - start;
        for &k in block {
            let (Some(l), Some(kept)) = (p.lots.get(k), p.kept.get(k)) else {
                continue;
            };
            if half && kept.fast_win && miss.below(2) == 0 {
                continue;
            }
            order.push((all.len(), shift));
            all.push(l.clone());
        }
        place += 1;
    }
    seen(&pieces(&all, &order), lots)
}

/// The share of histories called within `lots` lots, %.
fn called(first: &[usize], lots: usize) -> f64 {
    100.0 * count(first.iter().filter(|&&n| n <= lots).count()) / count(first.len().max(1))
}

/// The lot by which `tenths` in ten of the histories are called; `None` = not within those followed.
fn by_which(first: &[usize], tenths: usize) -> String {
    let mut v = first.to_vec();
    v.sort_unstable();
    let at = (v.len() * tenths).div_ceil(10).saturating_sub(1);
    match v.get(at) {
        Some(&n) if n != NEVER => n.to_string(),
        _ => format!("> {FOLLOWED}"),
    }
}

/// The slope (step 0.001) and the fall (step 0.1) at which each line alone calls at most `s` % of the sound histories; the
/// histories are the four grids', each grid's share counted apart and meaned.
fn alone(sound: &[Vec<Vec<Seen>>], s: f64) -> Line {
    let rate = |line: &dyn Fn(&[Seen]) -> usize| {
        sound
            .iter()
            .map(|g| {
                let first: Vec<usize> = g.iter().map(|h| line(h)).collect();
                called(&first, JUDGED)
            })
            .sum::<f64>()
            / count(sound.len().max(1))
    };
    let mut slope = 0.650;
    while slope > 0.300 && rate(&|h| by_won(h, slope)) > s {
        slope -= 0.001;
    }
    let mut fall = 5.0;
    while fall < 30.0 && rate(&|h| by_fall(h, fall)) > s {
        fall += 0.1;
    }
    Line { slope, fall }
}

/// The line of the rule in this module's head on these sound histories: each alone calls the same share, the two together at
/// most 1 in 20; then rounded as a robot holds it, the slope down and the fall up.
fn calibrated(sound: &[Vec<Vec<Seen>>], name: &str) -> Line {
    let (mut low, mut high) = (0.0_f64, 5.0_f64);
    for _ in 0..20 {
        let s = f64::midpoint(low, high);
        let line = alone(sound, s);
        if mean(sound, |h| line.first(h), JUDGED).0 <= 5.0 {
            low = s;
        } else {
            high = s;
        }
    }
    let exact = alone(sound, low);
    let found = Line {
        slope: (exact.slope * 200.0 + 1e-6).floor() / 200.0,
        fall: (exact.fall * 10.0 - 1e-6).ceil() / 10.0,
    };
    println!(
        "found\t{name}\teach alone {low:.2} %\tslope {:.3} (exact {:.3})\tfall {:.1} (exact {:.1})",
        found.slope, exact.slope, found.fall, exact.fall
    );
    found
}

fn mean(grids: &[Vec<Vec<Seen>>], f: impl Fn(&[Seen]) -> usize, lots: usize) -> (f64, f64, f64) {
    let shares: Vec<f64> = grids
        .iter()
        .map(|g| {
            let first: Vec<usize> = g.iter().map(|h| f(h)).collect();
            called(&first, lots)
        })
        .collect();
    let lo = shares.iter().copied().fold(f64::INFINITY, f64::min);
    let hi = shares.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    (
        shares.iter().sum::<f64>() / count(shares.len().max(1)),
        lo,
        hi,
    )
}

/// The gates: version 4's $ without and with the brake, a range and a road (`brake.md`, `small-sticks.md`).
fn asked(flight: i64, month: u32) -> Result<(f64, f64)> {
    Ok(match (flight, month) {
        (4, 2) => (4_608.0, 4_366.0),
        (4, 10) => (1_477.0, 1_372.0),
        (6, 2) => (3_789.0, 3_468.0),
        (6, 10) => (1_011.0, 846.0),
        (8, 2) => (2_802.0, 2_348.0),
        (8, 10) => (830.0, 694.0),
        _ => anyhow::bail!("no gate for {flight} ms from month {month}"),
    })
}

/// The ladder's live count (`launch.md`): every order at `FLAT` $, on the 6 ms lots. Days until the 30th fast winning lot
/// (from every start the range holds 30 of them after), and what such an order lost on the stored lots: the worst lot, the
/// worst 14 days, the mean of 14 days.
fn live(names: &[String], roads: &[(i64, Vec<Vec<Pool>>)]) -> Result<String> {
    const FLAT: f64 = 15.0;
    const WANTED: usize = 30;
    let mut out = String::from(
        "range\tgrid\tdays\tlots\tfast_wins\tdays_to_30_median\tdays_to_30_most\tworst_lot_usd\tworst_14_days_usd\tmean_14_days_usd\n",
    );
    let six = &roads.iter().find(|r| r.0 == 6).context("6 ms")?.1;
    for (name, grids) in names.iter().zip(six) {
        for (g, p) in grids.iter().enumerate() {
            let mut lots: Vec<(i64, f64, bool)> = p
                .lots
                .iter()
                .zip(&p.kept)
                .map(|(l, k)| {
                    let pnl: f64 = l.at.first().map_or(0.0, |x| x.1.iter().map(|y| y.2).sum());
                    (l.send, FLAT * pnl / l.size, k.fast_win)
                })
                .collect();
            lots.sort_by_key(|l| l.0);
            let wins: Vec<i64> = lots.iter().filter(|l| l.2).map(|l| l.0).collect();
            let mut waits: Vec<f64> = wins
                .windows(WANTED + 1)
                .filter_map(|w| Some(count_ms(w.last()? - w.first()?)))
                .collect();
            waits.sort_by(f64::total_cmp);
            let worst = lots.iter().map(|l| l.1).fold(0.0, f64::min);
            let (mut sum, mut from, mut low) = (0.0, 0, 0.0_f64);
            for (i, l) in lots.iter().enumerate() {
                sum += l.1;
                while lots.get(from).is_some_and(|x| l.0 - x.0 > 14 * DAY_MS) && from < i {
                    sum -= lots.get(from).map_or(0.0, |x| x.1);
                    from += 1;
                }
                low = low.min(sum);
            }
            let mean = lots.iter().map(|l| l.1).sum::<f64>() * 14.0 / count(p.days.max(1));
            let _ = writeln!(
                out,
                "{name}\t{g}\t{}\t{}\t{}\t{:.1}\t{:.1}\t{worst:.2}\t{low:.2}\t{mean:.2}",
                p.days,
                lots.len(),
                wins.len(),
                waits.get(waits.len() / 2).copied().unwrap_or(f64::NAN),
                waits.last().copied().unwrap_or(f64::NAN),
            );
        }
    }
    Ok(out)
}

/// ms as days.
fn count_ms(ms: i64) -> f64 {
    alpha::wickwalk::num::f64_from_i64(ms) / alpha::wickwalk::num::f64_from_i64(DAY_MS)
}

pub(in crate::assembly) fn run(a: &Args, spans: &[Span], ranges: &[Range]) -> Result<()> {
    ensure!(ranges.len() == 2, "--brake-road: two ranges");
    // a road: a range, a grid
    let mut roads: Vec<(i64, Vec<Vec<Pool>>)> = Vec::new();
    for (flight, _) in CELLS {
        let mut by_range = Vec::new();
        for (span, r) in spans.iter().zip(ranges) {
            let b = book(span, r, flight, &[1.0, 0.5, 0.25])?;
            let flat: Vec<_> = b
                .grids
                .iter()
                .map(|g| super::real(g, &Rule::Flat(FULL)))
                .collect();
            let braked: Vec<_> = b
                .grids
                .iter()
                .map(|g| super::real(g, &Rule::At(LAUNCH)))
                .collect();
            let (flat, braked) = (total(&flat), total(&braked));
            let (want_flat, want_braked) = asked(flight, span.from.month())?;
            println!(
                "gate\t{}\t{flight} ms\tflat {flat:.1} (page {want_flat})\tbraked {braked:.1} (page {want_braked})",
                b.name
            );
            ensure!(
                (flat - want_flat).abs() < 1.5 && (braked - want_braked).abs() < 2.5,
                "{} at {flight} ms: the gate does not hold",
                b.name
            );
            by_range.push(
                (0..b.grids.len())
                    .map(|g| pool(&b, g, span))
                    .collect::<Result<Vec<_>>>()?,
            );
        }
        roads.push((flight, by_range));
    }
    let names = [
        ranges.first().context("a range")?.name.clone(),
        ranges.get(1).context("a range")?.name.clone(),
    ];
    let pools_of: [(&str, Vec<usize>); 3] = [
        ("both", vec![0, 1]),
        (names[0].as_str(), vec![0]),
        (names[1].as_str(), vec![1]),
    ];
    // a road, a range choice, a robot, a grid, a history
    let histories = |flight: i64, of: &[usize], half: bool| -> Result<Vec<Vec<Vec<Seen>>>> {
        let by_range = &roads.iter().find(|r| r.0 == flight).context("a road")?.1;
        let lots = if half { FOLLOWED } else { JUDGED };
        (0..4)
            .map(|g| {
                let pools: Vec<&Pool> =
                    of.iter().filter_map(|&i| by_range.get(i)?.get(g)).collect();
                on_threads(a.threads, HISTORIES, |d| {
                    history(&pools, half, lots, d + g * HISTORIES)
                })
            })
            .collect()
    };

    // the two numbers, by the rule, from the sound robot at 6 ms: on both ranges, and on the second alone
    let found = calibrated(&histories(6, &[0, 1], false)?, "both ranges");
    let second = calibrated(&histories(6, &[1], false)?, "the second range alone");
    let present = Line {
        slope: SLOPE,
        fall: FALL,
    };
    let lines = [
        ("present 0.575 / 7.5", present),
        (
            "present won, fall alone moved",
            Line {
                slope: SLOPE,
                fall: found.fall,
            },
        ),
        ("found", found),
        ("second range alone", second),
    ];

    let mut table = String::from(
        "pool\troad\trobot\tline\tslope\tfall_pct\tlots\tcalled_pct\tgrid_low\tgrid_high\twon_line_alone_pct\tfall_line_alone_pct\n",
    );
    let mut soon = String::from(
        "pool\troad\tline\tcalled_at_50\tat_100\tat_150\tat_300\tat_600\tlot_of_half\tlot_of_80\n",
    );
    for (name, of) in &pools_of {
        for (flight, _) in CELLS {
            for half in [false, true] {
                let h = histories(flight, of, half)?;
                let robot = if half {
                    "half of the fast fills"
                } else {
                    "sound"
                };
                for (label, line) in lines {
                    for lots in [50, 100, 200, JUDGED] {
                        let (all, lo, hi) = mean(&h, |x| line.first(x), lots);
                        let won = mean(&h, |x| by_won(x, line.slope), lots).0;
                        let fall = mean(&h, |x| by_fall(x, line.fall), lots).0;
                        let _ = writeln!(
                            table,
                            "{name}\t{flight}\t{robot}\t{label}\t{:.3}\t{:.1}\t{lots}\t{all:.1}\t{lo:.1}\t{hi:.1}\t{won:.1}\t{fall:.1}",
                            line.slope, line.fall
                        );
                    }
                    if half {
                        let first: Vec<usize> = h.iter().flatten().map(|x| line.first(x)).collect();
                        let _ = writeln!(
                            soon,
                            "{name}\t{flight}\t{label}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{}\t{}",
                            called(&first, 50),
                            called(&first, 100),
                            called(&first, 150),
                            called(&first, 300),
                            called(&first, 600),
                            by_which(&first, 5),
                            by_which(&first, 8)
                        );
                    }
                }
            }
        }
    }

    // the stored path itself, from the range's first order
    let mut path = String::from(
        "range\troad\tline\tgrid\tlots\twon_pct\tlargest_fall_pct\tfirst_lot_in_300\tfirst_lot_whole_range\n",
    );
    for (flight, by_range) in &roads {
        for (name, grids) in names.iter().zip(by_range) {
            for (g, p) in grids.iter().enumerate() {
                let order: Vec<(usize, i64)> = (0..p.lots.len()).map(|k| (k, 0)).collect();
                let h = seen(&pieces(&p.lots, &order), NEVER - 1);
                let end = h.last().context("under 20 lots")?;
                let deepest = h.iter().map(|x| x.fall).fold(0.0, f64::max);
                for (label, line) in lines {
                    let at = line.first(&h);
                    let _ = writeln!(
                        path,
                        "{name}\t{flight}\t{label}\t{g}\t{}\t{:.1}\t{deepest:.1}\t{}\t{}",
                        end.lots,
                        100.0 * count(end.won) / count(end.lots),
                        if at <= JUDGED {
                            at.to_string()
                        } else {
                            String::from("-")
                        },
                        if at == NEVER {
                            String::from("-")
                        } else {
                            at.to_string()
                        },
                    );
                }
            }
        }
    }
    let live = live(&names, &roads)?;
    let quota = super::quota::table(spans, &names, CELLS[1].1)?;
    for (file, body) in [
        ("road-quota.tsv", &quota),
        ("road-live.tsv", &live),
        ("road-called.tsv", &table),
        ("road-soon.tsv", &soon),
        ("road-path.tsv", &path),
    ] {
        let at = a.out.join(file);
        std::fs::write(&at, body).with_context(|| at.display().to_string())?;
    }
    Ok(())
}
