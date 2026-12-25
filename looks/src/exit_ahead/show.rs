//! Ten lots print by print (attack a): the best-founded pre-sent row's five largest gains over live and five more, picked by a hash
//! among the other lots it gains on.

use std::fmt::Write as _;

use anyhow::{Context, Result};

use super::orders::{self, Order};
use super::prints::{Print, Source};
use super::sim::{self, Kind, Mode, FLIGHT};
use super::tables::{rows, BEST};
use super::Args;

/// runs shown after the fill's
const AFTER: usize = 14;
const BEFORE_MS: i64 = 3;

struct Run {
    t: i64,
    bm: bool,
    said: &'static str,
    first: f64,
    to: f64,
    usd: f64,
    n: usize,
    /// the index of its first record
    at: usize,
}

fn hash(o: &Order) -> u64 {
    o.coin
        .bytes()
        .chain(o.grid.to_le_bytes())
        .chain(o.t_gone.to_le_bytes())
        .fold(0xcbf2_9ce4_8422_2325, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        })
}

pub fn run(a: &Args) -> Result<String> {
    let rows = rows();
    let row = rows
        .iter()
        .map(|(_, r)| r)
        .find(|r| {
            r.kind == Kind::Pre(BEST.0) && r.take == BEST.1 && r.share >= 1.0 && !r.stop_to_entry
        })
        .context("no best row")?;
    let mode = Mode {
        steps: 1.0,
        ours: 1.0,
        flight: FLIGHT,
        market: false,
    };
    let orders = orders::read(&a.out.join("orders.tsv"))?;
    let mut x: Vec<Print> = Vec::new();
    let mut gains: Vec<(f64, &Order)> = Vec::new();
    // one tape a coin, its orders in the order of their send (the store's tape only walks forward)
    let mut lots: Vec<&Order> = orders.iter().filter(|o| o.fine && o.filled).collect();
    lots.sort_by(|a, b| (&a.coin, a.t_send).cmp(&(&b.coin, b.t_send)));
    for coin in lots.chunk_by(|a, b| a.coin == b.coin) {
        let Some(first) = coin.first() else { continue };
        let mut source = Source::new(a, &first.coin)?;
        for o in coin {
            source.around(o, &mut x);
            let r = sim::run(o, &x, sim::fill_at(o, &x), row, &mode);
            if r.pnl - o.live > 0.5 {
                gains.push((r.pnl - o.live, o));
            }
        }
    }
    gains.sort_by(|a, b| b.0.total_cmp(&a.0));
    // one grid's copy of a fill is enough: the four grids repeat a lot
    let mut seen: Vec<(&str, i64)> = Vec::new();
    gains.retain(|(_, o)| {
        let new = !seen.contains(&(o.coin.as_str(), o.t_gone / 60_000));
        seen.push((&o.coin, o.t_gone / 60_000));
        new
    });
    let top: Vec<(f64, &Order)> = gains.iter().take(5).copied().collect();
    let mut others: Vec<(f64, &Order)> = gains.iter().skip(5).copied().collect();
    others.sort_by_key(|x| hash(x.1));
    let mut out = String::new();
    for (tag, (gain, o)) in top
        .iter()
        .map(|x| ("largest", x))
        .chain(others.iter().take(5).map(|x| ("by hash", x)))
    {
        let mut source = Source::new(a, &o.coin)?;
        source.around(o, &mut x);
        let i = sim::fill_at(o, &x);
        let r = sim::run(o, &x, i, row, &mode);
        let lim = sim::limit(o, BEST.1);
        let at = |p: f64| o.sd * (p / o.price - 1.0) * 100.0;
        let stand = x
            .iter()
            .skip_while(|p| p.t < o.t_send)
            .find(|p| BEST.0.is_none_or(|a| o.sd * (p.p / o.price - 1.0) <= a))
            .map_or(o.t_send, |p| p.t)
            + FLIGHT;
        let _ = writeln!(
            out,
            "{tag}: {} {} {} price {} (grid {}): live {:+.1} $, row {:+.1} $ ({gain:+.1}); lot {:.0} $; sell {lim} ({:+.2} %), out at {:+} ms from the fill; times from the fill, moves from our price, our way +",
            o.coin,
            if o.sd > 0.0 { "bought" } else { "sold" },
            chrono::DateTime::from_timestamp_millis(o.t_gone)
                .context("a time")?
                .format("%m-%d %H:%M:%S%.3f"),
            o.price,
            o.grid,
            o.live,
            r.pnl,
            o.usd,
            at(lim),
            stand - o.t_gone,
        );
        // one line per run of records of one ms, side and mark
        let from = x.partition_point(|p| p.t < o.t_gone - BEFORE_MS);
        let mark = |j: usize, p: &Print| {
            let ours = p.bm == (o.sd < 0.0);
            let beyond = ours && o.sd * (p.p - lim) >= o.step * (1.0 - 1e-6) && p.t >= stand;
            if j == i {
                "<- our entry fills"
            } else if j > i && beyond {
                "<- fills our sell"
            } else {
                ""
            }
        };
        let mut runs: Vec<Run> = Vec::new();
        for (j, p) in x.iter().enumerate().skip(from) {
            let said = mark(j, p);
            match runs.last_mut() {
                Some(r) if r.t == p.t && r.bm == p.bm && r.said == said => {
                    r.to = p.p;
                    r.usd += p.usd;
                    r.n += 1;
                }
                _ => runs.push(Run {
                    t: p.t,
                    bm: p.bm,
                    said,
                    first: p.p,
                    to: p.p,
                    usd: p.usd,
                    n: 1,
                    at: j,
                }),
            }
        }
        for r in runs
            .iter()
            .take_while(|r| r.at <= i)
            .chain(runs.iter().skip_while(|r| r.at <= i).take(AFTER))
        {
            let _ = writeln!(
                out,
                "  {:+4} ms {:>4} {:+6.2} .. {:+6.2} % {:>4} records {:>9.0} $ {}",
                r.t - o.t_gone,
                if r.bm { "sell" } else { "buy" },
                at(r.first),
                at(r.to),
                r.n,
                r.usd,
                r.said,
            );
        }
    }
    std::fs::write(
        a.out.join(if a.raw.is_some() {
            "raw-ten.txt"
        } else {
            "store-ten.txt"
        }),
        &out,
    )?;
    Ok(format!(
        "{} lots gain over live; ten written\n",
        gains.len()
    ))
}
