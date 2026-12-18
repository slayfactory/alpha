//! The per-coin metric set of `wick_e1_metrics.coin_metrics` (owner: «все нужно в ПРОЦЕНТАХ!») and the small pieces of the aggregators that read a cell's fills: the book drawdown, the episodes, the per-coin table on a fixed capital.
//!
//! Denominators (all per coin, never pooled; the month by UTC entry date; days = GMT+4 days of the month):
//! * `capital`   = the most positions open at one instant of the coin (both sides, across windows) x 500 $;
//! * `net_pct`   = sum of the net $ of the fills / capital x 100; gross profit / loss % = the sum of the winners / of the losers, same capital;
//! * `max_dd_pct` = the largest fall of the running realised $ (fills in the order of exit, start 0) / capital x 100;
//! * `sharpe`    = mean / std (ddof 1) of the daily returns (net $ realised on a GMT+4 day / capital, each of the 31 days, a day without a fill = 0), not annualised; `sharpe_ann` = x sqrt(365);
//! * `best_pct` / `worst_pct` = the best / worst fill in % of its 500 $ position (net bps / 100); `win_pct` = share of fills with net > 0;
//! * MFE / MAE % = median and worst of the best / worst price of the position in % of the entry price, before fees.

use super::stats::{np_mean, np_median, np_std, np_sum};
use super::{Month, DAY, GMT4, POS};
use crate::wickwalk::num::{f64_from_usize, usize_from_f64};

/// One fill of a cell (the walker's row joined with its entry time).
#[derive(Clone, Copy, Debug)]
pub struct Fill {
    pub coin: u32,
    pub t_in: f64,
    pub t_out: f64,
    /// net, bps of the 500 $ position
    pub net: f64,
    pub mfe: f64,
    pub mae: f64,
    pub sd: f64,
    pub how: f64,
    pub d: f64,
    pub cut: f64,
}

impl Fill {
    #[inline]
    pub fn usd(&self) -> f64 {
        POS * self.net / 1e4
    }
}

/// The most positions open at one instant (an exit at the instant of an entry is closed first).
pub fn max_concurrent(t_in: &[f64], t_out: &[f64]) -> usize {
    if t_in.is_empty() {
        return 0;
    }
    let mut ev: Vec<(f64, i32)> = Vec::with_capacity(2 * t_in.len());
    ev.extend(t_in.iter().map(|&t| (t, 1)));
    ev.extend(t_out.iter().map(|&t| (t, -1)));
    ev.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut cur = 0i64;
    let mut best = i64::MIN;
    for (_, w) in ev {
        cur += i64::from(w);
        if cur > best {
            best = cur;
        }
    }
    usize::try_from(best.max(0)).unwrap_or(0)
}

fn longest_run(neg: impl Iterator<Item = bool>) -> usize {
    let (mut best, mut cur) = (0usize, 0usize);
    for v in neg {
        cur = if v { cur + 1 } else { 0 };
        if cur > best {
            best = cur;
        }
    }
    best
}

/// A row of `COLS` (NaN where a coin has no fill or the series is not given).
#[derive(Clone, Debug)]
pub struct Metrics {
    pub trades: usize,
    pub net_pct: f64,
    pub gross_profit_pct: f64,
    pub gross_loss_pct: f64,
    pub max_dd_pct: f64,
    pub sharpe: f64,
    pub sharpe_ann: f64,
    pub best_pct: f64,
    pub worst_pct: f64,
    pub max_losses_row: f64,
    pub win_pct: f64,
    pub mfe_med_pct: f64,
    pub mfe_min_pct: f64,
    pub mae_med_pct: f64,
    pub mae_worst_pct: f64,
    pub capital: f64,
    pub net_usd: f64,
}

pub const METRIC_COLS: [&str; 17] = [
    "trades",
    "net_pct",
    "gross_profit_pct",
    "gross_loss_pct",
    "max_dd_pct",
    "sharpe",
    "sharpe_ann",
    "best_pct",
    "worst_pct",
    "max_losses_row",
    "win_pct",
    "mfe_med_pct",
    "mfe_min_pct",
    "mae_med_pct",
    "mae_worst_pct",
    "capital",
    "net_usd",
];

impl Metrics {
    pub fn values(&self) -> [f64; 17] {
        [
            f64_from_usize(self.trades),
            self.net_pct,
            self.gross_profit_pct,
            self.gross_loss_pct,
            self.max_dd_pct,
            self.sharpe,
            self.sharpe_ann,
            self.best_pct,
            self.worst_pct,
            self.max_losses_row,
            self.win_pct,
            self.mfe_med_pct,
            self.mfe_min_pct,
            self.mae_med_pct,
            self.mae_worst_pct,
            self.capital,
            self.net_usd,
        ]
    }
}

/// `coin_metrics(t_in, t_out, net_bps, mfe_bps, mae_bps)` over the coin's fills (any order, every window); the capital is the coin's OWN (max concurrent x 500 $).
pub fn coin_metrics(fills: &[Fill], with_mfe: bool, month: Month) -> Metrics {
    let n = fills.len();
    let nan = f64::NAN;
    if n == 0 {
        return Metrics {
            trades: 0,
            net_pct: nan,
            gross_profit_pct: nan,
            gross_loss_pct: nan,
            max_dd_pct: nan,
            sharpe: nan,
            sharpe_ann: nan,
            best_pct: nan,
            worst_pct: nan,
            max_losses_row: nan,
            win_pct: nan,
            mfe_med_pct: nan,
            mfe_min_pct: nan,
            mae_med_pct: nan,
            mae_worst_pct: nan,
            capital: nan,
            net_usd: nan,
        };
    }
    let t_in: Vec<f64> = fills.iter().map(|f| f.t_in).collect();
    let t_out: Vec<f64> = fills.iter().map(|f| f.t_out).collect();
    let usd: Vec<f64> = fills.iter().map(Fill::usd).collect();
    let cap = f64_from_usize(max_concurrent(&t_in, &t_out)) * POS;
    // (exit time, net $) in the order of exit (stable: equal times keep the order of the fills)
    let mut o: Vec<(f64, f64)> = t_out.iter().copied().zip(usd.iter().copied()).collect();
    o.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (mut cum, mut peak, mut dd) = (0.0f64, 0.0f64, 0.0f64);
    for &(_, u) in &o {
        cum += u;
        if cum > peak {
            peak = cum;
        }
        if peak - cum > dd {
            dd = peak - cum;
        }
    }
    let day0 = ((month.ms0_f() + GMT4) / DAY).floor();
    let ndays = month.days();
    let mut daily = vec![0.0f64; ndays];
    for &(to, u) in &o {
        let d = usize_from_f64(
            (((to + GMT4) / DAY).floor() - day0)
                .clamp(0.0, f64_from_usize(ndays.saturating_sub(1))),
        );
        if let Some(v) = daily.get_mut(d) {
            *v += u;
        }
    }
    for v in daily.iter_mut() {
        *v /= cap;
    }
    let sd = if ndays > 1 { np_std(&daily, 1) } else { nan };
    let sh = if sd > 0.0 { np_mean(&daily) / sd } else { nan };
    let pos: Vec<f64> = usd.iter().copied().filter(|&x| x > 0.0).collect();
    let neg: Vec<f64> = usd.iter().copied().filter(|&x| x < 0.0).collect();
    let nb_max = fills
        .iter()
        .map(|f| f.net)
        .fold(f64::NEG_INFINITY, f64::max);
    let nb_min = fills.iter().map(|f| f.net).fold(f64::INFINITY, f64::min);
    let usd_sum = np_sum(&usd);
    let mut m = Metrics {
        trades: n,
        net_pct: usd_sum / cap * 100.0,
        gross_profit_pct: np_sum(&pos) / cap * 100.0,
        gross_loss_pct: np_sum(&neg) / cap * 100.0,
        max_dd_pct: dd / cap * 100.0,
        sharpe: sh,
        sharpe_ann: if !sh.is_nan() {
            sh * 365.0f64.sqrt()
        } else {
            nan
        },
        best_pct: nb_max / 100.0,
        worst_pct: nb_min / 100.0,
        max_losses_row: f64_from_usize(longest_run(o.iter().map(|&(_, u)| u < 0.0))),
        win_pct: (f64_from_usize(pos.len()) / f64_from_usize(n)) * 100.0,
        mfe_med_pct: nan,
        mfe_min_pct: nan,
        mae_med_pct: nan,
        mae_worst_pct: nan,
        capital: cap,
        net_usd: usd_sum,
    };
    if with_mfe {
        let a: Vec<f64> = fills.iter().map(|f| f.mfe / 100.0).collect();
        let b: Vec<f64> = fills.iter().map(|f| f.mae / 100.0).collect();
        m.mfe_med_pct = np_median(&a);
        m.mfe_min_pct = a.iter().copied().fold(f64::INFINITY, f64::min);
        m.mae_med_pct = np_median(&b);
        m.mae_worst_pct = b.iter().copied().fold(f64::INFINITY, f64::min);
    }
    m
}

/// `book_dd`: (the book capital $ = the most positions open at one instant x 500 $, the largest fall of the running realised $ in the order of exit) of all given fills.
pub fn book_dd(fills: &[&Fill]) -> (f64, f64) {
    if fills.is_empty() {
        return (0.0, 0.0);
    }
    let t_in: Vec<f64> = fills.iter().map(|f| f.t_in).collect();
    let t_out: Vec<f64> = fills.iter().map(|f| f.t_out).collect();
    let capital = f64_from_usize(max_concurrent(&t_in, &t_out)) * POS;
    let mut o: Vec<(f64, f64)> = fills.iter().map(|f| (f.t_out, f.usd())).collect();
    o.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (mut cum, mut peak, mut dd) = (0.0f64, 0.0f64, 0.0f64);
    for &(_, u) in &o {
        cum += u;
        if cum > peak {
            peak = cum;
        }
        if peak - cum > dd {
            dd = peak - cum;
        }
    }
    (capital, dd)
}

/// The episodes of one coin (fills in the entry order): `(first index, one past the last)`; a fill opens one when no earlier fill of the coin is still open (`t_in >= the latest exit so far`).
pub fn episode_spans(t_in: &[f64], t_out: &[f64]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let n = t_in.len();
    let (mut start, mut end) = (0usize, -1.0f64);
    for k in 0..=n {
        let opens = match t_in.get(k) {
            None => true, // k == n: the end of the coin's fills
            Some(&ti) => k > start && ti >= end,
        };
        if opens {
            if k > start {
                out.push((start, k));
            }
            start = k;
            if k == n {
                break;
            }
            end = t_out.get(k).copied().unwrap_or(end);
        } else if let Some(&to) = t_out.get(k) {
            end = end.max(to);
        }
    }
    out
}
