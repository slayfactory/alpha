//! TK-1125 (`kb/task/TK-1125/stood-stop.md`): the price stands beyond the stop at the news of the fill and the run's walk waits
//! for another print. `fills` writes the lots it concerns as `book walk` input with the exit at fill + 8 ms; `tables` reads the
//! walk back and deals the three rows with and without the override.
//!
//! Owner: «то есть почему вышли где то в очке вообще»

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::Path;

use alpha::wickentry::book::tsv;
use alpha::wickentry::tape::CoinTape;
use alpha::wickentry::walk::{MK, TK};
use alpha::wickwalk::num::f64_from_i64;
use anyhow::{ensure, Context, Result};
use chrono::DateTime;

use crate::fastturn::load::{Cases, CELL};
use crate::fastturn::money::{self, count, in_set, Stats, SETS};
use crate::fastturn::saw::books::LOT_CAP;
use crate::fastturn::Args;
use crate::riskset::lots::{Lot, DAY_MS};
use crate::riskset::money::{granted, parted, scale, Trade, Waiting, GRIDS};

/// The news of the fill and the arrival of an order sent on it, ms after the fill (one clock).
const NEWS: i64 = 4;
const ARRIVE: i64 = 8;
/// The risk set's order life, ms, and the share it takes at 2.5 %.
const LIFE: i64 = 1_000;
const RISK_TAKE: f64 = 0.5;
const LIST: &str =
    "grid\tcoin\tsd\tt_in_ms\tstop\tstanding\ton_news\told_t_out_ms\told_how\told_net\tmoved\n";

type Key = (u32, String, i8, i64);

/// The last print at or before the news of the fill, and whether a print of that very ms is beyond the stop.
fn standing(t: &[i64], p: &[i64], l: &Lot) -> Option<(f64, bool)> {
    let beyond = |x: i64| l.sign() * (f64_from_i64(x) / 1e8 - l.stop_px) <= l.stop_px * 1e-9;
    let from = t.partition_point(|&x| x < l.t_in);
    let to = t.partition_point(|&x| x <= l.t_in + NEWS);
    let last = *p.get(from..to)?.last()?;
    let news = (from..to)
        .any(|i| t.get(i) == Some(&(l.t_in + NEWS)) && p.get(i).is_some_and(|&x| beyond(x)));
    beyond(last).then(|| (f64_from_i64(last) / 1e8, news))
}

/// A row of the fills with the exit replaced: the market order's arrival, the standing price 2 steps worse where no book is known.
fn replaced(row: &str, at: &[usize; 6], l: &Lot, px: f64) -> Result<String> {
    let mut x: Vec<String> = row.split('\t').map(str::to_string).collect();
    let [t_out, p_out, how, net_bps, net_usd, p_in] = *at;
    let num = |i: usize| -> Result<f64> { tsv::parse(x.get(i).context("a short row")?) };
    let (old_bps, old_usd, entry) = (num(net_bps)?, num(net_usd)?, num(p_in)?);
    let notional = if old_bps.abs() > 1e-6 {
        old_usd / old_bps * 1e4
    } else {
        500.0
    };
    let out = px - l.sign() * 2.0 * l.step;
    let bps = l.sign() * (out / entry - 1.0) * 1e4 - MK - TK;
    for (i, v) in [
        (t_out, (l.t_in + ARRIVE).to_string()),
        (p_out, out.to_string()),
        (how, "4".to_string()),
        (net_bps, bps.to_string()),
        (net_usd, (bps * notional / 1e4).to_string()),
    ] {
        *x.get_mut(i).context("a short row")? = v;
    }
    Ok(x.join("\t"))
}

/// Writes `dir/p<grid>/fills.tsv` (the standing lots) and `dir/stood.tsv`; returns the counts.
pub fn fills(c: &Cases, a: &Args, dir: &Path) -> Result<String> {
    let mut lots: HashMap<Key, &Lot> = HashMap::new();
    let mut dups = 0;
    for l in &c.lots {
        dups += usize::from(
            lots.insert((l.grid, l.coin.clone(), l.sd, l.t_in), l)
                .is_some(),
        );
    }
    let last = c.first + i64::try_from(c.days)? - 1;
    let (mut list, mut said) = (String::from(LIST), format!("lots of one address\t{dups}\n"));
    for grid in GRIDS {
        let (head, lines) = tsv::open(&a.dir.join(format!("sn/p{grid}/fills.tsv")))?;
        let at = tsv::places(&head, ["cell", "coin", "sd", "t_in_ms"])?;
        let out_at = tsv::places(
            &head,
            ["t_out_ms", "p_out", "how", "net_bps", "net_usd", "p_in"],
        )?;
        // (coin, arrival) order: one tape at a time holds a few days
        let mut rows: Vec<(String, i64, i8, String)> = Vec::new();
        for line in lines {
            let line = line?;
            let [cell, coin, sd, t_in] = tsv::fields(&line, &at)?;
            let t_in: i64 = tsv::parse(t_in)?;
            let day = t_in.div_euclid(DAY_MS);
            if tsv::parse::<u32>(cell)? == CELL && day >= c.first && day <= last {
                rows.push((coin.to_string(), t_in, tsv::parse::<i8>(sd)?.signum(), line));
            }
        }
        rows.sort_by(|a, b| (&a.0, a.1).cmp(&(&b.0, b.1)));
        let mut fills = head.join("\t") + "\n";
        let (mut seen, mut stood) = (0, 0);
        // a neighbour of the defect: the 2.5 % take already through when its order stands (fill + 8 ms)
        let mut crossed = 0;
        for of in rows.chunk_by(|a, b| a.0 == b.0) {
            let Some(first) = of.first() else { continue };
            let mut tape = CoinTape::with_last_day(&a.tape, &first.0, last);
            for (coin, t_in, sd, line) in of {
                let Some(&l) = lots.get(&(grid, coin.clone(), *sd, *t_in)) else {
                    continue;
                };
                seen += 1;
                let s = tape.slice(l.t_in - 1_000, l.t_in + ARRIVE + 1, l.t_in);
                let at_take = s.t.partition_point(|&x| x <= l.t_in + ARRIVE);
                crossed += usize::from(
                    at_take
                        .checked_sub(1)
                        .and_then(|i| s.pe8.get(i))
                        .is_some_and(|&x| {
                            l.sign() * (f64_from_i64(x) / 1e8 - l.lim) >= l.step * (1.0 - 1e-6)
                        }),
                );
                let Some((px, news)) = standing(&s.t, &s.pe8, l) else {
                    continue;
                };
                stood += 1;
                let moved = l.t_out > l.t_in + ARRIVE;
                // a lot already gone is walked as stored: the walk must return its net
                fills.push_str(&if moved {
                    replaced(line, &out_at, l, px)?
                } else {
                    line.clone()
                });
                fills.push('\n');
                let _ = writeln!(
                    list,
                    "{grid}\t{coin}\t{sd}\t{t_in}\t{}\t{px}\t{}\t{}\t{}\t{}\t{}",
                    l.stop_px,
                    u8::from(news),
                    l.t_out,
                    c.of(l).and_then(|i| c.meta.get(i)).map_or(0, |m| m.how),
                    l.net,
                    u8::from(moved)
                );
            }
        }
        let out = dir.join(format!("p{grid}"));
        std::fs::create_dir_all(&out)?;
        std::fs::write(out.join("fills.tsv"), fills).context("write fills")?;
        let _ = writeln!(
            said,
            "stood\tgrid {grid}\tlots {seen}\tstanding {stood}\ttake_through_at_arrival {crossed}"
        );
    }
    std::fs::write(dir.join("stood.tsv"), list).context("write the list")?;
    Ok(said)
}

/// One standing lot.
struct Stood {
    news: bool,
    moved: bool,
    how: String,
    /// the walk's net, and whether a book priced it
    net: f64,
    book: bool,
}

fn read(dir: &Path) -> Result<HashMap<Key, Stood>> {
    let (head, lines) = tsv::open(&dir.join("walk.tsv"))?;
    let at = tsv::places(&head, ["phase", "coin", "sd", "t_in_ms", "p_in", "net_bps"])?;
    let priced = tsv::places(&head, ["real_px", "real_net_bps", "own_px"])?;
    let mut nets: HashMap<Key, (f64, bool)> = HashMap::new();
    for line in lines {
        let line = line?;
        let [phase, coin, sd, t_in, p_in, model] = tsv::fields(&line, &at)?;
        let [real_px, real, own_px] = tsv::fields(&line, &priced)?;
        let sd = tsv::parse::<i8>(sd)?.signum();
        // as every stored net (`load_priced`): the book's, at the price capped at our own side's last print
        let (net, book) = match real.parse::<f64>() {
            Ok(net) => {
                let shift = match (real_px.parse::<f64>(), own_px.parse::<f64>()) {
                    (Ok(used), Ok(own)) => {
                        f64::from(sd) * (own - used) / tsv::parse::<f64>(p_in)? * 1e4
                    }
                    _ => 0.0,
                };
                (net + shift, true)
            }
            Err(_) => (tsv::parse(model)?, false),
        };
        let key = (tsv::parse(phase)?, coin.to_string(), sd, tsv::parse(t_in)?);
        nets.insert(key, (net * 1e-4, book));
    }
    let (head, lines) = tsv::open(&dir.join("stood.tsv"))?;
    let at = tsv::places(
        &head,
        [
            "grid", "coin", "sd", "t_in_ms", "on_news", "old_how", "moved",
        ],
    )?;
    let mut out = HashMap::new();
    for line in lines {
        let line = line?;
        let [grid, coin, sd, t_in, news, how, moved] = tsv::fields(&line, &at)?;
        let key: Key = (
            tsv::parse(grid)?,
            coin.to_string(),
            tsv::parse(sd)?,
            tsv::parse(t_in)?,
        );
        let &(net, book) = nets
            .get(&key)
            .with_context(|| format!("{coin} at {t_in}: not walked"))?;
        out.insert(
            key,
            Stood {
                news: news == "1",
                moved: moved == "1",
                how: how.to_string(),
                net,
                book,
            },
        );
    }
    Ok(out)
}

/// The three rows: live; the risk set; the risk set with the limit at the stop.
const ROWS: [&str; 3] = ["live", "riskset", "riskset_limit"];

fn deal<'a>(
    c: &'a Cases,
    keep: &[usize],
    row: usize,
    limit: &[Option<(i64, f64)>],
    over: &[Option<(i64, f64)>],
) -> Vec<Trade<'a>> {
    let all = keep
        .iter()
        .filter_map(|&i| {
            let (l, m) = (c.lots.get(i)?, c.meta.get(i)?);
            let size = if row == 0 { l.size } else { l.size * scale(l) }.min(LOT_CAP);
            if size <= 0.0 || (row > 0 && m.wait > LIFE) {
                return None;
            }
            let late = if row == 2 {
                limit.get(i).copied().flatten()
            } else {
                None
            };
            let (t_out, net) = over
                .get(i)
                .copied()
                .flatten()
                .or(late)
                .unwrap_or((l.t_out, l.net));
            let mut takes: Vec<Waiting> = Vec::new();
            if row > 0 {
                let q = l.quals.get(..l.quals.partition_point(|x| x.0 < t_out));
                takes.push((l.lim, RISK_TAKE, q.unwrap_or_default()));
            }
            Some(parted(l, size, &takes, t_out, net))
        })
        .collect();
    granted(all)
}

fn when(t: i64) -> String {
    DateTime::from_timestamp_millis(t + 4 * 3_600_000)
        .map(|d| d.format("%d.%m.%Y %H:%M:%S%.3f").to_string())
        .unwrap_or_default()
}

fn addresses(v: &[Trade<'_>]) -> BTreeSet<(u32, String, i8, i64)> {
    v.iter()
        .map(|t| (t.l.grid, t.l.coin.clone(), t.l.sd, t.l.t_in))
        .collect()
}

/// The tables of the price; `limit` = each lot's sale by the limit at the stop.
pub fn tables(
    c: &Cases,
    dir: &Path,
    limit: &[Option<(i64, f64)>],
) -> Result<Vec<(&'static str, String)>> {
    let stood = read(dir)?;
    let of: Vec<Option<&Stood>> = c
        .lots
        .iter()
        .map(|l| stood.get(&(l.grid, l.coin.clone(), l.sd, l.t_in)))
        .collect();
    let over: Vec<Option<(i64, f64)>> = c
        .lots
        .iter()
        .zip(&of)
        .map(|(l, s)| s.filter(|s| s.moved).map(|s| (l.t_in + ARRIVE, s.net)))
        .collect();
    let none = vec![None; c.lots.len()];
    let mut counts = String::from("set\twhat\tper_grid\tusd_per_grid\n");
    let mut top = String::from("set\tgmt4\tcoin\tsd\tgrids\tusd_per_grid\told_net_pct\tnew_net_pct\told_exit_ms\told_how\n");
    let mut money_text = String::from("set\trow\tusd_old\tusd_new\tdiff\tfall_old\tfall_new\ttrades_old\ttrades_new\tadded\tgone\twon_old\twon_new\tfalse_wins_dealt\n");
    for (set, set_name) in SETS {
        let keep: Vec<usize> = (0..c.lots.len()).filter(|&i| in_set(c, i, set)).collect();
        // (lots, $ at the live size)
        let mut said: BTreeMap<&str, (usize, f64)> = BTreeMap::new();
        let mut events: BTreeMap<(&str, i8, i64), (usize, f64, usize)> = BTreeMap::new();
        for &i in &keep {
            let Some(l) = c.lots.get(i) else { continue };
            let mut add = |what, usd: f64| {
                let e = said.entry(what).or_default();
                e.0 += 1;
                e.1 += usd;
            };
            add("0_lots", 0.0);
            // a neighbour: the risk set drops a fill that the cancel, still in flight, could not stop
            if c.meta
                .get(i)
                .is_some_and(|m| m.wait > LIFE && m.wait <= LIFE + NEWS)
            {
                add("9_filled_in_the_cancels_flight_stored_usd", l.net * l.size);
            }
            let Some(Some(s)) = of.get(i) else { continue };
            add("1_standing", 0.0);
            if !s.moved {
                add("2_gone_by_arrival", 0.0);
                add("2b_calibration_walk_less_stored", (s.net - l.net) * l.size);
                if (s.net - l.net).abs() > 1e-7 {
                    add("2c_calibration_rows_that_differ", (s.net - l.net) * l.size);
                }
                continue;
            }
            let usd = (s.net - l.net) * l.size;
            add("3_moved", usd);
            add(
                if usd > 0.0 {
                    "4_moved_better"
                } else if usd < 0.0 {
                    "4_moved_worse"
                } else {
                    "4_moved_same"
                },
                usd,
            );
            add(
                if s.how == "4" {
                    "5_was_stop"
                } else {
                    "5_was_other_exit"
                },
                usd,
            );
            if s.news {
                add("6_a_print_beyond_at_the_news_itself", usd);
            }
            if l.net > 0.0 {
                add("7_false_win", usd);
            }
            if !s.book {
                add("8_no_book", usd);
            }
            let e = events.entry((&l.coin, l.sd, l.t_in)).or_insert((0, 0.0, i));
            e.0 += 1;
            e.1 += usd;
        }
        for (what, (n, usd)) in &said {
            let _ = writeln!(
                counts,
                "{set_name}\t{what}\t{:.2}\t{:.3}",
                count(*n) / 4.0,
                usd / 4.0
            );
        }
        let mut events: Vec<_> = events.into_iter().collect();
        events.sort_by(|a, b| b.1 .1.abs().total_cmp(&a.1 .1.abs()));
        for ((coin, sd, t_in), (grids, usd, i)) in events.into_iter().take(10) {
            let (Some(l), Some(Some(s))) = (c.lots.get(i), of.get(i)) else {
                continue;
            };
            let _ = writeln!(
                top,
                "{set_name}\t{}\t{coin}\t{sd}\t{grids}\t{:.2}\t{:.3}\t{:.3}\t{}\t{}",
                when(t_in),
                usd / 4.0,
                100.0 * l.net,
                100.0 * s.net,
                l.t_out - l.t_in,
                s.how
            );
        }
        for (row, name) in ROWS.iter().enumerate() {
            let old = deal(c, &keep, row, limit, &none);
            let new = deal(c, &keep, row, limit, &over);
            let (a, b): (Stats, Stats) = (money::stats(c, &old), money::stats(c, &new));
            let (was, is) = (addresses(&old), addresses(&new));
            let false_wins = new
                .iter()
                .filter(|t| {
                    t.l.net > 0.0
                        && c.of(t.l)
                            .is_some_and(|i| over.get(i).copied().flatten().is_some())
                })
                .count();
            let _ = writeln!(
                money_text,
                "{set_name}\t{name}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}",
                a.usd,
                b.usd,
                b.usd - a.usd,
                a.fall,
                b.fall,
                a.trades,
                b.trades,
                count(is.difference(&was).count()) / 4.0,
                count(was.difference(&is).count()) / 4.0,
                a.won,
                b.won,
                count(false_wins) / 4.0
            );
        }
    }
    ensure!(!stood.is_empty(), "no standing lot");
    Ok(vec![
        ("stood-count.tsv", counts),
        ("stood-top.tsv", top),
        ("stood-money.tsv", money_text),
    ])
}
