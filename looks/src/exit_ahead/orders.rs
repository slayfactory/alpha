//! Every entry order of the live cell that was sent, filled or not (`blow-orders.tsv` of the four grids), with its lot.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::Path;

use alpha::wickentry::book::tsv;
use anyhow::{ensure, Context, Result};

use super::Args;

pub const DAY_MS: i64 = 86_400_000;
pub const GRIDS: [u32; 4] = [0, 250, 500, 750];
/// The share of the price under which a price step is fine (the live rule's own filter).
const FINE: f64 = 0.000_1;
/// $ of risk of one order, the deposit, the fees of a stopped order (maker in, taker out).
const RISK: f64 = 5.0;
pub const DEPOSIT: f64 = 500.0;
pub const MAKER: f64 = 1.4e-4;
pub const TAKER: f64 = 3.5e-4;

#[derive(Clone, Debug)]
pub struct Order {
    pub grid: u32,
    pub month: String,
    pub coin: String,
    pub sd: f64,
    pub t_send: i64,
    pub t_gone: i64,
    pub price: f64,
    pub step: f64,
    pub max1s: f64,
    pub fine: bool,
    pub filled: bool,
    /// the lot's $ (never filled: the planned size)
    pub usd: f64,
    /// the stop's distance, a share of the price
    pub stop: f64,
    /// the lot's result on the live rule, a share of its $
    pub net: f64,
    pub live: f64,
    pub t_out: i64,
}

fn planned_stop(blow_pct: f64) -> f64 {
    (blow_pct / 4.0).min(5.0) / 100.0
}

fn planned_usd(blow_pct: f64) -> f64 {
    (RISK / (planned_stop(blow_pct) + MAKER + TAKER)).min(DEPOSIT)
}

type Steps = HashMap<(String, i64), f64>;

fn steps(a: &Args) -> Result<Steps> {
    let mut out = Steps::new();
    for p in &a.ticks {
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

#[derive(Clone, Copy)]
struct LotRow {
    usd: f64,
    net: f64,
    live: f64,
    t_out: i64,
    stop: f64,
}

/// (grid, coin, sd, t_in)
type Key = (u32, String, i8, i64);

fn side(s: &str) -> Result<i8> {
    Ok(tsv::parse::<i8>(s)?.signum())
}

fn lots(path: &Path) -> Result<HashMap<Key, LotRow>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(
        &head,
        [
            "phase", "coin", "sd", "t_in_ms", "t_out_ms", "p_in", "size_usd", "net_real",
            "usd_real", "stop_px",
        ],
    )?;
    let mut out = HashMap::new();
    for line in lines {
        let line = line?;
        let [grid, coin, sd, t_in, t_out, p_in, usd, net, live, stop] = tsv::fields(&line, &at)?;
        let (p_in, stop): (f64, f64) = (tsv::parse(p_in)?, tsv::parse(stop)?);
        let key = (tsv::parse(grid)?, coin.into(), side(sd)?, tsv::parse(t_in)?);
        let row = LotRow {
            usd: tsv::parse(usd)?,
            net: tsv::parse(net)?,
            live: tsv::parse(live)?,
            t_out: tsv::parse(t_out)?,
            stop: (stop / p_in - 1.0).abs(),
        };
        ensure!(out.insert(key, row).is_none(), "two lots at one fill");
    }
    Ok(out)
}

type Model = HashMap<(String, i8, i64), (i64, f64)>;

/// (coin, sd, t_in) -> (t_out, net) of the engine's own exit: the lots of the coarse steps have no walked exit.
fn model(path: &Path) -> Result<Model> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(&head, ["coin", "sd", "t_in_ms", "t_out_ms", "net_bps"])?;
    let mut out = HashMap::new();
    for line in lines {
        let line = line?;
        let [coin, sd, t_in, t_out, net] = tsv::fields(&line, &at)?;
        let net: f64 = tsv::parse(net)?;
        out.insert(
            (coin.to_string(), side(sd)?, tsv::parse(t_in)?),
            (tsv::parse(t_out)?, net * 1e-4),
        );
    }
    Ok(out)
}

const HEAD: &str = "grid\tmonth\tcoin\tsd\tt_send\tt_gone\tprice\tstep\tmax1s\tfine\tfilled\tusd\tstop\tnet\tlive\tt_out";

pub fn make(a: &Args) -> Result<String> {
    let steps = steps(a)?;
    let lots = lots(&a.lots)?;
    let mut text = format!("{HEAD}\n");
    let (mut used, mut refused) = (0usize, 0usize);
    // grid -> [all rows, not sent, sent fine filled, sent fine unfilled, sent coarse filled, sent coarse unfilled]
    let mut count: BTreeMap<u32, [usize; 6]> = BTreeMap::new();
    for grid in GRIDS {
        let dir = a.runs.join(format!("p{grid}"));
        let model = model(&dir.join("fills.tsv"))?;
        let (head, lines) = tsv::open(&dir.join("blow-orders.tsv"))?;
        let at = tsv::places(
            &head,
            [
                "job",
                "coin",
                "sd",
                "t_blow_ms",
                "t_bounce_ms",
                "t_gone_ms",
                "gone",
                "price",
                "blow_pct",
                "max1s_pct",
            ],
        )?;
        for line in lines {
            let line = line?;
            let [month, coin, sd, t_blow, t_send, t_gone, gone, price, blow, max1s] =
                tsv::fields(&line, &at)?;
            let c = count.entry(grid).or_default();
            if let Some(x) = c.get_mut(0) {
                *x += 1;
            }
            if gone == "not sent" {
                if let Some(x) = c.get_mut(1) {
                    *x += 1;
                }
                continue;
            }
            let (sd, price): (i8, f64) = (side(sd)?, tsv::parse(price)?);
            let (t_blow, t_gone): (i64, i64) = (tsv::parse(t_blow)?, tsv::parse(t_gone)?);
            let (blow, max1s): (f64, f64) = (tsv::parse(blow)?, tsv::parse(max1s)?);
            let day = t_blow.div_euclid(DAY_MS);
            let step = steps
                .get(&(coin.to_string(), day - 1))
                .or_else(|| steps.get(&(coin.to_string(), day)))
                .copied()
                .with_context(|| format!("{coin} day {day}: no price step"))?;
            let fine = step / price < FINE;
            let filled = gone == "filled";
            let mut row = LotRow {
                usd: planned_usd(blow),
                net: 0.0,
                live: 0.0,
                t_out: t_gone,
                stop: planned_stop(blow),
            };
            if filled && fine {
                // the live rule's own 500 $ deposit: a fill on top of open lots is not taken, in live and in every row
                let Some(lot) = lots.get(&(grid, coin.to_string(), sd, t_gone)) else {
                    let open: f64 = lots
                        .iter()
                        .filter(|(k, l)| k.0 == grid && k.3 <= t_gone && t_gone < l.t_out)
                        .map(|(_, l)| l.usd)
                        .sum();
                    ensure!(
                        open + row.usd > DEPOSIT,
                        "{coin} {t_gone}: a fine filled order with no lot and room in the deposit"
                    );
                    refused += 1;
                    continue;
                };
                row = *lot;
                used += 1;
            } else if filled {
                let m = model
                    .get(&(coin.to_string(), sd, t_gone))
                    .with_context(|| format!("{coin} {t_gone}: a filled order with no fill"))?;
                (row.t_out, row.net) = *m;
                row.live = row.net * row.usd;
            }
            if let Some(x) = c.get_mut(2 + usize::from(!filled) + 2 * usize::from(!fine)) {
                *x += 1;
            }
            let _ = writeln!(
                text,
                "{grid}\t{month}\t{coin}\t{sd}\t{}\t{t_gone}\t{price}\t{step}\t{max1s}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                tsv::parse::<i64>(t_send)?,
                u8::from(fine),
                u8::from(filled),
                row.usd,
                row.stop,
                row.net,
                row.live,
                row.t_out,
            );
        }
    }
    ensure!(
        used == lots.len(),
        "{} lots, {used} of them matched to an order",
        lots.len()
    );
    std::fs::write(a.out.join("orders.tsv"), text)?;
    let mut said = format!("reconcile: {used} lots of {} matched to a filled order, one to one; {refused} fine filled orders are refused by the 500 $ deposit (out of live and of every row)\n", lots.len());
    said.push_str("grid | rows | not sent (no order) | fine filled | fine never filled | coarse filled | coarse never filled\n");
    let mut all = [0usize; 6];
    for (g, c) in &count {
        let _ = writeln!(said, "{g} | {}", c.map(|x| x.to_string()).join(" | "));
        for (s, x) in all.iter_mut().zip(c) {
            *s += x;
        }
    }
    let _ = writeln!(said, "all | {}", all.map(|x| x.to_string()).join(" | "));
    std::fs::write(a.out.join("reconcile.txt"), &said)?;
    Ok(said)
}

pub fn read(path: &Path) -> Result<Vec<Order>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(
        &head,
        [
            "grid", "month", "coin", "sd", "t_send", "t_gone", "price", "step", "max1s", "fine",
            "filled", "usd", "stop", "net", "live", "t_out",
        ],
    )?;
    let mut out = Vec::new();
    for line in lines {
        let line = line?;
        let f: [&str; 16] = tsv::fields(&line, &at)?;
        out.push(Order {
            grid: tsv::parse(f[0])?,
            month: f[1].into(),
            coin: f[2].into(),
            sd: tsv::parse(f[3])?,
            t_send: tsv::parse(f[4])?,
            t_gone: tsv::parse(f[5])?,
            price: tsv::parse(f[6])?,
            step: tsv::parse(f[7])?,
            max1s: tsv::parse(f[8])?,
            fine: f[9] == "1",
            filled: f[10] == "1",
            usd: tsv::parse(f[11])?,
            stop: tsv::parse(f[12])?,
            net: tsv::parse(f[13])?,
            live: tsv::parse(f[14])?,
            t_out: tsv::parse(f[15])?,
        });
    }
    Ok(out)
}
