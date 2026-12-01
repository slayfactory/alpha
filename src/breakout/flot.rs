//! TK-808 (`gk`, `gs`, `gp`): лесенка первой пачки. Владелец 01.12: «заход на n денег первой пачкой, и чем выше поднимаемся тем больше продаём
//! снижая риски, допустим на 4 лимитки разделить первую пачку на уменьшение».
//!
//! Рама стороны (`s·цена`): уровень `lp` сверху, вход первой пачки `p0` ниже него, стоп ниже входа. Ступень 1 — вход первой пачки по ленте
//! (как сейчас), доля `w₁/Σw` её денег. Ступени `j = 2…K` — лимитки, поставленные в момент входа + `lat`, на `p0 − (j−1)·gs·s` (доли цены `p0`,
//! `s` — стоп от входа), округление к `p0` до шага цены; доля `wⱼ/Σw`. Исполнение — правило `mk`: первая сделка строго за ценой заявки после
//! постановки, цена = заявка, мейкер. Снятие неисполненных — по раньшему: первый тейк любой пачки позиции, выход ступени 1, сделка на уровне
//! или за ним. Стоп всех ступеней — цена стопа ступени 1 (механизм `s2`). Ступень — отдельный лот (`sim_fill_mem` от своего входа).
//!
//! Не горячий путь стратегии: один разбор ленты на сделку; ступеней ≤ 8, размер — на сделку.

use super::params::ExitCfg;

/// Ступеней не больше (`gk ∈ [2, 8]`).
pub const GK_MAX: usize = 8;

/// Вес ступени `j` (1…K): `gp = 0` — растут 1:2:…:K, 1 — поровну, 2 — удвоение 1:2:4:…, 3 — убывают K:…:2:1 (TK-812, прочтение «на уменьшение»).
pub fn weight(gp: u8, j: usize, k: usize) -> i64 {
    match gp {
        0 => j as i64,
        1 => 1,
        2 => 1i64 << (j - 1),
        _ => (k + 1 - j) as i64,
    }
}

/// Размеры ступеней 1…K (мкУЕ) из денег первой пачки `lot`: `lot·wⱼ/Σw` вниз, остаток — последней ступени (сумма = `lot`).
pub fn sizes(lot: i64, gk: u8, gp: u8) -> Vec<i64> {
    let k = usize::from(gk);
    let sw: i64 = (1..=k).map(|j| weight(gp, j, k)).sum();
    let mut v: Vec<i64> = (1..=k).map(|j| lot * weight(gp, j, k) / sw).collect();
    let rest = lot - v.iter().sum::<i64>();
    if let Some(x) = v.last_mut() {
        *x += rest;
    }
    v
}

/// Цены лимиток ступеней 2…K (рама): `p0 − d`, `d = |p0|·(j−1)·gs·s / 10⁷` (`gs` — %, `s_pm` — тысячные процента), округление `d` вниз до
/// шага `tick` (к `p0`); шага нет (`None`, `≤ 0`) — без округления.
pub fn limits(p0: i64, ex: &ExitCfg, tick: Option<i64>) -> Vec<i64> {
    (2..=i64::from(ex.gk))
        .map(|j| {
            let d = (i128::from(p0.abs()) * i128::from((j - 1) * ex.gs_pct * ex.s_pm) / 10_000_000)
                as i64;
            let d = match tick {
                Some(t) if t > 0 => d - d.rem_euclid(t),
                _ => d,
            };
            p0 - d
        })
        .collect()
}

/// Исход лимитки ступени: исполнена в `ms` (цена — лимит) или снята в `ms` с причиной.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StepEnd {
    pub ms: i64,
    pub filled: bool,
    pub why: &'static str,
}

/// Разбор ленты для ступеней 2…K. `next` — сделки строго после входа ступени 1 (время мс, настоящая цена); `s` — знак рамы; `lp` — уровень (рама);
/// `live` — момент постановки (вход + `lat`): исполняют только сделки строго позже; `lims` — лимиты по убыванию (рама); `until` — снятие без
/// исполнения (раньшее из выхода и первого тейка ступени 1, первого тейка второй пачки) с причиной. `on_fill(k, ms)` — ступень `k` (0 — ступень 2)
/// исполнена: считает её лот и возвращает время первого тейка (оно снимает оставшиеся, если раньше `until`).
pub fn scan(
    next: &mut dyn FnMut() -> Option<(i64, i64, bool)>,
    s: i64,
    lp: i64,
    live: i64,
    lims: &[i64],
    mut until: (i64, &'static str),
    on_fill: &mut dyn FnMut(usize, i64) -> Option<i64>,
) -> Vec<StepEnd> {
    let mut out = Vec::with_capacity(lims.len());
    while out.len() < lims.len() {
        let Some((ms, px, _)) = next() else {
            break;
        };
        if ms >= until.0 {
            break;
        }
        let p = s * px;
        if p >= lp {
            until = (ms, "trade at or beyond the level");
            break;
        }
        if ms <= live {
            continue;
        }
        while out.len() < lims.len() && p < lims[out.len()] {
            let k = out.len();
            out.push(StepEnd {
                ms,
                filled: true,
                why: "trade past the limit",
            });
            if let Some(ft) = on_fill(k, ms) {
                if ft < until.0 {
                    until = (ft, "first take of a ladder step");
                }
            }
        }
    }
    while out.len() < lims.len() {
        out.push(StepEnd {
            ms: until.0,
            filled: false,
            why: until.1,
        });
    }
    out
}
