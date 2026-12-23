//! TK-1125, H-511 / PS-1519: the live rule's Bybit lots priced by Bybit's own book. No R and no $ is printed here; `venue_read` reads them.
//!
//! `venue-lots`: every lot of the engine pass with its stop (`rr-lots.tsv`), its order, the step class and the SEND of its exit, rebuilt from Bybit's
//! tape as `book stophole` does (the print or the bar's close the rule fired on, kept only when the engine's fill from it is the stored `t_out_ms`).
//! The order arrives 4 ms after the send.
//!
//! `venue-books`: the vendor's order-book hours of those arrivals. An hour file may start with changes only: the state is then built from the last
//! hour before it that holds a snapshot, every hour between replayed in order.
//!
//! `venue-price` (Amendment 1): the whole size of the position's order, our side, walked through (a) the last state at or before the arrival and
//! (b) the first state after it; the price is the worse of the two. The replay is `book::replay` and the walk `book::walk::price`, the ones of the
//! Binance books. A lot whose first state after is more than 100 ms late, or whose shown depth does not hold the size, is a lot without a book.

use super::blind::Days;
use super::blind::MOST_THREADS;
use super::fetch::pool;
use super::price::{exit_at, worst_quarter};
use super::vendor::{book_url, cache_name, Vendor};
use crate::wickentry::book::hour::{self, Table as Hour};
use crate::wickentry::book::replay::{Replay, Replayed, Row};
use crate::wickentry::book::stophole::{signal_fired, stop_fired, Tape};
use crate::wickentry::book::walk::{self, read_fills, Lot};
use crate::wickentry::book::{stopat, Book, HOUR_MS};
use crate::wickentry::otherex::table::{get, text, Table};
use crate::wickwalk::num::{f64_from_i64, f64_from_u64, f64_from_usize, usize_from_f64};
use crate::wickwalk::tape::CoinTape;
use anyhow::{bail, ensure, Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

pub const PHASES: [u32; 4] = [0, 500, 250, 750];
pub const GRIDS: f64 = 4.0;
const CELL: u32 = 1504;
const DROPPED: &str = "LYNUSDT";
/// The exits of the run: the stop, and the two signal exits (break in plus, MACD in minus).
const HOW_STOP: u8 = 4;
const HOW_SIGNAL: [u8; 2] = [30, 36];
/// The offsets of the MACD bars by grid (the cells' `mo`).
const GRID_MO: &str = "0:125,250:187,500:0,750:62";
/// 4 ms from the send to the exit's arrival.
const ARRIVE_MS: i64 = 4;
/// The first state after the arrival may be this late.
const WAIT_MS: i64 = 100;
const DAY_MS: i64 = 86_400_000;
/// 18 December 2026, the last day that may be opened.
pub(super) const LAST_DAY: i64 = 20_805;
/// 1 October 2026.
pub(super) const FIRST_DAY: i64 = 20_727;
const BEFORE_MS: i64 = 3_600_000;
const AFTER_MS: i64 = 600_000;
/// Hours looked back for a snapshot.
const BACK_HOURS: i64 = 48;
/// The widest band of the walk (10 % from the best): the shown depth that has to hold the size.
const WIDEST: usize = 13;

#[derive(clap::Args, Debug)]
pub struct LotsArgs {
    /// the engine pass: `p<grid>/{fills.tsv, rr-lots.tsv, blow-orders.tsv, cells.in}`
    #[arg(long)]
    pub run: PathBuf,
    /// Bybit's `days.tsv` of the pass
    #[arg(long)]
    pub days: PathBuf,
    /// Bybit's tick store of the pass
    #[arg(long)]
    pub tape: PathBuf,
    /// `lots.tsv`
    #[arg(long)]
    pub out: PathBuf,
    /// the delay of the run, ms (the cell's `ml`): the exit arrives this long after it is sent
    #[arg(long, default_value_t = ARRIVE_MS)]
    pub lat_ms: i64,
}

#[derive(clap::Args, Debug)]
pub struct BooksArgs {
    #[arg(long)]
    pub lots: PathBuf,
    /// where the vendor's hour files are kept
    #[arg(long)]
    pub raw: PathBuf,
    /// only the lots of the fine step
    #[arg(long)]
    pub fine_only: bool,
    /// workers over the coins (the output is the same with one)
    #[arg(long, default_value_t = MOST_THREADS)]
    pub threads: usize,
}

#[derive(clap::Args, Debug)]
pub struct PriceBooksArgs {
    #[arg(long)]
    pub lots: PathBuf,
    #[arg(long)]
    pub raw: PathBuf,
    #[arg(long)]
    pub tape: PathBuf,
    /// only the lots of the fine step
    #[arg(long)]
    pub fine_only: bool,
    /// `prices.tsv`
    #[arg(long)]
    pub out: PathBuf,
    /// workers over the coins (the output is the same with one)
    #[arg(long, default_value_t = MOST_THREADS)]
    pub threads: usize,
}

#[derive(clap::Args, Debug)]
pub struct HandArgs {
    #[arg(long)]
    pub raw: PathBuf,
    #[arg(long)]
    pub sym: String,
    /// the arrival, ms
    #[arg(long)]
    pub arrive: i64,
    /// every row of the chain up to 100 ms after the arrival
    #[arg(long)]
    pub out: PathBuf,
}

/// One row of `lots.tsv`.
#[derive(Clone, Debug)]
pub struct VLot {
    pub phase: String,
    pub job: String,
    pub coin: String,
    pub pos: String,
    pub lot: String,
    pub sd: i8,
    pub t_in: i64,
    pub t_out: i64,
    pub p_in: f64,
    pub p_out: f64,
    pub how: u8,
    pub r_pct: f64,
    pub size: f64,
    pub fine: bool,
    pub t_blow: i64,
    pub t_order: i64,
    /// the exit's arrival: the rebuilt send + 4 ms; the engine's fill where the send is not found
    pub arrive: i64,
    pub rebuilt: bool,
    pub mfe: f64,
    pub mae: f64,
}

const LOTS_HEAD: &str = "phase\tjob\tcoin\tpos\tlot\tsd\tt_in_ms\tt_out_ms\tp_in\tp_out\thow\tr_pct\tsize_usd\tfine\tt_blow_ms\tt_order_ms\tarrive_ms\trebuilt\tmfe_pct\tmae_pct";

impl VLot {
    fn line(&self) -> String {
        format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            self.phase,
            self.job,
            self.coin,
            self.pos,
            self.lot,
            self.sd,
            self.t_in,
            self.t_out,
            self.p_in,
            self.p_out,
            self.how,
            self.r_pct,
            self.size,
            u8::from(self.fine),
            self.t_blow,
            self.t_order,
            self.arrive,
            u8::from(self.rebuilt),
            self.mfe,
            self.mae
        )
    }
}

pub fn read_lots(path: &Path) -> Result<Vec<VLot>> {
    let t = Table::read(path)?;
    let at = t.places([
        "phase",
        "job",
        "coin",
        "pos",
        "lot",
        "sd",
        "t_in_ms",
        "t_out_ms",
        "p_in",
        "p_out",
        "how",
        "r_pct",
        "size_usd",
        "fine",
        "t_blow_ms",
        "t_order_ms",
        "arrive_ms",
        "rebuilt",
        "mfe_pct",
        "mae_pct",
    ])?;
    t.rows
        .iter()
        .map(|r| {
            let [phase, job, coin, pos, lot, sd, t_in, t_out, p_in, p_out, how, r_pct, size, fine, t_blow, t_order, arrive, rebuilt, mfe, mae] =
                at;
            Ok(VLot {
                phase: text(r, phase)?.into(),
                job: text(r, job)?.into(),
                coin: text(r, coin)?.into(),
                pos: text(r, pos)?.into(),
                lot: text(r, lot)?.into(),
                sd: get(r, sd)?,
                t_in: get(r, t_in)?,
                t_out: get(r, t_out)?,
                p_in: get(r, p_in)?,
                p_out: get(r, p_out)?,
                how: get(r, how)?,
                r_pct: get(r, r_pct)?,
                size: get(r, size)?,
                fine: text(r, fine)? == "1",
                t_blow: get(r, t_blow)?,
                t_order: get(r, t_order)?,
                arrive: get(r, arrive)?,
                rebuilt: text(r, rebuilt)? == "1",
                mfe: get(r, mfe)?,
                mae: get(r, mae)?,
            })
        })
        .collect()
}

pub fn days_of(path: &Path) -> Result<Days> {
    let t = Table::read(path)?;
    let [sym, day, step, prints, usd] = t.places(["sym", "day", "step_e8", "prints", "usd"])?;
    let mut out = HashMap::new();
    for r in &t.rows {
        out.insert(
            (text(r, sym)?.to_string(), get(r, day)?),
            (get(r, step)?, get(r, prints)?, get(r, usd)?),
        );
    }
    Ok(Days(out))
}

/// (stop %, size $) of a lot, by (job, coin, pos, sd, `t_in`).
type Risk = HashMap<(String, String, String, i8, i64), (f64, f64)>;

fn risk_of(path: &Path) -> Result<Risk> {
    let t = Table::read(path)?;
    let [cell, job, coin, pos, sd, t_in, r_pct, size] = t.places([
        "cell", "job", "coin", "pos", "sd", "t_in_ms", "r_pct", "size_usd",
    ])?;
    let mut out = Risk::new();
    for r in &t.rows {
        if get::<u32>(r, cell)? != CELL {
            continue;
        }
        let key = (
            text(r, job)?.into(),
            text(r, coin)?.into(),
            text(r, pos)?.into(),
            get(r, sd)?,
            get(r, t_in)?,
        );
        ensure!(
            out.insert(key, (get(r, r_pct)?, get(r, size)?)).is_none(),
            "rr-lots: a lot twice"
        );
    }
    Ok(out)
}

/// The filled orders: (job, coin, sd, fill ms) -> (blow ms, order ms).
type Orders = HashMap<(String, String, i8, i64), (i64, i64)>;

fn orders_of(path: &Path) -> Result<Orders> {
    let t = Table::read(path)?;
    let [job, coin, sd, t_blow, t_order, t_gone, gone] = t.places([
        "job",
        "coin",
        "sd",
        "t_blow_ms",
        "t_order_ms",
        "t_gone_ms",
        "gone",
    ])?;
    let mut out = Orders::new();
    for r in &t.rows {
        if text(r, gone)? != "filled" {
            continue;
        }
        out.insert(
            (
                text(r, job)?.into(),
                text(r, coin)?.into(),
                get(r, sd)?,
                get(r, t_gone)?,
            ),
            (get(r, t_blow)?, get(r, t_order)?),
        );
    }
    Ok(out)
}

/// The cell's keys: the `base` column of `cells.in` after the first `;`.
fn keys_of(path: &Path) -> Result<String> {
    let t = Table::read(path)?;
    let [cell, base] = t.places(["cell", "base"])?;
    for r in &t.rows {
        if get::<u32>(r, cell)? == CELL {
            return Ok(text(r, base)?
                .split_once(';')
                .context("cells.in: no keys")?
                .1
                .to_string());
        }
    }
    bail!("no cell {CELL} in {}", path.display())
}

/// The tape of one coin around `[from, to]` as floats.
pub struct Prints {
    pub t: Vec<i64>,
    pub p: Vec<f64>,
    pub sell: Vec<bool>,
}

pub fn prints(tape: &mut CoinTape, from: i64, to: i64, at: i64) -> Result<Prints> {
    let (slice, _, sell) = tape.slice_usd_bm(from, to, at);
    ensure!(slice.ok && !slice.t.is_empty(), "no tape at {at}");
    Ok(Prints {
        p: slice.pe8.iter().map(|&x| f64_from_i64(x) / 1e8).collect(),
        t: slice.t.clone(),
        sell,
    })
}

fn lots_of_grid(dir: &Path, days: &Days, out: &mut Vec<(Lot, VLot)>) -> Result<()> {
    let fills = read_fills(&[dir.join("fills.tsv")], &[CELL])?;
    let risk = risk_of(&dir.join("rr-lots.tsv"))?;
    let orders = orders_of(&dir.join("blow-orders.tsv"))?;
    for l in fills {
        if l.coin == DROPPED {
            continue;
        }
        let day = l.t_in.div_euclid(DAY_MS);
        ensure!(
            (FIRST_DAY..=LAST_DAY).contains(&day),
            "{} at {}: outside the days that may be opened",
            l.coin,
            l.t_in
        );
        let &(r_pct, size) = risk
            .get(&(l.job.clone(), l.coin.clone(), l.pos.clone(), l.sd, l.t_in))
            .with_context(|| format!("{} at {}: not in rr-lots", l.coin, l.t_in))?;
        let &(t_blow, t_order) = orders
            .get(&(l.job.clone(), l.coin.clone(), l.sd, l.t_in))
            .with_context(|| format!("{} at {}: no order row", l.coin, l.t_in))?;
        let row = VLot {
            phase: l.phase.clone(),
            job: l.job.clone(),
            coin: l.coin.clone(),
            pos: l.pos.clone(),
            lot: l.lot.clone(),
            sd: l.sd,
            t_in: l.t_in,
            t_out: l.t_out,
            p_in: l.p_in,
            p_out: l.p_out,
            how: l.how,
            r_pct,
            size,
            fine: days.fine(&l.coin, l.t_in, l.p_in)?,
            t_blow,
            t_order,
            arrive: l.t_out,
            rebuilt: false,
            mfe: l.mfe_bps / 100.0,
            mae: l.mae_bps / 100.0,
        };
        out.push((l, row));
    }
    Ok(())
}

pub fn lots(a: &LotsArgs) -> Result<()> {
    let days = days_of(&a.days)?;
    let keys = keys_of(&a.run.join("p0/cells.in"))?;
    let cfg = stopat::signal_cfg(&keys)?;
    ensure!(cfg.lat_ms == a.lat_ms, "the cell's delay is {}", cfg.lat_ms);
    let offsets = stopat::offsets(GRID_MO)?;
    let mut all: Vec<(Lot, VLot)> = Vec::new();
    for g in PHASES {
        lots_of_grid(&a.run.join(format!("p{g}")), &days, &mut all)?;
    }
    // the average entry of a position, by the filled $
    let pos = |l: &Lot| {
        (
            l.phase.clone(),
            l.job.clone(),
            l.coin.clone(),
            l.pos.clone(),
            l.sd,
        )
    };
    let mut entry: HashMap<_, (f64, f64)> = HashMap::new();
    for (l, row) in &all {
        let e = entry.entry(pos(l)).or_default();
        e.0 += l.p_in * row.size;
        e.1 += row.size;
    }
    all.sort_by(|a, b| (&a.0.coin, a.0.t_in).cmp(&(&b.0.coin, b.0.t_in)));
    let mut tape: Option<(String, CoinTape)> = None;
    // how -> (lots, rebuilt, not the first firing)
    let mut how: BTreeMap<u8, (usize, usize, usize)> = BTreeMap::new();
    for (l, row) in &mut all {
        if tape.as_ref().is_none_or(|x| x.0 != l.coin) {
            tape = Some((
                l.coin.clone(),
                CoinTape::with_last_day(&a.tape, &l.coin, LAST_DAY),
            ));
        }
        let Some((_, t)) = tape.as_mut() else {
            bail!("no tape");
        };
        let p = prints(t, l.t_in - BEFORE_MS, l.t_out + AFTER_MS, l.t_in)
            .with_context(|| l.coin.clone())?;
        let view = Tape {
            t: &p.t,
            p: &p.p,
            bm: &p.sell,
        };
        let sd = f64::from(l.sd);
        let fired = if l.how == HOW_STOP {
            let (pv, v) = entry.get(&pos(l)).copied().context("no entry")?;
            let level = pv / v * (1.0 - sd * row.r_pct / 100.0);
            stop_fired(&view, l.t_in, l.t_out, sd, level, cfg.lat_ms)
        } else if HOW_SIGNAL.contains(&l.how) {
            let mut own = cfg;
            own.off_ms = *offsets.get(&l.phase).context("a grid without an offset")?;
            signal_fired(&view, l, &own)
        } else {
            None
        };
        let c = how.entry(l.how).or_default();
        c.0 += 1;
        if let Some(f) = fired {
            c.1 += 1;
            c.2 += usize::from(!f.first);
            row.arrive = f.t + a.lat_ms;
            row.rebuilt = true;
        }
    }
    let mut out = String::from(LOTS_HEAD);
    out.push('\n');
    for (_, row) in &all {
        writeln!(out, "{}", row.line())?;
    }
    fs::write(&a.out, out)?;
    let fine = all.iter().filter(|x| x.1.fine).count();
    println!(
        "lots a grid {:.2}, fine step {:.2} (four grids {} / {fine})",
        f64_from_usize(all.len()) / GRIDS,
        f64_from_usize(fine) / GRIDS,
        all.len()
    );
    for (h, (n, r, late)) in &how {
        println!("exit {h}: lots {n}, send rebuilt {r}, of them not at the first firing {late}");
    }
    let quick = all
        .iter()
        .filter(|x| x.1.t_in - x.1.t_order <= ARRIVE_MS)
        .count();
    let hours: BTreeSet<(&str, i64)> = all
        .iter()
        .filter(|x| x.1.fine)
        .map(|x| (x.1.coin.as_str(), x.1.arrive.div_euclid(HOUR_MS)))
        .collect();
    println!(
        "filled within 4 ms of the order's arrival: {:.1} % of all lots; coin-hours of the fine exits {}",
        100.0 * f64_from_usize(quick) / f64_from_usize(all.len().max(1)),
        hours.len()
    );
    Ok(())
}

/// Coin -> the arrivals of its lots, sorted.
fn arrivals(lots: &[VLot], fine_only: bool) -> BTreeMap<String, Vec<i64>> {
    let mut out: BTreeMap<String, BTreeSet<i64>> = BTreeMap::new();
    for l in lots.iter().filter(|l| l.fine || !fine_only) {
        out.entry(l.coin.clone()).or_default().insert(l.arrive);
    }
    out.into_iter()
        .map(|(k, v)| (k, v.into_iter().collect()))
        .collect()
}

/// The time of the hour's earliest snapshot.
fn first_snapshot(h: &Hour) -> Option<i64> {
    h.messages.iter().filter(|m| m.snap).map(|m| m.tx).min()
}

fn held(raw: &Path, sym: &str, hour: i64) -> Result<Option<Hour>> {
    let path = raw.join(cache_name(sym, hour));
    match fs::read(&path) {
        Ok(b) if b.is_empty() => Ok(None),
        Ok(b) => Ok(Some(
            hour::rows(&b).with_context(|| format!("{}", path.display()))?,
        )),
        Err(e) => Err(e).with_context(|| format!("read {}", path.display())),
    }
}

/// The earliest snapshot of a kept hour; none for an hour not kept.
fn snapshot_held(raw: &Path, sym: &str, hour: i64) -> Result<Option<i64>> {
    if !raw.join(cache_name(sym, hour)).exists() {
        return Ok(None);
    }
    Ok(held(raw, sym, hour)?.as_ref().and_then(first_snapshot))
}

/// The hours a moment's two states are read from: the last one at or before it with a snapshot, to the one of `t + 100 ms`. `have` = an hour's earliest snapshot.
fn chain(have: &mut dyn FnMut(i64) -> Result<Option<i64>>, t: i64) -> Result<(i64, i64)> {
    let at = t.div_euclid(HOUR_MS);
    let end = (t + WAIT_MS).div_euclid(HOUR_MS);
    let mut from = at;
    loop {
        if have(from)?.is_some_and(|s| s <= t) {
            return Ok((from, end));
        }
        if at - from >= BACK_HOURS || from <= FIRST_DAY * 24 {
            // no snapshot found: the lot has no book
            return Ok((at, end));
        }
        from -= 1;
    }
}

/// What one coin's books cost.
#[derive(Default)]
struct Fetched {
    files: usize,
    bytes: u64,
    missing: usize,
    back: BTreeMap<i64, usize>,
}

fn coin_books(raw: &Path, vendor: &Vendor, sym: &str, at: &[i64]) -> Result<Fetched> {
    let mut got_of = Fetched::default();
    let mut back = BTreeMap::new();
    let mut seen: HashMap<i64, Option<i64>> = HashMap::new();
    let mut fetch = |hour: i64| -> Result<Option<i64>> {
        if let Some(&s) = seen.get(&hour) {
            return Ok(s);
        }
        ensure!(
            (FIRST_DAY * 24..(LAST_DAY + 1) * 24).contains(&hour),
            "{sym}: hour {hour} may not be opened"
        );
        let path = raw.join(cache_name(sym, hour));
        if !path.exists() {
            let got = vendor.files_at(&[(hour, book_url(sym, hour)?)])?;
            let body = got.into_values().next().flatten();
            if body.is_none() {
                got_of.missing += 1;
            }
            let body = body.unwrap_or_default();
            got_of.files += 1;
            got_of.bytes += u64::try_from(body.len())?;
            fs::write(&path, &body)?;
        }
        let s = held(raw, sym, hour)?.as_ref().and_then(first_snapshot);
        seen.insert(hour, s);
        Ok(s)
    };
    for &t in at {
        let (from, end) = chain(&mut fetch, t)?;
        for h in from..=end {
            fetch(h)?;
        }
        *back.entry(t.div_euclid(HOUR_MS) - from).or_default() += 1;
    }
    got_of.back = back;
    Ok(got_of)
}

pub fn books(a: &BooksArgs) -> Result<()> {
    let lots = read_lots(&a.lots)?;
    fs::create_dir_all(&a.raw)?;
    let vendor = Vendor::from_env(None)?;
    let coins: Vec<(String, Vec<i64>)> = arrivals(&lots, a.fine_only).into_iter().collect();
    let done = pool(coins.len(), a.threads.clamp(1, MOST_THREADS), |k, _| {
        let (sym, at) = coins.get(k).context("no coin")?;
        coin_books(&a.raw, &vendor, sym, at).with_context(|| sym.clone())
    })?;
    let (mut files, mut bytes, mut missing) = (0usize, 0u64, 0usize);
    let mut back: BTreeMap<i64, usize> = BTreeMap::new();
    for x in done {
        files += x.files;
        bytes += x.bytes;
        missing += x.missing;
        for (k, v) in x.back {
            *back.entry(k).or_default() += v;
        }
    }
    println!(
        "files asked {files}, missing {missing}, {:.3} GB",
        f64_from_u64(bytes) / 1e9
    );
    for (k, v) in back {
        println!("arrivals whose snapshot is {k} hours back: {v}");
    }
    Ok(())
}

/// The messages of hours `from..=end`, as the replay's rows, with each message's time (the running maximum).
fn rows_of(raw: &Path, sym: &str, from: i64, end: i64) -> Result<Vec<(i64, Vec<Row>)>> {
    let mut out = Vec::new();
    let mut run = i64::MIN;
    for h in from..=end {
        let path = raw.join(cache_name(sym, h));
        if !path.exists() {
            continue;
        }
        let Some(table) = held(raw, sym, h)? else {
            continue;
        };
        let mut start = 0;
        for m in &table.messages {
            run = run.max(m.tx);
            let rows = table
                .levels
                .get(start..m.end)
                .context("a message past its rows")?
                .iter()
                .map(|l| Row {
                    tx: m.tx,
                    u: m.u,
                    pu: m.pu,
                    snap: m.snap,
                    bid: l.bid,
                    price: f64_from_u64(l.price) / 10f64.powi(i32::from(l.price_dp)),
                    qty: f64_from_u64(l.qty) / 10f64.powi(i32::from(l.qty_dp)),
                })
                .collect();
            start = m.end;
            out.push((run, rows));
        }
    }
    Ok(out)
}

/// The two states around an arrival.
#[derive(Clone, Copy, Debug, Default)]
struct Two {
    last: Option<Book>,
    first: Option<Book>,
    /// ms from the arrival to the first state after it
    wait: Option<i64>,
    /// chain breaks in the hours replayed for it
    breaks: u32,
}

/// The last state at or before each arrival and the first one after it, of one chain of messages (time, rows).
fn around_of(msgs: &[(i64, Vec<Row>)], at: &[i64]) -> HashMap<i64, Two> {
    let next = |t: i64| msgs.get(msgs.partition_point(|m| m.0 <= t)).map(|m| m.0);
    let queries: BTreeSet<i64> = at
        .iter()
        .copied()
        .chain(at.iter().filter_map(|&t| next(t)))
        .collect();
    let queries: Vec<i64> = queries.into_iter().collect();
    let mut replay = Replay::new(&queries);
    for (_, rows) in msgs {
        for r in rows {
            replay.push(r);
        }
    }
    // `breaks`: updates whose previous id is not the id of the message before them
    let Replayed {
        answers,
        breaks,
        snapshot,
    } = replay.finish();
    debug_assert!(snapshot || answers.iter().all(|a| a.book.is_none()));
    let got: HashMap<i64, Option<Book>> = answers.into_iter().map(|a| (a.t, a.book)).collect();
    at.iter()
        .map(|&t| {
            let after = next(t);
            let two = Two {
                last: got.get(&t).copied().flatten(),
                first: after.and_then(|n| got.get(&n).copied().flatten()),
                wait: after.map(|n| n - t),
                breaks,
            };
            (t, two)
        })
        .collect()
}

/// The states around every arrival of one coin.
fn states(raw: &Path, sym: &str, at: &[i64]) -> Result<HashMap<i64, Two>> {
    let mut groups: BTreeMap<(i64, i64), Vec<i64>> = BTreeMap::new();
    let mut seen: HashMap<i64, Option<i64>> = HashMap::new();
    let mut have = |h: i64| -> Result<Option<i64>> {
        if let Some(&s) = seen.get(&h) {
            return Ok(s);
        }
        let s = snapshot_held(raw, sym, h)?;
        seen.insert(h, s);
        Ok(s)
    };
    for &t in at {
        let (from, end) = chain(&mut have, t)?;
        groups.entry((from, end)).or_default().push(t);
    }
    let mut out = HashMap::new();
    for ((from, end), at) in groups {
        out.extend(around_of(&rows_of(raw, sym, from, end)?, &at));
    }
    Ok(out)
}

/// Whether the shown depth of our side holds the size.
fn holds(b: &Book, sd: i8, coins: f64) -> bool {
    let (top, depth) = if sd > 0 { (b.bid, &b.b) } else { (b.ask, &b.a) };
    depth.get(WIDEST).is_some_and(|&d| coins * top <= d)
}

/// The worse of two prices for our side: the lower sale of a long, the higher purchase of a short.
pub fn worse(sd: i8, a: f64, b: f64) -> f64 {
    if sd > 0 {
        a.min(b)
    } else {
        a.max(b)
    }
}

fn pct_at(v: &mut [i64], q: f64) -> i64 {
    v.sort_unstable();
    let i = usize_from_f64((q * f64_from_usize(v.len().saturating_sub(1))).round());
    v.get(i).copied().unwrap_or(-1)
}

struct Priced {
    lot: VLot,
    coins: f64,
    two: Two,
    last: Option<f64>,
    first: Option<f64>,
    book: Option<f64>,
    print: Option<f64>,
    sides: u8,
    why: &'static str,
}

pub fn price_books(a: &PriceBooksArgs) -> Result<()> {
    let lots = read_lots(&a.lots)?;
    // the lots of one position that leave at the same moment are one order: they walk the book together
    let order = |l: &VLot| (l.phase.clone(), l.coin.clone(), l.sd, l.t_out);
    let mut coins: HashMap<_, f64> = HashMap::new();
    for l in &lots {
        *coins.entry(order(l)).or_default() += l.size / l.p_in;
    }
    let lots: Vec<VLot> = lots
        .into_iter()
        .filter(|l| l.fine || !a.fine_only)
        .collect();
    let threads = a.threads.clamp(1, MOST_THREADS);
    let coins_at: Vec<(String, Vec<i64>)> = arrivals(&lots, false).into_iter().collect();
    let read = pool(coins_at.len(), threads, |k, _| {
        let (sym, at) = coins_at.get(k).context("no coin")?;
        states(&a.raw, sym, at).with_context(|| sym.clone())
    })?;
    let books: HashMap<&str, HashMap<i64, Two>> =
        coins_at.iter().map(|x| x.0.as_str()).zip(read).collect();
    let mut sorted = lots;
    sorted.sort_by(|a, b| (&a.coin, a.arrive).cmp(&(&b.coin, b.arrive)));
    let by_coin: Vec<&[VLot]> = sorted.chunk_by(|a, b| a.coin == b.coin).collect();
    let out: Vec<Priced> = pool(by_coin.len(), threads, |k, _| {
        let of = by_coin.get(k).context("no coin")?;
        let mut tape: Option<CoinTape> = None;
        let mut out = Vec::with_capacity(of.len());
        for l in of.iter() {
            let two = books
                .get(l.coin.as_str())
                .and_then(|m| m.get(&l.arrive))
                .copied()
                .context("a lot without its states")?;
            let n = coins.get(&order(l)).copied().context("no order")?;
            let at = |b: Option<Book>| b.map(|b| walk::price(&b, l.sd, n));
            let (last, first) = (at(two.last), at(two.first));
            let why = match (two.last, two.first, two.wait) {
                (None, _, _) => "no state before",
                (_, None, _) | (_, _, None) => "no state after",
                (_, _, Some(w)) if w > WAIT_MS => "state after too late",
                (Some(x), Some(y), _) if !holds(&x, l.sd, n) || !holds(&y, l.sd, n) => "depth",
                _ => "",
            };
            let book = match (last, first) {
                (Some(x), Some(y)) if why.is_empty() => Some(worse(l.sd, x, y)),
                _ => None,
            };
            let t = tape.get_or_insert_with(|| CoinTape::with_last_day(&a.tape, &l.coin, LAST_DAY));
            // the window is wide: with no print within a second of the arrival the row is without a print, not an error
            let p = prints(t, l.arrive - BEFORE_MS, l.arrive + AFTER_MS, l.arrive)?;
            let e = exit_at(&p.t, &p.p, &p.sell, l.sd, l.arrive);
            out.push(Priced {
                coins: n,
                two,
                last,
                first,
                book,
                print: e.own,
                sides: e.sides,
                why,
                lot: l.clone(),
            });
        }
        Ok(out)
    })?
    .into_iter()
    .flatten()
    .collect();
    // how much worse than the print the book is, the worst quarter: what a lot without a book pays
    let mut gaps: Vec<f64> = out
        .iter()
        .filter_map(|x| Some(f64::from(x.lot.sd) * (x.print? - x.book?) / x.print?))
        .collect();
    let gap = worst_quarter(&mut gaps);
    let show = |v: Option<f64>| v.map_or_else(String::new, |x| x.to_string());
    let mut text = String::from("phase\tjob\tcoin\tpos\tlot\tsd\tt_in_ms\tarrive_ms\tfine\tcoins\tage_ms\twait_ms\tbid\task\tpx_last\tpx_first\tpx_print\tprint_sides\tpx\twhy\n");
    for x in &out {
        let l = &x.lot;
        let base = x.print.unwrap_or(l.p_out);
        let px = x.book.unwrap_or(base * (1.0 - f64::from(l.sd) * gap));
        writeln!(
            text,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{px}\t{}",
            l.phase,
            l.job,
            l.coin,
            l.pos,
            l.lot,
            l.sd,
            l.t_in,
            l.arrive,
            u8::from(l.fine),
            x.coins,
            x.two.last.map_or_else(String::new, |b| b.age.to_string()),
            x.two.wait.map_or_else(String::new, |w| w.to_string()),
            show(x.two.last.map(|b| b.bid)),
            show(x.two.last.map(|b| b.ask)),
            show(x.last),
            show(x.first),
            show(x.print),
            x.sides,
            x.why
        )?;
    }
    fs::write(&a.out, text)?;
    for (name, fine) in [("fine step", true), ("all lots", false)] {
        let set: Vec<&Priced> = out.iter().filter(|x| !fine || x.lot.fine).collect();
        let mut why: BTreeMap<&str, usize> = BTreeMap::new();
        for x in set.iter().filter(|x| !x.why.is_empty()) {
            *why.entry(x.why).or_default() += 1;
        }
        let none: usize = why.values().sum();
        let mut age: Vec<i64> = set
            .iter()
            .filter_map(|x| x.two.last.map(|b| b.age))
            .collect();
        let mut wait: Vec<i64> = set.iter().filter_map(|x| x.two.wait).collect();
        let crossed = set
            .iter()
            .filter(|x| x.two.last.is_some_and(|b| b.bid >= b.ask))
            .count();
        let parts: Vec<String> = why.iter().map(|(k, v)| format!("{k} {v}")).collect();
        let broken = set.iter().filter(|x| x.two.breaks > 0).count();
        println!("{name}: lots whose replayed hours hold a chain break {broken}");
        println!(
            "{name}: lots (four grids) {}, without a book {none} = {:.2} % [{}]; age of the last state ms median {} p90 {}; wait for the first after median {} p90 {}; crossed states {crossed}; without a print {}",
            set.len(),
            100.0 * f64_from_usize(none) / f64_from_usize(set.len().max(1)),
            parts.join(", "),
            pct_at(&mut age, 0.5),
            pct_at(&mut age, 0.9),
            pct_at(&mut wait, 0.5),
            pct_at(&mut wait, 0.9),
            set.iter().filter(|x| x.print.is_none()).count()
        );
    }
    println!(
        "mean gap of the worst quarter, book against print: {:.4} %",
        gap * 100.0
    );
    Ok(())
}

/// The rows of the chain of one arrival, for a count by hand.
pub fn hand(a: &HandArgs) -> Result<()> {
    let mut have = |h: i64| snapshot_held(&a.raw, &a.sym, h);
    let (from, end) = chain(&mut have, a.arrive)?;
    let msgs = rows_of(&a.raw, &a.sym, from, end)?;
    let mut out = String::from("t_ms\tkind\tu\tpu\tside\tprice\tqty\n");
    for (t, rows) in &msgs {
        if *t > a.arrive + WAIT_MS {
            break;
        }
        for r in rows {
            writeln!(
                out,
                "{t}\t{}\t{}\t{}\t{}\t{}\t{}",
                if r.snap { "snapshot" } else { "delta" },
                r.u,
                r.pu,
                if r.bid { "bid" } else { "ask" },
                r.price,
                r.qty
            )?;
        }
    }
    fs::write(&a.out, out)?;
    Ok(())
}

#[cfg(test)]
mod tests;
