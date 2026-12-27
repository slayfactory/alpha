//! H-605 (`kb/task/TK-1125/push-at-fill.md`): does the push still run when a late fill comes. Six marks of the prints before the
//! moment a cancel could still leave, on the stored lots of H-602; with `--rule` the one cancel rule of the page.
//!
//! Owner: «либо не входили с лимитками там, где палка ещё летит» · «таймер мне совсем не нравится»

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use alpha::wickentry::tape::CoinTape;
use alpha::wickwalk::num::f64_from_i64;
use anyhow::{anyhow, Context, Result};

use super::attack::{block, dropped, size_bin, within, Rng};
use super::load::Cases;
use super::money::{self, count, in_set, Pick, Set, R_USD, SETS};
use super::z;
use crate::riskset::money::{band, Trade};

/// A lot filled this long after the blow or later is late, ms.
pub const LATE: i64 = 50;
/// The moments a mark is read at, ms before the fill; the first is the main one.
pub const AHEAD: [(i64, &str); 3] = [(4, "fill-4"), (10, "fill-10"), (0, "fill")];
/// The marks; the first is the main one. `true` = the thesis says a high value is the worse one.
pub const MARKS: [(&str, bool); 6] = [
    ("A100", true),
    ("A20", true),
    ("A300", true),
    ("Q", false),
    ("V", true),
    ("M", true),
];
/// The window of the main mark, ms.
const MAIN_WINDOW: i64 = 100;
/// The flight of the cancel, ms.
const FLIGHT: i64 = 4;
const BOOT: usize = 4_000;

/// The prints of a coin around one lot, in time order.
#[derive(Default)]
pub struct Prints {
    pub t: Vec<i64>,
    pub p: Vec<f64>,
    pub usd: Vec<f64>,
    /// the buyer was the maker: a taker's sell
    pub bm: Vec<bool>,
}

/// The six marks of a lot at one moment; `None` = no print to say it by.
pub type Six = [Option<f64>; 6];

impl Prints {
    /// A taker's trade in the blow's direction, against our side `sd` (+1 long).
    fn against(&self, i: usize, sd: i8) -> bool {
        self.bm.get(i).is_some_and(|&bm| bm == (sd > 0))
    }

    fn usd_of(&self, from: usize, to: usize) -> f64 {
        self.usd.get(from..to).map_or(0.0, |v| v.iter().sum())
    }

    /// The share of the $ against us among the prints of `[at - window, at)`.
    fn share(&self, sd: i8, window: i64, at: i64) -> Option<f64> {
        let from = self.t.partition_point(|&x| x < at - window);
        let to = self.t.partition_point(|&x| x < at);
        let all = self.usd_of(from, to);
        let ours: f64 = (from..to)
            .filter(|&i| self.against(i, sd))
            .filter_map(|i| self.usd.get(i))
            .sum();
        (all > 0.0).then(|| ours / all)
    }
}

/// The marks at `at`: only prints stamped before it are read. `t_bounce` is the print that sent the order.
pub fn marks_at(x: &Prints, sd: i8, t_blow: i64, t_bounce: i64, at: i64) -> Six {
    let start = x.t.partition_point(|&t| t < t_bounce);
    let end = x.t.partition_point(|&t| t < at);
    let mut out = [
        x.share(sd, MAIN_WINDOW, at),
        x.share(sd, 20, at),
        x.share(sd, 300, at),
        None,
        None,
        None,
    ];
    if start >= end {
        return out;
    }
    // our way is sd, the blow's way -sd
    let ours = |i: usize| f64::from(sd) * x.p.get(i).copied().unwrap_or(f64::NAN);
    // the start of the return: the last print furthest our way since the bounce
    let turn = (start..end).fold(
        start,
        |best, i| if ours(i) >= ours(best) { i } else { best },
    );
    let ext = (turn..end).fold(turn, |best, i| if ours(i) < ours(best) { i } else { best });
    let (Some(&t_turn), Some(&t_ext), Some(&p_turn), Some(&p_ext)) =
        (x.t.get(turn), x.t.get(ext), x.p.get(turn), x.p.get(ext))
    else {
        return out;
    };
    let ms = f64::from(u32::try_from((t_ext - t_turn).max(1)).unwrap_or(u32::MAX));
    let before = x.t.partition_point(|&t| t < t_blow - 1_000);
    let stick = x.usd_of(before, start);
    out[3] = Some(f64::from(u32::try_from(at - t_ext).unwrap_or(u32::MAX)));
    out[4] = Some((p_ext / p_turn - 1.0).abs() * 100.0 / (ms / 1_000.0));
    out[5] = (stick > 0.0).then(|| x.usd_of(start, end) / stick);
    out
}

/// The moments the main mark reaches a new high, from the send and `LATE` ms after the blow to `FLIGHT` + 1 ms before the fill:
/// (moment, the share). A border is reached first at the first entry at or over it.
pub fn ladder(x: &Prints, sd: i8, t_blow: i64, t_bounce: i64, t_in: i64) -> Vec<(i64, f64)> {
    let mut out: Vec<(i64, f64)> = Vec::new();
    let (first, last) = (t_bounce.max(t_blow + LATE), t_in - FLIGHT - 1);
    let (mut lo, mut hi, mut all, mut ours) = (0, 0, 0.0, 0.0);
    let start = x.t.partition_point(|&t| t < first);
    for i in start..x.t.len() {
        let Some(&tau) = x.t.get(i) else { break };
        if tau > last {
            break;
        }
        // the prints of the ms are all known before it is judged
        if x.t.get(i + 1) == Some(&tau) {
            continue;
        }
        while x.t.get(hi).is_some_and(|&t| t <= tau) {
            let usd = x.usd.get(hi).copied().unwrap_or(0.0);
            all += usd;
            if x.against(hi, sd) {
                ours += usd;
            }
            hi += 1;
        }
        while x.t.get(lo).is_some_and(|&t| t < tau + 1 - MAIN_WINDOW) {
            let usd = x.usd.get(lo).copied().unwrap_or(0.0);
            all -= usd;
            if x.against(lo, sd) {
                ours -= usd;
            }
            lo += 1;
        }
        let share = ours / all;
        if all > 0.0 && out.last().is_none_or(|&(_, top)| share > top) {
            out.push((tau, share));
        }
    }
    out
}

/// What the tape says of one lot.
#[derive(Clone, Default)]
pub struct Said {
    pub at: [Six; 3],
    pub ladder: Vec<(i64, f64)>,
}

fn read_tape(c: &Cases, root: &Path, last: i64, threads: usize) -> Result<Vec<Said>> {
    let mut by: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, l) in c.lots.iter().enumerate() {
        by.entry(l.coin.as_str()).or_default().push(i);
    }
    let blow = |i: usize| c.meta.get(i).map_or(0, |m| m.t_blow);
    // forward in time: the tape drops the days behind the one it reads
    for list in by.values_mut() {
        list.sort_by_key(|&i| blow(i));
    }
    let coins: Vec<_> = by.into_iter().collect();
    let threads = threads.max(1);
    let parts = std::thread::scope(|scope| {
        let running: Vec<_> = (0..threads)
            .map(|w| {
                let coins = &coins;
                scope.spawn(move || {
                    let mut got = Vec::new();
                    let mut x = Prints::default();
                    for (coin, list) in coins.iter().skip(w).step_by(threads) {
                        let mut tape = CoinTape::with_last_day(root, coin, last);
                        for &i in list {
                            let (Some(l), Some(m)) = (c.lots.get(i), c.meta.get(i)) else {
                                continue;
                            };
                            let from = m.t_blow - 1_000;
                            let (s, usd, bm) = tape.slice_usd_bm(from, l.t_in + 1, from);
                            x.t.clear();
                            x.t.extend_from_slice(&s.t);
                            x.p.clear();
                            x.p.extend(s.pe8.iter().map(|&p| f64_from_i64(p) / 1e8));
                            x.usd.clear();
                            x.usd.extend_from_slice(&usd);
                            x.bm.clear();
                            x.bm.extend_from_slice(&bm);
                            let bounce = m.t_blow + m.delay;
                            let mut said = Said {
                                ladder: ladder(&x, l.sd, m.t_blow, bounce, l.t_in),
                                ..Said::default()
                            };
                            for (six, &(ahead, _)) in said.at.iter_mut().zip(&AHEAD) {
                                *six = marks_at(&x, l.sd, m.t_blow, bounce, l.t_in - ahead);
                            }
                            got.push((i, said));
                        }
                    }
                    got
                })
            })
            .collect();
        running
            .into_iter()
            .map(|j| j.join().map_err(|_| anyhow!("a tape reader failed")))
            .collect::<Result<Vec<_>>>()
    })?;
    let mut out = vec![Said::default(); c.lots.len()];
    for (i, s) in parts.into_iter().flatten() {
        if let Some(x) = out.get_mut(i) {
            *x = s;
        }
    }
    Ok(out)
}

/// ms from the blow to the fill.
fn dt(c: &Cases, i: usize) -> i64 {
    match (c.lots.get(i), c.meta.get(i)) {
        (Some(l), Some(m)) => l.t_in - m.t_blow,
        _ => 0,
    }
}

fn usd(c: &Cases, i: usize) -> f64 {
    c.lots.get(i).map_or(0.0, |l| l.size * l.net)
}

fn lots_of(c: &Cases, set: Set, late: bool) -> Vec<usize> {
    (0..c.lots.len())
        .filter(|&i| in_set(c, i, set) && (dt(c, i) >= LATE) == late)
        .collect()
}

/// The borders of a mark: the values at one third and two thirds.
pub fn thirds(mut v: Vec<f64>) -> (f64, f64) {
    v.sort_by(f64::total_cmp);
    let at = |k: usize| {
        v.get((v.len() * k / 3).min(v.len().saturating_sub(1)))
            .copied()
            .unwrap_or(f64::NAN)
    };
    (at(1), at(2))
}

/// 0 low, 1 middle, 2 high, 3 no value.
pub fn group(v: Option<f64>, (b1, b2): (f64, f64)) -> usize {
    match v {
        None => 3,
        Some(v) if v >= b2 => 2,
        Some(v) if v <= b1 => 0,
        Some(_) => 1,
    }
}

const GROUPS: [&str; 4] = ["low", "mid", "high", "none"];

/// (set, moment, mark) -> borders.
pub type Borders = BTreeMap<(String, String, String), (f64, f64)>;

fn borders_of(c: &Cases, said: &[Said]) -> Borders {
    let mut out = Borders::new();
    for (set, set_name) in SETS {
        let late = lots_of(c, set, true);
        for (a, (_, at)) in AHEAD.iter().enumerate() {
            for (k, (mark, _)) in MARKS.iter().enumerate() {
                let v: Vec<f64> = late
                    .iter()
                    .filter_map(|&i| said.get(i)?.at.get(a)?.get(k).copied().flatten())
                    .collect();
                out.insert(
                    (set_name.to_string(), (*at).to_string(), (*mark).to_string()),
                    thirds(v),
                );
            }
        }
    }
    out
}

fn borders_text(b: &Borders) -> String {
    let mut out = String::from("set\tat\tmark\tlow\thigh\n");
    for ((set, at, mark), (lo, hi)) in b {
        let _ = writeln!(out, "{set}\t{at}\t{mark}\t{lo}\t{hi}");
    }
    out
}

pub fn borders_read(text: &str) -> Result<Borders> {
    let mut out = Borders::new();
    for line in text.lines().skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let [set, at, mark, lo, hi] = f.as_slice() else {
            return Err(anyhow!("a border line of {} fields", f.len()));
        };
        out.insert(
            (set.to_string(), at.to_string(), mark.to_string()),
            (lo.parse()?, hi.parse()?),
        );
    }
    Ok(out)
}

/// Sums of one block: R and lots of the high group, R and lots of the low one, by stratum.
type Strata = BTreeMap<String, [f64; 4]>;

/// R high less R low inside the strata that hold both, with its 2.5 .. 97.5 % band by 3-day blocks: (diff, low end, high end).
fn split(
    c: &Cases,
    lots: &[usize],
    group_of: &[usize],
    stratum: &dyn Fn(usize) -> String,
) -> (f64, f64, f64) {
    let mut blocks: BTreeMap<usize, Strata> = BTreeMap::new();
    for &i in lots {
        let at = match group_of.get(i) {
            Some(2) => 0,
            Some(0) => 2,
            _ => continue,
        };
        let cell = blocks
            .entry(block(c, i))
            .or_default()
            .entry(stratum(i))
            .or_default();
        if let Some(x) = cell.get_mut(at) {
            *x += usd(c, i) / R_USD;
        }
        if let Some(x) = cell.get_mut(at + 1) {
            *x += 1.0;
        }
    }
    let blocks: Vec<Strata> = blocks.into_values().collect();
    let sum = |order: &[usize]| {
        let mut all: BTreeMap<&str, [f64; 4]> = BTreeMap::new();
        for b in order.iter().filter_map(|&k| blocks.get(k)) {
            for (s, cell) in b {
                for (a, x) in all.entry(s.as_str()).or_default().iter_mut().zip(cell) {
                    *a += x;
                }
            }
        }
        within(all.values()).0
    };
    let order: Vec<usize> = (0..blocks.len()).collect();
    let real = sum(&order);
    let mut rng = Rng::new(1);
    let mut drawn: Vec<f64> = (0..BOOT)
        .map(|_| {
            let order: Vec<usize> = (0..blocks.len()).map(|_| rng.below(blocks.len())).collect();
            sum(&order)
        })
        .filter(|x| x.is_finite())
        .collect();
    drawn.sort_by(f64::total_cmp);
    let q = |pm: usize| {
        drawn
            .get(drawn.len().saturating_sub(1) * pm / 1000)
            .copied()
            .unwrap_or(f64::NAN)
    };
    (real, q(25), q(975))
}

fn time_bin(ms: i64) -> String {
    let edges = [0, LATE, 100, 200, 500, 1_000, 3_000];
    let at = edges.iter().rev().find(|&&e| ms >= e).copied().unwrap_or(0);
    at.to_string()
}

/// The groups of every mark at every moment, and the split of each: the late lots, and the sooner ones beside.
fn tables(c: &Cases, said: &[Said], borders: &Borders) -> (String, String) {
    let mut groups =
        String::from("set\tlots_of\tat\tmark\tgroup\tlots\tr\tusd\tminus\tminus_share\n");
    let mut splits = String::from(
        "set\tlots_of\tat\tmark\tlow_border\thigh_border\tdiff\tlo\thi\ttime\ttime_lo\ttime_hi\tsize\tsize_lo\tsize_hi\n",
    );
    for (set, set_name) in SETS {
        for (late, lots_name) in [(true, "late"), (false, "sooner")] {
            let lots = lots_of(c, set, late);
            let all_minus: f64 = lots.iter().map(|&i| usd(c, i).min(0.0)).sum();
            for (a, (_, at)) in AHEAD.iter().enumerate() {
                for (k, (mark, _)) in MARKS.iter().enumerate() {
                    let key = (set_name.to_string(), (*at).to_string(), (*mark).to_string());
                    let Some(&edge) = borders.get(&key) else {
                        continue;
                    };
                    let group_of: Vec<usize> = said
                        .iter()
                        .map(|s| group(s.at.get(a).and_then(|x| x.get(k)).copied().flatten(), edge))
                        .collect();
                    for (g, name) in GROUPS.iter().enumerate() {
                        let mine: Vec<usize> = lots
                            .iter()
                            .copied()
                            .filter(|&i| group_of.get(i) == Some(&g))
                            .collect();
                        let sum: f64 = mine.iter().map(|&i| usd(c, i)).sum();
                        let minus: f64 = mine.iter().map(|&i| usd(c, i).min(0.0)).sum();
                        let _ = writeln!(
                            groups,
                            "{set_name}\t{lots_name}\t{at}\t{mark}\t{name}\t{:.2}\t{:.3}\t{:.1}\t{:.1}\t{:.1}",
                            count(mine.len()) / 4.0,
                            sum / R_USD / count(mine.len()),
                            sum / 4.0,
                            minus / 4.0,
                            100.0 * minus / all_minus,
                        );
                    }
                    let one = split(c, &lots, &group_of, &|_| String::new());
                    let time = split(c, &lots, &group_of, &|i| time_bin(dt(c, i)));
                    let size = split(c, &lots, &group_of, &|i| {
                        size_bin(c.meta.get(i).map_or(0.0, |m| m.blow_pct)).to_string()
                    });
                    let _ = write!(
                        splits,
                        "{set_name}\t{lots_name}\t{at}\t{mark}\t{}\t{}",
                        edge.0, edge.1
                    );
                    for (d, lo, hi) in [one, time, size] {
                        let _ = write!(splits, "\t{d:.3}\t{lo:.3}\t{hi:.3}");
                    }
                    splits.push('\n');
                }
            }
        }
    }
    (groups, splits)
}

/// The main mark at the main moment, by side and by month: lots, R and $ of the low and the high group.
fn parts(c: &Cases, said: &[Said], borders: &Borders) -> String {
    let mut out = String::from("set\tpart\tlow_lots\tlow_r\thigh_lots\thigh_r\tdiff\n");
    for (set, set_name) in SETS {
        let key = (
            set_name.to_string(),
            AHEAD[0].1.to_string(),
            MARKS[0].0.to_string(),
        );
        let Some(&edge) = borders.get(&key) else {
            continue;
        };
        let mut by: BTreeMap<String, [f64; 4]> = BTreeMap::new();
        for i in lots_of(c, set, true) {
            let (Some(l), Some(s)) = (c.lots.get(i), said.get(i)) else {
                continue;
            };
            let at = match group(s.at[0][0], edge) {
                0 => 0,
                2 => 2,
                _ => continue,
            };
            let side = if l.sd > 0 { "long" } else { "short" };
            for part in [side.to_string(), money::month(l.t_out).to_string()] {
                let cell = by.entry(part).or_default();
                if let Some(x) = cell.get_mut(at) {
                    *x += 1.0;
                }
                if let Some(x) = cell.get_mut(at + 1) {
                    *x += usd(c, i) / R_USD;
                }
            }
        }
        for (part, [ln, lr, hn, hr]) in by {
            let _ = writeln!(
                out,
                "{set_name}\t{part}\t{:.2}\t{:.3}\t{:.2}\t{:.3}\t{:.3}",
                ln / 4.0,
                lr / ln,
                hn / 4.0,
                hr / hn,
                hr / hn - lr / ln
            );
        }
    }
    out
}

/// What the late minuses are made of: the median of each mark at the main moment among the minus lots and among the others.
fn made_of(c: &Cases, said: &[Said]) -> String {
    let mut out = String::from("set\tlots_of\tmark\tminus_lots\tminus_median\tminus_none\tplus_lots\tplus_median\tplus_none\n");
    for (set, set_name) in SETS {
        for (late, lots_name) in [(true, "late"), (false, "sooner")] {
            let (minus, plus): (Vec<usize>, Vec<usize>) = lots_of(c, set, late)
                .into_iter()
                .partition(|&i| usd(c, i) < 0.0);
            for (k, (mark, _)) in MARKS.iter().enumerate() {
                let _ = write!(out, "{set_name}\t{lots_name}\t{mark}");
                for lots in [&minus, &plus] {
                    let mut v: Vec<f64> = lots
                        .iter()
                        .filter_map(|&i| said.get(i)?.at[0].get(k).copied().flatten())
                        .collect();
                    v.sort_by(f64::total_cmp);
                    let _ = write!(
                        out,
                        "\t{:.2}\t{:.3}\t{:.2}",
                        count(lots.len()) / 4.0,
                        v.get(v.len() / 2).copied().unwrap_or(f64::NAN),
                        count(lots.len() - v.len()) / 4.0
                    );
                }
                out.push('\n');
            }
        }
    }
    out
}

/// One row a lot, the BABYUSDT lot included and named.
fn lot_rows(c: &Cases, said: &[Said]) -> String {
    let mut out = String::from("grid\tcoin\tsd\tt_in\tfine\tbroken\tms_from_blow\tblow_pct\tusd");
    for (_, at) in AHEAD {
        for (mark, _) in MARKS {
            let _ = write!(out, "\t{mark}@{at}");
        }
    }
    out.push('\n');
    for (i, (l, m)) in c.lots.iter().zip(&c.meta).enumerate() {
        let _ = write!(
            out,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.2}\t{:.3}",
            l.grid,
            l.coin,
            l.sd,
            l.t_in,
            u8::from(l.fine),
            u8::from(m.broken),
            dt(c, i),
            m.blow_pct,
            usd(c, i)
        );
        for six in said.get(i).map_or(&[[None; 6]; 3], |s| &s.at) {
            for v in six {
                let _ = match v {
                    Some(v) => write!(out, "\t{v:.4}"),
                    None => write!(out, "\t"),
                };
            }
        }
        out.push('\n');
    }
    out
}

/// Gone by the rule: the main mark reached the border while the cancel could still land before the fill.
pub fn cut(ladder: &[(i64, f64)], border: f64) -> bool {
    ladder.iter().any(|&(_, share)| share >= border)
}

/// The rule beside live and rule Z, by side and month, and against as many late lots dropped at random.
fn rule(c: &Cases, said: &[Said], borders: &Borders, draws: usize) -> String {
    let mut out = String::from(
        "set\trow\tside\tusd\tfall\tminus\ttrades\tdiff5\tdiff50\tdiff95\tlive_at_fall\tmonths\n",
    );
    let mut chance = String::from("set\tmode\tmeasure\treal\tp5\tp50\tp95\tbelow_real_pct\n");
    let span = money::span(c);
    for (set, set_name) in SETS {
        let key = (
            set_name.to_string(),
            AHEAD[0].1.to_string(),
            MARKS[0].0.to_string(),
        );
        let Some(&(_, border)) = borders.get(&key) else {
            continue;
        };
        let lots: Vec<usize> = (0..c.lots.len()).filter(|&i| in_set(c, i, set)).collect();
        let stays = |i: usize| !said.get(i).is_some_and(|s| cut(&s.ladder, border));
        let keep: Vec<usize> = lots.iter().copied().filter(|&i| stays(i)).collect();
        let live = money::book(c, &Pick::LIVE, set);
        let rows = [
            ("live", live.clone()),
            ("Z", money::book(c, &z::z(z::Z.0, z::Z.1), set)),
            (
                "push_cancel",
                money::deal(c, &Pick::LIVE, keep.iter().copied()),
            ),
        ];
        for (name, v) in &rows {
            for (sd, side) in [(0i8, "all"), (1, "long"), (-1, "short")] {
                let of = |all: &[Trade<'_>]| -> Vec<usize> {
                    (0..all.len())
                        .filter(|&i| all.get(i).is_some_and(|t| sd == 0 || t.l.sd == sd))
                        .collect()
                };
                let mine: Vec<Trade<'_>> =
                    of(v).iter().filter_map(|&i| v.get(i).cloned()).collect();
                let base: Vec<Trade<'_>> = of(&live)
                    .iter()
                    .filter_map(|&i| live.get(i).cloned())
                    .collect();
                let (s, l) = (money::stats(c, &mine), money::stats(c, &base));
                let row: Vec<&Trade<'_>> = mine.iter().collect();
                let was: Vec<&Trade<'_>> = base.iter().collect();
                let [p5, p50, p95] = band(&span, &row, &was);
                let months: Vec<String> = s
                    .months
                    .iter()
                    .map(|(m, v)| format!("{}-{:02}:{v:.1}", m / 100, m % 100))
                    .collect();
                let _ = writeln!(
                    out,
                    "{set_name}\t{name}\t{side}\t{:.1}\t{:.1}\t{:.1}\t{:.2}\t{p5:.1}\t{p50:.1}\t{p95:.1}\t{:.1}\t{}",
                    s.usd,
                    s.fall,
                    s.minus,
                    s.trades,
                    l.usd * s.fall / l.fall,
                    months.join(",")
                );
            }
        }
        let (late, early): (Vec<usize>, Vec<usize>) = lots.iter().partition(|&&i| dt(c, i) >= LATE);
        let drop = late.iter().filter(|&&i| !stays(i)).count();
        let judge = |keep: Vec<usize>| {
            let s = money::stats(c, &money::deal(c, &Pick::LIVE, keep.into_iter()));
            [s.usd, s.fall, s.minus]
        };
        let real = judge(keep.clone());
        for (mode, sticks) in [("lots", false), ("sticks", true)] {
            let all: Vec<[f64; 3]> = (0..draws)
                .map(|k| {
                    let mut rng = Rng::new(u64::try_from(k).unwrap_or(0));
                    let mut keep = dropped(c, &late, drop, sticks, &mut rng);
                    keep.extend_from_slice(&early);
                    keep.sort_unstable();
                    judge(keep)
                })
                .collect();
            for (k, measure) in ["usd", "fall", "minus"].iter().enumerate() {
                let at = real.get(k).copied().unwrap_or(f64::NAN);
                let mut v: Vec<f64> = all.iter().filter_map(|d| d.get(k).copied()).collect();
                v.sort_by(f64::total_cmp);
                let q = |p: usize| {
                    v.get(v.len().saturating_sub(1) * p / 100)
                        .copied()
                        .unwrap_or(f64::NAN)
                };
                let below =
                    100.0 * count(v.iter().filter(|&&d| d < at).count()) / count(v.len().max(1));
                let _ = writeln!(
                    chance,
                    "{set_name}\t{mode}\t{measure}\t{at:.1}\t{:.1}\t{:.1}\t{:.1}\t{below:.1}",
                    q(5),
                    q(50),
                    q(95)
                );
            }
        }
    }
    out.push('\n');
    out.push_str(&chance);
    out
}

/// What `fast-turn --push` writes: the borders (the seen days') or those given, the groups, the splits, and with `rule` the rule.
pub struct Ask<'a> {
    pub tape: &'a Path,
    pub last: i64,
    pub threads: usize,
    pub borders: Option<&'a Path>,
    pub rule: bool,
    pub draws: usize,
}

pub fn run(c: &Cases, ask: &Ask<'_>) -> Result<Vec<(&'static str, String)>> {
    let said = read_tape(c, ask.tape, ask.last, ask.threads)?;
    let borders = match ask.borders {
        Some(path) => borders_read(
            &std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?,
        )?,
        None => borders_of(c, &said),
    };
    let (groups, splits) = tables(c, &said, &borders);
    let mut out = vec![
        ("borders.tsv", borders_text(&borders)),
        ("groups.tsv", groups),
        ("splits.tsv", splits),
        ("parts.tsv", parts(c, &said, &borders)),
        ("made-of.tsv", made_of(c, &said)),
        ("lots.tsv", lot_rows(c, &said)),
    ];
    if ask.rule {
        out.push(("rule.tsv", rule(c, &said, &borders, ask.draws)));
    }
    Ok(out)
}
