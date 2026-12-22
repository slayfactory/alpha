//! `book touch-read`: the tables of `touch-prereg.md` § 4 from `touch.tsv`. D of a mark = mean Y3 of the touches above the set's own median
//! minus mean Y3 below it, in the expected direction; bands by 3-day blocks; the level of the largest |D| from shuffles of Y3 between blows of
//! different blocks; on set A the rule in $ (sell at the touch or hold to -3 %) against both unconditional stops, raw and at 5 $ a mean stop.
//! Dollars are the sum over the grids / their number.

use anyhow::{Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::PathBuf;

use super::super::read::{boot, quantile};
use super::super::tsv;
use super::marks::{Dip, Kind, MARKS, N_MARKS};
use crate::wickentry::retune::natr::Rng;
use crate::wickwalk::num::f64_from_usize;

const DAY_MS: i64 = 86_400_000;
/// The median a rule holds a touch against.
type MedianOf<'a> = dyn Fn(&Row) -> Option<f64> + 'a;

/// 2026-10-01 00:00 UTC, where the 3-day blocks begin
const ORIGIN_MS: i64 = 1_790_812_800_000;
const GMT4_MS: i64 = 14_400_000;
/// A blow: fills of one coin and side within this long of the fill before.
const BLOW_GAP_MS: i64 = 60_000;
/// The mean loss at a stop the second size is made for, $.
const RISK_USD: f64 = 5.0;
/// The touches per grid left out in «without the ten best».
const BEST: usize = 10;

#[derive(clap::Args)]
pub struct Args {
    /// `touch.tsv` of `book touch`
    #[arg(long)]
    pub touch: PathBuf,
    /// a directory: d.tsv, fifths.tsv, rule.tsv, months.tsv, worst.tsv, read.md
    #[arg(long)]
    pub out: PathBuf,
    #[arg(long, default_value_t = 4000)]
    pub draws: usize,
    #[arg(long, default_value_t = 2000)]
    pub shuffles: usize,
    #[arg(long, default_value_t = 1125)]
    pub seed: u64,
}

/// One row of `touch.tsv`.
#[derive(Clone, Debug, Default)]
pub struct Row {
    /// "A" or "B"
    pub set: String,
    pub phase: String,
    pub coin: String,
    pub sd: i8,
    pub t_in: i64,
    pub level: f64,
    pub look: i64,
    pub touched: bool,
    /// touched, gone or at the stop before the look
    pub out: bool,
    pub book_old: bool,
    pub held: f64,
    pub sell: Option<f64>,
    /// the sale at -3 %, when the lot got there
    pub stop: Option<f64>,
    pub stopped: bool,
    pub y_inf: Option<f64>,
    /// МПП, МПУ: stored, to the look, to the stop, bps
    pub stored: [f64; 2],
    pub to_look: [f64; 2],
    pub to_stop: [f64; 2],
    pub marks: [Option<f64>; N_MARKS],
}

impl Row {
    fn held3(&self) -> Option<f64> {
        if self.stopped {
            self.stop
        } else {
            Some(self.held)
        }
    }

    pub fn y3(&self) -> Option<f64> {
        Some(self.held3()? - self.sell?)
    }

    fn block(&self) -> i64 {
        (self.t_in - ORIGIN_MS).div_euclid(3 * DAY_MS)
    }

    fn month(&self) -> String {
        chrono::DateTime::from_timestamp_millis(self.t_in + GMT4_MS)
            .map_or_else(String::new, |d| d.format("%Y-%m").to_string())
    }
}

fn maybe(s: &str) -> Result<Option<f64>> {
    if s.is_empty() {
        Ok(None)
    } else {
        tsv::parse(s).map(Some)
    }
}

pub fn read_rows(path: &std::path::Path) -> Result<Vec<Row>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(
        &head,
        [
            "set", "phase", "coin", "sd", "t_in_ms", "level", "look_ms", "touch_ms", "out",
            "book_old", "held_usd", "sell_usd", "stop_ms", "stop_usd", "yinf_usd", "mfe_bps",
            "mae_bps", "mfe1_bps", "mae1_bps", "mfe3_bps", "mae3_bps",
        ],
    )?;
    let ids: Vec<usize> = MARKS
        .iter()
        .map(|m| {
            head.iter()
                .position(|h| h == m.id)
                .with_context(|| format!("no column {}", m.id))
        })
        .collect::<Result<_>>()?;
    let mut out = Vec::new();
    for line in lines {
        let line = line?;
        let [set, phase, coin, sd, t_in, level, look, touch, gone, old, held, sell, stop_ms, stop, y_inf, mfe, mae, mfe1, mae1, mfe3, mae3] =
            tsv::fields(&line, &at)?;
        let all: Vec<&str> = line.split('\t').collect();
        let mut marks = [None; N_MARKS];
        for (slot, &i) in marks.iter_mut().zip(&ids) {
            *slot = maybe(all.get(i).copied().unwrap_or(""))?;
        }
        let num = |s: &str| maybe(s).map(|v| v.unwrap_or(f64::NAN));
        out.push(Row {
            set: set.into(),
            phase: phase.into(),
            coin: coin.into(),
            sd: tsv::parse(sd)?,
            t_in: tsv::parse(t_in)?,
            level: tsv::parse(level)?,
            look: tsv::parse(look)?,
            touched: !touch.is_empty(),
            out: gone == "1",
            book_old: old == "1",
            held: tsv::parse(held)?,
            sell: maybe(sell)?,
            stop: maybe(stop)?,
            stopped: !stop_ms.is_empty(),
            y_inf: maybe(y_inf)?,
            stored: [num(mfe)?, num(mae)?],
            to_look: [num(mfe1)?, num(mae1)?],
            to_stop: [num(mfe3)?, num(mae3)?],
            marks,
        });
    }
    Ok(out)
}

/// A column of the D table: a mark, or F5 / F7 on the book rows younger than the fill only.
#[derive(Clone, Copy)]
struct Column {
    name: &'static str,
    mark: usize,
    dip: Dip,
    kind: Kind,
    fresh: bool,
}

fn columns() -> Vec<Column> {
    let mut out: Vec<Column> = MARKS
        .iter()
        .enumerate()
        .map(|(i, m)| Column {
            name: m.id,
            mark: i,
            dip: m.dip,
            kind: m.kind,
            fresh: false,
        })
        .collect();
    for (name, id) in [("F5_fresh_book", "F5"), ("F7_fresh_book", "F7")] {
        if let Some(c) = out.iter().find(|c| c.name == id).copied() {
            out.push(Column {
                name,
                kind: Kind::Beside,
                fresh: true,
                ..c
            });
        }
    }
    out
}

impl Column {
    fn value(&self, r: &Row) -> Option<f64> {
        if self.fresh && r.book_old {
            return None;
        }
        r.marks.get(self.mark).copied().flatten()
    }
}

fn median(rows: impl Iterator<Item = f64>) -> Option<f64> {
    let mut v: Vec<f64> = rows.collect();
    super::marks::median(&mut v)
}

fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / f64_from_usize(v.len())
}

/// Sum and count of the two groups.
#[derive(Clone, Copy, Default)]
struct Two {
    above: (f64, f64),
    below: (f64, f64),
}

impl Two {
    fn add(&mut self, above: bool, y: f64) {
        let g = if above {
            &mut self.above
        } else {
            &mut self.below
        };
        g.0 += y;
        g.1 += 1.0;
    }

    fn join(&mut self, o: &Two) {
        self.above.0 += o.above.0;
        self.above.1 += o.above.1;
        self.below.0 += o.below.0;
        self.below.1 += o.below.1;
    }

    fn d(&self, sign: f64) -> Option<f64> {
        (self.above.1 > 0.0 && self.below.1 > 0.0)
            .then(|| sign * (self.above.0 / self.above.1 - self.below.0 / self.below.1))
    }
}

/// (2.5 %, 97.5 %, standard error) of D over 3-day blocks drawn with replacement; `by` holds one entry a block of the period.
fn band(by: &[Two], sign: f64, draws: usize, seed: u64) -> (f64, f64, f64) {
    let mut rng = Rng(seed);
    let mut out: Vec<f64> = (0..draws)
        .filter_map(|_| {
            let mut sum = Two::default();
            for _ in 0..by.len() {
                if let Some(b) = by.get(rng.below(by.len())) {
                    sum.join(b);
                }
            }
            sum.d(sign)
        })
        .collect();
    out.sort_by(f64::total_cmp);
    let m = mean(&out);
    let se =
        (out.iter().map(|v| (v - m) * (v - m)).sum::<f64>() / f64_from_usize(out.len())).sqrt();
    (quantile(&out, 25), quantile(&out, 975), se)
}

/// The blow of every row: the same coin and side, each fill within a minute of the one before (all grids and both sets).
pub fn blows(rows: &[Row]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..rows.len()).collect();
    let key = |i: usize| rows.get(i).map(|r| (r.coin.as_str(), r.sd, r.t_in));
    order.sort_by(|&a, &b| key(a).cmp(&key(b)));
    let mut out = vec![0; rows.len()];
    let (mut id, mut last): (usize, Option<(&str, i8, i64)>) = (0, None);
    for i in order {
        let Some(k) = key(i) else { continue };
        if last.is_some_and(|l| l.0 != k.0 || l.1 != k.1 || k.2 - l.2 > BLOW_GAP_MS) {
            id += 1;
        }
        last = Some(k);
        if let Some(slot) = out.get_mut(i) {
            *slot = id;
        }
    }
    out
}

/// The touches of one set and side that have a Y3, with their blows.
struct Sample<'a> {
    rows: Vec<&'a Row>,
    y: Vec<f64>,
    blow: Vec<usize>,
}

impl<'a> Sample<'a> {
    fn new(all: &[(usize, &'a Row)], blow: &[usize]) -> Self {
        let mut s = Sample {
            rows: Vec::new(),
            y: Vec::new(),
            blow: Vec::new(),
        };
        for &(i, r) in all {
            if let (true, Some(y)) = (r.touched && !r.out, r.y3()) {
                s.rows.push(r);
                s.y.push(y);
                s.blow.push(blow.get(i).copied().unwrap_or(0));
            }
        }
        s
    }

    /// The median of a column and which side of it every touch is on (`None` = the mark is unknown).
    fn split(&self, c: &Column) -> (Option<f64>, Vec<Option<bool>>) {
        let m = median(self.rows.iter().filter_map(|r| c.value(r)));
        let side = self
            .rows
            .iter()
            .map(|r| c.value(r).zip(m).map(|(v, m)| v > m))
            .collect();
        (m, side)
    }
}

/// The members of every blow of a sample (by grid, then fill), and its 3-day block.
fn members(s: &Sample<'_>) -> Vec<(Vec<usize>, i64)> {
    let mut by: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (i, &b) in s.blow.iter().enumerate() {
        by.entry(b).or_default().push(i);
    }
    by.into_values()
        .map(|mut v| {
            v.sort_by_key(|&i| s.rows.get(i).map(|r| (r.phase.clone(), r.t_in)));
            let block = v
                .iter()
                .filter_map(|&i| s.rows.get(i).map(|r| r.block()))
                .min()
                .unwrap_or(0);
            (v, block)
        })
        .collect()
}

/// Y3 moved between blows of different 3-day blocks: every blow takes the values of its donor, member by member.
fn shuffled(y: &[f64], blows: &[(Vec<usize>, i64)], rng: &mut Rng) -> Vec<f64> {
    let mut donor: Vec<usize> = (0..blows.len()).collect();
    rng.shuffle(&mut donor);
    let block = |i: usize| blows.get(i).map(|b| b.1);
    // a blow that drew from its own block swaps with one that can take its donor
    for i in 0..donor.len() {
        for _ in 0..50 {
            let Some(&d) = donor.get(i) else { break };
            if block(d) != block(i) {
                break;
            }
            let j = rng.below(donor.len());
            let Some(&e) = donor.get(j) else { break };
            if block(e) != block(i) && block(d) != block(j) {
                donor.swap(i, j);
            }
        }
    }
    let mut out = y.to_vec();
    for ((mine, _), &d) in blows.iter().zip(&donor) {
        let Some((theirs, _)) = blows.get(d) else {
            continue;
        };
        for (&to, &from) in mine.iter().zip(theirs.iter().cycle()) {
            if let (Some(slot), Some(&v)) = (out.get_mut(to), y.get(from)) {
                *slot = v;
            }
        }
    }
    out
}

/// The 95 % level of the largest |D| of the family over both sides when Y3 is shuffled.
fn level_of_largest(samples: &[Sample<'_>], family: &[Column], shuffles: usize, seed: u64) -> f64 {
    let prepared: Vec<_> = samples
        .iter()
        .map(|s| {
            let splits: Vec<_> = family
                .iter()
                .map(|c| (c.dip.sign(), s.split(c).1))
                .collect();
            (s, members(s), splits)
        })
        .collect();
    let mut rng = Rng(seed);
    let mut largest: Vec<f64> = (0..shuffles)
        .map(|_| {
            let mut max = 0.0_f64;
            for (s, blows, splits) in &prepared {
                let y = shuffled(&s.y, blows, &mut rng);
                for (sign, side) in splits {
                    let mut two = Two::default();
                    for (&v, above) in y.iter().zip(side) {
                        if let Some(above) = *above {
                            two.add(above, v);
                        }
                    }
                    max = max.max(two.d(*sign).map_or(0.0, f64::abs));
                }
            }
            max
        })
        .collect();
    largest.sort_by(f64::total_cmp);
    quantile(&largest, 950)
}

/// What is done at a touch.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Act {
    Sell,
    Hold,
}

/// One lot under a rule: $, «left at market by a stop», МПП and МПУ.
struct Played<'a> {
    row: &'a Row,
    usd: f64,
    stopped: bool,
    excursion: [f64; 2],
}

/// Every lot under `act` at its touch. A lot without a touch keeps its stored result; a touch with an unknown price on either way is left
/// out of every rule alike, as is a lot gone before the look.
fn play<'a>(rows: &[&'a Row], act: impl Fn(&Row) -> Act) -> Vec<Played<'a>> {
    rows.iter()
        .filter_map(|&r| {
            if r.out {
                return None;
            }
            if !r.touched {
                return Some(Played {
                    row: r,
                    usd: r.held,
                    stopped: false,
                    excursion: r.stored,
                });
            }
            let (sell, hold) = (r.sell?, r.held3()?);
            Some(match act(r) {
                Act::Sell => Played {
                    row: r,
                    usd: sell,
                    stopped: true,
                    excursion: r.to_look,
                },
                Act::Hold => Played {
                    row: r,
                    usd: hold,
                    stopped: r.stopped,
                    excursion: r.to_stop,
                },
            })
        })
        .collect()
}

/// The factor of the size that loses 5 $ in the mean stop of the lots given (both sides), at most 1.
fn factor<'a>(played: impl Iterator<Item = &'a Played<'a>>) -> f64 {
    let lost: Vec<f64> = played.filter(|p| p.stopped).map(|p| p.usd).collect();
    let loss = -mean(&lost);
    if loss > RISK_USD {
        RISK_USD / loss
    } else {
        1.0
    }
}

struct Ctx {
    grids: f64,
    /// every 3-day block of the input
    blocks: Vec<i64>,
    draws: usize,
    seed: u64,
}

impl Ctx {
    fn total(&self, p: &[Played<'_>]) -> f64 {
        p.iter().fold(0.0, |s, p| s + p.usd) / self.grids
    }

    fn per_block(&self, p: &[Played<'_>]) -> Vec<f64> {
        let mut by: BTreeMap<i64, f64> = BTreeMap::new();
        for x in p {
            *by.entry(x.row.block()).or_default() += x.usd / self.grids;
        }
        self.blocks
            .iter()
            .map(|b| by.get(b).copied().unwrap_or(0.0))
            .collect()
    }

    /// The line of one rule over one side: totals, the losers, wins, ratio, МПП / МПУ, the best coin, without the ten best.
    fn line(&self, p: &[Played<'_>], at_risk: f64, best: &BTreeSet<usize>) -> String {
        let total = self.total(p);
        let usd: Vec<f64> = p.iter().map(|x| x.usd).collect();
        let wins: Vec<f64> = usd.iter().copied().filter(|&v| v > 0.0).collect();
        let mut losses: Vec<f64> = usd.iter().copied().filter(|&v| v < 0.0).collect();
        losses.sort_by(f64::total_cmp);
        let mut coins: BTreeMap<&str, f64> = BTreeMap::new();
        for x in p {
            *coins.entry(&x.row.coin).or_default() += x.usd / self.grids;
        }
        let top = coins.values().copied().fold(f64::NEG_INFINITY, f64::max);
        let without = p
            .iter()
            .filter(|x| !best.contains(&(std::ptr::from_ref(x.row) as usize)))
            .fold(0.0, |s, x| s + x.usd)
            / self.grids;
        let side = |i: usize| {
            let v: Vec<f64> = p
                .iter()
                .filter_map(|x| x.excursion.get(i).copied())
                .filter(|v| v.is_finite())
                .collect();
            mean(&v)
        };
        format!(
            "{}\t{total}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{top}\t{without}",
            p.len(),
            total * at_risk,
            p.iter().filter(|x| x.stopped).count(),
            mean(&losses),
            // the losses ascend: the 5 % deepest are the first
            quantile(&losses, 50),
            losses.first().copied().unwrap_or(f64::NAN),
            f64_from_usize(wins.len()) / f64_from_usize(usd.len()) * 100.0,
            mean(&wins) / -mean(&losses),
            side(0),
            side(1),
            at_risk,
        )
    }
}

const RULE_HEAD: &str = "level\tlook_ms\tset\tside\tmark\trule\tlots\tusd\tusd_at_5\tstopped\tmean_loss\tloss_p95\tworst\twin_pct\twin_loss_ratio\tmfe_bps\tmae_bps\tfactor\tbest_coin_usd\twithout_ten_best_usd";

/// The tables, `(file, text)`.
struct Tables {
    d: String,
    fifths: String,
    rule: String,
    verdicts: String,
    months: String,
    worst: String,
    notes: String,
}

impl Tables {
    fn new() -> Self {
        Self {
            d: "level\tlook_ms\tset\tside\tmark\tkind\ttouches\tunknown\tmedian\tn_above\tn_below\ty3_above\ty3_below\tse28\tD\tlo\thi\tlevel_largest\tnamed\tD_yinf\tD_without_shared_blows\n".into(),
            fifths: "level\tlook_ms\tset\tside\tmark\tfifth\tfrom\tto\ttouches\tmean_y3\n".into(),
            rule: format!("{RULE_HEAD}\n"),
            verdicts: "level\tlook_ms\tside\tmark\tmedian_of\tbetter_stop\tdiff_usd\tlo\thi\tdiff_usd_at_5\tlo_at_5\thi_at_5\tanswer\n".into(),
            months: "level\tlook_ms\tset\tside\tmark\trule\tmonth\tlots\tusd\n".into(),
            worst: "level\tlook_ms\tset\tside\tmark\trule\tcoin\tgrid\tt_in_ms\tusd\n".into(),
            notes: String::new(),
        }
    }
}

const SIDES: [(&str, i8); 2] = [("long", 1), ("short", -1)];

/// How a mark splits for the rule: which side of the median is held, and the median of a lot.
struct RuleOf<'a> {
    column: Column,
    /// hold above the median (else at or below it)
    hold_above: bool,
    median: &'a dyn Fn(&Row) -> Option<f64>,
}

impl RuleOf<'_> {
    fn act(&self, r: &Row) -> Act {
        match self.column.value(r).zip((self.median)(r)) {
            Some((v, m)) if (v > m) != self.hold_above => Act::Sell,
            // an unknown mark leaves the lot to the stop
            _ => Act::Hold,
        }
    }
}

struct Cell<'a> {
    level: f64,
    look: i64,
    set: &'a str,
    side: &'a str,
}

impl Cell<'_> {
    fn id(&self) -> String {
        format!("{}\t{}\t{}\t{}", self.level, self.look, self.set, self.side)
    }
}

/// The rows a rule is written for: its line, its months and its ten worst.
fn write_rule(
    ctx: &Ctx,
    out: &mut Tables,
    id: &str,
    mark: &str,
    name: &str,
    p: &[Played<'_>],
    at_risk: f64,
    best: &BTreeSet<usize>,
) {
    let _ = writeln!(
        out.rule,
        "{id}\t{mark}\t{name}\t{}",
        ctx.line(p, at_risk, best)
    );
    let mut months: BTreeMap<String, (usize, f64)> = BTreeMap::new();
    for x in p {
        let m = months.entry(x.row.month()).or_default();
        m.0 += 1;
        m.1 += x.usd / ctx.grids;
    }
    for (month, (n, usd)) in months {
        let _ = writeln!(out.months, "{id}\t{mark}\t{name}\t{month}\t{n}\t{usd}");
    }
    let mut by: Vec<&Played<'_>> = p.iter().collect();
    by.sort_by(|a, b| a.usd.total_cmp(&b.usd));
    for x in by.iter().take(10) {
        let _ = writeln!(
            out.worst,
            "{id}\t{mark}\t{name}\t{}\t{}\t{}\t{}",
            x.row.coin, x.row.phase, x.row.t_in, x.usd
        );
    }
}

/// The touched lots left out of «without the ten best»: the ten a grid that `p` makes most on.
fn best_of(p: &[Played<'_>], grids: f64) -> BTreeSet<usize> {
    let mut touched: Vec<&Played<'_>> = p.iter().filter(|x| x.row.touched).collect();
    touched.sort_by(|a, b| b.usd.total_cmp(&a.usd));
    let n = BEST * crate::wickwalk::num::usize_from_f64(grids);
    touched
        .iter()
        .take(n)
        .map(|x| std::ptr::from_ref(x.row) as usize)
        .collect()
}

/// The reading of one level and look.
fn read_one(
    rows: &[Row],
    blow: &[usize],
    level: f64,
    look: i64,
    ctx: &Ctx,
    args: &Args,
    out: &mut Tables,
) {
    let here: Vec<(usize, &Row)> = rows
        .iter()
        .enumerate()
        .filter(|(_, r)| r.level.total_cmp(&level).is_eq() && r.look == look)
        .collect();
    let of = |set: &str, sd: i8| -> Vec<(usize, &Row)> {
        here.iter()
            .copied()
            .filter(|(_, r)| r.set == set && r.sd == sd)
            .collect()
    };
    let columns = columns();
    let family: Vec<Column> = columns
        .iter()
        .copied()
        .filter(|c| c.kind != Kind::Beside)
        .collect();
    let samples_a: Vec<Sample<'_>> = SIDES
        .iter()
        .map(|&(_, sd)| Sample::new(&of("A", sd), blow))
        .collect();
    let largest = level_of_largest(&samples_a, &family, args.shuffles, args.seed);
    // blows that A touches too
    let shared: BTreeSet<usize> = samples_a
        .iter()
        .flat_map(|s| s.blow.iter().copied())
        .collect();

    // (side, mark) -> D of A, to sign B's
    let mut named: HashMap<(i8, &str), (f64, bool)> = HashMap::new();
    for set in ["A", "B"] {
        for (side, sd) in SIDES {
            let s = Sample::new(&of(set, sd), blow);
            let cell = Cell {
                level,
                look,
                set,
                side,
            };
            let id = cell.id();
            for c in &columns {
                let (m, split) = s.split(c);
                let mut two = Two::default();
                let mut inf = Two::default();
                let mut alone = Two::default();
                let mut by: BTreeMap<i64, Two> = BTreeMap::new();
                for (((r, &y), above), b) in s.rows.iter().zip(&s.y).zip(&split).zip(&s.blow) {
                    let Some(above) = *above else { continue };
                    two.add(above, y);
                    by.entry(r.block()).or_default().add(above, y);
                    if let Some(v) = r.y_inf {
                        inf.add(above, v);
                    }
                    if !shared.contains(b) {
                        alone.add(above, y);
                    }
                }
                let sign = c.dip.sign();
                let blocks: Vec<Two> = ctx
                    .blocks
                    .iter()
                    .map(|b| by.get(b).copied().unwrap_or_default())
                    .collect();
                let (lo, hi, se) = band(&blocks, sign, args.draws, args.seed);
                let d = two.d(sign);
                let beyond = d.is_some_and(|d| d.abs() > largest);
                // A alone names: a main by its own band, another by the level of the largest
                let is_named = set == "A"
                    && match c.kind {
                        Kind::Main => lo > 0.0,
                        Kind::Map => beyond,
                        Kind::Beside => false,
                    };
                if is_named {
                    if let Some(d) = d {
                        named.insert((sd, c.name), (d, true));
                    }
                }
                let show = |v: Option<f64>| v.map_or_else(String::new, |v| v.to_string());
                let kind = match c.kind {
                    Kind::Main => "main",
                    Kind::Map => "map",
                    Kind::Beside => "beside",
                };
                let _ = writeln!(
                    out.d,
                    "{id}\t{}\t{kind}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{lo}\t{hi}\t{largest}\t{}\t{}\t{}",
                    c.name,
                    s.rows.len(),
                    split.iter().filter(|x| x.is_none()).count(),
                    show(m),
                    two.above.1,
                    two.below.1,
                    two.above.0 / two.above.1,
                    two.below.0 / two.below.1,
                    2.8 * se,
                    show(d),
                    u8::from(is_named),
                    show(inf.d(sign)),
                    if set == "B" { show(alone.d(sign)) } else { String::new() },
                );
                fifths(&s, c, &id, out);
            }
        }
    }
    rules(&here, &columns, &named, level, look, ctx, out);
}

fn fifths(s: &Sample<'_>, c: &Column, id: &str, out: &mut Tables) {
    let mut v: Vec<(f64, f64)> = s
        .rows
        .iter()
        .zip(&s.y)
        .filter_map(|(r, &y)| c.value(r).map(|m| (m, y)))
        .collect();
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    let n = v.len();
    for k in 0..5 {
        let Some(part) = v.get(k * n / 5..(k + 1) * n / 5) else {
            continue;
        };
        let (Some(first), Some(last)) = (part.first(), part.last()) else {
            continue;
        };
        let y: Vec<f64> = part.iter().map(|x| x.1).collect();
        let _ = writeln!(
            out.fifths,
            "{id}\t{}\t{}\t{}\t{}\t{}\t{}",
            c.name,
            k + 1,
            first.0,
            last.0,
            part.len(),
            mean(&y)
        );
    }
}

/// Both unconditional stops for every set and side; on A the rule of every named mark, with the whole median and with the median of the
/// earlier blocks only.
fn rules(
    here: &[(usize, &Row)],
    columns: &[Column],
    named: &HashMap<(i8, &str), (f64, bool)>,
    level: f64,
    look: i64,
    ctx: &Ctx,
    out: &mut Tables,
) {
    for set in ["A", "B"] {
        let side_rows: Vec<(&str, i8, Vec<&Row>)> = SIDES
            .iter()
            .map(|&(side, sd)| {
                let rows = here
                    .iter()
                    .map(|x| x.1)
                    .filter(|r| r.set == set && r.sd == sd)
                    .collect();
                (side, sd, rows)
            })
            .collect();
        let stops: Vec<(Vec<Played<'_>>, Vec<Played<'_>>)> = side_rows
            .iter()
            .map(|x| (play(&x.2, |_| Act::Sell), play(&x.2, |_| Act::Hold)))
            .collect();
        // one factor a rule over both sides
        let sell_factor = factor(stops.iter().flat_map(|x| x.0.iter()));
        let hold_factor = factor(stops.iter().flat_map(|x| x.1.iter()));
        for ((side, sd, rows), (sell, hold)) in side_rows.iter().zip(&stops) {
            let id = Cell {
                level,
                look,
                set,
                side,
            }
            .id();
            let best = best_of(hold, ctx.grids);
            write_rule(
                ctx,
                out,
                &id,
                "-",
                "sell at the touch",
                sell,
                sell_factor,
                &best,
            );
            write_rule(ctx, out, &id, "-", "-3 % stop", hold, hold_factor, &best);
            if set != "A" {
                continue;
            }
            for c in columns {
                let Some(&(d, _)) = named.get(&(*sd, c.name)) else {
                    continue;
                };
                // the side of the median that gave more: the expected one when D is positive
                let hold_above = (d * c.dip.sign()) > 0.0;
                let touched: Vec<&&Row> = rows
                    .iter()
                    .filter(|r| r.touched && !r.out && r.y3().is_some())
                    .collect();
                let whole = median(touched.iter().filter_map(|r| c.value(r)));
                let mut earlier: HashMap<i64, Option<f64>> = HashMap::new();
                for &b in &ctx.blocks {
                    let before = touched
                        .iter()
                        .filter(|r| r.block() < b)
                        .filter_map(|r| c.value(r));
                    earlier.insert(b, median(before));
                }
                let by_all = |_: &Row| whole;
                let by_earlier = |r: &Row| earlier.get(&r.block()).copied().flatten();
                let medians: [(&str, &MedianOf<'_>); 2] =
                    [("all blocks", &by_all), ("earlier blocks", &by_earlier)];
                for (of, median) in medians {
                    let rule = RuleOf {
                        column: *c,
                        hold_above,
                        median,
                    };
                    // the factor of the rule: its own stops over both sides
                    let both: Vec<Played<'_>> = side_rows
                        .iter()
                        .flat_map(|x| play(&x.2, |r| rule.act(r)))
                        .collect();
                    let rule_factor = factor(both.iter());
                    let played = play(rows, |r| rule.act(r));
                    let name = format!("rule, median of {of}");
                    write_rule(ctx, out, &id, c.name, &name, &played, rule_factor, &best);
                    verdict(
                        ctx,
                        out,
                        &format!("{level}\t{look}\t{side}\t{}\t{of}", c.name),
                        &played,
                        rule_factor,
                        [
                            ("sell at the touch", sell, sell_factor),
                            ("-3 % stop", hold, hold_factor),
                        ],
                    );
                }
            }
        }
    }
}

/// The rule against the better of the two stops, raw and at 5 $ a mean stop, with the band of each difference.
fn verdict(
    ctx: &Ctx,
    out: &mut Tables,
    id: &str,
    rule: &[Played<'_>],
    rule_factor: f64,
    stops: [(&str, &Vec<Played<'_>>, f64); 2],
) {
    let better = |at: &dyn Fn(f64) -> f64| {
        let [a, b] = &stops;
        if ctx.total(a.1) * at(a.2) >= ctx.total(b.1) * at(b.2) {
            (a.0, a.1, a.2)
        } else {
            (b.0, b.1, b.2)
        }
    };
    let diff = |other: &[Played<'_>], mine: f64, theirs: f64| {
        let d: Vec<f64> = ctx
            .per_block(rule)
            .iter()
            .zip(ctx.per_block(other))
            .map(|(a, b)| a * mine - b * theirs)
            .collect();
        let (lo, hi, _) = boot(&d, ctx.draws, ctx.seed);
        (d.iter().sum::<f64>(), lo, hi)
    };
    let raw = better(&|_| 1.0);
    let risk = better(&|f| f);
    let (d, lo, hi) = diff(raw.1, 1.0, 1.0);
    let (e, elo, ehi) = diff(risk.1, rule_factor, risk.2);
    let answer = if d > 0.0 && e > 0.0 {
        "beats both stops: a candidate for a key"
    } else {
        "tells them apart, does not pay for a decision"
    };
    let _ = writeln!(
        out.verdicts,
        "{id}\t{}\t{d}\t{lo}\t{hi}\t{e}\t{elo}\t{ehi}\t{answer}",
        raw.0
    );
}

/// A tab table as a markdown one, numbers to two decimals.
fn markdown(text: &str) -> String {
    let mut out = String::new();
    for (i, line) in text.lines().enumerate() {
        let cells: Vec<String> = line
            .split('\t')
            .map(|c| match c.parse::<f64>() {
                Ok(v) if c.contains('.') => format!("{v:.3}"),
                _ => c.to_string(),
            })
            .collect();
        let _ = writeln!(out, "| {} |", cells.join(" | "));
        if i == 0 {
            let _ = writeln!(out, "|{}", "---|".repeat(cells.len()));
        }
    }
    out
}

/// The tables of rows already read.
fn tables(rows: &[Row], args: &Args) -> Tables {
    let blow = blows(rows);
    let grids: BTreeSet<&str> = rows.iter().map(|r| r.phase.as_str()).collect();
    let blocks = match (
        rows.iter().map(Row::block).min(),
        rows.iter().map(Row::block).max(),
    ) {
        (Some(a), Some(b)) => (a..=b).collect(),
        _ => Vec::new(),
    };
    let ctx = Ctx {
        grids: f64_from_usize(grids.len().max(1)),
        blocks,
        draws: args.draws,
        seed: args.seed,
    };
    let cells: BTreeSet<(u64, i64)> = rows.iter().map(|r| (r.level.to_bits(), r.look)).collect();
    let mut out = Tables::new();
    for (level, look) in cells {
        read_one(
            rows,
            &blow,
            f64::from_bits(level),
            look,
            &ctx,
            args,
            &mut out,
        );
    }
    // the sentence of § 4: at the touch of 1 %, at the first look
    let main: Vec<&str> = out
        .d
        .lines()
        .filter(|l| l.starts_with("1\t0\tA\t"))
        .collect();
    let field = |l: &str, i: usize| l.split('\t').nth(i).unwrap_or("").to_string();
    for (side, _) in SIDES {
        let mine: Vec<&&str> = main.iter().filter(|l| field(l, 3) == side).collect();
        let level = mine.first().map(|l| field(l, 17)).unwrap_or_default();
        if mine.iter().all(|l| field(l, 18) != "1") {
            let _ = writeln!(
                out.notes,
                "{side}: на касании провал от лавины не отличается ни одним из 14 признаков; наименьшее D, которое было бы видно: {level} $"
            );
        }
        for l in mine.iter().filter(|l| field(l, 5) == "main") {
            let _ = writeln!(
                out.notes,
                "{side} {}: 2.8 SE of D = {} $",
                field(l, 4),
                field(l, 13)
            );
        }
    }
    out
}

pub fn run(args: &Args) -> Result<()> {
    let rows = read_rows(&args.touch)?;
    let out = tables(&rows, args);
    std::fs::create_dir_all(&args.out).with_context(|| format!("create {}", args.out.display()))?;
    let write = |name: &str, text: &str| {
        let p = args.out.join(name);
        std::fs::write(&p, text).with_context(|| format!("write {}", p.display()))
    };
    let mut md = format!(
        "# Dip or avalanche at the touch\n\nY3 = $ of holding the lot to its exit or to -3 % minus $ of selling it 100 ms after the look, real book. D = mean Y3 above the set's own median minus mean Y3 below it, in the expected direction. Bands: 3-day blocks, {} draws; level of the largest |D|: {} shuffles; seed {}. An earlier sale would free the deposit of A for another lot (about 18 lots a grid of 1 680): not modelled.\n\n{}",
        args.draws, args.shuffles, args.seed, out.notes
    );
    for (name, text) in [
        ("d", &out.d),
        ("rule", &out.rule),
        ("verdicts", &out.verdicts),
        ("fifths", &out.fifths),
        ("months", &out.months),
        ("worst", &out.worst),
    ] {
        write(&format!("{name}.tsv"), text)?;
        // the main level at the touch in the page, the rest in the files
        let shown: String = text
            .lines()
            .enumerate()
            .filter(|(i, l)| {
                *i == 0 || (l.starts_with("1\t0\t") && name != "fifths" && name != "worst")
            })
            .map(|(_, l)| format!("{l}\n"))
            .collect();
        let _ = write!(md, "\n## {name}\n\n{}", markdown(&shown));
    }
    write("read.md", &md)?;
    println!(
        "book touch-read: {} rows -> {}",
        rows.len(),
        args.out.display()
    );
    Ok(())
}
