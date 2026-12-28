//! TK-1125, the size plan (`kb/task/TK-1125/size-plan.md`): every plan of the page over the lots of `alpha-look assembly --site 4
//! --size`, one process, the lots read once. usage: sizeplan <dir 4 ms> <dir 8 ms> <out dir> [threads]

use std::collections::HashMap;
use std::fmt::Write as _;
use std::process::ExitCode;

use sitecount::count::{count, deal_ruled, Body, How, Lot, Money, Piece, Rule};
use sitecount::feed;
use sitecount::{MAKER, TAKER};

const GRIDS: [u32; 4] = [0, 250, 500, 750];
const DAY_MS: i64 = 86_400_000;
const GMT4: i64 = 4 * 3_600_000;
const START: f64 = 500.0;
/// The borders of the engine's size rule, $ (long, short).
const BORDER: (f64, f64) = (35_425.0, 50_067.0);
/// Days drawn again: blocks of 3 days, draws a grid.
const BLOCK: i64 = 3;
const DRAWS: u64 = 100;
/// The bad case a chosen plan stays under, %.
const LIMIT: f64 = 13.0;

/// A range: its name, the study days (GMT+4, since 1970) and the first ms past it.
#[derive(Clone, Copy)]
struct Range {
    name: &'static str,
    from: i64,
    to: i64,
    before: i64,
}

/// 19 December 00:00 UTC.
const LATE_MS: i64 = 1_797_638_400_000;
const FJ: Range = Range {
    name: "Feb-Jul",
    from: 20_485,
    to: 20_666,
    before: i64::MAX,
};
const OD: Range = Range {
    name: "Oct-18Dec",
    from: 20_727,
    to: 20_806,
    before: LATE_MS,
};
const AS: Range = Range {
    name: "Aug-Sep",
    from: 20_666,
    to: 20_727,
    before: i64::MAX,
};
const LATE: Range = Range {
    name: "19-25Dec",
    from: 20_806,
    to: 20_813,
    before: i64::MAX,
};
const O25: Range = Range {
    name: "Oct-25Dec",
    from: 20_727,
    to: 20_813,
    before: i64::MAX,
};

/// What was known of one lot's stick at the send.
struct Stick {
    ahead: i64,
    behind: Option<f64>,
    scale: f64,
    sizes: bool,
    vol24: Option<f64>,
    unreturned: bool,
}

/// One grid's lots and their sticks.
struct Grid {
    lots: Vec<Lot>,
    sticks: Vec<Stick>,
}

type Data = Vec<Grid>;

fn load(dir: &str) -> Result<Data, String> {
    let read = |p: String| std::fs::read_to_string(&p).map_err(|e| format!("{p}: {e}"));
    GRIDS
        .iter()
        .map(|g| {
            let book = feed::read(&read(format!("{dir}/feed-{g}.tsv"))?)?;
            let side = read(format!("{dir}/stick-{g}.tsv"))?;
            let mut sticks = Vec::with_capacity(book.lots.len());
            for (line, l) in side.lines().skip(1).zip(&book.lots) {
                let f: Vec<&str> = line.split('\t').collect();
                let [coin, t_in, t_send, behind, scale, sizes, vol24, unreturned] = f.as_slice()
                else {
                    return Err(format!("a stick of {} words", f.len()));
                };
                let num = |s: &str| s.parse::<f64>().map_err(|_| format!("not a number: {s}"));
                let ms = |s: &str| s.parse::<i64>().map_err(|_| format!("not a time: {s}"));
                let maybe = |s: &str| (!s.is_empty()).then(|| num(s)).transpose();
                let name = usize::try_from(l.coin).ok().and_then(|i| book.coins.get(i));
                if name.map(String::as_str) != Some(*coin) || ms(t_in)? != l.t_in {
                    return Err(format!("grid {g}: {coin} {t_in} is not the feed's lot"));
                }
                sticks.push(Stick {
                    ahead: l.t_in - ms(t_send)?,
                    behind: maybe(behind)?,
                    scale: num(scale)?,
                    sizes: *sizes == "1",
                    vol24: maybe(vol24)?,
                    unreturned: *unreturned == "1",
                });
            }
            if sticks.len() != book.lots.len() {
                return Err(format!(
                    "grid {g}: {} sticks, {} lots",
                    sticks.len(),
                    book.lots.len()
                ));
            }
            Ok(Grid {
                lots: book.lots,
                sticks,
            })
        })
        .collect()
}

#[derive(Clone, Copy, PartialEq)]
enum Thin {
    /// the engine's border whatever the order is
    Today,
    /// the border grows with the order
    Grown,
}

#[derive(Clone, Copy, PartialEq)]
enum Ceil {
    None,
    Each(f64),
    Book(f64),
    Day(f64),
}

#[derive(Clone, Copy, PartialEq)]
enum Growth {
    Fixed(f64),
    ToThen(f64),
    Own(f64),
    Share(f64),
}

#[derive(Clone, Copy, PartialEq)]
struct Plan {
    thin: Thin,
    ceil: Ceil,
    growth: Growth,
    lev: f64,
    /// H-625, H-626
    unreturned: bool,
    crowd: bool,
}

const BASE: Plan = Plan {
    thin: Thin::Grown,
    ceil: Ceil::None,
    growth: Growth::Fixed(START),
    lev: 1.0,
    unreturned: false,
    crowd: false,
};

impl Plan {
    fn how(&self) -> How {
        let (money, start) = match self.growth {
            Growth::Fixed(w) => (Money::Fixed, w),
            Growth::ToThen(_) => (Money::Full { reinvest: 1.0 }, START),
            Growth::Own(cap) => (Money::Partial { cap }, START),
            Growth::Share(r) => (Money::Full { reinvest: r }, START),
        };
        How {
            period: 0,
            lev: self.lev,
            money,
            start,
            half: 1.0 / 3.0,
            market: Some(0.10),
        }
    }

    fn names(&self) -> String {
        let thin = match self.thin {
            Thin::Today => "today",
            Thin::Grown => "grown",
        };
        let ceil = match self.ceil {
            Ceil::None => "none".to_string(),
            Ceil::Each(k) => format!("order <= {k} $"),
            Ceil::Book(c) => format!("order <= {} % of the book", c * 100.0),
            Ceil::Day(v) => format!("order <= {} millionths of 24 h", v * 1e6),
        };
        let growth = match self.growth {
            Growth::Fixed(w) => format!("fixed {w} $"),
            Growth::ToThen(w) => format!("full to {w} $, then fixed"),
            Growth::Own(c) => format!("full, own money <= {c} $ a position"),
            Growth::Share(r) => format!("reinvest {:.0} %", r * 100.0),
        };
        let halves = match (self.unreturned, self.crowd) {
            (false, false) => "",
            (true, false) => " + H-625",
            (false, true) => " + H-626",
            (true, true) => " + H-625 + H-626",
        };
        format!("{thin}\t{ceil}\t{growth}{halves}\t{}", self.lev)
    }
}

/// One counting's rule: the plan, what stood open, what was taken.
struct Run<'a> {
    plan: Plan,
    grid: &'a Grid,
    /// of the lot in hand: fill time, order / the order at 500 $ 1x
    t_in: i64,
    k: f64,
    /// (coin, filled, last piece)
    open: Vec<(u32, i64, i64)>,
    /// (ms, $, long) of every piece
    path: Vec<(i64, f64, bool)>,
    /// (long, $) of every lot
    lots: Vec<(bool, f64)>,
    refused: [usize; 2],
}

impl<'a> Run<'a> {
    fn new(plan: Plan, grid: &'a Grid) -> Self {
        Run {
            plan,
            grid,
            t_in: 0,
            k: 1.0,
            open: Vec::new(),
            path: Vec::new(),
            lots: Vec::new(),
            refused: [0; 2],
        }
    }

    fn long(&self, at: usize) -> bool {
        self.grid.lots.get(at).is_some_and(|l| l.sd > 0)
    }

    /// Do two or more other coins have a lot open at `send`?
    fn crowded(&self, coin: u32, send: i64) -> bool {
        let mut first = None;
        for &(c, from, to) in &self.open {
            if c != coin && from <= send && send < to {
                if first.is_some_and(|f| f != c) {
                    return true;
                }
                first = Some(c);
            }
        }
        false
    }
}

impl Rule for Run<'_> {
    fn deposit(&mut self, d: f64) -> f64 {
        match self.plan.growth {
            Growth::ToThen(w) => d.min(w),
            _ => d,
        }
    }

    fn order(&mut self, at: usize, t_in: i64, want: f64) -> f64 {
        let (Some(l), Some(s)) = (self.grid.lots.get(at), self.grid.sticks.get(at)) else {
            return want;
        };
        let want = match self.plan.ceil {
            Ceil::None => want,
            Ceil::Each(k) => want.min(k),
            Ceil::Book(c) => s.behind.map_or(want, |b| want.min(c * b)),
            Ceil::Day(v) => s.vol24.map_or(want, |d| want.min(v * d)),
        };
        let stop = (l.stop_px / l.p_in - 1.0).abs();
        let at_start = (START * 0.01 / (stop + MAKER + TAKER)).min(START);
        (self.t_in, self.k) = (t_in, want / at_start);
        want
    }

    fn size(&mut self, at: usize, _b: &Body, got: f64) -> f64 {
        let (Some(l), Some(s)) = (self.grid.lots.get(at), self.grid.sticks.get(at)) else {
            return got;
        };
        let mut part = match (self.plan.thin, s.behind) {
            _ if !s.sizes => 1.0,
            (Thin::Today, _) => s.scale,
            (Thin::Grown, None) => 1.0,
            (Thin::Grown, Some(b)) => {
                let border = if l.sd > 0 { BORDER.0 } else { BORDER.1 };
                (b / (border * self.k.max(1e-12))).min(1.0)
            }
        };
        if self.plan.unreturned && s.unreturned {
            part *= 0.5;
        }
        if self.plan.crowd {
            let send = self.t_in - s.ahead;
            self.open.retain(|x| x.2 > send - 60_000);
            if self.crowded(l.coin, send) {
                part *= 0.5;
            }
        }
        got * part
    }

    fn others(&mut self, _at: usize, b: &Body) -> f64 {
        b.others * self.k
    }

    fn took(&mut self, at: usize, mine: &[Piece]) {
        let long = self.long(at);
        if let Some(l) = self.grid.lots.get(at) {
            let end = mine.iter().map(|p| p.0).max().unwrap_or(self.t_in);
            self.open.push((l.coin, self.t_in, end));
        }
        self.path.extend(mine.iter().map(|p| (p.0, p.2, long)));
        self.lots.push((long, mine.iter().map(|p| p.2).sum()));
    }

    fn turned_away(&mut self, at: usize) {
        let long = self.long(at);
        if let Some(n) = self.refused.get_mut(usize::from(!long)) {
            *n += 1;
        }
    }
}

/// The sides of a table: all, long, short.
const SIDES: [&str; 3] = ["all", "long", "short"];

fn on(side: usize, long: bool) -> bool {
    side == 0 || (side == 1) == long
}

/// The largest fall of a side's closed $, % of the account's peak (`start` + the side's closed $ at it).
fn fall(path: &[(i64, f64, bool)], side: usize, start: f64) -> f64 {
    let (mut cum, mut top, mut out) = (0.0_f64, 0.0_f64, 0.0_f64);
    for &(_, pnl, long) in path {
        if on(side, long) {
            cum += pnl;
            top = top.max(cum);
            out = out.max((top - cum) / (start + top) * 100.0);
        }
    }
    out
}

/// A side's numbers: the means of the four grids, the bad case of all draws.
#[derive(Clone, Copy, Default)]
struct Side {
    fall: f64,
    bad: f64,
    rr: f64,
    usd: f64,
    trades: f64,
    won: f64,
    refused: f64,
    largest: f64,
}

#[derive(Clone, Copy, Default)]
struct Out {
    side: [Side; 3],
    dead: u32,
    start: f64,
}

impl Out {
    fn pct(&self, s: usize) -> f64 {
        self.side.get(s).map_or(0.0, |x| x.usd / self.start * 100.0)
    }

    /// Income % over the bad case %.
    fn ratio(&self, s: usize) -> f64 {
        let bad = self.side.get(s).map_or(0.0, |x| x.bad);
        if bad > 0.0 {
            self.pct(s) / bad
        } else {
            0.0
        }
    }

    fn all(&self) -> Side {
        let [all, _, _] = self.side;
        all
    }
}

/// The lots of one grid inside a range, in their order, with the study day of each.
fn inside(grid: &Grid, r: Range) -> Vec<(usize, i64)> {
    grid.lots
        .iter()
        .enumerate()
        .filter_map(|(at, l)| {
            let day = (l.t_in + GMT4).div_euclid(DAY_MS);
            (day >= r.from && day < r.to && l.t_in < r.before).then_some((at, day))
        })
        .collect()
}

/// The range's days in blocks drawn again with replacement: the lots in the drawn order, each moved to its block's place.
fn drawn(blocks: &[Vec<(usize, i64)>], seed: u64) -> Vec<(usize, i64)> {
    let mut state = (seed + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    let len = u64::try_from(blocks.len().max(1)).unwrap_or(1);
    let mut out = Vec::new();
    for place in 0..blocks.len() {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let b = usize::try_from(state % len).unwrap_or(0);
        let shift = i64::try_from(place).unwrap_or(0) - i64::try_from(b).unwrap_or(0);
        let moved = shift * BLOCK * DAY_MS;
        if let Some(v) = blocks.get(b) {
            out.extend(v.iter().map(|&(at, _)| (at, moved)));
        }
    }
    out
}

fn counted(data: &Data, r: Range, plan: Plan, draws: u64) -> Out {
    let how = plan.how();
    let mut out = Out {
        start: how.start,
        ..Out::default()
    };
    let mut bad: [Vec<f64>; 3] = Default::default();
    for grid in data {
        let lots = inside(grid, r);
        let mut run = Run::new(plan, grid);
        let c = deal_ruled(&grid.lots, lots.iter().map(|x| (x.0, 0)), &how, &mut run);
        out.dead += u32::from(c.dead.is_some());
        run.path.sort_by_key(|x| x.0);
        for (s, side) in out.side.iter_mut().enumerate() {
            side.fall += fall(&run.path, s, how.start) / 4.0;
            let mine = run.lots.iter().filter(|x| on(s, x.0));
            let (mut won, mut wins, mut lost, mut losses) = (0.0, 0, 0.0, 0);
            for &(_, pnl) in mine {
                if pnl > 0.0 {
                    won += pnl;
                    wins += 1;
                } else {
                    lost -= pnl;
                    losses += 1;
                }
            }
            if wins > 0 && losses > 0 && lost > 0.0 {
                side.rr += (won / count(wins)) / (lost / count(losses)) / 4.0;
            }
            side.usd += (won - lost) / 4.0;
            side.trades += count(wins + losses) / 4.0;
            side.won += 100.0 * count(wins) / count((wins + losses).max(1)) / 4.0;
            let refused: usize = (0..2)
                .filter(|&i| on(s, i == 0))
                .filter_map(|i| run.refused.get(i))
                .sum();
            side.refused += count(refused) / 4.0;
        }
        for t in &c.taken {
            let long = grid.lots.get(t.at).is_some_and(|l| l.sd > 0);
            for (s, side) in out.side.iter_mut().enumerate() {
                if on(s, long) {
                    side.largest = side.largest.max(t.size);
                }
            }
        }
        if draws == 0 {
            continue;
        }
        let n = usize::try_from((r.to - r.from + BLOCK - 1) / BLOCK).unwrap_or(1);
        let mut blocks = vec![Vec::new(); n];
        for &(at, day) in &lots {
            if let Some(b) = usize::try_from((day - r.from) / BLOCK)
                .ok()
                .and_then(|i| blocks.get_mut(i))
            {
                b.push((at, day));
            }
        }
        for seed in 0..draws {
            let order = drawn(&blocks, seed);
            let mut run = Run::new(plan, grid);
            let _ = deal_ruled(&grid.lots, order.into_iter(), &how, &mut run);
            run.path.sort_by_key(|x| x.0);
            for (s, v) in bad.iter_mut().enumerate() {
                v.push(fall(&run.path, s, how.start));
            }
        }
    }
    for (side, v) in out.side.iter_mut().zip(&mut bad) {
        v.sort_by(f64::total_cmp);
        side.bad = v
            .get(v.len().saturating_sub(1) * 95 / 100)
            .copied()
            .unwrap_or(0.0);
    }
    out
}

/// One row a side: the measures in the page's column order.
fn rows(out: &mut String, head: &str, o: &Out) {
    for (s, (name, x)) in SIDES.iter().zip(&o.side).enumerate() {
        let _ = writeln!(
            out,
            "{head}\t{name}\t{:.1}\t{:.1}\t{:.2}\t{:.0}\t{:.0}\t{:.1}\t{:.0}\t{:.1}\t{:.0}\t{:.0}\t{}",
            x.fall,
            x.bad,
            x.rr,
            x.usd,
            o.pct(s),
            o.ratio(s),
            x.trades,
            x.won,
            x.refused,
            x.largest,
            o.dead,
        );
    }
}

const COLS: &str =
    "side\tfall %\tbad %\trr\t$\t%\t%/bad\ttrades\twon %\tturned away\tlargest order $\tgrids dead";

fn many(data: &Data, jobs: &[(Range, Plan)], threads: usize) -> Vec<Out> {
    let parts: Vec<Vec<(usize, Out)>> = std::thread::scope(|scope| {
        let running: Vec<_> = (0..threads)
            .map(|w| {
                scope.spawn(move || {
                    jobs.iter()
                        .enumerate()
                        .skip(w)
                        .step_by(threads)
                        .map(|(i, &(r, p))| (i, counted(data, r, p, DRAWS)))
                        .collect()
                })
            })
            .collect();
        running.into_iter().filter_map(|j| j.join().ok()).collect()
    });
    let mut out = vec![Out::default(); jobs.len()];
    for (i, o) in parts.into_iter().flatten() {
        if let Some(x) = out.get_mut(i) {
            *x = o;
        }
    }
    out
}

/// The gate: the page's counting of version 4 (500 $ fixed, 1x, market 100 %, the engine's border).
fn gate(data: &Data) -> String {
    let mut out = String::from("range\tgrid 0 $\tfour grids $\ttrades\n");
    let plan = Plan {
        thin: Thin::Today,
        ..BASE
    };
    for r in [FJ, AS, O25] {
        let how = How {
            market: None,
            ..plan.how()
        };
        let each: Vec<(f64, usize)> = data
            .iter()
            .map(|g| {
                let mut run = Run::new(plan, g);
                let lots = inside(g, r);
                let c = deal_ruled(&g.lots, lots.iter().map(|x| (x.0, 0)), &how, &mut run);
                (c.taken.iter().map(|t| t.pnl).sum(), c.taken.len())
            })
            .collect();
        let _ = writeln!(
            out,
            "{}\t{:.2}\t{:.2}\t{:.2}",
            r.name,
            each.first().map_or(0.0, |x| x.0),
            each.iter().map(|x| x.0).sum::<f64>() / 4.0,
            count(each.iter().map(|x| x.1).sum()) / 4.0,
        );
    }
    out
}

fn ceilings() -> Vec<Ceil> {
    let mut out = vec![Ceil::None];
    out.extend([500.0, 1000.0, 2000.0, 4000.0].map(Ceil::Each));
    out.extend([0.005, 0.01, 0.02, 0.04].map(Ceil::Book));
    out.extend([2.5e-6, 5e-6, 1e-5, 2e-5].map(Ceil::Day));
    out
}

fn plans() -> Vec<Plan> {
    let mut growth = vec![Growth::Fixed(START)];
    growth.extend([1000.0, 2000.0, 4000.0].map(Growth::ToThen));
    growth.extend([500.0, 1000.0, 2000.0, 4000.0].map(Growth::Own));
    growth.extend([0.10, 0.25, 0.50, 0.75, 1.0].map(Growth::Share));
    let mut out = Vec::new();
    for thin in [Thin::Grown, Thin::Today] {
        for &ceil in &ceilings() {
            for &growth in &growth {
                for lev in [0.5, 0.7, 1.0, 1.5, 2.0] {
                    out.push(Plan {
                        thin,
                        ceil,
                        growth,
                        lev,
                        ..BASE
                    });
                }
            }
        }
    }
    out
}

/// The plan of the reading rule: the largest income among the bad cases under `LIMIT`, else the smallest bad case.
fn chosen(found: &[(Plan, Out)]) -> Option<Plan> {
    let under = found
        .iter()
        .filter(|x| x.0.thin == Thin::Grown && x.1.all().bad < LIMIT)
        .max_by(|a, b| a.1.all().usd.total_cmp(&b.1.all().usd));
    under
        .or_else(|| {
            found
                .iter()
                .filter(|x| x.0.thin == Thin::Grown)
                .min_by(|a, b| a.1.all().bad.total_cmp(&b.1.all().bad))
        })
        .map(|x| x.0)
}

/// The plan with the largest income over the bad case.
fn best_ratio(found: &[(Plan, Out)]) -> Option<Plan> {
    found
        .iter()
        .filter(|x| x.0.thin == Thin::Grown)
        .max_by(|a, b| a.1.ratio(0).total_cmp(&b.1.ratio(0)))
        .map(|x| x.0)
}

fn put(dir: &str, name: &str, text: &str) -> Result<(), String> {
    let path = format!("{dir}/{name}");
    std::fs::write(&path, text).map_err(|e| format!("{path}: {e}"))
}

fn run(args: &[String]) -> Result<(), String> {
    let [four, eight, out, rest @ ..] = args else {
        return Err("usage: sizeplan <dir 4 ms> <dir 8 ms> <out dir> [threads]".to_string());
    };
    let threads = rest.first().and_then(|t| t.parse().ok()).unwrap_or(2);
    let (four, eight) = (load(four)?, load(eight)?);
    let gates = gate(&four);
    print!("{gates}");
    put(out, "gate.tsv", &gates)?;

    // item 1
    let mut curve = format!("flight\trange\tthinning\tW $\t{COLS}\n");
    for (flight, data) in [(4, &four), (8, &eight)] {
        let mut jobs = Vec::new();
        for r in [FJ, OD] {
            for thin in [Thin::Grown, Thin::Today] {
                for w in [
                    500.0, 1000.0, 2000.0, 3000.0, 4000.0, 5000.0, 7000.0, 10000.0,
                ] {
                    let growth = Growth::Fixed(w);
                    jobs.push((
                        r,
                        Plan {
                            thin,
                            growth,
                            ..BASE
                        },
                    ));
                }
            }
        }
        for (&(r, p), o) in jobs.iter().zip(many(data, &jobs, threads)) {
            let thin = if p.thin == Thin::Today {
                "today"
            } else {
                "grown"
            };
            rows(
                &mut curve,
                &format!("{flight}\t{}\t{thin}\t{}", r.name, o.start),
                &o,
            );
        }
    }
    put(out, "curve.tsv", &curve)?;

    // items 2 and 3: every plan on both ranges
    let all = plans();
    let mut found = Vec::new();
    let mut table = format!("range\tthinning\tceiling\tgrowth\tlev\t{COLS}\n");
    for r in [FJ, OD] {
        let jobs: Vec<_> = all.iter().map(|&p| (r, p)).collect();
        let got: Vec<(Plan, Out)> = all
            .iter()
            .copied()
            .zip(many(&four, &jobs, threads))
            .collect();
        for (p, o) in &got {
            rows(&mut table, &format!("{}\t{}", r.name, p.names()), o);
        }
        found.push(got);
    }
    put(out, "plans.tsv", &table)?;
    let [fj, od] = found.as_slice() else {
        return Err("two ranges".to_string());
    };

    // the reading rule, the mirror, item 4
    let head = format!("what\trange\tthinning\tceiling\tgrowth\tlev\t{COLS}\n");
    let (mut read, mut four_b, mut last) = (head.clone(), head.clone(), head.clone());
    let picks = [
        ("chosen on Feb-Jul", chosen(fj)),
        ("chosen on Oct-18Dec", chosen(od)),
        ("best %/bad on Feb-Jul", best_ratio(fj)),
        ("best %/bad on Oct-18Dec", best_ratio(od)),
        (
            "the page's: fixed 500 $ 1x",
            Some(Plan {
                thin: Thin::Today,
                ..BASE
            }),
        ),
    ];
    for (what, pick) in picks {
        let Some(p) = pick else { continue };
        for (data, flight) in [(&four, 4), (&eight, 8)] {
            for r in [FJ, OD] {
                let o = counted(data, r, p, DRAWS);
                rows(
                    &mut read,
                    &format!("{what}, {flight} ms\t{}\t{}", r.name, p.names()),
                    &o,
                );
                let beside = Plan {
                    thin: Thin::Today,
                    ..p
                };
                if flight == 4 && beside != p {
                    let o = counted(data, r, beside, DRAWS);
                    rows(
                        &mut read,
                        &format!(
                            "{what}, today's border beside\t{}\t{}",
                            r.name,
                            beside.names()
                        ),
                        &o,
                    );
                }
            }
        }
        for (unreturned, crowd) in [(false, false), (true, false), (false, true), (true, true)] {
            let q = Plan {
                unreturned,
                crowd,
                ..p
            };
            for r in [FJ, OD] {
                rows(
                    &mut four_b,
                    &format!("{what}\t{}\t{}", r.name, q.names()),
                    &counted(&four, r, q, DRAWS),
                );
            }
        }
    }
    put(out, "read.tsv", &read)?;
    put(out, "item4.tsv", &four_b)?;

    // the last table: the plan chosen on February - July, and the mirror's, on the days never used for a choice
    let [fj_pick, od_pick, _, _, page] = picks;
    for (what, pick) in [fj_pick, od_pick, page] {
        let Some(p) = pick else { continue };
        for r in [AS, LATE] {
            rows(
                &mut last,
                &format!("{what}\t{}\t{}", r.name, p.names()),
                &counted(&four, r, p, DRAWS),
            );
        }
    }
    put(out, "last.tsv", &last)?;

    let sticks: HashMap<&str, usize> = [
        ("plans of items 2 and 3, each on two ranges", all.len()),
        (
            "of them the choice is among",
            all.iter().filter(|p| p.thin == Thin::Grown).count(),
        ),
        (
            "points of the capacity curve, each on two ranges and two flights",
            16,
        ),
        ("rules of item 4 on each of the picked plans", 3),
    ]
    .into_iter()
    .collect();
    let mut said: Vec<_> = sticks
        .into_iter()
        .map(|(k, v)| format!("{k}\t{v}\n"))
        .collect();
    said.sort();
    put(out, "count.tsv", &said.concat())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
