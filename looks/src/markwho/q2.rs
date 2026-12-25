//! Question 2: do stops by the mark stand at round prices. The word, every row of the page without a word, the attack, the gate.

use super::grid::{self, Item, Read, What, DEALS};
use super::list::{Kind, KINDS};
use super::rows::{self, Data, Row};
use super::Args;
use crate::markevent::{date, f};
use alpha::wickwalk::num::{f64_from_usize, i64_from_f64, usize_from_f64};
use anyhow::{Context, Result};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;

/// 1 November and 1 December 2026, days since 1970.
const NOVEMBER: i64 = 20_758;
const DECEMBER: i64 = 20_788;
const FALSE_GRIDS: usize = 200;

#[derive(Clone, Copy, PartialEq)]
enum Grid {
    Step,
    Half,
    /// the last hour's high for a row up, its low for a row down
    Hour,
    /// the same of the UTC day so far
    Utc,
}

/// The rows of the question: whole tape, a way, a step wider than the way.
fn usable(r: &Row) -> Option<(i64, i64)> {
    if r.has(rows::CLOSING) || !r.has(rows::TAPE) {
        return None;
    }
    let end = r.end()?;
    let way = (end - r.p0).abs();
    (way < rows::step(r.p1)).then_some((end, way))
}

fn item(r: &Row, grid: Grid) -> Option<Item> {
    if r.has(rows::CLOSING) || !r.has(rows::TAPE) {
        return None;
    }
    let end = r.end()?;
    let way = (end - r.p0).abs();
    let step = rows::step(r.p1) / if grid == Grid::Half { 2 } else { 1 };
    if way >= step {
        return None;
    }
    let level = |v: [i64; 2]| if r.up() { v[0] } else { v[1] };
    let what = match grid {
        Grid::Step | Grid::Half => What::Grid(step),
        Grid::Hour | Grid::Utc => {
            let v = if grid == Grid::Hour { r.hour } else { r.utc };
            if level(v) == 0 || r.hour[0] == 0 {
                return None;
            }
            What::Level {
                level: level(v),
                range: r.hour[0] - r.hour[1],
            }
        }
    };
    let fifth = usize_from_f64(f(way) / f(step) * 5.0).min(4);
    let cluster = (u64::from(r.coin) << 32) | r.day.unsigned_abs();
    Some(Item {
        group: u32::try_from(r.size() * 5 + fifth).unwrap_or(0),
        cluster,
        coin: u64::from(r.coin),
        up: r.up(),
        end,
        way,
        what,
        y: [rows::y(r.w, r.wb, r.u()), rows::y(r.w2, r.wb, r.u())],
    })
}

/// One row of the table: the rows taken, the statistic and its zero.
struct Line {
    name: String,
    n: usize,
    crossed: usize,
    crossed_days: usize,
    coins: usize,
    /// mean y, $ in the window and before, of crossed and of not crossed rows
    side: [[f64; 3]; 2],
    read: [Read; 2],
}

struct Set {
    rows: Vec<Row>,
    items: Vec<Item>,
    groups: usize,
}

impl Set {
    fn new(data: &Data, grid: Grid, keep: impl Fn(&Row) -> bool) -> Set {
        let (rows, items) = data
            .rows
            .iter()
            .filter(|r| keep(r))
            .filter_map(|r| Some((*r, item(r, grid)?)))
            .unzip();
        Set {
            rows,
            items,
            groups: 25,
        }
    }

    /// The other side's $ in place of the forced side's (no later window of it is kept: 0).
    fn other(mut self) -> Set {
        for (i, r) in self.items.iter_mut().zip(&self.rows) {
            i.y = [rows::y(r.wo, r.wob, r.u()), 0.0];
        }
        self
    }

    /// The forced side's y less the other side's (no later window: 0).
    fn less_other(mut self) -> Set {
        for (i, r) in self.items.iter_mut().zip(&self.rows) {
            i.y = [i.y[0] - rows::y(r.wo, r.wob, r.u()), 0.0];
        }
        self
    }

    /// A price exactly at the end of the way is not counted: the end stands one unit nearer to the row before.
    fn strict(mut self) -> Set {
        for i in &mut self.items {
            i.end -= if i.up { 1 } else { -1 };
            i.way -= 1;
        }
        self
    }

    /// Only the rows whose last price stands beyond the level the whole second: the new high or low is there for crossed and not crossed.
    fn beyond(self) -> Set {
        let (rows, items) = self
            .rows
            .into_iter()
            .zip(self.items)
            .filter(|(r, i)| match i.what {
                What::Level { level, .. } => {
                    if r.up() {
                        r.last >= level
                    } else {
                        r.last <= level
                    }
                }
                What::Grid(_) => true,
            })
            .unzip();
        Set {
            rows,
            items,
            groups: self.groups,
        }
    }

    /// Groups of one coin-day and one size of the row instead of the bins.
    fn within(mut self) -> Set {
        let mut ids: HashMap<(u64, usize), u32> = HashMap::new();
        for (i, r) in self.items.iter_mut().zip(&self.rows) {
            let next = u32::try_from(ids.len()).unwrap_or(u32::MAX);
            i.group = *ids.entry((i.cluster, r.size())).or_insert(next);
        }
        self.groups = ids.len();
        self
    }

    fn read(&self, name: &str, threads: usize) -> Result<Line> {
        let real = grid::statistic(&self.items, self.groups, |_| None);
        let one = grid::deals(&self.items, self.groups, false, threads)?;
        let coin = grid::deals(&self.items, self.groups, true, threads)?;
        let mut side = [[0.0; 3]; 2];
        let mut n = [0usize; 2];
        let (mut days, mut coins) = (HashSet::new(), HashSet::new());
        for (i, r) in self.items.iter().zip(&self.rows) {
            let k = usize::from(i.crossed(None));
            n[k] += 1;
            side[k][0] += i.y[0];
            side[k][1] += r.w;
            side[k][2] += r.wb;
            coins.insert(r.coin);
            if k == 1 {
                days.insert(i.cluster);
            }
        }
        for (s, n) in side.iter_mut().zip(n) {
            *s = s.map(|x| x / f64_from_usize(n));
        }
        Ok(Line {
            name: name.to_string(),
            n: self.items.len(),
            crossed: n[1],
            crossed_days: days.len(),
            coins: coins.len(),
            side,
            read: [0, 1].map(|w| grid::read(real[w], &one[w], &coin[w])),
        })
    }
}

fn head() -> String {
    "rows\tn\tcrossed\tcrossed_coin_days\tcoins\ty_crossed\ty_not\traw\tsize\tlo\thi\tdeals_under\tzero\tlate_raw\tlate_size\tlate_lo\tlate_hi\tlate_deals_under\tusd_crossed\tbefore_crossed\tusd_not\tbefore_not\n".to_string()
}

fn text(l: &Line) -> String {
    let [a, b] = l.read;
    let [no, yes] = l.side;
    format!(
        "{}\t{}\t{}\t{}\t{}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{}\t{}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{}\t{:.0}\t{:.0}\t{:.0}\t{:.0}\n",
        l.name, l.n, l.crossed, l.crossed_days, l.coins, yes[0], no[0], a.raw, a.size, a.lo, a.hi, a.under,
        if a.by_coin { "a coin" } else { "a coin-day" },
        b.raw, b.size, b.lo, b.hi, b.under, yes[1], yes[2], no[1], no[2],
    )
}

fn alone(r: &Row) -> bool {
    r.kind == Kind::None.id() && r.has(rows::LISTED)
}

/// The coin and the day with the most crossed rows.
fn largest(set: &Set) -> (u32, i64) {
    let (mut c, mut d) = (BTreeMap::new(), BTreeMap::new());
    for (i, r) in set.items.iter().zip(&set.rows) {
        if i.crossed(None) {
            *c.entry(r.coin).or_insert(0usize) += 1;
            *d.entry(r.day).or_insert(0usize) += 1;
        }
    }
    let top = |m: &BTreeMap<i64, usize>| m.iter().max_by_key(|x| *x.1).map_or(0, |x| *x.0);
    let c: BTreeMap<i64, usize> = c.into_iter().map(|(k, v)| (i64::from(k), v)).collect();
    (u32::try_from(top(&c)).unwrap_or(0), top(&d))
}

/// The false «yes» of the zero: a false grid is dealt and read by the same deals, `FALSE_GRIDS` times.
fn false_rate(set: &Set, threads: usize) -> Result<String> {
    let one = grid::deals(&set.items, set.groups, false, threads)?;
    let coin = grid::deals(&set.items, set.groups, true, threads)?;
    let mut out = String::from("the false grid dealt\tgrids\tyes\tthe other way\tright\n");
    for (name, key) in [("a coin-day", 0), ("a coin", 1), ("one shift for all", 2)] {
        let got = crate::markwho::parallel(FALSE_GRIDS, threads, |k| {
            let k = u64::try_from(k).unwrap_or(0);
            let real = grid::statistic(&set.items, set.groups, |i| {
                Some(super::hash(&[
                    7 + key,
                    k,
                    [i.cluster, i.coin, 0][usize::from(key == 1) + 2 * usize::from(key == 2)],
                ]))
            });
            grid::read(real[0], &one[0], &coin[0]).under
        })?;
        let yes = got.iter().filter(|&&u| u * 1000 > 975 * DEALS).count();
        let no = got.iter().filter(|&&u| u * 1000 < 25 * DEALS).count();
        let _ = writeln!(
            out,
            "{name}\t{FALSE_GRIDS}\t{:.3}\t{:.3}\t0.025",
            f64_from_usize(yes) / f64_from_usize(FALSE_GRIDS),
            f64_from_usize(no) / f64_from_usize(FALSE_GRIDS)
        );
    }
    Ok(out)
}

pub fn run(a: &Args, data: &Data) -> Result<()> {
    let write = |name: &str, body: &str| {
        std::fs::write(a.out.join(name), body).with_context(|| name.to_string())
    };
    write("gate.tsv", &gate(data))?;
    write("q2-outs.tsv", &outs(data))?;
    let t = a.threads;
    let main = Set::new(data, Grid::Step, |_| true);
    let (coin, day) = largest(&main);
    let mut table = head();
    let main_line = main.read("0.3 % and more, all", t)?;
    table += &text(&main_line);
    write("q2-false.tsv", &false_rate(&main, t)?)?;
    let none = Set::new(data, Grid::Step, alone).read("the kind none alone (to 10 December)", t)?;
    table += &text(&none);
    let step =
        |name: &str, keep: &dyn Fn(&Row) -> bool| Set::new(data, Grid::Step, keep).read(name, t);
    for line in [
        step("rows of 1 % and more", &|r| r.size() > 0)?,
        step("up", &|r| r.up())?,
        step("down", &|r| !r.up())?,
        step("October", &|r| r.day < NOVEMBER)?,
        step("November", &|r| (NOVEMBER..DECEMBER).contains(&r.day))?,
        step("1 - 18 December", &|r| r.day >= DECEMBER)?,
        Set::new(data, Grid::Half, |_| true).read("half the step", t)?,
        Set::new(data, Grid::Hour, |_| true).read("level: the last hour's high / low", t)?,
        Set::new(data, Grid::Utc, |_| true).read("level: the UTC day's high / low", t)?,
        step(
            &format!(
                "without the coin with most crossed rows, {}",
                data.name(coin)
            ),
            &|r| r.coin != coin,
        )?,
        step(
            &format!("without the day with most crossed rows, {}", date(day)),
            &|r| r.day != day,
        )?,
        Set::new(data, Grid::Step, |_| true)
            .within()
            .read("same size, same coin-day", t)?,
    ] {
        table += &text(&line);
    }
    write("q2.tsv", &table)?;
    write("q2-attack.tsv", &attack(data, t)?)?;
    let [m, late] = main_line.read;
    let word = grid::word(&m, &late, none.read[0].size);
    let of_use = if m.lo > grid::USE { "yes" } else { "no" };
    write(
        "q2-word.txt",
        &format!(
            "{word}\nsize {:+.4} [{:+.4}; {:+.4}], {} of {DEALS} deals under; later window {:+.4}; none alone {:+.4}; of use for the size: {of_use}\n",
            m.size, m.lo, m.hi, m.under, late.size, none.read[0].size
        ),
    )?;
    write("q2-hand.tsv", &hand(data, &main))?;
    Ok(())
}

/// What could make the word or the levels without the mark's stops.
fn attack(data: &Data, t: usize) -> Result<String> {
    let all = |_: &Row| true;
    let big = |r: &Row| r.size() > 0;
    let step = |keep: &dyn Fn(&Row) -> bool| Set::new(data, Grid::Step, keep);
    let hour = |keep: &dyn Fn(&Row) -> bool| Set::new(data, Grid::Hour, keep);
    let utc = |keep: &dyn Fn(&Row) -> bool| Set::new(data, Grid::Utc, keep);
    let mut table = head();
    for (name, set) in [
        ("round: the other side's $", step(&all).other()),
        (
            "round: the other side's $, rows of 1 % and more",
            step(&big).other(),
        ),
        (
            "round: the kind none alone, the other side's $",
            step(&alone).other(),
        ),
        ("round: forced less other side", step(&all).less_other()),
        (
            "round: forced less other side, rows of 1 % and more",
            step(&big).less_other(),
        ),
        (
            "round: forced less other side, none alone",
            step(&alone).less_other(),
        ),
        (
            "hour level: forced less other side",
            hour(&all).less_other(),
        ),
        ("UTC level: forced less other side", utc(&all).less_other()),
        (
            "hour level: forced less other side, last price beyond it",
            hour(&all).beyond().less_other(),
        ),
        (
            "round: a price exactly at the end of the way not counted",
            step(&all).strict(),
        ),
        ("round: the same, none alone", step(&alone).strict()),
        ("hour level: none alone", hour(&alone)),
        ("UTC level: none alone", utc(&alone)),
        ("hour level: rows of 1 % and more", hour(&big)),
        ("hour level: the other side's $", hour(&all).other()),
        ("UTC level: the other side's $", utc(&all).other()),
        (
            "hour level: last price beyond it in every row",
            hour(&all).beyond(),
        ),
        (
            "UTC level: last price beyond it in every row",
            utc(&all).beyond(),
        ),
        (
            "hour level: last price beyond it, none alone",
            hour(&alone).beyond(),
        ),
        (
            "UTC level: last price beyond it, none alone",
            utc(&alone).beyond(),
        ),
        ("hour level: same size, same coin-day", hour(&all).within()),
        ("UTC level: same size, same coin-day", utc(&all).within()),
    ] {
        table += &text(&set.read(name, t)?);
    }
    Ok(table)
}

/// Three rows drawn by their hash, everything a hand check needs.
fn hand(data: &Data, set: &Set) -> String {
    let mut picks: Vec<(u64, usize)> = set
        .rows
        .iter()
        .enumerate()
        .map(|(k, r)| (super::hash(&[11, u64::from(r.coin), r.t.unsigned_abs()]), k))
        .collect();
    picks.sort_unstable();
    // one crossed, one not crossed and one more of the rows of 1 % and more, in the order of the draw
    let mut got: Vec<usize> = Vec::new();
    for want in [
        &(|k: usize| set.items[k].crossed(None)) as &dyn Fn(usize) -> bool,
        &|k| !set.items[k].crossed(None),
        &|k| set.rows[k].size() > 0 && set.items[k].crossed(None),
    ] {
        if let Some(&(_, k)) = picks.iter().find(|p| want(p.1) && !got.contains(&p.1)) {
            got.push(k);
        }
    }
    let mut out = String::from(
        "coin\tstamp\tmoved\tp0_e8\tp1_e8\tlast_e8\tend_e8\tway_e8\tstep_e8\tcrossed\tw\twb\tw2\tm60\ty\n",
    );
    for k in got {
        let (r, i) = (&set.rows[k], &set.items[k]);
        let _ = writeln!(
            out,
            "{}\t{}\t{:.6}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.6}",
            data.name(r.coin),
            r.t,
            r.moved,
            r.p0,
            r.p1,
            r.last,
            i.end,
            i.way,
            rows::step(r.p1),
            u8::from(i.crossed(None)),
            r.w,
            r.wb,
            r.w2,
            r.m60,
            i.y[0],
        );
    }
    out
}

/// The counts beside the critic's (`mark-who-critic/who1.txt`, `who2.txt`).
fn gate(data: &Data) -> String {
    let listed: Vec<&Row> = data.rows.iter().filter(|r| r.has(rows::LISTED)).collect();
    let big: Vec<&&Row> = listed.iter().filter(|r| r.size() > 0).collect();
    let open: Vec<&&&Row> = big.iter().filter(|r| !r.has(rows::CLOSING)).collect();
    let mut out =
        String::from("count\tmine\tmine without the half hour before a delisting\tcritic\tmine on his coins (and kinds)\n");
    let mut line = |name: &str, all: usize, cut: usize, critic: &str, his: usize| {
        let _ = writeln!(out, "{name}\t{all}\t{cut}\t{critic}\t{his}");
    };
    let stored = |v: &mut dyn Iterator<Item = &Row>| v.filter(|r| r.has(rows::STORE)).count();
    line(
        "rows of 1 % and more to 10 December 20:00",
        big.len(),
        open.len(),
        "46819",
        stored(&mut big.iter().map(|r| **r)),
    );
    for (kind, critic) in KINDS
        .iter()
        .zip(["20891", "13430", "6633", "1157", "337", "123", "4207", "41"])
    {
        let n = big.iter().filter(|r| r.kind == kind.id()).count();
        let m = open.iter().filter(|r| r.kind == kind.id()).count();
        let h = stored(&mut big.iter().map(|r| **r).filter(|r| r.kind == kind.id()));
        line(&format!("of them: {}", kind.name()), n, m, critic, h);
    }
    // his days: coin-days with a row of 1 % and a tape, traded $ in the minute before; mine take the kinds none / one / more
    let days: Vec<&&Row> = listed
        .iter()
        .filter(|r| r.has(rows::BIG_DAY) && r.has(rows::TAPE) && r.m60 > 0.0)
        .collect();
    let crossed = |r: &Row| {
        r.end()
            .is_some_and(|e| rows::on_grid(r.up(), e, (e - r.p0).abs(), rows::step(r.p1), 0))
    };
    let cut = |f: &dyn Fn(&Row) -> bool| {
        (
            days.iter().filter(|r| r.kind < 3 && f(r)).count(),
            days.iter()
                .filter(|r| r.kind < 3 && !r.has(rows::CLOSING) && f(r))
                .count(),
            days.iter()
                .filter(|r| r.has(rows::STORE) && r.has(rows::HIS) && f(r))
                .count(),
        )
    };
    for (name, critic, f) in [
        (
            "0.3 % and more on his days, kinds none / one / more",
            "694679",
            &(|_: &Row| true) as &dyn Fn(&Row) -> bool,
        ),
        (
            "of them crossed (a step finer than the way crosses)",
            "88683",
            &|r| crossed(r),
        ),
        ("of them no way", "131616", &|r| r.end().is_none()),
        ("of them a step finer than the way", "4171", &|r| {
            r.end()
                .is_some_and(|e| (e - r.p0).abs() >= rows::step(r.p1))
        }),
    ] {
        let (all, open, his) = cut(f);
        line(name, all, open, critic, his);
    }
    let floats = |r: &Row| {
        r.end().is_some_and(|e| {
            let price = |x: i64| f(x) / 1e8;
            let step = 10f64.powf(price(r.p1).log10().floor() - 1.0);
            i64_from_f64((price(e) / step).floor()) != i64_from_f64((price(r.p0) / step).floor())
        })
    };
    let (all, open, his) = cut(&floats);
    line(
        "the same crossed, by the critic's floating-point arithmetic",
        all,
        open,
        "88683",
        his,
    );
    let sum = |v: &[&&Row], g: fn(&Row) -> u32| {
        v.iter()
            .map(|r| usize_from_f64(f64::from(g(r))))
            .sum::<usize>()
    };
    let tape: Vec<&&Row> = big.iter().filter(|r| r.has(rows::TAPE)).copied().collect();
    let his: Vec<&&Row> = tape
        .iter()
        .filter(|r| r.has(rows::STORE))
        .copied()
        .collect();
    line(
        "shown orders of the forced side in seconds of rows of 1 % with a tape",
        sum(&tape, |r| r.shown),
        0,
        "22126",
        sum(&his, |r| r.shown),
    );
    line(
        "of them with a print of their side in [T - 100; T + 5] ms",
        sum(&tape, |r| r.found),
        0,
        "99 of 100",
        sum(&his, |r| r.found),
    );
    out
}

/// Where the rows of question 2 go.
fn outs(data: &Data) -> String {
    let mut n = [0usize; 7];
    for r in &data.rows {
        let k = match () {
            () if r.has(rows::CLOSING) => 0,
            () if !r.has(rows::TAPE) => 1,
            () if r.last == 0 => 2,
            () if r.end().is_none() => 3,
            () if usable(r).is_none() => 4,
            () => 5,
        };
        n[k] += 1;
        n[6] += 1;
    }
    let mut out = String::from("rows of 0.3 % and more, 1 October - 18 December\tn\n");
    for (name, n) in [
        (
            "after a silence of the mark (not among the rows below)",
            data.outs.silence,
        ),
        (
            "the mark 15 % off the index (not among the rows below)",
            data.outs.far,
        ),
        ("all", n[6]),
        ("out: the last half hour before a delisting", n[0]),
        ("out: no tape that day", n[1]),
        ("out: no print before the stamp", n[2]),
        (
            "out: no way (the last price or the row not beyond the row before)",
            n[3],
        ),
        ("out: the step finer than the way", n[4]),
        ("used", n[5]),
        ("coin-days read", data.outs.coin_days),
        ("coin-days with rows and no tape", data.outs.no_tape),
    ] {
        let _ = writeln!(out, "{name}\t{n}");
    }
    out
}
