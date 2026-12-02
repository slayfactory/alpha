//! Фаза 1, по сделкам: кандидат → сигнал (`TSig`, `signals_for_coin`, `first_signal`).

use super::cands::{candidates_group, level_state_key, Cand, CandOpts};
use super::ctr::{Diag, TickCtr};
use super::entry::lot2_dist;
use super::fresh::half_of_day;
use super::src::{Tick, TradeSrc};
use super::sweep::SwTag;
use super::{mul_div, AP_LOOKBACK_DAYS, DAY_MS};
use crate::breakout::data::{Sym, MIN_MS, SCALE};
use crate::breakout::levels::{build_levels_far, pierce_tol, Level};
use crate::breakout::params::{LevelCfg, SigCfg};
use crate::breakout::store::DayTrades;
use crate::breakout::{place, Side};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

/// Сигнал по сделке: `ms` — время сделки от 01.09 00:00 UTC, `day`/`idx` — её место в файле суток.
#[derive(Debug, Clone, Copy)]
pub struct TSig {
    pub ms: i64,
    pub sym: u16,
    pub level: u32,
    pub dist: u32,
    pub t: u32,
    pub day: u16,
    pub idx: u32,
    /// §13.16: цена версии уровня в минуте сигнала, длинная рама (`s·цена`, ×1e8).
    pub lp: i64,
    /// §13.19: дальний край зоны версии уровня (минимум цен пивотов в длинной раме), для стопа от уровня (`ls`, `bm = 3`).
    pub far: i64,
    /// §13.13 (`ap = 2`): цена пришла в зону сверху (сигнал помечен, не отвергнут).
    pub ws: bool,
    /// TK-697 (`tn`): цена следующего уровня за пробиваемым (длинная рама) — ближайший по цене уровень того же набора строго за `lp` по ходу сделки, известный и живой
    /// на минуте сигнала `t` (`levels::next_px`); 0 — такого уровня нет. Считается всегда (фаза 1 не знает ключей выхода, кэш сигналов хранит поле).
    pub nxt: i64,
    /// TK-773b (`jw`): сигнал линии — порог срабатывания в раме (`линия + допуск`, первая сделка не ближе него к уровню); 0 — сигнал зоны. В кэш сигналов не пишется.
    pub lx: i64,
    /// TK-800 (`ez`): ширина зоны сигнала (доля цены уровня ×1e8, `zone_at` минуты `t`) — верхний край зоны для проверки цены входа; 0 — нет (сигнал линии).
    /// В кэш сигналов не пишется: после чтения кэша `breakout tick` заполняет его по `zone_at`.
    pub zone: i64,
    /// TK-813 (`ps`): опора стопа первой пачки места (рама, `Cand::pa`) — только у сигнала с порогом (`lx ≠ 0`); 0 — нет. В кэш сигналов не пишется.
    pub pa: i64,
    /// TK-827 (`lvs`): уровни набора за уровнем сигнала по ходу сделки (длинная рама, по возрастанию — ближайший к `lp` первый), известные и живые на минуте сигнала; до 8, `lv_n` — сколько.
    /// Первый — `nxt`. Считается всегда (фаза 1 не знает ключей выхода). В кэш сигналов не пишется: из кэша и у внешних входов (`ext_sig`) `lv_n = 0` — `lvs` там не действует.
    pub lv: [i64; 8],
    pub lv_n: u8,
    /// TK-832 (`sw`): метка перепробоя после закола (`Cand::sw`); `case = 0` — обычный уровень. В кэш сигналов не пишется (`sw ≠ 0` — задание не кэшируется).
    pub sw: SwTag,
}

/// TK-825 (`--ext-entries`): внешний вход (строка файла) → сигнал вместо фазы 1. `sig_ms` — мс от начала сетки (часы `TSig::ms`), `lp_e8` — цена уровня ×1e8 (настоящая),
/// `ticks` — сделки суток `sig_ms / DAY_MS`. Место в ленте (`idx`) — первая сделка со временем `sig_ms`, а если в эту мс сделок нет — последняя до неё; вход ищется строго после
/// неё. Не «последняя ≤ `sig_ms`» (заказ TK-822): при нескольких сделках в одну мс та пропускает сделки, которые R2 уже видел после сигнала (замер TK-825: 16 из 688 сделок R2
/// расходятся по `exit_ms`, 4 окна из 10 ниже 99 %); нет сделки до `sig_ms` в сутках — `None`. Кандидатов, датчиков и зон не считает: `far = lp`, `nxt = 0`, `lx = 0`; `zone` заполняет вызывающий (`zone_at` минуты `t`).
/// `dist` — расстояние сделки `idx` до уровня (как в `first_signal`, не меньше 0), в порядок входа не входит (строки сортирует вызывающий по `(sig_ms, id)`).
pub fn ext_sig(
    sym: u16,
    id: u32,
    (sig_ms, lp_e8): (i64, i64),
    side: Side,
    ticks: &[Tick],
) -> Option<TSig> {
    if sig_ms < 0 {
        return None;
    }
    let day = sig_ms / DAY_MS;
    let base = day * DAY_MS;
    // первая сделка со временем `sig_ms` (сигнал R2 — первая сделка своей мс, годная по зоне; идущие за ней в ту же мс — после сигнала); нет сделки в `sig_ms` — последняя до него
    let m = ticks.partition_point(|x| base + i64::from(x.off()) < sig_ms);
    let first_at = ticks
        .get(m)
        .is_some_and(|x| base + i64::from(x.off()) == sig_ms);
    let idx = if first_at { m } else { m.checked_sub(1)? };
    let s = side.s();
    let lp = s * lp_e8;
    let p = s * ticks[idx].px;
    let dist = mul_div(lp - p, SCALE, lp.abs().max(1)).clamp(0, i128::from(u32::MAX)) as u32;
    Some(TSig {
        ms: sig_ms,
        sym,
        level: id,
        dist,
        t: (sig_ms / MIN_MS) as u32,
        day: day as u16,
        idx: idx as u32,
        lp,
        far: lp,
        ws: false,
        nxt: 0,
        lx: 0,
        zone: 0,
        pa: 0,
        lv: [0; 8],
        lv_n: 0,
        sw: Default::default(),
    })
}

/// Первая сделка среди `ticks[from..to]` (сделки одной минуты), дающая сигнал: ни одна сделка минуты до неё
/// включительно не дошла до уровня (длинная рама: цена < `lp`), расстояние `(lp − цена)/lp ≤ dmax`, цвет (если
/// включён) — цена выше цены первой сделки минуты. Возвращает (индекс в `ticks`, расстояние ×1e8).
pub fn first_signal(
    ticks: &[Tick],
    from: usize,
    to: usize,
    s: i64,
    lp: i64,
    dmax: i64,
    color: bool,
) -> Option<(usize, u32)> {
    let mut hi = i64::MIN;
    let mut op = 0i64;
    for (k, tk) in ticks.iter().enumerate().take(to).skip(from) {
        let p = s * tk.px;
        if k == from {
            op = p;
        }
        hi = hi.max(p);
        if hi >= lp {
            return None;
        }
        let dist = mul_div(lp - p, SCALE, lp.abs()) as i64;
        if dist > dmax || (color && p <= op) {
            continue;
        }
        return Some((k, dist as u32));
    }
    None
}

/// TK-773b (`jw`): первая сделка минуты `ticks[from..to]` за линией (рама: `p ≥ thr`); сделка уже на уровне или за ним (`p ≥ lp`) — сигнала нет.
/// Возвращает (индекс в `ticks`, расстояние до уровня ×1e8).
pub fn first_line_signal(
    ticks: &[Tick],
    from: usize,
    to: usize,
    s: i64,
    lp: i64,
    thr: i64,
) -> Option<(usize, u32)> {
    for (k, tk) in ticks.iter().enumerate().take(to).skip(from) {
        let p = s * tk.px;
        if p >= lp {
            return None;
        }
        if p >= thr {
            return Some((k, mul_div(lp - p, SCALE, lp.abs()) as u32));
        }
    }
    None
}

/// TK-832 (`swb`, PS-1136): первая сделка среди `ticks[from..to]` (сделки одной минуты) не ближе `thr` к ходу пробоя (рама: `s·цена ≥ thr`, `thr = E + допуск прокола`) — срабатывание входа по пробою `E`.
/// Сделки до неё — подход и цена ниже порога; сама сделка — срабатывание (не позже неё `H` не читает сделок).
pub fn first_break(ticks: &[Tick], from: usize, to: usize, s: i64, thr: i64) -> Option<usize> {
    (from..to.min(ticks.len())).find(|&k| s * ticks[k].px >= thr)
}

/// TK-832 (`swb = 1`): цена стопа в раме для сигнала пробоя `E` на сделке `k` минуты `t` (`ticks[from..]` — сделки минуты): `min(H, N) − шаг цены`, где `H` — крайняя против сделки цена от минуты
/// возврата `tr` (включительно) до сделки срабатывания (минутки `tr..t − 1` и сделки минуты `t` до `k` включительно; для шорта `H` — наибольшая цена), `N` — ближайший к `E` заколотый член
/// сетапа (`SwTag::n`). Шаг — как допуск прокола кандидата. Только сделки не позже срабатывания.
pub fn swb_stop(
    sym: &Sym,
    ticks: &[Tick],
    (from, k, t): (usize, usize, usize),
    s: i64,
    tag: &SwTag,
    tk: i64,
) -> i64 {
    let mut h = i64::MAX;
    for m in (tag.tr as usize)..t {
        if sym.o[m] != 0 {
            h = h.min(if s > 0 { sym.l[m] } else { -sym.h[m] });
        }
    }
    for tick in &ticks[from..=k] {
        h = h.min(s * tick.px);
    }
    h.min(tag.n) - tk
}

/// Границы сделок минуты `t` в `ticks` суток (по времени).
pub fn minute_range(ticks: &[Tick], t: usize) -> (usize, usize) {
    let start = ((t % 1440) as i64 * MIN_MS) as u32;
    let end = start + MIN_MS as u32;
    (
        ticks.partition_point(|x| x.off() < start),
        ticks.partition_point(|x| x.off() < end),
    )
}

/// TK-681: зона входа (доля цены ×1e8) кандидата минуты `t` — `SigCfg::zone_e8` по закрытой минутке `t−1`.
pub fn zone_at(sym: &Sym, cfg: &SigCfg, t: usize) -> Option<i64> {
    let v = if cfg.ev == 0 || t == 0 {
        -1
    } else {
        sym.vol_src(cfg.ev, cfg.evc)
            .map_or(-1, |v| i64::from(v[t - 1]))
    };
    cfg.zone_e8(v)
}

/// Сигналы одной монеты для всех заданий `(SigCfg, сторона)`: сделки каждых суток читаются один раз.
pub fn signals_for_coin(
    sym: &Sym,
    si: u16,
    jobs: &[(SigCfg, Side)],
    src: &dyn TradeSrc,
    outs: &mut [Vec<TSig>],
    ctrs: &mut [TickCtr],
) {
    let mut lev: HashMap<(LevelCfg, Side), Vec<Level>> = HashMap::new();
    let mut by_day: BTreeMap<usize, Vec<(usize, Cand)>> = BTreeMap::new();
    // TK-683: задания с одним состоянием уровня (`level_state_key`, сторона) идут по минутам одним проходом
    let mut groups: Vec<Vec<usize>> = Vec::new();
    let mut group_of: HashMap<(SigCfg, Side), usize> = HashMap::new();
    for (j, (cfg, side)) in jobs.iter().enumerate() {
        let g = *group_of
            .entry((level_state_key(cfg), *side))
            .or_insert_with(|| {
                groups.push(Vec::new());
                groups.len() - 1
            });
        groups[g].push(j);
    }
    let mut cands: Vec<Vec<Cand>> = jobs.iter().map(|_| Vec::new()).collect();
    for g in &groups {
        let (cfg, side) = &jobs[g[0]];
        let levels = lev
            .entry((cfg.lv.clone(), *side))
            .or_insert_with(|| build_levels_far(sym, &cfg.lv, *side));
        let cfgs: Vec<&SigCfg> = g.iter().map(|&j| &jobs[j].0).collect();
        let mut outs_g: Vec<Vec<Cand>> = g.iter().map(|_| Vec::new()).collect();
        let mut fg = vec![[0u64; 4]; g.len()];
        let mut diag = Diag::default();
        candidates_group(
            sym,
            levels,
            &cfgs,
            *side,
            &mut outs_g,
            &mut fg,
            CandOpts {
                diag: Some(&mut diag),
                ..CandOpts::default()
            },
        );
        ctrs[g[0]].diag.add(&diag);
        // TK-832: счётчики закола — свойство группы (состояние уровня общее), каждому заданию группы — свою копию (без сигналов, их ведёт задание)
        if cfgs[0].sw != 0 {
            for &j in &g[1..] {
                ctrs[j].diag.sw[..10].copy_from_slice(&diag.sw[..10]);
            }
        }
        for ((&j, cs), f) in g.iter().zip(outs_g).zip(fg) {
            cands[j] = cs;
            for (a, b) in ctrs[j].fg.iter_mut().zip(f) {
                *a += b;
            }
        }
    }
    // порядок кандидатов суток — по номеру задания, как при отдельных проходах
    for (j, cs) in cands.into_iter().enumerate() {
        ctrs[j].cands += cs.len() as u64;
        for c in cs {
            by_day.entry(c.t as usize / 1440).or_default().push((j, c));
        }
    }
    // TK-808 (`pl = 3`): профили объёма цепей (задание, уровень, начало цепи, цена уровня) и сутки с количеством — на монету
    let mut profs: HashMap<(usize, u32, u32, i64), place::Prof> = HashMap::new();
    let mut qdays: HashMap<usize, Option<Arc<DayTrades>>> = HashMap::new();
    for (day, list) in by_day {
        let Some(ticks) = src.day(&sym.name, day) else {
            for (j, _) in &list {
                ctrs[*j].missing_days += 1;
            }
            continue;
        };
        for (j, c) in list {
            let (cfg, side) = &jobs[j];
            let (from, to) = minute_range(&ticks, c.t as usize);
            // TK-681 (`ev`): зона — та же, что дала кандидата (волатильность закрытой минутки `t−1`)
            let dmax = zone_at(sym, cfg, c.t as usize).unwrap_or(0);
            // TK-808 (`pl = 3`): порог первой пачки — POC цепи по сделкам `[начало, t)`; негодный — зона `e` (`pz = 1`) или ничего
            let lx = if c.pc != 0 {
                let start = c.pc as usize - 1;
                let w = place::bin_w(c.lp, cfg.pv_pm, sym.tick());
                let p = profs
                    .entry((j, c.level, c.pc, c.lp))
                    .or_insert_with(|| place::Prof::new(w, start));
                if p.upto > c.t as usize {
                    *p = place::Prof::new(w, start);
                }
                for d in p.upto / 1440..=(c.t as usize).saturating_sub(1) / 1440 {
                    let qd = qdays.entry(d).or_insert_with(|| src.qty_day(&sym.name, d));
                    p.add_day(qd.as_deref(), d, side.s(), c.lp, c.t as usize);
                }
                p.upto = p.upto.max(c.t as usize);
                match p.thr(c.lp, lot2_dist(c.lp, cfg.pe2_pm)) {
                    Some(th) => th,
                    None if cfg.pz == 1 => 0,
                    None => continue,
                }
            } else {
                c.lx
            };
            // TK-832 (`swb`, PS-1136): сигнал рождённого уровня — первая сделка минуты пробоя не ближе `E + допуск`; зоны и расстояния нет
            let mut swt = c.sw;
            let hit = if c.sw.brk != 0 {
                let tk = if cfg.lv.bt {
                    sym.tick_at(c.t as usize, true)
                } else {
                    sym.tick()
                };
                let thr = c.lp + pierce_tol(tk, c.lp);
                first_break(&ticks, from, to, side.s(), thr).map(|k| {
                    if c.sw.brk == 1 {
                        swt.stop =
                            swb_stop(sym, &ticks, (from, k, c.t as usize), side.s(), &c.sw, tk);
                    }
                    (k, 0)
                })
            } else if lx != 0 {
                first_line_signal(&ticks, from, to, side.s(), c.lp, lx)
            } else {
                first_signal(&ticks, from, to, side.s(), c.lp, dmax, cfg.color)
            };
            if let Some((k, dist)) = hit {
                let mut ws = false;
                if lx == 0
                    && c.sw.brk == 0
                    && cfg.ap != 0
                    && came_from_above(src, &sym.name, day, &ticks, k, side.s(), (c.lp, dmax))
                {
                    ctrs[j].ap_wrong += 1;
                    if cfg.ap == 1 {
                        continue;
                    }
                    ws = true;
                }
                let lev_j = &lev[&(cfg.lv.clone(), *side)];
                let (lv, lv_n) = beyond_levels(lev_j, side.s(), c.lp, c.t as usize);
                outs[j].push(TSig {
                    ms: day as i64 * DAY_MS + i64::from(ticks[k].off()),
                    sym: si,
                    level: c.level,
                    dist,
                    t: c.t,
                    day: day as u16,
                    idx: k as u32,
                    lp: c.lp,
                    far: c.far,
                    ws,
                    nxt: crate::breakout::levels::next_px(lev_j, side.s(), c.lp, c.t as usize),
                    lx,
                    zone: if lx == 0 && c.sw.brk == 0 { dmax } else { 0 },
                    pa: if lx != 0 { c.pa } else { 0 },
                    lv,
                    lv_n,
                    sw: swt,
                });
                ctrs[j].signals[half_of_day(day)] += 1;
                if c.sw.case != 0 {
                    ctrs[j].diag.sw[10] += 1;
                }
            }
        }
    }
}

/// TK-827 (`lvs`): уровни набора `levels` строго за ценой `lp` (длинная рама, `s` — сторона) по ходу сделки, известные и живые на минуте `t` (как `levels::next_px`, но все): до 8 ближайших к `lp`,
/// по возрастанию цены в рамe, остальные — нули; второе — сколько заполнено. Фаза 1, не горячий путь: массив фиксированной длины, без `Vec`.
pub fn beyond_levels(levels: &[Level], s: i64, lp: i64, t: usize) -> ([i64; 8], u8) {
    let mut a = [0i64; 8];
    let mut n = 0usize;
    for p in levels
        .iter()
        .filter(|l| l.alive_at(t))
        .map(|l| s * l.price_at(t))
        .filter(|&p| p > lp)
    {
        if n < 8 {
            a[n] = p;
            n += 1;
            a[..n].sort_unstable();
        } else if p < a[7] {
            a[7] = p;
            a.sort_unstable();
        }
    }
    (a, n as u8)
}

/// §13.13 (`ap`): сигнал по сделке `k` суток `day` пришёл в зону сверху? Назад по сделкам монеты (не дальше
/// `AP_LOOKBACK_DAYS` суток): решает первая сделка, которая дошла до уровня (`p ≥ lp` — цена пришла сверху → `true`)
/// или стоит ниже зоны (`dist > dmax` — подход снизу → `false`); сделки внутри зоны не решают; решающей нет → `false`.
/// `zone` = (цена уровня в длинной раме, `dmax` ×1e8).
pub fn came_from_above(
    src: &dyn TradeSrc,
    name: &str,
    day: usize,
    ticks: &[Tick],
    k: usize,
    s: i64,
    zone: (i64, i64),
) -> bool {
    let (lp, dmax) = zone;
    let decide = |tk: &Tick| -> Option<bool> {
        let p = s * tk.px;
        if p >= lp {
            return Some(true);
        }
        let dist = mul_div(lp - p, SCALE, lp.abs()) as i64;
        (dist > dmax).then_some(false)
    };
    if let Some(r) = ticks[..k].iter().rev().find_map(decide) {
        return r;
    }
    for back in 1..=AP_LOOKBACK_DAYS {
        let Some(d) = day.checked_sub(back) else {
            break;
        };
        if let Some(v) = src.day(name, d) {
            if let Some(r) = v.iter().rev().find_map(decide) {
                return r;
            }
        }
    }
    false
}

/// Порядок обработки (§13.2): время сделки, расстояние до уровня, монета по алфавиту, уровень.
pub fn sort_tsigs(v: &mut [TSig]) {
    // TK-773b: при равном времени сигнал линии раньше сигнала зоны (без линии порядок прежний)
    v.sort_unstable_by_key(|s| (s.ms, s.lx == 0, s.dist, s.sym, s.level));
}
