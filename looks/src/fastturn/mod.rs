//! TK-1125 H-602 (`kb/task/TK-1125/fast-turn.md`): the live lots by how fast the 2 % bounce came after the first 5 % print. No order
//! when it came later than X ms (`curve.tsv`), the order taken back Y ms after the send (`life.tsv`, `grid.tsv`), the levers of H-601
//! on top (`levers.tsv`), the attack on the reading (`attack.rs`) and the floor of an 8 ms line (`floor.tsv`). Stored lots only: the
//! runs and walk of the new-days readers (cell 3404, an exit without a book charged from cell 1504's lots), no engine run.
//!
//! Owner: «ключевая задача — это убрать фиксированные 5% и сделать так, чтобы палки брались либо целиком, либо не брались» ·
//! «как взять палку ближе к ее концу, иссяканию ее инерции» · «что снизит рисковую нагрузку»

mod attack;
pub(crate) mod load;
mod march;
pub(crate) mod money;
mod push;
pub(crate) mod saw;
mod slip;
mod stood;
#[cfg(test)]
mod tests;
mod z;

use std::fmt::Write as _;
use std::path::PathBuf;

use anyhow::{ensure, Context, Result};
use chrono::NaiveDate;

use money::Pick;

/// The cuts of the delay of the bounce, ms; `None` = the live rule.
pub const XS: [Option<i64>; 9] = [
    Some(1),
    Some(2),
    Some(5),
    Some(10),
    Some(20),
    Some(50),
    Some(100),
    Some(300),
    None,
];
/// The lives of the order after its send, ms.
const YS: [Option<i64>; 8] = [
    Some(5),
    Some(10),
    Some(20),
    Some(50),
    Some(100),
    Some(250),
    Some(1000),
    None,
];
/// The coarse X x Y.
const GRID_X: [i64; 3] = [2, 10, 50];
const GRID_Y: [i64; 3] = [10, 50, 250];
/// The cut the levers, the floor and the attack's «slow» are read at.
pub const CUT: i64 = 10;
/// Gone on an 8 ms line: a lot filled under this many ms after the arrival at 4 ms (the critic's floor).
pub const FLOOR: i64 = 5;

#[derive(clap::Args)]
pub struct Args {
    /// the directory of a range of the new-days launcher: `sn/`, `walk-news.tsv`, `list/days.tsv`, `ctx-db/`
    #[arg(long)]
    pub dir: PathBuf,
    #[arg(long)]
    pub from: NaiveDate,
    #[arg(long)]
    pub to: NaiveDate,
    /// the slower lines' own runs (`flight-feb-jul`): `sn/` and `walk.tsv` of cells 3405 / 3406 / 3408 at 5 / 6 / 8 ms
    #[arg(long)]
    pub flight_dir: Option<PathBuf>,
    /// their live rows as stored: cell, $, lots a grid, fall, repeated
    #[arg(long, num_args = 1..)]
    pub flight_gate: Vec<String>,
    /// the warm books with the windows before the sends (the risk row's copy)
    #[arg(long)]
    pub store: PathBuf,
    #[arg(long, default_value = alpha::wickentry::tape::ROOT)]
    pub tape: PathBuf,
    /// the seen days only: the runs whose walked lots join the charge of an exit without a book
    #[arg(long, num_args = 1.., requires = "charge_walk")]
    pub charge_run: Vec<PathBuf>,
    #[arg(long, requires = "charge_cell")]
    pub charge_walk: Option<PathBuf>,
    #[arg(long, requires = "charge_run")]
    pub charge_cell: Option<u32>,
    /// the live row as the new-days reader has it: $, lots a grid, fall; the reading stops if it is not reproduced
    #[arg(long, num_args = 3, required = true)]
    pub gate: Vec<f64>,
    #[arg(long, default_value_t = 3)]
    pub threads: usize,
    #[arg(long, default_value_t = 1000)]
    pub draws: usize,
    #[arg(long)]
    pub out: PathBuf,
    /// H-605 alone: the marks of the prints before the fill (`push.rs`), in place of the H-602 tables
    #[arg(long)]
    pub push: bool,
    /// its borders as the seen days' reading wrote them; without it they are cut from the lots read
    #[arg(long, requires = "push")]
    pub borders: Option<PathBuf>,
    /// the page's cancel rule beside live: asked for only after the main mark split both ranges
    #[arg(long, requires = "push")]
    pub rule: bool,
    /// H-613 / H-612 alone: the turns of the prints inside the stick (`saw/`), in place of the H-602 tables
    #[arg(long, conflicts_with = "push")]
    pub saw: bool,
    /// the seen days' `cells.tsv`: the run of the other days joins the cells of a high share of won with them
    #[arg(long, requires = "saw")]
    pub saw_seen: Option<PathBuf>,
    /// H-609, the first step: write the stopped lots' fills and trigger gaps here for `book walk --stop-at` (`slip/gaps.rs`)
    #[arg(long, conflicts_with_all = ["push", "saw"])]
    pub slip_gaps: Option<PathBuf>,
    /// H-609 alone: the loss beyond the stop and the exits that answer it, read from the walk of the later sales (`slip/`)
    #[arg(long, conflicts_with_all = ["push", "slip_gaps"])]
    pub slip: Option<PathBuf>,
    /// the seen days' `slip-borders.tsv`, carried to this run
    #[arg(long, requires = "slip")]
    pub slip_borders: Option<PathBuf>,
    /// TK-1125: the lots whose price stands beyond the stop at the news of the fill, written here for `book walk` (`stood.rs`)
    #[arg(long, conflicts_with_all = ["push", "saw", "slip", "slip_gaps"])]
    pub stood_fills: Option<PathBuf>,
    /// the price of those lots: reads `stood.tsv` and `walk.tsv` of this directory
    #[arg(long, requires = "slip", conflicts_with_all = ["push", "saw", "slip_gaps", "stood_fills"])]
    pub stood: Option<PathBuf>,
}

/// A day the study may read: February - July 2026, August - September 2026 (В-389), and 1 October 2026 to yesterday (UTC),
/// over the turn of the year (19 - 25.12 open by В-380, 26 - 28.12 by В-399, later days by В-400, «по вчера»).
pub(crate) fn allowed(from: NaiveDate, to: NaiveDate) -> bool {
    if opened(from, to, alpha::wickentry::tape::first_readable_day()) {
        return true;
    }
    let yesterday = i32::try_from(alpha::wickentry::tape::yesterday())
        .ok()
        .and_then(|d| NaiveDate::default().checked_add_signed(chrono::Duration::days(d.into())));
    yesterday.is_some_and(|last| seen(from, to, last))
}

/// [`allowed`]'s ranges with `last` as yesterday.
pub(crate) fn seen(from: NaiveDate, to: NaiveDate, last: NaiveDate) -> bool {
    let day = |m, d| NaiveDate::from_ymd_opt(2026, m, d);
    [((2, 1), (7, 31)), ((8, 1), (9, 30))]
        .iter()
        .any(|&((m0, d0), (m1, d1))| {
            day(m0, d0).is_some_and(|a| from >= a) && day(m1, d1).is_some_and(|b| to <= b)
        })
        || (day(10, 1).is_some_and(|a| from >= a) && to <= last)
}

/// The days of the one reading of 2025 (TK-1125 `clean-2025.md`): inside 28 June - 11 December 2025, and only where the tape
/// was opened from before 12.12.2025, which takes the owner's word (`--tape-from`, `--owner-word`).
pub(crate) fn opened(from: NaiveDate, to: NaiveDate, first: i64) -> bool {
    let end = NaiveDate::from_ymd_opt(2025, 12, 11);
    let start = from.signed_duration_since(NaiveDate::default()).num_days();
    first < alpha::wickentry::tape::DAY0 && start >= first && end.is_some_and(|b| to <= b)
}

pub fn run(a: &Args) -> Result<()> {
    ensure!(
        allowed(a.from, a.to) && a.from < a.to,
        "days outside the study"
    );
    std::fs::create_dir_all(&a.out)?;
    let save = |name: &str, text: &str| {
        std::fs::write(a.out.join(name), text).with_context(|| format!("write {name}"))
    };
    let cases = load::read(
        a,
        &load::Source {
            runs: load::runs_of(&a.dir),
            walk: a.dir.join("walk-news.tsv"),
            cell: load::CELL,
            flight: 4,
            // the saw needs the books only for the risk set beside its near parts
            books: ((!a.saw || a.slip.is_some()) && a.slip_gaps.is_none())
                .then_some(a.store.as_path()),
        },
    )?;
    let mut gate = cases.said.clone();

    let live = z::gate(&cases);
    let [usd, lots, fall] = a.gate.as_slice() else {
        anyhow::bail!("--gate takes $, lots, fall");
    };
    let _ = writeln!(
        gate,
        "gate\tusd {:.3}\tlots {:.2}\tfall {:.3}\texpected {usd} {lots} {fall}",
        live.usd, live.trades, live.fall
    );
    print!("{gate}");
    ensure!(
        (live.usd - usd).abs() < 0.06
            && (live.trades - lots).abs() < 0.001
            && (live.fall - fall).abs() < 0.06,
        "the live row is not reproduced"
    );
    save("gate.txt", &gate)?;
    if let Some(dir) = &a.slip_gaps {
        let said = slip::gaps(&cases, a, dir)?;
        print!("{said}");
        return save("slip-gaps.txt", &said);
    }
    if let Some(dir) = &a.stood_fills {
        let said = stood::fills(&cases, a, dir)?;
        print!("{said}");
        return save("stood-fills.txt", &said);
    }
    if let (Some(dir), Some(walk)) = (&a.stood, &a.slip) {
        let ask = slip::Ask {
            tape: &a.tape,
            store: &a.store,
            walk,
            last: cases.first + i64::try_from(cases.days)? - 1,
            threads: a.threads,
            borders: None,
        };
        let limit = slip::late(&cases, &ask)?;
        for (name, text) in stood::tables(&cases, dir, &limit)? {
            save(name, &text)?;
        }
        return Ok(());
    }
    if let Some(walk) = a.slip.as_ref().filter(|_| !a.saw) {
        let ask = slip::Ask {
            tape: &a.tape,
            store: &a.store,
            walk,
            last: cases.first + i64::try_from(cases.days)? - 1,
            threads: a.threads,
            borders: a.slip_borders.as_deref(),
        };
        for (name, text) in slip::run(&cases, &ask)? {
            save(name, &text)?;
        }
        return Ok(());
    }
    if a.saw {
        let ask = saw::Ask {
            tape: &a.tape,
            last: cases.first + i64::try_from(cases.days)? - 1,
            threads: a.threads,
            seen: a.saw_seen.as_deref(),
            late: a.slip.as_deref().map(|walk| slip::Ask {
                tape: &a.tape,
                store: &a.store,
                walk,
                last: cases.first + i64::try_from(cases.days).unwrap_or(1) - 1,
                threads: a.threads,
                borders: None,
            }),
        };
        for (name, text) in saw::run(&cases, &ask)? {
            save(name, &text)?;
        }
        return Ok(());
    }
    if a.push {
        let ask = push::Ask {
            tape: &a.tape,
            last: cases.first + i64::try_from(cases.days)?,
            threads: a.threads,
            borders: a.borders.as_deref(),
            rule: a.rule,
            draws: a.draws,
        };
        for (name, text) in push::run(&cases, &ask)? {
            save(name, &text)?;
        }
        return Ok(());
    }

    let none = Pick::LIVE;
    let curve: Vec<(String, Pick)> = XS.iter().map(|&x| (label(x), Pick { x, ..none })).collect();
    save("curve.tsv", &money::table(&cases, &curve, true))?;
    let life: Vec<(String, Pick)> = YS.iter().map(|&y| (label(y), Pick { y, ..none })).collect();
    save("life.tsv", &money::table(&cases, &life, true))?;
    let mut grid = vec![("none".to_string(), none)];
    for x in GRID_X {
        for y in GRID_Y {
            let pick = Pick {
                x: Some(x),
                y: Some(y),
                ..none
            };
            grid.push((format!("X{x}_Y{y}"), pick));
        }
    }
    save("grid.tsv", &money::table(&cases, &grid, false))?;

    let mut levers = Vec::new();
    for x in [None, Some(CUT)] {
        for (size, take, name) in [
            (false, false, "-"),
            (true, false, "S"),
            (false, true, "T"),
            (true, true, "ST"),
        ] {
            let pick = Pick {
                x,
                size,
                take,
                ..none
            };
            levers.push((format!("X{}+{name}", label(x)), pick));
        }
    }
    save("levers.tsv", &money::table(&cases, &levers, false))?;

    let floor: Vec<(String, Pick)> = [
        ("4ms_Xnone", None, 0),
        ("4ms_X10", Some(CUT), 0),
        ("8ms_Xnone", None, FLOOR),
        ("8ms_X10", Some(CUT), FLOOR),
    ]
    .iter()
    .map(|&(name, x, floor)| (name.to_string(), Pick { x, floor, ..none }))
    .collect();
    save("floor.tsv", &money::table(&cases, &floor, true))?;

    save("z.tsv", &z::rows(&cases))?;
    save("z-grid.tsv", &z::grid(&cases))?;
    save("z-levers.tsv", &z::levers(&cases))?;
    save("z-picks.tsv", &z::picks(&cases))?;
    save("z-bands.tsv", &z::bands(&cases))?;
    save("z-chance.tsv", &z::chance(&cases, a.draws, a.threads)?)?;
    if let Some(dir) = &a.flight_dir {
        let (slower, said) = flights(a, dir)?;
        save("z-slower.tsv", &z::slower(&slower))?;
        save("z-slower-gate.txt", &said)?;
    }
    save("kinds.tsv", &march::kinds(&cases))?;
    save("month-traits.tsv", &march::month_traits(&cases))?;
    save("overlap.tsv", &march::overlap(&cases))?;
    save("march-lots.tsv", &march::march_lots(&cases))?;
    save("delays.tsv", &attack::delays(&cases))?;
    save("strata.tsv", &attack::strata(&cases))?;
    save("cross.tsv", &attack::cross(&cases))?;
    save("after.tsv", &attack::after(&cases))?;
    save("exits.tsv", &attack::exits(&cases))?;
    save("halves.tsv", &attack::halves(&cases))?;
    save("draws.tsv", &attack::draws(&cases, a.draws, a.threads)?)?;
    Ok(())
}

/// The slower lines' lots, each gated by its stored live row.
fn flights(a: &Args, dir: &std::path::Path) -> Result<(Vec<(i64, load::Cases)>, String)> {
    let (mut out, mut said) = (Vec::new(), String::new());
    for (cell, flight) in [(load::CELL, 4), (3405, 5), (3406, 6), (3408, 8)] {
        let c = load::read(
            a,
            &load::Source {
                runs: load::runs_of(dir),
                walk: dir.join("walk.tsv"),
                cell,
                flight,
                books: None,
            },
        )?;
        let s = z::gate(&c);
        let want: Vec<f64> = a
            .flight_gate
            .iter()
            .map(|g| g.split(':').collect::<Vec<_>>())
            .find(|g| g.first().is_some_and(|x| *x == cell.to_string()))
            .with_context(|| format!("no --flight-gate of cell {cell}"))?
            .iter()
            .skip(1)
            .map(|x| x.parse::<f64>())
            .collect::<Result<_, _>>()?;
        let _ = writeln!(
            said,
            "{}gate\tcell {cell}\tusd {:.3}\tlots {:.2}\tfall {:.3}\texpected {want:?}",
            c.said, s.usd, s.trades, s.fall
        );
        let [usd, lots, fall] = want.as_slice() else {
            anyhow::bail!("--flight-gate takes cell:$:lots:fall");
        };
        ensure!(
            (s.usd - usd).abs() < 0.06
                && (s.trades - lots).abs() < 0.001
                && (s.fall - fall).abs() < 0.06,
            "the stored row of cell {cell} is not reproduced: {said}"
        );
        out.push((flight, c));
    }
    Ok((out, said))
}

pub fn label(x: Option<i64>) -> String {
    x.map_or_else(|| "none".to_string(), |v| v.to_string())
}
