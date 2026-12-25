//! `mark-open --stage third` (owner: «хотяб верхнюю/нижнюю треть четверть пятую хз на сколько хватит идеи»): each way's change against
//! live split into two groups of live lots, those filled in the last third of the stick and the rest. The tip is the furthest price
//! after the fill until the price has come back by half of the way from the start (A) or by the whole way (B), 60 s at most; the
//! start is `ref` of the last row of `marks25.tsv` of the coin and the side before the fill (`stick-share/share.rs`).

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::Path;

use alpha::wickentry::book::tsv;
use alpha::wickwalk::num::f64_from_i64;
use alpha::wickwalk::tape::CoinTape;
use anyhow::{Context, Result};

use super::rules::CELLS;

const GRIDS: f64 = 4.0;
const DAY_MS: i64 = 86_400_000;
/// $ of one R.
const R_USD: f64 = 5.0;
/// A row of `marks25` older than this is not the lot's stick.
const STICK_AGE_MS: i64 = 600_000;
const TIP_MS: i64 = 60_000;
/// The print that filled the lot stands this soon after it.
const FILL_MS: i64 = 1_000;
const THIRD: f64 = 1.0 / 3.0 + 1e-9;
/// (word, the share of the way the price comes back)
const TIPS: [(&str, f64); 2] = [("A_half", 0.5), ("B_whole", 1.0)];
const PRICES: [(&str, &str); 2] = [("tape", "usd_model"), ("book", "usd_real")];

/// (grid, coin, sd, t_in, pos)
type Id = (String, String, i8, i64, String);

#[derive(Clone, Copy)]
struct Lot {
    p_in: f64,
    usd: f64,
}

fn lots(path: &Path, column: &str) -> Result<BTreeMap<Id, Lot>> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(
        &head,
        ["phase", "coin", "sd", "t_in_ms", "pos", "p_in", column],
    )?;
    let mut out = BTreeMap::new();
    for line in lines {
        let line = line?;
        let [phase, coin, sd, t_in, pos, p_in, usd] = tsv::fields(&line, &at)?;
        out.insert(
            (
                phase.into(),
                coin.into(),
                tsv::parse(sd)?,
                tsv::parse(t_in)?,
                pos.into(),
            ),
            Lot {
                p_in: tsv::parse(p_in)?,
                usd: tsv::parse(usd)?,
            },
        );
    }
    Ok(out)
}

/// (coin, lot side) -> the sticks' (start time, start price), by time.
type Sticks = HashMap<(String, i8), Vec<(i64, f64)>>;

fn sticks(path: &Path) -> Result<Sticks> {
    let (head, lines) = tsv::open(path)?;
    let at = tsv::places(&head, ["coin", "sd", "t0", "ref"])?;
    let mut out = Sticks::new();
    for line in lines {
        let line = line?;
        let [coin, sd, t0, start] = tsv::fields(&line, &at)?;
        out.entry((coin.into(), tsv::parse(sd)?))
            .or_default()
            .push((tsv::parse(t0)?, tsv::parse(start)?));
    }
    for v in out.values_mut() {
        v.sort_by_key(|x| x.0);
    }
    Ok(out)
}

/// The share of the way left beyond the fill: `(tip - fill) / (tip - start)`. `way` = the stick's direction, `back` = the share of
/// the way the price has to come back to end the search.
fn share_left(prints: &[(i64, f64)], way: f64, start: f64, fill: f64, back: f64) -> Option<f64> {
    let first = prints.first()?.0;
    let mut tip = fill;
    for &(_, p) in prints.iter().take_while(|x| x.0 <= first + TIP_MS) {
        if way * (p - tip) > 0.0 {
            tip = p;
        }
        if way * (tip - p) >= way * (tip - start) * back {
            break;
        }
    }
    Some(way * (tip - fill) / (way * (tip - start)))
}

/// The share left of every lot under both tips; `None` = no stick or no print of the fill.
fn shares(
    lots: &[(&Id, f64)],
    sticks: &Sticks,
    ticks: &Path,
) -> Result<HashMap<Id, [Option<f64>; 2]>> {
    let mut by_coin: BTreeMap<&str, Vec<(&Id, f64)>> = BTreeMap::new();
    for &(id, p_in) in lots {
        by_coin.entry(&id.1).or_default().push((id, p_in));
    }
    let mut out = HashMap::new();
    for (coin, mut of) in by_coin {
        of.sort_by_key(|x| x.0 .3);
        let last = of.iter().map(|x| x.0 .3).max().unwrap_or(0) + 2 * TIP_MS;
        let mut tape = CoinTape::with_last_day(ticks, coin, last.div_euclid(DAY_MS));
        for (id, p_in) in of {
            let (sd, t_in) = (id.2, id.3);
            let way = -f64::from(sd);
            let stick = sticks
                .get(&(coin.to_string(), sd))
                .and_then(|v| v.iter().rev().find(|x| x.0 <= t_in))
                .filter(|x| t_in - x.0 < STICK_AGE_MS);
            let (slice, _, _) = tape.slice_usd_bm(t_in, t_in + 2 * TIP_MS, t_in);
            let prints: Vec<(i64, f64)> = slice
                .t
                .iter()
                .zip(&slice.pe8)
                .map(|(&t, &p)| (t, f64_from_i64(p) / 1e8))
                .skip_while(|&(_, p)| way * (p - p_in) < 0.0)
                .collect();
            let filled = prints.first().is_some_and(|x| x.0 <= t_in + FILL_MS);
            let got = TIPS.map(|(_, back)| {
                stick
                    .filter(|_| filled)
                    .and_then(|s| share_left(&prints, way, s.1, p_in, back))
            });
            out.insert(id.clone(), got);
        }
    }
    Ok(out)
}

/// One group of the live lots: lots a grid, live's R, the way's change of R.
fn sums(
    live: &BTreeMap<Id, Lot>,
    way: &BTreeMap<Id, Lot>,
    keep: &dyn Fn(&Id) -> bool,
) -> (f64, f64, f64) {
    let (mut n, mut r, mut change) = (0u32, 0.0, 0.0);
    for (id, l) in live.iter().filter(|(id, _)| keep(id)) {
        n += 1;
        r += l.usd / R_USD;
        change += (way.get(id).map_or(0.0, |w| w.usd) - l.usd) / R_USD;
    }
    (f64::from(n) / GRIDS, r / GRIDS, change / GRIDS)
}

pub fn run(ways: &Path, marks: &Path, ticks: &Path, out: &Path) -> Result<String> {
    let sticks = sticks(marks)?;
    let mut names: Vec<String> = CELLS.iter().map(|c| c.name().to_string()).collect();
    names.extend(CELLS.iter().map(|c| format!("c{}", c.name())));
    let mut table = String::from(
        "set\tprice\ttip\tway\tthird_lots\tthird_live_r\tthird_change_r\trest_lots\trest_live_r\trest_change_r\tnone_lots\tnone_change_r\n",
    );
    for set in ["fine", "every"] {
        let file = |w: &str| ways.join(w).join(set).join("lots.tsv");
        let all = lots(&file("live"), "usd_model")?;
        let asked: Vec<(&Id, f64)> = all.iter().map(|(id, l)| (id, l.p_in)).collect();
        let share = shares(&asked, &sticks, ticks)?;
        for (price, column) in PRICES {
            let live = lots(&file("live"), column)?;
            for name in &names {
                let way = lots(&file(name), column).with_context(|| name.clone())?;
                for (i, (tip, _)) in TIPS.iter().enumerate() {
                    let of = |id: &Id| share.get(id).and_then(|x| x.get(i).copied().flatten());
                    let third = sums(&live, &way, &|id| of(id).is_some_and(|x| x <= THIRD));
                    let rest = sums(&live, &way, &|id| of(id).is_some_and(|x| x > THIRD));
                    let none = sums(&live, &way, &|id| of(id).is_none());
                    let _ = writeln!(
                        table,
                        "{set}\t{price}\t{tip}\t{name}\t{:.2}\t{:.1}\t{:.1}\t{:.2}\t{:.1}\t{:.1}\t{:.2}\t{:.1}",
                        third.0, third.1, third.2, rest.0, rest.1, rest.2, none.0, none.2
                    );
                }
            }
        }
    }
    std::fs::create_dir_all(out)?;
    std::fs::write(out.join("third.tsv"), &table)?;
    Ok(table
        .lines()
        .filter(|l| l.starts_with("set") || l.starts_with("fine\t"))
        .map(|l| format!("{l}\n"))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tip_ends_at_the_way_back_and_the_share_is_of_the_whole_way() {
        // a stick up from 100, filled short at 105: it runs to 110, comes back to 105 (half of the way) and only then makes 120
        let p = [(0, 105.0), (1, 110.0), (2, 105.0), (3, 120.0), (4, 100.0)];
        let half = share_left(&p, 1.0, 100.0, 105.0, 0.5).unwrap();
        assert!((half - 0.5).abs() < 1e-12);
        // the whole way back is reached only after 120
        let whole = share_left(&p, 1.0, 100.0, 105.0, 1.0).unwrap();
        assert!((whole - 0.75).abs() < 1e-12);
    }
}
