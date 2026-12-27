//! The stored lots of a book (`book flight --lots`) beside the orders that made them.

use std::collections::HashMap;
use std::path::Path;

use alpha::wickentry::book::{load_charged, tsv, Lot as Recheck, Pool};
use anyhow::{ensure, Context, Result};
use std::path::PathBuf;

pub const DAY_MS: i64 = 86_400_000;
pub const HOUR_MS: i64 = 3_600_000;
pub const DROPPED: &str = "LYNUSDT";
/// The share of the price under which a price step is fine (the live rule's own filter).
const FINE: f64 = 0.000_1;

/// (grid, coin, side, fill) -> the stop's distance, % of the entry price
pub type Stops = HashMap<(u32, String, i8, i64), f64>;
pub const FLIGHT_MS: i64 = 4;

#[derive(Clone, Debug)]
pub struct Lot {
    pub grid: u32,
    pub coin: String,
    pub sd: i8,
    pub t_in: i64,
    pub t_out: i64,
    /// when the entry order arrived (its send + the flight)
    pub t_arrive: i64,
    /// ms of the network, each way: the run's clock
    pub flight: i64,
    pub p_in: f64,
    /// the stored exit's price and way out
    pub p_out: f64,
    pub how: String,
    pub stop_px: f64,
    pub size: f64,
    /// the stored result, a share of the size, fees in
    pub net: f64,
    pub extreme: f64,
    pub step: f64,
    pub fine: bool,
    /// the $ between the extreme and the stop in the last book before the send; `None` = no book, or the stop past 10 %
    pub behind: Option<f64>,
    pub book: bool,
    /// prints that may fill the take: (ms, coins), in time, up to the exit's fill
    pub quals: Vec<(i64, f64)>,
    pub lim: f64,
    /// the prints of the position's life where the price changes: (ms, price)
    pub path: Vec<(i64, f64)>,
    pub mfe_r: f64,
    pub mae_r: f64,
}

impl Lot {
    pub fn sign(&self) -> f64 {
        f64::from(self.sd)
    }
    pub fn send(&self) -> i64 {
        self.t_arrive - self.flight
    }
    /// The stop's distance, a share of the entry price.
    pub fn stop_share(&self) -> f64 {
        (self.stop_px / self.p_in - 1.0).abs()
    }
}

pub type Steps = HashMap<(String, i64), f64>;

pub fn steps(files: &[std::path::PathBuf]) -> Result<Steps> {
    let mut out = Steps::new();
    for p in files {
        let text = std::fs::read_to_string(p).with_context(|| format!("read {}", p.display()))?;
        for line in text.lines() {
            let mut f = line.split('\t');
            let (Some(c), Some(d), Some(s)) = (f.next(), f.next(), f.next()) else {
                anyhow::bail!("{}: not `coin day step`: {line}", p.display());
            };
            out.insert((c.to_string(), tsv::parse(d)?), tsv::parse(s)?);
        }
    }
    Ok(out)
}

fn side(s: &str) -> Result<i8> {
    Ok(tsv::parse::<i8>(s)?.signum())
}

/// (grid, coin, side, arrival) -> (blow's time, extreme)
pub(crate) type Orders = HashMap<(u32, String, i8, i64), (i64, f64)>;

pub(crate) fn orders(dir: &Path) -> Result<Orders> {
    let mut out = Orders::new();
    for k in 0..4 {
        let path = dir.join(format!("runs/p{k}/blow-orders.tsv"));
        let (head, lines) = tsv::open(&path)?;
        let at = tsv::places(
            &head,
            [
                "phase",
                "coin",
                "sd",
                "t_order_ms",
                "t_blow_ms",
                "extreme",
                "gone",
            ],
        )?;
        for line in lines {
            let line = line?;
            let [grid, coin, sd, t_order, t_blow, extreme, gone] = tsv::fields(&line, &at)?;
            if gone != "filled" {
                continue;
            }
            let key = (
                tsv::parse(grid)?,
                coin.to_string(),
                side(sd)?,
                tsv::parse(t_order)?,
            );
            out.insert(key, (tsv::parse(t_blow)?, tsv::parse(extreme)?));
        }
    }
    Ok(out)
}

/// The lots of a book: `dir/lots.tsv` beside `dir/runs/`, those filled on the days `first ..= last` (days since 1970, UTC).
pub fn read(dir: &Path, steps: &Steps, first: i64, last: i64, flight: i64) -> Result<Vec<Lot>> {
    let orders = orders(dir)?;
    let path = dir.join("lots.tsv");
    let (head, lines) = tsv::open(&path)?;
    let at = tsv::places(
        &head,
        [
            "phase",
            "coin",
            "sd",
            "t_in_ms",
            "t_out_ms",
            "t_arrive_ms",
            "p_in",
            "stop_px",
            "size_usd",
            "net_real",
            "p_out",
            "how",
        ],
    )?;
    let mut out = Vec::new();
    for line in lines {
        let line = line?;
        let [grid, coin, sd, t_in, t_out, t_arrive, p_in, stop, size, net, p_out, how] =
            tsv::fields(&line, &at)?;
        let t_in: i64 = tsv::parse(t_in)?;
        let day = t_in.div_euclid(DAY_MS);
        if coin == DROPPED || day < first || day > last {
            continue;
        }
        let (grid, sd): (u32, i8) = (tsv::parse(grid)?, side(sd)?);
        let t_arrive: i64 = tsv::parse(t_arrive)?;
        let (t_blow, extreme) = *orders
            .get(&(grid, coin.to_string(), sd, t_arrive))
            .with_context(|| format!("{coin} {t_in}: a lot without its order"))?;
        let p_in: f64 = tsv::parse(p_in)?;
        let blow_day = t_blow.div_euclid(DAY_MS);
        let before = steps.get(&(coin.to_string(), blow_day - 1));
        let step = *before
            .or_else(|| steps.get(&(coin.to_string(), blow_day)))
            .with_context(|| format!("{coin} day {blow_day}: no price step"))?;
        let stop_px: f64 = tsv::parse(stop)?;
        ensure!(stop_px.is_finite(), "{coin} {t_in}: a lot without a stop");
        out.push(Lot {
            grid,
            coin: coin.to_string(),
            sd,
            t_in,
            t_out: tsv::parse(t_out)?,
            t_arrive,
            flight,
            p_in,
            p_out: tsv::parse(p_out)?,
            how: how.to_string(),
            stop_px,
            size: tsv::parse(size)?,
            net: tsv::parse(net)?,
            extreme,
            step,
            fine: step / p_in < FINE,
            behind: None,
            book: false,
            quals: Vec::new(),
            lim: f64::NAN,
            path: Vec::new(),
            mfe_r: 0.0,
            mae_r: 0.0,
        });
    }
    ensure!(!out.is_empty(), "{}: no lot on the days", path.display());
    Ok(out)
}

/// The stops of a cell's lots, `rr-lots.tsv` of its runs.
pub fn stops(runs: &[PathBuf], cell: u32) -> Result<Stops> {
    let mut out = Stops::new();
    for run in runs {
        let (head, lines) = tsv::open(&run.join("rr-lots.tsv"))?;
        let at = tsv::places(&head, ["cell", "phase", "coin", "sd", "t_in_ms", "r_pct"])?;
        for line in lines {
            let line = line?;
            let [c, phase, coin, sd, t_in, r] = tsv::fields(&line, &at)?;
            if tsv::parse::<u32>(c)? == cell {
                let key = (
                    tsv::parse(phase)?,
                    coin.to_string(),
                    side(sd)?,
                    tsv::parse(t_in)?,
                );
                out.insert(key, tsv::parse(r)?);
            }
        }
    }
    Ok(out)
}

/// A lot of the new-days readers (`book recheck`'s: the walked price, the charge of an exit without a book) as a lot of this one.
pub fn from_recheck(l: &Recheck, stops: &Stops, step: f64, fine: bool) -> Result<Lot> {
    let r = *stops
        .get(&(l.phase, l.coin.clone(), l.sd, l.t_in))
        .with_context(|| format!("no stop for {} at {}", l.coin, l.t_in))?;
    Ok(Lot {
        grid: l.phase,
        coin: l.coin.clone(),
        sd: l.sd,
        t_in: l.t_in,
        t_out: l.t_out,
        t_arrive: l.t_order,
        flight: FLIGHT_MS,
        p_in: l.p_in,
        p_out: f64::NAN,
        how: String::new(),
        stop_px: l.p_in * (1.0 - f64::from(l.sd) * r / 100.0),
        size: l.size,
        net: l.own_bps * 1e-4,
        extreme: l.extreme,
        step,
        fine,
        behind: None,
        book: false,
        quals: Vec::new(),
        lim: f64::NAN,
        path: Vec::new(),
        mfe_r: 0.0,
        mae_r: 0.0,
    })
}

/// The lots of a cell straight from its runs and their walk, as the new-days readers price them: those filled on the days
/// `first ..= last`. The price step of a lot: the day before's, the day's own where there is none.
pub fn from_runs(
    runs: &[PathBuf],
    walk: &Path,
    days: &Path,
    cell: u32,
    steps: &Steps,
    (first, last): (i64, i64),
    pool: Option<&Pool>,
) -> Result<Vec<Lot>> {
    let all = load_charged(runs, walk, days, pool)?;
    let stops = stops(runs, cell)?;
    let mut out = Vec::new();
    for l in all.iter().filter(|l| l.cell == cell) {
        let day = l.t_in.div_euclid(DAY_MS);
        if l.coin == DROPPED || day < first || day > last {
            continue;
        }
        let blow_day = l.t_blow.div_euclid(DAY_MS);
        let step = *steps
            .get(&(l.coin.clone(), blow_day - 1))
            .or_else(|| steps.get(&(l.coin.clone(), blow_day)))
            .with_context(|| format!("{} day {blow_day}: no price step", l.coin))?;
        out.push(from_recheck(l, &stops, step, step / l.p_in < FINE)?);
    }
    ensure!(!out.is_empty(), "cell {cell}: no lot on the days");
    Ok(out)
}
