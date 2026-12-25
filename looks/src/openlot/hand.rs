//! `mark-open --stage hand`: five lots each cell gains on and five it spoils (tape price, fine step), picked by a hash of the lot, with
//! the prints and the rows around the fill, the live order and the rule's.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::Path;

use alpha::wickentry::book::tsv;
use alpha::wickwalk::num::f64_from_i64;
use alpha::wickwalk::tape::CoinTape;
use anyhow::{Context, Result};

use super::rules::{CELLS, KNOWN_MS};
use super::signal::Rows;
use super::Args;
use crate::markevent::fade::merged;
use crate::markevent::rows;

const PICK: usize = 5;
/// ms around the fill and each order drawn
const PAD: i64 = 250;

#[derive(Clone)]
struct Lot {
    grid: String,
    coin: String,
    sd: f64,
    t_in: i64,
    p_in: f64,
    stop: f64,
    how: u8,
    usd: f64,
}

/// (grid, coin, sd, t_in, pos) of `lots.tsv`
type Id = (String, String, String, String, String);

fn lots(path: &Path) -> Result<HashMap<Id, Lot>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(
        &head,
        [
            "phase",
            "coin",
            "sd",
            "t_in_ms",
            "pos",
            "p_in",
            "stop_px",
            "how",
            "usd_model",
        ],
    )?;
    let mut out = HashMap::new();
    for line in lines {
        let line = line?;
        let [phase, coin, sd, t_in, pos, p_in, stop, how, usd] = tsv::fields(&line, &at)?;
        out.insert(
            (
                phase.into(),
                coin.into(),
                sd.into(),
                t_in.into(),
                pos.into(),
            ),
            Lot {
                grid: phase.into(),
                coin: coin.into(),
                sd: tsv::parse(sd)?,
                t_in: tsv::parse(t_in)?,
                p_in: tsv::parse(p_in)?,
                stop: tsv::parse(stop)?,
                how: tsv::parse(how)?,
                usd: tsv::parse(usd)?,
            },
        );
    }
    Ok(out)
}

fn hash(l: &Lot) -> u64 {
    l.coin
        .bytes()
        .chain(l.grid.bytes())
        .chain(l.t_in.to_le_bytes())
        .fold(0xcbf2_9ce4_8422_2325, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        })
}

/// (way, grid, coin, sd, t_in) -> (send, row, t_out)
type Sends = HashMap<(String, String, String, String, String), (i64, i64, i64)>;

/// The ways of `exits.tsv`.
fn sends(path: &Path) -> Result<Sends> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(
        &head,
        [
            "way", "grid", "coin", "sd", "t_in_ms", "send_ms", "row_ms", "t_out_ms",
        ],
    )?;
    let mut out = HashMap::new();
    for line in lines {
        let line = line?;
        let [way, grid, coin, sd, t_in, send, row, t_out] = tsv::fields(&line, &at)?;
        out.insert(
            (way.into(), grid.into(), coin.into(), sd.into(), t_in.into()),
            (tsv::parse(send)?, tsv::parse(row)?, tsv::parse(t_out)?),
        );
    }
    Ok(out)
}

struct Coin {
    rows: Rows,
    tape: CoinTape,
}

/// The rows and prints from the fill to past both ways out.
fn draw(coin: &mut Coin, l: &Lot, live: (i64, i64, i64), rule: (i64, i64, i64), out: &mut String) {
    let end = live.2.max(rule.2).max(live.0).max(rule.0);
    let (slice, _, bm) = coin
        .tape
        .slice_usd_bm(l.t_in - 60_000, end + 60_000, l.t_in);
    let marks = [l.t_in, live.0, live.2, rule.0, rule.2, rule.1];
    let near = |t: i64| marks.iter().any(|&m| m > 0 && (t - m).abs() <= PAD);
    let mut lines: Vec<(i64, u8, String)> = Vec::new();
    let mut last = (0.0, 0);
    for (k, &t) in slice.t.iter().enumerate() {
        if t < l.t_in - PAD || t > end + PAD {
            continue;
        }
        let p = slice
            .pe8
            .get(k)
            .map_or(f64::NAN, |&x| f64_from_i64(x) / 1e8);
        let side = if bm.get(k).copied().unwrap_or(false) {
            "sell"
        } else {
            "buy"
        };
        // near an order every change of price or side, else one print a second
        if (near(t) && (p, u8::from(side == "buy")) != last)
            || t.div_euclid(1000)
                != slice
                    .t
                    .get(k.wrapping_sub(1))
                    .map_or(-1, |x| x.div_euclid(1000))
        {
            lines.push((t, 1, format!("print {p} {side}")));
            last = (p, u8::from(side == "buy"));
        }
    }
    let from = coin.rows.t.partition_point(|&s| s < l.t_in - 2_000);
    for j in from..coin.rows.len() {
        let Some(&s) = coin.rows.t.get(j) else { break };
        if s > end + PAD {
            break;
        }
        lines.push((
            s,
            0,
            format!(
                "row move {:+.3} fore {:+.3} (against us {:+.3}), known +{KNOWN_MS}",
                coin.rows.moved(j),
                coin.rows.fore(j),
                -l.sd * coin.rows.moved(j)
            ),
        ));
    }
    lines.sort_by_key(|x| (x.0, x.1));
    for (t, _, text) in lines {
        let _ = writeln!(out, "  {:+} {text}", t - l.t_in);
    }
}

pub fn run(a: &Args, ways: &Path, out: &Path) -> Result<String> {
    let live = lots(&ways.join("live").join("fine").join("lots.tsv"))?;
    let sends = sends(&a.out.join("exits.tsv"))?;
    let mut said = String::new();
    let mut coins: HashMap<String, Coin> = HashMap::new();
    for cell in CELLS {
        let name = cell.name();
        let rule = lots(&ways.join(name).join("fine").join("lots.tsv"))?;
        for (word, sign) in [("gains", 1.0), ("spoils", -1.0)] {
            let mut pick: Vec<(&Id, &Lot, f64)> = live
                .iter()
                .filter_map(|(id, l)| rule.get(id).map(|r| (id, l, r.usd - l.usd)))
                .filter(|x| x.2 * sign > 0.5)
                .collect();
            pick.sort_by_key(|x| hash(x.1));
            for (id, l, d) in pick.into_iter().take(PICK) {
                let key = |w: &str| {
                    (
                        w.to_string(),
                        id.0.clone(),
                        id.1.clone(),
                        id.2.clone(),
                        id.3.clone(),
                    )
                };
                let lv = *sends
                    .get(&key("live"))
                    .with_context(|| format!("{name}: no live send"))?;
                let rl = sends.get(&key(name)).copied().unwrap_or(lv);
                let _ = writeln!(
                    said,
                    "{name} {word} {d:+.2} $: {} grid {} sd {} t_in {} p_in {} stop {:.8} live how {} ${:.2} send +{} out +{}; rule send +{} row +{} out +{}",
                    l.coin,
                    l.grid,
                    l.sd,
                    l.t_in,
                    l.p_in,
                    l.stop,
                    l.how,
                    l.usd,
                    lv.0 - l.t_in,
                    lv.2 - l.t_in,
                    rl.0 - l.t_in,
                    if rl.1 > 0 { rl.1 - l.t_in } else { 0 },
                    rl.2 - l.t_in,
                );
                if !coins.contains_key(&l.coin) {
                    let marks = merged(
                        rows::load(&a.marks, &l.coin).unwrap_or_default(),
                        rows::load(&a.more, &l.coin).unwrap_or_default(),
                    );
                    coins.insert(
                        l.coin.clone(),
                        Coin {
                            rows: Rows::new(&marks),
                            tape: CoinTape::new(&a.ticks, &l.coin),
                        },
                    );
                }
                let coin = coins.get_mut(&l.coin).context("no coin")?;
                draw(coin, l, lv, rl, &mut said);
            }
        }
    }
    std::fs::create_dir_all(out)?;
    std::fs::write(out.join("hand.txt"), &said)?;
    Ok(format!("{} lines", said.lines().count()))
}
