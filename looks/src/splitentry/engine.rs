//! TK-1125 / H-590, gate 2 (`kb/task/TK-1125/wait-engine.md`): the sends the replay holds (H-589, the row sent only at a print) against
//! the orders of the engine's cell with `bm=0.244`, order for order by grid, coin, side and blow; the fine step.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::Path;

use alpha::wickentry::book::tsv;
use alpha::wickwalk::num::f64_from_i64;
use anyhow::{Context, Result};

use super::{e8, Lot};

const LIVE: &str = "1504";
const WAIT: &str = "6001";

#[derive(Clone, Copy)]
struct Order {
    /// when it was sent, 0 = never
    sent: i64,
    price: i64,
    refused: u32,
    /// when the order was gone
    gone: i64,
}

type Orders = HashMap<(u8, String, i8, i64), Order>;

fn orders(runs: &Path, cell: &str) -> Result<Orders> {
    let mut out = HashMap::new();
    for grid in 0..4_u8 {
        let file = runs
            .join(format!("p{}", u32::from(grid) * 250))
            .join("blow-orders.tsv");
        let (head, lines) = tsv::open(&file)?;
        let at = tsv::places(
            &head,
            [
                "cell",
                "coin",
                "sd",
                "t_blow_ms",
                "t_bounce_ms",
                "price",
                "rejected",
                "t_gone_ms",
            ],
        )?;
        for line in lines {
            let line = line?;
            let [id, coin, sd, t_blow, sent, price, refused, gone] = tsv::fields(&line, &at)?;
            if id != cell {
                continue;
            }
            let key = (
                grid,
                coin.to_string(),
                tsv::parse::<i8>(sd)?.signum(),
                tsv::parse(t_blow)?,
            );
            out.insert(
                key,
                Order {
                    sent: tsv::parse(sent)?,
                    price: e8(price).context("price")?,
                    refused: tsv::parse(refused)?,
                    gone: tsv::parse(gone)?,
                },
            );
        }
    }
    Ok(out)
}

/// Why a send may differ, the first that holds.
fn cause(
    live: Option<&Order>,
    engine: &Order,
    replay: (Option<(i64, i64)>, u32),
    stored: i64,
) -> &'static str {
    let (replay_sent, replay_refusals) = replay;
    if live.is_some_and(|o| o.refused > 0) {
        "live itself was refused before the stored send: the engine holds from an earlier one"
    } else if engine.refused > 0 || replay_refusals > 0 {
        "a refusal on the way"
    } else if engine.sent == 0 && replay_sent.is_some_and(|(ms, _)| ms >= engine.gone) {
        "the engine's order was gone by then (the wave's close; the replay gives 60 s)"
    } else if engine.sent == stored {
        "the engine did not hold it"
    } else {
        "none of these"
    }
}

/// The tables of the comparison.
pub fn gate(lots: &[Lot], runs: &Path) -> Result<String> {
    let (live, wait) = (orders(runs, LIVE)?, orders(runs, WAIT)?);
    let mut by: BTreeMap<(&str, &str), u32> = BTreeMap::new();
    let (mut held, mut off, mut unheld, mut unheld_moved) = (0_u32, Vec::new(), 0_u32, 0_u32);
    for l in lots.iter().filter(|l| l.fine) {
        let Some(t0) = l.wait.t0 else { continue };
        let sd = if l.sd > 0.0 { 1 } else { -1 };
        let key = (l.grid, l.coin.clone(), sd, t0);
        let engine = wait.get(&key);
        // the replay's row W holds the low marks; its `held_print` also carries the sends with no mark (row W-all)
        let Some(replay) = l.wait.held_print.as_ref().filter(|_| l.low()) else {
            unheld += 1;
            unheld_moved += u32::from(engine.is_some_and(|o| o.sent != l.ts));
            continue;
        };
        held += 1;
        let Some(o) = engine else {
            *by.entry(("no order of this blow in the engine", "-"))
                .or_insert(0) += 1;
            continue;
        };
        let what = match replay.sent {
            None if o.sent == 0 => "neither sends",
            None => "the engine sends, the replay does not",
            Some(_) if o.sent == 0 => "the replay sends, the engine does not",
            Some((ms, price)) if ms == o.sent && price == o.price => "the same ms and price",
            Some((ms, price)) if price == o.price => {
                off.push(f64_from_i64(o.sent - ms));
                "the same price, another ms"
            }
            Some(_) => "another price",
        };
        let why = if what == "the same ms and price" || what == "neither sends" {
            "-"
        } else {
            cause(live.get(&key), o, (replay.sent, replay.refusals), l.ts)
        };
        *by.entry((what, why)).or_insert(0) += 1;
    }
    let mut s = String::from("# Gate 2: the replay's held sends against the engine's (`bm=0.244`), fine step, four grids added\n\n");
    let _ = writeln!(s, "Held by the replay (at a print only): {held}. Sends the replay does not hold: {unheld}, of them sent by the engine at another ms: {unheld_moved}.\n");
    s.push_str("| outcome | cause | sends | of 100 held |\n|---|---|---|---|\n");
    for ((what, why), n) in &by {
        let _ = writeln!(
            s,
            "| {what} | {why} | {n} | {:.1} |",
            100.0 * f64::from(*n) / f64::from(held.max(1))
        );
    }
    off.sort_by(f64::total_cmp);
    if let (Some(a), Some(b), Some(c)) = (off.first(), off.get(off.len() / 2), off.last()) {
        let _ = writeln!(s, "\nSame price, another ms: engine less replay, ms: least {a:.0}, median {b:.0}, most {c:.0}.");
    }
    Ok(s)
}
