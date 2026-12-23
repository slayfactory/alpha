//! The money of PS-1509: R of a lot = its net $ at the own-side price over 5 $, MAIN = mean R under the border less over it.

use super::super::tsv;
use super::{Blow, BORDER, LEFT_OUT};
use crate::wickentry::book::read::quantile;
use crate::wickentry::retune::natr::Rng;
use crate::wickwalk::num::f64_from_usize;
use anyhow::{Context, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

/// The planned loss of a lot, $.
const LOSS: f64 = 5.0;
const DRAWS: usize = 4_000;
const SEED: u64 = 1509;
const DEPOSIT: f64 = 500.0;
const GRIDS: f64 = 4.0;
/// 1 Oct 2026, days since 1970; 1 Oct - 18 Dec are 79 days.
const DAY0: i64 = 20_727;
const DAYS: usize = 79;
/// The blows of this size and more are their own stratum of the shuffle, %.
const BIG_PCT: f64 = 7.0;
/// The drawdown the profit is also shown at, $.
const AT_DRAWDOWN: f64 = 50.0;

/// What the deposit needs of a lot: its grid, its times, its size and its place among the fills of one millisecond.
#[derive(Clone, Copy)]
pub struct Ask<'a> {
    pub grid: u32,
    pub t_in: i64,
    pub t_out: i64,
    pub size: f64,
    pub coin: &'a str,
    pub job: u64,
    pub pos: u64,
}

/// The lots one 500 $ deposit a grid takes, as the other books: first come (fill time, coin, job, position), a lot only while its whole size
/// fits; a lot holds its size up to its exit.
#[must_use]
pub fn taken(asks: &[Ask]) -> Vec<bool> {
    let mut order: Vec<(usize, &Ask)> = asks.iter().enumerate().collect();
    order.sort_by_key(|(_, a)| (a.grid, a.t_in, a.coin, a.job, a.pos));
    let mut out = vec![false; asks.len()];
    // (exit time, $ held)
    let mut held: Vec<(i64, f64)> = Vec::new();
    let mut grid = None;
    for (k, a) in order {
        if grid != Some(a.grid) {
            grid = Some(a.grid);
            held.clear();
        }
        held.retain(|h| h.0 > a.t_in);
        let used: f64 = held.iter().map(|h| h.1).sum();
        if used + a.size <= DEPOSIT + 1e-9 {
            held.push((a.t_out, a.size));
            if let Some(x) = out.get_mut(k) {
                *x = true;
            }
        }
    }
    out
}

/// One lot's money: the word's price, the walk's headline price, the run of it in bps.
#[derive(Clone, Copy)]
struct Lot {
    grid: u32,
    t_in: i64,
    t_out: i64,
    size: f64,
    job: u64,
    pos: u64,
    usd: f64,
    real: f64,
    mae: f64,
    mfe: f64,
    walked: bool,
}

/// `(grid, coin, side, fill ms)`.
type Key = (u32, String, i8, i64);
type Money = BTreeMap<Key, Vec<Lot>>;

struct Raw {
    key: Key,
    lot: Lot,
    notional: f64,
    model: f64,
}

/// The lots of one cell. A walked lot: `real_net_usd` moved to `own_px`. An unknown exit: the model $ less the mean gap of the worst quarter of
/// the walked lots, a $ of size (the critic's rule).
fn money(path: &Path, cell: u32) -> Result<Money> {
    let want = cell.to_string();
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(
        &head,
        ["cell", "phase", "coin", "sd", "t_in_ms", "status", "p_in"],
    )?;
    let more = tsv::places(
        &head,
        [
            "notional_usd",
            "real_px",
            "own_px",
            "real_net_usd",
            "net_usd",
            "mae_bps",
            "mfe_bps",
        ],
    )?;
    let place = tsv::places(&head, ["job", "pos", "t_out_ms"])?;
    let mut raw = Vec::new();
    for line in lines {
        let line = line?;
        let [c, phase, coin, sd, t, status, p_in] = tsv::fields(&line, &at)?;
        if c != want || coin == LEFT_OUT {
            continue;
        }
        let [notional, real_px, own_px, real_usd, net, mae, mfe] = tsv::fields(&line, &more)?;
        let [job, pos, t_out] = tsv::fields(&line, &place)?;
        let sd: i8 = tsv::parse(sd)?;
        let notional: f64 = tsv::parse(notional)?;
        let model: f64 = tsv::parse(net)?;
        let walked = status == "walked";
        let (usd, real) = if walked {
            let real: f64 = tsv::parse(real_usd)?;
            let own = match own_px.parse::<f64>() {
                Ok(own) => {
                    let moved = own - tsv::parse::<f64>(real_px)?;
                    real + notional * f64::from(sd) * moved / tsv::parse::<f64>(p_in)?
                }
                Err(_) => real,
            };
            (own, real)
        } else {
            (model, model)
        };
        let (grid, t_in): (u32, i64) = (tsv::parse(phase)?, tsv::parse(t)?);
        raw.push(Raw {
            key: (grid, coin.to_string(), sd, t_in),
            lot: Lot {
                grid,
                t_in,
                t_out: tsv::parse(t_out)?,
                size: notional,
                job: tsv::parse(&job.replace('-', ""))?,
                pos: tsv::parse(pos)?,
                usd,
                real,
                mae: tsv::parse(mae)?,
                mfe: tsv::parse(mfe)?,
                walked,
            },
            notional,
            model,
        });
    }
    let worst = |of: fn(&Lot) -> f64| {
        let mut gaps: Vec<f64> = raw
            .iter()
            .filter(|r| r.lot.walked)
            .map(|r| (r.model - of(&r.lot)) / r.notional)
            .collect();
        gaps.sort_by(|a, b| b.total_cmp(a));
        let n = gaps.len() / 4;
        gaps.iter().take(n).sum::<f64>() / f64_from_usize(n.max(1))
    };
    let (own_gap, real_gap) = (worst(|l| l.usd), worst(|l| l.real));
    let mut out = Money::new();
    for r in raw {
        let mut lot = r.lot;
        if !lot.walked {
            lot.usd = r.model - own_gap * r.notional;
            lot.real = r.model - real_gap * r.notional;
        }
        out.entry(r.key).or_default().push(lot);
    }
    Ok(out)
}

/// One blow with its money.
struct Paid<'a> {
    b: &'a Blow,
    lots: Vec<Lot>,
}

impl Paid<'_> {
    /// The blow on one deposit: its lots over the four grids.
    fn usd(&self) -> f64 {
        self.lots.iter().map(|l| l.usd).sum::<f64>() / GRIDS
    }
}

fn join(blows: &[Blow], mut money: Money) -> Result<Vec<Paid<'_>>> {
    let mut out = Vec::new();
    for b in blows {
        let mut lots = Vec::new();
        for &(grid, t) in &b.lots {
            let key = (grid, b.coin.clone(), b.sd, t);
            let found = money
                .remove(&key)
                .with_context(|| format!("no walk line: grid {grid} {} {t}", b.coin))?;
            lots.extend(found);
        }
        out.push(Paid { b, lots });
    }
    anyhow::ensure!(money.is_empty(), "{} walk lots without a blow", money.len());
    Ok(out)
}

/// `[R under, lots under, R over, lots over]`.
type Sums = [f64; 4];
/// Blows with their mark (`true` = under).
type Marked<'a, 'b> = Vec<(&'a Paid<'b>, bool)>;

fn add(s: &mut Sums, more: &Sums) {
    for (x, y) in s.iter_mut().zip(more) {
        *x += y;
    }
}

fn sums(set: &[(&Paid, bool)], real: bool) -> Vec<Sums> {
    set.iter()
        .map(|(p, under)| {
            let r = p
                .lots
                .iter()
                .map(|l| if real { l.real } else { l.usd })
                .sum::<f64>()
                / LOSS;
            let n = f64_from_usize(p.lots.len());
            if *under {
                [r, n, 0.0, 0.0]
            } else {
                [0.0, 0.0, r, n]
            }
        })
        .collect()
}

fn total<'a>(all: impl Iterator<Item = &'a Sums>) -> Sums {
    let mut s = [0.0; 4];
    for x in all {
        add(&mut s, x);
    }
    s
}

fn mean(sum: f64, n: f64) -> f64 {
    sum / n.max(1.0)
}

fn diff(s: Sums) -> f64 {
    mean(s[0], s[1]) - mean(s[2], s[3])
}

/// The blocks drawn again: (2.5 %, 97.5 %, one standard error) of the difference.
fn band(set: &[(&Paid, bool)], each: &[Sums], block: impl Fn(&Blow) -> String) -> (f64, f64, f64) {
    let mut blocks: BTreeMap<String, Sums> = BTreeMap::new();
    for ((p, _), s) in set.iter().zip(each) {
        add(blocks.entry(block(p.b)).or_insert([0.0; 4]), s);
    }
    let blocks: Vec<Sums> = blocks.into_values().collect();
    let mut rng = Rng(SEED);
    let mut draws: Vec<f64> = (0..DRAWS)
        .map(|_| {
            diff(total(
                (0..blocks.len()).filter_map(|_| blocks.get(rng.below(blocks.len()))),
            ))
        })
        .collect();
    draws.sort_by(f64::total_cmp);
    let n = f64_from_usize(draws.len().max(1));
    let m = draws.iter().sum::<f64>() / n;
    let se = (draws.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / n).sqrt();
    (quantile(&draws, 25), quantile(&draws, 975), se)
}

/// One-sided p of the difference: the mark shuffled inside month x size of the blow, whole blows with their lots.
fn chance(set: &[(&Paid, bool)], real: bool) -> f64 {
    let mut strata: BTreeMap<(usize, bool), Vec<usize>> = BTreeMap::new();
    for (k, (p, _)) in set.iter().enumerate() {
        strata
            .entry((p.b.month(), p.b.size >= BIG_PCT))
            .or_default()
            .push(k);
    }
    let seen = diff(total(sums(set, real).iter()));
    let mut marks: Vec<bool> = set.iter().map(|x| x.1).collect();
    let mut rng = Rng(SEED);
    let mut as_high = 0usize;
    for _ in 0..DRAWS {
        for of in strata.values() {
            let mut inside: Vec<bool> = of.iter().filter_map(|&k| marks.get(k).copied()).collect();
            rng.shuffle(&mut inside);
            for (&k, x) in of.iter().zip(inside) {
                if let Some(m) = marks.get_mut(k) {
                    *m = x;
                }
            }
        }
        let drawn: Marked = set.iter().zip(&marks).map(|((p, _), &m)| (*p, m)).collect();
        as_high += usize::from(diff(total(sums(&drawn, real).iter())) >= seen - 1e-12);
    }
    f64_from_usize(as_high + 1) / f64_from_usize(DRAWS + 1)
}

const TEST: &str = "cell\tlook\tlots_under\tlots_over\tr_under\tr_over\tdiff_r\tdays_lo\tdays_hi\tse\tcoins_lo\tcoins_hi\tp\n";

/// One row of the tests; returns the difference and p.
fn test(out: &mut String, cell: u32, look: &str, set: &[(&Paid, bool)], real: bool) -> (f64, f64) {
    let each = sums(set, real);
    let s = total(each.iter());
    let (lo, hi, se) = band(set, &each, |b| (b.day() - DAY0).div_euclid(3).to_string());
    let (coin_lo, coin_hi, _) = band(set, &each, |b| b.coin.clone());
    let p = chance(set, real);
    let _ = writeln!(
        out,
        "{cell}\t{look}\t{}\t{}\t{:.4}\t{:.4}\t{:.4}\t{lo:.4}\t{hi:.4}\t{se:.4}\t{coin_lo:.4}\t{coin_hi:.4}\t{p:.4}",
        s[1],
        s[3],
        mean(s[0], s[1]),
        mean(s[2], s[3]),
        diff(s)
    );
    (diff(s), p)
}

/// The blows of one step class with their mark; `None` of the mark = out.
fn marked<'a, 'b>(
    all: &'a [Paid<'b>],
    fine: bool,
    mark: impl Fn(&Blow) -> Option<bool>,
) -> Marked<'a, 'b> {
    all.iter()
        .filter(|p| p.b.fine == Some(fine) && p.b.f6.is_some())
        .filter_map(|p| mark(p.b).map(|m| (p, m)))
        .collect()
}

fn below(border: f64) -> impl Fn(&Blow) -> Option<bool> {
    move |b| b.f6.map(|x| x < border)
}

fn part<'a, 'b>(set: &Marked<'a, 'b>, keep: impl Fn(&Blow) -> bool) -> Marked<'a, 'b> {
    set.iter().filter(|(x, _)| keep(x.b)).copied().collect()
}

/// MAIN, the part that is no copy and the word by the rule of PS-1509; `step` names the rows.
fn main_test(cell: u32, step: &str, main: &Marked, out: &mut String) -> String {
    let (d, p) = test(out, cell, &format!("MAIN{step}"), main, false);
    let no_copy_look = format!("no copy{step}");
    let (no_copy, p_no_copy) = test(out, cell, &no_copy_look, &part(main, |b| !b.copy), false);
    let word = if d <= 0.0 {
        "Does not carry over"
    } else if p < 0.05 && no_copy > 0.0 {
        "Carries over to the live order, on seen days"
    } else {
        "не ясно"
    };
    format!(
        "{word}{step}\tMAIN {d:.4} R\tp {p:.4}\tno copy {no_copy:.4} R\tp of the no-copy part {p_no_copy:.4}\n"
    )
}

/// What stands beside MAIN, without a word.
fn beside(cell: u32, all: &[Paid], out: &mut String) {
    let main = marked(all, true, below(BORDER));
    test(out, cell, "rises", &part(&main, Blow::rise), false);
    test(out, cell, "falls", &part(&main, |b| !b.rise()), false);
    let coins: BTreeSet<&str> = main.iter().map(|x| x.0.b.coin.as_str()).collect();
    let without = coins
        .iter()
        .map(|&c| {
            let rest = part(&main, |b| b.coin != c);
            (diff(total(sums(&rest, false).iter())), c)
        })
        .min_by(|a, b| a.0.total_cmp(&b.0));
    if let Some((_, coin)) = without {
        let rest = part(&main, |b| b.coin != coin);
        test(out, cell, &format!("without {coin}"), &rest, false);
    }
    test(out, cell, "walk's own price", &main, true);
    let early = marked(all, true, |b| b.early.map(|x| x < BORDER));
    test(
        out,
        cell,
        "ten minutes ending 10 s before ref",
        &early,
        false,
    );
    let first = marked(all, true, |b| Some(!b.repeated));
    test(out, cell, "first blow of 4 % in ten minutes", &first, false);
    for border in [10.0, 12.0, 17.0, 20.0] {
        let set = marked(all, true, below(border));
        test(out, cell, &format!("border {border}"), &set, false);
    }
    let coarse = marked(all, false, below(BORDER));
    test(out, cell, "coarse step", &coarse, false);
}

/// The blows fine by the step of their own day (PS-1509 as written).
fn marked_own<'a, 'b>(all: &'a [Paid<'b>]) -> Marked<'a, 'b> {
    all.iter()
        .filter(|p| p.b.fine_day == Some(true))
        .filter_map(|p| p.b.f6.map(|x| (p, x < BORDER)))
        .collect()
}

const TABLE: &str = "cell\tstep\tside\tset\ttrades\tlots\trefused_lots\tprofit_usd\tpct_of_500\tdrawdown_usd\tprofit_at_dd50\tprofit_factor\tavg_win\tavg_loss\twon_pct\tsharpe\tworst_trade\tmae_median_bps\tmae_worst_bps\tmfe_median_bps\tmfe_worst_bps\tweeks_under_zero\tweeks\toct\tnov\tdec\tlong_usd\tshort_usd\twithout_best_coin\twalk_price_usd\n";

fn median(sorted: &[f64]) -> f64 {
    let n = sorted.len();
    let at = |k: usize| sorted.get(k).copied().unwrap_or(f64::NAN);
    if n % 2 == 1 {
        at(n / 2)
    } else {
        at((n / 2).saturating_sub(1)).midpoint(at(n / 2))
    }
}

/// The money of a set of blows by time: the drawdown and the sums by day, week, month, side and coin.
#[derive(Default)]
struct Path500 {
    dd: f64,
    days: Vec<f64>,
    weeks: BTreeMap<i64, f64>,
    months: [f64; 3],
    /// long, short
    sides: [f64; 2],
    best_coin: f64,
}

fn path_of(v: &[&Paid]) -> Path500 {
    let mut out = Path500 {
        days: vec![0.0; DAYS],
        ..Path500::default()
    };
    let (mut cum, mut peak) = (0.0f64, 0.0f64);
    let mut coins: BTreeMap<&str, f64> = BTreeMap::new();
    for p in v {
        let u = p.usd();
        cum += u;
        peak = peak.max(cum);
        out.dd = out.dd.max(peak - cum);
        let day = p.b.day() - DAY0;
        if let Some(x) = usize::try_from(day).ok().and_then(|d| out.days.get_mut(d)) {
            *x += u;
        }
        *out.weeks.entry(day.div_euclid(7)).or_insert(0.0) += u;
        if let Some(x) = out.months.get_mut(p.b.month()) {
            *x += u;
        }
        if let Some(x) = out.sides.get_mut(usize::from(p.b.sd < 0)) {
            *x += u;
        }
        *coins.entry(p.b.coin.as_str()).or_insert(0.0) += u;
    }
    out.best_coin = coins.values().fold(0.0f64, |a, &x| a.max(x));
    out
}

/// The set on one deposit: every blow with the lots it took, a blow with none is no trade.
fn granted<'a>(set: &[&Paid<'a>]) -> Vec<Paid<'a>> {
    let asks: Vec<Ask> = set
        .iter()
        .flat_map(|p| {
            p.lots.iter().map(move |l| Ask {
                grid: l.grid,
                t_in: l.t_in,
                t_out: l.t_out,
                size: l.size,
                coin: &p.b.coin,
                job: l.job,
                pos: l.pos,
            })
        })
        .collect();
    let mut yes = taken(&asks).into_iter();
    set.iter()
        .filter_map(|p| {
            let lots: Vec<Lot> = p
                .lots
                .iter()
                .filter(|_| yes.next().unwrap_or(false))
                .copied()
                .collect();
            (!lots.is_empty()).then_some(Paid { b: p.b, lots })
        })
        .collect()
}

/// The metrics of a set of blows on one 500 $ deposit, a blow one trade, in the order of the sends.
fn row(set: &[&Paid]) -> String {
    let asked: usize = set.iter().map(|p| p.lots.len()).sum();
    let booked = granted(set);
    let mut v: Vec<&Paid> = booked.iter().collect();
    v.sort_by_key(|p| p.b.t_send);
    let usd: Vec<f64> = v.iter().map(|p| p.usd()).collect();
    let sum: f64 = usd.iter().sum();
    let path = path_of(&v);
    let n = f64_from_usize(usd.len().max(1));
    let gain: f64 = usd.iter().filter(|&&x| x > 0.0).sum();
    let wins = usd.iter().filter(|&&x| x > 0.0).count();
    let loss = sum - gain;
    let day_mean = path.days.iter().sum::<f64>() / f64_from_usize(DAYS);
    let spread = (path
        .days
        .iter()
        .map(|x| (x - day_mean) * (x - day_mean))
        .sum::<f64>()
        / f64_from_usize(DAYS - 1))
    .sqrt();
    let sorted = |of: fn(&Lot) -> f64| {
        let mut x: Vec<f64> = v.iter().flat_map(|p| p.lots.iter().map(of)).collect();
        x.sort_by(f64::total_cmp);
        x
    };
    let (mae, mfe) = (sorted(|l| l.mae), sorted(|l| l.mfe));
    let lots: usize = v.iter().map(|p| p.lots.len()).sum();
    let real: f64 = v
        .iter()
        .flat_map(|p| p.lots.iter().map(|l| l.real))
        .sum::<f64>()
        / GRIDS;
    let refused = asked - lots;
    let money = format!(
        "{}\t{lots}\t{refused}\t{sum:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.3}\t{:.3}\t{:.3}\t{:.1}\t{:.2}\t{:.2}",
        usd.len(),
        sum / DEPOSIT * 100.0,
        path.dd,
        sum * AT_DRAWDOWN / path.dd,
        gain / -loss,
        gain / f64_from_usize(wins.max(1)),
        loss / f64_from_usize((usd.len() - wins).max(1)),
        f64_from_usize(wins) / n * 100.0,
        day_mean / spread * 365.0_f64.sqrt(),
        usd.iter().fold(0.0f64, |a, &x| a.min(x)),
    );
    format!(
        "{money}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{}\t{}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{real:.2}",
        median(&mae),
        mae.first().copied().unwrap_or(f64::NAN),
        median(&mfe),
        mfe.first().copied().unwrap_or(f64::NAN),
        path.weeks.values().filter(|&&x| x < 0.0).count(),
        path.weeks.len(),
        path.months[0],
        path.months[1],
        path.months[2],
        path.sides[0],
        path.sides[1],
        sum - path.best_coin
    )
}

fn tables(cell: u32, all: &[Paid], out: &mut String) {
    for (step, fine, own_day) in [
        ("fine", true, false),
        ("coarse", false, false),
        ("fine, the day's own step", true, true),
    ] {
        for (side, rise) in [("all", None), ("rises", Some(true)), ("falls", Some(false))] {
            for (set, under) in [("all", None), ("under", Some(true)), ("over", Some(false))] {
                let of: Vec<&Paid> = all
                    .iter()
                    .filter(|p| {
                        (if own_day { p.b.fine_day } else { p.b.fine }) == Some(fine)
                            && p.b
                                .f6
                                .is_some_and(|x| under.is_none_or(|u| (x < BORDER) == u))
                            && rise.is_none_or(|r| p.b.rise() == r)
                    })
                    .collect();
                let _ = writeln!(out, "{cell}\t{step}\t{side}\t{set}\t{}", row(&of));
            }
        }
    }
}

/// The tests, the word (of the first cell) and the tables of every cell.
pub fn run(cells: &[(u32, Vec<Blow>)], walk: &Path, out: &Path) -> Result<()> {
    let mut tests = String::from(TEST);
    let mut table = String::from(TABLE);
    let mut unknown = String::from("cell\tlots\tunknown_exits\tunknown_in_fine\n");
    let mut word = String::new();
    for (k, (cell, blows)) in cells.iter().enumerate() {
        let all = join(blows, money(walk, *cell)?)?;
        let count = |fine: bool| {
            all.iter()
                .filter(|p| !fine || p.b.fine == Some(true))
                .flat_map(|p| &p.lots)
                .filter(|l| !l.walked)
                .count()
        };
        let lots: usize = all.iter().map(|p| p.lots.len()).sum();
        let _ = writeln!(unknown, "{cell}\t{lots}\t{}\t{}", count(false), count(true));
        let main = marked(&all, true, below(BORDER));
        let said = main_test(*cell, "", &main, &mut tests);
        let own = main_test(*cell, ", the day's own step", &marked_own(&all), &mut tests);
        if k == 0 {
            word = said + &own;
        }
        beside(*cell, &all, &mut tests);
        tables(*cell, &all, &mut table);
    }
    std::fs::write(out.join("calm-test.tsv"), &tests)?;
    std::fs::write(out.join("calm-tables.tsv"), table)?;
    std::fs::write(out.join("calm-unknown.tsv"), &unknown)?;
    std::fs::write(out.join("calm-word.txt"), &word)?;
    print!("{unknown}{tests}{word}");
    Ok(())
}

#[cfg(test)]
mod tests;
