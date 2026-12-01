//! Фаза 1, свежесть уровня: §13.14 (`fresh_ok`), ожидание и проторговка `fw` (TK-747), `fq`/`ra` (TK-761).

use super::mul_div;
use crate::breakout::data::{Sym, HALF_DAYS, START_DAY};
use crate::breakout::levels::{pierce_tol, Level};
use crate::breakout::params::SigCfg;

pub(super) fn half_of_day(day: usize) -> usize {
    usize::from(day >= START_DAY + HALF_DAYS)
}

/// §13.14 «свежий уровень»: допуск кандидата (уровень `lv`, минута `t`), цена версии `lp` в длинной раме (`s` — сторона). По закрытым
/// минутам ≤ `t−1`. (а) последнее касание (high/low не ниже `lp − |lp|·τ`, минутки без данных не в счёт) не старше H минут,
/// окно — от бара первого пивота; (б) в минутах `t−K … t−1` не меньше `K·share/100` закрытий строго ниже `lp` и не дальше `b` %
/// от него, и ни одного закрытия на уровне или за ним. Допуск — (а) или (б); правило выключено — всегда `true`.
/// TK-668: уровень источника (`lv.src ≠ 0`, ключ `lx`) всегда допущен — у вчерашнего экстремума, недельного экстремума и POC отскоков нет, давность
/// касания не определена; ключи `fh/fk/fm/fb` в строке варианта остаются, но для таких уровней игнорируются (защита от повторных подходов — `pb`).
pub fn fresh_ok(sym: &Sym, cfg: &SigCfg, lv: &Level, s: i64, lp: i64, t: usize) -> bool {
    if lv.src != 0 || !cfg.fresh_on() {
        return true;
    }
    if cfg.fr_h_min > 0 {
        let tau = mul_div(lp.abs(), cfg.lv.tau_pm, 100_000) as i64;
        let band = lp - tau;
        let lo = (lv.first_bar as usize * cfg.lv.tf_min).max(t.saturating_sub(cfg.fr_h_min));
        let touch = |m: usize| sym.o[m] != 0 && (if s > 0 { sym.h[m] } else { -sym.l[m] }) >= band;
        if (lo..t).any(touch) {
            return true;
        }
    }
    if cfg.fr_share > 0 {
        let lim = mul_div(lp.abs(), cfg.fr_b_pm, 100_000) as i64;
        let need = cfg.fr_k * cfg.fr_share / 100;
        let mut n_in = 0usize;
        let mut beyond = false;
        for m in t.saturating_sub(cfg.fr_k)..t {
            if sym.o[m] == 0 {
                continue;
            }
            let c = s * sym.c[m];
            if c >= lp {
                beyond = true;
                break;
            }
            if lp - c <= lim {
                n_in += 1;
            }
        }
        if !beyond && n_in >= need {
            return true;
        }
    }
    false
}

/// TK-761 (`fq`): закрытие минуты `m` в полосе проторговки — на нашей стороне уровня (`s·c ≤ lp`) и не дальше `lim` (×1e8) от него.
#[inline]
pub fn fq_in_band(sym: &Sym, s: i64, lp: i64, lim: i64, m: usize) -> bool {
    let c = s * sym.c[m];
    c <= lp && lp - c <= lim
}

/// TK-761 (`fq`, В-233 «если цена ушла выше 2% то все»): было ли в `[set, t)` закрытие на нашей стороне дальше `lim` от уровня (отрыв убивает сетап навсегда).
pub fn fq_drift_back(sym: &Sym, s: i64, lp: i64, lim: i64, set: usize, t: usize) -> bool {
    (set..t).any(|m| sym.o[m] != 0 && lp - s * sym.c[m] > lim)
}

/// TK-761 (`fq`): длина цепи проторговки, кончающейся минутой `t − 1` — минут с данными подряд в `[set, t)` с закрытием в полосе (`fq_in_band`), не больше `cap`; пустые минуты не считаются и цепь не рвут.
pub fn fq_run_back(
    sym: &Sym,
    s: i64,
    lp: i64,
    lim: i64,
    set: usize,
    t: usize,
    cap: usize,
) -> usize {
    let mut n = 0;
    for m in (set..t).rev() {
        if n >= cap {
            break;
        }
        if sym.o[m] == 0 {
            continue;
        }
        if !fq_in_band(sym, s, lp, lim, m) {
            break;
        }
        n += 1;
    }
    n
}

/// TK-761 (`ra`): последнее закрытие с данными в минутах `[m − 60, m]` (×1e8, настоящая цена); нет — `None`.
fn close_at_or_before(sym: &Sym, m: usize) -> Option<i64> {
    (m.saturating_sub(60)..=m)
        .rev()
        .find(|&k| sym.o[k] != 0)
        .map(|k| sym.c[k])
}

/// TK-761 (`ra`, В-233 «резкий подход»): изменение закрытия `c(t−1) / c(t−1−w) − 1` в сторону уровня (лонг — рост, шорт — падение), тысячные процента (как `ra`); по закрытым минутам `< t`.
/// Закрытие пустой минуты — последнее с данными не раньше 60 минут; значения нет или `t < w + 1` — `None`.
pub fn approach_pm(sym: &Sym, s: i64, t: usize, w: usize) -> Option<i64> {
    if w == 0 || t < w + 1 {
        return None;
    }
    let c1 = close_at_or_before(sym, t - 1)?;
    let c0 = close_at_or_before(sym, t - 1 - w)?;
    if c0 <= 0 {
        return None;
    }
    Some((i128::from(s * (c1 - c0)) * 100_000 / i128::from(c0)) as i64)
}

/// TK-747 (`fw`, В-195, В-196, В-197) свежесть по владельцу: допуск кандидата пивотного уровня (`(set, ext)` — минута постановки версии цены `Level::fresh_at` и минута экстремума её последнего присоединившегося пивота `Level::ext_at`; минута `t`), цена версии `lp` в длинной раме (`s` — сторона), `touched` —
/// после постановки уровня была минута с high не ниже `lp − допуск прокола` (по минутам ≤ `t−1`, ведёт `candidates_group`). Постановка — подтверждение последнего присоединившегося (нового) пивота:
/// без нового пивота, «заметившего» старые (в окне `l` суток) пивоты, уровня и постановки нет. Допуск — все условия сразу: (1) `t − экстремум пивота ≥ fw` (TK-787: окно `fw` и `fx` считается от самого пивота, не от подтверждения; вход раньше подтверждения (`t < set`) невозможен);
/// (2) было касание; (3) проторговка в окне `[t − fk, t)` (окно может начинаться до постановки; `fm = 0` — доли нет, `fc` — правило закрытия у уровня): не меньше `доля fm` закрытий строго ниже `lp` и не дальше `fb` от него, ни одного закрытия
/// на уровне или за ним (минуты без данных пропускаются, как в `fresh_ok`). Уровни источника (`src ≠ 0`) допущены всегда — вызывающий их не проверяет.
pub fn fresh_fw_ok(
    sym: &Sym,
    cfg: &SigCfg,
    (set, ext): (usize, usize),
    s: i64,
    lp: i64,
    touched: bool,
    t: usize,
) -> bool {
    fw_reject(sym, cfg, (set, ext), s, lp, touched, t).is_none()
}

/// `fresh_fw_ok` с шагом отсева (TK-809, аудит E1: счётчик — у вызывающего, `Diag::fw`): `None` — допущен; `Some(k)` — отсеян на шаге `k`
/// (0 — ожидание `fw` / до подтверждения, 1 — нет касания, 2 — проторговка, 3 — окно `fx` истекло).
pub fn fw_reject(
    sym: &Sym,
    cfg: &SigCfg,
    (set, ext): (usize, usize),
    s: i64,
    lp: i64,
    touched: bool,
    t: usize,
) -> Option<usize> {
    if t < set || t < ext + cfg.fw_min {
        return Some(0);
    }
    // TK-768 (`fx`, TK-787: от экстремума пивота): окно «от пивота» закрыто — вход только после нового пивота (новая постановка `set`)
    if cfg.fx_min > 0 && t > ext + cfg.fx_min {
        return Some(3);
    }
    if !touched {
        return Some(1);
    }
    // части проторговки (критик цикла, Д2): доля `fm` (0 — нет) и запрет закрытия у уровня `fc` (1 — на уровне и за ним, 2 — дальше допуска прокола, 0 — нет)
    if cfg.fr_share == 0 && cfg.fc == 0 {
        return None;
    }
    let lim = mul_div(lp.abs(), cfg.fr_b_pm, 100_000) as i64;
    // `bt` (TK-751): допуск — шаг биржи на проверяемой минуте (без `bt` — шаг монеты, один на все минуты)
    let bt = cfg.lv.bt;
    let beyond_tol_at = |m: usize| lp + pierce_tol(sym.tick_at(m, bt), lp);
    // окно `[t − fk, t)` (критик 15, В-197): допуск пересчитывается на каждой минуте — повторный подход через сутки заново набирает проторговку и касание
    let from = t.saturating_sub(cfg.fr_k);
    let (mut n_in, mut n_data) = (0usize, 0usize);
    for m in from..t {
        if sym.o[m] == 0 {
            continue;
        }
        n_data += 1;
        let c = s * sym.c[m];
        if match cfg.fc {
            0 => false,
            2 => c > beyond_tol_at(m),
            _ => c >= lp,
        } {
            return Some(2);
        }
        if c < lp && lp - c <= lim {
            n_in += 1;
        }
    }
    if cfg.fr_share == 0 {
        return None;
    }
    // доля — от минут с данными (пустые минуты долю не занижают)
    let ok = n_data > 0 && n_in * 100 >= n_data * cfg.fr_share;
    (!ok).then_some(2)
}

/// TK-749: независимые части допуска `fresh_fw_ok` — (окно от пивота `fw` / `fx` и не раньше подтверждения, касание, доля проторговки, нет закрытия по правилу `fc`); без счётчиков, части те же, что в `fresh_fw_ok` (доля `fm = 0` и `fc = 0` — часть сдана).
pub fn fw_parts(
    sym: &Sym,
    cfg: &SigCfg,
    (set, ext): (usize, usize),
    s: i64,
    lp: i64,
    touched: bool,
    t: usize,
) -> [bool; 4] {
    let lim = mul_div(lp.abs(), cfg.fr_b_pm, 100_000) as i64;
    let beyond_tol = lp + pierce_tol(sym.tick(), lp);
    let from = t.saturating_sub(cfg.fr_k);
    let (mut n_in, mut n_data, mut beyond) = (0usize, 0usize, false);
    for m in from..t {
        if sym.o[m] == 0 {
            continue;
        }
        n_data += 1;
        let c = s * sym.c[m];
        if match cfg.fc {
            0 => false,
            2 => c > beyond_tol,
            _ => c >= lp,
        } {
            beyond = true;
        }
        if c < lp && lp - c <= lim {
            n_in += 1;
        }
    }
    [
        t >= set && t >= ext + cfg.fw_min && (cfg.fx_min == 0 || t <= ext + cfg.fx_min),
        touched,
        // доля — от минут с данными (пустые минуты долю не занижают)
        cfg.fr_share == 0 || (n_data > 0 && n_in * 100 >= n_data * cfg.fr_share),
        !beyond,
    ]
}
