//! H-632 (`kb/task/TK-1125/second-order.md`): version 4 with a third off, beside it the same lots with the second orders of a row in
//! one deposit, and the control: no second order, every first lot larger until its bad case is the set's.
//! Owner: «меня интересует всегда просадка и риск ревард» · «напоминаю что мы ищем взлом а не опровержение предыдущей версии».

use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::Path;

use alpha::wickentry::book::tsv;
use alpha::wickwalk::num::f64_from_i64;
use anyhow::{ensure, Context, Result};

use super::super::read::{Cell, Range};
use super::super::Args;
use super::{dealt, losing_run, prepare, versions, Prep};
use crate::fastturn::money::{stats, Stats};
use crate::riskset::lots::{DAY_MS, HOUR_MS};
use crate::riskset::money::{Trade, GRIDS};

const DEPOSIT: f64 = 500.0;
const DRAWS: usize = 4_000;
/// The largest factor the control's lots are tried at.
const TOP: f64 = 16.0;

/// One row of second orders: the cell as its pass holds it, the id it was built under, the page's name.
pub struct Second {
    pub news: u32,
    pub row: u32,
    pub label: String,
}

pub fn cells(words: &[String]) -> Result<Vec<Second>> {
    words
        .iter()
        .map(|w| {
            let mut f = w.splitn(3, ':');
            let (Some(news), Some(row), Some(label)) = (f.next(), f.next(), f.next()) else {
                anyhow::bail!("--second-cells news_id:row_id:label, got {w}");
            };
            Ok(Second {
                news: news.parse().with_context(|| w.clone())?,
                row: row.parse().with_context(|| w.clone())?,
                label: label.to_owned(),
            })
        })
        .collect()
}

/// (row cell, grid, coin, side, fill) -> how the first order ended
type Fates = HashMap<(u32, u32, String, i8, i64), String>;

fn fates(dir: &Path) -> Result<Fates> {
    let mut out = HashMap::new();
    for grid in GRIDS {
        let (head, lines) = tsv::open(&dir.join(format!("p{grid}/second.tsv")))?;
        let at = tsv::places(&head, ["cell", "phase", "coin", "sd", "t_in_ms", "fate"])?;
        for line in lines {
            let line = line?;
            let [cell, phase, coin, sd, t_in, fate] = tsv::fields(&line, &at)?;
            out.insert(
                (
                    tsv::parse(cell)?,
                    tsv::parse(phase)?,
                    coin.to_owned(),
                    tsv::parse::<i8>(sd)?.signum(),
                    tsv::parse(t_in)?,
                ),
                fate.to_owned(),
            );
        }
    }
    Ok(out)
}

/// A run of closed money: its sum, the highest and lowest point from its start, the largest fall inside it.
#[derive(Clone, Copy, Default)]
struct Run {
    sum: f64,
    high: f64,
    low: f64,
    fall: f64,
}

impl Run {
    fn push(&mut self, pnl: f64) {
        self.then(Run {
            sum: pnl,
            high: pnl.max(0.0),
            low: pnl.min(0.0),
            fall: (-pnl).max(0.0),
        });
    }

    /// `self`, then `next`.
    fn then(&mut self, next: Run) {
        self.fall = self
            .fall
            .max(next.fall)
            .max(self.high - (self.sum + next.low));
        self.high = self.high.max(self.sum + next.high);
        self.low = self.low.min(self.sum + next.low);
        self.sum += next.sum;
    }
}

/// The largest fall that one in twenty of the redraws of whole 3-day blocks exceeds, $ (the mean of the four grids). `first` = the
/// range's first day, `days` = how many it has.
pub(super) fn bad_case(v: &[Trade<'_>], first: i64, days: usize) -> f64 {
    let mut falls: Vec<f64> = draws(v, first, days).into_iter().map(|d| d.1).collect();
    falls.sort_by(f64::total_cmp);
    falls.get(DRAWS * 95 / 100).copied().unwrap_or(f64::NAN)
}

/// The redraws of `bad_case`, each `($, largest fall)`, the means of the four grids; the same blocks for any `v` of one range.
pub(super) fn draws(v: &[Trade<'_>], first: i64, days: usize) -> Vec<(f64, f64)> {
    let blocks = days.div_ceil(3).max(1);
    let mut money = vec![[Run::default(); 4]; blocks];
    let mut pieces: Vec<(usize, i64, f64)> = v
        .iter()
        .flat_map(|t| {
            let grid = GRIDS.iter().position(|&g| g == t.l.grid).unwrap_or(0);
            t.pieces.iter().map(move |p| (grid, p.t, p.pnl))
        })
        .collect();
    pieces.sort_by_key(|p| (p.0, p.1));
    for (grid, t, pnl) in pieces {
        let day = (t + 4 * HOUR_MS).div_euclid(DAY_MS) - first;
        let block = usize::try_from(day.max(0) / 3).unwrap_or(0).min(blocks - 1);
        if let Some(r) = money.get_mut(block).and_then(|b| b.get_mut(grid)) {
            r.push(pnl);
        }
    }
    let mut x: u64 = 0x9e37_79b9_7f4a_7c15;
    let n = u64::try_from(blocks).unwrap_or(1);
    (0..DRAWS)
        .map(|_| {
            let mut runs = [Run::default(); 4];
            for _ in 0..blocks {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                if let Some(b) = money.get(usize::try_from(x % n).unwrap_or(0)) {
                    for (r, &block) in runs.iter_mut().zip(b) {
                        r.then(block);
                    }
                }
            }
            (
                runs.iter().map(|r| r.sum).sum::<f64>() / 4.0,
                runs.iter().map(|r| r.fall).sum::<f64>() / 4.0,
            )
        })
        .collect()
}

/// The mean winning lot over the mean losing one, $.
fn reward(v: &[Trade<'_>]) -> f64 {
    let mean = |x: Vec<f64>| {
        x.iter().sum::<f64>() / f64_from_i64(i64::try_from(x.len()).unwrap_or(0).max(1))
    };
    let win = mean(v.iter().map(|t| t.pnl).filter(|&x| x > 0.0).collect());
    let loss = mean(v.iter().map(|t| -t.pnl).filter(|&x| x > 0.0).collect());
    win / loss
}

/// The ten best lots of every grid as a share of the money.
fn top_share(v: &[Trade<'_>]) -> f64 {
    let (mut top, mut all) = (0.0, 0.0);
    for grid in GRIDS {
        let mut x: Vec<f64> = v
            .iter()
            .filter(|t| t.l.grid == grid)
            .map(|t| t.pnl)
            .collect();
        x.sort_by(|a, b| b.total_cmp(a));
        top += x.iter().take(10).sum::<f64>();
        all += x.iter().sum::<f64>();
    }
    top / all
}

const HEAD: &str = "range\tflight\trow\tside\tfall_pct\tbad_case_pct\trisk_reward\tusd\twon\ttrades\tworst\ttop10_share\tlosing_run\tmonths\n";

struct Out<'a> {
    text: String,
    range: &'a str,
    flight: i64,
    first: i64,
    days: usize,
}

impl Out<'_> {
    fn row(&mut self, cell: &Cell, name: &str, v: &[Trade<'_>]) {
        for (sd, side) in [(0_i8, "all"), (1, "long"), (-1, "short")] {
            let part: Vec<Trade<'_>> = v
                .iter()
                .filter(|t| sd == 0 || t.l.sd == sd)
                .cloned()
                .collect();
            let s: Stats = stats(&cell.study.cases, &part);
            let months: Vec<String> = s
                .months
                .iter()
                .map(|(m, usd)| format!("{}:{usd:.0}", m % 100))
                .collect();
            let _ = writeln!(
                self.text,
                "{}\t{}\t{name}\t{side}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.1}\t{:.2}\t{:.2}\t{:.3}\t{}\t{}",
                self.range,
                self.flight,
                100.0 * s.fall / DEPOSIT,
                100.0 * bad_case(&part, self.first, self.days) / DEPOSIT,
                reward(&part),
                s.usd,
                s.won,
                s.trades,
                s.worst,
                top_share(&part),
                losing_run(&part),
                months.join(" ")
            );
        }
    }
}

/// The factor of every first lot at which the control's bad case is `target`, by halving; 500 $ a lot at most.
fn factor(prep: &[Prep], target: f64, first: i64, days: usize) -> f64 {
    let at = |k: f64| bad_case(&dealt(prep, k), first, days);
    let (mut low, mut high) = (1.0, TOP);
    if at(low) >= target {
        low = 0.0;
        high = 1.0;
    }
    if at(high) <= target {
        return high;
    }
    for _ in 0..30 {
        let mid = 0.5 * (low + high);
        if at(mid) <= target {
            low = mid;
        } else {
            high = mid;
        }
    }
    low
}

fn name_of(t: &Trade<'_>) -> (u32, String, i8, i64) {
    (t.l.grid, t.l.coin.clone(), t.l.sd, t.l.t_in)
}

pub fn write(a: &Args, cells: &[Second], first: &[Range], second: &[Range]) -> Result<()> {
    let row = versions::third();
    let mut verdict = String::from(
        "range\tflight\trow\tset_usd\tcontrol_usd\tcontrol_factor\tset_bad_pct\tcontrol_bad_pct\tsecond_usd\tsecond_lots\tstopped_usd\tstopped_lots\tunfilled_usd\tunfilled_lots\n",
    );
    let mut text = HEAD.to_owned();
    let mut lots = String::from(
        "range\tflight\trow\tgrid\tcoin\tsd\tt_arrive_ms\tt_in_ms\tp_in\tstop\tt_out_ms\tnet\tsize\tpnl\n",
    );
    for ((r, after), dir) in first.iter().zip(second).zip(&a.second_fates) {
        let fate = fates(dir)?;
        for &flight in &a.flights {
            let base = r
                .cell(flight, row.near(), false)
                .with_context(|| format!("{}: no first cell at {flight} ms", r.name))?;
            let days = base.study.cases.days;
            let day0 = base.study.cases.first;
            let mut out = Out {
                text: String::new(),
                range: &r.name,
                flight,
                first: day0,
                days,
            };
            let own = prepare(base, &row, false);
            out.row(base, "v4", &dealt(&own, 1.0));
            for s in cells {
                let Some(cell) = after
                    .cells
                    .iter()
                    .find(|c| c.id == s.news && c.flight == flight)
                else {
                    continue;
                };
                let more = prepare(cell, &row, false);
                let keys: HashMap<(u32, String, i8, i64), String> = more
                    .iter()
                    .map(|p| {
                        let l = &p.lot;
                        let k = (l.grid, l.coin.clone(), l.sd, l.t_in);
                        let how = fate
                            .get(&(s.row, l.grid, l.coin.clone(), l.sd, l.t_in))
                            .with_context(|| format!("{} at {}: no fate", l.coin, l.t_in))?;
                        Ok((k, how.clone()))
                    })
                    .collect::<Result<_>>()?;
                let mut both = prepare(base, &row, false);
                both.extend(more);
                let set = dealt(&both, 1.0);
                out.row(base, &format!("{}: set", s.label), &set);
                let pick = |how: Option<&str>| -> Vec<Trade<'_>> {
                    set.iter()
                        .filter(|t| {
                            keys.get(&name_of(t))
                                .is_some_and(|x| how.is_none_or(|h| h == x))
                        })
                        .cloned()
                        .collect()
                };
                let mine = pick(None);
                let stopped = pick(Some("stopped"));
                let unfilled = pick(Some("unfilled"));
                ensure!(
                    mine.len() == stopped.len() + unfilled.len(),
                    "{}: a second lot of neither fate",
                    s.label
                );
                out.row(cell, &format!("{}: second lots", s.label), &mine);
                for t in &mine {
                    let l = t.l;
                    let _ = writeln!(
                        lots,
                        "{}\t{flight}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.2}\t{:.4}",
                        r.name,
                        s.label,
                        l.grid,
                        l.coin,
                        l.sd,
                        l.t_arrive,
                        l.t_in,
                        l.p_in,
                        l.stop_px,
                        l.t_out,
                        l.net,
                        t.size,
                        t.pnl
                    );
                }
                out.row(cell, &format!("{}: first stopped", s.label), &stopped);
                out.row(cell, &format!("{}: first not filled", s.label), &unfilled);
                let target = bad_case(&set, day0, days);
                let k = factor(&own, target, day0, days);
                let control = dealt(&own, k);
                out.row(
                    base,
                    &format!("{}: control (a), x{k:.3}", s.label),
                    &control,
                );
                let usd = |v: &[Trade<'_>]| stats(&base.study.cases, v);
                let (all, ctl) = (usd(&set), usd(&control));
                let (m, st, un) = (usd(&mine), usd(&stopped), usd(&unfilled));
                let _ = writeln!(
                    verdict,
                    "{}\t{flight}\t{}\t{:.2}\t{:.2}\t{k:.4}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}",
                    r.name,
                    s.label,
                    all.usd,
                    ctl.usd,
                    100.0 * target / DEPOSIT,
                    100.0 * bad_case(&control, day0, days) / DEPOSIT,
                    m.usd,
                    m.trades,
                    st.usd,
                    st.trades,
                    un.usd,
                    un.trades
                );
            }
            text.push_str(&out.text);
        }
    }
    std::fs::write(a.out.join("lots.tsv"), lots).context("lots.tsv")?;
    for (name, t) in [("rows.tsv", &text), ("verdict.tsv", &verdict)] {
        std::fs::write(a.out.join(name), t).with_context(|| name)?;
        print!("== {name}\n{t}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::Run;

    #[test]
    fn a_fall_spans_two_blocks() {
        let mut a = Run::default();
        a.push(5.0);
        a.push(-2.0);
        let mut b = Run::default();
        b.push(-4.0);
        b.push(10.0);
        a.then(b);
        assert_eq!((a.sum, a.high, a.fall), (9.0, 9.0, 6.0));
    }
}
