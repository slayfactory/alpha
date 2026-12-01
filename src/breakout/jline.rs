//! TK-773b (`jw`, В-235 «попытка найти наклонную линию и в нее пихнуть треть»): наклонная линия на минутках, причинно.
//!
//! Всё — в раме стороны (`s·цена`, уровень `lp`, цена подходит снизу): для шорта это восходящая поддержка (минимумы low), для лонга — нисходящее сопротивление.
//! Пивот минуты `h` — строгий максимум `hi` рамы в `[h − k, h + k]` (пустые минуты не сравниваются), подтверждён закрытием `h + k`, виден с минуты `h + k + 1`.
//! Пивот годен для уровня, если `h ≥` постановки версии цены и `hi ≤ lp` (не за уровнем). На каждом новом пивоте `P2` кандидат — прямая `P1 → P2`
//! с наименьшим наклоном в раме среди годных `P1` (`P2 − P1 ≥ jg`, `t − P1 ≤ ja`; все прочие пивоты под ней), наклон строго < 0 (рама убывает).
//! Кандидат принят, если: |наклон| ≤ `jx` %/ч цены линии; ни одна минута `(P1, t)`, кроме `P2`, не заходит за линию дальше допуска; на минуте `t`
//! линия дальше края зоны входа и ближе `jd` % к уровню. Принятый кандидат сменяет активную линию; отвергнутый её не трогает.
//! Активная линия умирает на первой минуте, где `hi ≥ линия + допуск` (минута срабатывания — сигнал, если её примет вызывающий),
//! где `P1` старше `ja` или линия вышла из полосы. Цены — i64 ×1e8, значения линии — i128, без f64.
//!
//! TK-813 (`jt = n > 1`): пивоты — на `n`-минутных барах (сетка `[b·n, b·n + n)` от начала данных): бар `b` — пивот, если его максимум строго больше
//! максимумов баров `[b − k, b + k]`, подтверждён закрытием бара `b + k` (виден с минуты `(b + k + 1)·n`); точка — минута экстремума бара (первая из равных);
//! бар годен, если начинается не раньше постановки версии цены. «Никто не за линией» — экстремумы баров между точками (без баров `P1`, `P2`).
//! `jg`, `ja`, наклон, полоса, срабатывание — как на минутках (в минутах). `n = 1` — прежний путь без изменений.

/// Прямая через две минуты (`x1 < x2`) и значения рамы в них.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ln {
    pub x1: usize,
    pub v1: i64,
    pub x2: usize,
    pub v2: i64,
}

impl Ln {
    /// Значение линии на минуте `m` (рама ×1e8, усечение к нулю).
    pub fn at(&self, m: usize) -> i64 {
        let dx = (self.x2 - self.x1) as i128;
        let dm = m as i128 - self.x1 as i128;
        self.v1 + (i128::from(self.v2 - self.v1) * dm / dx) as i64
    }
}

/// Пороги линии одного задания; `zone_lo` — край зоны входа в раме (линия должна быть строго ниже), `far` — `lp − jd %` (строго выше), `tol` — допуск пробоя.
#[derive(Debug, Clone, Copy)]
pub struct JPar {
    pub k: usize,
    pub g: usize,
    pub a: usize,
    pub x_pm: i64,
    pub tol: i64,
    /// TK-813 (`jt`): минут в баре пивотов (1 — минутки).
    pub n: usize,
}

/// Экстремум бара `b` (`n` минут): (минута, значение); `None` — в баре нет данных.
fn bar_hi(hi: &dyn Fn(usize) -> Option<i64>, n: usize, b: usize) -> Option<(usize, i64)> {
    let mut best: Option<(usize, i64)> = None;
    for m in b * n..(b + 1) * n {
        if let Some(v) = hi(m) {
            if best.is_none_or(|(_, w)| v > w) {
                best = Some((m, v));
            }
        }
    }
    best
}

/// Состояние линии одного уровня одного задания.
#[derive(Debug, Default, Clone)]
pub struct JLine {
    piv: Vec<(usize, i64)>,
    pub act: Option<Ln>,
    /// TK-813 (выписка `P42_PDIAG_J`): дальний этап, до которого дошёл кандидат: 1 — годный пивот, 2 — пара `P1`, `P2` (`jg`, `ja`),
    /// 3 — минимумы растут (рама убывает), 4 — наклон ≤ `jx`, 5 — между точками никто не за линией, 6 — линия в полосе (принята). Решений не меняет.
    pub why: u8,
    /// TK-813 (выписка): причина смерти последней принятой линии: 1 — `P1` старше `ja`, 2 — линия вышла из полосы, 3 — минута пробила линию.
    pub died: u8,
    /// TK-814 (`jn`): линия последнего срабатывания (ставит `step` вместе с порогом; возраст линии на пробое — `t − x1`).
    pub hit: Option<Ln>,
}

impl JLine {
    /// Шаг минуты `t`: подтверждение пивота `t − k − 1`, возможная смена линии, проверка срабатывания. `hi(m)` — максимум рамы минуты (`None` — нет данных),
    /// `band = (zone_lo, far)`, `set` — постановка версии цены. Возвращает порог срабатывания (`линия(t) + tol`), если минута `t` пробила активную линию (линия умерла).
    pub fn step(
        &mut self,
        hi: &dyn Fn(usize) -> Option<i64>,
        p: &JPar,
        (lp, set, t): (i64, usize, usize),
        band: (i64, i64),
    ) -> Option<i64> {
        let in_band = |v: i64| v < band.0 && v > band.1;
        if p.n > 1 {
            self.bar_pivot(hi, p, (lp, set, t), &in_band);
        } else if t > 2 * p.k {
            let h = t - p.k - 1;
            if let Some(v) = hi(h) {
                let strict = (h - p.k..=h + p.k)
                    .filter(|&m| m != h)
                    .all(|m| hi(m).is_none_or(|w| v > w));
                if strict && h >= set && v <= lp {
                    self.piv.retain(|&(b, _)| t - b <= p.a);
                    self.try_line(hi, p, (h, v), (lp, set, t), &in_band);
                    self.piv.push((h, v));
                }
            }
        }
        let ln = self.act?;
        let lt = ln.at(t);
        if t - ln.x1 > p.a || !in_band(lt) {
            self.act = None;
            self.died = if t - ln.x1 > p.a { 1 } else { 2 };
            return None;
        }
        if hi(t).is_some_and(|v| v >= lt + p.tol) {
            self.act = None;
            self.died = 3;
            self.hit = Some(ln);
            return Some(lt + p.tol);
        }
        None
    }

    /// TK-813 (`jt > 1`): пивот бара на границе бара `t = bt·n` (бары `< bt` закрыты).
    fn bar_pivot(
        &mut self,
        hi: &dyn Fn(usize) -> Option<i64>,
        p: &JPar,
        (lp, set, t): (i64, usize, usize),
        in_band: &dyn Fn(i64) -> bool,
    ) {
        let n = p.n;
        if t % n != 0 || t / n <= 2 * p.k {
            return;
        }
        let hb = t / n - p.k - 1;
        let Some((h, v)) = bar_hi(hi, n, hb) else {
            return;
        };
        let strict = (hb - p.k..=hb + p.k)
            .filter(|&b| b != hb)
            .all(|b| bar_hi(hi, n, b).is_none_or(|(_, w)| v > w));
        if strict && hb * n >= set && v <= lp {
            self.piv.retain(|&(b, _)| t - b <= p.a);
            self.try_line(hi, p, (h, v), (lp, set, t), in_band);
            self.piv.push((h, v));
        }
    }

    fn try_line(
        &mut self,
        hi: &dyn Fn(usize) -> Option<i64>,
        p: &JPar,
        (h, v2): (usize, i64),
        (_lp, set, t): (i64, usize, usize),
        in_band: &dyn Fn(i64) -> bool,
    ) {
        self.why = self.why.max(1);
        // наименьший наклон (v2 − vq) / (h − qb): сравнение дробей перекрёстным умножением
        let mut best: Option<(usize, i64)> = None;
        for &(qb, vq) in &self.piv {
            if qb < set || h - qb < p.g || t - qb > p.a {
                continue;
            }
            let better = best.is_none_or(|(bb, bv)| {
                i128::from(v2 - vq) * ((h - bb) as i128) < i128::from(v2 - bv) * ((h - qb) as i128)
            });
            if better {
                best = Some((qb, vq));
            }
        }
        let Some((qb, vq)) = best else {
            return;
        };
        self.why = self.why.max(2);
        if v2 >= vq {
            return;
        }
        self.why = self.why.max(3);
        let ln = Ln {
            x1: qb,
            v1: vq,
            x2: h,
            v2,
        };
        let lt = ln.at(t);
        // |наклон| за час ≤ jx % цены линии: |Δv|·60·1e5 ≤ |lt|·jx·Δx
        if p.x_pm > 0
            && i128::from(vq - v2) * 60 * 100_000
                > i128::from(lt.abs()) * i128::from(p.x_pm) * (h - qb) as i128
        {
            return;
        }
        self.why = self.why.max(4);
        let beyond = if p.n > 1 {
            // TK-813: экстремумы баров между баром `P1` и текущим, кроме бара `P2`
            let (b1, b2) = (qb / p.n, h / p.n);
            ((b1 + 1)..t / p.n)
                .filter(|&b| b != b2)
                .any(|b| bar_hi(hi, p.n, b).is_some_and(|(m, w)| w > ln.at(m) + p.tol))
        } else {
            ((qb + 1)..t)
                .filter(|&m| m != h)
                .any(|m| hi(m).is_some_and(|w| w > ln.at(m) + p.tol))
        };
        if beyond {
            return;
        }
        self.why = self.why.max(5);
        if in_band(lt) {
            self.why = 6;
            self.act = Some(ln);
        }
    }
}
