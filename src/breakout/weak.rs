//! TK-811 «слабый пробой» (владелец 28.11: «если в сетапе закалываются каскады - признак слабого пробоя», «заход объема с ростом монеты трендовым,
//! остановка для формирования пробоя и продолжение»). Два признака минуты-кандидата `t`, оба — по закрытым минутам `< t`, рама стороны (`s·цена`, уровень `lp`, цена подходит снизу):
//!
//! А. Закол каскада (`kc > 0`): ступень — пивот минуток `h` (строгий максимум `hi` в `[h − kk, h + kk]`, пустые минуты не сравниваются, виден с `h + kk + 1`), `h ≥` постановки версии цены.
//! Закол ступени `v` — первая минута `b > h + kk` с `hi(b) ≥ v + tol` и `c(b) < v`; закрытие `c(b) ≥ v` без закола выбивает ступень. Слабый ⇔ ступеней в полосе `[kl, kh]` под уровнем
//! (`h ≥ t − 1440`) с заколом не раньше `t − kw` не меньше `kc`.
//!
//! Б. Нога с объёмом (`ov > 0`): нога — минуты `[t − ob − ow, t − ob)`; оборот ноги к обороту суток перед ней (на минуту) ≥ `ov` и, при `om > 0`, ход ноги к уровню ≥ `om`. Слабый ⇔ не так.
//!
//! Фаза 1, не цикл событий: состояние — на уровень и задание (`Casc`), без f64, произведения в i128.

use super::data::Sym;
use super::params::SigCfg;
use super::tick::{approach_pm, mul_div};

/// Бит маски слабости: закол каскада.
pub const W_CASC: u8 = 1;
/// Бит маски слабости: нет ноги с объёмом.
pub const W_VOL: u8 = 2;
/// Окно ступеней каскада, минут (`h ≥ t − DAY`).
const DAY: usize = 1440;
const NO_B: u32 = u32::MAX;

/// Ступень каскада: минута пивота, значение `hi` в раме, минута закола (`NO_B` — не заколота).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Step {
    h: u32,
    v: i64,
    b: u32,
}

/// Параметры шага каскада версии цены: постановка `set`, допуск закола `tol` (рама), полуширина пивота `kk`, окно заколов `kw` (для чистки).
#[derive(Debug, Clone, Copy)]
pub struct CPar {
    pub set: usize,
    pub tol: i64,
    pub kk: usize,
    pub kw: usize,
}

impl CPar {
    /// Параметры задания `cfg` для версии цены `lp` (рама) с постановкой `set`: `tol = max(kt·|lp|, шаг цены)`.
    pub fn of(cfg: &SigCfg, lp: i64, set: usize, tick: i64) -> CPar {
        CPar {
            set,
            tol: (mul_div(lp.abs(), cfg.kt_pm, 100_000) as i64).max(tick),
            kk: cfg.kk,
            kw: cfg.kw_min,
        }
    }
}

/// Максимум минуты в раме стороны (`None` — нет данных).
#[inline]
fn hi_of(sym: &Sym, s: i64, m: usize) -> Option<i64> {
    (sym.o[m] != 0).then(|| if s > 0 { sym.h[m] } else { -sym.l[m] })
}

/// Состояние каскада одного уровня и задания: ступени, видимые к минуте после последнего шага.
#[derive(Debug, Default, Clone)]
pub struct Casc {
    st: Vec<Step>,
}

impl Casc {
    /// Шаг закрытой минуты `m`: заколы и выбывание ступеней по её бару, затем пивот `h = m − kk` (виден с `m + 1`), чистка по возрасту и окну `kw`.
    pub fn push(&mut self, sym: &Sym, s: i64, p: &CPar, m: usize) {
        if let Some(hm) = hi_of(sym, s, m) {
            let cm = s * sym.c[m];
            let mu = m as u32;
            self.st.retain_mut(|x| {
                if x.b != NO_B {
                    return true;
                }
                if hm >= x.v + p.tol && cm < x.v {
                    x.b = mu;
                    true
                } else {
                    cm < x.v
                }
            });
        }
        if m >= 2 * p.kk {
            let h = m - p.kk;
            if h >= p.set {
                if let Some(v) = hi_of(sym, s, h) {
                    let strict = (h - p.kk..=m)
                        .filter(|&j| j != h)
                        .all(|j| hi_of(sym, s, j).is_none_or(|w| v > w));
                    if strict {
                        self.st.push(Step {
                            h: h as u32,
                            v,
                            b: NO_B,
                        });
                    }
                }
            }
        }
        // ступень старше суток и закол раньше окна `kw` к минуте `m + 1` уже не считаются
        let t1 = m + 1;
        self.st
            .retain(|x| x.h as usize + DAY >= t1 && (x.b == NO_B || x.b as usize + p.kw >= t1));
    }

    /// Состояние к минуте `t` заново (смена версии цены, рождение уровня): шаги минут `[max(set, t − 1440), t)`.
    pub fn rebuild(&mut self, sym: &Sym, s: i64, p: &CPar, t: usize) {
        self.st.clear();
        for m in p.set.max(t.saturating_sub(DAY))..t {
            self.push(sym, s, p, m);
        }
    }

    /// Ступеней в состоянии (заколотых и живых, в т. ч. вне полосы).
    pub fn len(&self) -> usize {
        self.st.len()
    }

    pub fn is_empty(&self) -> bool {
        self.st.is_empty()
    }

    /// Число заколотых ступеней в полосе `[kl, kh]` (тысячные % от `|lp|`) под уровнем `lp` на минуте `t` (закол не раньше `t − kw`, пивот не раньше `t − 1440`).
    pub fn count(&self, cfg: &SigCfg, lp: i64, t: usize) -> u32 {
        let a = i128::from(lp.abs());
        let (lo, hi) = (a * i128::from(cfg.kl_pm), a * i128::from(cfg.kh_pm));
        self.st
            .iter()
            .filter(|x| {
                let d = i128::from(lp - x.v) * 100_000;
                x.b != NO_B
                    && (x.b as usize) < t
                    && x.b as usize + cfg.kw_min >= t
                    && x.h as usize + DAY >= t
                    && d >= lo
                    && d <= hi
            })
            .count() as u32
    }
}

/// Нога с объёмом на минуте `t`: `(слабый, отношение ×1000)` — отношение оборота ноги на минуту к обороту суток перед ней на минуту (−1 — базы нет).
/// Слабый — нет базы (история короче `ob + ow + 1440` минут, оборот суток 0), оборот ноги < `ov` или, при `om > 0`, ход ноги к уровню < `om`.
pub fn vol_leg(sym: &Sym, cfg: &SigCfg, s: i64, t: usize) -> (bool, i64) {
    let (ow, ob) = (cfg.ow_min, cfg.ob_min);
    if ow == 0 || t < ob + ow + DAY {
        return (true, -1);
    }
    let (e, b) = (t - ob, t - ob - ow);
    let q = i128::from(sym.pq[e] - sym.pq[b]);
    let base = i128::from(sym.pq[b] - sym.pq[b - DAY]);
    if base <= 0 {
        return (true, -1);
    }
    let den = base * ow as i128;
    let ratio = (q * DAY as i128 * 1000 / den) as i64;
    let vol_ok = q * DAY as i128 * 1000 >= i128::from(cfg.ov_m) * den;
    let mv_ok = cfg.om_pm == 0 || approach_pm(sym, s, e, ow).is_some_and(|a| a >= cfg.om_pm);
    (!(vol_ok && mv_ok), ratio)
}

/// Признаки слабого пробоя на минуте `t` с нуля (метка `wm = 2` на выходе, тесты): `(маска W_*, ступеней заколото, отношение объёма ×1000)`.
/// Каскад — по версии цены `lp` с постановкой `set`; выключенный признак — 0 в маске и значении.
pub fn weak_at(
    sym: &Sym,
    cfg: &SigCfg,
    s: i64,
    (lp, set): (i64, usize),
    t: usize,
) -> (u8, u32, i64) {
    let mut mask = 0;
    let mut n = 0;
    if cfg.kc > 0 {
        let p = CPar::of(cfg, lp, set, sym.tick());
        let mut c = Casc::default();
        c.rebuild(sym, s, &p, t);
        n = c.count(cfg, lp, t);
        if n >= u32::from(cfg.kc) {
            mask |= W_CASC;
        }
    }
    let mut r = 0;
    if cfg.ov_m > 0 {
        let (w, rr) = vol_leg(sym, cfg, s, t);
        r = rr;
        if w {
            mask |= W_VOL;
        }
    }
    (mask, n, r)
}
