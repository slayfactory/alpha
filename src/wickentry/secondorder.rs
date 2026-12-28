//! `book second-orders` (TK-1125 H-632, `kb/task/TK-1125/second-order.md`): one more order at the further extreme of a blow whose
//! first order is over. The first orders are the stored ones of a run; each is sent and filled again by the engine's own functions
//! (the gate: the stored lots exactly), the second one by the same functions from a later print. Writes run directories the stored
//! chain (`stop-news`, `walk`, the assembly's reader) prices as it prices the first lots. Computes no money of a row.
//! Owner: «где купить в конце палки так чтобы ебало себе не сломать если что» · «да если был новый импульс мы пока такое рассматриваем».

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use anyhow::{anyhow, ensure, Context, Result};
use chrono::NaiveDate;

use super::blow::{
    flight_fill, ref_print, short_of, BlowCfg, BlowCtx, BlowOrder, Drops, Gone, BLOW_RUNG,
};
use super::book::tsv;
use super::crossed;
use super::engine::{wave_end_on, Params, WaveTape};
use super::fillcap::{matching_usd, ms_has_match, FillView, LIFE_MS};
use super::macd::MacdCfg;
use super::riskexit::{self, Carried, RrLot, HOW_RR_END};
use super::run::{parse_extras, LAT};
use super::scan::Scan;
use super::tape::{CoinTape, DAY_MS};
use super::walk::HOW_STOP;
use crate::wickwalk::num::f64_from_i64;

/// Prints read before a blow: the exit's bars are warmed over 40 slow periods.
const BEFORE_MS: i64 = 1_300_000;
/// Prints read after a blow before the tape is taken further (a lot still open).
const AFTER_MS: i64 = 6 * 3_600_000;
/// The further extreme has to be printed this soon after the blow.
const WINDOW_MS: i64 = 60_000;
/// Version 4's order life: a lot filled later after its arrival is dropped.
const ORDER_LIFE_MS: i64 = 1_000;
/// The stop's limit waits this long before the market order.
const STOP_WAIT_MS: i64 = 100;
/// The share of the price under which a price step is fine (the coin list).
const FINE: f64 = 0.000_1;
/// The new impulse of row B.
const IMPULSE: f64 = 0.05;
/// Control (b): the further extreme needs only this much beyond the first.
const NEAR_X: f64 = 0.000_5;
const LOT: f64 = 500.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// beyond the first extreme by the first order's stop distance
    Stop,
    /// a new 5 % impulse after the first order is over
    Impulse,
    /// control (b): 0.05 % beyond
    Near,
}

#[derive(clap::Args)]
pub struct Args {
    /// the raw engine run of the first orders, one directory a grid (`cells.in`, `blow-orders.tsv`, `fills.tsv`, `rr-lots.tsv`)
    #[arg(long, num_args = 1.., required = true)]
    pub raw: Vec<PathBuf>,
    /// the same lots after the exit news (`sn/p*`), in the order of `--raw`
    #[arg(long, num_args = 1.., required = true)]
    pub news: Vec<PathBuf>,
    /// the first orders' cell in `--raw`
    #[arg(long)]
    pub raw_cell: u32,
    /// the same cell in `--news`
    #[arg(long)]
    pub news_cell: u32,
    /// `id:a|b|c`: the second orders of a row written as this cell
    #[arg(long = "row", num_args = 1..)]
    pub rows: Vec<String>,
    #[arg(long)]
    pub from: NaiveDate,
    #[arg(long)]
    pub to: NaiveDate,
    /// the crossed list: the first orders' own, the second orders' sends may be added under the same header
    #[arg(long)]
    pub crossed: PathBuf,
    /// `ctx-db`: the price step of a coin and day
    #[arg(long)]
    pub ticks: PathBuf,
    #[arg(long, default_value = super::tape::ROOT)]
    pub tape: PathBuf,
    #[arg(long, default_value_t = 4)]
    pub threads: usize,
    #[arg(long)]
    pub out: PathBuf,
    /// print the raw prints `coin:from_ms:to_ms` (ms, price, $, buyer was maker) and stop: the check of a lot by hand
    #[arg(long, num_args = 1..)]
    pub show: Vec<String>,
}

/// A stored first order.
#[derive(Clone, Debug)]
struct Stored {
    coin: String,
    job: String,
    sd: f64,
    t_blow: i64,
    t_order: i64,
    gone: String,
    price: f64,
    rejected: u32,
}

/// A lot as a run's tables hold it.
#[derive(Clone, Copy, Debug)]
struct Lot {
    t_in: i64,
    p_in: f64,
    t_out: i64,
    p_out: f64,
    how: u8,
    r_pct: f64,
    size: f64,
}

/// One lot built here: the order, its exit and size.
#[derive(Clone, Debug)]
struct Built {
    o: BlowOrder,
    t_in: i64,
    t_out: i64,
    p_out: f64,
    how: u8,
    net_bps: f64,
    mfe: f64,
    mae: f64,
    r: f64,
    size: f64,
    stop_gap: f64,
}

/// What the prints of one blow are read with.
struct Tape {
    t: Vec<i64>,
    p: Vec<f64>,
    v: Vec<f64>,
    bm: Vec<bool>,
}

struct Cfg {
    blow: BlowCfg,
    macd: MacdCfg,
}

fn cfg_of(run: &Path, cell: u32) -> Result<Cfg> {
    let (head, lines) = tsv::open(&run.join("cells.in"))?;
    let at = tsv::places(&head, ["cell", "base"])?;
    for line in lines {
        let line = line?;
        let [c, base] = tsv::fields(&line, &at)?;
        if tsv::parse::<u32>(c)? != cell {
            continue;
        }
        let (_, extras) = base.split_once(';').context("a key without extras")?;
        let ex = parse_extras(extras)?;
        ensure!(
            ex.blow.on() && ex.blow.bx == 4 && ex.macd.rr.on(),
            "cell {cell}: not version 4's order (bx=4, rx)"
        );
        return Ok(Cfg {
            blow: ex.blow,
            macd: ex.macd,
        });
    }
    Err(anyhow!("{}: no cell {cell}", run.display()))
}

fn stored_orders(run: &Path, cell: u32) -> Result<Vec<Stored>> {
    let (head, lines) = tsv::open(&run.join("blow-orders.tsv"))?;
    let at = tsv::places(
        &head,
        [
            "cell",
            "coin",
            "job",
            "sd",
            "t_blow_ms",
            "t_order_ms",
            "gone",
            "price",
            "rejected",
        ],
    )?;
    let mut out = Vec::new();
    for line in lines {
        let line = line?;
        let [c, coin, job, sd, t_blow, t_order, gone, price, rejected] = tsv::fields(&line, &at)?;
        if tsv::parse::<u32>(c)? != cell {
            continue;
        }
        out.push(Stored {
            coin: coin.to_owned(),
            job: job.to_owned(),
            sd: tsv::parse::<f64>(sd)?.signum(),
            t_blow: tsv::parse(t_blow)?,
            t_order: tsv::parse(t_order)?,
            gone: gone.to_owned(),
            price: price.parse().unwrap_or(f64::NAN),
            rejected: tsv::parse(rejected)?,
        });
    }
    Ok(out)
}

/// The lots of `cell` of a run by (coin, side, fill): `fills.tsv` beside `rr-lots.tsv`.
fn stored_lots(run: &Path, cell: u32) -> Result<HashMap<(String, i8, i64), Lot>> {
    let side = |s: &str| -> Result<i8> { Ok(tsv::parse::<i8>(s)?.signum()) };
    let mut sizes = HashMap::new();
    let (head, lines) = tsv::open(&run.join("rr-lots.tsv"))?;
    let at = tsv::places(
        &head,
        ["cell", "coin", "sd", "t_in_ms", "r_pct", "size_usd"],
    )?;
    for line in lines {
        let line = line?;
        let [c, coin, sd, t_in, r, size] = tsv::fields(&line, &at)?;
        if tsv::parse::<u32>(c)? == cell {
            sizes.insert(
                (coin.to_owned(), side(sd)?, tsv::parse::<i64>(t_in)?),
                (tsv::parse::<f64>(r)?, tsv::parse::<f64>(size)?),
            );
        }
    }
    let mut out = HashMap::new();
    let (head, lines) = tsv::open(&run.join("fills.tsv"))?;
    let at = tsv::places(
        &head,
        [
            "cell", "coin", "sd", "t_in_ms", "p_in", "t_out_ms", "p_out", "how",
        ],
    )?;
    for line in lines {
        let line = line?;
        let [c, coin, sd, t_in, p_in, t_out, p_out, how] = tsv::fields(&line, &at)?;
        if tsv::parse::<u32>(c)? != cell {
            continue;
        }
        let key = (coin.to_owned(), side(sd)?, tsv::parse::<i64>(t_in)?);
        let &(r_pct, size) = sizes
            .get(&key)
            .with_context(|| format!("{coin} at {t_in}: no rr-lots row"))?;
        out.insert(
            key.clone(),
            Lot {
                t_in: key.2,
                p_in: tsv::parse(p_in)?,
                t_out: tsv::parse(t_out)?,
                p_out: tsv::parse(p_out)?,
                how: tsv::parse(how)?,
                r_pct,
                size,
            },
        );
    }
    Ok(out)
}

/// (coin, day) -> price step.
fn steps(dir: &Path) -> Result<HashMap<(String, i64), f64>> {
    let mut out = HashMap::new();
    for month in std::fs::read_dir(dir).with_context(|| dir.display().to_string())? {
        let path = month?.path().join("ticks.tsv");
        if !path.exists() {
            continue;
        }
        for line in std::fs::read_to_string(&path)?.lines() {
            let mut f = line.split('\t');
            if let (Some(coin), Some(day), Some(step)) = (f.next(), f.next(), f.next()) {
                out.insert((coin.to_owned(), tsv::parse(day)?), tsv::parse(step)?);
            }
        }
    }
    Ok(out)
}

fn read_tape(tape: &mut CoinTape, from: i64, to: i64) -> Tape {
    let (s, v, bm) = tape.slice_usd_bm(from, to, from);
    Tape {
        p: s.pe8.iter().map(|&x| f64_from_i64(x) / 1e8).collect(),
        t: s.t,
        v,
        bm,
    }
}

/// The index of the print that made the blow at `t_blow` and of its reference print.
fn blow_print(x: &Tape, sd: f64, t_blow: i64, cfg: &BlowCfg) -> Option<(usize, usize)> {
    let mut j = 0usize;
    let from = x.t.partition_point(|&v| v < t_blow);
    for i in from..x.t.len() {
        if x.t.get(i) != Some(&t_blow) {
            break;
        }
        let Some(jr) = ref_print(&x.t, i, cfg.win_ms, &mut j) else {
            continue;
        };
        if !short_of(sd, *x.p.get(i)?, *x.p.get(jr)?, cfg.x) {
            return Some((i, jr));
        }
    }
    None
}

/// The engine's order of a blow at print `i`, reference print `j`, followed to its end.
fn order(x: &Tape, cfg: &Cfg, coin: &str, tick: f64, i: usize, j: usize, sd: f64) -> BlowOrder {
    let at = |k: usize| x.p.get(k).copied().unwrap_or(f64::NAN);
    let ti = x.t.get(i).copied().unwrap_or(0);
    let fv = FillView {
        v: &x.v,
        bm: &x.bm,
        cap: 1.0,
        lot_usd: LOT,
    };
    let listed = crossed::of(coin);
    let refused = |t: i64, sd: f64, price: f64| {
        listed
            .as_deref()
            .is_some_and(|l| crossed::has(l, t, sd, price))
    };
    let accept = |k: usize, sd: f64, price: f64| {
        x.t.get(k)
            .is_some_and(|&te| ms_has_match(&fv, &x.t, &x.p, te, sd > 0.0, true, price))
    };
    let bars = cfg.blow.wave_bars((cfg.macd.off_ms, cfg.macd.bar_ms));
    let tape = WaveTape {
        t: &x.t,
        p: &x.p,
        lat: LAT,
        tick,
    };
    let wave = |k: usize, sd: f64| {
        wave_end_on(&tape, &cfg.blow, (cfg.macd.off_ms, cfg.macd.bar_ms), k, sd)
    };
    let ctx = BlowCtx {
        marks: &[],
        crossed: &refused,
        armed: &|_| true,
        accept: &accept,
        wave: &wave,
        bars,
        slip: f64::from(cfg.macd.slip) * tick,
    };
    let o = BlowOrder {
        sd,
        rung: BLOW_RUNG,
        t_blow: ti,
        t_bounce: 0,
        t_break: 0,
        t_order: 0,
        t_gone: 0,
        why: Gone::NotSent,
        price: f64::NAN,
        ref_p: at(j),
        ext: at(i),
        max1s: f64::NAN,
        i_fill: usize::MAX,
        parent: usize::MAX,
        taker: false,
        rejected: 0,
        old_ext: false,
        i_blow: i,
        i_ref: j,
        blow_move: f64::NAN,
        way_move: f64::NAN,
        drops: Drops::default(),
        t_ref: x.t.get(j).copied().unwrap_or(0),
        t_end: 0,
    };
    flight_fill(&x.t, &x.p, tick, i, j, &cfg.blow, &ctx, None, &mut None, o)
}

/// The exit and the size of a filled order, by the engine's walk; `None` = not filled, or the prints granted it nothing.
fn lot(x: &Tape, cfg: &Cfg, tick: f64, o: &BlowOrder) -> Option<Built> {
    if o.why != Gone::Filled {
        return None;
    }
    let ie = o.i_fill;
    let (sd, entry) = (o.sd, o.price);
    let te = *x.t.get(ie)?;
    let r = cfg
        .macd
        .rr
        .risk_of(cfg.macd.stop.x, ((o.ext - o.ref_p) / o.ref_p).abs());
    let fv = FillView {
        v: &x.v,
        bm: &x.bm,
        cap: 1.0,
        lot_usd: LOT,
    };
    if !ms_has_match(&fv, &x.t, &x.p, te, sd > 0.0, true, entry) {
        return None;
    }
    let matched = matching_usd(&fv, &x.t, &x.p, te, LIFE_MS, sd > 0.0, true, entry);
    let size = cfg.macd.rr.lot_usd(r, 1.0).unwrap_or(LOT).min(matched);
    if size <= 0.0 {
        return None;
    }
    // the engine's average of a position of one lot, `w / (w / price)` (`Ledger::average`): it may differ from the price by one
    // float step, which decides a bar closing exactly at the entry
    let w = size / LOT;
    let stop = w / (w / entry) * (1.0 - sd * r);
    let sc = Scan {
        t: &x.t,
        p: &x.p,
        w0: 0,
        lat: LAT,
        tick,
        gy: &[],
        gc: &[],
        gx: &[],
        gs: &[],
        lbase: [&[], &[]],
        lunit: [&[], &[]],
        dfloor: 0.0,
        dmaxv: 0.0,
        ihs: 0.0,
        act: &[],
        nact: &[],
        send: &[],
        smin: &[],
        smax: &[],
        cands: None,
        fill: Some(fv),
        flow: None,
    };
    let prm = Params {
        share_min: 0.0,
        r10: &[],
        r60: &[],
        cap_n: 0,
        cap_mode: 0,
        reentry: false,
        lad: &[],
        macd: cfg.macd,
    };
    let rr = RrLot {
        r,
        carried: Carried::default(),
    };
    let (exit, shape) = riskexit::walk(&sc, &prm, None, &rr, ie, entry, sd, stop, te, None)?;
    Some(Built {
        o: *o,
        t_in: te,
        t_out: *x.t.get(exit.kx)?,
        p_out: exit.xp,
        how: exit.how,
        net_bps: exit.net,
        mfe: exit.mfe,
        mae: exit.mae,
        r,
        size,
        stop_gap: shape.stop_gap_ms,
    })
}

/// How the first order ended, as the robot knows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fate {
    Stopped(i64),
    Unfilled(i64),
    /// left by the colour or the take, or never sent: no second order
    None,
}

fn fate(s: &Stored, o: &BlowOrder, news: Option<&Lot>, fine: bool, flight: i64) -> Fate {
    if o.why == Gone::Filled {
        // the risk set's life: a fill this late is an order already taken back
        if fine && o.t_gone - o.t_order > ORDER_LIFE_MS {
            return Fate::Unfilled(o.t_order + ORDER_LIFE_MS + 2 * flight);
        }
        return match news {
            Some(l) if l.how == HOW_STOP => Fate::Stopped(l.t_out + STOP_WAIT_MS + 3 * flight),
            // the engine took no lot: the order is gone with the fill's print
            None => Fate::Unfilled(o.t_gone + flight),
            Some(_) => Fate::None,
        };
    }
    if s.gone == "not sent" && o.rejected == 0 {
        return Fate::None;
    }
    let mut gone = o.t_gone;
    if fine && o.t_order > 0 {
        gone = gone.min(o.t_order + ORDER_LIFE_MS + flight);
    }
    Fate::Unfilled(gone + flight)
}

/// The print from which the second order's bounce is waited for: the further extreme is printed and the first order is over.
fn further(x: &Tape, kind: Kind, first: &BlowOrder, j: usize, known: i64) -> Option<(usize, f64)> {
    let sd = first.sd;
    let dropped = first.drops.kept().next().copied();
    let (e1, sent) = dropped.map_or((first.ext, first.t_order), |d| (d.ext, d.arrive));
    let end = first.t_blow.saturating_add(WINDOW_MS);
    let s1 = (0.25 * ((first.ext - first.ref_p) / first.ref_p).abs()).clamp(0.003, 0.05);
    let beyond = |p: f64, share: f64| {
        if share > 0.0 {
            sd * (e1 - p) / e1 >= share - 1e-12
        } else {
            sd * (e1 - p) > e1 * 1e-9
        }
    };
    let before_known = x.t.partition_point(|&v| v < known);
    let after_send = x.t.partition_point(|&v| v < sent).max(j);
    let q = match kind {
        Kind::Stop | Kind::Near => {
            let share = if kind == Kind::Stop { s1 } else { NEAR_X };
            (after_send..x.t.len())
                .take_while(|&k| x.t.get(k).is_some_and(|&v| v <= end))
                .find(|&k| x.p.get(k).is_some_and(|&p| beyond(p, share)))?
        }
        Kind::Impulse => {
            let mut jj = 0usize;
            (before_known..x.t.len())
                .take_while(|&k| x.t.get(k).is_some_and(|&v| v <= end))
                .find(|&k| {
                    let Some(jr) = ref_print(&x.t, k, 1_000, &mut jj) else {
                        return false;
                    };
                    match (x.p.get(k), x.p.get(jr)) {
                        (Some(&p), Some(&r)) => !short_of(sd, p, r, IMPULSE) && beyond(p, 0.0),
                        _ => false,
                    }
                })?
        }
    };
    Some((q.max(before_known.saturating_sub(1)), e1))
}

struct Second {
    built: Built,
    fate: &'static str,
    e1: f64,
}

#[derive(Default)]
struct CoinOut {
    gate: Vec<String>,
    checked: [u32; 3],
    /// per row: the job and the lot
    lots: Vec<Vec<(String, String, Second)>>,
    /// per row: every second order, filled or not
    orders: Vec<Vec<(String, String, BlowOrder)>>,
}

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

/// What differs between the stored order and lot and the rebuilt ones.
fn differs(
    s: &Stored,
    o: &BlowOrder,
    built: Option<&Built>,
    stored: Option<&Lot>,
) -> Option<String> {
    let word = if o.why == Gone::Filled && built.is_none() {
        "refused"
    } else {
        o.why.word()
    };
    if s.gone != word || s.t_order != o.t_order || s.rejected != o.rejected {
        return Some(format!(
            "order: stored {} at {} rejected {}, built {word} at {} rejected {}",
            s.gone, s.t_order, s.rejected, o.t_order, o.rejected
        ));
    }
    if s.price.is_finite() && !close(s.price, o.price, s.price * 1e-9) {
        return Some(format!("price: stored {}, built {}", s.price, o.price));
    }
    match (built, stored) {
        (None, None) => None,
        (Some(b), Some(l)) => {
            let same = b.t_in == l.t_in
                && close(b.o.price, l.p_in, l.p_in * 1e-9)
                && b.t_out == l.t_out
                && close(b.p_out, l.p_out, l.p_out * 1e-9)
                && b.how == l.how
                && close(100.0 * b.r, l.r_pct, 6e-5)
                && close(b.size, l.size, 6e-3);
            (!same).then(|| {
                format!(
                    "lot: stored in {} {} out {} {} how {} r {} size {}, built in {} {} out {} {} how {} r {} size {}",
                    l.t_in, l.p_in, l.t_out, l.p_out, l.how, l.r_pct, l.size,
                    b.t_in, b.o.price, b.t_out, b.p_out, b.how, 100.0 * b.r, b.size
                )
            })
        }
        (a, b) => Some(format!(
            "lot: built {}, stored {}",
            a.is_some(),
            b.is_some()
        )),
    }
}

struct Grid<'a> {
    cfg: Cfg,
    rows: &'a [(u32, Kind)],
    first_day: i64,
    last_day: i64,
    steps: &'a HashMap<(String, i64), f64>,
    raw: HashMap<(String, i8, i64), Lot>,
    news: HashMap<(String, i8, i64), Lot>,
}

impl Grid<'_> {
    fn coin(&self, tape_root: &Path, coin: &str, list: &[&Stored]) -> CoinOut {
        let mut out = CoinOut {
            lots: self.rows.iter().map(|_| Vec::new()).collect(),
            orders: self.rows.iter().map(|_| Vec::new()).collect(),
            ..CoinOut::default()
        };
        let mut tape = CoinTape::with_last_day(tape_root, coin, self.last_day);
        let end = (self.last_day + 1) * DAY_MS;
        let flight = self.cfg.blow.flight_ms;
        for s in list {
            let day = s.t_blow.div_euclid(DAY_MS);
            let Some(&tick) = self
                .steps
                .get(&(coin.to_owned(), day))
                .or_else(|| self.steps.get(&(coin.to_owned(), day - 1)))
            else {
                out.gate
                    .push(format!("{coin}\t{}\tno price step", s.t_blow));
                continue;
            };
            let mut from = (s.t_blow - BEFORE_MS).max(self.first_day * DAY_MS);
            let mut to = (s.t_blow + AFTER_MS).min(end);
            let mut x = read_tape(&mut tape, from, to);
            let (first, built, i, j) = loop {
                let Some((i, j)) = blow_print(&x, s.sd, s.t_blow, &self.cfg.blow) else {
                    // a gap in the prints longer than the lead-in: the blow's reference stands before it
                    if from > self.first_day * DAY_MS {
                        from = (from - DAY_MS).max(self.first_day * DAY_MS);
                        x = read_tape(&mut tape, from, to);
                        continue;
                    }
                    break (None, None, 0, 0);
                };
                let o = order(&x, &self.cfg, coin, tick, i, j, s.sd);
                let built = lot(&x, &self.cfg, tick, &o);
                // a lot still open where the prints end: read on to the range's end
                if built.as_ref().is_some_and(|b| b.how == HOW_RR_END) && to < end {
                    to = end;
                    x = read_tape(&mut tape, from, to);
                    continue;
                }
                break (Some(o), built, i, j);
            };
            let Some(first) = first else {
                out.gate
                    .push(format!("{coin}\t{}\tno blow print", s.t_blow));
                continue;
            };
            let side = if s.sd > 0.0 { 1_i8 } else { -1 };
            let key = (coin.to_owned(), side, first.t_gone);
            let raw = (first.why == Gone::Filled)
                .then(|| self.raw.get(&key))
                .flatten();
            out.checked[0] += 1;
            out.checked[1] += u32::from(s.gone == "filled");
            if let Some(why) = differs(s, &first, built.as_ref(), raw) {
                out.gate.push(format!("{coin}\t{}\t{why}", s.t_blow));
                out.checked[2] += 1;
                continue;
            }
            let _ = i;
            // a lot the engine did not take has no exit to wait for
            let news = self.news.get(&key).filter(|_| built.is_some());
            let fine = tick / first.price < FINE;
            let (known, word) = match fate(s, &first, news, fine, flight) {
                Fate::Stopped(t) => (t, "stopped"),
                Fate::Unfilled(t) => (t, "unfilled"),
                Fate::None => continue,
            };
            for (at, &(_, kind)) in self.rows.iter().enumerate() {
                let Some((q, e1)) = further(&x, kind, &first, j, known) else {
                    continue;
                };
                let mut o = order(&x, &self.cfg, coin, tick, q, j, s.sd);
                // a send before the first order is over is not one the robot can make
                if o.t_order > 0 && o.t_order - flight < known {
                    continue;
                }
                o.t_blow = s.t_blow;
                if let Some(v) = out.orders.get_mut(at) {
                    v.push((s.job.clone(), coin.to_owned(), o));
                }
                if o.why != Gone::Filled || o.t_gone - o.t_order > ORDER_LIFE_MS {
                    continue;
                }
                let mut b = lot(&x, &self.cfg, tick, &o);
                if b.as_ref().is_some_and(|b| b.how == HOW_RR_END) && to < end {
                    let long = read_tape(&mut tape, from, end);
                    b = lot(&long, &self.cfg, tick, &o);
                }
                if let (Some(built), Some(v)) = (b, out.lots.get_mut(at)) {
                    v.push((
                        s.job.clone(),
                        coin.to_owned(),
                        Second {
                            built,
                            fate: word,
                            e1,
                        },
                    ));
                }
            }
        }
        out
    }
}

const ORDERS_HEAD: &str = "cell\tphase\tjob\tcoin\tsd\trung\tt_blow_ms\tt_bounce_ms\tt_order_ms\tt_gone_ms\tgone\tprice\tref_price\textreme\tblow_pct\tmax1s_pct\tlad_armed\tlad_centre\tlad_price\tlad_out\ttaker\trejected\told_ext\tdropped\n";
const FILLS_HEAD: &str = "cell\tphase\tjob\tep\tcoin\tpos\tlot\tsd\trung\tie\twin_d_ms\tt_in_ms\tp_in\tlevel\tcentre\tt_out_ms\tp_out\thow\tnet_bps\tnet_usd\tmfe_bps\tmae_bps\n";
const PARTS_HEAD: &str = "cell\tphase\tjob\tcoin\tpos\tlot\tsd\trung\tt_in_ms\tp_in\tt_out_ms\tp_out\thow\tnet_bps\tnet_usd\tsize_usd\n";
const RR_HEAD: &str = "cell\tphase\tjob\tcoin\tpos\tsd\trung\tt_in_ms\tt_out_ms\tend\tr_pct\tsize_usd\tnet_pct\tnet_r\tmfe_r\tmae_r\tnet_usd\n";
const SHAPE_HEAD: &str = "cell\tphase\tjob\tcoin\tpos\tlot\tsd\trung\tt_in_ms\tmx_stop_gap_ms\n";

fn order_row(out: &mut String, cell: u32, phase: &str, job: &str, coin: &str, o: &BlowOrder) {
    let mut dropped = o.drops.n.to_string();
    for d in o.drops.kept() {
        let how = if d.cancel { 'c' } else { 'r' };
        let _ = write!(
            dropped,
            ";{how},{},{},{},{},{}",
            d.sent, d.arrive, d.gone, d.price, d.ext
        );
    }
    let gone = o.why.word();
    let _ = writeln!(
        out,
        "{cell}\t{phase}\t{job}\t{coin}\t{}\t{BLOW_RUNG}\t{}\t{}\t{}\t{}\t{gone}\t{}\t{}\t{}\t{:.3}\t0\t0\t0\t0\tnone\t0\t{}\t0\t{dropped}",
        o.sd,
        o.t_blow,
        o.t_bounce,
        o.t_order,
        o.t_gone,
        o.price,
        o.ref_p,
        o.ext,
        100.0 * ((o.ext - o.ref_p) / o.ref_p).abs(),
        o.rejected
    );
}

fn write_grid(
    a: &Args,
    rows: &[(u32, Kind)],
    grid: usize,
    coins: &[CoinOut],
    cells: &str,
) -> Result<()> {
    let phase = a
        .raw
        .get(grid)
        .and_then(|p| p.file_name()?.to_str()?.strip_prefix('p'))
        .context("a run directory is named p<grid>")?
        .to_owned();
    let dir = a.out.join(format!("p{phase}"));
    std::fs::create_dir_all(&dir)?;
    let mut orders = ORDERS_HEAD.to_owned();
    let mut fills = FILLS_HEAD.to_owned();
    let mut rr = RR_HEAD.to_owned();
    let mut shape = SHAPE_HEAD.to_owned();
    let mut fates = String::from("cell\tphase\tcoin\tsd\tt_in_ms\tfate\tfirst_extreme\textreme\n");
    let (head, rest) = cells.split_once('\n').context("cells.tsv has no rows")?;
    let row = rest
        .lines()
        .find(|l| l.split('\t').next() == Some(&a.raw_cell.to_string()))
        .context("cells.tsv: no row of the raw cell")?;
    let tail = row.split_once('\t').context("cells.tsv: one column")?.1;
    let mut names = format!("{head}\n");
    for (at, &(cell, _)) in rows.iter().enumerate() {
        let _ = writeln!(names, "{cell}\t{tail}");
        for c in coins {
            for (job, coin, o) in c.orders.get(at).into_iter().flatten() {
                order_row(&mut orders, cell, &phase, job, coin, o);
            }
            for (n, (job, coin, s)) in c.lots.get(at).into_iter().flatten().enumerate() {
                let b = &s.built;
                let (sd, usd) = (b.o.sd, b.size * b.net_bps * 1e-4);
                // a lot is its own position: the later readers find its stop's gap by cell, job, coin, pos and lot
                let pos = n + 1;
                let _ = writeln!(
                    fills,
                    "{cell}\t{phase}\t{job}\t{n}\t{coin}\t{pos}\t1\t{sd}\t{BLOW_RUNG}\t0\t0\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{usd}\t{}\t{}",
                    b.t_in, b.o.price, b.o.price, b.o.price, b.t_out, b.p_out, b.how, b.net_bps, b.mfe, b.mae
                );
                let end = if b.how == HOW_STOP { "stop" } else { "signal" };
                let _ = writeln!(
                    rr,
                    "{cell}\t{phase}\t{job}\t{coin}\t{pos}\t{sd}\t{BLOW_RUNG}\t{}\t{}\t{end}\t{:.4}\t{:.2}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{usd:.4}",
                    b.t_in,
                    b.t_out,
                    100.0 * b.r,
                    b.size,
                    b.net_bps / 100.0,
                    b.net_bps * 1e-4 / b.r,
                    b.mfe * 1e-4 / b.r,
                    b.mae * 1e-4 / b.r
                );
                let gap = if b.stop_gap.is_finite() {
                    format!("{}", b.stop_gap)
                } else {
                    String::new()
                };
                let _ = writeln!(
                    shape,
                    "{cell}\t{phase}\t{job}\t{coin}\t{pos}\t1\t{sd}\t{BLOW_RUNG}\t{}\t{gap}",
                    b.t_in
                );
                let _ = writeln!(
                    fates,
                    "{cell}\t{phase}\t{coin}\t{sd}\t{}\t{}\t{}\t{}",
                    b.t_in, s.fate, s.e1, b.o.ext
                );
            }
        }
    }
    for (name, text) in [
        ("blow-orders.tsv", &orders),
        ("fills.tsv", &fills),
        ("fills-parts.tsv", &PARTS_HEAD.to_owned()),
        ("rr-lots.tsv", &rr),
        ("macd-shape.tsv", &shape),
        ("second.tsv", &fates),
        ("cells.tsv", &names),
    ] {
        std::fs::write(dir.join(name), text).with_context(|| name)?;
    }
    Ok(())
}

fn parse_rows(rows: &[String]) -> Result<Vec<(u32, Kind)>> {
    rows.iter()
        .map(|r| {
            let (id, kind) = r.split_once(':').context("--row id:a|b|c")?;
            let kind = match kind {
                "a" => Kind::Stop,
                "b" => Kind::Impulse,
                "c" => Kind::Near,
                other => return Err(anyhow!("--row {r}: no kind {other}")),
            };
            Ok((tsv::parse(id)?, kind))
        })
        .collect()
}

fn show(a: &Args) -> Result<()> {
    let day = |d: NaiveDate| d.signed_duration_since(NaiveDate::default()).num_days();
    for w in &a.show {
        let mut f = w.split(':');
        let (Some(coin), Some(from), Some(to)) = (f.next(), f.next(), f.next()) else {
            return Err(anyhow!("--show coin:from_ms:to_ms, got {w}"));
        };
        let (from, to) = (tsv::parse::<i64>(from)?, tsv::parse::<i64>(to)?);
        ensure!(
            from >= day(a.from) * DAY_MS && to <= (day(a.to) + 1) * DAY_MS,
            "{w}: outside the range"
        );
        let x = read_tape(
            &mut CoinTape::with_last_day(&a.tape, coin, day(a.to)),
            from,
            to,
        );
        println!("# {w}");
        for (((t, p), v), bm) in x.t.iter().zip(&x.p).zip(&x.v).zip(&x.bm) {
            println!("{t}\t{p}\t{v:.0}\t{}", u8::from(*bm));
        }
    }
    Ok(())
}

pub fn run(a: &Args) -> Result<()> {
    if !a.show.is_empty() {
        return show(a);
    }
    ensure!(a.raw.len() == a.news.len(), "--raw and --news: one a grid");
    let rows = parse_rows(&a.rows)?;
    let day = |d: NaiveDate| d.signed_duration_since(NaiveDate::default()).num_days();
    crossed::load(&a.crossed)?;
    let steps = steps(&a.ticks)?;
    std::fs::create_dir_all(&a.out)?;
    let mut gate = String::from("grid\tcoin\tt_blow_ms\twhat\n");
    let mut total = [0_u32; 3];
    let mut unread = 0_u32;
    for (at, (raw, news)) in a.raw.iter().zip(&a.news).enumerate() {
        let grid = Grid {
            cfg: cfg_of(raw, a.raw_cell)?,
            rows: &rows,
            first_day: day(a.from),
            last_day: day(a.to),
            steps: &steps,
            raw: stored_lots(raw, a.raw_cell)?,
            news: stored_lots(news, a.news_cell)?,
        };
        let stored = stored_orders(raw, a.raw_cell)?;
        ensure!(!stored.is_empty(), "{}: no order of cell", raw.display());
        let mut by: BTreeMap<&str, Vec<&Stored>> = BTreeMap::new();
        for s in &stored {
            by.entry(s.coin.as_str()).or_default().push(s);
        }
        for list in by.values_mut() {
            list.sort_by_key(|s| s.t_blow);
        }
        let coins: Vec<_> = by.into_iter().collect();
        let threads = a.threads.max(1);
        let mut parts: Vec<(usize, CoinOut)> = std::thread::scope(|scope| {
            let running: Vec<_> = (0..threads)
                .map(|w| {
                    let (grid, coins) = (&grid, &coins);
                    scope.spawn(move || {
                        coins
                            .iter()
                            .enumerate()
                            .skip(w)
                            .step_by(threads)
                            .map(|(i, (coin, list))| (i, grid.coin(&a.tape, coin, list)))
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            running
                .into_iter()
                .map(|j| j.join().map_err(|_| anyhow!("a tape reader failed")))
                .collect::<Result<Vec<_>>>()
        })?
        .into_iter()
        .flatten()
        .collect();
        parts.sort_by_key(|p| p.0);
        let coins: Vec<CoinOut> = parts.into_iter().map(|p| p.1).collect();
        for c in &coins {
            for (t, n) in total.iter_mut().zip(c.checked) {
                *t += n;
            }
            for line in &c.gate {
                let _ = writeln!(gate, "{at}\t{line}");
            }
            unread += u32::try_from(c.gate.len())?.saturating_sub(c.checked[2]);
        }
        if !rows.is_empty() {
            let cells = std::fs::read_to_string(raw.join("cells.tsv"))?;
            write_grid(a, &rows, at, &coins, &cells)?;
        }
    }
    std::fs::write(a.out.join("gate.tsv"), gate)?;
    println!(
        "gate\torders {}\tfilled {}\tdiffer {}\tunread {unread}",
        total[0], total[1], total[2]
    );
    Ok(())
}

#[cfg(test)]
mod tests;
