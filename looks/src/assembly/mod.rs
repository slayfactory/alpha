//! TK-1125 H-616 (`kb/task/TK-1125/assembly.md`): the levers in one deposit. Lots of one engine pass (live's limit and the one
//! 0.05 % short at 4, 8 and 16 ms), the walk with the later sales of a stop, the prints around each lot. Left after TK-1128: the
//! gaps of the walk, the stick and doubling readings, the clean and forward rows, the site's feeds.
//! Owner: «напоминаю что мы ищем взлом а не опровержение предыдущей версии».

mod forward;
mod gaps;
mod levers;
mod read;
mod rows;
mod site;
#[cfg(test)]
mod tests;

use std::path::PathBuf;

use anyhow::{anyhow, ensure, Context, Result};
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
    /// H-619 (`kb/task/TK-1125/forward.md`): choose the levers on one range, read on the other
    #[arg(long)]
    pub forward: bool,
    /// `--forward`: February - July's blocks redrawn for the marks of `clean-2025.md`, and stop
    #[arg(long, requires = "forward")]
    pub widths: bool,
    /// `clean-2025/prereg.md`: one range, the frozen sets and columns, the marks
    #[arg(long, conflicts_with_all = ["forward", "site", "variants", "gaps"])]
    pub clean: bool,
    /// `--clean`: the health counts alone, no $, and stop
    #[arg(long, requires = "clean")]
    pub health: bool,
    /// the flight that gives the word of `--clean`: the robot is written at it alone, ms
    #[arg(long, default_value_t = 4)]
    pub main_flight: i64,
    /// the clocks `--forward`, `--clean` and `--gaps` read, ms
    #[arg(long, value_delimiter = ',', default_value = "4")]
    pub flights: Vec<i64>,
    /// H-632: the second orders' pass of each range, `--range`'s seven words
    #[arg(long, num_args = 7)]
    pub second_range: Vec<String>,
    /// H-623, with `--gaps`: `cell:flight:bounce` of the run's near-limit cells whose later sales the walk takes (`rows/earlier.rs`)
    #[arg(long, num_args = 1.., requires = "gaps", conflicts_with_all = ["site"])]
    pub variants: Vec<String>,
    /// H-633: `count`, `bar` or `tables` of the 3 - 5 % sticks beside version 4 (`rows/sticks.rs`)
    #[arg(long, requires_all = ["stick_cells", "second_range"], conflicts_with_all = ["site", "variants", "forward", "widths"])]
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
    #[arg(long, num_args = 1..=2, conflicts_with_all = ["site", "variants", "sticks"])]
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
    /// with `--site`: the size plan's files too, into this directory, from the ranges after the first `--size-from` (what a
    /// second run with `--size` over those ranges writes; each range is read once)
    #[arg(long, requires = "site", conflicts_with = "size")]
    pub size_out: Option<PathBuf>,
    #[arg(long, default_value_t = 1, requires = "size_out")]
    pub size_from: usize,
    /// one range and one cell in work at a time: less memory, more time (`--size` alone always reads so)
    #[arg(long)]
    pub one_by_one: bool,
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

pub fn run(a: &Args) -> Result<()> {
    ensure!(
        a.gaps
            || a.sticks.is_some()
            || a.sends
            || a.widths
            || a.clean
            || a.forward
            || !a.site.is_empty(),
        "assembly: one of --gaps, --sticks, --sends, --widths, --clean, --forward, --site"
    );
    let ranges = spans(&a.range)?;
    let second = spans(&a.second_range)?;
    let variants = a
        .variants
        .iter()
        .map(|v| rows::earlier::Variant::parse(v))
        .collect::<Result<Vec<_>>>()?;
    let small = a.set_cells()?;
    // every variant against every range for `--gaps`: before anything long is read
    for v in &variants {
        for s in &ranges {
            v.check(&s.work)?;
        }
    }
    if a.gaps {
        // the walk of the later sales: the variants' beside the rows'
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
        } else if variants.is_empty() {
            flights.collect()
        } else {
            variants.iter().map(|v| (v.cell, v.flight)).collect()
        };
        if a.site_flight != 4 {
            // the road's two cells, and cell 1504 (it charges an exit without a book) at the same road
            let &(f, live, near) = SITE_CELLS
                .iter()
                .find(|c| c.0 == a.site_flight)
                .context("--site-flight: 4 or 6")?;
            extra.extend([(live, f), (near, f), (1504, f)]);
        }
        for s in &ranges {
            print!("{}", gaps::write(s, &a.tape, a.no_crossing_ok, &extra)?);
        }
        return Ok(());
    }
    std::fs::create_dir_all(&a.out).with_context(|| a.out.display().to_string())?;
    if a.sends {
        for s in &ranges {
            rows::sticks::sends(a, s)?;
        }
        return Ok(());
    }
    let own: Vec<(i64, u32)> = a
        .stick_cells
        .iter()
        .map(|w| rows::sticks::Clock::parse(w).map(|c| (c.flight, c.v4)))
        .collect::<Result<_>>()?;
    // the size plan's first range remembers no earlier one: read again, without it
    let second_reading = match &a.size_out {
        Some(_) => {
            ensure!(
                a.size_from > 0 && a.size_from < ranges.len(),
                "--size-from: a range after the first"
            );
            Some(ranges.get(a.size_from).context("--size-from")?)
        }
        None => None,
    };
    // each range after the first remembers the steps the one before it ended under (the days of its list, nothing of its
    // reading), so the ranges are read side by side
    let asked = (!own.is_empty()).then_some(own.as_slice());
    let jobs: Vec<(&Span, Option<&Span>)> = ranges
        .iter()
        .enumerate()
        .map(|(i, s)| (s, i.checked_sub(1).and_then(|k| ranges.get(k))))
        .chain(second_reading.map(|s| (s, None)))
        .collect();
    // `--size` alone and `--one-by-one` go range by range: the year's lots and two ranges in work at once take 20 GB
    let mut read = if a.size || a.one_by_one {
        jobs.iter()
            .map(|&(s, carry)| read::range(a, s, carry, asked))
            .collect::<Result<Vec<_>>>()?
    } else {
        std::thread::scope(|scope| {
            let running: Vec<_> = jobs
                .iter()
                .map(|&(s, carry)| scope.spawn(move || read::range(a, s, carry, asked)))
                .collect();
            running
                .into_iter()
                .map(|j| j.join().map_err(|_| anyhow!("a range's reader failed"))?)
                .collect::<Result<Vec<_>>>()
        })?
    };
    let again = second_reading.and_then(|_| read.pop());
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
        return rows::sticks::write(a, stage, &clocks, &ranges, &read, &sticks);
    }
    let mut beside = Vec::new();
    if let Some(cells) = small {
        let of = if second.is_empty() { &ranges } else { &second };
        ensure!(
            of.len() == ranges.len(),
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
    site::write(a, &ranges, &read, again.as_ref())
}
