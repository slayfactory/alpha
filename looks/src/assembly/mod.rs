//! TK-1125 H-616 (`kb/task/TK-1125/assembly.md`): the levers in one deposit, one path of rows, then the set less one lever at a
//! time. Lots of one engine pass (live's limit and the one 0.05 % short at 4, 8 and 16 ms), the walk with the later sales of a stop,
//! the prints around each lot.
//! Owner: «напоминаю что мы ищем взлом а не опровержение предыдущей версии».

mod gaps;
mod read;
mod rows;
mod site;

use std::path::PathBuf;

use anyhow::{ensure, Context, Result};
use chrono::NaiveDate;

/// The flights of the run, ms: live's cell and the near limit's at each.
const CELLS: [(i64, u32, u32); 3] = [(4, 3404, 7101), (8, 3408, 7108), (16, 3416, 7116)];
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
    /// H-621: the four versions of `rows/versions.rs` instead of the page's rows, at `--flights`
    #[arg(long)]
    pub versions: bool,
    #[arg(long, value_delimiter = ',', default_value = "4")]
    pub flights: Vec<i64>,
    /// H-621: the same ranges under the stored rule, `--range`'s seven words, to say what changed by lots
    #[arg(long, num_args = 7)]
    pub stored_range: Vec<String>,
    /// H-632: the second orders' cells of each range, `news_id:row_id:label`; the tables of `rows/second.rs`
    #[arg(long, num_args = 1.., requires = "second_range", conflicts_with_all = ["versions", "site", "only"])]
    pub second_cells: Vec<String>,
    /// H-632: the second orders' pass of each range, `--range`'s seven words
    #[arg(long, num_args = 7)]
    pub second_range: Vec<String>,
    /// H-632: the directory of each range's second orders as `book second-orders` wrote them (`p*/second.tsv`)
    #[arg(long, num_args = 1..)]
    pub second_fates: Vec<PathBuf>,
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
    /// go on where a stopped lot has no print at or past its stop: `--gaps` writes it a gap of 0, the reading keeps its
    /// stored exit; without it either one stops
    #[arg(long)]
    pub no_crossing_ok: bool,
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
    let spans_of = |words: &[String]| spans(words);
    let old = spans_of(&a.stored_range)?;
    let spans = spans_of(&a.range)?;
    let cells = rows::second::cells(&a.second_cells)?;
    let second = spans_of(&a.second_range)?;
    if a.gaps {
        // under `--second-cells` the walk of the later sales is the second orders' alone
        let extra: Vec<(u32, i64)> = cells
            .iter()
            .flat_map(|c| a.flights.iter().map(move |&f| (c.news, f)))
            .collect();
        for s in if extra.is_empty() { &spans } else { &second } {
            print!("{}", gaps::write(s, &a.tape, a.no_crossing_ok, &extra)?);
        }
        return Ok(());
    }
    std::fs::create_dir_all(&a.out).with_context(|| a.out.display().to_string())?;
    if a.size {
        site::read_deep();
    }
    // each range after the first remembers the steps the one before it ended under
    let mut read = Vec::new();
    for (i, s) in spans.iter().enumerate() {
        let carry = i.checked_sub(1).and_then(|k| spans.get(k));
        read.push(read::range(a, s, carry, None)?);
    }
    if !cells.is_empty() {
        ensure!(
            second.len() == read.len() && a.second_fates.len() == read.len(),
            "--second-range and --second-fates: one to each --range"
        );
        let ids: Vec<u32> = cells.iter().map(|c| c.news).collect();
        let mut after = Vec::new();
        for (i, s) in second.iter().enumerate() {
            let carry = i.checked_sub(1).and_then(|k| second.get(k));
            after.push(read::range(a, s, carry, Some(&ids))?);
        }
        return rows::second::write(a, &cells, &read, &after);
    }
    if a.versions {
        let mut stored = Vec::new();
        for (i, s) in old.iter().enumerate() {
            let carry = i.checked_sub(1).and_then(|k| old.get(k));
            stored.push(read::range(a, s, carry, None)?);
        }
        return rows::versions::write(a, &read, &stored);
    }
    if a.site.is_empty() {
        rows::write(a, &read)
    } else {
        site::write(a, &spans, &read)
    }
}
