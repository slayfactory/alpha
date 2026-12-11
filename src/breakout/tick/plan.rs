//! Фаза 2, план выхода: исход сделки (`TickOut`, `TLeg`), лоты тейков, единицы расстояний (`Units`), контекст уровня (`LevelCtx`).

use super::sigs::TSig;
use super::sim::Cursor;
use super::src::TradeSrc;
use crate::breakout::data::{ColSpec, Sym};
use crate::breakout::orders::OrdEv;
use crate::breakout::params::{
    ExitCfg, SigCfg, N_UNITS, U_CW, U_LS, U_NX, U_SL, U_SN, U_TNO, U_TP, U_TR, U_XB,
};
use crate::breakout::trade::{ExitKind, NOTIONAL_U};
use crate::breakout::Side;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TLeg {
    pub ms: i64,
    /// Настоящая цена исполнения (не рама).
    pub px: i64,
    pub u: i64,
    pub maker: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TickOut {
    pub entry_ms: i64,
    pub entry_px: i64,
    pub legs: Vec<TLeg>,
    pub exit_ms: i64,
    pub kind: ExitKind,
    pub takes: u32,
    /// Цена последней сделки до 00:00 UTC конца суток `g` (настоящая цена), для суток входа … суток перед выходом.
    pub marks: Vec<(usize, i64)>,
    /// v22 (`tl`): выставленный лимитный приказ трейла — (мс срабатывания, настоящая цена ×1e8); `None` — приказа не было (`tl = 0` или трейл не срабатывал).
    pub tl: Option<(i64, i64)>,
    /// TK-681 (`sm`): стоп от уровня (`sl`, `cw`) или порог `nx` на входе — [сдвинут нижним зажимом `sm`, прежний зажим `вход − 1e-8` сработал бы].
    pub floor: [bool; 2],
    /// TK-743 (`--keep-orders`): журнал заявок лота — поставлена / сдвинута / исполнена / снята; без ключа пуст (память не выделяется).
    pub ord: Vec<OrdEv>,
    /// TK-870 (`rm`): the fate of the maker return order — 0 none, 1 filled (maker), 2 given up (the price went `rx` beyond the threshold: the market exit), 3 another exit (stop, ...) while it stood, 4 still standing at the end of data, 5 marketable on arrival (the price was already through it: the market exit as without `rm`).
    pub rtm: u8,
    /// TK-968 (`xbe`): the fate of the row for this lot — 0 no row / the lot was not open at its arrival / out before any print after it; 1 armed (the first print after the arrival was
    /// in profit: the stop stands at the entry price); 2 the first print was at or beyond the entry price (dropped under `xbm = 1`, the exit at that print under `xbm = 0`).
    pub xbe: u8,
}

/// Множитель ступени `i` лестницы тейков в тысячных NATR (§13.12): `t_low + (t_high − t_low)·(i/(n−1))^γ`; γ = 1 — прежняя
/// целая арифметика, концы лестницы не двигаются при любом γ.
pub fn tp_mult_m(ex: &ExitCfg, i: i64, n: i64) -> i64 {
    if ex.tp_gamma_m == 1000 || i == 0 || i == n - 1 {
        return ex.t_low_m + (ex.t_high_m - ex.t_low_m) * i / (n - 1);
    }
    let x = (i as f64 / (n - 1) as f64).powf(ex.tp_gamma_m as f64 / 1000.0);
    ex.t_low_m + ((ex.t_high_m - ex.t_low_m) as f64 * x).round() as i64
}

/// Доли ступеней в мкУЕ (§13.12): вес ∝ `1 + κ·i/(n−1)`, сумма — `q` от позиции, остаток целого деления — последней ступени;
/// κ = 0 — прежний равный лот.
pub fn tp_lots(ex: &ExitCfg) -> Vec<i64> {
    tp_lots_n(ex, NOTIONAL_U)
}

/// То же для лота размера `notional` (мкУЕ): §13.19 — два входа по 50 %.
pub fn tp_lots_n(ex: &ExitCfg, notional: i64) -> Vec<i64> {
    let n = ex.n_tp as i64;
    if ex.tp_kappa_m == 0 {
        return vec![notional * ex.q_pct / (ex.q_den * n); ex.n_tp];
    }
    let total = notional * ex.q_pct / ex.q_den;
    let w: Vec<i128> = (0..n)
        .map(|i| i128::from(1000 * (n - 1) + ex.tp_kappa_m * i))
        .collect();
    let sw: i128 = w.iter().sum();
    let mut lots: Vec<i64> = w
        .iter()
        .map(|&x| (i128::from(total) * x / sw) as i64)
        .collect();
    let done: i64 = lots.iter().sum();
    if let Some(last) = lots.last_mut() {
        *last += total - done;
    }
    lots
}

/// TK-697 (`tn`): план тейков позиции с первым тейком у следующего уровня (определение — у `ExitCfg::tn_pct`): цены (рама), лоты (мкУЕ) и исходные номера
/// ступеней лестницы (для пересчёта `tj`; у тейка у уровня — 0).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NextTake {
    pub tps: Vec<i64>,
    pub lots: Vec<i64>,
    pub steps: Vec<usize>,
}

/// TK-697 (`tn`): план тейков лота `notional` (мкУЕ) с входом по `e` (рама) — `nxt` цена следующего уровня (рама; 0 — нет), `off` отступ внутрь (цена), `ladder` — цены ступеней
/// обычной лестницы (рама, по возрастанию). `None` — откат на обычную лестницу: ключ выключен, следующего уровня нет, тейк `nxt − off` не выше цены входа или дальше
/// внешней ступени лестницы. Иначе: тейк у уровня — лот `tn` % и ступени лестницы №2…n с ценой строго выше него, в тейки уходит `q` % остатка по весам `tpk` (нормированы по оставшимся
/// ступеням, остаток целого деления — последней); `tn = 100` — ступеней нет. Полное определение — у `ExitCfg::tn_pct`.
pub fn next_take_plan(
    ex: &ExitCfg,
    nxt: i64,
    e: i64,
    off: i64,
    ladder: &[i64],
    notional: i64,
) -> Option<NextTake> {
    if ex.tn_pct <= 0 || nxt == 0 {
        return None;
    }
    let outer = *ladder.last()?;
    let tp = nxt - off;
    if tp <= e || tp > outer {
        return None;
    }
    let first = notional * ex.tn_pct / 100;
    let rest = notional - first;
    let kept: Vec<usize> = if rest > 0 {
        (1..ladder.len()).filter(|&i| ladder[i] > tp).collect()
    } else {
        Vec::new()
    };
    // веса ступеней — как в `tp_lots_n`: `1000·(n−1) + κ·i` по исходному номеру ступени
    let n = ladder.len() as i64;
    let w = |i: usize| i128::from(1000 * (n - 1) + ex.tp_kappa_m * i as i64);
    let sw: i128 = kept.iter().map(|&i| w(i)).sum();
    let budget = rest * ex.q_pct / ex.q_den;
    let mut lots = vec![first];
    lots.extend(
        kept.iter()
            .map(|&i| (i128::from(budget) * w(i) / sw) as i64),
    );
    if !kept.is_empty() {
        let done: i64 = lots[1..].iter().sum();
        if let Some(last) = lots.last_mut() {
            *last += budget - done;
        }
    }
    let mut tps = vec![tp];
    tps.extend(kept.iter().map(|&i| ladder[i]));
    let mut steps = vec![0usize];
    steps.extend(kept);
    Some(NextTake { tps, lots, steps })
}

/// TK-776 V1 (`ug`, arch-776v3 §4.3): ряд единицы живости — источник `ug` или, без него, NATR `natr_p` (как раньше); `None` — ряда нет.
pub fn gate_unit<'a>(sym: &'a Sym, cfg: &SigCfg) -> Option<&'a [i32]> {
    match cfg.ug {
        Some(u) => sym.col(u),
        None => sym.natr_for(cfg.natr_p),
    }
}

/// NATR выхода (e8) для сигнала на минуте `t` (§13.2 п. 3; `ns`, §13.12): закрытая минутка `t−1` или, при `ns = 1`, `t`.
/// TK-776 V1 (`ue`): единица выхода — источник `ue` или, без него, NATR `natr_exit_p` (как раньше).
pub fn exit_natr(sym: &Sym, ex: &ExitCfg, t: usize) -> i64 {
    let col = match ex.ue {
        Some(u) => sym.col(u),
        None => sym.natr_for(ex.natr_p),
    };
    col.map_or(-1, |v| i64::from(v[t - 1 + usize::from(ex.natr_src)]))
}

/// TK-776 V3 (arch-776v3 §4.4): единицы механик выхода на входе (доля цены ×1e8, −1 — нет значения): `base` — единица выхода (`exit_natr`:
/// `ue` или NATR `natr_exit_p`), `v[U_*]` — единица механики (`ExitCfg::um`; не задана — `base`). Без `u*` все слоты равны `base` — прежний счёт.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Units {
    pub base: i64,
    pub v: [i64; N_UNITS],
}

impl From<i64> for Units {
    fn from(n: i64) -> Units {
        Units {
            base: n,
            v: [n; N_UNITS],
        }
    }
}

impl Units {
    /// Вход возможен: у каждой включённой механики (`unit_used`) единица > 0; ни одной включённой — единица выхода > 0. Без `u*` — прежнее `natr > 0`.
    pub fn ok(&self, ex: &ExitCfg, xb: bool) -> bool {
        let used = unit_used(ex, xb);
        if !used.contains(&true) {
            return self.base > 0;
        }
        used.iter().zip(self.v).all(|(&on, u)| !on || u > 0)
    }
}

/// TK-776 V3: механики, которые читают свою единицу при данном `ExitCfg` (индексы `U_*`); `xb` — вход за уровнем включён (`Params::xb > 0`).
pub fn unit_used(ex: &ExitCfg, xb: bool) -> [bool; N_UNITS] {
    let mut u = [false; N_UNITS];
    u[U_TP] = !ex.tpp;
    u[U_TR] = ex.tr && !ex.trp;
    u[U_SN] = ex.sn_m > 0;
    u[U_LS] = ex.ls_m > 0 || ex.be_mode == 3;
    u[U_SL] = ex.sl_m > 0;
    u[U_CW] = ex.cs_w > 0;
    u[U_TNO] = ex.tn_pct > 0;
    u[U_NX] = ex.nx_m > 0;
    u[U_XB] = xb;
    u
}

/// TK-776 V3: единицы механик выхода сигнала на минуте `t` (та же минута, что у `exit_natr`: `t−1` или, при `ns = 1`, `t`).
pub fn exit_units(sym: &Sym, ex: &ExitCfg, t: usize) -> Units {
    let mut u = Units::from(exit_natr(sym, ex, t));
    for (slot, spec) in u.v.iter_mut().zip(ex.um) {
        if let Some(sp) = spec {
            *slot = sym
                .col(sp)
                .map_or(-1, |v| i64::from(v[t - 1 + usize::from(ex.natr_src)]));
        }
    }
    u
}

/// Цена версии уровня на сигнале и дальний край зоны (длинная рама) — для выходов от уровня (§13.19).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LevelCtx {
    pub lp: i64,
    pub far: i64,
    /// §13.31 (`cw`): диапазон (минимум low, максимум high; длинная рама) закрытых минут `t−W … t−1` до сигнальной; `None` — не включено или данных меньше половины окна.
    pub rng: Option<(i64, i64)>,
    /// TK-676 (`vf`): волатильность стопа `V` и режимная `V_z` на закрытой минутке `t−1` (доля цены ×1e8, −1 — нет значения или `vf = 0`).
    pub vol: i64,
    pub volz: i64,
    /// TK-697 (`tn`): цена следующего уровня (длинная рама), `TSig::nxt`; 0 — нет.
    pub nxt: i64,
    /// TK-787 (`rp`): место ленты сразу после сигнальной сделки — (сутки, индекс); ставит `level_ctx` при `rp = 1`, иначе `None` (ключ памяти ходов прежний).
    pub rp_from: Option<(usize, usize)>,
    /// TK-787 (`rp`): касание уровня внутри задержки сигнал → заполнение — (время первой сделки не ниже `lp`, была ли сделка не ниже `lp + tb`); заполняет вход по ленте, сделки позже заполнения не читаются.
    pub pre: Option<(i64, bool)>,
    /// TK-800 (`rd`, D1): время первого исполненного тейка другого лота позиции — с него порог возврата `rt` = уровень (при `rk`); `None` — нет / ключ выключен.
    pub tk_ext: Option<i64>,
    /// TK-789 (`sx`): дальний от направления сделки экстремум 24 ч закрытых минут `t−1440 … t−1` до сигнальной (длинная рама, максимум; шорт — минус минимум
    /// цены); 0 — ключ выключен или данных меньше половины суток.
    pub ext24: i64,
    /// TK-813 (`ps`): стоп первой пачки места по отмене идеи (рама): опора `TSig::pa` минус `ps` % цены уровня; «самый плотный» со стопами лота.
    /// Ставит `level_ctx` только у первой пачки сигнала с порогом (`pl > 0`, `lx ≠ 0`); лотам 2, 3 и ступеням — 0 (выкл.).
    pub ps: i64,
    /// TK-827 (`lvs`): уровни за уровнем входа по ходу сделки (длинная рама, по возрастанию — ближайший первый; `TSig::lv`), до 8, `lv_n` — сколько; без `lvs` — нули (ключ памяти ходов прежний).
    pub lv: [i64; 8],
    pub lv_n: u8,
    /// TK-870 (`rm`): the distance «through the price» of the maker return exit, price units ×1e8 = `rm` · the tick of the coin; set by `run_tick` only when `rm > 0`; 0 — off or no tick (the market exit).
    pub rm_tk: i64,
    /// TK-893 (`l2s`): the moment lot 2 filled (ms) — from it both lots of the position stand at `l2s` % from their own entry; set by `run_tick` only when `l2s > 0` and lot 2 filled; `None` — off.
    pub l2s_ms: Option<i64>,
    /// TK-985 (`s1`): lot 1 stands at `s1` % from its entry until this moment (ms; lot 2 filled) — `Some(i64::MAX)` while lot 2 has not filled, set by `run_tick`
    /// only on lot 1 under `s1 > 0`; `None` — off (every other lot).
    pub s1_end: Option<i64>,
    /// TK-929 (`fpl`): this move is the position's lot 2 (the second entry); set by `run_tick` only at the lot-2 calls.
    pub lot2: bool,
    /// TK-951 (`xx`): the external exit moment (engine ms) — every lot exits at market (kind `tx`) on the first trade not earlier than it; set by `run_tick` only under `xx`
    /// with a row for the setup; `None` — off.
    pub xd_ms: Option<i64>,
    /// TK-968 (`xbe`): the moment (engine ms, row + `lat`) from which the stop of every lot OPEN at that moment (entry before it) is no looser than its own entry price; set by `run_tick`
    /// only under `xbe` with a row for the setup; `None` — off.
    pub xbe_ms: Option<i64>,
    /// TK-999 (`sk`): the stuck-position rule of the lot — `sk.follow` is set by `run_tick` for the lots that follow lot 1 (its fill ms and entry price); the rest (`tau`, the carry bar, the flags) is armed by
    /// `stuck::arm` inside the memoised computation of the move, never part of the memo key; default — the rule is off.
    pub sk: super::stuck::SkCtx,
}

/// Расстояние `x_pm` (тысячные процента) от цены уровня `lp`.
pub(super) fn lvl_dist(lp: i64, x_pm: i64) -> i64 {
    (i128::from(lp.abs()) * i128::from(x_pm) / 100_000) as i64
}

/// TK-787 (`rp`): касание уровня внутри задержки — по ленте монеты от места `from` до `entry_ms` включительно: время первой сделки, чья цена (рама, сторона `s`) не ниже `lp`,
/// и признак сделки не ниже `lp + tb` (`tx_x_pm`, «пробой» отменяет выход по времени). Сделки позже `entry_ms` не читаются.
pub(super) fn pre_touch(
    src: &dyn TradeSrc,
    coin: &str,
    s: i64,
    from: (usize, usize),
    entry_ms: i64,
    (lp, tx_x_pm): (i64, i64),
) -> Option<(i64, bool)> {
    let mut cur = Cursor::new(src, coin, from.0, from.1);
    let (mut first, mut broke) = (None, false);
    let beyond = lp + lvl_dist(lp, tx_x_pm);
    while let Some((ms, px, _)) = cur.next_tick() {
        if ms > entry_ms {
            break;
        }
        let p = s * px;
        if p >= lp {
            first.get_or_insert(ms);
            broke |= p >= beyond;
        }
    }
    first.map(|m| (m, broke))
}

/// TK-676: значение источника волатильности `src` (коды `vs`) на закрытой минутке `t−1` сигнала в минуту `t`; −1 — нет значения.
fn vol_at(sym: &Sym, src: u8, c: Option<ColSpec>, t: usize) -> i64 {
    sym.vol_src(src, c).map_or(-1, |v| i64::from(v[t - 1]))
}

/// §13.31: диапазон проторговки — минимум low и максимум high (длинная рама, `s` — сторона) закрытых минут `t−w … t−1` с данными; минуты без данных пропускаются;
/// диапазона нет (`None`), если минут с данными меньше `⌈w/2⌉` или `w = 0`. Причинно: сигнальная минута `t` и позже не читаются.
pub fn cons_range(sym: &Sym, s: i64, t: usize, w: usize) -> Option<(i64, i64)> {
    if w == 0 {
        return None;
    }
    let (mut lo, mut hi, mut n) = (i64::MAX, i64::MIN, 0usize);
    for m in t.saturating_sub(w)..t {
        if sym.o[m] == 0 {
            continue;
        }
        let (h, l) = if s > 0 {
            (sym.h[m], sym.l[m])
        } else {
            (-sym.l[m], -sym.h[m])
        };
        hi = hi.max(h);
        lo = lo.min(l);
        n += 1;
    }
    (n > 0 && 2 * n >= w).then_some((lo, hi))
}

/// Контекст уровня сигнала для выходов от уровня (§13.19, §13.31).
pub fn level_ctx(sym: &Sym, side: Side, sg: &TSig, ex: &ExitCfg) -> LevelCtx {
    LevelCtx {
        lp: sg.lp,
        far: sg.far,
        rng: cons_range(sym, side.s(), sg.t as usize, ex.cs_w as usize),
        vol: if ex.vf != 0 {
            vol_at(sym, ex.vs, ex.vsc, sg.t as usize)
        } else {
            -1
        },
        volz: if ex.vz != 0 {
            vol_at(sym, ex.vz, ex.vzc, sg.t as usize)
        } else {
            -1
        },
        nxt: sg.nxt,
        rp_from: ex.rt_p.then(|| (usize::from(sg.day), sg.idx as usize + 1)),
        pre: None,
        tk_ext: None,
        ext24: if ex.sx_pm > 0 {
            cons_range(sym, side.s(), sg.t as usize, 1440).map_or(0, |(_, hi)| hi)
        } else {
            0
        },
        ps: if ex.ps_pm > 0 && ex.pl > 0 && sg.lx != 0 && sg.pa != 0 {
            sg.pa - lvl_dist(sg.lp, ex.ps_pm)
        } else {
            0
        },
        lv: if ex.lvs_pm > 0 { sg.lv } else { [0; 8] },
        lv_n: if ex.lvs_pm > 0 { sg.lv_n } else { 0 },
        rm_tk: 0,
        l2s_ms: None,
        s1_end: None,
        lot2: false,
        xd_ms: None,
        xbe_ms: None,
        sk: super::stuck::SkCtx::default(),
    }
}
