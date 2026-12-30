//! TK-1057: `alpha-look` — the study readers, a crate of their own, so that a new study does not recompile the `alpha` library (owner: «у нас все быстро делается?»).
//! `alpha-look fill-cap-tables --dir <dump> --out <dir>` — the tables of the TK-1125 per-lot fill cap (`fillcap_tables.rs`).
//! `alpha-look markevent` — TK-1125 H-544 / H-545, part A: the mark's row as an event (`markevent.rs`).
//! A new study: a module in this directory, one variant of `Cmd`, one arm of `main` (`docs/COMMANDS.md`).

mod assembly;
mod behind;
mod bgrid;
mod bouncelead;
mod buildleave;
mod clock;
mod december;
mod exit_ahead;
mod fastturn;
mod fillcap_tables;
mod forced;
mod fundsec;
mod longline;
mod markevent;
mod markmech;
mod markspot;
mod markwho;
mod nextwall;
mod notices;
mod openloss;
mod openlot;
mod pulled;
mod riskset;
mod settle;
mod spent;
mod splitentry;
mod spotmarket;
mod stepchange;
mod tipquotes;
mod upbit;
mod upbitpast;
mod usdcpair;
mod wallfive;

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "alpha-look", about = "the study readers")]
struct Cli {
    /// the first day the tape is read from (default 2025-12-12); an earlier one needs `--owner-word`
    #[arg(long, global = true)]
    tape_from: Option<chrono::NaiveDate>,
    /// the owner's word that opens the days before 12.12.2025, as he said it
    #[arg(long, global = true)]
    owner_word: Option<String>,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(clap::Args)]
struct StickTurnArgs {
    #[arg(long)]
    stage: markevent::fade::trade::turned::Stage,
    /// `rows.tsv` of the H-555 run
    #[arg(long, default_value = "/data/tk1125/mark-fade/held/rows.tsv")]
    rows: PathBuf,
    #[arg(long, default_value = "/dev/shm/tk1125-mark")]
    marks: PathBuf,
    /// the coin-hours fetched beside the store (`.mk`)
    #[arg(long, default_value = "/dev/shm/tk1125-mev-mark")]
    more: PathBuf,
    #[arg(long, default_value = alpha::wickentry::tape::ROOT)]
    tape: PathBuf,
    /// `blow-orders.tsv` of one grid of the live strategy
    #[arg(long)]
    orders: PathBuf,
    /// `lots.tsv` of the live strategy
    #[arg(long, default_value = "/data/tk1125/one-clock/out/f1/lots.tsv")]
    lots: PathBuf,
    #[arg(long, default_value = "/dev/shm/tk1125-spot-tape")]
    spot: PathBuf,
    #[arg(long, default_value = "/data/tk1125/mark-spot/sources.tsv")]
    weights: PathBuf,
    #[arg(long)]
    out: PathBuf,
    #[arg(long, default_value_t = 4)]
    threads: usize,
}

#[derive(clap::Args)]
struct BehindArgs {
    /// the run directories of the four grids
    #[arg(long, num_args = 1.., required = true)]
    run: Vec<PathBuf>,
    #[arg(long)]
    walk: PathBuf,
    /// the walk with the mended exits of cells 1700 and 1701
    #[arg(long)]
    mended: PathBuf,
    #[arg(long)]
    days: PathBuf,
    /// the wide blow list (storm)
    #[arg(long)]
    wide: PathBuf,
    #[arg(long)]
    ages: PathBuf,
    #[arg(long, default_value = alpha::wickentry::book::STORE)]
    store: PathBuf,
    #[arg(long, default_value = alpha::wickentry::tape::ROOT)]
    tape: PathBuf,
    #[arg(long)]
    out: PathBuf,
    #[arg(long, default_value_t = 3)]
    threads: usize,
}

#[derive(clap::Args)]
struct PulledArgs {
    /// the run directories of the four grids
    #[arg(long, num_args = 1.., required = true)]
    run: Vec<PathBuf>,
    /// the walk with the mended exits of cells 1700 and 1701
    #[arg(long)]
    walk: PathBuf,
    #[arg(long)]
    days: PathBuf,
    /// `passport-marks.tsv`
    #[arg(long)]
    b_marks: PathBuf,
    /// the book store; a missing hour is fetched into memory
    #[arg(long, default_value = alpha::wickentry::book::STORE)]
    store: PathBuf,
    #[arg(long, default_value = alpha::wickentry::tape::ROOT)]
    tape: PathBuf,
    #[arg(long)]
    out: PathBuf,
    #[arg(long, default_value_t = 3)]
    threads: usize,
    /// join the exits to the rows of the first stage
    #[arg(long)]
    test: bool,
}

#[derive(clap::Args)]
struct SpentArgs {
    /// the run directories of the four grids
    #[arg(long, num_args = 1.., required = true)]
    run: Vec<PathBuf>,
    /// the walk with the mended exits of cells 1700 and 1701
    #[arg(long)]
    walk: PathBuf,
    #[arg(long)]
    days: PathBuf,
    /// `lots.tsv` of `behind`
    #[arg(long)]
    a_lots: PathBuf,
    /// `passport-marks.tsv`
    #[arg(long)]
    b_marks: PathBuf,
    /// the critic's stick rows, read only
    #[arg(long)]
    rows: PathBuf,
    #[arg(long, default_value = alpha::wickentry::tape::ROOT)]
    tape: PathBuf,
    #[arg(long)]
    out: PathBuf,
    #[arg(long, default_value_t = 3)]
    threads: usize,
}

#[derive(clap::Args)]
struct MarkEventArgs {
    /// the mark rows (`<COIN>.mk`: stamp ms, mark, index)
    #[arg(long, default_value = "/dev/shm/tk1125-mark")]
    marks: PathBuf,
    #[arg(long, default_value = alpha::wickentry::tape::ROOT)]
    tape: PathBuf,
    #[arg(long, default_value = "/data/tk1125/who-blow/marks25.tsv")]
    blows: PathBuf,
    #[arg(long, default_value = alpha::wickentry::book::STORE)]
    store: PathBuf,
    /// `p0` … `p750` with the `rr-lots.tsv` of cell 3404 (`one-clock/runs.tgz`, `x1/`)
    #[arg(long)]
    lots: PathBuf,
    /// the fine-step lots (`one-clock/out/f1/lots.tsv`)
    #[arg(long)]
    fine: PathBuf,
    #[arg(long)]
    out: PathBuf,
    /// where the event table goes (srv only)
    #[arg(long)]
    table: PathBuf,
    /// only these UTC days (`2026-10-01,2026-10-02,…`); none = every day of 01.10 - 18.12.2026
    #[arg(long, value_delimiter = ',')]
    days: Vec<String>,
    /// write the tests' results too (`results.txt`); off before the page is registered
    #[arg(long)]
    results: bool,
    #[arg(long, default_value_t = 6)]
    threads: usize,
}

#[derive(clap::Args)]
struct AnatomyArgs {
    #[arg(long, default_value = "/dev/shm/tk1125-mark")]
    marks: PathBuf,
    /// the coin-hours fetched beside the store (`.mk`)
    #[arg(long)]
    more: Option<PathBuf>,
    #[arg(long, default_value = alpha::wickentry::tape::ROOT)]
    tape: PathBuf,
    #[arg(long, default_value = "/data/tk1125/who-blow/marks25.tsv")]
    blows: PathBuf,
    #[arg(long, default_value = "/data/tk1125/constituents-20261224")]
    weights: PathBuf,
    #[arg(long)]
    out: PathBuf,
    /// open the paths of the open half
    #[arg(long)]
    paths: bool,
    /// read prices of the closed half too: the page's frozen rule only
    #[arg(long)]
    closed_half: bool,
    #[arg(long, default_value_t = 6)]
    threads: usize,
}

#[derive(clap::Args)]
struct FadeArgs {
    #[arg(long, default_value = "/dev/shm/tk1125-mark")]
    marks: PathBuf,
    /// the coin-hours fetched beside the store (`.mk`)
    #[arg(long, default_value = "/dev/shm/tk1125-mev-mark")]
    more: PathBuf,
    #[arg(long, default_value = alpha::wickentry::tape::ROOT)]
    tape: PathBuf,
    #[arg(long, default_value = "/data/tk1125/who-blow/marks25.tsv")]
    blows: PathBuf,
    /// `p0` … `p750` with the `rr-lots.tsv` of cell 3404 (`one-clock/runs.tgz`, `x1/`)
    #[arg(long)]
    lots: PathBuf,
    /// the critic's lots of the open half (`tools/p42/tk1125/mark-fade-ref.sh`)
    #[arg(long, default_value = "/data/tk1125/mark-fade/critic/lots.tsv")]
    reference: PathBuf,
    #[arg(long)]
    out: PathBuf,
    /// `open` (the critic's lots), `blind` (counts of the closed half), `read` (both halves)
    #[arg(long, value_enum)]
    stage: markevent::fade::Stage,
    #[arg(long, default_value_t = 6)]
    threads: usize,
}

#[derive(clap::Args)]
struct FadeBookArgs {
    /// `--stage open` only: the closed half is not read
    #[command(flatten)]
    fade: FadeArgs,
    #[arg(long, default_value = alpha::wickentry::book::STORE)]
    store: PathBuf,
    /// an empty directory: the drawn hours are answered from memory, nothing is written there
    #[arg(long, default_value = "/dev/shm/tk1125-bkdraw")]
    scratch: PathBuf,
    #[arg(long, default_value_t = 300)]
    draw: usize,
    /// the counts, the draw and the weight of 10 of its hours; no price of a book
    #[arg(long)]
    plan: bool,
}

#[derive(clap::Args)]
struct FadeTradeArgs {
    /// `--stage open` only: the closed half is not read
    #[command(flatten)]
    fade: FadeArgs,
    #[arg(long, default_value = alpha::wickentry::book::STORE)]
    store: PathBuf,
    /// in memory: the coin-hours the store lacks are fetched here
    #[arg(long, default_value = "/dev/shm/tk1125-trbk")]
    scratch: PathBuf,
    /// the page's registration: no cell runs without it
    #[arg(long)]
    ps: Option<String>,
    #[arg(long, value_enum)]
    what: markevent::fade::trade::What,
    /// the live strategy's deposit book (`lots.tsv` of the site's reader, the walk `--beyond-after`)
    #[arg(long, default_value = "/data/tk1125/one-clock/out/f1/lots.tsv")]
    live_lots: PathBuf,
    /// `--what held`: the verifier's `raw.tsv` (unpacked)
    #[arg(long, default_value = "/dev/shm/tk1125-held/raw.tsv")]
    their_rows: PathBuf,
    /// `--what held`: the critic's row signs and spot tapes, and the venues' weights in the index
    #[arg(long, default_value = "/data/tk1125/critic-small/wt25/sign.tsv")]
    signs: PathBuf,
    #[arg(long, default_value = "/data/tk1125/critic-small/wt25/spot.tsv")]
    spot: PathBuf,
    #[arg(long, default_value = "/data/tk1125/mark-spot/sources.tsv")]
    weights: PathBuf,
}

#[derive(Subcommand)]
enum ClockCmd {
    /// the stored lots with the other ways out, as run directories
    Make {
        /// the run directories of the four grids (cell 3404)
        #[arg(long, num_args = 1.., required = true)]
        run: Vec<PathBuf>,
        /// the run directories of the re-check map (cell 1714 = 2/39/15), in the same grid order
        #[arg(long, num_args = 1.., required = true)]
        alt: Vec<PathBuf>,
        /// `lots.tsv` of every fine lot (no deposit cap)
        #[arg(long)]
        fine: PathBuf,
        #[arg(long, default_value = alpha::wickentry::tape::ROOT)]
        ticks: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 200)]
        deals: u32,
        /// ways out in one walk
        #[arg(long, default_value_t = 52)]
        per_walk: usize,
        #[arg(long, default_value_t = 4)]
        threads: usize,
    },
    /// the reader's lots of every way out against the live one
    Read {
        #[arg(long)]
        live: PathBuf,
        #[arg(long)]
        ways: PathBuf,
        #[arg(long, default_value_t = 200)]
        deals: u32,
        #[arg(long)]
        out: PathBuf,
    },
    /// both MACDs around ten lots drawn by a hash
    Look {
        #[arg(long)]
        lots: PathBuf,
        #[arg(long)]
        clock: PathBuf,
        #[arg(long)]
        his: PathBuf,
        #[arg(long, default_value = alpha::wickentry::tape::ROOT)]
        ticks: PathBuf,
        #[arg(long)]
        out: PathBuf,
    },
}

fn exit_clock(cmd: ClockCmd) -> Result<()> {
    match cmd {
        ClockCmd::Make {
            run,
            alt,
            fine,
            ticks,
            out,
            deals,
            per_walk,
            threads,
        } => {
            let gate = clock::make::run(&clock::make::Args {
                runs: run,
                alt,
                fine,
                ticks,
                out,
                deals,
                per_walk,
                threads,
            })?;
            println!(
                "lots {}; stops equal {} of {}; colour exits with their print {} of {}, a stop would fill earlier {}; excursions equal {}; a send with no later print {}; slippage {:.3} .. {:.3} bps",
                gate.lots,
                gate.stops_equal,
                gate.stops,
                gate.colour_print,
                gate.colour,
                gate.colour_late,
                gate.excursion_equal,
                gate.no_print_after,
                gate.slip_bps.0,
                gate.slip_bps.1
            );
        }
        ClockCmd::Read {
            live,
            ways,
            deals,
            out,
        } => print!(
            "{}",
            clock::read::run(&clock::read::Args {
                live,
                ways,
                deals,
                out,
            })?
        ),
        ClockCmd::Look {
            lots,
            clock,
            his,
            ticks,
            out,
        } => print!(
            "{}",
            clock::look::run(&clock::look::Args {
                lots,
                clock,
                his,
                ticks,
                out,
            })?
        ),
    }
    Ok(())
}

#[derive(Subcommand)]
enum Cmd {
    /// TK-1125 H-581: an exit that already stands when the entry fills (`exit_ahead/`)
    ExitAhead(exit_ahead::Args),
    /// TK-1125 H-566: forced closing on OKX / Bybit / Bitget beside the stick (`forced/`)
    Forced(forced::Args),
    /// TK-1125 H-582: how much sooner a smaller bounce sends the live order (`bouncelead/`)
    BounceLead(bouncelead::Args),
    /// TK-1125 H-582: where the difference to the 2 % bounce sits, and its largest blows print by print (`bouncelead/lots.rs`)
    BounceLots(bouncelead::lots::Args),
    /// TK-1125 H-549 step 2: against the mark's wave as a trade, six cells on the open half (`markevent/fade/trade.rs`)
    MarkFadeTrade(Box<FadeTradeArgs>),
    /// TK-1125 H-561: where the stick ends (`markevent/fade/trade/turned.rs`): `--stage blind`, then `--stage word`; rows, marks, prints
    StickTurn(StickTurnArgs),
    /// TK-1125 H-553: the exit by the MACD colour against a clock (`clock.rs`)
    #[command(subcommand)]
    ExitClock(ClockCmd),
    /// TK-1125 H-547 and H-552: the wall's own step and why 5 (`wallfive.rs`)
    WallFive(wallfive::Args),
    /// TK-1125 H-604: what regime December is (`december/`)
    December(december::Args),
    /// TK-1125 H-602: the stick that turns at once (`fastturn/`)
    FastTurn(Box<fastturn::Args>),
    /// TK-1125 H-607 / H-608: the bounce and a small grid of limits around the extreme (`bgrid/`)
    BounceGrid(Box<bgrid::Args>),
    /// TK-1125 H-601: three risk levers in one book (`riskset/`)
    RiskSet(Box<riskset::Args>),
    /// TK-1125 H-606: the price step the exchange changed (`stepchange/`)
    StepChange(stepchange::Args),
    /// TK-1125 H-610, H-611: long and short on their own coins, the assembly (`longline/`)
    LongLine(longline::Args),
    /// TK-1125 H-616: the levers in one deposit (`assembly/`)
    Assembly(Box<assembly::Args>),
    /// TK-1125 H-618: a stick that builds and a stick that leaves (`buildleave/`)
    BuildLeave(buildleave::Args),
    /// TK-1125 H-600: the open lots taken together, marked every moment, and a cap a side (`openloss/`)
    OpenLoss(openloss::Args),
    /// TK-1125 H-572: the open lot and the mark - loss cuts and later exits (`openlot/`)
    MarkOpen(Box<openlot::Args>),
    /// TK-1125 H-564: the gaps of a coin's thin USDC contract from its deep USDT one, a blind count (`usdcpair/`)
    Usdcpair(usdcpair::Args),
    /// TK-1127 H-559: the exchange's announcements beside the blows and the live lots (`notices/`)
    Notices(notices::Args),
    /// TK-1127 H-570: the hour after the first jump of a notice, the seen days (`notices/seen.rs`)
    NoticesSeen(notices::seen::Args),
    /// TK-1127 H-570: the posts of 2024 - 2025, counted blind (`notices/past.rs`)
    NoticesPast(notices::past::Args),
    /// TK-1127 H-578: the last half hour of a contract taken off (`settle/mod.rs`)
    Settle(settle::Args),
    /// TK-1127 H-576: the hour in which Binance changes margin tiers (`notices/tiers/`)
    NoticesTiers(notices::tiers::Args),
    /// TK-1127 H-575: the short after a futures delisting notice, the posts of 2024 - 2025 (`notices/delist.rs`)
    NoticesDelist(notices::delist::Args),
    /// TK-1127 H-567: what is left after Upbit's notice on Binance's futures (`upbit/`)
    Upbit(upbit::Args),
    /// TK-1127 H-569: the same notices on 2024 - 2025 from the public archive, two words (`upbitpast/`)
    UpbitPast(upbitpast::Args),
    /// TK-1127 H-577: the second after a funding stamp, the order past the size of the move (`fundsec/`)
    FundSec(fundsec::Args),
    /// TK-1127 H-577: the shut sample made ready blind: its stamps, its files' weight, their cuts (`fundsec/shut.rs`)
    FundSecFiles(fundsec::FileArgs),
    /// TK-1125 H-543 T5 and H-551: can an order stand at the next wall (`nextwall.rs`)
    NextWall(nextwall::Args),
    /// TK-1125 H-588: the entry at the tip as three to five limits, the mark saying when (`splitentry/`)
    SplitEntry(splitentry::Args),
    /// TK-1125 H-586: best bid and ask by the millisecond at the tip of a stick (`--stage cut-*|list|marks`, `tipquotes/`)
    TipQuotes(tipquotes::Args),
    /// TK-1125 H-549 step 1: our own money against the mark's wave, by the books (`markevent/fade/book.rs`)
    MarkFadeBook(Box<FadeBookArgs>),
    /// TK-1125 H-548: against the mark's wave, once it has passed (`markevent/fade.rs`)
    MarkFade(Box<FadeArgs>),
    /// TK-1125 H-550: who is thrown out by the mark - stops at round prices, who trades with the wave (`--mode walk|read`, `markwho/`)
    MarkWho(Box<markwho::Args>),
    /// TK-1125 F3: the index of the mark from the venues' own trades (`--stage plan|fetch|read`)
    MarkSpot(markspot::Args),
    /// TK-1125 H-563: the blind count of the sticks of Binance's spot (`spotmarket/`)
    SpotMarket(spotmarket::Args),
    /// TK-1125 per-lot fill cap: the tables of the four MACD books from one `retune run --dump-fills --marks` dump over the five rows (cell id = k * 100000 + book cell: 0 none, 1 `fs=1`, 2 `fc=100`, 3 `fc=25`, 4 `fc=100;cb=1`; `fills.tsv`, `fills-cap.tsv`, `book.tsv`, `marks.tsv`)
    FillCapTables {
        /// the dump directory
        #[arg(long)]
        dir: PathBuf,
        #[arg(long)]
        out: PathBuf,
    },
    /// TK-1125 H-540: does the money behind a blow's extreme know that the stick still flies (`behind.rs`)
    Behind(Box<BehindArgs>),
    /// TK-1125 H-541: does the size of the push add to the money before our stop (`spent.rs`)
    Spent(Box<SpentArgs>),
    /// TK-1125 H-544 / H-545: the mark's printed row as an event (`markevent.rs`)
    Markevent(Box<MarkEventArgs>),
    /// TK-1125: the anatomy of the wave after the mark's row (`markevent/anatomy.rs`)
    MarkAnatomy(Box<AnatomyArgs>),
    /// TK-1125: the coin-hours with a mark candle of 2.9 % and more that the store lacks, as a `wall-fetch` list on stdout
    MarkHours {
        #[arg(long, default_value = "/dev/shm/tk1125-mark")]
        marks: PathBuf,
        #[arg(long, default_value = "/dev/shm/tk1125-bw/markm")]
        candles: PathBuf,
    },
    /// TK-1125 / H-542: is the money before our stop still there when the price comes back
    Pulled(Box<PulledArgs>),
    /// TK-1125 study of the mark price, block M: how the mark and the index are made (`markmech/`)
    MarkMech(Box<markmech::Args>),
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    alpha::wickentry::tape::open_from(cli.tape_from, cli.owner_word.as_deref())?;
    match cli.cmd {
        Cmd::ExitAhead(a) => exit_ahead::run(&a),
        Cmd::Forced(a) => forced::run(&a),
        Cmd::BounceLead(a) => bouncelead::run(&a),
        Cmd::BounceLots(a) => bouncelead::lots::run(&a),
        Cmd::ExitClock(c) => exit_clock(c),
        Cmd::MarkSpot(a) => markspot::run(&a),
        Cmd::SpotMarket(a) => spotmarket::run(&a),
        Cmd::MarkWho(a) => markwho::run(&a),
        Cmd::MarkOpen(a) => openlot::run(&a),
        Cmd::OpenLoss(a) => openloss::run(&a),
        Cmd::FastTurn(a) => fastturn::run(&a),
        Cmd::BounceGrid(a) => bgrid::run(&a),
        Cmd::RiskSet(a) => riskset::run(&a),
        Cmd::StepChange(a) => stepchange::run(&a),
        Cmd::December(a) => december::run(&a),
        Cmd::LongLine(a) => longline::run(&a),
        Cmd::Assembly(a) => assembly::run(&a),
        Cmd::BuildLeave(a) => buildleave::run(&a),
        Cmd::FillCapTables { dir, out } => {
            let n = fillcap_tables::cmd_tables(&fillcap_tables::TablesArgs {
                dir,
                out: out.clone(),
            })?;
            eprintln!("fill-cap-tables: {n} lots -> {}", out.display());
            Ok(())
        }
        Cmd::Pulled(a) => {
            let line = pulled::run(&pulled::Args {
                runs: a.run,
                walk: a.walk,
                days: a.days,
                b_marks: a.b_marks,
                store: a.store,
                tape: a.tape,
                out: a.out.clone(),
                threads: a.threads,
                test: a.test,
            })?;
            eprintln!("pulled: {line} -> {}", a.out.display());
            Ok(())
        }
        Cmd::Spent(a) => {
            let line = spent::run(&spent::Args {
                runs: a.run,
                walk: a.walk,
                days: a.days,
                a_lots: a.a_lots,
                b_marks: a.b_marks,
                rows: a.rows,
                tape: a.tape,
                out: a.out,
                threads: a.threads,
            })?;
            eprintln!("spent: {line}");
            Ok(())
        }
        Cmd::MarkMech(a) => markmech::run(&a),
        Cmd::Notices(a) => {
            println!("{}", notices::run(&a)?);
            Ok(())
        }
        Cmd::FundSecFiles(a) => {
            println!("{}", fundsec::files_run(&a)?);
            Ok(())
        }
        Cmd::FundSec(a) => {
            println!("{}", fundsec::run(&a)?);
            Ok(())
        }
        Cmd::UpbitPast(a) => {
            println!("{}", upbitpast::run(&a)?);
            Ok(())
        }
        Cmd::NoticesSeen(a) => {
            println!("{}", notices::seen::run(&a)?);
            Ok(())
        }
        Cmd::NoticesDelist(a) => {
            println!("{}", notices::delist::run(&a)?);
            Ok(())
        }
        Cmd::Settle(a) => {
            println!("{}", settle::run(&a)?);
            Ok(())
        }
        Cmd::NoticesPast(a) => {
            println!("{}", notices::past::run(&a)?);
            Ok(())
        }
        Cmd::NoticesTiers(a) => {
            println!("{}", notices::tiers::run(&a)?);
            Ok(())
        }
        Cmd::Upbit(a) => {
            println!("{}", upbit::run(&a)?);
            Ok(())
        }
        Cmd::NextWall(a) => {
            println!("{}", nextwall::run(&a)?);
            Ok(())
        }
        Cmd::Usdcpair(a) => usdcpair::run(&a),
        Cmd::SplitEntry(a) => splitentry::run(&a),
        Cmd::TipQuotes(a) => tipquotes::run(&a),
        Cmd::WallFive(a) => {
            println!("{}", wallfive::run(&a)?);
            Ok(())
        }
        Cmd::Behind(a) => {
            let line = behind::run(&behind::Args {
                runs: a.run,
                walk: a.walk,
                mended: a.mended,
                days: a.days,
                wide: a.wide,
                ages: a.ages,
                store: a.store,
                tape: a.tape,
                out: a.out,
                threads: a.threads,
            })?;
            eprintln!("behind: {line}");
            Ok(())
        }
        Cmd::MarkFadeTrade(a) => {
            let f = a.fade;
            let line = markevent::fade::trade::run(&markevent::fade::trade::Args {
                fade: markevent::fade::Args {
                    marks: f.marks,
                    more: f.more,
                    tape: f.tape,
                    blows: f.blows,
                    lots: f.lots,
                    reference: f.reference,
                    out: f.out,
                    stage: f.stage,
                    threads: f.threads,
                },
                store: a.store,
                scratch: a.scratch,
                ps: a.ps,
                what: a.what,
                live_lots: a.live_lots,
                held: markevent::fade::trade::held::inputs::Paths {
                    theirs: a.their_rows,
                    signs: a.signs,
                    spot: a.spot,
                    weights: a.weights,
                },
            })?;
            eprintln!("mark-fade-trade: {line}");
            Ok(())
        }
        Cmd::StickTurn(a) => {
            let line =
                markevent::fade::trade::turned::run(&markevent::fade::trade::turned::Args {
                    stage: a.stage,
                    rows: a.rows,
                    marks: a.marks,
                    more: a.more,
                    tape: a.tape,
                    orders: a.orders,
                    lots: a.lots,
                    spot: a.spot,
                    weights: a.weights,
                    out: a.out,
                    threads: a.threads,
                })?;
            println!("{line}");
            Ok(())
        }
        Cmd::MarkFadeBook(a) => {
            let f = a.fade;
            let line = markevent::fade::book::run(&markevent::fade::book::Args {
                fade: markevent::fade::Args {
                    marks: f.marks,
                    more: f.more,
                    tape: f.tape,
                    blows: f.blows,
                    lots: f.lots,
                    reference: f.reference,
                    out: f.out,
                    stage: f.stage,
                    threads: f.threads,
                },
                store: a.store,
                scratch: a.scratch,
                draw: a.draw,
                plan: a.plan,
            })?;
            eprintln!("mark-fade-book: {line}");
            Ok(())
        }
        Cmd::MarkFade(a) => {
            let line = markevent::fade::run(&markevent::fade::Args {
                marks: a.marks,
                more: a.more,
                tape: a.tape,
                blows: a.blows,
                lots: a.lots,
                reference: a.reference,
                out: a.out,
                stage: a.stage,
                threads: a.threads,
            })?;
            eprintln!("mark-fade: {line}");
            Ok(())
        }
        Cmd::MarkHours { marks, candles } => {
            print!("{}", markevent::anatomy::missing_hours(&marks, &candles)?);
            Ok(())
        }
        Cmd::MarkAnatomy(a) => {
            let line = markevent::anatomy::run(&markevent::anatomy::Args {
                marks: a.marks,
                more: a.more,
                tape: a.tape,
                blows: a.blows,
                weights: a.weights,
                out: a.out,
                paths: a.paths,
                closed: a.closed_half,
                threads: a.threads,
            })?;
            eprint!("{line}");
            Ok(())
        }
        Cmd::Markevent(a) => {
            let text = markevent::run(&markevent::Args {
                marks: a.marks,
                tape: a.tape,
                blows: a.blows,
                store: a.store,
                lots: a.lots,
                fine: a.fine,
                out: a.out,
                table: a.table,
                days: a.days,
                results: a.results,
                threads: a.threads,
            })?;
            println!("{text}");
            Ok(())
        }
    }
}
