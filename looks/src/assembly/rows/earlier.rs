//! H-623 (`kb/task/TK-1125/earlier-send.md`): version 4 with a third on one 500 $ deposit, one near-limit cell a bounce and delay,
//! beside the 2 % bounce at the same delay: the money, the sticks one by one, and how many sends a stick takes.
//! Owner: «поэкспериментируй с вот этими 2 процентами» · «меня интересует всегда просадка и риск ревард».

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::Path;

use anyhow::{ensure, Context, Result};

use alpha::wickentry::book::tsv;

use super::super::read::{Cell, Range};
use super::super::Args;
use super::versions::{daily, ones, reward, versions};
use super::{dealt, months, prepare, DRAWS};
use crate::bgrid::rows::band;
use crate::fastturn::money::stats;
use crate::riskset::money::{Trade, GRIDS};

/// The bounce every row is set beside, %.
const BASE: f64 = 2.0;
const DEPOSIT: f64 = 500.0;
const SIDES: [(i8, &str); 3] = [(0, "both"), (1, "long"), (-1, "short")];

/// `cell:flight:bounce` of `--variants`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Variant {
    pub cell: u32,
    pub flight: i64,
    pub bounce: f64,
}

impl Variant {
    pub fn parse(s: &str) -> Result<Self> {
        let mut f = s.split(':');
        let (Some(cell), Some(flight), Some(bounce), None) =
            (f.next(), f.next(), f.next(), f.next())
        else {
            anyhow::bail!("--variants {s}: cell:flight:bounce");
        };
        Ok(Self {
            cell: cell.parse().with_context(|| s.to_string())?,
            flight: flight.parse().with_context(|| s.to_string())?,
            bounce: bounce.parse().with_context(|| s.to_string())?,
        })
    }

    /// The bounce and the flight of `--variants` are what the cell of this number was run with: its keys `bb` and `bf` in
    /// `sn/p<grid>/cells.tsv` of the range's work directory, every grid.
    pub fn check(&self, work: &Path) -> Result<()> {
        for grid in GRIDS {
            self.check_cells(&work.join(format!("sn/p{grid}/cells.tsv")))?;
        }
        Ok(())
    }

    fn check_cells(&self, path: &Path) -> Result<()> {
        let (head, lines) = tsv::open(path)?;
        let at = tsv::places(&head, ["cell", "base"])?;
        for line in lines {
            let line = line?;
            let [cell, keys] = tsv::fields(&line, &at)?;
            if tsv::parse::<u32>(cell)? != self.cell {
                continue;
            }
            let key = |name: &str| -> Result<&str> {
                keys.split(';')
                    .find_map(|k| k.strip_prefix(name)?.strip_prefix('='))
                    .with_context(|| format!("cell {}: no key {name}", self.cell))
            };
            let bounce: f64 = tsv::parse(key("bb")?)?;
            let flight: i64 = tsv::parse(key("bf")?)?;
            ensure!(
                (bounce - self.bounce).abs() < 1e-9 && flight == self.flight,
                "--variants says cell {} is bounce {} % at {} ms, {} says bb={bounce} bf={flight}",
                self.cell,
                self.bounce,
                self.flight,
                path.display()
            );
            return Ok(());
        }
        anyhow::bail!("{}: no cell {}", path.display(), self.cell)
    }
}

/// A stick: grid, coin, side, the first 5 % print.
type Stick = (u32, String, i8, i64);

/// What a stick made in one variant.
#[derive(Clone, Copy, Debug)]
struct Made {
    usd: f64,
    p_in: f64,
    step: f64,
    flying: bool,
}

/// The sends of one stick's order.
#[derive(Clone, Copy, Debug, Default)]
struct Sent {
    sends: u32,
    refused: u32,
}

/// The variant of `v` that the rows of `v[i]` are set beside: the same range and delay, bounce `BASE`.
fn base_of(v: &[Variant], names: &[&str], i: usize) -> Result<usize> {
    let (me, name) = (v.get(i).context("variant")?, names.get(i).context("range")?);
    v.iter()
        .zip(names)
        .position(|(x, n)| n == name && x.flight == me.flight && x.bounce == BASE)
        .with_context(|| format!("{name}: no {BASE} % variant at {} ms", me.flight))
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Sum {
    sticks: u32,
    at_base: f64,
    here: f64,
}

/// The sticks of the variant beside the base's, class by class; `refused` = the sticks whose send the variant had refused.
fn classes(
    here: &HashMap<Stick, Made>,
    base: &HashMap<Stick, Made>,
    sent: &HashMap<Stick, Sent>,
) -> Vec<(&'static str, Sum)> {
    let mut out: BTreeMap<(u8, &'static str), Sum> = BTreeMap::new();
    let mut add = |class: (u8, &'static str), a: f64, b: f64| {
        let x = out.entry(class).or_default();
        (x.sticks, x.at_base, x.here) = (x.sticks + 1, x.at_base + a, x.here + b);
    };
    for (k, h) in here {
        let was = base.get(k);
        match was {
            None => add((0, "lot here only"), 0.0, h.usd),
            Some(b) => {
                // a long is better bought lower, a short sold higher
                let gain = f64::from(k.2) * (b.p_in - h.p_in);
                let class = if gain > 0.5 * h.step {
                    (2, "both, better price here")
                } else if gain < -0.5 * h.step {
                    (3, "both, worse price here")
                } else {
                    (1, "both, same price")
                };
                add(class, b.usd, h.usd);
                if h.usd < b.usd {
                    add((5, "both, less $ here"), b.usd, h.usd);
                }
            }
        }
        let flying = if h.flying {
            (6, "lots here flying at the arrival")
        } else {
            (7, "lots here not flying")
        };
        add(flying, was.map_or(0.0, |b| b.usd), h.usd);
    }
    for (k, b) in base {
        if !here.contains_key(k) {
            add((4, "lot at 2 % only"), b.usd, 0.0);
        }
    }
    for (k, s) in sent {
        if s.refused > 0 {
            add(
                (8, "sticks refused at least once here"),
                base.get(k).map_or(0.0, |x| x.usd),
                here.get(k).map_or(0.0, |x| x.usd),
            );
        }
    }
    out.into_iter().map(|((_, name), s)| (name, s)).collect()
}

/// The orders of the cell, a stick each, and the most sends of one grid inside 1 s (of the sends the engine keeps: the last 8
/// refused of an order and the one that stayed, so a lower bound).
fn orders(r: &Range, cell: u32) -> Result<(HashMap<Stick, Sent>, usize)> {
    let mut out = HashMap::new();
    let mut peak = 0;
    for grid in GRIDS {
        let path = r.work.join(format!("sn/p{grid}/blow-orders.tsv"));
        let (head, lines) = tsv::open(&path)?;
        let at = tsv::places(
            &head,
            [
                "cell",
                "coin",
                "sd",
                "t_blow_ms",
                "t_order_ms",
                "gone",
                "rejected",
                "dropped",
            ],
        )?;
        let mut times = Vec::new();
        for line in lines {
            let line = line?;
            let [c, coin, sd, t_blow, t_order, gone, rejected, dropped] = tsv::fields(&line, &at)?;
            if tsv::parse::<u32>(c)? != cell {
                continue;
            }
            let refused: u32 = tsv::parse(rejected)?;
            let t_order: i64 = tsv::parse(t_order)?;
            let stayed = gone != "not sent" && t_order > 0;
            let kept: Vec<i64> = dropped
                .split(';')
                .skip(1)
                .filter_map(|d| d.split(',').nth(2)?.parse().ok())
                .collect();
            times.extend(&kept);
            if stayed && !kept.contains(&t_order) {
                times.push(t_order);
            }
            let sends = refused + u32::from(stayed && !kept.contains(&t_order));
            if sends > 0 {
                let key = (grid, coin.to_string(), tsv::parse(sd)?, tsv::parse(t_blow)?);
                let x: &mut Sent = out.entry(key).or_default();
                (x.sends, x.refused) = (x.sends + sends, x.refused + refused);
            }
        }
        peak = peak.max(most_in_a_second(&mut times));
    }
    Ok((out, peak))
}

fn most_in_a_second(t: &mut [i64]) -> usize {
    t.sort_unstable();
    let (mut from, mut most) = (0, 0);
    for (to, &x) in t.iter().enumerate() {
        while t.get(from).is_some_and(|&a| x - a >= 1_000) {
            from += 1;
        }
        most = most.max(to + 1 - from);
    }
    most
}

fn sticks(a: &Args, r: &Range, cell: &Cell, v: &[Trade<'_>]) -> Result<HashMap<Stick, Made>> {
    let c = &cell.study.cases;
    let blow: HashMap<(u32, &str, i8, i64), i64> = c
        .lots
        .iter()
        .zip(&c.meta)
        .map(|(l, m)| ((l.grid, l.coin.as_str(), l.sd, l.t_in), m.t_blow))
        .collect();
    let flying: HashMap<(u32, &str, i8, i64), bool> = ones(a, cell, &r.work.join("store"), r.last)?
        .iter()
        .map(|x| {
            (
                (x.l.grid, x.l.coin.as_str(), x.l.sd, x.l.t_in),
                x.seen.flight,
            )
        })
        .collect();
    let mut out: HashMap<Stick, Made> = HashMap::new();
    for t in v {
        let l = t.l;
        let id = (l.grid, l.coin.as_str(), l.sd, l.t_in);
        let t_blow = *blow.get(&id).context("a trade without its lot")?;
        let key = (l.grid, l.coin.clone(), l.sd, t_blow);
        out.entry(key)
            .and_modify(|x| x.usd += t.pnl)
            .or_insert(Made {
                usd: t.pnl,
                p_in: l.p_in,
                step: l.step,
                flying: flying.get(&id).copied().unwrap_or(false),
            });
    }
    Ok(out)
}

/// The lots of one side; `sd` 0 = both.
fn side_of<'a>(v: &[Trade<'a>], sd: i8) -> Vec<Trade<'a>> {
    v.iter()
        .filter(|t| sd == 0 || t.l.sd == sd)
        .cloned()
        .collect()
}

pub fn write(a: &Args, v: &[Variant], ranges: &[Range]) -> Result<()> {
    ensure!(v.len() == ranges.len(), "one variant a range");
    let row = versions().get(4).copied().context("version 4, a third")?;
    let names: Vec<&str> = ranges.iter().map(|r| r.name.as_str()).collect();
    let mut dealt_of = Vec::with_capacity(v.len());
    let mut preps = Vec::with_capacity(v.len());
    for (x, r) in v.iter().zip(ranges) {
        let cell = r
            .cell(x.flight, true, false)
            .with_context(|| format!("{}: no cell {}", r.name, x.cell))?;
        preps.push((cell, prepare(cell, &row, false)));
    }
    for (_, prep) in &preps {
        dealt_of.push(dealt(prep, 1.0));
    }

    let mut rows = String::from(
        "range\tflight\tbounce\tside\tusd\tfall\tfall_pct\trisk_reward\twon\ttrades\tworst\tless_2pct\tlow\thigh\tby_month\n",
    );
    let mut stick = String::from("range\tflight\tbounce\tclass\tsticks\tusd_at_2\tusd_here\n");
    let mut sends = String::from(
        "range\tflight\tbounce\tsticks_sent\tsends\tsends_a_stick\trefused\tsticks_refused\tsticks_2_sends_or_more\tmost_one_stick\tmost_in_1s\n",
    );
    let mut made = Vec::with_capacity(v.len());
    for ((x, r), ((cell, _), trades)) in v.iter().zip(ranges).zip(preps.iter().zip(&dealt_of)) {
        made.push((sticks(a, r, cell, trades)?, orders(r, x.cell)?));
    }
    for (i, x) in v.iter().enumerate() {
        let base = base_of(v, &names, i)?;
        let (cell, _) = preps.get(i).context("cell")?;
        let trades = dealt_of.get(i).context("trades")?;
        let at_base = dealt_of.get(base).context("base trades")?;
        let head = format!(
            "{}\t{}\t{}",
            names.get(i).context("range")?,
            x.flight,
            x.bounce
        );
        for (sd, side) in SIDES {
            let part = side_of(trades, sd);
            let s = stats(&cell.study.cases, &part);
            let mut days: BTreeMap<i64, f64> = BTreeMap::new();
            daily(&part, 1.0, &mut days);
            daily(&side_of(at_base, sd), -1.0, &mut days);
            let d: Vec<f64> = days.into_values().collect();
            let (lo, hi) = band(&d, DRAWS);
            let _ = writeln!(
                rows,
                "{head}\t{side}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.1}\t{:.2}\t{:.2}\t{:.2}\t{lo:.2}\t{hi:.2}\t{}",
                s.usd,
                s.fall,
                100.0 * s.fall / DEPOSIT,
                reward(&part.iter().collect::<Vec<_>>()),
                s.won,
                s.trades,
                s.worst,
                d.iter().sum::<f64>() + 0.0,
                months(cell, &part),
            );
        }
        let (here, (sent, peak)) = made.get(i).context("sticks")?;
        let (was, _) = made.get(base).context("base sticks")?;
        for (class, s) in classes(here, was, sent) {
            let _ = writeln!(
                stick,
                "{head}\t{class}\t{:.2}\t{:.2}\t{:.2}",
                f64::from(s.sticks) / 4.0,
                s.at_base / 4.0 + 0.0,
                s.here / 4.0 + 0.0
            );
        }
        let total = |f: &dyn Fn(&Sent) -> u32| f64::from(sent.values().map(f).sum::<u32>()) / 4.0;
        let count = |f: &dyn Fn(&Sent) -> bool| total(&|s| u32::from(f(s)));
        let (n, all) = (count(&|_| true), total(&|s| s.sends));
        let _ = writeln!(
            sends,
            "{head}\t{n:.2}\t{all:.2}\t{:.3}\t{:.2}\t{:.2}\t{:.2}\t{}\t{peak}",
            all / n,
            total(&|s| s.refused),
            count(&|s| s.refused > 0),
            count(&|s| s.sends > 1),
            sent.values().map(|s| s.sends).max().unwrap_or(0),
        );
    }
    std::fs::create_dir_all(&a.out)?;
    std::fs::write(a.out.join("rows.tsv"), rows)?;
    std::fs::write(a.out.join("stick.tsv"), stick)?;
    std::fs::write(a.out.join("sends.tsv"), sends)?;
    Ok(())
}

#[cfg(test)]
mod tests;
