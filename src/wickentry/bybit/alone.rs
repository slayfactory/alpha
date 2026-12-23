//! TK-1125, H-527 / PS-1530: Bybit's blows where Binance was silent. A lot of the stored run of H-511 stage 2 is taken only if Binance had no blow of the
//! rule in its coin and side from 60 s to 60 ms before Bybit's send; the taken set is replayed on one 500 $ deposit a grid. No engine run.
//!
//! The send = the arrival of the entry order (`t_order_ms`) less its flight. Binance's blows = `blow-orders.tsv` of the base run (cell 1504, filled or
//! not; the coin selector's blows). Beside it, a check from Binance's own tape: a 5 % move of the rule's definition in the window, selector or not.

use super::blind::{around, MOST_THREADS};
use super::fetch::{pool, symbols_of};
use super::venue::{read_lots, VLot, FIRST_DAY, GRIDS, LAST_DAY, PHASES};
use super::venue_read::{
    band, beside, binance_lots, days_in, in_period, px_of, read_prices, row_of, set_row, taken, Px,
    Row, DAY_MS, DEC1, NOV1, SET_HEAD,
};
use crate::wickentry::otherex::table::{get, text, Table};
use crate::wickwalk::num::{f64_from_i64, f64_from_usize};
use crate::wickwalk::tape::CoinTape;
use anyhow::{ensure, Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

/// The rule's own quiet time of a side.
const QUIET_MS: i64 = 60_000;
/// The way of the news between the exchanges, with a reserve; 0 and 200 beside.
const NEWS_MS: i64 = 60;
const NEWS_BESIDE: [i64; 2] = [0, 200];
/// `bf` of the stored run.
const FLIGHT_MS: i64 = 4;
const BLOW_FROM: f64 = 0.05;
/// Prints read before the window, for the reference print.
const PAD_MS: i64 = 62_000;
const HAND: usize = 3;

#[derive(clap::Args, Debug)]
pub struct AloneArgs {
    #[arg(long)]
    pub lots: PathBuf,
    #[arg(long)]
    pub prices: PathBuf,
    /// Binance's base run of the same rule: `run-db/`, `flight-run-db/all-deposit-lots.tsv`, `ctx-db/<month>/ticks.tsv`
    #[arg(long)]
    pub binance: PathBuf,
    #[arg(long)]
    pub symbols: PathBuf,
    /// Binance's tick store (the check row)
    #[arg(long)]
    pub binance_root: PathBuf,
    #[arg(long)]
    pub out: PathBuf,
    #[arg(long, default_value_t = 4)]
    pub threads: usize,
}

/// Binance's blows by coin (Binance's name) and side, ascending.
type Blows = HashMap<(String, i8), BTreeSet<i64>>;

/// The newest blow known at `send`: from `QUIET_MS` to `news` before it.
fn known(of: Option<&BTreeSet<i64>>, send: i64, news: i64) -> Option<i64> {
    of?.range(send - QUIET_MS..=send - news)
        .next_back()
        .copied()
}

/// What the row "without a Binance lot within 60 s" did with a lot, given the entry times of the Binance lots within 60 s of its own.
fn old_row(near: &[i64], send: i64) -> &'static str {
    if near.is_empty() {
        "kept"
    } else if near.iter().all(|&t| t > send - NEWS_MS) {
        "removed by a later Binance lot only"
    } else if near.iter().all(|&t| t <= send - NEWS_MS) {
        "removed by a Binance lot known at the send"
    } else {
        "removed, lots on both sides"
    }
}

fn binance_blows(dir: &Path) -> Result<Blows> {
    let mut out: Blows = HashMap::new();
    for g in PHASES {
        let t = Table::read(&dir.join(format!("run-db/p{g}/blow-orders.tsv")))?;
        let [cell, coin, sd, at] = t.places(["cell", "coin", "sd", "t_blow_ms"])?;
        for r in &t.rows {
            if get::<u32>(r, cell)? == 1504 {
                out.entry((text(r, coin)?.into(), get(r, sd)?))
                    .or_default()
                    .insert(get(r, at)?);
            }
        }
    }
    Ok(out)
}

/// For each ask (Binance coin, side, send): did Binance's tape move 5 % in the window; `None` = no print of the coin there.
fn tape_moves(
    root: &Path,
    asks: &BTreeSet<(String, i8, i64)>,
    threads: usize,
) -> Result<HashMap<(String, i8, i64), Option<bool>>> {
    let mut by: BTreeMap<&str, Vec<(i64, i8)>> = BTreeMap::new();
    for (coin, sd, send) in asks {
        by.entry(coin.as_str()).or_default().push((*send, *sd));
    }
    let by: Vec<(&str, Vec<(i64, i8)>)> = by.into_iter().collect();
    let done = pool(by.len(), threads, |k, _| {
        let (coin, of) = by.get(k).context("no coin")?;
        let mut of = of.clone();
        of.sort_unstable();
        let mut tape = CoinTape::with_last_day(root, coin, LAST_DAY);
        Ok(of
            .iter()
            .map(|&(send, sd)| {
                let (from, to) = (send - QUIET_MS, send - NEWS_MS);
                let sl = tape.slice((from - PAD_MS).max(FIRST_DAY * DAY_MS), to + 1, send);
                let p: Vec<f64> = sl.pe8.iter().map(|&x| f64_from_i64(x) / 1e8).collect();
                let moved = around(&sl.t, &p, f64::from(sd), from, to, send)
                    .is_some_and(|a| a.max_move >= BLOW_FROM);
                (
                    ((*coin).to_string(), sd, send),
                    (!sl.t.is_empty()).then_some(moved),
                )
            })
            .collect::<Vec<_>>())
    })?;
    Ok(done.into_iter().flatten().collect())
}

/// One lot with what the rule knew of it.
struct Seen {
    name: String,
    send: i64,
    /// the refusing blow at 60 ms
    blow: Option<i64>,
    /// refused at the other ways of news
    beside: [bool; 2],
    tape: Option<bool>,
    old: &'static str,
}

fn period_cuts() -> [(&'static str, Vec<i64>); 4] {
    [
        ("October", days_in(&|d| d < NOV1)),
        ("November", days_in(&|d| (NOV1..DEC1).contains(&d))),
        ("December 1-18", days_in(&|d| d >= DEC1)),
        (
            "the 49 days beside November",
            days_in(&|d| !(NOV1..DEC1).contains(&d)),
        ),
    ]
}

fn within(days: &[i64], t: i64) -> bool {
    days.binary_search(&t.div_euclid(DAY_MS)).is_ok()
}

/// A row over the lots `keep` offers in `days`: all of them filled, the deposit replayed on them alone.
fn cut(name: &str, rows: &[Row], keep: &dyn Fn(usize, &Row) -> bool, days: &[i64]) -> String {
    let place: HashMap<*const Row, usize> = rows
        .iter()
        .enumerate()
        .map(|(i, x)| (std::ptr::from_ref(x), i))
        .collect();
    let at = |x: &Row| place.get(&std::ptr::from_ref(x)).copied().unwrap_or(0);
    let offered = |x: &Row| keep(at(x), x);
    let money: Vec<&Row> = taken(rows, &offered)
        .into_iter()
        .filter(|x| within(days, x.t_in))
        .collect();
    let filled: Vec<&Row> = rows
        .iter()
        .filter(|x| offered(x) && within(days, x.t_in))
        .collect();
    set_row(name, &filled, &money, days)
}

fn mean_r(set: &[&Row]) -> f64 {
    set.iter().map(|x| x.r()).sum::<f64>() / f64_from_usize(set.len())
}

pub fn run(a: &AloneArgs) -> Result<()> {
    fs::create_dir_all(&a.out)?;
    let lots = read_lots(&a.lots)?;
    ensure!(
        lots.iter()
            .all(|l| l.coin != "LYNUSDT" && in_period(l.t_in)),
        "a lot of LYNUSDT or outside the period"
    );
    let prices = read_prices(&a.prices)?;
    ensure!(prices.len() == lots.len(), "prices and lots differ");
    let px: Vec<Px> = lots
        .iter()
        .map(|l| px_of(&prices, l))
        .collect::<Result<_>>()?;
    let priced = |of: fn(&Px) -> Option<f64>| -> Result<Vec<Row>> {
        lots.iter()
            .zip(&px)
            .map(|(l, p)| row_of(l, of(p).unwrap_or(p.book), l.size))
            .collect()
    };
    let rows = priced(|p| Some(p.book))?;

    let symbols = symbols_of(&a.symbols)?;
    let blows = binance_blows(&a.binance)?;
    let bn_all = binance_lots(&a.binance)?;
    let mut bn_at: HashMap<(u32, &str, i8), Vec<i64>> = HashMap::new();
    for x in &bn_all {
        bn_at
            .entry((x.grid, x.coin.as_str(), x.sd))
            .or_default()
            .push(x.t_in);
    }
    let send_of = |l: &VLot| l.t_order - FLIGHT_MS;
    let name_of = |l: &VLot| symbols.get(&l.coin).cloned().unwrap_or_default();
    let asks: BTreeSet<(String, i8, i64)> = lots
        .iter()
        .map(|l| (name_of(l), l.sd, send_of(l)))
        .collect();
    let threads = a.threads.clamp(1, MOST_THREADS);
    let moves = tape_moves(&a.binance_root, &asks, threads)?;

    let seen: Vec<Seen> = lots
        .iter()
        .zip(&rows)
        .map(|(l, x)| {
            let (name, send) = (name_of(l), send_of(l));
            ensure!(
                send >= l.t_blow,
                "{} at {}: a send before its blow",
                l.coin,
                l.t_in
            );
            let of = blows.get(&(name.clone(), l.sd));
            let near: Vec<i64> = bn_at
                .get(&(x.grid, name.as_str(), l.sd))
                .into_iter()
                .flatten()
                .copied()
                .filter(|&t| (t - l.t_in).abs() <= QUIET_MS)
                .collect();
            Ok(Seen {
                blow: known(of, send, NEWS_MS),
                beside: NEWS_BESIDE.map(|n| known(of, send, n).is_some()),
                tape: moves.get(&(name.clone(), l.sd, send)).copied().flatten(),
                old: old_row(&near, send),
                name,
                send,
            })
        })
        .collect::<Result<_>>()?;
    let seen_at = |i: usize| seen.get(i);
    let alone = |i: usize| seen_at(i).is_some_and(|s| s.blow.is_none());
    let refused = |i: usize| seen_at(i).is_some_and(|s| s.blow.is_some());
    let violations = seen
        .iter()
        .filter(|s| s.blow.is_some_and(|b| b + NEWS_MS > s.send))
        .count();

    let all_days = days_in(&|_| true);
    let all = all_days.as_slice();
    let periods = period_cuts();
    let rest = periods.last().context("periods")?.1.as_slice();
    let spans: [(&str, &[i64]); 2] = [("79 days", all), ("49 days", rest)];

    let mut out = String::from(SET_HEAD);
    out += &cut("rule: fine", &rows, &|i, x| x.fine && alone(i), all);
    out += &cut("rule: every contract", &rows, &|i, _| alone(i), all);
    out += &cut("rule: coarse step", &rows, &|i, x| !x.fine && alone(i), all);
    out += &cut("refused: fine", &rows, &|i, x| x.fine && refused(i), all);
    out += &cut("refused: every contract", &rows, &|i, _| refused(i), all);
    out += &cut("all lots (stage 2): fine", &rows, &|_, x| x.fine, all);
    out += &cut(
        "all lots (stage 2): every contract",
        &rows,
        &|_, _| true,
        all,
    );
    for (name, days) in &periods {
        out += &cut(
            &format!("rule: fine: {name}"),
            &rows,
            &|i, x| x.fine && alone(i),
            days,
        );
        out += &cut(
            &format!("rule: every contract: {name}"),
            &rows,
            &|i, _| alone(i),
            days,
        );
        out += &cut(
            &format!("refused: fine: {name}"),
            &rows,
            &|i, x| x.fine && refused(i),
            days,
        );
    }
    let others: [(&str, fn(&Px) -> Option<f64>); 3] = [
        ("the last state alone", |p| p.last),
        ("the first state after alone", |p| p.first),
        ("PS-1513's print rule", |p| p.print),
    ];
    for (price, of) in others {
        let v = priced(of)?;
        for (span, days) in spans {
            out += &cut(
                &format!("rule: fine, {span}, price: {price}"),
                &v,
                &|i, x| x.fine && alone(i),
                days,
            );
        }
    }
    // the coin with the most $ of the deposit's fine lots under the rule
    let place: HashMap<*const Row, usize> = rows
        .iter()
        .enumerate()
        .map(|(i, x)| (std::ptr::from_ref(x), i))
        .collect();
    let ruled = |x: &Row| alone(place.get(&std::ptr::from_ref(x)).copied().unwrap_or(0));
    let mut by_coin: BTreeMap<&str, f64> = BTreeMap::new();
    for x in taken(&rows, &|x| x.fine && ruled(x)) {
        *by_coin.entry(x.coin.as_str()).or_default() += x.usd;
    }
    let best = by_coin
        .iter()
        .max_by(|a, b| a.1.total_cmp(b.1))
        .map(|x| (x.0.to_string(), *x.1 / GRIDS))
        .context("no lots")?;
    for (span, days) in spans {
        out += &cut(
            &format!("rule: fine, {span}, without {}", best.0),
            &rows,
            &|i, x| x.fine && alone(i) && x.coin != best.0,
            days,
        );
    }
    for (k, news) in NEWS_BESIDE.iter().enumerate() {
        for (span, days) in spans {
            out += &cut(
                &format!("rule at {news} ms: fine, {span}"),
                &rows,
                &|i, x| x.fine && seen_at(i).is_some_and(|s| s.beside.get(k) == Some(&false)),
                days,
            );
        }
    }
    let silent_tape = |i: usize| seen_at(i).is_some_and(|s| s.tape != Some(true));
    for (span, days) in spans {
        out += &cut(
            &format!("check, Binance's tape, selector or not: taken, fine, {span}"),
            &rows,
            &|i, x| x.fine && silent_tape(i),
            days,
        );
        out += &cut(
            &format!("check, Binance's tape, selector or not: refused, fine, {span}"),
            &rows,
            &|i, x| x.fine && !silent_tape(i),
            days,
        );
    }
    // a coin without a print on Binance there is silent by absence; and the taken lots whose Binance blow was too late to be known
    let listed = |i: usize| seen_at(i).is_some_and(|s| s.tape.is_some());
    let late = |i: usize| alone(i) && seen_at(i).is_some_and(|s| s.beside[0]);
    for (span, days) in spans {
        out += &cut(
            &format!("rule: every contract, {span}, without lots with no Binance print"),
            &rows,
            &|i, _| alone(i) && listed(i),
            days,
        );
        out += &cut(
            &format!("taken: fine, {span}, with a Binance blow under 60 ms before the send"),
            &rows,
            &|i, x| x.fine && late(i),
            days,
        );
    }
    fs::write(a.out.join("rows.tsv"), &out)?;

    // beside Binance, and the reading
    let mut two = String::from(
        "book\tset\tusd\tpct\tdd_usd\tdd_pct\tsharpe\tworst_day_usd\tworst_day_pct\tpct_at_binance_dd\tworst_day_pct_at_binance_dd\n",
    );
    for (book, fine) in [("fine", true), ("every", false)] {
        let bn = taken(&bn_all, &|x| !fine || x.fine);
        let by = taken(&rows, &|x| (!fine || x.fine) && ruled(x));
        for (span, days) in spans {
            let bn_in: Vec<&Row> = bn
                .iter()
                .copied()
                .filter(|x| within(days, x.t_in))
                .collect();
            let by_in: Vec<&Row> = by
                .iter()
                .copied()
                .filter(|x| within(days, x.t_in))
                .collect();
            two += &beside(&format!("{book}, {span}"), &bn_in, &by_in, days);
        }
    }
    fs::write(a.out.join("beside.tsv"), &two)?;

    // what the old row had removed
    let mut old = String::from("book\told_row\trule\tlots\tmean_r\tusd\n");
    for (book, fine) in [("fine", true), ("every", false)] {
        for class in [
            "kept",
            "removed by a later Binance lot only",
            "removed by a Binance lot known at the send",
            "removed, lots on both sides",
        ] {
            for (word, want) in [("taken", false), ("refused", true)] {
                let set: Vec<&Row> = rows
                    .iter()
                    .enumerate()
                    .filter(|(i, x)| {
                        (!fine || x.fine)
                            && seen_at(*i).is_some_and(|s| s.old == class)
                            && refused(*i) == want
                    })
                    .map(|x| x.1)
                    .collect();
                writeln!(
                    old,
                    "{book}\t{class}\t{word}\t{:.2}\t{:.4}\t{:.2}",
                    f64_from_usize(set.len()) / GRIDS,
                    mean_r(&set),
                    set.iter().map(|x| x.usd).sum::<f64>() / GRIDS
                )?;
            }
        }
    }
    fs::write(a.out.join("old.tsv"), &old)?;

    // per lot, and three taken and three refused by hand (grid 0, the first in time with a Binance blow of the coin and side within 10 minutes)
    let head = "phase\tcoin\tbinance\tpos\tlot\tsd\tt_blow_ms\tsend_ms\tt_in_ms\tfine\tr\ttaken\tbn_blow_known_ms\tbn_blow_before_ms\tbn_blow_after_ms\ttape_move\told_row\n";
    let mut per = String::from(head);
    let mut hand = String::from(head);
    let mut order: Vec<usize> = (0..lots.len()).collect();
    order.sort_by_key(|&i| lots.get(i).map_or(0, |l| l.t_in));
    let (mut kept, mut left) = (0, 0);
    let text_of = |t: Option<i64>| t.map_or(String::from("-"), |t| t.to_string());
    for i in order {
        let (Some(l), Some(x), Some(s)) = (lots.get(i), rows.get(i), seen.get(i)) else {
            continue;
        };
        let of = blows.get(&(s.name.clone(), l.sd));
        let before = of.and_then(|b| b.range(..=s.send).next_back().copied());
        let after = of.and_then(|b| b.range(s.send + 1..).next().copied());
        let line = format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.4}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            x.grid,
            x.coin,
            s.name,
            x.pos,
            x.lot,
            x.sd,
            l.t_blow,
            s.send,
            x.t_in,
            u8::from(x.fine),
            x.r(),
            u8::from(s.blow.is_none()),
            text_of(s.blow),
            text_of(before),
            text_of(after),
            s.tape.map_or("-", |m| if m { "1" } else { "0" }),
            s.old
        );
        per += &line;
        let near = before.is_some_and(|b| s.send - b <= 600_000)
            || after.is_some_and(|b| b - s.send <= 600_000);
        let count = if s.blow.is_none() {
            &mut kept
        } else {
            &mut left
        };
        if x.grid == 0 && x.fine && near && *count < HAND {
            *count += 1;
            hand += &line;
        }
    }
    fs::write(a.out.join("lots-read.tsv"), per)?;
    fs::write(a.out.join("hand.tsv"), &hand)?;

    let set: Vec<&Row> = rows
        .iter()
        .enumerate()
        .filter(|(i, x)| x.fine && alone(*i) && within(rest, x.t_in))
        .map(|x| x.1)
        .collect();
    let (r, lo, hi) = band(&set, rest);
    let mut counts = String::new();
    writeln!(
        counts,
        "lots\t{}\nrefused\t{}\nrefused_at_0ms\t{}\nrefused_at_200ms\t{}\nrefused_by_the_tape_check\t{}\nlots_without_a_binance_tape\t{}\nlook_ahead_violations\t{violations}\nbest_coin\t{}\t{:.2}\n49_days_fine_mean_r\t{r:.4}\t{lo:.4}\t{hi:.4}",
        lots.len(),
        seen.iter().filter(|s| s.blow.is_some()).count(),
        seen.iter().filter(|s| s.beside[0]).count(),
        seen.iter().filter(|s| s.beside[1]).count(),
        seen.iter().filter(|s| s.tape == Some(true)).count(),
        seen.iter().filter(|s| s.tape.is_none()).count(),
        best.0,
        best.1
    )?;
    fs::write(a.out.join("counts.tsv"), &counts)?;
    print!("{counts}\n{out}\n{two}\n{old}\n{hand}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_blow_is_known_from_60_s_to_the_way_of_news_before_the_send() {
        let send = 1_000_000;
        let one = |t: i64| BTreeSet::from([t]);
        assert_eq!(known(Some(&one(send - 60_000)), send, 60), Some(940_000));
        assert_eq!(known(Some(&one(send - 60_001)), send, 60), None);
        assert_eq!(known(Some(&one(send - 60)), send, 60), Some(999_940));
        assert_eq!(known(Some(&one(send - 59)), send, 60), None);
        assert_eq!(known(Some(&one(send - 59)), send, 0), Some(999_941));
        assert_eq!(known(Some(&one(send + 1)), send, 0), None);
        assert_eq!(known(None, send, 0), None);
    }

    #[test]
    fn the_old_rows_forward_half_is_a_lot_that_came_too_late_to_be_known() {
        assert_eq!(old_row(&[], 1_000), "kept");
        assert_eq!(
            old_row(&[950], 1_000),
            "removed by a later Binance lot only"
        );
        assert_eq!(
            old_row(&[940], 1_000),
            "removed by a Binance lot known at the send"
        );
        assert_eq!(old_row(&[940, 2_000], 1_000), "removed, lots on both sides");
    }
}
