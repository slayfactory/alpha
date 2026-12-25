//! Who leads: coin by coin, the spot venue whose own move since the last row's moment foretells the next index row with the least error, on the rows
//! where all the coin's venues are heard; beside it the sum, and the venue of the larger turnover of the day before (the venues' public day candles).

use super::{Args, Source, DAY_MS, HOUR_MS};
use anyhow::Result;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;

/// The newest trade used: at 950 ms before the stamp (the moment of the forecast), then at the row's own moment and 250 and 500 ms before it (who
/// moves first), here as ms before the row's moment.
fn earlier(lag: i64) -> [i64; 4] {
    [950 - lag, 0, 250, 500]
}
const COLUMNS: usize = 4;
/// A coin is judged from this many rows of 0.3 % and more.
const LEAST_BIG: u64 = 30;

/// (venue, symbol) -> day number -> quote turnover.
pub type Turnover = HashMap<(String, String), BTreeMap<i64, f64>>;

pub fn turnover(a: &Args) -> Result<Turnover> {
    let mut out = Turnover::new();
    for line in std::fs::read_to_string(a.work.join("klines.tsv"))?.lines() {
        let Some((venue, sym)) = line.split_once('\t') else {
            continue;
        };
        let Ok(raw) = std::fs::read(
            a.work
                .join("klines")
                .join(venue)
                .join(format!("{sym}.json")),
        ) else {
            continue;
        };
        let Ok(j) = serde_json::from_slice::<serde_json::Value>(&raw) else {
            continue;
        };
        // the list of candles, the column of the open time and of the quote turnover
        let (list, value) = match venue {
            "binance_spot" => (&j, 7),
            "okx_spot" => (&j["data"], 7),
            "bybit_spot" => (&j["result"]["list"], 6),
            "bitget_spot" => (&j["data"], 6),
            "gate" => (&j, 1),
            "kucoin" => (&j["data"], 6),
            _ => continue,
        };
        let num = |v: &serde_json::Value| {
            v.as_f64()
                .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
        };
        let mut days = BTreeMap::new();
        for c in list.as_array().map(Vec::as_slice).unwrap_or_default() {
            let (Some(t), Some(q)) = (num(&c[0]), num(&c[value])) else {
                continue;
            };
            let t = t as i64;
            // seconds or ms
            let t = if t < 100_000_000_000 { t * 1000 } else { t };
            days.insert(t.div_euclid(DAY_MS), q);
        }
        out.insert((venue.into(), sym.into()), days);
    }
    Ok(out)
}

pub struct Lead {
    coin: String,
    /// the venue of each tape: one venue may have two (the main pair and a cross pair)
    venues: Vec<String>,
    cross: Vec<bool>,
    pub n: u64,
    lag: i64,
    big: u64,
    moves: f64,
    /// [ahead][venue] then the sum
    err: Vec<Vec<f64>>,
    /// the same on the rows of 0.3 % and more
    err_big: Vec<Vec<f64>>,
    moves_big: f64,
    /// mean quote turnover of the day before the coin's blow hours, by venue (NaN = no candle)
    turn: Vec<f64>,
}

impl Lead {
    pub fn new(coin: &str, tapes: Vec<(String, bool)>, lag: i64) -> Lead {
        let (venues, cross): (Vec<String>, Vec<bool>) = tapes.into_iter().unzip();
        let n = venues.len() + 1;
        Lead {
            coin: coin.into(),
            venues,
            cross,
            n: 0,
            lag,
            big: 0,
            moves: 0.0,
            err: vec![vec![0.0; n]; COLUMNS],
            err_big: vec![vec![0.0; n]; COLUMNS],
            moves_big: 0.0,
            turn: Vec::new(),
        }
    }

    /// `base` = the last row's moment, `t` = the stamp of the row foretold.
    #[allow(
        clippy::too_many_arguments,
        reason = "one row foretold: the tapes, the core with its weights, two moments and two index values, each from another place of the one caller"
    )]
    pub fn row(
        &mut self,
        px: &[&Vec<(i64, f64)>],
        core: &[usize],
        weight: &[f64],
        t: i64,
        base: i64,
        idx: f64,
        pidx: f64,
    ) {
        let last = |k: usize, at: i64| {
            let s = px[k];
            let i = s.partition_point(|x| x.0 <= at);
            i.checked_sub(1)
                .filter(|&i| at - s[i].0 <= 10_000)
                .map(|i| s[i].1)
        };
        let Some(p0) = core
            .iter()
            .map(|&k| last(k, base))
            .collect::<Option<Vec<f64>>>()
        else {
            return;
        };
        let moved = (idx - pidx).abs() / pidx;
        let big = moved >= 0.003;
        self.n += 1;
        self.big += u64::from(big);
        self.moves += moved;
        if big {
            self.moves_big += moved;
        }
        for (a, ahead) in earlier(self.lag).into_iter().enumerate() {
            let (mut sum, mut w) = (0.0, 0.0);
            for (i, &k) in core.iter().enumerate() {
                let known = t - self.lag - ahead;
                let r = if known > base {
                    last(k, known).map_or(0.0, |p| p / p0[i] - 1.0)
                } else {
                    0.0
                };
                let e = (pidx * (1.0 + r) - idx).abs() / pidx;
                self.err[a][i] += e;
                if big {
                    self.err_big[a][i] += e;
                }
                sum += weight[i] * r;
                w += weight[i];
            }
            let e = (pidx * (1.0 + sum / w) - idx).abs() / pidx;
            self.err[a][core.len()] += e;
            if big {
                self.err_big[a][core.len()] += e;
            }
        }
    }

    pub fn turnover(&mut self, turn: &Turnover, list: &[Source], hours: &[i64]) {
        let days: BTreeSet<i64> = hours.iter().map(|h| h * HOUR_MS / DAY_MS - 1).collect();
        self.turn = self
            .venues
            .iter()
            .zip(&self.cross)
            .map(|(v, &cross)| {
                // the main pair's turnover: a cross pair's is in another coin and not comparable
                if cross {
                    return f64::NAN;
                }
                let main = list.iter().find(|s| s.venue == *v && s.leg.is_none());
                let Some(c) = main.and_then(|s| turn.get(&(v.clone(), s.vsym.clone()))) else {
                    return f64::NAN;
                };
                let have: Vec<f64> = days.iter().filter_map(|d| c.get(d).copied()).collect();
                if have.is_empty() {
                    f64::NAN
                } else {
                    have.iter().sum::<f64>() / have.len() as f64
                }
            })
            .collect();
    }

    /// The venues of the coin, each once.
    fn distinct(&self) -> BTreeSet<&str> {
        self.venues.iter().map(String::as_str).collect()
    }

    /// The tape of the larger turnover, when every venue of the coin has a turnover.
    fn top(&self) -> Option<usize> {
        let finite = |i: usize| self.turn.get(i).is_some_and(|x| x.is_finite());
        let known: BTreeSet<&str> = (0..self.venues.len())
            .filter(|&i| finite(i))
            .map(|i| self.venues[i].as_str())
            .collect();
        if known != self.distinct() {
            return None;
        }
        (0..self.venues.len())
            .filter(|&i| finite(i))
            .max_by(|&x, &y| self.turn[x].total_cmp(&self.turn[y]))
    }

    fn skill(&self, a: usize, i: usize) -> f64 {
        1.0 - self.err[a][i] / self.moves
    }

    /// Best by the rows that moved (`big`) or by all rows. All rows reward a venue that trades rarely: it says "no change" and the index mostly does.
    fn best(&self, a: usize, big: bool) -> usize {
        let e = if big { &self.err_big } else { &self.err };
        (0..self.venues.len())
            .min_by(|&x, &y| e[a][x].total_cmp(&e[a][y]))
            .unwrap_or(0)
    }

    fn skill_big(&self, a: usize, i: usize) -> f64 {
        1.0 - self.err_big[a][i] / self.moves_big
    }
}

/// The leaders over the judged coins, by the venue's name: a venue with two tapes counts once a coin.
#[derive(Default)]
struct Count<'a> {
    /// venue -> (coins it is on, coins it is the best of, coins it has the larger turnover of)
    by: BTreeMap<&'a str, (usize, usize, usize)>,
    top_known: usize,
    top_best: usize,
    /// the sum of 1 / venues of the coin over `top_known`
    chance: f64,
    sum_beats: usize,
    skill_sum: f64,
    skill_best: f64,
    skill_top: f64,
}

fn count<'a>(judged: &[&'a Lead], a: usize, big: bool) -> Count<'a> {
    let mut c = Count::default();
    for &l in judged {
        let skill = |i: usize| {
            if big {
                l.skill_big(a, i)
            } else {
                l.skill(a, i)
            }
        };
        let venues = l.distinct();
        for &v in &venues {
            c.by.entry(v).or_default().0 += 1;
        }
        let best = l.best(a, big);
        c.by.entry(&l.venues[best]).or_default().1 += 1;
        c.sum_beats += usize::from(skill(l.venues.len()) > skill(best));
        c.skill_sum += skill(l.venues.len());
        c.skill_best += skill(best);
        if let Some(top) = l.top() {
            c.by.entry(&l.venues[top]).or_default().2 += 1;
            c.top_known += 1;
            c.top_best += usize::from(l.venues[top] == l.venues[best]);
            c.chance += 1.0 / venues.len() as f64;
            c.skill_top += skill(top);
        }
    }
    c
}

pub fn write(out: &Path, leads: &mut [Lead]) -> Result<()> {
    leads.sort_by(|a, b| a.coin.cmp(&b.coin));
    let mut t = String::from("coin\trows\trows 0.3 %+\tvenue (turnover $ of the day before): skill on rows 0.3 %+ with trades to stamp - 950 / the row's moment / 250 ms earlier / 500 ms earlier; skill on all rows at 950\tsum: the same\tbest on rows 0.3 %+ at 950\tlargest turnover\n");
    for l in leads.iter() {
        let one = |i: usize| {
            format!(
                "{:.3} / {:.3} / {:.3} / {:.3}; {:.3}",
                l.skill_big(0, i),
                l.skill_big(1, i),
                l.skill_big(2, i),
                l.skill_big(3, i),
                l.skill(0, i)
            )
        };
        let v: Vec<String> = l
            .venues
            .iter()
            .enumerate()
            .map(|(i, n)| {
                format!(
                    "{n} ({:.0}): {}",
                    l.turn.get(i).copied().unwrap_or(f64::NAN),
                    one(i)
                )
            })
            .collect();
        let top = l.top();
        t.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            l.coin,
            l.n,
            l.big,
            v.join(" | "),
            one(l.venues.len()),
            l.venues.get(l.best(0, true)).map_or("-", String::as_str),
            top.map_or("-", |i| l.venues[i].as_str())
        ));
    }
    std::fs::write(out.join("leaders-coins.tsv"), t)?;
    let mut t = String::new();
    let judged: Vec<&Lead> = leads
        .iter()
        .filter(|l| l.distinct().len() >= 2 && l.big >= LEAST_BIG)
        .collect();
    t.push_str(&format!("coins with two and more spot venues on tape: {}; judged ({LEAST_BIG}+ rows of 0.3 %): {}\n", leads.iter().filter(|l| l.distinct().len() >= 2).count(), judged.len()));
    for big in [true, false] {
        let lag = leads.first().map_or(0, |l| l.lag);
        for (a, ahead) in earlier(lag).into_iter().enumerate() {
            let c = count(&judged, a, big);
            let n = judged.len() as f64;
            t.push_str(&format!(
                "\n{} trades up to {} ms before the stamp\n",
                if big {
                    "rows of 0.3 % and more;"
                } else {
                    "all rows;"
                },
                ahead + lag
            ));
            t.push_str(&format!("  the best single venue is the one of the larger turnover of the day before: {} of {} coins (chance {:.0})\n", c.top_best, c.top_known, c.chance));
            t.push_str(&format!(
                "  the weighted sum beats the best single venue: {} of {}\n",
                c.sum_beats,
                judged.len()
            ));
            t.push_str(&format!("  mean skill over coins: sum {:.3}, best single (chosen with hindsight) {:.3}, the larger-turnover venue {:.3}\n", c.skill_sum / n, c.skill_best / n, c.skill_top / c.top_known as f64));
            t.push_str(
                "  venue: coins it is on, coins it is best of, coins it has the larger turnover of\n",
            );
            for (v, (on, best, top)) in &c.by {
                t.push_str(&format!("    {v}: {on}, {best}, {top}\n"));
            }
        }
    }
    std::fs::write(out.join("leaders.txt"), t)?;
    Ok(())
}

#[cfg(test)]
#[path = "leaders_tests.rs"]
mod tests;
