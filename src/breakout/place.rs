//! TK-808 (`pl`, `pn`, `ph`, `pf`, `pv`, `pz`): место первой пачки внутри проторговки. Владелец 01.12: «нужно подумать над размещением первой пачки
//! внутри проторговки. тут несколько логик может быть. ---от наклонки снизу, минутной, неострой. ---в середине проторговки над уровнем или в нижней ее
//! трети ---от POC, то есть от объёма».
//!
//! Рама стороны (`s·цена`): уровень `lp` сверху, цена подходит снизу. Проторговка на минуте `t` — непрерывная цепь минут `[set, t)` (кончается `t − 1`)
//! с данными, без сделки на уровне или за ним (`hi < lp`), закрытием по нашу сторону и `lo ≥ lp − ph·|lp|`; пустые минуты не считаются и цепь не
//! рвут, чужая минута рвёт. Верх — минимум `lo` по цепи, высота `H = lp − верх`. Порог первой пачки `d1` (расстояние от уровня): `pl = 2` —
//! `H·pf/100`; `pl = 3` — середина корзины POC по количеству сделок цепи. Годен, если цепь не короче `pn` минут с данными и `d1 > e2·|lp|`.
//! Только минуты `< t` и сделки до минуты сигнала; цены i64, произведения i128, без f64.

use super::data::{Sym, MIN_MS};
use super::store::DayTrades;
use super::tick::{mul_div, DAY_MS};

/// Максимум и минимум рамы минуты `m` (шорт: `−low`, `−high`).
#[inline]
pub fn frame_hl(sym: &Sym, s: i64, m: usize) -> (i64, i64) {
    if s > 0 {
        (sym.h[m], sym.l[m])
    } else {
        (-sym.l[m], -sym.h[m])
    }
}

/// Минута `m` (с данными) в полосе проторговки: сделок на уровне и за ним нет, закрытие по нашу сторону, `lo ≥ lp − lim`.
#[inline]
pub fn in_band(sym: &Sym, s: i64, lp: i64, lim: i64, m: usize) -> bool {
    let (hi, lo) = frame_hl(sym, s, m);
    hi < lp && s * sym.c[m] <= lp && lo >= lp - lim
}

/// Полоса проторговки `ph` (тысячные процента) от уровня `lp`, ×1e8.
#[inline]
pub fn band_lim(lp: i64, ph_pm: i64) -> i64 {
    mul_div(lp.abs(), ph_pm, 100_000) as i64
}

/// Цепь проторговки, кончающаяся минутой `t − 1`: минут с данными `n` (0 — цепи нет), первая минута `start`, верх `top` (минимум `lo` рамы).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PChain {
    pub n: usize,
    pub start: usize,
    pub top: i64,
}

impl PChain {
    /// Шаг минуты `m` с данными (после решения на минуте `m`): минута в полосе — цепь растёт (бегущий минимум), иначе — обнуляется. `m < set` — цепи нет.
    #[inline]
    pub fn push(&mut self, sym: &Sym, s: i64, (lp, lim, set): (i64, i64, usize), m: usize) {
        if m < set || !in_band(sym, s, lp, lim, m) {
            *self = PChain::default();
            return;
        }
        let lo = frame_hl(sym, s, m).1;
        if self.n == 0 {
            *self = PChain {
                n: 1,
                start: m,
                top: lo,
            };
        } else {
            self.n += 1;
            self.top = self.top.min(lo);
        }
    }

    /// Цепь на минуте `t` заново — назад по `[set, t)` (смена версии цены уровня, рождение уровня).
    pub fn back(sym: &Sym, s: i64, (lp, lim, set): (i64, i64, usize), t: usize) -> PChain {
        let mut c = PChain::default();
        for m in (set..t).rev() {
            if sym.o[m] == 0 {
                continue;
            }
            if !in_band(sym, s, lp, lim, m) {
                break;
            }
            let lo = frame_hl(sym, s, m).1;
            c = if c.n == 0 {
                PChain {
                    n: 1,
                    start: m,
                    top: lo,
                }
            } else {
                PChain {
                    n: c.n + 1,
                    start: m,
                    top: c.top.min(lo),
                }
            };
        }
        c
    }

    /// Цепь годна: не короче `pn` минут с данными.
    #[inline]
    pub fn ok(&self, pn: usize) -> bool {
        self.n > 0 && self.n >= pn
    }
}

/// `pl = 2`: порог (рама) первой пачки — `lp − H·pf/100`; `None` — цепь короче `pn` или `d1 ≤ e2d` (первая пачка не дальше второй).
pub fn share_thr(c: &PChain, lp: i64, pf_pct: i64, pn: usize, e2d: i64) -> Option<i64> {
    if !c.ok(pn) {
        return None;
    }
    let d1 = (i128::from(lp - c.top) * i128::from(pf_pct) / 100) as i64;
    (d1 > e2d).then_some(lp - d1)
}

/// Ширина корзины профиля: `pv·|lp|`, не уже шага цены `tick`.
pub fn bin_w(lp: i64, pv_pm: i64, tick: i64) -> i64 {
    mul_div(lp.abs(), pv_pm, 100_000)
        .max(i128::from(tick))
        .max(1) as i64
}

/// Масштаб количества: `q·10^(18 − dec)` — сутки с разным числом знаков складываются в одних единицах.
#[inline]
fn q18(q: u64, dec: u8) -> u128 {
    u128::from(q) * 10u128.pow(u32::from(18u8.saturating_sub(dec)))
}

/// Профиль объёма цепи по цене: корзина `i = (lp − s·px) div w` (0 — у уровня), вес — количество сделок; ведётся до минуты `upto` (не включая).
#[derive(Debug, Clone)]
pub struct Prof {
    pub w: i64,
    pub upto: usize,
    pub bins: Vec<u128>,
    /// Не было количества у части сделок цепи — POC не определён.
    pub bad: bool,
}

impl Prof {
    pub fn new(w: i64, start: usize) -> Prof {
        Prof {
            w,
            upto: start,
            bins: Vec::new(),
            bad: false,
        }
    }

    /// Добавляет сделки минут `[upto, t)` суток `day` (`d` — сутки с количеством; `None` — количества нет).
    pub fn add_day(&mut self, d: Option<&DayTrades>, day: usize, s: i64, lp: i64, t: usize) {
        let lo_m = self.upto.max(day * 1440);
        let hi_m = t.min((day + 1) * 1440);
        if lo_m >= hi_m {
            return;
        }
        let Some(d) = d else {
            self.bad = true;
            return;
        };
        let base = day as i64 * DAY_MS;
        let a = ((lo_m as i64 * MIN_MS) - base) as u32;
        let b = ((hi_m as i64 * MIN_MS) - base) as u32;
        let from = d.ticks.partition_point(|x| x.off() < a);
        let to = d.ticks.partition_point(|x| x.off() < b);
        for k in from..to {
            let x = lp - s * d.ticks[k].px;
            if x <= 0 {
                // сделка на уровне или за ним внутри цепи быть не может (`hi < lp`); на всякий случай — не в профиль
                continue;
            }
            let i = (x / self.w) as usize;
            if i >= self.bins.len() {
                self.bins.resize(i + 1, 0);
            }
            self.bins[i] += q18(d.qty[k], d.qty_dec);
        }
    }

    /// Порог (рама) первой пачки по POC: корзина с наибольшим весом (ничья — ближе к уровню), `d1 = i·w + w/2`; `None` — профиля нет или `d1 ≤ e2d`.
    pub fn thr(&self, lp: i64, e2d: i64) -> Option<i64> {
        if self.bad {
            return None;
        }
        let mut best: Option<(usize, u128)> = None;
        for (i, &v) in self.bins.iter().enumerate() {
            if v > 0 && best.is_none_or(|(_, bv)| v > bv) {
                best = Some((i, v));
            }
        }
        let (i, _) = best?;
        let d1 = i as i64 * self.w + self.w / 2;
        (d1 > e2d).then_some(lp - d1)
    }
}
