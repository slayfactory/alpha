//! `book flying` (TK-1125, H-529, PS-1535; a look): do not stand in the middle of a stick that still flies. Marks in the stick's own time,
//! from the prints up to the send only (the order's arrival less the 4 ms flight), read against the stored lots of the live rule and the
//! orders sent and not filled.
//!
//! Owner: «2 раза не попали в сделку, на третий идеально попали / надо как то придумать чтобы не втыкаться посередине палки если она еще
//! летит».

use anyhow::{ensure, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};

use super::noliq::boot;
use super::short::over_tape;
use super::{float, grant, load_based, num, step_before, Days, Lot, Table, FINE, GRIDS, LAST_DAY};
use crate::breakout::feat::pdcompat::date_str;
use crate::wickentry::book::tsv;
use crate::wickentry::tape::CoinTape;
use crate::wickwalk::num::f64_from_i64;

const CELL: u32 = 1700;
const FLIGHT_MS: i64 = 4;
/// The window of a blow (`BlowCfg::win_ms`): its reference is the last print at or before the first 5 % print less this.
const WIN_MS: i64 = 1_000;
const DAY_MS: i64 = 86_400_000;
/// 1 October 2026
const FIRST_DAY: i64 = 20_727;
const DRAWS: usize = 4_000;
const DROPPED: &str = "LYNUSDT";
/// The path printed by hand: this long before the send and after the fill.
const PATH_MS: i64 = 200;
pub(crate) const MARKS: [&str; 5] = ["pace", "turn", "share", "last", "refused"];
const PACE: usize = 0;
const REFUSED: usize = 4;

pub struct Args {
    pub runs: Vec<PathBuf>,
    pub walk: PathBuf,
    pub days: PathBuf,
    pub tape: PathBuf,
    pub out: PathBuf,
    pub threads: usize,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Print {
    pub t: i64,
    pub p: f64,
    pub usd: f64,
    /// the aggressor goes the way of the stick
    pub with: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Stick {
    /// ms from the peak's print to the send
    pub age: i64,
    /// median ms between the new extremes beyond half of the move
    pub gap: f64,
    pub pace: f64,
    pub turn: f64,
    pub share: f64,
    pub last: f64,
}

fn median(mut v: Vec<f64>) -> Option<f64> {
    v.sort_by(f64::total_cmp);
    let n = v.len();
    let hi = *v.get(n / 2)?;
    let lo = *v.get(n.checked_sub(1)? / 2)?;
    Some(f64::midpoint(lo, hi))
}

/// The marks of one stick: `prints` in tape order, `t0` the first ms after the reference print, `dir` +1 for a stick up, `peak` the order's extreme.
/// Nothing after `send` is read. `None` when the tape before the send does not reach the peak.
pub(crate) fn stick(
    prints: &[Print],
    t0: i64,
    ref_price: f64,
    peak: f64,
    dir: f64,
    send: i64,
) -> Option<Stick> {
    let known = prints.get(..prints.partition_point(|x| x.t <= send))?;
    let top = dir * peak;
    let tol = peak.abs() * 1e-9;
    let way = top - dir * ref_price;
    if way <= 0.0 {
        return None;
    }
    let half = dir * ref_price + 0.5 * way;
    // the running extreme by milliseconds: (ms, extreme after it)
    let mut run = dir * ref_price;
    let mut ms: Vec<(i64, f64)> = Vec::new();
    let mut at_peak = None;
    for (k, x) in known.iter().enumerate().filter(|(_, x)| x.t >= t0) {
        let v = dir * x.p;
        if v > run + tol {
            run = v;
            match ms.last_mut() {
                Some(m) if m.0 == x.t => m.1 = v,
                _ => ms.push((x.t, v)),
            }
        }
        if v >= top - tol {
            at_peak = Some((k, x.t));
            break;
        }
    }
    let (k_peak, t_peak) = at_peak?;
    let mut before = dir * ref_price;
    let mut steps = Vec::new();
    let mut times = Vec::new();
    for &(t, v) in &ms {
        if v > half {
            steps.push(v - before);
            times.push(t);
        }
        before = v;
    }
    let gaps: Vec<f64> = times
        .windows(2)
        .filter_map(|w| Some(f64_from_i64(w.get(1)? - w.first()?)))
        .collect();
    let gap = median(gaps).unwrap_or(1.0).max(1.0);
    let age = send - t_peak;
    let against: f64 = known
        .iter()
        .skip(k_peak + 1)
        .filter(|x| !x.with)
        .map(|x| x.usd)
        .sum();
    let with: f64 = known
        .iter()
        .take(k_peak + 1)
        .filter(|x| x.with && x.t >= t_peak - age)
        .map(|x| x.usd)
        .sum();
    let last_price = known.last()?.p;
    let last = match (steps.last(), median(steps.clone())) {
        (Some(&l), Some(m)) if m > 0.0 => l / m,
        _ => f64::NAN,
    };
    Some(Stick {
        age,
        gap,
        pace: f64_from_i64(age) / gap,
        turn: if with > 0.0 { against / with } else { f64::NAN },
        share: (top - dir * last_price) / way,
        last,
    })
}

/// One order of the live rule's cell that was sent.
#[derive(Clone, Debug, Default)]
pub(crate) struct Sent {
    pub phase: u32,
    pub coin: String,
    pub sd: i8,
    pub t_blow: i64,
    pub t_order: i64,
    pub ref_price: f64,
    pub extreme: f64,
    pub filled: bool,
    /// sends of this zone the exchange refused before this one
    pub refused: u32,
}

pub(crate) fn read_sent(path: &Path) -> Result<Vec<Sent>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(
        &head,
        [
            "cell",
            "phase",
            "coin",
            "sd",
            "t_blow_ms",
            "t_order_ms",
            "gone",
            "ref_price",
            "extreme",
            "rejected",
        ],
    )?;
    let mut out = Vec::new();
    for line in lines {
        let line = line?;
        let [cell, phase, coin, sd, t_blow, t_order, gone, ref_price, extreme, rejected] =
            tsv::fields(&line, &at)?;
        let t_order: i64 = tsv::parse(t_order)?;
        if tsv::parse::<u32>(cell)? != CELL || coin == DROPPED || gone == "not sent" || t_order == 0
        {
            continue;
        }
        out.push(Sent {
            phase: tsv::parse(phase)?,
            coin: coin.into(),
            sd: tsv::parse(sd)?,
            t_blow: tsv::parse(t_blow)?,
            t_order,
            ref_price: tsv::parse(ref_price)?,
            extreme: tsv::parse(extreme)?,
            filled: gone == "filled",
            refused: tsv::parse(rejected)?,
        });
    }
    Ok(out)
}

/// (grid, coin, side, fill) -> the lot left by its stop
type Stops = HashMap<(u32, String, i8, i64), bool>;

fn read_ends(runs: &[PathBuf]) -> Result<Stops> {
    let mut out = Stops::new();
    for dir in runs {
        let (head, lines) = tsv::open(&dir.join("rr-lots.tsv"))?;
        let at = tsv::places(&head, ["cell", "phase", "coin", "sd", "t_in_ms", "end"])?;
        for line in lines {
            let line = line?;
            let [cell, phase, coin, sd, t_in, end] = tsv::fields(&line, &at)?;
            if tsv::parse::<u32>(cell)? != CELL {
                continue;
            }
            out.insert(
                (
                    tsv::parse(phase)?,
                    coin.into(),
                    tsv::parse(sd)?,
                    tsv::parse(t_in)?,
                ),
                end == "stop",
            );
        }
    }
    Ok(out)
}

fn prints(tape: &mut CoinTape, a: i64, b: i64, dir: f64) -> Vec<Print> {
    if b <= a {
        return Vec::new();
    }
    let (s, usd, maker_buys) = tape.slice_usd_bm(a, b, a);
    s.t.iter()
        .zip(&s.pe8)
        .zip(usd.iter().zip(&maker_buys))
        .map(|((&t, &p), (&usd, &m))| Print {
            t,
            p: f64_from_i64(p) / 1e8,
            usd,
            with: m != (dir > 0.0),
        })
        .collect()
}

/// The marks of one order's stick. The stick starts after the reference print, not at the first 5 % print (`t_blow`): half of a move
/// under 10 % lies under 5 %.
pub(crate) fn of_order(prints: &[Print], o: &Sent) -> Option<Stick> {
    stick(
        prints,
        o.t_blow - WIN_MS + 1,
        o.ref_price,
        o.extreme,
        -f64::from(o.sd),
        o.t_order - FLIGHT_MS,
    )
}

fn marks_of(tape: &mut CoinTape, o: &Sent) -> Option<Stick> {
    let send = o.t_order - FLIGHT_MS;
    let dir = -f64::from(o.sd);
    let back = (send - o.t_blow).max(1_000);
    let p = prints(tape, o.t_blow - back, send + 1, dir);
    of_order(&p, o)
}

fn value(s: &Stick, refused: u32, m: usize) -> Option<f64> {
    let v = match m {
        PACE => s.pace,
        1 => s.turn,
        2 => s.share,
        3 => s.last,
        _ => f64::from(u8::from(refused > 0)),
    };
    v.is_finite().then_some(v)
}

/// One lot with its marks.
struct Row<'a> {
    lot: &'a Lot,
    r: f64,
    /// the fine step's own deposit takes it
    fine: bool,
    /// every contract's deposit takes it
    every: bool,
    /// ms from the fill to a stop, `None` when it left otherwise
    stopped: Option<i64>,
    order: &'a Sent,
    stick: Option<Stick>,
}

impl Row<'_> {
    fn v(&self, m: usize) -> Option<f64> {
        value(self.stick.as_ref()?, self.order.refused, m)
    }
    fn day(&self) -> i64 {
        self.lot.t_in.div_euclid(DAY_MS)
    }
}

/// One order that was sent and not filled.
struct Lost<'a> {
    order: &'a Sent,
    fine: bool,
    stick: Option<Stick>,
}

const SETS: [(&str, bool, i8); 6] = [
    ("fine", true, 0),
    ("fine_long", true, 1),
    ("fine_short", true, -1),
    ("every", false, 0),
    ("every_long", false, 1),
    ("every_short", false, -1),
];

/// `fine` / `every`: taken by the deposit of the fine step's book / of every contract's.
fn in_set(fine: bool, every: bool, sd: i8, set: (&str, bool, i8)) -> bool {
    (if set.1 { fine } else { every }) && (set.2 == 0 || sd == set.2)
}

/// The borders of the thirds: low = at or under the first, high = over the second. A yes / no mark is read as no / yes.
pub(crate) fn borders(v: &[f64]) -> (f64, f64) {
    let mut s = v.to_vec();
    s.sort_by(f64::total_cmp);
    let at = |i: usize| s.get(i).copied().unwrap_or(f64::NAN);
    (
        at((s.len() / 3).saturating_sub(1)),
        at((s.len() * 2 / 3).saturating_sub(1)),
    )
}

fn part(x: f64, m: usize, b: (f64, f64)) -> usize {
    if m == REFUSED {
        return if x > 0.0 { 2 } else { 0 };
    }
    if x <= b.0 {
        0
    } else if x > b.1 {
        2
    } else {
        1
    }
}

/// The mean `R` of the rows and its band by 3-day blocks.
fn mean_band(v: &[&Row]) -> [f64; 3] {
    let mut by: BTreeMap<i64, (f64, f64)> = BTreeMap::new();
    for r in v {
        let e = by.entry((r.day() - FIRST_DAY).div_euclid(3)).or_default();
        e.0 += r.r;
        e.1 += 1.0;
    }
    let blocks: Vec<(f64, f64)> = by.into_values().collect();
    let b = boot(blocks.len(), DRAWS, 1, |w| {
        let (mut s, mut n) = (0.0, 0.0);
        for (x, &k) in blocks.iter().zip(w) {
            s += k * x.0;
            n += k * x.1;
        }
        s / n
    });
    [b[0], b[1], b[2]]
}

fn mean(v: impl Iterator<Item = f64>) -> f64 {
    let (s, n) = v.fold((0.0, 0.0), |a, x| (a.0 + x, a.1 + 1.0));
    s / n
}

/// The columns of a set of lots; counts and sums are one grid's (the four over 4).
fn cells(v: &[&Row]) -> Vec<String> {
    let n = float(v.len());
    let quick = |ms: i64| {
        v.iter()
            .filter(|r| r.stopped.is_some_and(|t| t <= ms))
            .collect::<Vec<_>>()
    };
    let (a, b) = (quick(100), quick(1_000));
    let band = mean_band(v);
    vec![
        num(n / GRIDS),
        num(float(a.len()) / GRIDS),
        num(float(a.len()) / n),
        num(a.iter().map(|r| r.r).sum::<f64>() / GRIDS),
        num(float(b.len()) / GRIDS),
        num(float(b.len()) / n),
        num(b.iter().map(|r| r.r).sum::<f64>() / GRIDS),
        num(band[0]),
        num(band[1]),
        num(band[2]),
        num(v.iter().map(|r| r.r).sum::<f64>() / GRIDS),
        num(float(v.iter().filter(|r| r.r > 0.0).count()) / n),
        num(mean(v.iter().map(|r| r.lot.mfe_r))),
        num(mean(v.iter().map(|r| r.lot.mae_r))),
    ]
}

const THIRDS_HEAD: &str = "mark set part from to lots stop100ms share100ms r_of_stop100ms stop1s share1s r_of_stop1s r_a_lot band_low band_high sum_r won mfe_r mae_r unfilled_orders unfilled_share_of_class";
const COUNTS_HEAD: &str = "set group lots stop100ms share100ms r_of_stop100ms stop1s share1s r_of_stop1s r_a_lot band_low band_high sum_r won mfe_r mae_r";

fn thirds(rows: &[Row], lost: &[Lost]) -> Table {
    let mut t = Table::new("flying-thirds.tsv", THIRDS_HEAD);
    for (m, name) in MARKS.iter().enumerate() {
        for set in SETS {
            let v: Vec<&Row> = rows
                .iter()
                .filter(|r| in_set(r.fine, r.every, r.lot.sd, set) && r.v(m).is_some())
                .collect();
            let b = borders(&v.iter().filter_map(|r| r.v(m)).collect::<Vec<_>>());
            let gone: Vec<f64> = lost
                .iter()
                .filter(|l| in_set(l.fine, true, l.order.sd, set))
                .filter_map(|l| value(l.stick.as_ref()?, l.order.refused, m))
                .collect();
            for (k, label) in ["low", "mid", "high"].into_iter().enumerate() {
                let g: Vec<&Row> = v
                    .iter()
                    .copied()
                    .filter(|r| r.v(m).is_some_and(|x| part(x, m, b) == k))
                    .collect();
                if g.is_empty() {
                    continue;
                }
                let span = |f: fn(f64, f64) -> f64| {
                    g.iter()
                        .filter_map(|r| r.v(m))
                        .reduce(f)
                        .map_or_else(String::new, num)
                };
                let n = gone.iter().filter(|&&x| part(x, m, b) == k).count();
                let mut f = vec![
                    (*name).into(),
                    set.0.into(),
                    label.into(),
                    span(f64::min),
                    span(f64::max),
                ];
                f.extend(cells(&g));
                f.push(num(float(n) / GRIDS));
                f.push(num(float(n) / float(gone.len())));
                t.push(&f);
            }
        }
    }
    t
}

/// The lots as the coordinator counted them: all, stopped quickly, refused before or not.
fn counts(rows: &[Row]) -> Table {
    let mut t = Table::new("flying-counts.tsv", COUNTS_HEAD);
    type Group = (&'static str, fn(&Row) -> bool);
    let groups: [Group; 3] = [
        ("all", |_| true),
        ("refused_0", |r| r.order.refused == 0),
        ("refused_1_and_more", |r| r.order.refused > 0),
    ];
    for set in SETS {
        for (name, keep) in groups {
            let v: Vec<&Row> = rows
                .iter()
                .filter(|r| in_set(r.fine, r.every, r.lot.sd, set) && keep(r))
                .collect();
            if v.is_empty() {
                continue;
            }
            let mut f = vec![set.0.to_string(), name.to_string()];
            f.extend(cells(&v));
            t.push(&f);
        }
    }
    t
}

/// The slope of `R` on the rank of `x` (0 .. 1) with every `(side, month)` cell's own level taken out; `w` = how often each row's day is
/// drawn. `rows` = (day's place, cell, x, R).
pub(crate) fn held_slope(rows: &[(usize, usize, f64, f64)], cells: usize, w: &[f64]) -> f64 {
    let mut s = vec![[0.0; 5]; cells];
    for &(d, c, x, y) in rows {
        let k = w.get(d).copied().unwrap_or(0.0);
        if let Some(s) = s.get_mut(c) {
            for (a, v) in s.iter_mut().zip([1.0, x, y, x * x, x * y]) {
                *a += k * v;
            }
        }
    }
    let (mut xy, mut xx) = (0.0, 0.0);
    for [n, x, y, x2, cross] in s {
        if n > 0.0 {
            xy += cross - x * y / n;
            xx += x2 - x * x / n;
        }
    }
    xy / xx
}

fn ranks(v: &[f64]) -> Vec<f64> {
    let mut s = v.to_vec();
    s.sort_by(f64::total_cmp);
    let n = float(s.len());
    v.iter()
        .map(|x| {
            let under = s.partition_point(|y| y.total_cmp(x).is_lt());
            let upto = s.partition_point(|y| y.total_cmp(x).is_le());
            (float(under) + float(upto)) / 2.0 / n
        })
        .collect()
}

/// The test of the page: `pace` on the fine step; every other line is a row.
fn test(rows: &[Row]) -> Table {
    let mut t = Table::new(
        "flying-test.tsv",
        "mark set lots days slope_r_low_to_high band_low band_high p_older_or_larger_pays_more",
    );
    for (m, name) in MARKS.iter().enumerate() {
        for set in SETS {
            let v: Vec<&Row> = rows
                .iter()
                .filter(|r| in_set(r.fine, r.every, r.lot.sd, set) && r.v(m).is_some())
                .collect();
            let days: Vec<i64> = v
                .iter()
                .map(|r| r.day())
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect();
            let mut cell_of: Vec<(i8, String)> = Vec::new();
            let rank = ranks(&v.iter().filter_map(|r| r.v(m)).collect::<Vec<_>>());
            let data: Vec<(usize, usize, f64, f64)> = v
                .iter()
                .zip(rank)
                .map(|(r, x)| {
                    let month = date_str(r.day()).chars().take(7).collect::<String>();
                    let key = (r.lot.sd, month);
                    let c = cell_of.iter().position(|k| *k == key).unwrap_or_else(|| {
                        cell_of.push(key);
                        cell_of.len() - 1
                    });
                    let d = days.binary_search(&r.day()).unwrap_or(0);
                    (d, c, x, r.r)
                })
                .collect();
            let n = cell_of.len();
            let b = boot(days.len(), DRAWS, 1, |w| held_slope(&data, n, w));
            t.push(&[
                (*name).into(),
                set.0.into(),
                num(float(v.len()) / GRIDS),
                days.len().to_string(),
                num(b[0]),
                num(b[1]),
                num(b[2]),
                num(b[4]),
            ]);
        }
    }
    t
}

/// The worst fall of the running sum of `R` in the order of the exits, the mean of the grids.
fn drawdown(v: &[&Row]) -> f64 {
    let mut by: BTreeMap<u32, Vec<(i64, f64)>> = BTreeMap::new();
    for r in v {
        by.entry(r.lot.phase).or_default().push((r.lot.t_out, r.r));
    }
    mean(by.into_values().map(|mut g| {
        g.sort_by_key(|x| x.0);
        let (mut sum, mut top, mut fall) = (0.0f64, 0.0f64, 0.0f64);
        for (_, r) in g {
            sum += r;
            top = top.max(sum);
            fall = fall.max(top - sum);
        }
        fall
    }))
}

/// A third of `pace` dropped and not replaced: its sum at the live rule's drawdown.
fn dropped(rows: &[Row]) -> Table {
    let mut t = Table::new(
        "flying-drop.tsv",
        "set without lots sum_r drawdown_r sum_r_at_the_live_drawdown",
    );
    for set in SETS {
        let all: Vec<&Row> = rows
            .iter()
            .filter(|r| in_set(r.fine, r.every, r.lot.sd, set))
            .collect();
        let b = borders(&all.iter().filter_map(|r| r.v(PACE)).collect::<Vec<_>>());
        let live = drawdown(&all);
        for (name, k) in [
            ("nothing", 3),
            ("pace_low", 0),
            ("pace_mid", 1),
            ("pace_high", 2),
        ] {
            let v: Vec<&Row> = all
                .iter()
                .copied()
                .filter(|r| r.v(PACE).is_none_or(|x| part(x, PACE, b) != k))
                .collect();
            let sum = v.iter().map(|r| r.r).sum::<f64>() / GRIDS;
            let fall = drawdown(&v);
            t.push(&[
                set.0.into(),
                name.into(),
                num(float(v.len()) / GRIDS),
                num(sum),
                num(fall),
                num(sum * live / fall),
            ]);
        }
    }
    t
}

fn lots_table(rows: &[Row]) -> Table {
    let mut t = Table::new(
        "flying-lots.tsv",
        "coin sd grid t_send t_in fine r stopped_after_ms refused age gap pace turn share last every",
    );
    let opt = |x: Option<f64>| x.map_or_else(|| "-".to_string(), |v| format!("{v:.6}"));
    for r in rows {
        let mut f = vec![
            r.lot.coin.clone(),
            r.lot.sd.to_string(),
            r.lot.phase.to_string(),
            (r.order.t_order - FLIGHT_MS).to_string(),
            r.lot.t_in.to_string(),
            u8::from(r.fine).to_string(),
            format!("{:.6}", r.r),
            r.stopped.map_or_else(|| "-".to_string(), |x| x.to_string()),
            r.order.refused.to_string(),
            opt(r.stick.map(|s| f64_from_i64(s.age))),
            opt(r.stick.map(|s| s.gap)),
        ];
        f.extend((0..REFUSED).map(|m| opt(r.v(m))));
        f.push(u8::from(r.every).to_string());
        t.push(&f);
    }
    t
}

/// The path by milliseconds: `ms low high $with $against` relative to `zero`.
fn path(p: &[Print], zero: i64) -> String {
    let mut text = String::new();
    for c in p.chunk_by(|a, b| a.t == b.t) {
        let Some(first) = c.first() else { continue };
        let lo = c.iter().map(|x| x.p).fold(f64::INFINITY, f64::min);
        let hi = c.iter().map(|x| x.p).fold(f64::NEG_INFINITY, f64::max);
        let sum = |w: bool| c.iter().filter(|x| x.with == w).map(|x| x.usd).sum::<f64>();
        text.push_str(&format!(
            "  {:>5} {lo} {hi} with={:.0} against={:.0}\n",
            first.t - zero,
            sum(true),
            sum(false)
        ));
    }
    text
}

fn one_by_hand(root: &Path, r: &Row) -> String {
    let o = r.order;
    let send = o.t_order - FLIGHT_MS;
    let dir = -f64::from(o.sd);
    let mut tape = CoinTape::with_last_day(root, &o.coin, LAST_DAY);
    let before = prints(&mut tape, send - PATH_MS, send + 1, dir);
    let after = prints(&mut tape, r.lot.t_in, r.lot.t_in + PATH_MS + 1, dir);
    format!(
        "## {} sd={} grid={} {} t_blow={} send={send} fill={} ref={} peak={} refused={} r={:.3} stopped_after_ms={:?}\n# {:?}\nbefore the send (ms from the send):\n{}after the fill (ms from the fill):\n{}",
        o.coin,
        o.sd,
        o.phase,
        date_str(send.div_euclid(DAY_MS)),
        o.t_blow - send,
        r.lot.t_in - send,
        o.ref_price,
        o.extreme,
        o.refused,
        r.r,
        r.stopped,
        r.stick,
        path(&before, send),
        path(&after, r.lot.t_in)
    )
}

/// The owner's FIGHTUSDT short of 14 December 14:32:06 and the ten quickest stops of the fine step (grid by grid, one row a trade).
fn by_hand(root: &Path, rows: &[Row]) -> String {
    const FIGHT: i64 = 1_797_258_726_000;
    let mut text = String::new();
    if let Some(r) = rows
        .iter()
        .find(|r| r.lot.coin == "FIGHTUSDT" && (FIGHT..FIGHT + 1_000).contains(&r.lot.t_in))
    {
        text.push_str(&one_by_hand(root, r));
    }
    let mut quick: Vec<&Row> = rows
        .iter()
        .filter(|r| r.fine && r.stopped.is_some())
        .collect();
    quick.sort_by_key(|r| (r.stopped, r.lot.t_in));
    let mut seen = BTreeSet::new();
    for r in quick {
        if seen.len() == 10 {
            break;
        }
        if seen.insert((r.lot.coin.as_str(), r.lot.t_in.div_euclid(1_000))) {
            text.push_str(&one_by_hand(root, r));
        }
    }
    text
}

fn step_of(o: &Sent, days: &Days) -> Option<f64> {
    let day = o.t_blow.div_euclid(DAY_MS);
    days.get(&(o.coin.clone(), day - 1))
        .or_else(|| days.get(&(o.coin.clone(), day)))
        .map(|x| f64_from_i64(x.1) / 1e8 / o.extreme)
}

pub fn run(args: &Args) -> Result<()> {
    let (_, days, lots) = load_based(&args.runs, &args.walk, &args.days, CELL)?;
    let lots: Vec<&Lot> = lots.iter().filter(|l| l.cell == CELL).collect();
    ensure!(!lots.is_empty(), "no lot of cell {CELL}");
    let fine_step = |l: &Lot| step_before(l, &days).is_some_and(|s| s < FINE);
    let fine_book: Vec<&Lot> = lots.iter().copied().filter(|l| fine_step(l)).collect();
    let taken = |v: &[&Lot]| {
        grant(v)
            .into_iter()
            .map(std::ptr::from_ref)
            .collect::<HashSet<*const Lot>>()
    };
    let (fine_book, every_book) = (taken(&fine_book), taken(&lots));
    let ends = read_ends(&args.runs)?;
    let mut sent = Vec::new();
    for dir in &args.runs {
        sent.extend(read_sent(&dir.join("blow-orders.tsv"))?);
    }
    let sticks = over_tape(&args.tape, &sent, |o| &o.coin, args.threads, marks_of);
    let at: HashMap<(u32, &str, i8, i64), usize> = sent
        .iter()
        .enumerate()
        .filter(|(_, o)| o.filled)
        .map(|(i, o)| ((o.phase, o.coin.as_str(), o.sd, o.t_order), i))
        .collect();
    let mut rows = Vec::with_capacity(lots.len());
    let mut without = 0;
    for &l in &lots {
        let key = std::ptr::from_ref(l);
        let (fine, every) = (fine_book.contains(&key), every_book.contains(&key));
        if !fine && !every {
            continue;
        }
        let Some(&i) = at.get(&(l.phase, l.coin.as_str(), l.sd, l.t_order)) else {
            without += 1;
            continue;
        };
        let Some(order) = sent.get(i) else { continue };
        let stop = ends.get(&(l.phase, l.coin.clone(), l.sd, l.t_in));
        rows.push(Row {
            lot: l,
            r: l.r(),
            fine,
            every,
            stopped: (stop == Some(&true)).then_some(l.t_out - l.t_in),
            order,
            stick: sticks.get(i).copied().flatten(),
        });
    }
    let lost: Vec<Lost> = sent
        .iter()
        .zip(&sticks)
        .filter(|(o, _)| !o.filled)
        .map(|(order, &stick)| Lost {
            order,
            fine: step_of(order, &days).is_some_and(|s| s < FINE),
            stick,
        })
        .collect();
    std::fs::create_dir_all(&args.out)?;
    let mut t = Table::new("flying-sources.tsv", "row value");
    for (name, x) in [
        (
            "lots_every_contract_takes_a_grid",
            float(rows.iter().filter(|r| r.every).count()) / GRIDS,
        ),
        (
            "lots_fine_step_takes_a_grid",
            float(rows.iter().filter(|r| r.fine).count()) / GRIDS,
        ),
        ("lots_without_their_order", float(without)),
        (
            "lots_without_marks",
            float(rows.iter().filter(|r| r.stick.is_none()).count()) / GRIDS,
        ),
        (
            "orders_sent_and_not_filled_a_grid",
            float(lost.len()) / GRIDS,
        ),
        (
            "unfilled_without_marks",
            float(lost.iter().filter(|l| l.stick.is_none()).count()) / GRIDS,
        ),
    ] {
        t.push(&[name.into(), num(x)]);
    }
    for t in [
        t,
        counts(&rows),
        thirds(&rows, &lost),
        test(&rows),
        dropped(&rows),
        lots_table(&rows),
    ] {
        t.write(&args.out)?;
    }
    std::fs::write(args.out.join("flying-hand.txt"), by_hand(&args.tape, &rows))?;
    Ok(())
}
