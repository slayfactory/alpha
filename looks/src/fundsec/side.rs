//! Two counts beside the order: the settlement moment (when the coins of one stamp jump, and what is left for a late coin), and the
//! sale after the stamp as an account (what it pays if the position is charged the rate and if it is not). No choice comes from them.

use super::run::Out;
use super::sim::{market_entry, market_exit, Tape, TAKER};
use super::Args;
use alpha::wickwalk::num::{f64_from_i64, f64_from_usize, usize_from_f64};
use anyhow::Result;
use std::collections::BTreeMap;
use std::fs;

/// a coin has jumped once the price is this share of the rate away
const JUMP: f64 = 0.25;
const LATE_MS: i64 = 20;

/// One coin at one stamp: the prints around it and when it jumped.
pub struct Jump {
    pub coin: usize,
    pub rate: f64,
    pub t: i64,
    pub dir: i64,
    pub at: Option<i64>,
    pub tape: Tape,
}

pub struct Sale {
    pub coin: usize,
    pub t: i64,
    pub rate: f64,
    /// % after two taker fees, sent at T + 4 and T + 100 ms, out 500 ms later, never charged
    pub never: [f64; 2],
    /// the payment the position owes if it is charged, %
    pub charge: f64,
}

pub fn jump(tape: &Tape, coin: usize, t: i64, rate: f64, reference: i64, out: &mut Out) {
    let dir = if rate < 0.0 { -1 } else { 1 };
    let mut small = Tape::default();
    let from = tape.at_or_after(t - 100).saturating_sub(1);
    for (j, (p_t, p, v)) in (from..).zip(tape.from(from)) {
        if p_t > t + 3_000 {
            break;
        }
        small.push(p_t, p, v, tape.seller.get(j) == Some(&true));
    }
    let at = small
        .from(small.at_or_after(t))
        .take_while(|x| x.0 <= t + 2_000)
        .find(|x| {
            f64_from_i64(dir) * (f64_from_i64(x.1) / f64_from_i64(reference) - 1.0)
                >= JUMP * rate.abs()
        })
        .map(|x| x.0 - t);
    out.moments.push(Jump {
        coin,
        rate,
        t,
        dir,
        at,
        tape: small,
    });
}

/// The sale with the move: sent at `send`, out 500 ms later.
fn round_trip(tape: &Tape, send: i64, dir: i64) -> Option<(i64, i64)> {
    let entry = market_entry(tape, send + 4, dir)?;
    let out = market_exit(tape, send + 504, dir)?;
    Some((entry, out))
}

fn gain(dir: i64, from: i64, to: i64) -> f64 {
    f64_from_i64(dir) * (f64_from_i64(to - from) / f64_from_i64(from)) * 100.0
}

pub fn sale(tape: &Tape, coin: usize, t: i64, rate: f64, paid: f64, out: &mut Out) {
    let dir = if rate < 0.0 { -1 } else { 1 };
    let mut never = [0.0; 2];
    for (slot, send) in never.iter_mut().zip([4, 100]) {
        let Some((entry, last)) = round_trip(tape, t + send, dir) else {
            return;
        };
        *slot = gain(dir, entry, last) - 2.0 * TAKER;
    }
    out.sales.push(Sale {
        coin,
        t,
        rate: rate.abs(),
        never,
        charge: f64_from_i64(dir) * paid * 100.0,
    });
}

/// The value at share `q` of a sorted list.
fn quantile(v: &[i64], q: f64) -> i64 {
    let i = usize_from_f64(f64_from_usize(v.len().saturating_sub(1)) * q);
    v.get(i).copied().unwrap_or(0)
}

#[derive(Default)]
struct Group {
    s: Vec<i64>,
    spread: Vec<i64>,
    with_late: usize,
    coins: usize,
    late: usize,
    left: f64,
    net: f64,
    net_n: usize,
    /// every coin of the stamp that had not jumped 4 ms after the first one (known at that moment)
    waiting_n: usize,
    waiting: f64,
    /// coins inside the densest 10 ms
    held: usize,
}

impl Group {
    fn line(&mut self, key: &str) -> String {
        self.s.sort_unstable();
        self.spread.sort_unstable();
        let n = f64_from_usize(self.net_n.max(1));
        format!(
            "{key}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.3}\t{:.3}\t{}\t{:.3}\t{:.3}\n",
            self.s.len(),
            quantile(&self.s, 0.1),
            quantile(&self.s, 0.5),
            quantile(&self.s, 0.9),
            quantile(&self.spread, 0.5),
            self.with_late,
            self.coins,
            self.late,
            self.net_n,
            self.left / n,
            self.net / n,
            self.waiting_n,
            self.waiting / f64_from_usize(self.waiting_n.max(1)),
            f64_from_usize(self.held) / f64_from_usize(self.coins.max(1))
        )
    }
}

const WINDOW_MS: i64 = 10;

/// The start of the densest window of a sorted list and how many it holds.
fn densest(at: &[i64]) -> (i64, usize) {
    at.iter()
        .enumerate()
        .map(|(i, &x)| {
            let held = at
                .iter()
                .skip(i)
                .take_while(|&&y| y <= x + WINDOW_MS)
                .count();
            (x, held)
        })
        .fold((0, 0), |best, c| if c.1 > best.1 { c } else { best })
}

fn keys(t: i64) -> [String; 3] {
    let day = t.div_euclid(super::DAY_MS) - super::D0;
    let month = if day < 31 {
        "2026-10"
    } else if day < 61 {
        "2026-11"
    } else {
        "2026-12"
    };
    let hour = t.rem_euclid(super::DAY_MS) / 3_600_000;
    ["all".into(), month.into(), format!("hour {hour:02}")]
}

fn moments(jumps: &[Jump]) -> String {
    let mut by_stamp: BTreeMap<i64, Vec<&Jump>> = BTreeMap::new();
    for j in jumps {
        by_stamp.entry(j.t).or_default().push(j);
    }
    let mut groups: BTreeMap<String, Group> = BTreeMap::new();
    for (&t, list) in &by_stamp {
        let mut at: Vec<i64> = list.iter().filter_map(|j| j.at).collect();
        if list.len() < 3 || at.len() < 3 {
            continue;
        }
        at.sort_unstable();
        let first = at.first().copied().unwrap_or(0);
        // S: the middle of the 10 ms that hold the most coins' jumps
        let (start, held) = densest(&at);
        let s = quantile(
            &at.iter()
                .copied()
                .filter(|&x| x >= start && x <= start + WINDOW_MS)
                .collect::<Vec<_>>(),
            0.5,
        );
        let last = at.last().copied().unwrap_or(0);
        let late: Vec<&&Jump> = list
            .iter()
            .filter(|j| j.at.is_some_and(|x| x - first >= LATE_MS))
            .collect();
        // an order sent 4 ms after the first coin's jump, at the exchange 4 ms later
        let send = t + first + 4;
        let done: Vec<(f64, f64)> = late
            .iter()
            .filter_map(|j| {
                let (entry, out) = round_trip(&j.tape, send, j.dir)?;
                let (_, second) = j.tape.last_le(t + 1_000)?;
                Some((
                    gain(j.dir, entry, second),
                    gain(j.dir, entry, out) - 2.0 * TAKER,
                ))
            })
            .collect();
        // the order a trader can send: every coin not seen to jump 4 ms after the first one, whatever it does later
        let waiting: Vec<f64> = list
            .iter()
            .filter(|j| j.at.is_none_or(|x| x > first + 4))
            .filter_map(|j| {
                let (entry, out) = round_trip(&j.tape, send, j.dir)?;
                Some(gain(j.dir, entry, out) - 2.0 * TAKER)
            })
            .collect();
        for key in keys(t) {
            let g = groups.entry(key).or_default();
            g.s.push(s);
            g.held += held;
            g.spread.push(last - first);
            g.with_late += usize::from(!late.is_empty());
            g.coins += at.len();
            g.late += late.len();
            g.net_n += done.len();
            g.left += done.iter().map(|x| x.0).sum::<f64>();
            g.net += done.iter().map(|x| x.1).sum::<f64>();
            g.waiting_n += waiting.len();
            g.waiting += waiting.iter().sum::<f64>();
        }
    }
    let mut out = String::from(
        "group\tstamps\tS_p10_ms\tS_med_ms\tS_p90_ms\tfirst_to_last_med_ms\tstamps_with_late\tcoins_jumped\tlate_coins\tlate_traded\tlate_move_left_to_1s_pct\tlate_net_500ms_pct\tnot_jumped_at_first+4\ttheir_net_500ms_pct\tshare_of_coins_in_the_densest_10ms\n",
    );
    for (key, g) in &mut groups {
        out += &g.line(key);
    }
    out
}

fn sales(rows: &[Sale]) -> String {
    let mut out = String::from(
        "rate_band_pct\tsent_after_ms\tn\tpct_never_charged\twon_never\tpct_always_charged\twon_always\tmean_charge_pct\tshare_charged_at_zero\n",
    );
    for (name, lo, hi) in super::cells::BANDS {
        let v: Vec<&Sale> = rows
            .iter()
            .filter(|s| s.rate * 100.0 >= lo && s.rate * 100.0 < hi)
            .collect();
        if v.is_empty() {
            continue;
        }
        let n = f64_from_usize(v.len());
        for (i, ms) in [4, 100].into_iter().enumerate() {
            let pick = |s: &Sale| s.never.get(i).copied().unwrap_or(0.0);
            let never = v.iter().map(|s| pick(s)).sum::<f64>() / n;
            let always = v.iter().map(|s| pick(s) - s.charge).sum::<f64>() / n;
            let charge = v.iter().map(|s| s.charge).sum::<f64>() / n;
            let won = |f: &dyn Fn(&Sale) -> f64| {
                100.0 * f64_from_usize(v.iter().filter(|s| f(s) > 0.0).count()) / n
            };
            out += &format!(
                "{name}\t{ms}\t{}\t{never:.3}\t{:.0}\t{always:.3}\t{:.0}\t{charge:.3}\t{:.2}\n",
                v.len(),
                won(&pick),
                won(&|s| pick(s) - s.charge),
                never / charge
            );
        }
    }
    out
}

fn each(jumps: &[Jump], coins: &[&str]) -> String {
    let mut out = String::from("coin\tstamp_ms\tpredicted_pct\tjump_ms\n");
    for j in jumps {
        out += &format!(
            "{}\t{}\t{:.4}\t{}\n",
            coins.get(j.coin).copied().unwrap_or(""),
            j.t,
            j.rate * 100.0,
            j.at.map_or_else(String::new, |x| x.to_string())
        );
    }
    out
}

pub fn write(a: &Args, out: &Out, coins: &[&str]) -> Result<()> {
    fs::write(a.out.join("moment-coins.tsv"), each(&out.moments, coins))?;
    fs::write(a.out.join("moment.tsv"), moments(&out.moments))?;
    fs::write(a.out.join("sale.tsv"), sales(&out.sales))?;
    Ok(())
}
