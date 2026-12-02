//! TK-832 (`sw`, `swr`, `swd`, `swt`, В-246): перепробой после закола — фаза 1, по минуткам.
//!
//! Данные (поля фиксированного размера, без аллокаций на событие): метка сигнала `SwTag` (случай, экстремум закола `E` i64 e8, глубина в целых тысячных NATR,
//! минуты прокола и возврата). Состояние закола не лежит в структуре уровня: прокол ведёт проход `cands_pass` (минута и версия цены), окно возврата и случай
//! считает `sweep_scan` по минуткам монеты после прохода уровня; результат — «рождённый» уровень с ценой перепробоя (`Level` с одним членом `E`), который
//! тот же проход обходит как обычный уровень (все правила R2 — от новой цены). `sw = 0` — ничего не создаётся.

use crate::breakout::data::{Sym, N_MIN, SCALE};
use crate::breakout::levels::{pierce_tol, Level, PivotMinutes};
use crate::breakout::params::SigCfg;

/// Срок жизни рождённого уровня перепробоя, минуты от его рождения (окно замера критика TK-832: перепробой не позже 24 ч после возврата).
pub const SW_LIFE_MIN: usize = 1440;
/// Биты маски `sw`: (б) ступени каскада при целом первом уровне, (в) весь сетап, (а) экстремум закола — подтверждённый пивот.
pub const SW_B: u8 = 1;
pub const SW_V: u8 = 2;
pub const SW_A: u8 = 4;

/// Метка закола на кандидате и сигнале: `case = 0` — обычный уровень (не перепробой).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SwTag {
    /// 0 нет; 1 = (б); 2 = (в); 4 = (а).
    pub case: u8,
    /// Экстремум закола `E` в раме стороны (×1e8): наибольший high рамы с минуты прокола до минуты возврата включительно.
    pub e: i64,
    /// Глубина закола за самый дальний член сетапа, целые тысячные NATR минуты прокола (0 — не глубже дальнего члена).
    pub depth_m: i32,
    /// Минута прокола (первая минута с high рамы дальше цены версии + допуск).
    pub tp: u32,
    /// Минута возврата (закрытие на нашей стороне ближнего уровня).
    pub tr: u32,
    /// `swc = 1` (PS-1135): у рождённого уровня свой счёт сделок — ключ портфеля отделён от заколотого уровня.
    pub own: bool,
    /// `swb` (PS-1136): 0 — вход на подходе (второй заход); 1 — пробой `E` есть вход, стоп `max(H, N) + 1 шаг`; 2 — пробой `E` есть вход, стоп R2 `s` от `E`.
    pub brk: u8,
    /// `swb`: `N` — ближайший к `E` заколотый член сетапа (рама: наибольшая цена члена не выше `E`, не ниже ближнего уровня); 0 — нет метки.
    pub n: i64,
    /// `swb = 1`: цена стопа в раме (`−(max(H, N) + 1 шаг)` для шорта, `H` — крайняя цена против сделки от минуты возврата до сделки срабатывания); пишет фаза 1 по сделкам, 0 — нет.
    pub stop: i64,
}

/// Исход разбора закола.
pub enum SwOut {
    /// Возврата за `swr` минут нет — обычный прокол, как сейчас.
    NoReturn,
    /// Случай не (б) / (в) / (а) или не входит в маску `sw`.
    Mask,
    /// Глубже `swd` (или у минуты прокола нет NATR при заходе за дальний член).
    Deep,
    /// (а): подтверждение пивота позже срока жизни перепробоя.
    Late,
    /// Рождён уровень перепробоя.
    Spawn(Box<(Level, SwTag)>),
}

/// Закол уровня `lv` (версия цены `seg`, рама стороны `s`), прокол — на минуте `tp`. `natr` — единица глубины (ряд живости группы), `piv` — пивоты монеты
/// (`levels::pivot_minutes`, только при `sw & 4`).
pub fn sweep_scan(
    sym: &Sym,
    lv: &Level,
    (seg, s, tp): (usize, i64, usize),
    cfg: &SigCfg,
    natr: &[i32],
    piv: Option<&PivotMinutes>,
) -> SwOut {
    let lp = s * lv.segs[seg].1;
    let hi_of = |m: usize| if s > 0 { sym.h[m] } else { -sym.l[m] };
    let t_end = (tp + cfg.swr).min(N_MIN - 1);
    let (mut e, mut tm, mut tr) = (i64::MIN, tp, None);
    for m in tp..=t_end {
        if sym.o[m] == 0 {
            continue;
        }
        let hi = hi_of(m);
        if hi > e {
            (e, tm) = (hi, m);
        }
        if m > tp && s * sym.c[m] < lp {
            tr = Some(m);
            break;
        }
    }
    let Some(tr) = tr else {
        return SwOut::NoReturn;
    };
    let Some(mem) = lv.mem.get(seg).filter(|m| !m.is_empty()) else {
        return SwOut::Mask;
    };
    // самый ранний член (первый уровень) и самый дальний по ходу пробоя, рама
    let first = s * mem.iter().min_by_key(|x| x.0).map_or(0, |x| x.1);
    let far = mem.iter().map(|x| s * x.1).max().unwrap_or(lp);
    let tk = if cfg.lv.bt {
        sym.tick_at(tp, true)
    } else {
        sym.tick()
    };
    let in_b = e <= first + pierce_tol(tk, first.abs());
    let in_v = e > far + pierce_tol(tk, far.abs());
    let mask = cfg.sw;
    let tfm = cfg.lv.tf_min;
    let mut case = 0u8;
    let (mut conf, mut ext_m) = (0usize, tm);
    if mask & SW_B != 0 && in_b {
        case = SW_B;
    } else if mask & SW_V != 0 && in_v {
        case = SW_V;
    } else if mask & SW_A != 0 {
        if let Some(&(xm, cm)) = piv.and_then(|p| p.get(&((tm / tfm) as u32, e.abs()))) {
            (case, conf, ext_m) = (SW_A, cm as usize, xm as usize);
        }
    }
    if case == 0 {
        return SwOut::Mask;
    }
    // глубина за самый дальний член — в тысячных NATR минуты прокола; глубже `swd` — сетап мёртв
    let depth_m = if e > far {
        let nv = i64::from(
            tp.checked_sub(1)
                .and_then(|k| natr.get(k))
                .copied()
                .unwrap_or(-1),
        );
        if nv <= 0 {
            return SwOut::Deep;
        }
        let ratio = (i128::from(e - far) * i128::from(SCALE) / i128::from(far.abs().max(1))) as i64;
        ratio.saturating_mul(1000) / nv
    } else {
        0
    };
    if depth_m > cfg.swd_m {
        return SwOut::Deep;
    }
    let born = if case == SW_A {
        (tr + 1).max(conf)
    } else {
        tr + 1
    };
    if born > tr + SW_LIFE_MIN || born >= N_MIN {
        return SwOut::Late;
    }
    // цена перепробоя в раме: экстремум закола или ближний уровень; настоящая цена — модуль
    let px = if cfg.swt == 1 { lp } else { e }.abs();
    let bar = (tm / tfm) as u32;
    let b = born as u32;
    let lvl = Level {
        born: b,
        end: (born + SW_LIFE_MIN).min(N_MIN) as u32,
        segs: vec![(b, px)],
        first_bar: bar,
        mem: vec![vec![(bar, px)]],
        src: 0,
        why: 0,
        fresh: vec![b],
        ext: vec![ext_m as u32],
    };
    // `swb`: ближайший к `E` заколотый член сетапа — наибольшая цена члена в раме не выше `E` (не ниже ближнего уровня `lp`)
    let n = if cfg.swb != 0 {
        mem.iter()
            .map(|x| s * x.1)
            .filter(|&p| p <= e)
            .fold(lp, i64::max)
    } else {
        0
    };
    let tag = SwTag {
        case,
        e,
        depth_m: depth_m.clamp(0, i64::from(i32::MAX)) as i32,
        tp: tp as u32,
        tr: tr as u32,
        own: cfg.swc != 0,
        brk: cfg.swb,
        n,
        stop: 0,
    };
    SwOut::Spawn(Box::new((lvl, tag)))
}
