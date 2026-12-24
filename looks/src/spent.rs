//! TK-1125 / H-541: does the size of the push add to the money before our stop (`alpha-look spent`; owner «как взять палку ближе к ее
//! концу, иссяканию ее инерции», «надо как то придумать чтобы не втыкаться посередине палки если она еще летит»).
//!
//! `spent` = $ of the prints whose taker goes the stick's way, from the stick's start (the print after the last one that stood under a
//! tenth of the threshold beyond the reference price) to our send. One test: our stop hit within 1 s after the fill, upper third of
//! `spent` less the lower, with `behind`, the depth, the side, the set, the blow class, the month and the time to the fill held; the band
//! of no knowledge deals by whole coins what is left of `spent` after `behind` and the depth.

pub(crate) mod stats;
mod stick;

use crate::behind::{below, study_day};
use alpha::wickentry::book::{load, tsv};
use anyhow::{ensure, Context, Result};
use stats::{rank_groups, reading, Item, Reading};
use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use stick::Stick;

const SMALL: u32 = 1701;
const BIG: u32 = 1700;
const GRIDS: f64 = 4.0;
const FLIGHT_MS: i64 = 4;
const BURST_MS: i64 = 60_000;
const DROPPED: &str = "LYNUSDT";
/// 1 October 2026
const FIRST_DAY: i64 = 20_727;
const GRID_NAMES: [&str; 4] = ["0", "250", "500", "750"];
const THREE: [&str; 3] = ["LIGHTUSDT", "HANAUSDT", "MAGMAUSDT"];
const BAR: f64 = 12.5;
const DRAWS: usize = 4_000;
const DEALS: usize = 1_000;

pub struct Args {
    pub runs: Vec<PathBuf>,
    /// the mended walk of cells 1700 and 1701
    pub walk: PathBuf,
    pub days: PathBuf,
    /// H-540's `lots.tsv`: the object A with its marks
    pub a_lots: PathBuf,
    /// PS-1529's `passport-marks.tsv`: the marks of cell 1504
    pub b_marks: PathBuf,
    /// the critic's stick rows, read only
    pub rows: PathBuf,
    pub tape: PathBuf,
    pub out: PathBuf,
    pub threads: usize,
}

fn f(x: i64) -> f64 {
    #[allow(clippy::cast_precision_loss)]
    let y = x as f64;
    y
}

fn n(x: usize) -> f64 {
    #[allow(clippy::cast_precision_loss)]
    let y = x as f64;
    y
}

/// A lot, by cell, grid, coin, side and send.
pub(crate) type Id = (u32, usize, String, i8, i64);

#[derive(Clone, Debug)]
struct Order {
    t_fill: i64,
    t_blow: i64,
    blow: f64,
    reference: f64,
}

#[derive(Clone, Debug)]
struct Lot {
    id: Id,
    order: Order,
    /// log10 $ between the extreme and the stop; `None` = no mark
    behind: Option<f64>,
    depth: f64,
    fine: bool,
    /// ms from the fill to the stop; `None` = the lot did not leave by its stop
    stop_after: Option<i64>,
    usd: f64,
    p_in: f64,
    stick: Option<Stick>,
}

impl Lot {
    fn a(&self) -> bool {
        self.id.0 == SMALL
    }
    fn coin(&self) -> &str {
        &self.id.2
    }
    fn long(&self) -> bool {
        self.id.3 > 0
    }
    fn send(&self) -> i64 {
        self.id.4
    }
    fn day(&self) -> i64 {
        study_day(self.order.t_fill)
    }
    fn month(&self) -> usize {
        let d = self.day() - FIRST_DAY;
        usize::from(d >= 31) + usize::from(d >= 61)
    }
    /// 3 - 3.5, 3.5 - 4, 4 - 5, 5 - 7, 7 % and more
    fn class(&self) -> usize {
        [3.5, 4.0, 5.0, 7.0]
            .iter()
            .filter(|&&x| self.order.blow >= x)
            .count()
    }
    /// up to 24 ms from the send, up to 1 s, later
    fn wait(&self) -> usize {
        let w = self.order.t_fill - self.send();
        usize::from(w > 24) + usize::from(w > 1_000)
    }
    fn stopped(&self, within: i64) -> bool {
        self.stop_after.is_some_and(|ms| ms <= within)
    }
}

fn read_orders(runs: &[PathBuf]) -> Result<HashMap<Id, Order>> {
    let mut out = HashMap::new();
    for dir in runs {
        let (head, lines) = tsv::open(&dir.join("blow-orders.tsv"))?;
        let at = tsv::places(
            &head,
            [
                "cell",
                "phase",
                "coin",
                "sd",
                "t_blow_ms",
                "t_order_ms",
                "t_gone_ms",
                "gone",
                "ref_price",
                "blow_pct",
            ],
        )?;
        for line in lines {
            let line = line?;
            let [cell, phase, coin, sd, t_blow, t_order, t_gone, gone, reference, blow] =
                tsv::fields(&line, &at)?;
            let cell: u32 = tsv::parse(cell)?;
            if !(cell == SMALL || cell == BIG) || coin == DROPPED || gone != "filled" {
                continue;
            }
            let send = tsv::parse::<i64>(t_order)? - FLIGHT_MS;
            out.insert(
                (cell, grid(phase)?, coin.to_string(), tsv::parse(sd)?, send),
                Order {
                    t_fill: tsv::parse(t_gone)?,
                    t_blow: tsv::parse(t_blow)?,
                    blow: tsv::parse::<f64>(blow)?.abs(),
                    reference: tsv::parse(reference)?,
                },
            );
        }
    }
    Ok(out)
}

pub(crate) fn grid(s: &str) -> Result<usize> {
    GRID_NAMES
        .iter()
        .position(|g| *g == s)
        .with_context(|| format!("no grid {s}"))
}

/// (cell, grid, coin, side, fill) -> (last exit, how the first part left, entry price)
pub(crate) type Exits = HashMap<(u32, usize, String, i8, i64), (i64, u32, f64)>;

pub(crate) fn read_exits(walk: &Path) -> Result<Exits> {
    let (head, lines) = tsv::open(walk)?;
    let at = tsv::places(
        &head,
        [
            "cell", "phase", "coin", "sd", "t_in_ms", "t_out_ms", "how", "p_in",
        ],
    )?;
    let mut out = Exits::new();
    for line in lines {
        let line = line?;
        let [cell, phase, coin, sd, t_in, t_out, how, p_in] = tsv::fields(&line, &at)?;
        let key = (
            tsv::parse(cell)?,
            grid(phase)?,
            coin.to_string(),
            tsv::parse(sd)?,
            tsv::parse(t_in)?,
        );
        let t_out: i64 = tsv::parse(t_out)?;
        let how: u32 = tsv::parse(how)?;
        let e = out.entry(key).or_insert((t_out, how, tsv::parse(p_in)?));
        e.0 = e.0.max(t_out);
    }
    Ok(out)
}

/// `how` of a lot that left by its stop.
const STOP: u32 = 4;

/// A marked row of A or B: (id without the fill, behind, depth, fine).
pub(crate) type Mark = (Id, Option<f64>, f64, bool);

pub(crate) fn read_marks(path: &Path, cell: u32, send: &str) -> Result<Vec<Mark>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(
        &head,
        ["coin", "sd", "grid", send, "fine", "behind", "depth2"],
    )?;
    let mut out = Vec::new();
    for line in lines {
        let line = line?;
        let [coin, sd, phase, send, fine, behind, depth] = tsv::fields(&line, &at)?;
        if coin == DROPPED {
            continue;
        }
        out.push((
            (
                cell,
                grid(phase)?,
                coin.to_string(),
                tsv::parse(sd)?,
                tsv::parse(send)?,
            ),
            behind.parse().ok(),
            depth.parse().unwrap_or(0.0),
            fine == "1",
        ));
    }
    Ok(out)
}

fn build(a: &Args) -> Result<Vec<Lot>> {
    let orders = read_orders(&a.runs)?;
    let exits = read_exits(&a.walk)?;
    let (_, _, priced) = load(&a.runs, &a.walk, &a.days)?;
    let money: HashMap<(u32, usize, &str, i8, i64), f64> = priced
        .iter()
        .map(|l| {
            let g = usize::try_from(l.phase / 250).unwrap_or(0);
            (
                (l.cell, g, l.coin.as_str(), l.sd, l.t_in),
                l.own_bps * l.size * 1e-4,
            )
        })
        .collect();
    let mut marks = read_marks(&a.a_lots, SMALL, "send")?;
    let b = read_marks(&a.b_marks, BIG, "t_send")?;
    let marked: HashSet<&Id> = b.iter().map(|m| &m.0).collect();
    // lots of 1504 the marks' table does not hold: no mark
    let bare: Vec<Mark> = orders
        .keys()
        .filter(|k| k.0 == BIG && !marked.contains(k))
        .map(|k| (k.clone(), None, 0.0, false))
        .collect();
    marks.extend(b);
    marks.extend(bare);
    let mut out = Vec::new();
    for (id, behind, depth, fine) in marks {
        let order = orders
            .get(&id)
            .with_context(|| format!("no filled order for {id:?}"))?
            .clone();
        let key = (id.0, id.1, id.2.clone(), id.3, order.t_fill);
        let (t_out, how, p_in) = *exits
            .get(&key)
            .with_context(|| format!("no exit for {key:?}"))?;
        let usd = *money
            .get(&(id.0, id.1, id.2.as_str(), id.3, order.t_fill))
            .with_context(|| format!("no money for {key:?}"))?;
        out.push(Lot {
            stop_after: (how == STOP).then_some(t_out - order.t_fill),
            id,
            order,
            behind,
            depth,
            fine,
            usd,
            p_in,
            stick: None,
        });
    }
    ensure!(!out.is_empty(), "no lot");
    out.sort_by(|x, y| x.id.cmp(&y.id));
    Ok(out)
}

/// The main set's rule: every lot of A, and a marked lot of B unless a lot of A of its grid, coin and side was sent in the 60 s before it.
fn main_set(lots: &[Lot]) -> Vec<bool> {
    let mut a: HashMap<(usize, &str, i8), Vec<i64>> = HashMap::new();
    for l in lots.iter().filter(|l| l.a()) {
        a.entry((l.id.1, l.coin(), l.id.3))
            .or_default()
            .push(l.send());
    }
    lots.iter()
        .map(|l| {
            l.behind.is_some()
                && (l.a()
                    || !a.get(&(l.id.1, l.coin(), l.id.3)).is_some_and(|t| {
                        t.iter().any(|&t| t < l.send() && l.send() - t <= BURST_MS)
                    }))
        })
        .collect()
}

#[derive(Clone, Copy)]
enum Mark2 {
    Spent,
    Pace,
    Length,
    PerWay,
}

fn value(s: &Stick, m: Mark2) -> f64 {
    let ms = f((s.t_last - s.t_quiet).max(1));
    match m {
        Mark2::Spent => s.usd.max(1.0),
        Mark2::Pace => s.usd.max(1.0) / ms,
        Mark2::Length => ms,
        Mark2::PerWay => s.usd.max(1.0) / s.way.max(1e-9),
    }
}

/// One lot as the statistics see it.
fn item(l: &Lot, mark: Mark2, y: f64) -> Option<Item<'_>> {
    let s = l.stick.as_ref()?;
    Some(Item {
        coin: l.coin(),
        event: (l.id.0, l.send()),
        day: l.day(),
        deal: (l.month(), usize::from(l.long())),
        cell: (
            usize::from(l.long()),
            usize::from(l.a()),
            l.class(),
            l.wait(),
            l.month(),
        ),
        x: value(s, mark),
        behind: l.behind?,
        depth: l.depth,
        y,
    })
}

const HEAD: &str = "row\tlots\tstopped_pct\tdiff_held\tplacebo_mean\tplacebo_sd\tplacebo_lo\tplacebo_hi\tless_placebo\tband_low\tband_high\tband_by\tp\n";

fn put(out: &mut String, name: &str, r: Option<Reading>) {
    let Some(r) = r else {
        let _ = writeln!(out, "{name}\t-");
        return;
    };
    let _ = writeln!(
        out,
        "{name}\t{:.2}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{}\t{:.4}",
        r.lots / GRIDS,
        r.mean,
        r.held,
        r.placebo,
        r.sd,
        r.null.0,
        r.null.1,
        r.less,
        r.lo,
        r.hi,
        r.by,
        r.p
    );
}

/// One row on the lots kept: the stop within `within` ms, in points.
fn row(lots: &[&Lot], mark: Mark2, within: i64) -> Option<Reading> {
    let v: Vec<Item> = lots
        .iter()
        .filter_map(|l| item(l, mark, 100.0 * f64::from(u8::from(l.stopped(within)))))
        .collect();
    reading(&v, false, DEALS, DRAWS)
}

/// The test and the rows beside it; returns the table and the main reading.
fn test(main: &[&Lot]) -> (String, Option<Reading>) {
    let keep =
        |g: &dyn Fn(&Lot) -> bool| -> Vec<&Lot> { main.iter().copied().filter(|l| g(l)).collect() };
    let mut out = String::from(HEAD);
    let head = row(main, Mark2::Spent, 1_000);
    put(&mut out, "spent", head);
    let sets: [(&str, Vec<&Lot>); 11] = [
        ("A", keep(&|l| l.a())),
        ("B", keep(&|l| !l.a())),
        ("fine", keep(&|l| l.fine)),
        ("rough", keep(&|l| !l.fine)),
        ("long", keep(&|l| l.long())),
        ("short", keep(&|l| !l.long())),
        ("october", keep(&|l| l.month() == 0)),
        ("november", keep(&|l| l.month() == 1)),
        ("december", keep(&|l| l.month() == 2)),
        (
            "without_the_three_coins",
            keep(&|l| !THREE.contains(&l.coin())),
        ),
        (
            "fine_without_the_three_coins",
            keep(&|l| l.fine && !THREE.contains(&l.coin())),
        ),
    ];
    for (name, v) in &sets {
        put(&mut out, name, row(v, Mark2::Spent, 1_000));
    }
    put(&mut out, "stop_within_0.1s", row(main, Mark2::Spent, 100));
    put(&mut out, "stop_within_10s", row(main, Mark2::Spent, 10_000));
    put(&mut out, "pace", row(main, Mark2::Pace, 1_000));
    put(&mut out, "length_ms", row(main, Mark2::Length, 1_000));
    put(&mut out, "spent_over_way", row(main, Mark2::PerWay, 1_000));
    (out, head)
}

/// What is known without the outcome: the stick's sizes and its ties.
fn blind(lots: &[Lot], keep: &[bool]) -> String {
    let mut out = String::from("set\twhat\tvalue\n");
    let sets: [(&str, Vec<&Lot>); 3] = [
        (
            "A",
            lots.iter()
                .filter(|l| l.a() && l.behind.is_some())
                .collect(),
        ),
        (
            "B",
            lots.iter()
                .filter(|l| !l.a() && l.behind.is_some())
                .collect(),
        ),
        (
            "main",
            lots.iter()
                .zip(keep)
                .filter(|(_, &k)| k)
                .map(|x| x.0)
                .collect(),
        ),
    ];
    for (name, v) in sets {
        let with: Vec<&&Lot> = v.iter().filter(|l| l.stick.is_some()).collect();
        let col = |g: &dyn Fn(&Lot, &Stick) -> f64| -> Vec<f64> {
            with.iter()
                .filter_map(|l| l.stick.as_ref().map(|s| g(l, s)))
                .collect()
        };
        let mut put = |what: &str, x: f64| {
            let _ = writeln!(out, "{name}\t{what}\t{x:.3}");
        };
        put("lots_a_grid", n(v.len()) / GRIDS);
        put("with_a_stick", n(with.len()) / GRIDS);
        let mut start = col(&|l, s| f(l.send() - s.t_quiet));
        start.sort_by(f64::total_cmp);
        put(
            "start_to_send_ms_median",
            start.get(start.len() / 2).copied().unwrap_or(f64::NAN),
        );
        put(
            "stick_of_1ms_pct",
            100.0
                * n(col(&|_, s| f(s.t_last - s.t_quiet))
                    .iter()
                    .filter(|&&d| d <= 1.0)
                    .count())
                / n(with.len()),
        );
        let spent = col(&|_, s| s.usd.max(1.0));
        let behind = col(&|l, _| l.behind.unwrap_or(0.0));
        let depth = col(&|l, _| l.depth);
        put("rank_corr_spent_behind", stats::rank_corr(&spent, &behind));
        put("rank_corr_spent_depth", stats::rank_corr(&spent, &depth));
        put(
            "spread_of_spent_left_after_behind_and_depth",
            stats::left(&spent, &behind, &depth),
        );
    }
    out
}

/// Stop share and R of the lots outside the test.
fn outside(lots: &[Lot], keep: &[bool]) -> String {
    let mut out = String::from("group\tlots\tstopped_1s_pct\tr_a_lot\n");
    let groups: [(&str, Vec<&Lot>); 4] = [
        (
            "main_set",
            lots.iter()
                .zip(keep)
                .filter(|(_, &k)| k)
                .map(|x| x.0)
                .collect(),
        ),
        (
            "B_within_60s_after_A",
            lots.iter()
                .zip(keep)
                .filter(|(l, &k)| !k && !l.a() && l.behind.is_some())
                .map(|x| x.0)
                .collect(),
        ),
        (
            "B_without_a_mark",
            lots.iter()
                .filter(|l| !l.a() && l.behind.is_none())
                .collect(),
        ),
        (
            "A_without_a_mark",
            lots.iter()
                .filter(|l| l.a() && l.behind.is_none())
                .collect(),
        ),
    ];
    for (name, v) in groups {
        let _ = writeln!(
            out,
            "{name}\t{:.2}\t{:.1}\t{:.3}",
            n(v.len()) / GRIDS,
            100.0 * n(v.iter().filter(|l| l.stopped(1_000)).count()) / n(v.len()),
            v.iter().map(|l| l.usd / 5.0).sum::<f64>() / n(v.len()),
        );
    }
    out
}

/// The share stopped and R by third of `spent` (thirds inside month and side), no control.
fn thirds(main: &[&Lot]) -> String {
    let v: Vec<&Lot> = main.iter().copied().filter(|l| l.stick.is_some()).collect();
    let x: Vec<f64> = v
        .iter()
        .filter_map(|l| l.stick.as_ref().map(|s| s.usd))
        .collect();
    let groups: Vec<(usize, usize)> = v
        .iter()
        .map(|l| (l.month(), usize::from(l.long())))
        .collect();
    let rank = rank_groups(&x, &groups);
    let mut out = String::from("third\tlots\tstopped_1s_pct\tr_a_lot\tmedian_spent_usd\n");
    for (name, lo, hi) in [
        ("low", 0.0, 1.0 / 3.0),
        ("mid", 1.0 / 3.0, 2.0 / 3.0),
        ("high", 2.0 / 3.0, 1.0),
    ] {
        let g: Vec<(&&Lot, f64)> = v
            .iter()
            .zip(x.iter().zip(&rank))
            .filter(|(_, (_, &r))| r > lo && r <= hi)
            .map(|(l, (&x, _))| (l, x))
            .collect();
        let mut s: Vec<f64> = g.iter().map(|x| x.1).collect();
        s.sort_by(f64::total_cmp);
        let _ = writeln!(
            out,
            "{name}\t{:.2}\t{:.1}\t{:.3}\t{:.0}",
            n(g.len()) / GRIDS,
            100.0 * n(g.iter().filter(|x| x.0.stopped(1_000)).count()) / n(g.len()),
            g.iter().map(|x| x.0.usd / 5.0).sum::<f64>() / n(g.len()),
            s.get(s.len() / 2).copied().unwrap_or(f64::NAN),
        );
    }
    out
}

/// The page's word.
fn word(main: &Reading, a: Option<Reading>, b: Option<Reading>) -> &'static str {
    let same = a.zip(b).is_some_and(|(a, b)| a.less * b.less > 0.0);
    if main.lo > 0.0 && same {
        "the size of the push adds"
    } else if main.hi < 0.0 {
        "a spent stick is stopped less"
    } else if main.hi < BAR {
        "the push adds less than 12.5 points to the money behind"
    } else {
        "not decidable on these days"
    }
}

/// Five lots from raw prints: the start, `spent`, the stop and its first crossing within 1 s.
fn by_hand(a: &Args, main: &[&Lot]) -> Result<String> {
    let stops = stick::stop_widths(&a.runs)?;
    let mut seen = HashSet::new();
    let mut out = String::new();
    let mut state = 541u64;
    let mut chosen: Vec<&Lot> = Vec::new();
    while chosen.len() < 5 && seen.len() < 200 {
        let want_a = chosen.len().is_multiple_of(2);
        let want_stop = chosen.len() < 3;
        let Some(&l) = main.get(below(&mut state, main.len())) else {
            break;
        };
        if l.a() == want_a && l.stopped(1_000) == want_stop && seen.insert(l.coin()) {
            chosen.push(l);
        }
    }
    for l in chosen {
        let key = (l.id.0, l.id.1, l.id.2.clone(), l.id.3, l.order.t_fill);
        let width = *stops
            .get(&key)
            .with_context(|| format!("no stop width for {key:?}"))?;
        stick::hand(&mut out, &a.tape, l, width);
    }
    Ok(out)
}

/// Rebuilds every stick from raw prints and compares it with the critic's rows.
fn compare(a: &Args, lots: &mut [Lot]) -> Result<String> {
    let own = stick::all(&a.tape, lots, a.threads)?;
    let his = stick::read_rows(&a.rows)?;
    let mut out = String::from("set\tchecked\tnot_in_his_rows\tstart_differs\tfirst_differs\tlast_differs\tprints_differ\tusd_differs_over_1\tno_own_stick\n");
    let mut first_bad = Vec::new();
    for (set, is_a) in [("A", true), ("B", false)] {
        let ix: Vec<usize> = (0..lots.len())
            .filter(|&i| {
                lots.get(i)
                    .is_some_and(|l| l.a() == is_a && l.behind.is_some())
            })
            .collect();
        // 30 lots of the set spread over it, then every lot
        let step = (ix.len() / 30).max(1);
        let sample: Vec<usize> = ix.iter().copied().step_by(step).take(30).collect();
        for (name, list) in [
            (format!("{set}_30_lots"), &sample),
            (format!("{set}_every"), &ix),
        ] {
            let mut c = [0usize; 8];
            for &i in list {
                let (Some(l), mine) = (lots.get(i), own.get(i).copied().flatten()) else {
                    continue;
                };
                c[0] += 1;
                let Some(mine) = mine else {
                    c[7] += 1;
                    continue;
                };
                let Some(h) = his.get(&l.id) else {
                    c[1] += 1;
                    continue;
                };
                let bad = [
                    mine.t_quiet != h.t_quiet,
                    mine.t_first != h.t_first,
                    mine.t_last != h.t_last,
                    mine.prints != h.prints,
                    (mine.usd - h.usd).abs() > 1.0,
                ];
                for (slot, b) in c.iter_mut().skip(2).zip(bad) {
                    *slot += usize::from(b);
                }
                if bad.contains(&true) && first_bad.len() < 10 {
                    first_bad.push(format!("{:?} own {mine:?} his {h:?}", l.id));
                }
            }
            let _ = writeln!(out, "{name}\t{}", c.map(|x| x.to_string()).join("\t"));
        }
    }
    for line in first_bad {
        let _ = writeln!(out, "{line}");
    }
    // the own rows are used: they are compared above, and they cover every lot
    for (l, s) in lots.iter_mut().zip(own) {
        l.stick = s;
    }
    Ok(out)
}

/// Writes the tables; returns the main line and the word.
pub fn run(a: &Args) -> Result<String> {
    let mut lots = build(a)?;
    std::fs::create_dir_all(&a.out)?;
    let save = |name: &str, text: String| std::fs::write(a.out.join(name), text);
    save("rebuild.tsv", compare(a, &mut lots)?)?;
    let keep = main_set(&lots);
    save("blind.tsv", blind(&lots, &keep))?;
    let main: Vec<&Lot> = lots
        .iter()
        .zip(&keep)
        .filter(|(_, &k)| k)
        .map(|x| x.0)
        .collect();
    let (table, head) = test(&main);
    save("test.tsv", table.clone())?;
    save("outside.tsv", outside(&lots, &keep))?;
    save("thirds.tsv", thirds(&main))?;
    save("hand.txt", by_hand(a, &main)?)?;
    let head = head.context("no main reading")?;
    let part = |is_a: bool| {
        let v: Vec<&Lot> = main.iter().copied().filter(|l| l.a() == is_a).collect();
        row(&v, Mark2::Spent, 1_000)
    };
    let said = word(&head, part(true), part(false));
    let mut tail = String::new();
    if said == "the size of the push adds" {
        let v: Vec<Item> = main
            .iter()
            .filter_map(|l| item(l, Mark2::Spent, l.usd / 5.0))
            .collect();
        let mut t = String::from(HEAD);
        put(&mut t, "r_slope_of_spent", reading(&v, true, DEALS, DRAWS));
        tail = t.lines().nth(1).unwrap_or_default().to_string();
        save("r.tsv", t)?;
    }
    Ok(format!(
        "main set {:.2} lots a grid; {}\nword: {said}\n{tail}",
        n(main.len()) / GRIDS,
        table.lines().nth(1).unwrap_or_default()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lot(cell: u32, send: i64) -> Lot {
        Lot {
            id: (cell, 0, "X".to_string(), 1, send),
            order: Order {
                t_fill: send,
                t_blow: send,
                blow: 4.0,
                reference: 1.0,
            },
            behind: Some(4.0),
            depth: 1.0,
            fine: false,
            stop_after: None,
            usd: 0.0,
            p_in: 1.0,
            stick: None,
        }
    }

    #[test]
    fn a_lot_of_b_leaves_only_after_a_lot_of_a() {
        // sent before A, with A, within 60 s after it, later than 60 s after it
        let lots = [
            lot(SMALL, 100_000),
            lot(BIG, 99_000),
            lot(BIG, 100_000),
            lot(BIG, 160_000),
            lot(BIG, 160_001),
        ];
        assert_eq!(main_set(&lots), [true, true, true, false, true]);
    }
}
