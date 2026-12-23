//! `other events`: every sent order and every lot of cell 1504, four grids, from the stored base (`thin-window/`), and the gate on the stored money.
//! Money goes to its own file (`money.tsv`); the mark stage and the blind counts never open it.

use super::deposit::{planned_usd, taken, Sent};
use super::table::{get, text, write, Table};
use anyhow::{ensure, Context, Result};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

pub const GRIDS: [u32; 4] = [0, 250, 500, 750];
const CELL: u32 = 1504;
const DAY_MS: i64 = 86_400_000;
const FINE: f64 = 0.000_1;
/// The robot's order reaches Binance this long after the send.
const DELAY_MS: i64 = 4;
const DROPPED: &str = "LYNUSDT";

#[derive(clap::Args, Debug)]
pub struct Args {
    /// `thin-window/`: `run-db/`, `flight-run-db/`, `ctx-db/`
    #[arg(long)]
    pub base: PathBuf,
    #[arg(long)]
    pub out: PathBuf,
}

type Ticks = HashMap<(String, i64), f64>;

fn ticks(base: &Path) -> Result<Ticks> {
    let mut out = HashMap::new();
    for month in ["2026-10", "2026-11", "2026-12"] {
        let path = base.join("ctx-db").join(month).join("ticks.tsv");
        let text =
            std::fs::read_to_string(&path).with_context(|| format!("read {}", path.display()))?;
        for line in text.lines() {
            let mut f = line.split('\t');
            let (Some(sym), Some(day), Some(step)) = (f.next(), f.next(), f.next()) else {
                continue;
            };
            out.insert((sym.to_string(), day.parse()?), step.parse()?);
        }
    }
    Ok(out)
}

struct Order {
    grid: u32,
    job: String,
    coin: String,
    sd: i8,
    t_blow: i64,
    t_order: i64,
    t_gone: i64,
    gone: String,
    price: f64,
    ref_price: f64,
    extreme: f64,
    blow_pct: f64,
}

struct Lot {
    grid: u32,
    order: usize,
    t_in: i64,
    t_out: i64,
    p_in: f64,
    fine: bool,
    size: f64,
    usd: f64,
    resting: bool,
    mfe: f64,
    mae: f64,
    r_pct: f64,
}

fn orders_of(path: &Path, grid: u32, out: &mut Vec<Order>) -> Result<()> {
    let t = Table::read(path)?;
    let at = t.places([
        "cell",
        "phase",
        "job",
        "coin",
        "sd",
        "t_blow_ms",
        "t_order_ms",
        "t_gone_ms",
        "gone",
        "price",
        "ref_price",
        "extreme",
        "blow_pct",
    ])?;
    let [cell, phase, job, coin, sd, t_blow, t_order, t_gone, gone, price, ref_price, extreme, blow_pct] =
        at;
    for r in &t.rows {
        if get::<u32>(r, cell)? != CELL || text(r, coin)? == DROPPED || text(r, gone)? == "not sent"
        {
            continue;
        }
        ensure!(
            get::<u32>(r, phase)? == grid,
            "another phase in {}",
            path.display()
        );
        out.push(Order {
            grid,
            job: text(r, job)?.into(),
            coin: text(r, coin)?.into(),
            sd: get(r, sd)?,
            t_blow: get(r, t_blow)?,
            t_order: get(r, t_order)?,
            t_gone: get(r, t_gone)?,
            gone: text(r, gone)?.into(),
            price: get(r, price)?,
            ref_price: get(r, ref_price)?,
            extreme: get(r, extreme)?,
            blow_pct: get(r, blow_pct)?,
        });
    }
    Ok(())
}

/// (grid, job, coin, pos, lot, sd, t_in) of one lot
type LotKey = (u32, String, String, String, String, i8, i64);

/// size, $ at our own side's price, taken by the stored resting deposit
fn stored_money(path: &Path) -> Result<HashMap<LotKey, (f64, f64, bool)>> {
    let t = Table::read(path)?;
    let [phase, job, coin, pos, lot, sd, t_in, size, usd, resting] = t.places([
        "phase", "job", "coin", "pos", "lot", "sd", "t_in_ms", "size", "usd", "resting",
    ])?;
    let mut out = HashMap::new();
    for r in &t.rows {
        let key = (
            get(r, phase)?,
            text(r, job)?.into(),
            text(r, coin)?.into(),
            text(r, pos)?.into(),
            text(r, lot)?.into(),
            get(r, sd)?,
            get(r, t_in)?,
        );
        out.insert(key, (get(r, size)?, get(r, usd)?, text(r, resting)? == "1"));
    }
    Ok(out)
}

fn lots_of(
    dir: &Path,
    grid: u32,
    orders: &[Order],
    money: &HashMap<LotKey, (f64, f64, bool)>,
    steps: &Ticks,
    out: &mut Vec<Lot>,
) -> Result<()> {
    let by_order: HashMap<(&str, &str, i8, i64), usize> = orders
        .iter()
        .enumerate()
        .filter(|(_, o)| o.grid == grid && o.gone == "filled")
        .map(|(i, o)| ((o.job.as_str(), o.coin.as_str(), o.sd, o.t_gone), i))
        .collect();
    let rr = Table::read(&dir.join("rr-lots.tsv"))?;
    let [rc, rj, rk, rp, rsd, rt, rr_pct] =
        rr.places(["cell", "job", "coin", "pos", "sd", "t_in_ms", "r_pct"])?;
    let mut stops = HashMap::new();
    for r in &rr.rows {
        if get::<u32>(r, rc)? == CELL {
            stops.insert(
                (
                    text(r, rj)?.to_string(),
                    text(r, rk)?.to_string(),
                    text(r, rp)?.to_string(),
                    get::<i8>(r, rsd)?,
                    get::<i64>(r, rt)?,
                ),
                get::<f64>(r, rr_pct)?,
            );
        }
    }
    let t = Table::read(&dir.join("fills.tsv"))?;
    let [cell, job, coin, pos, lot, sd, t_in, t_out, p_in, mfe, mae] = t.places([
        "cell", "job", "coin", "pos", "lot", "sd", "t_in_ms", "t_out_ms", "p_in", "mfe_bps",
        "mae_bps",
    ])?;
    for r in &t.rows {
        if get::<u32>(r, cell)? != CELL || text(r, coin)? == DROPPED {
            continue;
        }
        let (j, c) = (text(r, job)?, text(r, coin)?);
        let (side, at): (i8, i64) = (get(r, sd)?, get(r, t_in)?);
        let order = *by_order
            .get(&(j, c, side, at))
            .with_context(|| format!("grid {grid}: a lot of {c} at {at} without its order"))?;
        let key = (
            grid,
            j.to_string(),
            c.to_string(),
            text(r, pos)?.to_string(),
            text(r, lot)?.to_string(),
            side,
            at,
        );
        let &(size, usd, resting) = money
            .get(&key)
            .with_context(|| format!("grid {grid}: a lot of {c} at {at} without its money"))?;
        let price: f64 = get(r, p_in)?;
        let t_blow = orders.get(order).map_or(at, |o| o.t_blow);
        let fine = steps
            .get(&(c.to_string(), t_blow.div_euclid(DAY_MS)))
            .is_some_and(|s| s / price < FINE);
        let r_pct = *stops
            .get(&(
                j.to_string(),
                c.to_string(),
                text(r, pos)?.to_string(),
                side,
                at,
            ))
            .with_context(|| format!("grid {grid}: a lot of {c} at {at} without its stop"))?;
        out.push(Lot {
            grid,
            order,
            t_in: at,
            t_out: get(r, t_out)?,
            p_in: price,
            fine,
            size,
            usd,
            resting,
            mfe: get::<f64>(r, mfe)? / 100.0,
            mae: get::<f64>(r, mae)? / 100.0,
            r_pct,
        });
    }
    Ok(())
}

/// The $ of the four grids' deposits / 4 and the lots each takes; `fine` = the fine step's own deposit.
fn deposit_of(orders: &[Order], lots: &[Lot], fine_of: &[bool], fine: bool) -> (f64, Vec<bool>) {
    let mut of: Vec<Vec<usize>> = vec![Vec::new(); orders.len()];
    for (i, l) in lots.iter().enumerate() {
        if let Some(v) = of.get_mut(l.order) {
            v.push(i);
        }
    }
    let mut took = vec![false; lots.len()];
    let mut usd = 0.0;
    for grid in GRIDS {
        let sent: Vec<Sent> = orders
            .iter()
            .enumerate()
            .filter(|(i, o)| o.grid == grid && (!fine || fine_of.get(*i).copied().unwrap_or(false)))
            .map(|(i, o)| {
                let mine: Vec<(usize, i64, f64)> = of
                    .get(i)
                    .into_iter()
                    .flatten()
                    .filter_map(|&k| lots.get(k).map(|l| (k, l.t_out, l.size)))
                    .collect();
                Sent {
                    at: o.t_order,
                    gone: o.t_gone,
                    usd: if mine.is_empty() {
                        planned_usd(o.blow_pct)
                    } else {
                        mine.iter().map(|m| m.2).sum()
                    },
                    lots: mine,
                }
            })
            .collect();
        for k in taken(&sent, DELAY_MS) {
            if let (Some(t), Some(l)) = (took.get_mut(k), lots.get(k)) {
                *t = true;
                usd += l.usd;
            }
        }
    }
    (usd / 4.0, took)
}

pub fn run(a: &Args) -> Result<()> {
    std::fs::create_dir_all(&a.out)?;
    let steps = ticks(&a.base)?;
    let mut orders = Vec::new();
    for g in GRIDS {
        orders_of(
            &a.base.join(format!("run-db/p{g}/blow-orders.tsv")),
            g,
            &mut orders,
        )?;
    }
    let money = stored_money(&a.base.join("flight-run-db/all-deposit-lots.tsv"))?;
    let mut lots = Vec::new();
    for g in GRIDS {
        lots_of(
            &a.base.join(format!("run-db/p{g}")),
            g,
            &orders,
            &money,
            &steps,
            &mut lots,
        )?;
    }
    ensure!(
        lots.len() == money.len(),
        "{} lots of the fills against {} of the stored money",
        lots.len(),
        money.len()
    );
    // the step class of an order: its lot's price where it has one (the stored reader's rule)
    let mut price: Vec<f64> = orders.iter().map(|o| o.price).collect();
    let mut fine_of: Vec<bool> = vec![false; orders.len()];
    for l in lots.iter().rev() {
        if let Some(f) = fine_of.get_mut(l.order) {
            *f = l.fine;
        }
        if let Some(p) = price.get_mut(l.order) {
            *p = f64::NAN;
        }
    }
    for ((o, p), f) in orders.iter().zip(&price).zip(&mut fine_of) {
        if p.is_finite() {
            *f = steps
                .get(&(o.coin.clone(), o.t_blow.div_euclid(DAY_MS)))
                .is_some_and(|s| s / p < FINE);
        }
    }
    let (all, took) = deposit_of(&orders, &lots, &fine_of, false);
    let (fine, took_fine) = deposit_of(&orders, &lots, &fine_of, true);
    let differ = lots
        .iter()
        .zip(&took)
        .filter(|(l, t)| l.resting != **t)
        .count();
    let fine_lots = lots.iter().filter(|l| l.fine).count();
    println!(
        "lots {} ({:.2} a grid), fine {} ({:.2} a grid); orders sent {} ({:.2} a grid), fine {:.2} a grid",
        lots.len(),
        lots.len() as f64 / 4.0,
        fine_lots,
        fine_lots as f64 / 4.0,
        orders.len(),
        orders.len() as f64 / 4.0,
        fine_of.iter().filter(|f| **f).count() as f64 / 4.0
    );
    println!(
        "deposit $: every contract {all:.2} (stored 1334), fine step {fine:.2} (stored 1000.70); trades {:.2} / {:.2} a grid; lots taken otherwise than stored {differ}",
        took.iter().filter(|t| **t).count() as f64 / 4.0,
        took_fine.iter().filter(|t| **t).count() as f64 / 4.0
    );
    emit(&a.out, &orders, &lots, &fine_of)
}

fn emit(out: &Path, orders: &[Order], lots: &[Lot], fine_of: &[bool]) -> Result<()> {
    let mut ends: Vec<i64> = orders.iter().map(|o| o.t_gone).collect();
    for l in lots {
        if let Some(e) = ends.get_mut(l.order) {
            *e = (*e).max(l.t_out);
        }
    }
    type Key<'a> = (&'a str, i8, i64, i64, u64, u64);
    let mut id: BTreeMap<Key<'_>, (usize, i64)> = BTreeMap::new();
    let mut of_order = Vec::with_capacity(orders.len());
    for (o, &end) in orders.iter().zip(&ends) {
        let key: Key<'_> = (
            &o.coin,
            o.sd,
            o.t_blow,
            o.t_order - DELAY_MS,
            o.ref_price.to_bits(),
            o.extreme.to_bits(),
        );
        let n = id.len();
        let slot = id.entry(key).or_insert((n, end));
        slot.1 = slot.1.max(end);
        of_order.push(slot.0);
    }
    let mut events: Vec<(usize, String)> = id
        .iter()
        .map(|(&(coin, sd, t_blow, t_send, r, x), &(n, end))| {
            (
                n,
                format!(
                    "{n}\t{coin}\t{sd}\t{t_blow}\t{t_send}\t{}\t{}\t{end}",
                    f64::from_bits(r),
                    f64::from_bits(x)
                ),
            )
        })
        .collect();
    events.sort_by_key(|e| e.0);
    write(
        &out.join("events.tsv"),
        "event\tcoin\tsd\tt_blow_ms\tt_send_ms\tref_price\textreme\tend_ms",
        &events.into_iter().map(|e| e.1).collect::<Vec<_>>(),
    )?;
    let lines: Vec<String> = orders
        .iter()
        .zip(&of_order)
        .zip(fine_of)
        .enumerate()
        .map(|(i, ((o, e), f))| {
            format!(
                "{i}\t{e}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                o.grid,
                o.coin,
                o.sd,
                o.t_order,
                o.t_gone,
                o.gone,
                u8::from(*f),
                o.blow_pct
            )
        })
        .collect();
    write(
        &out.join("orders.tsv"),
        "order\tevent\tgrid\tcoin\tsd\tt_order_ms\tt_gone_ms\tgone\tfine\tblow_pct",
        &lines,
    )?;
    let lines: Vec<String> = lots
        .iter()
        .enumerate()
        .map(|(i, l)| {
            format!(
                "{i}\t{}\t{}\t{}\t{}\t{}\t{}",
                l.order,
                l.grid,
                l.t_in,
                l.t_out,
                u8::from(l.fine),
                l.p_in
            )
        })
        .collect();
    write(
        &out.join("lots.tsv"),
        "lot\torder\tgrid\tt_in_ms\tt_out_ms\tfine\tp_in",
        &lines,
    )?;
    let lines: Vec<String> = lots
        .iter()
        .enumerate()
        .map(|(i, l)| {
            format!(
                "{i}\t{}\t{}\t{}\t{}\t{}",
                l.size, l.usd, l.mfe, l.mae, l.r_pct
            )
        })
        .collect();
    write(
        &out.join("money.tsv"),
        "lot\tsize\tusd\tmfe_pct\tmae_pct\tr_pct",
        &lines,
    )?;
    println!("events {}", id.len());
    Ok(())
}
