//! TK-1125 combos: the risk metrics of one (cell, phase) on the account `D0` (owner: «в процентах, просадке и перехаях речь тут»; «у которой более двух ликвидаций на полный депозит»). Every number is computed here, in Rust, from
//! the portfolio series of the marks pass (`marks::PortSeries`) and its margin label (`margin::label`); Python only prints the TSV.
//!
//! The account: `D0` at the first second of the window, the lots at a fixed size (`POS`), no compounding. Per second `k`: `R(k)` = the realised nets booked up to and including `k`, `U(k)` / `W(k)` = the marks of the open lots at the
//! 1-s close / at the worst print of the second. Equity at the close `Ec(k) = D0 + R(k) + U(k)`, at the worst print `Ew(k) = D0 + R(k) + W(k)`, the realised equity `Er(k) = D0 + R(k)`.
//!
//! * `ret_pct` = `100 R(last) / D0` (the realised result; the open marks at the end of the window stay out, `open_end_usd` = `U(last)` says how much that is).
//! * `dd_pct` = the largest `100 (peak(k) - Ew(k)) / peak(k)`, `peak(k) = max(D0, Ec(0..=k))`: the deepest worst-print equity under the running peak of the close equity, a share of that peak. `dd_real_pct` = the same on `Er` alone.
//! * `peak_notional_usd` = the most the account had open at one second (lots open x `POS`), `in_market_pct` = the share of seconds with a lot open: how much of the volume the book sits on (the owner: «пересиживала на весь объём»).
//! * a NEW HIGH is a second `k` with `Ec(k) > peak(k - 1)` (`peak(-1) = D0`). `hi_days` = the UTC days (of `days` the window touches) with at least one new high; `gap_max_s` = the longest stretch between two consecutive new highs
//!   (the window's first second counts as the first, the window's end closes the last stretch); `gap_open_end` = that longest stretch is the one still open at the end (the account was under its peak at the end of the window).
//! * `month_pct[b]` = `100 x` the realised nets booked in block `b` / `D0` (a calendar month, the account restarted at `D0`, as the margin label does); `worst_month_pct` = the smallest.
//! * Liquidations, from the margin label (the blocks restart the account at `D0`, positions are the engine's): `liq_eq0` = the blocks in which the account's lowest equity (worst print) reached 0 or below, the deposit gone
//!   (`E(k) <= 0`); `liq_cross1` = the blocks with a cross-margin breach at a maintenance margin of 1 % of the open notional (`E(k) < 0.01 x N(k)`, `N = open lots x POS`); `liq_iso[j]` = the positions liquidated under an isolated
//!   leverage `L = 2, 3, 5, 10` (the adverse move reached `1 / L - 1 %` of the position's open notional), counted by their close block.

use super::margin::MarginOut;
use crate::wickentry::marks::PortSeries;
use crate::wickwalk::num::{f64_from_i64, f64_from_usize};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RiskOut {
    /// the lots of the (cell, phase), set by the driver
    pub lots: usize,
    pub ret_pct: f64,
    pub open_end_usd: f64,
    pub peak_notional_usd: f64,
    pub in_market_pct: f64,
    pub dd_pct: f64,
    pub dd_real_pct: f64,
    pub hi_days: u32,
    pub days: u32,
    pub gap_max_s: i64,
    pub gap_open_end: bool,
    pub month_pct: Vec<f64>,
    pub worst_month_pct: f64,
    pub liq_eq0: u32,
    pub liq_cross1: u32,
    pub liq_iso: [u32; 4],
}

const DAY_S: i64 = 86_400;

/// The risk metrics of one (cell, phase): `ps` = its portfolio series, `ms0` = the series origin in ms (unix), `spans` = the calendar blocks as second ranges `[a, b)`, `d0` = the account, `mg` = its margin label.
#[must_use]
pub fn label(
    ps: &PortSeries,
    ms0: i64,
    spans: &[(usize, usize)],
    d0: f64,
    mg: &MarginOut,
) -> RiskOut {
    let (u, w, s) = ps.arrays();
    let n = u.len().min(w.len()).min(s.len());
    let unix0 = ms0.div_euclid(1000);
    let mut o = RiskOut::default();
    let (mut r, mut peak, mut peak_real) = (0.0f64, d0, d0);
    let (mut dd, mut dd_real) = (0.0f64, 0.0f64);
    let mut last_rec: i64 = 0;
    let mut gap_max: i64 = 0;
    let mut hi_day = i64::MIN;
    let mut day_seen = i64::MIN;
    for k in 0..n {
        let (uk, wk, sk) = (
            u.get(k).copied().unwrap_or(0.0),
            w.get(k).copied().unwrap_or(0.0),
            s.get(k).copied().unwrap_or(0.0),
        );
        r += sk;
        let day = (unix0 + i64::try_from(k).unwrap_or(0)).div_euclid(DAY_S);
        if day != day_seen {
            day_seen = day;
            o.days += 1;
        }
        let ec = d0 + r + uk;
        if ec > peak {
            peak = ec;
            let ki = i64::try_from(k).unwrap_or(0);
            gap_max = gap_max.max(ki - last_rec);
            last_rec = ki;
            if day != hi_day {
                hi_day = day;
                o.hi_days += 1;
            }
        }
        if peak > 0.0 {
            dd = dd.max(100.0 * (peak - (d0 + r + wk)) / peak);
        }
        let er = d0 + r;
        if er > peak_real {
            peak_real = er;
        }
        if peak_real > 0.0 {
            dd_real = dd_real.max(100.0 * (peak_real - er) / peak_real);
        }
    }
    let n_i = i64::try_from(n).unwrap_or(0);
    let open_gap = n_i - last_rec;
    o.gap_open_end = n > 0 && open_gap >= gap_max;
    o.gap_max_s = gap_max.max(open_gap);
    o.ret_pct = 100.0 * r / d0;
    let sp = ps.span(0, n, d0);
    o.peak_notional_usd = sp.peak_notional;
    o.in_market_pct = if n > 0 {
        100.0 * f64_from_usize(sp.in_market_s) / f64_from_usize(n)
    } else {
        0.0
    };
    o.open_end_usd = u.last().copied().unwrap_or(0.0);
    o.dd_pct = dd;
    o.dd_real_pct = dd_real;
    o.month_pct = spans
        .iter()
        .map(|&(a, b)| {
            let b = b.min(n);
            let a = a.min(b);
            100.0 * s.get(a..b).unwrap_or_default().iter().sum::<f64>() / d0
        })
        .collect();
    o.worst_month_pct = o.month_pct.iter().copied().fold(f64::INFINITY, f64::min);
    if o.month_pct.is_empty() {
        o.worst_month_pct = 0.0;
    }
    for b in &mg.blocks {
        o.liq_eq0 += u32::from(b.eq_min.is_finite() && b.eq_min <= 0.0);
        o.liq_cross1 += u32::from(b.cross.first().is_some_and(|c| c.breach_s > 0));
        for (acc, l) in o.liq_iso.iter_mut().zip(&b.iso) {
            *acc += u32::try_from(l.n).unwrap_or(u32::MAX);
        }
    }
    o
}

/// The header of `risk.tsv`.
pub const HEAD: &str = "cell\tphase\tlots\tret_pct\topen_end_usd\tpeak_notional_usd\tin_market_pct\tdd_pct\tdd_real_pct\thi_days\tdays\tgap_max_h\tgap_open_end\tworst_month_pct\tmonth_pct\tliq_eq0\tliq_cross1\tliq_iso2\tliq_iso3\tliq_iso5\tliq_iso10";

/// One row of `risk.tsv`: the cell, the phase, the lots of the (cell, phase) and the metrics (`month_pct` = the blocks' values joined by `|`).
#[must_use]
pub fn row(cell: u32, phase: i64, lots: usize, o: &RiskOut) -> String {
    let months: Vec<String> = o.month_pct.iter().map(|m| format!("{m:.3}")).collect();
    format!(
        "{cell}\t{phase}\t{lots}\t{:.4}\t{:.2}\t{:.0}\t{:.3}\t{:.4}\t{:.4}\t{}\t{}\t{:.3}\t{}\t{:.4}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
        o.ret_pct,
        o.open_end_usd,
        o.peak_notional_usd,
        o.in_market_pct,
        o.dd_pct,
        o.dd_real_pct,
        o.hi_days,
        o.days,
        f64_from_i64(o.gap_max_s) / 3600.0,
        u8::from(o.gap_open_end),
        o.worst_month_pct,
        months.join("|"),
        o.liq_eq0,
        o.liq_cross1,
        o.liq_iso[0],
        o.liq_iso[1],
        o.liq_iso[2],
        o.liq_iso[3],
    )
}
