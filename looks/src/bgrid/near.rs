//! The order rows of a run's cells (`blow-orders.tsv`).

use alpha::wickentry::book::tsv;
use anyhow::Result;

use super::load::{day_of, DAY_MS};
use super::Args;

/// One order row of a cell.
#[derive(Clone)]
pub struct Order {
    pub grid: u32,
    pub coin: String,
    pub sd: i8,
    pub t_blow: i64,
    pub t_order: i64,
    pub t_gone: i64,
    pub gone: String,
    pub price: f64,
    pub extreme: f64,
    /// the sends that came to nothing, as the engine wrote them; `None` = the run has no `dropped` column
    pub dropped: Option<String>,
}

/// The order rows of `cells` in the runs.
pub fn orders(a: &Args, cells: &[u32]) -> Result<Vec<Order>> {
    let (first, last) = (day_of(a.from), day_of(a.to));
    let mut out = Vec::new();
    for run in &a.runs {
        let (head, lines) = tsv::open(&run.join("blow-orders.tsv"))?;
        let at = tsv::places(
            &head,
            [
                "cell",
                "phase",
                "coin",
                "sd",
                "t_blow_ms",
                "t_order_ms",
                "t_gone_ms",
                "gone",
                "price",
                "extreme",
            ],
        )?;
        let dropped = tsv::places(&head, ["dropped"]).ok();
        for line in lines {
            let line = line?;
            let drops = match &dropped {
                Some(x) => Some(tsv::fields(&line, x)?[0].to_string()),
                None => None,
            };
            let [cell, grid, coin, sd, t_blow, t_order, t_gone, gone, price, extreme] =
                tsv::fields(&line, &at)?;
            let cell: u32 = tsv::parse(cell)?;
            let t_blow: i64 = tsv::parse(t_blow)?;
            let d = t_blow.div_euclid(DAY_MS);
            if !cells.contains(&cell) || coin == "LYNUSDT" || d < first || d > last {
                continue;
            }
            out.push(Order {
                grid: tsv::parse(grid)?,
                coin: coin.to_string(),
                sd: tsv::parse::<i8>(sd)?.signum(),
                t_blow,
                t_order: tsv::parse(t_order)?,
                t_gone: tsv::parse(t_gone)?,
                gone: gone.to_string(),
                price: tsv::parse(price)?,
                extreme: tsv::parse(extreme)?,
                dropped: drops,
            });
        }
    }
    Ok(out)
}
