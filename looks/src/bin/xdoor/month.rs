//! TK-1129 `kb/task/TK-1129/month-ladder.md` (H-660): what one month from a 500 $ deposit gives. Every 30-day window of the
//! year (each start day) is dealt from a fresh deposit on each of the four grids with the rows of `money-by-ms` (`alpha-rows`,
//! launch brake), then walked again by money: the order is `lev x equity / 500` times the row's, held at fixed size, or the
//! row's own. A larger order is the lot's own stored walk of the book and its fill ceiling (`Lot::larger`), measured up to 4 x;
//! above 4 x the order stays at 4 x (no data).
//!
//! `xdoor month OUT FIRST LAST THREADS LOTS BASE,BASE WALK...`: LOTS = a money directory with `p*/<BASE>-lim-{v4,c}/` (the
//! anchored lots, `xdoor anchor`), WALK = the engine's stored 4 ms tables (the walk and the ceiling of each send).

use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap, HashMap};
use std::fmt::Write as _;
use std::path::Path;

use alpha::breakout::xgrid::xcols::date_of_day;
use alpha_rows::measure::{book, room, trades};
use alpha_rows::roads::{Ground, DAY_MS, GRIDS};
use alpha_rows::spec::{self, Spec};
use alpha_rows::table::{Lot, Stream, Table, Walk};
use anyhow::{bail, ensure, Context, Result};

#[cfg(test)]
#[path = "month_tests.rs"]
mod tests;

const DEPOSIT: f64 = 500.0;
const WINDOW: i64 = 30;
/// The sums the owner asks a month to earn, $.
const SUMS: [f64; 9] = [
    250.0, 500.0, 1_000.0, 2_500.0, 5_000.0, 7_000.0, 10_000.0, 12_500.0, 15_000.0,
];
/// The maintenance margin, a share of the open notional (a guess: the exchange's brackets of small altcoins).
const MAINTENANCE: f64 = 0.025;
/// Where the spare stop stands, a share of the entry.
const SPARE: f64 = 0.10;
/// The multiple of the row's order the tables hold the walk up to.
const MEASURED: f64 = 4.0;
/// Lots without a stored send of their own take the walk of the nearest one of the coin, side and grid this near, ms.
const NEAR_MS: i64 = 2_000;

/// How the order of a lot is sized.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    /// `k` times the row's order whatever the deposit
    Fixed(f64),
    /// `lev x equity / 500` times the row's order
    Grow(f64),
}

impl Mode {
    fn name(self) -> String {
        match self {
            Mode::Fixed(k) => format!("fixed x{k}"),
            Mode::Grow(l) => format!("compound L{l}"),
        }
    }

    fn times(self, equity: f64) -> f64 {
        match self {
            Mode::Fixed(k) => k,
            Mode::Grow(l) => l * equity.max(0.0) / DEPOSIT,
        }
    }
}

pub const MODES: [Mode; 12] = [
    Mode::Fixed(0.7),
    Mode::Fixed(1.0),
    Mode::Fixed(1.5),
    Mode::Fixed(2.0),
    Mode::Fixed(3.0),
    Mode::Fixed(4.0),
    Mode::Grow(1.0),
    Mode::Grow(1.5),
    Mode::Grow(2.0),
    Mode::Grow(3.0),
    Mode::Grow(5.0),
    Mode::Grow(10.0),
];

/// One lot of a window: when it opens, the lot with its walk, the share of the row's order the brake left.
struct Open<'a> {
    t: i64,
    lot: &'a Lot,
    brake: f64,
}

/// A piece on its way out: when, $ freed, result.
#[derive(PartialEq)]
struct Out {
    t: i64,
    freed: f64,
    pnl: f64,
}

impl Eq for Out {}

impl PartialOrd for Out {
    fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(o))
    }
}

impl Ord for Out {
    fn cmp(&self, o: &Self) -> std::cmp::Ordering {
        self.t
            .cmp(&o.t)
            .then_with(|| self.pnl.total_cmp(&o.pnl))
            .then_with(|| self.freed.total_cmp(&o.freed))
    }
}

/// One window of one grid walked by money.
#[derive(Clone, Copy, Debug, Default)]
pub struct Month {
    pub usd: f64,
    /// the largest fall of the closed equity from its peak, a share of the peak
    pub fall: f64,
    /// the equity touched half the deposit or less
    pub halved: bool,
    /// the equity reached the maintenance margin of what was open: liquidated
    pub lost: bool,
    /// every lot open at once failing to the spare stop would have taken half of the equity, or liquidated
    pub spare_half: bool,
    pub spare_all: bool,
    pub wins: (f64, u32),
    pub losses: (f64, u32),
    /// orders, those asked above the measured size
    pub lots: u32,
    pub clamped: u32,
    /// $ asked and $ sent (the measured ceiling of the prints)
    pub asked: f64,
    pub sent: f64,
}

#[derive(Default)]
struct Account {
    m: Month,
    equity: f64,
    peak: f64,
    open: f64,
    out: BinaryHeap<Reverse<Out>>,
    /// a lot's pieces still out, for the winners and losers
    dead: bool,
}

impl Account {
    fn close(&mut self, upto: i64) {
        while self.out.peek().is_some_and(|x| x.0.t <= upto) {
            let Some(Reverse(x)) = self.out.pop() else {
                break;
            };
            if self.dead {
                continue;
            }
            self.equity += x.pnl;
            self.open -= x.freed;
            self.peak = self.peak.max(self.equity);
            self.m.fall = self.m.fall.max((self.peak - self.equity) / self.peak);
            if self.equity <= DEPOSIT / 2.0 {
                self.m.halved = true;
            }
            if self.equity <= MAINTENANCE * self.open.max(0.0) {
                self.die();
            }
        }
    }

    /// Liquidated: nothing is left and nothing more is sent.
    fn die(&mut self) {
        self.dead = true;
        self.equity = 0.0;
        self.m.lost = true;
        self.m.halved = true;
        self.m.fall = 1.0;
    }
}

/// `opens` in time order.
fn walk(opens: &[Open<'_>], mode: Mode) -> Month {
    let mut a = Account {
        equity: DEPOSIT,
        peak: DEPOSIT,
        ..Account::default()
    };
    for o in opens {
        a.close(o.t);
        if a.dead {
            break;
        }
        let g = mode.times(a.equity) * o.brake;
        if g * o.lot.base() < alpha_rows::deal::MIN_ORDER {
            continue;
        }
        let (size, pieces) = o.lot.larger(g, f64::INFINITY, false);
        a.m.lots += 1;
        a.m.asked += g * o.lot.base();
        a.m.sent += size;
        if g > MEASURED + 1e-9 {
            a.m.clamped += 1;
        }
        let pnl: f64 = pieces.iter().map(|p| p.pnl).sum();
        if pnl > 0.0 {
            a.m.wins = (a.m.wins.0 + pnl, a.m.wins.1 + 1);
        } else if pnl < 0.0 {
            a.m.losses = (a.m.losses.0 - pnl, a.m.losses.1 + 1);
        }
        a.open += size;
        let stress = SPARE * a.open;
        if stress >= a.equity / 2.0 {
            a.m.spare_half = true;
        }
        if a.equity - stress <= MAINTENANCE * a.open {
            a.m.spare_all = true;
        }
        if a.equity <= MAINTENANCE * a.open {
            a.die();
            break;
        }
        for p in pieces {
            a.out.push(Reverse(Out {
                t: p.t,
                freed: p.freed,
                pnl: p.pnl,
            }));
        }
    }
    a.close(i64::MAX);
    a.m.usd = a.equity - DEPOSIT;
    a.m
}

/// (coin, side, grid) -> the stored sends with their walk, in time order.
type Walks = HashMap<(String, i8, u32), Vec<(i64, Stream, Walk)>>;

fn walks(tables: &[String]) -> Result<Walks> {
    let mut out: Walks = HashMap::new();
    for path in tables {
        for l in Table::read(Path::new(path))?.lots {
            if let Some(w) = l.walk {
                out.entry((l.coin, l.sd, l.grid))
                    .or_default()
                    .push((l.send, l.stream, w));
            }
        }
    }
    ensure!(!out.is_empty(), "no stored walk");
    for v in out.values_mut() {
        v.sort_by_key(|x| x.0);
    }
    Ok(out)
}

/// The walk of the stored send nearest to the lot's, of the same stream where one is as near.
fn walk_of(w: &Walks, l: &Lot) -> Option<Walk> {
    let v = w.get(&(l.coin.clone(), l.sd, l.grid))?;
    v.iter()
        .filter(|x| (x.0 - l.send).abs() <= NEAR_MS)
        .min_by_key(|x| ((x.0 - l.send).abs(), x.1 != l.stream))
        .map(|x| x.2.clone())
}

/// The tables of one arm of every piece, as one ground.
fn ground(lots: &Path, arm: &str, w: &Walks, found: &mut (u32, u32)) -> Result<Ground> {
    let mut tables = Vec::new();
    let mut pieces: Vec<_> = std::fs::read_dir(lots)
        .with_context(|| lots.display().to_string())?
        .filter_map(|e| e.ok().map(|e| e.path().join(arm)))
        .filter(|p| p.is_dir())
        .collect();
    pieces.sort();
    for p in pieces {
        for f in std::fs::read_dir(&p)? {
            let mut t = Table::read(&f?.path())?;
            for l in &mut t.lots {
                l.walk = walk_of(w, l);
                found.0 += u32::from(l.walk.is_some());
                found.1 += 1;
            }
            tables.push(t);
        }
    }
    ensure!(
        !tables.is_empty(),
        "{}: no piece holds {arm}",
        lots.display()
    );
    Ground::join(Ground::of(tables)?)
}

/// The day of the calendar (GMT+4) a moment is in.
fn day(t: i64) -> i64 {
    (t + 4 * 3_600_000).div_euclid(DAY_MS)
}

/// The orders the row's deposit takes of `mine`, per grid, in time order.
fn opens<'a>(g: &Ground, row: &Spec, mine: &[&'a Lot]) -> Result<Vec<Vec<Open<'a>>>> {
    let dealt = book(g, row, mine, &[]);
    let taken = trades(&dealt, &room(row));
    let by: HashMap<(u32, &str, i8, i64, bool), &'a Lot> = mine
        .iter()
        .map(|&l| {
            let stick = l.stream != Stream::V4;
            ((l.grid, l.coin.as_str(), l.sd, l.fill, stick), l)
        })
        .collect();
    let mut out = Vec::new();
    for grid in GRIDS {
        let mut opens = Vec::new();
        for t in taken.iter().filter(|t| t.grid == grid) {
            let lot = *by
                .get(&(grid, t.coin, t.sd, t.t_in, t.stick.is_some()))
                .context("a trade without its lot")?;
            opens.push(Open {
                t: t.t_in,
                lot,
                brake: t.size / lot.base(),
            });
        }
        opens.sort_by(|a, b| (a.t, &a.lot.coin, a.lot.sd).cmp(&(b.t, &b.lot.coin, b.lot.sd)));
        out.push(opens);
    }
    Ok(out)
}

/// The windows of one arm: per mode, every start day on every grid (the grids of one start side by side).
fn arm(g: &Ground, row: &Spec, set: &[&Lot], first: i64, last: i64) -> Result<Vec<Vec<Month>>> {
    let mut out = vec![Vec::new(); MODES.len()];
    for start in first..=(last - WINDOW + 1).max(first) {
        let mine: Vec<&Lot> = set
            .iter()
            .copied()
            .filter(|l| (start..start + WINDOW).contains(&day(l.send)))
            .collect();
        for grid in opens(g, row, &mine)? {
            for (mode, into) in MODES.iter().zip(&mut out) {
                into.push(walk(&grid, *mode));
            }
        }
    }
    Ok(out)
}

/// The whole year on one deposit at each fixed size (mean of the four grids: the size's curve), and what the prints let a
/// larger order of version 4 be: the share of lots whose ceiling holds `k` orders, the share of the $ asked that fills.
fn year(g: &Ground, row: &Spec, set: &[&Lot], who: &str) -> Result<()> {
    let grids = opens(g, row, set)?;
    for mode in MODES {
        if let Mode::Fixed(_) = mode {
            let months: Vec<Month> = grids.iter().map(|o| walk(o, mode)).collect();
            let usd: f64 = months.iter().map(|m| m.usd).sum::<f64>() / 4.0;
            println!("year\t{who}\t{}\t{usd:.0}", mode.name());
        }
    }
    let walked: Vec<&Lot> = set.iter().copied().filter(|l| l.walk.is_some()).collect();
    for k in [1.0, 2.0, 4.0] {
        let (mut whole, mut sent, mut asked) = (0u32, 0.0, 0.0);
        for l in &walked {
            let cap = l.walk.as_ref().map_or(0.0, |w| w.cap);
            let want = k * l.base();
            whole += u32::from(cap >= want - 1e-9);
            sent += cap.max(l.base()).min(want);
            asked += want;
        }
        let n = u32::try_from(walked.len().max(1)).unwrap_or(1);
        println!(
            "prints\t{who}\tx{k}\tlots whole {:.0} %\t$ filled {:.0} %\tof {n}",
            100.0 * f64::from(whole) / f64::from(n),
            100.0 * sent / f64::max(asked, 1.0)
        );
    }
    Ok(())
}

/// The value at share `q` of the sorted values, the nearest rank.
fn at(sorted: &[f64], q: f64) -> f64 {
    let n = sorted.len().saturating_sub(1);
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss
    )]
    let i = (q * n as f64).round() as usize;
    sorted.get(i.min(n)).copied().unwrap_or(0.0)
}

fn sorted(m: &[Month], f: impl Fn(&Month) -> f64) -> Vec<f64> {
    let mut v: Vec<f64> = m.iter().map(f).collect();
    v.sort_by(f64::total_cmp);
    v
}

fn share(m: &[Month], f: impl Fn(&Month) -> bool) -> f64 {
    let n = u32::try_from(m.len().max(1)).unwrap_or(1);
    let k = u32::try_from(m.iter().filter(|x| f(x)).count()).unwrap_or(0);
    100.0 * f64::from(k) / f64::from(n)
}

const HEAD: &str = "base\tset\tmode\twindows\tworst\tp10\thalf\tp90\tbest\tfall_half\tfall_p90\tfall_max\trr_half\t\
halved_pct\tlost_pct\tspare_half_pct\tspare_lost_pct\tlots_half\tclamped_pct\tfill_pct\tworst_start\thalved_starts";

fn line(out: &mut String, who: &str, m: &[Month], first: i64) {
    let usd = sorted(m, |x| x.usd);
    let fall = sorted(m, |x| 100.0 * x.fall);
    let rr = sorted(m, |x| {
        let win = x.wins.0 / f64::from(x.wins.1.max(1));
        let loss = x.losses.0 / f64::from(x.losses.1.max(1));
        win / loss.max(1e-9)
    });
    let lots = sorted(m, |x| f64::from(x.lots));
    let (mut clamped, mut all, mut asked, mut sent) = (0.0, 0.0, 0.0, 0.0);
    for x in m {
        clamped += f64::from(x.clamped);
        all += f64::from(x.lots);
        asked += x.asked;
        sent += x.sent;
    }
    let _ = write!(
        out,
        "{who}\t{}\t{:.0}\t{:.0}\t{:.0}\t{:.0}\t{:.0}\t{:.1}\t{:.1}\t{:.1}\t{:.2}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.0}\t{:.1}\t{:.1}",
        m.len(),
        at(&usd, 0.0),
        at(&usd, 0.1),
        at(&usd, 0.5),
        at(&usd, 0.9),
        at(&usd, 1.0),
        at(&fall, 0.5),
        at(&fall, 0.9),
        at(&fall, 1.0),
        at(&rr, 0.5),
        share(m, |x| x.halved),
        share(m, |x| x.lost),
        share(m, |x| x.spare_half),
        share(m, |x| x.spare_all),
        at(&lots, 0.5),
        100.0 * clamped / f64::max(all, 1.0),
        100.0 * sent / f64::max(asked, 1.0),
    );
    // four windows a start day, one a grid
    let start = |i: usize| first + i64::try_from(i / GRIDS.len()).unwrap_or(0);
    let worst = m
        .iter()
        .enumerate()
        .min_by(|a, b| a.1.usd.total_cmp(&b.1.usd))
        .map_or(first, |x| start(x.0));
    let mut halved: BTreeMap<String, u32> = BTreeMap::new();
    for (i, _) in m.iter().enumerate().filter(|x| x.1.halved) {
        let month = date_of_day(start(i)).chars().take(7).collect();
        *halved.entry(month).or_default() += 1;
    }
    let halved: Vec<String> = halved.iter().map(|(k, n)| format!("{k}:{n}")).collect();
    let _ = write!(
        out,
        "\t{}\t{}",
        date_of_day(worst),
        if halved.is_empty() {
            "-".to_owned()
        } else {
            halved.join(",")
        }
    );
    for s in SUMS {
        let _ = write!(out, "\t{:.1}", share(m, |x| x.usd >= s));
    }
    out.push('\n');
}

pub fn run(a: &[String]) -> Result<()> {
    let [out, first, last, threads, lots, bases, tables @ ..] = a else {
        bail!("usage: xdoor month OUT FIRST LAST THREADS LOTS BASE,BASE WALK...");
    };
    let (first, last): (i64, i64) = (first.parse()?, last.parse()?);
    let threads: usize = threads.parse()?;
    let w = walks(tables)?;
    let rows = [
        ("v4", spec::parse("V v4: v4 road=4")?),
        (
            "c",
            spec::parse("V c: d4 life=40 caps=300 room=500 road=4")?,
        ),
    ];
    let mut jobs = Vec::new();
    for base in bases.split(',') {
        for (set, row) in &rows {
            let mut found = (0, 0);
            let g = ground(
                Path::new(lots),
                &format!("{base}-lim-{set}"),
                &w,
                &mut found,
            )?;
            eprintln!(
                "{base} {set}: walk found for {} of {} lots",
                found.0, found.1
            );
            jobs.push((base, *set, row, g));
        }
    }
    let mut results = Vec::new();
    for chunk in jobs.chunks(threads.max(1)) {
        std::thread::scope(|s| -> Result<()> {
            let running: Vec<_> = chunk
                .iter()
                .map(|(base, set, row, g)| {
                    s.spawn(move || {
                        let sets = g.candidates(row)?;
                        let lots = sets.first().context("no candidates")?;
                        anyhow::Ok((base, set, arm(g, row, lots, first, last)?))
                    })
                })
                .collect();
            for r in running {
                let Ok(done) = r.join() else {
                    bail!("a window's thread failed");
                };
                let (base, set, months) = done?;
                results.push((format!("{base}\t{set}"), months));
            }
            Ok(())
        })?;
    }
    let mut text = HEAD.to_owned();
    for s in SUMS {
        let _ = write!(text, "\tge_{s:.0}");
    }
    text.push('\n');
    for (who, months) in &results {
        for (mode, m) in MODES.iter().zip(months) {
            line(&mut text, &format!("{who}\t{}", mode.name()), m, first);
        }
    }
    std::fs::write(out, text).with_context(|| out.clone())?;
    // the control: the year on one deposit (`fixed x1` is the row's own)
    for (base, set, row, g) in &jobs {
        let sets = g.candidates(row)?;
        let lots = sets.first().context("no candidates")?;
        year(g, row, lots, &format!("{base}\t{set}"))?;
    }
    Ok(())
}
