//! TK-1125 H-616 (`kb/task/TK-1125/assembly.md`): the levers in one deposit, one path of rows, then the set less one lever at a
//! time. Lots of one engine pass (live's limit and the one 0.05 % short at 4, 8 and 16 ms), the walk with the later sales of a stop,
//! the prints around each lot.
//! Owner: «напоминаю что мы ищем взлом а не опровержение предыдущей версии».

mod exits;
mod extras;
mod falls;
mod forward;
mod gaps;
mod gone;
mod levers;
mod read;
mod rows;
mod site;
#[cfg(test)]
mod tests;

use std::path::PathBuf;

use anyhow::{ensure, Context, Result};
use chrono::NaiveDate;

/// The flights of the run, ms: live's cell and the near limit's at each.
const CELLS: [(i64, u32, u32); 3] = [(4, 3404, 7101), (8, 3408, 7108), (16, 3416, 7116)];
/// The roads the site's books are read at: 4 ms (the engine's pass) and 6 ms (`site-sets.md`, the road of 6 ms).
const SITE_CELLS: [(i64, u32, u32); 2] = [(4, 3404, 7101), (6, 3406, 7106)];

/// The same pair at any flight, for the readings that take the flight they are given (`--clean`, `--widths`, `--size`): the
/// delay that carries the marks is one word of the call (7 ms = the news and an order 3 ms on its way).
fn cells_at(flight: i64) -> (i64, u32, u32) {
    CELLS
        .iter()
        .find(|c| c.0 == flight)
        .copied()
        .unwrap_or_else(|| {
            let f = u32::try_from(flight).unwrap_or(0);
            (flight, 3400 + f, 7100 + f)
        })
}
/// H-634 reads version 4's near-limit cell at 4 ms.
pub const SCORE_CELL: u32 = 7101;
/// The same cell at 8 ms (H-635's slow robot).
pub const SLOW_CELL: u32 = 7108;
/// The assembly's 16 ms near limit, under the old post-only rule.
const OLD_SLOWEST: u32 = 7116;
/// H-636: 7107 whose stop does not wait for the news of the fill.
const ONCE_CELL: u32 = 7117;
/// The same two where an order standing at the extreme also fills on a print at its price (engine key `tc=1`).
const TOUCH: [(i64, u32, u32); 2] = [(4, 7201, 7301), (8, 7208, 7308)];

#[derive(clap::Args)]
pub struct Args {
    /// a range: `dir from to work usd lots fall` - the honest look's directory, the days, the pass's directory (`sn/`, `walk.tsv`,
    /// `store/`) and live's gate on the fine step
    #[arg(long, num_args = 7, required = true)]
    pub range: Vec<String>,
    /// write `work/in/p<grid>/` (fills and trigger gaps) for the walk of the later sales, and stop
    #[arg(long)]
    pub gaps: bool,
    #[arg(long, default_value = alpha::wickentry::tape::ROOT)]
    pub tape: PathBuf,
    #[arg(long, default_value = "/data/bars/m42")]
    pub bars: PathBuf,
    #[arg(long, default_value_t = 2)]
    pub threads: usize,
    #[arg(long)]
    pub out: PathBuf,
    /// only the rows whose names start so, beside live: at 4 and 8 ms, no touch cell loaded
    #[arg(long)]
    pub only: Option<String>,
    /// H-620: the exits on version 4, the falls of versions 1 and 4, the levers on them (4 and 8 ms)
    #[arg(long)]
    pub exits: bool,
    /// H-620: `--exits` stops after the exits' tables (no falls of the versions, levers or stop rule)
    #[arg(long)]
    pub no_levers: bool,
    /// H-620: the levers without their random draws (2 in place of 2 000): for a re-reading of the stop rule's tables
    #[arg(long)]
    pub few_lever_draws: bool,
    /// H-619 (`kb/task/TK-1125/forward.md`): choose the levers on one range, read on the other
    #[arg(long)]
    pub forward: bool,
    /// `--forward`: February - July's blocks redrawn for the marks of `clean-2025.md`, and stop
    #[arg(long, requires = "forward")]
    pub widths: bool,
    /// `clean-2025/prereg.md`: one range, the frozen sets and columns, the marks
    #[arg(long, conflicts_with_all = ["forward", "versions", "exits", "site", "only", "variants", "gaps", "after_fill", "second_cells"])]
    pub clean: bool,
    /// `--clean`: the health counts alone, no $, and stop
    #[arg(long, requires = "clean")]
    pub health: bool,
    /// H-621: the four versions of `rows/versions.rs` instead of the page's rows, at `--flights`
    #[arg(long)]
    pub versions: bool,
    /// the flight that gives the word of `--clean`: the robot is written at it alone, ms
    #[arg(long, default_value_t = 4)]
    pub main_flight: i64,
    /// the clocks `--forward` and `--versions` read, ms
    #[arg(long, value_delimiter = ',', default_value = "4")]
    pub flights: Vec<i64>,
    /// H-621: the same ranges under the stored rule, `--range`'s seven words, to say what changed by lots
    #[arg(long, num_args = 7)]
    pub stored_range: Vec<String>,
    /// H-632: the second orders' cells of each range, `news_id:row_id:label`; the tables of `rows/second.rs`
    #[arg(long, num_args = 1.., requires = "second_range", conflicts_with_all = ["versions", "site", "only", "variants", "exits", "forward", "widths", "after_fill"])]
    pub second_cells: Vec<String>,
    /// H-632: the second orders' pass of each range, `--range`'s seven words
    #[arg(long, num_args = 7)]
    pub second_range: Vec<String>,
    /// H-632: the directory of each range's second orders as `book second-orders` wrote them (`p*/second.tsv`)
    #[arg(long, num_args = 1..)]
    pub second_fates: Vec<PathBuf>,
    /// H-623: one `cell:flight:bounce` to each `--range`, that range's near-limit cell of the run; the tables of `rows/earlier.rs`
    #[arg(long, num_args = 1.., conflicts_with_all = ["versions", "site", "only"])]
    pub variants: Vec<String>,
    /// H-634: one score of all signs on version 4 with a third (`rows/score/`): `signs` writes the signs and the count,
    /// `eye` the planted check, `read` the score both ways and the rows
    #[arg(long, value_parser = ["signs", "eye", "read"], requires = "signs_file", conflicts_with_all = ["versions", "site", "only", "variants", "exits", "forward", "after_fill", "second_cells"])]
    pub score: Option<String>,
    /// H-634: the file of the signs, written by `--score signs` and read by the other two
    #[arg(long)]
    pub signs_file: Option<PathBuf>,
    /// H-635: the brake's rows and the switch-off lines on version 4 with a third (`rows/brake/`)
    #[arg(long, requires = "slow_range", conflicts_with_all = ["score", "versions", "site", "only", "variants", "exits", "forward", "after_fill", "second_cells"])]
    pub brake: bool,
    /// H-635: the switch-off lines alone, the brake's rows left as they are
    #[arg(long, requires = "brake")]
    pub brake_lines: bool,
    /// H-635: the brake's form for the launch as a row, at 4 and 8 ms
    #[arg(long, requires = "brake", conflicts_with = "brake_lines")]
    pub brake_launch: bool,
    /// H-638: `flight:cell`, version 4 with a third on that cell of every `--range`: rows, months and lots (`rows/brake/cell.rs`)
    #[arg(long, requires = "brake", conflicts_with_all = ["brake_lines", "brake_launch", "delay_tail"])]
    pub brake_cell: Option<String>,
    /// H-636: the tail of the delay on version 4 with a third (`rows/brake/tail.rs`); `--range` the 4 ms lots, `--slow-range` the
    /// 8 ms lots, `--old-range` the 4 and 16 ms lots of the old post-only rule
    #[arg(long, requires_all = ["brake", "old_range"], conflicts_with_all = ["brake_lines", "brake_launch"])]
    pub delay_tail: bool,
    #[arg(long, num_args = 7)]
    pub old_range: Vec<String>,
    /// H-636: the same ranges' 7 and 12 ms lots; then the rows of the road of 7 ms, `--range` walked at 7 and 12 ms too
    #[arg(long, num_args = 7, requires = "delay_tail")]
    pub mid_range: Vec<String>,
    /// H-636: the road of version 1 (without it version 4's); one version a run, both did not fit in memory
    #[arg(long, requires = "mid_range")]
    pub road_one: bool,
    /// H-636: version 4's one row of 7 ms with the news counted once after the fill (cell 7117 of `--mid-range`)
    #[arg(long, requires = "mid_range", conflicts_with = "road_one")]
    pub road_once: bool,
    /// H-636: only the silent robot and the far stop, on version 4's 4 ms lots and its 7 ms lots (`rows-<ms>.tsv`, `robot-<ms>.txt`)
    #[arg(long, requires = "mid_range", conflicts_with_all = ["road_one", "road_once"])]
    pub silent_only: bool,
    /// H-635: the switch-off line at the road of an order, on version 4's stored 4, 6 and 8 ms lots (`rows/brake/road.rs`)
    #[arg(long, conflicts_with_all = ["brake", "score", "versions", "site", "only", "variants", "exits", "forward", "after_fill", "second_cells"])]
    pub brake_road: bool,
    /// H-640: a larger order while the deposit stands near its top (`rows/brake/gas.rs`); `--range` version 4's lots,
    /// `--stick-cells` `flight:version4_cell:sticks_cell`, `--second-range` the sticks' lots, `--quotes` the books of version 4's
    /// lots range by range, then of the sticks'
    #[arg(long, requires_all = ["stick_cells", "second_range", "quotes"], conflicts_with_all = ["brake", "sticks", "score", "versions", "site", "only", "variants", "exits", "forward", "after_fill", "second_cells", "brake_road"])]
    pub brake_gas: bool,
    /// with `--brake-gas`: item 7's rows on SET (an order ceiling, the size by stop + slip) in place of the grid's
    #[arg(long, requires = "brake_gas")]
    pub gas_ceil: bool,
    /// H-635: the same ranges' 8 ms lots, `--range`'s seven words
    #[arg(long, num_args = 7)]
    pub slow_range: Vec<String>,
    /// H-641, item 1: the way from the moments a lot is stops ahead, on version 4's stored lots (`rows/add/`)
    #[arg(long, conflicts_with_all = ["versions", "site", "only", "exits", "forward", "after_fill"])]
    pub add_count: bool,
    /// H-641, item 3: `flight:cell`, the rows of the added part on that cell of every `--range`
    #[arg(long, conflicts_with_all = ["versions", "site", "only", "exits", "forward", "after_fill", "add_count", "brake"])]
    pub add: Option<String>,
    /// H-631: the first 100 ms after the fill on version 4 (`rows/after/`), at `--flights`
    #[arg(long, conflicts_with_all = ["versions", "site", "only", "exits", "forward"])]
    pub after_fill: bool,
    /// H-633: `count`, `bar` or `tables` of the 3 - 5 % sticks beside version 4 (`rows/sticks.rs`)
    #[arg(long, requires_all = ["stick_cells", "second_range"], conflicts_with_all = ["versions", "site", "only", "variants", "exits", "forward", "widths", "after_fill", "second_cells"])]
    pub sticks: Option<String>,
    /// every order the `--stick-cells` of each `--range` sent, filled or not, as `alpha-rows`' `sends-` tables, and stop
    #[arg(long, requires = "stick_cells", conflicts_with_all = ["sticks", "gaps"])]
    pub sends: bool,
    /// H-633: `flight:version4_cell:sticks_cell`, the first of `--range`, the second of `--second-range`
    #[arg(long, num_args = 1..)]
    pub stick_cells: Vec<String>,
    /// H-633 beside set 2 in `--clean`, `--gaps` and `--widths`: `flight:cell` of the 3 - 5 % sticks and, after it,
    /// `flight:version4_cell:sticks_cell` of the slower flight of row H; read in `--second-range`'s work of each range (without it,
    /// in `--range`'s own)
    #[arg(long, num_args = 1..=2, conflicts_with_all = ["versions", "site", "only", "variants", "exits", "after_fill", "second_cells", "sticks"])]
    pub set_cells: Vec<String>,
    /// write the site's countings of these books (`1`, `2`, `3`, `4`, `4n`, in this order; `site.rs`) and stop
    #[arg(long, num_args = 1.., requires = "quotes")]
    pub site: Vec<String>,
    /// `book walk --quotes` of each range's lots, in the order of the ranges
    #[arg(long, num_args = 1..)]
    pub quotes: Vec<PathBuf>,
    /// with `--site`: write what the size plan reads (`site/size.rs`) in place of the countings
    #[arg(long, requires = "site")]
    pub size: bool,
    /// the flight of `--size`'s lots and quotes, ms
    #[arg(long, default_value_t = 4)]
    pub size_flight: i64,
    /// the road of `--site`'s lots and quotes, ms (4 or 6), and with `--gaps` of the lots whose stops it prices
    #[arg(long, default_value_t = 4)]
    pub site_flight: i64,
    /// go on where a stopped lot has no print at or past its stop: `--gaps` writes it a gap of 0, the reading keeps its
    /// stored exit; without it either one stops
    #[arg(long)]
    pub no_crossing_ok: bool,
}

/// `--set-cells`: S's cell at the reading's flight; set 2's and S's cells at the slower one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Beside {
    pub s: (i64, u32),
    /// (flight, set 2's cell, S's cell)
    pub slow: Option<(i64, u32, u32)>,
}

impl Beside {
    /// The cells to read, each with its flight.
    pub fn asked(self) -> Vec<(i64, u32)> {
        let mut out = vec![self.s];
        if let Some((flight, v4, s)) = self.slow {
            out.extend([(flight, v4), (flight, s)]);
        }
        out
    }
}

impl Args {
    pub fn set_cells(&self) -> Result<Option<Beside>> {
        let Some(first) = self.set_cells.first() else {
            return Ok(None);
        };
        let numbers = |word: &str| -> Result<Vec<i64>> {
            word.split(':')
                .map(|x| x.parse().with_context(|| format!("--set-cells {word}")))
                .collect()
        };
        let [flight, cell] = numbers(first)?[..] else {
            anyhow::bail!("--set-cells {first}: flight:cell first");
        };
        let slow = match self.set_cells.get(1) {
            None => None,
            Some(word) => {
                let [flight, v4, s] = numbers(word)?[..] else {
                    anyhow::bail!("--set-cells {word}: flight:version4_cell:sticks_cell second");
                };
                Some((flight, u32::try_from(v4)?, u32::try_from(s)?))
            }
        };
        Ok(Some(Beside {
            s: (flight, u32::try_from(cell)?),
            slow,
        }))
    }
}

/// One range of the study.
pub struct Span {
    pub dir: PathBuf,
    pub from: NaiveDate,
    pub to: NaiveDate,
    pub work: PathBuf,
    /// `usd lots fall`
    pub gate: [f64; 3],
}

fn spans(words: &[String]) -> Result<Vec<Span>> {
    words
        .chunks(7)
        .map(|c| {
            let [dir, from, to, work, usd, lots, fall] = c else {
                anyhow::bail!("--range takes seven words");
            };
            let span = Span {
                dir: dir.into(),
                from: from.parse().with_context(|| from.clone())?,
                to: to.parse().with_context(|| to.clone())?,
                work: work.into(),
                gate: [usd.parse()?, lots.parse()?, fall.parse()?],
            };
            ensure!(
                crate::fastturn::allowed(span.from, span.to) && span.from < span.to,
                "days outside the study"
            );
            Ok(span)
        })
        .collect()
}

/// The range whose steps range `i` starts under: the one before it. Ranges of variants stand side by side on the same days, so
/// theirs is the latest one that ends before `i` starts.
fn carry_of(spans: &[Span], i: usize, variants: bool) -> Option<&Span> {
    let before = spans.get(..i)?;
    if !variants {
        return before.last();
    }
    let from = spans.get(i)?.from;
    before.iter().rev().find(|c| c.to < from)
}

pub fn run(a: &Args) -> Result<()> {
    let spans_of = |words: &[String]| spans(words);
    let old = spans_of(&a.stored_range)?;
    let spans = spans_of(&a.range)?;
    let cells = rows::second::cells(&a.second_cells)?;
    let second = spans_of(&a.second_range)?;
    let variants = a
        .variants
        .iter()
        .map(|v| rows::earlier::Variant::parse(v))
        .collect::<Result<Vec<_>>>()?;
    let small = a.set_cells()?;
    // every variant against every range for `--gaps`, else one to each range: before anything long is read
    for (i, v) in variants.iter().enumerate() {
        for (k, s) in spans.iter().enumerate() {
            if a.gaps || i == k {
                v.check(&s.work)?;
            }
        }
    }
    if a.gaps {
        // under `--second-cells` the walk of the later sales is the second orders' alone, else the variants' beside the rows'
        // the cells of the flights read: 7 ms is none of the fixed pairs, and without them its lots are not walked
        let flights = a.flights.iter().flat_map(|&f| {
            let (_, live, near) = cells_at(f);
            [(live, f), (near, f)]
        });
        let mut extra: Vec<(u32, i64)> = if let Some(set) = small {
            set.asked()
                .into_iter()
                .map(|(f, c)| (c, f))
                .chain(flights)
                .collect()
        } else if cells.is_empty() && variants.is_empty() {
            flights.collect()
        } else if cells.is_empty() {
            variants.iter().map(|v| (v.cell, v.flight)).collect()
        } else {
            cells
                .iter()
                .flat_map(|c| a.flights.iter().map(move |&f| (c.news, f)))
                .collect()
        };
        if a.site_flight != 4 {
            // the road's two cells, and cell 1504 (it charges an exit without a book) at the same road
            let &(f, live, near) = SITE_CELLS
                .iter()
                .find(|c| c.0 == a.site_flight)
                .context("--site-flight: 4 or 6")?;
            extra.extend([(live, f), (near, f), (1504, f)]);
        }
        for s in if cells.is_empty() { &spans } else { &second } {
            print!("{}", gaps::write(s, &a.tape, a.no_crossing_ok, &extra)?);
        }
        return Ok(());
    }
    std::fs::create_dir_all(&a.out).with_context(|| a.out.display().to_string())?;
    if a.sends {
        for s in &spans {
            rows::sticks::sends(a, s)?;
        }
        return Ok(());
    }
    if a.delay_tail && !a.mid_range.is_empty() {
        let each = |words: &[String], cells: &[(i64, u32)]| -> Result<Vec<read::Range>> {
            let spans = spans_of(words)?;
            spans
                .iter()
                .enumerate()
                .map(|(i, s)| {
                    let carry = i.checked_sub(1).and_then(|k| spans.get(k));
                    read::range(a, s, carry, Some(cells))
                })
                .collect()
        };
        if a.road_once {
            let mid = each(&a.mid_range, &[(7, ONCE_CELL)])?;
            return rows::brake::tail::run_once(a, &spans, &mid);
        }
        let one = |id: u32, other: u32| if a.road_one { id } else { other };
        let four = each(&a.range, &[(4, one(3404, SCORE_CELL))])?;
        if a.silent_only {
            let mid = each(&a.mid_range, &[(7, 7107)])?;
            return rows::brake::tail::run_silent(a, &spans, &four, &mid);
        }
        let slow = each(&a.slow_range, &[(8, one(3408, SLOW_CELL))])?;
        let old = each(&a.old_range, &[(16, one(3416, OLD_SLOWEST))])?;
        let cells = [(7, one(3407, 7107)), (12, one(3412, 7112))];
        let mid = each(&a.mid_range, &cells)?;
        return rows::brake::tail::run_road(a, &spans, &four, &slow, &old, &mid);
    }
    if a.add_count {
        let mut read = Vec::new();
        for (i, s) in spans.iter().enumerate() {
            let carry = i.checked_sub(1).and_then(|k| spans.get(k));
            read.push(read::range(a, s, carry, Some(&[(4, SCORE_CELL)]))?);
        }
        return rows::add::write_count(a, &read);
    }
    if let Some(word) = &a.add {
        return rows::add::write_rows(a, &spans, word);
    }
    if a.brake_road {
        let mut read = Vec::new();
        for (i, s) in spans.iter().enumerate() {
            let carry = i.checked_sub(1).and_then(|k| spans.get(k));
            read.push(read::range(a, s, carry, Some(&rows::brake::road::CELLS))?);
        }
        return rows::brake::road::run(a, &spans, &read);
    }
    if let Some(word) = &a.brake_cell {
        return rows::brake::cell::run(a, &spans, word);
    }
    if a.brake {
        let slow_spans = spans_of(&a.slow_range)?;
        let (mut read, mut slow) = (Vec::new(), Vec::new());
        for (spans, cell, out) in [
            (&spans, (4, SCORE_CELL), &mut read),
            (&slow_spans, (8, SLOW_CELL), &mut slow),
        ] {
            for (i, s) in spans.iter().enumerate() {
                let carry = i.checked_sub(1).and_then(|k| spans.get(k));
                out.push(read::range(a, s, carry, Some(&[cell]))?);
            }
        }
        if a.delay_tail {
            let old_spans = spans_of(&a.old_range)?;
            let mut old = Vec::new();
            for (i, s) in old_spans.iter().enumerate() {
                let carry = i.checked_sub(1).and_then(|k| old_spans.get(k));
                old.push(read::range(
                    a,
                    s,
                    carry,
                    Some(&[(4, SCORE_CELL), (16, OLD_SLOWEST)]),
                )?);
            }
            return rows::brake::tail::run(a, &spans, &read, &slow, &old);
        }
        return rows::brake::run(a, &spans, &read, &slow_spans, &slow);
    }
    if let Some(stage) = &a.score {
        let mut read = Vec::new();
        for (i, s) in spans.iter().enumerate() {
            let carry = i.checked_sub(1).and_then(|k| spans.get(k));
            read.push(read::range(a, s, carry, Some(&[(4, SCORE_CELL)]))?);
        }
        return rows::score::run(a, stage, &spans, &read);
    }
    // each range after the first remembers the steps the one before it ended under
    let mut read = Vec::new();
    for (i, s) in spans.iter().enumerate() {
        let carry = carry_of(&spans, i, !variants.is_empty());
        let one: Vec<(i64, u32)> = match variants.get(i) {
            Some(v) => vec![(v.flight, v.cell)],
            None => a
                .stick_cells
                .iter()
                .map(|w| rows::sticks::Clock::parse(w).map(|c| (c.flight, c.v4)))
                .collect::<Result<_>>()?,
        };
        read.push(read::range(
            a,
            s,
            carry,
            (!one.is_empty()).then_some(one.as_slice()),
        )?);
    }
    if a.brake_gas {
        ensure!(
            second.len() == read.len(),
            "--second-range: one to each --range"
        );
        let s = a
            .stick_cells
            .first()
            .map(|w| rows::sticks::Clock::parse(w))
            .context("--stick-cells")??;
        let mut sticks = Vec::new();
        if s.s != 0 {
            for (i, x) in second.iter().enumerate() {
                let carry = i.checked_sub(1).and_then(|k| second.get(k));
                sticks.push(read::range(a, x, carry, Some(&[(s.flight, s.s)]))?);
            }
        }
        let slow_spans = spans_of(&a.slow_range)?;
        let mut slow = Vec::new();
        for (i, x) in slow_spans.iter().enumerate() {
            let carry = i.checked_sub(1).and_then(|k| slow_spans.get(k));
            slow.push(read::range(a, x, carry, Some(&[(8, SLOW_CELL)]))?);
        }
        return rows::brake::gas::run(a, &spans, &read, &second, &sticks, &slow_spans, &slow);
    }
    if let Some(stage) = &a.sticks {
        ensure!(
            second.len() == read.len(),
            "--second-range: one to each --range"
        );
        let clocks = a
            .stick_cells
            .iter()
            .map(|w| rows::sticks::Clock::parse(w))
            .collect::<Result<Vec<_>>>()?;
        let mut sticks = Vec::new();
        for (i, s) in second.iter().enumerate() {
            let asked: Vec<(i64, u32)> = clocks.iter().map(|c| (c.flight, c.s)).collect();
            let carry = i.checked_sub(1).and_then(|k| second.get(k));
            sticks.push(read::range(a, s, carry, Some(&asked))?);
        }
        return rows::sticks::write(a, stage, &clocks, &spans, &read, &sticks);
    }
    if !cells.is_empty() {
        ensure!(
            second.len() == read.len() && a.second_fates.len() == read.len(),
            "--second-range and --second-fates: one to each --range"
        );
        let asked: Vec<(i64, u32)> = a
            .flights
            .iter()
            .flat_map(|&f| cells.iter().map(move |c| (f, c.news)))
            .collect();
        let mut after = Vec::new();
        for (i, s) in second.iter().enumerate() {
            let carry = i.checked_sub(1).and_then(|k| second.get(k));
            after.push(read::range(a, s, carry, Some(&asked))?);
        }
        return rows::second::write(a, &cells, &read, &after);
    }
    if !variants.is_empty() {
        ensure!(
            variants.len() == read.len(),
            "--variants: one to each --range"
        );
        return rows::earlier::write(a, &variants, &read);
    }
    let mut beside = Vec::new();
    if let Some(cells) = small {
        let of = if second.is_empty() { &spans } else { &second };
        ensure!(
            of.len() == spans.len(),
            "--second-range: one to each --range"
        );
        for (i, s) in of.iter().enumerate() {
            let carry = i.checked_sub(1).and_then(|k| of.get(k));
            beside.push(read::range(a, s, carry, Some(&cells.asked()))?);
        }
    }
    if a.widths {
        return match small {
            Some(_) => forward::write_set_widths(a, &read, &beside),
            None => forward::write_widths(a, &read),
        };
    }
    if a.clean {
        return forward::write_clean(a, &read, &beside);
    }
    if a.forward {
        return forward::write(a, &read);
    }
    if a.after_fill {
        return rows::after::write(a, &read);
    }
    if a.versions {
        let mut stored = Vec::new();
        for (i, s) in old.iter().enumerate() {
            let carry = i.checked_sub(1).and_then(|k| old.get(k));
            stored.push(read::range(a, s, carry, None)?);
        }
        return rows::versions::write(a, &read, &stored);
    }
    if a.exits {
        exits::write(a, &read)
    } else if a.site.is_empty() {
        rows::write(a, &read)
    } else {
        site::write(a, &spans, &read)
    }
}
