//! `book walk`: the exit price of every lot through the real depth (the arithmetic of `bookpx.py`, the frozen-book filter of `react10_real.py`).
//!
//! All lots of one position that leave at the same moment are one order: they walk the book together and share its mean price. The walked price
//! replaces the engine's `p_out` (which holds its own 2 ticks of slippage), so those ticks leave the number with it. A maker exit (`how` 0 the
//! resting centre, 21 netted by an opposite fill) is not walked. A lot with an unknown book has no real price.

use anyhow::{Context, Result};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use super::taker::{self, Entry};
use super::{pipeline, tsv, Book, BANDS_PCT, HOUR_MS};

pub const MAX_AGE_MS: i64 = 2000;
pub const MAKER_BPS: f64 = 1.4;
pub const TAKER_BPS: f64 = 3.5;
/// The order's money beyond the 10 % band is priced this far from the best, a fraction.
const BEYOND: f64 = 0.12;
/// The notional of a lot whose net is 0 (no way to read its size from the file), $.
const LOT_USD: f64 = 500.0;

pub struct Args {
    pub fills: Vec<PathBuf>,
    pub books: Vec<PathBuf>,
    /// answers the moments the files lack
    pub store: Option<pipeline::Opts>,
    pub out: PathBuf,
    pub cells: Vec<u32>,
    pub exit_add_ms: i64,
    pub max_age_ms: i64,
    pub entry: Entry,
    /// $ a lot risks, with the stop that sets its size
    pub risk: Option<f64>,
    pub stop_pct: Option<f64>,
}

/// A lot of `fills.tsv`.
#[derive(Clone, Debug)]
pub struct Lot {
    /// which of the given files
    pub file: usize,
    pub cell: u32,
    pub phase: String,
    pub job: String,
    pub coin: String,
    pub pos: String,
    pub lot: String,
    pub sd: i8,
    pub rung: String,
    pub t_in: i64,
    pub p_in: f64,
    pub t_out: i64,
    pub p_out: f64,
    pub how: u8,
    pub net_bps: f64,
    pub net_usd: f64,
    /// the lot's МПП / МПУ, bps (NaN when the file has no such columns)
    pub mfe_bps: f64,
    pub mae_bps: f64,
    /// the lot's size from the file (`SIZE_COLUMNS`), when it has one
    pub size_usd: Option<f64>,
}

impl Lot {
    pub fn maker_exit(&self) -> bool {
        self.how == 0 || self.how == 21
    }

    /// $ of the lot: the file's size column; without one, read back from `net_usd = net_bps × notional` (500 $ but for the part lots of a
    /// fill cap).
    pub fn notional(&self) -> f64 {
        if let Some(usd) = self.size_usd {
            usd
        } else if self.net_bps.abs() > 1e-6 {
            self.net_usd / self.net_bps * 1e4
        } else {
            LOT_USD
        }
    }
}

/// The names a size column of `fills.tsv` may have.
const SIZE_COLUMNS: [&str; 3] = ["size_usd", "lot_usd", "notional_usd"];

/// The lots of the files, of the given cells (all when none).
pub fn read_fills(paths: &[PathBuf], cells: &[u32]) -> Result<Vec<Lot>> {
    let mut lots = Vec::new();
    for (file, path) in paths.iter().enumerate() {
        let (head, lines) = tsv::open(path)?;
        let at = tsv::places(
            &head,
            [
                "cell", "phase", "job", "coin", "pos", "lot", "sd", "rung", "t_in_ms", "p_in",
                "t_out_ms", "p_out", "how", "net_bps", "net_usd",
            ],
        )?;
        let extra = ["mfe_bps", "mae_bps"].map(|n| head.iter().position(|h| h == n));
        let size = head.iter().position(|h| SIZE_COLUMNS.contains(&h.as_str()));
        for line in lines {
            let line = line?;
            let size_usd = size
                .and_then(|i| line.split('\t').nth(i))
                .map(tsv::parse)
                .transpose()?;
            let [mfe_bps, mae_bps] = extra.map(|i| {
                i.and_then(|i| line.split('\t').nth(i))
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(f64::NAN)
            });
            let [cell, phase, job, coin, pos, lot, sd, rung, t_in, p_in, t_out, p_out, how, net_bps, net_usd] =
                tsv::fields(&line, &at)?;
            let cell: u32 = tsv::parse(cell)?;
            if !cells.is_empty() && !cells.contains(&cell) {
                continue;
            }
            lots.push(Lot {
                file,
                cell,
                phase: phase.into(),
                job: job.into(),
                coin: coin.into(),
                pos: pos.into(),
                lot: lot.into(),
                sd: tsv::parse(sd)?,
                rung: rung.into(),
                t_in: tsv::parse(t_in)?,
                p_in: tsv::parse(p_in)?,
                t_out: tsv::parse(t_out)?,
                p_out: tsv::parse(p_out)?,
                how: tsv::parse(how)?,
                net_bps: tsv::parse(net_bps)?,
                net_usd: tsv::parse(net_usd)?,
                mfe_bps,
                mae_bps,
                size_usd,
            });
        }
    }
    Ok(lots)
}

/// (coin, moment) -> the answer (`None` = unknown book); the first file that holds a pair wins.
pub type Books = HashMap<String, HashMap<i64, Option<Book>>>;

pub fn read_books(paths: &[PathBuf]) -> Result<Books> {
    let mut books = Books::new();
    for path in paths {
        read_book_file(path, &mut books)?;
    }
    Ok(books)
}

fn read_book_file(path: &Path, books: &mut Books) -> Result<()> {
    let (head, lines) = tsv::open(path)?;
    let [t, bid, ask, age, sgap, coin] =
        tsv::places(&head, ["T", "bid", "ask", "age", "sgap", "coin"])?;
    let names: Vec<String> = ["b", "a"]
        .iter()
        .flat_map(|s| BANDS_PCT.iter().map(move |x| format!("{s}{x}")))
        .collect();
    let depth: Vec<usize> = names
        .iter()
        .map(|n| {
            head.iter()
                .position(|h| h == n)
                .with_context(|| format!("no column {n}"))
        })
        .collect::<Result<_>>()?;
    for line in lines {
        let line = line?;
        let all: Vec<&str> = line.split('\t').collect();
        let get = |i: usize| {
            all.get(i)
                .copied()
                .with_context(|| format!("short line: {line}"))
        };
        let top: f64 = tsv::parse(get(bid)?)?;
        let book = if top.is_finite() {
            let mut vals = depth.iter().map(|&i| get(i).and_then(tsv::parse::<f64>));
            let mut k = Book {
                bid: top,
                ask: tsv::parse(get(ask)?)?,
                age: whole(get(age)?)?,
                sgap: whole(get(sgap)?)?,
                b: [0.0; 14],
                a: [0.0; 14],
            };
            for slot in k.b.iter_mut().chain(k.a.iter_mut()) {
                *slot = vals.next().context("short line")??;
            }
            Some(k)
        } else {
            None
        };
        books
            .entry(get(coin)?.to_string())
            .or_default()
            .entry(tsv::parse(get(t)?)?)
            .or_insert(book);
    }
    Ok(())
}

/// A whole number that another writer may have printed as `12.0`.
fn whole(s: &str) -> Result<i64> {
    tsv::parse(s.strip_suffix(".0").unwrap_or(s))
}

/// The mean price of an order of `coins` coins: a long (`sd` 1) sells into the bids, a short buys from the asks. The money standing between two
/// bands is taken as spread evenly over them.
pub fn price(book: &Book, sd: i8, coins: f64) -> f64 {
    let (top, depth, s) = if sd > 0 {
        (book.bid, &book.b, 1.0)
    } else {
        (book.ask, &book.a, -1.0)
    };
    let usd = coins * top;
    let (mut below, mut near, mut cost) = (0.0, 0.0, 0.0);
    for (&d, pct) in depth.iter().zip(BANDS_PCT) {
        let far = pct / 100.0;
        let w = d - below;
        let g = (usd - below).max(0.0).min(w);
        let part = if w > 0.0 { g / w.max(1e-9) } else { 0.0 };
        cost += g * (near + (far - near) * part / 2.0);
        below = d;
        near = far;
    }
    cost += (usd - below).max(0.0) * BEYOND;
    top * (1.0 - s * cost / usd.max(1e-9))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Walked,
    /// a maker exit: the model price is the price
    Maker,
    /// the moment is in none of the answer files (not asked, or the vendor lacks the hour)
    NoAnswer,
    /// asked, the hour gave no book at the moment
    NoBook,
    /// the last message is older than the limit
    Frozen,
}

impl Status {
    pub fn name(self) -> &'static str {
        match self {
            Status::Walked => "walked",
            Status::Maker => "maker",
            Status::NoAnswer => "no_answer",
            Status::NoBook => "no_book",
            Status::Frozen => "frozen",
        }
    }
}

/// One lot's result.
#[derive(Clone, Copy, Debug)]
pub struct Walked {
    pub status: Status,
    pub age: Option<i64>,
    /// (price, net bps, net $) through the book
    pub real: Option<(f64, f64, f64)>,
    /// net $ of this lot walking the book ALONE (the one-order reading takes a position's first lot only)
    pub solo_usd: Option<f64>,
}

/// One result a lot, in the order of `lots`.
pub fn walk(lots: &[Lot], books: &Books, exit_add_ms: i64, max_age_ms: i64) -> Vec<Walked> {
    let order = |l: &Lot| {
        (
            l.file,
            l.cell,
            l.phase.clone(),
            l.job.clone(),
            l.coin.clone(),
            l.pos.clone(),
            l.sd,
            l.t_out,
        )
    };
    // the coins of every order (the lots of a position that leave together)
    let mut size: BTreeMap<_, f64> = BTreeMap::new();
    for l in lots.iter().filter(|l| !l.maker_exit()) {
        *size.entry(order(l)).or_insert(0.0) += l.notional() / l.p_in;
    }
    lots.iter()
        .map(|l| {
            let unknown = |status, age| Walked {
                status,
                age,
                real: None,
                solo_usd: None,
            };
            if l.maker_exit() {
                return unknown(Status::Maker, None);
            }
            let found = books
                .get(&l.coin)
                .and_then(|m| m.get(&(l.t_out + exit_add_ms)));
            let book = match found {
                None => return unknown(Status::NoAnswer, None),
                Some(None) => return unknown(Status::NoBook, None),
                Some(Some(b)) => b,
            };
            if book.age > max_age_ms {
                return unknown(Status::Frozen, Some(book.age));
            }
            let coins = size.get(&order(l)).copied().unwrap_or(0.0);
            let net =
                |px: f64| f64::from(l.sd) * (px - l.p_in) / l.p_in * 1e4 - MAKER_BPS - TAKER_BPS;
            let px = price(book, l.sd, coins);
            let bps = net(px);
            let alone = net(price(book, l.sd, l.notional() / l.p_in));
            Walked {
                status: Status::Walked,
                age: Some(book.age),
                real: Some((px, bps, l.notional() * bps * 1e-4)),
                solo_usd: Some(l.notional() * alone * 1e-4),
            }
        })
        .collect()
}

/// The counts and sums of one cell: walked lots in both prices, everything else apart in the model price.
#[derive(Default, Debug, PartialEq)]
pub struct Sum {
    pub lots: u32,
    pub walked: u32,
    pub walked_model: f64,
    pub walked_real: f64,
    pub maker: u32,
    pub maker_model: f64,
    pub no_answer: u32,
    pub no_book: u32,
    pub frozen: u32,
    pub unknown_model: f64,
}

pub fn sums(lots: &[Lot], walked: &[Walked]) -> BTreeMap<u32, Sum> {
    let mut by: BTreeMap<u32, Sum> = BTreeMap::new();
    for (l, w) in lots.iter().zip(walked) {
        let s = by.entry(l.cell).or_default();
        s.lots += 1;
        match w.status {
            Status::Walked => {
                s.walked += 1;
                s.walked_model += l.net_usd;
                s.walked_real += w.real.map_or(0.0, |r| r.2);
            }
            Status::Maker => {
                s.maker += 1;
                s.maker_model += l.net_usd;
            }
            Status::NoAnswer => s.no_answer += 1,
            Status::NoBook => s.no_book += 1,
            Status::Frozen => s.frozen += 1,
        }
        if matches!(w.status, Status::NoAnswer | Status::NoBook | Status::Frozen) {
            s.unknown_model += l.net_usd;
        }
    }
    by
}

/// The moments that no answer file holds (exits; fills too for taker entries), answered through the store in one pass over the hours.
fn answer_from_store(
    lots: &[Lot],
    exit_add_ms: i64,
    entry: Entry,
    opts: &pipeline::Opts,
    books: &mut Books,
) -> Result<()> {
    let exits = lots
        .iter()
        .filter(|l| !l.maker_exit())
        .map(|l| (l.coin.clone(), l.t_out + exit_add_ms));
    let fills = lots
        .iter()
        .filter(|_| entry == Entry::Taker)
        .map(|l| (l.coin.clone(), l.t_in));
    let moments = exits
        .chain(fills)
        .filter(|(c, t)| !books.get(c).is_some_and(|m| m.contains_key(t)));
    let jobs = pipeline::jobs(moments.map(|(c, t)| (c, t.div_euclid(HOUR_MS), t)));
    let done = pipeline::pass(&jobs, opts)?;
    for (job, d) in jobs.iter().zip(&done.hours) {
        let m = books.entry(job.coin.clone()).or_default();
        for a in &d.answers {
            m.insert(a.t, a.book);
        }
    }
    done.check()
}

pub fn run(args: &Args) -> Result<()> {
    let mut lots = read_fills(&args.fills, &args.cells)?;
    if let Some((risk, stop_pct)) = args.risk.zip(args.stop_pct) {
        taker::size_from_risk(&mut lots, risk, stop_pct, args.entry);
    }
    let mut books = read_books(&args.books)?;
    if args.books.is_empty() && args.store.is_none() {
        anyhow::bail!("give --books or --store");
    }
    if let Some(opts) = &args.store {
        answer_from_store(&lots, args.exit_add_ms, args.entry, opts, &mut books)?;
    }
    let mut walked = walk(&lots, &books, args.exit_add_ms, args.max_age_ms);
    let ends = (args.entry == Entry::Taker).then(|| {
        taker::walk_entries(
            &lots,
            &books,
            &mut walked,
            args.exit_add_ms,
            args.max_age_ms,
        )
    });
    let f = std::fs::File::create(&args.out)
        .with_context(|| format!("create {}", args.out.display()))?;
    let mut o = BufWriter::new(f);
    let mut head = String::from("file\tcell\tphase\tjob\tcoin\tpos\tlot\tsd\trung\tt_in_ms\tp_in\tt_out_ms\tp_out\thow\tnotional_usd\tstatus\tage\treal_px\treal_net_bps\treal_net_usd\tnet_bps\tnet_usd\tsolo_real_usd\tmfe_bps\tmae_bps");
    if ends.is_some() {
        head.push_str("\tentry_status\tentry_age\treal_in_px\tentry_cost_usd\texit_cost_usd");
    }
    if args.risk.is_some() {
        head.push_str("\tr");
    }
    writeln!(o, "{head}")?;
    let empty = |v: Option<String>| v.unwrap_or_default();
    for (i, (l, w)) in lots.iter().zip(&walked).enumerate() {
        write!(
            o,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            l.file,
            l.cell,
            l.phase,
            l.job,
            l.coin,
            l.pos,
            l.lot,
            l.sd,
            l.rung,
            l.t_in,
            l.p_in,
            l.t_out,
            l.p_out,
            l.how,
            l.notional(),
            w.status.name(),
            empty(w.age.map(|a| a.to_string())),
            empty(w.real.map(|r| r.0.to_string())),
            empty(w.real.map(|r| r.1.to_string())),
            empty(w.real.map(|r| r.2.to_string())),
            l.net_bps,
            l.net_usd,
            empty(w.solo_usd.map(|v| v.to_string())),
            l.mfe_bps,
            l.mae_bps
        )?;
        if let Some(e) = ends.as_ref().and_then(|e| e.get(i)) {
            write!(
                o,
                "\t{}\t{}\t{}\t{}\t{}",
                e.status.name(),
                empty(e.age.map(|a| a.to_string())),
                empty(e.px.map(|v| v.to_string())),
                empty(e.cost_in.map(|v| v.to_string())),
                empty(e.cost_out.map(|v| v.to_string())),
            )?;
        }
        if let Some(risk) = args.risk {
            write!(o, "\t{}", empty(w.real.map(|r| (r.2 / risk).to_string())))?;
        }
        writeln!(o)?;
    }
    o.flush()?;
    let distinct: HashSet<(&str, i64)> = lots
        .iter()
        .filter(|l| !l.maker_exit())
        .map(|l| (l.coin.as_str(), l.t_out + args.exit_add_ms))
        .collect();
    println!(
        "book walk: {} lots, {} exit moments",
        lots.len(),
        distinct.len()
    );
    for (cell, s) in sums(&lots, &walked) {
        println!(
            "cell {cell}: lots {} | walked {}: model {:.2} $, real {:.2} $ | unknown {} (no answer {}, no book {}, frozen {}): model {:.2} $, not in the real sum | maker {}: model {:.2} $",
            s.lots,
            s.walked,
            s.walked_model,
            s.walked_real,
            s.no_answer + s.no_book + s.frozen,
            s.no_answer,
            s.no_book,
            s.frozen,
            s.unknown_model,
            s.maker,
            s.maker_model
        );
    }
    if let Some(e) = &ends {
        let sum = |f: &dyn Fn(&taker::Ends) -> Option<f64>| e.iter().filter_map(f).sum::<f64>();
        println!(
            "taker entries: $ lost to the book at the entry {:.2}, at the exit {:.2}; lots with an unknown book at the entry {}",
            sum(&|e| e.cost_in),
            sum(&|e| e.cost_out),
            e.iter().filter(|e| e.px.is_none()).count()
        );
    }
    if let Some(risk) = args.risk {
        print!("{}", taker::risk_summary(&lots, &walked, risk));
    }
    Ok(())
}
