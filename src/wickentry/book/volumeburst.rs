//! `book burst` (TK-1125, H-531, PS-1539; a look): is the stick still fed when our order is hit (`alive`), and how large is it for this coin
//! (`burst`). The marks are read from the stored prints and set against the stored lots of cell 1504 (mended exits) and the orders sent and
//! not filled. `--blind` writes the counts and the marks and never touches a lot's money. The page is `kb/task/TK-1125/volume-burst-draft.md`.
//!
//! Owner: «также мне кажется можно что то поделать со всплеском объёма» · «а что там по поводу задержек? ты составил нормальную гипотезу?».

use anyhow::{ensure, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};

use super::noliq::boot;
use super::short::over_tape;
use super::stillflying::{borders, Print};
use super::{
    band, blocks_of, drawdown_of, float, grant, load_based, mean, minus, msd, num, quantile,
    step_before, Days, Lot, Table, DAYS, DEPOSIT, FINE, GRIDS, LAST_DAY,
};
use crate::breakout::feat::pdcompat::date_str;
use crate::wickentry::book::tsv;
use crate::wickentry::tape::CoinTape;
use crate::wickwalk::num::f64_from_i64;

const CELL: u32 = 1504;
const FLIGHT_MS: i64 = 4;
const DAY_MS: i64 = 86_400_000;
const HOUR_MS: i64 = 3_600_000;
/// 1 October 2026
const FIRST_DAY: i64 = 20_727;
/// The halves of the seen days: days under this from 1 October are the first.
const HALF: i64 = 40;
const DRAWS: usize = 4_000;
const DROPPED: &str = "LYNUSDT";
/// The reference of a blow is the last print at or before its first 5 % print less this (`BlowCfg::win_ms`, no `bw` in the cell's keys).
const WIN_MS: i64 = 1_000;
/// How far before that edge the reference print is looked for.
const LOOK_MS: i64 = 60_000;
/// The window of `peak past`.
const PEAK_MS: i64 = 10;
/// The least length of the window of `alive`.
const MIN_D: i64 = 10;
pub(crate) const BORDERS: [f64; 5] = [0.5, 0.2, 0.1, 0.05, 0.0];
/// The clock beside: the order is taken back when not hit within this of its arrival.
const CLOCK_MS: i64 = 20;
const MARKS: [&str; 5] = ["alive", "burst", "back", "alive_count", "peak_past"];
const ALIVE: usize = 0;
const ALIVE_COUNT: usize = 3;
const PEAK: usize = 4;

pub struct Args {
    pub runs: Vec<PathBuf>,
    pub walk: PathBuf,
    pub days: PathBuf,
    pub tape: PathBuf,
    pub out: PathBuf,
    pub threads: usize,
    pub blind: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Marks {
    /// the time of the first print beyond half of the way
    pub t_first: i64,
    /// ms from the first print beyond half of the way to the extreme's print, at least 1
    pub len: i64,
    /// the window of `alive`, ms
    pub d: i64,
    /// $ and prints of the stick's side in the stick
    pub usd: f64,
    pub prints: usize,
    /// $ of the stick's side from the blow's first print to the send, and of both sides
    pub blow_side: f64,
    pub blow_both: f64,
    pub alive: f64,
    pub alive_count: f64,
    pub back: f64,
    /// the largest 10 ms by $ of the move holds the extreme's print
    pub peak_at: bool,
    /// the least `alive` over the moments from the send to T
    pub alive_min: f64,
    /// the latest print a mark of the waiting order read, over T (never above zero)
    pub read_over_t: i64,
    /// the latest print `burst` read, over the send (never above zero)
    pub read_over_send: i64,
}

/// A fill within the cancel's flight of the order's arrival: nobody can take that order back.
pub(crate) fn at_once(t_in: i64, t_order: i64) -> bool {
    t_in - t_order <= FLIGHT_MS
}

/// The stick's side by time, with the running sum of its $.
struct Side {
    t: Vec<i64>,
    sum: Vec<f64>,
}

impl Side {
    fn new(prints: &[Print]) -> Side {
        let mut s = Side {
            t: Vec::new(),
            sum: vec![0.0],
        };
        let mut all = 0.0;
        for x in prints.iter().filter(|x| x.with) {
            all += x.usd;
            s.t.push(x.t);
            s.sum.push(all);
        }
        s
    }
    /// $ and prints in `(a, b]`.
    fn within(&self, a: i64, b: i64) -> (f64, usize) {
        let i = self.t.partition_point(|&t| t <= a);
        let j = self.t.partition_point(|&t| t <= b);
        let at = |k: usize| self.sum.get(k).copied().unwrap_or(0.0);
        (at(j) - at(i), j.saturating_sub(i))
    }
}

/// The marks of one order: `prints` in tape order, `t0` the first ms after the reference print, `dir` +1 for a stick up, `peak` the order's extreme,
/// `end` = T (the fill less the cancel's flight) or the end of an unfilled order's life. Nothing after `end` is read; `burst` and the
/// stick itself stop at `send`. `None` when the tape up to the send does not reach the extreme or the stick's side has no $ in it.
#[allow(clippy::too_many_arguments)]
pub(crate) fn marks(
    prints: &[Print],
    t0: i64,
    ref_price: f64,
    peak: f64,
    dir: f64,
    send: i64,
    end: i64,
) -> Option<Marks> {
    let known = prints.get(..prints.partition_point(|x| x.t <= end.max(send)))?;
    let top = dir * peak;
    let tol = peak.abs() * 1e-9;
    let way = top - dir * ref_price;
    if way <= 0.0 {
        return None;
    }
    let half = dir * ref_price + 0.5 * way;
    let first = known.partition_point(|x| x.t < t0);
    let at_send = known.partition_point(|x| x.t <= send);
    let k_peak = first
        + known
            .get(first..at_send)?
            .iter()
            .position(|x| dir * x.p >= top - tol)?;
    let k_half = first
        + known
            .get(first..=k_peak)?
            .iter()
            .position(|x| dir * x.p > half + tol)?;
    let stick = known.get(k_half..=k_peak)?;
    let t_peak = stick.last()?.t;
    let len = (t_peak - stick.first()?.t).max(1);
    let d = len.max(MIN_D);
    let usd: f64 = stick.iter().filter(|x| x.with).map(|x| x.usd).sum();
    let n = stick.iter().filter(|x| x.with).count();
    if usd <= 0.0 {
        return None;
    }
    let side = Side::new(known);
    let rate = usd / f64_from_i64(len);
    let per_ms = float(n) / f64_from_i64(len);
    let ratio = |tau: i64| side.within(tau - d, tau).0 / (f64_from_i64(d) * rate);
    // the sum only falls when a print leaves the window
    let alive_min = side
        .t
        .iter()
        .map(|&t| t + d)
        .filter(|&tau| tau > send && tau <= end)
        .chain([send, end.max(send)])
        .map(ratio)
        .fold(f64::INFINITY, f64::min);
    let blow = known.get(first..at_send)?;
    let blow_side = blow.iter().filter(|x| x.with).map(|x| x.usd).sum();
    let blow_both = blow.iter().map(|x| x.usd).sum();
    let against: f64 = known
        .iter()
        .skip(k_peak + 1)
        .filter(|x| !x.with && x.t <= end)
        .map(|x| x.usd)
        .sum();
    // the largest 10 ms of the side's $ from the blow's first print to the extreme's
    let climb = Side::new(known.get(first..=k_peak)?);
    let top_end = climb
        .t
        .iter()
        .map(|&t| (climb.within(t - PEAK_MS, t).0, t))
        .max_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))?
        .1;
    Some(Marks {
        t_first: stick.first()?.t,
        len,
        d,
        usd,
        prints: n,
        blow_side,
        blow_both,
        alive: ratio(end),
        alive_count: float(side.within(end - d, end).1) / (f64_from_i64(d) * per_ms),
        back: against / usd,
        peak_at: top_end > t_peak - PEAK_MS,
        alive_min,
        read_over_t: known.last()?.t.min(end.max(send)) - end.max(send),
        read_over_send: blow.last()?.t - send,
    })
}

/// The order is taken back at this border: `alive` falls under it (at 0: to nothing) before T.
pub(crate) fn taken_back(alive_min: f64, border: f64) -> bool {
    if border > 0.0 {
        alive_min < border
    } else {
        alive_min <= 0.0
    }
}

/// What one tape read is asked about.
#[derive(Clone, Debug)]
struct Ask {
    coin: String,
    sd: i8,
    t_blow: i64,
    t_order: i64,
    ref_price: f64,
    extreme: f64,
    /// T of a lot, the end of the life of an order not filled
    end: i64,
}

#[derive(Clone, Copy, Debug, Default)]
struct Got {
    marks: Option<Marks>,
    /// the last print at or before the edge of the reference window stands at the stored reference price
    ref_ok: bool,
    /// a print between the reference and the send reaches the extreme
    reached: bool,
    /// log10 of the blow's $ of the stick's side over the mean $ a minute of the hour before
    burst: Option<f64>,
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

fn got_of(tape: &mut CoinTape, a: &Ask) -> Got {
    let send = a.t_order - FLIGHT_MS;
    let dir = -f64::from(a.sd);
    let edge = a.t_blow - WIN_MS;
    let p = prints(tape, edge - LOOK_MS, a.end.max(send) + 1, dir);
    let t0 = edge + 1;
    let after = p.partition_point(|x| x.t < t0);
    let ref_ok = p
        .get(..after)
        .and_then(<[Print]>::last)
        .is_some_and(|x| (x.p / a.ref_price - 1.0).abs() < 1e-9);
    let reached = p
        .iter()
        .skip(after)
        .any(|x| x.t <= send && dir * x.p >= dir * a.extreme - a.extreme.abs() * 1e-9);
    let marks = marks(&p, t0, a.ref_price, a.extreme, dir, send, a.end);
    // nothing before 1 October is read: a blow in that day's first hour has no norm
    let hour = (edge - HOUR_MS >= FIRST_DAY * DAY_MS)
        .then(|| tape.usd(edge - HOUR_MS, t0, edge - HOUR_MS))
        .filter(|x| x.1 && x.0 > 0.0);
    let burst = marks
        .zip(hour)
        .filter(|(m, _)| m.blow_side > 0.0)
        .map(|(m, (usd, _))| (m.blow_side / (usd / 60.0)).log10());
    Got {
        marks,
        ref_ok,
        reached,
        burst,
    }
}

/// The tape of every ask, coin by coin in the order of their blows.
fn read_tape(args: &Args, asks: &[Ask]) -> Vec<Got> {
    let mut order: Vec<usize> = (0..asks.len()).collect();
    order.sort_by_key(|&i| asks.get(i).map(|a| (a.coin.clone(), a.t_blow)));
    let sorted: Vec<&Ask> = order.iter().filter_map(|&i| asks.get(i)).collect();
    let got = over_tape(
        &args.tape,
        &sorted,
        |a| &a.coin,
        args.threads,
        |tape, a| got_of(tape, a),
    );
    let mut out = vec![Got::default(); asks.len()];
    for (&i, g) in order.iter().zip(got) {
        if let Some(x) = out.get_mut(i) {
            *x = g;
        }
    }
    out
}

/// One lot with its marks.
struct Row<'a> {
    lot: &'a Lot,
    /// the fine step's own deposit takes it
    fine: bool,
    /// every contract's deposit takes it
    every: bool,
    /// left by its stop within 1 s
    stop1s: bool,
    got: Got,
}

impl Row<'_> {
    fn send(&self) -> i64 {
        self.lot.t_order - FLIGHT_MS
    }
    /// log10 of the ms from the signal (the send) to the fill
    fn log_wait(&self) -> f64 {
        f64_from_i64((self.lot.t_in - self.send()).max(1)).log10()
    }
    fn once(&self) -> bool {
        at_once(self.lot.t_in, self.lot.t_order)
    }
    fn v(&self, m: usize) -> Option<f64> {
        if m == 1 {
            return self.got.burst;
        }
        let k = self.got.marks.as_ref()?;
        let v = match m {
            ALIVE | ALIVE_COUNT if self.once() => return None,
            ALIVE => k.alive,
            2 => k.back,
            ALIVE_COUNT => k.alive_count,
            _ => f64::from(u8::from(k.peak_at)),
        };
        v.is_finite().then_some(v)
    }
    fn day(&self) -> i64 {
        self.lot.t_in.div_euclid(DAY_MS) - FIRST_DAY
    }
    /// Is this lot taken out of the deposit by a rule of `TAKE`.
    fn dropped(&self, rule: Rule) -> bool {
        match rule {
            Rule::Never => false,
            Rule::Clock => self.lot.t_in - self.lot.t_order > CLOCK_MS,
            Rule::Alive(b) => {
                !self.once() && self.got.marks.is_some_and(|m| taken_back(m.alive_min, b))
            }
        }
    }
}

#[derive(Clone, Copy)]
enum Rule {
    Never,
    Alive(f64),
    Clock,
}

const TAKE: [(&str, Rule); 7] = [
    ("never", Rule::Never),
    ("alive_under_0.5", Rule::Alive(0.5)),
    ("alive_under_0.2", Rule::Alive(0.2)),
    ("alive_under_0.1", Rule::Alive(0.1)),
    ("alive_under_0.05", Rule::Alive(0.05)),
    ("alive_to_0", Rule::Alive(0.0)),
    ("clock_20ms", Rule::Clock),
];

const SETS: [(&str, bool); 2] = [("fine", true), ("every", false)];
const SIDES: [(&str, i8); 3] = [("all", 0), ("long", 1), ("short", -1)];

fn in_set<'a, 'b>(rows: &'b [Row<'a>], fine: bool, sd: i8) -> Vec<&'b Row<'a>> {
    rows.iter()
        .filter(|r| (if fine { r.fine } else { r.every }) && (sd == 0 || r.lot.sd.signum() == sd))
        .collect()
}

/// The mean `R` of the rows and its band by 3-day blocks.
fn mean_band(v: &[&Row]) -> [f64; 3] {
    let mut by: BTreeMap<i64, (f64, f64)> = BTreeMap::new();
    for r in v {
        let e = by.entry(r.day().div_euclid(3)).or_default();
        e.0 += r.lot.r();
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

/// Mean of the winners over the mean size of the losers.
fn plus_minus(v: impl Iterator<Item = f64>) -> f64 {
    let (wins, losses): (Vec<f64>, Vec<f64>) = v.partition(|&x| x > 0.0);
    mean(&wins) / -mean(&losses)
}

/// The columns of a set of lots; counts and sums are one grid's (the four over 4).
fn cells(v: &[&Row]) -> Vec<String> {
    let n = float(v.len());
    let b = mean_band(v);
    let stops = v.iter().filter(|r| r.stop1s).count();
    let over = |f: fn(&Row) -> f64| mean(&v.iter().map(|r| f(r)).collect::<Vec<_>>());
    vec![
        num(n / GRIDS),
        num(b[0]),
        num(b[1]),
        num(b[2]),
        num(v.iter().map(|r| r.lot.r()).sum::<f64>() / GRIDS),
        num(float(v.iter().filter(|r| r.lot.r() > 0.0).count()) / n),
        num(plus_minus(v.iter().map(|r| r.lot.r()))),
        num(over(|r| r.lot.mfe_r)),
        num(over(|r| r.lot.mae_r)),
        num(float(stops) / GRIDS),
        num(float(stops) / n),
    ]
}

/// (part name, the rows of it, the least and largest mark) of one mark over a set: thirds, `peak past` two classes, `alive` also `at_once`.
fn parts<'a, 'b>(v: &[&'b Row<'a>], m: usize) -> Vec<(&'static str, Vec<&'b Row<'a>>)> {
    let with: Vec<&Row> = v.iter().copied().filter(|r| r.v(m).is_some()).collect();
    let mut out: Vec<(&'static str, Vec<&Row>)> = Vec::new();
    let pick = |keep: &dyn Fn(f64) -> bool| -> Vec<&'b Row<'a>> {
        with.iter()
            .copied()
            .filter(|r| r.v(m).is_some_and(keep))
            .collect()
    };
    if m == PEAK {
        out.push(("before", pick(&|x| x < 0.5)));
        out.push(("at", pick(&|x| x >= 0.5)));
    } else {
        let b = borders(&with.iter().filter_map(|r| r.v(m)).collect::<Vec<_>>());
        out.push(("low", pick(&|x| x <= b.0)));
        out.push(("mid", pick(&|x| x > b.0 && x <= b.1)));
        out.push(("high", pick(&|x| x > b.1)));
    }
    if m == ALIVE || m == ALIVE_COUNT {
        out.push((
            "at_once",
            v.iter()
                .copied()
                .filter(|r| r.once() && r.got.marks.is_some())
                .collect(),
        ));
    }
    out.retain(|p| !p.1.is_empty());
    out
}

fn span(v: &[&Row], m: usize, f: fn(f64, f64) -> f64) -> String {
    v.iter()
        .filter_map(|r| r.v(m))
        .reduce(f)
        .map_or_else(|| "-".to_string(), num)
}

fn thirds(rows: &[Row]) -> Table {
    let mut t = Table::new(
        "burst-thirds.tsv",
        "mark set side part from to lots r_a_lot band_low band_high sum_r won plus_over_minus mfe_r mae_r stop1s share_stop1s",
    );
    for (m, name) in MARKS.iter().enumerate() {
        for (set, fine) in SETS {
            for (side, sd) in SIDES {
                for (part, g) in parts(&in_set(rows, fine, sd), m) {
                    let mut f = vec![
                        (*name).into(),
                        set.into(),
                        side.into(),
                        part.into(),
                        span(&g, m, f64::min),
                        span(&g, m, f64::max),
                    ];
                    f.extend(cells(&g));
                    t.push(&f);
                }
            }
        }
    }
    t
}

/// The clock's classes, ms from the signal to the fill.
const CLOCKS: [(&str, i64, i64); 3] = [
    ("<=20", i64::MIN, 20),
    ("21-1000", 20, 1000),
    (">1000", 1000, i64::MAX),
];

/// `alive` by third (and at once) against the clock's class.
fn cross(rows: &[Row]) -> Table {
    let mut t = Table::new(
        "burst-cross.tsv",
        "set side alive_part signal_to_fill lots r_a_lot band_low band_high sum_r won plus_over_minus mfe_r mae_r stop1s share_stop1s",
    );
    for (set, fine) in SETS {
        for (side, sd) in SIDES {
            for (part, g) in parts(&in_set(rows, fine, sd), ALIVE) {
                for (class, over, up_to) in CLOCKS {
                    let v: Vec<&Row> = g
                        .iter()
                        .copied()
                        .filter(|r| {
                            let ms = r.lot.t_in - r.send();
                            ms > over && ms <= up_to
                        })
                        .collect();
                    if v.is_empty() {
                        continue;
                    }
                    let mut f = vec![set.into(), side.into(), part.into(), class.into()];
                    f.extend(cells(&v));
                    t.push(&f);
                }
            }
        }
    }
    t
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

/// Spearman's correlation of the pairs.
fn rank_corr(pairs: &[(f64, f64)]) -> f64 {
    let x = ranks(&pairs.iter().map(|p| p.0).collect::<Vec<_>>());
    let y = ranks(&pairs.iter().map(|p| p.1).collect::<Vec<_>>());
    let (mx, my) = (mean(&x), mean(&y));
    let (mut xy, mut xx, mut yy) = (0.0, 0.0, 0.0);
    for (&a, &b) in x.iter().zip(&y) {
        xy += (a - mx) * (b - my);
        xx += (a - mx) * (a - mx);
        yy += (b - my) * (b - my);
    }
    xy / (xx * yy).sqrt()
}

/// The slopes of `y` on two ranks at once with every cell's own level taken out; `w` = how often each row's block is drawn.
/// `rows` = (block, cell, x1, x2, y). A second regressor that never moves gives the slope on the first alone.
pub(crate) fn slopes(
    rows: &[(usize, usize, f64, f64, f64)],
    cells: usize,
    w: &[f64],
) -> (f64, f64) {
    let mut s = vec![[0.0; 9]; cells];
    for &(d, c, a, b, y) in rows {
        let k = w.get(d).copied().unwrap_or(0.0);
        if let Some(s) = s.get_mut(c) {
            for (x, v) in s
                .iter_mut()
                .zip([1.0, a, b, y, a * a, a * b, b * b, a * y, b * y])
            {
                *x += k * v;
            }
        }
    }
    let [mut aa, mut ab, mut bb, mut ay, mut by] = [0.0; 5];
    for [n, a, b, y, a2, x, b2, p, q] in s {
        if n > 0.0 {
            aa += a2 - a * a / n;
            ab += x - a * b / n;
            bb += b2 - b * b / n;
            ay += p - a * y / n;
            by += q - b * y / n;
        }
    }
    if bb <= 0.0 {
        return (ay / aa, f64::NAN);
    }
    let det = aa * bb - ab * ab;
    ((ay * bb - by * ab) / det, (by * aa - ay * ab) / det)
}

/// The slope of `R` on a mark's rank (0 = lowest, 1 = highest), alone and with the clock beside it, and the clock's the same way;
/// every (side, month) holds its own level; 3-day blocks drawn.
fn lines(rows: &[Row]) -> Table {
    let mut t = Table::new(
        "burst-lines.tsv",
        "mark set side days lots line slope band_low band_high p_at_or_under_zero",
    );
    for (m, name) in [(ALIVE, "alive"), (1, "burst"), (ALIVE_COUNT, "alive_count")] {
        for (set, fine) in SETS {
            for (side, sd) in SIDES {
                for (days, lo, hi) in [
                    ("all", 0, i64::MAX),
                    ("first_half", 0, HALF),
                    ("second_half", HALF, i64::MAX),
                ] {
                    let v: Vec<&Row> = in_set(rows, fine, sd)
                        .into_iter()
                        .filter(|r| r.v(m).is_some() && r.day() >= lo && r.day() < hi)
                        .collect();
                    let x = ranks(&v.iter().filter_map(|r| r.v(m)).collect::<Vec<_>>());
                    let c = ranks(&v.iter().map(|r| r.log_wait()).collect::<Vec<_>>());
                    let mut blocks: Vec<i64> = Vec::new();
                    let mut held: Vec<(i8, usize)> = Vec::new();
                    let place: Vec<(usize, usize)> = v
                        .iter()
                        .map(|r| {
                            let key = (r.lot.sd, r.lot.month());
                            let cell = held.iter().position(|k| *k == key).unwrap_or_else(|| {
                                held.push(key);
                                held.len() - 1
                            });
                            let b = r.day().div_euclid(3);
                            let block = blocks.iter().position(|k| *k == b).unwrap_or_else(|| {
                                blocks.push(b);
                                blocks.len() - 1
                            });
                            (block, cell)
                        })
                        .collect();
                    let data = |second: &dyn Fn(usize) -> f64, first: &[f64]| {
                        place
                            .iter()
                            .zip(&v)
                            .enumerate()
                            .map(|(i, (&(b, c), r))| {
                                let a = first.get(i).copied().unwrap_or(0.0);
                                (b, c, a, second(i), r.lot.r())
                            })
                            .collect::<Vec<_>>()
                    };
                    let none = |_: usize| 0.0;
                    let clock = |i: usize| c.get(i).copied().unwrap_or(0.0);
                    let (alone, clock_alone, both) =
                        (data(&none, &x), data(&none, &c), data(&clock, &x));
                    let n = held.len();
                    let mut row =
                        |line: &str, d: &[(usize, usize, f64, f64, f64)], second: bool| {
                            let b = boot(blocks.len(), DRAWS, 1, |w| {
                                let s = slopes(d, n, w);
                                if second {
                                    s.1
                                } else {
                                    s.0
                                }
                            });
                            t.push(&[
                                name.into(),
                                set.into(),
                                side.into(),
                                days.into(),
                                num(float(v.len()) / GRIDS),
                                line.into(),
                                num(b[0]),
                                num(b[1]),
                                num(b[2]),
                                num(b[4]),
                            ]);
                        };
                    row("mark_alone", &alone, false);
                    row("clock_alone", &clock_alone, false);
                    row("mark_with_clock_held", &both, false);
                    row("clock_with_mark_held", &both, true);
                }
            }
        }
    }
    t
}

/// The mean over the grids of each grid's drawdown of the $ booked at the exits.
fn drawdown(v: &[&Row]) -> f64 {
    let mut by: BTreeMap<u32, Vec<(i64, f64)>> = BTreeMap::new();
    for r in v {
        by.entry(r.lot.phase)
            .or_default()
            .push((r.lot.t_out, r.lot.usd()));
    }
    mean(
        &by.values_mut()
            .map(|x| drawdown_of(x).0)
            .collect::<Vec<_>>(),
    )
}

/// The owner's full set of each rule of the take-back, nothing replacing a dropped lot.
fn take(rows: &[Row]) -> Table {
    let mut t = Table::new(
        "burst-take.tsv",
        "set side rule lots_dropped trades usd pct_of_500 dd_usd usd_at_dd_of_live sharpe won plus_over_minus worst_usd mfe_r mae_r oct_usd nov_usd dec_usd d_vs_live d_low d_high stop1s",
    );
    for (set, fine) in SETS {
        for (side, sd) in SIDES {
            let all = in_set(rows, fine, sd);
            let live: Vec<&Lot> = all.iter().map(|r| r.lot).collect();
            let was = blocks_of(live.iter().copied(), Lot::usd);
            let live_dd = drawdown(&all);
            for (name, rule) in TAKE {
                let v: Vec<&Row> = all.iter().copied().filter(|r| !r.dropped(rule)).collect();
                let lots: Vec<&Lot> = v.iter().map(|r| r.lot).collect();
                let blocks = blocks_of(lots.iter().copied(), Lot::usd);
                let usd: f64 = blocks.iter().sum();
                let diff = band(&minus(&blocks, &was), DRAWS, 1);
                let dd = drawdown(&v);
                let mut daily = vec![0.0; DAYS];
                for l in &lots {
                    if let Some(x) = daily.get_mut(l.day()) {
                        *x += l.usd() / GRIDS;
                    }
                }
                let n = float(v.len());
                let month = |m: usize| {
                    lots.iter()
                        .filter(|l| l.month() == m)
                        .map(|l| l.usd())
                        .sum::<f64>()
                        / GRIDS
                };
                t.push(&[
                    set.into(),
                    side.into(),
                    name.into(),
                    num(float(all.len() - v.len()) / GRIDS),
                    num(n / GRIDS),
                    num(usd),
                    num(usd / DEPOSIT * 100.0),
                    num(dd),
                    num(usd * live_dd / dd),
                    num(msd(&daily) * 365f64.sqrt()),
                    num(float(lots.iter().filter(|l| l.usd() > 0.0).count()) / n),
                    num(plus_minus(lots.iter().map(|l| l.usd()))),
                    num(lots.iter().map(|l| l.usd()).fold(f64::NAN, f64::min)),
                    num(mean(&lots.iter().map(|l| l.mfe_r).collect::<Vec<_>>())),
                    num(mean(&lots.iter().map(|l| l.mae_r).collect::<Vec<_>>())),
                    num(month(0)),
                    num(month(1)),
                    num(month(2)),
                    num(diff.0),
                    num(diff.1),
                    num(diff.2),
                    num(float(v.iter().filter(|r| r.stop1s).count()) / GRIDS),
                ]);
            }
        }
    }
    t
}

/// One order sent and not filled.
struct Lost {
    sd: i8,
    fine: bool,
    got: Got,
}

/// The orders not filled by class of `alive` at the end of their life, against the thirds' borders of the filled lots; counts only.
fn lost_table(rows: &[Row], lost: &[Lost]) -> Table {
    let mut t = Table::new(
        "burst-lost.tsv",
        "set side orders_a_grid with_alive low mid high under_0.5 under_0.2 under_0.1 under_0.05 at_0 border_low border_high",
    );
    for (set, fine) in SETS {
        for (side, sd) in SIDES {
            let b = borders(
                &in_set(rows, fine, sd)
                    .iter()
                    .filter_map(|r| r.v(ALIVE))
                    .collect::<Vec<_>>(),
            );
            let all: Vec<&Lost> = lost
                .iter()
                .filter(|l| (!fine || l.fine) && (sd == 0 || l.sd == sd))
                .collect();
            let a: Vec<f64> = all
                .iter()
                .filter_map(|l| l.got.marks.map(|m| m.alive))
                .collect();
            let count = |keep: &dyn Fn(f64) -> bool| {
                num(float(a.iter().filter(|&&x| keep(x)).count()) / GRIDS)
            };
            let mut f = vec![
                set.to_string(),
                side.to_string(),
                num(float(all.len()) / GRIDS),
                num(float(a.len()) / GRIDS),
                count(&|x| x <= b.0),
                count(&|x| x > b.0 && x <= b.1),
                count(&|x| x > b.1),
            ];
            f.extend(
                BORDERS
                    .iter()
                    .map(|&border| count(&|x| taken_back(x, border))),
            );
            f.push(num(b.0));
            f.push(num(b.1));
            t.push(&f);
        }
    }
    t
}

/// Counts, the marks' rank correlations, the classes and the look-ahead check; nothing of a lot's money.
fn blind(rows: &[Row]) -> Table {
    let mut t = Table::new("burst-blind.tsv", "set side row value");
    for (set, fine) in SETS {
        for (side, sd) in SIDES {
            let v = in_set(rows, fine, sd);
            let marked: Vec<&Row> = v
                .iter()
                .copied()
                .filter(|r| r.got.marks.is_some())
                .collect();
            let grid = |n: usize| float(n) / GRIDS;
            let count = |keep: &dyn Fn(&Row) -> bool| grid(v.iter().filter(|r| keep(r)).count());
            let mut out: Vec<(String, f64)> = vec![
                ("lots".into(), grid(v.len())),
                ("lots_with_marks".into(), grid(marked.len())),
                (
                    "lots_without_burst".into(),
                    count(&|r| r.got.burst.is_none()),
                ),
                ("at_once".into(), count(&|r| r.once())),
                (
                    "coins".into(),
                    float(
                        v.iter()
                            .map(|r| r.lot.coin.as_str())
                            .collect::<BTreeSet<_>>()
                            .len(),
                    ),
                ),
                (
                    "stick_under_10ms".into(),
                    count(&|r| r.got.marks.is_some_and(|m| m.len < MIN_D)),
                ),
                (
                    "stick_of_1ms".into(),
                    count(&|r| r.got.marks.is_some_and(|m| m.len == 1)),
                ),
                (
                    "stick_starts_before_the_5pct_print".into(),
                    count(&|r| r.got.marks.is_some_and(|m| m.t_first < r.lot.t_blow)),
                ),
                ("reference_print_differs".into(), count(&|r| !r.got.ref_ok)),
                (
                    "no_mark_extreme_not_printed".into(),
                    count(&|r| r.got.marks.is_none() && !r.got.reached),
                ),
            ];
            for (name, f) in [
                (
                    "len_ms",
                    (|r: &Row| r.got.marks.map(|m| f64_from_i64(m.len))) as fn(&Row) -> Option<f64>,
                ),
                ("signal_to_fill_ms", |r| {
                    Some(f64_from_i64(r.lot.t_in - r.send()))
                }),
                ("alive", |r| r.v(ALIVE)),
                ("alive_min", |r| {
                    r.got.marks.filter(|_| !r.once()).map(|m| m.alive_min)
                }),
                ("burst", |r| r.v(1)),
                ("back", |r| r.v(2)),
                ("alive_count", |r| r.v(ALIVE_COUNT)),
                ("peak_at", |r| r.v(PEAK)),
            ] {
                let mut x: Vec<f64> = v.iter().filter_map(|r| f(r)).collect();
                x.sort_by(f64::total_cmp);
                if name == "peak_at" {
                    out.push(("peak_at_share".into(), mean(&x)));
                    continue;
                }
                for p in [100, 250, 333, 500, 667, 750, 900] {
                    out.push((format!("{name}_p{}", p / 10), quantile(&x, p)));
                }
            }
            let corr = |a: &dyn Fn(&Row) -> Option<f64>, b: &dyn Fn(&Row) -> Option<f64>| {
                rank_corr(&v.iter().filter_map(|r| a(r).zip(b(r))).collect::<Vec<_>>())
            };
            let alive = |r: &Row| r.v(ALIVE);
            let burst = |r: &Row| r.v(1);
            let wait = |r: &Row| Some(r.log_wait());
            let len = |r: &Row| r.got.marks.map(|m| f64_from_i64(m.len));
            let blow = |r: &Row| r.got.marks.map(|m| m.blow_both);
            let depth = |r: &Row| Some((r.lot.extreme / r.lot.ref_price - 1.0).abs());
            let vol = |r: &Row| r.lot.vol;
            for (name, x) in [
                ("corr_alive_signal_to_fill", corr(&alive, &wait)),
                ("corr_alive_len", corr(&alive, &len)),
                ("corr_alive_burst", corr(&alive, &burst)),
                ("corr_alive_blow_usd", corr(&alive, &blow)),
                ("corr_alive_depth", corr(&alive, &depth)),
                ("corr_alive_day_usd", corr(&alive, &vol)),
                (
                    "corr_alive_count",
                    corr(&alive, &|r: &Row| r.v(ALIVE_COUNT)),
                ),
                ("corr_burst_blow_usd", corr(&burst, &blow)),
                ("corr_burst_depth", corr(&burst, &depth)),
                ("corr_burst_day_usd", corr(&burst, &vol)),
                ("corr_burst_signal_to_fill", corr(&burst, &wait)),
            ] {
                out.push((name.into(), x));
            }
            for (name, rule) in TAKE {
                out.push((format!("dropped_{name}"), count(&|r| r.dropped(rule))));
            }
            for (part, g) in parts(&v, ALIVE) {
                for (class, over, up_to) in CLOCKS {
                    let n = g
                        .iter()
                        .filter(|r| {
                            let ms = r.lot.t_in - r.send();
                            ms > over && ms <= up_to
                        })
                        .count();
                    out.push((format!("alive_{part}_fill_{class}ms"), grid(n)));
                }
            }
            let late = |f: fn(&Marks) -> i64| {
                marked
                    .iter()
                    .filter_map(|r| r.got.marks.as_ref().map(f))
                    .max()
                    .map_or(f64::NAN, f64_from_i64)
            };
            out.push((
                "latest_print_read_over_t_ms".into(),
                late(|m| m.read_over_t),
            ));
            out.push((
                "latest_print_of_burst_over_send_ms".into(),
                late(|m| m.read_over_send),
            ));
            for (name, x) in out {
                t.push(&[set.into(), side.into(), name, num(x)]);
            }
        }
    }
    t
}

fn lots_table(rows: &[Row], money: bool) -> Table {
    let mut t = Table::new(
        "burst-lots.tsv",
        "coin sd grid t_send t_order t_in fine every at_once len_ms stick_usd stick_prints blow_side_usd alive alive_min alive_count burst back peak_at r stop1s",
    );
    let opt = |x: Option<f64>| x.map_or_else(|| "-".to_string(), |v| format!("{v:.6}"));
    for r in rows {
        let m = r.got.marks;
        t.push(&[
            r.lot.coin.clone(),
            r.lot.sd.to_string(),
            r.lot.phase.to_string(),
            r.send().to_string(),
            r.lot.t_order.to_string(),
            r.lot.t_in.to_string(),
            u8::from(r.fine).to_string(),
            u8::from(r.every).to_string(),
            u8::from(r.once()).to_string(),
            opt(m.map(|m| f64_from_i64(m.len))),
            opt(m.map(|m| m.usd)),
            opt(m.map(|m| float(m.prints))),
            opt(m.map(|m| m.blow_side)),
            opt(m.map(|m| m.alive)),
            opt(m.map(|m| m.alive_min)),
            opt(m.map(|m| m.alive_count)),
            opt(r.got.burst),
            opt(m.map(|m| m.back)),
            opt(m.map(|m| f64::from(u8::from(m.peak_at)))),
            opt(money.then(|| r.lot.r())),
            u8::from(money && r.stop1s).to_string(),
        ]);
    }
    t
}

/// The prints by millisecond, `ms low high $with $against` from `zero`; a long path keeps its ends.
fn path(p: &[Print], zero: i64) -> String {
    let lines: Vec<String> = p
        .chunk_by(|a, b| a.t == b.t)
        .filter_map(|c| {
            let first = c.first()?;
            let lo = c.iter().map(|x| x.p).fold(f64::INFINITY, f64::min);
            let hi = c.iter().map(|x| x.p).fold(f64::NEG_INFINITY, f64::max);
            let sum = |w: bool| c.iter().filter(|x| x.with == w).map(|x| x.usd).sum::<f64>();
            Some(format!(
                "  {:>6} {lo} {hi} with={:.2} against={:.2}\n",
                first.t - zero,
                sum(true),
                sum(false)
            ))
        })
        .collect();
    const KEEP: usize = 40;
    if lines.len() <= 2 * KEEP {
        return lines.concat();
    }
    let head: String = lines.iter().take(KEEP).cloned().collect();
    let tail: String = lines.iter().skip(lines.len() - KEEP).cloned().collect();
    format!(
        "{head}  ... {} ms left out ...\n{tail}",
        lines.len() - 2 * KEEP
    )
}

fn one_by_hand(root: &Path, r: &Row, class: &str) -> String {
    let l = r.lot;
    let dir = -f64::from(l.sd);
    let (send, t) = (r.send(), l.t_in - FLIGHT_MS);
    let mut tape = CoinTape::with_last_day(root, &l.coin, LAST_DAY);
    let p = prints(&mut tape, l.t_blow - WIN_MS, t.max(send) + 1, dir);
    let d = r.got.marks.map_or(MIN_D, |m| m.d);
    let window: Vec<Print> = p
        .iter()
        .copied()
        .filter(|x| x.t > t - d && x.t <= t)
        .collect();
    let from = r.got.marks.map_or(l.t_blow, |m| m.t_first) - MIN_D;
    let climb: Vec<Print> = p
        .iter()
        .copied()
        .filter(|x| x.t >= from && x.t <= send)
        .collect();
    format!(
        "## {class} {} sd={} grid={} {} t_blow={} send=0 arrival={} fill={} T={} ref={} extreme={}\n# {:?} burst={:?}\nfrom 10 ms before the stick to the send (ms from the send):\n{}the window (T - {d}, T] (ms from T):\n{}",
        l.coin,
        l.sd,
        l.phase,
        date_str(send.div_euclid(DAY_MS)),
        l.t_blow - send,
        l.t_order - send,
        l.t_in - send,
        t - send,
        l.ref_price,
        l.extreme,
        r.got.marks,
        r.got.burst,
        path(&climb, send),
        path(&window, t),
    )
}

/// The two trades named in the brief and five lots a class (fine step, one row a trade, spread over the classes' marks).
fn by_hand(root: &Path, rows: &[Row]) -> String {
    // FIGHTUSDT short 14 December 14:32:06, POWERUSDT short 11 December 10:25:24 (UTC)
    const NAMED: [(&str, i64); 2] = [
        ("FIGHTUSDT", 1_797_258_726_000),
        ("POWERUSDT", 1_796_984_724_000),
    ];
    let mut text = String::new();
    for (coin, at) in NAMED {
        let found = rows.iter().find(|r| {
            r.lot.coin == coin && r.lot.sd < 0 && (at - 1_000..at + 2_000).contains(&r.lot.t_in)
        });
        match found {
            Some(r) => text.push_str(&one_by_hand(root, r, "named")),
            None => text.push_str(&format!("## named {coin} at {at}: no lot\n")),
        }
    }
    let all = in_set(rows, true, 0);
    for (part, mut g) in parts(&all, ALIVE) {
        g.sort_by_key(|r| (r.lot.t_in, r.lot.phase));
        let mut seen = HashSet::new();
        g.retain(|r| seen.insert((r.lot.coin.clone(), r.lot.t_in.div_euclid(1_000))));
        let step = (g.len() / 5).max(1);
        for r in g.iter().step_by(step).take(5) {
            text.push_str(&one_by_hand(root, r, part));
        }
    }
    text
}

fn read_stops(runs: &[PathBuf]) -> Result<HashSet<(u32, String, i8, i64)>> {
    let mut out = HashSet::new();
    for dir in runs {
        let (head, lines) = tsv::open(&dir.join("rr-lots.tsv"))?;
        let at = tsv::places(&head, ["cell", "phase", "coin", "sd", "t_in_ms", "end"])?;
        for line in lines {
            let line = line?;
            let [cell, phase, coin, sd, t_in, end] = tsv::fields(&line, &at)?;
            if tsv::parse::<u32>(cell)? == CELL && end == "stop" {
                out.insert((
                    tsv::parse(phase)?,
                    coin.into(),
                    tsv::parse(sd)?,
                    tsv::parse(t_in)?,
                ));
            }
        }
    }
    Ok(out)
}

/// The orders of the cell that were sent and not filled.
fn read_lost(runs: &[PathBuf]) -> Result<Vec<Ask>> {
    let mut out = Vec::new();
    for dir in runs {
        let (head, lines) = tsv::open(&dir.join("blow-orders.tsv"))?;
        let at = tsv::places(
            &head,
            [
                "cell",
                "coin",
                "sd",
                "t_blow_ms",
                "t_order_ms",
                "t_gone_ms",
                "gone",
                "ref_price",
                "extreme",
            ],
        )?;
        for line in lines {
            let line = line?;
            let [cell, coin, sd, t_blow, t_order, t_gone, gone, ref_price, extreme] =
                tsv::fields(&line, &at)?;
            let t_order: i64 = tsv::parse(t_order)?;
            if tsv::parse::<u32>(cell)? != CELL
                || coin == DROPPED
                || gone == "filled"
                || gone == "not sent"
                || t_order == 0
            {
                continue;
            }
            out.push(Ask {
                coin: coin.into(),
                sd: tsv::parse(sd)?,
                t_blow: tsv::parse(t_blow)?,
                t_order,
                ref_price: tsv::parse(ref_price)?,
                extreme: tsv::parse(extreme)?,
                end: tsv::parse(t_gone)?,
            });
        }
    }
    Ok(out)
}

fn step_of(a: &Ask, days: &Days) -> Option<f64> {
    let day = a.t_blow.div_euclid(DAY_MS);
    days.get(&(a.coin.clone(), day - 1))
        .or_else(|| days.get(&(a.coin.clone(), day)))
        .map(|x| f64_from_i64(x.1) / 1e8 / a.extreme)
}

pub fn run(args: &Args) -> Result<()> {
    let (_, days, mut lots) = load_based(&args.runs, &args.walk, &args.days, CELL)?;
    lots.retain(|l| l.cell == CELL);
    ensure!(!lots.is_empty(), "no lot of cell {CELL}");
    for l in &mut lots {
        l.step = step_before(l, &days);
    }
    let all: Vec<&Lot> = lots.iter().collect();
    let fine: Vec<&Lot> = all.iter().copied().filter(|l| l.fine()).collect();
    let taken = |v: &[&Lot]| {
        grant(v)
            .into_iter()
            .map(std::ptr::from_ref)
            .collect::<HashSet<*const Lot>>()
    };
    let (fine_book, every_book) = (taken(&fine), taken(&all));
    let book: Vec<&Lot> = all
        .iter()
        .copied()
        .filter(|&l| {
            let key = std::ptr::from_ref(l);
            fine_book.contains(&key) || every_book.contains(&key)
        })
        .collect();
    ensure!(
        book.iter().all(|l| l.t_order > 0 && l.extreme > 0.0),
        "a lot without its order"
    );
    let mut asks: Vec<Ask> = book
        .iter()
        .map(|l| Ask {
            coin: l.coin.clone(),
            sd: l.sd,
            t_blow: l.t_blow,
            t_order: l.t_order,
            ref_price: l.ref_price,
            extreme: l.extreme,
            end: l.t_in - FLIGHT_MS,
        })
        .collect();
    let unfilled = read_lost(&args.runs)?;
    asks.extend(unfilled.iter().cloned());
    let got = read_tape(args, &asks);
    let stops = read_stops(&args.runs)?;
    let mut seen: HashMap<*const Lot, Got> = HashMap::new();
    for (&l, &g) in book.iter().zip(&got) {
        seen.insert(std::ptr::from_ref(l), g);
    }
    let rows: Vec<Row> = book
        .iter()
        .map(|&lot| {
            let key = std::ptr::from_ref(lot);
            Row {
                lot,
                fine: fine_book.contains(&key),
                every: every_book.contains(&key),
                stop1s: lot.t_out - lot.t_in <= 1_000
                    && stops.contains(&(lot.phase, lot.coin.clone(), lot.sd, lot.t_in)),
                got: seen.get(&key).copied().unwrap_or_default(),
            }
        })
        .collect();
    let lost: Vec<Lost> = unfilled
        .iter()
        .zip(got.iter().skip(book.len()))
        .map(|(a, &got)| Lost {
            sd: a.sd,
            fine: step_of(a, &days).is_some_and(|s| s < FINE),
            got,
        })
        .collect();
    std::fs::create_dir_all(&args.out)?;
    blind(&rows).write(&args.out)?;
    lots_table(&rows, !args.blind).write(&args.out)?;
    lost_table(&rows, &lost).write(&args.out)?;
    std::fs::write(args.out.join("burst-hand.txt"), by_hand(&args.tape, &rows))?;
    if args.blind {
        return Ok(());
    }
    for t in [take(&rows), thirds(&rows), cross(&rows), lines(&rows)] {
        t.write(&args.out)?;
    }
    Ok(())
}
