//! `alpha-wickentry book touch` (the count) and `book touch-read` (its tables): what tells a dip from an avalanche at the -1 % touch, TK-1125,
//! protocol `kb/task/TK-1125/macd-exit/touch-prereg.md` (PS-1474); card `kb/task/TK-1125/touch-count.md`.
//! Owner: «нет тут надо конкретно разобраться как убрать лавины» · «запрещено пользоваться пересидкой как взломом системы».

pub mod count;
mod gates;
pub mod marks;
pub mod read;
pub mod world;

#[cfg(test)]
mod tests;

use anyhow::{Context, Result};
use std::collections::{HashMap, HashSet};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::time::Instant;

use super::walk::{self, Lot, Walked};
use super::{read as book_read, tsv, STORE};
use crate::wickentry::tape::{extend_last_day_to_month, DAY_MS, ROOT};
use count::{Item, Row, Set};
use world::Files;

/// 2026-12-19 00:00 UTC, the end of the data days (1 Oct - 18 Dec).
const DATA_END_MS: i64 = 20_806 * DAY_MS;
/// The coin the protocol leaves out.
const LEFT_OUT: &str = "LYNUSDT";

#[derive(clap::Args)]
pub struct Args {
    /// `fills.tsv` of the run of the blow entry (set B and the stop cell), one a grid
    #[arg(long, required = true, num_args = 1..)]
    pub b_fills: Vec<PathBuf>,
    /// the stored `book walk` table of these runs
    #[arg(long)]
    pub b_walk: PathBuf,
    /// `blow-orders.tsv` of these runs: the blow's start and size
    #[arg(long, required = true, num_args = 1..)]
    pub blow_orders: Vec<PathBuf>,
    /// `fills.tsv` of the run of the ladder (set A), one a grid
    #[arg(long, required = true, num_args = 1..)]
    pub a_fills: Vec<PathBuf>,
    /// the stored `book walk` table of these runs: the one-deposit selection is read from it as `book read` does
    #[arg(long)]
    pub a_walk: PathBuf,
    #[arg(long, default_value_t = 299)]
    pub b_cell: u32,
    /// the cell of set B's lots with the 1 % stop (gate (b))
    #[arg(long, default_value_t = 167)]
    pub stop_cell: u32,
    #[arg(long, default_value_t = 1)]
    pub a_cell: u32,
    #[arg(long, default_value = STORE)]
    pub store: PathBuf,
    #[arg(long, default_value = ROOT)]
    pub tape_root: PathBuf,
    /// `windows.tsv` of the run's contexts: the day's coin list
    #[arg(long, required = true, num_args = 1..)]
    pub windows: Vec<PathBuf>,
    #[arg(long, default_value = "/data/liq-vendor/all")]
    pub liq: PathBuf,
    /// the offset of the MACD bars of each grid, `phase:ms`
    #[arg(
        long,
        value_delimiter = ',',
        default_value = "0:125,250:187,500:0,750:62"
    )]
    pub macd_off: Vec<String>,
    /// a touch is looked for this long after the fill, ms (the protocol, amended: the engine's clock, from the fill's own print on)
    #[arg(long, default_value_t = 0)]
    pub clock_ms: i64,
    /// a book whose last message is older than this is unknown
    #[arg(long, default_value_t = walk::MAX_AGE_MS)]
    pub max_age_ms: i64,
    #[arg(long, default_value_t = 6)]
    pub threads: usize,
    /// the touched lots of each set printed by hand (gate (e))
    #[arg(long, default_value_t = 1)]
    pub hand: usize,
    /// a directory: touch.tsv, gates.txt, hand.txt
    #[arg(long)]
    pub out: PathBuf,
}

/// (phase, job, coin, side, fill ms)
type Fill = (String, String, String, i8, i64);

fn fill_of(l: &Lot) -> Fill {
    (l.phase.clone(), l.job.clone(), l.coin.clone(), l.sd, l.t_in)
}

/// The blow's start and size of every filled order of `cell`.
fn read_blows(paths: &[PathBuf], cell: u32) -> Result<HashMap<Fill, (i64, f64)>> {
    let mut out = HashMap::new();
    for path in paths {
        let (head, lines) = tsv::open(path)?;
        let at = tsv::places(
            &head,
            [
                "cell",
                "phase",
                "job",
                "coin",
                "sd",
                "t_blow_ms",
                "t_gone_ms",
                "gone",
                "blow_pct",
            ],
        )?;
        for line in lines {
            let line = line?;
            let [c, phase, job, coin, sd, blow, gone_ms, gone, pct] = tsv::fields(&line, &at)?;
            if tsv::parse::<u32>(c)? != cell || gone != "filled" {
                continue;
            }
            let key = (
                phase.into(),
                job.into(),
                coin.into(),
                tsv::parse(sd)?,
                tsv::parse(gone_ms)?,
            );
            out.insert(key, (tsv::parse(blow)?, tsv::parse(pct)?));
        }
    }
    Ok(out)
}

/// The ladder's centre of every lot of `cell`, keyed by (phase, job, coin, pos, lot).
type Centres = HashMap<(String, String, String, String, String), f64>;

fn read_centres(paths: &[PathBuf], cell: u32) -> Result<Centres> {
    let mut out = HashMap::new();
    for path in paths {
        let (head, lines) = tsv::open(path)?;
        let at = tsv::places(
            &head,
            ["cell", "phase", "job", "coin", "pos", "lot", "centre"],
        )?;
        for line in lines {
            let line = line?;
            let [c, phase, job, coin, pos, lot, centre] = tsv::fields(&line, &at)?;
            if tsv::parse::<u32>(c)? == cell {
                out.insert(
                    (
                        phase.into(),
                        job.into(),
                        coin.into(),
                        pos.into(),
                        lot.into(),
                    ),
                    tsv::parse(centre)?,
                );
            }
        }
    }
    Ok(out)
}

/// The fills (phase, job, coin, side, rung, ms) of the set `one500` of `book read`: a position's first lot, one 500 $ deposit over all coins.
fn one_deposit(walk: &Path, cell: u32) -> Result<HashSet<(Fill, String)>> {
    let mut rows = book_read::read_walk(walk, false)?;
    rows.retain(|r| r.cell == cell);
    let (_, first) = book_read::trades(&rows);
    Ok(book_read::one_order(&first, None)
        .0
        .into_iter()
        .map(|t| ((t.phase, t.job, t.coin, t.sd, t.t_in), t.rung))
        .collect())
}

/// The lots of a set with their stored result: the walk of all the cells read (the lots that leave together are one order).
struct Held {
    lots: Vec<Lot>,
    walked: Vec<Walked>,
}

fn held(
    fills: &[PathBuf],
    cells: &[u32],
    world: &Files,
    threads: usize,
    max_age_ms: i64,
) -> Result<Held> {
    let lots = walk::read_fills(fills, cells)?;
    let books = count::walk_books(&lots, world, threads, max_age_ms)?;
    let walked = walk::walk(&lots, &books, 0, max_age_ms);
    Ok(Held { lots, walked })
}

/// $ of a stored lot: through the book, the model's where it was not walked (as `book read`).
fn usd_of(l: &Lot, w: &Walked) -> f64 {
    w.real.map_or(l.net_usd, |r| r.2)
}

fn offsets(pairs: &[String]) -> Result<HashMap<String, i64>> {
    pairs
        .iter()
        .map(|p| {
            let (phase, ms) = p.split_once(':').context("--macd-off takes phase:ms")?;
            Ok((phase.to_string(), tsv::parse(ms)?))
        })
        .collect()
}

fn opt<T: std::fmt::Display>(v: Option<T>) -> String {
    v.map(|v| v.to_string()).unwrap_or_default()
}

/// The columns of `touch.tsv` before the marks.
const HEAD: &str = "set\tcell\tphase\tjob\tcoin\tpos\tlot\tsd\trung\tt_in_ms\tblow_ms\tp_in\tt_out_ms\thow\tnotional_usd\theld_status\theld_usd\tmfe_bps\tmae_bps\tlevel\tlook_ms\ttouch_ms\tout\tno_tape\tpre_book\tbook_old\tsell_book\tsell_px\tsell_usd\tstop_ms\tstop_book\tstop_px\tstop_usd\ty3_usd\tyinf_usd\tmfe1_bps\tmae1_bps\tmfe3_bps\tmae3_bps";

fn write_rows(path: &Path, items: &[Item], rows: &[Row]) -> Result<()> {
    let f = std::fs::File::create(path).with_context(|| format!("create {}", path.display()))?;
    let mut o = BufWriter::new(f);
    write!(o, "{HEAD}")?;
    for m in &marks::MARKS {
        write!(o, "\t{}", m.id)?;
    }
    writeln!(o)?;
    for r in rows {
        let Some(item) = items.get(r.item) else {
            continue;
        };
        let l = &item.lot;
        write!(
            o,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            item.set.name(),
            l.cell,
            l.phase,
            l.job,
            l.coin,
            l.pos,
            l.lot,
            l.sd,
            l.rung,
            l.t_in,
            item.blow_ms,
            l.p_in,
            l.t_out,
            l.how,
            l.notional(),
            item.held_status.name(),
            item.held_usd,
            l.mfe_bps,
            l.mae_bps,
            r.level,
            r.look,
        )?;
        let s = r.seen;
        let stop = s.and_then(|s| s.stop);
        write!(
            o,
            "\t{}\t{}\t{}",
            opt(s.map(|s| s.ms)),
            u8::from(r.out),
            u8::from(r.no_tape)
        )?;
        write!(
            o,
            "\t{}\t{}\t{}\t{}\t{}",
            opt(s.map(|s| s.pre.name())),
            opt(s.map(|s| u8::from(s.book_old))),
            opt(s.map(|s| s.sell.state.name())),
            opt(s.and_then(|s| s.sell.px)),
            opt(s.and_then(|s| s.sell.usd)),
        )?;
        write!(
            o,
            "\t{}\t{}\t{}\t{}\t{}\t{}",
            opt(stop.map(|x| x.0)),
            opt(stop.map(|x| x.1.state.name())),
            opt(stop.and_then(|x| x.1.px)),
            opt(stop.and_then(|x| x.1.usd)),
            opt(r.y3(item.held_usd)),
            opt(r.y_inf(item.held_usd)),
        )?;
        write!(
            o,
            "\t{}\t{}\t{}\t{}",
            opt(s.map(|s| s.to_look.mfe_bps)),
            opt(s.map(|s| s.to_look.mae_bps)),
            opt(s.map(|s| s.to_stop.mfe_bps)),
            opt(s.map(|s| s.to_stop.mae_bps)),
        )?;
        for i in 0..marks::N_MARKS {
            write!(
                o,
                "\t{}",
                opt(s.and_then(|s| s.marks.get(i).copied().flatten()))
            )?;
        }
        writeln!(o)?;
    }
    o.flush()?;
    Ok(())
}

pub fn run(args: &Args) -> Result<()> {
    let start = Instant::now();
    extend_last_day_to_month(DATA_END_MS);
    let world = Files::new(
        args.tape_root.clone(),
        args.store.clone(),
        args.liq.clone(),
        &args.windows,
        &[LEFT_OUT.to_string()],
    )?;
    let offs = offsets(&args.macd_off)?;
    let off_of = |phase: &str| {
        offs.get(phase)
            .copied()
            .with_context(|| format!("no --macd-off for grid {phase}"))
    };
    let (threads, age) = (args.threads, args.max_age_ms);
    let b = held(
        &args.b_fills,
        &[args.b_cell, args.stop_cell],
        &world,
        threads,
        age,
    )?;
    let a = held(&args.a_fills, &[args.a_cell], &world, threads, age)?;
    let blows = read_blows(&args.blow_orders, args.b_cell)?;
    let centres = read_centres(&args.a_fills, args.a_cell)?;
    let chosen = one_deposit(&args.a_walk, args.a_cell)?;

    let mut items = Vec::new();
    let mut no_blow = 0_usize;
    for (l, w) in b.lots.iter().zip(&b.walked) {
        if l.cell != args.b_cell || l.coin == LEFT_OUT {
            continue;
        }
        let blow = blows.get(&fill_of(l));
        no_blow += usize::from(blow.is_none());
        items.push(Item {
            set: Set::B,
            lot: l.clone(),
            blow_ms: blow.map_or(l.t_in, |x| x.0),
            blow_pct: blow.map(|x| x.1),
            macd_off: off_of(&l.phase)?,
            held_usd: usd_of(l, w),
            held_status: w.status,
        });
    }
    for (l, w) in a.lots.iter().zip(&a.walked) {
        if l.coin == LEFT_OUT || !chosen.contains(&(fill_of(l), l.rung.clone())) {
            continue;
        }
        let centre = centres.get(&(
            l.phase.clone(),
            l.job.clone(),
            l.coin.clone(),
            l.pos.clone(),
            l.lot.clone(),
        ));
        items.push(Item {
            set: Set::A,
            lot: l.clone(),
            blow_ms: l.t_in,
            blow_pct: centre.map(|c| (l.p_in - c).abs() / c * 100.0),
            macd_off: off_of(&l.phase)?,
            held_usd: usd_of(l, w),
            held_status: w.status,
        });
    }
    let loaded = start.elapsed().as_secs_f64();
    let rows = count::count(&items, &world, threads, age, args.clock_ms)?;
    let counted = start.elapsed().as_secs_f64();

    std::fs::create_dir_all(&args.out).with_context(|| format!("create {}", args.out.display()))?;
    write_rows(&args.out.join("touch.tsv"), &items, &rows)?;
    let mut report = format!(
        "book touch: clock {} ms; lots {} (B {}, A {}, one500 fills chosen {}); B lots without their blow order {no_blow}\n",
        args.clock_ms,
        items.len(),
        items.iter().filter(|i| i.set == Set::B).count(),
        items.iter().filter(|i| i.set == Set::A).count(),
        chosen.len(),
    );
    report.push_str(&gates::stored("A", &args.a_walk, &a.lots, &a.walked)?);
    report.push_str(&gates::stored(
        "B and the stop cell",
        &args.b_walk,
        &b.lots,
        &b.walked,
    )?);
    let stops: Vec<(Lot, f64)> = b
        .lots
        .iter()
        .zip(&b.walked)
        .filter(|(l, _)| l.cell == args.stop_cell && l.coin != LEFT_OUT)
        .map(|(l, w)| (l.clone(), usd_of(l, w)))
        .collect();
    report.push_str(&gates::against_the_stop_cell(&items, &rows, &stops));
    report.push_str(&gates::counts(&items, &rows));
    report.push_str(&format!(
        "wall: {loaded:.1} s the stored lots, {:.1} s the count, {:.1} s in all\n",
        counted - loaded,
        start.elapsed().as_secs_f64()
    ));
    let path = args.out.join("gates.txt");
    std::fs::write(&path, &report).with_context(|| format!("write {}", path.display()))?;
    let path = args.out.join("hand.txt");
    std::fs::write(&path, gates::by_hand(&items, &rows, &world, args.hand)?)
        .with_context(|| format!("write {}", path.display()))?;
    print!("{report}");
    Ok(())
}
