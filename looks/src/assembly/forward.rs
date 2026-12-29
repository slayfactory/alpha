//! H-619 (`kb/task/TK-1125/forward.md`): the levers chosen on one range by a greedy path, read on the other. One lever a slot; the
//! score is the set's $ at live's largest fall in one 500 $ deposit a grid.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use anyhow::{ensure, Context, Result};

mod clean;
mod widths;

pub(super) use clean::set_widths as write_set_widths;
pub(super) use clean::write as write_clean;
pub(super) use widths::write as write_widths;

use super::read::{Cell, Range, PLACES, STOPS};
use super::rows::{self, dealt, Part, Prep};
use super::Args;
use crate::bgrid::rows::band;
use crate::fastturn::load::Cases;
use crate::fastturn::money::{end, month, stats, Stats};
use crate::longline::deal::{Extra, Memory, Rule};
use crate::longline::still;
use crate::riskset::lots::{DAY_MS, HOUR_MS};
use crate::riskset::money::{scale, Trade};

const SIREN: &str = "SIRENUSDT";
const LIFE: i64 = 1_000;
const DRAWS: usize = 4_000;
/// Days of each range with lots: 2 February - 31 July, 1 October - 18 December.
const DAYS_G: f64 = 180.0;
const DAYS_F: f64 = 79.0;
const EDGE: usize = 11;
const HALF_WAY: usize = 12;
const RESTING_AT: usize = 9;
const HOURS: [u32; 5] = [1, 2, 4, 8, 24];
const RANGES_PCT: [u32; 4] = [5, 10, 15, 20];
const SHARES: [(f64, &str); 4] = [
    (1.0 / 3.0, "1/3"),
    (0.5, "1/2"),
    (2.0 / 3.0, "2/3"),
    (1.0, "all"),
];

#[derive(Clone, Copy, PartialEq)]
struct Part1 {
    place: usize,
    share: f64,
}

#[derive(Clone, Copy, PartialEq, Default)]
struct Set {
    near: bool,
    /// (window, range)
    still: Option<(usize, f64)>,
    stop: Option<usize>,
    life: bool,
    size: bool,
    ke: bool,
    long: Option<Part1>,
    short: Option<Part1>,
}

#[derive(Clone, Copy)]
enum Var {
    Near,
    Still(usize, f64),
    Stop(usize),
    Life,
    Size,
    Ke,
    Long(Part1),
    Short(Part1),
}

const SLOTS: [&str; 8] = [
    "entry: 0.05 % short",
    "long on a still coin",
    "the stop's sale",
    "order life 1 s",
    "size by the book",
    "step before coarsening",
    "part taken early, long",
    "part taken early, short",
];

impl Var {
    fn slot(self) -> usize {
        match self {
            Var::Near => 0,
            Var::Still(..) => 1,
            Var::Stop(_) => 2,
            Var::Life => 3,
            Var::Size => 4,
            Var::Ke => 5,
            Var::Long(_) => 6,
            Var::Short(_) => 7,
        }
    }

    fn name(self) -> String {
        let part = |p: Part1| match p.place {
            EDGE => "saw's edge".to_string(),
            HALF_WAY => "half way to the edge".to_string(),
            i => {
                let share = SHARES
                    .iter()
                    .find(|s| (s.0 - p.share).abs() < 1e-9)
                    .map_or("?", |s| s.1);
                format!("{} {share}", PLACES.get(i).map_or("?", |x| x.0))
            }
        };
        match self {
            Var::Near => "near limit 0.05 %".into(),
            Var::Still(w, b) => format!(
                "still {} h under {:.0} %",
                HOURS.get(w).copied().unwrap_or(0),
                b * 100.0
            ),
            Var::Stop(i) if i >= RESTING_AT => format!(
                "resting stop, {}",
                if i == RESTING_AT {
                    "the crossing print"
                } else {
                    "the next print"
                }
            ),
            Var::Stop(i) => {
                let (off, wait) = STOPS.get(i).copied().unwrap_or((0.0, 0));
                if off == 0.0 {
                    format!("limit at the stop {wait} ms")
                } else {
                    let side = if off > 0.0 { "better" } else { "worse" };
                    format!("limit {} % {side} {wait} ms", off.abs() * 100.0)
                }
            }
            Var::Life => "life 1 s".into(),
            Var::Size => "size by the book".into(),
            Var::Ke => "Ke".into(),
            Var::Long(p) => format!("long part {}", part(p)),
            Var::Short(p) => format!("short part {}", part(p)),
        }
    }

    fn add(self, mut s: Set) -> Option<Set> {
        let free = match self {
            Var::Near => !s.near,
            Var::Still(..) => s.still.is_none(),
            Var::Stop(_) => s.stop.is_none(),
            Var::Life => !s.life,
            Var::Size => !s.size,
            Var::Ke => !s.ke,
            Var::Long(_) => s.long.is_none(),
            Var::Short(_) => s.short.is_none(),
        };
        if !free {
            return None;
        }
        match self {
            Var::Near => s.near = true,
            Var::Still(w, b) => s.still = Some((w, b)),
            Var::Stop(i) => s.stop = Some(i),
            Var::Life => s.life = true,
            Var::Size => s.size = true,
            Var::Ke => s.ke = true,
            Var::Long(p) => s.long = Some(p),
            Var::Short(p) => s.short = Some(p),
        }
        Some(s)
    }
}

fn variants() -> Vec<Var> {
    let mut out = vec![Var::Near];
    for w in 0..HOURS.len() {
        for pct in RANGES_PCT {
            out.push(Var::Still(w, f64::from(pct) / 100.0));
        }
    }
    // the nine limits, then the two resting sales
    out.extend((0..STOPS.len() + 2).map(Var::Stop));
    out.extend([Var::Life, Var::Size, Var::Ke]);
    for long in [true, false] {
        let make = |p| if long { Var::Long(p) } else { Var::Short(p) };
        for place in 0..PLACES.len() {
            for (share, _) in SHARES {
                out.push(make(Part1 { place, share }));
            }
        }
        for place in [EDGE, HALF_WAY] {
            out.push(make(Part1 { place, share: 1.0 }));
        }
    }
    out
}

/// The month a lot belongs to, by the months' clock (GMT+4): the evening after 20:00 UTC of the range's last day stays in the
/// last month, as the stats count it.
fn month_of(c: &Cases, t_in: i64) -> u32 {
    month(t_in.min(end(c)))
}

/// The lots of a cell as a set takes them: the line's lots stay whole and outside the risk set's levers and the parts.
fn prepare(cell: &Cell, set: &Set, months: Option<&BTreeSet<u32>>) -> Vec<Prep> {
    let kept = set.ke.then_some(Memory::EveningCarried);
    let rule = Rule {
        kept,
        extra: set.still.map_or(Extra::None, |(w, b)| Extra::Still(w, b)),
        ..Rule::LIVE
    };
    let list = Rule {
        kept,
        extra: Extra::None,
        ..Rule::LIVE
    };
    let c = &cell.study.cases;
    let mut out = Vec::new();
    for (at, (((l, m), i), r)) in c
        .lots
        .iter()
        .zip(&c.meta)
        .zip(&cell.study.info)
        .zip(&cell.reads)
        .enumerate()
    {
        // lots of 1 February are out: their windows would reach a closed day
        if l.t_in.div_euclid(DAY_MS) <= still::floor()
            || months.is_some_and(|x| !x.contains(&month_of(c, l.t_in)))
            || rule.class(l, i).is_none()
        {
            continue;
        }
        let listed = list.class(l, i).is_some();
        if listed && set.life && m.wait > LIFE {
            continue;
        }
        let size = l.size * if listed && set.size { scale(l) } else { 1.0 };
        if size <= 0.0 {
            continue;
        }
        let part = if l.sd > 0 { set.long } else { set.short };
        let mut take: Option<Part> = None;
        if let (true, Some(p)) = (listed, part) {
            take = match p.place {
                EDGE if r.sawed => r.takes.first().and_then(Option::as_ref),
                EDGE => None,
                HALF_WAY => r.takes.get(1).and_then(Option::as_ref),
                // the risk set's own 2.5 %: the stored level and prints
                2 => None,
                i => r.places.get(i).and_then(Option::as_ref),
            }
            .map(|t| (t.price, p.share, t.quals.clone()));
            if p.place == 2 {
                take = Some((l.lim, p.share, l.quals.clone()));
            }
        }
        let mut lot = l.clone();
        lot.path.clear();
        lot.quals.clear();
        if let Some(Some((t, net))) = set.stop.and_then(|k| r.stops.get(k)) {
            // a sale earlier than the stored one ends the part's prints
            if *t < lot.t_out {
                if let Some(x) = take.as_mut() {
                    x.2.retain(|q| q.0 < *t);
                }
            }
            lot.t_out = *t;
            lot.net = *net;
        }
        out.push(Prep {
            at,
            line: !listed,
            stick: false,
            lot,
            size,
            take,
        });
    }
    out
}

/// Which lots a reading takes: ranges (and months of them), in time order.
#[derive(Clone)]
struct Window<'a> {
    ranges: Vec<&'a Range>,
    months: Option<BTreeSet<u32>>,
    flight: i64,
}

impl<'a> Window<'a> {
    fn of(r: &'a Range, flight: i64) -> Self {
        Window {
            ranges: vec![r],
            months: None,
            flight,
        }
    }

    fn cell(&self, r: &'a Range, near: bool) -> Result<&'a Cell> {
        r.cell(self.flight, near, false)
            .with_context(|| format!("{}: no cell at {} ms", r.name, self.flight))
    }

    fn preps(&self, set: &Set) -> Result<Vec<Prep>> {
        let mut out = Vec::new();
        for r in &self.ranges {
            out.extend(prepare(self.cell(r, set.near)?, set, self.months.as_ref()));
        }
        Ok(out)
    }

    /// The last range's cases: the stats' clock of months.
    fn cases(&self) -> Result<&'a Cases> {
        let last: &'a Range = self.ranges.last().context("a window of no range")?;
        Ok(&self.cell(last, false)?.study.cases)
    }
}

/// The factor of every size at which the largest fall is `fall`.
fn factor(c: &Cases, prep: &[Prep], fall: f64) -> f64 {
    let mut by = 1.0;
    let mut best = (1.0, f64::INFINITY);
    for _ in 0..16 {
        let s = stats(c, &dealt(prep, by));
        if (s.fall - fall).abs() < best.1 {
            best = (by, (s.fall - fall).abs());
        }
        if s.fall <= 0.0 || (s.fall - fall).abs() < 0.05 {
            break;
        }
        by *= fall / s.fall;
    }
    best.0
}

/// A set's score in a window and the books behind it.
struct Eval {
    k: f64,
    score: f64,
    prep: Vec<Prep>,
}

impl Eval {
    fn new(w: &Window<'_>, set: &Set, live_fall: f64) -> Result<Eval> {
        let c = w.cases()?;
        let prep = w.preps(set)?;
        let k = factor(c, &prep, live_fall);
        let score = stats(c, &dealt(&prep, k)).usd;
        Ok(Eval { k, score, prep })
    }

    /// $ of the sized book by 3-day block.
    fn blocks(&self) -> BTreeMap<i64, f64> {
        let mut out = BTreeMap::new();
        for t in dealt(&self.prep, self.k) {
            let day = (t.l.t_in + 4 * HOUR_MS).div_euclid(DAY_MS);
            *out.entry(day.div_euclid(3)).or_default() += t.pnl / 4.0;
        }
        out
    }
}

fn live_fall(w: &Window<'_>) -> Result<f64> {
    let prep = w.preps(&Set::default())?;
    Ok(stats(w.cases()?, &dealt(&prep, 1.0)).fall)
}

struct Step {
    var: Var,
    set: Set,
    score: f64,
    gain: f64,
    low: f64,
    high: f64,
}

/// The greedy path over a window until no variant gains; the chosen set is the last before a step whose band touches zero.
struct Path {
    live: f64,
    steps: Vec<Step>,
}

impl Path {
    fn chosen(&self) -> Set {
        self.steps
            .iter()
            .take_while(|s| s.low > 0.0)
            .last()
            .map_or_else(Set::default, |s| s.set)
    }

    fn end(&self) -> Set {
        self.steps.last().map_or_else(Set::default, |s| s.set)
    }
}

fn path(w: &Window<'_>, all: &[Var]) -> Result<Path> {
    let fall = live_fall(w)?;
    let mut set = Set::default();
    let mut now = Eval::new(w, &set, fall)?;
    let live = now.score;
    let mut steps = Vec::new();
    loop {
        let mut best: Option<(f64, Var, Set)> = None;
        for &v in all {
            let Some(next) = v.add(set) else { continue };
            let score = Eval::new(w, &next, fall)?.score;
            if best.as_ref().is_none_or(|b| score > b.0) {
                best = Some((score, v, next));
            }
        }
        let Some((score, var, next)) = best else {
            break;
        };
        if score <= now.score + 1e-6 {
            break;
        }
        let then = Eval::new(w, &next, fall)?;
        let mut diff = then.blocks();
        for (k, v) in now.blocks() {
            *diff.entry(k).or_default() -= v;
        }
        let (low, high) = band(&diff.into_values().collect::<Vec<_>>(), DRAWS);
        steps.push(Step {
            var,
            set: next,
            score,
            gain: score - now.score,
            low,
            high,
        });
        set = next;
        now = then;
    }
    Ok(Path { live, steps })
}

fn path_rows(out: &mut String, window: &str, p: &Path) {
    let _ = writeln!(out, "{window}\t0\tlive\t{:.1}\t0.0\t\t\ttaken", p.live);
    let mut open = true;
    for (i, s) in p.steps.iter().enumerate() {
        open &= s.low > 0.0;
        let _ = writeln!(
            out,
            "{window}\t{}\t{}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{}",
            i + 1,
            s.var.name(),
            s.score,
            s.gain,
            s.low,
            s.high,
            if open { "taken" } else { "past the stop" }
        );
    }
}

const PATH_HEAD: &str = "window\tstep\tadded\tscore\tgain\tband_low\tband_high\tstop_rule\n";

/// Each variant alone on each range: its score, its $ and fall.
fn alone(f: &Window<'_>, g: &Window<'_>, all: &[Var]) -> Result<(String, String)> {
    let mut out = String::from(
        "slot\tvariant\tf_fall_pct\tf_rr\tf_usd\tf_fall\tf_score\tf_lots\tg_fall_pct\tg_rr\tg_usd\tg_fall\tg_score\tg_lots\n",
    );
    let mut scores: Vec<(usize, Var, f64, f64)> = Vec::new();
    let mut shape: Vec<[f64; 6]> = Vec::new();
    let falls = [live_fall(f)?, live_fall(g)?];
    let mut lives = [0.0; 2];
    for (at, (w, &fall)) in [f, g].iter().zip(&falls).enumerate() {
        if let Some(x) = lives.get_mut(at) {
            *x = Eval::new(w, &Set::default(), fall)?.score;
        }
    }
    for &v in all {
        let set = v
            .add(Set::default())
            .context("an empty set takes any lever")?;
        let _ = write!(
            out,
            "{}\t{}",
            SLOTS.get(v.slot()).copied().unwrap_or(""),
            v.name()
        );
        let mut both = [0.0; 2];
        let mut mine = [0.0; 6];
        for (at, (w, &fall)) in [f, g].iter().zip(&falls).enumerate() {
            let e = Eval::new(w, &set, fall)?;
            let s = stats(w.cases()?, &dealt(&e.prep, 1.0));
            let _ = write!(
                out,
                "\t{:.1}\t{:.2}\t{:.1}\t{:.1}\t{:.1}\t{:.2}",
                fall_pct(&s),
                risk_reward(&s),
                s.usd,
                s.fall,
                e.score,
                s.trades
            );
            if let Some(x) = both.get_mut(at) {
                *x = e.score;
            }
            if let Some(x) = mine.get_mut(at * 3..at * 3 + 3) {
                x.copy_from_slice(&[fall_pct(&s), risk_reward(&s), s.usd]);
            }
        }
        out.push('\n');
        scores.push((v.slot(), v, both[0], both[1]));
        shape.push(mine);
    }
    let mut slots = String::from(
        "slot\tf_fall_pct\tf_rr\tf_usd\tg_fall_pct\tg_rr\tg_usd\tvariants\tbest_on_f\tf_gain_a_day\tg_gain_a_day\tkept\tg_score\tg_median_score\tg_median_gain_a_day\tg_place\n",
    );
    let [live_f, live_g] = lives;
    for (i, name) in SLOTS.iter().enumerate() {
        let mine: Vec<_> = scores.iter().filter(|x| x.0 == i).collect();
        let Some(best) = mine.iter().max_by(|a, b| a.2.total_cmp(&b.2)) else {
            continue;
        };
        let at = scores
            .iter()
            .position(|x| std::ptr::eq(x, *best))
            .context("the best variant's place")?;
        let [ff, fr, fu, gf, gr, gu] = shape.get(at).copied().context("its numbers")?;
        let mut g_all: Vec<f64> = mine.iter().map(|x| x.3).collect();
        g_all.sort_by(f64::total_cmp);
        let n = g_all.len();
        let median = (g_all.get((n - 1) / 2).copied().unwrap_or(0.0)
            + g_all.get(n / 2).copied().unwrap_or(0.0))
            / 2.0;
        let place = 1 + mine.iter().filter(|x| x.3 > best.3).count();
        let f_day = (best.2 - live_f) / DAYS_F;
        let g_day = (best.3 - live_g) / DAYS_G;
        let _ = writeln!(
            slots,
            "{name}\t{ff:.1}\t{fr:.2}\t{fu:.1}\t{gf:.1}\t{gr:.2}\t{gu:.1}\t{n}\t{}\t{f_day:.2}\t{g_day:.2}\t{:.2}\t{:.1}\t{median:.1}\t{:.2}\t{place}",
            best.1.name(),
            if f_day > 0.0 { g_day / f_day } else { f64::NAN },
            best.3,
            (median - live_g) / DAYS_G,
        );
    }
    let mut lives_row = String::from("live");
    for w in [f, g] {
        let s = stats(w.cases()?, &dealt(&w.preps(&Set::default())?, 1.0));
        let _ = write!(
            lives_row,
            "\t{:.1}\t{:.2}\t{:.1}",
            fall_pct(&s),
            risk_reward(&s),
            s.usd
        );
    }
    let _ = writeln!(slots, "{lives_row}\tscore f={live_f:.1} g={live_g:.1}");
    Ok((out, slots))
}

/// The deposit of a grid, $: the fall is given in % of it.
const DEPOSIT_USD: f64 = 500.0;

/// The mean winning lot over the mean losing lot, $.
fn risk_reward(s: &Stats) -> f64 {
    let wins = s.won / 100.0 * s.trades;
    let losses = s.trades - wins;
    if wins > 0.0 && losses > 0.0 && s.minus < 0.0 {
        (s.plus / wins) / (-s.minus / losses)
    } else {
        f64::NAN
    }
}

fn fall_pct(s: &Stats) -> f64 {
    100.0 * s.fall / DEPOSIT_USD
}

/// The second rule: among all sets of up to three levers, sizes as they are, with income not under live's, the smallest largest
/// fall (a tie: the larger income). Returns the set and how many sets were looked at.
fn calm(w: &Window<'_>, all: &[Var]) -> Result<(Set, usize)> {
    let c = w.cases()?;
    let live = stats(c, &dealt(&w.preps(&Set::default())?, 1.0));
    let mut sets = Vec::new();
    for (i, a) in all.iter().enumerate() {
        let Some(one) = a.add(Set::default()) else {
            continue;
        };
        sets.push(one);
        for (j, b) in all.iter().enumerate().skip(i + 1) {
            let Some(two) = b.add(one) else { continue };
            sets.push(two);
            for d in all.iter().skip(j + 1) {
                sets.extend(d.add(two));
            }
        }
    }
    let threads = 3;
    let parts = std::thread::scope(|scope| {
        let running: Vec<_> = (0..threads)
            .map(|t| {
                let sets = &sets;
                scope.spawn(move || -> Result<Option<(f64, f64, usize)>> {
                    let mut best: Option<(f64, f64, usize)> = None;
                    for (at, set) in sets.iter().enumerate().skip(t).step_by(threads) {
                        let v = stats(c, &dealt(&w.preps(set)?, 1.0));
                        if v.usd + 1e-9 < live.usd {
                            continue;
                        }
                        if best.is_none_or(|b| {
                            v.fall < b.0 - 1e-9 || (v.fall < b.0 + 1e-9 && v.usd > b.1)
                        }) {
                            best = Some((v.fall, v.usd, at));
                        }
                    }
                    Ok(best)
                })
            })
            .collect();
        running
            .into_iter()
            .map(|j| {
                j.join()
                    .map_err(|_| anyhow::anyhow!("a search thread failed"))?
            })
            .collect::<Result<Vec<_>>>()
    })?;
    let best = parts.into_iter().flatten().min_by(|a, b| {
        a.0.total_cmp(&b.0)
            .then(b.1.total_cmp(&a.1))
            .then(a.2.cmp(&b.2))
    });
    let set = best
        .and_then(|b| sets.get(b.2).copied())
        .unwrap_or_default();
    Ok((set, sets.len()))
}

/// The named sets of the reading: by hand (`assembly.md`), and these paths'.
fn by_eye() -> [(&'static str, Set); 4] {
    let still = Some((2, 0.10));
    let long = |place, share| Some(Part1 { place, share });
    let a3 = Set {
        near: true,
        still,
        stop: Some(1),
        life: true,
        size: true,
        ke: false,
        long: long(2, 0.5),
        short: long(2, 0.5),
    };
    let am = Set {
        ke: true,
        long: long(5, 0.5),
        short: long(2, 2.0 / 3.0),
        ..a3
    };
    let s2 = Set {
        near: true,
        still,
        ..Set::default()
    };
    // version 4 of H-621 takes a third; A3 is the same set taking half
    let v4 = Set {
        long: long(2, 1.0 / 3.0),
        short: long(2, 1.0 / 3.0),
        ..a3
    };
    [("A3", a3), ("AM on A4", am), ("S2", s2), ("version 4", v4)]
}

fn of<'a>(v: &[Trade<'a>], sd: i8) -> Vec<Trade<'a>> {
    v.iter()
        .filter(|t| sd == 0 || t.l.sd == sd)
        .cloned()
        .collect()
}

fn bands(out: &mut String, row: &[Trade<'_>], live: &[Trade<'_>]) {
    let mut days: BTreeMap<i64, f64> = BTreeMap::new();
    let mut coins: BTreeMap<&str, f64> = BTreeMap::new();
    for (v, sign) in [(row, 1.0), (live, -1.0)] {
        for t in v {
            let day = (t.l.t_in + 4 * HOUR_MS).div_euclid(DAY_MS);
            *days.entry(day.div_euclid(3)).or_default() += sign * t.pnl / 4.0;
            *coins.entry(t.l.coin.as_str()).or_default() += sign * t.pnl / 4.0;
        }
    }
    let days: Vec<f64> = days.into_values().collect();
    let mut coins: Vec<f64> = coins.into_values().collect();
    let all: f64 = coins.iter().sum();
    let (a, b) = band(&days, DRAWS);
    let (c, d) = band(&coins, DRAWS);
    coins.sort_by(|x, y| y.total_cmp(x));
    let rest = all - coins.iter().take(3).sum::<f64>();
    let _ = write!(out, "\t{all:.1}\t{a:.1}\t{b:.1}\t{c:.1}\t{d:.1}\t{rest:.1}");
}

fn line(c: &Cases, v: &[Trade<'_>]) -> String {
    let s: Stats = stats(c, v);
    let months = s
        .months
        .iter()
        .map(|(m, usd)| format!("{}:{usd:.0}", m % 100))
        .collect::<Vec<_>>()
        .join(" ");
    format!(
        "\t{:.1}\t{:.2}\t{:.1}\t{:.1}\t{:.1}\t{:.2}\t{:.1}\t{months}",
        fall_pct(&s),
        risk_reward(&s),
        s.usd,
        s.fall,
        s.won,
        s.trades,
        s.worst
    )
}

const SET_HEAD: &str = "set\trange\tflight\tside\tfall_pct\trr\tusd\tfall\twon\ttrades\tworst\tby_month\tk\tusd_at_fall\tsiren_usd\tsiren_fall\tless_live\tdays_low\tdays_high\tcoins_low\tcoins_high\twithout_3\tat_fall_less_live\tat_days_low\tat_days_high\tat_coins_low\tat_coins_high\tat_without_3\n";

fn sets_rows(ranges: [&Range; 2], sets: &[(String, Set)], flights: &[i64]) -> Result<String> {
    let mut out = String::from(SET_HEAD);
    for &flight in flights {
        for r in ranges {
            let w = Window::of(r, flight);
            let c = w.cases()?;
            let fall = live_fall(&w)?;
            let live = Eval::new(&w, &Set::default(), fall)?;
            let live_book = dealt(&live.prep, 1.0);
            for (name, set) in sets {
                let e = Eval::new(&w, set, fall)?;
                let all = dealt(&e.prep, 1.0);
                let sized = dealt(&e.prep, e.k);
                let siren: Vec<Trade<'_>> =
                    all.iter().filter(|t| t.l.coin == SIREN).cloned().collect();
                let own = stats(c, &siren);
                for (sd, side) in [(0_i8, "all"), (1, "long"), (-1, "short")] {
                    let mine = of(&all, sd);
                    let big = stats(c, &of(&sized, sd));
                    let _ = write!(
                        out,
                        "{name}\t{}\t{flight}\t{side}{}",
                        r.name,
                        line(c, &mine)
                    );
                    let _ = write!(
                        out,
                        "\t{:.3}\t{:.1}\t{:.1}\t{:.1}",
                        e.k, big.usd, own.usd, own.fall
                    );
                    bands(&mut out, &mine, &of(&live_book, sd));
                    bands(&mut out, &of(&sized, sd), &of(&live_book, sd));
                    out.push('\n');
                }
            }
        }
    }
    Ok(out)
}

/// A set's stored $ and fall, February - July then October - December.
type Stored = (&'static str, [(f64, f64); 2]);

/// The stored rows of the lots whose live $ are these, February - July's then October - December's: the assembly page's sets on
/// the old post-only rule's lots, the rows of `post-only/final/versions.tsv` on the repaired one's. Other lots, or the two ranges
/// in each other's place, are an error.
fn stored_rows(live_g: f64, live_f: f64) -> Result<&'static [Stored]> {
    type Pinned = ([f64; 2], &'static [Stored]);
    const WANT: [Pinned; 2] = [
        (
            [2141.191, 954.2],
            &[
                ("A3", [(4404.0, 46.0), (1383.0, 27.0)]),
                ("AM on A4", [(4647.0, 47.0), (1454.0, 32.0)]),
                ("S2", [(4559.0, 72.0), (1349.0, 54.0)]),
            ],
        ),
        (
            [2151.579, 910.71],
            &[
                ("A3", [(4601.72, 48.18), (1466.29, 47.66)]),
                ("S2", [(4542.44, 70.00), (1291.19, 81.22)]),
                ("version 4", [(4607.77, 50.59), (1476.59, 47.35)]),
            ],
        ),
    ];
    WANT.iter()
        .find(|w| (live_g - w.0[0]).abs() < 0.1 && (live_f - w.0[1]).abs() < 0.1)
        .map(|w| w.1)
        .with_context(|| {
            format!("no stored rows for live {live_g} $ on February - July and {live_f} $ on October - December")
        })
}

/// The reader's own sets against the stored rows, $ and fall as is, 4 ms.
fn gate(g: &Range, f: &Range) -> Result<()> {
    let rows = stored_rows(g.gate[0], f.gate[0])?;
    for (name, set) in by_eye() {
        let want = rows.iter().find(|x| x.0 == name);
        for (at, r) in [g, f].into_iter().enumerate() {
            let w = Window::of(r, 4);
            let s = stats(w.cases()?, &dealt(&w.preps(&set)?, 1.0));
            println!(
                "{}: {name} {:.2} $ / fall {:.2}, stored {:?}",
                r.name,
                s.usd,
                s.fall,
                want.and_then(|x| x.1.get(at))
            );
            if let Some(&(usd, fall)) = want.and_then(|x| x.1.get(at)) {
                ensure!(
                    (s.usd - usd).abs() < 1.5 && (s.fall - fall).abs() < 1.0,
                    "{}: {name} is not the stored row",
                    r.name
                );
            }
        }
    }
    Ok(())
}

fn rolling(g: &Range, f: &Range, all: &[Var]) -> Result<String> {
    let months = [
        202_602, 202_603, 202_604, 202_605, 202_606, 202_607, 202_610, 202_611, 202_612,
    ];
    let mut out =
        String::from("month\tchosen\tfall_pct\trr\tusd\tlive_fall_pct\tlive_rr\tlive_usd\n");
    let mut picked: Vec<Prep> = Vec::new();
    let mut live_all: Vec<Prep> = Vec::new();
    for (i, &m) in months.iter().enumerate().skip(1) {
        let past: BTreeSet<u32> = months.iter().take(i).copied().collect();
        let in_past = if m >= 202_610 { vec![g, f] } else { vec![g] };
        let w = Window {
            ranges: in_past,
            months: Some(past),
            flight: 4,
        };
        let set = path(&w, all)?.chosen();
        let now = Window {
            ranges: vec![if m >= 202_610 { f } else { g }],
            months: Some(BTreeSet::from([m])),
            flight: 4,
        };
        let mine = now.preps(&set)?;
        let live = now.preps(&Set::default())?;
        let c = now.cases()?;
        let a = stats(c, &dealt(&mine, 1.0));
        let b = stats(c, &dealt(&live, 1.0));
        let _ = writeln!(out, "{m}\t{}{}", label(&set), rolled(&a, &b));
        picked.extend(mine);
        live_all.extend(live);
    }
    let w = Window::of(f, 4);
    let c = w.cases()?;
    let a = stats(c, &dealt(&picked, 1.0));
    let b = stats(c, &dealt(&live_all, 1.0));
    let k = factor(c, &picked, b.fall);
    let at = stats(c, &dealt(&picked, k));
    let _ = writeln!(out, "all 8, size as is\t{}", rolled(&a, &b));
    let _ = writeln!(out, "all 8, at live's fall x {k:.2}\t{}", rolled(&at, &b));
    Ok(out)
}

fn rolled(mine: &Stats, live: &Stats) -> String {
    format!(
        "\t{:.1}\t{:.2}\t{:.1}\t{:.1}\t{:.2}\t{:.1}",
        fall_pct(mine),
        risk_reward(mine),
        mine.usd,
        fall_pct(live),
        risk_reward(live),
        live.usd
    )
}

fn label(s: &Set) -> String {
    let mut v = Vec::new();
    if s.near {
        v.push(Var::Near);
    }
    if let Some((w, b)) = s.still {
        v.push(Var::Still(w, b));
    }
    if let Some(i) = s.stop {
        v.push(Var::Stop(i));
    }
    if s.life {
        v.push(Var::Life);
    }
    if s.size {
        v.push(Var::Size);
    }
    if s.ke {
        v.push(Var::Ke);
    }
    if let Some(p) = s.long {
        v.push(Var::Long(p));
    }
    if let Some(p) = s.short {
        v.push(Var::Short(p));
    }
    if v.is_empty() {
        return "live".into();
    }
    v.into_iter().map(Var::name).collect::<Vec<_>>().join(" + ")
}

fn names(sets: &[(String, Set)]) -> String {
    let mut out = String::from("set\tlevers\n");
    for (n, s) in sets {
        let _ = writeln!(out, "{n}\t{}", label(s));
    }
    out
}

/// The range that starts in this month (`2026-02`), wherever it stands among the ranges read.
fn range_from<'a>(ranges: &'a [Range], month: &str) -> Result<&'a Range> {
    ranges
        .iter()
        .find(|r| r.name.starts_with(month))
        .with_context(|| format!("no range from {month}"))
}

/// G = February - July, the forward; F = October - December, the fit.
fn forward_and_fit(ranges: &[Range]) -> Result<(&Range, &Range)> {
    Ok((
        range_from(ranges, "2026-02")?,
        range_from(ranges, "2026-10")?,
    ))
}

/// The choice on F and the mirror on G, each over a window of its own range alone: no forward number is in either.
fn choices(g: &Range, f: &Range, all: &[Var]) -> Result<(Path, Path)> {
    Ok((path(&Window::of(f, 4), all)?, path(&Window::of(g, 4), all)?))
}

pub fn write(a: &Args, ranges: &[Range]) -> Result<()> {
    let (g, f) = forward_and_fit(ranges)?;
    // live's $ / lots / fall of `--range`, on either rule's lots
    for r in [g, f] {
        rows::gate(r)?;
    }
    gate(g, f)?;
    let all = variants();
    println!("variants\t{}", all.len());
    let (wf, wg) = (Window::of(f, 4), Window::of(g, 4));
    let (table, slots) = alone(&wf, &wg, &all)?;
    std::fs::write(a.out.join("variants.tsv"), table)?;
    std::fs::write(a.out.join("slots.tsv"), slots)?;
    let (fit, mirror) = choices(g, f, &all)?;
    let mut out = String::from(PATH_HEAD);
    path_rows(&mut out, "fit Oct - Dec", &fit);
    path_rows(&mut out, "mirror Feb - Jul", &mirror);
    std::fs::write(a.out.join("path.tsv"), out)?;
    let mut sets: Vec<(String, Set)> = vec![
        ("live".into(), Set::default()),
        ("chosen on Oct - Dec".into(), fit.chosen()),
        ("chosen on Oct - Dec, no stop".into(), fit.end()),
        ("chosen on Feb - Jul".into(), mirror.chosen()),
    ];
    sets.extend(by_eye().map(|(n, s)| (n.to_string(), s)));
    std::fs::write(a.out.join("sets.txt"), names(&sets))?;
    std::fs::write(
        a.out.join("sets.tsv"),
        sets_rows([g, f], &sets, &a.flights)?,
    )?;
    std::fs::write(a.out.join("rolling.tsv"), rolling(g, f, &all)?)?;
    // the second rule's search is the slowest part: every other table is on disk before it
    let mut calmest = Vec::new();
    for (name, w) in [("calm on Oct - Dec", &wf), ("calm on Feb - Jul", &wg)] {
        let (set, looked) = calm(w, &all)?;
        println!("{name}\t{looked} sets looked at\t{}", label(&set));
        calmest.push((name.to_string(), set));
    }
    std::fs::write(a.out.join("calm.txt"), names(&calmest))?;
    std::fs::write(
        a.out.join("calm.tsv"),
        sets_rows([g, f], &calmest, &a.flights)?,
    )?;
    Ok(())
}

#[cfg(test)]
mod tests;
