//! TK-1125 / H-586 (`kb/task/TK-1125/tip-quotes.md`): best bid and ask by the millisecond at the tip of a stick. The sticks of five days,
//! quotes kept 60 s each side (`cut-*`), the marks at the send blind to what follows (`marks`), then flight by prices (`flight`, `check`)
//! and live's own orders (`live`).

mod book;
mod cut;
mod data;
mod depth;
mod enter;
mod flight;
mod fresh;
mod late;
mod live;
mod marks;
mod quiet;
mod quietbook;
mod raw;
mod speed;
mod spot;
pub(crate) mod stats;
mod thin;

#[cfg(test)]
mod tests;

use std::io::BufReader;
use std::path::PathBuf;

use anyhow::{Context, Result};

#[derive(Clone, Copy, PartialEq, Eq, Debug, clap::ValueEnum)]
pub enum Stage {
    /// Tardis `book_ticker` CSV on stdin
    CutQuotes,
    /// Tardis `trades` CSV on stdin
    CutTrades,
    /// a day of our own recording
    CutRecording,
    /// the coin-days that hold a stick
    List,
    Marks,
    /// flight on the four days
    Flight,
    /// flight on 9 Dec, after the rule is committed
    Check,
    Live,
    /// H-587: counts of the sides of the print-only mark, nothing after a send read
    SpeedBlind,
    /// H-587: the reading
    SpeedRead,
    /// part B: Tardis raw minutes into the quote store (days 2 - 10 Nov)
    CutRaw,
    /// part B: the marks of the nine days
    NineMarks,
    /// part B: the sides of the named rule, nothing after a send read
    NineBlind,
    Nine,
    /// part B: lateness and ages, no outcome
    Late,
    /// H-591: one coin-day's whole book from the `incremental_book_L2` CSV on stdin
    BookCut,
    /// H-591: the marks at the send, no outcome
    FreshMarks,
    /// H-591: the reading
    FreshRead,
    /// H-594: the vendor's span $ of every moment and live order, no outcome
    ThinMarks,
    /// H-594: the same-thing check on 1 - 10 November (`--marks` = the Tardis `fresh.tsv`)
    ThinSame,
    /// H-594: borders and blind counts
    ThinBorders,
    /// H-594: the reading
    ThinRead,
    /// H-595: the mark and the depth of every live order (`--marks` = `thin-rows.tsv`)
    DepthMarks,
    /// H-595: the spread of the depth and the count of fills, no $
    DepthBlind,
    /// H-595: the reading
    DepthRead,
    /// H-592: did spot or the OKX swap go along, at the send; no outcome
    SpotMarks,
    /// H-592: the reading
    SpotRead,
    /// H-593: going in at once; what is known before any money
    EnterBlind,
    /// H-593: the reading
    EnterRead,
    /// H-597: the counts of the other days, nothing after a send read
    QuietBlind,
    /// H-597: the tape against the quotes on 1 .. 10 November
    QuietSame,
    /// H-597: the reading of the other days
    QuietRead,
    /// H-598: the lots and the vendor hours they need, nothing fetched
    BookPlan,
    /// H-598: the books fetched, every lot priced, the check on live's orders
    BookFetch,
    /// H-598: the tables from the priced lots
    BookRead,
    /// H-596: the borders, the power and the mechanism; no outcome
    HoldBlind,
    /// H-596: the reading
    HoldRead,
}

#[derive(clap::Args)]
pub struct Args {
    #[arg(long)]
    stage: Stage,
    #[arg(long, default_value = "/data/tk1125/who-blow/marks25.tsv")]
    sticks: PathBuf,
    /// the kept quotes (`cut-*` write, `marks` reads)
    #[arg(long, default_value = "/dev/shm/tk1125-quotes/q")]
    quotes: PathBuf,
    /// the store of the prints (the live one by default)
    #[arg(long)]
    ticks: Option<PathBuf>,
    #[arg(long)]
    coin: Option<String>,
    /// an epoch day
    #[arg(long)]
    day: Option<i64>,
    /// the day's directory of our recording
    #[arg(long)]
    recording: Option<PathBuf>,
    /// `marks.tsv` (`flight`, `check`, `live`; part B: of the nine days)
    #[arg(long)]
    marks: Option<PathBuf>,
    /// part B: `marks.tsv` of the four days, whose thirds' borders are used
    #[arg(long)]
    base: Option<PathBuf>,
    /// the directory of the raw minutes (`cut-raw`)
    #[arg(long)]
    raw: Option<PathBuf>,
    #[arg(long, default_value = "/data/tk1125/exit-ahead/out/orders.tsv")]
    orders: PathBuf,
    /// `speed-*`: the five days the mark was found on, to see its counts come back
    #[arg(long)]
    seen: bool,
    /// `speed-*`: the run directories whose `blow-orders.tsv` name each order's own blow
    #[arg(long, default_value = "/data/tk1125/exit-ahead/in/x1")]
    runs: PathBuf,
    /// H-594: the vendor book store (only counted: it keeps no received time)
    #[arg(long, default_value = "/data/tk1125/book-store")]
    store: PathBuf,
    /// H-591: the directory of the cut books (`book-cut` writes, `fresh-marks` reads)
    #[arg(long)]
    book: Option<PathBuf>,
    /// `book-cut`: the book is kept this long past the last moment of a stick, ms (H-593: 65000)
    #[arg(long, default_value_t = fresh::AFTER)]
    after: i64,
    /// H-592: the other markets' minutes (Binance spot, OKX swaps)
    #[arg(long, default_value = "/dev/shm/tk1125-tardis-x")]
    spot: PathBuf,
    /// H-592: coin, market, symbol
    #[arg(long, default_value = "/data/tk1125/tardis/pairs.tsv")]
    pairs: PathBuf,
    /// H-593: the directory of the best quotes (`.q`) kept beside the longer books
    #[arg(long)]
    best: Option<PathBuf>,
    #[arg(long)]
    out: PathBuf,
    #[arg(long, default_value_t = 4)]
    threads: usize,
}

pub fn run(a: &Args) -> Result<()> {
    std::fs::create_dir_all(&a.out)?;
    // `speed-*` picks its own days
    let sticks = data::sticks(&a.sticks)?;
    let coin = || a.coin.as_deref().context("--coin");
    let day = || -> Result<i64> {
        let d = a.day.context("--day")?;
        // no day beyond the five is ever opened (В-358)
        anyhow::ensure!(
            data::DISCOVERY.contains(&d) || d == data::CHECK_DAY || fresh::day_in(d),
            "day {d} is not one of the five or of 1 .. 10 November"
        );
        Ok(d)
    };
    let stdin = || BufReader::with_capacity(1 << 20, std::io::stdin().lock());
    match a.stage {
        Stage::CutQuotes => cut::csv(&ten(a)?, coin()?, day()?, &a.out, stdin()),
        Stage::CutTrades => cut::trades(&ten(a)?, coin()?, day()?, &a.out, stdin()),
        Stage::BookCut => fresh::cut(
            &ten(a)?,
            (coin()?, a.day.context("--day")?),
            a.ticks.as_deref(),
            &a.quotes,
            &a.out,
            a.after,
            stdin(),
        ),
        Stage::FreshMarks => fresh::run_marks(
            &data::sticks_in(&a.sticks, fresh::day_in)?,
            &fresh::Inputs {
                book: a.book.as_deref().context("--book")?,
                quotes: &a.quotes,
                ticks: a.ticks.as_deref(),
                orders: &a.orders,
                runs: &a.runs,
            },
            &a.out,
            a.threads,
        ),
        Stage::FreshRead => fresh::run_read(
            &a.out.join("fresh.tsv"),
            &a.out.join("fresh-lots.tsv"),
            a.ticks.as_deref(),
            &a.out,
        ),
        Stage::ThinMarks => thin::run_marks(
            &data::sticks_in(&a.sticks, thin::days_of_history)?,
            &a.orders,
            a.ticks.as_deref(),
            &a.store,
            &a.out,
            a.threads,
        ),
        Stage::ThinSame => thin::run_same(
            &a.out.join("thin-rows.tsv"),
            a.marks.as_deref().context("--marks")?,
            a.ticks.as_deref(),
            &a.out,
            a.threads,
        ),
        Stage::ThinBorders => thin::run_borders(&a.out.join("thin-rows.tsv"), &a.out),
        Stage::HoldBlind => thin::hold::run_blind(&a.out.join("thin-rows.tsv"), &a.out),
        Stage::HoldRead => thin::hold::run_read(
            &a.out.join("thin-rows.tsv"),
            a.ticks.as_deref(),
            &a.out,
            a.threads,
        ),
        Stage::ThinRead => thin::run_read(
            &a.out.join("thin-rows.tsv"),
            &a.out.join("thin-lots.tsv"),
            a.ticks.as_deref(),
            &a.out,
            a.threads,
        ),
        Stage::DepthMarks => depth::run_marks(
            &a.orders,
            &a.runs,
            a.marks.as_deref().context("--marks")?,
            &a.out,
            a.threads,
        ),
        Stage::DepthBlind => {
            depth::run_blind(&a.out, &a.runs, &a.orders, a.ticks.as_deref(), a.threads)
        }
        Stage::DepthRead => {
            depth::run_read(&a.out, &a.runs, &a.orders, a.ticks.as_deref(), a.threads)
        }
        Stage::SpotMarks => spot::run_marks(
            &data::sticks_in(&a.sticks, fresh::day_in)?,
            &spot::Inputs {
                dir: &a.spot,
                pairs: &a.pairs,
                trades: &a.quotes,
                ticks: a.ticks.as_deref(),
                orders: &a.orders,
                runs: &a.runs,
            },
            &a.out,
            a.threads,
        ),
        Stage::SpotRead => spot::run_read(
            &a.out.join("spot.tsv"),
            &a.out.join("spot-lots.tsv"),
            a.ticks.as_deref(),
            &a.out,
        ),
        Stage::EnterBlind | Stage::EnterRead => enter::run(
            &data::sticks_in(&a.sticks, fresh::day_in)?,
            &enter::Inputs {
                marks: a.marks.as_deref().context("--marks")?,
                book: a.book.as_deref().context("--book")?,
                trades: &a.quotes,
                quotes: a.best.as_deref().context("--best")?,
                ticks: a.ticks.as_deref(),
            },
            &a.out,
            a.threads,
            a.stage == Stage::EnterRead,
        ),
        Stage::QuietBlind | Stage::QuietRead => quiet::run(
            &data::sticks_in(&a.sticks, quiet::other_day)?,
            a.ticks.as_deref(),
            &a.orders,
            &a.out,
            a.threads,
            if a.stage == Stage::QuietRead {
                quiet::Pass::Read
            } else {
                quiet::Pass::Blind
            },
        ),
        Stage::QuietSame => quiet::same(
            &data::sticks_in(&a.sticks, fresh::day_in)?,
            a.ticks.as_deref(),
            (&a.quotes, a.best.as_deref().context("--best")?),
            &a.out,
        ),
        Stage::BookPlan | Stage::BookFetch => quietbook::run(
            &data::sticks_in(&a.sticks, quiet::other_day)?,
            a.ticks.as_deref(),
            &a.orders,
            &a.out,
            a.threads,
            a.stage == Stage::BookPlan,
        ),
        Stage::BookRead => quietbook::read(&a.out),
        Stage::CutRecording => cut::rec(
            &sticks,
            day()?,
            a.recording.as_deref().context("--recording")?,
            &a.out,
            a.threads,
        ),
        Stage::List => {
            for (day, coin) in data::by_coin_day(&sticks).keys() {
                println!("{day}\t{}\t{coin}", data::date_of(*day)?);
            }
            Ok(())
        }
        Stage::Marks => marks::run(
            &sticks,
            &a.quotes,
            a.ticks.as_deref(),
            &a.out,
            a.threads,
            true,
        ),
        Stage::Flight | Stage::Check => {
            let marks = a.marks.as_deref().context("--marks")?;
            let set = if a.stage == Stage::Check {
                &flight::CHECK
            } else {
                &flight::FOUR
            };
            flight::run(marks, marks, a.ticks.as_deref(), &a.out, set)
        }
        Stage::SpeedBlind | Stage::SpeedRead => speed::run(
            &a.runs,
            &a.orders,
            a.ticks.as_deref(),
            &a.out,
            a.threads,
            a.stage == Stage::SpeedRead,
            a.seen,
        ),
        Stage::Live => live::run(
            &sticks,
            &a.orders,
            a.marks.as_deref().context("--marks")?,
            &a.quotes,
            a.ticks.as_deref(),
            &a.out,
            (&flight::FOUR, false),
        ),
        Stage::CutRaw => raw::run(
            &nine(a)?,
            a.raw.as_deref().context("--raw")?,
            &a.out,
            a.threads,
        ),
        Stage::NineMarks => marks::run(
            &nine(a)?,
            &a.quotes,
            a.ticks.as_deref(),
            &a.out,
            a.threads,
            false,
        ),
        Stage::NineBlind | Stage::Nine => {
            let base = a.base.as_deref().context("--base")?;
            let blind = a.stage == Stage::NineBlind;
            if blind {
                let marks = a.marks.as_deref().context("--marks")?;
                flight::counts(marks, &a.out, &flight::NINE)?;
            } else {
                let marks = a.marks.as_deref().context("--marks")?;
                flight::run(marks, base, a.ticks.as_deref(), &a.out, &flight::NINE)?;
            }
            live::run(
                &nine(a)?,
                &a.orders,
                base,
                &a.quotes,
                a.ticks.as_deref(),
                &a.out,
                (&flight::NINE, blind),
            )
        }
        Stage::Late => late::run(
            a.marks.as_deref().context("--marks")?,
            &a.orders,
            &a.quotes,
            a.ticks.as_deref(),
            &a.out,
            nine_day,
        ),
    }
}

fn nine_day(day: i64) -> bool {
    flight::NINE.days.contains(&day)
}

/// The sticks `cut-*` may take: the five days and 1 .. 10 November.
fn ten(a: &Args) -> Result<Vec<data::Stick>> {
    data::sticks_in(&a.sticks, |d| {
        data::DISCOVERY.contains(&d) || d == data::CHECK_DAY || fresh::day_in(d)
    })
}

/// The sticks of 2 - 10 November.
fn nine(a: &Args) -> Result<Vec<data::Stick>> {
    data::sticks_in(&a.sticks, nine_day)
}
