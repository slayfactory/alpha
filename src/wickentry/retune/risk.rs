//! TK-1125 combos: the risk metrics of one (cell, phase) on the account `D0` (owner: «в процентах, просадке и перехаях речь тут»; «у которой более двух ликвидаций на полный депозит»). Every number is computed here, in Rust, from
//! the portfolio series of the marks pass (`marks::PortSeries`), its lots (`marks::MarkRun`, for the coin shares only) and its margin label (`margin::label`); Python only prints the TSV.
//!
//! The account: `D0` at the first second of the window, the lots at a fixed size (`POS`), no compounding. Per second `k`: `R(k)` = the realised nets booked up to and including `k`, `U(k)` / `W(k)` = the marks of the open lots at the
//! 1-s close / at the worst print of the second. Equity at the close `Ec(k) = D0 + R(k) + U(k)`, at the worst print `Ew(k) = D0 + R(k) + W(k)`, the realised equity `Er(k) = D0 + R(k)`.
//!
//! The critic's reading (`docs/research/reviews/tk1125-critic-2026-12-21-macd-combos-prereg.md` Q3): at a fixed lot a return in % of `D0` is a $ line, so the axes the rule reads are scale-free (`calmar`, `hi_days`, `gap_max_s`, the
//! share of positive months and weeks, the isolated liquidations); the $ lines are printed beside.
//!
//! * `ret_pct` = `100 (Ec(last) - D0) / D0` (MARKED: the open marks at the window's end stay in, `open_end_usd` = `U(last)` says how much that is); `ret_real_pct` = `100 R(last) / D0`.
//! * `dd_pct` = the largest `100 (peak(k) - Ew(k)) / peak(k)`, `peak(k) = max(D0, Ec(0..=k))`: the deepest worst-print equity under the running peak of the close equity, a share of that peak. `dd_real_pct` = the same on `Er` alone.
//!   `dd_usd` = the largest `peak(k) - Ew(k)` in $ (the drawdown of a fixed-lot book, not diluted by its own peak); `calmar` = `(Ec(last) - D0) / dd_usd` (NaN when the drawdown is 0).
//! * `peak_notional_usd` = the most the account had open at one second (lots open x `POS`), `in_market_pct` = the share of seconds with a lot open: how much of the volume the book sits on (the owner: «пересиживала на весь объём»).
//! * a NEW HIGH is a second `k` with `Ec(k) > peak(k - 1)` (`peak(-1) = D0`). `hi_days` = the UTC days (of `days` the window touches) with at least one new high; `gap_max_s` = the longest stretch between two consecutive new highs
//!   (the window's first second counts as the first, the window's end closes the last stretch); `gap_open_end` = that longest stretch is the one still open at the end; `gap_over_15d` = `gap_max_s` > 15 days (В-120: «аж 15 дней»).
//! * the calendar blocks (months): `month_pct[b]` = `100 x` the MARKED result of block `b` (`Ec` at its last second minus `Ec` before its first) / `D0`, `month_pct_30d[b]` = the same x 30 / the block's days (December has 18); `pos_months` =
//!   the blocks with a marked result > 0. `calmar_month[b]` = the block's own `calmar` (the block's equity from 0 at its start, its running peak, the worst-print drawdown under it). The UTC weeks the window touches (Monday start, the
//!   first and the last may be partial): `pos_weeks` of `weeks` have a marked result > 0, `pos_weeks_pct` = their share.
//! * liquidations, from the margin label (the blocks restart the account at `D0`, positions are the engine's): `liq_eq0` = the blocks in which the account's lowest equity (worst print) reached 0 or below, the deposit gone
//!   (`E(k) <= 0`); `liq_cross1` = the blocks with a cross-margin breach at a maintenance margin of 1 % of the open notional (`E(k) < 0.01 x N(k)`, `N = open lots x POS`); `liq_iso[j]` = the positions liquidated under an isolated
//!   leverage `L = 2, 3, 5, 10` (the adverse move reached `1 / L - 1 %` of the position's open notional), counted by their close block. `eq_low_usd[b]` = the lowest `R + W` of the block from its start in $ (the margin label's lowest
//!   equity minus `D0`); `wipe_2500` = the blocks in which a 2 500 $ deposit (В-89) would be gone (`2 500 + eq_low_usd <= 0`), `wipe_2x` / `wipe_5x` = the same with the deposit at which the cell's own peak open notional is 2x / 5x of it.
//! * concentration: `top5_share_pct` = the five best coins' marked result as a share of the total marked result (NaN when the total is not above 0); `top5_dd_share_pct` = the five worst coins' share of the `dd_usd` episode's loss (the
//!   coin's change between the equity at the peak and the equity at the trough, NaN without a drawdown); `ret_ex_top1_pct` = the marked result in % of `D0` without the best coin.
//! * `day_rows` = the per-UTC-day tuples that rebuild `ret` and `dd_usd` for any order of the days (`compose`): for the day's first second `k0`, relative to `Ec(k0 - 1)`: `e` = `Ec` at its last second, `up` = the highest `Ec`, `dn` = the
//!   lowest `Ew`, `dd_in` = the largest in-day `running max Ec - Ew`. The paired bootstrap of `combos_tables.rs` resamples them.

use super::margin::MarginOut;
use crate::wickentry::marks::{MarkRun, PortSeries};
use crate::wickwalk::num::{f64_from_i64, f64_from_usize};
use std::collections::HashMap;

/// One UTC day of the equity path relative to the equity at the end of the day before (see the module doc).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DayRow {
    pub e: f64,
    pub up: f64,
    pub dn: f64,
    pub dd_in: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RiskOut {
    /// the lots of the (cell, phase), set by the driver
    pub lots: usize,
    pub ret_pct: f64,
    pub ret_real_pct: f64,
    pub open_end_usd: f64,
    pub peak_notional_usd: f64,
    pub in_market_pct: f64,
    pub dd_pct: f64,
    pub dd_real_pct: f64,
    pub dd_usd: f64,
    pub calmar: f64,
    pub hi_days: u32,
    pub days: u32,
    pub gap_max_s: i64,
    pub gap_open_end: bool,
    pub gap_over_15d: bool,
    pub month_pct: Vec<f64>,
    pub month_pct_30d: Vec<f64>,
    pub calmar_month: Vec<f64>,
    pub pos_months: u32,
    pub weeks: u32,
    pub pos_weeks: u32,
    pub eq_low_usd: Vec<f64>,
    pub wipe_2500: u32,
    pub wipe_2x: u32,
    pub wipe_5x: u32,
    pub liq_eq0: u32,
    pub liq_cross1: u32,
    pub liq_iso: [u32; 4],
    pub top5_share_pct: f64,
    pub top5_dd_share_pct: f64,
    pub ret_ex_top1_pct: f64,
    pub day_rows: Vec<DayRow>,
}

const DAY_S: i64 = 86_400;
/// The gap line of В-120: 15 days without a new account high.
const GAP_LINE_S: i64 = 15 * DAY_S;
/// The deposit of В-89 for the account-level wipe-out line.
const DEPOSIT_USD: f64 = 2_500.0;
/// The tolerance under which a drawdown counts as none.
const EPS: f64 = 1e-9;

/// The running state of one UTC day or week while the series is walked.
#[derive(Clone, Copy)]
struct Acc {
    base: f64,
    up: f64,
    dn: f64,
    rm: f64,
    dd_in: f64,
}

impl Acc {
    fn new(base: f64) -> Acc {
        Acc {
            base,
            up: f64::NEG_INFINITY,
            dn: f64::INFINITY,
            rm: f64::NEG_INFINITY,
            dd_in: 0.0,
        }
    }

    fn push(&mut self, ec: f64, ew: f64) {
        let (c, w) = (ec - self.base, ew - self.base);
        self.up = self.up.max(c);
        self.dn = self.dn.min(w);
        self.rm = self.rm.max(c);
        self.dd_in = self.dd_in.max(self.rm - w);
    }

    fn close(&self, ec_last: f64) -> DayRow {
        DayRow {
            e: ec_last - self.base,
            up: self.up,
            dn: self.dn,
            dd_in: self.dd_in,
        }
    }
}

/// The result `(ret_usd, dd_usd)` of the days chained in the given order from the account `d0`: the same `Ec(last) - D0` and `max(peak - Ew)` as `label` computes on the whole series when the days are in their own order.
#[must_use]
pub fn compose(days: &[DayRow], d0: f64) -> (f64, f64) {
    let (mut ec, mut peak, mut dd) = (d0, d0, 0.0f64);
    for d in days {
        dd = dd.max((peak - (ec + d.dn)).max(d.dd_in));
        peak = peak.max(ec + d.up);
        ec += d.e;
    }
    (ec - d0, dd)
}

/// The length in days of the book's max-drawdown episode: from the day that set the peak the trough fell under to the day of the trough, both counted (a drawdown inside one day is 1). The block of a day bootstrap shorter than this cuts the episode:
/// in a draw OFF's one episode is whole or gone. `0` without days or without a drawdown.
#[must_use]
pub fn dd_episode_days(days: &[DayRow], d0: f64) -> usize {
    let (mut ec, mut peak, mut dd) = (d0, d0, 0.0f64);
    let (mut pk, mut best) = (0usize, 0usize);
    for (i, d) in days.iter().enumerate() {
        let under = peak - (ec + d.dn);
        if under.max(d.dd_in) > dd {
            dd = under.max(d.dd_in);
            // the peak of the day's own dip is inside the day when the in-day fall is the larger one
            best = if under >= d.dd_in { i - pk + 1 } else { 1 };
        }
        if ec + d.up > peak {
            peak = ec + d.up;
            pk = i;
        }
        ec += d.e;
    }
    best
}

/// The single worst day of a book: the day with the lowest close-to-close change `e` (the first of equal ones); `None` without days.
#[must_use]
pub fn worst_day(days: &[DayRow]) -> Option<usize> {
    days.iter()
        .enumerate()
        .min_by(|a, b| a.1.e.total_cmp(&b.1.e))
        .map(|(i, _)| i)
}

/// `compose` of the days without the day `skip` (the book without its single worst day: the tuples are relative to the day before, so the rest chains on).
#[must_use]
pub fn compose_without(days: &[DayRow], d0: f64, skip: usize) -> (f64, f64) {
    let kept: Vec<DayRow> = days
        .iter()
        .enumerate()
        .filter(|&(i, _)| i != skip)
        .map(|(_, d)| *d)
        .collect();
    compose(&kept, d0)
}

/// `(return, max drawdown)` of a book without its own single worst day: what is left of the return per drawdown when the one day that hurts most is not there (a book whose drawdown is one day stands or falls with it).
#[must_use]
pub fn without_worst_day(days: &[DayRow], d0: f64) -> (f64, f64) {
    match worst_day(days) {
        Some(i) => compose_without(days, d0, i),
        None => compose(days, d0),
    }
}

/// The return a fixed-lot book would make at the reference's maximum drawdown: the lot scales the return and the drawdown alike (no compounding), so `ret x dd_ref / dd`; `NaN` when the book has no drawdown to scale.
#[must_use]
pub fn ret_at_dd(ret: f64, dd: f64, dd_ref: f64) -> f64 {
    if dd > EPS && dd_ref.is_finite() {
        ret * dd_ref / dd
    } else {
        f64::NAN
    }
}

/// The drawdown-based block statistic of the block's own equity path: `(marked result, calmar)` of the seconds `[a, b)`, the account starting at 0 before the first second.
fn block_calmar(ps: &PortSeries, a: usize, b: usize) -> (f64, f64) {
    let r0 = ps.booked_before(a);
    let base = if a == 0 { 0.0 } else { r0 + ps.at(a - 1).u };
    let (mut r, mut peak, mut dd, mut last) = (r0, 0.0f64, 0.0f64, 0.0f64);
    ps.visit(a, b, None, |_, q| {
        r += q.s;
        let c = r + q.u - base;
        let wv = r + q.w - base;
        peak = peak.max(c);
        dd = dd.max(peak - wv);
        last = c;
    });
    (last, if dd > EPS { last / dd } else { f64::NAN })
}

/// The marked result per coin and the change of each coin between the equity at the peak second `kp` (`None` = the account's start) and the worst-print equity at the second `kt`.
pub(super) fn coin_parts(
    mk: &[MarkRun],
    n: usize,
    kp: Option<usize>,
    kt: usize,
) -> (Vec<f64>, Vec<f64>) {
    let n_i = i64::try_from(n).unwrap_or(i64::MAX);
    let ix = |k: i64, s_in: i64| usize::try_from(k - s_in).ok();
    let (kt_i, kp_i) = (
        i64::try_from(kt).unwrap_or(i64::MAX),
        kp.map(|k| i64::try_from(k).unwrap_or(i64::MAX)),
    );
    let mut res: HashMap<u16, (f64, f64)> = HashMap::new();
    for r in mk {
        let e = res.entry(r.coin).or_insert((0.0, 0.0));
        if r.s_out >= 0 && r.s_out < n_i {
            e.0 += r.net_usd;
        } else if r.s_in < n_i && r.s_out >= n_i {
            e.0 += ix(n_i - 1, r.s_in)
                .and_then(|i| r.u.get(i))
                .copied()
                .unwrap_or(0.0);
        }
        if r.s_out >= 0 && r.s_out <= kt_i {
            e.1 += r.net_usd;
        } else if r.s_in <= kt_i && kt_i < r.s_out {
            e.1 += ix(kt_i, r.s_in)
                .and_then(|i| r.w.get(i))
                .copied()
                .unwrap_or(0.0);
        }
        if let Some(kp) = kp_i {
            if r.s_out >= 0 && r.s_out <= kp {
                e.1 -= r.net_usd;
            } else if r.s_in <= kp && kp < r.s_out {
                e.1 -= ix(kp, r.s_in)
                    .and_then(|i| r.u.get(i))
                    .copied()
                    .unwrap_or(0.0);
            }
        }
    }
    let (mut a, mut b): (Vec<f64>, Vec<f64>) = (Vec::new(), Vec::new());
    for (x, y) in res.into_values() {
        a.push(x);
        b.push(y);
    }
    (a, b)
}

/// The risk metrics of one (cell, phase): `ps` = its portfolio series, `ms0` = the series origin in ms (unix), `spans` = the calendar blocks as second ranges `[a, b)`, `d0` = the account, `mg` = its margin label, `mk` = its lots (the coin shares).
#[must_use]
pub fn label(
    ps: &PortSeries,
    ms0: i64,
    spans: &[(usize, usize)],
    d0: f64,
    mg: &MarginOut,
    mk: &[MarkRun],
) -> RiskOut {
    let n = ps.len();
    let unix0 = ms0.div_euclid(1000);
    let mut o = RiskOut::default();
    let (mut r, mut peak, mut peak_real) = (0.0f64, d0, d0);
    let (mut dd, mut dd_real, mut dd_usd) = (0.0f64, 0.0f64, 0.0f64);
    let mut last_rec: i64 = 0;
    let mut gap_max: i64 = 0;
    let (mut hi_day, mut day_seen, mut week_seen) = (i64::MIN, i64::MIN, i64::MIN);
    let (mut peak_k, mut dd_pk, mut dd_tk): (Option<usize>, Option<usize>, usize) = (None, None, 0);
    let (mut ec_prev, mut ec_last) = (d0, d0);
    let (mut day, mut week) = (Acc::new(d0), Acc::new(d0));
    // the first second of each UTC day (the weeks start with a day): the other seconds of a flat gap repeat the one before and change nothing here
    let midnight = usize::try_from((-unix0).rem_euclid(DAY_S)).unwrap_or(0);
    let day_s = usize::try_from(DAY_S).unwrap_or(0);
    ps.visit(0, n, Some((midnight, day_s)), |k, q| {
        r += q.s;
        let unix_day = (unix0 + i64::try_from(k).unwrap_or(0)).div_euclid(DAY_S);
        if unix_day != day_seen {
            if day_seen != i64::MIN {
                o.day_rows.push(day.close(ec_prev));
            }
            day_seen = unix_day;
            day = Acc::new(ec_prev);
            o.days += 1;
        }
        let wk_id = (unix_day + 3).div_euclid(7);
        if wk_id != week_seen {
            if week_seen != i64::MIN {
                o.weeks += 1;
                o.pos_weeks += u32::from(week.close(ec_prev).e > 0.0);
            }
            week_seen = wk_id;
            week = Acc::new(ec_prev);
        }
        let ec = d0 + r + q.u;
        let ew = d0 + r + q.w;
        day.push(ec, ew);
        if ec > peak {
            peak = ec;
            peak_k = Some(k);
            let ki = i64::try_from(k).unwrap_or(0);
            gap_max = gap_max.max(ki - last_rec);
            last_rec = ki;
            if unix_day != hi_day {
                hi_day = unix_day;
                o.hi_days += 1;
            }
        }
        if peak > 0.0 {
            dd = dd.max(100.0 * (peak - ew) / peak);
        }
        if peak - ew > dd_usd {
            dd_usd = peak - ew;
            dd_pk = peak_k;
            dd_tk = k;
        }
        let er = d0 + r;
        if er > peak_real {
            peak_real = er;
        }
        if peak_real > 0.0 {
            dd_real = dd_real.max(100.0 * (peak_real - er) / peak_real);
        }
        ec_prev = ec;
        ec_last = ec;
    });
    if day_seen != i64::MIN {
        o.day_rows.push(day.close(ec_prev));
    }
    if week_seen != i64::MIN {
        o.weeks += 1;
        o.pos_weeks += u32::from(week.close(ec_prev).e > 0.0);
    }
    let n_i = i64::try_from(n).unwrap_or(0);
    let open_gap = n_i - last_rec;
    o.gap_open_end = n > 0 && open_gap >= gap_max;
    o.gap_max_s = gap_max.max(open_gap);
    o.gap_over_15d = o.gap_max_s > GAP_LINE_S;
    o.ret_pct = 100.0 * (ec_last - d0) / d0;
    o.ret_real_pct = 100.0 * r / d0;
    let sp = ps.span(0, n, d0);
    o.peak_notional_usd = sp.peak_notional;
    o.in_market_pct = if n > 0 {
        100.0 * f64_from_usize(sp.in_market_s) / f64_from_usize(n)
    } else {
        0.0
    };
    o.open_end_usd = n.checked_sub(1).map_or(0.0, |k| ps.at(k).u);
    o.dd_pct = dd;
    o.dd_real_pct = dd_real;
    o.dd_usd = dd_usd;
    o.calmar = if dd_usd > EPS {
        (ec_last - d0) / dd_usd
    } else {
        f64::NAN
    };
    for &(a, b) in spans {
        let b = b.min(n);
        let a = a.min(b);
        let (res, cal) = block_calmar(ps, a, b);
        let days_b = f64_from_usize(b - a) / 86_400.0;
        o.month_pct.push(100.0 * res / d0);
        o.month_pct_30d.push(if days_b > 0.0 {
            100.0 * res / d0 * 30.0 / days_b
        } else {
            0.0
        });
        o.calmar_month.push(cal);
        o.pos_months += u32::from(res > 0.0);
    }
    for b in &mg.blocks {
        o.liq_eq0 += u32::from(b.eq_min.is_finite() && b.eq_min <= 0.0);
        o.liq_cross1 += u32::from(b.cross.first().is_some_and(|c| c.breach_s > 0));
        for (acc, l) in o.liq_iso.iter_mut().zip(&b.iso) {
            *acc += u32::try_from(l.n).unwrap_or(u32::MAX);
        }
        let low = if b.eq_min.is_finite() {
            b.eq_min - d0
        } else {
            0.0
        };
        o.eq_low_usd.push(low);
        o.wipe_2500 += u32::from(DEPOSIT_USD + low <= 0.0);
        o.wipe_2x += u32::from(o.peak_notional_usd / 2.0 + low <= 0.0 && o.peak_notional_usd > 0.0);
        o.wipe_5x += u32::from(o.peak_notional_usd / 5.0 + low <= 0.0 && o.peak_notional_usd > 0.0);
    }
    let (mut coin_res, mut coin_dd) = coin_parts(mk, n, dd_pk, dd_tk);
    coin_res.sort_by(|a, b| b.total_cmp(a));
    coin_dd.sort_by(f64::total_cmp);
    let total: f64 = coin_res.iter().sum();
    let top5: f64 = coin_res.iter().take(5).sum();
    o.top5_share_pct = if total > EPS {
        100.0 * top5 / total
    } else {
        f64::NAN
    };
    o.ret_ex_top1_pct = 100.0 * (total - coin_res.first().copied().unwrap_or(0.0)) / d0;
    let total_dd: f64 = coin_dd.iter().sum();
    let worst5: f64 = coin_dd.iter().take(5).sum();
    o.top5_dd_share_pct = if total_dd < -EPS {
        100.0 * worst5 / total_dd
    } else {
        f64::NAN
    };
    o
}

/// The header of `risk.tsv`.
pub const HEAD: &str = "cell\tphase\tlots\tret_pct\tret_real_pct\topen_end_usd\tpeak_notional_usd\tin_market_pct\tdd_pct\tdd_real_pct\tdd_usd\tcalmar\thi_days\tdays\tgap_max_h\tgap_open_end\tgap_over_15d\tmonth_pct\tmonth_pct_30d\tcalmar_month\tpos_months\tweeks\tpos_weeks\tpos_weeks_pct\teq_low_usd\twipe_2500\twipe_2x\twipe_5x\tliq_eq0\tliq_cross1\tliq_iso2\tliq_iso3\tliq_iso5\tliq_iso10\ttop5_share_pct\ttop5_dd_share_pct\tret_ex_top1_pct";

fn join(v: &[f64], d: usize) -> String {
    let s: Vec<String> = v.iter().map(|m| format!("{m:.d$}")).collect();
    s.join("|")
}

/// One row of `risk.tsv`: the cell, the phase, the lots of the (cell, phase) and the metrics (the per-block lists joined by `|`; a NaN prints as `NaN`).
#[must_use]
pub fn row(cell: u32, phase: i64, lots: usize, o: &RiskOut) -> String {
    let wk_pct = if o.weeks > 0 {
        100.0 * f64::from(o.pos_weeks) / f64::from(o.weeks)
    } else {
        0.0
    };
    format!(
        "{cell}\t{phase}\t{lots}\t{:.4}\t{:.4}\t{:.2}\t{:.0}\t{:.3}\t{:.4}\t{:.4}\t{:.2}\t{:.4}\t{}\t{}\t{:.3}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.2}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.2}\t{:.2}\t{:.4}\n",
        o.ret_pct,
        o.ret_real_pct,
        o.open_end_usd,
        o.peak_notional_usd,
        o.in_market_pct,
        o.dd_pct,
        o.dd_real_pct,
        o.dd_usd,
        o.calmar,
        o.hi_days,
        o.days,
        f64_from_i64(o.gap_max_s) / 3600.0,
        u8::from(o.gap_open_end),
        u8::from(o.gap_over_15d),
        join(&o.month_pct, 3),
        join(&o.month_pct_30d, 3),
        join(&o.calmar_month, 4),
        o.pos_months,
        o.weeks,
        o.pos_weeks,
        wk_pct,
        join(&o.eq_low_usd, 2),
        o.wipe_2500,
        o.wipe_2x,
        o.wipe_5x,
        o.liq_eq0,
        o.liq_cross1,
        o.liq_iso[0],
        o.liq_iso[1],
        o.liq_iso[2],
        o.liq_iso[3],
        o.top5_share_pct,
        o.top5_dd_share_pct,
        o.ret_ex_top1_pct,
    )
}

/// The header of `risk-days.tsv`.
pub const DAYS_HEAD: &str = "cell\tphase\tday\te\tup\tdn\tdd_in";

/// The rows of `risk-days.tsv` of one (cell, phase): the per-day tuples in the order of the days.
#[must_use]
pub fn days_rows(cell: u32, phase: i64, o: &RiskOut) -> String {
    let mut t = String::new();
    for (i, d) in o.day_rows.iter().enumerate() {
        t.push_str(&format!(
            "{cell}\t{phase}\t{i}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\n",
            d.e, d.up, d.dn, d.dd_in
        ));
    }
    t
}
